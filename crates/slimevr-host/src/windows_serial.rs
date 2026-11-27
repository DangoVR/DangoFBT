//! Open native or unidentified COM devices without serialport's DCB initialization,
//! which disables DTR and RTS even when DTR is requested on open.

use std::fs::OpenOptions;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::{FromRawHandle, IntoRawHandle};
use std::time::Duration;

use serialport::{COMPort, DataBits, Parity, SerialPort, StopBits};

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
