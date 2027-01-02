use std::time::{Duration, Instant};

use dangofbt_domain::{Command, ProfileEpoch, SkeletonProportions, Vector, WorldSpace};
use dangofbt_host::EngineHandle;
use dangofbt_native_core::i18n::{FluentValue::Number, I18N_STORE};
use dangofbt_overlay::{BodyFrame, Motion, Placement, ProbeStatus, Prompt, Surface, WorldRing};
use dangofbt_solver::{
    ArmMeasureError, ArmMeasureInspection, ArmMeasureIssue, ArmMeasureMode, ArmMeasurePose,
    ArmMeasureResult, ArmPoseSample, QUICK_MEASURE_MAX_TILT_DEG, QUICK_MEASURE_WARN_TILT_DEG,
    QuickMeasureError, QuickMeasureResult, QuickMeasureSample, evaluate_arm_measure_poses,
    evaluate_quick_leg_measure, inspect_arm_pose, quick_measure_tilt_deg,
};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Action, Button, Panel};

const FRESH: Duration = Duration::from_millis(350);
const ARM_SAMPLE_WINDOW: Duration = Duration::from_millis(500);
const ARM_MIN_SAMPLES: usize = 4;

fn mm(p: [f32; 3]) -> [i32; 3] {
    p.map(|v| (v * 1000.0).round() as i32)
}

fn t(locale: &str, key: &str) -> String {
    I18N_STORE.1.format(locale, key, &[])
}

fn t_num(locale: &str, key: &str, name: &str, value: f64) -> String {
    I18N_STORE.1.format(locale, key, &[(name, Number(value))])
}

fn t_str(locale: &str, key: &str, args: &[(&str, &str)]) -> String {
    let owned: Vec<(&str, dangofbt_native_core::i18n::FluentValue<'_>)> = args
        .iter()
        .map(|&(k, v)| (k, dangofbt_native_core::i18n::FluentValue::Text(v)))
        .collect();
    I18N_STORE.1.format(locale, key, &owned)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum LegStep {
    Floor,
    Knee,
    Hip,
}

impl LegStep {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Floor => "floor",
            Self::Knee => "knee",
            Self::Hip => "hip",
        }
    }

    const fn motion(self) -> Motion {
        match self {
            Self::Floor => Motion::MeasureLegFloor,
            Self::Knee => Motion::MeasureLegKnee,
            Self::Hip => Motion::MeasureLegHip,
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WireSample {
    side: WireSide,
    y_metres: f32,
    gravity_local: [f32; 3],
    #[serde(default)]
    tilt_deg: Option<f32>,
    #[serde(default)]
    tilt_ok: Option<bool>,
    #[serde(default)]
    tilt_warn: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum WireSide {
    Left,
    Right,
}

impl WireSide {
    const fn index(self) -> u8 {
        match self {
            Self::Left => 0,
            Self::Right => 1,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct StoredLegSample {
    sample: QuickMeasureSample,
    tilt_deg: Option<f32>,
    tilt_ok: bool,
    tilt_warn: bool,
}

impl StoredLegSample {
    fn from_wire(w: WireSample) -> Self {
        Self {
            sample: QuickMeasureSample {
                side: w.side.index(),
                y_metres: w.y_metres,
                gravity_local: w.gravity_local,
            },
            tilt_deg: w.tilt_deg,
            tilt_ok: w.tilt_ok.unwrap_or(true),
            tilt_warn: w.tilt_warn.unwrap_or(false),
        }
    }

    fn to_json(self) -> Value {
        let mut out = json!({
            "side": if self.sample.side == 0 { "left" } else { "right" },
            "yMetres": self.sample.y_metres,
            "gravityLocal": self.sample.gravity_local,
        });
        if let Some(deg) = self.tilt_deg {
            out["tiltDeg"] = json!(deg);
            out["tiltOk"] = json!(self.tilt_ok);
            out["tiltWarn"] = json!(self.tilt_warn);
        }
        out
    }
}

#[derive(Debug, Clone, Copy)]
struct LiveTilt {
    deg: f32,
    ok: bool,
    warn: bool,
}

#[derive(Debug)]
struct LegSession {
    epoch: ProfileEpoch,
    step: LegStep,
    use_room_floor: bool,
    floor: Option<StoredLegSample>,
    knee: Vec<StoredLegSample>,
    hip: Vec<StoredLegSample>,
    countdown_deadline: Option<Instant>,
    delay_ms: u64,
    live_tilt: Option<LiveTilt>,
    live_height_m: Option<f32>,
    evaluation: Option<Result<QuickMeasureResult, QuickMeasureError>>,
    error_code: Option<&'static str>,
    error_value: Option<f32>,
    applied: bool,
}

impl LegSession {
    fn new(
        epoch: ProfileEpoch,
        delay_ms: u64,
        use_room_floor: bool,
        step: Option<LegStep>,
    ) -> Self {
        let initial_step = match step {
            Some(s) if !use_room_floor || s != LegStep::Floor => s,
            _ if use_room_floor => LegStep::Knee,
            _ => LegStep::Floor,
        };
        Self {
            epoch,
            step: initial_step,
            use_room_floor,
            floor: None,
            knee: Vec::new(),
            hip: Vec::new(),
            countdown_deadline: None,
            delay_ms: delay_ms.min(10_000),
            live_tilt: None,
            live_height_m: None,
            evaluation: None,
            error_code: None,
            error_value: None,
            applied: false,
        }
    }

    fn reference_grip(&self) -> Option<QuickMeasureSample> {
        if self.use_room_floor {
            self.knee.first().map(|s| s.sample)
        } else {
            self.floor.map(|s| s.sample)
        }
    }

    fn effective_floor(&self) -> Option<QuickMeasureSample> {
        if self.use_room_floor {
            self.knee.first().map(|s| QuickMeasureSample {
                side: s.sample.side,
                y_metres: 0.0,
                gravity_local: s.sample.gravity_local,
            })
        } else {
            self.floor.map(|s| s.sample)
        }
    }

    fn reevaluate(&mut self, props: &SkeletonProportions) {
        self.evaluation = None;
        let Some(ref_floor) = self.effective_floor() else {
            return;
        };
        if self.knee.is_empty() || self.hip.is_empty() {
            return;
        }
        let knee: Vec<QuickMeasureSample> = self.knee.iter().map(|s| s.sample).collect();
        let hip: Vec<QuickMeasureSample> = self.hip.iter().map(|s| s.sample).collect();
        let res = evaluate_quick_leg_measure(
            ref_floor,
            &knee,
            &hip,
            props.eye_height().0,
            props.neck,
            props.foot_distance,
        );
        match res {
            Ok(ok) => {
                self.error_code = None;
                self.error_value = None;
                self.evaluation = Some(Ok(ok));
            }
            Err(err) => {
                let (code, val) = match err {
                    QuickMeasureError::GripTiltExceeded { max_tilt_deg } => {
                        ("grip_tilt", Some(max_tilt_deg))
                    }
                    QuickMeasureError::KneeSpreadExceeded { spread_metres } => {
                        ("knee_spread", Some(spread_metres))
                    }
                    QuickMeasureError::HipSpreadExceeded { spread_metres } => {
                        ("hip_spread", Some(spread_metres))
                    }
                    QuickMeasureError::MismatchedController => ("mismatched_controller", None),
                    QuickMeasureError::ImplausibleGeometry => ("implausible", None),
                    QuickMeasureError::InvalidSample => ("invalid", None),
                };
                self.error_code = Some(code);
                self.error_value = val;
                self.evaluation = Some(Err(err));
            }
        }
    }

    fn capture_live(&mut self, engine: &EngineHandle) -> bool {
        if engine
            .latest_pose_age()
            .is_none_or(|age| age >= Duration::from_millis(500))
        {
            self.error_code = Some("tracking_unavailable");
            self.error_value = None;
            return false;
        }
        let ref_grip = if self.step == LegStep::Floor {
            None
        } else {
            self.reference_grip()
        };
        if self.step != LegStep::Floor && !self.use_room_floor && ref_grip.is_none() {
            return false;
        }
        let wanted = ref_grip.map(|r| r.side as usize);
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
            Some((side as u8, ctrl.position.0[1], g.0))
        });
        let Some((side, y_metres, gravity_local)) = sampled else {
            self.error_code = Some("no_controller");
            self.error_value = None;
            return false;
        };
        let (tilt_deg, tilt_ok, tilt_warn) = match ref_grip {
            Some(r) => match quick_measure_tilt_deg(r.gravity_local, gravity_local) {
                Ok(deg) => {
                    let ok = deg <= QUICK_MEASURE_MAX_TILT_DEG + 1e-4;
                    let warn = deg > QUICK_MEASURE_WARN_TILT_DEG + 1e-4 && ok;
                    (Some(deg), ok, warn)
                }
                Err(_) => {
                    self.error_code = Some("invalid_orientation");
                    self.error_value = None;
                    return false;
                }
            },
            None => (None, true, false),
        };
        if ref_grip.is_some() && !tilt_ok {
            self.error_code = Some("grip_tilt");
            self.error_value = tilt_deg;
            return false;
        }
        let stored = StoredLegSample {
            sample: QuickMeasureSample {
                side,
                y_metres,
                gravity_local,
            },
            tilt_deg,
            tilt_ok,
            tilt_warn,
        };
        self.error_code = None;
        self.error_value = None;
        self.applied = false;
        match self.step {
            LegStep::Floor => {
                self.floor = Some(stored);
                self.knee.clear();
                self.hip.clear();
                self.evaluation = None;
                self.step = LegStep::Knee;
            }
            LegStep::Knee => {
                self.knee.push(stored);
                if self.hip.is_empty() {
                    self.step = LegStep::Hip;
                }
            }
            LegStep::Hip => {
                self.hip.push(stored);
            }
        }
        let props = engine.persistent_snapshot().user().skeleton_proportions();
        self.reevaluate(&props);
        true
    }

    fn undo_or_clear(&mut self, props: &SkeletonProportions) {
        self.countdown_deadline = None;
        self.error_code = None;
        self.error_value = None;
        if !self.hip.is_empty() {
            self.hip.pop();
            self.step = LegStep::Hip;
        } else if !self.knee.is_empty() {
            self.knee.pop();
            self.step = LegStep::Knee;
        } else if !self.use_room_floor && self.floor.is_some() {
            self.floor = None;
            self.step = LegStep::Floor;
        }
        self.reevaluate(props);
    }

    fn toggle_room_floor(&mut self) {
        self.countdown_deadline = None;
        self.use_room_floor = !self.use_room_floor;
        self.floor = None;
        self.knee.clear();
        self.hip.clear();
        self.evaluation = None;
        self.live_tilt = None;
        self.error_code = None;
        self.error_value = None;
        self.step = if self.use_room_floor {
            LegStep::Knee
        } else {
            LegStep::Floor
        };
    }

    fn to_json(&self) -> Value {
        let eval_json = match self.evaluation {
            Some(Ok(ok)) => json!({
                "ok": true,
                "hipHeightMetres": ok.hip_height_metres,
                "kneeHeightMetres": ok.knee_height_metres,
                "lowerLegMetres": ok.lower_leg_metres,
                "upperLegMetres": ok.upper_leg_metres,
                "inferredTorsoMetres": ok.inferred_torso_metres,
                "maxTiltDeg": ok.max_tilt_deg,
                "tiltWarning": ok.tilt_warning,
                "kneeSpreadMetres": ok.knee_spread_metres,
                "hipSpreadMetres": ok.hip_spread_metres,
                "spreadWarning": ok.spread_warning,
                "kneeSamples": ok.knee_samples,
                "hipSamples": ok.hip_samples,
            }),
            Some(Err(_)) => json!({
                "ok": false,
                "error": self.error_code.unwrap_or("invalid"),
                "maxTiltDeg": if self.error_code == Some("grip_tilt") { self.error_value } else { None },
                "spreadMetres": if matches!(self.error_code, Some("knee_spread" | "hip_spread")) { self.error_value } else { None },
            }),
            None => Value::Null,
        };
        json!({
            "step": self.step.as_str(),
            "useRoomFloor": self.use_room_floor,
            "floor": self.floor.map(StoredLegSample::to_json),
            "knee": self.knee.iter().copied().map(StoredLegSample::to_json).collect::<Vec<_>>(),
            "hip": self.hip.iter().copied().map(StoredLegSample::to_json).collect::<Vec<_>>(),
            "evaluation": eval_json,
            "liveTilt": self.live_tilt.map(|t| json!({"deg": t.deg, "ok": t.ok, "warn": t.warn})),
            "liveHeightMetres": self.live_height_m,
            "countdownSeconds": self.countdown_deadline.map(|d| (d.saturating_duration_since(Instant::now()).as_secs_f32().ceil() as u32).max(1)),
            "error": self.error_code,
            "errorValue": self.error_value,
            "applied": self.applied,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum ArmStep {
    TPose,
    Forward,
    Bent,
}

impl ArmStep {
    const fn as_str(self) -> &'static str {
        match self {
            Self::TPose => "tpose",
            Self::Forward => "forward",
            Self::Bent => "bent",
        }
    }

    const fn pose(self) -> ArmMeasurePose {
        match self {
            Self::TPose => ArmMeasurePose::TPose,
            Self::Forward => ArmMeasurePose::ForwardReach,
            Self::Bent => ArmMeasurePose::BentElbows,
        }
    }

    const fn motion(self) -> Motion {
        match self {
            Self::TPose => Motion::MeasureArms,
            Self::Forward => Motion::MeasureArmsForward,
            Self::Bent => Motion::MeasureArmsBent,
        }
    }

    const fn default_issue(self) -> &'static str {
        match self {
            Self::TPose => "not_outward",
            Self::Forward => "not_forward",
            Self::Bent => "not_bent",
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WireArmSample {
    x_outward_m: f32,
    y_rel_m: f32,
    z_rel_m: f32,
    reach_m: f32,
}

impl From<WireArmSample> for ArmPoseSample {
    fn from(s: WireArmSample) -> Self {
        Self {
            x_outward_m: s.x_outward_m,
            y_rel_m: s.y_rel_m,
            z_rel_m: s.z_rel_m,
            reach_m: s.reach_m,
        }
    }
}

fn arm_sample_json(s: ArmPoseSample) -> Value {
    json!({
        "xOutwardM": s.x_outward_m,
        "yRelM": s.y_rel_m,
        "zRelM": s.z_rel_m,
        "reachM": s.reach_m,
    })
}

#[derive(Debug)]
struct ArmSampleWindow {
    step: ArmStep,
    started: Instant,
    samples: Vec<ArmPoseSample>,
}

#[derive(Debug)]
struct ArmSession {
    epoch: ProfileEpoch,
    step: ArmStep,
    countdown_deadline: Option<Instant>,
    delay_ms: u64,
    sampling: Option<ArmSampleWindow>,
    tpose: Vec<ArmPoseSample>,
    forward: Vec<ArmPoseSample>,
    bent: Vec<ArmPoseSample>,
    live: Option<ArmMeasureInspection>,
    evaluation: Option<Result<ArmMeasureResult, ArmMeasureError>>,
    error_code: Option<&'static str>,
    error_value: Option<f32>,
    applied: bool,
}

impl ArmSession {
    fn new(epoch: ProfileEpoch, delay_ms: u64, step: Option<ArmStep>) -> Self {
        Self {
            epoch,
            step: step.unwrap_or(ArmStep::TPose),
            countdown_deadline: None,
            delay_ms: delay_ms.min(10_000),
            sampling: None,
            tpose: Vec::new(),
            forward: Vec::new(),
            bent: Vec::new(),
            live: None,
            evaluation: None,
            error_code: None,
            error_value: None,
            applied: false,
        }
    }

    fn has_any_samples(&self) -> bool {
        !self.tpose.is_empty() || !self.forward.is_empty() || !self.bent.is_empty()
    }

    fn reevaluate(&mut self, props: &SkeletonProportions) {
        if self.tpose.is_empty() {
            self.evaluation = None;
            return;
        }
        let fwd = (!self.forward.is_empty()).then_some(self.forward.as_slice());
        let bent = (!self.bent.is_empty()).then_some(self.bent.as_slice());
        match evaluate_arm_measure_poses(&self.tpose, fwd, bent, props) {
            Ok(ok) => {
                self.error_code = None;
                self.error_value = None;
                self.evaluation = Some(Ok(ok));
            }
            Err(err) => {
                let (code, val) = arm_error_code(err);
                self.error_code = Some(code);
                self.error_value = val;
                self.evaluation = Some(Err(err));
            }
        }
    }

    fn undo_last(&mut self, props: &SkeletonProportions) {
        self.countdown_deadline = None;
        self.sampling = None;
        self.error_code = None;
        self.error_value = None;
        self.applied = false;
        if !self.bent.is_empty() {
            self.bent.clear();
            self.step = ArmStep::Bent;
        } else if !self.forward.is_empty() {
            self.forward.clear();
            self.step = ArmStep::Forward;
        } else if !self.tpose.is_empty() {
            self.tpose.clear();
            self.step = ArmStep::TPose;
        }
        self.reevaluate(props);
    }

    fn start_sampling(&mut self, now: Instant) {
        self.countdown_deadline = None;
        self.error_code = None;
        self.error_value = None;
        self.applied = false;
        self.sampling = Some(ArmSampleWindow {
            step: self.step,
            started: now,
            samples: Vec::with_capacity(20),
        });
    }

    fn finish_sampling(&mut self, props: &SkeletonProportions) {
        let Some(window) = self.sampling.take() else {
            return;
        };
        if window.samples.is_empty() {
            self.error_code = self
                .live
                .and_then(|l| l.issue)
                .map(issue_str)
                .or_else(|| Some(window.step.default_issue()));
            self.error_value = None;
            return;
        }
        let cand_tpose = match window.step {
            ArmStep::TPose => window.samples.as_slice(),
            _ => self.tpose.as_slice(),
        };
        let cand_forward = match window.step {
            ArmStep::Forward => Some(window.samples.as_slice()),
            _ => (!self.forward.is_empty()).then_some(self.forward.as_slice()),
        };
        let cand_bent = match window.step {
            ArmStep::Bent => Some(window.samples.as_slice()),
            _ => (!self.bent.is_empty()).then_some(self.bent.as_slice()),
        };
        if cand_tpose.is_empty() {
            // Optional step captured before Step 1; store it and prompt Step 1 next.
            match window.step {
                ArmStep::Forward => self.forward = window.samples,
                ArmStep::Bent => self.bent = window.samples,
                ArmStep::TPose => {}
            }
            self.step = ArmStep::TPose;
            self.error_code = None;
            self.error_value = None;
            return;
        }
        match evaluate_arm_measure_poses(cand_tpose, cand_forward, cand_bent, props) {
            Ok(ok) => {
                match window.step {
                    ArmStep::TPose => {
                        self.tpose = window.samples;
                        if self.forward.is_empty() {
                            self.step = ArmStep::Forward;
                        } else if self.bent.is_empty() {
                            self.step = ArmStep::Bent;
                        }
                    }
                    ArmStep::Forward => {
                        self.forward = window.samples;
                        if self.bent.is_empty() {
                            self.step = ArmStep::Bent;
                        }
                    }
                    ArmStep::Bent => {
                        self.bent = window.samples;
                    }
                }
                self.error_code = None;
                self.error_value = None;
                self.evaluation = Some(Ok(ok));
            }
            Err(err) => {
                let (code, val) = arm_error_code(err);
                self.error_code = Some(code);
                self.error_value = val;
                if self.tpose.is_empty() {
                    self.evaluation = Some(Err(err));
                }
            }
        }
    }

    fn to_json(&self) -> Value {
        let live_json = self.live.map(|res| {
            json!({
                "pose": self.step.as_str(),
                "available": res.available,
                "ready": res.ready,
                "issue": res.issue.map(issue_str),
                "mode": mode_str(res.mode),
                "usingWristTarget": res.using_wrist_target,
                "leftReachMetres": res.left_reach_metres,
                "rightReachMetres": res.right_reach_metres,
                "asymmetryMetres": res.asymmetry_metres,
                "asymmetryWarning": res.asymmetry_warning,
                "levelOffsetMetres": res.level_offset_metres,
                "levelWarning": res.level_warning,
                "estimatedTotalMetres": res.estimated_total_metres,
                "estimatedUpperMetres": res.estimated_upper_metres,
                "estimatedLowerMetres": res.estimated_lower_metres,
                "sample": res.sample.map(arm_sample_json),
                "currentUpperMetres": res.current_upper_metres,
                "currentLowerMetres": res.current_lower_metres,
                "currentShouldersWidthMetres": res.current_shoulders_width_metres,
            })
        });
        let eval_json = match self.evaluation {
            Some(Ok(ok)) => json!({
                "ok": true,
                "totalArmMetres": ok.total_arm_metres,
                "upperArmMetres": ok.upper_arm_metres,
                "lowerArmMetres": ok.lower_arm_metres,
                "shouldersWidthMetres": ok.shoulders_width_metres,
                "shouldersMeasured": ok.shoulders_measured,
                "shouldersClamped": ok.shoulders_clamped,
                "ratioMeasured": ok.ratio_measured,
                "ratioClamped": ok.ratio_clamped,
                "currentUpperMetres": ok.current_upper_metres,
                "currentLowerMetres": ok.current_lower_metres,
                "currentShouldersWidthMetres": ok.current_shoulders_width_metres,
                "spreadMetres": ok.spread_metres,
                "spreadWarning": ok.spread_warning,
                "samples": ok.samples,
            }),
            Some(Err(_)) => json!({
                "ok": false,
                "error": self.error_code.unwrap_or("invalid"),
                "spreadMetres": if self.error_code == Some("spread") { self.error_value } else { None },
            }),
            None => Value::Null,
        };
        json!({
            "step": self.step.as_str(),
            "tpose": self.tpose.iter().copied().map(arm_sample_json).collect::<Vec<_>>(),
            "forward": self.forward.iter().copied().map(arm_sample_json).collect::<Vec<_>>(),
            "bent": self.bent.iter().copied().map(arm_sample_json).collect::<Vec<_>>(),
            "live": live_json,
            "sampling": self.sampling.is_some(),
            "countdownSeconds": self.countdown_deadline.map(|d| (d.saturating_duration_since(Instant::now()).as_secs_f32().ceil() as u32).max(1)),
            "evaluation": eval_json,
            "error": self.error_code,
            "errorValue": self.error_value,
            "applied": self.applied,
        })
    }
}

fn arm_error_code(err: ArmMeasureError) -> (&'static str, Option<f32>) {
    match err {
        ArmMeasureError::SpreadExceeded { spread_metres } => ("spread", Some(spread_metres)),
        ArmMeasureError::OutOfRange => ("out_of_range", None),
        ArmMeasureError::InvalidSample => ("invalid", None),
    }
}

fn mode_str(mode: ArmMeasureMode) -> &'static str {
    match mode {
        ArmMeasureMode::None => "none",
        ArmMeasureMode::Left => "left",
        ArmMeasureMode::Right => "right",
        ArmMeasureMode::Both => "both",
    }
}

fn issue_str(issue: ArmMeasureIssue) -> &'static str {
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

#[derive(Debug)]
enum Mode {
    Leg(LegSession),
    Arms(ArmSession),
}

#[derive(Debug, Default)]
pub(super) struct MeasurementAssistant {
    mode: Option<Mode>,
    owner_token: u64,
    vr_enabled: bool,
    revision: u64,
    sample_id: u64,
    state: &'static str,
}

impl MeasurementAssistant {
    pub(super) fn active_vr(&self) -> bool {
        self.mode.is_some() && self.vr_enabled
    }

    pub(super) fn close(&mut self) {
        if self.mode.take().is_some() {
            self.revision += 1;
        }
        self.owner_token = 0;
        self.vr_enabled = false;
        self.state = "off";
    }

    pub(super) fn waiting(&mut self) {
        if self.mode.is_some() {
            self.state = "waiting";
        }
    }

    pub(super) fn suspend_for_app(&mut self) {
        let mut changed = false;
        match &mut self.mode {
            Some(Mode::Leg(leg)) => {
                if leg.countdown_deadline.take().is_some() {
                    changed = true;
                }
            }
            Some(Mode::Arms(arms)) => {
                if arms.countdown_deadline.take().is_some() || arms.sampling.take().is_some() {
                    changed = true;
                }
            }
            None => return,
        }
        self.state = "busy";
        if changed {
            self.revision += 1;
        }
    }

    pub(super) fn request(&mut self, engine: &EngineHandle, action: &str, options: Value) -> Value {
        let overview = engine.overview_snapshot();
        match action {
            "close" => {
                let token = options.get("token").and_then(Value::as_u64);
                let kind = options.get("kind").and_then(Value::as_str);
                let matches_token =
                    token.is_none_or(|t| self.owner_token == 0 || t == self.owner_token);
                let matches_owner = matches_token
                    && matches!(
                        (kind, &self.mode),
                        (None, _)
                            | (Some("leg"), Some(Mode::Leg(_)))
                            | (Some("arms"), Some(Mode::Arms(_)))
                    );
                if matches_owner {
                    self.close();
                }
                self.snapshot()
            }
            "open" => {
                let token = options.get("token").and_then(Value::as_u64).unwrap_or(0);
                let kind = options.get("kind").and_then(Value::as_str).unwrap_or("leg");
                let vr_enabled = options
                    .get("vrEnabled")
                    .and_then(Value::as_bool)
                    .unwrap_or(true);
                let delay_ms = options
                    .get("delayMs")
                    .and_then(Value::as_u64)
                    .unwrap_or(3_000);
                self.owner_token = token;
                self.vr_enabled = vr_enabled;
                self.state = if vr_enabled { "waiting" } else { "off" };
                self.mode = Some(match kind {
                    "arms" => {
                        let step = options
                            .get("step")
                            .and_then(|v| serde_json::from_value::<ArmStep>(v.clone()).ok());
                        Mode::Arms(ArmSession::new(overview.profile_epoch, delay_ms, step))
                    }
                    _ => {
                        let use_room_floor = options
                            .get("useRoomFloor")
                            .and_then(Value::as_bool)
                            .unwrap_or(false);
                        let step = options
                            .get("step")
                            .and_then(|v| serde_json::from_value::<LegStep>(v.clone()).ok());
                        Mode::Leg(LegSession::new(
                            overview.profile_epoch,
                            delay_ms,
                            use_room_floor,
                            step,
                        ))
                    }
                });
                self.revision += 1;
                self.snapshot()
            }
            "sync" => {
                if let Some(vr) = options.get("vrEnabled").and_then(Value::as_bool) {
                    self.vr_enabled = vr;
                    if !vr {
                        self.state = "off";
                        match &mut self.mode {
                            Some(Mode::Leg(leg)) => {
                                leg.countdown_deadline = None;
                            }
                            Some(Mode::Arms(arms)) => {
                                arms.countdown_deadline = None;
                                arms.sampling = None;
                            }
                            None => {}
                        }
                    }
                }
                let props = engine.persistent_snapshot().user().skeleton_proportions();
                match &mut self.mode {
                    Some(Mode::Leg(leg)) => {
                        if let Some(delay) = options.get("delayMs").and_then(Value::as_u64) {
                            leg.delay_ms = delay.min(10_000);
                        }
                        if let Some(rf) = options.get("useRoomFloor").and_then(Value::as_bool) {
                            leg.use_room_floor = rf;
                        }
                        if let Some(step) = options
                            .get("step")
                            .and_then(|v| serde_json::from_value::<LegStep>(v.clone()).ok())
                        {
                            leg.step = step;
                        }
                        if let Some(floor_val) = options.get("floor") {
                            leg.floor = if floor_val.is_null() {
                                None
                            } else {
                                serde_json::from_value::<WireSample>(floor_val.clone())
                                    .ok()
                                    .map(StoredLegSample::from_wire)
                            };
                        }
                        if let Some(arr) = options.get("knee").and_then(Value::as_array) {
                            leg.knee = arr
                                .iter()
                                .filter_map(|v| {
                                    serde_json::from_value::<WireSample>(v.clone()).ok()
                                })
                                .map(StoredLegSample::from_wire)
                                .collect();
                        }
                        if let Some(arr) = options.get("hip").and_then(Value::as_array) {
                            leg.hip = arr
                                .iter()
                                .filter_map(|v| {
                                    serde_json::from_value::<WireSample>(v.clone()).ok()
                                })
                                .map(StoredLegSample::from_wire)
                                .collect();
                        }
                        leg.error_code = None;
                        leg.error_value = None;
                        leg.reevaluate(&props);
                        self.revision += 1;
                    }
                    Some(Mode::Arms(arms)) => {
                        if let Some(delay) = options.get("delayMs").and_then(Value::as_u64) {
                            arms.delay_ms = delay.min(10_000);
                        }
                        if let Some(step) = options
                            .get("step")
                            .and_then(|v| serde_json::from_value::<ArmStep>(v.clone()).ok())
                        {
                            arms.step = step;
                        }
                        let mut samples_changed = false;
                        if let Some(arr) = options.get("tpose").and_then(Value::as_array) {
                            arms.tpose = arr
                                .iter()
                                .filter_map(|v| {
                                    serde_json::from_value::<WireArmSample>(v.clone()).ok()
                                })
                                .map(ArmPoseSample::from)
                                .collect();
                            samples_changed = true;
                        }
                        if let Some(arr) = options.get("forward").and_then(Value::as_array) {
                            arms.forward = arr
                                .iter()
                                .filter_map(|v| {
                                    serde_json::from_value::<WireArmSample>(v.clone()).ok()
                                })
                                .map(ArmPoseSample::from)
                                .collect();
                            samples_changed = true;
                        }
                        if let Some(arr) = options.get("bent").and_then(Value::as_array) {
                            arms.bent = arr
                                .iter()
                                .filter_map(|v| {
                                    serde_json::from_value::<WireArmSample>(v.clone()).ok()
                                })
                                .map(ArmPoseSample::from)
                                .collect();
                            samples_changed = true;
                        }
                        if options
                            .get("clearPreview")
                            .and_then(Value::as_bool)
                            .unwrap_or(false)
                        {
                            arms.tpose.clear();
                            arms.forward.clear();
                            arms.bent.clear();
                            arms.step = ArmStep::TPose;
                            arms.evaluation = None;
                            arms.error_code = None;
                            arms.error_value = None;
                            arms.applied = false;
                        } else if samples_changed {
                            arms.error_code = None;
                            arms.error_value = None;
                            arms.applied = false;
                            arms.reevaluate(&props);
                        }
                        self.revision += 1;
                    }
                    None => {}
                }
                self.snapshot()
            }
            "read" => self.snapshot(),
            _ => self.snapshot(),
        }
    }

    pub(super) fn snapshot(&self) -> Value {
        let Some(mode) = &self.mode else {
            return json!({"state": "off", "vrEnabled": false, "revision": self.revision});
        };
        let state = if self.vr_enabled {
            if self.state.is_empty() {
                "waiting"
            } else {
                self.state
            }
        } else {
            "off"
        };
        match mode {
            Mode::Leg(leg) => json!({
                "state": state,
                "kind": "leg",
                "vrEnabled": self.vr_enabled,
                "revision": self.revision,
                "leg": leg.to_json(),
            }),
            Mode::Arms(arms) => json!({
                "state": state,
                "kind": "arms",
                "vrEnabled": self.vr_enabled,
                "revision": self.revision,
                "arms": arms.to_json(),
            }),
        }
    }

    pub(super) fn handle_trigger(&mut self, engine: &EngineHandle, now: Instant) -> bool {
        let Some(mode) = &mut self.mode else {
            return false;
        };
        match mode {
            Mode::Leg(leg) => {
                if leg.countdown_deadline.is_some() {
                    return false;
                }
                let ok = leg.capture_live(engine);
                self.revision += 1;
                ok || leg.error_code.is_some()
            }
            Mode::Arms(arms) => {
                if arms.countdown_deadline.is_some() || arms.sampling.is_some() {
                    return false;
                }
                arms.start_sampling(now);
                self.revision += 1;
                true
            }
        }
    }

    pub(super) fn handle_action(
        &mut self,
        engine: &EngineHandle,
        action: Action,
        now: Instant,
    ) -> bool {
        let Some(mode) = &mut self.mode else {
            return false;
        };
        let props = engine.persistent_snapshot().user().skeleton_proportions();
        match (mode, action) {
            (_, Action::Exit) => {
                self.close();
                return true;
            }
            (Mode::Leg(leg), Action::Cancel) => {
                leg.countdown_deadline = None;
            }
            (Mode::Leg(leg), Action::AssistCapture) => {
                if leg.countdown_deadline.is_some() {
                    leg.countdown_deadline = None;
                } else {
                    leg.error_code = None;
                    leg.error_value = None;
                    leg.countdown_deadline = Some(now + Duration::from_millis(leg.delay_ms));
                }
            }
            (Mode::Leg(leg), Action::AssistToggleRoomFloor) => {
                leg.toggle_room_floor();
            }
            (Mode::Leg(leg), Action::AssistUndo) => {
                leg.undo_or_clear(&props);
            }
            (Mode::Leg(leg), Action::AssistApply) => {
                if let Some(Ok(res)) = leg.evaluation {
                    let cmd = Command::SetMacroProportions {
                        hip_height_metres: Some(res.hip_height_metres),
                        knee_height_metres: Some(res.knee_height_metres),
                        epoch: leg.epoch,
                    };
                    if engine
                        .submit_command(cmd)
                        .ok()
                        .and_then(|ticket| ticket.wait_blocking().ok())
                        .is_some()
                    {
                        leg.applied = true;
                        self.vr_enabled = false;
                        self.state = "off";
                    } else {
                        leg.error_code = Some("save_failed");
                    }
                }
            }
            (Mode::Arms(arms), Action::Cancel) => {
                arms.countdown_deadline = None;
                arms.sampling = None;
            }
            (Mode::Arms(arms), Action::AssistCapture) => {
                if arms.countdown_deadline.is_some() || arms.sampling.is_some() {
                    arms.countdown_deadline = None;
                    arms.sampling = None;
                } else {
                    arms.error_code = None;
                    arms.error_value = None;
                    arms.applied = false;
                    arms.countdown_deadline = Some(now + Duration::from_millis(arms.delay_ms));
                }
            }
            (Mode::Arms(arms), Action::AssistUndo) => {
                arms.undo_last(&props);
            }
            (Mode::Arms(arms), Action::AssistApply) => {
                if let Some(Ok(res)) = arms.evaluation {
                    let mut updates: Vec<(Box<str>, f32)> = vec![
                        ("UPPER_ARM".into(), res.upper_arm_metres),
                        ("LOWER_ARM".into(), res.lower_arm_metres),
                    ];
                    if res.shoulders_measured {
                        updates.push(("SHOULDERS_WIDTH".into(), res.shoulders_width_metres));
                    }
                    let cmd = Command::SetBoneProportions {
                        updates: updates.into_boxed_slice(),
                        reset_to_defaults: false,
                        epoch: arms.epoch,
                    };
                    if engine
                        .submit_command(cmd)
                        .ok()
                        .and_then(|ticket| ticket.wait_blocking().ok())
                        .is_some()
                    {
                        arms.applied = true;
                        self.vr_enabled = false;
                        self.state = "off";
                    } else {
                        arms.error_code = Some("save_failed");
                    }
                }
            }
            _ => return false,
        }
        self.revision += 1;
        true
    }

    /// Advances live telemetry, countdowns, and builds the combined VR guidance panel + 3D room markers.
    pub(super) fn tick_panel(
        &mut self,
        engine: &EngineHandle,
        locale: &str,
        placement: Placement,
        now: Instant,
    ) -> Option<Panel> {
        if !self.active_vr() {
            return None;
        }
        let overview = engine.overview_snapshot();
        let props = engine.persistent_snapshot().user().skeleton_proportions();
        let expected_epoch = match self.mode.as_ref()? {
            Mode::Leg(leg) => leg.epoch,
            Mode::Arms(arms) => arms.epoch,
        };
        if overview.profile_epoch != expected_epoch {
            self.close();
            return None;
        }
        self.state = if overview.tracking_paused {
            "busy"
        } else {
            "ready"
        };
        self.sample_id = self.sample_id.wrapping_add(1);
        let sample_id = self.sample_id;

        match self.mode.as_mut()? {
            Mode::Leg(leg) => {
                if leg.countdown_deadline.is_some_and(|d| now >= d) {
                    leg.countdown_deadline = None;
                    let _ = leg.capture_live(engine);
                    self.revision += 1;
                }
                let body = fill_leg_body(engine, leg, &props, sample_id);
                let panel = build_leg_panel(leg, locale, placement, now, body);
                Some(panel)
            }
            Mode::Arms(arms) => {
                if arms.countdown_deadline.is_some_and(|d| now >= d) {
                    arms.start_sampling(now);
                    self.revision += 1;
                }
                let target_pose = arms.sampling.as_ref().map_or(arms.step, |w| w.step).pose();
                let fresh = engine.latest_pose_age().is_some_and(|age| age < FRESH);
                arms.live = if fresh {
                    engine.with_latest_pose_and_fallback(|pair| {
                        let (pose, meta) = pair?;
                        Some(inspect_arm_pose(pose, meta, &props, target_pose))
                    })
                } else {
                    None
                };
                if let Some(window) = &mut arms.sampling {
                    if let Some(live) = arms.live
                        && live.ready
                        && let Some(sample) = live.sample
                    {
                        window.samples.push(sample);
                    }
                    if now.duration_since(window.started) >= ARM_SAMPLE_WINDOW
                        && (window.samples.len() >= ARM_MIN_SAMPLES
                            || now.duration_since(window.started)
                                >= ARM_SAMPLE_WINDOW + Duration::from_millis(250))
                    {
                        arms.finish_sampling(&props);
                        self.revision += 1;
                    }
                }
                let body = build_arms_body(arms.live, sample_id);
                let panel = build_arms_panel(arms, locale, placement, now, body);
                Some(panel)
            }
        }
    }
}

fn fill_leg_body(
    engine: &EngineHandle,
    leg: &mut LegSession,
    props: &SkeletonProportions,
    sample_id: u64,
) -> Option<BodyFrame> {
    if engine.latest_pose_age().is_none_or(|age| age >= FRESH) {
        leg.live_tilt = None;
        leg.live_height_m = None;
        return None;
    }
    let ref_grip = leg.reference_grip();
    let wanted = ref_grip.map(|r| r.side as usize);
    let data = engine.with_latest_pose_and_fallback(|pair| {
        let (pose, meta) = pair?;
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
        };
        let stance_xz = pose
            .head_position
            .map(|p| [p.0[0], p.0[2]])
            .unwrap_or([0.0, 0.0]);
        Some((chosen, stance_xz))
    })?;
    let (chosen, stance_xz) = data;
    let mut frame = BodyFrame {
        sample: sample_id,
        hand: wanted.unwrap_or(1),
        allow_with_panel: true,
        any_hand_trigger: wanted.is_none(),
        ..BodyFrame::default()
    };

    let floor_y = if leg.use_room_floor {
        0.0
    } else {
        leg.floor.map_or(0.0, |f| f.sample.y_metres)
    };

    // Captured height reference rings (emerald).
    if let Some(f) = leg.floor {
        frame.rings.push(WorldRing {
            center: mm([stance_xz[0], f.sample.y_metres.max(0.01), stance_xz[1]]),
            radius_mm: 165,
            status: ProbeStatus::Ok,
        });
    }
    if !leg.knee.is_empty() {
        let y = leg.knee.iter().map(|s| s.sample.y_metres).sum::<f32>() / leg.knee.len() as f32;
        frame.rings.push(WorldRing {
            center: mm([stance_xz[0], y, stance_xz[1]]),
            radius_mm: 165,
            status: ProbeStatus::Ok,
        });
    }
    if !leg.hip.is_empty() {
        let y = leg.hip.iter().map(|s| s.sample.y_metres).sum::<f32>() / leg.hip.len() as f32;
        frame.rings.push(WorldRing {
            center: mm([stance_xz[0], y, stance_xz[1]]),
            radius_mm: 175,
            status: ProbeStatus::Ok,
        });
    }

    // Current step target height reference ring (cyan) while points are still being gathered.
    if !matches!(leg.evaluation, Some(Ok(_))) {
        let target_y = match leg.step {
            LegStep::Floor => 0.015,
            LegStep::Knee => floor_y + props.lower_leg + props.foot_distance,
            LegStep::Hip => floor_y + props.upper_leg + props.lower_leg + props.foot_distance,
        };
        frame.rings.push(WorldRing {
            center: mm([stance_xz[0], target_y, stance_xz[1]]),
            radius_mm: 210,
            status: ProbeStatus::Neutral,
        });
    }

    if let Some((side, ctrl)) = chosen {
        frame.hand = side;
        let pos = ctrl.position.0;
        frame.probe = Some(mm(pos));
        let g = ctrl.rotation.inverse().rotate_vector(Vector::Y);
        let live_tilt = ref_grip.and_then(|r| {
            quick_measure_tilt_deg(r.gravity_local, g.0)
                .ok()
                .map(|deg| {
                    let ok = deg <= QUICK_MEASURE_MAX_TILT_DEG + 1e-4;
                    let warn = deg > QUICK_MEASURE_WARN_TILT_DEG + 1e-4 && ok;
                    LiveTilt { deg, ok, warn }
                })
        });
        leg.live_tilt = live_tilt;
        frame.probe_status = match live_tilt {
            None => ProbeStatus::Ok,
            Some(t) if !t.ok => ProbeStatus::Error,
            Some(t) if t.warn => ProbeStatus::Warn,
            Some(_) => ProbeStatus::Ok,
        };
        let height_above_floor = (pos[1] - floor_y).max(0.0);
        leg.live_height_m = Some(height_above_floor);
        if leg.use_room_floor || leg.floor.is_some() {
            let bottom = [pos[0], floor_y, pos[2]];
            frame.tape = Some([mm(bottom), mm(pos)]);
            frame.tape_mm = Some((height_above_floor * 1000.0).round() as i32);
        }
    } else {
        leg.live_tilt = None;
        leg.live_height_m = None;
    }

    Some(frame)
}

fn build_leg_panel(
    leg: &LegSession,
    locale: &str,
    placement: Placement,
    now: Instant,
    body: Option<BodyFrame>,
) -> Panel {
    let step_title = match leg.step {
        LegStep::Floor => t(locale, "calibration-quick_measure-step_floor"),
        LegStep::Knee => t(locale, "calibration-quick_measure-step_knee"),
        LegStep::Hip => t(locale, "calibration-quick_measure-step_hip"),
    };
    let step_hint = match leg.step {
        LegStep::Floor => t(locale, "calibration-quick_measure-step_floor_hint"),
        LegStep::Knee => t(locale, "calibration-quick_measure-step_knee_hint"),
        LegStep::Hip => t(locale, "calibration-quick_measure-step_hip_hint"),
    };

    let title = if let Some(deadline) = leg.countdown_deadline {
        let secs = (deadline.saturating_duration_since(now).as_secs_f32().ceil() as u32).max(1);
        t_num(
            locale,
            "step_mounting-countdown",
            "seconds",
            f64::from(secs),
        )
    } else if let Some(Ok(res)) = leg.evaluation {
        t_str(
            locale,
            "calibration-quick_measure-vr_preview_title",
            &[
                ("hipCm", &format!("{:.1}", res.hip_height_metres * 100.0)),
                ("kneeCm", &format!("{:.1}", res.knee_height_metres * 100.0)),
            ],
        )
    } else {
        format!(
            "{} · {step_title}",
            t(locale, "calibration-quick_measure-open")
        )
    };

    let mut lines = Vec::new();
    lines.push(step_hint);
    if let Some(tilt) = leg.live_tilt {
        let deg = format!("{:.0}", tilt.deg.round());
        let key = if !tilt.ok {
            "calibration-quick_measure-live_tilt_bad"
        } else if tilt.warn {
            "calibration-quick_measure-live_tilt_warn"
        } else {
            "calibration-quick_measure-live_tilt_ok"
        };
        lines.push(t_str(locale, key, &[("tiltDeg", &deg)]));
    }
    if let Some(code) = leg.error_code {
        let err_line = match code {
            "grip_tilt" => t_str(
                locale,
                "calibration-quick_measure-error_tilt",
                &[("tiltDeg", &format!("{:.1}", leg.error_value.unwrap_or(0.0)))],
            ),
            "knee_spread" => t_str(
                locale,
                "calibration-quick_measure-error_spread",
                &[
                    ("point", &t(locale, "calibration-quick_measure-point_knee")),
                    (
                        "spreadCm",
                        &format!("{:.1}", leg.error_value.unwrap_or(0.0) * 100.0),
                    ),
                ],
            ),
            "hip_spread" => t_str(
                locale,
                "calibration-quick_measure-error_spread",
                &[
                    ("point", &t(locale, "calibration-quick_measure-point_hip")),
                    (
                        "spreadCm",
                        &format!("{:.1}", leg.error_value.unwrap_or(0.0) * 100.0),
                    ),
                ],
            ),
            "no_controller" => t(locale, "calibration-quick_measure-error_no_controller"),
            "invalid_orientation" => t(locale, "calibration-quick_measure-error_orientation"),
            "mismatched_controller" => t(locale, "calibration-quick_measure-error_controller"),
            "implausible" => t(locale, "calibration-quick_measure-error_implausible"),
            "save_failed" => t(locale, "calibration-proportions-save_error"),
            _ => t(locale, "calibration-quick_measure-error_tracking"),
        };
        lines.push(err_line);
    } else if leg.countdown_deadline.is_none() {
        lines.push(t(locale, "calibration-quick_measure-vr_trigger_hint"));
    }

    let mut tools = Vec::new();
    tools.push(Button {
        action: Action::AssistToggleRoomFloor,
        label: t(
            locale,
            if leg.use_room_floor {
                "calibration-quick_measure-vr_floor_manual"
            } else {
                "calibration-quick_measure-vr_floor_room"
            },
        ),
    });
    if leg.floor.is_some() || !leg.knee.is_empty() || !leg.hip.is_empty() {
        tools.push(Button {
            action: Action::AssistUndo,
            label: t(locale, "calibration-quick_measure-undo_last"),
        });
    }

    let buttons = if leg.countdown_deadline.is_some() {
        vec![Button {
            action: Action::Cancel,
            label: t(locale, "step_mounting-cancel"),
        }]
    } else if matches!(leg.evaluation, Some(Ok(_))) {
        vec![
            Button {
                action: Action::AssistApply,
                label: t(locale, "calibration-quick_measure-apply"),
            },
            Button {
                action: Action::AssistCapture,
                label: t(locale, "calibration-quick_measure-capture_again"),
            },
            Button {
                action: Action::Exit,
                label: t(locale, "step_mounting-close"),
            },
        ]
    } else {
        vec![
            Button {
                action: Action::AssistCapture,
                label: t(locale, "calibration-quick_measure-capture"),
            },
            Button {
                action: Action::Exit,
                label: t(locale, "step_mounting-close"),
            },
        ]
    };

    Panel {
        prompt: Prompt {
            title,
            detail: lines.join("\n"),
        },
        motion: Some(leg.step.motion()),
        buttons,
        tools,
        placement,
        input_hint: t(locale, "overlay-input-unavailable"),
        locale: locale.to_owned(),
        surface: Surface::Centered,
        body,
        ..Panel::default()
    }
}

fn build_arms_body(live: Option<ArmMeasureInspection>, sample_id: u64) -> Option<BodyFrame> {
    let live = live?;
    if !live.available {
        return None;
    }
    let mut frame = BodyFrame {
        sample: sample_id,
        hand: 1,
        allow_with_panel: true,
        any_hand_trigger: true,
        ..BodyFrame::default()
    };
    frame.probe_status = if !live.ready {
        match live.issue {
            Some(ArmMeasureIssue::Crossed | ArmMeasureIssue::OutOfRange) => ProbeStatus::Error,
            _ => ProbeStatus::Warn,
        }
    } else if live.asymmetry_warning || live.level_warning {
        ProbeStatus::Warn
    } else {
        ProbeStatus::Ok
    };

    if let (Some(l_sh), Some(r_sh)) = (live.left_shoulder, live.right_shoulder) {
        let mid = [
            0.5 * (l_sh[0] + r_sh[0]),
            0.5 * (l_sh[1] + r_sh[1]),
            0.5 * (l_sh[2] + r_sh[2]),
        ];
        let dir = Vector::<WorldSpace>::new(r_sh[0] - l_sh[0], 0.0, r_sh[2] - l_sh[2])
            .normalize_or_zero();
        if dir.length_sq() > 0.25 {
            match live.pose {
                ArmMeasurePose::TPose => {
                    let reach = live
                        .estimated_total_metres
                        .unwrap_or(0.55)
                        .clamp(0.35, 0.85);
                    let half = 0.5 * ((r_sh[0] - l_sh[0]).hypot(r_sh[2] - l_sh[2])) + reach;
                    let a = [mid[0] - dir.0[0] * half, mid[1], mid[2] - dir.0[2] * half];
                    let b = [mid[0] + dir.0[0] * half, mid[1], mid[2] + dir.0[2] * half];
                    // Horizontal dashed shoulder-level T-pose guide bar.
                    frame.game.push([mm(a), mm(b)]);
                }
                ArmMeasurePose::ForwardReach => {
                    let fwd = [dir.0[2], 0.0, -dir.0[0]];
                    let reach = live
                        .estimated_total_metres
                        .unwrap_or(0.55)
                        .clamp(0.35, 0.85);
                    frame.game.push([mm(l_sh), mm(r_sh)]);
                    for sh in [l_sh, r_sh] {
                        let tip = [sh[0] + fwd[0] * reach, sh[1], sh[2] + fwd[2] * reach];
                        frame.game.push([mm(sh), mm(tip)]);
                    }
                }
                ArmMeasurePose::BentElbows => {
                    let fwd = [dir.0[2], 0.0, -dir.0[0]];
                    let upper = live.current_upper_metres.clamp(0.18, 0.42);
                    let lower = live.current_lower_metres.clamp(0.18, 0.42);
                    for sh in [l_sh, r_sh] {
                        let elbow = [sh[0], sh[1] - upper, sh[2]];
                        let wrist = [
                            elbow[0] + fwd[0] * lower,
                            elbow[1],
                            elbow[2] + fwd[2] * lower,
                        ];
                        frame.game.push([mm(sh), mm(elbow)]);
                        frame.game.push([mm(elbow), mm(wrist)]);
                    }
                }
            }
        }
        if let Some(lc) = live.left_controller {
            frame.segments.push([mm(l_sh), mm(lc)]);
            frame.probe = Some(mm(lc));
        }
        if let Some(rc) = live.right_controller {
            frame.segments.push([mm(r_sh), mm(rc)]);
            if frame.probe.is_some() {
                frame.extra_probes.push(mm(rc));
            } else {
                frame.probe = Some(mm(rc));
            }
            if live.pose != ArmMeasurePose::BentElbows
                && let Some(total) = live.estimated_total_metres
            {
                frame.tape = Some([mm(r_sh), mm(rc)]);
                frame.tape_mm = Some((total * 1000.0).round() as i32);
            }
        } else if live.pose != ArmMeasurePose::BentElbows
            && let (Some(lc), Some(total)) = (live.left_controller, live.estimated_total_metres)
        {
            frame.tape = Some([mm(l_sh), mm(lc)]);
            frame.tape_mm = Some((total * 1000.0).round() as i32);
        }
    }
    Some(frame)
}

fn build_arms_panel(
    arms: &ArmSession,
    locale: &str,
    placement: Placement,
    now: Instant,
    body: Option<BodyFrame>,
) -> Panel {
    let title = if let Some(deadline) = arms.countdown_deadline {
        let secs = (deadline.saturating_duration_since(now).as_secs_f32().ceil() as u32).max(1);
        t_num(
            locale,
            "step_mounting-countdown",
            "seconds",
            f64::from(secs),
        )
    } else if arms.sampling.is_some() {
        t(locale, "calibration-arm_measure-vr_sampling")
    } else {
        match arms.step {
            ArmStep::TPose => t(locale, "calibration-arm_measure-vr_step_tpose_title"),
            ArmStep::Forward => t(locale, "calibration-arm_measure-vr_step_forward_title"),
            ArmStep::Bent => t(locale, "calibration-arm_measure-vr_step_bent_title"),
        }
    };

    let mut lines = Vec::new();
    if let Some(code) = arms.error_code {
        let err_line = match code {
            "spread" => t_str(
                locale,
                "calibration-arm_measure-error_spread",
                &[(
                    "spreadCm",
                    &format!("{:.1}", arms.error_value.unwrap_or(0.0) * 100.0),
                )],
            ),
            "out_of_range" => t(locale, "calibration-arm_measure-issue_out_of_range"),
            "crossed" => t(locale, "calibration-arm_measure-issue_crossed"),
            "asymmetric" => t(locale, "calibration-arm_measure-issue_asymmetric"),
            "head_tilted" => t(locale, "calibration-arm_measure-issue_head_tilted"),
            "no_head" => t(locale, "calibration-arm_measure-issue_no_head"),
            "no_controller" => t(locale, "calibration-arm_measure-issue_no_controller"),
            "hands_off_level" => t(locale, "calibration-arm_measure-issue_hands_off_level"),
            "not_forward" => t(locale, "calibration-arm_measure-issue_not_forward"),
            "not_bent" => t(locale, "calibration-arm_measure-issue_not_bent"),
            "invalid" => t(locale, "calibration-arm_measure-error_invalid"),
            "save_failed" => t(locale, "calibration-proportions-save_error"),
            _ => t(locale, "calibration-arm_measure-issue_not_outward"),
        };
        lines.push(err_line);
    } else if let Some(live) = arms.live {
        if let Some(issue) = live.issue {
            lines.push(t(
                locale,
                &format!("calibration-arm_measure-issue_{}", issue_str(issue)),
            ));
        } else if arms.step == ArmStep::Bent {
            lines.push(t(locale, "calibration-arm_measure-vr_ready_bent"));
        } else if let Some(total) = live.estimated_total_metres {
            let cm = format!("{:.1}", (total * 200.0).round() * 0.5);
            lines.push(t_str(
                locale,
                "calibration-arm_measure-vr_ready",
                &[("armCm", &cm)],
            ));
        }
    } else {
        lines.push(t(locale, "calibration-arm_measure-issue_no_controller"));
    }

    if let Some(Ok(res)) = arms.evaluation {
        if res.shoulders_measured {
            lines.push(t_str(
                locale,
                "calibration-arm_measure-vr_preview_with_shoulders",
                &[
                    ("upperCm", &format!("{:.1}", res.upper_arm_metres * 100.0)),
                    ("lowerCm", &format!("{:.1}", res.lower_arm_metres * 100.0)),
                    (
                        "shouldersCm",
                        &format!("{:.1}", res.shoulders_width_metres * 100.0),
                    ),
                ],
            ));
        } else {
            lines.push(t_str(
                locale,
                "calibration-arm_measure-vr_preview_title",
                &[
                    ("upperCm", &format!("{:.1}", res.upper_arm_metres * 100.0)),
                    ("lowerCm", &format!("{:.1}", res.lower_arm_metres * 100.0)),
                ],
            ));
        }
    }

    if arms.countdown_deadline.is_none() && arms.sampling.is_none() {
        lines.push(t(locale, "calibration-arm_measure-vr_trigger_hint"));
    }

    let mut tools = Vec::new();
    if arms.countdown_deadline.is_none() && arms.sampling.is_none() && arms.has_any_samples() {
        tools.push(Button {
            action: Action::AssistUndo,
            label: t(locale, "calibration-quick_measure-vr_undo"),
        });
    }

    let buttons = if arms.countdown_deadline.is_some() || arms.sampling.is_some() {
        vec![Button {
            action: Action::Cancel,
            label: t(locale, "step_mounting-cancel"),
        }]
    } else if let Some(Ok(res)) = arms.evaluation {
        let apply_label = t(
            locale,
            if res.shoulders_measured {
                "calibration-arm_measure-apply_with_shoulders"
            } else {
                "calibration-arm_measure-apply"
            },
        );
        let capture_label = match arms.step {
            ArmStep::Forward if arms.forward.is_empty() => {
                t(locale, "calibration-arm_measure-capture_forward")
            }
            ArmStep::Bent if arms.bent.is_empty() => {
                t(locale, "calibration-arm_measure-capture_bent")
            }
            _ => t(locale, "calibration-arm_measure-remeasure"),
        };
        vec![
            Button {
                action: Action::AssistApply,
                label: apply_label,
            },
            Button {
                action: Action::AssistCapture,
                label: capture_label,
            },
            Button {
                action: Action::Exit,
                label: t(locale, "step_mounting-close"),
            },
        ]
    } else {
        vec![
            Button {
                action: Action::AssistCapture,
                label: t(locale, "calibration-arm_measure-start"),
            },
            Button {
                action: Action::Exit,
                label: t(locale, "step_mounting-close"),
            },
        ]
    };

    Panel {
        prompt: Prompt {
            title,
            detail: lines.join("\n"),
        },
        motion: Some(arms.step.motion()),
        buttons,
        tools,
        placement,
        input_hint: t(locale, "overlay-input-unavailable"),
        locale: locale.to_owned(),
        surface: Surface::Centered,
        body,
        ..Panel::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arms_body_renders_shoulder_lines_level_bar_and_dual_probes() {
        let live = ArmMeasureInspection {
            pose: ArmMeasurePose::TPose,
            available: true,
            ready: true,
            issue: None,
            mode: ArmMeasureMode::Both,
            using_wrist_target: true,
            left_shoulder: Some([-0.18, 1.35, 0.0]),
            right_shoulder: Some([0.18, 1.35, 0.0]),
            left_controller: Some([-0.74, 1.35, 0.0]),
            right_controller: Some([0.74, 1.35, 0.0]),
            left_reach_metres: Some(0.56),
            right_reach_metres: Some(0.56),
            asymmetry_metres: Some(0.0),
            asymmetry_warning: false,
            level_offset_metres: Some(0.0),
            level_warning: false,
            estimated_total_metres: Some(0.56),
            estimated_upper_metres: Some(0.28),
            estimated_lower_metres: Some(0.28),
            sample: Some(ArmPoseSample {
                x_outward_m: 0.74,
                y_rel_m: -0.08,
                z_rel_m: 0.0,
                reach_m: 0.56,
            }),
            current_upper_metres: 0.26,
            current_lower_metres: 0.26,
            current_shoulders_width_metres: 0.36,
        };
        let frame = build_arms_body(Some(live), 42).unwrap();
        assert!(frame.allow_with_panel);
        assert!(frame.any_hand_trigger);
        assert_eq!(frame.probe_status, ProbeStatus::Ok);
        assert_eq!(frame.segments.len(), 2);
        assert_eq!(frame.game.len(), 1);
        assert_eq!(frame.probe, Some([-740, 1350, 0]));
        assert_eq!(frame.extra_probes, vec![[740, 1350, 0]]);
        assert_eq!(frame.tape_mm, Some(560));

        // Forward reach emits shoulder bar + two parallel forward guide rails.
        let forward = ArmMeasureInspection {
            pose: ArmMeasurePose::ForwardReach,
            ..live
        };
        assert_eq!(build_arms_body(Some(forward), 44).unwrap().game.len(), 3);

        // Bent elbows emits vertical upper + horizontal forearm L-guides on both sides without diagonal reach tape.
        let bent = ArmMeasureInspection {
            pose: ArmMeasurePose::BentElbows,
            ..live
        };
        let bent_frame = build_arms_body(Some(bent), 45).unwrap();
        assert_eq!(bent_frame.game.len(), 4);
        assert_eq!(bent_frame.tape_mm, None);

        let crossed = ArmMeasureInspection {
            ready: false,
            issue: Some(ArmMeasureIssue::Crossed),
            ..live
        };
        assert_eq!(
            build_arms_body(Some(crossed), 43).unwrap().probe_status,
            ProbeStatus::Error
        );
    }

    #[test]
    fn arm_session_progresses_three_steps_and_undoes_without_losing_step_one() {
        let props = SkeletonProportions::DEFAULT;
        let now = Instant::now();
        let mut arms = ArmSession::new(ProfileEpoch(1), 0, None);
        assert_eq!(arms.step, ArmStep::TPose);

        // Step 1: T-pose capture immediately yields an applicable evaluation and advances to Forward.
        arms.start_sampling(now);
        arms.sampling.as_mut().unwrap().samples.push(ArmPoseSample {
            x_outward_m: 0.78,
            y_rel_m: -props.shoulders_distance,
            z_rel_m: 0.0,
            reach_m: 0.60,
        });
        arms.finish_sampling(&props);
        let step1 = arms.evaluation.unwrap().unwrap();
        assert!(!step1.shoulders_measured);
        assert_eq!(arms.step, ArmStep::Forward);

        // Step 2: Forward reach resolves wider shoulders and advances to Bent.
        arms.start_sampling(now);
        arms.sampling.as_mut().unwrap().samples.push(ArmPoseSample {
            x_outward_m: 0.21,
            y_rel_m: -props.shoulders_distance,
            z_rel_m: -0.57,
            reach_m: 0.57,
        });
        arms.finish_sampling(&props);
        let step2 = arms.evaluation.unwrap().unwrap();
        assert!(step2.shoulders_measured);
        assert!((step2.shoulders_width_metres - 0.42).abs() < 0.005);
        assert!((step2.total_arm_metres - 0.57).abs() < 0.005);
        assert_eq!(arms.step, ArmStep::Bent);

        // Step 3: Bent elbows refines upper/lower split while conserving total arm length.
        arms.start_sampling(now);
        arms.sampling.as_mut().unwrap().samples.push(ArmPoseSample {
            x_outward_m: 0.21,
            y_rel_m: -props.shoulders_distance - 0.30,
            z_rel_m: -0.27,
            reach_m: 0.40,
        });
        arms.finish_sampling(&props);
        let step3 = arms.evaluation.unwrap().unwrap();
        assert!(step3.ratio_measured);
        assert!((step3.upper_arm_metres - 0.30).abs() < 0.005);
        assert!((step3.lower_arm_metres - 0.27).abs() < 0.005);

        // Undo removes Step 3 first while preserving Step 2 + Step 1.
        arms.undo_last(&props);
        assert!(arms.bent.is_empty());
        assert!(!arms.forward.is_empty());
        assert_eq!(arms.step, ArmStep::Bent);
        assert!(arms.evaluation.unwrap().unwrap().shoulders_measured);
        assert!(!arms.evaluation.unwrap().unwrap().ratio_measured);
    }

    #[test]
    fn leg_session_toggles_room_floor_and_advances_steps_cleanly() {
        let mut leg = LegSession::new(ProfileEpoch(1), 3000, false, None);
        assert_eq!(leg.step, LegStep::Floor);
        leg.toggle_room_floor();
        assert!(leg.use_room_floor);
        assert_eq!(leg.step, LegStep::Knee);
        leg.toggle_room_floor();
        assert!(!leg.use_room_floor);
        assert_eq!(leg.step, LegStep::Floor);
    }

    #[test]
    fn assistant_panel_applies_placement_input_hint_and_error_keys() {
        let placement = Placement {
            distance_cm: 180,
            height_cm: -10,
            width_percent: 115,
            opacity_percent: 85,
            pinned: true,
        };
        let mut arms = ArmSession::new(ProfileEpoch(1), 0, None);
        assert_eq!(arms.delay_ms, 0);
        arms.error_code = Some("save_failed");
        let panel = build_arms_panel(&arms, "en", placement, Instant::now(), None);
        assert_eq!(panel.placement, placement);
        assert!(!panel.input_hint.is_empty());
        assert!(
            panel
                .prompt
                .detail
                .contains(&t("en", "calibration-proportions-save_error"))
        );

        let mut leg = LegSession::new(ProfileEpoch(1), 0, false, None);
        assert_eq!(leg.delay_ms, 0);
        leg.error_code = Some("invalid_orientation");
        let leg_panel = build_leg_panel(&leg, "en", placement, Instant::now(), None);
        assert_eq!(leg_panel.placement, placement);
        assert!(!leg_panel.input_hint.is_empty());
        assert!(
            leg_panel
                .prompt
                .detail
                .contains(&t("en", "calibration-quick_measure-error_orientation"))
        );
    }

    #[test]
    fn suspend_for_app_cancels_in_flight_timers_and_close_respects_owner_kind() {
        let now = Instant::now();
        let mut assistant = MeasurementAssistant {
            mode: Some(Mode::Arms(ArmSession::new(ProfileEpoch(1), 3000, None))),
            owner_token: 2,
            vr_enabled: true,
            revision: 1,
            sample_id: 0,
            state: "ready",
        };
        if let Some(Mode::Arms(arms)) = &mut assistant.mode {
            arms.countdown_deadline = Some(now + Duration::from_secs(2));
        }
        assistant.suspend_for_app();
        assert_eq!(assistant.state, "busy");
        assert_eq!(assistant.revision, 2);
        if let Some(Mode::Arms(arms)) = &assistant.mode {
            assert!(arms.countdown_deadline.is_none());
            assert!(arms.sampling.is_none());
        }

        // Stale same-kind (old token=1) or sibling-kind closes must not close active owner token=2.
        for (stale_token, stale_kind) in [(Some(1u64), Some("arms")), (Some(2u64), Some("leg"))] {
            let matches_token = stale_token
                .is_none_or(|t| assistant.owner_token == 0 || t == assistant.owner_token);
            let matches_owner = matches_token
                && matches!(
                    (stale_kind, &assistant.mode),
                    (None, _)
                        | (Some("leg"), Some(Mode::Leg(_)))
                        | (Some("arms"), Some(Mode::Arms(_)))
                );
            assert!(!matches_owner);
        }
        assert!(assistant.active_vr());
    }
}
