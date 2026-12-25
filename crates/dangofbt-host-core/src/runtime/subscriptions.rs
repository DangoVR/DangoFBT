//! Overview, topology, telemetry ring, and ingress port primitives.

use std::collections::VecDeque;
use std::fmt;
use std::net::SocketAddr;
use std::sync::Arc;

use dangofbt_domain::{
    CaptureTime, DongleId, IngressEvent, LiveChannel, RawSample, SessionId, TrackerKey,
    TransportOrigin,
};
use dangofbt_engine::{
    OverviewCadence, OverviewCoalescer, OverviewDelta, TopologyCursor, TopologyRead, WorldInput,
};
use dangofbt_state::BridgeTopology;

use super::control::{Control, CoreShared};
use super::handle::CoreHandle;
use super::hooks::{HidFirmwareBridge, HidTapBridge};

pub(super) const TELEMETRY_CAPACITY: usize = 256;
pub(super) const IMU_TELEMETRY_CAPACITY: usize = 2048;
/// 2 Hz samples for 320 seconds (> 5 minutes) per radio tracker.
pub(super) const TRACKER_RADIO_TELEMETRY_CAPACITY: usize = 640;

/// An independently paced overview reader. Dropping it ends the subscription.
#[derive(Debug)]
pub struct OverviewSubscription {
    pub(super) core: CoreHandle,
    pub(super) coalescer: OverviewCoalescer,
    pub(super) fast_registered: bool,
}

impl OverviewSubscription {
    /// Reads changes since the last delivery, if any are due now.
    pub fn poll(&mut self) -> Option<OverviewDelta> {
        let (revision, snapshot) = self.core.overview_with_revision();
        self.coalescer
            .poll(self.core.control().now(), revision, || (*snapshot).clone())
    }

    /// Changes the delivery cadence without resetting the subscriber baseline.
    pub fn set_cadence(&mut self, cadence: OverviewCadence) {
        let want_fast = cadence == OverviewCadence::Fast;
        if want_fast && !self.fast_registered {
            self.core.control().add_fast_subscriber();
            self.fast_registered = true;
        } else if !want_fast && self.fast_registered {
            self.core.control().remove_fast_subscriber();
            self.fast_registered = false;
        }
        self.coalescer.set_cadence(cadence);
    }
}

impl Drop for OverviewSubscription {
    fn drop(&mut self) {
        if self.fast_registered {
            self.core.control().remove_fast_subscriber();
        }
    }
}

/// Owned event from the ordered topology log.
#[derive(Debug)]
pub enum TopologyUpdate {
    Transition(BridgeTopology),
    LagResyncRequired { missed: u64, latest: BridgeTopology },
}

/// Ordered topology changes since the associated subscription baseline.
#[derive(Debug)]
pub struct TopologySubscription {
    pub(super) core: CoreHandle,
    pub(super) cursor: TopologyCursor,
}

impl TopologySubscription {
    /// Consumes one transition, or returns a replacement baseline if history was overwritten.
    pub fn poll(&mut self) -> Option<TopologyUpdate> {
        let topology = self.core.0.topology.lock().expect("topology lock poisoned");
        match topology.read(&mut self.cursor)? {
            TopologyRead::Transition(next) => Some(TopologyUpdate::Transition(next.clone())),
            TopologyRead::LagResyncRequired { missed, latest } => {
                Some(TopologyUpdate::LagResyncRequired {
                    missed,
                    latest: latest.clone(),
                })
            }
        }
    }
}

/// Identifies one bounded telemetry stream.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum TelemetryTopic {
    TrackerImu(TrackerKey),
    TrackerRadio(TrackerKey),
    DongleRadio(DongleId),
    ServerLogs,
    SerialConsole(Box<str>),
    /// Unapproved handshakes from devices seeking a Wi-Fi connection.
    WifiDiscovery,
}

/// One 2 Hz radio telemetry measurement or offline gap marker for a single tracker.
///
/// `loss_pct` is expressed as a percentage (`0.0..=100.0`), matching the chart UI.
/// Offline/sleeping/timed-out transitions emit one gap marker with `rssi_dbm: None` and
/// `loss_pct: None` while retaining monotonic cumulative packet counters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackerRadioSample {
    pub timestamp_ms: u64,
    pub rssi_dbm: Option<i8>,
    pub loss_pct: Option<f32>,
    pub total_packets_received: u64,
    pub total_packets_lost: u64,
}

/// One display-oriented measurement or console line.
#[derive(Debug, Clone)]
pub enum TelemetrySample {
    Imu {
        t_ms: f64,
        accel: [f32; 3],
        euler_deg: [f32; 3],
        raw_accel: Option<[f32; 3]>,
        linear_accel: Option<[f32; 3]>,
        raw_rotation_deg: Option<[f32; 3]>,
        adjusted_rotation_deg: Option<[f32; 3]>,
    },
    Radio {
        t_ms: f64,
        rssi_dbm: i16,
        loss_pct: f32,
    },
    TrackerRadio(TrackerRadioSample),
    Line {
        t_ms: f64,
        text: Box<str>,
    },
    /// A tracker handshake rejected because no Wi-Fi pairing window was open for it.
    WifiDeviceDiscovered {
        t_ms: f64,
        mac: Option<[u8; 6]>,
        remote: SocketAddr,
    },
}

/// Bounded FIFO buffer backing one [`TelemetryTopic`].
#[derive(Debug)]
pub struct TelemetryRing {
    pub(crate) samples: VecDeque<TelemetrySample>,
    pub(crate) next: u64,
}

/// Failure to enqueue a hardware input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IngressError {
    QueueFull,
    Closed,
}

impl fmt::Display for IngressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueueFull => f.write_str("sample ingress lane is full"),
            Self::Closed => f.write_str("engine ingress closed"),
        }
    }
}

impl std::error::Error for IngressError {}

/// Hardware and pose-bridge input capability for one transport origin.
#[derive(Debug, Clone)]
pub struct IngressPort {
    pub(super) inner: Arc<CoreShared>,
    pub(super) origin: TransportOrigin,
}

impl IngressPort {
    pub(super) fn new(inner: Arc<CoreShared>, origin: TransportOrigin) -> Self {
        Self { inner, origin }
    }

    /// Returns the registered HID firmware query hook, if any HID transport registered one.
    #[must_use]
    pub fn hid_firmware_hook(&self) -> Option<Arc<dyn HidFirmwareBridge>> {
        self.inner.hid_firmware_hook.get().cloned()
    }

    /// Returns the registered raw HID tap hook, if a HID transport registered one.
    #[must_use]
    pub fn hid_tap_hook(&self) -> Option<Arc<dyn HidTapBridge>> {
        self.inner.hid_tap_hook.get().cloned()
    }

    /// Returns the control plane when a desktop IPC loop can be woken for raw HID reports.
    #[must_use]
    pub fn hid_tap_wake(&self) -> Option<Arc<Control>> {
        self.inner
            .control
            .desktop_ipc_enabled()
            .then(|| Arc::clone(&self.inner.control))
    }

    /// Clones this ingress port tagged with a different [`TransportOrigin`].
    #[must_use]
    pub fn with_origin(&self, origin: TransportOrigin) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
            origin,
        }
    }

    /// Returns the transport origin tag attached to sessions opened by this port.
    #[must_use]
    pub const fn origin(&self) -> TransportOrigin {
        self.origin
    }

    /// Captures monotonic arrival time relative to the server epoch.
    #[must_use]
    pub fn now(&self) -> CaptureTime {
        CaptureTime(self.inner.control.now())
    }

    /// Opens a session with a runtime-unique ID and this port's transport origin.
    pub fn open_session(&self) -> Result<SessionId, IngressError> {
        let session = SessionId(self.inner.control.next_session_id());
        self.push_lifecycle(IngressEvent::SessionOpened {
            session,
            origin: self.origin,
        })?;
        Ok(session)
    }

    /// Queues a sample without waiting for space in the bounded sample lane.
    pub fn try_push_sample(
        &self,
        channel: LiveChannel,
        sample: RawSample,
    ) -> Result<(), IngressError> {
        self.inner.control.admit(
            WorldInput::Ingress(IngressEvent::Sample { channel, sample }),
            false,
        )
    }

    /// Queues a reliable event, applying backpressure rather than losing it when full.
    pub fn push_lifecycle(&self, mut event: IngressEvent) -> Result<(), IngressError> {
        if let IngressEvent::SessionOpened { origin, .. } = &mut event {
            *origin = self.origin;
        }
        self.inner.control.admit(WorldInput::Ingress(event), false)
    }

    /// Adds one measurement to the bounded, read-side telemetry history.
    pub fn publish_telemetry(&self, topic: TelemetryTopic, sample: TelemetrySample) {
        self.inner.push_telemetry(topic, sample);
    }
}
