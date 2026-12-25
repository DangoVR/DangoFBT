//! Linux sysfs USB interface description lookup for composite CDC-ACM devices.

#![forbid(unsafe_code)]

use std::fs::File;
use std::io::Read;
use std::path::Path;

use dangofbt_protocol::serial_ota::SerialDeviceKind;
use serialport::{SerialPortInfo, SerialPortType};

const MAX_ANCESTORS: usize = 8;
const MAX_ATTRIBUTE_BYTES: usize = 1024;

pub(crate) fn resolve_usb_interfaces(ports: &[SerialPortInfo]) -> Vec<Option<String>> {
    let tty_root = Path::new("/sys/class/tty");
    ports
        .iter()
        .map(|port| match &port.port_type {
            SerialPortType::UsbPort(usb)
                if SerialDeviceKind::from_usb_ids(usb.vid, usb.pid)
                    == SerialDeviceKind::SlimeNrfReceiver =>
            {
                interface_description_in(tty_root, &port.port_name)
            }
            _ => None,
        })
        .collect()
}

fn interface_description_in(tty_root: &Path, port: &str) -> Option<String> {
    let tty = port
        .strip_prefix("/dev/")
        .filter(|tty| !tty.is_empty() && !tty.contains('/') && *tty != "." && *tty != "..")?;
    let device = tty_root.join(tty).join("device").canonicalize().ok()?;
    for ancestor in device.ancestors().take(MAX_ANCESTORS) {
        if !ancestor.join("bInterfaceNumber").is_file() {
            if ancestor.join("idVendor").exists() {
                break;
            }
            continue;
        }
        let class = read_bounded_utf8(&ancestor.join("bInterfaceClass"))?;
        if u8::from_str_radix(class.trim(), 16).ok() != Some(0x02) {
            return None;
        }
        let description = read_bounded_utf8(&ancestor.join("interface"))?;
        let trimmed = description.trim();
        return (!trimmed.is_empty()).then(|| trimmed.to_owned());
    }
    None
}

fn read_bounded_utf8(path: &Path) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let mut bytes = [0u8; MAX_ATTRIBUTE_BYTES + 1];
    let mut length = 0;
    while length < bytes.len() {
        match file.read(&mut bytes[length..]) {
            Ok(0) => break,
            Ok(count) => length += count,
            Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => return None,
        }
    }
    if length > MAX_ATTRIBUTE_BYTES {
        return None;
    }
    let text = std::str::from_utf8(&bytes[..length]).ok()?;
    (!text.contains('\0')).then(|| text.to_owned())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::{MAX_ANCESTORS, interface_description_in};

    struct TempSysfs(PathBuf);

    impl TempSysfs {
        fn new(label: &str) -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "dangofbt-linux-serial-{}-{label}-{id}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempSysfs {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn fixture(label: &str) -> (TempSysfs, PathBuf, PathBuf) {
        use std::os::unix::fs::symlink;

        let root = TempSysfs::new(label);
        let tty = root.path().join("class/tty/ttyACM7");
        let interface = root.path().join("devices/usb/device/usb-function");
        let child = interface.join("tty/ttyACM7");
        fs::create_dir_all(&tty).unwrap();
        fs::create_dir_all(&child).unwrap();
        symlink(&child, tty.join("device")).unwrap();
        fs::write(interface.join("bInterfaceNumber"), "02\n").unwrap();
        fs::write(interface.join("bInterfaceClass"), "02\n").unwrap();
        let tty_root = root.path().join("class/tty");
        (root, tty_root, interface)
    }

    #[test]
    fn reads_cdc_control_interface_description_without_falling_back_to_product() {
        let (_root, tty_root, interface) = fixture("reads");
        let parent = interface.parent().unwrap();
        fs::write(parent.join("product"), "SlimeNRF Raw Data CDC\n").unwrap();
        fs::write(parent.join("interface"), "SlimeNRF Raw Data CDC\n").unwrap();
        fs::write(parent.join("idVendor"), "1209\n").unwrap();

        assert_eq!(interface_description_in(&tty_root, "/dev/ttyACM7"), None);

        fs::write(interface.join("interface"), " SlimeNRF Raw Data CDC \n").unwrap();
        assert_eq!(
            interface_description_in(&tty_root, "/dev/ttyACM7").as_deref(),
            Some("SlimeNRF Raw Data CDC")
        );

        fs::write(interface.join("bInterfaceClass"), "0a\n").unwrap();
        assert_eq!(interface_description_in(&tty_root, "/dev/ttyACM7"), None);
    }

    #[test]
    fn rejects_invalid_paths_oversized_attributes_and_deep_ancestry() {
        use std::os::unix::fs::symlink;

        let (root, tty_root, interface) = fixture("invalid");
        for bad_port in ["/dev/ttyACM8", "/dev/../ttyACM7", "ttyACM7", "/dev/."] {
            assert_eq!(interface_description_in(&tty_root, bad_port), None);
        }
        for bad_bytes in [
            vec![b'x'; super::MAX_ATTRIBUTE_BYTES + 1],
            vec![0xff],
            b"SlimeNRF Raw Data CDC\0".to_vec(),
            b"   \n".to_vec(),
        ] {
            fs::write(interface.join("interface"), bad_bytes).unwrap();
            assert_eq!(interface_description_in(&tty_root, "/dev/ttyACM7"), None);
        }

        fs::write(interface.join("interface"), "SlimeNRF Raw Data CDC\n").unwrap();
        let mut deep = interface.clone();
        for _ in 0..MAX_ANCESTORS {
            deep.push("child");
        }
        fs::create_dir_all(&deep).unwrap();
        let device = root.path().join("class/tty/ttyACM7/device");
        fs::remove_file(&device).unwrap();
        symlink(&deep, &device).unwrap();
        assert_eq!(interface_description_in(&tty_root, "/dev/ttyACM7"), None);
    }
}
