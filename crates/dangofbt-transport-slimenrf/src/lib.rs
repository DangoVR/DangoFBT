//! SlimeNRF HID receiver negotiation, legacy/v3 transport loop, and optional HIDAPI watcher.

#![forbid(unsafe_code)]

#[cfg(not(any(feature = "legacy", feature = "v3")))]
compile_error!("dangofbt-transport-slimenrf requires feature `legacy` or `v3`");

#[cfg(all(feature = "hid", any(feature = "legacy", feature = "v3")))]
pub mod hid_hardware;
#[cfg(any(feature = "legacy", feature = "v3"))]
pub mod hid_receiver;
mod ownership;
pub use ownership::{DongleArbitrator, DongleLease, HidRouting};

#[cfg(all(feature = "hid", any(feature = "legacy", feature = "v3")))]
pub use hid_hardware::{
    HidConsoleInfo, HidReceiverInfo, SlimeNrfHidTransport, enumerate_slimenrf_hid_consoles,
    enumerate_slimenrf_receivers, is_supported_hid_device,
};
#[cfg(feature = "legacy-ext")]
pub use hid_receiver::FirmwareRoutes;
#[cfg(any(feature = "legacy", feature = "v3"))]
pub use hid_receiver::{
    HidDeviceTransport, HidReceiverError, HidReceiverExit, HidReceiverLoop, HidServerSource,
    HidTap, REOPEN_EMPTY_READ_THRESHOLD, ReportTiming,
};
