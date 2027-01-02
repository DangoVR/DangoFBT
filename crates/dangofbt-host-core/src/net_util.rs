//! Shared socket, HTTP framing, timestamp, and JSON escaping helpers for host bridges.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use dangofbt_domain::CaptureTime;

use crate::runtime::Control;

/// Maximum buffered HTTP/1.1 request header size accepted by [`HttpConnection::read_request`].
pub const MAX_HTTP_REQUEST: usize = 8192;
const REQUEST_DEADLINE: Duration = Duration::from_secs(2);
const TCP_POLL: Duration = Duration::from_millis(4);
const TCP_IO_TIMEOUT: Duration = Duration::from_millis(20);

/// Returns `true` for retryable non-blocking or timed-out socket errors.
#[must_use]
pub fn transient(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut | io::ErrorKind::Interrupted
    )
}

/// Escapes a UTF-8 string for embedding inside a JSON string literal.
#[must_use]
pub fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Converts a capture timestamp into a non-zero millisecond stamp (`0` is reserved for "never").
#[inline]
#[must_use]
pub fn stamp_ms(at: CaptureTime) -> u64 {
    (at.0.as_duration().as_millis() as u64).max(1)
}

/// Binds a non-blocking IPv4 TCP listener on loopback or all interfaces.
pub fn bind_tcp(port: u16, loopback_only: bool) -> io::Result<TcpListener> {
    let host = if loopback_only {
        Ipv4Addr::LOCALHOST
    } else {
        Ipv4Addr::UNSPECIFIED
    };
    let listener = TcpListener::bind((host, port))?;
    listener.set_nonblocking(true)?;
    Ok(listener)
}

/// Serves accepted TCP connections in a scoped thread pool until `control` stops or `poll` returns `false`.
pub fn serve_tcp(
    listener: TcpListener,
    control: &Control,
    mut poll: impl FnMut() -> bool,
    serve: impl Fn(HttpConnection<'_>) + Sync,
) -> io::Result<()> {
    let stopping = AtomicBool::new(false);
    thread::scope(|scope| {
        let serve = &serve;
        let stopping = &stopping;
        let result = loop {
            if control.is_stopping() || !poll() {
                break Ok(());
            }
            match listener.accept() {
                Ok((stream, _)) => {
                    if stream
                        .set_nonblocking(false)
                        .and_then(|()| stream.set_read_timeout(Some(TCP_IO_TIMEOUT)))
                        .and_then(|()| stream.set_write_timeout(Some(TCP_IO_TIMEOUT)))
                        .and_then(|()| stream.set_nodelay(true))
                        .is_err()
                    {
                        continue;
                    }
                    if let Err(error) = thread::Builder::new().spawn_scoped(scope, move || {
                        serve(HttpConnection {
                            stream: BufReader::new(stream),
                            control,
                            stopping,
                        });
                    }) {
                        break Err(error);
                    }
                }
                Err(error) if transient(&error) => thread::sleep(TCP_POLL),
                Err(error) => break Err(error),
            }
        };
        stopping.store(true, Ordering::Relaxed);
        result
    })
}

/// Buffered HTTP/WebSocket TCP connection that aborts I/O promptly on server shutdown.
#[derive(Debug)]
pub struct HttpConnection<'a> {
    stream: BufReader<TcpStream>,
    control: &'a Control,
    stopping: &'a AtomicBool,
}

impl HttpConnection<'_> {
    /// Returns `true` if either the server or listener scope is shutting down.
    #[must_use]
    pub fn is_stopping(&self) -> bool {
        self.control.is_stopping() || self.stopping.load(Ordering::Relaxed)
    }

    fn check_stopping(&self) -> io::Result<()> {
        if self.is_stopping() {
            return Err(io::Error::new(
                io::ErrorKind::ConnectionAborted,
                "server stopping",
            ));
        }
        Ok(())
    }

    /// Returns the local socket address of the underlying TCP stream.
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.stream.get_ref().local_addr()
    }

    /// Returns the remote peer socket address of the underlying TCP stream.
    pub fn peer_addr(&self) -> io::Result<SocketAddr> {
        self.stream.get_ref().peer_addr()
    }

    /// Reads one HTTP/1.1 header block terminated by `\r\n\r\n` within the request deadline.
    pub fn read_request<'a>(
        &mut self,
        request: &'a mut [u8; MAX_HTTP_REQUEST],
    ) -> io::Result<&'a str> {
        let deadline = Instant::now() + REQUEST_DEADLINE;
        let mut filled = 0;
        loop {
            self.check_stopping()?;
            if Instant::now() >= deadline {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "HTTP request timed out",
                ));
            }
            let data = match self.stream.fill_buf() {
                Ok([]) => return Err(io::ErrorKind::UnexpectedEof.into()),
                Ok(data) => data,
                Err(error) if transient(&error) => continue,
                Err(error) => return Err(error),
            };
            let len = data.len().min(request.len() - filled);
            for (i, &byte) in data[..len].iter().enumerate() {
                request[filled] = byte;
                filled += 1;
                if byte == b'\n' && request[..filled].ends_with(b"\r\n\r\n") {
                    self.stream.consume(i + 1);
                    return str::from_utf8(&request[..filled]).map_err(io::Error::other);
                }
            }
            self.stream.consume(len);
            if filled == request.len() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "HTTP header too large",
                ));
            }
        }
    }

    /// Reads the exact number of bytes required to fill `bytes`, retrying transient timeouts.
    pub fn read_exact(&mut self, mut bytes: &mut [u8]) -> io::Result<()> {
        while !bytes.is_empty() {
            self.check_stopping()?;
            match self.stream.read(bytes) {
                Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
                Ok(len) => bytes = &mut bytes[len..],
                Err(error) if transient(&error) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    /// Waits up to `timeout` for buffered or incoming bytes without consuming them.
    pub fn has_incoming(&mut self, timeout: Duration) -> io::Result<bool> {
        self.check_stopping()?;
        if !self.stream.buffer().is_empty() {
            return Ok(true);
        }
        let prev = self.stream.get_ref().read_timeout()?;
        self.stream.get_ref().set_read_timeout(Some(timeout))?;
        let result = match self.stream.fill_buf() {
            Ok([]) => Err(io::ErrorKind::UnexpectedEof.into()),
            Ok(_) => Ok(true),
            Err(error) if transient(&error) => Ok(false),
            Err(error) => Err(error),
        };
        let _ = self.stream.get_ref().set_read_timeout(prev);
        result
    }

    /// Writes all `bytes` to the underlying stream, retrying transient timeouts.
    pub fn write_all(&mut self, mut bytes: &[u8]) -> io::Result<()> {
        while !bytes.is_empty() {
            self.check_stopping()?;
            match self.stream.get_mut().write(bytes) {
                Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
                Ok(len) => bytes = &bytes[len..],
                Err(error) if transient(&error) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }
}

/// UDP socket wrapper for periodic receive loops with bounded receive timeouts.
///
/// On Windows, uses non-blocking mode paired with `WSAPoll` instead of `SO_RCVTIMEO` so
/// cancelling a timed-out synchronous receive IRP in `mswsock`/`afd.sys` cannot silently
/// drop a datagram arriving right at the timeout boundary.
#[derive(Debug)]
pub struct TimedUdpSocket {
    socket: UdpSocket,
    #[cfg(not(windows))]
    read_timeout: Option<Duration>,
}

impl TimedUdpSocket {
    /// Wraps an existing UDP socket for timed receives.
    pub fn new(socket: UdpSocket) -> io::Result<Self> {
        #[cfg(windows)]
        {
            socket.set_nonblocking(true)?;
            Ok(Self { socket })
        }
        #[cfg(not(windows))]
        {
            Ok(Self {
                socket,
                read_timeout: None,
            })
        }
    }

    /// Binds a UDP socket on `addr` and configures it for timed receives.
    pub fn bind(addr: impl ToSocketAddrs) -> io::Result<Self> {
        Self::new(UdpSocket::bind(addr)?)
    }

    /// Returns the local socket address.
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    /// Sends `buf` to `addr` on the underlying UDP socket.
    pub fn send_to(&self, buf: &[u8], addr: impl ToSocketAddrs) -> io::Result<usize> {
        self.socket.send_to(buf, addr)
    }

    /// Receives one datagram, waiting at most `timeout` before returning a transient timeout error.
    pub fn recv_from_timeout(
        &mut self,
        buf: &mut [u8],
        timeout: Duration,
    ) -> io::Result<(usize, SocketAddr)> {
        #[cfg(windows)]
        {
            windows_udp::recv_from_timeout(&self.socket, buf, timeout)
        }
        #[cfg(not(windows))]
        {
            let effective = timeout.max(Duration::from_micros(1));
            if self.read_timeout != Some(effective) {
                self.socket.set_read_timeout(Some(effective))?;
                self.read_timeout = Some(effective);
            }
            self.socket.recv_from(buf)
        }
    }
}

#[cfg(windows)]
mod windows_udp {
    use std::io;
    use std::net::{SocketAddr, UdpSocket};
    use std::os::windows::io::AsRawSocket;
    use std::time::{Duration, Instant};

    const POLLRDNORM: i16 = 0x0100;

    #[repr(C)]
    struct WsaPollFd {
        fd: usize,
        events: i16,
        revents: i16,
    }

    #[link(name = "ws2_32")]
    unsafe extern "system" {
        fn WSAPoll(fds: *mut WsaPollFd, nfds: u32, timeout: i32) -> i32;
        fn WSAGetLastError() -> i32;
    }

    pub(super) fn recv_from_timeout(
        socket: &UdpSocket,
        buf: &mut [u8],
        timeout: Duration,
    ) -> io::Result<(usize, SocketAddr)> {
        match socket.recv_from(buf) {
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            other => return other,
        }
        if timeout.is_zero() {
            return Err(io::Error::from(io::ErrorKind::TimedOut));
        }
        let deadline = Instant::now().checked_add(timeout);
        loop {
            let timeout_ms = match deadline {
                Some(deadline) => {
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if remaining.is_zero() {
                        return Err(io::Error::from(io::ErrorKind::TimedOut));
                    }
                    let whole_ms = remaining.as_millis();
                    let extra_ms = u128::from(remaining.subsec_nanos() % 1_000_000 != 0);
                    whole_ms.saturating_add(extra_ms).clamp(1, i32::MAX as u128) as i32
                }
                None => i32::MAX,
            };
            let mut pfd = WsaPollFd {
                fd: socket.as_raw_socket() as usize,
                events: POLLRDNORM,
                revents: 0,
            };
            // SAFETY: `socket` stays alive across the call and `pfd` is one initialized `WSAPOLLFD`.
            let rc = unsafe { WSAPoll(&mut pfd, 1, timeout_ms) };
            if rc < 0 {
                // SAFETY: `WSAGetLastError` reads the calling thread's last Winsock error code.
                let error = io::Error::from_raw_os_error(unsafe { WSAGetLastError() });
                if error.kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(error);
            }
            if rc == 0 {
                return Err(io::Error::from(io::ErrorKind::TimedOut));
            }
            match socket.recv_from(buf) {
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => continue,
                other => return other,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::net::{Ipv4Addr, UdpSocket};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::thread;
    use std::time::{Duration, Instant};

    use super::{TimedUdpSocket, transient};

    #[test]
    fn timed_udp_socket_times_out_when_idle() {
        let mut sock = TimedUdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let mut buf = [0u8; 64];
        let err = sock
            .recv_from_timeout(&mut buf, Duration::from_millis(5))
            .unwrap_err();
        assert!(transient(&err), "unexpected error: {err:?}");
    }

    #[test]
    fn timed_udp_socket_preserves_datagrams_across_timeout_boundaries() {
        let mut rx = TimedUdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let dst = rx.local_addr().unwrap();
        let tx = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();

        let total = 300usize;
        let received = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let rx_count = Arc::clone(&received);
        let rx_stop = Arc::clone(&stop);

        let reader = thread::spawn(move || {
            let mut buf = [0u8; 64];
            while !rx_stop.load(Ordering::Relaxed) {
                match rx.recv_from_timeout(&mut buf, Duration::from_millis(1)) {
                    Ok((len, _)) => {
                        assert_eq!(len, 64);
                        rx_count.fetch_add(1, Ordering::Relaxed);
                    }
                    Err(error) if transient(&error) => {}
                    Err(error) => panic!("unexpected recv error: {error:?}"),
                }
            }
        });

        let payload = [0x5Au8; 64];
        for i in 0..total {
            tx.send_to(&payload, dst).unwrap();
            let next = Instant::now() + Duration::from_micros(900 + (i as u64 % 250));
            while Instant::now() < next {
                std::hint::spin_loop();
            }
        }

        let drain_deadline = Instant::now() + Duration::from_secs(1);
        while received.load(Ordering::Relaxed) < total && Instant::now() < drain_deadline {
            thread::sleep(Duration::from_millis(5));
        }
        stop.store(true, Ordering::Relaxed);
        reader.join().unwrap();

        assert_eq!(received.load(Ordering::Relaxed), total);
    }
}
