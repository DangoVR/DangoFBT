use dangofbt_domain::{Angle, BONE_COUNT, Bone, BoneSpace, PoseTime, Vector};

use super::{
    Displacement, LEGS, LocalRotation, Orientation, Position, SkeletonOptions, remap,
    scale_rotation, twist_about,
};

const PREDICTION_CARRYOVER_TIME_SECS: f32 = 0.025;
const MAX_PREDICTION_CARRYOVER_RATIO: f32 = 0.5;
const MIN_PREDICTION_DT_SECS: f32 = 0.004;
const MAX_PREDICTION_ANGLE_RAD: f32 = 25.0_f32.to_radians();
const PREDICTION_RETRACT_GRACE_SECS: f32 = 0.020;
const PREDICTION_RETRACT_WINDOW_SECS: f32 = 0.120;
const MAX_INTERPOLATION_INTERVAL_SECS: f32 = 0.25;
const ADAPTIVE_SMOOTHING_VEL_TAU_SECS: f32 = 0.05;
const ADAPTIVE_SMOOTHING_SPEED_GAIN: f32 = 0.4;
const HEAD_SSW_TELEPORT_DIST_M: f32 = 0.060;
const HEAD_SSW_MAX_GAP_SECS: f32 = 0.120;
const HEAD_SSW_ACTIVITY_TAU_SECS: f32 = 0.80;
const HEAD_SSW_STAIR_ACTIVITY_BUMP: f32 = 0.70;
const HEAD_SSW_GLITCH_SETTLE_RES_M: f32 = 0.0008;
const HEAD_SSW_GLITCH_SETTLE_TAU_SECS: f32 = 0.015;
const HEAD_SSW_GLITCH_ACTIVE_TAU_SECS: f32 = 0.075;
const HEAD_SSW_MAX_GLITCH_VEL_MPS: f32 = 0.85;
const HEAD_SSW_HUBER_RES_M: f32 = 0.010;
const HEAD_SSW_MAX_SPEED_MPS: f32 = 3.0;

/// Transient critically-damped trend-residual position filter for `Bone::Head`.
///
/// Attenuates periodic SSW/ASW 40-60 Hz optical staircase steps and post-rewind
/// relock impulses with zero steady-state velocity lag, while passing clean
/// non-staircase streams through untouched. Omitted from DANGO checkpoints so
/// recordings recompute it cleanly from raw samples.
#[derive(Debug, Clone, Copy)]
struct HeadSswFilter {
    initialized: bool,
    x: Position,
    v: Displacement,
    last_raw: Position,
    last_raw_v: Option<Displacement>,
    last_sample_at: Option<PoseTime>,
    last_settle_at: Option<PoseTime>,
    dt_ema: f32,
    ssw_activity: f32,
    glitch_hold: f32,
}

impl Default for HeadSswFilter {
    fn default() -> Self {
        Self {
            initialized: false,
            x: Position::ORIGIN,
            v: Vector::ZERO,
            last_raw: Position::ORIGIN,
            last_raw_v: None,
            last_sample_at: None,
            last_settle_at: None,
            dt_ema: 0.0,
            ssw_activity: 0.0,
            glitch_hold: 0.0,
        }
    }
}

impl bincode::Encode for HeadSswFilter {
    fn encode<E: bincode::enc::Encoder>(
        &self,
        _encoder: &mut E,
    ) -> Result<(), bincode::error::EncodeError> {
        Ok(())
    }
}

impl<C> bincode::Decode<C> for HeadSswFilter {
    fn decode<D: bincode::de::Decoder<Context = C>>(
        _decoder: &mut D,
    ) -> Result<Self, bincode::error::DecodeError> {
        Ok(Self::default())
    }
}

bincode::impl_borrow_decode!(HeadSswFilter);

impl HeadSswFilter {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn needs_settle(&self) -> bool {
        let weight = self.ssw_activity.max(self.glitch_hold);
        self.initialized
            && weight > 1e-4
            && ((self.x - self.last_raw).length_sq() > 1e-10
                || self.v.length_sq() > 1e-8
                || self.glitch_hold > 1e-4)
    }

    /// Advances an active SSW/glitch residual toward `last_raw` when upstream deduplicates
    /// repeated static head poses, without disturbing `last_sample_at` or `last_raw_v`.
    fn settle(&mut self, at: PoseTime, smoothing_strength: f32) -> Option<Position> {
        if !self.needs_settle() {
            return None;
        }
        let prev_at = self.last_settle_at.or(self.last_sample_at)?;
        let dt = at.0.checked_since(prev_at.0)?.as_secs_f32();
        if dt <= 1e-6 || dt > HEAD_SSW_MAX_GAP_SECS {
            return None;
        }
        self.last_settle_at = Some(at);
        self.advance_state(
            dt,
            self.last_raw,
            false,
            false,
            Vector::ZERO,
            0.0,
            smoothing_strength,
        );
        Some(self.x)
    }

    /// Filters a raw head world position and returns `(filtered_position, teleport_snapped)`.
    fn step(&mut self, at: PoseTime, z: Position, smoothing_strength: f32) -> (Position, bool) {
        let Some(prev_sample_at) = self.last_sample_at.filter(|_| self.initialized) else {
            self.reseed(at, z);
            return (z, false);
        };
        let Some(sample_dt_dur) = at.0.checked_since(prev_sample_at.0) else {
            self.reseed(at, z);
            return (z, false);
        };
        let sample_dt = sample_dt_dur.as_secs_f32();
        if sample_dt > HEAD_SSW_MAX_GAP_SECS {
            self.reseed(at, z);
            return (z, false);
        }
        let raw_delta = z - self.last_raw;
        let raw_step = raw_delta.length();
        if raw_step > HEAD_SSW_TELEPORT_DIST_M {
            self.reseed(at, z);
            return (z, sample_dt <= 0.025);
        }
        if sample_dt <= 1e-6 {
            return (self.x, false);
        }

        if self.dt_ema <= 0.0 {
            self.dt_ema = sample_dt;
        } else {
            let a_dt = 1.0 - (-sample_dt / 0.10).exp();
            self.dt_ema += (sample_dt - self.dt_ema) * a_dt;
        }

        let eff_dt = sample_dt.max(self.dt_ema * 0.75).max(0.001);
        let v_raw = raw_delta.scale(eff_dt.recip());
        let v_raw_len = v_raw.length();
        let (is_relock, is_stair) = if let Some(prev_v) = self.last_raw_v {
            let dv = (v_raw - prev_v).length();
            let impulse = dv * eff_dt;
            let prev_v_len = prev_v.length();
            let accel_or_reverse = v_raw_len > prev_v_len + 0.35 || v_raw.dot(prev_v) < 0.0;
            let relock = sample_dt <= 0.080 && raw_step > 0.0025 && dv > 1.2 && v_raw_len > 1.5;
            let stair = self.dt_ema <= 0.0085
                && sample_dt <= 0.010
                && raw_step > 0.0008
                && impulse > 0.0008
                && dv > 0.35
                && accel_or_reverse;
            (relock, stair)
        } else {
            (false, false)
        };

        let integrate_dt = self
            .last_settle_at
            .map_or(sample_dt, |settled_at| {
                at.0.checked_since(settled_at.0)
                    .map_or(0.0, |dur| dur.as_secs_f32())
            })
            .min(sample_dt);
        self.last_raw = z;
        self.last_raw_v = Some(v_raw);
        self.last_sample_at = Some(at);
        self.last_settle_at = None;

        self.advance_state(
            integrate_dt.max(0.001),
            z,
            is_relock,
            is_stair,
            v_raw,
            v_raw_len,
            smoothing_strength,
        );
        (self.x, false)
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "shared critically-damped state update for sample and static-settle steps"
    )]
    fn advance_state(
        &mut self,
        dt: f32,
        z: Position,
        is_relock: bool,
        is_stair: bool,
        v_raw: Displacement,
        v_raw_len: f32,
        smoothing_strength: f32,
    ) {
        self.ssw_activity *= (-dt / HEAD_SSW_ACTIVITY_TAU_SECS).exp();
        if is_relock {
            self.ssw_activity = 1.0;
            self.glitch_hold = 1.0;
        } else if is_stair {
            self.ssw_activity = (self.ssw_activity + HEAD_SSW_STAIR_ACTIVITY_BUMP).min(1.0);
        }

        let pred = self.x + self.v.scale(dt);
        let res = z - pred;
        let res_len = res.length();

        if !is_relock && self.glitch_hold > 0.0 {
            let hold_tau = if res_len < HEAD_SSW_GLITCH_SETTLE_RES_M {
                HEAD_SSW_GLITCH_SETTLE_TAU_SECS
            } else {
                HEAD_SSW_GLITCH_ACTIVE_TAU_SECS
            };
            self.glitch_hold *= (-dt / hold_tau).exp();
            if self.glitch_hold < 1e-4 {
                self.glitch_hold = 0.0;
            }
        }

        let weight = self.ssw_activity.max(self.glitch_hold).clamp(0.0, 1.0);
        if weight <= 1e-4 {
            self.x = z;
            let v_clamped = if v_raw_len > HEAD_SSW_MAX_SPEED_MPS {
                v_raw.scale(HEAD_SSW_MAX_SPEED_MPS / v_raw_len)
            } else {
                v_raw
            };
            let a_v = 1.0 - (-dt / 0.015).exp();
            self.v = self.v + (v_clamped - self.v).scale(a_v);
            return;
        }

        let wn_ssw = remap(smoothing_strength, 0.0, 0.40, 64.0, 44.0).clamp(40.0, 68.0);
        let tau_pos = weight / (2.0 * wn_ssw);
        let alpha_p = if tau_pos < 1e-5 {
            1.0
        } else {
            1.0 - (-dt / tau_pos).exp()
        };
        let wn_eff = (0.5 / tau_pos.max(1e-4)).min(0.5 / dt);
        let beta_v = (wn_eff * wn_eff * dt).min(0.5 / dt);

        let mut corr = res.scale(alpha_p);
        let mut pull_clamped = false;
        if self.glitch_hold > 0.05 {
            let max_pull = HEAD_SSW_MAX_GLITCH_VEL_MPS * dt;
            let corr_len = corr.length();
            if corr_len > max_pull {
                corr = corr.scale(max_pull / corr_len);
                pull_clamped = true;
            }
        }

        if !pull_clamped {
            let v_res = if res_len > HEAD_SSW_HUBER_RES_M {
                res.scale(HEAD_SSW_HUBER_RES_M / res_len)
            } else {
                res
            };
            let v_gain = 1.0 - 0.85 * self.glitch_hold;
            self.v = self.v + v_res.scale(beta_v * v_gain);
            let spd = self.v.length();
            if spd > HEAD_SSW_MAX_SPEED_MPS {
                self.v = self.v.scale(HEAD_SSW_MAX_SPEED_MPS / spd);
            }
        }

        self.x = pred + corr;
    }

    fn reseed(&mut self, at: PoseTime, z: Position) {
        self.initialized = true;
        self.x = z;
        self.v = Vector::ZERO;
        self.last_raw = z;
        self.last_raw_v = None;
        self.last_sample_at = Some(at);
        self.last_settle_at = None;
        self.dt_ema = 0.0;
        self.ssw_activity = 0.0;
        self.glitch_hold = 0.0;
    }
}

#[derive(Debug, Clone, Copy, bincode::Encode, bincode::Decode)]
pub(super) struct InputSample {
    pub(super) rotation: Orientation,
    pub(super) rotation_active: bool,
    pub(super) acceleration: Displacement,
    pub(super) acceleration_active: bool,
    pub(super) position: Option<Position>,
}

impl Default for InputSample {
    fn default() -> Self {
        Self {
            rotation: Orientation::IDENTITY,
            rotation_active: false,
            acceleration: Vector::ZERO,
            acceleration_active: false,
            position: None,
        }
    }
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
struct Filter {
    source_at: PoseTime,
    start_at: PoseTime,
    initial_lead: f32,
    from: Option<InputSample>,
    target: InputSample,
    running: InputSample,
    rot_source_at: Option<PoseTime>,
    rot_start_at: PoseTime,
    rot_initial_lead: f32,
    rot_from: Option<Orientation>,
    rot_target: Orientation,
    predicted: Orientation,
    rot_interval: f32,
    rot_remaining: f32,
    rot_angular_speed: f32,
    interval: f32,
    remaining: f32,
}

impl Filter {
    fn effective_smoothing_lag(&self, options: &SkeletonOptions) -> f32 {
        let base = options.smoothing_strength * 0.05;
        if options.adaptive_smoothing && base > 0.0 {
            base / (1.0 + ADAPTIVE_SMOOTHING_SPEED_GAIN * self.rot_angular_speed)
        } else {
            base
        }
    }

    fn remaining_lead_scale(&self, at: PoseTime, options: &SkeletonOptions) -> f32 {
        let rot_elapsed =
            at.0.checked_since(self.rot_start_at.0)
                .map_or(self.rot_initial_lead, |dt| {
                    dt.as_secs_f32() + self.rot_initial_lead
                });
        let rot_interval = self.rot_interval + self.effective_smoothing_lag(options);
        if rot_interval > 0.0 && rot_elapsed < rot_interval {
            return 1.0;
        }
        let overdue = (rot_elapsed - rot_interval).max(0.0);
        if overdue <= PREDICTION_RETRACT_GRACE_SECS {
            1.0
        } else {
            (1.0 - (overdue - PREDICTION_RETRACT_GRACE_SECS) / PREDICTION_RETRACT_WINDOW_SECS)
                .clamp(0.0, 1.0)
        }
    }
}

#[derive(Debug, Default, Clone, bincode::Encode, bincode::Decode)]
pub(super) struct Input {
    source: InputSample,
    sample_time: Option<PoseTime>,
    rotation_time: Option<PoseTime>,
    dirty: bool,
    rotation_dirty: bool,
    filter: Option<Filter>,
    head_ssw: HeadSswFilter,
}

impl Input {
    pub(super) fn set_rotation(&mut self, at: PoseTime, rotation: Orientation) {
        self.source.rotation = rotation;
        self.source.rotation_active = true;
        self.rotation_time = Some(at);
        self.rotation_dirty = true;
        self.set_time(at);
    }

    /// Applies an in-place calibration/heading correction without creating a synthetic sample
    /// timestamp or angular-velocity spike in the prediction filter.
    pub(super) fn adjust_rotation_calibration(&mut self, rotation: Orientation) {
        if !self.source.rotation_active {
            return;
        }
        let delta = rotation * self.source.rotation.inverse();
        self.source.rotation = rotation;
        if let Some(filter) = &mut self.filter {
            if self.rotation_dirty {
                filter.target.rotation = delta * filter.target.rotation;
                filter.rot_target = delta * filter.rot_target;
            } else {
                filter.target.rotation = rotation;
                filter.rot_target = rotation;
            }
            filter.running.rotation = delta * filter.running.rotation;
            filter.predicted = delta * filter.predicted;
            if let Some(rot_from) = &mut filter.rot_from {
                *rot_from = delta * *rot_from;
            }
            if let Some(from) = &mut filter.from {
                from.rotation = delta * from.rotation;
            }
        }
    }

    pub(super) fn set_time(&mut self, at: PoseTime) {
        self.sample_time = Some(at);
        self.dirty = true;
    }

    pub(super) fn set_position(&mut self, position: Position) {
        self.source.position = Some(position);
        self.dirty = true;
    }

    pub(super) fn clear_position(&mut self) {
        self.source.position = None;
        self.dirty = true;
        self.head_ssw.reset();
        if let Some(filter) = &mut self.filter {
            filter.target.position = None;
            filter.running.position = None;
            if let Some(from) = &mut filter.from {
                from.position = None;
            }
            if !self.source.rotation_active && !self.source.acceleration_active {
                self.filter = None;
            }
        }
    }

    pub(super) fn set_acceleration(&mut self, acceleration: Displacement) {
        self.source.acceleration = acceleration;
        self.source.acceleration_active = true;
        self.dirty = true;
    }

    pub(super) fn is_active(&self) -> (bool, bool) {
        (self.source.rotation_active, self.source.position.is_some())
    }

    pub(super) fn position(&self) -> Option<Position> {
        self.source.position
    }

    pub(super) fn active_rotation(&self) -> Option<Orientation> {
        self.source.rotation_active.then_some(self.source.rotation)
    }

    /// Returns the latest un-leaded sample (zero input prediction lead) for fallback kinematics.
    pub(super) fn unpredicted_sample(&self, seed: Orientation) -> InputSample {
        let mut out = self.source;
        if !out.rotation_active {
            out.rotation = seed;
        }
        out
    }

    pub(super) fn reset_filter(&mut self) {
        self.filter = None;
        self.head_ssw.reset();
    }

    pub(super) fn resample(
        &mut self,
        at: PoseTime,
        frame_dt: f32,
        bone: Bone,
        seed: Orientation,
        options: &SkeletonOptions,
    ) -> InputSample {
        if !self.source.rotation_active
            && !self.source.acceleration_active
            && self.source.position.is_none()
        {
            return InputSample {
                rotation: seed,
                ..self.source
            };
        }
        let refreshed = self.dirty || self.rotation_dirty || self.filter.is_none();
        if refreshed {
            let source_at = self.sample_time.take().unwrap_or(at);
            let mut target = InputSample {
                rotation: if self.source.rotation_active {
                    self.source.rotation
                } else {
                    seed
                },
                ..self.source
            };
            let mut head_snapped = false;
            if bone == Bone::Head {
                if options.smoothing_strength > 0.0
                    && let Some(raw_pos) = target.position
                {
                    let (filtered, snapped) =
                        self.head_ssw
                            .step(source_at, raw_pos, options.smoothing_strength);
                    target.position = Some(filtered);
                    head_snapped = snapped;
                } else {
                    self.head_ssw.reset();
                }
            }
            let previous = self.filter.as_ref();
            let pose_dt = previous
                .and_then(|p| source_at.0.checked_since(p.source_at.0))
                .map_or(0.0, |dt| dt.as_secs_f32());
            let carryover = remap(options.smoothing_strength, 0.0, 1.0, 0.6, 0.92);
            let interval = if head_snapped {
                0.0
            } else {
                (pose_dt.min(MAX_INTERPOLATION_INTERVAL_SECS)
                    + previous.map_or(0.0, |p| p.remaining.min(0.9) * carryover))
                .max(0.0)
            };
            let prediction =
                options.prediction_strength * 0.03 * if is_fast_arm(bone) { 1.4 } else { 1.0 };

            let (
                rot_source_at,
                rot_start_at,
                rot_initial_lead,
                rot_from,
                rot_target,
                predicted,
                rot_interval,
                rot_remaining,
                rot_angular_speed,
            ) = if let Some(prev) = previous.filter(|_| !self.rotation_dirty) {
                let pending_rot = self.rotation_time.take();
                let _ = pending_rot;
                (
                    prev.rot_source_at,
                    prev.rot_start_at,
                    prev.rot_initial_lead,
                    prev.rot_from,
                    if target.rotation_active {
                        prev.rot_target
                    } else {
                        seed
                    },
                    if target.rotation_active {
                        prev.predicted
                    } else {
                        seed
                    },
                    prev.rot_interval,
                    prev.rot_remaining,
                    prev.rot_angular_speed,
                )
            } else {
                let rot_source_at = if target.rotation_active {
                    Some(self.rotation_time.take().unwrap_or(source_at))
                } else {
                    self.rotation_time = None;
                    None
                };
                let rot_dt = previous
                    .and_then(|p| p.rot_source_at)
                    .zip(rot_source_at)
                    .and_then(|(prev_t, cur_t)| cur_t.0.checked_since(prev_t.0))
                    .map_or(0.0, |dt| dt.as_secs_f32());
                let rot_interval = (rot_dt.min(MAX_INTERPOLATION_INTERVAL_SECS)
                    + previous.map_or(0.0, |p| p.rot_remaining.min(0.9) * carryover))
                .max(0.0);
                let rot_angular_speed = if let Some(prev) =
                    previous.filter(|p| p.rot_source_at.is_some() && target.rotation_active)
                {
                    if rot_dt > 0.0 && rot_dt <= MAX_INTERPOLATION_INTERVAL_SECS {
                        let inst_speed = prev.rot_target.angle_between(target.rotation)
                            / rot_dt.max(MIN_PREDICTION_DT_SECS);
                        let alpha = (rot_dt / ADAPTIVE_SMOOTHING_VEL_TAU_SECS).min(1.0);
                        prev.rot_angular_speed + (inst_speed - prev.rot_angular_speed) * alpha
                    } else {
                        0.0
                    }
                } else {
                    0.0
                };
                let predicted = if let Some(prev) = previous.filter(|p| {
                    p.rot_source_at.is_some() && prediction > 0.0 && target.rotation_active
                }) {
                    let previous_delta = prev.rot_target.inverse() * prev.predicted;
                    let base_carryover = if rot_dt > 0.0 {
                        (PREDICTION_CARRYOVER_TIME_SECS / rot_dt)
                            .min(MAX_PREDICTION_CARRYOVER_RATIO)
                    } else {
                        MAX_PREDICTION_CARRYOVER_RATIO
                    };
                    let lead_scale = prev.remaining_lead_scale(at, options);
                    let carryover_ratio = base_carryover * lead_scale;
                    let target_delta = prev.rot_target.inverse() * target.rotation;
                    let extrapolated = if rot_dt > 0.0 {
                        // Sustained >105 Hz streams (e.g. 200 Hz SlimeNRF HID) have less
                        // interpolation lag and 2x higher finite-difference noise than 100 Hz;
                        // floor their differentiation window smoothly up to 8 ms without
                        // mistaking a single jittered 100 Hz timestamp for a high-rate stream.
                        let arrival_dt =
                            at.0.checked_since(prev.rot_start_at.0)
                                .map_or(rot_dt, |dt| dt.as_secs_f32());
                        let stream_dt = rot_dt.max(arrival_dt);
                        let pred_dt_floor =
                            remap(stream_dt, 0.0065, 0.0095, 0.008, MIN_PREDICTION_DT_SECS);
                        let effective_dt = rot_dt.max(pred_dt_floor);
                        extrapolate_bounded(
                            target_delta,
                            prediction / effective_dt,
                            MAX_PREDICTION_ANGLE_RAD,
                        )
                    } else {
                        super::LocalRotation::IDENTITY
                    };
                    let delta = super::kinematics::limit_angle(
                        extrapolate_bounded(
                            previous_delta,
                            carryover_ratio,
                            MAX_PREDICTION_ANGLE_RAD,
                        ) * extrapolated,
                        MAX_PREDICTION_ANGLE_RAD,
                    );
                    target.rotation * delta
                } else {
                    target.rotation
                };
                (
                    rot_source_at,
                    at,
                    frame_dt.max(0.0),
                    previous
                        .filter(|p| p.rot_source_at.is_some())
                        .map(|p| p.running.rotation),
                    target.rotation,
                    predicted,
                    rot_interval,
                    0.0,
                    rot_angular_speed,
                )
            };

            self.filter = Some(Filter {
                source_at,
                start_at: at,
                initial_lead: frame_dt.max(0.0),
                from: previous.map(|p| p.running),
                target,
                running: target,
                rot_source_at,
                rot_start_at,
                rot_initial_lead,
                rot_from,
                rot_target,
                predicted,
                rot_interval,
                rot_remaining,
                rot_angular_speed,
                interval,
                remaining: 0.0,
            });
            self.dirty = false;
            self.rotation_dirty = false;
        }
        let Some(filter) = &mut self.filter else {
            return self.source;
        };
        let elapsed =
            at.0.checked_since(filter.start_at.0)
                .map_or(filter.initial_lead, |dt| {
                    dt.as_secs_f32() + filter.initial_lead
                });
        // When upstream deduplicates repeated static head poses, keep stepping the
        // transient SSW filter after the current upsample interval finishes so any
        // active glitch residual converges instead of stalling mid-slew.
        if !refreshed
            && bone == Bone::Head
            && options.smoothing_strength > 0.0
            && elapsed >= filter.interval
            && let Some(filtered) = self.head_ssw.settle(at, options.smoothing_strength)
        {
            filter.target.position = Some(filtered);
        }
        let rot_elapsed =
            at.0.checked_since(filter.rot_start_at.0)
                .map_or(filter.rot_initial_lead, |dt| {
                    dt.as_secs_f32() + filter.rot_initial_lead
                });
        let upsample = if filter.interval > 0.0 {
            (elapsed / filter.interval).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let mut out = filter.target;
        if out.rotation_active {
            if let Some(rot_from) = filter.rot_from {
                let total_rot_interval =
                    filter.rot_interval + filter.effective_smoothing_lag(options);
                let frac = if total_rot_interval > 0.0 && rot_elapsed < total_rot_interval {
                    rot_elapsed / total_rot_interval
                } else {
                    1.0
                };
                out.rotation = if total_rot_interval > 0.0 && rot_elapsed < total_rot_interval {
                    rot_from.slerp(filter.predicted, frac)
                } else {
                    let overdue = (rot_elapsed - total_rot_interval).max(0.0);
                    if overdue <= PREDICTION_RETRACT_GRACE_SECS {
                        filter.predicted
                    } else {
                        let retract = ((overdue - PREDICTION_RETRACT_GRACE_SECS)
                            / PREDICTION_RETRACT_WINDOW_SECS)
                            .clamp(0.0, 1.0);
                        filter.predicted.slerp(filter.rot_target, retract)
                    }
                };
                filter.rot_remaining = (filter.rot_interval - rot_elapsed).max(0.0);
            } else {
                out.rotation = filter.rot_target;
                filter.rot_remaining = 0.0;
            }
        }
        if let Some(from) = filter.from {
            if out.acceleration_active {
                out.acceleration = from.acceleration.lerp(out.acceleration, upsample);
            }
            if let Some((previous, target)) = from.position.zip(out.position) {
                out.position = Some(previous.lerp(target, upsample));
            }
            filter.remaining = (filter.interval - elapsed).max(0.0);
        } else {
            filter.remaining = 0.0;
        }
        filter.running = out;
        out
    }
}

fn extrapolate_bounded(
    delta: super::LocalRotation,
    factor: f32,
    max_angle: f32,
) -> super::LocalRotation {
    let [x, y, z, w] = canonicalize_local(delta).xyzw();
    if w == 0.0 {
        return super::LocalRotation::IDENTITY;
    }
    let sin_half = (x * x + y * y + z * z).sqrt();
    if sin_half <= 1e-6 || factor <= 0.0 {
        return super::LocalRotation::IDENTITY;
    }
    let half_angle = sin_half.atan2(w);
    let angle = (2.0 * half_angle * factor).clamp(-max_angle, max_angle);
    super::LocalRotation::from_axis_angle(
        Vector::new(x / sin_half, y / sin_half, z / sin_half),
        angle,
    )
}

fn is_fast_arm(bone: Bone) -> bool {
    use Bone::*;
    matches!(
        bone,
        LeftShoulder | RightShoulder | LeftUpperArm | RightUpperArm | LeftLowerArm | RightLowerArm
    )
}

pub(super) fn impute(
    inputs: &mut [InputSample; BONE_COUNT],
    options: &SkeletonOptions,
    seated: SeatedWeights,
) -> f32 {
    let lying = super::lying_weight(inputs);
    fallback(inputs);
    impute_spine(inputs, options, lying, seated.torso);
    impute_neck(inputs);
    super::kinematics::ease_extended_knees(inputs, options, lying, seated.legs);
    super::kinematics::ease_seated_rise(inputs, seated.pitch);
    apply_knee_alignment_compensation(inputs, options);
    for (bone, source) in [
        (Bone::Head, Bone::Neck),
        (Bone::LeftFoot, Bone::LeftLowerLeg),
        (Bone::RightFoot, Bone::RightLowerLeg),
    ] {
        inherit(inputs, bone, source);
    }
    impute_arms(inputs);
    for hand in [Bone::LeftHand, Bone::RightHand] {
        super::fingers::impute_hand_fingers(inputs, hand);
    }
    impute_toes(inputs);
    if options.enforce_constraints {
        super::kinematics::constrain_observations(inputs, options.constraint_mode);
    }
    lying
}

/// Imputes only `Head` and `Neck` against an already-solved frozen body (`UpperChest..`)
/// while tracking is paused, preventing live chest or lower-body motion from dragging `Neck`.
pub(super) fn impute_paused_head_neck(
    inputs: &mut [InputSample; BONE_COUNT],
    options: &SkeletonOptions,
) {
    use super::SPINE;
    let mut active_rotation = [None; 2];
    let mut active_acceleration = [None; 2];
    for bone in [Bone::Head, Bone::Neck] {
        let index = bone.index();
        let parent_rotation = bone.parent().and_then(|p| active_rotation[p.index()]);
        let parent_acceleration = bone.parent().and_then(|p| active_acceleration[p.index()]);
        let child_fallbacks = &SPINE[index + 1..];
        active_rotation[index] = if inputs[index].rotation_active {
            Some(bone)
        } else {
            if let Some(source) = parent_rotation.or_else(|| {
                child_fallbacks
                    .iter()
                    .copied()
                    .find(|p| inputs[p.index()].rotation_active)
            }) {
                inputs[index].rotation =
                    inputs[source.index()].rotation.euler_heading().into_space();
            }
            parent_rotation
        };
        active_acceleration[index] = if inputs[index].acceleration_active {
            Some(bone)
        } else {
            if let Some(source) = parent_acceleration.or_else(|| {
                child_fallbacks
                    .iter()
                    .copied()
                    .find(|p| inputs[p.index()].acceleration_active)
            }) {
                inputs[index].acceleration = inputs[source.index()].acceleration;
            }
            parent_acceleration
        };
    }
    impute_neck(inputs);
    inherit(inputs, Bone::Head, Bone::Neck);
    if options.enforce_constraints {
        super::kinematics::constrain_head_neck_observations(inputs, options.constraint_mode);
    }
}

/// Upper-body imputation for fallback pure-IMU arm kinematics (skips legs, toes, and fingers).
pub(super) fn impute_fallback_upper_body(
    inputs: &mut [InputSample; BONE_COUNT],
    options: &SkeletonOptions,
    seated_torso: f32,
) {
    let lying = super::lying_weight(inputs);
    fallback(inputs);
    impute_spine(inputs, options, lying, seated_torso);
    impute_neck(inputs);
    inherit(inputs, Bone::Head, Bone::Neck);
    impute_arms(inputs);
    if options.enforce_constraints {
        super::kinematics::constrain_upper_body_observations(inputs, options.constraint_mode);
    }
}

fn knee_alignment_delta_deg(
    upper_rot: super::Orientation,
    lower_rot: super::Orientation,
    standing_deg: f32,
    bent_deg: f32,
) -> f32 {
    let local = upper_rot.inverse() * lower_rot;
    let (swing_xz, _) = local.swing_twist_y();
    let flex = twist_about(swing_xz, Vector::X);
    let [x, y, z, w] = flex.xyzw();
    let flex_rad = 2.0 * Vector::<BoneSpace>::new(x, y, z).dot(Vector::X).atan2(w);
    let angle = Angle::from_radians(flex_rad);
    let t = (-angle.radians().to_degrees()).clamp(0.0, 90.0) / 90.0;
    let blend = t * t * (3.0 - 2.0 * t);
    standing_deg + (bent_deg - standing_deg) * blend
}

/// Compensates systematic varus/valgus lower-leg alignment offset on active shins before foot
/// inheritance and joint constraint enforcement so both live solving and AutoBone share the same
/// compensated neutral frame.
fn apply_knee_alignment_compensation(
    inputs: &mut [InputSample; BONE_COUNT],
    options: &SkeletonOptions,
) {
    for (side_idx, [upper, lower, _]) in LEGS.into_iter().enumerate() {
        let standing = options.knee_valgus_standing_deg[side_idx];
        let bent = options.knee_valgus_bent_deg[side_idx];
        if !inputs[lower.index()].rotation_active || (standing == 0.0 && bent == 0.0) {
            continue;
        }
        let upper_rot = inputs[upper.index()].rotation;
        let lower_rot = inputs[lower.index()].rotation;
        let delta_deg = knee_alignment_delta_deg(upper_rot, lower_rot, standing, bent);
        if !delta_deg.is_finite() || delta_deg == 0.0 {
            continue;
        }
        // Post-multiply in the shin-local frame (`+Z` tilts Left inward / Right outward) so both
        // standing and 90°-bent poses displace ankles laterally along the user's sagittal normal.
        let side_outward = if side_idx == 0 { -1.0 } else { 1.0 };
        inputs[lower.index()].rotation = lower_rot
            * LocalRotation::from_axis_angle(Vector::Z, side_outward * delta_deg.to_radians());
    }
}

fn inherit(inputs: &mut [InputSample; BONE_COUNT], bone: Bone, source: Bone) {
    let source = inputs[source.index()];
    let bone = &mut inputs[bone.index()];
    if !bone.rotation_active {
        bone.rotation = source.rotation;
    }
    if !bone.acceleration_active {
        bone.acceleration = source.acceleration;
    }
}

fn fallback(inputs: &mut [InputSample; BONE_COUNT]) {
    use super::SPINE;
    use Bone::*;
    let mut active_rotation = [None; BONE_COUNT];
    let mut active_acceleration = [None; BONE_COUNT];
    for bone in Bone::ALL {
        let index = bone.index();
        let parent_rotation = bone.parent().and_then(|p| active_rotation[p.index()]);
        let parent_acceleration = bone.parent().and_then(|p| active_acceleration[p.index()]);
        let child_fallbacks = match bone {
            Head | Neck | UpperChest | LowerChest | UpperWaist | LowerWaist => &SPINE[index + 1..],
            LeftUpperLeg => &LEGS[0][1..],
            RightUpperLeg => &LEGS[1][1..],
            LeftLowerLeg => &LEGS[0][2..],
            RightLowerLeg => &LEGS[1][2..],
            _ => &[],
        };
        active_rotation[index] = if inputs[index].rotation_active {
            Some(bone)
        } else {
            if let Some(source) = parent_rotation.or_else(|| {
                child_fallbacks
                    .iter()
                    .copied()
                    .find(|p| inputs[p.index()].rotation_active)
            }) {
                inputs[index].rotation =
                    inputs[source.index()].rotation.euler_heading().into_space();
            }
            parent_rotation
        };
        active_acceleration[index] = if inputs[index].acceleration_active {
            Some(bone)
        } else {
            if let Some(source) = parent_acceleration.or_else(|| {
                child_fallbacks
                    .iter()
                    .copied()
                    .find(|p| inputs[p.index()].acceleration_active)
            }) {
                inputs[index].acceleration = inputs[source.index()].acceleration;
            }
            parent_acceleration
        };
    }
}

#[derive(Clone, Copy)]
struct Reliability {
    forward: f32,
    side: Option<f32>,
    fraction: f32,
}

const fn r(forward: f32, side: f32, fraction: f32) -> Reliability {
    Reliability {
        forward,
        side: Some(side),
        fraction,
    }
}

const fn f(forward: f32) -> Reliability {
    Reliability {
        forward,
        side: None,
        fraction: 1.0,
    }
}

// Rows are the five imputed bones; columns are the same five references, then both thighs.
const SPINE_RELIABILITY: [[Reliability; 6]; 5] = [
    [
        r(-11.5, -20.0, 1.0),
        r(-6.0, -15.0, 0.0),
        r(1.5, 4.0, 0.44),
        r(2.0, 5.0, 0.4),
        r(4.0, 6.25, 0.4),
        r(4.0, 5.0, 1.0),
    ],
    [
        r(-18.0, 40.0, 1.0),
        f(30.0),
        r(1.5, 10.0, 0.44),
        r(2.0, 8.0, 0.4),
        r(4.0, 7.25, 0.4),
        r(4.0, 6.0, 1.0),
    ],
    [
        f(10.5),
        f(11.5),
        f(40.0),
        r(16.0, 18.0, 0.85),
        r(4.5, 13.5, 0.88),
        r(0.25, 12.0, 1.0),
    ],
    [
        f(6.0),
        f(6.75),
        f(25.0),
        f(38.0),
        r(5.25, 13.0, 0.88),
        r(1.75, 11.0, 1.0),
    ],
    [
        r(9.5, 9.0, 1.0),
        r(9.75, 9.25, 1.0),
        r(13.0, 20.0, 1.0),
        r(14.0, 30.0, 1.0),
        r(38.0, 60.0, 1.0),
        r(7.0, 17.0, 1.0),
    ],
];
const SPINE_BONES: [Bone; 5] = [
    Bone::UpperChest,
    Bone::LowerChest,
    Bone::UpperWaist,
    Bone::LowerWaist,
    Bone::Hip,
];

fn nearest_sources(
    indices: impl Iterator<Item = usize>,
    active: &[bool; 6],
    reliability: &[Reliability; 6],
    buffer: &mut [usize; 6],
) -> usize {
    let mut count = 0;
    let mut weight = 0.0;
    for index in indices.filter(|&i| active[i]) {
        buffer[count] = index;
        count += 1;
        weight += reliability[index].fraction;
        if weight >= 1.0 {
            break;
        }
    }
    count
}

fn weights<'a>(
    parts: &'a [usize],
    reliability: &'a [Reliability; 6],
) -> impl Iterator<Item = (usize, f32)> + 'a {
    let mut used = 0.0;
    parts.iter().enumerate().map(move |(i, &part)| {
        let ratio = if i + 1 == parts.len() {
            1.0 - used
        } else {
            reliability[part].fraction
        };
        used += ratio;
        (part, ratio)
    })
}

fn average_reliability(parts: &[usize], reliability: &[Reliability; 6]) -> (f32, Option<f32>) {
    let mut forward = 0.0;
    let mut side = None;
    for (part, weight) in weights(parts, reliability) {
        forward += reliability[part].forward * weight;
        if let Some(value) = reliability[part].side {
            *side.get_or_insert(0.0) += value * weight;
        }
    }
    (forward, side)
}

fn average_spine_rotation(
    parts: &[usize],
    reliability: &[Reliability; 6],
    rotations: &[Orientation; 5],
    thighs: [Orientation; 2],
    parent: Orientation,
) -> Orientation {
    let mut sum = [0.0; 4];
    let mut anchor = None;
    for (part, weight) in weights(parts, reliability).filter(|(_, weight)| *weight != 0.0) {
        let rotation = if part < rotations.len() {
            rotations[part]
        } else {
            average_thighs(thighs, parent)
        };
        let q = rotation.xyzw();
        let basis = *anchor.get_or_insert(q);
        let sign = if q.into_iter().zip(basis).map(|(a, b)| a * b).sum::<f32>() < 0.0 {
            -1.0
        } else {
            1.0
        };
        for (component, q) in sum.iter_mut().zip(q) {
            *component += q * weight * sign;
        }
    }
    Orientation::try_from_xyzw(sum).unwrap_or(Orientation::IDENTITY)
}

fn average_thighs([left, right]: [Orientation; 2], parent: Orientation) -> Orientation {
    let weight = |orientation| {
        let local = parent.inverse() * orientation;
        let roll = twist_about(local, Vector::Z);
        let rest = local * roll.inverse();
        3.0 + (roll.angle_between(super::LocalRotation::IDENTITY) * 16.0).powf(1.8)
            + rest.angle_between(super::LocalRotation::IDENTITY) * 10.0
    };
    let (l, r) = (weight(left), weight(right));
    let mean = left.nlerp(right, l / (l + r));
    // At 180° separation the shortest-arc mean flips by a half turn. Defer to the torso.
    let agreement = left
        .xyzw()
        .into_iter()
        .zip(right.xyzw())
        .map(|(a, b)| a * b)
        .sum::<f32>()
        .abs();
    if agreement >= 0.5 {
        mean
    } else {
        parent.nlerp(mean, smoothstep(0.0, 0.5, agreement))
    }
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Smoothly attenuates excess backward pitch of `UpperChest` past horizontal while supine so
/// residual `FullReset` standing-pitch bias does not bow the spine upward into a chest hump.
fn attenuate_supine_upper_chest_arch(inputs: &mut [InputSample; BONE_COUNT], lying: f32) {
    if lying <= 0.0 {
        return;
    }
    let head = inputs[Bone::Head.index()];
    let chest = inputs[Bone::UpperChest.index()];
    let hip = inputs[Bone::Hip.index()];
    if !head.rotation_active || !chest.rotation_active || !hip.rotation_active {
        return;
    }
    let head_fwd_y = -head.rotation.rotate_vector(Vector::Z).0[1];
    let chest_fwd_y = -chest.rotation.rotate_vector(Vector::Z).0[1];
    let hip_fwd_y = -hip.rotation.rotate_vector(Vector::Z).0[1];
    let supine = lying
        * smoothstep(0.65, 0.85, head_fwd_y)
        * smoothstep(0.65, 0.85, chest_fwd_y)
        * smoothstep(0.65, 0.85, hip_fwd_y);
    if supine <= 0.0 {
        return;
    }
    let head_up_y = head.rotation.rotate_vector(Vector::Y).0[1];
    let hip_up_y = hip.rotation.rotate_vector(Vector::Y).0[1];
    let chest_up_y = chest.rotation.rotate_vector(Vector::Y).0[1];
    let plane_floor = 0.0_f32.min(0.5 * (head_up_y + hip_up_y));
    if chest_up_y >= plane_floor {
        return;
    }
    let r = chest_up_y.hypot(chest_fwd_y);
    if r <= 1e-4 {
        return;
    }
    let phi = chest_up_y.atan2(chest_fwd_y);
    let target_phi = (plane_floor / r).clamp(-1.0, 1.0).asin();
    let delta = (target_phi - phi).max(0.0) * supine;
    if delta > 0.0 {
        inputs[Bone::UpperChest.index()].rotation =
            chest.rotation * LocalRotation::from_axis_angle(Vector::X, -delta);
    }
}

/// Relieve lateral mounting skew only when the chest and thighs point to the same
/// side of the pelvis. A real C-curve puts them on opposite sides.
fn ease_lying_pelvis_kink(
    inputs: &mut [InputSample; BONE_COUNT],
    options: &SkeletonOptions,
    lying: f32,
) {
    if !options.enforce_constraints || lying <= 0.0 {
        return;
    }
    let Some(pelvis_bone) = [Bone::Hip, Bone::LowerWaist, Bone::UpperWaist]
        .into_iter()
        .find(|b| inputs[b.index()].rotation_active)
    else {
        return;
    };
    if options.use_tracker_positions && inputs[pelvis_bone.index()].position.is_some() {
        return;
    }
    let Some(chest_bone) = SPINE_BONES
        .iter()
        .rev()
        .skip_while(|&&b| b != pelvis_bone)
        .skip(1)
        .copied()
        .find(|b| inputs[b.index()].rotation_active)
    else {
        return;
    };
    let left_thigh = inputs[Bone::LeftUpperLeg.index()];
    let right_thigh = inputs[Bone::RightUpperLeg.index()];
    if !left_thigh.rotation_active || !right_thigh.rotation_active {
        return;
    }
    let chest = inputs[chest_bone.index()].rotation;
    let pelvis = inputs[pelvis_bone.index()].rotation;
    let fwd_y = |rot: Orientation| -rot.rotate_vector(Vector::Z).0[1];
    let facing = fwd_y(chest);
    let sign = facing.signum();
    let flat = smoothstep(0.60, 0.85, facing.abs().min(sign * fwd_y(pelvis)));
    if flat == 0.0 {
        return;
    }

    // Only the torso sets the correction angle. Thigh pitch changes during a lift.
    let axis = |q: Orientation| q.rotate_vector(Vector::Y).project_xz();
    let chest_axis = axis(chest).normalize_or_zero();
    let hip_axis = axis(pelvis).normalize_or_zero();
    let lateral = Vector::Y.cross(hip_axis);
    let bend = lateral
        .dot(chest_axis)
        .atan2(hip_axis.dot(chest_axis))
        .clamp(-20.0_f32.to_radians(), 20.0_f32.to_radians());
    if bend.abs() <= 1e-5 {
        return;
    }

    // A vertical thigh has no reliable heading. Prefer the other leg, then the
    // flexion axes if both knees are raised.
    let thighs = [left_thigh.rotation, right_thigh.rotation];
    let [left, right] = thighs.map(axis);
    let [l, r] = [left, right].map(|v| smoothstep(0.40, 0.80, v.dot(chest_axis)));
    let mut legs = left.scale(l) + right.scale(r);
    let raised = 1.0 - l.max(r);
    if raised > 0.0 {
        let [a, b] = thighs.map(|q| q.rotate_vector(Vector::X));
        legs = legs + (a + b).cross(Vector::Y).scale(sign * raised);
    }
    let agreement = smoothstep(0.35, 0.75, legs.dot(chest_axis).min(legs.dot(hip_axis)));
    let toward_chest = lateral.dot(legs.normalize_or_zero()) * bend.signum();
    let confirmed = smoothstep(0.0, 0.75 * bend.abs(), toward_chest);
    let delta = -sign * bend * lying * flat * agreement * confirmed;
    if delta.abs() > 1e-5 {
        inputs[pelvis_bone.index()].rotation =
            pelvis * LocalRotation::from_axis_angle(Vector::Z, delta);
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct SeatedWeights {
    torso: f32,
    legs: f32,
    pitch: f32,
}

#[derive(Debug, Clone, Default)]
pub(super) struct SeatedBlend(Option<[SeatedWeights; 2]>);

// Like the head filter, rebuild this transient from observations, not checkpoint bytes.
impl bincode::Encode for SeatedBlend {
    fn encode<E: bincode::enc::Encoder>(
        &self,
        _: &mut E,
    ) -> Result<(), bincode::error::EncodeError> {
        Ok(())
    }
}

impl<C> bincode::Decode<C> for SeatedBlend {
    fn decode<D: bincode::de::Decoder<Context = C>>(
        _: &mut D,
    ) -> Result<Self, bincode::error::DecodeError> {
        Ok(Self::default())
    }
}

bincode::impl_borrow_decode!(SeatedBlend);

impl SeatedBlend {
    pub(super) fn torso(&self) -> f32 {
        self.0.map_or(0.0, |stages| stages[1].torso)
    }

    pub(super) fn update(
        &mut self,
        inputs: &[InputSample; BONE_COUNT],
        options: &SkeletonOptions,
        dt: f32,
    ) -> SeatedWeights {
        if !options.enforce_constraints
            || options.constraint_mode != super::JointConstraintMode::Anatomical
            || options.mocap_mode
            || inputs[Bone::Head.index()].position.is_none()
            || !inputs[Bone::UpperChest.index()].rotation_active
            || !inputs[Bone::Hip.index()].rotation_active
            || (options.use_tracker_positions && inputs[Bone::Hip.index()].position.is_some())
        {
            self.0 = None;
            return SeatedWeights::default();
        }
        let mut target = seated_weights(inputs, options);
        let stages = self.0.get_or_insert([target; 2]);
        let alpha = dt / (0.024 + dt);
        let blend = |from: f32, to: f32| {
            let next = from + alpha * (to - from);
            if to == 0.0 && next < 0.00001 {
                0.0
            } else {
                next
            }
        };
        let max_pitch_step = 18.0_f32.to_radians() * dt;
        for stage in stages {
            stage.torso = blend(stage.torso, target.torso);
            stage.legs = blend(stage.legs, target.legs);
            stage.pitch = blend(stage.pitch, target.pitch)
                .clamp(stage.pitch - max_pitch_step, stage.pitch + max_pitch_step);
            target = *stage;
        }
        target
    }
}

fn seated_weights(inputs: &[InputSample; BONE_COUNT], options: &SkeletonOptions) -> SeatedWeights {
    let chest = &inputs[Bone::UpperChest.index()];
    let hip = &inputs[Bone::Hip.index()];

    let mut extension = 1.0_f32;
    let mut lowest_knee = 1.0_f32;
    let mut shins = Vector::ZERO;
    let mut legs = [Vector::ZERO; 2];
    for (dir, leg) in legs.iter_mut().zip(LEGS) {
        let [i, j, _] = leg.map(Bone::index);
        let thigh = &inputs[i];
        let shin = &inputs[j];
        if !thigh.rotation_active
            || !shin.rotation_active
            || (options.use_tracker_positions
                && leg.iter().any(|b| inputs[b.index()].position.is_some()))
        {
            return SeatedWeights::default();
        }
        let upper = thigh.rotation.rotate_vector(Vector::Y);
        let lower = shin.rotation.rotate_vector(Vector::Y);
        lowest_knee = lowest_knee.min(-upper.0[1]);
        shins = shins - lower;
        *dir = (upper + lower).scale(-0.5);
        extension = extension
            .min(smoothstep(0.75, 0.94, upper.dot(lower)))
            .min(smoothstep(
                0.65,
                0.9,
                -thigh.rotation.rotate_vector(Vector::Z).0[1],
            ));
    }

    // A reclined pelvis lets the knees hang farther below the seat before standing up.
    let facing = hip.rotation.rotate_vector(Vector::Z).scale(-1.0);
    let seated = smoothstep(-0.50, -0.18, lowest_knee + 0.5 * facing.0[1].max(0.0));
    if seated == 0.0 {
        return SeatedWeights::default();
    }
    let [left, right] = legs;
    let forward = facing.project_xz().normalize_or_zero();
    let flexion = (chest.rotation.rotate_vector(Vector::Y) - hip.rotation.rotate_vector(Vector::Y))
        .dot(forward);
    // Hanging shins are still seated. Only fade toward kneeling as they fold behind the knees.
    let torso = seated
        * smoothstep(0.08, 0.42, flexion)
        * smoothstep(-0.90, -0.50, 0.5 * shins.dot(forward))
        * smoothstep(1.0, 0.88, facing.0[1].abs());
    let reclined = smoothstep(0.75, 0.95, facing.0[1])
        * smoothstep(0.55, 0.85, -chest.rotation.rotate_vector(Vector::Z).0[1]);
    let inward = (left - right).dot(hip.rotation.rotate_vector(Vector::X));
    let legs = (torso + 0.35 * reclined * (1.0 - torso))
        * extension
        * smoothstep(-0.08, 0.02, left.0[1].min(right.0[1]))
        * smoothstep(0.4, 0.18, left.0[1].max(right.0[1]))
        * smoothstep(0.74, 0.91, left.dot(right))
        * smoothstep(0.22, 0.08, (left.0[1] - right.0[1]).abs())
        * smoothstep(0.32, 0.14, inward);
    let rise = left.0[1].min(right.0[1]).max(0.0);
    let pitch = legs * (0.54 * rise).min(4.0_f32.to_radians());
    SeatedWeights { torso, legs, pitch }
}

fn impute_spine(
    inputs: &mut [InputSample; BONE_COUNT],
    options: &SkeletonOptions,
    lying: f32,
    seated: f32,
) {
    ease_lying_pelvis_kink(inputs, options, lying);
    attenuate_supine_upper_chest_arch(inputs, lying);
    let thighs = [
        inputs[Bone::LeftUpperLeg.index()],
        inputs[Bone::RightUpperLeg.index()],
    ];
    let rotations = SPINE_BONES.map(|part| inputs[part.index()].rotation);
    let active: [bool; 6] = std::array::from_fn(|i| {
        if i < SPINE_BONES.len() {
            inputs[SPINE_BONES[i].index()].rotation_active
        } else {
            thighs.iter().all(|it| it.rotation_active)
        }
    });
    for (i, bone) in SPINE_BONES.into_iter().enumerate() {
        let reliability = &SPINE_RELIABILITY[i];
        let mut to = [0; 6];
        let mut from = [0; 6];
        let mut to_count = nearest_sources(i + 1..6, &active, reliability, &mut to);
        if to_count == 0 && (lying <= 0.0 || active[i]) {
            continue;
        }
        let from_count = nearest_sources((0..=i).rev(), &active, reliability, &mut from);
        if from_count == 0 {
            let next = to[0];
            if to_count == 0 || next >= SPINE_BONES.len() {
                continue;
            }
            from[0] = next;
            to_count = nearest_sources(next + 1..6, &active, &SPINE_RELIABILITY[next], &mut to);
        }
        if to_count == 0 {
            if lying > 0.0 {
                let rotation = &mut inputs[bone.index()].rotation;
                *rotation = rotation.slerp(rotations[from[0]], lying);
            }
            continue;
        }
        let from_rotations = &from[..from_count.max(1)];
        // `from_reliability` uses the source bone itself if there is no higher reference.
        let from_reliability = if from_count == 0 {
            std::slice::from_ref(&i)
        } else {
            &from[..from_count]
        };
        let (forward_a, side_a) = average_reliability(from_reliability, reliability);
        let thighs = thighs.map(|part| part.rotation);
        let a = average_spine_rotation(
            from_rotations,
            reliability,
            &rotations,
            thighs,
            Orientation::IDENTITY,
        );
        let ratio = |from: f32, to: f32| {
            let reliability = 0.5 * to / from;
            let curvature = options.spine_curvature;
            if active[i] || from_count == 0 {
                // While lying flat, do not negatively extrapolate active torso segments away
                // from each other, which amplifies mounting-yaw/strap-slide lateral skew.
                let weight = if active[i] { 1.0 - lying } else { 1.0 };
                reliability * curvature * weight
            } else {
                let base = options.spine_upper_to_lower;
                let adjusted = if base <= 0.5 {
                    base * 2.0 * reliability
                } else {
                    reliability + (base - 0.5) * 2.0 * (1.0 - reliability)
                };
                base + (adjusted - base) * curvature
            }
        };
        let solve = |sources: &[usize]| {
            if sources.is_empty() {
                return a;
            }
            let (forward_b, side_b) = average_reliability(sources, reliability);
            let b = average_spine_rotation(sources, reliability, &rotations, thighs, a);
            let forward = ratio(forward_a, forward_b);
            let blended = if side_a.is_some() || side_b.is_some() {
                let side = ratio(side_a.unwrap_or(forward_a), side_b.unwrap_or(forward_b));
                blend_swing_twist(a, b, Vector::X, forward, side)
            } else {
                a.slerp(b, forward)
            };
            if active[i] {
                const MAX_ACTIVE_SPINE_RELAXATION_RAD: f32 = 12.0_f32.to_radians();
                let measured = rotations[i];
                let delta = super::kinematics::limit_angle(
                    measured.inverse() * blended,
                    MAX_ACTIVE_SPINE_RELAXATION_RAD,
                );
                measured * delta
            } else {
                blended
            }
        };
        let sources = &to[..to_count];
        inputs[bone.index()].rotation = if lying <= 0.0 || to[to_count - 1] != SPINE_BONES.len() {
            solve(sources)
        } else {
            let torso = solve(&sources[..to_count - 1]);
            if lying >= 1.0 {
                torso
            } else {
                solve(sources).slerp(torso, lying)
            }
        };
    }
    attenuate_supine_upper_chest_arch(inputs, lying);
    if seated > 0.0 && !active[1..4].contains(&true) {
        let weight = seated * options.spine_curvature;
        for (i, fraction) in [0.0, 0.4, 0.7, 0.9, 1.0].into_iter().enumerate() {
            let target = rotations[0].slerp(rotations[4], fraction);
            let rot = &mut inputs[SPINE_BONES[i].index()].rotation;
            *rot = rot.slerp(target, weight);
        }
    }
}

fn canonicalize_local(q: super::LocalRotation) -> super::LocalRotation {
    let [x, y, z, w] = q.xyzw();
    let negative =
        w < 0.0 || (w == 0.0 && (x < 0.0 || (x == 0.0 && (y < 0.0 || (y == 0.0 && z < 0.0)))));
    let [cx, cy, cz, cw] = if negative {
        [-x, -y, -z, -w]
    } else {
        [x, y, z, w]
    };
    let clean = |v: f32| if v == 0.0 { 0.0 } else { v };
    super::LocalRotation::try_from_xyzw([clean(cx), clean(cy), clean(cz), clean(cw)]).unwrap_or(q)
}

fn blend_swing_twist(
    a: Orientation,
    b: Orientation,
    axis: Vector<BoneSpace>,
    twist_ratio: f32,
    swing_ratio: f32,
) -> Orientation {
    let local = canonicalize_local(a.inverse() * b);
    let twist = twist_about(local, axis);
    a * scale_rotation(local * twist.inverse(), swing_ratio) * scale_rotation(twist, twist_ratio)
}

fn impute_neck(inputs: &mut [InputSample; BONE_COUNT]) {
    use Bone::*;
    if !inputs[Neck.index()].rotation_active {
        let chest = inputs[UpperChest.index()].rotation;
        let head = inputs[Head.index()].rotation;
        let local = canonicalize_local(chest.inverse() * head);
        let pitch = twist_about(local, Vector::X);
        let [x, _, _, w] = pitch.xyzw();
        let pitch_angle = 2.0 * x.atan2(w);
        let ratio = if pitch_angle < 0.0 { 0.68 } else { 0.74 };
        let neck_pitch = (pitch_angle * ratio).clamp(-65.0_f32.to_radians(), 55.0_f32.to_radians());
        let swing = local * pitch.inverse();
        let neck = chest * swing * super::LocalRotation::from_axis_angle(Vector::X, neck_pitch);
        let confidence = super::head_chest_confidence(local);
        inputs[Neck.index()].rotation = if confidence < 1.0 {
            head.slerp(neck, confidence)
        } else {
            neck
        };
    }
}

fn impute_arms(inputs: &mut [InputSample; BONE_COUNT]) {
    use Bone::*;
    let chest = inputs[UpperChest.index()];
    for [shoulder, upper_arm, lower_arm, hand] in [
        [LeftShoulder, LeftUpperArm, LeftLowerArm, LeftHand],
        [RightShoulder, RightUpperArm, RightLowerArm, RightHand],
    ] {
        let [s, u, l, h] = [shoulder, upper_arm, lower_arm, hand].map(|part| inputs[part.index()]);
        for (bone, direct, secondary, fallback_ratio) in [
            (shoulder, None, u.rotation_active.then_some(u), 0.04),
            (
                upper_arm,
                [l, h].into_iter().find(|it| it.rotation_active),
                s.rotation_active.then_some(s),
                0.4,
            ),
            (
                lower_arm,
                [h, u].into_iter().find(|it| it.rotation_active),
                s.rotation_active.then_some(s),
                0.2,
            ),
            (
                hand,
                [l, u].into_iter().find(|it| it.rotation_active),
                s.rotation_active.then_some(s),
                0.25,
            ),
        ] {
            let out = &mut inputs[bone.index()];
            if !out.rotation_active {
                out.rotation = direct.map(|it| it.rotation).unwrap_or_else(|| {
                    secondary.map_or(chest.rotation, |other| {
                        chest.rotation.nlerp(other.rotation, fallback_ratio)
                    })
                });
            }
            if !out.acceleration_active {
                out.acceleration = direct.map(|it| it.acceleration).unwrap_or_else(|| {
                    secondary.map_or(chest.acceleration, |other| {
                        chest.acceleration.lerp(other.acceleration, fallback_ratio)
                    })
                });
            }
        }
    }
}

fn impute_toes(inputs: &mut [InputSample; BONE_COUNT]) {
    const ORDER: [[usize; 4]; 5] = [
        [1, 2, 3, 4],
        [2, 3, 4, 0],
        [1, 3, 4, 0],
        [2, 1, 4, 0],
        [3, 2, 1, 0],
    ];
    for [_, _, foot] in LEGS {
        let toes = foot.children();
        for (&toe, order) in toes.iter().zip(ORDER) {
            if !inputs[toe.index()].rotation_active {
                let source = order
                    .into_iter()
                    .map(|i| toes[i])
                    .find(|t| inputs[t.index()].rotation_active)
                    .unwrap_or(foot);
                inputs[toe.index()].rotation = inputs[source.index()].rotation;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use dangofbt_domain::MonoTime;

    use super::*;

    fn pose_time(ms: u64) -> PoseTime {
        PoseTime(MonoTime::from_elapsed(Duration::from_millis(ms)))
    }

    fn yaw(rad: f32) -> Orientation {
        Orientation::from_axis_angle(Vector::Y, rad)
    }

    fn carryover_angle_after(second_gap_ms: u64, tick_intermediate: bool) -> f32 {
        let mut input = Input::default();
        let options = SkeletonOptions {
            smoothing_strength: 0.0,
            prediction_strength: 1.0,
            ..SkeletonOptions::default()
        };
        let motion = yaw(0.1);
        input.set_rotation(pose_time(0), Orientation::IDENTITY);
        input.resample(
            pose_time(0),
            0.0,
            Bone::Hip,
            Orientation::IDENTITY,
            &options,
        );

        input.set_rotation(pose_time(10), motion);
        input.resample(
            pose_time(10),
            0.0,
            Bone::Hip,
            Orientation::IDENTITY,
            &options,
        );

        if tick_intermediate {
            let mid = pose_time(10 + second_gap_ms / 2);
            input.resample(mid, 0.0, Bone::Hip, Orientation::IDENTITY, &options);
        }

        let third = pose_time(10 + second_gap_ms);
        input.set_rotation(third, motion);
        input.resample(third, 0.0, Bone::Hip, Orientation::IDENTITY, &options);

        let predicted = input.filter.expect("filter initialized").predicted;
        motion.angle_between(predicted)
    }

    #[test]
    fn prediction_carryover_scales_with_pose_dt_and_caps_at_half() {
        let fast = carryover_angle_after(10, false);
        let boundary = carryover_angle_after(25, false);
        let medium = carryover_angle_after(80, false);
        let stalled_no_ticks = carryover_angle_after(250, false);
        let stalled_with_ticks = carryover_angle_after(250, true);

        assert!((fast - 0.15).abs() < 1e-4, "fast={fast}");
        assert!((boundary - 0.15).abs() < 1e-4, "boundary={boundary}");
        assert!(medium > 0.04 && medium < 0.10, "medium={medium}");
        assert!(
            stalled_no_ticks < 1e-5,
            "stale carryover survived without ticks: {stalled_no_ticks}"
        );
        assert!(
            stalled_with_ticks < 1e-5,
            "stale carryover survived with ticks: {stalled_with_ticks}"
        );
    }

    #[test]
    fn impute_neck_is_invariant_to_quaternion_twin_polarity() {
        for (pitch_deg, yaw_deg, roll_deg) in [
            (-30.0_f32, 0.0_f32, 0.0_f32),
            (30.0, 0.0, 0.0),
            (-25.0, 40.0, -15.0),
            (180.0, 0.0, 0.0),
        ] {
            let head = Orientation::from_euler_yxz(
                pitch_deg.to_radians(),
                yaw_deg.to_radians(),
                roll_deg.to_radians(),
            );
            let twin =
                Orientation::try_from_xyzw(head.xyzw().map(|c| -c)).expect("negated unit quat");

            let mut a = [InputSample::default(); BONE_COUNT];
            let mut b = [InputSample::default(); BONE_COUNT];
            a[Bone::Head.index()].rotation = head;
            a[Bone::Head.index()].rotation_active = true;
            b[Bone::Head.index()].rotation = twin;
            b[Bone::Head.index()].rotation_active = true;

            impute_neck(&mut a);
            impute_neck(&mut b);

            let diff = a[Bone::Neck.index()]
                .rotation
                .angle_between(b[Bone::Neck.index()].rotation);
            assert!(
                diff < 1e-5,
                "twin mismatch at ({pitch_deg}, {yaw_deg}, {roll_deg}): diff={diff}"
            );
        }

        // Exact 180-deg half-turn twins [1, 0, 0, 0] and [-1, 0, 0, 0] must also agree.
        let half_pos = Orientation::try_from_xyzw([1.0, 0.0, 0.0, 0.0]).unwrap();
        let half_neg = Orientation::try_from_xyzw([-1.0, 0.0, 0.0, 0.0]).unwrap();
        let mut a = [InputSample::default(); BONE_COUNT];
        let mut b = [InputSample::default(); BONE_COUNT];
        a[Bone::Head.index()].rotation = half_pos;
        a[Bone::Head.index()].rotation_active = true;
        b[Bone::Head.index()].rotation = half_neg;
        b[Bone::Head.index()].rotation_active = true;
        impute_neck(&mut a);
        impute_neck(&mut b);
        assert!(
            a[Bone::Neck.index()]
                .rotation
                .angle_between(b[Bone::Neck.index()].rotation)
                < 1e-5
        );
    }

    #[test]
    fn prediction_is_bounded_on_burst_dt_and_retracts_after_stall() {
        let mut input = Input::default();
        let options = SkeletonOptions {
            smoothing_strength: 0.0,
            prediction_strength: 1.0,
            ..SkeletonOptions::default()
        };
        // Initial sample and a tiny 0.5 ms burst arrival with a 2 degree step.
        input.set_rotation(pose_time(0), Orientation::IDENTITY);
        input.resample(
            pose_time(0),
            0.0,
            Bone::LeftLowerArm,
            Orientation::IDENTITY,
            &options,
        );
        let target = yaw(2.0_f32.to_radians());
        input.set_time(PoseTime(dangofbt_domain::MonoTime::from_elapsed(
            Duration::from_micros(500),
        )));
        input.set_rotation(
            PoseTime(dangofbt_domain::MonoTime::from_elapsed(
                Duration::from_micros(500),
            )),
            target,
        );
        let at_burst = input.resample(
            PoseTime(dangofbt_domain::MonoTime::from_elapsed(
                Duration::from_micros(500),
            )),
            0.0,
            Bone::LeftLowerArm,
            Orientation::IDENTITY,
            &options,
        );
        // Lead must stay well under MAX_PREDICTION_ANGLE_RAD (25 deg) instead of 84x amplification.
        assert!(
            at_burst.rotation.angle_between(target) <= MAX_PREDICTION_ANGLE_RAD + 1e-4,
            "burst lead too large: {}",
            at_burst.rotation.angle_between(target).to_degrees()
        );

        // Now feed a large 12 deg step at 10 ms so prediction hits the 25 deg cap, then stall.
        let large_target = yaw(14.0_f32.to_radians());
        input.set_rotation(pose_time(11), large_target);
        input.resample(
            pose_time(11),
            0.0,
            Bone::LeftLowerArm,
            Orientation::IDENTITY,
            &options,
        );
        let lead = input
            .filter
            .as_ref()
            .expect("filter initialized")
            .predicted
            .angle_between(large_target);
        assert!(lead <= MAX_PREDICTION_ANGLE_RAD + 1e-4);

        // After 200 ms of silence, rotation must retract cleanly back to target instead of overshooting.
        let stalled = input.resample(
            pose_time(211),
            0.002,
            Bone::LeftLowerArm,
            Orientation::IDENTITY,
            &options,
        );
        assert!(
            stalled.rotation.angle_between(large_target) < 1e-5,
            "stalled rotation did not retract to target: {}",
            stalled.rotation.angle_between(large_target)
        );
    }

    #[test]
    fn position_and_acceleration_do_not_overshoot_on_delayed_packets() {
        let mut input = Input::default();
        let options = SkeletonOptions::default();
        let p0 = Position::new(0.0, 1.0, 0.0);
        let p1 = Position::new(0.0, 1.5, 0.0);
        input.set_position(p0);
        input.set_acceleration(Vector::ZERO);
        input.set_time(pose_time(0));
        input.resample(
            pose_time(0),
            0.0,
            Bone::Head,
            Orientation::IDENTITY,
            &options,
        );
        input.set_position(p1);
        input.set_acceleration(Vector::new(0.0, 2.0, 0.0));
        input.set_time(pose_time(20));
        input.resample(
            pose_time(20),
            0.0,
            Bone::Head,
            Orientation::IDENTITY,
            &options,
        );
        let delayed = input.resample(
            pose_time(250),
            0.002,
            Bone::Head,
            Orientation::IDENTITY,
            &options,
        );
        assert_eq!(delayed.position, Some(p1));
        assert_eq!(delayed.acceleration, Vector::new(0.0, 2.0, 0.0));
    }

    #[test]
    fn accel_updates_during_rotation_stall_do_not_compress_rotation_dt() {
        let mut input = Input::default();
        let options = SkeletonOptions {
            smoothing_strength: 0.0,
            prediction_strength: 1.0,
            ..SkeletonOptions::default()
        };
        input.set_rotation(pose_time(0), Orientation::IDENTITY);
        input.resample(
            pose_time(0),
            0.0,
            Bone::Hip,
            Orientation::IDENTITY,
            &options,
        );
        // Simulate 200 ms without rotation while acceleration updates arrive every frame.
        input.set_acceleration(Vector::new(0.1, 0.0, 0.0));
        input.resample(
            pose_time(200),
            0.004,
            Bone::Hip,
            Orientation::IDENTITY,
            &options,
        );
        // Rotation resumes with a 2 deg step (true rot_dt = 204 ms, NOT 4 ms!).
        let target = yaw(2.0_f32.to_radians());
        input.set_rotation(pose_time(204), target);
        input.resample(
            pose_time(204),
            0.004,
            Bone::Hip,
            Orientation::IDENTITY,
            &options,
        );
        let lead_deg = input
            .filter
            .as_ref()
            .unwrap()
            .predicted
            .angle_between(target)
            .to_degrees();
        assert!(
            lead_deg < 1.0,
            "accel clock compressed rot_dt and inflated prediction lead to {lead_deg} deg"
        );
    }

    #[test]
    fn exact_half_turn_twins_produce_identical_zero_extrapolation() {
        let half_pos = Orientation::try_from_xyzw([1.0, 0.0, 0.0, 0.0]).unwrap();
        let half_neg = Orientation::try_from_xyzw([-1.0, 0.0, 0.0, 0.0]).unwrap();
        let out_pos = extrapolate_bounded(half_pos.into_space(), 5.0, MAX_PREDICTION_ANGLE_RAD);
        let out_neg = extrapolate_bounded(half_neg.into_space(), 5.0, MAX_PREDICTION_ANGLE_RAD);
        assert!(out_pos.angle_between(super::super::LocalRotation::IDENTITY) < 1e-6);
        assert!(out_neg.angle_between(super::super::LocalRotation::IDENTITY) < 1e-6);
    }

    #[test]
    fn clear_position_resets_filter_position_so_recovery_does_not_drag_from_old_point() {
        let mut input = Input::default();
        let options = SkeletonOptions {
            smoothing_strength: 0.5,
            prediction_strength: 0.0,
            ..SkeletonOptions::default()
        };
        let point_a = Position::new(-0.2, 1.2, -0.3);
        let point_b = Position::new(0.4, 1.5, -0.1);
        input.set_position(point_a);
        input.set_time(pose_time(0));
        input.resample(
            pose_time(0),
            0.0,
            Bone::LeftHand,
            Orientation::IDENTITY,
            &options,
        );

        // Clear position on occlusion, then recover at point_b 3 seconds later.
        input.clear_position();
        let cleared = input.resample(
            pose_time(100),
            0.01,
            Bone::LeftHand,
            Orientation::IDENTITY,
            &options,
        );
        assert_eq!(cleared.position, None);

        input.set_position(point_b);
        input.set_time(pose_time(3000));
        let recovered = input.resample(
            pose_time(3000),
            0.01,
            Bone::LeftHand,
            Orientation::IDENTITY,
            &options,
        );
        assert_eq!(
            recovered.position,
            Some(point_b),
            "first frame after clearing occlusion must snap to point_b rather than dragging from point_a"
        );
    }

    #[test]
    fn prediction_direction_stays_consistent_across_17_and_18_deg_bursts_at_4ms() {
        let options = SkeletonOptions {
            smoothing_strength: 0.0,
            prediction_strength: 1.0,
            ..SkeletonOptions::default()
        };
        for step_deg in [17.0_f32, 18.0_f32] {
            let mut input = Input::default();
            input.set_rotation(pose_time(0), Orientation::IDENTITY);
            input.resample(
                pose_time(0),
                0.0,
                Bone::LeftLowerArm,
                Orientation::IDENTITY,
                &options,
            );
            let target = yaw(step_deg.to_radians());
            input.set_rotation(pose_time(4), target);
            input.resample(
                pose_time(4),
                0.0,
                Bone::LeftLowerArm,
                Orientation::IDENTITY,
                &options,
            );
            let predicted = input.filter.expect("filter initialized").predicted;
            let lead = target.inverse() * predicted;
            let [_, y, _, w] = lead.xyzw();
            let signed_yaw_deg = (2.0 * y.atan2(w)).to_degrees();
            assert!(
                signed_yaw_deg > 20.0 && signed_yaw_deg <= 25.05,
                "step={step_deg} deg flipped or exceeded prediction cap: signed_yaw_deg={signed_yaw_deg}"
            );
        }
    }

    #[test]
    fn skipped_solver_frame_does_not_regress_resample_progress() {
        let mut input = Input::default();
        let options = SkeletonOptions {
            smoothing_strength: 0.5,
            prediction_strength: 0.0,
            ..SkeletonOptions::default()
        };
        let p0 = Position::new(0.0, 1.0, 0.0);
        let p1 = Position::new(0.0, 2.0, 0.0);
        input.set_position(p0);
        input.set_time(pose_time(0));
        input.resample(
            pose_time(0),
            0.0,
            Bone::Head,
            Orientation::IDENTITY,
            &options,
        );

        // Next sample arrives at 20 ms; wait 80 ms before stepping solver so frame_dt = 0.080.
        input.set_position(p1);
        input.set_time(pose_time(100));
        let first = input
            .resample(
                pose_time(100),
                0.080,
                Bone::Head,
                Orientation::IDENTITY,
                &options,
            )
            .position
            .unwrap()
            .0[1];

        // 2 ms later with no new sample (frame_dt = 0.002), interpolated height must not step backward.
        let second = input
            .resample(
                pose_time(102),
                0.002,
                Bone::Head,
                Orientation::IDENTITY,
                &options,
            )
            .position
            .unwrap()
            .0[1];
        assert!(
            second + 1e-6 >= first,
            "resampler moved backward after skipped frame: first={first}, second={second}"
        );
    }

    #[test]
    fn active_hip_relaxation_is_capped_when_thighs_swing_sharply() {
        for (thigh_deg, expect_capped) in [(90.0_f32, false), (150.0_f32, true)] {
            let mut inputs = [InputSample::default(); BONE_COUNT];
            let hip_measured = Orientation::IDENTITY;
            inputs[Bone::UpperChest.index()].rotation = Orientation::IDENTITY;
            inputs[Bone::UpperChest.index()].rotation_active = true;
            inputs[Bone::Hip.index()].rotation = hip_measured;
            inputs[Bone::Hip.index()].rotation_active = true;
            let thigh_up = Orientation::from_axis_angle(Vector::X, thigh_deg.to_radians());
            inputs[Bone::LeftUpperLeg.index()].rotation = thigh_up;
            inputs[Bone::LeftUpperLeg.index()].rotation_active = true;
            inputs[Bone::RightUpperLeg.index()].rotation = thigh_up;
            inputs[Bone::RightUpperLeg.index()].rotation_active = true;

            let options = SkeletonOptions {
                spine_curvature: 1.0,
                ..SkeletonOptions::default()
            };
            impute(&mut inputs, &options, SeatedWeights::default());
            let drift_deg = inputs[Bone::Hip.index()]
                .rotation
                .angle_between(hip_measured)
                .to_degrees();
            assert!(
                drift_deg <= 12.05,
                "active hip relaxed too far at {thigh_deg} deg: {drift_deg}"
            );
            if expect_capped {
                assert!(
                    (drift_deg - 12.0).abs() < 0.1,
                    "expected 12 deg cap to engage at {thigh_deg} deg, got {drift_deg}"
                );
            } else {
                assert!(
                    drift_deg < 11.5,
                    "expected under-cap relaxation at {thigh_deg} deg, got {drift_deg}"
                );
            }
        }
    }

    #[test]
    fn lying_spine_follows_torso_even_with_flexed_thighs() {
        let chest = Orientation::from_axis_angle(Vector::X, std::f32::consts::FRAC_PI_2);
        let hip = chest * LocalRotation::from_axis_angle(Vector::Y, 0.4);
        let options = SkeletonOptions {
            enforce_constraints: false,
            ..SkeletonOptions::default()
        };
        let solve = |with_hip: bool, flex: f32| {
            let mut inputs = [InputSample::default(); BONE_COUNT];
            let thigh = chest * LocalRotation::from_axis_angle(Vector::X, flex);
            for (bone, rotation) in [
                (Bone::UpperChest, chest),
                (Bone::Hip, hip),
                (Bone::LeftUpperLeg, thigh),
                (Bone::RightUpperLeg, thigh),
            ] {
                inputs[bone.index()].rotation = rotation;
                inputs[bone.index()].rotation_active = bone != Bone::Hip || with_hip;
            }
            impute(&mut inputs, &options, SeatedWeights::default());
            SPINE_BONES.map(|bone| inputs[bone.index()].rotation)
        };
        let straight = solve(true, 0.0);
        let flexed = solve(true, 1.2);
        for (a, b) in straight.into_iter().zip(flexed) {
            assert!(a.angle_between(b) < 0.002);
        }
        assert!(flexed[4].angle_between(hip) < 0.002);
        assert!(flexed[2].angle_between(chest) > 0.02);
        assert!(flexed[2].angle_between(hip) > 0.02);
        for rotation in solve(false, 1.2) {
            assert!(rotation.angle_between(chest) < 0.002);
        }
    }

    #[test]
    fn impute_neck_scales_and_clamps_look_down_pitch() {
        let mut sixty = [InputSample::default(); BONE_COUNT];
        sixty[Bone::UpperChest.index()].rotation = Orientation::IDENTITY;
        sixty[Bone::Head.index()].rotation =
            Orientation::from_axis_angle(Vector::X, (-60.0_f32).to_radians());
        sixty[Bone::Head.index()].rotation_active = true;
        impute_neck(&mut sixty);
        let [x60, _, _] = sixty[Bone::Neck.index()].rotation.to_euler_yxz();
        assert!(
            (x60.to_degrees() + 40.8).abs() < 0.2,
            "expected -40.8 deg neck pitch at -60 deg look-down, got {}",
            x60.to_degrees()
        );

        let mut hundred = [InputSample::default(); BONE_COUNT];
        hundred[Bone::UpperChest.index()].rotation = Orientation::IDENTITY;
        hundred[Bone::Head.index()].rotation =
            Orientation::from_axis_angle(Vector::X, (-100.0_f32).to_radians());
        hundred[Bone::Head.index()].rotation_active = true;
        impute_neck(&mut hundred);
        let [x100, _, _] = hundred[Bone::Neck.index()].rotation.to_euler_yxz();
        assert!(
            (x100.to_degrees() + 65.0).abs() < 0.2,
            "expected -65 deg clamped neck pitch at -100 deg look-down, got {}",
            x100.to_degrees()
        );
    }

    #[test]
    fn adaptive_smoothing_reduces_lag_on_fast_motion_and_preserves_legacy_when_disabled() {
        let mut adaptive = Input::default();
        let mut legacy = Input::default();
        let adaptive_opts = SkeletonOptions {
            smoothing_strength: 1.0,
            prediction_strength: 0.0,
            adaptive_smoothing: true,
            ..SkeletonOptions::default()
        };
        let legacy_opts = SkeletonOptions {
            adaptive_smoothing: false,
            ..adaptive_opts
        };

        adaptive.set_rotation(pose_time(0), Orientation::IDENTITY);
        legacy.set_rotation(pose_time(0), Orientation::IDENTITY);
        adaptive.resample(
            pose_time(0),
            0.0,
            Bone::LeftLowerArm,
            Orientation::IDENTITY,
            &adaptive_opts,
        );
        legacy.resample(
            pose_time(0),
            0.0,
            Bone::LeftLowerArm,
            Orientation::IDENTITY,
            &legacy_opts,
        );

        // High-speed rotation: 40 deg in 10 ms (~70 rad/s).
        let fast_target = yaw(40.0_f32.to_radians());
        adaptive.set_rotation(pose_time(10), fast_target);
        legacy.set_rotation(pose_time(10), fast_target);
        let adaptive_out = adaptive
            .resample(
                pose_time(10),
                0.010,
                Bone::LeftLowerArm,
                Orientation::IDENTITY,
                &adaptive_opts,
            )
            .rotation;
        let legacy_out = legacy
            .resample(
                pose_time(10),
                0.010,
                Bone::LeftLowerArm,
                Orientation::IDENTITY,
                &legacy_opts,
            )
            .rotation;

        assert!(
            adaptive_out.angle_between(fast_target) < legacy_out.angle_between(fast_target),
            "adaptive smoothing should track fast target with less lag"
        );
        let adaptive_lag = adaptive
            .filter
            .as_ref()
            .unwrap()
            .effective_smoothing_lag(&adaptive_opts);
        let legacy_lag = legacy
            .filter
            .as_ref()
            .unwrap()
            .effective_smoothing_lag(&legacy_opts);
        assert!(adaptive_lag < legacy_lag * 0.25);
        assert!((legacy_lag - 0.05).abs() < 1e-6);
    }

    #[test]
    fn adjust_rotation_calibration_preserves_prediction_for_clean_and_dirty_samples() {
        let options = SkeletonOptions {
            smoothing_strength: 0.0,
            prediction_strength: 1.0,
            ..SkeletonOptions::default()
        };
        let cal_delta = dangofbt_domain::Rotation::<
            dangofbt_domain::WorldSpace,
            dangofbt_domain::WorldSpace,
        >::from_axis_angle(Vector::Y, 5.0_f32.to_radians());

        // 1. Clean (already resampled) moving input: calibration shifts frame without changing relative prediction lead.
        let mut clean = Input::default();
        clean.set_rotation(pose_time(0), Orientation::IDENTITY);
        clean.resample(
            pose_time(0),
            0.0,
            Bone::LeftFoot,
            Orientation::IDENTITY,
            &options,
        );
        let step1 = yaw(4.0_f32.to_radians());
        clean.set_rotation(pose_time(10), step1);
        clean.resample(
            pose_time(10),
            0.010,
            Bone::LeftFoot,
            Orientation::IDENTITY,
            &options,
        );
        let lead_before = clean
            .filter
            .as_ref()
            .unwrap()
            .rot_target
            .angle_between(clean.filter.as_ref().unwrap().predicted);
        assert!(
            lead_before.to_degrees() > 5.0,
            "expected active prediction lead"
        );

        let adjusted = cal_delta * step1;
        clean.adjust_rotation_calibration(adjusted);
        let lead_after = clean
            .filter
            .as_ref()
            .unwrap()
            .rot_target
            .angle_between(clean.filter.as_ref().unwrap().predicted);
        assert!(
            (lead_before - lead_after).abs().to_degrees() < 1e-3,
            "calibration changed relative prediction lead: before={:.3} after={:.3}",
            lead_before.to_degrees(),
            lead_after.to_degrees()
        );
        // Stationary calibration step does not extrapolate ahead.
        let mut still = Input::default();
        still.set_rotation(pose_time(0), Orientation::IDENTITY);
        still.resample(
            pose_time(0),
            0.0,
            Bone::LeftFoot,
            Orientation::IDENTITY,
            &options,
        );
        still.set_rotation(pose_time(10), Orientation::IDENTITY);
        still.resample(
            pose_time(10),
            0.010,
            Bone::LeftFoot,
            Orientation::IDENTITY,
            &options,
        );
        still.adjust_rotation_calibration(yaw(5.0_f32.to_radians()));
        let still_out = still.resample(
            pose_time(12),
            0.002,
            Bone::LeftFoot,
            Orientation::IDENTITY,
            &options,
        );
        assert!(
            still_out
                .rotation
                .angle_between(yaw(5.0_f32.to_radians()))
                .to_degrees()
                < 0.05
        );

        // 2. Dirty (unconsumed) sample queued before calibration must preserve real motion & angular speed.
        let mut ref_input = Input::default();
        let mut dirty_input = Input::default();
        for inp in [&mut ref_input, &mut dirty_input] {
            inp.set_rotation(pose_time(0), Orientation::IDENTITY);
            inp.resample(
                pose_time(0),
                0.0,
                Bone::LeftHand,
                Orientation::IDENTITY,
                &options,
            );
            inp.set_rotation(pose_time(10), Orientation::IDENTITY);
            inp.resample(
                pose_time(10),
                0.010,
                Bone::LeftHand,
                Orientation::IDENTITY,
                &options,
            );
        }
        // Reference: apply calibration before real 4 deg sample.
        ref_input.adjust_rotation_calibration(yaw(5.0_f32.to_radians()));
        ref_input.set_rotation(pose_time(20), cal_delta * step1);
        let ref_out = ref_input.resample(
            pose_time(20),
            0.010,
            Bone::LeftHand,
            Orientation::IDENTITY,
            &options,
        );

        // Dirty path: real 4 deg sample arrives, then calibration adjusts before resample runs.
        dirty_input.set_rotation(pose_time(20), step1);
        dirty_input.adjust_rotation_calibration(cal_delta * step1);
        let dirty_out = dirty_input.resample(
            pose_time(20),
            0.010,
            Bone::LeftHand,
            Orientation::IDENTITY,
            &options,
        );

        let pred_diff_deg = ref_input
            .filter
            .as_ref()
            .unwrap()
            .predicted
            .angle_between(dirty_input.filter.as_ref().unwrap().predicted)
            .to_degrees();
        let out_diff_deg = ref_out
            .rotation
            .angle_between(dirty_out.rotation)
            .to_degrees();
        let speed_diff = (ref_input.filter.as_ref().unwrap().rot_angular_speed
            - dirty_input.filter.as_ref().unwrap().rot_angular_speed)
            .abs();
        assert!(
            pred_diff_deg < 1e-3,
            "dirty calibration corrupted prediction: diff={pred_diff_deg:.4} deg"
        );
        assert!(
            out_diff_deg < 1e-3,
            "dirty calibration corrupted output: diff={out_diff_deg:.4} deg"
        );
        assert!(
            speed_diff < 1e-3,
            "dirty calibration corrupted angular speed: diff={speed_diff:.4}"
        );
    }

    #[test]
    fn supine_anti_arch_flattens_over_pitched_chest_without_discontinuity() {
        let options = SkeletonOptions {
            enforce_constraints: false,
            ..SkeletonOptions::default()
        };
        let make_inputs = |room_yaw_deg: f32, head_deg: f32, chest_deg: f32, hip_deg: f32| {
            let room_yaw = Orientation::from_axis_angle(Vector::Y, room_yaw_deg.to_radians());
            let mut inputs = [InputSample::default(); BONE_COUNT];
            for (bone, pitch_deg) in [
                (Bone::Head, head_deg),
                (Bone::UpperChest, chest_deg),
                (Bone::Hip, hip_deg),
            ] {
                inputs[bone.index()].rotation =
                    room_yaw * LocalRotation::from_axis_angle(Vector::X, pitch_deg.to_radians());
                inputs[bone.index()].rotation_active = true;
            }
            inputs
        };

        // Supine on bed with pillow across arbitrary room headings: 94..100 deg UpperChest
        // must flatten cleanly to horizontal so FK never bows upward into a chest hump.
        for room_yaw_deg in [0.0_f32, 53.0, -125.0] {
            for chest_deg in [94.0_f32, 98.0, 100.0] {
                let mut inputs = make_inputs(room_yaw_deg, 76.0, chest_deg, 82.0);
                impute(&mut inputs, &options, SeatedWeights::default());
                for bone in SPINE_BONES {
                    let up_y = inputs[bone.index()].rotation.rotate_vector(Vector::Y).0[1];
                    assert!(
                        up_y >= -1e-4,
                        "yaw={room_yaw_deg} chest={chest_deg} {bone:?} arched upward: Up.y={up_y}"
                    );
                }
            }
        }

        // Continuity across UpperChest pitch sweep (80..105 deg in 0.5 deg steps).
        let mut prev_chest: Option<Orientation> = None;
        let mut prev_lower: Option<Orientation> = None;
        for step in 0..=50 {
            let chest_deg = 80.0 + step as f32 * 0.5;
            let mut inputs = make_inputs(25.0, 76.0, chest_deg, 82.0);
            impute(&mut inputs, &options, SeatedWeights::default());
            let cur_chest = inputs[Bone::UpperChest.index()].rotation;
            let cur_lower = inputs[Bone::LowerChest.index()].rotation;
            if let (Some(pc), Some(pl)) = (prev_chest, prev_lower) {
                let dc = pc.angle_between(cur_chest).to_degrees();
                let dl = pl.angle_between(cur_lower).to_degrees();
                assert!(
                    dc < 1.0,
                    "pitch discontinuity on UpperChest at {chest_deg}: {dc} deg"
                );
                assert!(
                    dl < 1.0,
                    "pitch discontinuity on LowerChest at {chest_deg}: {dl} deg"
                );
            }
            prev_chest = Some(cur_chest);
            prev_lower = Some(cur_lower);
        }

        // Continuity across upright-to-supine transition (0..90 deg in 1 deg steps).
        let mut prev_chest: Option<Orientation> = None;
        for step in 0..=90 {
            let base = step as f32;
            let mut inputs = make_inputs(0.0, (base - 10.0).max(0.0), base + 8.0, base);
            impute(&mut inputs, &options, SeatedWeights::default());
            let cur_chest = inputs[Bone::UpperChest.index()].rotation;
            if let Some(pc) = prev_chest {
                let dc = pc.angle_between(cur_chest).to_degrees();
                assert!(dc < 2.0, "lying transition jump at {base} deg: {dc} deg");
            }
            prev_chest = Some(cur_chest);
        }

        // Continuity across supine-to-side-lying roll sweep (0..90 deg in 0.25 deg steps).
        let mut prev_chest: Option<Orientation> = None;
        for step in 0..=360 {
            let deg = step as f32 * 0.25;
            let roll_q = Orientation::from_axis_angle(Vector::Z, deg.to_radians());
            let mut inputs = [InputSample::default(); BONE_COUNT];
            for (bone, pitch_deg) in [
                (Bone::Head, 76.0_f32),
                (Bone::UpperChest, 98.0),
                (Bone::Hip, 82.0),
            ] {
                inputs[bone.index()].rotation =
                    roll_q * LocalRotation::from_axis_angle(Vector::X, pitch_deg.to_radians());
                inputs[bone.index()].rotation_active = true;
            }
            impute(&mut inputs, &options, SeatedWeights::default());
            let cur_chest = inputs[Bone::UpperChest.index()].rotation;
            if let Some(pc) = prev_chest {
                let dc = pc.angle_between(cur_chest).to_degrees();
                assert!(dc < 0.5, "side-lying roll jump at {deg} deg: {dc} deg");
            }
            prev_chest = Some(cur_chest);
        }
    }

    #[test]
    fn supine_anti_arch_leaves_non_supine_and_declined_poses_unchanged() {
        let check_unchanged =
            |label: &str, head: Orientation, chest: Orientation, hip: Orientation| {
                let mut inputs = [InputSample::default(); BONE_COUNT];
                inputs[Bone::Head.index()].rotation = head;
                inputs[Bone::Head.index()].rotation_active = true;
                inputs[Bone::UpperChest.index()].rotation = chest;
                inputs[Bone::UpperChest.index()].rotation_active = true;
                inputs[Bone::Hip.index()].rotation = hip;
                inputs[Bone::Hip.index()].rotation_active = true;
                let lying = super::super::lying_weight(&inputs);
                attenuate_supine_upper_chest_arch(&mut inputs, lying);
                assert_eq!(
                    inputs[Bone::UpperChest.index()].rotation.xyzw(),
                    chest.xyzw(),
                    "{label} must remain bit-identical"
                );
            };
        let pitch = |deg: f32| Orientation::from_axis_angle(Vector::X, deg.to_radians());

        // Standing, sitting, bowing, deliberate standing backbend, prone, side-lying, declined bench.
        check_unchanged("standing", pitch(0.0), pitch(0.0), pitch(0.0));
        check_unchanged("sitting", pitch(-5.0), pitch(-12.0), pitch(8.0));
        check_unchanged("bowing", pitch(-60.0), pitch(-70.0), pitch(-55.0));
        check_unchanged("standing_backbend", pitch(45.0), pitch(55.0), pitch(20.0));
        check_unchanged("prone", pitch(-85.0), pitch(-95.0), pitch(-88.0));
        let side_left = Orientation::from_axis_angle(Vector::Z, std::f32::consts::FRAC_PI_2);
        let side_right = Orientation::from_axis_angle(Vector::Z, -std::f32::consts::FRAC_PI_2);
        check_unchanged(
            "side_lying_left",
            side_left * LocalRotation::from_axis_angle(Vector::X, 76.0_f32.to_radians()),
            side_left * LocalRotation::from_axis_angle(Vector::X, 98.0_f32.to_radians()),
            side_left * LocalRotation::from_axis_angle(Vector::X, 82.0_f32.to_radians()),
        );
        check_unchanged(
            "side_lying_right",
            side_right * LocalRotation::from_axis_angle(Vector::X, 76.0_f32.to_radians()),
            side_right * LocalRotation::from_axis_angle(Vector::X, 98.0_f32.to_radians()),
            side_right * LocalRotation::from_axis_angle(Vector::X, 82.0_f32.to_radians()),
        );
        check_unchanged("declined_bench", pitch(102.0), pitch(102.0), pitch(102.0));
    }

    #[test]
    fn lying_pelvis_kink_relief_straightens_supine_and_prone_mounting_skew_without_extrapolation() {
        let options = SkeletonOptions {
            enforce_constraints: true,
            ..SkeletonOptions::default()
        };
        let flat_body = |room_yaw_deg: f32, pitch_deg: f32, az_offsets: [f32; 4]| {
            let room = Orientation::from_axis_angle(Vector::Y, room_yaw_deg.to_radians());
            let mut inputs = [InputSample::default(); BONE_COUNT];
            let bones = [
                Bone::UpperChest,
                Bone::Hip,
                Bone::LeftUpperLeg,
                Bone::RightUpperLeg,
            ];
            for (bone, az_deg) in bones.into_iter().zip(az_offsets) {
                let az = dangofbt_domain::Rotation::<
                    dangofbt_domain::WorldSpace,
                    dangofbt_domain::WorldSpace,
                >::from_axis_angle(Vector::Y, az_deg.to_radians());
                inputs[bone.index()].rotation =
                    az * room * LocalRotation::from_axis_angle(Vector::X, pitch_deg.to_radians());
                inputs[bone.index()].rotation_active = true;
            }
            inputs[Bone::Head.index()] = inputs[Bone::UpperChest.index()];
            inputs
        };

        // Supine (+88 deg) and prone (-88 deg) with +20 deg Hip mounting-yaw kink relative to
        // chest (0 deg) and thighs (+4 deg): lateral bend drops strongly without adding twist.
        for (room_yaw_deg, pitch_deg) in [(0.0_f32, 88.0_f32), (42.0, 86.0), (-115.0, -88.0)] {
            let mut inputs = flat_body(room_yaw_deg, pitch_deg, [0.0, 20.0, 4.0, 4.0]);
            let raw_chest = inputs[Bone::UpperChest.index()].rotation;
            impute(&mut inputs, &options, SeatedWeights::default());
            let ch_out = inputs[Bone::UpperChest.index()].rotation;
            let hip_out = inputs[Bone::Hip.index()].rotation;
            // Active UpperChest must not extrapolate away from Hip while lying flat.
            assert!(
                raw_chest.angle_between(ch_out).to_degrees() < 0.2,
                "yaw={room_yaw_deg} pitch={pitch_deg}: UpperChest drifted {:.2}°",
                raw_chest.angle_between(ch_out).to_degrees()
            );
            let [_, rel_twist, rel_roll] = (ch_out.inverse() * hip_out).to_euler_yxz();
            assert!(
                rel_roll.to_degrees().abs() < 4.0,
                "yaw={room_yaw_deg} pitch={pitch_deg}: residual lateral skew {:.2}°",
                rel_roll.to_degrees()
            );
            assert!(
                rel_twist.to_degrees().abs() < 2.0,
                "yaw={room_yaw_deg} pitch={pitch_deg}: injected axial twist {:.2}°",
                rel_twist.to_degrees()
            );
        }
    }

    #[test]
    fn lying_pelvis_relief_survives_single_and_double_leg_lifts() {
        let options = SkeletonOptions::default();
        for sign in [1.0, -1.0] {
            let flat =
                yaw(-1.2) * LocalRotation::from_axis_angle(Vector::X, sign * 88_f32.to_radians());
            let mut inputs = [InputSample::default(); BONE_COUNT];
            for bone in [
                Bone::LowerChest,
                Bone::Hip,
                Bone::LeftUpperLeg,
                Bone::RightUpperLeg,
            ] {
                inputs[bone.index()].rotation_active = true;
                inputs[bone.index()].rotation = flat;
            }
            inputs[Bone::Hip.index()].rotation =
                flat * LocalRotation::from_axis_angle(Vector::Z, 14_f32.to_radians());
            for lift in [[true, false], [false, true], [true, true]] {
                for degrees in (0..=135).step_by(5) {
                    let mut pose = inputs;
                    for ([thigh, _, _], raised) in LEGS.into_iter().zip(lift) {
                        if raised {
                            pose[thigh.index()].rotation = flat
                                * LocalRotation::from_axis_angle(
                                    Vector::X,
                                    (degrees as f32).to_radians(),
                                );
                        }
                    }
                    impute(&mut pose, &options, SeatedWeights::default());
                    let hip = pose[Bone::Hip.index()].rotation;
                    assert!(
                        hip.angle_between(flat).to_degrees() < 0.5,
                        "{sign} {lift:?} {degrees}"
                    );
                }
            }
        }
    }

    #[test]
    fn lying_pelvis_kink_relief_preserves_c_curves_leg_swings_side_lying_and_continuity() {
        let options = SkeletonOptions {
            enforce_constraints: true,
            ..SkeletonOptions::default()
        };
        let make = |pitch_deg: f32, az_offsets: [f32; 4]| {
            let mut inputs = [InputSample::default(); BONE_COUNT];
            for (bone, az_deg) in [
                Bone::UpperChest,
                Bone::Hip,
                Bone::LeftUpperLeg,
                Bone::RightUpperLeg,
            ]
            .into_iter()
            .zip(az_offsets)
            {
                inputs[bone.index()].rotation =
                    Orientation::from_axis_angle(Vector::Y, az_deg.to_radians())
                        * LocalRotation::from_axis_angle(Vector::X, pitch_deg.to_radians());
                inputs[bone.index()].rotation_active = true;
            }
            inputs[Bone::Head.index()] = inputs[Bone::UpperChest.index()];
            inputs
        };

        // Deliberate C-curve (chest 0°, hip +15°, legs +30°): opposite-side differences -> untouched.
        for (label, az) in [
            ("c_curve", [0.0_f32, 15.0, 30.0, 30.0]),
            ("leg_swing", [0.0, 0.0, 25.0, 25.0]),
        ] {
            let mut inputs = make(88.0, az);
            let raw_hip = inputs[Bone::Hip.index()].rotation;
            let lying = super::super::lying_weight(&inputs);
            ease_lying_pelvis_kink(&mut inputs, &options, lying);
            assert_eq!(
                inputs[Bone::Hip.index()].rotation.xyzw(),
                raw_hip.xyzw(),
                "{label} must remain untouched"
            );
        }

        // Side-lying must remain untouched even with a lateral hip bend.
        let side_roll = dangofbt_domain::Rotation::<
            dangofbt_domain::WorldSpace,
            dangofbt_domain::WorldSpace,
        >::from_axis_angle(Vector::Z, std::f32::consts::FRAC_PI_2);
        let mut side = make(88.0, [0.0, 20.0, 0.0, 0.0]);
        for sample in &mut side {
            if sample.rotation_active {
                sample.rotation = side_roll * sample.rotation;
            }
        }
        let raw_side_hip = side[Bone::Hip.index()].rotation;
        let lying = super::super::lying_weight(&side);
        ease_lying_pelvis_kink(&mut side, &options, lying);
        assert_eq!(side[Bone::Hip.index()].rotation.xyzw(), raw_side_hip.xyzw());

        // Continuity across d_legs crossing 0° (real C-curve <-> Z-kink boundary).
        let mut prev_hip: Option<Orientation> = None;
        for step in -20..=20 {
            let legs_deg = 20.0 + step as f32 * 0.5;
            let mut inputs = make(88.0, [0.0, 20.0, legs_deg, legs_deg]);
            impute(&mut inputs, &options, SeatedWeights::default());
            let cur = inputs[Bone::Hip.index()].rotation;
            if let Some(prev) = prev_hip {
                let jump = prev.angle_between(cur).to_degrees();
                assert!(jump < 1.5, "legs={legs_deg}°: discontinuity {jump:.2}°");
            }
            prev_hip = Some(cur);
        }
    }

    #[test]
    fn head_position_slews_optical_relock_glitches_without_lagging_squats_or_teleports() {
        let options = SkeletonOptions {
            smoothing_strength: 0.15,
            prediction_strength: 0.20,
            ..SkeletonOptions::default()
        };

        // 1. Smooth fast squat (0.9 m/s), including an 8 ms packet gap: recovers to zero lag
        // instead of self-perpetuating a slew interval.
        let mut squat = Input::default();
        let mut t_ms = 0_u64;
        for step in 0..=150_u64 {
            t_ms += if step == 0 {
                0
            } else if step == 20 {
                8
            } else {
                2
            };
            let t = pose_time(t_ms);
            let target = Position::new(0.0, 1.60 - 0.0009 * t_ms as f32, 0.0);
            squat.set_time(t);
            squat.set_position(target);
            let out = squat.resample(t, 0.002, Bone::Head, Orientation::IDENTITY, &options);
            let lag = out.position.unwrap().distance(target);
            if step > 0 && step < 20 {
                assert!(lag < 1e-4, "step {step} smooth squat lagged by {lag:.4} m");
            }
            if step >= 45 {
                assert!(
                    lag < 5e-4,
                    "step {step} post-gap smooth squat sustained lag {lag:.4} m"
                );
            }
        }

        // 2. Single-frame 15 mm optical relock impulse in 2 ms: slews smoothly across frames.
        let mut glitch = Input::default();
        let base = Position::new(0.0, 1.60, 0.0);
        for step in 0..=5_u64 {
            let t = pose_time(step * 2);
            glitch.set_time(t);
            glitch.set_position(base);
            glitch.resample(t, 0.002, Bone::Head, Orientation::IDENTITY, &options);
        }
        let snapped = Position::new(0.015, 1.60, 0.0);
        let t_glitch = pose_time(12);
        glitch.set_time(t_glitch);
        glitch.set_position(snapped);
        let first = glitch
            .resample(t_glitch, 0.002, Bone::Head, Orientation::IDENTITY, &options)
            .position
            .unwrap();
        assert!(
            first.distance(base) < 0.004,
            "15 mm optical glitch was not slewed: first step {:.4} m",
            first.distance(base)
        );
        let mut settled = first;
        for step in 7..=35_u64 {
            let t = pose_time(step * 2);
            glitch.set_time(t);
            glitch.set_position(snapped);
            settled = glitch
                .resample(t, 0.002, Bone::Head, Orientation::IDENTITY, &options)
                .position
                .unwrap();
        }
        assert!(
            settled.distance(snapped) < 0.0005,
            "slewed optical glitch did not settle: remaining {:.4} m",
            settled.distance(snapped)
        );

        // 3. Large 120 mm playspace teleport (> 60 mm) immediately (2 ms) after an active
        // glitch slew drops carryover and snaps immediately.
        let t_g2 = pose_time(72);
        glitch.set_time(t_g2);
        glitch.set_position(Position::new(0.030, 1.60, 0.0));
        glitch.resample(t_g2, 0.002, Bone::Head, Orientation::IDENTITY, &options);
        let teleported = Position::new(0.150, 1.60, 0.0);
        let t_tp = pose_time(74);
        glitch.set_time(t_tp);
        glitch.set_position(teleported);
        let tp_out = glitch
            .resample(t_tp, 0.002, Bone::Head, Orientation::IDENTITY, &options)
            .position
            .unwrap();
        assert!(
            tp_out.distance(teleported) < 1e-4,
            "large playspace teleport after glitch should snap immediately, lagged {:.4} m",
            tp_out.distance(teleported)
        );
    }

    #[test]
    fn head_position_slews_optical_staircase_and_caps_carryover_whip() {
        let options = SkeletonOptions {
            smoothing_strength: 0.25,
            prediction_strength: 0.20,
            ..SkeletonOptions::default()
        };

        // 1. 50-60 Hz optical staircase step (1.5 mm jump in 2 ms after quiet 2 ms polls)
        // slews smoothly rather than passing through in a single frame.
        let mut stair = Input::default();
        let base = Position::new(0.0, 1.60, 0.0);
        for step in 0..=4_u64 {
            let t = pose_time(step * 2);
            stair.set_time(t);
            stair.set_position(base);
            stair.resample(t, 0.002, Bone::Head, Orientation::IDENTITY, &options);
        }
        let stepped = Position::new(0.0015, 1.60, 0.0);
        let t_step = pose_time(10);
        stair.set_time(t_step);
        stair.set_position(stepped);
        let first_stair = stair
            .resample(t_step, 0.002, Bone::Head, Orientation::IDENTITY, &options)
            .position
            .unwrap();
        assert!(
            first_stair.distance(base) < 0.0006,
            "1.5 mm optical staircase step was not slewed: first step {:.4} m",
            first_stair.distance(base)
        );

        // 2. Post-rewind 30 mm snap while moving smoothly at 0.6 m/s (1.2 mm / 2 ms):
        // 500 Hz carryover must not collapse `interval` and whip mid-catchup.
        let mut catchup = Input::default();
        for step in 0..=5_u64 {
            let t = pose_time(step * 2);
            let p = Position::new(0.0, 1.20 + 0.0012 * step as f32, 0.0);
            catchup.set_time(t);
            catchup.set_position(p);
            catchup.resample(t, 0.002, Bone::Head, Orientation::IDENTITY, &options);
        }
        let mut prev_out = Position::new(0.0, 1.206, 0.0);
        let mut max_step = 0.0_f32;
        for step in 6..=45_u64 {
            let t = pose_time(step * 2);
            let target = Position::new(0.0, 1.20 + 0.030 + 0.0012 * step as f32, 0.0);
            catchup.set_time(t);
            catchup.set_position(target);
            let out = catchup
                .resample(t, 0.002, Bone::Head, Orientation::IDENTITY, &options)
                .position
                .unwrap();
            max_step = max_step.max(out.distance(prev_out));
            prev_out = out;
        }
        assert!(
            max_step < 0.0030,
            "post-rewind catchup whipped to {:.4} m in one 2 ms frame",
            max_step
        );
        let final_target = Position::new(0.0, 1.20 + 0.030 + 0.0012 * 45.0, 0.0);
        assert!(
            prev_out.distance(final_target) < 0.001,
            "post-rewind catchup failed to converge: remaining {:.4} m",
            prev_out.distance(final_target)
        );
    }

    #[test]
    fn head_ssw_filter_smooths_half_rate_staircase_and_settles_deduplicated_static_poses() {
        let options = SkeletonOptions {
            smoothing_strength: 0.15,
            prediction_strength: 0.20,
            ..SkeletonOptions::default()
        };

        // 1. Sustained 45 Hz (22 ms) SSW staircase polled at 500 Hz on a 0.8 Hz +-18 cm squat:
        // attenuates periodic step discontinuities while keeping dynamic tracking error tight.
        let mut ssw = Input::default();
        let omega = std::f32::consts::TAU * 0.8;
        let amp = 0.18_f32;
        let mut held_y = 1.40_f32;
        let mut held_v = 0.0_f32;
        let mut held_t = 0.0_f32;
        let mut prev_raw = Position::new(0.0, 1.40, 0.0);
        let mut prev_out = Position::new(0.0, 1.40, 0.0);
        let mut raw_max_step = 0.0_f32;
        let mut out_max_step = 0.0_f32;
        let mut max_track_err = 0.0_f32;
        for step in 0..=1000_u64 {
            let t_ms = step * 2;
            let t_s = t_ms as f32 * 0.001;
            let gt_y = 1.40 + amp * (omega * t_s).sin();
            let gt_v = amp * omega * (omega * t_s).cos();
            if step % 11 == 0 {
                held_y = gt_y;
                held_v = gt_v * 0.88;
                held_t = t_s;
            }
            let raw = Position::new(0.0, held_y + held_v * (t_s - held_t), 0.0);
            let t = pose_time(t_ms);
            ssw.set_time(t);
            ssw.set_position(raw);
            let out = ssw
                .resample(t, 0.002, Bone::Head, Orientation::IDENTITY, &options)
                .position
                .unwrap();
            if step >= 50 {
                raw_max_step = raw_max_step.max(raw.distance(prev_raw));
                out_max_step = out_max_step.max(out.distance(prev_out));
                max_track_err = max_track_err.max((out.0[1] - gt_y).abs());
            }
            prev_raw = raw;
            prev_out = out;
        }
        assert!(
            out_max_step < raw_max_step * 0.65,
            "SSW filter did not attenuate 45 Hz staircase steps: out={out_max_step:.4} vs raw={raw_max_step:.4}"
        );
        assert!(
            max_track_err < 0.006,
            "SSW filter lagged dynamic squat reversal too much: max_err={max_track_err:.4} m"
        );

        // 2. Deduplicated static poses (no set_position/set_time after glitch): still settles.
        let mut dedup = Input::default();
        let base = Position::new(0.0, 1.60, 0.0);
        for step in 0..=4_u64 {
            let t = pose_time(step * 2);
            dedup.set_time(t);
            dedup.set_position(base);
            dedup.resample(t, 0.002, Bone::Head, Orientation::IDENTITY, &options);
        }
        let snapped = Position::new(0.015, 1.60, 0.0);
        let t_glitch = pose_time(10);
        dedup.set_time(t_glitch);
        dedup.set_position(snapped);
        let first = dedup
            .resample(t_glitch, 0.002, Bone::Head, Orientation::IDENTITY, &options)
            .position
            .unwrap();
        assert!(first.distance(base) < 0.004);
        let mut settled = first;
        for step in 6..=40_u64 {
            let t = pose_time(step * 2);
            settled = dedup
                .resample(t, 0.002, Bone::Head, Orientation::IDENTITY, &options)
                .position
                .unwrap();
        }
        assert!(
            settled.distance(snapped) < 0.0005,
            "deduplicated static pose did not settle: remaining {:.4} m",
            settled.distance(snapped)
        );
    }

    #[test]
    fn high_rate_200hz_prediction_limits_noise_amplification_while_preserving_100hz_lead() {
        let options = SkeletonOptions {
            smoothing_strength: 0.15,
            prediction_strength: 0.20,
            ..SkeletonOptions::default()
        };

        // 100 Hz steady stream keeps full 10 ms differentiation lead.
        let mut slow = Input::default();
        let omega = 2.0_f32; // rad/s
        for step in 0..=10_u64 {
            let t = pose_time(step * 10);
            let target = yaw(omega * (step as f32 * 0.010));
            slow.set_rotation(t, target);
            slow.resample(t, 0.002, Bone::RightFoot, Orientation::IDENTITY, &options);
        }
        let slow_filter = slow.filter.as_ref().unwrap();
        let slow_lead = slow_filter.rot_target.angle_between(slow_filter.predicted);

        // 200 Hz stream with the same 0.5 deg single-packet jitter pulse amplifies less than
        // an unclamped 5 ms derivative (8 ms floor cuts single-step gain by 5/8 = 37.5%).
        let mut fast = Input::default();
        for step in 0..=10_u64 {
            let t = pose_time(step * 5);
            let target = if step == 10 {
                yaw(0.5_f32.to_radians())
            } else {
                Orientation::IDENTITY
            };
            fast.set_rotation(t, target);
            fast.resample(t, 0.002, Bone::RightFoot, Orientation::IDENTITY, &options);
        }
        let fast_filter = fast.filter.as_ref().unwrap();
        let fast_pulse_lead = fast_filter.rot_target.angle_between(fast_filter.predicted);
        // Unclamped 5 ms step would yield (0.006 / 0.005) * 0.5 = 0.60 deg; 8 ms floor yields 0.375 deg.
        let fast_deg = fast_pulse_lead.to_degrees();
        assert!(
            fast_deg > 0.30 && fast_deg < 0.42,
            "200 Hz noise pulse lead out of floored range: {fast_deg:.3} deg"
        );
        // 100 Hz lead at 2 rad/s with 0.20 prediction (6 ms * 2x carryover ~= 12 ms) stays ~0.024 rad.
        assert!(
            slow_lead > 0.020 && slow_lead < 0.028,
            "100 Hz steady lead drifted unexpectedly: {:.4} rad",
            slow_lead
        );
    }
}
