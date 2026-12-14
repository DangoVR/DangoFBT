//! Sans-I/O wire codecs for Wi-Fi trackers, SlimeNRF HID, desktop SolarXR framing,
//! VRChat OSC and discovery, VMC and VRM models, and seekable BVH recording.

#![forbid(unsafe_code)]

pub mod bvh;
pub mod hid;
pub mod ipc;
pub mod osc;
pub mod serial_ota;
pub mod solarxr;
pub mod udp;
pub mod vmc;

use std::fmt;

pub use hid::{HidProtocolVersion, SLIME_HID_SERVER_HELLO, SlimeHidDecoder};
pub use ipc::{
    DESKTOP_IPC_MAX_FRAME_BYTES, DESKTOP_IPC_SOCKET_NAME, SLIMEVR_COMPAT_IPC_SOCKET_NAME,
};
pub use udp::DEFAULT_UDP_TRACKER_PORT;

pub const DEFAULT_SOLARXR_WS_PORT: u16 = 21115;
pub const SLIMEVR_COMPAT_SOLARXR_WS_PORT: u16 = 21110;
pub use hid::SLIME_HID_SERVER_HELLO as SERVER_HELLO_HID_REPORT;
pub use ipc::DESKTOP_IPC_MAX_FRAME_BYTES as MAX_DESKTOP_IPC_FRAME_BYTES;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodeError(pub &'static str);

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "protocol decode error: {}", self.0)
    }
}

impl std::error::Error for DecodeError {}

// Both tracker transports rotate IMU attitudes by -90 degrees about X.
// Multiply on the left without normalizing: the domain retains the observed polarity.
fn tracker_axes([x, y, z, w]: [f32; 4]) -> [f32; 4] {
    let k = std::f32::consts::FRAC_1_SQRT_2;
    [k * (x - w), k * (y + z), k * (z - y), k * (w + x)]
}
