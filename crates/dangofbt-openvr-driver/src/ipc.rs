//! Cross-platform `AF_UNIX` client for SolarXR desktop IPC (`DangoFBTRpc` / `SlimeVRRpc`) with length-prefixed framing.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use dangofbt_protocol::ipc::{self, FrameDecoder};
use dangofbt_protocol::{DESKTOP_IPC_SOCKET_NAME, SLIMEVR_COMPAT_IPC_SOCKET_NAME};

fn explicit_socket_dir() -> Option<PathBuf> {
    std::env::var_os("DANGOFBT_SOCKET_DIR")
        .filter(|v| !v.is_empty())
        .or_else(|| std::env::var_os("SLIMEVR_SOCKET_DIR").filter(|v| !v.is_empty()))
        .map(PathBuf::from)
}

/// Returns candidate desktop IPC socket paths in connection priority order
/// (primary `DangoFBTRpc` paths first, then compatibility `SlimeVRRpc` paths).
#[must_use]
pub fn candidate_socket_paths() -> Vec<PathBuf> {
    socket_paths(explicit_socket_dir().as_deref())
}

fn socket_paths(directory: Option<&Path>) -> Vec<PathBuf> {
    if let Some(dir) = directory {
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
        #[cfg(target_os = "linux")]
        if let Some(dir) = &data_home {
            push_unique(
                dir.join("dev.dangovr.DangoFBT")
                    .join(DESKTOP_IPC_SOCKET_NAME),
            );
        } else if let Some(home) = &home {
            push_unique(
                home.join(".local/share/dev.dangovr.DangoFBT")
                    .join(DESKTOP_IPC_SOCKET_NAME),
            );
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
        #[cfg(target_os = "linux")]
        if let Some(dir) = &data_home {
            push_unique(
                dir.join("dev.dangovr.DangoFBT")
                    .join(SLIMEVR_COMPAT_IPC_SOCKET_NAME),
            );
        } else if let Some(home) = &home {
            push_unique(
                home.join(".local/share/dev.dangovr.DangoFBT")
                    .join(SLIMEVR_COMPAT_IPC_SOCKET_NAME),
            );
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

/// Connected IPC endpoint identifier for diagnostics and logging.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ConnectedEndpoint {
    Path(PathBuf),
    #[cfg(target_os = "linux")]
    Abstract(String),
}

pub(crate) fn connect_any(
    override_path: Option<&Path>,
) -> Option<(IpcReader, IpcWriter, ConnectedEndpoint)> {
    if let Some(path) = override_path {
        let (reader, writer) = IpcReader::connect(path).ok()?;
        return Some((reader, writer, ConnectedEndpoint::Path(path.to_owned())));
    }
    let dir = explicit_socket_dir();
    #[cfg(target_os = "linux")]
    let abstract_addrs = if dir.is_none() {
        let uid = rustix::process::geteuid().as_raw();
        let mut addrs = Vec::with_capacity(2);
        if let Ok(addr) = ipc::abstract_socket_addr(uid) {
            addrs.push((format!("{DESKTOP_IPC_SOCKET_NAME}-{uid}"), addr));
        }
        if let Ok(addr) = ipc::compat_abstract_socket_addr() {
            addrs.push((SLIMEVR_COMPAT_IPC_SOCKET_NAME.to_owned(), addr));
        }
        addrs
    } else {
        Vec::new()
    };
    connect_candidates(
        socket_paths(dir.as_deref()),
        #[cfg(target_os = "linux")]
        abstract_addrs,
    )
}

fn connect_candidates(
    paths: Vec<PathBuf>,
    #[cfg(target_os = "linux")] mut abstract_addrs: Vec<(String, std::os::unix::net::SocketAddr)>,
) -> Option<(IpcReader, IpcWriter, ConnectedEndpoint)> {
    for path in paths {
        #[cfg(target_os = "linux")]
        if path.file_name() == Some(SLIMEVR_COMPAT_IPC_SOCKET_NAME.as_ref())
            && !abstract_addrs.is_empty()
        {
            for (name, addr) in std::mem::take(&mut abstract_addrs) {
                if let Ok(stream) = std::os::unix::net::UnixStream::connect_addr(&addr)
                    && rustix::net::sockopt::socket_peercred(&stream)
                        .is_ok_and(|cred| cred.uid == rustix::process::geteuid())
                    && let Ok((reader, writer)) = IpcReader::from_socket(PlatformSocket(stream))
                {
                    return Some((reader, writer, ConnectedEndpoint::Abstract(name)));
                }
            }
        }
        if let Ok((reader, writer)) = IpcReader::connect(&path) {
            return Some((reader, writer, ConnectedEndpoint::Path(path)));
        }
    }
    #[cfg(target_os = "linux")]
    for (name, addr) in abstract_addrs {
        if let Ok(stream) = std::os::unix::net::UnixStream::connect_addr(&addr)
            && rustix::net::sockopt::socket_peercred(&stream)
                .is_ok_and(|cred| cred.uid == rustix::process::geteuid())
            && let Ok((reader, writer)) = IpcReader::from_socket(PlatformSocket(stream))
        {
            return Some((reader, writer, ConnectedEndpoint::Abstract(name)));
        }
    }
    None
}

/// Shared write + shutdown handle for an active desktop IPC connection.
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

/// Active desktop IPC connection split into a reader and a cloneable writer.
#[derive(Debug)]
pub struct IpcReader {
    inner: Arc<PlatformSocket>,
    decoder: FrameDecoder,
    read_buf: [u8; 8192],
}

const IPC_READ_TIMEOUT: Duration = Duration::from_millis(50);
const IPC_WRITE_TIMEOUT: Duration = Duration::from_secs(1);

impl IpcReader {
    /// Connects to `path` and returns `(reader, writer)`.
    pub fn connect(path: &Path) -> Result<(Self, IpcWriter), String> {
        Self::from_socket(PlatformSocket::connect(path)?)
    }

    fn from_socket(socket: PlatformSocket) -> Result<(Self, IpcWriter), String> {
        let sock = Arc::new(socket);
        sock.set_read_timeout(Some(IPC_READ_TIMEOUT))
            .map_err(|err| format!("failed to configure IPC read timeout: {err}"))?;
        sock.set_write_timeout(Some(IPC_WRITE_TIMEOUT))
            .map_err(|err| format!("failed to configure IPC write timeout: {err}"))?;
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

    fn set_write_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        self.0.set_write_timeout(timeout)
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

    fn set_write_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        self.0.set_write_timeout(timeout)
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
    use std::ffi::{c_int, c_void};
    use std::io;
    use std::path::Path;
    use std::sync::OnceLock;
    use std::time::Duration;

    const AF_UNIX: c_int = 1;
    const SOCK_STREAM: c_int = 1;
    const SOL_SOCKET: c_int = 0xffff;
    const SO_SNDTIMEO: c_int = 0x1005;
    const SO_RCVTIMEO: c_int = 0x1006;
    const SD_BOTH: c_int = 2;
    const WSA_FLAG_OVERLAPPED: u32 = 0x01;
    const WSA_FLAG_NO_HANDLE_INHERIT: u32 = 0x80;
    const WSAETIMEDOUT: c_int = 10060;
    const INVALID_SOCKET: usize = !0usize;
    const SOCKET_ERROR: c_int = -1;
    const UNIX_PATH_MAX: usize = 108;

    #[repr(C)]
    struct WsaData {
        data: [u8; 408],
    }

    #[repr(C)]
    pub(super) struct SockAddrUn {
        sun_family: u16,
        sun_path: [u8; UNIX_PATH_MAX],
    }

    #[link(name = "ws2_32")]
    unsafe extern "system" {
        fn WSAStartup(version: u16, data: *mut WsaData) -> c_int;
        fn WSASocketW(
            af: c_int,
            kind: c_int,
            protocol: c_int,
            protocol_info: *const c_void,
            group: u32,
            flags: u32,
        ) -> usize;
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
        #[cfg(test)]
        fn getsockopt(
            s: usize,
            level: c_int,
            optname: c_int,
            optval: *mut u8,
            optlen: *mut c_int,
        ) -> c_int;
        fn shutdown(s: usize, how: c_int) -> c_int;
        fn closesocket(s: usize) -> c_int;
        fn WSAGetLastError() -> c_int;
    }

    #[cfg(test)]
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetHandleInformation(object: *mut c_void, flags: *mut u32) -> c_int;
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
            // SAFETY: Winsock is initialized; null `protocol_info` requests a non-inheritable AF_UNIX stream socket.
            let sock = unsafe {
                WSASocketW(
                    AF_UNIX,
                    SOCK_STREAM,
                    0,
                    std::ptr::null(),
                    0,
                    WSA_FLAG_OVERLAPPED | WSA_FLAG_NO_HANDLE_INHERIT,
                )
            };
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

        fn set_timeout_option(
            &self,
            optname: c_int,
            label: &str,
            timeout: Option<Duration>,
        ) -> io::Result<()> {
            let ms: u32 = match timeout {
                Some(d) => d.as_millis().clamp(1, u128::from(u32::MAX)) as u32,
                None => 0,
            };
            // SAFETY: `SO_RCVTIMEO` and `SO_SNDTIMEO` take a `DWORD` millisecond timeout on Windows.
            let rc = unsafe {
                setsockopt(
                    self.0,
                    SOL_SOCKET,
                    optname,
                    (&raw const ms).cast::<u8>(),
                    std::mem::size_of::<u32>() as c_int,
                )
            };
            if rc == SOCKET_ERROR {
                // SAFETY: `WSAGetLastError` reads thread-local Winsock error state.
                let err = unsafe { WSAGetLastError() };
                Err(io::Error::other(format!(
                    "setsockopt {label} failed (WSA {err})"
                )))
            } else {
                Ok(())
            }
        }

        pub(super) fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
            self.set_timeout_option(SO_RCVTIMEO, "SO_RCVTIMEO", timeout)
        }

        pub(super) fn set_write_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
            self.set_timeout_option(SO_SNDTIMEO, "SO_SNDTIMEO", timeout)
        }

        #[cfg(test)]
        pub(super) fn is_inheritable(&self) -> io::Result<bool> {
            const HANDLE_FLAG_INHERIT: u32 = 0x0000_0001;
            let mut flags = 0u32;
            // SAFETY: `self.0` is a live kernel socket handle owned by `self`.
            let ok = unsafe { GetHandleInformation(self.0 as *mut c_void, &mut flags) };
            if ok == 0 {
                Err(io::Error::last_os_error())
            } else {
                Ok((flags & HANDLE_FLAG_INHERIT) != 0)
            }
        }

        #[cfg(test)]
        pub(super) fn write_timeout_ms(&self) -> io::Result<u32> {
            let mut ms = 0u32;
            let mut len = std::mem::size_of::<u32>() as c_int;
            // SAFETY: `SO_SNDTIMEO` writes a `DWORD` millisecond timeout into `ms`.
            let rc = unsafe {
                getsockopt(
                    self.0,
                    SOL_SOCKET,
                    SO_SNDTIMEO,
                    (&raw mut ms).cast::<u8>(),
                    &mut len,
                )
            };
            if rc == SOCKET_ERROR {
                Err(io::Error::other("getsockopt SO_SNDTIMEO failed"))
            } else {
                Ok(ms)
            }
        }

        pub(super) fn read(&self, buf: &mut [u8]) -> io::Result<usize> {
            let cap = buf.len().min(c_int::MAX as usize) as c_int;
            // SAFETY: `buf` is valid for `cap` writable bytes.
            let n = unsafe { recv(self.0, buf.as_mut_ptr(), cap, 0) };
            if n == SOCKET_ERROR {
                // SAFETY: `WSAGetLastError` reads thread-local Winsock error state.
                let err = unsafe { WSAGetLastError() };
                if err == WSAETIMEDOUT {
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
                    // SAFETY: `WSAGetLastError` reads thread-local Winsock error state.
                    let err = unsafe { WSAGetLastError() };
                    if err == WSAETIMEDOUT {
                        return Err(io::Error::new(
                            io::ErrorKind::TimedOut,
                            "send timed out (WSAETIMEDOUT)",
                        ));
                    }
                    return Err(io::Error::other(format!(
                        "send failed on AF_UNIX socket (WSA {err})"
                    )));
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

    #[cfg(test)]
    pub(super) fn new_raw_socket_for_test(path: &Path) -> (usize, SockAddrUn, c_int) {
        ensure_wsa().expect("WSAStartup");
        let bytes = path.as_os_str().as_encoded_bytes();
        assert!(bytes.len() < UNIX_PATH_MAX);
        let mut addr = SockAddrUn {
            sun_family: AF_UNIX as u16,
            sun_path: [0; UNIX_PATH_MAX],
        };
        addr.sun_path[..bytes.len()].copy_from_slice(bytes);
        // SAFETY: Winsock is initialized and creates an AF_UNIX stream test listener socket.
        let sock = unsafe {
            WSASocketW(
                AF_UNIX,
                SOCK_STREAM,
                0,
                std::ptr::null(),
                0,
                WSA_FLAG_OVERLAPPED | WSA_FLAG_NO_HANDLE_INHERIT,
            )
        };
        assert_ne!(sock, INVALID_SOCKET, "WSASocketW failed");
        (sock, addr, (2 + bytes.len() + 1) as c_int)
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

    #[cfg(target_os = "linux")]
    #[test]
    fn abstract_ipc_follows_primary_files_and_precedes_compat_unless_overridden() {
        use std::io::{Read, Write};
        use std::os::linux::net::SocketAddrExt;
        use std::os::unix::net::{SocketAddr, UnixListener};

        let dir = std::env::temp_dir().join(format!("dango-driver-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let primary_name = format!("dango-driver-test-{}", std::process::id());
        let compat_name = format!("dango-driver-compat-test-{}", std::process::id());
        let addr = SocketAddr::from_abstract_name(&primary_name).unwrap();
        let compat_addr = SocketAddr::from_abstract_name(&compat_name).unwrap();
        let abstract_listener = UnixListener::bind_addr(&addr).unwrap();
        abstract_listener.set_nonblocking(true).unwrap();
        let compat_abstract_listener = UnixListener::bind_addr(&compat_addr).unwrap();
        compat_abstract_listener.set_nonblocking(true).unwrap();
        let primary = dir.join(DESKTOP_IPC_SOCKET_NAME);
        let compat = dir.join(SLIMEVR_COMPAT_IPC_SOCKET_NAME);
        let primary_listener = UnixListener::bind(&primary).unwrap();
        let compat_listener = UnixListener::bind(&compat).unwrap();
        let paths = || socket_paths(Some(&dir));
        let both_abstract = || {
            vec![
                (primary_name.clone(), addr.clone()),
                (compat_name.clone(), compat_addr.clone()),
            ]
        };

        let (_, _, selected) = connect_candidates(paths(), both_abstract()).unwrap();
        assert_eq!(selected, ConnectedEndpoint::Path(primary.clone()));
        drop(primary_listener);
        std::fs::remove_file(&primary).unwrap();
        assert!(connect_any(Some(&primary)).is_none());

        let (_, _, selected) = connect_candidates(paths(), Vec::new()).unwrap();
        assert_eq!(selected, ConnectedEndpoint::Path(compat.clone()));
        assert_eq!(
            abstract_listener.accept().unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );

        let (mut reader, writer, selected) = connect_candidates(paths(), both_abstract()).unwrap();
        assert_eq!(selected, ConnectedEndpoint::Abstract(primary_name.clone()));
        let (mut server, _) = abstract_listener.accept().unwrap();
        writer.send_bundle(b"abc").unwrap();
        let mut data = [0; 7];
        server.read_exact(&mut data).unwrap();
        assert_eq!(&data, b"\x07\0\0\0abc");
        server.write_all(b"\x07\0\0\0xyz").unwrap();
        let mut reply = Vec::new();
        reader
            .poll_frames(|frame| reply.extend_from_slice(frame))
            .unwrap();
        assert_eq!(reply, b"xyz");

        // When primary abstract fails, compat abstract precedes compat file socket.
        drop(abstract_listener);
        let (_, _, selected) = connect_candidates(paths(), both_abstract()).unwrap();
        assert_eq!(selected, ConnectedEndpoint::Abstract(compat_name));
        let _ = compat_abstract_listener.accept().unwrap();

        drop(compat_abstract_listener);
        drop(compat_listener);
        std::fs::remove_dir_all(dir).unwrap();
    }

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
        #[cfg(target_os = "linux")]
        assert!(
            paths
                .iter()
                .filter(|p| {
                    p.file_name().and_then(|n| n.to_str()) == Some(DESKTOP_IPC_SOCKET_NAME)
                })
                .all(|p| !p.to_string_lossy().contains("dev.slimevr.SlimeVR")),
            "Primary DangoFBTRpc paths must not use dev.slimevr.SlimeVR: {paths:?}"
        );
    }

    #[cfg(windows)]
    #[test]
    fn windows_client_socket_is_non_inheritable_and_has_write_timeout() {
        use std::ffi::c_int;

        #[link(name = "ws2_32")]
        unsafe extern "system" {
            fn bind(
                s: usize,
                name: *const windows_unix_socket::SockAddrUn,
                namelen: c_int,
            ) -> c_int;
            fn listen(s: usize, backlog: c_int) -> c_int;
            fn closesocket(s: usize) -> c_int;
        }

        struct TempDir(PathBuf);
        impl Drop for TempDir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }

        struct SocketGuard(usize);
        impl Drop for SocketGuard {
            fn drop(&mut self) {
                // SAFETY: `self.0` is a live Winsock handle exclusively owned by this guard.
                unsafe {
                    closesocket(self.0);
                }
            }
        }

        let dir = std::env::temp_dir().join(format!("dango-drv-win-ipc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let dir = TempDir(dir);
        let sock_path = dir.0.join("DangoFBTRpc");
        let (raw_listener, addr, len) = windows_unix_socket::new_raw_socket_for_test(&sock_path);
        let listener = SocketGuard(raw_listener);
        // SAFETY: `listener.0` is a live AF_UNIX socket and `addr` has initialized length `len`.
        assert_eq!(unsafe { bind(listener.0, &addr, len) }, 0, "bind failed");
        // SAFETY: `listener.0` is bound and live.
        assert_eq!(unsafe { listen(listener.0, 4) }, 0, "listen failed");

        let (reader, writer) = IpcReader::connect(&sock_path).expect("connect AF_UNIX");
        assert!(
            !reader.inner.0.is_inheritable().expect("query inherit flag"),
            "driver AF_UNIX client socket must not be inheritable"
        );
        let timeout_ms = reader
            .inner
            .0
            .write_timeout_ms()
            .expect("query SO_SNDTIMEO");
        assert_eq!(timeout_ms, IPC_WRITE_TIMEOUT.as_millis() as u32);
        writer.shutdown();
    }
}
