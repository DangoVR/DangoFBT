use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use dangofbt_domain::{
    ActiveStatus, HardwareTrackerId, TrackerHardwareMeta, TrackerIdentity, TrackerStatus,
};
use dangofbt_host::EngineHandle;
use dangofbt_protocol::hid::FirmwareInfo;
use dangofbt_state::{OverviewSnapshot, atomic_replace};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::DangoFbtEngineSession;

const OFFLINE_SECS: u64 = 600;
const CACHE_SECS: u64 = 24 * 60 * 60;
const STABLE: Duration = Duration::from_secs(60);
// A wireless FW_INFO request can temporarily move a relay network to native TDMA.
const BACKGROUND_SPACING: Duration = Duration::from_secs(30);
const RETRY: Duration = Duration::from_secs(300);

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Report {
    firmware_version: String,
    firmware_date: String,
    build_time: String,
    firmware_size: u32,
    bootloader_type: Option<String>,
    bootloader_version: Option<String>,
    ota_protocol_version: u8,
    board_target: String,
    flash_base: String,
}

impl From<FirmwareInfo> for Report {
    fn from(info: FirmwareInfo) -> Self {
        Self {
            firmware_version: info.firmware_version,
            firmware_date: info.firmware_date,
            build_time: info.build_time,
            firmware_size: info.firmware_size,
            bootloader_type: match info.bootloader_type {
                0 => None,
                1 => Some("UF2".into()),
                2 => Some("nRF5 OpenDFU".into()),
                3 => Some("MCUboot".into()),
                code => Some(format!("#{code}")),
            },
            bootloader_version: info
                .bootloader_version
                .map(|[a, b, c]| format!("{a}.{b}.{c}")),
            ota_protocol_version: info.ota_protocol_version,
            board_target: info.board_target,
            flash_base: format!("0x{:08X}", info.flash_base),
        }
    }
}

impl Report {
    fn matches(&self, live: Option<&TrackerHardwareMeta>) -> bool {
        live.is_none_or(|hw| {
            (hw.firmware.is_empty() || hw.firmware.as_ref() == self.firmware_version)
                && hw
                    .firmware_date
                    .as_deref()
                    .is_none_or(|date| date == self.firmware_date)
        })
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Device {
    fetched_at: u64,
    offline_since: Option<u64>,
    report: Option<Report>,
    #[serde(skip)]
    seen: bool,
    #[serde(skip)]
    online_since: Option<Instant>,
    #[serde(skip)]
    refresh_due: bool,
    #[serde(skip)]
    pending: Option<Receiver<FirmwareInfo>>,
    #[serde(skip)]
    outcome: Option<(Instant, bool)>,
}

#[derive(PartialEq)]
enum Reason {
    Detail,
    Manual,
    Background,
}

impl Device {
    fn observe(&mut self, at: Instant, now: u64, live: Option<&TrackerHardwareMeta>) -> bool {
        self.seen = true;
        let offline = self.offline_since.take();
        if offline.is_some_and(|since| now.saturating_sub(since) >= OFFLINE_SECS) {
            self.refresh_due = true;
        }
        self.online_since.get_or_insert(at);
        if self.report.as_ref().is_some_and(|info| !info.matches(live)) {
            self.report = None;
            self.refresh_due = true;
            self.outcome = None;
            return true;
        }
        offline.is_some() && self.report.is_some()
    }

    fn disconnect(&mut self, now: u64) -> bool {
        if self.online_since.take().is_none() {
            return false;
        }
        self.pending = None;
        self.offline_since = Some(now);
        self.report.is_some()
    }

    fn ready(&self, reason: Reason, at: Instant, now: u64) -> bool {
        if self.pending.is_some() {
            return false;
        }
        if reason != Reason::Manual
            && self
                .outcome
                .is_some_and(|(when, ok)| !ok && at.duration_since(when) < RETRY)
        {
            return false;
        }
        match reason {
            Reason::Background => {
                self.refresh_due
                    && self
                        .online_since
                        .is_some_and(|since| at.duration_since(since) >= STABLE)
            }
            Reason::Detail => {
                self.report.is_none() || now.saturating_sub(self.fetched_at) >= CACHE_SECS
            }
            Reason::Manual => true,
        }
    }

    fn start(&mut self, at: Instant, reply: Option<Receiver<FirmwareInfo>>) {
        self.refresh_due = false;
        self.pending = reply;
        if self.pending.is_none() {
            self.outcome = Some((at, false));
        }
    }

    fn receive(&mut self, at: Instant, now: u64, live: Option<&TrackerHardwareMeta>) -> bool {
        let Some(rx) = &self.pending else {
            return false;
        };
        let result = match rx.try_recv() {
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => None,
            Ok(info) => Some(Report::from(info)).filter(|r| r.matches(live)),
        };
        self.pending = None;
        self.outcome = Some((at, result.is_some()));
        if let Some(report) = result {
            self.report = Some(report);
            self.fetched_at = now;
            return true;
        }
        false
    }

    fn state(&self, at: Instant) -> &'static str {
        if self.pending.is_some() {
            return "pending";
        }
        if let Some((when, ok)) = self.outcome
            && at.duration_since(when) < Duration::from_secs(5)
        {
            return if ok { "success" } else { "failed" };
        }
        "idle"
    }
}

struct Target<'a> {
    key: String,
    serial: &'a str,
    tracker: Option<(u8, [u8; 6])>,
    live: Option<&'a TrackerHardwareMeta>,
}

fn targets(snapshot: &OverviewSnapshot) -> impl Iterator<Item = Target<'_>> {
    let receivers = snapshot
        .dongles
        .iter()
        .filter(|d| d.connected && d.hardware.protocol_version == Some(2))
        .map(|d| Target {
            key: format!("dongle:{}", d.id.0),
            serial: &d.id.0,
            tracker: None,
            live: None,
        });
    let trackers = snapshot.trackers.iter().filter_map(|row| {
        let TrackerIdentity::Persistent(id @ HardwareTrackerId::HidRadio { wireless_addr }) =
            &row.identity
        else {
            return None;
        };
        if row.status != TrackerStatus::Active(ActiveStatus::Ok) {
            return None;
        }
        let hw = row.hardware.as_deref()?;
        Some(Target {
            key: id.to_string(),
            serial: &row.dongle_id.as_ref()?.0,
            tracker: Some((hw.pairing_id?, *wireless_addr)),
            live: Some(hw),
        })
    });
    receivers.chain(trackers)
}

pub(super) struct FirmwareCache {
    path: PathBuf,
    devices: BTreeMap<String, Device>,
    next_poll: Instant,
    next_background: Instant,
    dirty: bool,
}

impl FirmwareCache {
    pub(super) fn load(dir: &Path) -> Self {
        let path = dir.join("hid_firmware.json");
        let devices = fs::read(&path)
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default();
        let now = Instant::now();
        Self {
            path,
            devices,
            next_poll: now,
            next_background: now,
            dirty: false,
        }
    }

    pub(super) fn take_save(
        &mut self,
    ) -> Option<impl FnOnce() -> Result<(), String> + Send + 'static + use<>> {
        if !std::mem::take(&mut self.dirty) {
            return None;
        }
        let path = self.path.clone();
        let data = serde_json::to_vec(&self.devices).expect("firmware fields are JSON scalars");
        Some(move || {
            fs::create_dir_all(path.parent().unwrap()).map_err(|err| err.to_string())?;
            atomic_replace(&path, &data).map_err(|err| err.to_string())
        })
    }

    pub(super) fn tick(&mut self, engine: &EngineHandle, at: Instant, busy: bool) {
        if at < self.next_poll {
            return;
        }
        self.next_poll = at + Duration::from_secs(1);
        let snapshot = engine.overview_snapshot();
        self.scan(
            at,
            now_secs(),
            busy,
            targets(&snapshot).filter(|t| engine.supports_hid_firmware(t.serial)),
            |serial, tracker| engine.query_hid_firmware(serial, tracker),
        );
    }

    fn scan<'a>(
        &mut self,
        at: Instant,
        now: u64,
        busy: bool,
        online: impl Iterator<Item = Target<'a>>,
        mut query: impl FnMut(&'a str, Option<(u8, [u8; 6])>) -> Option<Receiver<FirmwareInfo>>,
    ) {
        let mut can_refresh = !busy
            && at >= self.next_background
            && !self.devices.values().any(|d| d.pending.is_some());
        for entry in self.devices.values_mut() {
            entry.seen = false;
        }
        for target in online {
            let entry = self.devices.entry(target.key).or_default();
            self.dirty |= entry.observe(at, now, target.live);
            self.dirty |= entry.receive(at, now, target.live);
            if can_refresh && entry.ready(Reason::Background, at, now) {
                entry.start(at, query(target.serial, target.tracker));
                self.next_background = at + BACKGROUND_SPACING;
                can_refresh = false;
            }
        }
        for entry in self.devices.values_mut().filter(|entry| !entry.seen) {
            self.dirty |= entry.disconnect(now);
        }
    }

    pub(super) fn apply(&self, key: &str, live: Option<&TrackerHardwareMeta>, value: &mut Value) {
        let Some(entry) = self.devices.get(key) else {
            return;
        };
        if live.is_some_and(|hw| hw.bootloader_version.is_some()) {
            return;
        }
        if let Some(report) = &entry.report
            && report.matches(live)
            && let Value::Object(fields) =
                serde_json::to_value(report).expect("firmware fields are JSON scalars")
        {
            value.as_object_mut().unwrap().extend(fields);
        }
        if entry.online_since.is_some() {
            value["firmwareQueryState"] = entry.state(Instant::now()).into();
        }
    }
}

impl DangoFbtEngineSession {
    pub(super) fn request_device_firmware_impl(&self, kind: &str, id: String, force: bool) {
        let key = match kind {
            "tracker" => id,
            "dongle" => format!("dongle:{id}"),
            _ => return,
        };
        let mut overview = self.overview.borrow_mut();
        let Some(engine) = overview.bridge.engine().cloned() else {
            return;
        };
        let snapshot = engine.overview_snapshot();
        let Some(target) =
            targets(&snapshot).find(|t| t.key == key && t.tracker.is_some() == (kind == "tracker"))
        else {
            return;
        };
        if !engine.supports_hid_firmware(target.serial) {
            return;
        }
        let now = now_secs();
        let cache = &mut overview.firmware;
        let at = Instant::now();
        let entry = cache.devices.entry(key).or_default();
        cache.dirty |= entry.observe(at, now, target.live);
        let reason = if force {
            Reason::Manual
        } else {
            Reason::Detail
        };
        if entry.ready(reason, at, now) {
            entry.start(at, engine.query_hid_firmware(target.serial, target.tracker));
            cache.next_background = at + BACKGROUND_SPACING;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::TestConfigDir;
    use super::*;
    use serde_json::json;
    use std::sync::mpsc;

    fn response() -> FirmwareInfo {
        FirmwareInfo {
            firmware_version: "1.2.3".into(),
            firmware_date: "2026-12-17".into(),
            build_time: "13:04:26".into(),
            firmware_size: 0x12345,
            bootloader_type: 1,
            bootloader_version: Some([0, 11, 2]),
            ota_protocol_version: 1,
            board_target: "ria_r1/nrf52840".into(),
            flash_base: 0x1000,
        }
    }

    #[test]
    fn saved_report_survives_restart_and_failed_manual_refresh() {
        let dir = TestConfigDir::new();
        let mut cache = FirmwareCache::load(&dir.0);
        let at = Instant::now();
        let key = "dongle:rx1";
        let device = cache.devices.entry(key.into()).or_default();
        device.observe(at, 100, None);
        assert!(device.ready(Reason::Detail, at, 100));
        let (tx, rx) = mpsc::channel();
        device.start(at, Some(rx));
        assert_eq!(device.state(at), "pending");
        assert!(!device.ready(Reason::Manual, at, 100));
        assert!(!device.receive(at, 100, None));
        tx.send(response()).unwrap();
        cache.dirty = device.receive(at, 100, None);
        assert_eq!(device.state(at), "success");
        cache.take_save().unwrap()().unwrap();
        assert!(cache.take_save().is_none());
        let mut cache = FirmwareCache::load(&dir.0);
        let mut metadata = json!({"protocolVersion": 2, "customName": "Desk"});
        cache.apply("dongle:rx2", None, &mut metadata);
        assert!(metadata["boardTarget"].is_null());
        cache.apply(key, None, &mut metadata);
        assert_eq!(metadata["firmwareDate"], "2026-12-17");
        assert_eq!(metadata["buildTime"], "13:04:26");
        assert_eq!(metadata["firmwareVersion"], "1.2.3");
        assert_eq!(metadata["boardTarget"], "ria_r1/nrf52840");
        assert_eq!(metadata["bootloaderType"], "UF2");
        assert_eq!(metadata["bootloaderVersion"], "0.11.2");
        assert_eq!(metadata["firmwareSize"], 0x12345);
        assert_eq!(metadata["flashBase"], "0x00001000");
        assert_eq!(metadata["otaProtocolVersion"], 1);
        assert_eq!(metadata["protocolVersion"], 2);
        assert_eq!(metadata["customName"], "Desk");
        assert!(metadata["firmwareQueryState"].is_null());
        let device = cache.devices.get_mut(key).unwrap();
        device.observe(at, 101, None);
        assert!(!device.ready(Reason::Detail, at, 101));
        assert!(device.ready(Reason::Detail, at, 100 + CACHE_SECS));
        assert!(device.ready(Reason::Manual, at, 101));
        let (tx, rx) = mpsc::channel();
        device.start(at, Some(rx));
        drop(tx);
        assert!(!device.receive(at, 102, None));
        assert_eq!(device.state(at), "failed");
        assert!(!device.ready(Reason::Detail, at, 100 + CACHE_SECS));
        assert!(device.ready(Reason::Detail, at + RETRY, 100 + CACHE_SECS));
        assert!(device.ready(Reason::Manual, at, 102));
        let mut metadata = json!({});
        cache.apply(key, None, &mut metadata);
        assert_eq!(metadata["bootloaderVersion"], "0.11.2");
        assert_eq!(metadata["firmwareQueryState"], "failed");
    }

    #[test]
    fn changed_tracker_build_invalidates_old_data_and_rejects_late_reply() {
        let at = Instant::now();
        let mut device = Device {
            report: Some(response().into()),
            ..Device::default()
        };
        let mut live = TrackerHardwareMeta::default();
        device.observe(at, 100, Some(&live));
        assert!(!device.ready(Reason::Detail, at, 100));
        let (tx, rx) = mpsc::channel();
        device.start(at, Some(rx));
        live.firmware_date = Some("2026-12-18".into());
        assert!(device.observe(at, 101, Some(&live)));
        tx.send(response()).unwrap();
        assert!(!device.receive(at, 102, Some(&live)));
        assert!(device.report.is_none());
        assert!(!device.ready(Reason::Detail, at, 103));
        live.firmware_date = None;
        live.firmware = "1.2.4".into();
        assert!(!Report::from(response()).matches(Some(&live)));
    }

    #[test]
    fn offline_return_requires_stability_and_staggers_one_shot_queries() {
        let dir = TestConfigDir::new();
        let mut cache = FirmwareCache::load(&dir.0);
        let start = Instant::now();
        let mut sent = vec![];
        let mut tick = |seconds: u64, online: bool, busy: bool| {
            let routes = ["rx1", "rx2"]
                .into_iter()
                .filter(|_| online)
                .map(|serial| Target {
                    key: format!("dongle:{serial}"),
                    serial,
                    tracker: None,
                    live: None,
                });
            cache.scan(
                start + Duration::from_secs(seconds),
                seconds,
                busy,
                routes,
                |serial, _| {
                    sent.push((serial, seconds));
                    let (tx, rx) = mpsc::channel();
                    tx.send(response()).unwrap();
                    Some(rx)
                },
            );
        };
        tick(0, true, false);
        tick(90, true, false);
        tick(100, false, false);
        tick(699, true, false);
        tick(800, true, false);
        tick(801, false, false);
        tick(1401, true, false);
        tick(1460, true, false);
        tick(1461, false, false);
        tick(1465, true, false);
        tick(1524, true, false);
        tick(1525, true, true);
        tick(1526, true, false);
        tick(1527, true, false);
        tick(1555, true, false);
        tick(1556, true, false);
        tick(1557, true, false);
        tick(3600, true, false);
        assert_eq!(sent, [("rx1", 1526), ("rx2", 1556)]);
    }

    #[test]
    fn foreground_query_covers_the_return_and_disconnection_cancels_it() {
        let at = Instant::now();
        let mut device = Device::default();
        device.observe(at, 1, None);
        device.disconnect(2);
        device.observe(at, 602, None);
        assert!(device.ready(Reason::Background, at + STABLE, 662));
        let (tx, rx) = mpsc::channel();
        device.start(at, Some(rx));
        tx.send(response()).unwrap();
        assert!(device.receive(at, 603, None));
        assert!(!device.ready(Reason::Background, at + STABLE, 662));
        let (tx, rx) = mpsc::channel();
        device.start(at, Some(rx));
        assert!(device.disconnect(670));
        assert!(tx.send(response()).is_err());
    }
}
