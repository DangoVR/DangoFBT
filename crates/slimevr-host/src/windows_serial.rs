//! Passive COM device discovery and line-preserving serial access.

use std::fs::OpenOptions;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::{FromRawHandle, IntoRawHandle};
use std::ptr::{null, null_mut};
use std::time::Duration;

use serialport::{COMPort, DataBits, Parity, SerialPort, SerialPortInfo, SerialPortType, StopBits};
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    DICS_FLAG_GLOBAL, DIGCF_PRESENT, DIREG_DEV, GUID_DEVCLASS_PORTS, HDEVINFO, SP_DEVINFO_DATA,
    SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo, SetupDiGetClassDevsW,
    SetupDiGetDevicePropertyW, SetupDiOpenDevRegKey,
};
use windows_sys::Win32::Devices::Properties::{
    DEVPKEY_Device_BusReportedDeviceDesc, DEVPROP_TYPE_STRING,
};
use windows_sys::Win32::Foundation::{ERROR_SUCCESS, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Registry::{
    KEY_QUERY_VALUE, RRF_RT_REG_SZ, RegCloseKey, RegGetValueW,
};
use windows_sys::core::{GUID, w};

fn port_name<'a>(
    set: HDEVINFO,
    device: &SP_DEVINFO_DATA,
    buffer: &'a mut [u16],
) -> Option<&'a [u16]> {
    // SAFETY: `device` belongs to this live set; the key is closed after the read.
    let key = unsafe {
        SetupDiOpenDevRegKey(set, device, DICS_FLAG_GLOBAL, 0, DIREG_DEV, KEY_QUERY_VALUE)
    };
    if key == INVALID_HANDLE_VALUE {
        return None;
    }
    let mut bytes = size_of_val(buffer) as u32;
    // SAFETY: the value name is NUL-terminated and `bytes` bounds the writable buffer.
    let status = unsafe {
        let status = RegGetValueW(
            key,
            null(),
            w!("PortName"),
            RRF_RT_REG_SZ,
            null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut bytes,
        );
        RegCloseKey(key);
        status
    };
    if status != ERROR_SUCCESS {
        return None;
    }
    Some(&buffer[..buffer.iter().position(|&unit| unit == 0)?])
}

fn bus_description(set: HDEVINFO, device: &SP_DEVINFO_DATA) -> Option<String> {
    let mut buffer = [0u16; 256];
    let mut kind = 0;
    // SAFETY: `device` belongs to `set`; the aligned UTF-16 buffer is sized in bytes.
    let found = unsafe {
        SetupDiGetDevicePropertyW(
            set,
            device,
            &DEVPKEY_Device_BusReportedDeviceDesc,
            &mut kind,
            buffer.as_mut_ptr().cast(),
            size_of_val(&buffer) as u32,
            null_mut(),
            0,
        )
    };
    if found == 0 || kind != DEVPROP_TYPE_STRING {
        return None;
    }
    let end = buffer.iter().position(|&unit| unit == 0)?;
    String::from_utf16(&buffer[..end])
        .ok()
        .filter(|s| !s.trim().is_empty())
}

// serialport exposes the localized driver FriendlyName instead of the USB description.
pub(crate) fn resolve_usb_products(ports: &mut [SerialPortInfo]) {
    if !ports
        .iter()
        .any(|port| matches!(port.port_type, SerialPortType::UsbPort(_)))
    {
        return;
    }
    // SAFETY: the class GUID is valid; no enumerator or parent window is required.
    let set = unsafe { SetupDiGetClassDevsW(&GUID_DEVCLASS_PORTS, null(), 0, DIGCF_PRESENT) };
    if set == INVALID_HANDLE_VALUE {
        return;
    }
    let mut device = SP_DEVINFO_DATA {
        cbSize: size_of::<SP_DEVINFO_DATA>() as u32,
        ClassGuid: GUID::from_u128(0),
        DevInst: 0,
        Reserved: 0,
    };
    for index in 0.. {
        // SAFETY: the set remains live and `cbSize` identifies the output structure.
        if unsafe { SetupDiEnumDeviceInfo(set, index, &mut device) } == 0 {
            break;
        }
        let mut buffer = [0u16; 32];
        let Some(name) = port_name(set, &device, &mut buffer) else {
            continue;
        };
        if let Some(port) = ports
            .iter_mut()
            .find(|port| port.port_name.encode_utf16().eq(name.iter().copied()))
            && let SerialPortType::UsbPort(usb) = &mut port.port_type
            && let Some(description) = bus_description(set, &device)
        {
            usb.product = Some(description);
        }
    }
    // SAFETY: the set is owned here and no device records are used after this point.
    unsafe { SetupDiDestroyDeviceInfoList(set) };
}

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
