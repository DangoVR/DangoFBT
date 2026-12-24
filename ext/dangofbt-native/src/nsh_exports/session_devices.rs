use std::num::NonZeroU64;
use std::time::Duration;

use dangofbt_domain::{Command, ProfileEpoch, TrackerIdentity, TrackerKey};
use dangofbt_host::{FirmwareOtaTarget, TelemetryTopic};
use nsh_core::JsonValue;
use serde_json::{Map, json};

use super::DangoFbtEngineSession;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use super::formatters::{SerialDeviceMatchIndex, serial_json};
use super::formatters::{
    dongle_metadata, firmware_job_json, firmware_target_json, tracker_metadata,
    tracker_network_addresses,
};
use super::ui_state::decimate_imu_samples;
use super::wire::{WireBone, wire_object};

impl DangoFbtEngineSession {
    pub(super) fn get_pending_wifi_devices_impl(&self) -> JsonValue {
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return JsonValue::Array(Vec::new());
        };
        JsonValue::Array(
            engine
                .pending_wifi_devices()
                .into_iter()
                .map(|device| {
                    wire_object([
                        ("id", device.id.as_ref().into()),
                        ("name", device.id.as_ref().into()),
                        ("address", device.remote.ip().to_string().into()),
                    ])
                })
                .collect(),
        )
    }

    pub(super) fn decide_wifi_device_impl(
        &mut self,
        id: String,
        decision: String,
    ) -> Result<JsonValue, String> {
        match decision.as_str() {
            "accept" => {
                self.run_command(Command::AllowWifiDevice {
                    mac_or_host: id.into_boxed_str(),
                })?;
            }
            "ignore" => {
                if let Some(engine) = self.overview.borrow().bridge.engine() {
                    engine.dismiss_wifi_device(&id);
                }
            }
            _ => return Err(format!("unknown Wi-Fi decision: {decision}")),
        }
        Ok(self.get_pending_wifi_devices_impl())
    }

    pub(super) fn firmware_targets_impl(&self) -> JsonValue {
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return JsonValue::Array(Vec::new());
        };
        JsonValue::Array(
            engine
                .firmware_targets()
                .into_iter()
                .map(firmware_target_json)
                .collect(),
        )
    }

    pub(super) fn firmware_jobs_impl(&self) -> JsonValue {
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return JsonValue::Array(Vec::new());
        };
        JsonValue::Array(
            engine
                .firmware()
                .jobs()
                .into_iter()
                .map(firmware_job_json)
                .collect(),
        )
    }

    pub(super) fn firmware_stage_local_image_impl(
        &self,
        name: String,
        bytes: Vec<u8>,
    ) -> Result<JsonValue, String> {
        let overview = self.overview.borrow();
        let engine = overview.bridge.engine().ok_or("engine not attached")?;
        let staged = engine.firmware().stage_local_image(name, bytes)?;
        Ok(wire_object([
            ("artifactId", staged.artifact_id.as_ref().into()),
            ("label", staged.label.as_ref().into()),
        ]))
    }

    pub(super) fn firmware_enqueue_ota_impl(
        &self,
        targets: JsonValue,
        artifact_id: String,
        version: String,
    ) -> Result<JsonValue, String> {
        let overview = self.overview.borrow();
        let engine = overview.bridge.engine().ok_or("engine not attached")?;
        let items = targets.as_array().ok_or("targets must be an array")?;
        let mut parsed = Vec::with_capacity(items.len());
        for item in items {
            let id = item
                .get("id")
                .and_then(JsonValue::as_str)
                .ok_or("missing target id")?;
            let label = item.get("label").and_then(JsonValue::as_str).unwrap_or(id);
            let host = item
                .get("host")
                .and_then(JsonValue::as_str)
                .ok_or("missing target host")?;
            let port = item
                .get("port")
                .and_then(JsonValue::as_u64)
                .and_then(|p| u16::try_from(p).ok())
                .unwrap_or(dangofbt_host::esp_ota::OTA_PORT);
            let board_id = item
                .get("boardId")
                .and_then(JsonValue::as_str)
                .map(Box::from);
            parsed.push(FirmwareOtaTarget {
                id: id.into(),
                label: label.into(),
                host: host.into(),
                port,
                board_id,
            });
        }
        let jobs = engine.enqueue_firmware_ota(parsed, &artifact_id, version)?;
        Ok(JsonValue::Array(
            jobs.into_iter().map(firmware_job_json).collect(),
        ))
    }

    pub(super) fn firmware_retry_impl(&self, job_id: String) -> Result<JsonValue, String> {
        let overview = self.overview.borrow();
        let engine = overview.bridge.engine().ok_or("engine not attached")?;
        let jobs = engine.retry_firmware_job(&job_id)?;
        Ok(JsonValue::Array(
            jobs.into_iter().map(firmware_job_json).collect(),
        ))
    }

    #[cfg(any(target_os = "android", target_os = "ios"))]
    fn empty_serial_json() -> JsonValue {
        wire_object([
            ("ports", JsonValue::Array(Vec::new())),
            ("offlineLoggedPorts", JsonValue::Array(Vec::new())),
            ("selection", JsonValue::Null),
            ("viewedPort", JsonValue::Null),
            ("openedPort", JsonValue::Null),
            ("reconnecting", false.into()),
            ("linesRevision", 0.0.into()),
            ("lineCount", 0u64.into()),
            ("lines", JsonValue::Array(Vec::new())),
            (
                "wifiScan",
                wire_object([
                    ("status", "idle".into()),
                    ("networks", JsonValue::Array(Vec::new())),
                ]),
            ),
            ("error", JsonValue::Null),
        ])
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn serial_match_index(&self) -> SerialDeviceMatchIndex {
        let mut index = SerialDeviceMatchIndex::default();
        if let Ok(snapshot) = self.config_snapshot() {
            for (id, cfg) in &snapshot.devices().dongles {
                let key = id.trim().to_ascii_uppercase();
                if !key.is_empty() {
                    let custom = cfg
                        .custom_name
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned);
                    index.dongles.insert(key, (id.clone(), custom));
                }
            }
        }
        let overview = self.overview.borrow();
        if let Some(engine) = overview.bridge.engine() {
            for row in &engine.overview_snapshot().dongles {
                let id = row.id.0.as_ref();
                let key = id.trim().to_ascii_uppercase();
                if key.is_empty() {
                    continue;
                }
                let fallback_model = row
                    .hardware
                    .model
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned);
                index
                    .dongles
                    .entry(key)
                    .and_modify(|(_, name)| {
                        if name.is_none() {
                            *name = fallback_model.clone();
                        }
                    })
                    .or_insert_with(|| (id.to_owned(), fallback_model));
            }
        }
        index
    }

    pub(super) fn serial_start_impl(
        &mut self,
        selection: Option<String>,
        baud: u32,
    ) -> Result<JsonValue, String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let matches = self.serial_match_index();
            self.serial
                .start(selection.as_deref(), baud)
                .map(|snap| serial_json(snap, &matches))
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (selection, baud);
            Err("USB serial console is not supported on this mobile platform".into())
        }
    }

    pub(super) fn serial_resume_after_tool_impl(
        &mut self,
        selection: Option<String>,
        baud: u32,
    ) -> Result<JsonValue, String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let matches = self.serial_match_index();
            self.serial
                .resume_after_tool(selection.as_deref(), baud)
                .map(|snap| serial_json(snap, &matches))
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (selection, baud);
            Err("USB serial console is not supported on this mobile platform".into())
        }
    }

    pub(super) fn serial_poll_impl(&mut self) -> JsonValue {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let matches = self.serial_match_index();
            serial_json(self.serial.poll(), &matches)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            Self::empty_serial_json()
        }
    }

    pub(super) fn serial_poll_status_impl(&mut self) -> JsonValue {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let matches = self.serial_match_index();
            serial_json(self.serial.poll_status(), &matches)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            Self::empty_serial_json()
        }
    }

    pub(super) fn serial_inspect_impl(&mut self, port: Option<String>) -> JsonValue {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let matches = self.serial_match_index();
            serial_json(self.serial.inspect_port(port.as_deref()), &matches)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = port;
            Self::empty_serial_json()
        }
    }

    pub(super) fn serial_send_command_impl(
        &mut self,
        port: String,
        command: String,
    ) -> Result<(), String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            self.serial.send_command(&port, &command)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (port, command);
            Err("USB serial console is not supported on this mobile platform".into())
        }
    }

    pub(super) fn serial_send_raw_command_impl(
        &mut self,
        port: String,
        command: String,
    ) -> Result<(), String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            self.serial.send_raw_command(&port, &command)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (port, command);
            Err("USB serial console is not supported on this mobile platform".into())
        }
    }

    pub(super) fn serial_disconnect_impl(&mut self) -> JsonValue {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let matches = self.serial_match_index();
            serial_json(self.serial.disconnect(), &matches)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            Self::empty_serial_json()
        }
    }

    pub(super) fn serial_close_session_impl(&mut self) -> JsonValue {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let matches = self.serial_match_index();
            serial_json(self.serial.close_keeping_history(), &matches)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            Self::empty_serial_json()
        }
    }

    pub(super) fn serial_pause_for_tool_impl(&mut self) -> JsonValue {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let matches = self.serial_match_index();
            serial_json(self.serial.pause_for_tool(), &matches)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            Self::empty_serial_json()
        }
    }

    pub(super) fn serial_export_logs_impl(&self, content: String) -> Result<String, String> {
        let dir = self.config.directory().join("logs");
        std::fs::create_dir_all(&dir).map_err(|err| format!("create logs dir: {err}"))?;
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let path = dir.join(format!("serial-logs-{secs}.txt"));
        std::fs::write(&path, content.as_bytes())
            .map_err(|err| format!("write {}: {err}", path.display()))?;
        Ok(path.display().to_string())
    }

    pub(super) fn serial_set_wifi_impl(
        &mut self,
        port: String,
        ssid: String,
        password: String,
    ) -> Result<(), String> {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            self.serial.set_wifi(&port, &ssid, &password)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = (port, ssid, password);
            Err("USB serial provisioning is not supported on this mobile platform".into())
        }
    }

    pub(super) fn serial_clear_impl(&mut self, port: Option<String>) {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        self.serial.clear_port(port.as_deref());
        #[cfg(any(target_os = "android", target_os = "ios"))]
        let _ = port;
    }

    pub(super) fn serial_stop_impl(&mut self) {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        self.serial.stop();
    }

    pub(super) fn allow_wifi_discovery_impl(
        &self,
        mac_or_any: Option<String>,
        duration_secs: u32,
    ) -> Result<(), String> {
        let overview = self.overview.borrow();
        let engine = overview.bridge.engine().ok_or("engine not attached")?;
        engine
            .allow_wifi_device(
                mac_or_any.as_deref(),
                Duration::from_secs(u64::from(duration_secs)),
            )
            .map_err(|err| err.to_string())
    }

    pub(super) fn rename_dongle_impl(
        &mut self,
        dongle_id: String,
        name: Option<String>,
    ) -> Result<(), String> {
        if dongle_id.trim().is_empty() {
            return Err("missing dongle id".into());
        }
        let name = name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(Box::from);
        self.run_command(Command::RenameDongle {
            id: dongle_id.into_boxed_str(),
            name,
        })
    }

    pub(super) fn rename_tracker_impl(
        &mut self,
        persistent_id: String,
        name: Option<String>,
    ) -> Result<(), String> {
        let name = name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(Box::from);
        self.run_command(Command::RenameTracker {
            id: persistent_id.into_boxed_str(),
            name,
        })
    }

    pub(super) fn get_local_ip_impl(&self) -> Option<String> {
        self.overview
            .borrow()
            .bridge
            .engine()
            .and_then(|engine| engine.local_ip())
            .map(|ip| ip.to_string())
    }

    pub(super) fn read_tracker_imu_impl(
        &self,
        slot: u32,
        generation: u64,
        cursor: f64,
        min_interval_ms: f64,
    ) -> JsonValue {
        let Some(generation) = NonZeroU64::new(generation) else {
            return json!({
                "cursor": cursor.max(0.0),
                "nowMs": 0.0,
                "dropped": 0,
                "samples": [],
            });
        };
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return json!({
                "cursor": cursor.max(0.0),
                "nowMs": 0.0,
                "dropped": 0,
                "samples": [],
            });
        };
        let key = TrackerKey { slot, generation };
        let mut next_cursor = if cursor.is_finite() && cursor >= 0.0 {
            cursor as u64
        } else {
            0
        };
        let mut raw_batch = Vec::new();
        let dropped = engine.read_telemetry_ring(
            &TelemetryTopic::TrackerImu(key),
            &mut next_cursor,
            &mut raw_batch,
        );
        let samples = decimate_imu_samples(&raw_batch, min_interval_ms);
        json!({
            "cursor": next_cursor,
            "nowMs": engine.now_ms(),
            "dropped": dropped,
            "samples": samples,
        })
    }

    pub(super) fn read_tracker_radio_impl(
        &self,
        slot: u32,
        generation: u64,
        cursor: f64,
    ) -> JsonValue {
        let Some(generation) = NonZeroU64::new(generation) else {
            return json!({
                "nextCursor": cursor.max(0.0),
                "nowMs": 0.0,
                "dropped": 0,
                "samples": [],
            });
        };
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return json!({
                "nextCursor": cursor.max(0.0),
                "nowMs": 0.0,
                "dropped": 0,
                "samples": [],
            });
        };
        let key = TrackerKey { slot, generation };
        let mut next_cursor = if cursor.is_finite() && cursor >= 0.0 {
            cursor as u64
        } else {
            0
        };
        let mut raw_batch = Vec::new();
        let dropped = engine.read_tracker_radio(key, &mut next_cursor, &mut raw_batch);
        let samples: Vec<JsonValue> = raw_batch
            .into_iter()
            .map(|sample| {
                let loss_fraction = sample
                    .loss_pct
                    .filter(|v| v.is_finite())
                    .map(|pct| (pct / 100.0).clamp(0.0, 1.0));
                json!({
                    "timestampMs": sample.timestamp_ms,
                    "rssiDbm": sample.rssi_dbm,
                    "lossPct": loss_fraction,
                    "totalPacketsReceived": sample.total_packets_received,
                    "totalPacketsLost": sample.total_packets_lost,
                })
            })
            .collect();
        json!({
            "nextCursor": next_cursor,
            "nowMs": engine.now_ms(),
            "dropped": dropped,
            "samples": samples,
        })
    }

    pub(super) fn get_device_metadata_impl(&self) -> JsonValue {
        let snapshot = match self.config_snapshot() {
            Ok(snapshot) => snapshot,
            Err(error) => return json!({ "dongles": {}, "trackers": {}, "error": error }),
        };
        let devices = snapshot.devices();
        let mut dongles = Map::new();
        let mut trackers = Map::new();
        let listeners = self.overview.borrow();
        if let Some(engine) = listeners.bridge.engine() {
            let overview = engine.overview_snapshot();
            let udp_peers = engine.udp_peer_addrs();
            for row in &overview.dongles {
                let id = row.id.0.as_ref();
                dongles.insert(
                    id.to_owned(),
                    dongle_metadata(devices.dongles.get(id), Some(&row.hardware)),
                );
            }
            for row in &overview.trackers {
                if let TrackerIdentity::Persistent(hardware_id) = &row.identity {
                    let id = hardware_id.to_string();
                    let (ip, mac) = tracker_network_addresses(Some(hardware_id), &udp_peers);
                    let mut metadata = tracker_metadata(
                        devices.trackers.get(&id),
                        row.hardware.as_deref(),
                        ip.as_deref(),
                        mac.as_deref(),
                    );
                    listeners
                        .firmware
                        .apply(&id, row.hardware.as_deref(), &mut metadata);
                    trackers.insert(id, metadata);
                }
            }
        }
        for (id, config) in &devices.dongles {
            if !dongles.contains_key(id) {
                dongles.insert(id.clone(), dongle_metadata(Some(config), None));
            }
        }
        for (id, config) in &devices.trackers {
            if !trackers.contains_key(id) {
                let mut metadata = tracker_metadata(Some(config), None, None, None);
                listeners.firmware.apply(id, None, &mut metadata);
                trackers.insert(id.clone(), metadata);
            }
        }
        for (serial, metadata) in &mut dongles {
            listeners
                .firmware
                .apply(&format!("dongle:{serial}"), None, metadata);
        }
        wire_object([
            ("dongles", JsonValue::Object(dongles)),
            ("trackers", JsonValue::Object(trackers)),
        ])
    }

    pub(super) fn set_tracker_magnetometer_impl(
        &mut self,
        persistent_id: String,
        enabled: bool,
    ) -> Result<(), String> {
        if persistent_id.trim().is_empty() {
            return Err("missing tracker id".into());
        }
        self.run_command(Command::SetTrackerMagnetometer {
            id: persistent_id.into_boxed_str(),
            enabled,
        })
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "NSH FFI export uses flat scalar parameters"
    )]
    pub(super) fn set_tracker_bone_offset_impl(
        &mut self,
        slot: u32,
        generation: u32,
        epoch: u32,
        bone: String,
        x: f64,
        y: f64,
        z: f64,
    ) -> Result<(), String> {
        let generation = NonZeroU64::new(u64::from(generation)).ok_or("invalid tracker key")?;
        let parsed_bone = serde_json::from_value::<WireBone>(JsonValue::String(bone))
            .map_err(|err| format!("invalid bone: {err}"))?
            .0;
        self.run_command(Command::SetTrackerBoneOffset {
            tracker: TrackerKey { slot, generation },
            epoch: ProfileEpoch(u64::from(epoch)),
            bone: parsed_bone,
            offset: [x as f32, y as f32, z as f32],
        })
    }

    pub(super) fn forget_wifi_device_impl(&mut self, mac_or_host: String) -> Result<(), String> {
        if mac_or_host.trim().is_empty() {
            return Err("missing Wi-Fi device id".into());
        }
        self.run_command(Command::ForgetWifiDevice {
            mac_or_host: mac_or_host.into_boxed_str(),
        })
    }
}
