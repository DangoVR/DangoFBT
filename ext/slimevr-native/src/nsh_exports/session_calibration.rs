use std::fs;
use std::num::NonZeroU64;

use nsh_core::JsonValue;
use serde_json::{Map, json};
use slimevr_domain::{
    AutoBoneCommand, Command, JobId, Metres, ProfileEpoch, SkeletonProportions, StayAlignedPreset,
};
use slimevr_host::{LogLevel, StayAlignedRecordingPhase};

use super::SlimeEngineSession;
use super::formatters::{
    EYE_HEIGHT_RATIO, autobone_status_json, height_status_str, parse_stay_aligned_preset,
    proportion_entries, stay_aligned_preset_wire, step_mounting_status_str,
};
use super::wire::wire_object;

impl SlimeEngineSession {
    pub(super) fn get_stay_aligned_state_impl(&self) -> JsonValue {
        let Ok(snapshot) = self.config_snapshot() else {
            return JsonValue::Null;
        };
        let enabled = snapshot.settings().stay_aligned_enabled();
        let pause_centering_when_not_upright = snapshot
            .settings()
            .stay_aligned_pause_centering_when_not_upright();
        let user_poses = &snapshot.user().stay_aligned_poses;
        let mut poses = Map::new();
        for preset in [
            StayAlignedPreset::Standing,
            StayAlignedPreset::SittingChair,
            StayAlignedPreset::FlatGround,
        ] {
            let saved = user_poses.get(preset.config_key());
            let entry = match saved {
                Some(cfg) if cfg.recorded => json!({
                    "source": "recorded",
                    "enabled": cfg.enabled,
                    "angles": {
                        "upperLeg": cfg.upper_leg_angle_in_deg,
                        "lowerLeg": cfg.lower_leg_angle_in_deg,
                        "foot": cfg.foot_angle_in_deg,
                    }
                }),
                Some(cfg) => json!({
                    "source": "unrecorded",
                    "enabled": cfg.enabled,
                }),
                None => json!({
                    "source": "unrecorded",
                    "enabled": false,
                }),
            };
            poses.insert(stay_aligned_preset_wire(preset).to_owned(), entry);
        }
        let cal = self
            .overview
            .borrow()
            .bridge
            .engine()
            .map(|engine| engine.calibration_status());
        let recording = cal
            .as_ref()
            .and_then(|status| status.stay_aligned_recording.as_ref())
            .map(|rec| {
                let (phase, message) = match &rec.phase {
                    StayAlignedRecordingPhase::Running => ("running", None),
                    StayAlignedRecordingPhase::Completed => ("completed", None),
                    StayAlignedRecordingPhase::Cancelled => ("cancelled", None),
                    StayAlignedRecordingPhase::Failed(msg) => ("failed", msg.as_deref()),
                };
                let mut obj = Map::new();
                obj.insert("id".into(), rec.id.into());
                obj.insert("pose".into(), stay_aligned_preset_wire(rec.pose).into());
                obj.insert("phase".into(), phase.into());
                if let Some(msg) = message {
                    obj.insert("message".into(), msg.into());
                }
                if let Some(reason) = rec.failure {
                    obj.insert("reason".into(), reason.wire_code().into());
                }
                JsonValue::Object(obj)
            });
        let detected_pose = cal
            .as_ref()
            .and_then(|status| status.stay_aligned_detected_pose)
            .map(stay_aligned_preset_wire);
        let missing_mask = cal
            .as_ref()
            .map_or(0, |status| status.stay_aligned_missing_parts);
        let mut missing_parts = Vec::new();
        for (bit, name) in [
            (0_u8, "UPPER_BODY"),
            (1, "LEFT_UPPER_LEG"),
            (2, "RIGHT_UPPER_LEG"),
            (3, "LEFT_LOWER_LEG"),
            (4, "RIGHT_LOWER_LEG"),
        ] {
            if (missing_mask & (1 << bit)) != 0 {
                missing_parts.push(JsonValue::String(name.to_owned()));
            }
        }
        wire_object([
            ("enabled", enabled.into()),
            (
                "pauseCenteringWhenNotUpright",
                pause_centering_when_not_upright.into(),
            ),
            ("poses", JsonValue::Object(poses)),
            ("recording", recording.into()),
            ("detectedPose", detected_pose.into()),
            ("missingParts", JsonValue::Array(missing_parts)),
        ])
    }

    pub(super) fn set_tap_setup_mode_impl(&mut self, enabled: bool) -> Result<(), String> {
        self.run_command(Command::SetTapSetupMode(enabled))
    }

    pub(super) fn poll_tap_setup_impl(&self) -> JsonValue {
        let Some((seq, key)) = self
            .overview
            .borrow()
            .bridge
            .engine()
            .and_then(|engine| engine.calibration_status().last_tap_setup)
        else {
            return JsonValue::Null;
        };
        json!({
            "seq": seq,
            "key": { "slot": key.slot, "generation": key.generation.get() }
        })
    }

    pub(super) fn set_stay_aligned_enabled_impl(
        &mut self,
        enabled: bool,
    ) -> Result<JsonValue, String> {
        self.run_command(Command::SetEngineSetting {
            key: "stayAlignedEnabled".into(),
            json: enabled.to_string().into_boxed_str(),
        })?;
        Ok(self.get_stay_aligned_state_impl())
    }

    pub(super) fn set_stay_aligned_pause_not_upright_impl(
        &mut self,
        enabled: bool,
    ) -> Result<JsonValue, String> {
        self.run_command(Command::SetEngineSetting {
            key: "stayAlignedPauseNotUpright".into(),
            json: enabled.to_string().into_boxed_str(),
        })?;
        Ok(self.get_stay_aligned_state_impl())
    }

    pub(super) fn set_stay_aligned_pose_enabled_impl(
        &mut self,
        pose: String,
        enabled: bool,
    ) -> Result<JsonValue, String> {
        self.run_command(Command::SetStayAlignedPoseEnabled {
            pose: parse_stay_aligned_preset(&pose)?,
            enabled,
        })?;
        Ok(self.get_stay_aligned_state_impl())
    }

    pub(super) fn reset_stay_aligned_pose_impl(
        &mut self,
        pose: String,
    ) -> Result<JsonValue, String> {
        self.run_command(Command::ResetStayAlignedPose {
            pose: parse_stay_aligned_preset(&pose)?,
        })?;
        Ok(self.get_stay_aligned_state_impl())
    }

    pub(super) fn cancel_stay_aligned_pose_recording_impl(&mut self) -> Result<JsonValue, String> {
        self.run_command(Command::CancelStayAlignedPoseRecording)?;
        Ok(self.get_stay_aligned_state_impl())
    }

    pub(super) fn get_user_proportions_impl(&self) -> JsonValue {
        let Ok(snapshot) = self.config_snapshot() else {
            return JsonValue::Null;
        };
        let user = snapshot.user();
        let eye_height = f64::from(user.user_height);
        let standing_height = eye_height / EYE_HEIGHT_RATIO;
        let resolved = user.skeleton_proportions();
        let defaults = SkeletonProportions::for_eye_height(Metres(user.user_height));
        let custom_proportions = proportion_entries(&resolved)
            .iter()
            .zip(proportion_entries(&defaults).iter())
            .any(|((_, actual, _, _), (_, expected, _, _))| (actual - expected).abs() > 1e-4);
        let measurements: Vec<JsonValue> = proportion_entries(&resolved)
            .into_iter()
            .map(|(bone, metres, min, max)| {
                wire_object([
                    ("bone", bone.into()),
                    ("metres", json!(metres)),
                    ("minMetres", json!(min)),
                    ("maxMetres", json!(max)),
                ])
            })
            .collect();
        let cal = self
            .overview
            .borrow()
            .bridge
            .engine()
            .map(|engine| engine.calibration_status());
        let height_cal = cal.as_ref().map(|c| {
            wire_object([
                ("status", height_status_str(c.height_status).into()),
                (
                    "eyeHeightMetres",
                    c.height_result_metres.map(|v| json!(v)).into(),
                ),
            ])
        });
        let step_mounting = cal.as_ref().map(|c| {
            wire_object([(
                "status",
                step_mounting_status_str(c.step_mounting_lifecycle, c.step_mounting_status).into(),
            )])
        });
        let autobone = cal.as_ref().map(|c| autobone_status_json(&c.autobone));
        wire_object([
            ("eyeHeightMetres", json!(eye_height)),
            ("standingHeightMetres", json!(standing_height)),
            ("customProportions", custom_proportions.into()),
            ("measurements", JsonValue::Array(measurements)),
            ("heightCalibration", height_cal.into()),
            ("stepMounting", step_mounting.into()),
            ("autobone", autobone.into()),
            (
                "mountingAvailable",
                cal.is_some_and(|c| c.mounting_available).into(),
            ),
        ])
    }

    pub(super) fn set_user_height_impl(
        &mut self,
        standing_height_metres: f64,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        if !standing_height_metres.is_finite() || standing_height_metres <= 0.0 {
            return Err("invalid standing height".into());
        }
        let eye_height_metres = (standing_height_metres * EYE_HEIGHT_RATIO) as f32;
        self.run_command(Command::SetUserEyeHeight {
            eye_height_metres,
            epoch: ProfileEpoch(epoch),
        })?;
        Ok(self.get_user_proportions_impl())
    }

    pub(super) fn set_bone_proportions_impl(
        &mut self,
        updates: JsonValue,
        reset_to_defaults: bool,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        let mut parsed = Vec::new();
        if let JsonValue::Object(map) = updates {
            for (bone, val) in map {
                let metres = val
                    .as_f64()
                    .ok_or_else(|| format!("invalid measurement for {bone}"))?
                    as f32;
                parsed.push((bone.into_boxed_str(), metres));
            }
        }
        self.run_command(Command::SetBoneProportions {
            updates: parsed.into_boxed_slice(),
            reset_to_defaults,
            epoch: ProfileEpoch(epoch),
        })?;
        Ok(self.get_user_proportions_impl())
    }

    pub(super) fn cancel_height_calibration_impl(&mut self) -> Result<JsonValue, String> {
        self.run_command(Command::CancelHeightCalibration)?;
        Ok(self.get_user_proportions_impl())
    }

    pub(super) fn cancel_step_mounting_impl(&mut self) -> Result<JsonValue, String> {
        self.run_command(Command::CancelStepMounting)?;
        Ok(self.get_user_proportions_impl())
    }

    pub(super) fn start_autobone_recording_impl(
        &mut self,
        preserve_user_height: bool,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        self.run_command(Command::AutoBone(AutoBoneCommand::StartRecording {
            preserve_user_height,
            epoch: ProfileEpoch(epoch),
        }))?;
        Ok(self.get_user_proportions_impl())
    }

    pub(super) fn finish_autobone_recording_impl(
        &mut self,
        job_id: u64,
    ) -> Result<JsonValue, String> {
        let job = NonZeroU64::new(job_id)
            .map(JobId)
            .ok_or_else(|| "invalid autobone job id".to_owned())?;
        self.run_command(Command::AutoBone(AutoBoneCommand::FinishRecording { job }))?;
        Ok(self.get_user_proportions_impl())
    }

    pub(super) fn cancel_autobone_impl(&mut self, job_id: u64) -> Result<JsonValue, String> {
        let job = NonZeroU64::new(job_id)
            .map(JobId)
            .ok_or_else(|| "invalid autobone job id".to_owned())?;
        self.run_command(Command::AutoBone(AutoBoneCommand::Cancel { job }))?;
        Ok(self.get_user_proportions_impl())
    }

    pub(super) fn apply_autobone_impl(
        &mut self,
        job_id: u64,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        let job = NonZeroU64::new(job_id)
            .map(JobId)
            .ok_or_else(|| "invalid autobone job id".to_owned())?;
        self.run_command(Command::AutoBone(AutoBoneCommand::Apply {
            job,
            epoch: ProfileEpoch(epoch),
        }))?;
        Ok(self.get_user_proportions_impl())
    }

    pub(super) fn export_proportions_impl(&self, json_body: String) -> Result<String, String> {
        let dir = self.config.directory();
        fs::create_dir_all(dir)
            .map_err(|error| format!("could not create {}: {error}", dir.display()))?;
        let path = dir.join("body-proportions.json");
        fs::write(&path, json_body.as_bytes())
            .map_err(|error| format!("could not write {}: {error}", path.display()))?;
        if let Some(engine) = self.overview.borrow().bridge.engine() {
            engine.push_log(
                LogLevel::Info,
                "proportions",
                format!("Exported body proportions to {}", path.display()),
            );
        }
        Ok(path.display().to_string())
    }
}
