//! Single-use, TTL-bounded session calibration handoff across quick restarts when
//! `driverConfig.keepOutputOnExit` is enabled.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::time::Duration;

use dangofbt_domain::{
    Bone, HardwareTrackerId, Metres, MonoTime, Rotation, TrackerIdentity, TrackerKey, WorldSpace,
};
use dangofbt_solver::SkeletonSolver;
use dangofbt_state::{JointAxesConfig, MountingMethod};

use super::World;

/// Wire schema version for `session_handoff.json`.
pub const SESSION_HANDOFF_VERSION: u32 = 1;
/// Maximum wall-clock age for a restart handoff snapshot (5 minutes).
pub const SESSION_HANDOFF_TTL_MS: u64 = 300_000;
/// Maximum time after startup during which reconnecting trackers may claim pending handoff entries.
pub const SESSION_HANDOFF_CONNECT_WINDOW: Duration = Duration::from_secs(60);
/// Maximum tolerable forward clock skew between saved timestamp and startup clock.
const SESSION_HANDOFF_MAX_FUTURE_SKEW_MS: u64 = 60_000;

/// Per-tracker live calibration captured for restart handoff.
#[derive(Debug, Clone, PartialEq, bincode::Encode, bincode::Decode)]
pub struct SessionHandoffTracker {
    pub body_part: Bone,
    pub attitude_alignment: [f32; 4],
    pub heading_correction: [f32; 4],
    pub heading_alignment: Option<[f32; 4]>,
    pub mounting_method: Option<MountingMethod>,
    pub joint_axes: JointAxesConfig,
    pub last_boot_nonce: Option<u32>,
}

/// Versioned, single-use restart calibration snapshot written to `session_handoff.json`.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionHandoff {
    pub version: u32,
    pub saved_at_unix_ms: u64,
    pub floor_level_m: Option<f32>,
    /// Eye height at the time of headset-based inference. Missing for absolute and legacy floors.
    pub floor_eye_height_m: Option<f32>,
    pub trackers: BTreeMap<String, SessionHandoffTracker>,
}

impl SessionHandoff {
    /// Returns whether this snapshot matches the current schema and is within the restart TTL.
    #[must_use]
    pub const fn is_fresh(&self, now_unix_ms: u64) -> bool {
        self.version == SESSION_HANDOFF_VERSION
            && now_unix_ms.saturating_sub(self.saved_at_unix_ms) <= SESSION_HANDOFF_TTL_MS
            && self.saved_at_unix_ms.saturating_sub(now_unix_ms)
                <= SESSION_HANDOFF_MAX_FUTURE_SKEW_MS
    }

    /// Serializes this handoff snapshot to compact JSON.
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut out = String::with_capacity(256 + self.trackers.len() * 220);
        let _ = write!(
            out,
            "{{\"version\":{},\"savedAtUnixMs\":{}",
            self.version, self.saved_at_unix_ms
        );
        if let Some(floor) = self.floor_level_m.filter(|v| v.is_finite()) {
            let _ = write!(out, ",\"floorLevelM\":{floor}");
            if let Some(eye) = self.floor_eye_height_m.filter(|v| v.is_finite()) {
                let _ = write!(out, ",\"floorEyeHeightM\":{eye}");
            }
        }
        out.push_str(",\"trackers\":{");
        for (idx, (id, entry)) in self.trackers.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            push_json_string(&mut out, id);
            out.push(':');
            encode_tracker_entry(&mut out, entry);
        }
        out.push_str("}}");
        out
    }

    /// Parses and validates a `session_handoff.json` payload.
    ///
    /// # Errors
    ///
    /// Returns a descriptive error string when the JSON is malformed, uses an unsupported
    /// schema version, or contains invalid bones or non-finite quaternions.
    pub fn from_json(raw: &str) -> Result<Self, String> {
        let mut parser = JsonParser::new(raw);
        let root = parser.parse_object()?;
        parser.expect_eof()?;

        let version = root
            .get("version")
            .and_then(JsonValue::as_u64)
            .and_then(|v| u32::try_from(v).ok())
            .ok_or_else(|| "missing or invalid handoff version".to_owned())?;
        if version != SESSION_HANDOFF_VERSION {
            return Err(format!("unsupported handoff version {version}"));
        }
        let saved_at_unix_ms = root
            .get("savedAtUnixMs")
            .and_then(JsonValue::as_u64)
            .ok_or_else(|| "missing or invalid savedAtUnixMs".to_owned())?;
        let optional_metres = |key: &str| match root.get(key) {
            None | Some(JsonValue::Null) => Ok(None),
            Some(val) => val
                .as_f32()
                .filter(|v| v.is_finite())
                .map(Some)
                .ok_or_else(|| format!("invalid {key}")),
        };
        let floor_level_m = optional_metres("floorLevelM")?;
        let floor_eye_height_m = optional_metres("floorEyeHeightM")?;

        let mut trackers = BTreeMap::new();
        if let Some(trackers_val) = root.get("trackers") {
            let map = trackers_val
                .as_object()
                .ok_or_else(|| "invalid trackers object".to_owned())?;
            for (raw_id, val) in map {
                let canonical_id = raw_id
                    .parse::<HardwareTrackerId>()
                    .map(|id| id.to_string())
                    .unwrap_or_else(|_| raw_id.clone());
                let entry = decode_tracker_entry(val)?;
                trackers.insert(canonical_id, entry);
            }
        }

        Ok(Self {
            version,
            saved_at_unix_ms,
            floor_level_m,
            floor_eye_height_m,
            trackers,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
struct HandoffFloor {
    level: f32,
    eye_height: Option<f32>,
}

/// World-owned runtime state tracking calibrated trackers for restart handoff and pending restores.
#[derive(Debug, Default, Clone, bincode::Encode, bincode::Decode)]
pub(crate) struct SessionHandoffState {
    active_entries: BTreeMap<String, SessionHandoffTracker>,
    pending_restore: BTreeMap<String, SessionHandoffTracker>,
    pending_loaded_at: Option<MonoTime>,
    pending_floor: Option<HandoffFloor>,
    restored_boot_nonces: BTreeMap<TrackerKey, Option<u32>>,
    observed_boot_nonces: BTreeMap<TrackerKey, u32>,
    reboot_invalidated_ids: BTreeSet<String>,
    floor: Option<HandoffFloor>,
    revision: u64,
}

impl SessionHandoffState {
    pub(super) fn redact_recording(&mut self, aliases: &mut dangofbt_domain::RecordingAliases) {
        for entries in [&mut self.active_entries, &mut self.pending_restore] {
            *entries = std::mem::take(entries)
                .into_iter()
                .map(|(id, tracker)| (aliases.tracker(&id), tracker))
                .collect();
        }
        self.reboot_invalidated_ids = self
            .reboot_invalidated_ids
            .iter()
            .map(|id| aliases.tracker(id))
            .collect();
    }
}

impl World {
    /// Installs a freshly loaded single-use restart handoff into this world.
    ///
    /// Ignored when `driverConfig.keepOutputOnExit` is disabled. Floor level is staged and
    /// applied only once at least one pending tracker actually claims its handoff entry.
    pub(crate) fn install_pending_handoff(
        &mut self,
        handoff: SessionHandoff,
        loaded_at: MonoTime,
        _solver: &mut SkeletonSolver,
    ) {
        if !self.profiles.settings.driver_keep_output_on_exit() {
            return;
        }
        self.handoff.pending_restore = handoff.trackers;
        self.handoff.pending_loaded_at = Some(loaded_at);
        self.handoff.pending_floor = handoff
            .floor_level_m
            .filter(|v| v.is_finite())
            .map(|level| HandoffFloor {
                level,
                eye_height: handoff.floor_eye_height_m.filter(|v| v.is_finite()),
            });
    }

    /// Exports the current session calibration snapshot when `driverConfig.keepOutputOnExit`
    /// is enabled and at least one persistent tracker has an active full reset.
    #[must_use]
    pub(crate) fn export_session_handoff(
        &self,
        saved_at_unix_ms: u64,
        _floor_level_m: f32,
    ) -> Option<SessionHandoff> {
        if !self.profiles.settings.driver_keep_output_on_exit()
            || self.handoff.active_entries.is_empty()
        {
            return None;
        }
        let mut trackers = BTreeMap::new();
        for (id_str, entry) in &self.handoff.active_entries {
            if self.handoff.reboot_invalidated_ids.contains(id_str) {
                continue;
            }
            if let Ok(hw_id) = id_str.parse::<HardwareTrackerId>()
                && let Some(key) = self.trackers.by_hardware_id(&hw_id)
                && (self
                    .trackers
                    .calibration(key)
                    .is_some_and(|cal| cal.needs_full_reset)
                    || self
                        .inputs
                        .get(&key)
                        .is_some_and(|input| input.pending_unannounced_nonce.is_some()))
            {
                continue;
            }
            trackers.insert(id_str.clone(), entry.clone());
        }
        if trackers.is_empty() {
            return None;
        }
        Some(SessionHandoff {
            version: SESSION_HANDOFF_VERSION,
            saved_at_unix_ms,
            floor_level_m: self.handoff.floor.map(|floor| floor.level),
            floor_eye_height_m: self.handoff.floor.and_then(|floor| floor.eye_height),
            trackers,
        })
    }

    /// Records a calibrated floor height for inclusion in subsequent restart handoffs.
    pub(super) fn handoff_record_floor_level(&mut self, solver: &SkeletonSolver) {
        let floor = HandoffFloor {
            level: solver.floor_level().0,
            eye_height: solver.inferred_floor_eye_height().map(|eye| eye.0),
        };
        self.handoff.pending_floor = None;
        if floor.level.is_finite() && self.handoff.floor != Some(floor) {
            self.handoff.floor = Some(floor);
            self.handoff.revision = self.handoff.revision.wrapping_add(1);
        }
    }

    /// Monotonic counter incremented whenever the exported restart-handoff snapshot changes.
    #[must_use]
    pub(crate) const fn session_handoff_revision(&self) -> u64 {
        self.handoff.revision
    }

    /// Whether `driverConfig.keepOutputOnExit` is currently enabled in the active settings profile.
    #[must_use]
    pub(crate) fn keep_output_on_exit_enabled(&self) -> bool {
        self.profiles.settings.driver_keep_output_on_exit()
    }

    /// Clears unclaimed startup handoff entries without disturbing already-applied calibrations.
    pub(super) fn handoff_clear_pending(&mut self) {
        self.handoff.pending_restore.clear();
        self.handoff.pending_loaded_at = None;
        self.handoff.pending_floor = None;
    }

    /// Evicts `id` from both live export entries and unclaimed pending startup handoffs.
    pub(super) fn handoff_invalidate_hardware_id(&mut self, id: &HardwareTrackerId) {
        let key_str = id.to_string();
        self.handoff.pending_restore.remove(&key_str);
        if let Some(key) = self.trackers.by_hardware_id(id) {
            self.handoff.restored_boot_nonces.remove(&key);
        }
        if self.handoff.active_entries.remove(&key_str).is_some() {
            self.handoff.revision = self.handoff.revision.wrapping_add(1);
        }
    }

    /// Evicts all UDP trackers belonging to `device` (case-insensitive MAC/host) from handoff state.
    pub(super) fn handoff_invalidate_udp_device(&mut self, device: &str) {
        let matches_device = |id: &str| {
            id.strip_prefix("udp:")
                .and_then(|rest| rest.rsplit_once(':'))
                .is_some_and(|(host, _)| host.eq_ignore_ascii_case(device))
        };
        self.handoff
            .pending_restore
            .retain(|id, _| !matches_device(id));
        let before = self.handoff.active_entries.len();
        self.handoff
            .active_entries
            .retain(|id, _| !matches_device(id));
        if self.handoff.active_entries.len() != before {
            self.handoff.revision = self.handoff.revision.wrapping_add(1);
        }
    }

    /// Snapshots one calibrated persistent tracker into the in-memory restart handoff table.
    ///
    /// Maintained unconditionally on resets so enabling `keepOutputOnExit` mid-session after a
    /// reset still captures existing calibrated trackers on exit.
    pub(super) fn handoff_record_tracker(
        &mut self,
        key: TrackerKey,
        heading_override: Option<Rotation<WorldSpace, WorldSpace>>,
    ) {
        let Some(row) = self.trackers.get(key) else {
            return;
        };
        let TrackerIdentity::Persistent(id) = &row.identity else {
            return;
        };
        if matches!(id, HardwareTrackerId::Driver { .. }) {
            return;
        }
        let Some(body_part) = row.assigned_bone else {
            return;
        };
        let Some(cal) = self.trackers.calibration(key) else {
            return;
        };
        if cal.needs_full_reset {
            return;
        }
        let Some(input) = self.inputs.get(&key) else {
            return;
        };
        let heading = heading_override.unwrap_or_else(|| {
            input
                .yaw_smoothing
                .map_or(input.calibration.heading_correction, |s| s.to)
        });
        let (heading_alignment, mounting_method) = if !cal.needs_mounting_reset {
            let alignment = (cal.last_mounting_method != MountingMethod::Manual)
                .then(|| input.calibration.heading_alignment.xyzw());
            (alignment, Some(cal.last_mounting_method))
        } else {
            (None, None)
        };
        let entry = SessionHandoffTracker {
            body_part,
            attitude_alignment: input.calibration.attitude_alignment.xyzw(),
            heading_correction: heading.xyzw(),
            heading_alignment,
            mounting_method,
            joint_axes: JointAxesConfig {
                proximal: input.joint_axes.proximal,
                distal: input.joint_axes.distal,
            },
            last_boot_nonce: self.handoff.observed_boot_nonces.get(&key).copied(),
        };
        let key_str = id.to_string();
        self.handoff.reboot_invalidated_ids.remove(&key_str);
        if self.handoff.active_entries.get(&key_str) != Some(&entry) {
            self.handoff.active_entries.insert(key_str, entry);
            self.handoff.revision = self.handoff.revision.wrapping_add(1);
        }
    }

    /// Removes one tracker's entry from the live restart handoff table and restored-nonce watch.
    pub(super) fn handoff_clear_tracker(&mut self, key: TrackerKey) {
        self.handoff.restored_boot_nonces.remove(&key);
        if let Some(row) = self.trackers.get(key)
            && let TrackerIdentity::Persistent(id) = &row.identity
            && self
                .handoff
                .active_entries
                .remove(&id.to_string())
                .is_some()
        {
            self.handoff.revision = self.handoff.revision.wrapping_add(1);
        }
    }

    /// Marks `key` as reboot-invalidated in this process so same-process re-registration cannot
    /// silently fall back to stale persisted calibration until a fresh Full Reset occurs.
    pub(super) fn handoff_mark_reboot_invalidated(&mut self, key: TrackerKey) {
        self.handoff.restored_boot_nonces.remove(&key);
        if let Some(row) = self.trackers.get(key)
            && let TrackerIdentity::Persistent(id) = &row.identity
        {
            let key_str = id.to_string();
            self.handoff.pending_restore.remove(&key_str);
            self.handoff.reboot_invalidated_ids.insert(key_str.clone());
            if self.handoff.active_entries.remove(&key_str).is_some() {
                self.handoff.revision = self.handoff.revision.wrapping_add(1);
            }
        }
    }

    /// Returns whether `id` experienced a tracker reboot or `boot_nonce` mismatch in this session
    /// without a subsequent fresh Full Reset.
    #[must_use]
    pub(super) fn handoff_is_reboot_invalidated(&self, id: &HardwareTrackerId) -> bool {
        self.handoff
            .reboot_invalidated_ids
            .contains(&id.to_string())
    }

    /// Drops per-`TrackerKey` runtime nonce bookkeeping when a tracker row is removed,
    /// without clearing `active_entries` (which must survive `SessionClosed` on shutdown).
    pub(super) fn handoff_drop_key_runtime(&mut self, key: TrackerKey) {
        self.handoff.restored_boot_nonces.remove(&key);
        self.handoff.observed_boot_nonces.remove(&key);
    }

    pub(super) fn handoff_clear_automatic_mounting(&mut self) {
        let fixed = |id: &str| {
            self.profiles
                .devices
                .trackers
                .get(id)
                .is_some_and(|config| config.mounting_fixed)
        };
        let handoff = &mut self.handoff;
        handoff.pending_restore.retain(|id, _| fixed(id));
        handoff.restored_boot_nonces.retain(|key, _| {
            self.trackers
                .get(*key)
                .is_some_and(|row| row.mounting_fixed)
        });
        handoff.reboot_invalidated_ids.retain(|id| fixed(id));
        let before = handoff.active_entries.len();
        handoff.active_entries.retain(|id, _| fixed(id));
        if handoff.active_entries.len() != before {
            handoff.revision = handoff.revision.wrapping_add(1);
        }
        if handoff.active_entries.is_empty() {
            handoff.floor = None;
        }
        if handoff.pending_restore.is_empty() {
            self.handoff_clear_pending();
        }
    }

    /// Clears all restart handoff entries on config import.
    pub(super) fn handoff_clear_all(&mut self) {
        self.handoff_clear_pending();
        self.handoff.restored_boot_nonces.clear();
        self.handoff.reboot_invalidated_ids.clear();
        self.handoff.floor = None;
        if !self.handoff.active_entries.is_empty() {
            self.handoff.active_entries.clear();
            self.handoff.revision = self.handoff.revision.wrapping_add(1);
        }
    }

    /// Returns whether `key` is still awaiting its first tracker event to validate a startup
    /// handoff's `boot_nonce`.
    #[must_use]
    pub(super) fn handoff_has_unverified_restore(&self, key: TrackerKey) -> bool {
        self.handoff
            .restored_boot_nonces
            .get(&key)
            .is_some_and(|slot| slot.is_some())
    }

    /// Returns the last known `boot_nonce` associated with `key`, if any.
    #[must_use]
    pub(super) fn handoff_expected_boot_nonce(&self, key: TrackerKey) -> Option<u32> {
        if let Some(Some(nonce)) = self.handoff.restored_boot_nonces.get(&key).copied() {
            return Some(nonce);
        }
        if let Some(nonce) = self.handoff.observed_boot_nonces.get(&key).copied() {
            return Some(nonce);
        }
        let row = self.trackers.get(key)?;
        let TrackerIdentity::Persistent(id) = &row.identity else {
            return None;
        };
        self.handoff
            .active_entries
            .get(&id.to_string())
            .and_then(|entry| entry.last_boot_nonce)
    }

    /// Adopts a fresh `boot_nonce` minted when a tracker wakes from Wake-on-Motion sleep with
    /// continuous `.retained` fusion state, keeping calibration and restart handoff intact.
    pub(super) fn handoff_adopt_wom_boot_nonce(&mut self, key: TrackerKey, boot_nonce: u32) {
        if boot_nonce == 0 {
            return;
        }
        self.handoff.restored_boot_nonces.remove(&key);
        self.handoff.observed_boot_nonces.insert(key, boot_nonce);
        let mut changed = self
            .inputs
            .get_mut(&key)
            .and_then(|input| input.pending_unannounced_nonce.take())
            .is_some();
        if let Some(row) = self.trackers.get(key)
            && let TrackerIdentity::Persistent(id) = &row.identity
            && self
                .trackers
                .calibration(key)
                .is_some_and(|cal| !cal.needs_full_reset)
            && let Some(entry) = self.handoff.active_entries.get_mut(&id.to_string())
            && entry.last_boot_nonce != Some(boot_nonce)
        {
            entry.last_boot_nonce = Some(boot_nonce);
            changed = true;
        }
        if changed {
            self.handoff.revision = self.handoff.revision.wrapping_add(1);
        }
    }

    /// Withholds restart export until Power(Wake) confirms a changed nonce.
    pub(super) fn handoff_defer_boot_nonce(
        &mut self,
        key: TrackerKey,
        boot_nonce: u32,
        at: MonoTime,
    ) {
        let deadline = MonoTime::from_elapsed(
            at.as_duration() + super::tracker_input::UNANNOUNCED_WAKE_NONCE_WINDOW,
        );
        if let Some(input) = self.inputs.get_mut(&key) {
            input.silent_timeout_wake = false;
            input.pending_unannounced_nonce = Some((boot_nonce, deadline));
            self.handoff.revision = self.handoff.revision.wrapping_add(1);
        }
    }

    /// Records a legacy HID `boot_nonce` observed from `key`.
    ///
    /// Returns `true` when `key` was restored from a restart handoff (or held an active
    /// calibrated entry) with a different non-zero `boot_nonce`, indicating the tracker rebooted
    /// and its calibration must be invalidated.
    pub(super) fn handoff_observe_boot_nonce(&mut self, key: TrackerKey, boot_nonce: u32) -> bool {
        if self
            .inputs
            .get_mut(&key)
            .and_then(|input| input.pending_unannounced_nonce.take())
            .is_some()
        {
            self.handoff.revision = self.handoff.revision.wrapping_add(1);
        }
        if boot_nonce == 0 {
            return false;
        }
        self.handoff.observed_boot_nonces.insert(key, boot_nonce);
        if let Some(expected_slot) = self.handoff.restored_boot_nonces.get(&key).copied() {
            match expected_slot {
                Some(expected) if expected != boot_nonce => {
                    self.handoff_mark_reboot_invalidated(key);
                    return true;
                }
                Some(_) | None => {
                    self.handoff.restored_boot_nonces.remove(&key);
                }
            }
        }
        if let Some(row) = self.trackers.get(key)
            && let TrackerIdentity::Persistent(id) = &row.identity
        {
            let key_str = id.to_string();
            let mismatch = self
                .handoff
                .active_entries
                .get(&key_str)
                .and_then(|entry| entry.last_boot_nonce)
                .is_some_and(|prev| prev != boot_nonce);
            if mismatch {
                self.handoff_mark_reboot_invalidated(key);
                return true;
            }
            let calibrated = self
                .trackers
                .calibration(key)
                .is_some_and(|cal| !cal.needs_full_reset);
            if calibrated
                && let Some(entry) = self.handoff.active_entries.get_mut(&key_str)
                && entry.last_boot_nonce.is_none()
            {
                entry.last_boot_nonce = Some(boot_nonce);
                self.handoff.revision = self.handoff.revision.wrapping_add(1);
            }
        }
        false
    }

    /// Consumes a matching pending restart-handoff entry for `id` if still within the startup
    /// reconnect window and assigned to the same body part, applying any staged floor height on
    /// the first claimed tracker.
    pub(super) fn handoff_take_pending(
        &mut self,
        id: &HardwareTrackerId,
        bone: Option<Bone>,
        at: MonoTime,
        solver: &mut SkeletonSolver,
    ) -> Option<SessionHandoffTracker> {
        if !self.profiles.settings.driver_keep_output_on_exit() {
            self.handoff_clear_pending();
            return None;
        }
        let loaded_at = self.handoff.pending_loaded_at?;
        if at
            .checked_since(loaded_at)
            .is_none_or(|elapsed| elapsed > SESSION_HANDOFF_CONNECT_WINDOW)
        {
            self.handoff_clear_pending();
            return None;
        }
        let entry = self.handoff.pending_restore.remove(&id.to_string())?;
        if bone != Some(entry.body_part) {
            return None;
        }
        if let Some(floor) = self.handoff.pending_floor.take() {
            if let Some(eye) = floor.eye_height {
                solver.set_inferred_floor_level(Metres(floor.level), Metres(eye));
            } else {
                solver.set_floor_level(Metres(floor.level));
            }
            self.handoff_record_floor_level(solver);
        }
        Some(entry)
    }

    /// Marks `key` as restored from `entry`, enabling `boot_nonce` mismatch detection and
    /// preserving the entry for chained back-to-back restarts.
    pub(super) fn handoff_mark_restored(
        &mut self,
        key: TrackerKey,
        id: &HardwareTrackerId,
        entry: SessionHandoffTracker,
    ) {
        self.handoff
            .restored_boot_nonces
            .insert(key, entry.last_boot_nonce);
        if let Some(nonce) = entry.last_boot_nonce {
            self.handoff.observed_boot_nonces.insert(key, nonce);
        }
        let key_str = id.to_string();
        self.handoff.reboot_invalidated_ids.remove(&key_str);
        if self.handoff.active_entries.get(&key_str) != Some(&entry) {
            self.handoff.active_entries.insert(key_str, entry);
            self.handoff.revision = self.handoff.revision.wrapping_add(1);
        }
    }
}

fn encode_tracker_entry(out: &mut String, entry: &SessionHandoffTracker) {
    let _ = write!(
        out,
        "{{\"bodyPartId\":{},\"attitudeAlignment\":",
        entry.body_part.solarxr_body_part_id()
    );
    push_f32_array(out, &entry.attitude_alignment);
    out.push_str(",\"headingCorrection\":");
    push_f32_array(out, &entry.heading_correction);
    if let Some(align) = entry.heading_alignment {
        out.push_str(",\"headingAlignment\":");
        push_f32_array(out, &align);
    }
    if let Some(method) = entry.mounting_method {
        out.push_str(",\"mountingMethod\":");
        push_json_string(out, mounting_method_name(method));
    }
    if !entry.joint_axes.is_empty() {
        out.push_str(",\"jointAxes\":{");
        let mut wrote = false;
        if let Some(proximal) = entry.joint_axes.proximal {
            out.push_str("\"proximal\":");
            push_f32_array(out, &proximal);
            wrote = true;
        }
        if let Some(distal) = entry.joint_axes.distal {
            if wrote {
                out.push(',');
            }
            out.push_str("\"distal\":");
            push_f32_array(out, &distal);
        }
        out.push('}');
    }
    if let Some(nonce) = entry.last_boot_nonce.filter(|&n| n != 0) {
        let _ = write!(out, ",\"lastBootNonce\":{nonce}");
    }
    out.push('}');
}

fn decode_tracker_entry(val: &JsonValue) -> Result<SessionHandoffTracker, String> {
    let obj = val
        .as_object()
        .ok_or_else(|| "tracker handoff entry must be an object".to_owned())?;
    let body_part_id = obj
        .get("bodyPartId")
        .and_then(JsonValue::as_u64)
        .and_then(|v| u8::try_from(v).ok())
        .ok_or_else(|| "missing or invalid bodyPartId".to_owned())?;
    let body_part = Bone::from_solarxr_body_part_id(body_part_id)
        .ok_or_else(|| format!("unknown bodyPartId {body_part_id}"))?;
    let attitude_alignment = parse_quat(
        obj.get("attitudeAlignment")
            .ok_or_else(|| "missing attitudeAlignment".to_owned())?,
    )?;
    let heading_correction = parse_quat(
        obj.get("headingCorrection")
            .ok_or_else(|| "missing headingCorrection".to_owned())?,
    )?;
    let heading_alignment = match obj.get("headingAlignment") {
        None | Some(JsonValue::Null) => None,
        Some(v) => Some(parse_quat(v)?),
    };
    let mounting_method = match obj.get("mountingMethod") {
        None | Some(JsonValue::Null) => None,
        Some(v) => {
            let s = v
                .as_str()
                .ok_or_else(|| "invalid mountingMethod".to_owned())?;
            Some(parse_mounting_method(s).ok_or_else(|| format!("unknown mountingMethod {s}"))?)
        }
    };
    let joint_axes = match obj.get("jointAxes") {
        None | Some(JsonValue::Null) => JointAxesConfig::default(),
        Some(v) => {
            let axes = v
                .as_object()
                .ok_or_else(|| "invalid jointAxes".to_owned())?;
            JointAxesConfig {
                proximal: parse_opt_axis(axes.get("proximal"))?,
                distal: parse_opt_axis(axes.get("distal"))?,
            }
        }
    };
    let last_boot_nonce = match obj.get("lastBootNonce") {
        None | Some(JsonValue::Null) => None,
        Some(v) => {
            let n = v
                .as_u64()
                .and_then(|raw| u32::try_from(raw).ok())
                .ok_or_else(|| "invalid lastBootNonce".to_owned())?;
            (n != 0).then_some(n)
        }
    };
    Ok(SessionHandoffTracker {
        body_part,
        attitude_alignment,
        heading_correction,
        heading_alignment,
        mounting_method,
        joint_axes,
        last_boot_nonce,
    })
}

fn parse_quat(val: &JsonValue) -> Result<[f32; 4], String> {
    let arr = val
        .as_array()
        .filter(|a| a.len() == 4)
        .ok_or_else(|| "quaternion must be a 4-element array".to_owned())?;
    let mut xyzw = [0.0_f32; 4];
    for (slot, item) in xyzw.iter_mut().zip(arr) {
        *slot = item
            .as_f32()
            .filter(|v| v.is_finite())
            .ok_or_else(|| "quaternion component must be finite".to_owned())?;
    }
    let norm_sq = xyzw[0] * xyzw[0] + xyzw[1] * xyzw[1] + xyzw[2] * xyzw[2] + xyzw[3] * xyzw[3];
    if !norm_sq.is_finite() || norm_sq <= f32::EPSILON {
        return Err("degenerate quaternion in handoff".to_owned());
    }
    Rotation::<WorldSpace, WorldSpace>::try_from_xyzw(xyzw)
        .map(Rotation::xyzw)
        .map_err(|_| "degenerate quaternion in handoff".to_owned())
}

fn parse_opt_axis(val: Option<&JsonValue>) -> Result<Option<[f32; 3]>, String> {
    let Some(val) = val else {
        return Ok(None);
    };
    if matches!(val, JsonValue::Null) {
        return Ok(None);
    }
    let arr = val
        .as_array()
        .filter(|a| a.len() == 3)
        .ok_or_else(|| "joint axis must be a 3-element array".to_owned())?;
    let mut xyz = [0.0_f32; 3];
    for (slot, item) in xyz.iter_mut().zip(arr) {
        *slot = item
            .as_f32()
            .filter(|v| v.is_finite())
            .ok_or_else(|| "joint axis component must be finite".to_owned())?;
    }
    let n2 = xyz[0] * xyz[0] + xyz[1] * xyz[1] + xyz[2] * xyz[2];
    Ok((n2.is_finite() && n2 >= 0.25).then_some(xyz))
}

const fn mounting_method_name(method: MountingMethod) -> &'static str {
    match method {
        MountingMethod::Unknown => "UNKNOWN",
        MountingMethod::Pose => "POSE",
        MountingMethod::Step => "STEP",
        MountingMethod::Manual => "MANUAL",
    }
}

fn parse_mounting_method(name: &str) -> Option<MountingMethod> {
    match name {
        "UNKNOWN" => Some(MountingMethod::Unknown),
        "POSE" => Some(MountingMethod::Pose),
        "STEP" => Some(MountingMethod::Step),
        "MANUAL" => Some(MountingMethod::Manual),
        _ => None,
    }
}

fn push_f32_array(out: &mut String, values: &[f32]) {
    out.push('[');
    for (idx, value) in values.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let finite = if value.is_finite() { *value } else { 0.0 };
        let _ = write!(out, "{finite}");
    }
    out.push(']');
}

fn push_json_string(out: &mut String, text: &str) {
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

#[derive(Debug)]
enum JsonValue {
    Null,
    #[expect(dead_code, reason = "JSON parser preserves boolean tokens")]
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<JsonValue>),
    Object(BTreeMap<String, JsonValue>),
}

impl JsonValue {
    fn as_object(&self) -> Option<&BTreeMap<String, JsonValue>> {
        match self {
            Self::Object(map) => Some(map),
            _ => None,
        }
    }

    fn as_array(&self) -> Option<&[JsonValue]> {
        match self {
            Self::Array(arr) => Some(arr),
            _ => None,
        }
    }

    fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s),
            _ => None,
        }
    }

    fn as_u64(&self) -> Option<u64> {
        match self {
            Self::Number(raw) => raw.parse::<u64>().ok(),
            _ => None,
        }
    }

    fn as_f32(&self) -> Option<f32> {
        match self {
            Self::Number(raw) => raw.parse::<f32>().ok(),
            _ => None,
        }
    }
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
    depth: usize,
}

impl<'a> JsonParser<'a> {
    const MAX_DEPTH: usize = 16;

    const fn new(raw: &'a str) -> Self {
        Self {
            bytes: raw.as_bytes(),
            pos: 0,
            depth: 0,
        }
    }

    fn skip_ws(&mut self) {
        while let Some(&b) = self.bytes.get(self.pos) {
            if matches!(b, b' ' | b'\n' | b'\r' | b'\t') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn expect_eof(&mut self) -> Result<(), String> {
        self.skip_ws();
        if self.pos == self.bytes.len() {
            Ok(())
        } else {
            Err("trailing characters after JSON root".to_owned())
        }
    }

    fn parse_value(&mut self) -> Result<JsonValue, String> {
        self.skip_ws();
        if self.depth >= Self::MAX_DEPTH {
            return Err("JSON nesting depth exceeded".to_owned());
        }
        let &b = self
            .bytes
            .get(self.pos)
            .ok_or_else(|| "unexpected end of JSON".to_owned())?;
        match b {
            b'{' => self.parse_object().map(JsonValue::Object),
            b'[' => self.parse_array().map(JsonValue::Array),
            b'"' => self.parse_string().map(JsonValue::String),
            b't' => self.consume_literal(b"true", JsonValue::Bool(true)),
            b'f' => self.consume_literal(b"false", JsonValue::Bool(false)),
            b'n' => self.consume_literal(b"null", JsonValue::Null),
            b'-' | b'0'..=b'9' => self.parse_number().map(JsonValue::Number),
            _ => Err(format!("unexpected JSON byte 0x{b:02x}")),
        }
    }

    fn consume_literal(&mut self, literal: &[u8], value: JsonValue) -> Result<JsonValue, String> {
        if self.bytes.get(self.pos..self.pos + literal.len()) == Some(literal) {
            self.pos += literal.len();
            Ok(value)
        } else {
            Err("invalid JSON literal".to_owned())
        }
    }

    fn parse_object(&mut self) -> Result<BTreeMap<String, JsonValue>, String> {
        self.skip_ws();
        if self.bytes.get(self.pos) != Some(&b'{') {
            return Err("expected '{'".to_owned());
        }
        self.pos += 1;
        self.depth += 1;
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&b'}') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(map);
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            if self.bytes.get(self.pos) != Some(&b':') {
                return Err("expected ':'".to_owned());
            }
            self.pos += 1;
            let val = self.parse_value()?;
            map.insert(key, val);
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(&b',') => self.pos += 1,
                Some(&b'}') => {
                    self.pos += 1;
                    self.depth -= 1;
                    return Ok(map);
                }
                _ => return Err("expected ',' or '}'".to_owned()),
            }
        }
    }

    fn parse_array(&mut self) -> Result<Vec<JsonValue>, String> {
        self.pos += 1; // '['
        self.depth += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&b']') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(items);
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(&b',') => self.pos += 1,
                Some(&b']') => {
                    self.pos += 1;
                    self.depth -= 1;
                    return Ok(items);
                }
                _ => return Err("expected ',' or ']'".to_owned()),
            }
        }
    }

    fn parse_string(&mut self) -> Result<String, String> {
        if self.bytes.get(self.pos) != Some(&b'"') {
            return Err("expected '\"'".to_owned());
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b == b'"' {
                self.pos += 1;
                return Ok(out);
            }
            if b == b'\\' {
                self.pos += 1;
                let esc = *self
                    .bytes
                    .get(self.pos)
                    .ok_or_else(|| "unterminated string escape".to_owned())?;
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000C}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let hex = self
                            .bytes
                            .get(self.pos..self.pos + 4)
                            .and_then(|slice| std::str::from_utf8(slice).ok())
                            .ok_or_else(|| "truncated \\u escape".to_owned())?;
                        let code = u32::from_str_radix(hex, 16)
                            .map_err(|_| "invalid \\u hex escape".to_owned())?;
                        let ch = char::from_u32(code)
                            .ok_or_else(|| "invalid unicode scalar".to_owned())?;
                        out.push(ch);
                        self.pos += 4;
                    }
                    _ => return Err("invalid string escape".to_owned()),
                }
                continue;
            }
            if b < 0x20 {
                return Err("unescaped control character in JSON string".to_owned());
            }
            let tail = std::str::from_utf8(&self.bytes[self.pos..])
                .map_err(|_| "invalid UTF-8 in JSON string".to_owned())?;
            let ch = tail
                .chars()
                .next()
                .ok_or_else(|| "unterminated JSON string".to_owned())?;
            out.push(ch);
            self.pos += ch.len_utf8();
        }
        Err("unterminated JSON string".to_owned())
    }

    fn parse_number(&mut self) -> Result<String, String> {
        let start = self.pos;
        if self.bytes.get(self.pos) == Some(&b'-') {
            self.pos += 1;
        }
        let digits_start = self.pos;
        while self.bytes.get(self.pos).is_some_and(u8::is_ascii_digit) {
            self.pos += 1;
        }
        if self.pos == digits_start {
            return Err("invalid JSON number".to_owned());
        }
        if self.bytes.get(self.pos) == Some(&b'.') {
            self.pos += 1;
            let frac_start = self.pos;
            while self.bytes.get(self.pos).is_some_and(u8::is_ascii_digit) {
                self.pos += 1;
            }
            if self.pos == frac_start {
                return Err("invalid fractional JSON number".to_owned());
            }
        }
        if matches!(self.bytes.get(self.pos), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.bytes.get(self.pos), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            let exp_start = self.pos;
            while self.bytes.get(self.pos).is_some_and(u8::is_ascii_digit) {
                self.pos += 1;
            }
            if self.pos == exp_start {
                return Err("invalid exponent in JSON number".to_owned());
            }
        }
        let raw = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| "invalid UTF-8 in number".to_owned())?;
        Ok(raw.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_handoff_json_round_trip_and_freshness() {
        let mut trackers = BTreeMap::new();
        let id = HardwareTrackerId::HidRadio {
            wireless_addr: [0x11, 0x22, 0x33, 0x44, 0x55, 0x66],
        };
        trackers.insert(
            id.to_string(),
            SessionHandoffTracker {
                body_part: Bone::Hip,
                attitude_alignment: [0.0, 0.0, 0.0, 1.0],
                heading_correction: [0.0, 0.382_683_43, 0.0, 0.923_879_5],
                heading_alignment: Some([0.0, 0.707_106_77, 0.0, 0.707_106_77]),
                mounting_method: Some(MountingMethod::Pose),
                joint_axes: JointAxesConfig {
                    proximal: Some([1.0, 0.0, 0.0]),
                    distal: None,
                },
                last_boot_nonce: Some(0xDEAD_BEEF),
            },
        );
        let handoff = SessionHandoff {
            version: SESSION_HANDOFF_VERSION,
            saved_at_unix_ms: 1_700_000_000_000,
            floor_level_m: Some(-0.05),
            floor_eye_height_m: Some(1.58),
            trackers,
        };
        assert!(handoff.is_fresh(1_700_000_120_000));
        assert!(!handoff.is_fresh(1_700_000_300_001));

        let encoded = handoff.to_json();
        let decoded = SessionHandoff::from_json(&encoded).expect("valid handoff JSON");
        assert_eq!(decoded.version, SESSION_HANDOFF_VERSION);
        assert_eq!(decoded.saved_at_unix_ms, handoff.saved_at_unix_ms);
        assert_eq!(decoded.floor_level_m, handoff.floor_level_m);
        assert_eq!(decoded.floor_eye_height_m, handoff.floor_eye_height_m);
        let rt = decoded.trackers.get(&id.to_string()).unwrap();
        assert_eq!(rt.body_part, Bone::Hip);
        assert_eq!(rt.mounting_method, Some(MountingMethod::Pose));
        assert_eq!(rt.last_boot_nonce, Some(0xDEAD_BEEF));
        assert_eq!(rt.joint_axes.proximal, Some([1.0, 0.0, 0.0]));
    }

    #[test]
    fn session_handoff_rejects_wrong_version_or_degenerate_quaternion() {
        assert!(SessionHandoff::from_json(r#"{"version":99,"savedAtUnixMs":1}"#).is_err());
        let bad_quat = r#"{"version":1,"savedAtUnixMs":1,"trackers":{"hid:112233445566":{"bodyPartId":2,"attitudeAlignment":[0,0,0,0],"headingCorrection":[0,0,0,1]}}}"#;
        assert!(SessionHandoff::from_json(bad_quat).is_err());
    }
}
