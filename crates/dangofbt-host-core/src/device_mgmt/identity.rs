//! Device keys and the connection details that must still match at dispatch time.

use serde::{Deserialize, Serialize};

use super::DeviceActionError;

/// The detected protocol selects a provider, not a blanket set of permissions.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProtocolFamily {
    SlimeNrfCustom,
    SlimeNrfV3,
    SlimeNrfLegacy,
    SlimeNrfUsbDirect,
    EspWifi,
    Uf2Bootloader,
    OpenDfuBootloader,
    /// Provider-defined name for hardware outside the built-in families.
    External(Box<str>),
}

/// A bootloader may enumerate separately from its running application.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BootloaderDeviceKind {
    Uf2,
    OpenDfu,
}

/// Management keys survive slot changes and never use a COM name or mount path as identity.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ManagedDeviceId {
    Receiver {
        family: ProtocolFamily,
        serial: Box<str>,
    },
    Tracker {
        persistent_id: Box<str>,
    },
    /// The generation changes whenever the USB device re-enumerates.
    WiredUsbTracker {
        identity: Box<str>,
        port_gen: u64,
    },
    BootloaderVolume {
        kind: BootloaderDeviceKind,
        volume_identity: Box<str>,
    },
}

impl ManagedDeviceId {
    /// Strips an optional ASCII case-insensitive `hid:` prefix when comparing
    /// radio persistent IDs (`hid:010203040506`) against USB serials (`010203040506`).
    #[must_use]
    pub fn normalized_tracker_key(id: &str) -> &str {
        if id
            .get(..4)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("hid:"))
            && let Some(rest) = id.get(4..)
            && !rest.is_empty()
        {
            rest
        } else {
            id
        }
    }

    /// Returns whether two tracker identifiers refer to the same physical tracker,
    /// treating `hid:<serial>` and `<serial>` as equivalent ASCII case-insensitively.
    #[must_use]
    pub fn same_tracker_identity(a: &str, b: &str) -> bool {
        Self::normalized_tracker_key(a).eq_ignore_ascii_case(Self::normalized_tracker_key(b))
    }
}

/// The tracker and route selected by the caller, captured before queuing a command.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum FrozenTrackerTarget {
    /// A receiver can assign the same slot to another radio after re-pairing.
    Wireless {
        receiver_serial: Box<str>,
        slot: u8,
        rf_addr: [u8; 6],
        persistent_id: Box<str>,
    },
    DirectSerial {
        port_id: Box<str>,
        port_gen: u64,
        identity: Box<str>,
    },
    WifiUdp {
        device_id: Box<str>,
        host: Box<str>,
    },
}

impl FrozenTrackerTarget {
    /// Identifies the device independently of the route used for this command.
    #[must_use]
    pub fn device_id(&self) -> ManagedDeviceId {
        match self {
            Self::Wireless { persistent_id, .. }
            | Self::WifiUdp {
                device_id: persistent_id,
                ..
            } => ManagedDeviceId::Tracker {
                persistent_id: persistent_id.clone(),
            },
            Self::DirectSerial {
                identity, port_gen, ..
            } => ManagedDeviceId::WiredUsbTracker {
                identity: identity.clone(),
                port_gen: *port_gen,
            },
        }
    }

    /// Returns the receiver whose radio must also be reserved for this tracker.
    #[must_use]
    pub fn receiver_serial(&self) -> Option<&str> {
        match self {
            Self::Wireless {
                receiver_serial, ..
            } => Some(receiver_serial),
            Self::DirectSerial { .. } | Self::WifiUdp { .. } => None,
        }
    }

    /// Compare with a fresh observation under the operation lease, before writing.
    ///
    /// # Errors
    /// Returns [`DeviceActionError::TargetChanged`] if either the identity or route changed.
    pub fn verify(&self, current: &Self) -> Result<(), DeviceActionError> {
        if self == current {
            Ok(())
        } else {
            Err(DeviceActionError::TargetChanged)
        }
    }
}
