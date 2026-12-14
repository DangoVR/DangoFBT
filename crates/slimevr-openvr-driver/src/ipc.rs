//! Cross-platform `AF_UNIX` client for SolarXR desktop IPC (`DangoFBTRpc` / `SlimeVRRpc`) with length-prefixed framing.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use slimevr_protocol::ipc::{self, FrameDecoder};
use slimevr_protocol::{DESKTOP_IPC_SOCKET_NAME, SLIMEVR_COMPAT_IPC_SOCKET_NAME};

/// Returns candidate desktop IPC socket paths in connection priority order
/// (primary `DangoFBTRpc` paths first, then compatibility `SlimeVRRpc` paths).
#[must_use]
pub fn candidate_socket_paths() -> Vec<PathBuf> {
    if let Some(dir) = std::env::var_os("DANGOFBT_SOCKET_DIR")
        .filter(|v| !v.is_empty())
        .or_else(|| std::env::var_os("SLIMEVR_SOCKET_DIR").filter(|v| !v.is_empty()))
    {
        let dir = PathBuf::from(dir);
        return vec![
            dir.join(DESKTOP_IPC_SOCKET_NAME),
            dir.join(SLIMEVR_COMPAT_IPC_SOCKET_NAME),
        ];
    }

    let mut paths = Vec::new();
    let mut push_unique = |p: PathBuf| {
        if !paths.contains(&p) {
            paths.push(p);
        }
    };

    #[cfg(unix)]
    {
        let runtime = std::env::var_os("XDG_RUNTIME_DIR")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from);
        let home = std::env::var_os("HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from);
        let data_home = std::env::var_os("XDG_DATA_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from);
        let temp_dir = std::env::temp_dir();

        // Primary DangoFBTRpc socket locations.
        if let Some(runtime) = &runtime {
            push_unique(runtime.join(DESKTOP_IPC_SOCKET_NAME));
            #[cfg(target_os = "linux")]
            push_unique(
                runtime
                    .join("app/dev.dangovr.DangoFBT")
                    .join(DESKTOP_IPC_SOCKET_NAME),
            );
        }
        #[cfg(target_os = "linux")]
        if let Some(home) = &home {
            let steam = home.join(".var/app/com.valvesoftware.Steam");
            for config in [".config/openvr", "config/openvr"] {
                push_unique(steam.join(config).join(DESKTOP_IPC_SOCKET_NAME));
            }
        }
        push_unique(temp_dir.join(DESKTOP_IPC_SOCKET_NAME));

        // Compatibility SlimeVRRpc socket locations.
        if let Some(runtime) = &runtime {
            push_unique(runtime.join(SLIMEVR_COMPAT_IPC_SOCKET_NAME));
            #[cfg(target_os = "linux")]
            {
                push_unique(
                    runtime
                        .join("app/dev.dangovr.DangoFBT")
                        .join(SLIMEVR_COMPAT_IPC_SOCKET_NAME),
                );
                push_unique(
                    runtime
                        .join("app/io.slimevr_rust.SlimeVR")
                        .join(SLIMEVR_COMPAT_IPC_SOCKET_NAME),
                );
            }
        }
        #[cfg(target_os = "linux")]
        if let Some(home) = &home {
            let steam = home.join(".var/app/com.valvesoftware.Steam");
            for config in [".config/openvr", "config/openvr"] {
                push_unique(steam.join(config).join(SLIMEVR_COMPAT_IPC_SOCKET_NAME));
            }
        }
        if let Some(dir) = &data_home {
            push_unique(
                dir.join("dev.slimevr.SlimeVR")
                    .join(SLIMEVR_COMPAT_IPC_SOCKET_NAME),
            );
        } else if let Some(home) = &home {
            push_unique(
                home.join(".local")
                    .join("share")
                    .join("dev.slimevr.SlimeVR")
                    .join(SLIMEVR_COMPAT_IPC_SOCKET_NAME),
            );
        }
        push_unique(temp_dir.join(SLIMEVR_COMPAT_IPC_SOCKET_NAME));
    }

    #[cfg(windows)]
    {
        let system_temp = std::env::temp_dir();
        let temp = std::env::var_os("TEMP")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .filter(|dir| *dir != system_temp);
        let dirs: Vec<&Path> = temp
            .iter()
            .map(PathBuf::as_path)
            .chain(std::iter::once(system_temp.as_path()))
            .collect();

        // Primary DangoFBTRpc socket locations.
        for dir in &dirs {
            push_unique(dir.join(DESKTOP_IPC_SOCKET_NAME));
        }
        for dir in &dirs {
            push_unique(
                dir.join(ipc::WINDOWS_IPC_FALLBACK_DIR)
                    .join(DESKTOP_IPC_SOCKET_NAME),
            );
        }

        // Compatibility SlimeVRRpc socket locations.
        for dir in &dirs {
            push_unique(dir.join(SLIMEVR_COMPAT_IPC_SOCKET_NAME));
        }
        for dir in &dirs {
            push_unique(
                dir.join(ipc::WINDOWS_IPC_FALLBACK_DIR)
                    .join(SLIMEVR_COMPAT_IPC_SOCKET_NAME),
            );
        }
        for dir in &dirs {
            push_unique(
                dir.join(ipc::LEGACY_WINDOWS_IPC_FALLBACK_DIR)
                    .join(SLIMEVR_COMPAT_IPC_SOCKET_NAME),
            );
        }
    }

    paths
}

/// Shared write + shutdown handle for an active `SlimeVRRpc` connection.
#[derive(Debug, Clone)]
pub struct IpcWriter {
    inner: Arc<PlatformSocket>,
    write_lock: Arc<Mutex<()>>,
}

impl IpcWriter {
    /// Encodes and writes a length-prefixed SolarXR bundle.
    pub fn send_bundle(&self, payload: &[u8]) -> Result<(), String> {
        if payload.is_empty() {
            return Ok(());
        }
        let mut framed = Vec::with_capacity(payload.len() + 4);
        ipc::encode(payload, &mut framed).map_err(|e| format!("frame encode failed: {e:?}"))?;
        let _guard = self
            .write_lock
            .lock()
            .map_err(|_| "IPC write mutex poisoned".to_owned())?;
        self.inner
            .write_all(&framed)
            .map_err(|e| format!("IPC write failed: {e}"))
    }

    /// Shuts down both directions of the socket to unblock any pending read immediately.
    pub fn shutdown(&self) {
        self.inner.shutdown();
    }
}

/// Active `SlimeVRRpc` connection split into a reader and a cloneable writer.
#[derive(Debug)]
pub struct IpcReader {
    inner: Arc<PlatformSocket>,
    decoder: FrameDecoder,
    read_buf: [u8; 8192],
}

impl IpcReader {
    /// Connects to `path` and returns `(reader, writer)`.
    pub fn connect(path: &Path) -> Result<(Self, IpcWriter), String> {
        let sock = Arc::new(PlatformSocket::connect(path)?);
        let _ = sock.set_read_timeout(Some(Duration::from_millis(50)));
        let writer = IpcWriter {
            inner: Arc::clone(&sock),
            write_lock: Arc::new(Mutex::new(())),
        };
        let reader = Self {
            inner: sock,
            decoder: FrameDecoder::new(),
            read_buf: [0u8; 8192],
        };
        Ok((reader, writer))
    }

    /// Reads available bytes (up to the 50 ms socket timeout) and invokes `on_frame` for
    /// every complete SolarXR bundle. Returns `Ok(true)` on data/timeout, `Ok(false)` on EOF.
    pub fn poll_frames(&mut self, mut on_frame: impl FnMut(&[u8])) -> Result<bool, String> {
        match self.inner.read(&mut self.read_buf) {
            Ok(0) => Ok(false),
            Ok(n) => {
                self.decoder
                    .push(&self.read_buf[..n], |frame| on_frame(frame))
                    .map_err(|e| format!("IPC frame decode failed: {e:?}"))?;
                Ok(true)
            }
            Err(err)
                if matches!(
                    err.kind(),
                    io::ErrorKind::WouldBlock
                        | io::ErrorKind::TimedOut
                        | io::ErrorKind::Interrupted
                ) =>
            {
                Ok(true)
            }
            Err(err) => Err(format!("IPC read failed: {err}")),
        }
    }
}

#[cfg(unix)]
#[derive(Debug)]
struct PlatformSocket(std::os::unix::net::UnixStream);

#[cfg(unix)]
impl PlatformSocket {
    fn connect(path: &Path) -> Result<Self, String> {
        std::os::unix::net::UnixStream::connect(path)
            .map(Self)
            .map_err(|e| format!("connect {}: {e}", path.display()))
    }

    fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        self.0.set_read_timeout(timeout)
    }

    fn read(&self, buf: &mut [u8]) -> io::Result<usize> {
        use std::io::Read as _;
        (&self.0).read(buf)
    }

    fn write_all(&self, buf: &[u8]) -> io::Result<()> {
        use std::io::Write as _;
        (&self.0).write_all(buf)
    }

    fn shutdown(&self) {
        let _ = self.0.shutdown(std::net::Shutdown::Both);
    }
}

#[cfg(windows)]
#[derive(Debug)]
struct PlatformSocket(windows_unix_socket::WinUnixSocket);

#[cfg(windows)]
impl PlatformSocket {
    fn connect(path: &Path) -> Result<Self, String> {
        windows_unix_socket::WinUnixSocket::connect(path).map(Self)
    }

    fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        self.0.set_read_timeout(timeout)
    }

    fn read(&self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf)
    }

    fn write_all(&self, buf: &[u8]) -> io::Result<()> {
        self.0.write_all(buf)
    }

    fn shutdown(&self) {
        self.0.shutdown();
    }
}

#[cfg(windows)]
mod windows_unix_socket {
    use std::ffi::c_int;
    use std::io;
    use std::path::Path;
    use std::sync::OnceLock;
    use std::time::Duration;

    const AF_UNIX: c_int = 1;
    const SOCK_STREAM: c_int = 1;
    const SOL_SOCKET: c_int = 0xffff;
    const SO_RCVTIMEO: c_int = 0x1006;
    const SD_BOTH: c_int = 2;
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
        fn shutdown(s: usize, how: c_int) -> c_int;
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
    pub(super) struct WinUnixSocket(usize);

    impl WinUnixSocket {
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
                return Err("failed to create AF_UNIX socket".to_owned());
            }
            let stream = Self(sock);
            let len = (2 + bytes.len() + 1) as c_int;
            // SAFETY: `sock` is valid and `addr` is properly sized for `len` bytes.
            if unsafe { connect(stream.0, &addr, len) } == SOCKET_ERROR {
                // SAFETY: `WSAGetLastError` reads thread-local Winsock error state.
                let err = unsafe { WSAGetLastError() };
                return Err(format!("connect {} failed (WSA {err})", path.display()));
            }
            Ok(stream)
        }

        pub(super) fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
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
                Err(io::Error::other("setsockopt SO_RCVTIMEO failed"))
            } else {
                Ok(())
            }
        }

        pub(super) fn read(&self, buf: &mut [u8]) -> io::Result<usize> {
            let cap = buf.len().min(c_int::MAX as usize) as c_int;
            // SAFETY: `buf` is valid for `cap` writable bytes.
            let n = unsafe { recv(self.0, buf.as_mut_ptr(), cap, 0) };
            if n == SOCKET_ERROR {
                // SAFETY: `WSAGetLastError` reads thread-local Winsock error state.
                let err = unsafe { WSAGetLastError() };
                if err == 10060 {
                    return Err(io::Error::new(io::ErrorKind::TimedOut, "WSAETIMEDOUT"));
                }
                return Err(io::Error::other(format!("recv failed (WSA {err})")));
            }
            Ok(n as usize)
        }

        pub(super) fn write_all(&self, mut buf: &[u8]) -> io::Result<()> {
            while !buf.is_empty() {
                let chunk = buf.len().min(c_int::MAX as usize) as c_int;
                // SAFETY: `buf` is valid for `chunk` readable bytes.
                let n = unsafe { send(self.0, buf.as_ptr(), chunk, 0) };
                if n <= 0 {
                    return Err(io::Error::other("send failed on AF_UNIX socket"));
                }
                buf = &buf[n as usize..];
            }
            Ok(())
        }

        pub(super) fn shutdown(&self) {
            // SAFETY: `self.0` is an open Winsock handle; `shutdown` is safe from any thread.
            unsafe {
                shutdown(self.0, SD_BOTH);
            }
        }
    }

    impl Drop for WinUnixSocket {
        fn drop(&mut self) {
            // SAFETY: `self.0` is a valid Winsock handle owned by this struct.
            unsafe {
                closesocket(self.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidate_socket_paths_prioritize_dangofbt_before_slimevr_compat() {
        let paths = candidate_socket_paths();
        let primary_pos = paths
            .iter()
            .position(|p| p.file_name().and_then(|n| n.to_str()) == Some(DESKTOP_IPC_SOCKET_NAME))
            .expect("primary DangoFBTRpc path must be present");
        let compat_pos = paths
            .iter()
            .position(|p| {
                p.file_name().and_then(|n| n.to_str()) == Some(SLIMEVR_COMPAT_IPC_SOCKET_NAME)
            })
            .expect("compat SlimeVRRpc path must be present");
        assert!(
            primary_pos < compat_pos,
            "DangoFBTRpc must precede SlimeVRRpc: {paths:?}"
        );
    }
}
