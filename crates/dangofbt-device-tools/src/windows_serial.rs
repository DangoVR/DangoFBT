//! Passive COM device discovery and line-preserving serial access.

use std::borrow::Cow;
use std::collections::BTreeMap;
#[cfg(windows)]
use std::fs::OpenOptions;
#[cfg(windows)]
use std::os::windows::fs::OpenOptionsExt;
#[cfg(windows)]
use std::os::windows::io::{FromRawHandle, IntoRawHandle};
#[cfg(windows)]
use std::ptr::{null, null_mut};
#[cfg(windows)]
use std::time::Duration;

#[cfg(windows)]
use serialport::{COMPort, DataBits, Parity, SerialPort, SerialPortInfo, SerialPortType, StopBits};
#[cfg(windows)]
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    DICS_FLAG_GLOBAL, DIGCF_PRESENT, DIREG_DEV, GUID_DEVCLASS_PORTS, HDEVINFO, SP_DEVINFO_DATA,
    SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo, SetupDiGetClassDevsW,
    SetupDiGetDevicePropertyW, SetupDiOpenDevRegKey,
};
#[cfg(windows)]
use windows_sys::Win32::Devices::Properties::{
    DEVPKEY_Device_BusReportedDeviceDesc, DEVPROP_TYPE_STRING,
};
#[cfg(windows)]
use windows_sys::Win32::Foundation::{ERROR_SUCCESS, INVALID_HANDLE_VALUE};
#[cfg(windows)]
use windows_sys::Win32::System::Registry::{
    HKEY, KEY_QUERY_VALUE, RRF_RT_REG_SZ, RegCloseKey, RegGetValueW,
};
#[cfg(windows)]
use windows_sys::core::{GUID, w};

#[cfg(windows)]
const STRING_CAPACITY: usize = 512;

#[derive(Debug, Clone, PartialEq, Eq)]
enum BusDescription {
    Value(String),
    Unavailable,
    Ambiguous,
}

#[derive(Debug, Default)]
struct PortBusDescriptions(BTreeMap<String, BusDescription>);

impl PortBusDescriptions {
    fn record(&mut self, port: &str, description: Option<String>) {
        let Some(key) = canonical_com_port(port) else {
            return;
        };
        self.0
            .entry(key.into_owned())
            .and_modify(|existing| *existing = BusDescription::Ambiguous)
            .or_insert_with(|| {
                description
                    .and_then(|value| {
                        let trimmed = value.trim();
                        (!trimmed.is_empty()).then(|| trimmed.to_owned())
                    })
                    .map_or(BusDescription::Unavailable, BusDescription::Value)
            });
    }

    fn get(&self, port: &str) -> Option<&str> {
        let key = canonical_com_port(port)?;
        match self.0.get(key.as_ref())? {
            BusDescription::Value(value) => Some(value.as_str()),
            BusDescription::Unavailable | BusDescription::Ambiguous => None,
        }
    }
}

fn canonical_com_port(port: &str) -> Option<Cow<'_, str>> {
    let port = port.trim();
    let port = port.strip_prefix(r"\\.\").unwrap_or(port);
    let (prefix, number) = port.split_at_checked(3)?;
    if !prefix.eq_ignore_ascii_case("COM")
        || number.is_empty()
        || !number.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    Some(if prefix == "COM" {
        Cow::Borrowed(port)
    } else {
        Cow::Owned(port.to_ascii_uppercase())
    })
}

fn decode_utf16_z(buffer: &[u16], byte_length: u32) -> Option<String> {
    let byte_length = byte_length as usize;
    if byte_length == 0 || !byte_length.is_multiple_of(2) || byte_length / 2 > buffer.len() {
        return None;
    }
    let slice = &buffer[..byte_length / 2];
    let end = slice.iter().position(|&unit| unit == 0)?;
    String::from_utf16(&slice[..end]).ok()
}

#[cfg(windows)]
struct DeviceInfoSet(HDEVINFO);

#[cfg(windows)]
impl Drop for DeviceInfoSet {
    fn drop(&mut self) {
        // SAFETY: `self.0` is a valid device information set owned exclusively by this guard.
        unsafe { SetupDiDestroyDeviceInfoList(self.0) };
    }
}

#[cfg(windows)]
struct DevRegKey(HKEY);

#[cfg(windows)]
impl Drop for DevRegKey {
    fn drop(&mut self) {
        // SAFETY: `self.0` is a valid registry handle opened for this guard.
        unsafe { RegCloseKey(self.0) };
    }
}

#[cfg(windows)]
fn port_name(set: HDEVINFO, device: &SP_DEVINFO_DATA) -> Option<String> {
    // SAFETY: `device` belongs to `set`; the returned handle is closed by `DevRegKey::drop`.
    let raw_key = unsafe {
        SetupDiOpenDevRegKey(set, device, DICS_FLAG_GLOBAL, 0, DIREG_DEV, KEY_QUERY_VALUE)
    };
    if raw_key == INVALID_HANDLE_VALUE || raw_key == 0 {
        return None;
    }
    let key = DevRegKey(raw_key);
    let mut buffer = [0u16; 64];
    let mut bytes = size_of_val(&buffer) as u32;
    // SAFETY: `PortName` is NUL-terminated and `bytes` matches the writable buffer capacity.
    let status = unsafe {
        RegGetValueW(
            key.0,
            null(),
            w!("PortName"),
            RRF_RT_REG_SZ,
            null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    if status != ERROR_SUCCESS {
        return None;
    }
    decode_utf16_z(&buffer, bytes)
}

#[cfg(windows)]
fn bus_description(set: HDEVINFO, device: &SP_DEVINFO_DATA) -> Option<String> {
    let mut buffer = [0u16; STRING_CAPACITY];
    let mut kind = 0;
    let mut required = 0;
    // SAFETY: `device` belongs to `set`; the aligned UTF-16 buffer is sized in bytes.
    let found = unsafe {
        SetupDiGetDevicePropertyW(
            set,
            device,
            &DEVPKEY_Device_BusReportedDeviceDesc,
            &mut kind,
            buffer.as_mut_ptr().cast(),
            size_of_val(&buffer) as u32,
            &mut required,
            0,
        )
    };
    if found == 0 || kind != DEVPROP_TYPE_STRING {
        return None;
    }
    decode_utf16_z(&buffer, required).filter(|s| !s.trim().is_empty())
}

// serialport exposes the localized driver FriendlyName instead of the USB description.
// Returns each port's native BusReportedDeviceDesc so composite CDC interfaces can be classified.
#[cfg(windows)]
pub(crate) fn resolve_usb_metadata(ports: &mut [SerialPortInfo]) -> Vec<Option<String>> {
    let mut interfaces = vec![None; ports.len()];
    if !ports
        .iter()
        .any(|port| matches!(port.port_type, SerialPortType::UsbPort(_)))
    {
        return interfaces;
    }
    // SAFETY: the class GUID is valid; no enumerator or parent window is required.
    let raw_set = unsafe { SetupDiGetClassDevsW(&GUID_DEVCLASS_PORTS, null(), 0, DIGCF_PRESENT) };
    if raw_set == INVALID_HANDLE_VALUE {
        return interfaces;
    }
    let set = DeviceInfoSet(raw_set);
    let mut descriptions = PortBusDescriptions::default();
    let mut device = SP_DEVINFO_DATA {
        cbSize: size_of::<SP_DEVINFO_DATA>() as u32,
        ClassGuid: GUID::from_u128(0),
        DevInst: 0,
        Reserved: 0,
    };
    for index in 0.. {
        // SAFETY: `set.0` remains live and `cbSize` identifies the output structure.
        if unsafe { SetupDiEnumDeviceInfo(set.0, index, &mut device) } == 0 {
            break;
        }
        if let Some(name) = port_name(set.0, &device) {
            descriptions.record(&name, bus_description(set.0, &device));
        }
    }
    for (port, interface_slot) in ports.iter_mut().zip(interfaces.iter_mut()) {
        if let SerialPortType::UsbPort(usb) = &mut port.port_type
            && let Some(description) = descriptions.get(&port.port_name)
        {
            usb.product = Some(description.to_owned());
            *interface_slot = Some(description.to_owned());
        }
    }
    interfaces
}

#[cfg(windows)]
pub(crate) fn open_preserving_lines(
    id: &str,
    baud: u32,
    timeout: Duration,
) -> serialport::Result<Box<dyn SerialPort>> {
    let mut options = OpenOptions::new();
    options.read(true).write(true).share_mode(0);
    let file = if id.starts_with(r"\\.\") {
        options.open(id)
    } else {
        options.open(format!(r"\\.\{id}"))
    }?;
    // SAFETY: `file` exclusively owns this synchronous, read/write COM device handle.
    // `into_raw_handle` transfers ownership; only `port` will close it, including on error.
    let mut port = unsafe { COMPort::from_raw_handle(file.into_raw_handle()) };
    // These setters preserve the DCB's DTR/RTS fields. set_flow_control does not.
    port.set_baud_rate(baud)?;
    port.set_data_bits(DataBits::Eight)?;
    port.set_parity(Parity::None)?;
    port.set_stop_bits(StopBits::One)?;
    port.set_timeout(timeout)?;
    Ok(Box::new(port))
}

#[cfg(test)]
mod tests {
    use super::{PortBusDescriptions, canonical_com_port, decode_utf16_z};

    #[test]
    fn canonicalizes_com_port_names_and_ignores_non_com_devices() {
        assert_eq!(canonical_com_port("COM12").as_deref(), Some("COM12"));
        assert_eq!(canonical_com_port(r"\\.\com30").as_deref(), Some("COM30"));
        assert_eq!(canonical_com_port("LPT1"), None);
        assert_eq!(canonical_com_port("COM"), None);
        assert_eq!(canonical_com_port("COM1A"), None);
    }

    #[test]
    fn tracks_bus_descriptions_and_rejects_duplicate_devnodes() {
        let mut names = PortBusDescriptions::default();
        names.record(r"\\.\com12", Some(" SlimeNRF Raw Data CDC ".into()));
        names.record("COM30", Some("SlimeNRF Receiver Styria R1".into()));
        names.record("COM5", None);
        names.record("COM6", Some("First".into()));
        names.record("com6", Some("Second".into()));

        assert_eq!(names.get("COM12"), Some("SlimeNRF Raw Data CDC"));
        assert_eq!(names.get(r"\\.\com30"), Some("SlimeNRF Receiver Styria R1"));
        assert_eq!(names.get("COM5"), None);
        assert_eq!(names.get("COM6"), None);
        assert_eq!(names.get("COM99"), None);
    }

    #[test]
    fn decodes_bounded_nul_terminated_utf16() {
        assert_eq!(decode_utf16_z(&[65, 0, 66], 4).as_deref(), Some("A"));
        assert_eq!(decode_utf16_z(&[65, 0], 5), None);
        assert_eq!(decode_utf16_z(&[65, 0], 6), None);
        assert_eq!(decode_utf16_z(&[65, 66], 4), None);
        assert_eq!(decode_utf16_z(&[0xd800, 0], 4), None);
        assert_eq!(decode_utf16_z(&[0], 0), None);
    }
}
