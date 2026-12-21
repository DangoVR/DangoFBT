use std::fs;
use std::num::NonZeroU64;

use dangofbt_domain::{
    AutoBoneCommand, Command, JobId, Metres, ProfileEpoch, SkeletonProportions, TrackerIdentity,
    TrackerStatus,
};
use dangofbt_host::LogLevel;
use dangofbt_state::{BodyProportionsFormat, export_body_proportions};
use nsh_core::JsonValue;
use serde_json::json;

use super::DangoFbtEngineSession;
use super::formatters::{
    BONE_DISPLAY_ORDER, EYE_HEIGHT_RATIO, autobone_status_json, height_status_str,
    proportion_entries, step_mounting_json,
};
use super::wire::wire_object;

impl DangoFbtEngineSession {
    pub(super) fn get_continuous_calibration_state_impl(&self) -> JsonValue {
        let Ok(snapshot) = self.config_snapshot() else {
            return JsonValue::Null;
        };
        let enabled = snapshot.settings().continuous_calibration_enabled();
        let devices = snapshot.devices();
        let mut bypassed = false;
        let trackers = self
            .overview
            .borrow()
            .bridge
            .engine()
            .map(|engine| {
                let overview = engine.overview_snapshot();
                bypassed = overview.continuous_calibration_bypassed;
                overview
                    .trackers
                    .iter()
                    .map(|row| {
                        let custom_name = match &row.identity {
                            TrackerIdentity::Persistent(id) => devices
                                .tracker(id)
                                .and_then(|cfg| cfg.custom_name.as_deref())
                                .filter(|name| !name.trim().is_empty()),
                            TrackerIdentity::Ephemeral { .. } => None,
                        };
                        let name = custom_name
                            .map(str::to_owned)
                            .or_else(|| match &row.identity {
                                TrackerIdentity::Ephemeral { name, .. } => Some(name.to_string()),
                                TrackerIdentity::Persistent(_) => row
                                    .hardware
                                    .as_deref()
                                    .and_then(|hw| hw.model.as_deref())
                                    .filter(|m| !m.trim().is_empty())
                                    .map(str::to_owned),
                            })
                            .unwrap_or_else(|| format!("Tracker #{}", row.key.slot + 1));
                        let status = match row.status {
                            TrackerStatus::Active(s) => format!("{s:?}"),
                            other => format!("{other:?}"),
                        };
                        wire_object([
                            (
                                "id",
                                json!({
                                    "slot": row.key.slot,
                                    "generation": row.key.generation.get(),
                                }),
                            ),
                            ("name", name.into()),
                            (
                                "bone",
                                row.assigned_bone
                                    .map(|b| JsonValue::String(format!("{b:?}")))
                                    .into(),
                            ),
                            ("status", status.into()),
                            ("locked", row.continuous_calibration_locked.into()),
                            (
                                "yawCorrectionDeg",
                                row.continuous_calibration_yaw_deg
                                    .map_or(JsonValue::Null, |v| json!(v)),
                            ),
                            (
                                "sigmaDeg",
                                row.continuous_calibration_sigma_deg
                                    .map_or(JsonValue::Null, |v| json!(v)),
                            ),
                            (
                                "mountingMismatchDeg",
                                row.mounting_mismatch_deg
                                    .map_or(JsonValue::Null, |v| json!(v)),
                            ),
                            (
                                "magEnabled",
                                row.hardware
                                    .as_deref()
                                    .is_some_and(|hw| hw.mag_enabled)
                                    .into(),
                            ),
                            (
                                "reliableReference",
                                row.hardware
                                    .as_deref()
                                    .is_some_and(|hw| hw.reliable_reference)
                                    .into(),
                            ),
                        ])
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        wire_object([
            ("enabled", enabled.into()),
            ("bypassed", (enabled && bypassed).into()),
            ("trackers", JsonValue::Array(trackers)),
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

    pub(super) fn set_continuous_calibration_enabled_impl(
        &mut self,
        enabled: bool,
    ) -> Result<JsonValue, String> {
        self.run_command(Command::SetEngineSetting {
            key: "continuousCalibrationEnabled".into(),
            json: enabled.to_string().into_boxed_str(),
        })?;
        Ok(self.get_continuous_calibration_state_impl())
    }

    pub(super) fn set_continuous_calibration_bypass_impl(
        &mut self,
        bypassed: bool,
    ) -> Result<JsonValue, String> {
        self.run_command(Command::SetContinuousCalibrationBypass(bypassed))?;
        Ok(self.get_continuous_calibration_state_impl())
    }

    pub(super) fn get_user_proportions_impl(&self) -> JsonValue {
        let Ok(snapshot) = self.config_snapshot() else {
            return JsonValue::Null;
        };
        let user = snapshot.user();
        let eye_height = f64::from(user.user_height);
        let standing_height = user.standing_height_or_estimate();
        let resolved = user.skeleton_proportions();
        let skeleton_standing_height = f64::from(resolved.eye_height().0) / EYE_HEIGHT_RATIO;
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
            let mut step = step_mounting_json(
                c.step_mounting_lifecycle,
                c.step_mounting_status,
                c.step_attempt_id,
                c.step_progress,
                &c.step_applied_yaw_deg,
                c.step_mounting_needs_full,
            );
            let availability = if !c.step_has_trackers {
                "NoTrackers"
            } else if !c.step_has_positional_head {
                "NeedsPositionalHead"
            } else if c.step_mounting_needs_full {
                "NeedsFullReset"
            } else {
                "Available"
            };
            step["availability"] = availability.into();
            if let Some(status) = c.step_swap {
                step["swap"] = format!("{status:?}").into();
                step["reversed"] = JsonValue::Array(
                    BONE_DISPLAY_ORDER
                        .into_iter()
                        .filter(|bone| c.step_progress.reversed[bone.index()])
                        .map(|bone| format!("{bone:?}").into())
                        .collect(),
                );
            }
            step
        });
        let autobone = cal.as_ref().map(|c| autobone_status_json(&c.autobone));
        wire_object([
            ("eyeHeightMetres", json!(eye_height)),
            ("eyeHeightSource", user.eye_height_source.as_str().into()),
            ("hasStandingHeight", user.standing_height.is_some().into()),
            ("standingHeightMetres", json!(standing_height)),
            (
                "skeletonStandingHeightMetres",
                json!(skeleton_standing_height),
            ),
            ("customProportions", custom_proportions.into()),
            ("measurements", JsonValue::Array(measurements)),
            ("heightCalibration", height_cal.into()),
            ("stepMounting", step_mounting.into()),
            ("autobone", autobone.into()),
            (
                "mountingAvailable",
                cal.as_ref().is_some_and(|c| c.mounting_available).into(),
            ),
            (
                "armFromControllersAvailable",
                cal.as_ref()
                    .is_some_and(|c| c.arm_from_controllers_available)
                    .into(),
            ),
        ])
    }

    pub(super) fn set_user_height_impl(
        &mut self,
        standing_height_metres: f64,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        self.run_command(Command::ScaleFromStandingHeight {
            metres: standing_height_metres as f32,
            epoch: ProfileEpoch(epoch),
        })?;
        Ok(self.get_user_proportions_impl())
    }

    pub(super) fn save_height_impl(
        &mut self,
        kind: &str,
        metres: f64,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        let epoch = ProfileEpoch(epoch);
        let metres = metres as f32;
        self.run_command(match kind {
            "standing" => Command::SetStandingHeight {
                metres: Some(metres),
                epoch,
            },
            "clear" => Command::SetStandingHeight {
                metres: None,
                epoch,
            },
            "eye" => Command::SaveEyeHeight { metres, epoch },
            _ => return Err("invalid height field".into()),
        })?;
        Ok(self.get_user_proportions_impl())
    }

    pub(super) fn import_proportions_impl(
        &mut self,
        json_body: &str,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        let eye = self.config_snapshot()?.user().user_height;
        let mut imported = dangofbt_state::parse_body_proportions(json_body, eye)
            .map_err(|error| error.to_string())?;
        let updates = proportion_entries(&SkeletonProportions::DEFAULT)
            .into_iter()
            .filter_map(|(key, _, min, max)| {
                imported
                    .bones
                    .remove(key)
                    .map(|value| (key.into(), value.clamp(min, max)))
            })
            .collect();
        self.run_command(Command::ImportBodyProportions {
            updates,
            eye: imported.eye,
            standing: imported.standing,
            epoch: ProfileEpoch(epoch),
        })?;
        Ok(wire_object([
            ("legacy", imported.legacy.into()),
            ("snapshot", self.get_user_proportions_impl()),
        ]))
    }

    pub(super) fn set_bone_proportions_impl(
        &mut self,
        updates: JsonValue,
        reset_to_defaults: bool,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        if !reset_to_defaults
            && let JsonValue::Object(ref map) = updates
            && map.len() == 1
            && map.contains_key("__FROM_CONTROLLERS__")
        {
            self.run_command(Command::CalibrateArmProportionsFromControllers {
                epoch: ProfileEpoch(epoch),
            })?;
            return Ok(self.get_user_proportions_impl());
        }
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

    pub(super) fn export_proportions_impl(
        &self,
        json_body: String,
        path: String,
        format: String,
    ) -> Result<String, String> {
        let format = match format.as_str() {
            "current" => BodyProportionsFormat::Current,
            "v21" => BodyProportionsFormat::LegacyV21,
            _ => return Err("unknown body proportions export format".to_owned()),
        };
        let output =
            export_body_proportions(&json_body, format).map_err(|error| error.to_string())?;
        fs::write(&path, output.as_bytes())
            .map_err(|error| format!("could not write {path}: {error}"))?;
        if let Some(engine) = self.overview.borrow().bridge.engine() {
            engine.push_log(
                LogLevel::Info,
                "proportions",
                format!("Exported body proportions to {path}"),
            );
        }
        Ok(path)
    }
}
