//! 500 Hz zero-allocation, lock-free UDP loopback self-pipe waker for desktop IPC.

use std::io;
use std::net::{Ipv4Addr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};

/// Coalescing UDP loopback self-pipe waker used to notify the desktop IPC loop on pose updates.
#[derive(Debug)]
pub struct DesktopIpcWaker {
    socket: UdpSocket,
    active: AtomicBool,
    pending: AtomicBool,
}

impl DesktopIpcWaker {
    /// Creates a non-blocking loopback UDP socket connected to itself.
    pub fn new() -> io::Result<Self> {
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
        socket.connect(socket.local_addr()?)?;
        socket.set_nonblocking(true)?;
        Ok(Self {
            socket,
            active: AtomicBool::new(false),
            pending: AtomicBool::new(false),
        })
    }

    /// Enables or disables pose-driven wakes without touching the socket.
    pub fn set_active(&self, active: bool) {
        self.active.store(active, Ordering::Relaxed);
    }

    /// Wakes the IPC poll loop when an active driver client is subscribed to poses.
    pub fn wake_for_pose(&self) {
        if self.active.load(Ordering::Relaxed) {
            self.wake_force();
        }
    }

    /// Unconditionally coalesces and sends a single wake byte to the loopback socket.
    pub fn wake_force(&self) {
        if !self.pending.swap(true, Ordering::AcqRel) && self.socket.send(&[1]).is_err() {
            self.pending.store(false, Ordering::Release);
        }
    }

    /// Drains any pending wake byte and rearms the waker for the next producer.
    pub fn drain_and_rearm(&self) {
        // Only the first producer after rearming sends a datagram.
        let _ = self.socket.recv(&mut [0; 1]);
        self.pending.store(false, Ordering::SeqCst);
    }

    /// Returns the raw file descriptor for Unix `poll` loops.
    #[cfg(unix)]
    #[must_use]
    pub fn raw_fd(&self) -> std::os::fd::RawFd {
        use std::os::fd::AsRawFd;
        self.socket.as_raw_fd()
    }

    /// Returns the raw Windows socket handle for `WSAPoll` loops.
    #[cfg(windows)]
    #[must_use]
    pub fn raw_socket(&self) -> usize {
        use std::os::windows::io::AsRawSocket;
        self.socket.as_raw_socket() as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn pose_wakes_coalesce_until_rearmed_and_stop_wakes_when_inactive() {
        let waker = DesktopIpcWaker::new().unwrap();
        let mut buf = [0; 1];
        // A nonblocking loopback send can complete before the datagram arrives.
        let expect_wake = || {
            let deadline = Instant::now() + Duration::from_secs(1);
            loop {
                match waker.socket.recv(&mut [0; 1]) {
                    Ok(1) => break,
                    Err(e)
                        if e.kind() == io::ErrorKind::WouldBlock && Instant::now() < deadline =>
                    {
                        std::thread::sleep(Duration::from_millis(1));
                    }
                    result => panic!("expected one wake byte, got {result:?}"),
                }
            }
        };
        waker.wake_for_pose();
        assert_eq!(
            waker.socket.recv(&mut buf).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );

        waker.set_active(true);
        waker.wake_for_pose();
        waker.wake_for_pose();
        expect_wake();
        assert_eq!(
            waker.socket.recv(&mut buf).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
        waker.wake_for_pose();
        assert_eq!(
            waker.socket.recv(&mut buf).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );

        waker.drain_and_rearm();
        waker.wake_for_pose();
        expect_wake();
        waker.drain_and_rearm();
        waker.set_active(false);
        waker.wake_for_pose();
        assert_eq!(
            waker.socket.recv(&mut buf).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
        waker.wake_force();
        expect_wake();
    }
}
