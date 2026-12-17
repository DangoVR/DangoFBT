use std::collections::VecDeque;
use std::fmt;
use std::net::SocketAddr;
use std::num::NonZeroU64;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use dangofbt_domain::{
    CaptureTime, DongleId, IngressEvent, LiveChannel, SessionId, TrackerKey, TransportOrigin,
};
use dangofbt_engine::{
    OverviewCadence, OverviewCoalescer, OverviewDelta, TopologyCursor, TopologyRead, WorldInput,
};
use dangofbt_state::BridgeTopology;

use super::control::EngineShared;
use super::handle::EngineHandle;

const TELEMETRY_CAPACITY: usize = 256;
const IMU_TELEMETRY_CAPACITY: usize = 2048;
/// 2 Hz samples for 320 seconds (> 5 minutes) per radio tracker.
const TRACKER_RADIO_TELEMETRY_CAPACITY: usize = 640;

/// An independently paced overview reader. Dropping it ends the subscription.
#[derive(Debug)]
pub struct OverviewSubscription {
    pub(super) engine: EngineHandle,
    pub(super) coalescer: OverviewCoalescer,
    pub(super) fast_registered: bool,
}

impl OverviewSubscription {
    /// Reads changes since the last delivery, if any are due now.
    pub fn poll(&mut self) -> Option<OverviewDelta> {
        let (revision, snapshot) = self.engine.overview_revision_and_snapshot();
        self.coalescer
            .poll(self.engine.inner.control.now(), revision, || {
                (*snapshot).clone()
            })
    }

    /// Changes the delivery cadence without resetting the subscriber baseline.
    pub fn set_cadence(&mut self, cadence: OverviewCadence) {
        let want_fast = cadence == OverviewCadence::Fast;
        if want_fast && !self.fast_registered {
            self.engine
                .inner
                .control
                .fast_subscribers
                .fetch_add(1, Ordering::Relaxed);
            self.fast_registered = true;
        } else if !want_fast && self.fast_registered {
            self.engine
                .inner
                .control
                .fast_subscribers
                .fetch_sub(1, Ordering::Relaxed);
            self.fast_registered = false;
        }
        self.coalescer.set_cadence(cadence);
    }
}

impl Drop for OverviewSubscription {
    fn drop(&mut self) {
        if self.fast_registered {
            self.engine
                .inner
                .control
                .fast_subscribers
                .fetch_sub(1, Ordering::Relaxed);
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
    pub(super) engine: EngineHandle,
    pub(super) cursor: TopologyCursor,
}

impl TopologySubscription {
    /// Consumes one transition, or returns a replacement baseline if history was overwritten.
    pub fn poll(&mut self) -> Option<TopologyUpdate> {
        let topology = self
            .engine
            .inner
            .topology
            .lock()
            .expect("topology lock poisoned");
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

#[derive(Debug)]
pub(super) struct TelemetryRing {
    pub(super) samples: VecDeque<TelemetrySample>,
    pub(super) next: u64,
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
    pub(super) inner: Arc<EngineShared>,
    pub(super) origin: TransportOrigin,
}

impl EngineShared {
    pub(super) fn push_telemetry(&self, topic: TelemetryTopic, sample: TelemetrySample) {
        let capacity = match topic {
            TelemetryTopic::TrackerImu(_) => IMU_TELEMETRY_CAPACITY,
            TelemetryTopic::TrackerRadio(_) => TRACKER_RADIO_TELEMETRY_CAPACITY,
            _ => TELEMETRY_CAPACITY,
        };
        let mut rings = self.telemetry.lock().expect("telemetry lock poisoned");
        let ring = rings.entry(topic).or_insert_with(|| TelemetryRing {
            samples: VecDeque::with_capacity(capacity),
            next: 0,
        });
        if ring.samples.len() == capacity {
            ring.samples.pop_front();
        }
        ring.samples.push_back(sample);
        ring.next += 1;
    }

    pub(super) fn push_tracker_radio(&self, key: TrackerKey, sample: TrackerRadioSample) {
        self.push_telemetry(
            TelemetryTopic::TrackerRadio(key),
            TelemetrySample::TrackerRadio(sample),
        );
    }

    pub(super) fn retain_tracker_telemetry(&self, registered: impl Fn(TrackerKey) -> bool) {
        self.telemetry
            .lock()
            .expect("telemetry lock poisoned")
            .retain(|topic, _| match topic {
                TelemetryTopic::TrackerImu(key) | TelemetryTopic::TrackerRadio(key) => {
                    registered(*key)
                }
                _ => true,
            });
    }
}

impl EngineHandle {
    /// Reads retained 2 Hz radio telemetry samples for `key` starting at `cursor`, advancing
    /// `cursor` and returning the number of overwritten samples skipped.
    pub fn read_tracker_radio(
        &self,
        key: TrackerKey,
        cursor: &mut u64,
        out: &mut Vec<TrackerRadioSample>,
    ) -> u32 {
        let rings = self
            .inner
            .telemetry
            .lock()
            .expect("telemetry lock poisoned");
        let Some(ring) = rings.get(&TelemetryTopic::TrackerRadio(key)) else {
            return 0;
        };
        let oldest = ring.next - ring.samples.len() as u64;
        let skipped = oldest.saturating_sub(*cursor);
        if *cursor < ring.next {
            let start = cursor.saturating_sub(oldest) as usize;
            for item in ring.samples.range(start..) {
                if let TelemetrySample::TrackerRadio(sample) = item {
                    out.push(*sample);
                }
            }
            *cursor = ring.next;
        }
        u32::try_from(skipped).unwrap_or(u32::MAX)
    }
}

impl IngressPort {
    pub(crate) fn hid_firmware(&self) -> &crate::hid_receiver::FirmwareRoutes {
        &self.inner.hid_firmware
    }

    pub(crate) fn with_origin(&self, origin: TransportOrigin) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
            origin,
        }
    }

    /// Captures monotonic arrival time relative to the server epoch.
    #[must_use]
    pub fn now(&self) -> CaptureTime {
        CaptureTime(self.inner.control.now())
    }

    /// Opens a session with a runtime-unique ID and this port's transport origin.
    pub fn open_session(&self) -> Result<SessionId, IngressError> {
        let id = self
            .inner
            .control
            .next_session
            .fetch_add(1, Ordering::Relaxed);
        let session = SessionId(NonZeroU64::new(id).expect("transport session IDs exhausted"));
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
        sample: dangofbt_domain::RawSample,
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
