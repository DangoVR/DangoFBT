use dangofbt_domain::{ActiveStatus, Bone, TrackerKey, TrackerStatus, TransportOrigin};

use crate::{SettingsProfile, TrackerRegistry, UserProfile};

/// Server-independent steps in the order displayed by the upstream checklist.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, bincode::Encode, bincode::Decode,
)]
#[repr(u8)]
pub enum ChecklistStep {
    NetworkProfilePublic,
    SteamVrHandsEnabled,
    TrackerError,
    TrackersRestCalibration,
    FullReset,
    MountingMethod,
    MountingCalibration,
    FeetMountingCalibration,
    UnassignedHmd,
    ContinuousCalibrationConfigured,
    VrChatOscTrackingDisabled,
    VrChatSettings,
    BodyProportionsUnconfigured,
}

impl ChecklistStep {
    pub const ALL: [Self; 13] = [
        Self::NetworkProfilePublic,
        Self::SteamVrHandsEnabled,
        Self::TrackerError,
        Self::TrackersRestCalibration,
        Self::FullReset,
        Self::MountingMethod,
        Self::MountingCalibration,
        Self::FeetMountingCalibration,
        Self::UnassignedHmd,
        Self::ContinuousCalibrationConfigured,
        Self::VrChatOscTrackingDisabled,
        Self::VrChatSettings,
        Self::BodyProportionsUnconfigured,
    ];

    /// Stable name used by the settings profile's persistent mute set.
    pub const fn name(self) -> &'static str {
        match self {
            Self::NetworkProfilePublic => "NETWORK_PROFILE_PUBLIC",
            Self::SteamVrHandsEnabled => "STEAMVR_HANDS_ENABLED",
            Self::TrackerError => "TRACKER_ERROR",
            Self::TrackersRestCalibration => "TRACKERS_REST_CALIBRATION",
            Self::FullReset => "FULL_RESET",
            Self::MountingMethod => "MOUNTING_METHOD",
            Self::MountingCalibration => "MOUNTING_CALIBRATION",
            Self::FeetMountingCalibration => "FEET_MOUNTING_CALIBRATION",
            Self::UnassignedHmd => "UNASSIGNED_HMD",
            Self::ContinuousCalibrationConfigured => "CONTINUOUS_CALIBRATION_CONFIGURED",
            Self::VrChatOscTrackingDisabled => "VRCHAT_OSC_TRACKING_DISABLED",
            Self::VrChatSettings => "VRCHAT_SETTINGS",
            Self::BodyProportionsUnconfigured => "BODY_PROPORTIONS_UNCONFIGURED",
        }
    }

    const fn index(self) -> usize {
        self as usize
    }

    pub const fn bit(self) -> u32 {
        match self {
            // Bits 12..=14 belong to the engine's desktop checks.
            Self::BodyProportionsUnconfigured => 1 << 15,
            _ => 1 << self.index(),
        }
    }

    const fn ignorable(self) -> bool {
        !matches!(
            self,
            Self::TrackerError | Self::FullReset | Self::MountingMethod
        )
    }

    const fn visibility(self) -> ChecklistVisibility {
        match self {
            Self::TrackersRestCalibration
            | Self::FullReset
            | Self::MountingCalibration
            | Self::FeetMountingCalibration
            | Self::VrChatSettings => ChecklistVisibility::Always,
            _ => ChecklistVisibility::WhenInvalid,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChecklistVisibility {
    Always,
    WhenInvalid,
}

/// Host and reset facts not owned by the live tracker registry.
#[derive(Debug, Default, Clone, Copy)]
pub struct ChecklistContext<'a> {
    pub user: Option<&'a UserProfile>,
    pub can_do_mounting_reset: bool,
    pub steamvr_driver_connected: bool,
    pub left_hand_routed_to_driver: bool,
    pub right_hand_routed_to_driver: bool,
    pub osc_tracking_disabled_in_vrchat: bool,
    /// Validation result after applying the VRChat warning mutes, or unavailable.
    pub vrchat_settings_valid: Option<bool>,
    /// `None` on platforms that cannot query their network profile.
    pub public_networks: Option<&'a [Option<&'a str>]>,
    /// True when a USB/HID receiver is connected or saved in config.
    pub has_hid_receiver: bool,
    /// True when saved Wi-Fi/UDP trackers exist in config even if currently offline.
    pub has_saved_udp: bool,
}

/// An evaluated step, independent of completion of earlier steps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChecklistStatus {
    pub step: ChecklistStep,
    pub enabled: bool,
    pub valid: bool,
    pub ignorable: bool,
    pub muted: bool,
    pub optional: bool,
    pub visibility: ChecklistVisibility,
    pub affected_trackers: Vec<TrackerKey>,
}

impl ChecklistStatus {
    /// Whether the step is eligible for display after mutes and visibility rules.
    pub fn visible(&self) -> bool {
        self.enabled
            && !self.muted
            && (!self.valid || self.visibility == ChecklistVisibility::Always)
    }
}

/// An ordered checklist evaluation and its host warning details.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChecklistReport {
    pub steps: [ChecklistStatus; ChecklistStep::ALL.len()],
    pub public_adapters: Box<[Box<str>]>,
}

impl ChecklistReport {
    pub fn status(&self, step: ChecklistStep) -> &ChecklistStatus {
        &self.steps[step.index()]
    }

    /// Enabled, invalid, unmuted steps keyed by [`ChecklistStep::bit`].
    pub fn pending_bits(&self) -> u32 {
        self.steps
            .iter()
            .filter(|step| step.enabled && !step.valid && !step.muted)
            .fold(0, |bits, step| bits | step.step.bit())
    }
}

/// Owns transient ignores; permanent ignores live with the active settings profile.
#[derive(Debug, Default, Clone, bincode::Encode, bincode::Decode)]
pub struct TrackingChecklist {
    session_muted: u32,
}

impl TrackingChecklist {
    pub fn mute_for_session(&mut self, step: ChecklistStep) {
        if step.ignorable() {
            self.session_muted |= step.bit();
        }
    }

    pub fn unmute_for_session(&mut self, step: ChecklistStep) {
        self.session_muted &= !step.bit();
    }

    pub fn clear_session_mutes(&mut self) {
        self.session_muted = 0;
    }

    pub fn mute_persistently(settings: &mut SettingsProfile, step: ChecklistStep) {
        if step.ignorable() {
            settings.mute_checklist_step(step.name());
        }
    }

    pub fn unmute_persistently(settings: &mut SettingsProfile, step: ChecklistStep) {
        settings.unmute_checklist_step(step.name());
    }

    pub fn evaluate(
        &self,
        trackers: &TrackerRegistry,
        settings: &SettingsProfile,
        context: ChecklistContext<'_>,
    ) -> ChecklistReport {
        use ChecklistStep::*;

        let mut steps = ChecklistStep::ALL.map(|step| ChecklistStatus {
            step,
            enabled: false,
            valid: true,
            optional: matches!(
                step,
                ContinuousCalibrationConfigured | BodyProportionsUnconfigured
            ),
            ignorable: step.ignorable(),
            muted: step.ignorable()
                && (self.session_muted & step.bit() != 0
                    || settings.checklist_step_muted(step.name())),
            visibility: step.visibility(),
            affected_trackers: Vec::new(),
        });
        let method = settings.mounting_method();
        let reset_feet = settings.reset_mounting_feet();
        let mut has_tracker = false;
        let mut has_hid_tracker = false;
        let mut has_udp_tracker = false;
        let mut first_hmd = None;
        let mut assigned_hmd = false;
        let mut hand_controllers = [false; 2];
        let mut hand_wearables = [false; 2];
        let mut has_assigned_imu = false;
        let mut has_online_imu = false;
        let mut has_mounting_imu = false;
        let mut has_foot_imu = false;
        let mut mounting_pending = false;
        let mut feet_pending = false;

        for (tracker, facts, calibration) in trackers.checklist_rows() {
            has_tracker = true;
            match facts.origin {
                TransportOrigin::HidLegacy | TransportOrigin::HidV3 => has_hid_tracker = true,
                TransportOrigin::Udp => has_udp_tracker = true,
                _ => {}
            }
            let assigned = tracker.assigned_bone;
            let policy = facts.origin.policy();
            let radio = policy.checklist_radio();
            if policy.checklist_hmd() && facts.intended_bone == Some(Bone::Head) {
                first_hmd.get_or_insert(tracker.key);
                assigned_hmd |= assigned == Some(Bone::Head);
            }
            if let Some(side) = match assigned {
                Some(Bone::LeftHand) => Some(0usize),
                Some(Bone::RightHand) => Some(1usize),
                _ => None,
            } {
                hand_controllers[side] |= policy.checklist_hand_controller();
                hand_wearables[side] |= policy.checklist_wearable_hand();
            }
            if tracker.status == TrackerStatus::Error && assigned.is_some() {
                steps[TrackerError.index()]
                    .affected_trackers
                    .push(tracker.key);
            }
            if radio
                && facts.completed_rest_calibration == Some(false)
                && matches!(
                    tracker.status,
                    TrackerStatus::Active(ActiveStatus::Ok | ActiveStatus::Sleeping)
                )
            {
                steps[TrackersRestCalibration.index()]
                    .affected_trackers
                    .push(tracker.key);
            }
            let Some(bone) = assigned else { continue };
            if !radio
                || facts.has_position
                || facts.imu_type.is_none()
                || tracker.status == TrackerStatus::Error
            {
                continue;
            }
            has_assigned_imu = true;
            has_online_imu |= tracker.status == TrackerStatus::Active(ActiveStatus::Ok);
            if calibration.needs_full_reset {
                steps[FullReset.index()].affected_trackers.push(tracker.key);
            }
            if tracker.mounting_fixed {
                continue;
            }
            let is_foot = matches!(bone, Bone::LeftFoot | Bone::RightFoot);
            if is_foot {
                has_foot_imu = true;
                feet_pending |= calibration.needs_mounting_reset;
            }
            let mounted_by_reset = match method {
                crate::MountingMethod::Step => true,
                crate::MountingMethod::Pose => {
                    (reset_feet || !is_foot) && bone.solarxr_body_part_id() <= 21
                }
                crate::MountingMethod::Manual | crate::MountingMethod::Unknown => false,
            };
            if mounted_by_reset {
                has_mounting_imu = true;
                mounting_pending |= calibration.needs_mounting_reset;
            }
        }

        let public_networks = context.public_networks.unwrap_or_default();
        let uses_receiver_without_udp = (context.has_hid_receiver || has_hid_tracker)
            && !has_udp_tracker
            && !context.has_saved_udp;
        let feet_enabled = method == crate::MountingMethod::Pose && !reset_feet && has_foot_imu;
        if !assigned_hmd && let Some(hmd) = first_hmd {
            steps[UnassignedHmd.index()].affected_trackers.push(hmd);
        }
        let tracker_error = !steps[TrackerError.index()].affected_trackers.is_empty();
        let rest_pending = !steps[TrackersRestCalibration.index()]
            .affected_trackers
            .is_empty();
        let full_pending = !steps[FullReset.index()].affected_trackers.is_empty()
            || (!context.can_do_mounting_reset
                && (mounting_pending || (feet_enabled && feet_pending)));
        let needs_method = method == crate::MountingMethod::Unknown;
        let needs_proportions = has_online_imu
            && context.user.is_some_and(|user| {
                user.standing_height.is_none()
                    && user.eye_height_source == dangofbt_domain::EyeHeightSource::Estimated
                    && user.is_default_proportions()
            });
        let left_hand_valid =
            !context.left_hand_routed_to_driver || (!hand_controllers[0] && hand_wearables[0]);
        let right_hand_valid =
            !context.right_hand_routed_to_driver || (!hand_controllers[1] && hand_wearables[1]);

        for (step, enabled, valid) in [
            (
                NetworkProfilePublic,
                context.public_networks.is_some() && !uses_receiver_without_udp,
                public_networks.is_empty(),
            ),
            (
                SteamVrHandsEnabled,
                context.steamvr_driver_connected,
                left_hand_valid && right_hand_valid,
            ),
            (TrackerError, has_tracker, !tracker_error),
            (TrackersRestCalibration, has_tracker, !rest_pending),
            (FullReset, has_assigned_imu, !full_pending),
            (MountingMethod, needs_method, !needs_method),
            (MountingCalibration, has_mounting_imu, !mounting_pending),
            (FeetMountingCalibration, feet_enabled, !feet_pending),
            (UnassignedHmd, first_hmd.is_some(), assigned_hmd),
            (ContinuousCalibrationConfigured, false, true),
            (
                VrChatOscTrackingDisabled,
                settings.vrchat_osc_enabled(),
                !context.osc_tracking_disabled_in_vrchat,
            ),
            (
                VrChatSettings,
                context.vrchat_settings_valid.is_some(),
                context.vrchat_settings_valid.unwrap_or(true),
            ),
            (
                BodyProportionsUnconfigured,
                has_online_imu,
                !needs_proportions,
            ),
        ] {
            steps[step.index()].enabled = enabled;
            steps[step.index()].valid = valid;
        }
        ChecklistReport {
            steps,
            public_adapters: public_networks
                .iter()
                .map(|name| name.unwrap_or("[no name]").into())
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_domain::{Revision, TrackerIdentity};

    fn tracker(
        registry: &mut TrackerRegistry,
        id: &str,
        role: Option<Bone>,
        status: TrackerStatus,
    ) -> TrackerKey {
        let key = registry.register(
            TrackerIdentity::Persistent(id.parse().unwrap()),
            Revision(1),
        );
        registry.assign(key, role, Revision(1)).unwrap();
        registry.set_status(key, status, Revision(1)).unwrap();
        key
    }

    #[test]
    fn checklist_uses_live_facts_and_preserves_upstream_order() {
        use ChecklistStep::*;
        let mut trackers = TrackerRegistry::default();
        let mut settings = SettingsProfile::default();
        let checklist = TrackingChecklist::default();
        let empty = checklist.evaluate(&trackers, &settings, ChecklistContext::default());
        assert_eq!(empty.pending_bits(), MountingMethod.bit());
        assert!(empty.status(ContinuousCalibrationConfigured).optional);
        assert!(!empty.status(ContinuousCalibrationConfigured).muted);
        assert!(!empty.status(ContinuousCalibrationConfigured).enabled);
        assert!(empty.status(ContinuousCalibrationConfigured).valid);
        assert!(!empty.status(ContinuousCalibrationConfigured).visible());
        assert!(empty.status(MountingMethod).enabled);
        settings.set_continuous_calibration_enabled(false);
        TrackingChecklist::unmute_persistently(&mut settings, ContinuousCalibrationConfigured);
        let disabled_cc = checklist.evaluate(&trackers, &settings, ChecklistContext::default());
        assert_eq!(disabled_cc.pending_bits(), MountingMethod.bit());
        assert!(!disabled_cc.status(ContinuousCalibrationConfigured).enabled);
        assert!(disabled_cc.status(ContinuousCalibrationConfigured).valid);
        assert!(
            !disabled_cc
                .status(ContinuousCalibrationConfigured)
                .visible()
        );
        settings.set_mounting_method(crate::MountingMethod::Pose);
        settings.set_vrchat_osc_enabled(true);

        let active = TrackerStatus::Active(ActiveStatus::Ok);
        let chest = tracker(
            &mut trackers,
            "hid:123456ABCDEF",
            Some(Bone::UpperChest),
            TrackerStatus::Active(ActiveStatus::Sleeping),
        );
        let foot = tracker(
            &mut trackers,
            "udp:AA:BB:CC:DD:EE:01:0",
            Some(Bone::LeftFoot),
            active,
        );
        for key in [chest, foot] {
            let mut facts = trackers.facts(key).unwrap();
            facts.imu_type = Some(1);
            facts.completed_rest_calibration = Some(key == foot);
            trackers.set_facts(key, facts).unwrap();
        }
        let error = tracker(
            &mut trackers,
            "hid:123456ABCDE0",
            Some(Bone::RightFoot),
            TrackerStatus::Error,
        );
        let hmd = tracker(&mut trackers, "driver:HMD", None, active);
        let mut facts = trackers.facts(hmd).unwrap();
        facts.intended_bone = Some(Bone::Head);
        trackers.set_facts(hmd, facts).unwrap();
        let adapters = [Some("Wi-Fi"), None];
        let mut context = ChecklistContext {
            steamvr_driver_connected: true,
            left_hand_routed_to_driver: true,
            osc_tracking_disabled_in_vrchat: true,
            vrchat_settings_valid: Some(false),
            public_networks: Some(&adapters),
            ..ChecklistContext::default()
        };
        let report = checklist.evaluate(&trackers, &settings, context);
        assert_eq!(
            report.steps.each_ref().map(|row| row.step.name()),
            [
                "NETWORK_PROFILE_PUBLIC",
                "STEAMVR_HANDS_ENABLED",
                "TRACKER_ERROR",
                "TRACKERS_REST_CALIBRATION",
                "FULL_RESET",
                "MOUNTING_METHOD",
                "MOUNTING_CALIBRATION",
                "FEET_MOUNTING_CALIBRATION",
                "UNASSIGNED_HMD",
                "CONTINUOUS_CALIBRATION_CONFIGURED",
                "VRCHAT_OSC_TRACKING_DISABLED",
                "VRCHAT_SETTINGS",
                "BODY_PROPORTIONS_UNCONFIGURED",
            ]
        );
        assert_eq!(
            report.pending_bits(),
            0xfff ^ MountingMethod.bit() ^ ContinuousCalibrationConfigured.bit()
        );
        assert!(!report.status(ContinuousCalibrationConfigured).enabled);
        assert!(report.status(ContinuousCalibrationConfigured).valid);
        assert!(!report.status(ContinuousCalibrationConfigured).visible());
        assert_eq!(
            report.public_adapters.as_ref(),
            &[Box::<str>::from("Wi-Fi"), "[no name]".into()]
        );
        assert_eq!(report.status(TrackerError).affected_trackers, [error]);
        assert_eq!(
            report.status(TrackersRestCalibration).affected_trackers,
            [chest]
        );
        assert_eq!(report.status(FullReset).affected_trackers, [chest, foot]);
        assert_eq!(report.status(UnassignedHmd).affected_trackers, [hmd]);

        trackers.complete_full_reset(chest).unwrap();
        trackers.complete_full_reset(foot).unwrap();
        let report = checklist.evaluate(&trackers, &settings, context);
        assert!(!report.status(FullReset).valid);
        assert!(report.status(FullReset).affected_trackers.is_empty());
        context.can_do_mounting_reset = true;
        assert!(
            checklist
                .evaluate(&trackers, &settings, context)
                .status(FullReset)
                .valid
        );
        settings.set_mounting_method(crate::MountingMethod::Step);
        let report = checklist.evaluate(&trackers, &settings, context);
        assert!(!report.status(FeetMountingCalibration).enabled);
        assert!(!report.status(MountingCalibration).valid);
    }

    #[test]
    fn body_proportions_warning_requires_an_online_assigned_imu_and_default_estimate() {
        let step = ChecklistStep::BodyProportionsUnconfigured;
        let mut trackers = TrackerRegistry::default();
        let mut settings = SettingsProfile::default();
        let mut user = UserProfile::default();
        let mut checklist = TrackingChecklist::default();
        let active = TrackerStatus::Active(ActiveStatus::Ok);
        let key = tracker(&mut trackers, "hid:123456ABCDEF", None, active);
        let mut facts = trackers.facts(key).unwrap();
        facts.imu_type = Some(1);
        trackers.set_facts(key, facts).unwrap();
        fn evaluate(
            checklist: &TrackingChecklist,
            trackers: &TrackerRegistry,
            settings: &SettingsProfile,
            user: &UserProfile,
        ) -> ChecklistReport {
            let context = ChecklistContext {
                user: Some(user),
                ..Default::default()
            };
            checklist.evaluate(trackers, settings, context)
        }
        let report = evaluate(&checklist, &trackers, &settings, &user);
        assert!(!report.status(step).visible());
        trackers.assign(key, Some(Bone::Hip), Revision(2)).unwrap();
        let report = evaluate(&checklist, &trackers, &settings, &user);
        let row = report.status(step);
        assert!(row.visible() && row.optional && row.ignorable);
        assert_ne!(report.pending_bits() & (1 << 15), 0);
        checklist.mute_for_session(step);
        let report = evaluate(&checklist, &trackers, &settings, &user);
        assert!(!report.status(step).visible());
        checklist.clear_session_mutes();
        TrackingChecklist::mute_persistently(&mut settings, step);
        assert!(settings.checklist_step_muted("BODY_PROPORTIONS_UNCONFIGURED"));
        let report = evaluate(&checklist, &trackers, &settings, &user);
        assert_eq!(report.pending_bits() & step.bit(), 0);
        TrackingChecklist::unmute_persistently(&mut settings, step);
        trackers
            .set_status(key, TrackerStatus::Disconnected, Revision(3))
            .unwrap();
        let report = evaluate(&checklist, &trackers, &settings, &user);
        assert!(!report.status(step).visible());
        trackers.set_status(key, active, Revision(4)).unwrap();
        let report = evaluate(&checklist, &trackers, &settings, &user);
        assert!(report.status(step).visible());
        user.eye_height_source = dangofbt_domain::EyeHeightSource::Measured;
        let report = evaluate(&checklist, &trackers, &settings, &user);
        assert!(!report.status(step).visible());
        user.eye_height_source = dangofbt_domain::EyeHeightSource::Estimated;
        user.proportions.insert("UPPER_LEG".into(), 0.477);
        let report = evaluate(&checklist, &trackers, &settings, &user);
        assert!(!report.status(step).visible());
    }

    #[test]
    fn driver_hands_and_pose_mounting_distinguish_worn_trackers() {
        use ChecklistStep::*;
        let mut trackers = TrackerRegistry::default();
        let mut settings = SettingsProfile::default();
        settings.set_mounting_method(crate::MountingMethod::Pose);
        let checklist = TrackingChecklist::default();
        let context = ChecklistContext {
            steamvr_driver_connected: true,
            left_hand_routed_to_driver: true,
            ..ChecklistContext::default()
        };
        let active = TrackerStatus::Active(ActiveStatus::Ok);
        let worn = tracker(
            &mut trackers,
            "hid:123456ABCDEF",
            Some(Bone::LeftHand),
            active,
        );
        let mut facts = trackers.facts(worn).unwrap();
        facts.imu_type = Some(1);
        trackers.set_facts(worn, facts).unwrap();
        let report = checklist.evaluate(&trackers, &settings, context);
        assert!(report.status(SteamVrHandsEnabled).valid);
        assert!(report.status(MountingCalibration).enabled);

        // A controller on the opposite (unrouted) hand does not conflict with LeftHand routing,
        // while a controller on the routed LeftHand does.
        let right_ctrl = tracker(
            &mut trackers,
            "driver:controller-right",
            Some(Bone::RightHand),
            active,
        );
        assert!(
            checklist
                .evaluate(&trackers, &settings, context)
                .status(SteamVrHandsEnabled)
                .valid
        );
        tracker(
            &mut trackers,
            "driver:controller-left",
            Some(Bone::LeftHand),
            active,
        );
        assert!(
            !checklist
                .evaluate(&trackers, &settings, context)
                .status(SteamVrHandsEnabled)
                .valid
        );
        // Coexisting controller + wearable IMU without Driver hand routing is valid.
        assert!(
            checklist
                .evaluate(
                    &trackers,
                    &settings,
                    ChecklistContext {
                        steamvr_driver_connected: true,
                        ..ChecklistContext::default()
                    }
                )
                .status(SteamVrHandsEnabled)
                .valid
        );
        let _ = right_ctrl;
        trackers
            .assign(worn, Some(Bone::LeftIndexDistal), Revision(2))
            .unwrap();
        assert!(
            !checklist
                .evaluate(&trackers, &settings, context)
                .status(MountingCalibration)
                .enabled
        );
        settings.set_mounting_method(crate::MountingMethod::Step);
        assert!(
            checklist
                .evaluate(&trackers, &settings, context)
                .status(MountingCalibration)
                .enabled
        );
    }

    #[test]
    fn mutes_are_separate_and_do_not_disable_required_steps() {
        use ChecklistStep::*;
        let trackers = TrackerRegistry::default();
        let mut settings = SettingsProfile::default();
        let mut checklist = TrackingChecklist::default();
        assert!(!settings.checklist_step_muted(ContinuousCalibrationConfigured.name()));
        settings.set_continuous_calibration_enabled(false);
        checklist.mute_for_session(VrChatSettings);
        checklist.mute_for_session(MountingMethod);
        TrackingChecklist::mute_persistently(&mut settings, NetworkProfilePublic);
        TrackingChecklist::mute_persistently(&mut settings, FullReset);
        assert!(!settings.checklist_step_muted(VrChatSettings.name()));
        let adapters = [Some("public")];
        let context = ChecklistContext {
            vrchat_settings_valid: Some(false),
            public_networks: Some(&adapters),
            ..ChecklistContext::default()
        };
        let report = checklist.evaluate(&trackers, &settings, context);
        assert_eq!(report.pending_bits(), MountingMethod.bit());
        assert!(!report.status(FullReset).muted);
        assert!(!report.status(ContinuousCalibrationConfigured).enabled);
        checklist.clear_session_mutes();
        let report = checklist.evaluate(&trackers, &settings, context);
        assert_eq!(
            report.pending_bits(),
            MountingMethod.bit() | VrChatSettings.bit()
        );
        TrackingChecklist::unmute_persistently(&mut settings, NetworkProfilePublic);
        assert!(
            checklist
                .evaluate(&trackers, &settings, context)
                .status(NetworkProfilePublic)
                .visible()
        );
    }

    #[test]
    fn network_profile_warning_hides_for_receiver_only_connections() {
        use ChecklistStep::*;
        let settings = SettingsProfile::default();
        let checklist = TrackingChecklist::default();
        let adapters = [Some("Public Wi-Fi")];

        let empty = TrackerRegistry::default();
        let report = checklist.evaluate(
            &empty,
            &settings,
            ChecklistContext {
                public_networks: Some(&adapters),
                has_hid_receiver: true,
                ..ChecklistContext::default()
            },
        );
        assert!(!report.status(NetworkProfilePublic).enabled);
        assert!(!report.status(NetworkProfilePublic).visible());
        assert_eq!(report.pending_bits() & NetworkProfilePublic.bit(), 0);

        let mut trackers = TrackerRegistry::default();
        tracker(
            &mut trackers,
            "hid:123456ABCDEF",
            Some(Bone::UpperChest),
            TrackerStatus::Active(ActiveStatus::Ok),
        );
        let hid_only = checklist.evaluate(
            &trackers,
            &settings,
            ChecklistContext {
                public_networks: Some(&adapters),
                ..ChecklistContext::default()
            },
        );
        assert!(!hid_only.status(NetworkProfilePublic).enabled);
        assert!(!hid_only.status(NetworkProfilePublic).visible());

        let saved_udp_offline = checklist.evaluate(
            &trackers,
            &settings,
            ChecklistContext {
                public_networks: Some(&adapters),
                has_hid_receiver: true,
                has_saved_udp: true,
                ..ChecklistContext::default()
            },
        );
        assert!(saved_udp_offline.status(NetworkProfilePublic).enabled);
        assert!(saved_udp_offline.status(NetworkProfilePublic).visible());

        tracker(
            &mut trackers,
            "udp:AA:BB:CC:DD:EE:01:0",
            Some(Bone::LeftFoot),
            TrackerStatus::Active(ActiveStatus::Ok),
        );
        let hybrid = checklist.evaluate(
            &trackers,
            &settings,
            ChecklistContext {
                public_networks: Some(&adapters),
                has_hid_receiver: true,
                ..ChecklistContext::default()
            },
        );
        assert!(hybrid.status(NetworkProfilePublic).enabled);
        assert!(hybrid.status(NetworkProfilePublic).visible());
        assert_ne!(hybrid.pending_bits() & NetworkProfilePublic.bit(), 0);
    }
}
