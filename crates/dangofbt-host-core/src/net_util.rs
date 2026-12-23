//! Shared socket, HTTP framing, timestamp, and JSON escaping helpers for host bridges.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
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
