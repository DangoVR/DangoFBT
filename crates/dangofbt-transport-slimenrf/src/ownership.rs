//! A local USB open outranks a network session. Replacement is synchronous on
//! the *receiver* thread, never on the QUIC event loop.
use std::collections::HashMap;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::thread::{self, JoinHandle};

#[derive(Debug, Clone, Default)]
pub struct DongleArbitrator(Arc<Mutex<HashMap<String, Weak<Owner>>>>);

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
            let Some(old) = owners.get(key).and_then(Weak::upgrade) else {
                owners.retain(|_, owner| owner.strong_count() != 0);
                owners.insert(key.to_owned(), Arc::downgrade(&self.owner));
                return Ok(());
            };
            if Arc::ptr_eq(&old, &self.owner) {
                return Ok(());
            }
            if old.local {
                self.stop();
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "HID receiver is locally connected",
                ));
            }
            let old = DongleLease {
                table: self.table.clone(),
                owner: old,
            };
            old.stop();
            drop(owners);
            old.join();
            // Release all aliases (USB serial and negotiated 64-bit ID) together.
            self.table
                .0
                .lock()
                .expect("dongle owners")
                .retain(|_, owner| !owner.ptr_eq(&Arc::downgrade(&old.owner)));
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
}
