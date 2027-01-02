use std::fs;
use std::num::NonZeroU64;
use std::time::Duration;

use dangofbt_domain::{
    AutoBoneCommand, Command, JobId, ProfileEpoch, SkeletonProportions, TrackerIdentity,
    TrackerStatus, Vector,
};
use dangofbt_host::LogLevel;
use dangofbt_native_core::ui_prefs::BONE_DISPLAY_ORDER;
use dangofbt_solver::{
    ArmMeasureError, ArmMeasureInspection, ArmMeasureIssue, ArmMeasureMode, ArmMeasurePose,
    ArmPoseSample, QUICK_MEASURE_MAX_TILT_DEG, QUICK_MEASURE_WARN_TILT_DEG, QuickMeasureError,
    QuickMeasureSample, evaluate_arm_length_samples, evaluate_arm_measure_poses,
    evaluate_quick_leg_measure, inspect_arm_pose, quick_measure_tilt_deg,
};
use dangofbt_state::{BodyProportionsFormat, export_body_proportions};
use nsh_core::JsonValue;
use serde_json::json;

use super::DangoFbtEngineSession;
use super::formatters::{
    EYE_HEIGHT_RATIO, autobone_status_json, height_status_str, proportion_entries,
    step_mounting_json,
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
        let skeleton_eye_height = f64::from(resolved.eye_height().0);
        let skeleton_standing_height = skeleton_eye_height / EYE_HEIGHT_RATIO;
        let custom_proportions = !user.is_default_proportions();
        let macro_props = user.macro_proportions();
        let macro_json = wire_object([
            ("hipHeightMetres", json!(macro_props.hip_height_metres)),
            ("hipMinMetres", json!(macro_props.hip_min_metres)),
            ("hipMaxMetres", json!(macro_props.hip_max_metres)),
            ("kneeHeightMetres", json!(macro_props.knee_height_metres)),
            ("kneeMinMetres", json!(macro_props.knee_min_metres)),
            ("kneeMaxMetres", json!(macro_props.knee_max_metres)),
            ("legRatio", json!(macro_props.leg_ratio)),
            ("kneeRatio", json!(macro_props.knee_ratio)),
        ]);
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
        let (cal, quick_measure_available) = {
            let overview = self.overview.borrow();
            let engine = overview.bridge.engine();
            let cal = engine.map(|engine| engine.calibration_status());
            let quick_ready = engine.is_some_and(|engine| {
                engine
                    .latest_pose_age()
                    .is_some_and(|age| age < Duration::from_millis(500))
                    && engine.with_latest_pose_and_fallback(|pair| {
                        pair.is_some_and(|(_, meta)| {
                            meta.room_controllers.iter().any(Option::is_some)
                        })
                    })
            });
            (cal, quick_ready)
        };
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
            ("skeletonEyeHeightMetres", json!(skeleton_eye_height)),
            (
                "skeletonStandingHeightMetres",
                json!(skeleton_standing_height),
            ),
            ("customProportions", custom_proportions.into()),
            ("macroProportions", macro_json),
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
            ("quickMeasureAvailable", quick_measure_available.into()),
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
            "match_eye" => Command::ScaleToEyeHeight { epoch },
            _ => return Err("invalid height field".into()),
        })?;
        Ok(self.get_user_proportions_impl())
    }

    pub(super) fn set_macro_proportions_impl(
        &mut self,
        hip_height_metres: Option<f64>,
        knee_height_metres: Option<f64>,
        epoch: u64,
    ) -> Result<JsonValue, String> {
        self.run_command(Command::SetMacroProportions {
            hip_height_metres: hip_height_metres.map(|v| v as f32),
            knee_height_metres: knee_height_metres.map(|v| v as f32),
            epoch: ProfileEpoch(epoch),
        })?;
        Ok(self.get_user_proportions_impl())
    }

    pub(super) fn sample_controller_height_impl(
        &self,
        preferred_side: Option<&str>,
        reference_gravity: Option<JsonValue>,
    ) -> Result<JsonValue, String> {
        let wanted = match preferred_side {
            Some("left") => Some(0usize),
            Some("right") => Some(1usize),
            None => None,
            Some(_) => return Err("invalid controller side".into()),
        };
        let ref_g = match reference_gravity {
            Some(JsonValue::Null) | None => None,
            Some(val) => Some(parse_vec3(&val)?),
        };
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return Ok(wire_object([
                ("ok", false.into()),
                ("error", "tracking_unavailable".into()),
            ]));
        };
        if engine
            .latest_pose_age()
            .is_none_or(|age| age >= Duration::from_millis(500))
        {
            return Ok(wire_object([
                ("ok", false.into()),
                ("error", "tracking_unavailable".into()),
            ]));
        }
        let sampled = engine.with_latest_pose_and_fallback(|pair| {
            let (_, meta) = pair?;
            let chosen = match wanted {
                Some(side) => meta.room_controllers[side].map(|ctrl| (side, ctrl)),
                None => match (meta.room_controllers[0], meta.room_controllers[1]) {
                    (Some(l), Some(r)) => {
                        if l.position.0[1] <= r.position.0[1] {
                            Some((0, l))
                        } else {
                            Some((1, r))
                        }
                    }
                    (Some(l), None) => Some((0, l)),
                    (None, Some(r)) => Some((1, r)),
                    (None, None) => None,
                },
            }?;
            let (side, ctrl) = chosen;
            let g = ctrl.rotation.inverse().rotate_vector(Vector::Y);
            Some((side, ctrl.position.0[1], g.0))
        });
        let Some((side, y_metres, gravity_local)) = sampled else {
            return Ok(wire_object([
                ("ok", false.into()),
                ("error", "no_controller".into()),
            ]));
        };
        let tilt_deg = match ref_g {
            Some(g0) => match quick_measure_tilt_deg(g0, gravity_local) {
                Ok(deg) => Some(deg),
                Err(_) => {
                    return Ok(wire_object([
                        ("ok", false.into()),
                        ("error", "invalid_orientation".into()),
                    ]));
                }
            },
            None => None,
        };
        let mut out = wire_object([
            ("ok", true.into()),
            ("side", if side == 0 { "left" } else { "right" }.into()),
            ("yMetres", json!(y_metres)),
            ("gravityLocal", json!(gravity_local)),
        ]);
        if let Some(tilt) = tilt_deg {
            out["tiltDeg"] = json!(tilt);
            out["tiltOk"] = (tilt <= QUICK_MEASURE_MAX_TILT_DEG + 1e-4).into();
            out["tiltWarn"] = (tilt > QUICK_MEASURE_WARN_TILT_DEG + 1e-4
                && tilt <= QUICK_MEASURE_MAX_TILT_DEG + 1e-4)
                .into();
        }
        Ok(out)
    }

    pub(super) fn evaluate_quick_leg_measure_impl(
        &self,
        floor: JsonValue,
        knee: JsonValue,
        hip: JsonValue,
    ) -> Result<JsonValue, String> {
        let floor_sample = parse_quick_measure_sample(&floor)?;
        let knee_samples = parse_quick_measure_samples(&knee)?;
        let hip_samples = parse_quick_measure_samples(&hip)?;
        let snapshot = self.config_snapshot()?;
        let user = snapshot.user();
        let resolved = user.skeleton_proportions();
        match evaluate_quick_leg_measure(
            floor_sample,
            &knee_samples,
            &hip_samples,
            resolved.eye_height().0,
            resolved.neck,
            resolved.foot_distance,
        ) {
            Ok(res) => {
                // Ensure the exact macro setter can apply these heights without silently clamping.
                let Ok(applied) = user.preview_macro_proportions(
                    Some(res.hip_height_metres),
                    Some(res.knee_height_metres),
                ) else {
                    return Ok(wire_object([
                        ("ok", false.into()),
                        ("error", "implausible".into()),
                    ]));
                };
                let applied_hip = applied.upper_leg + applied.lower_leg + applied.foot_distance;
                let applied_knee = applied.lower_leg + applied.foot_distance;
                if (applied_hip - res.hip_height_metres).abs() > 1e-3
                    || (applied_knee - res.knee_height_metres).abs() > 1e-3
                {
                    return Ok(wire_object([
                        ("ok", false.into()),
                        ("error", "implausible".into()),
                    ]));
                }
                Ok(wire_object([
                    ("ok", true.into()),
                    ("hipHeightMetres", json!(res.hip_height_metres)),
                    ("kneeHeightMetres", json!(res.knee_height_metres)),
                    ("lowerLegMetres", json!(res.lower_leg_metres)),
                    ("upperLegMetres", json!(res.upper_leg_metres)),
                    ("inferredTorsoMetres", json!(res.inferred_torso_metres)),
                    ("maxTiltDeg", json!(res.max_tilt_deg)),
                    ("tiltWarning", json!(res.tilt_warning)),
                    ("kneeSpreadMetres", json!(res.knee_spread_metres)),
                    ("hipSpreadMetres", json!(res.hip_spread_metres)),
                    ("spreadWarning", json!(res.spread_warning)),
                    ("kneeSamples", json!(res.knee_samples)),
                    ("hipSamples", json!(res.hip_samples)),
                ]))
            }
            Err(err) => Ok(match err {
                QuickMeasureError::GripTiltExceeded { max_tilt_deg } => wire_object([
                    ("ok", false.into()),
                    ("error", "grip_tilt".into()),
                    ("maxTiltDeg", json!(max_tilt_deg)),
                ]),
                QuickMeasureError::KneeSpreadExceeded { spread_metres } => wire_object([
                    ("ok", false.into()),
                    ("error", "knee_spread".into()),
                    ("spreadMetres", json!(spread_metres)),
                ]),
                QuickMeasureError::HipSpreadExceeded { spread_metres } => wire_object([
                    ("ok", false.into()),
                    ("error", "hip_spread".into()),
                    ("spreadMetres", json!(spread_metres)),
                ]),
                QuickMeasureError::MismatchedController => wire_object([
                    ("ok", false.into()),
                    ("error", "mismatched_controller".into()),
                ]),
                QuickMeasureError::ImplausibleGeometry => {
                    wire_object([("ok", false.into()), ("error", "implausible".into())])
                }
                QuickMeasureError::InvalidSample => {
                    wire_object([("ok", false.into()), ("error", "invalid".into())])
                }
            }),
        }
    }

    pub(super) fn inspect_arm_length_impl(&self) -> Result<JsonValue, String> {
        let snapshot = self.config_snapshot()?;
        let props = snapshot.user().skeleton_proportions();
        let unavailable = || {
            wire_object([
                ("available", false.into()),
                ("ready", false.into()),
                ("issue", "tracking_unavailable".into()),
                ("mode", "none".into()),
                ("usingWristTarget", false.into()),
                ("currentUpperMetres", json!(props.upper_arm)),
                ("currentLowerMetres", json!(props.lower_arm)),
                ("currentShouldersWidthMetres", json!(props.shoulders_width)),
            ])
        };
        let overview = self.overview.borrow();
        let Some(engine) = overview.bridge.engine() else {
            return Ok(unavailable());
        };
        if engine
            .latest_pose_age()
            .is_none_or(|age| age >= Duration::from_millis(500))
        {
            return Ok(unavailable());
        }
        let inspected = engine.with_latest_pose_and_fallback(|pair| {
            let (pose, meta) = pair?;
            Some((
                inspect_arm_pose(pose, meta, &props, ArmMeasurePose::TPose),
                inspect_arm_pose(pose, meta, &props, ArmMeasurePose::ForwardReach),
                inspect_arm_pose(pose, meta, &props, ArmMeasurePose::BentElbows),
            ))
        });
        let Some((tpose, forward, bent)) = inspected else {
            return Ok(unavailable());
        };
        Ok(wire_object([
            ("available", tpose.available.into()),
            ("ready", tpose.ready.into()),
            ("issue", json!(tpose.issue.map(arm_issue_str))),
            ("mode", arm_mode_str(tpose.mode).into()),
            ("usingWristTarget", tpose.using_wrist_target.into()),
            ("leftReachMetres", json!(tpose.left_reach_metres)),
            ("rightReachMetres", json!(tpose.right_reach_metres)),
            ("asymmetryMetres", json!(tpose.asymmetry_metres)),
            ("asymmetryWarning", tpose.asymmetry_warning.into()),
            ("levelOffsetMetres", json!(tpose.level_offset_metres)),
            ("levelWarning", tpose.level_warning.into()),
            ("estimatedTotalMetres", json!(tpose.estimated_total_metres)),
            ("estimatedUpperMetres", json!(tpose.estimated_upper_metres)),
            ("estimatedLowerMetres", json!(tpose.estimated_lower_metres)),
            ("sample", tpose.sample.map(arm_sample_json).into()),
            ("currentUpperMetres", json!(tpose.current_upper_metres)),
            ("currentLowerMetres", json!(tpose.current_lower_metres)),
            (
                "currentShouldersWidthMetres",
                json!(tpose.current_shoulders_width_metres),
            ),
            (
                "poses",
                wire_object([
                    ("tpose", arm_pose_status_json(tpose)),
                    ("forward", arm_pose_status_json(forward)),
                    ("bent", arm_pose_status_json(bent)),
                ]),
            ),
        ]))
    }

    pub(super) fn evaluate_arm_length_measure_impl(
        &self,
        samples: JsonValue,
    ) -> Result<JsonValue, String> {
        let snapshot = self.config_snapshot()?;
        let props = snapshot.user().skeleton_proportions();
        let evaluated = match samples {
            JsonValue::Array(arr) => {
                let mut parsed = Vec::with_capacity(arr.len());
                for value in arr {
                    let num = value
                        .as_f64()
                        .ok_or_else(|| "arm sample must be a number".to_owned())?;
                    parsed.push(num as f32);
                }
                evaluate_arm_length_samples(&parsed, props.upper_arm, props.lower_arm).map(
                    |mut res| {
                        res.shoulders_width_metres = props.shoulders_width;
                        res.current_shoulders_width_metres = props.shoulders_width;
                        res
                    },
                )
            }
            JsonValue::Object(map) => {
                let tpose = map
                    .get("tpose")
                    .ok_or_else(|| "missing tpose samples".to_owned())
                    .and_then(parse_arm_pose_samples)?;
                let forward = match map.get("forward") {
                    Some(JsonValue::Null) | None => Vec::new(),
                    Some(v) => parse_arm_pose_samples(v)?,
                };
                let bent = match map.get("bent") {
                    Some(JsonValue::Null) | None => Vec::new(),
                    Some(v) => parse_arm_pose_samples(v)?,
                };
                evaluate_arm_measure_poses(
                    &tpose,
                    (!forward.is_empty()).then_some(forward.as_slice()),
                    (!bent.is_empty()).then_some(bent.as_slice()),
                    &props,
                )
            }
            _ => return Err("arm samples must be an array or multi-pose object".to_owned()),
        };
        match evaluated {
            Ok(res) => Ok(wire_object([
                ("ok", true.into()),
                ("totalArmMetres", json!(res.total_arm_metres)),
                ("upperArmMetres", json!(res.upper_arm_metres)),
                ("lowerArmMetres", json!(res.lower_arm_metres)),
                ("shouldersWidthMetres", json!(res.shoulders_width_metres)),
                ("shouldersMeasured", res.shoulders_measured.into()),
                ("shouldersClamped", res.shoulders_clamped.into()),
                ("ratioMeasured", res.ratio_measured.into()),
                ("ratioClamped", res.ratio_clamped.into()),
                ("currentUpperMetres", json!(res.current_upper_metres)),
                ("currentLowerMetres", json!(res.current_lower_metres)),
                (
                    "currentShouldersWidthMetres",
                    json!(res.current_shoulders_width_metres),
                ),
                ("spreadMetres", json!(res.spread_metres)),
                ("spreadWarning", res.spread_warning.into()),
                ("samples", json!(res.samples)),
            ])),
            Err(ArmMeasureError::SpreadExceeded { spread_metres }) => Ok(wire_object([
                ("ok", false.into()),
                ("error", "spread".into()),
                ("spreadMetres", json!(spread_metres)),
            ])),
            Err(ArmMeasureError::OutOfRange) => Ok(wire_object([
                ("ok", false.into()),
                ("error", "out_of_range".into()),
            ])),
            Err(ArmMeasureError::InvalidSample) => Ok(wire_object([
                ("ok", false.into()),
                ("error", "invalid".into()),
            ])),
        }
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

fn parse_vec3(value: &JsonValue) -> Result<[f32; 3], String> {
    let arr = value
        .as_array()
        .filter(|a| a.len() == 3)
        .ok_or_else(|| "expected 3-element gravity vector".to_owned())?;
    let x = arr[0]
        .as_f64()
        .ok_or_else(|| "invalid gravity vector".to_owned())? as f32;
    let y = arr[1]
        .as_f64()
        .ok_or_else(|| "invalid gravity vector".to_owned())? as f32;
    let z = arr[2]
        .as_f64()
        .ok_or_else(|| "invalid gravity vector".to_owned())? as f32;
    Ok([x, y, z])
}

fn parse_quick_measure_sample(value: &JsonValue) -> Result<QuickMeasureSample, String> {
    let obj = value
        .as_object()
        .ok_or_else(|| "invalid quick measure sample".to_owned())?;
    let side = match obj.get("side").and_then(JsonValue::as_str) {
        Some("left") => 0,
        Some("right") => 1,
        _ => return Err("invalid controller side".into()),
    };
    let y_metres = obj
        .get("yMetres")
        .and_then(JsonValue::as_f64)
        .ok_or_else(|| "missing yMetres".to_owned())? as f32;
    let gravity_local = obj
        .get("gravityLocal")
        .ok_or_else(|| "missing gravityLocal".to_owned())
        .and_then(parse_vec3)?;
    Ok(QuickMeasureSample {
        side,
        y_metres,
        gravity_local,
    })
}

fn parse_quick_measure_samples(value: &JsonValue) -> Result<Vec<QuickMeasureSample>, String> {
    let arr = value
        .as_array()
        .ok_or_else(|| "expected sample array".to_owned())?;
    arr.iter().map(parse_quick_measure_sample).collect()
}

fn arm_mode_str(mode: ArmMeasureMode) -> &'static str {
    match mode {
        ArmMeasureMode::None => "none",
        ArmMeasureMode::Left => "left",
        ArmMeasureMode::Right => "right",
        ArmMeasureMode::Both => "both",
    }
}

fn arm_issue_str(issue: ArmMeasureIssue) -> &'static str {
    match issue {
        ArmMeasureIssue::NoHead => "no_head",
        ArmMeasureIssue::NoController => "no_controller",
        ArmMeasureIssue::HeadTilted => "head_tilted",
        ArmMeasureIssue::Crossed => "crossed",
        ArmMeasureIssue::NotOutward => "not_outward",
        ArmMeasureIssue::NotForward => "not_forward",
        ArmMeasureIssue::NotBent => "not_bent",
        ArmMeasureIssue::Asymmetric => "asymmetric",
        ArmMeasureIssue::OutOfRange => "out_of_range",
        ArmMeasureIssue::HandsOffLevel => "hands_off_level",
    }
}

fn arm_sample_json(sample: ArmPoseSample) -> JsonValue {
    wire_object([
        ("xOutwardM", json!(sample.x_outward_m)),
        ("yRelM", json!(sample.y_rel_m)),
        ("zRelM", json!(sample.z_rel_m)),
        ("reachM", json!(sample.reach_m)),
    ])
}

fn arm_pose_status_json(res: ArmMeasureInspection) -> JsonValue {
    wire_object([
        ("available", res.available.into()),
        ("ready", res.ready.into()),
        ("issue", json!(res.issue.map(arm_issue_str))),
        ("mode", arm_mode_str(res.mode).into()),
        ("usingWristTarget", res.using_wrist_target.into()),
        ("asymmetryMetres", json!(res.asymmetry_metres)),
        ("asymmetryWarning", res.asymmetry_warning.into()),
        ("levelOffsetMetres", json!(res.level_offset_metres)),
        ("levelWarning", res.level_warning.into()),
        ("estimatedTotalMetres", json!(res.estimated_total_metres)),
        ("sample", res.sample.map(arm_sample_json).into()),
    ])
}

fn parse_arm_pose_sample(value: &JsonValue) -> Result<ArmPoseSample, String> {
    let obj = value
        .as_object()
        .ok_or_else(|| "invalid arm pose sample".to_owned())?;
    let field = |name: &str| {
        obj.get(name)
            .and_then(JsonValue::as_f64)
            .map(|v| v as f32)
            .ok_or_else(|| format!("missing {name}"))
    };
    Ok(ArmPoseSample {
        x_outward_m: field("xOutwardM")?,
        y_rel_m: field("yRelM")?,
        z_rel_m: field("zRelM")?,
        reach_m: field("reachM")?,
    })
}

fn parse_arm_pose_samples(value: &JsonValue) -> Result<Vec<ArmPoseSample>, String> {
    let arr = value
        .as_array()
        .ok_or_else(|| "expected arm pose sample array".to_owned())?;
    arr.iter().map(parse_arm_pose_sample).collect()
}
