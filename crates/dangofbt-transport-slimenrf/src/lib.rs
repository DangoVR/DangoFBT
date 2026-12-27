//! SlimeNRF HID receiver negotiation, legacy/v3 transport loop, and optional HIDAPI watcher.

#![forbid(unsafe_code)]

#[cfg(not(any(feature = "legacy", feature = "v3")))]
compile_error!("dangofbt-transport-slimenrf requires feature `legacy` or `v3`");

#[cfg(any(feature = "legacy", feature = "v3"))]
pub mod hid_console;
#[cfg(all(feature = "hid", any(feature = "legacy", feature = "v3")))]
pub mod hid_hardware;
#[cfg(any(feature = "legacy", feature = "v3"))]
pub mod hid_log;
#[cfg(any(feature = "legacy", feature = "v3"))]
pub mod hid_receiver;
mod ownership;
#[cfg(any(feature = "legacy", feature = "v3"))]
pub mod raw_capture;
pub use ownership::{DongleArbitrator, DongleLease, HidRouting};

#[cfg(all(feature = "hid", any(feature = "legacy", feature = "v3")))]
pub use hid_console::HidApiConsoleTransport;
#[cfg(any(feature = "legacy", feature = "v3"))]
pub use hid_console::{
    HidConsoleLine, HidConsoleLineKind, HidConsoleLogLevel, HidConsoleManager, HidConsoleSession,
    HidConsoleSessionState, HidConsoleSnapshot, HidConsoleTrace, HidConsoleTransport,
};
#[cfg(all(feature = "hid", any(feature = "legacy", feature = "v3")))]
pub use hid_hardware::{
    HidConsoleInfo, HidReceiverInfo, SlimeNrfHidTransport, enumerate_slimenrf_hid_consoles,
    enumerate_slimenrf_receivers, is_supported_hid_device,
};
#[cfg(any(feature = "legacy", feature = "v3"))]
pub use hid_log::{
    HidLogBus, HidLogCategory, HidLogDirection, HidLogEntry, HidLogInterface, HidLogQuery,
    HidLogSource, HidLogStats, HidLogSummary,
};
#[cfg(feature = "legacy-ext")]
pub use hid_receiver::FirmwareRoutes;
#[cfg(any(feature = "legacy", feature = "v3"))]
pub use hid_receiver::{
    CommandReply, HidDeviceTransport, HidReceiverError, HidReceiverExit, HidReceiverLoop,
    HidServerSource, HidTap, OtaLease, PairedSlotInfo, REOPEN_EMPTY_READ_THRESHOLD,
    ReceiverControlError, ReceiverControlRoutes, ReceiverControlSnapshot, ReportTiming,
    TrackerEvent,
};
#[cfg(all(feature = "hid", any(feature = "legacy", feature = "v3")))]
pub use raw_capture::{HidApiRawTransport, enumerate_slimenrf_raw_hid};
#[cfg(any(feature = "legacy", feature = "v3"))]
pub use raw_capture::{
    RawHidCaptureInfo, RawHidReader, RawHidTransport, SLIMENRF_DATA_COLLECT_USAGE,
    SLIMENRF_DATA_COLLECT_USAGE_PAGE,
};
