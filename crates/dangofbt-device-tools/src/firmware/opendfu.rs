//! Nordic Secure DFU over USB CDC. The caller holds the device lease across all images.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use dangofbt_firmware_image::secure_dfu::{Image, parse_images};
use dangofbt_host_core::{DeviceActionError, FirmwareJobState};
use serialport::{SerialPort, SerialPortType};

use super::{board_catalog::OpenDfuTarget, invalid, progress, transport};
use protocol::{Error, Session};

mod protocol;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenDfuPort {
    path: String,
    identity: String,
    product: Option<String>,
    interface: Option<String>,
}

impl OpenDfuPort {
    pub fn identity(&self) -> &str {
        &self.identity
    }

    pub fn port_name(&self) -> &str {
        &self.path
    }
}

fn bootloader_name(interface: Option<&str>, product: Option<&str>) -> bool {
    const NAME: &[u8] = b"Open DFU Bootloader";
    interface.or(product).is_some_and(|description| {
        description
            .as_bytes()
            .windows(NAME.len())
            .any(|part| part.eq_ignore_ascii_case(NAME))
    })
}

#[cfg(target_os = "linux")]
fn usb_interface(path: &str) -> Option<(std::path::PathBuf, Option<String>)> {
    let tty = path
        .strip_prefix("/dev/")
        .filter(|name| !name.contains('/'))?;
    let device = std::path::Path::new("/sys/class/tty")
        .join(tty)
        .join("device")
        .canonicalize()
        .ok()?;
    for parent in device.ancestors().take(8) {
        if parent.join("idVendor").exists() {
            break;
        }
        if parent.join("bInterfaceNumber").is_file() {
            let description = std::fs::read_to_string(parent.join("interface"))
                .ok()
                .and_then(|mut name| {
                    name.truncate(name.trim_end().len());
                    (!name.is_empty()).then_some(name)
                });
            return Some((parent.parent()?.to_owned(), description));
        }
    }
    None
}

fn usb_identity(
    vid: u16,
    pid: u16,
    serial: Option<&str>,
    location: Option<&str>,
) -> Option<String> {
    let (kind, value) = match serial.map(str::trim).filter(|s| !s.is_empty()) {
        Some(serial) => ("serial", serial),
        None => ("location", location?),
    };
    Some(format!("usb:{vid:04x}:{pid:04x}:{kind}:{value}"))
}

fn unique_ports(mut ports: Vec<OpenDfuPort>) -> Vec<OpenDfuPort> {
    ports.sort_unstable_by(|a, b| a.identity.cmp(&b.identity));
    let mut iter = ports.into_iter().peekable();
    let mut unique = Vec::new();
    while let Some(port) = iter.next() {
        if iter
            .next_if(|other| other.identity == port.identity)
            .is_some()
        {
            while iter
                .next_if(|other| other.identity == port.identity)
                .is_some()
            {}
        } else {
            unique.push(port);
        }
    }
    unique
}

/// Classifies Open DFU bootloaders from an already-enumerated OS serial port scan.
pub(crate) fn discover_from_scanned(
    ports: &[serialport::SerialPortInfo],
    #[cfg_attr(not(any(windows, target_os = "macos")), allow(unused_variables))]
    interfaces: &[Option<String>],
) -> Vec<OpenDfuPort> {
    let mut indexed: Vec<(std::borrow::Cow<'_, str>, usize)> = ports
        .iter()
        .enumerate()
        .map(|(idx, port)| {
            #[cfg(windows)]
            let name = std::borrow::Cow::Owned(
                port.port_name
                    .trim_start_matches(r"\\.\")
                    .to_ascii_uppercase(),
            );
            #[cfg(not(windows))]
            let name = std::borrow::Cow::Borrowed(port.port_name.as_str());
            (name, idx)
        })
        .collect();
    indexed.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    let mut found = Vec::new();
    for group in indexed.chunk_by(|a, b| a.0 == b.0) {
        if group.len() != 1 {
            continue;
        }
        let (ref name, index) = group[0];
        let port = &ports[index];
        let SerialPortType::UsbPort(usb) = &port.port_type else {
            continue;
        };
        #[cfg(any(windows, target_os = "macos"))]
        let interface = interfaces.get(index).and_then(|s| s.as_deref());
        #[cfg(target_os = "linux")]
        let native = usb_interface(name);
        #[cfg(target_os = "linux")]
        let interface = native.as_ref().and_then(|(_, desc)| desc.as_deref());
        #[cfg(target_os = "linux")]
        let location = native.as_ref().and_then(|(path, _)| path.to_str());
        #[cfg(not(target_os = "linux"))]
        let location = None;
        #[cfg(target_os = "macos")]
        if name.starts_with("/dev/tty.") {
            // IOKit also exposes a dial-in alias for the same callout device.
            continue;
        }
        #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
        let interface = None;
        // Windows serialport reports a localized FriendlyName, not a USB product.
        let product = if cfg!(windows) {
            None
        } else {
            usb.product.as_deref()
        };
        if !bootloader_name(interface, product) {
            continue;
        }
        let Some(identity) = usb_identity(usb.vid, usb.pid, usb.serial_number.as_deref(), location)
        else {
            continue;
        };
        found.push(OpenDfuPort {
            path: name.as_ref().to_owned(),
            identity,
            product: product.map(str::to_owned),
            interface: interface.map(str::to_owned),
        });
    }
    unique_ports(found)
}

/// Enumerates bootloader descriptors without opening or probing serial ports.
/// Skips duplicate identities and devices without a serial or physical USB location.
pub fn discover() -> Result<Vec<OpenDfuPort>, DeviceActionError> {
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut ports = serialport::available_ports().map_err(transport)?;
    #[cfg(windows)]
    let interfaces = crate::windows_serial::resolve_usb_metadata(&mut ports);
    #[cfg(target_os = "macos")]
    let interfaces = crate::macos_serial::resolve_usb_interfaces(&ports);
    #[cfg(not(any(windows, target_os = "macos")))]
    let interfaces: Vec<Option<String>> = Vec::new();
    Ok(discover_from_scanned(&ports, &interfaces))
}

pub fn prepare(
    target: &OpenDfuTarget,
    name: &str,
    bytes: &[u8],
) -> Result<Vec<Image>, DeviceActionError> {
    parse_images(name, bytes, &target.options()).map_err(|error| invalid(String::from(error)))
}

fn open(port: &OpenDfuPort) -> serialport::Result<Box<dyn SerialPort>> {
    #[cfg(windows)]
    let mut serial =
        crate::windows_serial::open_preserving_lines(&port.path, 115_200, protocol::READ_TIMEOUT)?;
    #[cfg(not(windows))]
    let mut serial = serialport::new(&port.path, 115_200)
        .timeout(protocol::READ_TIMEOUT)
        .open()?;
    serial.write_data_terminal_ready(true)?;
    serial.write_request_to_send(true)?;
    serial.clear(serialport::ClearBuffer::Input)?;
    Ok(serial)
}

fn still_present(port: &OpenDfuPort, current: &[OpenDfuPort]) -> Result<bool, DeviceActionError> {
    match current.iter().find(|candidate| candidate.path == port.path) {
        Some(candidate) if candidate != port => Err(invalid(
            "Open DFU port identity changed; select the bootloader again",
        )),
        Some(_) => Ok(true),
        None => Ok(false),
    }
}

type SerialSession<'a> = Session<'a, Box<dyn SerialPort>>;

fn connect<'a>(
    port: &OpenDfuPort,
    reconnect: bool,
    cancel: &'a AtomicBool,
) -> Result<Option<SerialSession<'a>>, DeviceActionError> {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if cancel.load(Ordering::Acquire) {
            return Ok(None);
        }
        let error = if still_present(port, &discover()?)? {
            match open(port) {
                Ok(serial) => {
                    let mut session = Session::new(serial, cancel);
                    match session.connect() {
                        Ok(()) => return Ok(Some(session)),
                        Err(Error::Cancelled) => return Ok(None),
                        Err(error) => transport(error),
                    }
                }
                Err(error) => transport(error),
            }
        } else {
            transport("Selected Open DFU bootloader is not present")
        };
        // Only a system-image reboot can require a reconnect. Never retry an object write.
        if !reconnect || Instant::now() >= deadline {
            return Err(error);
        }
        std::thread::sleep(protocol::READ_TIMEOUT);
    }
}

pub fn upload(
    port: &OpenDfuPort,
    images: &[Image],
    cancel: &AtomicBool,
    report: &mut dyn FnMut(FirmwareJobState),
) -> Result<FirmwareJobState, DeviceActionError> {
    if images.is_empty() {
        return Err(invalid("No Open DFU image selected"));
    }
    let total = images.iter().map(|image| image.firmware().len()).sum();
    let mut written = 0;
    let mut state = FirmwareJobState::Complete;
    for (index, image) in images.iter().enumerate() {
        report(progress(written, total));
        let Some(mut session) = connect(port, index != 0, cancel)? else {
            return Ok(FirmwareJobState::Cancelled);
        };
        let result = session.init(image.init()).and_then(|()| {
            session.firmware(image.firmware(), |offset| {
                report(progress(written + offset, total));
                if written + offset == total {
                    report(FirmwareJobState::Activating);
                }
            })
        });
        match result {
            Ok(outcome) => state = outcome,
            Err(Error::Cancelled) => return Ok(FirmwareJobState::Cancelled),
            Err(error) => return Err(transport(error)),
        }
        written += image.firmware().len();
    }
    Ok(state)
}

#[cfg(test)]
mod tests {
    use super::{OpenDfuPort, bootloader_name, still_present, unique_ports, usb_identity};

    #[test]
    fn holyiot_stages_both_hex_names_on_one_wired_candidate() {
        let hub = crate::firmware::UnifiedFirmwareHub::new().unwrap();
        let mut inventory = hub.inventory.lock().unwrap();
        inventory.ports(
            hub.catalog(),
            &[OpenDfuPort {
                path: "COM10".into(),
                identity: "usb:holyiot".into(),
                product: Some("Open DFU Bootloader".into()),
                interface: None,
            }],
        );
        let candidates = inventory.snapshots();
        drop(inventory);
        assert_eq!(candidates.len(), 1);
        let candidate = &candidates[0];
        assert_eq!(candidate.board_id.as_deref(), Some("holyiot-21017"));
        let hex = b":03100000616263C7\n:00000001FF\n";
        for name in [
            "SlimeNRF_Holyiot_Dongle_Receiver.hex",
            "dangofbt-receiver-holyiot_21017.hex",
            "dangofbt-receiver-holyiot_21017-261230 (2).hex",
        ] {
            let staged = hub.stage_image(candidate, name, hex.to_vec()).unwrap();
            assert!(hub.discard_image(&staged));
        }
        for name in [
            "dangofbt-tracker-holyiot_21017.hex",
            "dangofbt-receiver-holyiot_21017.uf2",
            "dangofbt-receiver-foxdongle.hex",
            "SlimeNRF_nRF52840dk_Receiver.hex",
        ] {
            assert!(hub.stage_image(candidate, name, hex.to_vec()).is_err());
        }
    }

    #[test]
    fn holyiot_hex_is_never_relocated_and_secure_packages_must_match_the_init_packet() {
        let catalog = crate::firmware::BoardCatalog::load().unwrap();
        let target = &catalog.opendfu_targets[0];
        let images = super::prepare(
            target,
            &target.firmware,
            b":03100000616263C7\n:00000001FF\n",
        )
        .unwrap();
        assert_eq!(images[0].firmware(), b"abc");
        assert!(
            super::prepare(
                target,
                &target.firmware,
                b":03200000616263B7\n:00000001FF\n"
            )
            .is_err()
        );
        #[cfg(any(feature = "slimenrf", feature = "remote-firmware"))]
        {
            use std::io::{Cursor, Write};

            let package = |firmware: &[u8]| {
                let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
                let manifest =
                    br#"{"manifest":{"application":{"bin_file":"app.bin","dat_file":"app.dat"}}}"#;
                for (name, payload) in [
                    ("manifest.json", manifest.as_slice()),
                    ("app.bin", firmware),
                    ("app.dat", images[0].init()),
                ] {
                    zip.start_file(name, zip::write::SimpleFileOptions::default())
                        .unwrap();
                    zip.write_all(payload).unwrap();
                }
                zip.finish().unwrap().into_inner()
            };
            let verified = super::prepare(target, "app.zip", &package(b"abc")).unwrap();
            assert_eq!(verified[0].firmware(), b"abc");
            assert!(super::prepare(target, "app.zip", &package(b"abd")).is_err());
        }
    }

    #[test]
    fn serial_precedes_usb_location_and_missing_identity_is_excluded() {
        let key = |serial, location| usb_identity(0x1915, 0x521f, serial, location);
        assert_eq!(key(Some("abc"), Some("1-1")), key(Some("abc"), Some("1-2")));
        assert_ne!(key(None, Some("1-1")), key(None, Some("1-2")));
        assert_ne!(key(Some("1-1"), None), key(None, Some("1-1")));
        assert_eq!(key(Some("  "), None), None);
    }

    #[test]
    fn reconnect_never_follows_a_moved_device_or_opens_a_replacement() {
        let expected = OpenDfuPort {
            path: "COM10".into(),
            identity: "original".into(),
            product: Some("Open DFU Bootloader".into()),
            interface: None,
        };
        let moved = OpenDfuPort {
            path: "COM11".into(),
            ..expected.clone()
        };
        let replaced = OpenDfuPort {
            identity: "replacement".into(),
            ..expected.clone()
        };
        let changed = OpenDfuPort {
            interface: Some("Open DFU Bootloader".into()),
            ..expected.clone()
        };
        assert!(still_present(&expected, &[changed]).is_err());
        assert!(unique_ports(vec![expected.clone(), moved.clone()]).is_empty());
        assert!(!still_present(&expected, &[moved]).unwrap());
        assert!(still_present(&expected, &[replaced]).is_err());
        assert!(still_present(&expected, std::slice::from_ref(&expected)).unwrap());
    }

    #[test]
    fn interface_takes_precedence_over_product_and_port_names_are_not_evidence() {
        let product = Some("Nordic Open DFU Bootloader");
        assert!(bootloader_name(
            Some("OPEN DFU BOOTLOADER"),
            Some("USB Serial Device")
        ));
        assert!(bootloader_name(None, product));
        assert!(!bootloader_name(Some("SlimeNRF Raw Data CDC"), product));
        assert!(!bootloader_name(None, Some("USB Serial Device (COM10)")));
        assert!(!bootloader_name(None, None));
    }
}
