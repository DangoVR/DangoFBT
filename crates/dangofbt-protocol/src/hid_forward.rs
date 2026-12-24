//! Sans-I/O HID forwarding, ALPN `dangofbt-hid/1`. Integers are little endian.
//! Control and device streams use the same framing, but never share state.

mod clock;
mod motion;
mod wire;

pub use clock::ClockSync;
pub use motion::{BatchSender, Classifier, Delivery, LinkStats, MotionReceiver, Redundancy};
pub use wire::{
    AuthStatus, Batch, Datagram, Descriptor, Frame, MAX_DATAGRAM, MAX_FRAME, Report, WriteStatus,
};

/// UDP port used by a host that explicitly enables forwarding.
pub const DEFAULT_PORT: u16 = 21120;
pub const ALPN: &[u8] = b"dangofbt-hid/1";

#[cfg(test)]
mod tests;
