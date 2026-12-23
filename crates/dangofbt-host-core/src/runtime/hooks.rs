//! Protocol-agnostic trait hooks decoupling core runtime from transport and OTA crates.

use std::fmt;
use std::sync::mpsc;

use dangofbt_protocol::FirmwareInfo;

/// Observes live UDP tracker handshake sequence and online state after an OTA reboot.
pub trait OtaDeviceObserver: Send + Sync {
    /// Returns the latest observed UDP handshake sequence for `device_id`, if tracked.
    fn peer_handshake_seq(&self, device_id: &str) -> Option<u64>;

    /// Returns `true` if `device_id` is currently online in the tracking overview.
    fn device_online(&self, device_id: &str) -> bool;
}

/// Read-only firmware query bridge registered by the SlimeNRF HID transport.
pub trait HidFirmwareBridge: Send + Sync + fmt::Debug {
    /// Returns whether `serial` currently has a live SlimeNRF v2 receiver session.
    fn supports(&self, serial: &str) -> bool;

    /// Queries firmware metadata for the receiver (`None`) or a paired tracker `(slot, addr)`.
    fn query(
        &self,
        serial: &str,
        tracker: Option<(u8, [u8; 6])>,
    ) -> Option<mpsc::Receiver<FirmwareInfo>>;
}
