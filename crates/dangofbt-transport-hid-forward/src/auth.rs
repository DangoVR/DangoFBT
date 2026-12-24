//! Authorization is separate from TLS. No USB capability exists until both
//! machines have proved the link secret or confirmed their local SAS.
use std::collections::HashMap;
use std::io;
use std::sync::Arc;
use std::time::{Duration, Instant};

use dangofbt_protocol::hid_forward::{AuthStatus, Frame};

use crate::identity::{Binding, Fingerprint, Secret, decode, encode, proof, random, verifies};
use crate::settings::{Approval, Forwarding, Mode, Pairing};

const EXPIRY: Duration = Duration::from_secs(60);
const RATE: Duration = Duration::from_secs(10);

/// Shared across connections (including reconnects).
#[derive(Default)]
pub(crate) struct Admissions(HashMap<Fingerprint, Instant>);

#[derive(PartialEq, Eq)]
enum Phase {
    Hello,
    Pending,
    WaitingForHost,
    Authorized,
}

pub(crate) struct Auth {
    service: Arc<Forwarding>,
    revision: u64,
    binding: Binding,
    fingerprint: String,
    key: Option<Secret>,
    host: bool,
    phase: Phase,
    pub name: String,
    local_confirmed: bool,
    remote_confirmed: bool,
    id: String,
    expires: Instant,
}

fn denied() -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, "HID pairing denied")
}

impl Auth {
    pub(crate) fn start(
        service: Arc<Forwarding>,
        revision: u64,
        binding: Binding,
        now: Instant,
    ) -> io::Result<(Self, Option<Frame>)> {
        let state = service.lock();
        if revision != service.revision.load(std::sync::atomic::Ordering::Acquire)
            || state.config.mode == Mode::Off
        {
            return Err(denied());
        }
        let host = state.config.mode == Mode::Host;
        let fingerprint = encode(&binding.peer);
        let mut key = None;
        let hello = if host {
            None
        } else {
            let saved = state.config.pins.get(&state.config.target);
            if saved.is_some_and(|pin| *pin != fingerprint)
                || state
                    .pairing
                    .as_ref()
                    .is_some_and(|pair| pair.host != binding.peer)
            {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "saved host fingerprint changed",
                ));
            }
            let proof = if let Some(Pairing { key: secret, .. }) = &state.pairing {
                key = Some(*secret);
                Some(proof(secret, &binding.relay))
            } else if state.config.trusted.contains_key(&fingerprint) {
                // Signal that this is a known peer without sending a reusable credential.
                Some(binding.reconnect)
            } else {
                None
            };
            Some(Frame::Hello {
                name: state.config.name.clone(),
                proof,
            })
        };
        drop(state);
        Ok((
            Self {
                service,
                revision,
                binding,
                fingerprint,
                key,
                host,
                phase: Phase::Hello,
                name: String::new(),
                local_confirmed: false,
                remote_confirmed: false,
                id: encode(&random::<16>()?),
                expires: now + EXPIRY,
            },
            hello,
        ))
    }

    pub(crate) fn fingerprint(&self) -> String {
        self.fingerprint.clone()
    }

    pub(crate) fn ready(&self) -> bool {
        self.phase == Phase::Authorized
    }
    pub(crate) fn deadline(&self) -> Option<Instant> {
        (!self.ready()).then_some(self.expires)
    }

    fn prompt(&mut self, now: Instant, admissions: &mut Admissions) -> io::Result<()> {
        let mut state = self.service.lock();
        if state.status.pending.len() >= 4 {
            return Err(denied());
        }
        if self.host {
            admissions.0.retain(|_, deadline| *deadline > now);
            if admissions.0.contains_key(&self.binding.peer)
                || state
                    .status
                    .pending
                    .iter()
                    .any(|a| a.fingerprint == self.fingerprint)
            {
                return Err(denied());
            }
            admissions.0.insert(self.binding.peer, now + RATE);
        }
        self.phase = Phase::Pending;
        state.status.pending.push(Approval {
            id: self.id.clone(),
            name: self.name.clone(),
            sas: self.binding.sas.clone(),
            fingerprint: self.fingerprint.clone(),
            confirmed: false,
        });
        Ok(())
    }

    fn reply(&self, status: AuthStatus, proof: Option<[u8; 32]>) -> Frame {
        Frame::Result {
            status,
            name: self.service.lock().config.name.clone(),
            proof,
        }
    }

    fn clear(&self) {
        let mut state = self.service.lock();
        state.status.pending.retain(|a| a.id != self.id);
        state.decisions.remove(&self.id);
    }

    fn authorize(&mut self, consume: Option<Secret>) -> io::Result<()> {
        self.service
            .remember(self.revision, self.binding.peer, &self.name, consume)?;
        self.clear();
        self.phase = Phase::Authorized;
        Ok(())
    }

    /// Validate the direction and state of each control message. Never fall
    /// back to manual approval after a bad proof or an address pin mismatch.
    pub(crate) fn receive(
        &mut self,
        frame: Frame,
        now: Instant,
        admissions: &mut Admissions,
    ) -> io::Result<Option<Frame>> {
        if now >= self.expires {
            return Err(denied());
        }
        match frame {
            Frame::Hello { name, proof: token } if self.host && self.phase == Phase::Hello => {
                self.name = name;
                if let Some(token) = token {
                    if token == self.binding.reconnect {
                        let known = self
                            .service
                            .lock()
                            .config
                            .trusted
                            .contains_key(&self.fingerprint);
                        if known {
                            self.phase = Phase::Authorized;
                            return Ok(Some(self.reply(AuthStatus::Ok, None)));
                        }
                    } else {
                        let secret = self
                            .service
                            .lock()
                            .config
                            .secret
                            .clone()
                            .ok_or_else(denied)?;
                        let key = decode::<16>(&secret)?;
                        if !verifies(&key, &self.binding.relay, &token) {
                            return Err(denied());
                        }
                        let result = proof(&key, &self.binding.host);
                        self.authorize(Some(key))?;
                        return Ok(Some(self.reply(AuthStatus::Ok, Some(result))));
                    }
                }
                self.prompt(now, admissions)?;
                Ok(Some(self.reply(AuthStatus::PendingSas, None)))
            }
            Frame::Result {
                status: AuthStatus::PendingSas,
                name,
                proof: None,
            } if !self.host && self.phase == Phase::Hello && self.key.is_none() => {
                self.name = name;
                self.prompt(now, admissions)?;
                Ok(None)
            }
            Frame::Result {
                status: AuthStatus::Ok,
                name,
                proof: token,
            } if !self.host => {
                match (self.key, token) {
                    (Some(key), Some(token))
                        if self.phase == Phase::Hello
                            && verifies(&key, &self.binding.host, &token) => {}
                    (None, None) if self.phase == Phase::WaitingForHost && self.local_confirmed => {
                    }
                    (None, None)
                        if self.phase == Phase::Hello
                            && self
                                .service
                                .lock()
                                .config
                                .trusted
                                .contains_key(&self.fingerprint) => {}
                    _ => return Err(denied()),
                }
                self.name = name;
                self.authorize(None)?;
                Ok(None)
            }
            Frame::Confirm(true)
                if self.host && self.phase == Phase::Pending && !self.remote_confirmed =>
            {
                self.remote_confirmed = true;
                self.poll(now)
            }
            _ => Err(denied()),
        }
    }

    pub(crate) fn revoked(&self) -> bool {
        self.ready()
            && !self
                .service
                .lock()
                .config
                .trusted
                .contains_key(&self.fingerprint)
    }

    pub(crate) fn poll(&mut self, now: Instant) -> io::Result<Option<Frame>> {
        if self.ready() {
            return Ok(None);
        }
        if now >= self.expires {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "HID pairing timed out",
            ));
        }
        if self.phase != Phase::Pending {
            return Ok(None);
        }
        let decision = self.service.lock().decisions.remove(&self.id);
        match decision {
            Some(false) => return Err(denied()),
            Some(true) => {
                self.local_confirmed = true;
                if !self.host {
                    self.phase = Phase::WaitingForHost;
                    return Ok(Some(Frame::Confirm(true)));
                }
            }
            None => {}
        }
        if self.local_confirmed && self.remote_confirmed {
            self.authorize(None)?;
            return Ok(Some(self.reply(AuthStatus::Ok, None)));
        }
        Ok(None)
    }
}

impl Drop for Auth {
    fn drop(&mut self) {
        self.clear();
    }
}

#[cfg(test)]
mod tests;
