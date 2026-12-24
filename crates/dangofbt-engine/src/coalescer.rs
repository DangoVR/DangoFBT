//! Subscriber-relative overview deltas on a decoupled, virtual-time UI clock.

use std::collections::BTreeMap;
use std::time::Duration;

use dangofbt_domain::{DongleId, MonoTime, ProfileEpoch, Revision, TrackerKey};
use dangofbt_state::{DongleSummary, OverviewSnapshot, TrackerSummary};

/// Clock used by one overview subscriber.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OverviewCadence {
    #[default]
    Normal,
    Fast,
}

impl OverviewCadence {
    /// Minimum interval between delivered batches, rounded up to a whole nanosecond.
    #[must_use]
    pub const fn interval(self) -> Duration {
        match self {
            Self::Normal => Duration::from_millis(100),
            Self::Fast => Duration::from_nanos(1_000_000_000_u64.div_ceil(90)),
        }
    }
}

/// Non-row overview state, sent only when it changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverviewHeader {
    pub accepted_revision: Revision,
    pub applied_revision: Revision,
    pub durable_revision: Revision,
    pub profile_epoch: ProfileEpoch,
    pub active_settings_profile: Box<str>,
    pub active_user_profile: Box<str>,
    pub tracking_paused: bool,
    pub continuous_calibration_bypassed: bool,
}

impl From<&OverviewSnapshot> for OverviewHeader {
    fn from(snapshot: &OverviewSnapshot) -> Self {
        Self {
            accepted_revision: snapshot.accepted_revision,
            applied_revision: snapshot.applied_revision,
            durable_revision: snapshot.durable_revision,
            profile_epoch: snapshot.profile_epoch,
            active_settings_profile: snapshot.active_settings_profile.clone(),
            active_user_profile: snapshot.active_user_profile.clone(),
            tracking_paused: snapshot.tracking_paused,
            continuous_calibration_bypassed: snapshot.continuous_calibration_bypassed,
        }
    }
}

/// Upserts and removals relative to what this subscriber has already received.
#[derive(Debug, Default)]
pub struct OverviewDelta {
    pub header: Option<OverviewHeader>,
    pub trackers_upserted: Vec<TrackerSummary>,
    pub trackers_removed: Vec<TrackerKey>,
    pub dongles_upserted: Vec<DongleSummary>,
    pub dongles_removed: Vec<DongleId>,
    pub checklist_bits: Option<u32>,
    pub checklist_checking: Option<bool>,
}

impl OverviewDelta {
    fn is_empty(&self) -> bool {
        self.header.is_none()
            && self.trackers_upserted.is_empty()
            && self.trackers_removed.is_empty()
            && self.dongles_upserted.is_empty()
            && self.dongles_removed.is_empty()
            && self.checklist_bits.is_none()
            && self.checklist_checking.is_none()
    }
}

/// Revision watermark and delivery clock for one mounted overview subscription.
#[derive(Debug, Default)]
pub struct OverviewCoalescer {
    cadence: OverviewCadence,
    last_delivery: Option<MonoTime>,
    last_revision: Option<Revision>,
    header: Option<OverviewHeader>,
    trackers: BTreeMap<TrackerKey, (Revision, Revision)>,
    dongles: BTreeMap<DongleId, (DongleSummary, Revision)>,
    checklist_bits: Option<u32>,
    checklist_checking: Option<bool>,
}

impl OverviewCoalescer {
    /// Starts a fresh subscription; its first batch contains a complete baseline.
    #[must_use]
    pub fn new(cadence: OverviewCadence) -> Self {
        Self {
            cadence,
            ..Self::default()
        }
    }

    /// Changes the cadence without losing the subscriber's current baseline.
    pub fn set_cadence(&mut self, cadence: OverviewCadence) {
        self.cadence = cadence;
    }

    /// Projects only a dirty, due revision. `project` is not called on clean or throttled polls.
    /// Revisions are scoped to this world and advance for every overview-visible mutation.
    pub fn poll(
        &mut self,
        now: MonoTime,
        revision: Revision,
        project: impl FnOnce() -> OverviewSnapshot,
    ) -> Option<OverviewDelta> {
        if self.last_revision == Some(revision)
            || self.last_delivery.is_some_and(|last| {
                now.checked_since(last)
                    .is_none_or(|elapsed| elapsed < self.cadence.interval())
            })
        {
            return None;
        }

        let snapshot = project();
        self.last_revision = Some(revision);
        let mut delta = OverviewDelta::default();
        let header = OverviewHeader::from(&snapshot);
        if self.header.as_ref() != Some(&header) {
            self.header = Some(header.clone());
            delta.header = Some(header);
        }
        if self.checklist_bits != Some(snapshot.checklist_bits) {
            self.checklist_bits = Some(snapshot.checklist_bits);
            delta.checklist_bits = self.checklist_bits;
        }
        if self.checklist_checking != Some(snapshot.checklist_checking) {
            self.checklist_checking = Some(snapshot.checklist_checking);
            delta.checklist_checking = self.checklist_checking;
        }

        for row in snapshot.trackers {
            let seen = (row.row_revision, revision);
            if self
                .trackers
                .insert(row.key, seen)
                .is_none_or(|previous| previous.0 != seen.0)
            {
                delta.trackers_upserted.push(row);
            }
        }
        self.trackers.retain(|key, &mut (_, seen)| {
            if seen == revision {
                return true;
            }
            delta.trackers_removed.push(*key);
            false
        });

        for row in snapshot.dongles {
            if let Some((previous, seen)) = self.dongles.get_mut(&row.id) {
                *seen = revision;
                if *previous == row {
                    continue;
                }
                previous.clone_from(&row);
            } else {
                self.dongles.insert(row.id.clone(), (row.clone(), revision));
            }
            delta.dongles_upserted.push(row);
        }
        self.dongles.retain(|id, &mut (_, seen)| {
            if seen == revision {
                return true;
            }
            delta.dongles_removed.push(id.clone());
            false
        });

        if delta.is_empty() {
            return None;
        }
        self.last_delivery = Some(now);
        Some(delta)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_domain::{ActiveStatus, EphemeralOrigin, TrackerIdentity, TrackerStatus};

    fn snapshot(bits: u32) -> OverviewSnapshot {
        OverviewSnapshot {
            accepted_revision: Revision(0),
            applied_revision: Revision(0),
            durable_revision: Revision(0),
            profile_epoch: ProfileEpoch(0),
            active_settings_profile: "default".into(),
            active_user_profile: "default".into(),
            tracking_paused: false,
            continuous_calibration_bypassed: false,
            trackers: Box::new([]),
            dongles: Box::new([]),
            checklist_bits: bits,
            checklist_checking: false,
            last_reset: None,
        }
    }

    #[test]
    fn virtual_clock_throttles_normal_and_fast_subscribers() {
        for (cadence, nanos) in [
            (OverviewCadence::Normal, 100_000_000),
            (OverviewCadence::Fast, 11_111_112),
        ] {
            let mut ui = OverviewCoalescer::new(cadence);
            assert!(
                ui.poll(MonoTime::ZERO, Revision(0), || snapshot(0))
                    .is_some()
            );
            let before = MonoTime::from_elapsed(Duration::from_nanos(nanos - 1));
            assert!(
                ui.poll(before, Revision(1), || panic!("projection was throttled"))
                    .is_none()
            );
            let due = MonoTime::from_elapsed(Duration::from_nanos(nanos));
            let delta = ui.poll(due, Revision(1), || snapshot(1)).unwrap();
            assert_eq!(delta.checklist_bits, Some(1));
            assert!(delta.header.is_none());
            let idle = MonoTime::from_elapsed(Duration::from_nanos(nanos * 2));
            assert!(
                ui.poll(idle, Revision(1), || panic!("projection was clean"))
                    .is_none()
            );
        }
    }

    #[test]
    fn reports_only_subscriber_relative_row_changes() {
        let mut ui = OverviewCoalescer::default();
        let mut state = snapshot(0);
        let key = TrackerKey {
            slot: 0,
            generation: std::num::NonZeroU64::MIN,
        };
        let id = DongleId("D".into());
        state.trackers = Box::new([TrackerSummary {
            key,
            row_revision: Revision(1),
            identity: TrackerIdentity::Ephemeral {
                origin: EphemeralOrigin::Vmc,
                name: "T".into(),
            },
            dongle_id: None,
            hardware: None,
            assigned_bone: None,
            status: TrackerStatus::Active(ActiveStatus::Ok),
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
            last_mounting_method: Default::default(),
            bone_offset: None,
            mounting_fixed: false,
            mounting_mismatch_deg: None,
            accel_calibration_anomaly_mps2: None,
            continuous_calibration_locked: false,
            drift_rate_deg_per_min: None,
            drift_stability_deg_per_min: None,
            fallback_active: false,
            warmup_state: dangofbt_state::TrackerWarmupState::Unknown,
            firmware_state: dangofbt_state::TrackerFirmwareState::default(),
        }]);
        state.dongles = Box::new([DongleSummary {
            id: id.clone(),
            hardware: Default::default(),
            connected: true,
            paired_count: 0,
        }]);
        let baseline = ui
            .poll(MonoTime::ZERO, Revision(1), || state.clone())
            .unwrap();
        assert_eq!(baseline.trackers_upserted[0].key, key);
        assert_eq!(baseline.dongles_upserted[0].id, id);
        state.dongles[0].paired_count = 1;
        let due = MonoTime::from_elapsed(Duration::from_millis(100));
        let delta = ui.poll(due, Revision(2), || state.clone()).unwrap();
        assert!(delta.trackers_upserted.is_empty());
        assert_eq!(delta.dongles_upserted[0].paired_count, 1);
        state.trackers = Box::new([]);
        state.dongles = Box::new([]);
        let due = MonoTime::from_elapsed(Duration::from_millis(200));
        let delta = ui.poll(due, Revision(3), || state).unwrap();
        assert_eq!(delta.trackers_removed, [key]);
        assert_eq!(delta.dongles_removed, [id]);
    }

    #[test]
    fn tracking_paused_change_emits_header_delta() {
        let mut ui = OverviewCoalescer::default();
        let mut state = snapshot(0);
        let baseline = ui
            .poll(MonoTime::ZERO, Revision(1), || state.clone())
            .unwrap();
        assert!(!baseline.header.unwrap().tracking_paused);

        state.tracking_paused = true;
        let due = MonoTime::from_elapsed(Duration::from_millis(100));
        let delta = ui.poll(due, Revision(2), || state).unwrap();
        assert!(delta.header.unwrap().tracking_paused);
    }
}
