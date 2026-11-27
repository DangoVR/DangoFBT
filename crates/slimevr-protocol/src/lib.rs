//! Sans-I/O wire codecs for UDP trackers (`6969`), SlimeNRF HID (`1209:7690` / `4E76:D2xx`,
//! legacy 16B×4 & v3 variable packets), SolarXR FlatBuffers (`SlimeVRRpc` LE `u32` + WS `:21110`),
//! VRChat OSC (`9000/9001` + OSCQuery + mDNS), VMC (`39539/39540` + VRM), and seekable BVH.

#![forbid(unsafe_code)]

use std::fmt;

use slimevr_domain::{CaptureTime, IngressEvent, SessionId};

pub const DEFAULT_UDP_TRACKER_PORT: u16 = 6969;
pub const DEFAULT_SOLARXR_WS_PORT: u16 = 21110;
pub const DESKTOP_IPC_SOCKET_NAME: &str = "SlimeVRRpc";
pub const MAX_DESKTOP_IPC_FRAME_BYTES: usize = 256 * 1024;
pub const SERVER_HELLO_HID_REPORT: [u8; 5] = [0x00, 0xCC, 0x03, 0x01, 0x00];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodeError(pub &'static str);

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "protocol decode error: {}", self.0)
    }
}

impl std::error::Error for DecodeError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HidProtocolVersion {
    DetectingFirstReport,
    LegacyV2,
    V3,
}

/// Stateful per-receiver SlimeNRF 64-byte HID report decoder.
#[derive(Debug)]
pub struct SlimeHidDecoder {
    session: SessionId,
    version: HidProtocolVersion,
}

impl SlimeHidDecoder {
    #[must_use]
    pub const fn new(session: SessionId) -> Self {
        Self {
            session,
            version: HidProtocolVersion::DetectingFirstReport,
        }
    }

    #[inline]
    #[must_use]
    pub const fn session(&self) -> SessionId {
        self.session
    }

    #[inline]
    #[must_use]
    pub const fn version(&self) -> HidProtocolVersion {
        self.version
    }

    pub fn decode_report(
        &mut self,
        _report: &[u8; 64],
        _captured_at: CaptureTime,
        _emit: impl FnMut(IngressEvent),
    ) -> Result<(), DecodeError> {
        todo!("not implemented: Wave 1 S4 SlimeNRF HID legacy v2 & v3 decoder")
    }
}
