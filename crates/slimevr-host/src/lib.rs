//! In-process runtime host: owns the 500 Hz solver thread, 3-slot lock-free pose pool,
//! hardware adapters, external SolarXR / OSC / VMC servers, and headless CLI mode.

use std::fmt;
use std::path::PathBuf;
use std::sync::Arc;

use slimevr_domain::{
    CaptureTime, Command, CommandError, CommandReceipt, DongleId, IngressEvent, LiveChannel,
    PoseFrame, RawSample, TrackerKey, TransportOrigin,
};
pub use slimevr_engine::{ACTIVE_TICK, IDLE_TICK};
use slimevr_protocol::{DEFAULT_SOLARXR_WS_PORT, DEFAULT_UDP_TRACKER_PORT};
use slimevr_state::OverviewSnapshot;
/// Capability-scoped read + command handle shared with `ext/slimevr-native` (TSX UI),
/// native 3D viewports, and external RPC handlers.
///
/// Does NOT grant [`IngressPort`] hardware injection capability.
#[derive(Debug, Clone)]
pub struct EngineHandle {
    inner: Arc<EngineShared>,
}

#[derive(Debug)]
struct EngineShared {
    _private: (),
}

#[derive(Debug)]
pub struct CommandTicket {
    _private: (),
}

impl CommandTicket {
    pub fn wait_blocking(self) -> Result<CommandReceipt, CommandError> {
        todo!("not implemented: Wave 1 S1 ticket completion")
    }
}

impl EngineHandle {
    /// Borrows the newest immutable solved [`PoseFrame`] without blocking the 500 Hz solver.
    /// Callers MUST copy/stage needed transforms and return immediately.
    pub fn with_latest_pose<R>(&self, _f: impl FnOnce(Option<&PoseFrame>) -> R) -> R {
        let _ = &self.inner;
        todo!("not implemented: Wave 1 S1 3-slot ArcSwap pose pool")
    }

    pub fn latest_overview(&self) -> OverviewSnapshot {
        let _ = &self.inner;
        todo!("not implemented: Wave 1 S1 coalesced 10/90 Hz overview")
    }

    pub fn submit(&self, _cmd: Command) -> Result<CommandTicket, CommandError> {
        let _ = &self.inner;
        todo!("not implemented: Wave 1 S1 reserved control admission")
    }

    pub fn read_telemetry_ring(
        &self,
        _topic: &TelemetryTopic,
        _cursor: &mut u64,
        _out: &mut Vec<TelemetrySample>,
    ) -> u32 {
        let _ = &self.inner;
        todo!("not implemented: Wave 1 S1 cursor ring reader")
    }
}

#[derive(Debug, Clone)]
pub enum TelemetryTopic {
    TrackerImu(TrackerKey),
    DongleRadio(DongleId),
    ServerLogs,
    SerialConsole(Box<str>),
}

#[derive(Debug, Clone)]
pub enum TelemetrySample {
    Imu {
        t_ms: f64,
        accel: [f32; 3],
        euler_deg: [f32; 3],
    },
    Radio {
        t_ms: f64,
        rssi_dbm: i16,
        loss_pct: f32,
    },
    Line {
        t_ms: f64,
        text: Box<str>,
    },
}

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

/// Capability-scoped ingress handle granted ONLY to hardware drivers and bidirectional bridges.
#[derive(Debug, Clone)]
pub struct IngressPort {
    _origin: TransportOrigin,
}

impl IngressPort {
    #[must_use]
    pub fn now(&self) -> CaptureTime {
        todo!("not implemented: Wave 1 S1 monotonic clock")
    }

    pub fn try_push_sample(
        &self,
        _channel: LiveChannel,
        _sample: RawSample,
    ) -> Result<(), IngressError> {
        todo!("not implemented: Wave 1 S1 bounded sample lane")
    }

    pub fn push_lifecycle(&self, _event: IngressEvent) -> Result<(), IngressError> {
        todo!("not implemented: Wave 1 S1 non-dropping lifecycle lane")
    }
}

#[derive(Debug, Clone)]
pub struct HostOptions {
    pub config_dir: PathBuf,
    pub udp_tracker_port: u16,
    pub solarxr_ws_port: Option<u16>,
    pub enable_desktop_ipc: bool,
}

impl HostOptions {
    #[must_use]
    pub fn desktop_default(config_dir: PathBuf) -> Self {
        Self {
            config_dir,
            udp_tracker_port: DEFAULT_UDP_TRACKER_PORT,
            solarxr_ws_port: Some(DEFAULT_SOLARXR_WS_PORT),
            enable_desktop_ipc: true,
        }
    }
}

#[derive(Debug)]
pub struct RunningServer {
    handle: EngineHandle,
}

impl RunningServer {
    pub fn start(_opts: HostOptions) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Ok(Self {
            handle: EngineHandle {
                inner: Arc::new(EngineShared { _private: () }),
            },
        })
    }

    #[inline]
    #[must_use]
    pub fn handle(&self) -> EngineHandle {
        self.handle.clone()
    }

    #[must_use]
    pub fn mint_ingress(&self, origin: TransportOrigin) -> IngressPort {
        IngressPort { _origin: origin }
    }

    pub fn shutdown(self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Ok(())
    }
}
