use std::collections::btree_map::Entry;

use dangofbt_domain::{
    Bone, CaptureTime, DongleId, FusionBackend, HardwareTrackerId, IngressEvent, LiveChannel,
    MonoTime, Rotation, SessionId, TrackerCalibrationEvent, TrackerCalibrationKind,
    TrackerCalibrationOutcome, TrackerEventSource, TrackerFirmwareEvent, TrackerFirmwareEventKind,
    TrackerHardwareMeta, TrackerIdentity, TrackerKey, TrackerPowerPhase, TrackerRestDetail,
    TrackerRestState, TrackerStatus, TransportOrigin,
};
use dangofbt_solver::SkeletonSolver;
use dangofbt_state::{
    DongleSummary, RestorePlacementOutcome, TrackerFacts, TrackerWarmupState, hand_side_for_bone,
};

use super::tracker_input::{
    FIRMWARE_NOTICE_TTL, Session, TrackerInput, effective_yaw_rate, opt_f32_changed, opt_i8_changed,
};
use super::{Mounting, OK, StepGap, World};
use crate::EngineSink;

impl World {
    pub(super) fn ingress(
        &mut self,
        at: MonoTime,
        event: &IngressEvent,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) {
        match event {
            IngressEvent::SessionOpened { session, origin } => {
                self.on_session_opened(*session, *origin);
            }
            IngressEvent::SessionClosed { session } => self.close(*session, solver),
            IngressEvent::DongleAttached {
                session,
                dongle,
                meta,
            } => self.on_dongle_attached(*session, dongle, meta),
            IngressEvent::TrackerRegistered {
                channel,
                identity,
                meta,
            } => {
                let first_position = meta.intended_role.filter(|_| {
                    matches!(
                        identity,
                        TrackerIdentity::Persistent(HardwareTrackerId::Udp { .. })
                    ) && self
                        .channel_key(*channel)
                        .and_then(|key| self.inputs.get(&key))
                        .is_none_or(|input| input.intended_role.is_none())
                });
                self.register(at, *channel, identity, meta, solver);
                if let Some(bone) = first_position
                    && let Some(key) = self.channel_key(*channel)
                {
                    self.assign_udp_position(at, key, bone, solver, sink);
                }
            }
            IngressEvent::TrackerUnpaired { channel } => {
                if let Some(key) = self.channel_key(*channel) {
                    self.detach(key, true, solver);
                    self.update_session_dongle(channel.session);
                }
            }
            IngressEvent::TrackerStatusUpdated {
                channel,
                status,
                completed_rest_calibration,
            } => self.on_status_updated(at, *channel, *status, *completed_rest_calibration, solver),
            IngressEvent::Sample { channel, sample } => {
                if let Some(key) = self.channel_key(*channel) {
                    self.record_step_raw(at, key, sample);
                    self.sample(at, key, sample, solver, sink);
                }
            }
            IngressEvent::WakeOnMotion {
                channel,
                captured_at,
                deadline,
            } => self.on_wake_on_motion(*channel, *captured_at, *deadline, solver),
            IngressEvent::OcclusionChanged { channel, occluded } => {
                self.on_occlusion_changed(*channel, *occluded, solver);
            }
            IngressEvent::Telemetry {
                channel,
                captured_at,
                battery_pct,
                volts,
                temp_c,
                rssi_dbm,
            } => {
                self.on_telemetry(
                    *channel,
                    *captured_at,
                    *battery_pct,
                    *volts,
                    *temp_c,
                    *rssi_dbm,
                    solver,
                );
            }
            IngressEvent::PacketLoss {
                channel,
                captured_at,
                received,
                lost,
            } => self.on_packet_loss(*channel, *captured_at, *received, *lost),
            IngressEvent::PingRtt {
                channel,
                captured_at,
                rtt_ms,
            } => self.on_ping_rtt(*channel, *captured_at, *rtt_ms, solver),
            IngressEvent::BatteryRuntime {
                channel,
                captured_at,
                runtime_us,
            } => self.on_battery_runtime(*channel, *captured_at, *runtime_us, solver),
            IngressEvent::ButtonAction {
                channel,
                captured_at,
                ..
            } => self.on_button_action(*channel, *captured_at, solver),
            IngressEvent::TrackerEvent {
                channel,
                captured_at,
                event,
            } => self.on_tracker_event(*channel, *captured_at, *event, solver, sink),
            IngressEvent::ContinuityGap {
                session, channel, ..
            } => self.on_continuity_gap(*session, *channel),
        }
    }

    fn on_session_opened(&mut self, session: SessionId, origin: TransportOrigin) {
        if let Entry::Vacant(entry) = self.sessions.entry(session) {
            entry.insert(Session {
                origin,
                dongle: None,
                channels: Default::default(),
            });
            let policy = origin.policy();
            self.topology_dirty |= policy.is_external_output()
                || policy.route_output().is_some()
                || policy.is_driver_connection();
            self.changed();
        }
    }

    fn on_dongle_attached(
        &mut self,
        session: SessionId,
        dongle: &DongleId,
        meta: &dangofbt_domain::DongleHardwareMeta,
    ) {
        let Some(state) = self.sessions.get_mut(&session) else {
            return;
        };
        if state.dongle.as_ref() != Some(dongle) {
            let old = state.dongle.replace(dongle.clone());
            let revision = self.revisions.advance_urgent();
            for &key in state.channels.values() {
                let row = self
                    .trackers
                    .telemetry_mut(key)
                    .expect("registered dongle tracker");
                *row.dongle_id = Some(dongle.clone());
                *row.row_revision = revision;
            }
            if let Some(old) = old {
                self.update_dongle(&old, None);
            }
        }
        self.update_dongle(dongle, Some(meta));
    }

    fn on_status_updated(
        &mut self,
        at: MonoTime,
        channel: LiveChannel,
        status: TrackerStatus,
        completed_rest_calibration: Option<bool>,
        solver: &mut SkeletonSolver,
    ) {
        let Some(key) = self.channel_key(channel) else {
            return;
        };
        let Some(input) = self.inputs.get_mut(&key) else {
            return;
        };
        if status == TrackerStatus::Occluded {
            input.transport_status = OK;
            input.occluded = true;
        } else {
            input.transport_status = status;
            input.occluded = false;
            if matches!(
                status,
                TrackerStatus::Active(
                    dangofbt_domain::ActiveStatus::Sleeping
                        | dangofbt_domain::ActiveStatus::TimedOut
                )
            ) {
                input.heading_gap_pending = true;
            }
            if status == TrackerStatus::Disconnected {
                input.wom_rollover_until = None;
                input.wom_slept = false;
                input.silent_timeout_wake = false;
                input.pending_unannounced_nonce = None;
            } else if input.origin.policy().supports_wom_sleep() {
                match status {
                    TrackerStatus::Active(dangofbt_domain::ActiveStatus::Sleeping) => {
                        input.wom_slept = true;
                        input.silent_timeout_wake = false;
                        input.pending_unannounced_nonce = None;
                    }
                    TrackerStatus::Active(dangofbt_domain::ActiveStatus::TimedOut)
                        if !input.shutdown_announced =>
                    {
                        input.silent_timeout_wake = true;
                    }
                    _ => {}
                }
            }
        }
        if status.is_present() {
            input.last_seen = input.last_seen.max(at);
        }
        let deadline = input.watchdog_at(self.profiles.udp_disconnect_after);
        self.note_watchdog(deadline);
        if let Some(completed) = completed_rest_calibration {
            self.trackers
                .set_rest_calibration(key, Some(completed))
                .expect("registered status-updated tracker");
            self.changed();
        }
        self.sync_status(key, solver);
        if self.trackers.get(key).is_some_and(|row| row.status != OK) {
            self.step_source_gap(key, StepGap::Inactive);
        }
        if self
            .trackers
            .calibration(key)
            .is_some_and(|cal| cal.needs_full_reset)
        {
            self.handoff_clear_tracker(key);
        }
    }

    fn on_wake_on_motion(
        &mut self,
        channel: LiveChannel,
        captured_at: CaptureTime,
        deadline: Option<MonoTime>,
        solver: &mut SkeletonSolver,
    ) {
        let Some(key) = self.channel_key(channel) else {
            return;
        };
        let input = self.inputs.get_mut(&key).expect("bound WOM tracker");
        input.wom_deadline = deadline;
        if let Some(dl) = deadline {
            input.shutdown_announced = false;
            input.wom_rollover_until = Some(MonoTime::from_elapsed(
                dl.as_duration()
                    + super::tracker_input::WOM_WINDOW
                    + super::tracker_input::HID_TIMEOUT
                    + super::tracker_input::WOM_ROLLOVER_GRACE,
            ));
        } else {
            input.wom_rollover_until = None;
            input.wom_slept = false;
        }
        self.touch(key, captured_at);
        self.sync_status(key, solver);
        if self.trackers.get(key).is_some_and(|row| row.status != OK) {
            self.step_source_gap(key, StepGap::Inactive);
        }
        if self
            .trackers
            .calibration(key)
            .is_some_and(|cal| cal.needs_full_reset)
        {
            self.handoff_clear_tracker(key);
        }
    }

    fn on_occlusion_changed(
        &mut self,
        channel: LiveChannel,
        occluded: bool,
        solver: &mut SkeletonSolver,
    ) {
        let Some(key) = self.channel_key(channel) else {
            return;
        };
        self.inputs
            .get_mut(&key)
            .expect("bound occlusion tracker")
            .occluded = occluded;
        self.sync_status(key, solver);
        if self.trackers.get(key).is_some_and(|row| row.status != OK) {
            self.step_source_gap(key, StepGap::Inactive);
        }
        if self
            .trackers
            .calibration(key)
            .is_some_and(|cal| cal.needs_full_reset)
        {
            self.handoff_clear_tracker(key);
        }
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "forwards IngressEvent::Telemetry fields without extra allocation"
    )]
    fn on_telemetry(
        &mut self,
        channel: LiveChannel,
        captured_at: CaptureTime,
        battery_pct: Option<f32>,
        volts: Option<f32>,
        temp_c: Option<f32>,
        rssi_dbm: Option<i8>,
        solver: &mut SkeletonSolver,
    ) {
        let Some(key) = self.channel_key(channel) else {
            return;
        };
        if let Some(rssi) = rssi_dbm {
            self.telemetry.connection_health.record_rssi(key, rssi);
        }
        self.touch(key, captured_at);
        self.sync_status(key, solver);
        if let Some(temp) = temp_c
            && let Some(input) = self.inputs.get_mut(&key)
            && input.status().is_present()
        {
            input.temp_history.record(captured_at.0, temp);
        }
        let row = self
            .trackers
            .get(key)
            .expect("registered telemetry tracker");
        let next_battery_pct = battery_pct.or(row.battery_pct);
        let next_battery_volts = volts.or(row.battery_volts);
        let next_temp_c = temp_c.or(row.temp_c);
        let next_rssi_dbm = rssi_dbm.or(row.rssi_dbm);
        if opt_f32_changed(row.battery_pct, next_battery_pct, 0.005)
            || opt_f32_changed(row.battery_volts, next_battery_volts, 0.005)
            || opt_f32_changed(row.temp_c, next_temp_c, 0.05)
            || opt_i8_changed(row.rssi_dbm, next_rssi_dbm, 2)
        {
            let revision = self.telemetry_changed();
            let row = self
                .trackers
                .telemetry_mut(key)
                .expect("registered telemetry tracker");
            *row.row_revision = revision;
            *row.battery_pct = next_battery_pct;
            *row.battery_volts = next_battery_volts;
            *row.temp_c = next_temp_c;
            *row.rssi_dbm = next_rssi_dbm;
        }
        if temp_c.is_some() {
            self.refresh_warmup_for(key, captured_at.0.max(self.last_engine_at));
        }
    }

    fn on_packet_loss(
        &mut self,
        channel: LiveChannel,
        captured_at: CaptureTime,
        received: u32,
        lost: u32,
    ) {
        let Some(key) = self.channel_key(channel) else {
            return;
        };
        let Some(tracker) = self.inputs.get_mut(&key) else {
            return;
        };
        let stats = tracker.packet_loss.record(captured_at.0, received, lost);
        self.telemetry.connection_health.record_packet_loss(
            key,
            stats.fraction,
            stats.total_received,
            stats.total_lost,
        );
        let row = self
            .trackers
            .get(key)
            .expect("registered packet-loss tracker");
        if row.packet_loss_pct != stats.fraction
            || row.packets_received != Some(stats.window_received)
            || row.packets_lost != Some(stats.window_lost)
            || row.total_packets_received != Some(stats.total_received)
            || row.total_packets_lost != Some(stats.total_lost)
        {
            let revision = self.telemetry_changed();
            let row = self
                .trackers
                .telemetry_mut(key)
                .expect("registered packet-loss tracker");
            *row.packet_loss_pct = stats.fraction;
            *row.packets_received = Some(stats.window_received);
            *row.packets_lost = Some(stats.window_lost);
            *row.total_packets_received = Some(stats.total_received);
            *row.total_packets_lost = Some(stats.total_lost);
            *row.row_revision = revision;
        }
    }

    fn on_ping_rtt(
        &mut self,
        channel: LiveChannel,
        captured_at: CaptureTime,
        rtt_ms: u16,
        solver: &mut SkeletonSolver,
    ) {
        let Some(key) = self.channel_key(channel) else {
            return;
        };
        self.touch(key, captured_at);
        self.sync_status(key, solver);
        let row = self.trackers.get(key).expect("registered ping tracker");
        if row.ping_ms != Some(rtt_ms) {
            let revision = self.telemetry_changed();
            let row = self
                .trackers
                .telemetry_mut(key)
                .expect("registered ping tracker");
            *row.ping_ms = Some(rtt_ms);
            *row.row_revision = revision;
        }
    }

    fn on_battery_runtime(
        &mut self,
        channel: LiveChannel,
        captured_at: CaptureTime,
        runtime_us: Option<i64>,
        solver: &mut SkeletonSolver,
    ) {
        let Some(key) = self.channel_key(channel) else {
            return;
        };
        self.touch(key, captured_at);
        self.sync_status(key, solver);
        let row = self.trackers.get(key).expect("registered runtime tracker");
        if row.battery_runtime_us != runtime_us {
            let revision = self.telemetry_changed();
            let row = self
                .trackers
                .telemetry_mut(key)
                .expect("registered runtime tracker");
            *row.battery_runtime_us = runtime_us;
            *row.row_revision = revision;
        }
    }

    fn on_button_action(
        &mut self,
        channel: LiveChannel,
        captured_at: CaptureTime,
        solver: &mut SkeletonSolver,
    ) {
        let Some(key) = self.channel_key(channel) else {
            return;
        };
        self.touch(key, captured_at);
        self.sync_status(key, solver);
        let bone = self.trackers.get(key).and_then(|row| row.assigned_bone);
        let config = self.profiles.settings.tracker_action_config();
        let prev_tap = self.calibration.tap_detector.last_setup_tap();
        self.calibration.tap_detector.on_button(
            key,
            captured_at.0,
            bone,
            config,
            self.telemetry.tracked_physical_bones,
        );
        if self.calibration.tap_detector.last_setup_tap() != prev_tap {
            self.bump_calibration_status();
        }
    }

    fn on_tracker_event(
        &mut self,
        channel: LiveChannel,
        captured_at: CaptureTime,
        event: TrackerFirmwareEvent,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) {
        let Some(key) = self.channel_key(channel) else {
            return;
        };
        let (assigned_bone, prev_fw, prev_status) = match self.trackers.get(key) {
            Some(row) => (row.assigned_bone, row.firmware_state, row.status),
            None => return,
        };
        let mut next_fw = prev_fw;
        let mut should_log = false;
        let mut reboot_invalidated = false;
        let had_unverified_restore = self.handoff_has_unverified_restore(key);
        if event.source == TrackerEventSource::Tracker {
            match event.kind {
                TrackerFirmwareEventKind::Power(
                    TrackerPowerPhase::Boot | TrackerPowerPhase::WatchdogReset,
                ) => {
                    if let Some(input) = self.inputs.get_mut(&key) {
                        input.wom_rollover_until = None;
                        input.wom_slept = false;
                        input.shutdown_announced = false;
                        input.silent_timeout_wake = false;
                    }
                    let _ = self.handoff_observe_boot_nonce(key, event.boot_nonce);
                }
                TrackerFirmwareEventKind::Power(
                    TrackerPowerPhase::WillShutdown | TrackerPowerPhase::WillReboot,
                ) => {
                    if let Some(input) = self.inputs.get_mut(&key) {
                        input.wom_rollover_until = None;
                        input.wom_slept = false;
                        input.shutdown_announced = true;
                        input.silent_timeout_wake = false;
                    }
                    if self.handoff_observe_boot_nonce(key, event.boot_nonce) {
                        reboot_invalidated = true;
                    }
                }
                TrackerFirmwareEventKind::Power(TrackerPowerPhase::WillWom { .. }) => {
                    if let Some(input) = self.inputs.get_mut(&key) {
                        input.shutdown_announced = false;
                    }
                    if event.boot_nonce != 0
                        && self.handoff_observe_boot_nonce(key, event.boot_nonce)
                    {
                        reboot_invalidated = true;
                    }
                }
                TrackerFirmwareEventKind::Power(TrackerPowerPhase::Wake) => {
                    let (shutdown_announced, pending_nonce) =
                        self.inputs.get(&key).map_or((false, None), |input| {
                            (input.shutdown_announced, input.pending_unannounced_nonce)
                        });
                    if let Some(input) = self.inputs.get_mut(&key) {
                        input.wom_rollover_until = None;
                        input.wom_slept = false;
                        input.shutdown_announced = false;
                        input.silent_timeout_wake = false;
                    }
                    if shutdown_announced
                        || pending_nonce.is_some_and(|(nonce, deadline)| {
                            nonce != event.boot_nonce || captured_at.0 >= deadline
                        })
                    {
                        let _ = self.handoff_observe_boot_nonce(key, event.boot_nonce);
                        reboot_invalidated = true;
                    } else if event.boot_nonce != 0 {
                        self.handoff_adopt_wom_boot_nonce(key, event.boot_nonce);
                    }
                }
                _ => {
                    if event.boot_nonce != 0 {
                        let prev_nonce = self.handoff_expected_boot_nonce(key);
                        let nonce_changed = prev_nonce.is_some_and(|prev| prev != event.boot_nonce);
                        let (announced_wom, shutdown_announced, silent_timeout, pending_nonce) =
                            self.inputs
                                .get(&key)
                                .map_or((false, false, false, None), |input| {
                                    (
                                        input.wom_slept
                                            || input
                                                .wom_rollover_until
                                                .is_some_and(|until| captured_at.0 <= until),
                                        input.shutdown_announced,
                                        input.silent_timeout_wake,
                                        input.pending_unannounced_nonce.map(|(n, _)| n),
                                    )
                                });
                        if !nonce_changed {
                            if let Some(input) = self.inputs.get_mut(&key) {
                                input.wom_slept = false;
                                input.silent_timeout_wake = false;
                            }
                            if self.handoff_observe_boot_nonce(key, event.boot_nonce) {
                                reboot_invalidated = true;
                            }
                        } else if !had_unverified_restore && !shutdown_announced && announced_wom {
                            if let Some(input) = self.inputs.get_mut(&key) {
                                input.wom_rollover_until = None;
                                input.wom_slept = false;
                                input.silent_timeout_wake = false;
                                input.heading_gap_pending = true;
                            }
                            if let Some(bone) = assigned_bone {
                                self.heading.on_continuity_gap(bone);
                            }
                            self.handoff_adopt_wom_boot_nonce(key, event.boot_nonce);
                        } else if !shutdown_announced && pending_nonce == Some(event.boot_nonce) {
                            // Awaiting Power(Wake) within the unannounced wake window.
                        } else if !shutdown_announced
                            && (had_unverified_restore || silent_timeout)
                            && pending_nonce.is_none()
                        {
                            self.handoff_defer_boot_nonce(key, event.boot_nonce, captured_at.0);
                        } else {
                            if let Some(input) = self.inputs.get_mut(&key) {
                                input.silent_timeout_wake = false;
                            }
                            if self.handoff_observe_boot_nonce(key, event.boot_nonce) {
                                reboot_invalidated = true;
                            }
                        }
                    }
                }
            }
        }
        match event.kind {
            TrackerFirmwareEventKind::Power(phase)
                if event.source == TrackerEventSource::Tracker =>
            {
                next_fw.power_phase = Some(phase);
                should_log = true;
                match phase {
                    TrackerPowerPhase::WillWom { .. } | TrackerPowerPhase::WomCancelled { .. } => {
                        // WakeOnMotion event is already emitted by the HID decoder.
                    }
                    TrackerPowerPhase::WillShutdown | TrackerPowerPhase::WillReboot => {
                        if let Some(input) = self.inputs.get_mut(&key) {
                            input.wom_deadline = None;
                            input.heading_gap_pending = true;
                        }
                    }
                    TrackerPowerPhase::Wake => {
                        if let Some(input) = self.inputs.get_mut(&key) {
                            input.wom_deadline = None;
                            input.heading_gap_pending = true;
                        }
                        if let Some(bone) = assigned_bone {
                            self.heading.on_continuity_gap(bone);
                        }
                        self.touch(key, captured_at);
                        self.sync_status(key, solver);
                    }
                    TrackerPowerPhase::Boot | TrackerPowerPhase::WatchdogReset => {
                        if let Some(input) = self.inputs.get_mut(&key) {
                            input.wom_deadline = None;
                            input.heading_gap_pending = true;
                            input.firmware_rest = None;
                        }
                        next_fw.tracker_rest = None;
                        next_fw.fusion_rest = None;
                        reboot_invalidated = true;
                        self.invalidate_continuous_calibration_drift(key);
                        self.touch(key, captured_at);
                        self.sync_status(key, solver);
                    }
                }
                if let Some(input) = self.inputs.get_mut(&key) {
                    input.power_notice_expires_at = Some(MonoTime::from_elapsed(
                        self.last_engine_at
                            .as_duration()
                            .saturating_add(FIRMWARE_NOTICE_TTL),
                    ));
                }
            }
            TrackerFirmwareEventKind::TrackerRest { state, detail } => {
                next_fw.tracker_rest = Some((state, detail));
                should_log = prev_fw.tracker_rest != next_fw.tracker_rest;
                if let Some(input) = self.inputs.get_mut(&key) {
                    if event.source == TrackerEventSource::Tracker
                        && prev_fw.tracker_rest.map(|(previous, _)| previous) != Some(state)
                    {
                        input.clear_firmware_notices(&mut next_fw);
                    }
                    if detail == TrackerRestDetail::Observed
                        && matches!(state, TrackerRestState::Rest | TrackerRestState::NotRest)
                    {
                        input.firmware_rest = Some(state == TrackerRestState::Rest);
                    } else {
                        input.firmware_rest = None;
                    }
                }
            }
            TrackerFirmwareEventKind::FusionRest { state, backend } => {
                let resolved_backend = if backend != FusionBackend::Unknown {
                    backend
                } else {
                    prev_fw
                        .fusion_rest
                        .map(|(_, prev_backend)| prev_backend)
                        .or_else(|| self.inputs.get(&key).and_then(|input| input.fusion_backend))
                        .unwrap_or(FusionBackend::Unknown)
                };
                next_fw.fusion_rest = Some((state, resolved_backend));
                if let Some(input) = self.inputs.get_mut(&key) {
                    if event.source == TrackerEventSource::Tracker
                        && prev_fw.fusion_rest.map(|(previous, _)| previous) != Some(state)
                    {
                        input.clear_firmware_notices(&mut next_fw);
                    }
                    if backend != FusionBackend::Unknown {
                        input.fusion_backend = Some(backend);
                    }
                }
            }
            TrackerFirmwareEventKind::Calibration {
                kind,
                auto_origin,
                event: cal_event,
                outcome,
                operation_id,
                phase,
                detail,
            } => {
                let calibration = dangofbt_state::TrackerCalibrationSummary {
                    kind,
                    auto_origin,
                    event: cal_event,
                    outcome,
                    operation_id,
                    phase,
                    detail,
                };
                next_fw.calibration = Some(calibration);
                if let Some(input) = self.inputs.get_mut(&key) {
                    should_log = input.last_firmware_calibration != Some(calibration);
                    input.last_firmware_calibration = Some(calibration);
                    input.calibration_notice_expires_at = (!calibration.is_active()).then(|| {
                        MonoTime::from_elapsed(
                            self.last_engine_at
                                .as_duration()
                                .saturating_add(FIRMWARE_NOTICE_TTL),
                        )
                    });
                }
                if event.source == TrackerEventSource::Tracker {
                    if matches!(
                        kind,
                        TrackerCalibrationKind::ImuZro | TrackerCalibrationKind::TcalBoot
                    ) {
                        let completed = match (cal_event, outcome) {
                            (TrackerCalibrationEvent::End, TrackerCalibrationOutcome::Success) => {
                                Some(true)
                            }
                            (
                                TrackerCalibrationEvent::Accepted | TrackerCalibrationEvent::Begin,
                                _,
                            ) if kind == TrackerCalibrationKind::ImuZro => Some(false),
                            _ => None,
                        };
                        if let Some(completed) = completed {
                            self.trackers
                                .set_rest_calibration(key, Some(completed))
                                .expect("registered calibration tracker");
                            self.changed();
                        }
                    }
                    if cal_event == TrackerCalibrationEvent::End
                        && outcome == TrackerCalibrationOutcome::Success
                        && matches!(
                            kind,
                            TrackerCalibrationKind::ImuZro
                                | TrackerCalibrationKind::TcalBoot
                                | TrackerCalibrationKind::TcalRuntime
                                | TrackerCalibrationKind::MagManual
                                | TrackerCalibrationKind::MagOnline
                        )
                    {
                        if let Some(input) = self.inputs.get_mut(&key) {
                            input.heading_gap_pending = true;
                        }
                        if let Some(bone) = assigned_bone {
                            self.heading.on_continuity_gap(bone);
                        }
                    }
                    if cal_event == TrackerCalibrationEvent::End
                        && outcome == TrackerCalibrationOutcome::Success
                        && kind == TrackerCalibrationKind::AccelPoses
                    {
                        if let Some(input) = self.inputs.get_mut(&key) {
                            input.clear_accel_anomaly();
                        }
                        if self
                            .trackers
                            .get(key)
                            .is_some_and(|row| row.accel_calibration_anomaly_mps2.is_some())
                        {
                            let revision = self.telemetry_changed();
                            if let Some(telemetry) = self.trackers.telemetry_mut(key) {
                                *telemetry.accel_calibration_anomaly_mps2 = None;
                                *telemetry.row_revision = revision;
                            }
                        }
                    }
                }
            }
            TrackerFirmwareEventKind::ButtonClickGroup { .. } => {
                should_log = event.source == TrackerEventSource::Tracker;
            }
            TrackerFirmwareEventKind::Power(_) => (),
        }
        if reboot_invalidated {
            self.invalidate_rebooted_tracker(key, had_unverified_restore, solver);
        }
        if let Some(row) = self.trackers.get(key)
            && row.status != prev_status
        {
            next_fw.calibration = row.firmware_state.calibration;
        }
        if next_fw != prev_fw {
            let revision = self.telemetry_changed();
            if let Some(telemetry) = self.trackers.telemetry_mut(key) {
                *telemetry.firmware_state = next_fw;
                *telemetry.row_revision = revision;
            }
        }
        if should_log {
            sink.on_effect(crate::EngineEffect::TrackerFirmwareEvent { key, event });
        }
    }

    pub(super) fn invalidate_rebooted_tracker(
        &mut self,
        key: TrackerKey,
        rejected_startup_handoff: bool,
        solver: &mut SkeletonSolver,
    ) {
        let assigned_bone = self.trackers.get(key).and_then(|row| row.assigned_bone);
        let applying = self.continuous_calibration_applying();
        let rollback_mounting =
            rejected_startup_handoff && !self.profiles.settings.save_mounting_reset();
        self.handoff_mark_reboot_invalidated(key);
        self.step_source_gap(key, StepGap::Source);
        self.calibration
            .resets
            .clear_step_baseline(super::tracker_key_id(key));
        solver.clear_supine_foot_reset();
        if let Some(input) = self.inputs.get_mut(&key) {
            input.raw_rot_history.clear();
            input.accel_history.clear();
            input.firmware_rest = None;
            input.clear_accel_anomaly();
            input.calibration.heading_correction = Rotation::IDENTITY;
            input.yaw_smoothing = None;
            if rollback_mounting {
                input.calibration.attitude_alignment = Rotation::IDENTITY;
                input.calibration.heading_alignment = input.manual_mounting.into_space();
            }
            input.recalibrate(applying);
        }
        if rollback_mounting && !self.trackers.get(key).is_some_and(|row| row.mounting_fixed) {
            let _ = self.trackers.clear_mounting_reset(key);
        }
        self.invalidate_continuous_calibration_drift(key);
        if self
            .trackers
            .get(key)
            .is_some_and(|row| row.accel_calibration_anomaly_mps2.is_some())
        {
            let revision = self.telemetry_changed();
            if let Some(row) = self.trackers.telemetry_mut(key) {
                *row.accel_calibration_anomaly_mps2 = None;
                *row.row_revision = revision;
            }
        }
        if self.trackers.mark_needs_full_reset(key) || rollback_mounting {
            let revision = self.changed();
            if rollback_mounting && let Some(row) = self.trackers.telemetry_mut(key) {
                *row.row_revision = revision;
            }
        }
        self.sync_bone(assigned_bone, solver);
    }

    fn on_continuity_gap(&mut self, session: SessionId, channel: Option<LiveChannel>) {
        let mut session_keys = Vec::new();
        if let Some(channel) = channel {
            if let Some(key) = self.channel_key(channel) {
                self.step_source_gap(key, StepGap::Source);
                if let Some(input) = self.inputs.get_mut(&key) {
                    input.heading_gap_pending = true;
                }
                if let Some(bone) = self.trackers.get(key).and_then(|row| row.assigned_bone) {
                    self.heading.on_continuity_gap(bone);
                }
            }
        } else if let Some(state) = self.sessions.get(&session) {
            for &key in state.channels.values() {
                session_keys.push(key);
                if let Some(input) = self.inputs.get_mut(&key) {
                    input.heading_gap_pending = true;
                }
                if let Some(bone) = self.trackers.get(key).and_then(|row| row.assigned_bone) {
                    self.heading.on_continuity_gap(bone);
                }
            }
        }
        for &key in &session_keys {
            self.step_source_gap(key, StepGap::Source);
        }
        self.on_autobone_continuity_gap(channel, &session_keys);
    }

    fn channel_key(&self, channel: LiveChannel) -> Option<TrackerKey> {
        self.sessions
            .get(&channel.session)?
            .channels
            .get(&channel.channel)
            .copied()
    }

    fn close(&mut self, session: SessionId, solver: &mut SkeletonSolver) {
        let Some(state) = self.sessions.remove(&session) else {
            return;
        };
        let policy = state.origin.policy();
        self.topology_dirty |= policy.is_external_output()
            || policy.route_output().is_some()
            || policy.is_driver_connection();
        for key in state.channels.into_values() {
            self.detach(key, false, solver);
        }
        if let Some(dongle) = state.dongle {
            self.update_dongle(&dongle, None);
        }
        self.changed();
    }

    pub(super) fn detach(&mut self, key: TrackerKey, remove: bool, solver: &mut SkeletonSolver) {
        self.step_source_gap(key, StepGap::Source);
        self.calibration
            .resets
            .clear_step_baseline(super::tracker_key_id(key));
        self.calibration.tap_detector.remove_tracker(key);
        if let Some(input) = self.inputs.remove(&key)
            && let Some(session) = self.sessions.get_mut(&input.channel.session)
        {
            session.channels.remove(&input.channel.channel);
        }
        let Some(row) = self.trackers.get(key) else {
            return;
        };
        let bone = row.assigned_bone;
        let remove = remove || matches!(row.identity, TrackerIdentity::Ephemeral { .. });
        if let Some(bone) = bone {
            if remove {
                self.heading.invalidate_bone_mounting(bone, true);
            } else {
                self.heading.invalidate_bone_drift(bone);
            }
        }
        if remove {
            self.handoff_clear_tracker(key);
            self.handoff_drop_key_runtime(key);
            self.manually_unassigned_head.remove(&key);
            self.telemetry.connection_health.remove(key);
            self.telemetry.drift_estimators.remove(&key);
        } else {
            self.handoff_drop_key_runtime(key);
            self.telemetry.connection_health.on_status(
                self.last_engine_at,
                key,
                TrackerStatus::Disconnected,
            );
            if let Some(drift) = self.telemetry.drift_estimators.get_mut(&key) {
                drift.on_disconnect();
            }
        }
        let revision = self.changed();
        if remove {
            self.trackers.remove(key);
        } else {
            self.trackers
                .set_status(key, TrackerStatus::Disconnected, revision)
                .expect("registered closing tracker");
            let row = self
                .trackers
                .telemetry_mut(key)
                .expect("registered closing tracker");
            *row.tps = 0;
            *row.ping_ms = None;
            *row.packet_loss_pct = None;
            *row.packets_received = None;
            *row.packets_lost = None;
            *row.continuous_calibration_yaw_deg = None;
            *row.continuous_calibration_sigma_deg = None;
            *row.mounting_mismatch_deg = None;
            *row.accel_calibration_anomaly_mps2 = None;
            *row.continuous_calibration_locked = false;
            *row.warmup_state = TrackerWarmupState::Unknown;
            *row.firmware_state = dangofbt_state::TrackerFirmwareState::default();
        }
        self.topology_dirty = true;
        self.recompute_fallback(solver);
        self.sync_bone(bone, solver);
        if bone == Some(Bone::Head) {
            self.try_restore_head(solver);
        }
    }

    fn assign_udp_position(
        &mut self,
        at: MonoTime,
        key: TrackerKey,
        bone: Bone,
        solver: &mut SkeletonSolver,
        sink: &mut impl EngineSink,
    ) {
        let row = self.trackers.get(key).expect("registered UDP tracker");
        let TrackerIdentity::Persistent(id) = &row.identity else {
            return;
        };
        let wrist = hand_side_for_bone(bone);
        let occupied = match wrist {
            Some(side) => self.trackers.hand_imu(side),
            None => self.trackers.assigned_to(bone),
        };
        // A saved empty role is an explicit opt-out. Reserve offline wearables' slots too.
        if !self.inputs[&key]
            .origin
            .policy()
            .auto_assigns_first_position()
            || row.assigned_bone.is_some()
            || occupied.is_some()
            || self.profiles.devices.tracker(id).is_some()
            || self.profiles.devices.trackers.iter().any(|(id, config)| {
                config.body_part == Some(bone) && (wrist.is_none() || !id.starts_with("driver:"))
            })
        {
            return;
        }
        if self.cmd_assign_tracker(at, key, self.profiles.epoch, Some(bone), solver, sink)
            == Ok(super::commands::Change::Persistent)
        {
            self.revisions.accepted_revision = self.changed();
            self.schedule_save(self.revisions.accepted_revision, sink);
        }
    }

    fn register(
        &mut self,
        at: MonoTime,
        channel: LiveChannel,
        identity: &TrackerIdentity,
        meta: &TrackerHardwareMeta,
        solver: &mut SkeletonSolver,
    ) {
        let Some(origin) = self
            .sessions
            .get(&channel.session)
            .map(|state| state.origin)
        else {
            return;
        };
        if self.refresh_existing_channel_tracker(channel, identity, meta, solver) {
            return;
        }
        let config = match identity {
            TrackerIdentity::Persistent(id) => self.profiles.devices.tracker(id),
            TrackerIdentity::Ephemeral { .. } => None,
        };
        let mounting = config
            .and_then(|config| Mounting::try_from_xyzw(config.mounting_orientation).ok())
            .unwrap_or(Mounting::IDENTITY);
        let save_mounting = self.profiles.settings.save_mounting_reset();
        let fixed = config.is_some_and(|config| config.mounting_fixed);
        let cfg_alignment = config
            .and_then(|config| config.mounting_reset_orientation)
            .filter(|_| save_mounting && !fixed)
            .and_then(|xyzw| Rotation::try_from_xyzw(xyzw).ok());
        let cfg_full_attitude = config
            .and_then(|config| config.full_reset_attitude)
            .filter(|_| save_mounting)
            .and_then(|xyzw| Rotation::try_from_xyzw(xyzw).ok());
        let cfg_heading_correction = config
            .and_then(|config| config.heading_correction)
            .filter(|_| save_mounting)
            .and_then(|xyzw| Rotation::try_from_xyzw(xyzw).ok());
        let saved_body_part = config.and_then(|config| config.body_part);
        let revision = self.changed();
        let key = self.trackers.register(identity.clone(), revision);
        let bone = saved_body_part.or_else(|| {
            origin
                .policy()
                .auto_assigns_intended_role()
                .then_some(meta.intended_role)
                .flatten()
                .filter(|&role| role != Bone::Head || !self.manually_unassigned_head.contains(&key))
        });
        let reboot_invalidated = matches!(
            identity,
            TrackerIdentity::Persistent(id) if self.handoff_is_reboot_invalidated(id)
        );
        let use_saved_full = save_mounting && !reboot_invalidated;
        if let Some(previous) = self.inputs.get(&key).map(|input| input.channel) {
            self.detach(key, false, solver);
            self.update_session_dongle(previous.session);
        }
        let initial_method = if cfg_alignment.is_some() {
            dangofbt_state::MountingMethod::Pose
        } else {
            dangofbt_state::MountingMethod::Manual
        };
        let accepted_bone = self.apply_registered_metadata_and_placement(
            key,
            identity,
            meta,
            origin,
            bone,
            initial_method,
            revision,
        );
        // Claim handoff only AFTER placement succeeds so a rejected restore never consumes
        // another tracker's handoff or restores floor/full-reset state for an unassigned row.
        let restored_handoff = if let (TrackerIdentity::Persistent(id), Some(placed_bone)) =
            (identity, accepted_bone)
        {
            self.handoff_take_pending(id, Some(placed_bone), at, solver)
        } else {
            None
        };
        let fixed = fixed && accepted_bone.is_some() && accepted_bone == saved_body_part;
        let saved_alignment = restored_handoff
            .as_ref()
            .filter(|_| !fixed)
            .and_then(|entry| entry.heading_alignment)
            .and_then(|xyzw| Rotation::try_from_xyzw(xyzw).ok())
            .or(cfg_alignment);
        let (saved_full_attitude, saved_heading_correction) = if let Some(entry) = &restored_handoff
        {
            (
                Rotation::try_from_xyzw(entry.attitude_alignment).ok(),
                Rotation::try_from_xyzw(entry.heading_correction).ok(),
            )
        } else if use_saved_full {
            (cfg_full_attitude, cfg_heading_correction)
        } else {
            (None, None)
        };
        let restored_mounting_method = restored_handoff
            .as_ref()
            .filter(|_| !fixed)
            .and_then(|entry| entry.mounting_method);
        let mut tracker = self.build_registered_tracker_input(
            channel,
            origin,
            at,
            identity,
            meta,
            mounting,
            saved_alignment,
            accepted_bone,
        );
        if let Some(entry) = &restored_handoff
            && !entry.joint_axes.is_empty()
        {
            tracker.joint_axes = dangofbt_solver::JointSensorAxes {
                proximal: entry.joint_axes.proximal,
                distal: entry.joint_axes.distal,
            };
        }
        if let Some(attitude) = saved_full_attitude {
            tracker.calibration.attitude_alignment = attitude;
            if let Some(heading) = saved_heading_correction {
                tracker.calibration.heading_correction = heading;
            }
        }
        self.finalize_tracker_registration(at, channel, key, origin, meta, tracker, solver);
        self.trackers
            .set_mounting_fixed(key, fixed, revision)
            .expect("newly registered tracker");
        // Complete restored full reset *after* `finalize_tracker_registration` so `sync_status`
        // (`Disconnected -> Active(Ok)`) does not clobber `needs_full_reset` back to `true`.
        if saved_full_attitude.is_some() {
            let _ = self.trackers.complete_full_reset(key);
            if let Some(restored_method) = restored_mounting_method {
                let _ = self.trackers.complete_mounting_reset(key, restored_method);
            }
            self.calibration.resets.mark_restored_full_reset();
            if let (TrackerIdentity::Persistent(id), Some(entry)) = (identity, restored_handoff) {
                self.handoff_mark_restored(key, id, entry);
            }
            self.changed();
        } else if self
            .trackers
            .calibration(key)
            .is_some_and(|cal| cal.needs_full_reset)
        {
            // A genuine mid-session reconnect that requires a new Full Reset must never
            // keep an older pre-disconnect handoff entry exportable on exit.
            self.handoff_clear_tracker(key);
        }
    }

    fn refresh_existing_channel_tracker(
        &mut self,
        channel: LiveChannel,
        identity: &TrackerIdentity,
        meta: &TrackerHardwareMeta,
        solver: &mut SkeletonSolver,
    ) -> bool {
        let Some(old_key) = self.channel_key(channel) else {
            return false;
        };
        let Some(row) = self.trackers.get(old_key) else {
            self.detach(old_key, false, solver);
            return false;
        };
        if &row.identity != identity {
            self.detach(old_key, false, solver);
            return false;
        }
        let assigned_bone = row.assigned_bone;
        if row.hardware.as_deref() != Some(meta) {
            if matches!(identity, TrackerIdentity::Persistent(_)) {
                let revision = self.changed();
                self.trackers
                    .set_hardware(old_key, meta, revision)
                    .expect("registered tracker");
            }
            let next_imu = (!meta.reliable_reference).then_some(meta.imu_type);
            if let Some(mut facts) = self.trackers.facts(old_key)
                && (facts.imu_type != next_imu || facts.intended_bone != meta.intended_role)
            {
                facts.imu_type = next_imu;
                facts.intended_bone = meta.intended_role;
                self.trackers
                    .set_facts(old_key, facts)
                    .expect("registered tracker");
                self.changed();
            }
            if let Some(input) = self.inputs.get_mut(&old_key) {
                input.intended_role = meta.intended_role;
                if let (Some(role), Some(offset)) = (meta.intended_role, meta.intended_bone_offset)
                {
                    let has_user_override = matches!(
                        identity,
                        TrackerIdentity::Persistent(id)
                            if self
                                .profiles
                                .devices
                                .tracker(id)
                                .is_some_and(|cfg| cfg.bone_offsets.contains_key(&role))
                    );
                    if !has_user_override {
                        input.bone_offsets.insert(role, offset);
                        input.position = input.effective_position(assigned_bone);
                    }
                }
            }
            let new_rate = effective_yaw_rate(meta);
            let enabled = self.profiles.continuous_calibration_enabled;
            let applying = self.continuous_calibration_applying();
            if let Some(input) = self.inputs.get_mut(&old_key)
                && input.yaw_rate != new_rate
            {
                input.yaw_rate = new_rate;
                if new_rate == 0.0 {
                    input.heading_yaw_rad = 0.0;
                    input.heading_sigma_deg = None;
                    input.heading_locked = false;
                    if let Some(bone) = assigned_bone {
                        self.heading.invalidate_bone_drift(bone);
                    }
                } else if let Some(bone) = assigned_bone {
                    self.heading.on_continuity_gap(bone);
                }
                input.recalibrate(applying);
                let locked = input.continuous_calibration_locked(applying);
                let yaw_deg = input.continuous_calibration_yaw_deg(enabled);
                let sigma_deg = input.continuous_calibration_sigma_deg(enabled);
                let mounting_mismatch_deg =
                    input.continuous_calibration_mounting_mismatch_deg(enabled);
                let row = self
                    .trackers
                    .telemetry_mut(old_key)
                    .expect("registered tracker");
                if *row.continuous_calibration_locked != locked
                    || *row.continuous_calibration_yaw_deg != yaw_deg
                    || *row.continuous_calibration_sigma_deg != sigma_deg
                    || *row.mounting_mismatch_deg != mounting_mismatch_deg
                {
                    let revision = self.revisions.advance_urgent();
                    *row.continuous_calibration_locked = locked;
                    *row.continuous_calibration_yaw_deg = yaw_deg;
                    *row.continuous_calibration_sigma_deg = sigma_deg;
                    *row.mounting_mismatch_deg = mounting_mismatch_deg;
                    *row.row_revision = revision;
                }
                self.sync_bone(assigned_bone, solver);
            }
        }
        true
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "passes pre-resolved registration metadata without intermediate struct"
    )]
    fn apply_registered_metadata_and_placement(
        &mut self,
        key: TrackerKey,
        identity: &TrackerIdentity,
        meta: &TrackerHardwareMeta,
        origin: TransportOrigin,
        bone: Option<Bone>,
        method: dangofbt_state::MountingMethod,
        revision: dangofbt_domain::Revision,
    ) -> Option<Bone> {
        if matches!(identity, TrackerIdentity::Persistent(_)) {
            self.trackers
                .set_hardware(key, meta, revision)
                .expect("registered tracker");
        }
        self.trackers
            .set_facts(
                key,
                TrackerFacts {
                    origin,
                    intended_bone: meta.intended_role,
                    imu_type: (!meta.reliable_reference).then_some(meta.imu_type),
                    has_position: false,
                    completed_rest_calibration: None,
                },
            )
            .expect("newly registered tracker");
        if let Some(bone) = bone {
            match self
                .trackers
                .restore_placement(key, bone, method, revision)
                .expect("registered tracker placement")
            {
                RestorePlacementOutcome::Restored { displaced } => {
                    if let Some(occ_key) = displaced
                        && occ_key != key
                        && let Some(occ_input) = self.inputs.get_mut(&occ_key)
                    {
                        occ_input.sync_reliable_reference(None);
                        occ_input.clear_last_sent();
                        occ_input.position = occ_input.effective_position(None);
                    }
                }
                RestorePlacementOutcome::Rejected => {}
            }
        }
        self.trackers.get(key).and_then(|row| row.assigned_bone)
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "constructs TrackerInput from resolved registration parameters"
    )]
    fn build_registered_tracker_input(
        &self,
        channel: LiveChannel,
        origin: TransportOrigin,
        at: MonoTime,
        identity: &TrackerIdentity,
        meta: &TrackerHardwareMeta,
        mounting: Mounting,
        saved_alignment: Option<Rotation<dangofbt_domain::WorldSpace, dangofbt_domain::WorldSpace>>,
        bone: Option<Bone>,
    ) -> TrackerInput {
        let mut tracker = TrackerInput::new(channel, origin, at, meta, mounting);
        tracker.sync_reliable_reference(bone);
        if let (Some(role), Some(offset)) = (meta.intended_role, meta.intended_bone_offset) {
            tracker.bone_offsets.insert(role, offset);
        }
        if let TrackerIdentity::Persistent(id) = identity
            && let Some(config) = self.profiles.devices.tracker(id)
        {
            for (&bone, &offset) in &config.bone_offsets {
                tracker.bone_offsets.insert(bone, offset);
            }
            if self.profiles.settings.save_mounting_reset() {
                tracker.joint_axes = dangofbt_solver::JointSensorAxes {
                    proximal: config.joint_axes.proximal,
                    distal: config.joint_axes.distal,
                };
            }
        }
        if let Some(alignment) = saved_alignment {
            tracker.calibration.heading_alignment = alignment;
        }
        tracker
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "binds newly registered TrackerInput across World tables"
    )]
    fn finalize_tracker_registration(
        &mut self,
        at: MonoTime,
        channel: LiveChannel,
        key: TrackerKey,
        origin: TransportOrigin,
        meta: &TrackerHardwareMeta,
        tracker: TrackerInput,
        solver: &mut SkeletonSolver,
    ) {
        let deadline = tracker.watchdog_at(self.profiles.udp_disconnect_after);
        self.note_watchdog(deadline);
        self.inputs.insert(key, tracker);
        self.telemetry.connection_health.register(
            key,
            !origin.policy().is_external_output() && !meta.reliable_reference,
        );
        self.telemetry.drift_estimators.entry(key).or_default();
        let session = self
            .sessions
            .get_mut(&channel.session)
            .expect("session was open");
        session.channels.insert(channel.channel, key);
        let row = self
            .trackers
            .telemetry_mut(key)
            .expect("registered tracker");
        row.dongle_id.clone_from(&session.dongle);
        *row.continuous_calibration_yaw_deg = Some(0.0);
        *row.continuous_calibration_sigma_deg = None;
        *row.mounting_mismatch_deg = None;
        *row.accel_calibration_anomaly_mps2 = None;
        *row.continuous_calibration_locked = false;
        self.sync_status(key, solver);
        self.refresh_warmup_for(key, at);
        self.topology_dirty = true;
        self.update_session_dongle(channel.session);
    }

    pub(super) fn update_session_dongle(&mut self, session: SessionId) {
        if let Some(id) = self
            .sessions
            .get(&session)
            .and_then(|session| session.dongle.clone())
        {
            self.update_dongle(&id, None);
        }
    }

    fn update_dongle(&mut self, id: &DongleId, meta: Option<&dangofbt_domain::DongleHardwareMeta>) {
        let mut active = self
            .sessions
            .values()
            .filter(|session| session.dongle.as_ref() == Some(id))
            .peekable();
        let connected = active.peek().is_some();
        let count = active.map(|session| session.channels.len()).sum::<usize>();
        let paired_count = if connected {
            u16::try_from(count).unwrap_or(u16::MAX)
        } else {
            self.dongles
                .by_id(id)
                .and_then(|key| self.dongles.get(key))
                .map_or(0, |row| row.paired_count)
        };
        let current = self.dongles.by_id(id).and_then(|key| self.dongles.get(key));
        if current.is_some_and(|row| {
            row.connected == connected
                && row.paired_count == paired_count
                && meta.is_none_or(|meta| meta == row.hardware.as_ref())
        }) {
            return;
        }
        if connected || current.is_some() {
            let hardware = match (current, meta) {
                (Some(row), None) => std::sync::Arc::clone(&row.hardware),
                (_, Some(meta)) => std::sync::Arc::new(meta.clone()),
                (None, None) => std::sync::Arc::default(),
            };
            self.dongles.upsert(DongleSummary {
                id: id.clone(),
                hardware,
                connected,
                paired_count,
            });
            self.changed();
        }
    }

    pub(super) fn touch(&mut self, key: TrackerKey, at: CaptureTime) {
        self.touch_with_recovery(key, at, false);
    }

    pub(super) fn touch_with_recovery(
        &mut self,
        key: TrackerKey,
        at: CaptureTime,
        clear_error: bool,
    ) {
        let input = self.inputs.get_mut(&key).expect("known channel");
        if at.0 < input.last_seen && input.transport_status != OK {
            return;
        }
        input.last_seen = input.last_seen.max(at.0);
        if clear_error
            || !matches!(
                input.transport_status,
                TrackerStatus::Error | TrackerStatus::Busy
            )
        {
            input.transport_status = OK;
        }
        let deadline = input.watchdog_at(self.profiles.udp_disconnect_after);
        self.note_watchdog(deadline);
    }

    fn note_watchdog(&mut self, deadline: Option<MonoTime>) {
        if let Some(deadline) = deadline {
            self.next_watchdog = Some(
                self.next_watchdog
                    .map_or(deadline, |next| next.min(deadline)),
            );
        }
    }
}
