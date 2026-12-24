//! A local USB open outranks a network session. Replacement is synchronous on
//! the *receiver* thread, never on the QUIC event loop.
use std::collections::HashMap;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::thread::{self, JoinHandle};

#[derive(Debug, Clone, Default)]
pub struct DongleArbitrator(Arc<Mutex<HashMap<String, Slot>>>);

#[derive(Debug)]
enum Slot {
    Local(Vec<Weak<Owner>>),
    Remote(Weak<Owner>),
}

impl Slot {
    fn retain_live(&mut self) -> bool {
        match self {
            Self::Local(owners) => {
                owners.retain(|owner| owner.strong_count() != 0);
                !owners.is_empty()
            }
            Self::Remote(owner) => owner.strong_count() != 0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DongleLease {
    table: DongleArbitrator,
    owner: Arc<Owner>,
}

#[derive(Debug, Default)]
struct Owner {
    local: bool,
    stopped: AtomicBool,
    worker: Mutex<Option<JoinHandle<()>>>,
}

impl DongleArbitrator {
    /// Acquire keys only once the local transport is actually open.
    pub fn local(&self) -> DongleLease {
        DongleLease {
            table: self.clone(),
            owner: Arc::new(Owner {
                local: true,
                ..Owner::default()
            }),
        }
    }

    /// Publish the join handle before the worker can be replaced. A per-owner
    /// mutex lets concurrent contenders wait on the same join without holding
    /// the registry lock during I/O or SessionClosed.
    pub fn spawn_remote(
        &self,
        run: impl FnOnce(DongleLease) + Send + 'static,
    ) -> io::Result<DongleLease> {
        let lease = DongleLease {
            table: self.clone(),
            owner: Arc::default(),
        };
        let worker_lease = lease.clone();
        let mut worker = lease.owner.worker.lock().expect("worker handle");
        *worker = Some(
            thread::Builder::new()
                .name("dangofbt-remote-hid".into())
                .spawn(move || run(worker_lease))?,
        );
        drop(worker);
        Ok(lease)
    }
}

impl DongleLease {
    pub fn stopped(&self) -> bool {
        self.owner.stopped.load(Ordering::Acquire)
    }
    pub fn stop(&self) {
        self.owner.stopped.store(true, Ordering::Release)
    }

    pub fn finished(&self) -> bool {
        self.owner
            .worker
            .try_lock()
            .is_ok_and(|worker| worker.as_ref().is_none_or(JoinHandle::is_finished))
    }

    /// Joins a remote worker. Only the watcher or another receiver calls this.
    pub fn join(&self) {
        self.stop();
        let mut worker = self.owner.worker.lock().expect("worker handle");
        if let Some(handle) = worker.take() {
            let _ = handle.join();
        }
    }

    pub(crate) fn claim(&self, key: &str) -> io::Result<()> {
        if key.is_empty() {
            return Ok(());
        }
        loop {
            let mut owners = self.table.0.lock().expect("dongle owners");
            if self.stopped() {
                return Err(io::Error::new(
                    io::ErrorKind::ConnectionAborted,
                    "HID session preempted",
                ));
            }
            owners.retain(|_, slot| slot.retain_live());
            let displaced = match owners.get_mut(key) {
                None => {
                    let slot = if self.owner.local {
                        Slot::Local(vec![Arc::downgrade(&self.owner)])
                    } else {
                        Slot::Remote(Arc::downgrade(&self.owner))
                    };
                    owners.insert(key.to_owned(), slot);
                    return Ok(());
                }
                Some(Slot::Local(locals)) => {
                    if self.owner.local {
                        if !locals
                            .iter()
                            .any(|existing| existing.ptr_eq(&Arc::downgrade(&self.owner)))
                        {
                            locals.push(Arc::downgrade(&self.owner));
                        }
                        return Ok(());
                    }
                    self.stop();
                    return Err(io::Error::new(
                        io::ErrorKind::AlreadyExists,
                        "HID receiver is locally connected",
                    ));
                }
                Some(Slot::Remote(existing)) => {
                    let Some(old) = existing.upgrade() else {
                        continue;
                    };
                    if Arc::ptr_eq(&old, &self.owner) {
                        return Ok(());
                    }
                    DongleLease {
                        table: self.table.clone(),
                        owner: old,
                    }
                }
            };
            displaced.stop();
            drop(owners);
            displaced.join();
            // Release all aliases (USB serial and negotiated 64-bit ID) together.
            let weak = Arc::downgrade(&displaced.owner);
            self.table
                .0
                .lock()
                .expect("dongle owners")
                .retain(|_, slot| !matches!(slot, Slot::Remote(owner) if owner.ptr_eq(&weak)));
        }
    }
}

/// Optional routing for an already-open physical HID device. A route change
/// ends the current read loop before the watcher opens the next one.
pub trait HidRouting: std::fmt::Debug + Send + Sync {
    fn forwarding(&self) -> bool;
    fn local_lease(&self) -> DongleLease;
    fn forward(
        &self,
        device: &mut dyn crate::HidDeviceTransport,
        stop: &mut dyn FnMut() -> bool,
    ) -> io::Result<()>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    #[test]
    fn local_claim_waits_for_remote_session_close_and_rejects_the_reverse() {
        let table = DongleArbitrator::default();
        let (tx, rx) = mpsc::channel();
        let old = table
            .spawn_remote(move |lease| {
                lease.claim("serial").unwrap();
                lease.claim("0011223344556677").unwrap();
                tx.send(false).unwrap();
                while !lease.stopped() {
                    thread::yield_now();
                }
                tx.send(true).unwrap();
            })
            .unwrap();
        assert!(!rx.recv().unwrap());
        let local = table.local();
        local.claim("0011223344556677").unwrap();
        assert!(old.finished() && old.stopped());
        assert!(rx.try_recv().unwrap());
        let contender = table
            .spawn_remote(|lease| {
                assert_eq!(
                    lease.claim("0011223344556677").unwrap_err().kind(),
                    io::ErrorKind::AlreadyExists
                );
            })
            .unwrap();
        while !contender.finished() {
            thread::yield_now();
        }
        assert!(contender.stopped());
        assert!(!local.stopped());
    }

    #[test]
    fn multiple_local_receivers_may_share_a_serial_and_still_block_remotes() {
        let table = DongleArbitrator::default();
        let first = table.local();
        let second = table.local();
        first.claim("00000000").unwrap();
        second.claim("00000000").unwrap();

        let blocked = table
            .spawn_remote(|lease| {
                assert_eq!(
                    lease.claim("00000000").unwrap_err().kind(),
                    io::ErrorKind::AlreadyExists
                );
            })
            .unwrap();
        blocked.join();

        drop(first);
        let still_blocked = table
            .spawn_remote(|lease| {
                assert_eq!(
                    lease.claim("00000000").unwrap_err().kind(),
                    io::ErrorKind::AlreadyExists
                );
            })
            .unwrap();
        still_blocked.join();

        drop(second);
        let allowed = table
            .spawn_remote(|lease| {
                lease.claim("00000000").unwrap();
            })
            .unwrap();
        allowed.join();
    }
}
