use std::collections::BTreeMap;
use std::fmt;
use std::num::NonZeroU64;
use std::sync::Arc;

use dangofbt_domain::{
    BONE_COUNT, Bone, DongleId, EphemeralOrigin, HardwareTrackerId, ProfileEpoch, Revision,
    TrackerHardwareMeta, TrackerIdentity, TrackerKey, TrackerStatus, TransportOrigin,
    TransportPolicy,
};

use crate::{DongleSummary, MountingMethod, OverviewSnapshot, ResetFeedbackEvent, TrackerSummary};

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
enum Entry<T> {
    Occupied(T),
    Vacant(Option<u32>),
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
struct Slot<T> {
    generation: NonZeroU64,
    entry: Entry<T>,
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
struct Arena<T> {
    slots: Vec<Slot<T>>,
    free: Option<u32>,
}

impl<T> Default for Arena<T> {
    fn default() -> Self {
        Self {
            slots: Vec::new(),
            free: None,
        }
    }
}

impl<T> Arena<T> {
    fn validate_recording(
        &self,
        mut validate: impl FnMut(TrackerKey, &T) -> bool,
    ) -> Result<(), &'static str> {
        let mut next = self.free;
        let mut remaining = self.slots.len();
        while let Some(index) = next {
            let Some(Slot {
                entry: Entry::Vacant(link),
                ..
            }) = self.slots.get(index as usize)
            else {
                return Err("invalid registry free slot");
            };
            remaining = remaining.checked_sub(1).ok_or("registry free list cycle")?;
            next = *link;
        }
        for (index, slot) in self.slots.iter().enumerate() {
            let key = TrackerKey {
                slot: u32::try_from(index).map_err(|_| "registry slot overflow")?,
                generation: slot.generation,
            };
            if let Entry::Occupied(row) = &slot.entry
                && !validate(key, row)
            {
                return Err("registry key mismatch");
            }
        }
        Ok(())
    }

    fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.slots
            .iter_mut()
            .filter_map(|slot| match &mut slot.entry {
                Entry::Occupied(value) => Some(value),
                Entry::Vacant(_) => None,
            })
    }

    fn insert(&mut self, make: impl FnOnce(TrackerKey) -> T) -> TrackerKey {
        if let Some(index) = self.free {
            let slot = &mut self.slots[index as usize];
            let Entry::Vacant(next) = slot.entry else {
                unreachable!("arena free list points to occupied slot {index}");
            };
            self.free = next;
            let key = TrackerKey {
                slot: index,
                generation: slot.generation,
            };
            slot.entry = Entry::Occupied(make(key));
            return key;
        }
        let key = TrackerKey {
            slot: u32::try_from(self.slots.len()).expect("registry exhausted its slot index space"),
            generation: NonZeroU64::MIN,
        };
        self.slots.push(Slot {
            generation: key.generation,
            entry: Entry::Occupied(make(key)),
        });
        key
    }

    fn get(&self, key: TrackerKey) -> Option<&T> {
        let slot = self.slots.get(key.slot as usize)?;
        match &slot.entry {
            Entry::Occupied(value) if slot.generation == key.generation => Some(value),
            _ => None,
        }
    }

    fn get_mut(&mut self, key: TrackerKey) -> Option<&mut T> {
        let slot = self.slots.get_mut(key.slot as usize)?;
        match &mut slot.entry {
            Entry::Occupied(value) if slot.generation == key.generation => Some(value),
            _ => None,
        }
    }

    fn remove(&mut self, key: TrackerKey) -> Option<T> {
        let slot = self.slots.get_mut(key.slot as usize)?;
        if slot.generation != key.generation || !matches!(slot.entry, Entry::Occupied(_)) {
            return None;
        }
        let mut next = None;
        // Retire a slot rather than let an ancient handle alias after generation wrap.
        if let Some(generation) = slot.generation.checked_add(1) {
            slot.generation = generation;
            next = self.free.replace(key.slot);
        }
        match std::mem::replace(&mut slot.entry, Entry::Vacant(next)) {
            Entry::Occupied(value) => Some(value),
            Entry::Vacant(_) => unreachable!("slot {} was occupied", key.slot),
        }
    }

    fn iter(&self) -> impl Iterator<Item = &T> {
        self.slots.iter().filter_map(|slot| match &slot.entry {
            Entry::Occupied(value) => Some(value),
            Entry::Vacant(_) => None,
        })
    }
}

/// Slowly-changing tracker properties used by the checklist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub struct TrackerFacts {
    pub origin: TransportOrigin,
    pub intended_bone: Option<Bone>,
    pub imu_type: Option<u16>,
    pub has_position: bool,
    pub completed_rest_calibration: Option<bool>,
}

impl TrackerFacts {
    fn for_identity(identity: &TrackerIdentity) -> Self {
        let origin = match identity {
            TrackerIdentity::Persistent(HardwareTrackerId::Udp { .. })
            | TrackerIdentity::Ephemeral {
                origin: EphemeralOrigin::SessionOnlyHardware,
                ..
            } => TransportOrigin::Udp,
            TrackerIdentity::Persistent(HardwareTrackerId::HidRadio { .. }) => {
                TransportOrigin::HidLegacy
            }
            TrackerIdentity::Persistent(HardwareTrackerId::HidRadioV3 { .. }) => {
                TransportOrigin::HidV3
            }
            TrackerIdentity::Persistent(HardwareTrackerId::Driver { .. }) => {
                TransportOrigin::Driver
            }
            TrackerIdentity::Persistent(HardwareTrackerId::External { .. }) => {
                TransportOrigin::External(TransportPolicy::physical_imu())
            }
            TrackerIdentity::Ephemeral {
                origin: EphemeralOrigin::VrChatOsc,
                ..
            } => TransportOrigin::VrChatOsc,
            TrackerIdentity::Ephemeral {
                origin: EphemeralOrigin::Vmc,
                ..
            } => TransportOrigin::Vmc,
        };
        Self {
            origin,
            intended_bone: None,
            imu_type: None,
            has_position: false,
            completed_rest_calibration: None,
        }
    }
}

/// Reset requirements are session state, not device preferences.
#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub struct CalibrationState {
    pub needs_full_reset: bool,
    pub needs_mounting_reset: bool,
    pub last_mounting_method: MountingMethod,
}

impl Default for CalibrationState {
    fn default() -> Self {
        Self {
            needs_full_reset: false,
            needs_mounting_reset: false,
            last_mounting_method: MountingMethod::Manual,
        }
    }
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
struct TrackerEntry {
    summary: TrackerSummary,
    facts: TrackerFacts,
    calibration: CalibrationState,
}

impl TrackerEntry {
    fn mark_in_use(&mut self, moved: bool) {
        self.calibration.needs_full_reset = true;
        self.calibration.needs_mounting_reset |= moved
            || (!self.summary.mounting_fixed
                && self.calibration.last_mounting_method == MountingMethod::Manual);
    }
}

/// Borrow only telemetry; role, identity and status updates must pass through the registry.
#[derive(Debug)]
pub struct TrackerTelemetryMut<'a> {
    pub row_revision: &'a mut Revision,
    pub dongle_id: &'a mut Option<DongleId>,
    pub tps: &'a mut u16,
    pub battery_pct: &'a mut Option<f32>,
    pub battery_volts: &'a mut Option<f32>,
    pub battery_runtime_us: &'a mut Option<i64>,
    pub temp_c: &'a mut Option<f32>,
    pub rssi_dbm: &'a mut Option<i8>,
    pub ping_ms: &'a mut Option<u16>,
    pub rotation_deg: &'a mut Option<[f32; 3]>,
    pub raw_rotation_deg: &'a mut Option<[f32; 3]>,
    pub rotation_xyzw: &'a mut Option<[f32; 4]>,
    pub accel_mps2: &'a mut Option<[f32; 3]>,
    pub position_m: &'a mut Option<[f32; 3]>,
    pub mag_ut: &'a mut Option<[f32; 3]>,
    pub packet_loss_pct: &'a mut Option<f32>,
    pub packets_received: &'a mut Option<u32>,
    pub packets_lost: &'a mut Option<u32>,
    pub total_packets_received: &'a mut Option<u32>,
    pub total_packets_lost: &'a mut Option<u32>,
    pub continuous_calibration_yaw_deg: &'a mut Option<f32>,
    pub continuous_calibration_sigma_deg: &'a mut Option<f32>,
    pub mounting_mismatch_deg: &'a mut Option<f32>,
    pub accel_calibration_anomaly_mps2: &'a mut Option<f32>,
    pub continuous_calibration_locked: &'a mut bool,
    pub drift_rate_deg_per_min: &'a mut Option<f32>,
    pub drift_stability_deg_per_min: &'a mut Option<f32>,
    pub fallback_active: &'a mut bool,
    pub warmup_state: &'a mut crate::TrackerWarmupState,
    pub firmware_state: &'a mut crate::TrackerFirmwareState,
}

/// The runtime key no longer identifies a registered tracker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownTracker(pub TrackerKey);

impl fmt::Display for UnknownTracker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown tracker {}:{}", self.0.slot, self.0.generation)
    }
}

impl std::error::Error for UnknownTracker {}

/// Slot class for wrist coexistence (`LeftHand` / `RightHand`).
///
/// Derived strictly from immutable [`TrackerIdentity`] so a tracker can never change slot class
/// at runtime due to transient status, position, or metadata updates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandSlotClass {
    /// External tracking systems (SteamVR Driver, VRChat OSC, VMC).
    External,
    /// Physical wearable IMUs (UDP, HID legacy/v3, session-only hardware).
    Physical,
}

impl HandSlotClass {
    #[must_use]
    pub const fn for_identity(identity: &TrackerIdentity) -> Self {
        match identity {
            TrackerIdentity::Persistent(HardwareTrackerId::Driver { .. })
            | TrackerIdentity::Ephemeral {
                origin: EphemeralOrigin::VrChatOsc | EphemeralOrigin::Vmc,
                ..
            } => Self::External,
            _ => Self::Physical,
        }
    }

    #[must_use]
    pub const fn for_origin(origin: TransportOrigin) -> Self {
        if origin.policy().is_external_output() {
            Self::External
        } else {
            Self::Physical
        }
    }
}

/// Outcome of [`TrackerRegistry::restore_placement`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestorePlacementOutcome {
    /// Placement was not applied (tracker already assigned or active same-slot occupant present).
    Rejected,
    /// Placement succeeded, optionally displacing an offline same-slot occupant.
    Restored { displaced: Option<TrackerKey> },
}

impl RestorePlacementOutcome {
    #[must_use]
    pub const fn is_restored(self) -> bool {
        matches!(self, Self::Restored { .. })
    }

    #[must_use]
    pub const fn displaced(self) -> Option<TrackerKey> {
        match self {
            Self::Rejected => None,
            Self::Restored { displaced } => displaced,
        }
    }
}

/// Returns `Some(0)` for `LeftHand`, `Some(1)` for `RightHand`, and `None` for all other bones.
#[must_use]
pub const fn hand_side_for_bone(bone: Bone) -> Option<usize> {
    match bone {
        Bone::LeftHand => Some(0),
        Bone::RightHand => Some(1),
        _ => None,
    }
}

/// One live row per persistent identity, with generations guarding reused slots.
#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub struct TrackerRegistry {
    arena: Arena<TrackerEntry>,
    hardware: BTreeMap<HardwareTrackerId, TrackerKey>,
    assignments: [Option<TrackerKey>; BONE_COUNT],
    hand_external: [Option<TrackerKey>; 2],
    hand_physical: [Option<TrackerKey>; 2],
}

impl Default for TrackerRegistry {
    fn default() -> Self {
        Self {
            arena: Arena::default(),
            hardware: BTreeMap::new(),
            assignments: [None; BONE_COUNT],
            hand_external: [None; 2],
            hand_physical: [None; 2],
        }
    }
}

impl TrackerRegistry {
    pub fn redact_recording(&mut self, aliases: &mut dangofbt_domain::RecordingAliases) {
        self.hardware.clear();
        for entry in self.arena.iter_mut() {
            let row = &mut entry.summary;
            aliases.identity(&mut row.identity);
            if let TrackerIdentity::Persistent(id) = &row.identity {
                self.hardware.insert(id.clone(), row.key);
            }
            if let Some(id) = &mut row.dongle_id {
                id.0 = aliases.dongle(&id.0).into_boxed_str();
            }
            if let Some(meta) = &mut row.hardware {
                aliases.tracker_meta(Arc::make_mut(meta));
            }
        }
    }

    pub fn validate_recording(&self) -> Result<(), &'static str> {
        let mut persistent = 0;
        let mut assigned = 0;
        self.arena.validate_recording(|key, entry| {
            let row = &entry.summary;
            if let TrackerIdentity::Persistent(id) = &row.identity {
                persistent += 1;
                if self.by_hardware_id(id) != Some(key) {
                    return false;
                }
            }
            if let Some(bone) = row.assigned_bone {
                assigned += 1;
                let occupant = match hand_side_for_bone(bone) {
                    Some(side) => {
                        self.hand_occupant(side, HandSlotClass::for_identity(&row.identity))
                    }
                    None => self.assigned_to(bone),
                };
                if occupant != Some(key) {
                    return false;
                }
            }
            row.key == key
        })?;
        let occupied = self
            .assignments
            .iter()
            .chain(&self.hand_external)
            .chain(&self.hand_physical)
            .flatten()
            .count();
        if persistent != self.hardware.len() || assigned != occupied {
            return Err("tracker index mismatch");
        }
        Ok(())
    }

    /// Reuses the live key for a known hardware identity; ephemeral rows are distinct.
    pub fn register(&mut self, identity: TrackerIdentity, revision: Revision) -> TrackerKey {
        if let TrackerIdentity::Persistent(id) = &identity
            && let Some(key) = self.by_hardware_id(id)
        {
            return key;
        }
        let durable = match &identity {
            TrackerIdentity::Persistent(id) => Some(id.clone()),
            TrackerIdentity::Ephemeral { .. } => None,
        };
        let facts = TrackerFacts::for_identity(&identity);
        let key = self.arena.insert(|key| TrackerEntry {
            summary: TrackerSummary {
                key,
                row_revision: revision,
                identity,
                hardware: None,
                dongle_id: None,
                assigned_bone: None,
                status: TrackerStatus::Disconnected,
                tps: 0,
                battery_pct: None,
                battery_volts: None,
                battery_runtime_us: None,
                temp_c: None,
                rssi_dbm: None,
                ping_ms: None,
                rotation_deg: None,
                raw_rotation_deg: None,
                rotation_xyzw: None,
                accel_mps2: None,
                position_m: None,
                mag_ut: None,
                packet_loss_pct: None,
                packets_received: None,
                packets_lost: None,
                total_packets_received: None,
                total_packets_lost: None,
                continuous_calibration_yaw_deg: None,
                continuous_calibration_sigma_deg: None,
                mounting: None,
                mounting_orientation: None,
                mounting_reset_orientation: None,
                last_mounting_method: MountingMethod::Unknown,
                bone_offset: None,
                mounting_fixed: false,
                mounting_mismatch_deg: None,
                accel_calibration_anomaly_mps2: None,
                continuous_calibration_locked: false,
                drift_rate_deg_per_min: None,
                drift_stability_deg_per_min: None,
                fallback_active: false,
                warmup_state: crate::TrackerWarmupState::Unknown,
                firmware_state: crate::TrackerFirmwareState::default(),
            },
            facts,
            calibration: CalibrationState::default(),
        });
        if let Some(id) = durable {
            self.hardware.insert(id, key);
        }
        key
    }

    pub fn by_hardware_id(&self, id: &HardwareTrackerId) -> Option<TrackerKey> {
        self.hardware.get(id).copied()
    }

    fn slot_mut(&mut self, bone: Bone, class: HandSlotClass) -> &mut Option<TrackerKey> {
        if let Some(side) = hand_side_for_bone(bone) {
            match class {
                HandSlotClass::External => &mut self.hand_external[side],
                HandSlotClass::Physical => &mut self.hand_physical[side],
            }
        } else {
            &mut self.assignments[bone.index()]
        }
    }

    /// Returns the single-slot occupant for non-hand bones, or the primary wrist occupant
    /// (external controller if assigned, otherwise physical IMU) for `LeftHand`/`RightHand`.
    /// Callers that distinguish wrist classes should prefer [`Self::hand_controller`],
    /// [`Self::hand_imu`], or [`Self::assigned_trackers`].
    pub fn assigned_to(&self, bone: Bone) -> Option<TrackerKey> {
        if let Some(side) = hand_side_for_bone(bone) {
            self.hand_external[side].or(self.hand_physical[side])
        } else {
            self.assignments[bone.index()]
        }
    }

    /// Returns the external/controller tracker assigned to wrist `side` (`0` = left, `1` = right).
    #[must_use]
    pub fn hand_controller(&self, side: usize) -> Option<TrackerKey> {
        self.hand_external.get(side).copied().flatten()
    }

    /// Returns the physical wearable IMU assigned to wrist `side` (`0` = left, `1` = right).
    #[must_use]
    pub fn hand_imu(&self, side: usize) -> Option<TrackerKey> {
        self.hand_physical.get(side).copied().flatten()
    }

    /// Returns the occupant for wrist `side` in the given [`HandSlotClass`].
    #[must_use]
    pub fn hand_occupant(&self, side: usize, class: HandSlotClass) -> Option<TrackerKey> {
        match class {
            HandSlotClass::External => self.hand_controller(side),
            HandSlotClass::Physical => self.hand_imu(side),
        }
    }

    /// Enumerates all trackers currently assigned to `bone` (up to 2 on wrists, at most 1 elsewhere).
    #[must_use]
    pub fn assigned_trackers(&self, bone: Bone) -> [Option<TrackerKey>; 2] {
        if let Some(side) = hand_side_for_bone(bone) {
            [self.hand_external[side], self.hand_physical[side]]
        } else {
            [self.assignments[bone.index()], None]
        }
    }

    /// Returns the immutable [`HandSlotClass`] for `key`, if registered.
    #[must_use]
    pub fn hand_slot_class(&self, key: TrackerKey) -> Option<HandSlotClass> {
        self.arena
            .get(key)
            .map(|entry| HandSlotClass::for_identity(&entry.summary.identity))
    }

    pub fn get(&self, key: TrackerKey) -> Option<&TrackerSummary> {
        self.arena.get(key).map(|entry| &entry.summary)
    }

    /// Yields tracker summaries in deterministic slot order.
    pub fn iter(&self) -> impl Iterator<Item = &TrackerSummary> {
        self.arena.iter().map(|entry| &entry.summary)
    }

    /// Replaces a registration report without resetting the live tracker.
    pub fn set_hardware(
        &mut self,
        key: TrackerKey,
        meta: &TrackerHardwareMeta,
        revision: Revision,
    ) -> Result<(), UnknownTracker> {
        let row = &mut self.arena.get_mut(key).ok_or(UnknownTracker(key))?.summary;
        row.hardware = Some(Arc::new(meta.clone()));
        row.row_revision = revision;
        Ok(())
    }

    pub fn facts(&self, key: TrackerKey) -> Option<TrackerFacts> {
        self.arena.get(key).map(|entry| entry.facts)
    }

    pub fn set_facts(
        &mut self,
        key: TrackerKey,
        facts: TrackerFacts,
    ) -> Result<(), UnknownTracker> {
        self.arena.get_mut(key).ok_or(UnknownTracker(key))?.facts = facts;
        Ok(())
    }

    pub fn completed_rest_calibration(&self, key: TrackerKey) -> Option<bool> {
        self.arena
            .get(key)
            .and_then(|entry| entry.facts.completed_rest_calibration)
    }

    pub fn set_rest_calibration(
        &mut self,
        key: TrackerKey,
        completed: Option<bool>,
    ) -> Result<(), UnknownTracker> {
        self.arena
            .get_mut(key)
            .ok_or(UnknownTracker(key))?
            .facts
            .completed_rest_calibration = completed;
        Ok(())
    }

    pub fn calibration(&self, key: TrackerKey) -> Option<CalibrationState> {
        self.arena.get(key).map(|entry| entry.calibration)
    }

    pub fn has_active_mounting(&self, key: TrackerKey) -> bool {
        self.arena.get(key).is_some_and(|entry| {
            entry.summary.assigned_bone.is_some()
                && entry.summary.status.is_present()
                && !entry.calibration.needs_mounting_reset
                && !entry.facts.origin.policy().is_external_output()
                && entry.facts.imu_type.is_some()
                && !entry.facts.has_position
        })
    }

    pub fn telemetry_mut(&mut self, key: TrackerKey) -> Option<TrackerTelemetryMut<'_>> {
        let tracker = &mut self.arena.get_mut(key)?.summary;
        Some(TrackerTelemetryMut {
            row_revision: &mut tracker.row_revision,
            dongle_id: &mut tracker.dongle_id,
            tps: &mut tracker.tps,
            battery_pct: &mut tracker.battery_pct,
            battery_volts: &mut tracker.battery_volts,
            battery_runtime_us: &mut tracker.battery_runtime_us,
            temp_c: &mut tracker.temp_c,
            rssi_dbm: &mut tracker.rssi_dbm,
            ping_ms: &mut tracker.ping_ms,
            rotation_deg: &mut tracker.rotation_deg,
            raw_rotation_deg: &mut tracker.raw_rotation_deg,
            rotation_xyzw: &mut tracker.rotation_xyzw,
            accel_mps2: &mut tracker.accel_mps2,
            position_m: &mut tracker.position_m,
            mag_ut: &mut tracker.mag_ut,
            packet_loss_pct: &mut tracker.packet_loss_pct,
            packets_received: &mut tracker.packets_received,
            packets_lost: &mut tracker.packets_lost,
            total_packets_received: &mut tracker.total_packets_received,
            total_packets_lost: &mut tracker.total_packets_lost,
            continuous_calibration_yaw_deg: &mut tracker.continuous_calibration_yaw_deg,
            continuous_calibration_sigma_deg: &mut tracker.continuous_calibration_sigma_deg,
            mounting_mismatch_deg: &mut tracker.mounting_mismatch_deg,
            accel_calibration_anomaly_mps2: &mut tracker.accel_calibration_anomaly_mps2,
            continuous_calibration_locked: &mut tracker.continuous_calibration_locked,
            drift_rate_deg_per_min: &mut tracker.drift_rate_deg_per_min,
            drift_stability_deg_per_min: &mut tracker.drift_stability_deg_per_min,
            fallback_active: &mut tracker.fallback_active,
            warmup_state: &mut tracker.warmup_state,
            firmware_state: &mut tracker.firmware_state,
        })
    }

    /// Assigns a role and returns the displaced tracker so its durable role can also be cleared.
    ///
    /// On `LeftHand` and `RightHand`, external controllers (`HandSlotClass::External`) and
    /// physical IMUs (`HandSlotClass::Physical`) coexist in independent slots and never displace
    /// each other; same-class assignment displaces only the prior occupant of that same slot.
    pub fn assign(
        &mut self,
        key: TrackerKey,
        bone: Option<Bone>,
        revision: Revision,
    ) -> Result<Option<TrackerKey>, UnknownTracker> {
        let (previous, class) = {
            let entry = self.arena.get(key).ok_or(UnknownTracker(key))?;
            (
                entry.summary.assigned_bone,
                HandSlotClass::for_identity(&entry.summary.identity),
            )
        };
        if previous == bone {
            return Ok(None);
        }
        if let Some(old) = previous {
            let slot = self.slot_mut(old, class);
            if *slot == Some(key) {
                *slot = None;
            }
        }
        let displaced = bone.and_then(|new| self.slot_mut(new, class).replace(key));
        if let Some(old) = displaced {
            let old = self
                .arena
                .get_mut(old)
                .expect("assignment index contains a live key");
            old.summary.assigned_bone = None;
            old.summary.mounting_fixed = false;
            old.summary.row_revision = revision;
        }
        let entry = self
            .arena
            .get_mut(key)
            .expect("the assigned tracker remains registered");
        entry.summary.assigned_bone = bone;
        entry.summary.mounting_fixed = false;
        entry.summary.row_revision = revision;
        if bone.is_some() {
            if entry.summary.status.is_present() {
                entry.mark_in_use(true);
            } else {
                entry.calibration.needs_mounting_reset = true;
            }
        }
        Ok(displaced)
    }

    /// Restores saved placement on admission if no active same-slot tracker owns the bone.
    /// A disconnected same-slot occupant does not block a newly connecting tracker from reclaiming
    /// the slot; on wrists, an opposite-class occupant never blocks restore.
    pub fn restore_placement(
        &mut self,
        key: TrackerKey,
        bone: Bone,
        method: MountingMethod,
        revision: Revision,
    ) -> Result<RestorePlacementOutcome, UnknownTracker> {
        let (already_assigned, class) = {
            let entry = self.arena.get(key).ok_or(UnknownTracker(key))?;
            (
                entry.summary.assigned_bone.is_some(),
                HandSlotClass::for_identity(&entry.summary.identity),
            )
        };
        if already_assigned {
            return Ok(RestorePlacementOutcome::Rejected);
        }
        let occupant_key = *self.slot_mut(bone, class);
        let mut displaced = None;
        if let Some(occupant_key) = occupant_key {
            let occupant_present = self
                .arena
                .get(occupant_key)
                .is_some_and(|entry| entry.summary.status.is_present());
            if occupant_present {
                return Ok(RestorePlacementOutcome::Rejected);
            }
            if let Some(occupant) = self.arena.get_mut(occupant_key) {
                occupant.summary.assigned_bone = None;
                occupant.summary.mounting_fixed = false;
                occupant.summary.row_revision = revision;
            }
            displaced = Some(occupant_key);
        }
        *self.slot_mut(bone, class) = Some(key);
        let entry = self
            .arena
            .get_mut(key)
            .expect("the restored tracker remains registered");
        entry.summary.assigned_bone = Some(bone);
        entry.summary.row_revision = revision;
        entry.calibration.last_mounting_method = method;
        if entry.summary.status.is_present() {
            entry.mark_in_use(false);
        }
        Ok(RestorePlacementOutcome::Restored { displaced })
    }

    /// Reconnects require a new full reset but retain the mounting of an unchanged role.
    pub fn set_status(
        &mut self,
        key: TrackerKey,
        status: TrackerStatus,
        revision: Revision,
    ) -> Result<(), UnknownTracker> {
        self.set_status_and_rest_calibration(key, status, None, revision)
    }

    /// Updates tracker status and, when present, its reported rest-calibration completion flag.
    pub fn set_status_and_rest_calibration(
        &mut self,
        key: TrackerKey,
        status: TrackerStatus,
        completed_rest_calibration: Option<bool>,
        revision: Revision,
    ) -> Result<(), UnknownTracker> {
        let entry = self.arena.get_mut(key).ok_or(UnknownTracker(key))?;
        if let Some(completed) = completed_rest_calibration {
            entry.facts.completed_rest_calibration = Some(completed);
        }
        if entry.summary.status != status {
            if status.is_present()
                && !entry.summary.status.is_present()
                && entry.summary.assigned_bone.is_some()
            {
                entry.mark_in_use(false);
            }
            entry.summary.status = status;
            entry.summary.row_revision = revision;
        }
        Ok(())
    }

    pub fn complete_full_reset(&mut self, key: TrackerKey) -> Result<(), UnknownTracker> {
        self.arena
            .get_mut(key)
            .ok_or(UnknownTracker(key))?
            .calibration
            .needs_full_reset = false;
        Ok(())
    }

    /// Marks a registered tracker as requiring a full reset; returns `true` if the flag changed.
    pub fn mark_needs_full_reset(&mut self, key: TrackerKey) -> bool {
        let Some(entry) = self.arena.get_mut(key) else {
            return false;
        };
        let changed = !entry.calibration.needs_full_reset;
        entry.calibration.needs_full_reset = true;
        changed
    }

    pub fn set_mounting_fixed(
        &mut self,
        key: TrackerKey,
        fixed: bool,
        revision: Revision,
    ) -> Result<(), UnknownTracker> {
        let entry = self.arena.get_mut(key).ok_or(UnknownTracker(key))?;
        if entry.summary.mounting_fixed != fixed {
            entry.summary.mounting_fixed = fixed;
            entry.summary.row_revision = revision;
            entry.calibration.needs_mounting_reset = !fixed;
            entry.calibration.last_mounting_method = MountingMethod::Manual;
        }
        Ok(())
    }

    pub fn complete_mounting_reset(
        &mut self,
        key: TrackerKey,
        method: MountingMethod,
    ) -> Result<(), UnknownTracker> {
        let calibration = &mut self
            .arena
            .get_mut(key)
            .ok_or(UnknownTracker(key))?
            .calibration;
        calibration.last_mounting_method = method;
        calibration.needs_mounting_reset = false;
        Ok(())
    }

    pub fn clear_mounting_reset(&mut self, key: TrackerKey) -> Result<(), UnknownTracker> {
        let calibration = &mut self
            .arena
            .get_mut(key)
            .ok_or(UnknownTracker(key))?
            .calibration;
        calibration.last_mounting_method = MountingMethod::Manual;
        calibration.needs_mounting_reset = true;
        Ok(())
    }

    /// Invalidates the runtime handle and frees the hardware and role lookups.
    pub fn remove(&mut self, key: TrackerKey) -> Option<TrackerSummary> {
        let entry = self.arena.remove(key)?;
        if let TrackerIdentity::Persistent(id) = &entry.summary.identity {
            self.hardware.remove(id);
        }
        if let Some(bone) = entry.summary.assigned_bone {
            let class = HandSlotClass::for_identity(&entry.summary.identity);
            let slot = self.slot_mut(bone, class);
            if *slot == Some(key) {
                *slot = None;
            }
        }
        Some(entry.summary)
    }

    pub(crate) fn checklist_rows(
        &self,
    ) -> impl Iterator<Item = (&TrackerSummary, TrackerFacts, CalibrationState)> {
        self.arena
            .iter()
            .map(|entry| (&entry.summary, entry.facts, entry.calibration))
    }
}

/// A generational handle to a receiver row.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, bincode::Encode, bincode::Decode,
)]
pub struct DongleKey(TrackerKey);

/// Receiver rows keyed by durable ID and by a generation-checked runtime key.
#[derive(Debug, Default, Clone, bincode::Encode, bincode::Decode)]
pub struct DongleRegistry {
    arena: Arena<DongleSummary>,
    ids: BTreeMap<DongleId, DongleKey>,
}

impl DongleRegistry {
    pub fn redact_recording(&mut self, aliases: &mut dangofbt_domain::RecordingAliases) {
        self.ids = std::mem::take(&mut self.ids)
            .into_iter()
            .map(|(id, key)| (DongleId(aliases.dongle(&id.0).into_boxed_str()), key))
            .collect();
        for row in self.arena.iter_mut() {
            row.id.0 = aliases.dongle(&row.id.0).into_boxed_str();
            aliases.dongle_meta(Arc::make_mut(&mut row.hardware));
        }
    }

    pub fn validate_recording(&self) -> Result<(), &'static str> {
        let mut occupied = 0;
        self.arena.validate_recording(|key, row| {
            occupied += 1;
            self.by_id(&row.id) == Some(DongleKey(key))
        })?;
        if occupied != self.ids.len() {
            return Err("dongle index mismatch");
        }
        Ok(())
    }

    pub fn upsert(&mut self, summary: DongleSummary) -> DongleKey {
        if let Some(key) = self.by_id(&summary.id) {
            *self
                .arena
                .get_mut(key.0)
                .expect("dongle index contains a live key") = summary;
            return key;
        }
        let id = summary.id.clone();
        let key = DongleKey(self.arena.insert(|_| summary));
        self.ids.insert(id, key);
        key
    }

    pub fn by_id(&self, id: &DongleId) -> Option<DongleKey> {
        self.ids.get(id).copied()
    }

    pub fn get(&self, key: DongleKey) -> Option<&DongleSummary> {
        self.arena.get(key.0)
    }

    pub fn update(
        &mut self,
        id: &DongleId,
        connected: bool,
        paired_count: u16,
    ) -> Option<DongleKey> {
        let key = self.by_id(id)?;
        let summary = self.arena.get_mut(key.0)?;
        summary.connected = connected;
        summary.paired_count = paired_count;
        Some(key)
    }

    pub fn remove(&mut self, key: DongleKey) -> Option<DongleSummary> {
        let summary = self.arena.remove(key.0)?;
        self.ids.remove(&summary.id);
        Some(summary)
    }

    pub fn iter(&self) -> impl Iterator<Item = &DongleSummary> {
        self.arena.iter()
    }
}

/// Metadata attached when the live registries are projected for the UI.
#[derive(Debug, Clone, Copy)]
pub struct OverviewBuilder<'a> {
    pub accepted_revision: Revision,
    pub applied_revision: Revision,
    pub durable_revision: Revision,
    pub profile_epoch: ProfileEpoch,
    pub selected_settings_profile: &'a str,
    pub selected_user_profile: &'a str,
    pub tracking_paused: bool,
    pub continuous_calibration_bypassed: bool,
    pub checklist_bits: u32,
    pub last_reset: Option<ResetFeedbackEvent>,
}

impl OverviewBuilder<'_> {
    pub fn build(self, trackers: &TrackerRegistry, dongles: &DongleRegistry) -> OverviewSnapshot {
        OverviewSnapshot {
            accepted_revision: self.accepted_revision,
            applied_revision: self.applied_revision,
            durable_revision: self.durable_revision,
            profile_epoch: self.profile_epoch,
            active_settings_profile: self.selected_settings_profile.into(),
            active_user_profile: self.selected_user_profile.into(),
            tracking_paused: self.tracking_paused,
            continuous_calibration_bypassed: self.continuous_calibration_bypassed,
            trackers: trackers.iter().cloned().collect(),
            dongles: dongles.iter().cloned().collect(),
            checklist_bits: self.checklist_bits,
            checklist_checking: false,
            last_reset: self.last_reset,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_domain::ActiveStatus;

    #[test]
    fn recording_keeps_registry_generations_and_rejects_broken_indices() {
        let mut trackers = TrackerRegistry::default();
        let mut aliases = dangofbt_domain::RecordingAliases::default();
        let mut id: HardwareTrackerId = "driver:private".parse().unwrap();
        let key = trackers.register(TrackerIdentity::Persistent(id.clone()), Revision(1));
        trackers
            .assign(key, Some(Bone::LeftHand), Revision(2))
            .unwrap();
        trackers.redact_recording(&mut aliases);
        aliases.hardware(&mut id);
        let config = bincode::config::standard().with_limit::<65536>();
        let bytes = bincode::encode_to_vec(&trackers, config).unwrap();
        assert!(!String::from_utf8_lossy(&bytes).contains("private"));
        let (mut decoded, _) =
            bincode::decode_from_slice::<TrackerRegistry, _>(&bytes, config).unwrap();
        decoded.validate_recording().unwrap();
        assert_eq!(decoded.by_hardware_id(&id), Some(key));
        assert_eq!(decoded.hand_controller(0), Some(key));
        decoded.arena.free = Some(key.slot);
        assert!(decoded.validate_recording().is_err());
        decoded.arena.free = None;
        decoded.remove(key).unwrap();
        decoded.validate_recording().unwrap();
        decoded.arena.slots[key.slot as usize].entry = Entry::Vacant(Some(key.slot));
        assert!(decoded.validate_recording().is_err());
    }

    #[test]
    fn role_conflict_and_slot_reuse() {
        let mut trackers = TrackerRegistry::default();
        let id: HardwareTrackerId = "udp:AA:BB:CC:DD:EE:01:0".parse().unwrap();
        let first = trackers.register(TrackerIdentity::Persistent(id.clone()), Revision(1));
        assert_eq!(
            trackers.register(TrackerIdentity::Persistent(id.clone()), Revision(2)),
            first
        );
        let second = trackers.register(
            TrackerIdentity::Persistent("hid:ABCD12345678".parse().unwrap()),
            Revision(2),
        );
        let role = Some(Bone::LeftFoot);
        assert_eq!(trackers.assign(first, role, Revision(3)), Ok(None));
        assert_eq!(trackers.assign(second, role, Revision(4)), Ok(Some(first)));
        assert_eq!(trackers.get(first).unwrap().assigned_bone, None);
        assert_eq!(trackers.get(first).unwrap().row_revision, Revision(4));
        assert_eq!(trackers.assigned_to(Bone::LeftFoot), Some(second));
        trackers.remove(first).unwrap();
        assert_eq!(trackers.by_hardware_id(&id), None);
        let rebound = trackers.register(TrackerIdentity::Persistent(id.clone()), Revision(5));
        assert_eq!(first.slot, rebound.slot);
        assert_ne!(first.generation, rebound.generation);
        assert_eq!(trackers.by_hardware_id(&id), Some(rebound));
        assert!(trackers.get(first).is_none());
        assert_eq!(
            trackers.assign(first, role, Revision(6)),
            Err(UnknownTracker(first))
        );
        assert_eq!(trackers.assigned_to(Bone::LeftFoot), Some(second));
        trackers.remove(second).unwrap();
        assert_eq!(trackers.assigned_to(Bone::LeftFoot), None);
    }

    #[test]
    fn reconnect_keeps_mounting_but_role_change_does_not() {
        let mut trackers = TrackerRegistry::default();
        let key = trackers.register(
            TrackerIdentity::Persistent("hid:ABCD12345678".parse().unwrap()),
            Revision(1),
        );
        assert!(
            trackers
                .restore_placement(key, Bone::LeftFoot, MountingMethod::Pose, Revision(1))
                .unwrap()
                .is_restored()
        );
        let ok = TrackerStatus::Active(ActiveStatus::Ok);
        trackers.set_status(key, ok, Revision(2)).unwrap();
        let state = trackers.calibration(key).unwrap();
        assert!(state.needs_full_reset);
        assert!(!state.needs_mounting_reset);
        trackers.complete_full_reset(key).unwrap();
        trackers
            .set_status(
                key,
                TrackerStatus::Active(ActiveStatus::Sleeping),
                Revision(3),
            )
            .unwrap();
        assert!(!trackers.calibration(key).unwrap().needs_full_reset);
        trackers
            .set_status(key, TrackerStatus::Disconnected, Revision(4))
            .unwrap();
        trackers.set_status(key, ok, Revision(5)).unwrap();
        assert_eq!(trackers.calibration(key), Some(state));
        trackers
            .assign(key, Some(Bone::RightFoot), Revision(6))
            .unwrap();
        assert!(trackers.calibration(key).unwrap().needs_mounting_reset);
    }

    #[test]
    fn dongle_reuse_invalidates_old_key() {
        let mut dongles = DongleRegistry::default();
        let id = DongleId("receiver".into());
        let first = dongles.upsert(DongleSummary {
            id: id.clone(),
            hardware: Arc::default(),
            connected: true,
            paired_count: 1,
        });
        assert_eq!(dongles.update(&id, false, 1), Some(first));
        assert!(!dongles.get(first).unwrap().connected);
        dongles.remove(first).unwrap();
        let replacement = dongles.upsert(DongleSummary {
            id: id.clone(),
            hardware: Arc::default(),
            connected: true,
            paired_count: 2,
        });
        assert_ne!(first, replacement);
        assert_eq!(dongles.by_id(&id), Some(replacement));
        assert!(dongles.get(first).is_none());
    }

    #[test]
    fn overview_projects_live_rows_and_revisions() {
        let mut trackers = TrackerRegistry::default();
        let mut dongles = DongleRegistry::default();
        let tracker = trackers.register(
            TrackerIdentity::Persistent("hid:ABCDEF123456".parse().unwrap()),
            Revision(2),
        );
        let id = DongleId("receiver".into());
        dongles.upsert(DongleSummary {
            id: id.clone(),
            hardware: Arc::default(),
            connected: true,
            paired_count: 1,
        });
        let snapshot = OverviewBuilder {
            accepted_revision: Revision(4),
            applied_revision: Revision(3),
            durable_revision: Revision(2),
            profile_epoch: ProfileEpoch(1),
            selected_settings_profile: "Studio",
            selected_user_profile: "default",
            tracking_paused: true,
            continuous_calibration_bypassed: false,
            checklist_bits: 4,
            last_reset: None,
        }
        .build(&trackers, &dongles);
        assert_eq!(snapshot.trackers[0].key, tracker);
        assert_eq!(snapshot.dongles[0].id, id);
        assert_eq!(snapshot.accepted_revision, Revision(4));
        assert_eq!(snapshot.active_settings_profile.as_ref(), "Studio");
        assert!(snapshot.tracking_paused);
        assert_eq!(snapshot.checklist_bits, 4);
    }

    #[test]
    fn rest_calibration_updates_only_when_reported() {
        let mut trackers = TrackerRegistry::default();
        let key = trackers.register(
            TrackerIdentity::Persistent("udp:AA:BB:CC:DD:EE:01:0".parse().unwrap()),
            Revision(1),
        );
        assert_eq!(trackers.completed_rest_calibration(key), None);
        let ok = TrackerStatus::Active(ActiveStatus::Ok);
        trackers
            .set_status_and_rest_calibration(key, ok, Some(false), Revision(2))
            .unwrap();
        assert_eq!(trackers.completed_rest_calibration(key), Some(false));
        trackers
            .set_status_and_rest_calibration(key, ok, None, Revision(3))
            .unwrap();
        assert_eq!(trackers.completed_rest_calibration(key), Some(false));
        trackers
            .set_status_and_rest_calibration(key, ok, Some(true), Revision(4))
            .unwrap();
        assert_eq!(trackers.completed_rest_calibration(key), Some(true));
        trackers.set_rest_calibration(key, None).unwrap();
        assert_eq!(trackers.completed_rest_calibration(key), None);
    }

    #[test]
    fn disconnected_tracker_does_not_block_restore_placement_for_new_tracker() {
        let mut trackers = TrackerRegistry::default();
        let first = trackers.register(
            TrackerIdentity::Persistent("udp:AA:BB:CC:DD:EE:01:0".parse().unwrap()),
            Revision(1),
        );
        let second = trackers.register(
            TrackerIdentity::Persistent("udp:AA:BB:CC:DD:EE:02:0".parse().unwrap()),
            Revision(2),
        );
        let ok = TrackerStatus::Active(ActiveStatus::Ok);
        trackers.set_status(first, ok, Revision(3)).unwrap();
        trackers
            .assign(first, Some(Bone::Hip), Revision(4))
            .unwrap();
        assert_eq!(trackers.assigned_to(Bone::Hip), Some(first));

        // While first is present, second cannot reclaim Hip.
        assert_eq!(
            trackers
                .restore_placement(second, Bone::Hip, MountingMethod::Manual, Revision(5))
                .unwrap(),
            RestorePlacementOutcome::Rejected
        );
        assert_eq!(trackers.assigned_to(Bone::Hip), Some(first));

        // Once first disconnects, second reclaims Hip and clears first's in-memory assignment.
        trackers
            .set_status(first, TrackerStatus::Disconnected, Revision(6))
            .unwrap();
        assert_eq!(
            trackers
                .restore_placement(second, Bone::Hip, MountingMethod::Manual, Revision(7))
                .unwrap(),
            RestorePlacementOutcome::Restored {
                displaced: Some(first)
            }
        );
        assert_eq!(trackers.assigned_to(Bone::Hip), Some(second));
        assert_eq!(trackers.get(first).unwrap().assigned_bone, None);
        assert_eq!(trackers.get(second).unwrap().assigned_bone, Some(Bone::Hip));
    }

    #[test]
    fn wrist_slots_allow_controller_and_imu_coexistence_and_isolate_displacement() {
        let mut trackers = TrackerRegistry::default();
        let ctrl_a = trackers.register(
            TrackerIdentity::Persistent("driver:LHR-CTRL-A".parse().unwrap()),
            Revision(1),
        );
        let ctrl_b = trackers.register(
            TrackerIdentity::Persistent("driver:LHR-CTRL-B".parse().unwrap()),
            Revision(2),
        );
        let imu_a = trackers.register(
            TrackerIdentity::Persistent("hid:AA11BB22CC33".parse().unwrap()),
            Revision(3),
        );
        let imu_b = trackers.register(
            TrackerIdentity::Persistent("hid:DD44EE55FF66".parse().unwrap()),
            Revision(4),
        );
        let ok = TrackerStatus::Active(ActiveStatus::Ok);
        for key in [ctrl_a, ctrl_b, imu_a, imu_b] {
            trackers.set_status(key, ok, Revision(5)).unwrap();
        }

        // Controller and IMU coexist on LeftHand without displacing each other.
        assert_eq!(
            trackers
                .assign(ctrl_a, Some(Bone::LeftHand), Revision(6))
                .unwrap(),
            None
        );
        assert_eq!(
            trackers
                .assign(imu_a, Some(Bone::LeftHand), Revision(7))
                .unwrap(),
            None
        );
        assert_eq!(trackers.hand_controller(0), Some(ctrl_a));
        assert_eq!(trackers.hand_imu(0), Some(imu_a));
        assert_eq!(
            trackers.assigned_trackers(Bone::LeftHand),
            [Some(ctrl_a), Some(imu_a)]
        );
        assert_eq!(
            trackers.get(ctrl_a).unwrap().assigned_bone,
            Some(Bone::LeftHand)
        );
        assert_eq!(
            trackers.get(imu_a).unwrap().assigned_bone,
            Some(Bone::LeftHand)
        );

        // Assigning a second IMU replaces only imu_a, leaving ctrl_a intact.
        assert_eq!(
            trackers
                .assign(imu_b, Some(Bone::LeftHand), Revision(8))
                .unwrap(),
            Some(imu_a)
        );
        assert_eq!(trackers.hand_controller(0), Some(ctrl_a));
        assert_eq!(trackers.hand_imu(0), Some(imu_b));
        assert_eq!(trackers.get(imu_a).unwrap().assigned_bone, None);

        // Assigning a second controller replaces only ctrl_a, leaving imu_b intact.
        assert_eq!(
            trackers
                .assign(ctrl_b, Some(Bone::LeftHand), Revision(9))
                .unwrap(),
            Some(ctrl_a)
        );
        assert_eq!(trackers.hand_controller(0), Some(ctrl_b));
        assert_eq!(trackers.hand_imu(0), Some(imu_b));
        assert_eq!(trackers.get(ctrl_a).unwrap().assigned_bone, None);

        // Removing ctrl_b leaves imu_b assigned.
        trackers.remove(ctrl_b);
        assert_eq!(trackers.hand_controller(0), None);
        assert_eq!(trackers.hand_imu(0), Some(imu_b));

        // Restore placement of an opposite-class tracker succeeds even when the other class is active.
        assert_eq!(
            trackers
                .restore_placement(ctrl_a, Bone::LeftHand, MountingMethod::Manual, Revision(10))
                .unwrap(),
            RestorePlacementOutcome::Restored { displaced: None }
        );
        assert_eq!(trackers.hand_controller(0), Some(ctrl_a));
        assert_eq!(trackers.hand_imu(0), Some(imu_b));
    }
}
