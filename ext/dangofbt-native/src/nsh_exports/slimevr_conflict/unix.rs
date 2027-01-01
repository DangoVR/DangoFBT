use std::net::{Ipv4Addr, SocketAddrV4};
use std::time::{Duration, Instant};

use super::is_server_command;

pub(super) fn find_owner(endpoint: SocketAddrV4) -> Option<u32> {
    server_owner(endpoint, None)
}

pub(super) fn close_owner(endpoint: SocketAddrV4, pid: u32) -> Result<(), String> {
    unsafe extern "C" {
        safe fn kill(pid: i32, signal: i32) -> i32;
    }
    const SIGTERM: i32 = 15;
    const ESRCH: i32 = 3;
    if !(2..=i32::MAX as u32).contains(&pid) || server_owner(endpoint, Some(pid)).is_none() {
        return Ok(());
    }
    if kill(pid as i32, SIGTERM) != 0 {
        let error = std::io::Error::last_os_error();
        if error.raw_os_error() == Some(ESRCH) {
            return Ok(());
        }
        return Err(error.to_string());
    }
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        std::thread::sleep(Duration::from_millis(100));
        if server_owner(endpoint, Some(pid)).is_none() {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "SlimeVR Server (PID {pid}) did not release UDP {endpoint}"
            ));
        }
    }
}

fn overlaps(endpoint: SocketAddrV4, local: Ipv4Addr) -> bool {
    endpoint.ip().is_unspecified() || local.is_unspecified() || *endpoint.ip() == local
}

#[cfg(target_os = "linux")]
fn socket_inode(row: &str, endpoint: SocketAddrV4) -> Option<u64> {
    let mut fields = row.split_ascii_whitespace();
    let (address, port) = fields.nth(1)?.split_once(':')?;
    if u16::from_str_radix(port, 16).ok()? != endpoint.port() {
        return None;
    }
    // procfs prints each 32-bit address word in host byte order, including IPv4-mapped IPv6.
    let word = |s| u32::from_str_radix(s, 16).ok().map(u32::to_ne_bytes);
    let local = match address.len() {
        8 => Ipv4Addr::from(word(address)?),
        32 if address == "00000000000000000000000000000000" => Ipv4Addr::UNSPECIFIED,
        32 if address.starts_with("0000000000000000")
            && word(address.get(16..24)?)? == [0, 0, 255, 255] =>
        {
            Ipv4Addr::from(word(address.get(24..)?)?)
        }
        _ => return None,
    };
    overlaps(endpoint, local).then_some(())?;
    fields.nth(7)?.parse().ok()
}

#[cfg(target_os = "linux")]
fn server_owner(endpoint: SocketAddrV4, only: Option<u32>) -> Option<u32> {
    use std::fs;
    use std::os::unix::fs::{FileTypeExt, MetadataExt};

    let mut inodes = Vec::new();
    for path in ["/proc/net/udp", "/proc/net/udp6"] {
        if let Ok(table) = fs::read_to_string(path) {
            inodes.extend(table.lines().filter_map(|row| socket_inode(row, endpoint)));
        }
    }
    if inodes.is_empty() {
        return None;
    }
    let check = |pid: u32| {
        let dir = std::path::PathBuf::from(format!("/proc/{pid}"));
        let owns_socket = fs::read_dir(dir.join("fd")).ok()?.flatten().any(|fd| {
            fs::metadata(fd.path())
                .is_ok_and(|m| m.file_type().is_socket() && inodes.contains(&m.ino()))
        });
        if !owns_socket {
            return None;
        }
        let image = fs::read_link(dir.join("exe")).ok()?;
        let args = fs::read_to_string(dir.join("cmdline")).ok()?;
        is_server_command(image.to_str()?, args.split_terminator('\0').skip(1)).then_some(pid)
    };
    if let Some(pid) = only {
        return check(pid);
    }
    fs::read_dir("/proc")
        .ok()?
        .flatten()
        .filter_map(|entry| entry.file_name().to_str()?.parse().ok())
        .find_map(check)
}

#[cfg(target_os = "macos")]
fn server_owner(endpoint: SocketAddrV4, only: Option<u32>) -> Option<u32> {
    let mut command = std::process::Command::new("/usr/sbin/lsof");
    if let Some(pid) = only {
        command.args(["-a", "-p", &pid.to_string()]);
    }
    let output = command
        .args(["-nP", "-Fpn", &format!("-iUDP:{}", endpoint.port())])
        .output()
        .ok()?;
    let mut current = None;
    for line in std::str::from_utf8(&output.stdout).ok()?.lines() {
        if let Some(id) = line.strip_prefix('p') {
            current = id
                .parse::<u32>()
                .ok()
                .filter(|pid| only.is_none_or(|p| p == *pid));
        } else if let Some(pid) = current
            && let Some(name) = line.strip_prefix('n')
            && matches_local(name, endpoint)
            && mac_server(pid) == Some(true)
        {
            return Some(pid);
        }
    }
    None
}

#[cfg(any(target_os = "macos", test))]
fn matches_local(name: &str, endpoint: SocketAddrV4) -> bool {
    let local = name.split("->").next().unwrap_or_default();
    if let Some(port) = local.strip_prefix("*:") {
        return port.parse() == Ok(endpoint.port());
    }
    local.parse::<std::net::SocketAddr>().is_ok_and(|addr| {
        addr.port() == endpoint.port()
            && match addr.ip().to_canonical() {
                std::net::IpAddr::V4(ip) => overlaps(endpoint, ip),
                std::net::IpAddr::V6(ip) => ip.is_unspecified(),
            }
    })
}

#[cfg(target_os = "macos")]
fn mac_server(pid: u32) -> Option<bool> {
    use std::ffi::c_void;
    use std::ptr::null_mut;

    unsafe extern "C" {
        unsafe fn sysctl(
            name: *mut i32,
            count: u32,
            old: *mut c_void,
            len: *mut usize,
            new: *mut c_void,
            new_len: usize,
        ) -> i32;
    }
    const CTL_KERN: i32 = 1;
    const KERN_PROCARGS2: i32 = 49;
    let mut mib = [CTL_KERN, KERN_PROCARGS2, i32::try_from(pid).ok()?];
    let mut len = 0;
    // SAFETY: The three-word MIB and size are live; null output queries the required capacity.
    if unsafe { sysctl(mib.as_mut_ptr(), 3, null_mut(), &mut len, null_mut(), 0) } != 0 {
        return None;
    }
    let mut buf = vec![0u8; len];
    // SAFETY: buf has len writable bytes and the kernel receives no new value.
    if unsafe {
        sysctl(
            mib.as_mut_ptr(),
            3,
            buf.as_mut_ptr().cast(),
            &mut len,
            null_mut(),
            0,
        )
    } != 0
    {
        return None;
    }
    mac_command(buf.get(..len)?)
}

#[cfg(any(target_os = "macos", test))]
fn mac_command(buf: &[u8]) -> Option<bool> {
    // KERN_PROCARGS2 preserves spaces in paths and puts the environment after argv.
    let (argc, rest) = buf.split_first_chunk::<4>()?;
    let argc = u32::from_ne_bytes(*argc) as usize;
    let end = rest.iter().position(|&b| b == 0)?;
    let image = std::str::from_utf8(&rest[..end]).ok()?;
    let padded = &rest[end..];
    let argv = &padded[padded.iter().position(|&b| b != 0)?..];
    let args = argv.split(|&b| b == 0).take(argc).skip(1);
    Some(is_server_command(image, args.map(String::from_utf8_lossy)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(all(target_os = "linux", target_endian = "little"))]
    #[test]
    fn procfs_matches_only_overlapping_local_udp_sockets() {
        let endpoint = SocketAddrV4::new(Ipv4Addr::LOCALHOST, 6969);
        let inode = |local: &str| {
            let row = format!("42: {local} 00000000:1B39 07 0:0 00:0 0 1000 0 8123 2");
            socket_inode(&row, endpoint)
        };
        assert_eq!(inode("0100007F:1B39"), Some(8123));
        assert_eq!(inode("00000000000000000000000000000000:1B39"), Some(8123));
        assert_eq!(inode("0000000000000000FFFF00000100007F:1B39"), Some(8123));
        assert_eq!(inode("00000000000000000000000001000000:1B39"), None);
        assert_eq!(inode("0200007F:1B39"), None);
        assert_eq!(inode("0100007F:1B38"), None);
    }

    #[test]
    fn mac_local_address_and_argument_boundaries() {
        let endpoint = SocketAddrV4::new(Ipv4Addr::LOCALHOST, 6969);
        assert!(matches_local("*:6969", endpoint));
        assert!(!matches_local("127.0.0.1:1234->127.0.0.1:6969", endpoint));
        let mut data = 3u32.to_ne_bytes().to_vec();
        data.extend_from_slice(
            b"/bin/java\0\0java\0-jar\0/Applications/SlimeVR Server/slimevr.jar\0",
        );
        assert_eq!(mac_command(&data), Some(true));
        data[..4].copy_from_slice(&1u32.to_ne_bytes());
        assert_eq!(mac_command(&data), Some(false));
    }
}
