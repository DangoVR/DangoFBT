//! Cross-platform `AF_UNIX` SolarXR `DangoFBTRpc` / `SlimeVRRpc` client transport.

use std::collections::VecDeque;
#[cfg(unix)]
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use dangofbt_protocol::ipc::{self, FrameDecoder};

use crate::RpcTransport;

/// Framing client connected to the host's `DangoFBTRpc` / `SlimeVRRpc` `AF_UNIX` endpoint.
#[derive(Debug)]
pub struct IpcClient {
    path: PathBuf,
    stream: Option<PlatformStream>,
    decoder: FrameDecoder,
    pending: VecDeque<Vec<u8>>,
    read_buf: [u8; 4096],
}

impl IpcClient {
    /// Connects to the `DangoFBTRpc` / `SlimeVRRpc` socket at `path`.
    pub fn connect(path: impl Into<PathBuf>) -> Result<Self, String> {
        let path = path.into();
        let stream = PlatformStream::connect(&path)?;
        Ok(Self {
            path,
            stream: Some(stream),
            decoder: FrameDecoder::new(),
            pending: VecDeque::new(),
            read_buf: [0u8; 4096],
        })
    }

    /// Creates a client without connecting immediately (will connect on `reconnect()`).
    #[must_use]
    pub fn disconnected(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            stream: None,
            decoder: FrameDecoder::new(),
            pending: VecDeque::new(),
            read_buf: [0u8; 4096],
        }
    }

    /// Returns the configured socket path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl RpcTransport for IpcClient {
    fn send_bundle(&mut self, payload: &[u8]) -> Result<(), String> {
        let Some(stream) = self.stream.as_mut() else {
            return Err("IPC client is not connected".to_string());
        };
        let mut framed = Vec::new();
        ipc::encode(payload, &mut framed).map_err(|e| format!("frame encode failed: {e:?}"))?;
        if let Err(err) = stream.write_all(&framed) {
            self.stream = None;
            return Err(format!("IPC write failed: {err}"));
        }
        Ok(())
    }

    fn recv_bundle(&mut self, timeout: Duration) -> Result<Option<Vec<u8>>, String> {
        if let Some(frame) = self.pending.pop_front() {
            return Ok(Some(frame));
        }
        let Some(stream) = self.stream.as_mut() else {
            return Err("IPC client is not connected".to_string());
        };
        stream
            .set_read_timeout(Some(timeout))
            .map_err(|e| format!("failed to set read timeout: {e}"))?;
        loop {
            match stream.read(&mut self.read_buf) {
                Ok(0) => {
                    self.stream = None;
                    return Ok(None);
                }
                Ok(n) => {
                    let pending = &mut self.pending;
                    self.decoder
                        .push(&self.read_buf[..n], |frame| {
                            pending.push_back(frame.to_vec());
                        })
                        .map_err(|e| format!("IPC frame decode failed: {e:?}"))?;
                    if let Some(frame) = self.pending.pop_front() {
                        return Ok(Some(frame));
                    }
                }
                Err(err)
                    if matches!(
                        err.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) =>
                {
                    return Ok(None);
                }
                Err(err) => {
                    self.stream = None;
                    return Err(format!("IPC read failed: {err}"));
                }
            }
        }
    }

    fn reconnect(&mut self) -> Result<(), String> {
        self.stream = None;
        self.decoder = FrameDecoder::new();
        self.pending.clear();
        let stream = PlatformStream::connect(&self.path)?;
        self.stream = Some(stream);
        Ok(())
    }

    fn drain_unsolicited(&mut self) -> Result<(), String> {
        self.pending.clear();
        let Some(stream) = self.stream.as_mut() else {
            return Err("IPC client is not connected".to_string());
        };
        stream
            .set_nonblocking(true)
            .map_err(|e| format!("failed to set nonblocking IPC mode: {e}"))?;
        let mut outcome = Ok(());
        loop {
            match stream.read(&mut self.read_buf) {
                Ok(0) => {
                    outcome = Err("IPC peer closed connection".to_string());
                    break;
                }
                Ok(n) => {
                    if let Err(e) = self.decoder.push(&self.read_buf[..n], |_| {}) {
                        outcome = Err(format!("IPC frame decode failed: {e:?}"));
                        break;
                    }
                }
                Err(err)
                    if matches!(
                        err.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) =>
                {
                    break;
                }
                Err(err) => {
                    outcome = Err(format!("IPC read failed: {err}"));
                    break;
                }
            }
        }
        let _ = stream.set_nonblocking(false);
        if outcome.is_err() {
            self.stream = None;
            self.decoder = FrameDecoder::new();
            self.pending.clear();
        }
        outcome
    }
}

#[cfg(unix)]
#[derive(Debug)]
struct PlatformStream(std::os::unix::net::UnixStream);

#[cfg(unix)]
impl PlatformStream {
    fn connect(path: &Path) -> Result<Self, String> {
        let stream = std::os::unix::net::UnixStream::connect(path)
            .map_err(|e| format!("failed to connect to {}: {e}", path.display()))?;
        Ok(Self(stream))
    }

    fn set_read_timeout(&self, timeout: Option<Duration>) -> std::io::Result<()> {
        self.0.set_read_timeout(timeout)
    }

    fn set_nonblocking(&self, nonblocking: bool) -> std::io::Result<()> {
        self.0.set_nonblocking(nonblocking)
    }

    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(buf)
    }

    fn write_all(&mut self, buf: &[u8]) -> std::io::Result<()> {
        self.0.write_all(buf)
    }
}

#[cfg(windows)]
#[derive(Debug)]
struct PlatformStream(windows_unix_socket::WinUnixStream);

#[cfg(windows)]
impl PlatformStream {
    fn connect(path: &Path) -> Result<Self, String> {
        windows_unix_socket::WinUnixStream::connect(path).map(Self)
    }

    fn set_read_timeout(&self, timeout: Option<Duration>) -> std::io::Result<()> {
        self.0.set_read_timeout(timeout)
    }

    fn set_nonblocking(&self, nonblocking: bool) -> std::io::Result<()> {
        self.0.set_nonblocking(nonblocking)
    }

    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(buf)
    }

    fn write_all(&mut self, buf: &[u8]) -> std::io::Result<()> {
        self.0.write_all(buf)
    }
}

#[cfg(windows)]
mod windows_unix_socket {
    use std::ffi::c_int;
    use std::path::Path;
    use std::sync::OnceLock;
    use std::time::Duration;

    const AF_UNIX: c_int = 1;
    const SOCK_STREAM: c_int = 1;
    const SOL_SOCKET: c_int = 0xffff;
    const SO_RCVTIMEO: c_int = 0x1006;
    const FIONBIO: c_int = 0x8004_667e_u32 as c_int;
    const WSAEWOULDBLOCK: c_int = 10035;
    const INVALID_SOCKET: usize = !0usize;
    const SOCKET_ERROR: c_int = -1;
    const UNIX_PATH_MAX: usize = 108;

    #[repr(C)]
    struct WsaData {
        data: [u8; 408],
    }

    #[repr(C)]
    struct SockAddrUn {
        sun_family: u16,
        sun_path: [u8; UNIX_PATH_MAX],
    }

    #[link(name = "ws2_32")]
    unsafe extern "system" {
        fn WSAStartup(version: u16, data: *mut WsaData) -> c_int;
        fn socket(af: c_int, kind: c_int, protocol: c_int) -> usize;
        fn connect(s: usize, name: *const SockAddrUn, namelen: c_int) -> c_int;
        fn recv(s: usize, buf: *mut u8, len: c_int, flags: c_int) -> c_int;
        fn send(s: usize, buf: *const u8, len: c_int, flags: c_int) -> c_int;
        fn setsockopt(
            s: usize,
            level: c_int,
            optname: c_int,
            optval: *const u8,
            optlen: c_int,
        ) -> c_int;
        fn ioctlsocket(s: usize, cmd: c_int, argp: *mut u32) -> c_int;
        fn closesocket(s: usize) -> c_int;
        fn WSAGetLastError() -> c_int;
    }

    fn ensure_wsa() -> Result<(), String> {
        static INIT: OnceLock<Result<(), c_int>> = OnceLock::new();
        match *INIT.get_or_init(|| {
            let mut data = WsaData { data: [0; 408] };
            // SAFETY: `WSAStartup` initializes Winsock 2.2 into the stack buffer.
            let rc = unsafe { WSAStartup(0x0202, &mut data) };
            if rc == 0 { Ok(()) } else { Err(rc) }
        }) {
            Ok(()) => Ok(()),
            Err(rc) => Err(format!("WSAStartup failed with code {rc}")),
        }
    }

    #[derive(Debug)]
    pub(super) struct WinUnixStream(usize);

    impl WinUnixStream {
        pub(super) fn connect(path: &Path) -> Result<Self, String> {
            ensure_wsa()?;
            let bytes = path.as_os_str().as_encoded_bytes();
            if bytes.len() >= UNIX_PATH_MAX {
                return Err(format!("AF_UNIX path too long: {}", path.display()));
            }
            let mut addr = SockAddrUn {
                sun_family: AF_UNIX as u16,
                sun_path: [0; UNIX_PATH_MAX],
            };
            addr.sun_path[..bytes.len()].copy_from_slice(bytes);
            // SAFETY: Creates a standard Winsock AF_UNIX stream socket.
            let sock = unsafe { socket(AF_UNIX, SOCK_STREAM, 0) };
            if sock == INVALID_SOCKET {
                return Err("failed to create AF_UNIX socket".to_string());
            }
            let stream = Self(sock);
            let len = (2 + bytes.len() + 1) as c_int;
            // SAFETY: `sock` is valid and `addr` is properly sized for `len` bytes.
            if unsafe { connect(stream.0, &addr, len) } == SOCKET_ERROR {
                // SAFETY: `WSAGetLastError` reads thread-local Winsock error state.
                let err = unsafe { WSAGetLastError() };
                return Err(format!(
                    "failed to connect to {} (WSA error {err})",
                    path.display()
                ));
            }
            Ok(stream)
        }

        pub(super) fn set_read_timeout(&self, timeout: Option<Duration>) -> std::io::Result<()> {
            let ms: u32 = timeout
                .map(|d| d.as_millis().min(u128::from(u32::MAX)) as u32)
                .unwrap_or(0);
            // SAFETY: `SO_RCVTIMEO` takes a `DWORD` millisecond timeout on Windows.
            let rc = unsafe {
                setsockopt(
                    self.0,
                    SOL_SOCKET,
                    SO_RCVTIMEO,
                    (&raw const ms).cast::<u8>(),
                    std::mem::size_of::<u32>() as c_int,
                )
            };
            if rc == SOCKET_ERROR {
                Err(std::io::Error::other("setsockopt SO_RCVTIMEO failed"))
            } else {
                Ok(())
            }
        }

        pub(super) fn set_nonblocking(&self, nonblocking: bool) -> std::io::Result<()> {
            let mut mode: u32 = u32::from(nonblocking);
            // SAFETY: `ioctlsocket(FIONBIO)` takes a valid `u_long` pointer on Windows x64.
            let rc = unsafe { ioctlsocket(self.0, FIONBIO, &raw mut mode) };
            if rc == SOCKET_ERROR {
                Err(std::io::Error::other("ioctlsocket FIONBIO failed"))
            } else {
                Ok(())
            }
        }

        pub(super) fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let cap = buf.len().min(c_int::MAX as usize) as c_int;
            // SAFETY: `buf` is valid for `cap` writable bytes.
            let n = unsafe { recv(self.0, buf.as_mut_ptr(), cap, 0) };
            if n == SOCKET_ERROR {
                // SAFETY: `WSAGetLastError` reads thread-local Winsock error state.
                let err = unsafe { WSAGetLastError() };
                if err == WSAEWOULDBLOCK {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::WouldBlock,
                        "WSAEWOULDBLOCK",
                    ));
                }
                if err == 10060 {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::TimedOut,
                        "WSAETIMEDOUT",
                    ));
                }
                return Err(std::io::Error::other(format!("recv failed (WSA {err})")));
            }
            Ok(n as usize)
        }

        pub(super) fn write_all(&mut self, mut buf: &[u8]) -> std::io::Result<()> {
            while !buf.is_empty() {
                let chunk = buf.len().min(c_int::MAX as usize) as c_int;
                // SAFETY: `buf` is valid for `chunk` readable bytes.
                let n = unsafe { send(self.0, buf.as_ptr(), chunk, 0) };
                if n <= 0 {
                    return Err(std::io::Error::other("send failed on AF_UNIX socket"));
                }
                buf = &buf[n as usize..];
            }
            Ok(())
        }
    }

    impl Drop for WinUnixStream {
        fn drop(&mut self) {
            // SAFETY: `self.0` is a valid Winsock handle owned by this struct.
            unsafe {
                closesocket(self.0);
            }
        }
    }
}
