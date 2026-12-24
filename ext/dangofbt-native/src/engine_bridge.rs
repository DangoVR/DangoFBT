//! Rate-limited overview callbacks and typed commands for the Native Shell session.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use dangofbt_domain::{Bone, Command, CommandError, ProfileEpoch, ResetKind, Revision, TrackerKey};
use dangofbt_host::{
    CommandTicket, DiscoveredOfficialConfig, EngineHandle, OfficialImportMode,
    OfficialImportResult, discover_official_configs, import_official_config_from_path,
    import_official_config_from_str,
};
use dangofbt_state::{
    ConfigStore, DongleSummary, OverviewSnapshot, ResetFeedbackEvent, TrackerSummary,
};

/// Maximum delivery rate of the overview stream, independent of the pose and rendering rates.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum OverviewRate {
    /// At most 1 Hz roster/lifecycle checks when the window is minimized or hidden to tray.
    Background,
    /// At most 10 Hz for ordinary use.
    #[default]
    Normal,
    /// At most 30 Hz for visible-but-unfocused debug fast mode.
    UnfocusedFast,
    /// At most 90 Hz for focused debug fast mode.
    Fast,
}

impl OverviewRate {
    /// Minimum spacing between polls that read the engine.
    #[must_use]
    pub const fn interval(self) -> Duration {
        match self {
            Self::Background => Duration::from_secs(1),
            Self::Normal => Duration::from_millis(100),
            Self::UnfocusedFast => Duration::from_nanos(1_000_000_000_u64.div_ceil(30)),
            Self::Fast => Duration::from_nanos(1_000_000_000_u64.div_ceil(90)),
        }
    }
}

/// Accepted, applied and durable revisions of the current engine state, respectively.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverviewRevisions {
    pub accepted: Revision,
    pub applied: Revision,
    pub durable: Revision,
}

impl From<&OverviewSnapshot> for OverviewRevisions {
    fn from(snapshot: &OverviewSnapshot) -> Self {
        Self {
            accepted: snapshot.accepted_revision,
            applied: snapshot.applied_revision,
            durable: snapshot.durable_revision,
        }
    }
}

/// A full initial view or subsequent changes; contains no poses or raw IMU samples.
#[derive(Debug, Default)]
#[non_exhaustive]
pub struct OverviewDelta<'snapshot> {
    /// The receiver should replace its mirror, even if the lists below are empty.
    pub initial: bool,
    pub revisions: Option<OverviewRevisions>,
    pub profile_epoch: Option<ProfileEpoch>,
    pub active_settings_profile: Option<&'snapshot str>,
    pub active_user_profile: Option<&'snapshot str>,
    pub tracking_paused: Option<bool>,
    pub continuous_calibration_bypassed: Option<bool>,
    pub updated_trackers: Vec<&'snapshot TrackerSummary>,
    pub removed_trackers: Vec<TrackerKey>,
    /// The whole dongle list when its membership or status changes.
    pub dongles: Option<&'snapshot [DongleSummary]>,
    pub checklist_bits: Option<u32>,
    pub checklist_checking: Option<bool>,
    pub last_reset: Option<ResetFeedbackEvent>,
}

impl<'snapshot> OverviewDelta<'snapshot> {
    fn between(snapshot: &'snapshot OverviewSnapshot, previous: Option<&OverviewSnapshot>) -> Self {
        let revisions = OverviewRevisions::from(snapshot);
        let Some(previous) = previous else {
            return Self {
                initial: true,
                revisions: Some(revisions),
                profile_epoch: Some(snapshot.profile_epoch),
                active_settings_profile: Some(&snapshot.active_settings_profile),
                active_user_profile: Some(&snapshot.active_user_profile),
                tracking_paused: Some(snapshot.tracking_paused),
                continuous_calibration_bypassed: Some(snapshot.continuous_calibration_bypassed),
                updated_trackers: snapshot.trackers.iter().collect(),
                removed_trackers: Vec::new(),
                dongles: Some(&snapshot.dongles),
                checklist_bits: Some(snapshot.checklist_bits),
                checklist_checking: Some(snapshot.checklist_checking),
                last_reset: snapshot.last_reset,
            };
        };

        let (updated_trackers, removed_trackers) = tracker_changes(snapshot, previous);
        Self {
            initial: false,
            revisions: (revisions != OverviewRevisions::from(previous)).then_some(revisions),
            profile_epoch: (snapshot.profile_epoch != previous.profile_epoch)
                .then_some(snapshot.profile_epoch),
            active_settings_profile: (snapshot.active_settings_profile
                != previous.active_settings_profile)
                .then_some(&snapshot.active_settings_profile),
            active_user_profile: (snapshot.active_user_profile != previous.active_user_profile)
                .then_some(&snapshot.active_user_profile),
            tracking_paused: (snapshot.tracking_paused != previous.tracking_paused)
                .then_some(snapshot.tracking_paused),
            continuous_calibration_bypassed: (snapshot.continuous_calibration_bypassed
                != previous.continuous_calibration_bypassed)
                .then_some(snapshot.continuous_calibration_bypassed),
            updated_trackers,
            removed_trackers,
            dongles: (snapshot.dongles != previous.dongles).then_some(&snapshot.dongles),
            checklist_bits: (snapshot.checklist_bits != previous.checklist_bits)
                .then_some(snapshot.checklist_bits),
            checklist_checking: (snapshot.checklist_checking != previous.checklist_checking)
                .then_some(snapshot.checklist_checking),
            last_reset: (snapshot.last_reset != previous.last_reset)
                .then_some(snapshot.last_reset)
                .flatten(),
        }
    }

    /// Whether this incremental update has no changes to deliver.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        !self.initial
            && self.revisions.is_none()
            && self.profile_epoch.is_none()
            && self.active_settings_profile.is_none()
            && self.active_user_profile.is_none()
            && self.tracking_paused.is_none()
            && self.continuous_calibration_bypassed.is_none()
            && self.updated_trackers.is_empty()
            && self.removed_trackers.is_empty()
            && self.dongles.is_none()
            && self.checklist_bits.is_none()
            && self.checklist_checking.is_none()
            && self.last_reset.is_none()
    }
}

fn tracker_changes<'snapshot>(
    snapshot: &'snapshot OverviewSnapshot,
    previous: &OverviewSnapshot,
) -> (Vec<&'snapshot TrackerSummary>, Vec<TrackerKey>) {
    let current = &snapshot.trackers;
    let old = &previous.trackers;
    if current.len() == old.len() && current.iter().zip(old.iter()).all(|(a, b)| a.key == b.key) {
        let updated = current
            .iter()
            .zip(old.iter())
            .filter(|(a, b)| a.row_revision != b.row_revision)
            .map(|(row, _)| row)
            .collect();
        return (updated, Vec::new());
    }

    let updated = current
        .iter()
        .filter(|row| {
            old.iter()
                .find(|old_row| old_row.key == row.key)
                .is_none_or(|old_row| old_row.row_revision != row.row_revision)
        })
        .collect();
    let removed = old
        .iter()
        .filter(|row| !current.iter().any(|current_row| current_row.key == row.key))
        .map(|row| row.key)
        .collect();
    (updated, removed)
}

fn has_background_change(snapshot: &OverviewSnapshot, previous: &OverviewSnapshot) -> bool {
    OverviewRevisions::from(snapshot) != OverviewRevisions::from(previous)
        || snapshot.profile_epoch != previous.profile_epoch
        || snapshot.active_settings_profile != previous.active_settings_profile
        || snapshot.active_user_profile != previous.active_user_profile
        || snapshot.tracking_paused != previous.tracking_paused
        || snapshot.checklist_bits != previous.checklist_bits
        || snapshot.checklist_checking != previous.checklist_checking
        || snapshot.last_reset != previous.last_reset
        || snapshot.dongles != previous.dongles
        || snapshot.trackers.len() != previous.trackers.len()
        || snapshot
            .trackers
            .iter()
            .zip(&previous.trackers)
            .any(|(a, b)| {
                a.key != b.key
                    || a.status != b.status
                    || a.identity != b.identity
                    || a.assigned_bone != b.assigned_bone
                    || a.mounting != b.mounting
                    || a.mounting_fixed != b.mounting_fixed
            })
}

type OverviewCallback = dyn Fn(&OverviewDelta<'_>) + Send + Sync;

struct Listener {
    callback: Box<OverviewCallback>,
    stopped: AtomicBool,
}

struct Subscriber {
    listener: Arc<Listener>,
    needs_initial: bool,
}

#[derive(Default)]
struct Subscribers {
    next_id: u64,
    entries: BTreeMap<u64, Subscriber>,
    engine: Option<EngineHandle>,
    desired_fast: bool,
    fast_acquired: bool,
}

impl Subscribers {
    fn sync_fast_overview(&mut self) {
        let should_be_fast = self.desired_fast && !self.entries.is_empty();
        if should_be_fast != self.fast_acquired {
            if let Some(engine) = &self.engine {
                if should_be_fast {
                    engine.acquire_ui_fast_overview();
                } else {
                    engine.release_ui_fast_overview();
                }
            }
            self.fast_acquired = should_be_fast;
        }
    }
}

/// Stops a subscription when called explicitly or when its owning scope is dropped.
#[derive(Debug)]
#[must_use = "dropping the token stops this overview subscription"]
pub struct SubscriptionToken {
    id: u64,
    subscribers: Weak<Mutex<Subscribers>>,
}

impl SubscriptionToken {
    /// Disconnects the callback. A delivery already in flight may finish.
    pub fn stop(&self) {
        let Some(subscribers) = self.subscribers.upgrade() else {
            return;
        };
        // Drop the callback outside the lock: its captures may own other subscriptions.
        let subscriber = {
            let mut guard = subscribers
                .lock()
                .expect("overview subscription registry poisoned");
            let removed = guard.entries.remove(&self.id);
            guard.sync_fast_overview();
            removed
        };
        if let Some(subscriber) = subscriber {
            subscriber.listener.stopped.store(true, Ordering::Release);
        }
    }
}

impl Drop for SubscriptionToken {
    fn drop(&mut self) {
        self.stop();
    }
}

#[derive(Debug)]
enum Source {
    Live(EngineHandle),
    Offline(Option<OverviewSnapshot>),
}

/// Reads the host on the UI scheduler and forwards only subscriber-relative overview updates.
pub struct EngineBridge {
    source: Source,
    subscribers: Arc<Mutex<Subscribers>>,
    rate: OverviewRate,
    last_polled: Option<Instant>,
    previous: Option<(Option<Revision>, Arc<OverviewSnapshot>)>,
    pending: Vec<(Arc<Listener>, bool)>,
}

impl std::fmt::Debug for EngineBridge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EngineBridge")
            .field("source", &self.source)
            .field("rate", &self.rate)
            .finish_non_exhaustive()
    }
}

impl EngineBridge {
    /// Attaches the bridge to a running host without creating another server.
    #[must_use]
    pub fn new(engine: EngineHandle) -> Self {
        Self::with_source(Source::Live(engine))
    }

    /// Returns the attached host, if this is a live session.
    #[must_use]
    pub fn engine(&self) -> Option<&EngineHandle> {
        match &self.source {
            Source::Live(engine) => Some(engine),
            Source::Offline(_) => None,
        }
    }

    /// Creates a read-only session driven by supplied snapshots, with no running host.
    #[must_use]
    pub fn offline(snapshot: OverviewSnapshot) -> Self {
        Self::with_source(Source::Offline(Some(snapshot)))
    }

    /// Creates a detached session with no running host and no offline snapshot.
    #[must_use]
    pub fn detached() -> Self {
        Self::with_source(Source::Offline(None))
    }

    fn with_source(source: Source) -> Self {
        let engine = match &source {
            Source::Live(engine) => Some(engine.clone()),
            Source::Offline(_) => None,
        };
        Self {
            source,
            subscribers: Arc::new(Mutex::new(Subscribers {
                engine,
                ..Subscribers::default()
            })),
            rate: OverviewRate::default(),
            last_polled: None,
            previous: None,
            pending: Vec::new(),
        }
    }

    /// Supplies the next offline snapshot, returning false if the bridge uses a live host.
    pub fn update_offline_overview(&mut self, snapshot: OverviewSnapshot) -> bool {
        if let Source::Offline(current) = &mut self.source {
            *current = Some(snapshot);
            true
        } else {
            false
        }
    }

    /// Sets the delivery cadence without resetting a subscriber's mirror.
    pub fn set_rate(&mut self, rate: OverviewRate) {
        self.rate = rate;
        let mut subscribers = self
            .subscribers
            .lock()
            .expect("overview subscription registry poisoned");
        subscribers.desired_fast = matches!(rate, OverviewRate::Fast | OverviewRate::UnfocusedFast);
        subscribers.sync_fast_overview();
    }

    /// Returns the configured delivery rate.
    #[must_use]
    pub const fn rate(&self) -> OverviewRate {
        self.rate
    }

    /// Registers an overview callback; the first eligible poll sends a full view.
    pub fn subscribe(
        &self,
        callback: impl Fn(&OverviewDelta<'_>) + Send + Sync + 'static,
    ) -> SubscriptionToken {
        let mut subscribers = self
            .subscribers
            .lock()
            .expect("overview subscription registry poisoned");
        let id = subscribers.next_id;
        subscribers.next_id += 1;
        subscribers.entries.insert(
            id,
            Subscriber {
                listener: Arc::new(Listener {
                    callback: Box::new(callback),
                    stopped: AtomicBool::new(false),
                }),
                needs_initial: true,
            },
        );
        subscribers.sync_fast_overview();
        SubscriptionToken {
            id,
            subscribers: Arc::downgrade(&self.subscribers),
        }
    }

    /// Forces an immediate poll regardless of the normal cadence interval.
    pub fn poll_now(&mut self, now: Instant) -> usize {
        self.last_polled = None;
        self.poll_internal(now, true)
    }

    /// Samples the latest snapshot if due and returns the number of callbacks delivered.
    ///
    /// Invoke on the UI scheduler with a monotonic clock. The bridge does not spawn threads.
    pub fn poll(&mut self, now: Instant) -> usize {
        self.poll_internal(now, false)
    }

    fn poll_internal(&mut self, now: Instant, force: bool) -> usize {
        if !force
            && self
                .last_polled
                .is_some_and(|last| now.saturating_duration_since(last) < self.rate.interval())
            || self
                .subscribers
                .lock()
                .expect("overview subscription registry poisoned")
                .entries
                .is_empty()
        {
            return 0;
        }
        self.last_polled = Some(now);
        let any_needs_initial = self
            .subscribers
            .lock()
            .expect("overview subscription registry poisoned")
            .entries
            .values()
            .any(|sub| sub.needs_initial);
        let next: Option<(Option<Revision>, Arc<OverviewSnapshot>)> = match &mut self.source {
            Source::Live(engine) => {
                let (rev, snap) = engine.overview_with_revision();
                if !any_needs_initial
                    && let Some((prev_rev, prev_snap)) = self.previous.as_ref()
                    && (*prev_rev == Some(rev)
                        || (!force
                            && self.rate == OverviewRate::Background
                            && !has_background_change(&snap, prev_snap)))
                {
                    return 0;
                }
                Some((Some(rev), snap))
            }
            Source::Offline(snapshot) => {
                if !any_needs_initial
                    && !force
                    && self.rate == OverviewRate::Background
                    && let (Some(snap), Some((_, prev_snap))) =
                        (snapshot.as_ref(), self.previous.as_ref())
                    && !has_background_change(snap, prev_snap)
                {
                    return 0;
                }
                snapshot.take().map(|snap| (None, Arc::new(snap)))
            }
        };
        let (snapshot, delta) = if let Some((_, snapshot)) = next.as_ref() {
            (
                snapshot.as_ref(),
                OverviewDelta::between(
                    snapshot.as_ref(),
                    self.previous.as_ref().map(|(_, prev)| prev.as_ref()),
                ),
            )
        } else if let Some((_, snapshot)) = self.previous.as_ref() {
            (snapshot.as_ref(), OverviewDelta::default())
        } else {
            return 0;
        };
        let changed = !delta.is_empty();
        let mut need_full = false;
        for subscriber in self
            .subscribers
            .lock()
            .expect("overview subscription registry poisoned")
            .entries
            .values_mut()
        {
            let initial = std::mem::take(&mut subscriber.needs_initial);
            need_full |= initial;
            if initial || changed {
                self.pending
                    .push((Arc::clone(&subscriber.listener), initial));
            }
        }
        let full = (need_full && !delta.initial).then(|| OverviewDelta::between(snapshot, None));
        let mut delivered = 0;
        for (listener, initial) in self.pending.drain(..) {
            if !listener.stopped.load(Ordering::Acquire) {
                (listener.callback)(if initial {
                    full.as_ref().unwrap_or(&delta)
                } else {
                    &delta
                });
                delivered += 1;
            }
        }
        if next.is_some() {
            self.previous = next;
        }
        delivered
    }

    /// Submits a domain command without waiting for completion on the UI thread.
    ///
    /// # Errors
    /// Returns the host's admission failure, or a precondition error while offline.
    pub fn dispatch_command(&self, command: Command) -> Result<CommandTicket, CommandError> {
        match &self.source {
            Source::Live(engine) => engine.submit(command),
            Source::Offline(_) => Err(CommandError::Precondition("no engine attached")),
        }
    }

    /// Requests the selected calibration reset.
    ///
    /// # Errors
    /// Returns the same admission errors as [`Self::dispatch_command`].
    pub fn reset(&self, kind: ResetKind) -> Result<CommandTicket, CommandError> {
        self.dispatch_command(Command::Reset(kind))
    }

    /// Pauses tracking until resumed.
    ///
    /// # Errors
    /// Returns the same admission errors as [`Self::dispatch_command`].
    pub fn pause_tracking(&self) -> Result<CommandTicket, CommandError> {
        self.dispatch_command(Command::SetPauseTracking(true))
    }

    /// Resumes tracking after a pause.
    ///
    /// # Errors
    /// Returns the same admission errors as [`Self::dispatch_command`].
    pub fn resume_tracking(&self) -> Result<CommandTicket, CommandError> {
        self.dispatch_command(Command::SetPauseTracking(false))
    }

    /// Assigns or clears a tracker's role for the UI's current profile epoch.
    ///
    /// # Errors
    /// Returns the same admission errors as [`Self::dispatch_command`].
    pub fn assign_tracker(
        &self,
        tracker: TrackerKey,
        epoch: ProfileEpoch,
        bone: Option<Bone>,
    ) -> Result<CommandTicket, CommandError> {
        self.dispatch_command(Command::AssignTracker {
            tracker,
            epoch,
            bone,
        })
    }

    /// Discovers SlimeVR configurations on the host, excluding `store`'s own directory.
    #[must_use]
    pub fn discover_official_configs(&self, store: &ConfigStore) -> Vec<DiscoveredOfficialConfig> {
        discover_official_configs(Some(store.directory()))
    }

    /// Imports a SlimeVR file or `v22` directory into `store` and this bridge's live engine.
    pub fn import_official_config_path(
        &self,
        path: &std::path::Path,
        store: &ConfigStore,
        mode: OfficialImportMode,
    ) -> Result<OfficialImportResult, String> {
        import_official_config_from_path(path, store, self.engine(), mode)
    }

    /// Imports raw SlimeVR configuration text into `store` and this bridge's live engine.
    pub fn import_official_config_str(
        &self,
        file_name: &str,
        raw: &str,
        store: &ConfigStore,
        mode: OfficialImportMode,
    ) -> Result<OfficialImportResult, String> {
        import_official_config_from_str(file_name, raw, store, self.engine(), mode)
    }
}

impl Drop for EngineBridge {
    fn drop(&mut self) {
        let mut subscribers = self
            .subscribers
            .lock()
            .expect("overview subscription registry poisoned");
        subscribers.desired_fast = false;
        subscribers.sync_fast_overview();
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU64;
    use std::sync::atomic::AtomicUsize;

    use dangofbt_domain::{HardwareTrackerId, TrackerIdentity, TrackerStatus};

    use super::*;

    fn snapshot(checklist_bits: u32) -> OverviewSnapshot {
        OverviewSnapshot {
            accepted_revision: Revision(1),
            applied_revision: Revision(1),
            durable_revision: Revision(1),
            profile_epoch: ProfileEpoch(1),
            active_settings_profile: "default".into(),
            active_user_profile: "default".into(),
            tracking_paused: false,
            continuous_calibration_bypassed: false,
            trackers: Box::default(),
            dongles: Box::default(),
            checklist_bits,
            checklist_checking: false,
            last_reset: None,
        }
    }

    fn tracker(slot: u32, revision: u64) -> TrackerSummary {
        TrackerSummary {
            key: TrackerKey {
                slot,
                generation: NonZeroU64::MIN,
            },
            row_revision: Revision(revision),
            identity: TrackerIdentity::Persistent(HardwareTrackerId::Udp {
                device_mac_or_host: "tracker".into(),
                sensor_index: slot.try_into().unwrap(),
            }),
            dongle_id: None,
            hardware: None,
            assigned_bone: None,
            status: TrackerStatus::Busy,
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
            warmup_state: dangofbt_state::TrackerWarmupState::Unknown,
            firmware_state: dangofbt_state::TrackerFirmwareState::default(),
            drift_rate_deg_per_min: None,
            drift_stability_deg_per_min: None,
            fallback_active: false,
        }
    }

    #[test]
    fn tracker_deltas_follow_key_and_revision_not_list_position() {
        let mut before = snapshot(0);
        before.trackers = Box::new([tracker(0, 1), tracker(1, 1), tracker(2, 1)]);
        let mut after = snapshot(0);
        after.trackers = Box::new([tracker(2, 1), tracker(0, 2), tracker(3, 1)]);

        let delta = OverviewDelta::between(&after, Some(&before));
        let updated: Vec<_> = delta
            .updated_trackers
            .iter()
            .map(|row| row.key.slot)
            .collect();
        assert_eq!(updated, [0, 3]);
        assert_eq!(delta.removed_trackers, [before.trackers[1].key]);
    }

    #[test]
    fn subscribers_receive_their_own_initial_view_and_stop_idempotently() {
        let mut bridge = EngineBridge::offline(snapshot(1));
        let first = Arc::new(Mutex::new(Vec::new()));
        let capture = Arc::clone(&first);
        let token = bridge.subscribe(move |delta| {
            capture
                .lock()
                .unwrap()
                .push((delta.initial, delta.checklist_bits));
        });
        let start = Instant::now();
        assert_eq!(bridge.poll(start), 1);

        let late = Arc::new(Mutex::new(Vec::new()));
        let capture = Arc::clone(&late);
        let late_token = bridge.subscribe(move |delta| {
            capture
                .lock()
                .unwrap()
                .push((delta.initial, delta.checklist_bits));
        });
        assert!(bridge.update_offline_overview(snapshot(2)));
        assert_eq!(bridge.poll(start + Duration::from_millis(99)), 0);
        assert_eq!(bridge.poll(start + Duration::from_millis(100)), 2);
        assert_eq!(*first.lock().unwrap(), [(true, Some(1)), (false, Some(2))]);
        assert_eq!(*late.lock().unwrap(), [(true, Some(2))]);

        token.stop();
        token.stop();
        assert_eq!(Arc::strong_count(&first), 1);
        assert_eq!(bridge.poll(start + Duration::from_millis(200)), 0);
        drop(late_token);
        assert_eq!(Arc::strong_count(&late), 1);
        assert!(bridge.update_offline_overview(snapshot(3)));
        assert_eq!(bridge.poll(start + Duration::from_millis(300)), 0);
    }

    #[test]
    fn a_callback_can_stop_another_callback_before_it_runs() {
        let mut bridge = EngineBridge::offline(snapshot(1));
        let later = Arc::new(Mutex::new(None));
        let capture = Arc::clone(&later);
        let _first = bridge.subscribe(move |_| drop(capture.lock().unwrap().take()));
        *later.lock().unwrap() = Some(bridge.subscribe(|_| panic!("stopped callback ran")));
        assert_eq!(bridge.poll(Instant::now()), 1);
        assert!(later.lock().unwrap().is_none());
    }

    #[test]
    fn fast_mode_changes_cadence_without_rehydrating() {
        let mut bridge = EngineBridge::offline(snapshot(1));
        let initial_deliveries = Arc::new(AtomicUsize::new(0));
        let capture = Arc::clone(&initial_deliveries);
        let _token = bridge.subscribe(move |delta| {
            if delta.initial {
                capture.fetch_add(1, Ordering::Relaxed);
            }
        });
        let start = Instant::now();
        assert_eq!(bridge.poll(start), 1);
        assert!(bridge.update_offline_overview(snapshot(2)));
        let next = start + OverviewRate::Fast.interval();
        assert_eq!(bridge.poll(next), 0);
        bridge.set_rate(OverviewRate::Fast);
        assert_eq!(bridge.poll(next - Duration::from_nanos(1)), 0);
        assert_eq!(bridge.poll(next), 1);
        assert_eq!(initial_deliveries.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn offline_commands_do_not_report_fake_success() {
        let bridge = EngineBridge::offline(snapshot(0));
        assert!(matches!(
            bridge.reset(ResetKind::Yaw),
            Err(CommandError::Precondition("no engine attached"))
        ));
    }

    #[test]
    fn background_rate_suppresses_telemetry_churn_and_flushes_on_restore() {
        let mut initial = snapshot(0);
        initial.trackers = Box::new([tracker(0, 1)]);
        let mut bridge = EngineBridge::offline(initial);
        let delivered_revs = Arc::new(Mutex::new(Vec::new()));
        let capture = Arc::clone(&delivered_revs);
        let _token = bridge.subscribe(move |delta| {
            capture.lock().unwrap().push((
                delta.initial,
                delta
                    .updated_trackers
                    .iter()
                    .map(|t| (t.key.slot, t.row_revision.0, t.rotation_deg))
                    .collect::<Vec<_>>(),
            ));
        });

        let start = Instant::now();
        assert_eq!(bridge.poll(start), 1);

        // Minimize / hide window: switch to Background rate.
        bridge.set_rate(OverviewRate::Background);

        // Pure IMU telemetry churn (rotation/accel/tps bumping row_revision) is suppressed.
        let mut moved = snapshot(0);
        let mut moved_row = tracker(0, 2);
        moved_row.rotation_deg = Some([12.0, 45.0, -8.0]);
        moved_row.tps = 200;
        moved.trackers = Box::new([moved_row]);
        assert!(bridge.update_offline_overview(moved));
        assert_eq!(bridge.poll(start + Duration::from_millis(200)), 0);
        assert_eq!(bridge.poll(start + Duration::from_secs(2)), 0);
        assert_eq!(delivered_revs.lock().unwrap().len(), 1);

        // Restoring window switches back to Normal and flushes accumulated telemetry immediately.
        bridge.set_rate(OverviewRate::Normal);
        assert_eq!(bridge.poll_now(start + Duration::from_millis(2_100)), 1);
        assert_eq!(
            delivered_revs.lock().unwrap()[1],
            (false, vec![(0, 2, Some([12.0, 45.0, -8.0]))])
        );

        // Roster changes (e.g. second tracker connecting while minimized) still deliver in Background.
        bridge.set_rate(OverviewRate::Background);
        let mut roster_change = snapshot(0);
        roster_change.trackers = Box::new([tracker(0, 2), tracker(1, 1)]);
        assert!(bridge.update_offline_overview(roster_change));
        assert_eq!(bridge.poll(start + Duration::from_millis(3_200)), 1);
        assert_eq!(delivered_revs.lock().unwrap()[2].1.len(), 1);
        assert_eq!(delivered_revs.lock().unwrap()[2].1[0].0, 1);
    }

    #[test]
    fn tracking_paused_delta_emits_on_initial_and_change_even_in_background() {
        let mut bridge = EngineBridge::offline(snapshot(0));
        let paused_events = Arc::new(Mutex::new(Vec::new()));
        let capture = Arc::clone(&paused_events);
        let _token = bridge.subscribe(move |delta| {
            capture
                .lock()
                .unwrap()
                .push((delta.initial, delta.tracking_paused));
        });

        let start = Instant::now();
        assert_eq!(bridge.poll(start), 1);
        bridge.set_rate(OverviewRate::Background);

        let mut paused = snapshot(0);
        paused.tracking_paused = true;
        assert!(bridge.update_offline_overview(paused));
        assert_eq!(bridge.poll(start + Duration::from_secs(2)), 1);

        let mut unchanged = snapshot(0);
        unchanged.tracking_paused = true;
        assert!(bridge.update_offline_overview(unchanged));
        assert_eq!(bridge.poll(start + Duration::from_secs(4)), 0);

        assert_eq!(
            *paused_events.lock().unwrap(),
            vec![(true, Some(false)), (false, Some(true))]
        );
    }

    #[test]
    fn unfocused_fast_rate_delivers_telemetry_at_30hz_without_suppressing_updates() {
        let mut bridge = EngineBridge::offline(snapshot(0));
        let delivered = Arc::new(Mutex::new(Vec::new()));
        let capture = Arc::clone(&delivered);
        let _token = bridge.subscribe(move |delta| {
            capture.lock().unwrap().push(
                delta
                    .updated_trackers
                    .iter()
                    .map(|row| row.row_revision)
                    .collect::<Vec<_>>(),
            );
        });

        let start = Instant::now();
        assert_eq!(bridge.poll(start), 1);

        bridge.set_rate(OverviewRate::UnfocusedFast);
        let mut telemetry_only = snapshot(0);
        telemetry_only.trackers = Box::new([tracker(0, 2)]);
        assert!(bridge.update_offline_overview(telemetry_only));
        // Too soon before the 30 Hz interval elapses.
        assert_eq!(bridge.poll(start + Duration::from_millis(20)), 0);
        // Delivers telemetry once the 30 Hz interval elapses.
        assert_eq!(
            bridge.poll(start + OverviewRate::UnfocusedFast.interval()),
            1
        );
        assert_eq!(delivered.lock().unwrap()[1], vec![Revision(2)]);
    }

    #[test]
    fn checklist_checking_transition_delivers_delta_even_with_zero_bits() {
        let mut initial = snapshot(0);
        initial.checklist_checking = true;
        let mut bridge = EngineBridge::offline(initial);
        let events = Arc::new(Mutex::new(Vec::new()));
        let capture = Arc::clone(&events);
        let _token = bridge.subscribe(move |delta| {
            capture.lock().unwrap().push((
                delta.initial,
                delta.checklist_bits,
                delta.checklist_checking,
            ));
        });

        let start = Instant::now();
        assert_eq!(bridge.poll(start), 1);

        let cleared = snapshot(0);
        assert!(bridge.update_offline_overview(cleared));
        assert_eq!(bridge.poll(start + Duration::from_millis(200)), 1);

        assert_eq!(
            *events.lock().unwrap(),
            vec![(true, Some(0), Some(true)), (false, None, Some(false))]
        );
    }
}
