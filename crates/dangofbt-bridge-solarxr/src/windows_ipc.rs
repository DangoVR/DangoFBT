//! Windows `AF_UNIX` desktop IPC listener, non-inheritable sockets, and client stream helper.

#![cfg(windows)]

use std::ffi::c_void;
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::mem::{MaybeUninit, offset_of, size_of};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::{AsRawHandle, RawHandle};
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use dangofbt_host_core::{Control, CoreHandle, IngressPort, transient};
use dangofbt_protocol::DESKTOP_IPC_SOCKET_NAME;
use dangofbt_protocol::ipc::{LEGACY_WINDOWS_IPC_FALLBACK_DIR, WINDOWS_IPC_FALLBACK_DIR};

use crate::ipc::{
    PollInterest, desktop_ipc_compat_socket_path, desktop_ipc_socket_path,
    has_explicit_socket_dir_env, is_ipc_compat_disabled, run_desktop_ipc,
};
use crate::solarxr_rpc::DriverRegistry;

const AF_UNIX: u16 = 1;
const SOCK_STREAM: i32 = 1;
const INVALID_SOCKET: usize = usize::MAX;
const FIONBIO: i32 = 0x8004_667e_u32 as i32;
const WSAEWOULDBLOCK: i32 = 10035;
const WSAEADDRINUSE: i32 = 10048;
const WSAECONNREFUSED: i32 = 10061;
const POLLIN: i16 = 0x0300;
const POLLOUT: i16 = 0x0010;
const SOL_SOCKET: i32 = 0xffff;
const SO_SNDTIMEO: i32 = 0x1005;
const SO_RCVTIMEO: i32 = 0x1006;
const FILE_READ_ATTRIBUTES: u32 = 0x80;
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
const FILE_ATTRIBUTE_TAG_INFO_CLASS: i32 = 9;
const IO_REPARSE_TAG_AF_UNIX: u32 = 0x8000_0023;
const INVALID_HANDLE_VALUE: RawHandle = ptr::without_provenance_mut(usize::MAX);
const WSA_FLAG_OVERLAPPED: u32 = 0x01;
const WSA_FLAG_NO_HANDLE_INHERIT: u32 = 0x80;
const HANDLE_FLAG_INHERIT: u32 = 0x0000_0001;

#[repr(C)]
struct SockAddrUn {
    sun_family: u16,
    sun_path: [u8; 108],
}

struct SocketAddress {
    raw: SockAddrUn,
    len: i32,
}

#[repr(C)]
struct WsaData {
    versions: [u16; 2],
    #[cfg(target_pointer_width = "32")]
    description_and_status: [u8; 257 + 129],
    max_sockets_and_datagram: [u16; 2],
    vendor_info: *mut u8,
    #[cfg(target_pointer_width = "64")]
    description_and_status: [u8; 257 + 129],
}

#[repr(C)]
#[derive(Default)]
struct FileAttributeTagInfo {
    attributes: u32,
    reparse_tag: u32,
}

#[repr(C)]
struct Win32FindDataW {
    file_attributes: u32,
    creation_time: [u32; 2],
    last_access_time: [u32; 2],
    last_write_time: [u32; 2],
    file_size_high: u32,
    file_size_low: u32,
    reserved0: u32,
    reserved1: u32,
    file_name: [u16; 260],
    alternate_file_name: [u16; 14],
}

impl Win32FindDataW {
    const fn zeroed() -> Self {
        Self {
            file_attributes: 0,
            creation_time: [0; 2],
            last_access_time: [0; 2],
            last_write_time: [0; 2],
            file_size_high: 0,
            file_size_low: 0,
            reserved0: 0,
            reserved1: 0,
            file_name: [0; 260],
            alternate_file_name: [0; 14],
        }
    }
}

const _: () = {
    assert!(size_of::<Win32FindDataW>() == 592);
    assert!(offset_of!(Win32FindDataW, file_attributes) == 0);
    assert!(offset_of!(Win32FindDataW, reserved0) == 36);
    assert!(offset_of!(Win32FindDataW, file_name) == 44);
    assert!(offset_of!(Win32FindDataW, alternate_file_name) == 564);
};

#[repr(C)]
struct WsaPollFd {
    fd: usize,
    events: i16,
    revents: i16,
}

#[link(name = "ws2_32")]
unsafe extern "system" {
    fn WSAStartup(requested_version: u16, data: *mut WsaData) -> i32;
    fn WSAGetLastError() -> i32;
    fn WSAPoll(fds: *mut WsaPollFd, nfds: u32, timeout: i32) -> i32;
    fn WSASocketW(
        af: i32,
        kind: i32,
        protocol: i32,
        protocol_info: *const c_void,
        group: u32,
        flags: u32,
    ) -> usize;
    fn bind(socket: usize, address: *const SockAddrUn, len: i32) -> i32;
    fn listen(socket: usize, backlog: i32) -> i32;
    fn accept(socket: usize, address: *mut SockAddrUn, len: *mut i32) -> usize;
    fn connect(socket: usize, address: *const SockAddrUn, len: i32) -> i32;
    fn recv(socket: usize, buf: *mut u8, len: i32, flags: i32) -> i32;
    fn send(socket: usize, buf: *const u8, len: i32, flags: i32) -> i32;
    fn closesocket(socket: usize) -> i32;
    fn ioctlsocket(socket: usize, command: i32, arg: *mut u32) -> i32;
    fn setsockopt(socket: usize, level: i32, option: i32, value: *const u32, len: i32) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn FindFirstFileW(file_name: *const u16, find_file_data: *mut Win32FindDataW) -> RawHandle;
    fn FindClose(find_file: RawHandle) -> i32;
    fn GetFileInformationByHandleEx(
        file: RawHandle,
        class: i32,
        info: *mut FileAttributeTagInfo,
        len: u32,
    ) -> i32;
    fn SetHandleInformation(object: RawHandle, mask: u32, flags: u32) -> i32;
    #[cfg(test)]
    fn GetHandleInformation(object: RawHandle, flags: *mut u32) -> i32;
}

impl SocketAddress {
    fn from_path(path: &Path) -> io::Result<Self> {
        let bytes = path
            .to_str()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "IPC path is not UTF-8"))?
            .as_bytes();
        let mut address = SockAddrUn {
            sun_family: AF_UNIX,
            sun_path: [0; 108],
        };
        if bytes.len() >= address.sun_path.len() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "IPC path exceeds 107 UTF-8 bytes",
            ));
        }
        if bytes.is_empty() || bytes.contains(&0) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "IPC path must be nonempty and contain no NUL bytes",
            ));
        }
        address.sun_path[..bytes.len()].copy_from_slice(bytes);
        let len = offset_of!(SockAddrUn, sun_path) + bytes.len() + 1;
        Ok(Self {
            raw: address,
            len: len as i32,
        })
    }
}

fn startup() -> io::Result<()> {
    // Keep a Winsock startup reference for the lifetime of the process.
    static WINSOCK: OnceLock<io::Result<()>> = OnceLock::new();
    WINSOCK
        .get_or_init(|| {
            let mut data = MaybeUninit::<WsaData>::uninit();
            // SAFETY: data provides writable, ABI-aligned storage for Winsock's WSADATA.
            let result = unsafe { WSAStartup(0x0202, data.as_mut_ptr()) };
            if result == 0 {
                Ok(())
            } else {
                Err(io::Error::from_raw_os_error(result))
            }
        })
        .as_ref()
        .copied()
        .map_err(|error| {
            io::Error::from_raw_os_error(
                error.raw_os_error().expect("stored WSAStartup error code"),
            )
        })
}

fn socket_error() -> io::Error {
    // SAFETY: WSAGetLastError reads the current thread's Winsock error and takes no pointers.
    let code = unsafe { WSAGetLastError() };
    if code == WSAEWOULDBLOCK {
        io::ErrorKind::WouldBlock.into()
    } else {
        io::Error::from_raw_os_error(code)
    }
}

fn socket_result(result: i32) -> io::Result<usize> {
    if result < 0 {
        Err(socket_error())
    } else {
        Ok(result as usize)
    }
}

#[derive(Debug)]
struct Socket {
    raw: usize,
}

impl Socket {
    fn new() -> io::Result<Self> {
        startup()?;
        // SAFETY: Winsock is initialized; null `protocol_info` requests the default AF_UNIX stream
        // provider with `WSA_FLAG_NO_HANDLE_INHERIT` so spawned children cannot hold IPC sockets.
        Self::from_result(unsafe {
            WSASocketW(
                i32::from(AF_UNIX),
                SOCK_STREAM,
                0,
                ptr::null(),
                0,
                WSA_FLAG_OVERLAPPED | WSA_FLAG_NO_HANDLE_INHERIT,
            )
        })
    }

    fn from_result(raw: usize) -> io::Result<Self> {
        if raw == INVALID_SOCKET {
            Err(socket_error())
        } else {
            Ok(Self { raw })
        }
    }

    fn bind(&self, address: &SocketAddress) -> io::Result<()> {
        // SAFETY: self owns a live socket, and the address includes its initialized length.
        socket_result(unsafe { bind(self.raw, &address.raw, address.len) }).map(|_| ())
    }

    fn connect(&self, address: &SocketAddress) -> io::Result<()> {
        // SAFETY: self owns a live socket, and the address includes its initialized length.
        socket_result(unsafe { connect(self.raw, &address.raw, address.len) }).map(|_| ())
    }

    fn listen(&self) -> io::Result<()> {
        // SAFETY: self owns the bound socket for the duration of this call.
        socket_result(unsafe { listen(self.raw, 128) }).map(|_| ())
    }

    fn accept(&self) -> io::Result<WinUnixStream> {
        // SAFETY: self owns a live listener; both null pointers omit the optional peer address.
        let socket =
            Self::from_result(unsafe { accept(self.raw, ptr::null_mut(), ptr::null_mut()) })?;
        socket.clear_inherit()?;
        socket.set_nonblocking()?;
        Ok(WinUnixStream { socket })
    }

    fn clear_inherit(&self) -> io::Result<()> {
        // SAFETY: `self.raw` is a live kernel socket handle owned by `self`.
        let ok = unsafe { SetHandleInformation(self.raw as RawHandle, HANDLE_FLAG_INHERIT, 0) };
        if ok == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    fn set_nonblocking(&self) -> io::Result<()> {
        let mut enable = 1_u32;
        // SAFETY: self owns a live socket, and FIONBIO takes a pointer to a Winsock u_long (u32).
        socket_result(unsafe { ioctlsocket(self.raw, FIONBIO, &mut enable) }).map(|_| ())
    }
}

impl Drop for Socket {
    fn drop(&mut self) {
        // SAFETY: this is the unique owner of the live socket returned by socket or accept.
        unsafe { closesocket(self.raw) };
    }
}

/// A connected Windows Unix-domain byte stream.
#[derive(Debug)]
pub struct WinUnixStream {
    socket: Socket,
}

impl WinUnixStream {
    /// Sets both the read and write timeout for this stream.
    ///
    /// # Errors
    ///
    /// Returns an error if Winsock rejects either timeout option.
    pub fn set_timeout(&self, timeout: Duration) -> io::Result<()> {
        let millis = timeout.as_millis().clamp(1, u128::from(u32::MAX)) as u32;
        for option in [SO_RCVTIMEO, SO_SNDTIMEO] {
            // SAFETY: self owns a live socket; both timeout options take a DWORD in milliseconds.
            socket_result(unsafe {
                setsockopt(
                    self.socket.raw,
                    SOL_SOCKET,
                    option,
                    &millis,
                    size_of::<u32>() as i32,
                )
            })?;
        }
        Ok(())
    }
}

impl Read for WinUnixStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let len = buf.len().min(i32::MAX as usize) as i32;
        // SAFETY: self owns a live socket, and buf is writable for at least len bytes.
        socket_result(unsafe { recv(self.socket.raw, buf.as_mut_ptr(), len, 0) })
    }
}

impl Write for WinUnixStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let len = buf.len().min(i32::MAX as usize) as i32;
        // SAFETY: self owns a live socket, and buf is readable for at least len bytes.
        socket_result(unsafe { send(self.socket.raw, buf.as_ptr(), len, 0) })
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Connects to the Windows Unix-domain socket at `path`.
///
/// # Errors
///
/// Returns an error for invalid socket paths or when Winsock cannot connect.
pub fn connect_desktop_ipc(path: &Path) -> io::Result<WinUnixStream> {
    connect_addr(&SocketAddress::from_path(path)?)
}

fn connect_addr(address: &SocketAddress) -> io::Result<WinUnixStream> {
    let socket = Socket::new()?;
    socket.connect(address)?;
    Ok(WinUnixStream { socket })
}

struct FindHandle(RawHandle);

impl Drop for FindHandle {
    fn drop(&mut self) {
        // SAFETY: `self.0` is a live search handle returned by `FindFirstFileW`.
        unsafe { FindClose(self.0) };
    }
}

fn encode_find_path(path: &Path) -> Option<Vec<u16>> {
    const VERBATIM_PREFIX: [u16; 4] = [b'\\' as u16, b'\\' as u16, b'?' as u16, b'\\' as u16];
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    if wide.is_empty() {
        return None;
    }
    let body = wide.strip_prefix(&VERBATIM_PREFIX).unwrap_or(&wide);
    if body.is_empty()
        || body
            .iter()
            .any(|&unit| unit == 0 || unit == u16::from(b'*') || unit == u16::from(b'?'))
    {
        return None;
    }
    wide.push(0);
    Some(wide)
}

fn is_socket_file_via_find(path: &Path) -> Option<bool> {
    let wide = encode_find_path(path)?;
    let mut data = Win32FindDataW::zeroed();
    // SAFETY: `wide` is NUL-terminated UTF-16 and `data` is writable `WIN32_FIND_DATAW` storage.
    let handle = unsafe { FindFirstFileW(wide.as_ptr(), &mut data) };
    if handle == INVALID_HANDLE_VALUE {
        return None;
    }
    let _guard = FindHandle(handle);
    Some(
        (data.file_attributes & FILE_ATTRIBUTE_REPARSE_POINT) != 0
            && data.reserved0 == IO_REPARSE_TAG_AF_UNIX,
    )
}

fn is_socket_file_via_handle(path: &Path) -> bool {
    // Open the reparse point itself, not whatever it might refer to.
    let Ok(file) = OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)
    else {
        return false;
    };
    let mut info = FileAttributeTagInfo::default();
    // SAFETY: `file` owns a live handle and `info` is writable `FILE_ATTRIBUTE_TAG_INFO` storage.
    let result = unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            FILE_ATTRIBUTE_TAG_INFO_CLASS,
            &mut info,
            size_of::<FileAttributeTagInfo>() as u32,
        )
    };
    result != 0
        && (info.attributes & FILE_ATTRIBUTE_REPARSE_POINT) != 0
        && info.reparse_tag == IO_REPARSE_TAG_AF_UNIX
}

fn is_socket_file(path: &Path) -> bool {
    is_socket_file_via_find(path).unwrap_or_else(|| is_socket_file_via_handle(path))
}

#[derive(Debug)]
struct SocketPath(PathBuf);

impl Drop for SocketPath {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

#[derive(Debug)]
struct BoundWinListener {
    // Close the listener before removing the reparse point.
    listener: Socket,
    path: SocketPath,
}

impl BoundWinListener {
    fn bind_path(path: PathBuf, fallback_dir: Option<&str>) -> io::Result<Self> {
        let address = SocketAddress::from_path(&path)?;
        let listener = Socket::new()?;
        let listener = match listener.bind(&address) {
            Ok(()) => listener,
            Err(error)
                if error.raw_os_error() == Some(WSAEADDRINUSE)
                    && connect_addr(&address)
                        .is_err_and(|error| error.raw_os_error() == Some(WSAECONNREFUSED)) =>
            {
                drop(listener);
                if !is_socket_file(&path) {
                    let Some(dir_name) = fallback_dir else {
                        return Err(error);
                    };
                    return Self::bind_fallback(&path, dir_name);
                }
                if let Err(remove_error) = fs::remove_file(&path)
                    && remove_error.kind() != io::ErrorKind::NotFound
                {
                    if let Some(dir_name) = fallback_dir {
                        return Self::bind_fallback(&path, dir_name);
                    }
                    return Err(remove_error);
                }
                let listener = Socket::new()?;
                listener.bind(&address)?;
                listener
            }
            Err(error) => return Err(error),
        };
        let bound = Self {
            listener,
            path: SocketPath(path),
        };
        bound.listener.listen()?;
        bound.listener.set_nonblocking()?;
        Ok(bound)
    }

    fn bind_fallback(primary: &Path, fallback_dir: &str) -> io::Result<Self> {
        let socket_name = primary
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(DESKTOP_IPC_SOCKET_NAME);
        let directory = primary.with_file_name(fallback_dir);
        fs::create_dir_all(&directory)
            .and_then(|()| Self::bind_path(directory.join(socket_name), None))
            .map_err(|error| {
                let path = directory.join(socket_name);
                io::Error::new(
                    error.kind(),
                    format!("fallback IPC endpoint {}: {error}", path.display()),
                )
            })
    }
}

/// Bound Windows `AF_UNIX` desktop IPC listeners.
#[derive(Debug)]
pub struct DesktopIpc {
    primary: BoundWinListener,
    compat: Option<BoundWinListener>,
    compat_error: Option<String>,
}

impl DesktopIpc {
    /// Binds the primary `DangoFBTRpc` socket and, unless disabled, the `SlimeVRRpc` compatibility socket.
    pub fn bind(directory: &Path) -> io::Result<Self> {
        let allow_fallback = !has_explicit_socket_dir_env();
        let primary_path = desktop_ipc_socket_path(directory);
        let compat_path =
            (!is_ipc_compat_disabled()).then(|| desktop_ipc_compat_socket_path(directory));
        Self::bind_paths(primary_path, compat_path, allow_fallback)
    }

    fn bind_paths(
        primary_path: PathBuf,
        compat_path: Option<PathBuf>,
        allow_fallback: bool,
    ) -> io::Result<Self> {
        let primary = BoundWinListener::bind_path(
            primary_path,
            allow_fallback.then_some(WINDOWS_IPC_FALLBACK_DIR),
        )?;
        let (compat, compat_error) = match compat_path {
            Some(path) if path != primary.path.0 => match BoundWinListener::bind_path(
                path,
                allow_fallback.then_some(LEGACY_WINDOWS_IPC_FALLBACK_DIR),
            ) {
                Ok(bound) => (Some(bound), None),
                Err(error) => (None, Some(error.to_string())),
            },
            _ => (None, None),
        };
        Ok(Self {
            primary,
            compat,
            compat_error,
        })
    }

    /// Returns the bound filesystem path of the primary IPC socket.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.primary.path.0
    }

    /// Returns the bound filesystem path of the SlimeVR compatibility socket, if active.
    #[must_use]
    pub fn compat_path(&self) -> Option<&Path> {
        self.compat.as_ref().map(|bound| bound.path.0.as_path())
    }

    /// Returns the bind error message if the SlimeVR compatibility socket could not be opened.
    #[must_use]
    pub fn compat_error(&self) -> Option<&str> {
        self.compat_error.as_deref()
    }

    /// Runs the desktop IPC accept and exchange loop until `control` signals shutdown.
    pub fn run(
        &self,
        control: &Control,
        engine: &CoreHandle,
        driver_ingress: IngressPort,
        driver_registry: Arc<DriverRegistry>,
    ) -> io::Result<()> {
        let mut socket_paths = Vec::with_capacity(2);
        socket_paths.push(self.primary.path.0.as_path());
        let mut listeners = Vec::with_capacity(2);
        listeners.push(&self.primary.listener);
        if let Some(compat) = &self.compat {
            socket_paths.push(compat.path.0.as_path());
            listeners.push(&compat.listener);
        }
        let mut fds = Vec::new();
        run_desktop_ipc(
            &socket_paths,
            control,
            engine,
            driver_ingress,
            driver_registry,
            || match self.primary.listener.accept() {
                Ok(stream) => Ok(stream),
                Err(error) if transient(&error) => {
                    if let Some(compat) = &self.compat {
                        match compat.listener.accept() {
                            Ok(stream) => Ok(stream),
                            Err(compat_err) if transient(&compat_err) => Err(compat_err),
                            Err(_) => Err(error),
                        }
                    } else {
                        Err(error)
                    }
                }
                Err(error) => Err(error),
            },
            |clients, interests, timeout| {
                poll_sockets(
                    &mut fds,
                    &listeners,
                    clients,
                    interests,
                    control.desktop_ipc_wake_socket(),
                    timeout,
                )
            },
        )
    }
}

fn poll_sockets(
    fds: &mut Vec<WsaPollFd>,
    listeners: &[&Socket],
    clients: &[&WinUnixStream],
    interests: &mut [PollInterest],
    wake_socket: Option<usize>,
    timeout: Option<Duration>,
) -> io::Result<(bool, bool)> {
    fds.clear();
    for listener in listeners {
        fds.push(WsaPollFd {
            fd: listener.raw,
            events: POLLIN,
            revents: 0,
        });
    }
    if let Some(fd) = wake_socket {
        fds.push(WsaPollFd {
            fd,
            events: POLLIN,
            revents: 0,
        });
    }
    for (client, interest) in clients.iter().zip(interests.iter()) {
        let mut events = 0;
        if interest.read {
            events |= POLLIN;
        }
        if interest.write {
            events |= POLLOUT;
        }
        fds.push(WsaPollFd {
            fd: client.socket.raw,
            events,
            revents: 0,
        });
    }
    let timeout_ms = match timeout {
        None => -1,
        Some(duration) if duration.is_zero() => 0,
        Some(duration) => duration.as_millis().clamp(1, i32::MAX as u128) as i32,
    };
    let nfds = u32::try_from(fds.len())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "too many IPC clients"))?;
    // SAFETY: all sockets remain live during WSAPoll, and fds has nfds initialized entries.
    let rc = unsafe { WSAPoll(fds.as_mut_ptr(), nfds, timeout_ms) };
    if rc < 0 {
        let error = socket_error();
        if error.kind() == io::ErrorKind::Interrupted {
            return Ok((false, false));
        }
        return Err(error);
    }
    let (listeners, rest) = fds.split_at(listeners.len());
    let (wake, clients) = rest.split_at(usize::from(wake_socket.is_some()));
    for (interest, fd) in interests.iter_mut().zip(clients) {
        interest.retain_ready(fd.revents, POLLIN, POLLOUT);
    }
    Ok((
        listeners.iter().any(|fd| fd.revents != 0),
        rc == 0 || wake.iter().any(|fd| fd.revents != 0),
    ))
}

#[cfg(test)]
mod tests {
    use super::{
        BoundWinListener, DESKTOP_IPC_SOCKET_NAME, DesktopIpc, Socket, SocketAddress,
        WINDOWS_IPC_FALLBACK_DIR, Win32FindDataW, connect_desktop_ipc, encode_find_path,
        is_socket_file, is_socket_file_via_find, is_socket_file_via_handle, poll_sockets,
    };
    use dangofbt_host_core::DesktopIpcWaker;
    use dangofbt_protocol::SLIMEVR_COMPAT_IPC_SOCKET_NAME;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::mpsc;
    use std::time::Duration;

    struct TempDir(PathBuf);

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn reclaims_only_stale_socket_files() {
        let directory = std::env::temp_dir().join(format!("svr-ipc-{}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        let directory = TempDir(directory);
        let path = directory.0.join("sock");

        fs::write(&path, b"normal file").unwrap();
        assert!(BoundWinListener::bind_path(path.clone(), None).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"normal file");
        fs::remove_file(&path).unwrap();

        let address = SocketAddress::from_path(&path).unwrap();
        let listener = Socket::new().unwrap();
        listener.bind(&address).unwrap();
        listener.listen().unwrap();
        drop(listener);
        assert!(
            fs::symlink_metadata(&path).is_ok(),
            "socket should remain after an unclean shutdown"
        );

        let ipc = DesktopIpc::bind_paths(path.clone(), None, true).unwrap();
        assert_eq!(ipc.path(), path);
        assert!(DesktopIpc::bind_paths(path.clone(), None, true).is_err());
        connect_desktop_ipc(&path).unwrap();
        drop(ipc);
        assert!(
            !path.exists(),
            "dropping the listener must remove the socket"
        );
    }

    #[test]
    fn blocked_default_uses_one_fallback_and_preserves_regular_files() {
        let directory = std::env::temp_dir().join(format!("svr-alt-{}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        let directory = TempDir(directory);
        let path = directory.0.join(DESKTOP_IPC_SOCKET_NAME);
        let compat = directory.0.join(SLIMEVR_COMPAT_IPC_SOCKET_NAME);
        let fallback = directory
            .0
            .join(WINDOWS_IPC_FALLBACK_DIR)
            .join(DESKTOP_IPC_SOCKET_NAME);
        fs::write(&path, b"normal file").unwrap();
        let bind = || DesktopIpc::bind_paths(path.clone(), Some(compat.clone()), true);
        let ipc = bind().unwrap();
        assert_eq!(ipc.path(), fallback);
        assert_eq!(ipc.compat_path(), Some(compat.as_path()));
        let occupied = || {
            let error = bind().expect_err("fallback already occupied");
            assert_eq!(error.kind(), std::io::ErrorKind::AddrInUse);
            assert!(error.to_string().contains(&fallback.display().to_string()));
        };
        occupied();
        connect_desktop_ipc(&fallback).unwrap();
        connect_desktop_ipc(&compat).unwrap();
        drop(ipc);
        assert!(!fallback.exists());
        assert!(!compat.exists());

        let stale = Socket::new().unwrap();
        stale
            .bind(&SocketAddress::from_path(&fallback).unwrap())
            .unwrap();
        stale.listen().unwrap();
        drop(stale);
        let recovered = bind().unwrap();
        assert_eq!(recovered.path(), fallback);
        drop(recovered);
        assert!(!fallback.exists());

        fs::write(&fallback, b"").unwrap();
        occupied();
        assert_eq!(fs::read(&fallback).unwrap(), b"");
        assert_eq!(fs::read(&path).unwrap(), b"normal file");
    }

    #[test]
    fn pose_wakes_a_blocked_windows_ipc_poll() {
        let directory = std::env::temp_dir().join(format!("svr-wake-{}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        let directory = TempDir(directory);
        let ipc = DesktopIpc::bind_paths(directory.0.join("sock"), None, false).unwrap();
        let waker = DesktopIpcWaker::new().unwrap();
        waker.set_active(true);
        std::thread::scope(|scope| {
            let (ready_tx, ready_rx) = mpsc::channel();
            let (done_tx, done_rx) = mpsc::channel();
            let listener = &ipc.primary.listener;
            let poll_waker = &waker;
            scope.spawn(move || {
                ready_tx.send(()).unwrap();
                let result = poll_sockets(
                    &mut Vec::new(),
                    &[listener],
                    &[],
                    &mut [],
                    Some(poll_waker.raw_socket()),
                    Some(Duration::from_secs(5)),
                );
                let _ = done_tx.send(result);
            });
            ready_rx.recv().unwrap();
            waker.wake_for_pose();
            let ready = done_rx
                .recv_timeout(Duration::from_secs(2))
                .expect("pose should wake IPC before its poll timeout")
                .unwrap();
            assert_eq!(ready, (false, true));
        });
    }

    #[test]
    fn child_hold_for_inherit_test() {
        use std::io::{Read as _, Write as _};

        if std::env::var_os("DANGOFBT_WINDOWS_IPC_INHERIT_CHILD").is_none() {
            return;
        }
        let mut stdout = std::io::stdout();
        writeln!(stdout, "DANGOFBT_CHILD_READY").unwrap();
        stdout.flush().unwrap();
        let mut buf = [0u8; 1];
        let _ = std::io::stdin().read(&mut buf);
    }

    #[test]
    fn sockets_are_non_inheritable_across_child_process_spawn() {
        use std::io::{BufRead as _, BufReader, Read as _};
        use std::os::windows::io::RawHandle;
        use std::process::{Command, Stdio};

        let is_inheritable = |raw: usize| -> bool {
            let mut flags = 0u32;
            // SAFETY: `raw` is a live socket handle owned by this test.
            let ok = unsafe { super::GetHandleInformation(raw as RawHandle, &mut flags) };
            assert_ne!(ok, 0, "GetHandleInformation failed");
            (flags & super::HANDLE_FLAG_INHERIT) != 0
        };

        let directory = std::env::temp_dir().join(format!("svr-noinh-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir(&directory).unwrap();
        let directory = TempDir(directory);
        let path = directory.0.join("sock");

        let ipc = DesktopIpc::bind_paths(path.clone(), None, false).unwrap();
        assert!(
            !is_inheritable(ipc.primary.listener.raw),
            "listener socket must not be inheritable"
        );

        let mut client = connect_desktop_ipc(&path).unwrap();
        assert!(
            !is_inheritable(client.socket.raw),
            "connected client socket must not be inheritable"
        );
        let server_stream = ipc.primary.listener.accept().unwrap();
        assert!(
            !is_inheritable(server_stream.socket.raw),
            "accepted server socket must not be inheritable"
        );

        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "windows_ipc::tests::child_hold_for_inherit_test",
                "--nocapture",
            ])
            .env("DANGOFBT_WINDOWS_IPC_INHERIT_CHILD", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut child_stdout = BufReader::new(child.stdout.take().unwrap());
        let child_stdin = child.stdin.take().unwrap();
        let mut line = String::new();
        let mut ready = false;
        while child_stdout.read_line(&mut line).unwrap() > 0 {
            if line.contains("DANGOFBT_CHILD_READY") {
                ready = true;
                break;
            }
            line.clear();
        }
        assert!(ready, "child process did not signal readiness");

        // Close server socket + listener while child is still alive; client must see EOF immediately.
        drop(server_stream);
        drop(ipc);

        client.set_timeout(Duration::from_millis(500)).unwrap();
        let mut buf = [0u8; 8];
        let n = client
            .read(&mut buf)
            .expect("peer should receive EOF while child is still running");
        assert_eq!(n, 0, "expected EOF on peer after server closed");

        drop(child_stdin);
        let status = child.wait().unwrap();
        assert!(status.success());
    }

    #[test]
    fn win32_find_data_layout_and_encode_find_path() {
        use std::ffi::OsString;
        use std::mem::{align_of, offset_of, size_of};
        use std::os::windows::ffi::{OsStrExt, OsStringExt};
        use std::path::Path;

        assert_eq!(size_of::<Win32FindDataW>(), 592);
        assert_eq!(align_of::<Win32FindDataW>(), 4);
        assert_eq!(offset_of!(Win32FindDataW, file_attributes), 0);
        assert_eq!(offset_of!(Win32FindDataW, reserved0), 36);
        assert_eq!(offset_of!(Win32FindDataW, file_name), 44);
        assert_eq!(offset_of!(Win32FindDataW, alternate_file_name), 564);

        assert_eq!(encode_find_path(Path::new("")), None);
        assert_eq!(encode_find_path(Path::new(r"\\?\")), None);
        assert_eq!(encode_find_path(Path::new(r"C:\Temp\Dango*")), None);
        assert_eq!(encode_find_path(Path::new(r"C:\Temp\Dango?")), None);
        assert_eq!(encode_find_path(Path::new(r"\\?\C:\Temp\Dango?")), None);
        let with_nul = OsString::from_wide(&[b'a' as u16, 0, b'b' as u16]);
        assert_eq!(encode_find_path(Path::new(&with_nul)), None);

        let normal = Path::new(r"C:\Users\ADMINI~1\AppData\Local\Temp\DangoFBTRpc");
        let expected_normal: Vec<u16> = normal
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        assert_eq!(encode_find_path(normal), Some(expected_normal));

        let verbatim = Path::new(r"\\?\C:\Users\ADMINI~1\AppData\Local\Temp\DangoFBTRpc");
        let expected_verbatim: Vec<u16> = verbatim
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        assert_eq!(encode_find_path(verbatim), Some(expected_verbatim));
    }

    #[test]
    fn is_socket_file_distinguishes_stale_sockets_from_regular_files_and_wildcards() {
        let directory = std::env::temp_dir().join(format!("svr-probe-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir(&directory).unwrap();
        let directory = TempDir(directory);

        let missing = directory.0.join("missing");
        assert_eq!(is_socket_file_via_find(&missing), None);
        assert!(!is_socket_file(&missing));

        let empty_file = directory.0.join("empty");
        fs::write(&empty_file, b"").unwrap();
        assert_eq!(is_socket_file_via_find(&empty_file), Some(false));
        assert!(!is_socket_file_via_handle(&empty_file));
        assert!(!is_socket_file(&empty_file));

        let regular_file = directory.0.join("regular");
        fs::write(&regular_file, b"normal file").unwrap();
        assert_eq!(is_socket_file_via_find(&regular_file), Some(false));
        assert!(!is_socket_file_via_handle(&regular_file));
        assert!(!is_socket_file(&regular_file));

        assert_eq!(is_socket_file_via_find(&directory.0), Some(false));
        assert!(!is_socket_file_via_handle(&directory.0));
        assert!(!is_socket_file(&directory.0));

        let stale_path = directory.0.join("stale_sock");
        let address = SocketAddress::from_path(&stale_path).unwrap();
        let listener = Socket::new().unwrap();
        listener.bind(&address).unwrap();
        listener.listen().unwrap();
        drop(listener);
        assert_eq!(is_socket_file_via_find(&stale_path), Some(true));
        assert!(is_socket_file(&stale_path));

        let star_wildcard = directory.0.join("stale_*");
        assert_eq!(is_socket_file_via_find(&star_wildcard), None);
        assert!(!is_socket_file(&star_wildcard));

        let qmark_wildcard = directory.0.join("stale_soc?");
        assert_eq!(is_socket_file_via_find(&qmark_wildcard), None);
        assert!(!is_socket_file(&qmark_wildcard));
    }
}
