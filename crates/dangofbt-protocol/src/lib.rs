//! Sans-I/O wire codecs for Wi-Fi trackers, SlimeNRF HID, desktop SolarXR framing,
//! VRChat OSC and discovery, VMC and VRM models, and seekable BVH recording.

#![forbid(unsafe_code)]

#[cfg(feature = "bvh")]
pub mod bvh;
pub mod fallback;
#[cfg(any(feature = "hid-legacy", feature = "hid-v3"))]
pub mod hid;
#[cfg(any(feature = "hid-legacy", feature = "hid-v3"))]
pub mod hid_cmd;
#[cfg(any(feature = "hid-legacy", feature = "hid-v3"))]
pub mod hid_console;
#[cfg(feature = "hid-forward")]
pub mod hid_forward;
#[cfg(any(feature = "hid-legacy", feature = "hid-v3"))]
pub mod hid_ota;
#[cfg(feature = "ipc")]
pub mod ipc;
#[cfg(feature = "ipc")]
pub mod ipc_hid;
#[cfg(feature = "osc-wire")]
pub mod osc;
#[cfg(any(feature = "hid-legacy", feature = "hid-v3"))]
pub mod rssi_scan;
#[cfg(feature = "serial-ota")]
pub mod serial_ota;
#[cfg(feature = "solarxr")]
pub mod solarxr;
#[cfg(feature = "udp")]
pub mod udp;
#[cfg(feature = "vmc")]
pub mod vmc;

use std::fmt;

#[cfg(any(feature = "hid-legacy", feature = "hid-v3"))]
pub use hid::SLIME_HID_SERVER_HELLO as SERVER_HELLO_HID_REPORT;
#[cfg(any(feature = "hid-legacy", feature = "hid-v3"))]
pub use hid::{HidProtocolVersion, SLIME_HID_SERVER_HELLO, SlimeHidDecoder};

pub const DEFAULT_UDP_TRACKER_PORT: u16 = 6969;
pub const DEFAULT_SOLARXR_WS_PORT: u16 = 21115;
pub const SLIMEVR_COMPAT_SOLARXR_WS_PORT: u16 = 21110;
/// Primary desktop IPC socket name used by DangoFBT.
pub const DESKTOP_IPC_SOCKET_NAME: &str = "DangoFBTRpc";
/// Legacy SlimeVR-compatible desktop IPC socket name.
pub const SLIMEVR_COMPAT_IPC_SOCKET_NAME: &str = "SlimeVRRpc";
/// Maximum total frame length, including the four-byte header.
pub const DESKTOP_IPC_MAX_FRAME_BYTES: usize = 256 * 1024;
pub const MAX_DESKTOP_IPC_FRAME_BYTES: usize = DESKTOP_IPC_MAX_FRAME_BYTES;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct FirmwareInfo {
    pub firmware_version: String,
    pub firmware_date: String,
    pub build_time: String,
    pub firmware_size: u32,
    pub bootloader_type: u8,
    pub bootloader_version: Option<[u8; 3]>,
    pub ota_protocol_version: u8,
    pub board_target: String,
    pub flash_base: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodeError(pub &'static str);

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "protocol decode error: {}", self.0)
    }
}

impl std::error::Error for DecodeError {}

#[cfg(any(feature = "udp", feature = "hid-legacy", feature = "hid-v3"))]
// Both tracker transports rotate IMU attitudes by -90 degrees about X.
// Multiply on the left without normalizing: the domain retains the observed polarity.
fn tracker_axes([x, y, z, w]: [f32; 4]) -> [f32; 4] {
    let k = std::f32::consts::FRAC_1_SQRT_2;
    [k * (x - w), k * (y + z), k * (z - y), k * (w + x)]
}
