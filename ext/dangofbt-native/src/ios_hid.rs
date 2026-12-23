//! App side of the iPadOS DriverKit user client. The simulator implements the
//! same three methods, so it exercises the real report negotiation and ingress.

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use dangofbt_host::hid_receiver::{HidDeviceTransport, HidReceiverLoop};
use dangofbt_host::{EngineHandle, LogLevel, RunningServer};
use dangofbt_protocol::hid::HID_REPORT_SIZE;

#[cfg(all(target_os = "ios", not(target_abi = "sim")))]
mod driverkit;
#[cfg(any(target_abi = "sim", test))]
mod simulator;

#[derive(Clone, Copy)]
#[repr(u32)]
enum Method {
    Describe = 0,
    Read = 1,
    Write = 2,
}

trait UserClient {
    fn call(&mut self, method: Method, input: &[u8], output: &mut [u8]) -> io::Result<usize>;
}

struct HidHandle<C> {
    client: C,
    direct: bool,
    serial: Option<String>,
}

impl<C: UserClient> HidHandle<C> {
    fn select(
        clients: impl IntoIterator<Item = io::Result<C>>,
        direct_enabled: impl Fn() -> bool,
    ) -> io::Result<Option<Self>> {
        let mut last_error = None;
        for client in clients {
            match client.and_then(Self::attach) {
                Ok(device) if !device.direct || direct_enabled() => return Ok(Some(device)),
                Ok(_) => {}
                Err(error) => last_error = Some(error),
            }
        }
        match last_error {
            Some(error) => Err(error),
            None => Ok(None),
        }
    }

    fn attach(mut client: C) -> io::Result<Self> {
        // Version 1: little-endian VID/PID followed by the UTF-8 serial, without a NUL.
        let mut info = [0; 64];
        let len = client.call(Method::Describe, &[], &mut info)?;
        let Some([1, 0x09, 0x12, pid @ (0x90 | 0x92), 0x76, serial @ ..]) = info.get(..len) else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid SlimeNRF descriptor",
            ));
        };
        let serial = str::from_utf8(serial).map_err(io::Error::other)?;
        Ok(Self {
            client,
            direct: *pid == 0x92,
            serial: (!serial.is_empty()).then(|| serial.to_owned()),
        })
    }
}

impl<C: UserClient> HidDeviceTransport for HidHandle<C> {
    fn read_report(
        &mut self,
        buf: &mut [u8; HID_REPORT_SIZE],
        timeout: Duration,
    ) -> io::Result<usize> {
        let ms = u32::try_from(timeout.as_millis()).map_err(io::Error::other)?;
        let len = self.client.call(Method::Read, &ms.to_le_bytes(), buf)?;
        if len > buf.len() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "oversized HID report",
            ));
        }
        Ok(len)
    }

    fn write_report(&mut self, buf: &[u8]) -> io::Result<usize> {
        if buf.len() != HID_REPORT_SIZE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid HID command",
            ));
        }
        // The driver accepts the full 64-byte USB output payload or fails.
        self.client.call(Method::Write, buf, &mut [])?;
        Ok(buf.len())
    }

    fn usb_ids(&self) -> Option<(u16, u16)> {
        Some((0x1209, if self.direct { 0x7692 } else { 0x7690 }))
    }

    fn serial_number(&self) -> Option<&str> {
        self.serial.as_deref()
    }
}

#[cfg(all(target_os = "ios", target_abi = "sim"))]
pub(crate) fn fixture_enabled() -> bool {
    std::env::args_os().any(|arg| arg == "dangofbt-sim-hid")
}

pub(crate) struct Worker {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

#[cfg(target_os = "ios")]
struct IosPlatformGuard(Worker);

#[cfg(target_os = "ios")]
impl dangofbt_native_core::hooks::MobilePlatformGuard for IosPlatformGuard {
    fn shutdown(self: Box<Self>) {
        drop(self);
    }
}

#[cfg(target_os = "ios")]
struct IosMobileHooks;

#[cfg(target_os = "ios")]
impl dangofbt_native_core::hooks::MobilePlatformHooks for IosMobileHooks {
    fn simulated_hid_enabled(&self) -> bool {
        #[cfg(target_abi = "sim")]
        {
            fixture_enabled()
        }
        #[cfg(not(target_abi = "sim"))]
        {
            false
        }
    }

    fn on_server_started(
        &self,
        server: &RunningServer,
        disable_hid: bool,
    ) -> Option<Box<dyn dangofbt_native_core::hooks::MobilePlatformGuard>> {
        if disable_hid {
            return None;
        }
        start(server).map(
            |worker| -> Box<dyn dangofbt_native_core::hooks::MobilePlatformGuard> {
                Box::new(IosPlatformGuard(worker))
            },
        )
    }
}

#[cfg(target_os = "ios")]
pub(crate) fn register_mobile_hooks() {
    let _ = dangofbt_native_core::hooks::register_mobile_hooks(Arc::new(IosMobileHooks));
}

#[cfg(target_os = "ios")]
pub(crate) fn start(server: &RunningServer) -> Option<Worker> {
    #[cfg(target_abi = "sim")]
    let enumerate = {
        if !fixture_enabled() {
            return None;
        }
        || Ok([Ok(simulator::Receiver::default())])
    };
    #[cfg(not(target_abi = "sim"))]
    let enumerate = driverkit::Services::matching;

    Worker::spawn(server, enumerate)
        .map_err(|err| {
            server
                .handle()
                .push_log(LogLevel::Warn, "iPad HID", err.to_string());
        })
        .ok()
}

impl Worker {
    fn spawn<C: UserClient, I: IntoIterator<Item = io::Result<C>>>(
        server: &RunningServer,
        enumerate: impl Fn() -> io::Result<I> + Send + 'static,
    ) -> io::Result<Self> {
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = Arc::clone(&stop);
        let reader = Reader {
            engine: server.handle(),
            receiver: HidReceiverLoop::new(server),
            // Direct trackers may legitimately stay silent.
            direct: HidReceiverLoop::new(server).with_empty_read_limit(None),
            stop: stopping,
        };
        let thread = thread::Builder::new()
            .name("dangofbt-ipad-hid".into())
            .spawn(move || {
                let mut last_error = None;
                while !reader.stopped() {
                    let error = enumerate()
                        .and_then(|clients| reader.run(clients))
                        .err()
                        .map(|e| e.to_string());
                    if error != last_error {
                        if let Some(message) = &error {
                            reader
                                .engine
                                .push_log(LogLevel::Warn, "iPad HID", message.as_str());
                        }
                        last_error = error;
                    }
                    if !reader.stopped() {
                        thread::park_timeout(Duration::from_secs(1));
                    }
                }
            })?;
        Ok(Self {
            stop,
            thread: Some(thread),
        })
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            thread.thread().unpark();
            let _ = thread.join();
        }
    }
}

struct Reader {
    engine: EngineHandle,
    receiver: HidReceiverLoop,
    direct: HidReceiverLoop,
    stop: Arc<AtomicBool>,
}

impl Reader {
    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    fn run<C: UserClient>(
        &self,
        clients: impl IntoIterator<Item = io::Result<C>>,
    ) -> io::Result<()> {
        let enabled = || {
            self.engine
                .persistent_snapshot()
                .settings()
                .trackers_over_hid()
        };
        let Some(device) = HidHandle::select(clients, enabled)? else {
            return Ok(());
        };
        if self.stopped() {
            return Ok(());
        }
        let direct = device.direct;
        let reader = if direct { &self.direct } else { &self.receiver };
        let mut checked = Instant::now();
        reader
            .run(device, || {
                if self.stopped() {
                    return true;
                }
                if direct && checked.elapsed() >= Duration::from_secs(1) {
                    checked = Instant::now();
                    return !enabled();
                }
                false
            })
            .map_err(io::Error::other)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
