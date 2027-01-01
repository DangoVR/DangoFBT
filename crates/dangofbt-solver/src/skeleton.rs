mod colliders;
mod fingers;
mod glove;
mod input;
mod kinematics;
mod leg_tweaks;
#[cfg(test)]
mod opposed_tests;
#[cfg(test)]
mod seated_tests;
mod support;
#[cfg(test)]
mod support_tests;

use std::time::Duration;

use dangofbt_domain::{
    BONE_COUNT, Bone, BoneSpace, BoneState, FALLBACK_OBS_HAND, FALLBACK_OBS_LOWER_ARM,
    FALLBACK_OBS_SHOULDER, FALLBACK_OBS_TORSO, FALLBACK_OBS_UPPER_ARM, FallbackArmAnchor, Metres,
    Point, PoseTime, Rotation, SkeletonProportions, Vector, WorldSpace,
};

pub use self::glove::GloveSegment;
use self::input::{Input, InputSample};
use self::kinematics::{Geometry, HandVelocityHistory, VelocityHistory};
use self::leg_tweaks::{Localizer, SkatingCorrection, SkatingFrame};

type Orientation = Rotation<BoneSpace, WorldSpace>;
type LocalRotation = Rotation<BoneSpace, BoneSpace>;
type Displacement = Vector<WorldSpace>;
type Position = Point<WorldSpace>;
type Targets = [Option<Position>; BONE_COUNT];

pub(crate) const LEGS: [[Bone; 3]; 2] = [
    [Bone::LeftUpperLeg, Bone::LeftLowerLeg, Bone::LeftFoot],
    [Bone::RightUpperLeg, Bone::RightLowerLeg, Bone::RightFoot],
];
const SPINE: [Bone; 7] = [
    Bone::Head,
    Bone::Neck,
    Bone::UpperChest,
    Bone::LowerChest,
    Bone::UpperWaist,
    Bone::LowerWaist,
    Bone::Hip,
];

/// Joint range-of-motion constraint profile used when `enforce_constraints` is enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, bincode::Encode, bincode::Decode)]
pub enum JointConstraintMode {
    /// Decoupled anatomical limits (AAOS / Norkin & White ROM + VR margins) and post-IK ankle re-constraint.
    #[default]
    Anatomical,
    /// SlimeVR constraint cones with the finger angles corrected to radians.
    Classic,
}

/// Tuning for input resampling and optional pose processors, with server defaults.
#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub struct SkeletonOptions {
    pub floor_clip: bool,
    pub skating_correction: bool,
    pub toe_snap: bool,
    pub foot_plant: bool,
    pub mocap_mode: bool,
    pub use_tracker_positions: bool,
    pub enforce_constraints: bool,
    pub constraint_mode: JointConstraintMode,
    pub adaptive_smoothing: bool,
    pub smoothing_strength: f32,
    pub prediction_strength: f32,
    pub spine_curvature: f32,
    pub spine_upper_to_lower: f32,
    pub upper_legs_twist: f32,
    pub skating_strength: f32,
    /// Per-thigh lateral adjustment in degrees; positive moves both knees outward.
    pub knee_separation_deg: f32,
    /// Standing lower-leg valgus(+)/varus(-) compensation in degrees `[left, right]`.
    pub knee_valgus_standing_deg: [f32; 2],
    /// 90°-bent-knee lower-leg valgus(+)/varus(-) compensation in degrees `[left, right]`.
    pub knee_valgus_bent_deg: [f32; 2],
}

impl Default for SkeletonOptions {
    fn default() -> Self {
        Self {
            floor_clip: true,
            skating_correction: true,
            toe_snap: true,
            foot_plant: true,
            mocap_mode: false,
            use_tracker_positions: true,
            enforce_constraints: true,
            constraint_mode: JointConstraintMode::Anatomical,
            adaptive_smoothing: true,
            smoothing_strength: 0.15,
            prediction_strength: 0.20,
            spine_curvature: 0.75,
            spine_upper_to_lower: 0.5,
            upper_legs_twist: 0.85,
            skating_strength: 0.5,
            knee_separation_deg: 0.0,
            knee_valgus_standing_deg: [0.0, 0.0],
            knee_valgus_bent_deg: [0.0, 0.0],
        }
    }
}

/// The 13 spine and leg bones observed/imputed by the AutoBone pipeline.
pub const AUTOBONE_BONES: [Bone; 13] = [
    Bone::Head,
    Bone::Neck,
    Bone::UpperChest,
    Bone::LowerChest,
    Bone::UpperWaist,
    Bone::LowerWaist,
    Bone::Hip,
    Bone::LeftUpperLeg,
    Bone::LeftLowerLeg,
    Bone::LeftFoot,
    Bone::RightUpperLeg,
    Bone::RightLowerLeg,
    Bone::RightFoot,
];

/// Runs the production spine/neck/foot imputation and joint observation constraints on a single
/// source-synchronized AutoBone frame without disturbing the live [`SkeletonSolver`] filter state.
#[must_use]
pub fn impute_autobone_frame(
    raw_rotations: &[Option<Rotation<BoneSpace, WorldSpace>>; 13],
    options: &SkeletonOptions,
) -> [Rotation<BoneSpace, WorldSpace>; 13] {
    let mut samples = [InputSample::default(); BONE_COUNT];
    for (bone, rotation) in AUTOBONE_BONES
        .into_iter()
        .zip(raw_rotations.iter().copied())
    {
        if let Some(rotation) = rotation {
            let sample = &mut samples[bone.index()];
            sample.rotation = rotation;
            sample.rotation_active = true;
        }
    }
    input::impute(&mut samples, options, input::SeatedWeights::default());
    std::array::from_fn(|i| samples[AUTOBONE_BONES[i].index()].rotation)
}

/// Evaluates production pure FK (`kinematics::build_all`, without IK or leg tweaks) and returns
/// the resulting `[left_lower_leg.tail, right_lower_leg.tail]`.
#[cfg(test)]
pub(crate) fn pure_fk_lower_leg_tails(
    proportions: SkeletonProportions,
    head_position: Point<WorldSpace>,
    rotations: &[Rotation<BoneSpace, WorldSpace>; 13],
) -> [Point<WorldSpace>; 2] {
    let geometry = Bone::ALL.map(|bone| Geometry::new(proportions, bone));
    let mut samples = [InputSample::default(); BONE_COUNT];
    for (bone, rotation) in AUTOBONE_BONES.into_iter().zip(rotations.iter().copied()) {
        let sample = &mut samples[bone.index()];
        sample.rotation = rotation;
        sample.rotation_active = true;
    }
    let mut bones = [BoneState::DEFAULT; BONE_COUNT];
    kinematics::build_all(&mut bones, &geometry, &samples, head_position);
    [
        bones[Bone::LeftLowerLeg.index()].tail,
        bones[Bone::RightLowerLeg.index()].tail,
    ]
}

const PAUSED_BODY_START: usize = Bone::UpperChest.index();

const FALLBACK_ARMS: [[Bone; 4]; 2] = [
    [
        Bone::LeftShoulder,
        Bone::LeftUpperArm,
        Bone::LeftLowerArm,
        Bone::LeftHand,
    ],
    [
        Bone::RightShoulder,
        Bone::RightUpperArm,
        Bone::RightLowerArm,
        Bone::RightHand,
    ],
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
enum FloorSource {
    Uncalibrated,
    Absolute,
    Inferred,
}

/// Transient downward floor-reset allowance accumulated from explicit height edits since the last
/// floor calibration. Omitted from DANGO checkpoints like `HeadSswFilter` and `SeatedBlend`.
#[derive(Debug, Clone, Copy, Default)]
struct FloorHeightEditAllowance(f32);

impl bincode::Encode for FloorHeightEditAllowance {
    fn encode<E: bincode::enc::Encoder>(
        &self,
        _encoder: &mut E,
    ) -> Result<(), bincode::error::EncodeError> {
        Ok(())
    }
}

impl<C> bincode::Decode<C> for FloorHeightEditAllowance {
    fn decode<D: bincode::de::Decoder<Context = C>>(
        _decoder: &mut D,
    ) -> Result<Self, bincode::error::DecodeError> {
        Ok(Self::default())
    }
}

bincode::impl_borrow_decode!(FloorHeightEditAllowance);

/// Contiguous zero-allocation 61-bone forward/inverse kinematics solver.
const OUTPUT_VELOCITY_STAGE2_TAU_SECS: f32 = 0.025;

fn smooth_body_output_velocities(
    bones: &mut [BoneState; BONE_COUNT],
    prev_vel: &[(Displacement, Displacement); BONE_COUNT],
    had_history: &[bool; BONE_COUNT],
    dt: f32,
) {
    if dt <= 0.0 || dt > 0.1 {
        return;
    }
    let alpha = 1.0 - (-dt / OUTPUT_VELOCITY_STAGE2_TAU_SECS).exp();
    for bone in [
        Bone::UpperChest,
        Bone::LowerChest,
        Bone::UpperWaist,
        Bone::LowerWaist,
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::RightUpperLeg,
        Bone::LeftLowerLeg,
        Bone::RightLowerLeg,
        Bone::LeftFoot,
        Bone::RightFoot,
    ] {
        let idx = bone.index();
        if !had_history[idx] {
            continue;
        }
        let state = &mut bones[idx];
        let linear = prev_vel[idx].0.lerp(state.linear_velocity, alpha);
        let angular = prev_vel[idx].1.lerp(state.angular_velocity, alpha);
        if linear.0.into_iter().chain(angular.0).all(f32::is_finite) {
            state.linear_velocity = linear;
            state.angular_velocity = angular;
        }
    }
}

#[derive(Debug, Clone, bincode::Encode, bincode::Decode)]
pub struct SkeletonSolver {
    pub options: SkeletonOptions,
    geometry: [Geometry; BONE_COUNT],
    eye_height: f32,
    floor: f32,
    floor_source: FloorSource,
    floor_height_edit_allowance: FloorHeightEditAllowance,
    initial_head: Option<Position>,
    inputs: [Input; BONE_COUNT],
    seated: input::SeatedBlend,
    supine_foot_twists: [Option<crate::resets::SupineFootTwist>; 2],
    supine_foot_blend: [f32; 2],
    supine_foot_ramp_elapsed_s: [f32; 2],
    hand_imu_inputs: [Input; 2],
    hand_controller_active: [bool; 2],
    glove: Vec<GloveSegment>,
    controller_glove: [u16; 2],
    glove_references: [glove::Reference; 2],
    seed_rotations: [Orientation; BONE_COUNT],
    fk_velocity: VelocityHistory,
    ik_velocity: VelocityHistory,
    fallback_hand_velocity: HandVelocityHistory,
    last_hand_dependencies: [u64; 2],
    last_fallback_arms: [Option<FallbackArmAnchor>; 2],
    last_wrist_dependencies: [u64; 2],
    last_elbow_dependencies: [u64; 2],
    last_had_explicit_head_position: bool,
    last_fallback_hands: [Option<BoneState>; 2],
    localizer: Localizer,
    skating: SkatingCorrection,
    knee_contacts: [leg_tweaks::KneeContact; 2],
    last_poles: [Option<Vector<WorldSpace>>; 4],
    paused: bool,
    frozen_body: Option<[InputSample; BONE_COUNT - PAUSED_BODY_START]>,
    leg_tweaks_suppressed: bool,
    published: [BoneState; BONE_COUNT],
}

impl SkeletonSolver {
    /// Retains the initial publication, using canonical proportions for unspecified bones.
    #[must_use]
    pub fn new(initial_pose: [BoneState; BONE_COUNT]) -> Self {
        let proportions = SkeletonProportions::DEFAULT;
        let mut geometry = Bone::ALL.map(|bone| Geometry::new(proportions, bone));
        for (offset, initial) in geometry.iter_mut().zip(&initial_pose) {
            if initial.length.0 > 0.0 && offset.length.0 > 0.0 {
                offset.tail = offset.tail.scale(initial.length.0 / offset.length.0);
                offset.length = initial.length;
            }
        }
        let seed_rotations = Bone::ALL.map(|bone| {
            let i = bone.index();
            let initial = &initial_pose[i];
            if *initial == BoneState::DEFAULT {
                Orientation::IDENTITY
            } else {
                initial.geometric_orientation * geometry[i].orientation_offset.inverse()
            }
        });
        let eye_height = proportions.eye_height().0;
        let initial_head = (initial_pose[0] != BoneState::DEFAULT).then_some(initial_pose[0].head);
        Self {
            options: SkeletonOptions::default(),
            geometry,
            eye_height,
            floor: initial_head.map_or(0.0, |head| head.0[1] - eye_height),
            floor_source: if initial_head.is_some() {
                FloorSource::Inferred
            } else {
                FloorSource::Uncalibrated
            },
            floor_height_edit_allowance: FloorHeightEditAllowance::default(),
            initial_head,
            inputs: std::array::from_fn(|_| Input::default()),
            seated: input::SeatedBlend::default(),
            supine_foot_twists: [None; 2],
            supine_foot_blend: [0.0; 2],
            supine_foot_ramp_elapsed_s: [0.0; 2],
            hand_imu_inputs: [Input::default(), Input::default()],
            hand_controller_active: [false; 2],
            glove: Vec::new(),
            controller_glove: [0; 2],
            glove_references: [glove::Reference::default(); 2],
            seed_rotations,
            fk_velocity: VelocityHistory::default(),
            ik_velocity: VelocityHistory::default(),
            fallback_hand_velocity: HandVelocityHistory::default(),
            last_hand_dependencies: [0; 2],
            last_fallback_arms: [None; 2],
            last_wrist_dependencies: [0; 2],
            last_elbow_dependencies: [0; 2],
            last_had_explicit_head_position: false,
            last_fallback_hands: [None; 2],
            localizer: Localizer::default(),
            skating: SkatingCorrection::default(),
            knee_contacts: [leg_tweaks::KneeContact::default(); 2],
            last_poles: [None; 4],
            paused: false,
            frozen_body: None,
            leg_tweaks_suppressed: false,
            published: initial_pose,
        }
    }

    /// Supplies a mounted tracker orientation on the pose-resampling clock.
    pub fn set_rotation(&mut self, bone: Bone, at: PoseTime, rotation: Orientation) {
        self.inputs[bone.index()].set_rotation(at, rotation);
    }

    /// Applies an in-place calibration/heading correction without triggering prediction extrapolation.
    pub fn adjust_rotation_calibration(&mut self, bone: Bone, rotation: Orientation) {
        self.inputs[bone.index()].adjust_rotation_calibration(rotation);
    }

    /// Supplies a world position. Head position roots FK; limb positions supply IK targets.
    pub fn set_position(&mut self, bone: Bone, position: Position) {
        self.inputs[bone.index()].set_position(position);
    }

    /// Supplies a pose-time position when there is no simultaneous rotation observation.
    pub fn set_position_at(&mut self, bone: Bone, at: PoseTime, position: Position) {
        let input = &mut self.inputs[bone.index()];
        input.set_position(position);
        input.set_time(at);
    }

    /// Supplies calibrated acceleration for filtering, localization, and skating correction.
    pub fn set_acceleration(&mut self, bone: Bone, acceleration: Displacement) {
        self.inputs[bone.index()].set_acceleration(acceleration);
    }

    /// Removes a bone's positional observation while preserving any active orientation.
    pub fn clear_position(&mut self, bone: Bone) {
        self.inputs[bone.index()].clear_position();
    }

    /// Removes a bone's observations and resampling history, restoring inferred input.
    pub fn clear_input(&mut self, bone: Bone) {
        self.inputs[bone.index()] = Input::default();
        if bone == Bone::Head {
            self.clear_supine_foot_reset();
        } else if let Some(side) = LEGS.iter().position(|leg| leg.contains(&bone)) {
            self.supine_foot_twists[side] = None;
            self.supine_foot_blend[side] = 0.0;
            self.supine_foot_ramp_elapsed_s[side] = 0.0;
            self.knee_contacts[side] = leg_tweaks::KneeContact::default();
        }
    }

    /// Replaces the previous local foot offsets without changing tracker calibration.
    pub fn apply_supine_foot_reset(&mut self, resets: &crate::ResetsManager) {
        let prev = self.supine_foot_twists;
        self.supine_foot_twists = resets.supine_foot_twists;
        for side in 0..2 {
            if let Some(twist) = self.supine_foot_twists[side] {
                if twist.smooth_duration_s > 0.0 && prev[side].is_none() {
                    self.supine_foot_blend[side] = 0.0;
                    self.supine_foot_ramp_elapsed_s[side] = 0.0;
                } else {
                    self.supine_foot_blend[side] = 1.0;
                    self.supine_foot_ramp_elapsed_s[side] = twist.smooth_duration_s;
                }
            } else {
                self.supine_foot_blend[side] = 0.0;
                self.supine_foot_ramp_elapsed_s[side] = 0.0;
            }
        }
    }

    /// Discards the offsets when the pose or the calibrated sources change.
    pub fn clear_supine_foot_reset(&mut self) {
        self.supine_foot_twists = [None; 2];
        self.supine_foot_blend = [0.0; 2];
        self.supine_foot_ramp_elapsed_s = [0.0; 2];
    }

    fn apply_supine_foot_twists(&mut self, samples: &mut [InputSample; BONE_COUNT], dt: f32) {
        const EXIT_FADE_S: f32 = 0.20;
        if self.supine_foot_twists == [None; 2] {
            return;
        }
        let torso = SPINE
            .iter()
            .rev()
            .map(|bone| &samples[bone.index()])
            .find(|sample| sample.rotation_active);
        let supine =
            torso.is_some_and(|sample| sample.rotation.rotate_vector(Vector::Z).0[1] <= -0.55);
        let torso_up_y = torso.map_or(0.0, |sample| sample.rotation.rotate_vector(Vector::Y).0[1]);
        for (side, [thigh, shin, foot]) in LEGS.into_iter().enumerate() {
            let Some(twist) = self.supine_foot_twists[side] else {
                continue;
            };
            let source = if samples[foot.index()].rotation_active {
                foot
            } else {
                shin
            };
            let sample = &samples[source.index()];
            // Hard-clear immediately on source/tracker topology changes.
            if source != twist.source
                || !sample.rotation_active
                || [thigh, shin, foot]
                    .iter()
                    .any(|b| samples[b.index()].position.is_some())
            {
                self.supine_foot_twists[side] = None;
                self.supine_foot_blend[side] = 0.0;
                self.supine_foot_ramp_elapsed_s[side] = 0.0;
                continue;
            }
            // A supine leg can lift or fold. Seated offsets last only while torso is seated/upright
            // and both leg segments stay forward-extended face-up (excluding side-lying and prone).
            let extended = || {
                let upper = &samples[thigh.index()];
                let lower = &samples[shin.index()];
                let a = upper.rotation.rotate_vector(Vector::Y);
                let b = lower.rotation.rotate_vector(Vector::Y);
                let a_back_y = upper.rotation.rotate_vector(Vector::Z).0[1];
                let b_back_y = lower.rotation.rotate_vector(Vector::Z).0[1];
                torso_up_y >= 0.35
                    && upper.rotation_active
                    && lower.rotation_active
                    && samples[Bone::Head.index()].position.is_some()
                    && a.0[1].abs() < 0.68
                    && b.0[1].abs() < 0.68
                    && a_back_y < -0.25
                    && b_back_y < -0.25
                    && a.dot(b) > 0.0
            };
            let active = supine || extended();
            if active {
                if twist.smooth_duration_s > 0.0 && self.supine_foot_blend[side] < 1.0 {
                    self.supine_foot_ramp_elapsed_s[side] = (self.supine_foot_ramp_elapsed_s[side]
                        + dt.max(0.0))
                    .min(twist.smooth_duration_s);
                    let u = (self.supine_foot_ramp_elapsed_s[side] / twist.smooth_duration_s)
                        .clamp(0.0, 1.0);
                    self.supine_foot_blend[side] = u * u;
                } else {
                    self.supine_foot_blend[side] = 1.0;
                }
            } else {
                let next = if dt > 0.0 {
                    (self.supine_foot_blend[side] - dt / EXIT_FADE_S).max(0.0)
                } else {
                    0.0
                };
                self.supine_foot_blend[side] = next;
                if next <= 0.0 {
                    self.supine_foot_twists[side] = None;
                    self.supine_foot_ramp_elapsed_s[side] = 0.0;
                    continue;
                }
            }
            let shin_rot = (source == foot && samples[shin.index()].rotation_active)
                .then_some(samples[shin.index()].rotation);
            samples[foot.index()].rotation =
                twist.apply_weighted(sample.rotation, shin_rot, self.supine_foot_blend[side]);
            samples[foot.index()].rotation_active = true;
        }
    }

    /// Supplies a physical wearable hand IMU orientation on the dedicated wrist IMU lane
    /// (`side`: `0` = LeftHand, `1` = RightHand). Used for pure-IMU fallback FK at all times
    /// and for the main skeleton whenever the controller lane is not active.
    pub fn set_hand_imu_rotation(&mut self, side: usize, at: PoseTime, rotation: Orientation) {
        if let Some(input) = self.hand_imu_inputs.get_mut(side) {
            input.set_rotation(at, rotation);
        }
    }

    /// Applies an in-place calibration/heading correction on the dedicated wrist IMU lane.
    pub fn adjust_hand_imu_rotation_calibration(&mut self, side: usize, rotation: Orientation) {
        if let Some(input) = self.hand_imu_inputs.get_mut(side) {
            input.adjust_rotation_calibration(rotation);
        }
    }

    /// Supplies calibrated acceleration on the dedicated wrist IMU lane.
    pub fn set_hand_imu_acceleration(&mut self, side: usize, acceleration: Displacement) {
        if let Some(input) = self.hand_imu_inputs.get_mut(side) {
            input.set_acceleration(acceleration);
        }
    }

    /// Clears the dedicated wrist IMU lane and its fallback velocity history.
    pub fn clear_hand_imu(&mut self, side: usize) {
        if let Some(input) = self.hand_imu_inputs.get_mut(side) {
            *input = Input::default();
        }
        self.fallback_hand_velocity.clear_side(side);
    }

    /// Resets the fallback hand velocity differentiator for `side` after a source discontinuity.
    pub fn reset_fallback_hand_velocity(&mut self, side: usize) {
        self.fallback_hand_velocity.clear_side(side);
    }

    /// Selects whether the external controller lane drives the main skeleton wrist for `side`.
    /// Clears stale arm IK poles on every source switch and purges the controller input lane
    /// whenever switching away from the controller so no pre-occlusion IK target can linger.
    pub fn set_hand_controller_active(&mut self, side: usize, active: bool) {
        let Some(flag) = self.hand_controller_active.get_mut(side) else {
            return;
        };
        if *flag != active {
            *flag = active;
            self.last_poles[2 + side] = None;
            if !active {
                let bone = if side == 0 {
                    Bone::LeftHand
                } else {
                    Bone::RightHand
                };
                self.inputs[bone.index()] = Input::default();
            }
        }
    }

    /// Reports whether rotation and position inputs are currently active for `bone`.
    #[must_use]
    pub fn has_active_input(&self, bone: Bone) -> (bool, bool) {
        if let Some(side) = match bone {
            Bone::LeftHand => Some(0usize),
            Bone::RightHand => Some(1usize),
            _ => None,
        } && !self.hand_controller_active[side]
            && self.hand_imu_inputs[side].is_active().0
        {
            return self.hand_imu_inputs[side].is_active();
        }
        self.inputs[bone.index()].is_active()
    }

    /// Applies new proportions while retaining observations in their existing coordinate frame.
    pub fn set_proportions(&mut self, proportions: SkeletonProportions) {
        self.clear_supine_foot_reset();
        self.geometry = Bone::ALL.map(|bone| Geometry::new(proportions, bone));
        let eye_height = proportions.eye_height().0;
        if self.floor_source == FloorSource::Inferred {
            self.floor += self.eye_height - eye_height;
        }
        self.eye_height = eye_height;
        self.initial_head = None;
        self.reset_filters();
    }

    /// Current resolved standing eye height of the active proportions.
    #[must_use]
    pub const fn eye_height(&self) -> Metres {
        Metres(self.eye_height)
    }

    /// Reconciles floor calibration after a non-VR height/proportion edit changes `eye_height`.
    ///
    /// Records the magnitude of the height change so the next standing Full Reset can safely
    /// lower a stale floor without weakening seated-reset protection, and immediately lowers
    /// an absolute or uncalibrated floor if an upright standing headset's feet would otherwise
    /// sink underground into a squat/sitting pose.
    pub fn on_height_edited(&mut self, previous_eye_height: f32) -> bool {
        let delta_abs = (self.eye_height - previous_eye_height).abs();
        if !delta_abs.is_finite() || delta_abs <= 1e-4 {
            return false;
        }
        self.floor_height_edit_allowance.0 =
            (self.floor_height_edit_allowance.0 + delta_abs).min(1.5);
        let head_input = &self.inputs[Bone::Head.index()];
        let Some(head) = head_input.position() else {
            return false;
        };
        if head_input
            .active_rotation()
            .is_some_and(|rot| rot.rotate_vector(Vector::Y).0[1] < 0.75)
        {
            return false;
        }
        let was_standing = head.0[1] - previous_eye_height >= self.floor - 0.15;
        let proposed = head.0[1] - self.eye_height;
        if !was_standing || proposed >= self.floor - 0.02 {
            return false;
        }
        match self.floor_source {
            FloorSource::Absolute => {
                self.set_inferred_floor_level(Metres(proposed), Metres(self.eye_height));
                true
            }
            FloorSource::Uncalibrated => {
                self.floor = proposed;
                false
            }
            FloorSource::Inferred => false,
        }
    }

    /// Current absolute ground height used for leg tweaks and head position fallback.
    #[must_use]
    pub const fn floor_level(&self) -> Metres {
        Metres(self.floor)
    }

    /// Reports whether the ground height has been explicitly calibrated by height or full reset.
    #[must_use]
    pub const fn floor_level_calibrated(&self) -> bool {
        !matches!(self.floor_source, FloorSource::Uncalibrated)
    }

    /// Eye height used to infer the current floor, absent for independent measurements.
    #[must_use]
    pub fn inferred_floor_eye_height(&self) -> Option<Metres> {
        (self.floor_source == FloorSource::Inferred).then_some(Metres(self.eye_height))
    }

    /// Sets the absolute ground height for leg tweaks and the head position fallback.
    pub fn set_floor_level(&mut self, level: Metres) {
        self.floor = level.0;
        self.floor_source = FloorSource::Absolute;
        self.floor_height_edit_allowance.0 = 0.0;
        self.skating = SkatingCorrection::default();
        self.localizer.clear_raised_knees();
        self.knee_contacts = [leg_tweaks::KneeContact::default(); 2];
    }

    /// Restores a headset-derived floor even if proportions changed before the tracker reconnected.
    pub fn set_inferred_floor_level(&mut self, level: Metres, prior_eye_height: Metres) {
        self.floor = level.0 + (prior_eye_height.0 - self.eye_height);
        self.floor_source = FloorSource::Inferred;
        self.floor_height_edit_allowance.0 = 0.0;
        self.skating = SkatingCorrection::default();
        self.localizer.clear_raised_knees();
        self.knee_contacts = [leg_tweaks::KneeContact::default(); 2];
    }

    /// Recomputes floor height from the latest positional headset and current eye height.
    pub fn reset_floor_level(&mut self) {
        if let Some(head) = self.inputs[Bone::Head.index()].position() {
            let level = Metres(head.0[1] - self.eye_height);
            self.set_inferred_floor_level(level, Metres(self.eye_height));
        }
    }

    /// Infers the floor from a standing headset, preserving an independent measurement across
    /// small posture or profile offsets while recovering from upward shifts over 15 cm or
    /// downward shifts that would sink standing feet underground.
    /// Rejects missing positions, steep head tilts and seated drops beyond the standing guard.
    pub fn reset_floor_level_if_standing(
        &mut self,
        pre_reset_head_rotation: Option<Orientation>,
    ) -> bool {
        self.reset_floor_level_if_standing_with_posture(pre_reset_head_rotation, false)
    }

    /// Variant of [`Self::reset_floor_level_if_standing`] that also accepts physical standing
    /// confirmation from previously calibrated vertical thigh trackers (`thighs_upright`).
    pub fn reset_floor_level_if_standing_with_posture(
        &mut self,
        pre_reset_head_rotation: Option<Orientation>,
        thighs_upright: bool,
    ) -> bool {
        let head_input = &self.inputs[Bone::Head.index()];
        let Some(head) = head_input.position() else {
            return false;
        };
        if pre_reset_head_rotation
            .or_else(|| head_input.active_rotation())
            .is_some_and(|rot| rot.rotate_vector(Vector::Y).0[1] < 0.75)
        {
            return false;
        }
        let proposed = head.0[1] - self.eye_height;
        let max_drop = 0.25 + self.floor_height_edit_allowance.0;
        if self.floor_source == FloorSource::Absolute {
            // Preserve controller-measured floors across small posture or profile differences
            // when feet stay above the floor, but recover on large upward playspace shifts or
            // when standing feet would sink below the floor into a squat/sitting pose.
            let below_floor = proposed < self.floor - 0.02
                && (thighs_upright || proposed >= self.floor - max_drop);
            if proposed <= self.floor + 0.15 && !below_floor {
                return false;
            }
        }
        if self.floor_level_calibrated() && !thighs_upright && proposed < self.floor - max_drop {
            return false;
        }
        self.set_inferred_floor_level(Metres(proposed), Metres(self.eye_height));
        true
    }

    /// Clears kinematic and resampling history after calibration or a continuity break.
    pub fn reset_filters(&mut self) {
        self.seated = input::SeatedBlend::default();
        self.glove_references = [glove::Reference::default(); 2];
        for input in &mut self.inputs {
            input.reset_filter();
        }
        for input in &mut self.hand_imu_inputs {
            input.reset_filter();
        }
        self.fk_velocity = VelocityHistory::default();
        self.ik_velocity = VelocityHistory::default();
        self.fallback_hand_velocity = HandVelocityHistory::default();
        self.localizer = Localizer::default();
        self.skating = SkatingCorrection::default();
        self.knee_contacts = [leg_tweaks::KneeContact::default(); 2];
        self.last_poles = [None; 4];
    }

    /// Clears kinematic and resampling history while preserving mocap `localizer.root`.
    pub fn reset_filters_preserving_root(&mut self) {
        let root = self.localizer.root;
        self.reset_filters();
        self.localizer.root = root;
    }

    /// Freezes the processed body pose after the next solve while head and neck stay live.
    pub fn set_paused(&mut self, paused: bool) {
        if self.paused != paused {
            self.seated = input::SeatedBlend::default();
            self.glove_references = [glove::Reference::default(); 2];
            self.paused = paused;
            self.frozen_body = None;
        }
    }

    /// Temporarily suppresses leg tweaks (e.g. during proportions calibration)
    /// without mutating persistent `SkeletonOptions`.
    pub fn set_leg_tweaks_suppressed(&mut self, suppressed: bool) {
        self.leg_tweaks_suppressed = suppressed;
    }

    /// Returns whether leg tweaks are currently temporarily suppressed.
    #[must_use]
    pub const fn leg_tweaks_suppressed(&self) -> bool {
        self.leg_tweaks_suppressed
    }

    /// Recenters mocap self-localization back to XZ origin while preserving current head height.
    pub fn recenter_mocap(&mut self) {
        let current_y = self.localizer.root.map(|root| root.0[1]);
        if self.localizer.raised_knees().is_some() {
            self.knee_contacts = [leg_tweaks::KneeContact::default(); 2];
        }
        self.localizer = Localizer::default();
        self.skating.clear();
        if let Some(y) = current_y {
            self.localizer.root = Some(Point::new(0.0, y, 0.0));
            self.fk_velocity = VelocityHistory::default();
            self.ik_velocity = VelocityHistory::default();
            self.fallback_hand_velocity = HandVelocityHistory::default();
        }
    }

    /// Runs resampling, FK, floor and limb target processing, constrained CCD IK,
    /// and orientation-only upper-leg twist in that order.
    pub fn step(&mut self, at: PoseTime, dt: Duration) -> &[BoneState; BONE_COUNT] {
        let dt = dt.as_secs_f32();
        let prev_output_vel = self
            .published
            .map(|bone| (bone.linear_velocity, bone.angular_velocity));
        let had_ik_velocity = std::array::from_fn(|i| self.ik_velocity.has_sample(i));
        let mut samples;
        let root;
        if let Some(frozen) = self.frozen_body {
            samples = [InputSample::default(); BONE_COUNT];
            for (i, sample) in samples[..PAUSED_BODY_START].iter_mut().enumerate() {
                *sample = self.inputs[i].resample(
                    at,
                    dt,
                    Bone::ALL[i],
                    self.seed_rotations[i],
                    &self.options,
                );
            }
            samples[PAUSED_BODY_START..].copy_from_slice(&frozen);
            self.last_had_explicit_head_position = samples[Bone::Head.index()].position.is_some();
            input::impute_paused_head_neck(&mut samples, &self.options);

            let explicit_head = samples[Bone::Head.index()].position;
            let default_root = explicit_head
                .or(self.initial_head)
                .unwrap_or_else(|| Point::new(0.0, self.floor + self.eye_height, 0.0));
            root = if self.options.mocap_mode && explicit_head.is_none() {
                self.localizer.root.unwrap_or(default_root)
            } else {
                if self.localizer.root.is_some() {
                    self.localizer = Localizer::default();
                }
                default_root
            };
            self.localizer.clear_raised_knees();
            kinematics::build_all(&mut self.published, &self.geometry, &samples, root);
        } else {
            samples = std::array::from_fn(|i| {
                let bone = Bone::ALL[i];
                if let Some(side) = match bone {
                    Bone::LeftHand => Some(0usize),
                    Bone::RightHand => Some(1usize),
                    _ => None,
                } {
                    if self.hand_controller_active[side] {
                        self.inputs[i].resample(at, dt, bone, self.seed_rotations[i], &self.options)
                    } else if self.hand_imu_inputs[side].is_active().0 {
                        self.hand_imu_inputs[side].resample(
                            at,
                            dt,
                            bone,
                            self.seed_rotations[i],
                            &self.options,
                        )
                    } else {
                        self.inputs[i].resample(at, dt, bone, self.seed_rotations[i], &self.options)
                    }
                } else {
                    self.inputs[i].resample(at, dt, bone, self.seed_rotations[i], &self.options)
                }
            });
            let raw_hand_rotations = [
                samples[Bone::LeftHand.index()]
                    .rotation_active
                    .then_some(samples[Bone::LeftHand.index()].rotation),
                samples[Bone::RightHand.index()]
                    .rotation_active
                    .then_some(samples[Bone::RightHand.index()].rotation),
            ];
            self.apply_supine_foot_twists(&mut samples, dt);
            let post_ik_feet = (self.options.enforce_constraints
                && self.options.constraint_mode == JointConstraintMode::Anatomical)
                .then(|| {
                    LEGS.map(|[_, _, foot]| {
                        let sample = &samples[foot.index()];
                        sample.rotation_active.then_some(sample.rotation)
                    })
                });
            self.last_had_explicit_head_position = samples[Bone::Head.index()].position.is_some();
            self.apply_glove(&mut samples);
            let seated = self.seated.update(&samples, &self.options, dt);
            let lying = input::impute(&mut samples, &self.options, seated);

            let explicit_head = samples[Bone::Head.index()].position;
            let default_root = explicit_head
                .or(self.initial_head)
                .unwrap_or_else(|| Point::new(0.0, self.floor + self.eye_height, 0.0));
            let mut solved_root = if self.options.mocap_mode && explicit_head.is_none() {
                self.localizer.root.unwrap_or(default_root)
            } else {
                default_root
            };
            kinematics::build_all(&mut self.published, &self.geometry, &samples, solved_root);
            self.fk_velocity.update(&mut self.published, dt);

            if self.options.mocap_mode && explicit_head.is_none() {
                if self.localizer.raised_knees().is_some() {
                    self.knee_contacts = [leg_tweaks::KneeContact::default(); 2];
                }
                self.localizer.clear_raised_knees();
                let travel = self.localizer.travel(
                    at,
                    dt,
                    self.floor,
                    &self.geometry,
                    &samples,
                    &self.published,
                );
                solved_root = solved_root + travel;
                self.localizer.root = Some(solved_root);
                for bone in &mut self.published {
                    bone.head = bone.head + travel;
                    bone.tail = bone.tail + travel;
                }
            } else if self.localizer.root.is_some() {
                self.localizer = Localizer::default();
            }
            root = solved_root;

            let clip_floor = !self.leg_tweaks_suppressed && self.options.floor_clip;
            if !self.leg_tweaks_suppressed {
                self.apply_untracked_foot_attitude(&mut samples, root, None);
            }
            let mut targets =
                kinematics::positional_targets(&samples, self.options.use_tracker_positions);
            let positional_legs = LEGS.map(|[_, shin, _]| targets[shin.index()].is_some());
            let constraint_mode = if self.options.enforce_constraints {
                self.options.constraint_mode
            } else {
                JointConstraintMode::Classic
            };
            let free = clip_floor
                && explicit_head.is_some()
                && LEGS.iter().all(|[thigh, shin, _]| {
                    targets[thigh.index()].is_none() && targets[shin.index()].is_none()
                });
            if clip_floor && explicit_head.is_some() {
                if free && self.floor_level_calibrated() && !self.paused && lying == 0.0 {
                    self.update_raised_knees(&samples, dt);
                } else {
                    if self.localizer.raised_knees().is_some() {
                        self.knee_contacts = [leg_tweaks::KneeContact::default(); 2];
                    }
                    self.localizer.clear_raised_knees();
                }
                if free {
                    support::fit_spine(
                        &mut self.published,
                        &self.geometry,
                        &mut samples,
                        root,
                        self.floor,
                    );
                }
                kinematics::support_folded_knees(
                    &mut self.published,
                    &self.geometry,
                    &mut samples,
                    root,
                    self.floor,
                    constraint_mode,
                    &targets,
                );
            } else {
                if self.localizer.raised_knees().is_some() {
                    self.knee_contacts = [leg_tweaks::KneeContact::default(); 2];
                }
                self.localizer.clear_raised_knees();
            }
            if !self.leg_tweaks_suppressed && self.options.skating_correction {
                let frame = SkatingFrame {
                    at,
                    dt,
                    floor: self.floor,
                    strength: self.options.skating_strength,
                };
                self.skating.apply(
                    &mut targets,
                    &self.geometry,
                    &samples,
                    &self.published,
                    frame,
                );
            } else {
                self.release_skating_locks(at.0, dt, &targets);
            }
            // The skating motion window must observe the room-floor pose, even while airborne.
            if let Some(surface) = self.localizer.raised_knees() {
                for [_, shin, _] in LEGS {
                    targets[shin.index()] = None;
                }
                kinematics::support_raised_knees(
                    &mut self.published,
                    &self.geometry,
                    &mut samples,
                    root,
                    self.floor,
                    surface,
                    constraint_mode,
                );
            }
            // A skate anchor can yield to knee support; a measured ankle cannot.
            let floor_only = positional_legs.map(|fixed| clip_floor && !fixed);
            if clip_floor {
                leg_tweaks::floor_clip(
                    &mut targets,
                    &self.geometry,
                    &samples,
                    &self.published,
                    self.floor,
                    0.0,
                );
                if free {
                    leg_tweaks::ease_deep_floor_lift(
                        &mut targets,
                        &self.published,
                        self.floor,
                        &self.last_poles,
                    );
                }
            }
            if !self.leg_tweaks_suppressed {
                leg_tweaks::separate_feet(
                    &mut targets,
                    positional_legs,
                    &self.geometry,
                    &self.published,
                );
            }
            let mut knee_bends = [None; 2];
            kinematics::solve_targets(
                &mut self.published,
                &self.geometry,
                &mut samples,
                &targets,
                root,
                kinematics::IkState {
                    floor_only,
                    knee_bends: &mut knee_bends,
                    constrained: true,
                    constraint_mode,
                    dt,
                    last_poles: &mut self.last_poles,
                    raw_hand_rotations,
                },
            );
            if !self.leg_tweaks_suppressed {
                self.apply_untracked_foot_attitude(&mut samples, root, Some(&targets));
            }
            let separation = self.options.knee_separation_deg * (1.0 - lying);
            if !self.leg_tweaks_suppressed && separation != 0.0 && separation.is_finite() {
                kinematics::adjust_knee_separation(
                    &mut self.published,
                    &self.geometry,
                    &mut samples,
                    root,
                    separation.clamp(-10.0, 10.0).to_radians(),
                    positional_legs,
                    &targets,
                );
            }
            if let Some(raw_foot_rotations) = post_ik_feet {
                kinematics::constrain_feet(
                    &mut self.published,
                    &self.geometry,
                    &mut samples,
                    raw_foot_rotations,
                    root,
                    self.options.constraint_mode,
                );
            }
            if clip_floor {
                let mut post_targets = [None; BONE_COUNT];
                if leg_tweaks::floor_clip(
                    &mut post_targets,
                    &self.geometry,
                    &samples,
                    &self.published,
                    self.floor,
                    kinematics::ANKLE_TOLERANCE,
                ) {
                    for [thigh, shin, _] in LEGS {
                        if post_targets[shin.index()].is_some() {
                            post_targets[thigh.index()] = targets[thigh.index()];
                        }
                    }
                    kinematics::solve_targets(
                        &mut self.published,
                        &self.geometry,
                        &mut samples,
                        &post_targets,
                        root,
                        kinematics::IkState {
                            floor_only: std::array::from_fn(|side| {
                                !positional_legs[side] && !self.skating.is_locked(side)
                            }),
                            knee_bends: &mut knee_bends,
                            constrained: true,
                            constraint_mode,
                            dt,
                            last_poles: &mut self.last_poles,
                            raw_hand_rotations,
                        },
                    );
                    if let Some(raw_foot_rotations) = post_ik_feet {
                        kinematics::constrain_feet(
                            &mut self.published,
                            &self.geometry,
                            &mut samples,
                            raw_foot_rotations,
                            root,
                            self.options.constraint_mode,
                        );
                    }
                    self.apply_untracked_foot_attitude(&mut samples, root, Some(&post_targets));
                }
            }
            for (side, [thigh, shin, _]) in LEGS.into_iter().enumerate() {
                if knee_bends[side].is_none() {
                    kinematics::track_idle_leg_pole(
                        &mut self.last_poles[side],
                        &self.published[thigh.index()],
                        &self.published[shin.index()],
                        &self.geometry[shin.index()],
                        dt,
                    );
                }
            }
            if self.paused {
                self.frozen_body = Some(std::array::from_fn(|i| {
                    let mut sample = samples[PAUSED_BODY_START + i];
                    sample.acceleration = Vector::ZERO;
                    sample
                }));
            }
        }
        kinematics::upper_legs_twist(
            &mut self.published,
            &samples,
            &self.geometry,
            self.options.upper_legs_twist,
        );
        self.ik_velocity.update(&mut self.published, dt);
        self.update_foot_contacts(dt);
        self.update_knee_contacts(dt);
        smooth_body_output_velocities(&mut self.published, &prev_output_vel, &had_ik_velocity, dt);
        self.update_fallback_hands(root, dt);
        &self.published
    }

    fn apply_untracked_foot_attitude(
        &mut self,
        samples: &mut [InputSample; BONE_COUNT],
        root: Position,
        rebuilt_for_targets: Option<&Targets>,
    ) {
        for [_, shin, foot] in LEGS {
            if let Some(targets) = rebuilt_for_targets {
                if samples[foot.index()].rotation_active || targets[shin.index()].is_none() {
                    continue;
                }
                samples[foot.index()].rotation = samples[shin.index()].rotation;
                kinematics::build_subtree(&mut self.published, &self.geometry, samples, root, foot);
            }
            if let Some(rotation) = leg_tweaks::foot_attitude(
                &self.geometry,
                samples,
                &self.published,
                self.floor,
                shin,
                foot,
                &self.options,
            ) {
                samples[foot.index()].rotation = rotation;
                kinematics::build_subtree(&mut self.published, &self.geometry, samples, root, foot);
            }
        }
    }

    fn update_fallback_hands(&mut self, root: Position, dt: f32) {
        if self.frozen_body.is_some() {
            self.fallback_hand_velocity = HandVelocityHistory::default();
            self.last_fallback_hands = [None, None];
            self.last_hand_dependencies = [0; 2];
            self.last_fallback_arms = [None; 2];
            self.last_wrist_dependencies = [0; 2];
            self.last_elbow_dependencies = [0; 2];
            return;
        }
        // Build un-leaded pure-IMU FK wrist poses at every prediction setting (never copies
        // controller-anchored IK from `self.published`).
        let mut unpredicted =
            std::array::from_fn(|i| self.inputs[i].unpredicted_sample(self.seed_rotations[i]));
        for (side, bone) in [(0usize, Bone::LeftHand), (1usize, Bone::RightHand)] {
            let idx = bone.index();
            if self.hand_imu_inputs[side].is_active().0 {
                unpredicted[idx] =
                    self.hand_imu_inputs[side].unpredicted_sample(self.seed_rotations[idx]);
            } else if self.hand_controller_active[side] {
                // Controller drives the main wrist, but no physical hand IMU is present for fallback.
                unpredicted[idx] = InputSample::default();
            }
        }
        let direct_obs_mask = self.compute_hand_dependencies(&unpredicted);
        input::impute_fallback_upper_body(&mut unpredicted, &self.options, self.seated.torso());
        let mut scratch = self.published;
        kinematics::build_fallback_arms(&mut scratch, &self.geometry, &unpredicted, root);
        self.last_fallback_arms = std::array::from_fn(|side| {
            let [_, upper, lower, _] = FALLBACK_ARMS[side];
            let upper = &scratch[upper.index()];
            let lower = &scratch[lower.index()];
            Some(FallbackArmAnchor {
                shoulder_pos: upper.head.0,
                elbow_pos: upper.tail.0,
                wrist_pos: lower.tail.0,
                upper_arm_rot_xyzw: upper.rotation.xyzw(),
                lower_arm_rot_xyzw: lower.rotation.xyzw(),
                upper_arm_length_m: upper.length.0,
                lower_arm_length_m: lower.length.0,
                direct_obs_mask: direct_obs_mask[side],
                max_arm_obs_age_ms: 0,
            })
        });
        let mut hands = [
            scratch[Bone::LeftHand.index()],
            scratch[Bone::RightHand.index()],
        ];
        self.fallback_hand_velocity.update(&mut hands, dt);
        self.last_fallback_hands = [Some(hands[0]), Some(hands[1])];
    }

    #[inline]
    #[must_use]
    pub const fn latest(&self) -> &[BoneState; BONE_COUNT] {
        &self.published
    }

    /// Bone bitsets (`1 << bone.index()`) that contributed to `[LeftHand, RightHand]` on the last step.
    #[inline]
    #[must_use]
    pub const fn last_hand_dependencies(&self) -> [u64; 2] {
        self.last_hand_dependencies
    }

    /// True if the last solved frame had an explicit positional Head root observation.
    #[inline]
    #[must_use]
    pub const fn last_had_explicit_head_position(&self) -> bool {
        self.last_had_explicit_head_position
    }

    /// Un-leaded `[LeftHand, RightHand]` bone states (zero input prediction lead) from the last step.
    #[inline]
    #[must_use]
    pub const fn last_fallback_hands(&self) -> [Option<BoneState>; 2] {
        self.last_fallback_hands
    }

    #[must_use]
    pub const fn last_fallback_arms(&self) -> [Option<FallbackArmAnchor>; 2] {
        self.last_fallback_arms
    }

    #[must_use]
    pub const fn last_wrist_dependencies(&self) -> [u64; 2] {
        self.last_wrist_dependencies
    }

    #[must_use]
    pub const fn last_elbow_dependencies(&self) -> [u64; 2] {
        self.last_elbow_dependencies
    }

    fn compute_hand_dependencies(&mut self, samples: &[InputSample; BONE_COUNT]) -> [u8; 2] {
        use Bone::*;
        let active_bit =
            |bone: Bone| u64::from(samples[bone.index()].rotation_active) << bone.index();
        let torso = active_bit(UpperChest)
            | active_bit(LowerChest)
            | active_bit(UpperWaist)
            | active_bit(LowerWaist)
            | active_bit(Hip);
        // Spine imputation can draw from both upper legs even without a torso IMU.
        let root = (1u64 << Head.index())
            | active_bit(Neck)
            | torso
            | active_bit(LeftUpperLeg)
            | active_bit(RightUpperLeg);
        std::array::from_fn(|side| {
            let [s, u, l, h] = FALLBACK_ARMS[side].map(active_bit);
            let elbow = root | s | if u != 0 { u } else { l | h };
            self.last_elbow_dependencies[side] = elbow;
            self.last_wrist_dependencies[side] = elbow | if l != 0 { l } else { h };
            self.last_hand_dependencies[side] = root | s | u | l | h;

            let mut mask = 0;
            for (bits, flag) in [
                (u, FALLBACK_OBS_UPPER_ARM),
                (l, FALLBACK_OBS_LOWER_ARM),
                (h, FALLBACK_OBS_HAND),
                (s, FALLBACK_OBS_SHOULDER),
                (torso, FALLBACK_OBS_TORSO),
            ] {
                if bits != 0 {
                    mask |= flag;
                }
            }
            mask
        })
    }
}

fn remap(value: f32, min: f32, max: f32, from: f32, to: f32) -> f32 {
    let ratio = ((value - min) / (max - min)).clamp(0.0, 1.0);
    from + (to - from) * ratio
}

fn fade(value: f32, full: f32, released: f32) -> f32 {
    let t = remap(value, full, released, 1.0, 0.0);
    t * t * (3.0 - 2.0 * t)
}

// Near opposition the shortest rotation from head to chest switches sides.
fn head_chest_confidence(local: LocalRotation) -> f32 {
    fade(
        local.xyzw()[3].abs(),
        70.0_f32.to_radians().cos(),
        85.0_f32.to_radians().cos(),
    )
}

fn lying_weight(inputs: &[InputSample; BONE_COUNT]) -> f32 {
    // A pillow can prop up the head. Only measured torso axes vote, before spine inference.
    let most_upright = SPINE[2..]
        .iter()
        .map(|bone| &inputs[bone.index()])
        .filter(|sample| sample.rotation_active)
        .map(|sample| sample.rotation.rotate_vector(Vector::Y).0[1].abs())
        .reduce(f32::max);
    most_upright.map_or(0.0, |up| fade(up, 0.25, 0.5))
}

fn scale_rotation(rotation: LocalRotation, ratio: f32) -> LocalRotation {
    LocalRotation::IDENTITY.slerp(rotation, ratio)
}

fn twist_about(rotation: LocalRotation, axis: Vector<BoneSpace>) -> LocalRotation {
    let [x, y, z, w] = rotation.xyzw();
    let [x, y, z] = axis.scale(Vector::new(x, y, z).dot(axis)).0;
    LocalRotation::try_from_xyzw([x, y, z, w]).unwrap_or(LocalRotation::IDENTITY)
}

#[cfg(test)]
mod tests {
    use dangofbt_domain::MonoTime;

    use super::*;

    fn pose_time(ms: u64) -> PoseTime {
        PoseTime(MonoTime::from_elapsed(Duration::from_millis(ms)))
    }

    fn solver() -> SkeletonSolver {
        let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        solver.options.skating_correction = false;
        solver.options.floor_clip = false;
        solver.options.foot_plant = false;
        solver.options.toe_snap = false;
        solver
    }

    #[test]
    fn fk_uses_all_configured_offsets_and_a_positional_head() {
        let mut solver = solver();
        let root = Point::new(1.0, 1.8, 0.3);
        solver.set_position(Bone::Head, root);
        solver.set_rotation(
            Bone::Hip,
            pose_time(0),
            Rotation::from_euler_yxz(0.0, 0.4, 0.0),
        );
        solver.step(pose_time(0), Duration::from_millis(2));
        let pose = solver.latest();
        assert_eq!(pose[Bone::Head.index()].head, root);
        for bone in Bone::ALL {
            let state = pose[bone.index()];
            let offsets = solver.geometry[bone.index()];
            let direction = state
                .geometric_orientation
                .rotate_vector(Vector::Y.scale(-offsets.length.0));
            assert!(
                (state.head + direction).distance(state.tail) < 2e-6,
                "{bone:?}"
            );
            if let Some(parent) = bone.parent() {
                let parent_state = pose[parent.index()];
                let rotation = parent_state.geometric_orientation
                    * solver.geometry[parent.index()].orientation_offset.inverse();
                let expected = parent_state.tail + rotation.rotate_vector(offsets.head);
                assert!(state.head.distance(expected) < 2e-6, "{bone:?}");
            }
        }
    }

    #[test]
    fn recording_continues_mid_crouch_with_contact_and_filter_history() {
        let mut live = solver();
        live.options.mocap_mode = true;
        let dt = Duration::from_millis(2);
        for tick in 0..60 {
            let at = pose_time(tick * 2);
            for [thigh, _, _] in LEGS {
                live.set_rotation(
                    thigh,
                    at,
                    Rotation::from_axis_angle(Vector::X, tick as f32 * 0.004),
                );
            }
            live.step(at, dt);
        }
        let config = bincode::config::standard();
        let checkpoint = bincode::encode_to_vec(&live, config).unwrap();
        let (mut resumed, _) =
            bincode::decode_from_slice::<SkeletonSolver, _>(&checkpoint, config).unwrap();
        assert_eq!(
            live.recording_diagnostics(),
            resumed.recording_diagnostics()
        );
        for tick in 60..65 {
            let at = pose_time(tick * 2);
            let expected = live.step(at, dt);
            let actual = resumed.step(at, dt);
            for (a, b) in expected.iter().zip(actual.iter()) {
                assert_eq!(a.head, b.head);
                assert_eq!(a.rotation.xyzw(), b.rotation.xyzw());
                assert_eq!(a.linear_velocity, b.linear_velocity);
            }
        }
    }

    #[test]
    fn localizer_moves_an_inferred_root_but_never_the_positional_head() {
        let mut solver = solver();
        solver.options.mocap_mode = true;
        let dt = Duration::from_millis(2);
        let resting = solver.step(pose_time(0), dt)[0].head.0[1];
        for [thigh, _, _] in LEGS {
            solver.set_rotation(
                thigh,
                pose_time(2),
                Rotation::from_axis_angle(Vector::X, 0.35),
            );
        }
        let crouched = solver.step(pose_time(2), dt)[0].head.0[1];
        assert!(crouched < resting);
        let root = Point::new(0.25, 1.8, -0.1);
        solver.set_position(Bone::Head, root);
        assert_eq!(solver.step(pose_time(4), dt)[0].head, root);
    }

    #[test]
    fn mocap_transfers_from_feet_to_palms_then_follows_each_supporting_hand() {
        use std::f32::consts::{FRAC_PI_2, PI};

        let mut s = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        s.options.mocap_mode = true;
        s.options.prediction_strength = 0.0;
        s.options.smoothing_strength = 0.0;
        let dt = Duration::from_millis(4);
        let mut ms = 0;
        let mut solve = |inversion: f32, spread: [f32; 2], lean: f32| {
            let at = pose_time(ms);
            ms += 4;
            let body = Orientation::from_axis_angle(Vector::X, inversion);
            for bone in AUTOBONE_BONES {
                s.set_rotation(bone, at, body);
            }
            for (side, [shoulder, upper, lower, _]) in FALLBACK_ARMS.into_iter().enumerate() {
                let sign = [-1.0, 1.0][side];
                let arm = Orientation::from_axis_angle(Vector::X, lean)
                    * LocalRotation::from_axis_angle(Vector::Z, sign * spread[side]);
                s.set_rotation(shoulder, at, body);
                s.set_rotation(upper, at, arm);
                s.set_rotation(lower, at, arm);
                s.set_hand_imu_rotation(
                    side,
                    at,
                    Orientation::from_axis_angle(Vector::Z, sign * FRAC_PI_2),
                );
            }
            let pose = s.step(at, dt);
            (
                pose[Bone::Head.index()].head,
                FALLBACK_ARMS.map(|[_, _, _, hand]| pose[hand.index()].head),
            )
        };

        let (standing, _) = solve(0.0, [0.0; 2], 0.0);
        assert!((standing.0[1] - SkeletonProportions::DEFAULT.eye_height().0).abs() < 0.001);
        for tick in 1..=800 {
            let turn = (tick as f32 / 500.0).min(1.0);
            solve(PI * turn, [0.0; 2], 0.0);
        }
        let (inverted, wrists) = solve(PI, [0.0; 2], 0.0);
        assert!((0.40..0.46).contains(&inverted.0[1]), "{inverted:?}");
        for wrist in wrists {
            assert!((0.01..0.025).contains(&wrist.0[1]), "{wrist:?}");
        }

        // Equal and opposite arm errors should not bias the root toward one palm.
        for tick in 1..=100 {
            let (head, _) = solve(PI, [tick as f32 * 0.001; 2], 0.0);
            assert!((head.0[0] - inverted.0[0]).abs() < 0.002, "{head:?}");
        }
        for support in [0, 1] {
            let mut spread = [0.0; 2];
            for tick in 0..=150 {
                spread[1 - support] = tick as f32 * 0.004;
                solve(PI, spread, 0.0);
            }
            let (start, wrists) = solve(PI, spread, 0.0);
            assert!(wrists[1 - support].0[1] - wrists[support].0[1] > 0.08);
            for tick in 1..=100 {
                let (head, hands) = solve(PI, spread, tick as f32 * 0.001);
                assert!(
                    hands[support].distance(wrists[support]) < 0.003,
                    "{hands:?}"
                );
                if tick == 100 {
                    assert!(head.0[2] - start.0[2] > 0.05, "{head:?}");
                }
            }
            for tick in (0..100).rev() {
                solve(PI, spread, tick as f32 * 0.001);
            }
            for tick in (0..150).rev() {
                spread[1 - support] = tick as f32 * 0.004;
                solve(PI, spread, 0.0);
            }
        }
        let measured = Point::new(1.0, 1.4, -0.5);
        s.set_position(Bone::Head, measured);
        assert_eq!(s.step(pose_time(ms), dt)[Bone::Head.index()].head, measured);
    }

    #[test]
    fn planted_feet_do_not_twitch_across_small_lateral_ik_corrections() {
        let mut s = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        for bone in LEGS.into_iter().flatten() {
            s.set_rotation(bone, pose_time(0), Orientation::IDENTITY);
        }
        let mut rest = [Point::ORIGIN; 2];
        for ms in (0..=600).step_by(2) {
            let x = if ms < 200 {
                0.0
            } else {
                0.003 * ((ms - 200) as f32 * std::f32::consts::TAU / 200.0).sin()
            };
            s.set_position(Bone::Head, Point::new(x, s.eye_height, 0.0));
            let pose = s.step(pose_time(ms), Duration::from_millis(2));
            for (side, [_, _, foot]) in LEGS.into_iter().enumerate() {
                let toe = pose[foot.index()].tail;
                if ms == 0 {
                    rest[side] = toe;
                }
                let drift = (toe - rest[side]).project_xz().length();
                assert!(drift < 0.0001, "{foot:?} drift at {ms} ms: {drift} m");
            }
        }
    }

    #[test]
    fn stationary_foot_trackers_hold_through_upper_body_sway_and_release_for_a_step() {
        let mut s = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        s.set_proportions(SkeletonProportions {
            neck: 0.093,
            upper_chest: 0.205,
            lower_chest: 0.055,
            upper_waist: 0.060,
            lower_waist: 0.070,
            hip: 0.046,
            hips_width: 0.184,
            upper_leg: 0.415,
            lower_leg: 0.340,
            foot_distance: 0.030,
            foot_length: 0.117,
            foot_shift: -0.039,
            ..SkeletonProportions::DEFAULT
        });
        s.set_floor_level(Metres(0.107));
        let mut rest = [Point::ORIGIN; 2];
        for ms in (0_u64..=4400).step_by(2) {
            let at = pose_time(ms);
            let phase = ms.saturating_sub(400) as f32 * std::f32::consts::TAU / 1200.0;
            let (sway, roll, rise) = match ms {
                0..=1600 => (0.032, 0.03, 0.0),
                1601..=2800 => (0.19, 0.30, 0.0),
                2801..=4000 => (0.22, 0.40, 0.034),
                _ => (0.0, 0.0, 0.0),
            };
            let a = phase.sin();
            let tilt: f32 = roll * a;
            let height = s.floor + s.eye_height - 0.32 * (1.0 - tilt.cos()) + rise * a.abs();
            s.set_position(Bone::Head, Point::new(sway * a, height, 0.01 * a));
            for bone in [Bone::Head, Bone::UpperChest, Bone::Hip] {
                let angle = if bone == Bone::Hip {
                    -0.1 * tilt
                } else {
                    -tilt
                };
                s.set_rotation(bone, at, Orientation::from_axis_angle(Vector::Z, angle));
            }
            for [thigh, shin, foot] in LEGS {
                let step = if foot == Bone::RightFoot {
                    (ms.saturating_sub(4000) as f32 / 200.0).min(1.0)
                } else {
                    0.0
                };
                // Slightly different leg angles make the two FK trajectories diverge.
                let bias = if (1601..=2800).contains(&ms) {
                    if foot == Bone::RightFoot {
                        0.021
                    } else {
                        -0.024
                    }
                } else {
                    0.0
                };
                for bone in [thigh, shin] {
                    s.set_rotation(
                        bone,
                        at,
                        Orientation::from_axis_angle(Vector::Z, 0.25 * step + bias * a),
                    );
                }
                if ms % 20 == 0 {
                    s.set_rotation(foot, at, Orientation::IDENTITY);
                    let accel = if step > 0.0 && step < 1.0 { 4.0 } else { 0.08 };
                    s.set_acceleration(foot, Vector::X.scale(accel));
                }
            }
            let pose = s.step(at, Duration::from_millis(2));
            for (side, [_, _, foot]) in LEGS.into_iter().enumerate() {
                let toe = pose[foot.index()].tail;
                if ms == 380 {
                    rest[side] = toe;
                }
                let travel = (toe - rest[side]).project_xz();
                if (400..=4000).contains(&ms) {
                    assert!(travel.length() < 0.01, "{foot:?} at {ms}: {travel:?}");
                } else if ms == 4400 && side == 1 {
                    assert!(travel.0[0] > 0.16, "step suppressed: {travel:?}");
                }
            }
        }
    }

    #[test]
    fn planted_feet_hold_while_torso_and_legs_lean_side_to_side() {
        for tracked_feet in [false, true] {
            let mut s = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
            let mut rest = [Point::ORIGIN; 2];
            for ms in (0..=2200).step_by(4) {
                let lean = match ms {
                    0..=200 => 0.0,
                    201..=600 => (ms - 200) as f32 / 400.0,
                    601..=1000 => 1.0,
                    1001..=1800 => 1.0 - (ms - 1000) as f32 / 400.0,
                    _ => -1.0,
                };
                let tilt = -6.0_f32.to_radians() * lean;
                let roll = Orientation::from_axis_angle(Vector::Z, tilt);
                let at = pose_time(ms);
                s.set_position(
                    Bone::Head,
                    Point::new(0.18 * lean, s.eye_height - 1.2 * (1.0 - tilt.cos()), 0.0),
                );
                s.set_rotation(Bone::Head, at, roll);
                s.set_rotation(Bone::UpperChest, at, roll);
                s.set_rotation(Bone::Hip, at, Orientation::IDENTITY);
                for [thigh, shin, foot] in LEGS {
                    s.set_rotation(thigh, at, roll);
                    s.set_rotation(shin, at, roll);
                    if tracked_feet {
                        s.set_rotation(foot, at, Orientation::IDENTITY);
                    }
                }
                let pose = s.step(at, Duration::from_millis(4));
                for (side, [thigh, _, foot]) in LEGS.into_iter().enumerate() {
                    let ankle = pose[foot.index()].head;
                    if ms == 0 {
                        rest[side] = ankle;
                    }
                    let drift = (ankle - rest[side]).project_xz().length();
                    assert!(
                        drift < 0.008,
                        "{foot:?} tracked={tracked_feet} at {ms} ms: {drift} m"
                    );
                    if ms == 1000 || ms == 2200 {
                        let travel = (pose[thigh.index()].tail - rest[side]).0[0];
                        assert!(travel * lean > 0.04, "{thigh:?} knee travel: {travel} m");
                    }
                }
            }
        }
    }

    #[test]
    fn tracked_feet_return_together_after_rocking_and_stepping() {
        let mut s = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        let mut rest = [Point::ORIGIN; 2];
        for ms in (0..=3000).step_by(4) {
            let at = pose_time(ms);
            let wave = |start: f32| {
                (((ms as f32 - start) / 1000.0).clamp(0.0, 1.0) * std::f32::consts::TAU).sin()
            };
            let x = wave(200.0);
            let z = wave(1200.0);
            let lean = Orientation::from_euler_yxz(0.07 * z, 0.0, -0.07 * x);
            s.set_position(
                Bone::Head,
                Point::new(0.12 * x, s.eye_height - 0.008, 0.12 * z),
            );
            s.set_rotation(Bone::Head, at, lean);
            s.set_rotation(Bone::UpperChest, at, lean);
            s.set_rotation(Bone::Hip, at, Orientation::IDENTITY);
            for (side, [thigh, shin, foot]) in LEGS.into_iter().enumerate() {
                let inward = LocalRotation::from_axis_angle(Vector::Z, [0.09, -0.09][side]);
                let step = wave(2200.0 + 300.0 * side as f32).max(0.0);
                let bend = LocalRotation::from_axis_angle(Vector::X, 0.5 * step);
                s.set_rotation(thigh, at, lean * inward * bend);
                s.set_rotation(shin, at, lean * inward * bend.inverse());
                s.set_rotation(foot, at, Orientation::IDENTITY);
                s.set_acceleration(foot, Vector::Y.scale(4.0 * step));
            }
            let pose = s.step(at, Duration::from_millis(4));
            for (side, [_, _, foot]) in LEGS.into_iter().enumerate() {
                let state = pose[foot.index()];
                assert!(state.rotation.angle_between(Orientation::IDENTITY) < 0.001);
                if ms == 0 {
                    rest[side] = state.head;
                }
                if ms <= 2200 || ms == 3000 {
                    let drift = (state.head - rest[side]).project_xz().length();
                    assert!(drift < 0.01, "{foot:?} at {ms}: {drift} m");
                }
                if ms == 2452 + 300 * side as u64 {
                    assert!(state.head.0[1] > rest[side].0[1] + 0.07);
                }
            }
        }
    }

    fn leg_proportions(hips_width: f32, foot_shift: f32) -> SkeletonProportions {
        SkeletonProportions {
            hips_width,
            upper_leg: 0.374_668_36,
            lower_leg: 0.367_491,
            foot_distance: 0.065,
            foot_length: 0.144,
            foot_shift,
            ..SkeletonProportions::for_eye_height(Metres(1.44))
        }
    }

    #[test]
    fn seated_butterfly_preserves_tracked_ankles_across_opposing_thigh_rotations() {
        let proportions = leg_proportions(0.186_915_49, -0.039);
        let at = pose_time(0);
        let pitch = |degrees: f32| LocalRotation::from_axis_angle(Vector::X, degrees.to_radians());
        let seated = Orientation::from_axis_angle(Vector::X, std::f32::consts::FRAC_PI_2);
        for thigh_angle in [59.0_f32, 64.0] {
            let (out, forward) = thigh_angle.to_radians().sin_cos();
            let (inward, reach) = 65_f32.to_radians().sin_cos();
            let half_gap = 0.5 * proportions.hips_width + proportions.upper_leg * out
                - proportions.lower_leg * inward
                + proportions.foot_shift * reach;
            let depth = proportions.upper_leg * forward
                + proportions.lower_leg * reach
                + proportions.foot_shift * inward;
            for turnout in [89.99_f32, 90.01] {
                let mut s = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
                s.set_proportions(proportions);
                s.set_position(Bone::Head, Point::new(0.0, 0.90, 0.0));
                for bone in [Bone::Head, Bone::UpperChest, Bone::Hip] {
                    s.set_rotation(bone, at, Orientation::IDENTITY);
                }
                for (side, [thigh, shin, foot]) in [1.0, -1.0].into_iter().zip(LEGS) {
                    let leg = seated
                        * LocalRotation::from_axis_angle(Vector::Y, side * turnout.to_radians());
                    s.set_rotation(thigh, at, leg * pitch(thigh_angle));
                    s.set_rotation(shin, at, leg * pitch(-65.0));
                    s.set_rotation(foot, at, leg * pitch(-90.0));
                }
                let pose = s.step(at, Duration::from_millis(4));
                let pelvis = pose[Bone::Hip.index()].tail;
                for (side, [_, _, foot]) in [-1.0, 1.0].into_iter().zip(LEGS) {
                    let ankle = pelvis + Vector::new(side * half_gap, 0.0, -depth);
                    let error = pose[foot.index()].head.distance(ankle);
                    assert!(error < 0.001, "{foot:?} at {turnout}°: {error} m");
                }
                let [left, right] = LEGS.map(|[_, _, foot]| pose[foot.index()].tail);
                let gap = left.distance(right);
                let expected = 2.0 * (half_gap - proportions.foot_distance);
                assert!((gap - expected).abs() < 0.001, "{turnout}°: {gap} m");
            }
        }
    }

    #[test]
    fn supine_reset_survives_butterfly_leg_raises_and_preserves_subsequent_turnout() {
        let mut s = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        let mut resets = crate::ResetsManager::default();
        let twist = |angle| LocalRotation::from_axis_angle(Vector::Y, angle);
        let flat = Orientation::from_axis_angle(Vector::X, std::f32::consts::FRAC_PI_2);
        for (side, [_, _, foot]) in LEGS.into_iter().enumerate() {
            resets.supine_foot_twists[side] = Some(crate::resets::SupineFootTwist {
                source: foot,
                world_yaw_rad: 0.0,
                phi_rad: 0.0,
                rotation: twist([-0.30, 0.30][side]),
                smooth_duration_s: 0.0,
            });
        }
        s.apply_supine_foot_reset(&resets);
        s.set_position(Bone::Head, Point::new(0.0, 0.11, 0.0));
        let mut rest = [Point::ORIGIN; 2];
        for ms in (0..=2400).step_by(4) {
            let at = pose_time(ms);
            let ramp = |start: f32| ((ms as f32 - start) / 400.0).clamp(0.0, 1.0);
            let open = ramp(200.0) - ramp(1200.0);
            let lift = ramp(600.0) - ramp(1000.0);
            let turnout = 0.22 * ramp(1800.0);
            for bone in [Bone::Head, Bone::UpperChest, Bone::Hip] {
                s.set_rotation(bone, at, flat);
            }
            for (sign, [thigh, shin, foot]) in [1.0, -1.0].into_iter().zip(LEGS) {
                let inward = LocalRotation::from_axis_angle(Vector::Z, sign * 0.085);
                let raise = LocalRotation::from_axis_angle(Vector::X, 0.30 * lift);
                let leg = flat * raise * inward * twist(sign * 0.75 * open);
                let bend = LocalRotation::from_axis_angle(Vector::X, 0.75 * open);
                s.set_rotation(thigh, at, leg * bend);
                s.set_rotation(shin, at, leg * bend.inverse());
                s.set_rotation(foot, at, flat * twist(sign * (0.30 + turnout)));
            }
            let pose = s.step(at, Duration::from_millis(4));
            for (side, [thigh, _, foot]) in LEGS.into_iter().enumerate() {
                let sign = [1.0, -1.0][side];
                let state = pose[foot.index()];
                if ms == 0 {
                    rest[side] = state.head;
                }
                if ms == 1000 {
                    let knee = pose[thigh.index()];
                    assert!((knee.head - knee.tail).0[0] * sign > 0.15);
                    assert!(state.head.0[1] > rest[side].0[1] + 0.08);
                    assert!((state.head - rest[side]).0[0].abs() < 0.02);
                }
                if matches!(ms, 0 | 1800 | 2400) {
                    let expected = flat * twist(sign * turnout);
                    let error = state.rotation.angle_between(expected).to_degrees();
                    assert!(error < 0.1, "{foot:?} at {ms}: {error} degrees");
                    assert!(state.head.distance(rest[side]) < 0.005);
                }
            }
        }
    }

    #[test]
    fn lying_knee_preserves_tracked_flexion_on_the_floor_and_above_it() {
        let pitch = |degrees: f32| Orientation::from_axis_angle(Vector::X, degrees.to_radians());
        let at = pose_time(0);
        for (height, torso, bend) in [
            (0.12, -90.0, 0.0),
            (0.80, -90.0, 0.0),
            (0.80, -90.0, 15.0),
            (0.80, 90.0, 0.0),
            (0.80, 90.0, 15.0),
        ] {
            let mut s = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
            s.set_proportions(leg_proportions(0.182, 0.031));
            s.set_floor_level(Metres(0.0));
            s.set_position(Bone::Head, Point::new(0.0, height, 0.0));
            for bone in [Bone::Head, Bone::UpperChest, Bone::Hip] {
                s.set_rotation(bone, at, pitch(torso));
            }
            for [thigh, shin, foot] in LEGS {
                s.set_rotation(thigh, at, pitch(torso));
                s.set_rotation(shin, at, pitch(torso - bend));
                s.set_rotation(foot, at, pitch(torso - bend));
            }
            let feet = LEGS.map(|[_, _, foot]| s.geometry[foot.index()]);
            let pose = s.step(at, Duration::from_millis(4));
            for ([thigh, shin, foot], geo) in LEGS.into_iter().zip(feet) {
                let contact = geo.collider.lowest_contact(&pose[foot.index()], geo.tail);
                assert!(contact.min_y >= -0.001, "{foot:?}: {} m", contact.min_y);
                let local = pose[thigh.index()].rotation.inverse() * pose[shin.index()].rotation;
                let axis = local.rotate_vector(Vector::Y);
                let expected = LocalRotation::from_axis_angle(Vector::X, -bend.to_radians())
                    .rotate_vector(Vector::Y);
                assert!(
                    (axis - expected).length() < 0.5_f32.to_radians(),
                    "{shin:?} at {height} m, {torso}° torso, {bend}° bend: {axis:?}"
                );
            }
        }
    }

    #[test]
    fn supine_shin_and_foot_motion_keep_both_tracked_thighs_level() {
        let pitch = |degrees: f32| Orientation::from_axis_angle(Vector::X, degrees.to_radians());
        for (shin_pitch, foot_pitch) in [(78.0, Some(90.0)), (81.0, Some(60.0)), (78.0, None)] {
            for [thigh, shin, foot] in LEGS {
                let mut s = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
                s.set_position(Bone::Head, Point::new(0.0, 0.135, 0.0));
                for bone in [Bone::Head, Bone::UpperChest, Bone::Hip]
                    .into_iter()
                    .chain(LEGS.into_iter().flatten())
                {
                    if bone != foot || foot_pitch.is_some() {
                        s.set_rotation(bone, pose_time(0), pitch(90.0));
                    }
                }
                let geo = s.geometry[foot.index()];
                let dt = Duration::from_millis(4);
                let knee = s.step(pose_time(0), dt)[thigh.index()].tail;
                for ms in (4..=400).step_by(4) {
                    let at = pose_time(ms);
                    let t = (ms as f32 / 250.0).min(1.0);
                    s.set_rotation(shin, at, pitch(90.0 + t * (shin_pitch - 90.0)));
                    if let Some(degrees) = foot_pitch {
                        s.set_rotation(foot, at, pitch(90.0 + t * (degrees - 90.0)));
                    }
                    let pose = s.step(at, dt);
                    let foot_state = &pose[foot.index()];
                    let contact = geo.collider.lowest_contact(foot_state, geo.tail);
                    let diff = pose[thigh.index()].tail.distance(knee);
                    assert!(diff < 0.001, "{thigh:?} knee moved {diff} m at {ms} ms");
                    assert!(contact.min_y >= -0.001, "{foot:?} below floor at {ms} ms");
                    if ms == 400 {
                        assert!(
                            contact.min_y < 0.001,
                            "{foot:?} heel height: {} m",
                            contact.min_y
                        );
                    }
                    if foot_pitch.is_none() {
                        assert!(
                            foot_state
                                .rotation
                                .angle_between(pose[shin.index()].rotation)
                                < 1e-4
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn supine_thigh_dips_do_not_reverse_or_spread_the_knees_at_the_extension_limit() {
        let pitch = |degrees: f32| Orientation::from_axis_angle(Vector::X, degrees.to_radians());
        for tracked_feet in [false, true] {
            let mut s = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
            s.set_position(Bone::Head, Point::new(0.0, 0.08, 0.0));
            for bone in [Bone::Head, Bone::UpperChest, Bone::Hip] {
                s.set_rotation(bone, pose_time(0), pitch(90.0));
            }
            let mut rest = [Point::ORIGIN; 2];
            let feet = LEGS.map(|[_, _, foot]| s.geometry[foot.index()]);
            let mut prev = 0.0;
            for ms in (0_u64..=2000).step_by(4) {
                let at = pose_time(ms);
                let phase = std::f32::consts::TAU * ms as f32 / 200.0;
                let dip = 1.5 * (1.0 - phase.cos());
                for (side, [thigh, shin, foot]) in LEGS.into_iter().enumerate() {
                    // Turn the toes out about each leg's own axis, keeping both thighs parallel.
                    let twist = LocalRotation::from_axis_angle(Vector::Y, [0.44, -0.44][side]);
                    let motion = if side == 1 || ms >= 400 { dip } else { 0.0 };
                    s.set_rotation(thigh, at, pitch(86.0 - motion) * twist);
                    s.set_rotation(shin, at, pitch(85.0) * twist);
                    if tracked_feet {
                        s.set_rotation(foot, at, pitch(85.0) * twist);
                    }
                }
                let pose = s.step(at, Duration::from_millis(4));
                for (side, [thigh, shin, foot]) in LEGS.into_iter().enumerate() {
                    let upper = pose[thigh.index()];
                    let knee = upper.tail - upper.head;
                    let ankle = pose[shin.index()].tail;
                    if ms == 0 {
                        rest[side] = ankle;
                    }
                    assert!(knee.0[0].abs() < 0.001, "{thigh:?} at {ms}: {knee:?}");
                    let lateral = (ankle - rest[side]).0[0];
                    assert!(lateral.abs() < 0.005, "{shin:?} at {ms}: {lateral} m");
                    let geo = feet[side];
                    let heel = geo.collider.lowest_contact(&pose[foot.index()], geo.tail);
                    assert!(heel.min_y >= -0.001, "{foot:?} at {ms}: {}", heel.min_y);
                    if side == 1 {
                        let y = knee.0[1];
                        if ms > 0 {
                            assert!((y - prev).abs() < 0.003, "knee jump at {ms}: {prev} to {y}");
                        }
                        if ms % 200 == 100 {
                            assert!(y < -0.035, "knee rose during dip at {ms}: {y}");
                        }
                        prev = y;
                    }
                }
            }
        }
    }

    #[test]
    fn seated_heel_contact_preserves_forward_extension_and_intentional_abduction() {
        for tracked_feet in [false, true] {
            let mut s = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
            let mut previous_knee = Point::ORIGIN;
            for ms in (0..=1800).step_by(4) {
                let at = pose_time(ms);
                let ramp = |start: f32| ((ms as f32 - start) / 400.0).clamp(0.0, 1.0);
                let sit = ramp(200.0);
                let extend = ramp(600.0);
                let spread = ramp(1200.0);
                s.set_position(
                    Bone::Head,
                    Point::new(0.0, s.eye_height * (1.0 - sit) + 1.09 * sit, 0.0),
                );
                for bone in [Bone::Head, Bone::UpperChest, Bone::Hip] {
                    s.set_rotation(bone, at, Orientation::IDENTITY);
                }
                for (sign, [thigh, shin, foot]) in [1.0, -1.0].into_iter().zip(LEGS) {
                    let heading = Orientation::from_axis_angle(Vector::Y, sign * spread * 0.32);
                    let leg = |t| {
                        heading
                            * LocalRotation::from_axis_angle(Vector::X, t * 66.0_f32.to_radians())
                            * LocalRotation::from_axis_angle(Vector::Y, sign * 0.44)
                    };
                    s.set_rotation(thigh, at, leg(sit));
                    s.set_rotation(shin, at, leg(extend));
                    if tracked_feet {
                        s.set_rotation(foot, at, leg(extend));
                    }
                }
                let pose = s.step(at, Duration::from_millis(4));
                let knee = pose[Bone::RightUpperLeg.index()].tail;
                if ms > 600 {
                    let travel = knee.distance(previous_knee);
                    assert!(travel < 0.015, "knee jumped {travel} m at {ms} ms");
                }
                previous_knee = knee;
                if (1100..=1200).contains(&ms) || ms >= 1700 {
                    for (sign, [thigh, shin, foot]) in [-1.0, 1.0].into_iter().zip(LEGS) {
                        let upper = pose[thigh.index()];
                        let knee = (upper.tail - upper.head).0[0] * sign;
                        if !tracked_feet {
                            let toe_up = pose[foot.index()]
                                .rotation
                                .rotate_vector(Vector::Z.scale(-1.0));
                            assert!(toe_up.0[1] > 0.7, "{foot:?} flattened at {ms}");
                        }
                        let ankle = (pose[shin.index()].tail - upper.head).0[0] * sign;
                        if ms <= 1200 {
                            assert!(
                                knee.abs() < 0.002 && ankle.abs() < 0.015,
                                "{thigh:?}: {knee}, {ankle}"
                            );
                        } else {
                            assert!(knee > 0.10 && ankle > 0.20, "{thigh:?}: {knee}, {ankle}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn skating_lock_releases_knees_and_ankles_after_a_lateral_head_shift() {
        let mut corrected = solver();
        let mut baseline = solver();
        corrected.options.skating_correction = true;
        let dt = Duration::from_millis(4);
        let standing = Point::new(0.0, corrected.eye_height, 0.0);
        for solver in [&mut corrected, &mut baseline] {
            for bone in LEGS.into_iter().flatten() {
                solver.set_rotation(bone, pose_time(0), Orientation::IDENTITY);
            }
            for ms in (0..200).step_by(4) {
                solver.set_position(Bone::Head, standing);
                solver.step(pose_time(ms), dt);
            }
            solver.set_position(Bone::Head, standing + Vector::X.scale(0.07));
        }

        let expected = baseline.step(pose_time(200), dt);
        let initial = corrected.step(pose_time(200), dt);
        for [_, shin, _] in LEGS {
            let lag = expected[shin.index()].tail.0[0] - initial[shin.index()].tail.0[0];
            assert!(lag > 0.015, "{shin:?} initial ankle lag: {lag} m");
        }

        for ms in (204..=700).step_by(4) {
            corrected.step(pose_time(ms), dt);
        }
        for [thigh, shin, _] in LEGS {
            for bone in [thigh, shin] {
                let error = corrected.latest()[bone.index()]
                    .tail
                    .distance(expected[bone.index()].tail);
                assert!(
                    error <= 0.015,
                    "{bone:?} tail error after 500 ms: {error} m"
                );
            }
        }
    }

    #[test]
    fn upper_legs_twist_preserves_fk_ik_geometry() {
        let mut baseline = solver();
        let mut twisted = solver();
        baseline.options.upper_legs_twist = 0.0;
        twisted.options.upper_legs_twist = 0.85;
        for solver in [&mut baseline, &mut twisted] {
            solver.set_rotation(
                Bone::LeftUpperLeg,
                pose_time(0),
                Rotation::from_euler_yxz(0.2, -0.1, 0.0),
            );
            solver.set_rotation(
                Bone::LeftLowerLeg,
                pose_time(0),
                Rotation::from_euler_yxz(-0.2, 0.6, 0.0),
            );
            solver.set_position(Bone::LeftUpperLeg, Point::new(-0.115, 0.58, 0.225));
            solver.step(pose_time(0), Duration::from_millis(2));
        }
        for bone in Bone::ALL {
            let a = baseline.latest()[bone.index()];
            let b = twisted.latest()[bone.index()];
            assert_eq!(
                a.with_rotation(b.rotation)
                    .with_output_orientation(b.output_orientation),
                b,
                "{bone:?}"
            );
        }
        let i = Bone::LeftUpperLeg.index();
        assert!(
            baseline.latest()[i]
                .rotation
                .angle_between(twisted.latest()[i].rotation)
                > 0.15
        );
        assert!(
            baseline.latest()[i]
                .output_orientation
                .angle_between(twisted.latest()[i].output_orientation)
                > 0.15
        );
    }

    #[test]
    fn rest_pose_separates_segment_rotation_from_bone_aligned_orientation() {
        let mut solver = solver();
        let pose = solver.step(pose_time(0), Duration::from_millis(2));
        let foot = pose[Bone::LeftFoot.index()];
        assert!(foot.rotation.angle_between(Rotation::IDENTITY) < 1e-6);
        let expected_orient = Rotation::from_axis_angle(Vector::X, std::f32::consts::FRAC_PI_2);
        assert!(foot.output_orientation.angle_between(expected_orient) < 1e-5);
        let reconstructed_tail = foot.head
            + foot
                .geometric_orientation
                .rotate_vector(Vector::Y.scale(-foot.length.0));
        assert!(reconstructed_tail.distance(foot.tail) < 1e-5);
        assert!(foot.head.0[1] - foot.tail.0[1] > 0.05);
    }

    #[test]
    fn pause_freezes_body_orientations_but_head_stays_live() {
        let mut solver = solver();
        let dt = Duration::from_millis(2);
        solver.set_rotation(Bone::Hip, pose_time(0), Rotation::IDENTITY);
        solver.set_paused(true);
        let frozen = solver.step(pose_time(0), dt)[Bone::Hip.index()].geometric_orientation;
        let turned = Rotation::from_euler_yxz(0.0, 0.5, 0.0);
        solver.set_rotation(Bone::Head, pose_time(2), turned);
        solver.set_rotation(Bone::Hip, pose_time(2), turned);
        let pose = solver.step(pose_time(2), dt);
        assert!(
            pose[Bone::Head.index()]
                .geometric_orientation
                .angle_between(turned)
                < 1e-6
        );
        assert_eq!(pose[Bone::Hip.index()].geometric_orientation, frozen);
        solver.set_paused(false);
        solver.reset_filters();
        assert!(
            solver.step(pose_time(4), dt)[Bone::Hip.index()]
                .geometric_orientation
                .angle_between(frozen)
                > 0.15
        );
    }

    #[test]
    fn pause_keeps_neck_and_body_locked_when_chest_rotates() {
        let dt = Duration::from_millis(2);
        let head_pos = Point::new(0.0, 1.60, 0.0);
        let chest_turn = Rotation::from_euler_yxz(0.65, 0.80, 0.35);

        // 1. Live Head + UpperChest/LowerChest (no physical Neck): rotating chest while paused
        // must leave Neck orientation and downstream frozen body positions completely unchanged.
        for chest_bone in [Bone::UpperChest, Bone::LowerChest] {
            let mut solver = solver();
            solver.set_position(Bone::Head, head_pos);
            solver.set_rotation(Bone::Head, pose_time(0), Rotation::IDENTITY);
            solver.set_rotation(chest_bone, pose_time(0), Rotation::IDENTITY);
            solver.set_rotation(Bone::Hip, pose_time(0), Rotation::IDENTITY);
            solver.set_paused(true);
            let frozen_pose = *solver.step(pose_time(0), dt);

            for step in 1..=5_u64 {
                let at = pose_time(step * 2);
                solver.set_rotation(chest_bone, at, chest_turn);
                solver.set_rotation(Bone::Hip, at, chest_turn);
                let pose = solver.step(at, dt);
                for bone in [Bone::Head, Bone::Neck, Bone::UpperChest, Bone::Hip] {
                    let before = frozen_pose[bone.index()];
                    let after = pose[bone.index()];
                    assert!(
                        after.head.distance(before.head) < 1e-6
                            && after.tail.distance(before.tail) < 1e-6,
                        "{chest_bone:?} pause shifted {bone:?}: {:?} -> {:?}",
                        before.tail,
                        after.tail
                    );
                    assert!(
                        after.rotation.angle_between(before.rotation) < 1e-6,
                        "{chest_bone:?} pause rotated {bone:?}"
                    );
                }
            }

            // Turning the Head while paused still keeps Head live and UpperChest frozen.
            let head_turn = Rotation::from_euler_yxz(0.25, 0.45, 0.0);
            solver.set_rotation(Bone::Head, pose_time(20), head_turn);
            solver.reset_filters_preserving_root();
            let turned_pose = solver.step(pose_time(20), dt);
            assert!(
                turned_pose[Bone::Head.index()]
                    .rotation
                    .angle_between(head_turn)
                    < 1e-5
            );
            assert!(
                turned_pose[Bone::UpperChest.index()]
                    .rotation
                    .angle_between(frozen_pose[Bone::UpperChest.index()].rotation)
                    < 1e-6
            );
        }

        // 2. No HMD (Head and Neck inactive): rotating UpperChest while paused must not turn
        // Head or Neck via spine fallback.
        {
            let mut solver = solver();
            solver.set_rotation(Bone::UpperChest, pose_time(0), Rotation::IDENTITY);
            solver.set_paused(true);
            let frozen_pose = *solver.step(pose_time(0), dt);

            solver.set_rotation(Bone::UpperChest, pose_time(2), chest_turn);
            let pose = solver.step(pose_time(2), dt);
            for bone in [Bone::Head, Bone::Neck, Bone::UpperChest] {
                assert!(
                    pose[bone.index()]
                        .rotation
                        .angle_between(frozen_pose[bone.index()].rotation)
                        < 1e-6,
                    "no-HMD pause rotated {bone:?}"
                );
            }
        }

        // 3. Mocap mode (no explicit Head position): leg/body motion while paused must not
        // advance `localizer.travel` or translate the root.
        {
            let mut solver = solver();
            solver.options.mocap_mode = true;
            for bone in [
                Bone::UpperChest,
                Bone::Hip,
                Bone::LeftUpperLeg,
                Bone::LeftLowerLeg,
                Bone::RightUpperLeg,
                Bone::RightLowerLeg,
            ] {
                solver.set_rotation(bone, pose_time(0), Rotation::IDENTITY);
            }
            solver.step(pose_time(0), dt);
            solver.set_paused(true);
            let frozen_pose = *solver.step(pose_time(2), dt);

            for step in 2..=12_u64 {
                let at = pose_time(step * 2);
                let swing = Rotation::from_euler_yxz(0.55, 0.0, 0.0);
                let back_swing = Rotation::from_euler_yxz(-0.55, 0.0, 0.0);
                solver.set_rotation(Bone::LeftUpperLeg, at, swing);
                solver.set_rotation(Bone::RightUpperLeg, at, back_swing);
                let pose = solver.step(at, dt);
                assert!(
                    pose[Bone::Head.index()]
                        .head
                        .distance(frozen_pose[Bone::Head.index()].head)
                        < 1e-6,
                    "mocap pause drifted root at step {step}"
                );
                assert!(
                    pose[Bone::Hip.index()]
                        .tail
                        .distance(frozen_pose[Bone::Hip.index()].tail)
                        < 1e-6,
                    "mocap pause drifted Hip at step {step}"
                );
            }
        }
    }

    #[test]
    fn tracking_recovers_cleanly_after_filter_reset() {
        let mut solver = solver();
        let dt = Duration::from_millis(2);
        let from = Rotation::IDENTITY;
        let to = Rotation::from_euler_yxz(0.0, 0.5, 0.0);
        solver.set_rotation(Bone::Head, pose_time(0), from);
        solver.step(pose_time(0), dt);
        solver.set_rotation(Bone::Head, pose_time(10), to);
        let result = solver.step(pose_time(10), dt)[0].geometric_orientation;
        assert!(result.angle_between(from) > 0.0);
        assert!(result.angle_between(to) > 0.05);
        solver.reset_filters();
        let result = solver.step(pose_time(12), dt)[0];
        assert!(result.geometric_orientation.angle_between(to) < 1e-5);
        assert_eq!(result.angular_velocity, Vector::ZERO);
    }

    #[test]
    fn mocap_recenter_preserves_current_head_height() {
        let mut solver = solver();
        solver.options.mocap_mode = true;
        let dt = Duration::from_millis(2);
        solver.localizer.root = Some(Point::new(1.5, 1.23, -0.8));
        solver.recenter_mocap();
        let root = solver.localizer.root.expect("root preserved");
        assert_eq!(root.0[0], 0.0);
        assert!((root.0[1] - 1.23).abs() < 1e-6);
        assert_eq!(root.0[2], 0.0);
        let head = solver.step(pose_time(2), dt)[Bone::Head.index()].head;
        assert!((head.0[1] - 1.23).abs() < 0.05);
    }

    #[test]
    fn pause_freezes_full_body_input_state_and_zeros_acceleration() {
        let mut solver = solver();
        let dt = Duration::from_millis(2);
        solver.set_rotation(Bone::Hip, pose_time(0), Rotation::IDENTITY);
        solver.set_acceleration(Bone::Hip, Vector::new(1.0, 2.0, 3.0));
        solver.set_position(Bone::LeftHand, Point::new(0.2, 1.0, -0.3));
        solver.set_paused(true);
        solver.step(pose_time(0), dt);
        let frozen = solver.frozen_body.expect("body frozen on pause");
        let hip_frozen = frozen[Bone::Hip.index() - PAUSED_BODY_START];
        assert_eq!(hip_frozen.acceleration, Vector::ZERO);
        assert!(hip_frozen.acceleration_active);
        assert!(hip_frozen.rotation_active);
        let hand_frozen = frozen[Bone::LeftHand.index() - PAUSED_BODY_START];
        assert_eq!(hand_frozen.position, Some(Point::new(0.2, 1.0, -0.3)));
    }

    #[test]
    fn leg_tweaks_suppression_skips_tweaks_without_mutating_options() {
        let mut baseline = solver();
        baseline.options.floor_clip = true;
        baseline.options.foot_plant = true;
        baseline.options.toe_snap = true;
        baseline.set_floor_level(Metres(0.5));
        baseline.set_position(Bone::Head, Point::new(0.0, 1.2, 0.0));
        let dt = Duration::from_millis(2);
        let clipped_foot = baseline.step(pose_time(0), dt)[Bone::LeftFoot.index()]
            .tail
            .0[1];

        let mut suppressed = solver();
        suppressed.options.floor_clip = true;
        suppressed.options.foot_plant = true;
        suppressed.options.toe_snap = true;
        suppressed.set_floor_level(Metres(0.5));
        suppressed.set_position(Bone::Head, Point::new(0.0, 1.2, 0.0));
        suppressed.set_leg_tweaks_suppressed(true);
        assert!(suppressed.leg_tweaks_suppressed());
        assert!(suppressed.options.floor_clip);
        let unclipped_foot = suppressed.step(pose_time(0), dt)[Bone::LeftFoot.index()]
            .tail
            .0[1];
        assert!(unclipped_foot < clipped_foot - 0.05);

        suppressed.set_leg_tweaks_suppressed(false);
        let restored_foot = suppressed.step(pose_time(2), dt)[Bone::LeftFoot.index()]
            .tail
            .0[1];
        assert!((restored_foot - clipped_foot).abs() < 0.05);
    }

    #[test]
    fn disabling_enforce_constraints_keeps_ccd_ik_constrained() {
        let mut solver = solver();
        solver.options.enforce_constraints = false;
        solver.options.constraint_mode = JointConstraintMode::Classic;
        let dt = Duration::from_millis(2);
        // Set an impossible hyperextended knee orientation on input; with enforce_constraints=false
        // the input pass does not clamp it, while CCD IK still runs constrained when solving a target.
        solver.set_position(Bone::Head, Point::new(0.0, 1.6, 0.0));
        solver.set_position(Bone::LeftFoot, Point::new(0.0, 0.9, -0.5));
        let pose = solver.step(pose_time(0), dt);
        let upper = pose[Bone::LeftUpperLeg.index()].geometric_orientation;
        let lower = pose[Bone::LeftLowerLeg.index()].geometric_orientation;
        let local_knee = upper.inverse() * lower;
        let [pitch, _, _] = local_knee.to_euler_yxz();
        assert!(
            pitch <= 0.15,
            "CCD should remain constrained, got pitch={pitch}"
        );
    }

    #[test]
    fn proportion_edits_move_only_headset_inferred_floors() {
        let mut s = solver();
        let mut p = SkeletonProportions::DEFAULT;
        p.neck += 0.03;
        s.set_proportions(p);
        assert_eq!(s.floor_level(), Metres(0.0));
        assert!(!s.floor_level_calibrated());

        s.set_position(Bone::Head, Point::new(0.0, 1.72, 0.0));
        assert!(s.reset_floor_level_if_standing(None));
        let floor = s.floor_level();
        s.set_position(Bone::Head, Point::new(0.0, 1.15, 0.0));
        assert!(!s.reset_floor_level_if_standing(None));
        p.upper_leg += 0.08;
        s.set_proportions(p);
        assert!((s.floor_level().0 - (floor.0 - 0.08)).abs() < 1e-6);
        p.hand += 0.02;
        let unchanged = s.floor_level();
        s.set_proportions(p);
        assert_eq!(s.floor_level(), unchanged);

        s.set_floor_level(unchanged);
        s.set_proportions(SkeletonProportions::DEFAULT);
        assert_eq!(s.floor_level(), unchanged);
        assert!(s.floor_level_calibrated());
    }

    #[test]
    fn standing_reset_keeps_measured_floor_until_explicitly_replaced() {
        let mut solver = solver();
        solver.set_floor_level(Metres(0.02));
        solver.set_position(Bone::Head, Point::new(0.0, 1.68, 0.0));
        assert!(!solver.reset_floor_level_if_standing(None));
        assert_eq!(solver.floor_level(), Metres(0.02));

        solver.reset_floor_level();
        assert!((solver.floor_level().0 - (1.68 - solver.eye_height)).abs() < 1e-6);
    }

    #[test]
    fn standing_floor_guard_preserves_floor_when_seated_or_lying() {
        let mut solver = solver();
        let eye_height = solver.eye_height;
        solver.set_inferred_floor_level(Metres(0.0), Metres(eye_height));

        // Seated (45 cm below standing eye height): floor stays 0.0.
        solver.set_position(Bone::Head, Point::new(0.0, eye_height - 0.45, 0.0));
        solver.set_rotation(Bone::Head, pose_time(0), Rotation::IDENTITY);
        assert!(!solver.reset_floor_level_if_standing(None));
        assert_eq!(solver.floor_level(), Metres(0.0));

        // Lying in bed (head tilted 90 deg, even near standing height): floor stays 0.0.
        solver.set_position(Bone::Head, Point::new(0.0, eye_height, 0.0));
        let tilted = Rotation::from_axis_angle(Vector::Z, 90.0_f32.to_radians());
        solver.set_rotation(Bone::Head, pose_time(2), tilted);
        assert!(!solver.reset_floor_level_if_standing(Some(tilted)));
        assert_eq!(solver.floor_level(), Metres(0.0));

        // Upright standing on a +0.12 m elevated platform: floor updates cleanly.
        solver.set_position(Bone::Head, Point::new(0.0, eye_height + 0.12, 0.0));
        solver.set_rotation(Bone::Head, pose_time(4), Rotation::IDENTITY);
        assert!(solver.reset_floor_level_if_standing(None));
        assert!((solver.floor_level().0 - 0.12).abs() < 1e-5);
    }

    #[test]
    fn first_standing_full_reset_accepts_negative_playspace_floor_and_guards_later_seated_reset() {
        let mut solver = solver();
        let eye_height = solver.eye_height;

        // Uncalibrated startup in a playspace whose floor is at -0.40 m must succeed when upright.
        solver.set_position(Bone::Head, Point::new(0.0, eye_height - 0.40, 0.0));
        solver.set_rotation(Bone::Head, pose_time(0), Rotation::IDENTITY);
        assert!(solver.reset_floor_level_if_standing(None));
        assert!((solver.floor_level().0 - (-0.40)).abs() < 1e-5);

        // Subsequent seated reset (-0.85 m implied floor) must be rejected against the -0.40 m floor.
        solver.set_position(Bone::Head, Point::new(0.0, eye_height - 0.85, 0.0));
        assert!(!solver.reset_floor_level_if_standing(None));
        assert!((solver.floor_level().0 - (-0.40)).abs() < 1e-5);
    }

    #[test]
    fn sideways_elbows_limit_tracked_and_controller_inferred_forearms_in_upper_arm_space() {
        let rad = f32::to_radians;
        for (side, [_, upper, lower, hand]) in FALLBACK_ARMS.into_iter().enumerate() {
            let sign = if side == 0 { 1.0 } else { -1.0 };
            let arm = Orientation::from_axis_angle(Vector::Z, rad(-90.0 * sign))
                * LocalRotation::from_axis_angle(Vector::Y, rad(35.0 * sign));
            let roll = LocalRotation::from_axis_angle(Vector::Y, rad(60.0 * sign));
            let bend = LocalRotation::from_axis_angle(Vector::Z, rad(80.0 * sign))
                * LocalRotation::from_axis_angle(Vector::X, rad(-15.0));
            let reverse = LocalRotation::from_axis_angle(Vector::X, rad(-18.0));
            for tracked in [false, true] {
                for (raw, expected) in [(reverse, LocalRotation::IDENTITY), (bend, bend)] {
                    let mut s = solver();
                    s.set_rotation(upper, pose_time(0), arm);
                    s.set_hand_controller_active(side, true);
                    s.set_position(hand, Point::new(0.0, 1.2, -0.3));
                    let forearm = arm * raw * roll;
                    if tracked {
                        s.set_rotation(lower, pose_time(0), forearm);
                        s.set_rotation(hand, pose_time(0), arm);
                    } else {
                        s.set_rotation(hand, pose_time(0), forearm);
                    }
                    let pose = s.step(pose_time(0), Duration::from_millis(10));
                    assert!(pose[upper.index()].rotation.angle_between(arm) < 1e-3);
                    let solved = pose[lower.index()].rotation;
                    assert!(
                        solved.angle_between(arm * expected * roll) < 1e-3,
                        "{lower:?} tracked={tracked} raw={raw:?} solved={solved:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn classic_and_disabled_limits_leave_controller_inferred_forearms_unchanged() {
        for (enabled, mode) in [
            (true, JointConstraintMode::Classic),
            (false, JointConstraintMode::Anatomical),
        ] {
            let mut s = solver();
            s.options.enforce_constraints = enabled;
            s.options.constraint_mode = mode;
            s.set_rotation(Bone::LeftUpperArm, pose_time(0), Orientation::IDENTITY);
            s.set_hand_controller_active(0, true);
            let grip = Orientation::from_axis_angle(Vector::X, -0.4);
            s.set_rotation(Bone::LeftHand, pose_time(0), grip);
            let pose = s.step(pose_time(0), Duration::from_millis(10));
            assert!(
                pose[Bone::LeftLowerArm.index()]
                    .rotation
                    .angle_between(grip)
                    < 1e-4
            );
        }
    }

    #[test]
    fn upper_arm_tracker_overrides_only_its_own_controller_position_until_removed() {
        let mut s = solver();
        let dt = Duration::from_millis(10);
        s.set_position(Bone::Head, Point::new(0.0, 1.65, 0.0));
        s.set_rotation(Bone::LeftUpperArm, pose_time(0), Orientation::IDENTITY);
        let grip = Orientation::from_axis_angle(Vector::X, 0.65);
        for (side, hand, x) in [(0, Bone::LeftHand, -0.32), (1, Bone::RightHand, 0.32)] {
            s.set_hand_controller_active(side, true);
            s.set_rotation(hand, pose_time(0), grip);
            s.set_position(hand, Point::new(x, 1.22, -0.25));
        }
        let pose = s.step(pose_time(0), dt);
        let elbow = pose[Bone::LeftUpperArm.index()].tail;
        let right_wrist = pose[Bone::RightLowerArm.index()].tail;

        let left = Point::new(-0.18, 1.36, -0.42);
        let right = Point::new(0.18, 1.36, -0.42);
        s.set_position_at(Bone::LeftHand, pose_time(10), left);
        s.set_position_at(Bone::RightHand, pose_time(10), right);
        let pose = s.step(pose_time(10), dt);
        assert!(pose[Bone::LeftUpperArm.index()].tail.distance(elbow) < 1e-5);
        let forearm = pose[Bone::LeftLowerArm.index()];
        assert!(forearm.rotation.angle_between(grip) < 1e-4);
        assert!(forearm.tail.distance(left) > 0.1);
        assert!(right_wrist.distance(pose[Bone::RightLowerArm.index()].tail) > 0.1);
        assert!(pose[Bone::RightLowerArm.index()].tail.distance(right) < 0.05);

        s.set_rotation(Bone::LeftUpperArm, pose_time(20), grip);
        let pose = s.step(pose_time(20), dt);
        assert!(pose[Bone::LeftUpperArm.index()].tail.distance(elbow) > 0.05);
        assert!(pose[Bone::LeftLowerArm.index()].tail.distance(left) > 0.1);

        s.clear_input(Bone::LeftUpperArm);
        let pose = s.step(pose_time(30), dt);
        assert!(pose[Bone::LeftLowerArm.index()].tail.distance(left) < 0.05);
    }

    #[test]
    fn forearm_only_imu_pronation_preserves_fk_elbow_despite_controller_position() {
        let solve_with_roll = |roll_deg: f32| {
            let mut solver = solver();
            solver.set_position(Bone::Head, Point::new(0.0, 1.6, 0.0));
            let base = Orientation::from_axis_angle(Vector::X, 45.0_f32.to_radians());
            let roll = LocalRotation::from_axis_angle(Vector::Y, roll_deg.to_radians());
            solver.set_rotation(Bone::LeftLowerArm, pose_time(0), base * roll);
            let dt = Duration::from_millis(2);
            let wrist = solver.step(pose_time(0), dt)[Bone::LeftLowerArm.index()].tail;
            solver.set_position(Bone::LeftHand, Point::new(-0.18, 1.15, -0.25));
            let pose = solver.step(pose_time(2), dt);
            assert!(pose[Bone::LeftLowerArm.index()].tail.distance(wrist) < 1e-5);
            (
                pose[Bone::LeftUpperArm.index()].tail,
                pose[Bone::LeftLowerArm.index()].rotation,
            )
        };
        let (elbow_neutral, forearm_neutral) = solve_with_roll(0.0);
        let (elbow_pronated, forearm_pronated) = solve_with_roll(60.0);
        assert!(
            elbow_neutral.distance(elbow_pronated) < 0.01,
            "forearm roll moved elbow by {}",
            elbow_neutral.distance(elbow_pronated)
        );
        assert!(
            forearm_neutral.angle_between(forearm_pronated).to_degrees() > 40.0,
            "forearm pronation lost: {}",
            forearm_neutral.angle_between(forearm_pronated).to_degrees()
        );
    }

    #[test]
    fn six_dof_hand_recovers_angle_relative_to_ik_forearm_and_updates_fingers() {
        let mut solver = solver();
        let eye_height = solver.eye_height;
        solver.set_position(Bone::Head, Point::new(0.0, eye_height, 0.0));
        let resting = solver.step(pose_time(0), Duration::from_millis(2));
        let shoulder = resting[Bone::LeftUpperArm.index()].head;
        // Raise hand target up/forward ~125 deg relative to straight-down FK rest (> 95 deg wrist swing cone
        // relative to vertical FK forearm, yet well within limits relative to the raised IK forearm).
        let reach = resting[Bone::LeftUpperArm.index()].length.0
            + resting[Bone::LeftLowerArm.index()].length.0;
        let hand_pos = shoulder + Vector::new(-0.08, 0.25, -(reach * 0.72));
        let hand_rot = Orientation::from_axis_angle(Vector::X, 125.0_f32.to_radians());
        solver.set_position(Bone::LeftHand, hand_pos);
        solver.set_rotation(Bone::LeftHand, pose_time(2), hand_rot);
        let pose = solver.step(pose_time(2), Duration::from_millis(2));

        let solved_hand = pose[Bone::LeftHand.index()].rotation;
        let hand_err_deg = solved_hand.angle_between(hand_rot).to_degrees();
        assert!(
            hand_err_deg < 5.0,
            "6DoF hand kept stale FK-forearm clamp instead of re-constraining against IK forearm: err={hand_err_deg} deg"
        );
        // Untracked proximal finger must curl relative to final solved_hand (~0.15 rad curl), not old pre-IK hand.
        let finger_delta_deg = pose[Bone::LeftIndexProximal.index()]
            .rotation
            .angle_between(solved_hand)
            .to_degrees();
        assert!(
            (finger_delta_deg - 0.15_f32.to_degrees()).abs() < 1.5,
            "untracked finger did not follow final 6DoF hand: delta={finger_delta_deg} deg"
        );
    }

    #[test]
    fn only_anatomical_reconstrains_tracked_feet_after_ik_bends_one_shin() {
        let dt = Duration::from_millis(4);
        let tracked = Orientation::from_axis_angle(Vector::X, -80.0_f32.to_radians());
        for mode in [
            JointConstraintMode::Classic,
            JointConstraintMode::Anatomical,
        ] {
            let mut s = solver();
            s.options.constraint_mode = mode;
            s.set_proportions(SkeletonProportions {
                foot_shift: 0.0,
                ..SkeletonProportions::DEFAULT
            });
            let rest = s.step(pose_time(0), dt)[Bone::LeftFoot.index()].head;
            for [_, _, foot] in LEGS {
                s.set_rotation(foot, pose_time(4), tracked);
            }
            s.set_position(Bone::LeftFoot, rest + Vector::Y.scale(0.25));
            let pose = s.step(pose_time(4), dt);
            let shin = pose[Bone::LeftLowerLeg.index()].rotation;
            let left = pose[Bone::LeftFoot.index()].rotation;
            let right = pose[Bone::RightFoot.index()].rotation;
            assert!(shin.angle_between(Orientation::IDENTITY).to_degrees() > 35.0);
            assert!(right.angle_between(tracked).to_degrees() > 15.0);
            match mode {
                JointConstraintMode::Classic => assert!(left.angle_between(right) < 1e-3),
                JointConstraintMode::Anatomical => assert!(left.angle_between(tracked) < 1e-3),
            }
        }
    }

    #[test]
    fn post_ik_floor_clip_lifts_tilted_foot_after_ankle_constraint() {
        let mut solver = solver();
        solver.set_floor_level(Metres(0.0));
        solver.options.floor_clip = true;
        solver.options.foot_plant = false;
        solver.options.toe_snap = false;
        solver.options.skating_correction = false;
        let eye_height = solver.eye_height;
        // Drop headset slightly so the ankle sits low enough that rolling the foot pushes
        // the lateral OBB edge below floor, even after IK + anatomical constrain_feet.
        solver.set_position(Bone::Head, Point::new(0.0, eye_height - 0.03, 0.0));
        let rolled_foot = Rotation::from_axis_angle(Vector::Z, 75.0_f32.to_radians());
        solver.set_rotation(Bone::LeftFoot, pose_time(0), rolled_foot);

        let left_foot = solver.step(pose_time(0), Duration::from_millis(2))[Bone::LeftFoot.index()];
        let contact = solver.geometry[Bone::LeftFoot.index()]
            .collider
            .lowest_contact(&left_foot, solver.geometry[Bone::LeftFoot.index()].tail);
        assert!(
            contact.min_y >= -1e-3,
            "post-IK FootObb dipped below floor: min_y={}",
            contact.min_y
        );
    }

    #[test]
    fn standing_look_down_keeps_chest_upright_and_knees_straight() {
        let mut solver = solver();
        solver.set_floor_level(Metres(0.0));
        let eye_height = solver.eye_height;
        solver.set_position(Bone::Head, Point::new(0.0, eye_height, 0.0));
        solver.set_rotation(
            Bone::Head,
            pose_time(0),
            Orientation::from_axis_angle(Vector::X, (-75.0_f32).to_radians()),
        );
        for bone in [
            Bone::UpperChest,
            Bone::Hip,
            Bone::LeftUpperLeg,
            Bone::LeftLowerLeg,
            Bone::RightUpperLeg,
            Bone::RightLowerLeg,
        ] {
            solver.set_rotation(bone, pose_time(0), Orientation::IDENTITY);
        }

        let pose = solver.step(pose_time(0), Duration::from_millis(2));
        let chest_tilt = pose[Bone::UpperChest.index()]
            .rotation
            .angle_between(Orientation::IDENTITY)
            .to_degrees();
        assert!(
            chest_tilt < 1.0,
            "look-down dragged UpperChest by {chest_tilt} deg"
        );
        for [thigh, shin, _] in LEGS {
            let knee_angle = pose[thigh.index()]
                .rotation
                .angle_between(pose[shin.index()].rotation)
                .to_degrees();
            assert!(
                knee_angle < 2.0,
                "standing look-down bent {shin:?} by {knee_angle} deg"
            );
        }
    }

    #[test]
    fn standing_thigh_adduction_is_not_amplified() {
        let mut knee_solver = solver();
        knee_solver.set_floor_level(Metres(0.0));
        knee_solver.options.skating_correction = false;
        let eye_height = knee_solver.eye_height;
        knee_solver.set_position(Bone::Head, Point::new(0.0, eye_height, 0.0));
        knee_solver.set_rotation(Bone::UpperChest, pose_time(0), Orientation::IDENTITY);
        knee_solver.set_rotation(Bone::Hip, pose_time(0), Orientation::IDENTITY);
        knee_solver.set_rotation(
            Bone::LeftUpperLeg,
            pose_time(0),
            Orientation::from_axis_angle(Vector::Z, 5.0_f32.to_radians()),
        );
        knee_solver.set_rotation(
            Bone::RightUpperLeg,
            pose_time(0),
            Orientation::from_axis_angle(Vector::Z, (-5.0_f32).to_radians()),
        );
        knee_solver.set_rotation(Bone::LeftLowerLeg, pose_time(0), Orientation::IDENTITY);
        knee_solver.set_rotation(Bone::RightLowerLeg, pose_time(0), Orientation::IDENTITY);
        let knee_pose = knee_solver.step(pose_time(0), Duration::from_millis(2));
        let converged_knee_sep = knee_pose[Bone::RightUpperLeg.index()].tail.0[0]
            - knee_pose[Bone::LeftUpperLeg.index()].tail.0[0];
        let p = SkeletonProportions::DEFAULT;
        let expected = p.hips_width - 2.0 * p.upper_leg * 5.0_f32.to_radians().sin();
        assert!((converged_knee_sep - expected).abs() < 1e-5);
    }

    #[test]
    fn floor_lift_does_not_swivel_a_slightly_hyperextended_knee_sideways() {
        let mut s = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
        s.set_position(Bone::Head, Point::new(0.0, s.eye_height - 0.025, 0.0));
        for bone in [Bone::Head, Bone::UpperChest, Bone::Hip] {
            s.set_rotation(bone, pose_time(0), Orientation::IDENTITY);
        }
        for [thigh, shin, foot] in LEGS {
            let dip = Orientation::from_axis_angle(Vector::X, -9.0_f32.to_radians());
            s.set_rotation(thigh, pose_time(0), dip);
            s.set_rotation(shin, pose_time(0), Orientation::IDENTITY);
            s.set_rotation(foot, pose_time(0), Orientation::IDENTITY);
        }
        let pose = s.step(pose_time(0), Duration::from_millis(4));
        for [thigh, _, foot] in LEGS {
            let knee = pose[thigh.index()];
            assert!((knee.tail - knee.head).0[0].abs() < 0.001);
            let floor = SkeletonProportions::DEFAULT.foot_distance;
            assert!(pose[foot.index()].head.0[1] >= floor - 0.001);
        }
    }

    #[test]
    fn standing_legs_together_separates_feet() {
        let mut foot_solver = solver();
        let eye_height = foot_solver.eye_height;
        foot_solver.set_floor_level(Metres(0.0));
        foot_solver.options.skating_correction = false;
        foot_solver.set_position(Bone::Head, Point::new(0.0, eye_height, 0.0));
        foot_solver.set_rotation(Bone::UpperChest, pose_time(0), Orientation::IDENTITY);
        foot_solver.set_rotation(Bone::Hip, pose_time(0), Orientation::IDENTITY);
        for (side, [thigh, shin, _]) in [1.0_f32, -1.0].into_iter().zip(LEGS) {
            foot_solver.set_rotation(
                thigh,
                pose_time(0),
                Orientation::from_axis_angle(Vector::Z, side * 8.0_f32.to_radians()),
            );
            foot_solver.set_rotation(
                shin,
                pose_time(0),
                Orientation::from_axis_angle(Vector::Z, side * 6.0_f32.to_radians()),
            );
        }

        let pose = foot_solver.step(pose_time(0), Duration::from_millis(2));
        let knee_sep = pose[Bone::RightUpperLeg.index()].tail.0[0]
            - pose[Bone::LeftUpperLeg.index()].tail.0[0];
        let ankle_sep = pose[Bone::RightLowerLeg.index()].tail.0[0]
            - pose[Bone::LeftLowerLeg.index()].tail.0[0];
        assert!(
            ankle_sep < knee_sep && knee_sep < SkeletonProportions::DEFAULT.hips_width,
            "foot separation lost inward leg alignment: knees={knee_sep}, ankles={ankle_sep}"
        );
        assert!(
            ankle_sep >= 0.085,
            "feet still overlapped when standing with legs together: ankle_sep={ankle_sep}"
        );
    }

    #[test]
    fn knee_separation_tracks_hip_heading_and_preserves_leg_lengths_and_feet() {
        let dt = Duration::from_millis(4);
        let heading = Orientation::from_axis_angle(Vector::Y, 1.2);
        let right = heading.rotate_vector(Vector::X);
        for flexion in [0.0, std::f32::consts::FRAC_PI_2] {
            let mut s = solver();
            s.options.knee_valgus_standing_deg = [3.0, -2.0];
            s.options.knee_valgus_bent_deg = [-2.0, 3.0];
            for bone in [Bone::UpperChest, Bone::Hip, Bone::LeftFoot] {
                s.set_rotation(bone, pose_time(0), heading);
            }
            for [thigh, shin, _] in LEGS {
                let rotation = heading * LocalRotation::from_axis_angle(Vector::X, flexion);
                s.set_rotation(thigh, pose_time(0), rotation);
                s.set_rotation(shin, pose_time(0), heading);
            }
            let base = *s.step(pose_time(0), dt);
            for (ms, angle) in [(4, 4.0_f32), (8, -4.0)] {
                s.options.knee_separation_deg = angle;
                let pose = s.step(pose_time(ms), dt);
                for (side, [thigh, shin, foot]) in [-1.0, 1.0].into_iter().zip(LEGS) {
                    let upper = pose[thigh.index()];
                    let lower = pose[shin.index()];
                    let shift = (upper.tail - base[thigh.index()].tail).dot(right) * side;
                    let expected = upper.length.0 * angle.to_radians().sin();
                    assert!(
                        (shift - expected).abs() < 0.002,
                        "{thigh:?}: {shift} vs {expected}"
                    );
                    assert_eq!(upper.tail, lower.head);
                    assert_eq!(lower.tail, pose[foot.index()].head);
                    for bone in [upper, lower] {
                        let down = Vector::Y.scale(-bone.length.0);
                        let endpoint = bone.head + bone.geometric_orientation.rotate_vector(down);
                        assert!(endpoint.distance(bone.tail) < 1e-5);
                        let output = bone.head + bone.output_orientation.rotate_vector(down);
                        assert!(output.distance(bone.tail) < 1e-5);
                    }
                    let tolerance = if flexion == 0.0 { 0.005 } else { 1e-5 };
                    assert!(lower.tail.distance(base[shin.index()].tail) < tolerance);
                    assert!(pose[foot.index()].tail.distance(base[foot.index()].tail) < tolerance);
                }
            }
            s.set_leg_tweaks_suppressed(true);
            let restored = s.step(pose_time(12), dt);
            for [thigh, shin, _] in LEGS {
                for i in [thigh.index(), shin.index()] {
                    assert!(restored[i].tail.distance(base[i].tail) < 1e-5);
                }
            }
        }
    }

    #[test]
    fn knee_separation_fades_when_reclining_without_erasing_shin_alignment() {
        let solve = |torso: Orientation, spacing: f32| {
            let mut s = solver();
            s.options.knee_separation_deg = spacing;
            s.options.knee_valgus_standing_deg = [4.0, 4.0];
            for bone in [
                Bone::UpperChest,
                Bone::Hip,
                Bone::LeftUpperLeg,
                Bone::LeftLowerLeg,
            ] {
                s.set_rotation(bone, pose_time(0), torso);
            }
            let pose = s.step(pose_time(0), Duration::from_millis(4));
            let thigh = pose[Bone::LeftUpperLeg.index()];
            let shin = pose[Bone::LeftLowerLeg.index()];
            let outward = torso.rotate_vector(Vector::X.scale(-1.0));
            (
                (thigh.tail - thigh.head).dot(outward),
                (shin.tail - shin.head).dot(outward),
            )
        };

        let mut previous = f32::INFINITY;
        for degrees in 55..=90 {
            let torso = Orientation::from_axis_angle(Vector::X, (degrees as f32).to_radians());
            let (knee, _) = solve(torso, 2.0);
            if degrees == 55 {
                assert!(knee > 0.01);
            } else {
                assert!(
                    knee <= previous + 1e-6 && previous - knee < 0.003,
                    "{degrees}: {knee}"
                );
            }
            previous = knee;
        }
        for axis in [
            Vector::X,
            Vector::X.scale(-1.0),
            Vector::Z,
            Vector::Z.scale(-1.0),
        ] {
            let torso = Orientation::from_axis_angle(axis, std::f32::consts::FRAC_PI_2);
            let (knee, ankle) = solve(torso, 2.0);
            assert!(
                knee.abs() < 1e-5 && ankle > 0.02,
                "{axis:?}: {knee}, {ankle}"
            );
            assert_eq!(solve(torso, -2.0), (knee, ankle));
        }
    }

    #[test]
    fn knee_separation_keeps_six_dof_ankle_fixed_even_at_full_extension() {
        let solve = |angle, lift| {
            let mut s = solver();
            s.set_proportions(SkeletonProportions {
                foot_shift: 0.0,
                ..SkeletonProportions::DEFAULT
            });
            let dt = Duration::from_millis(4);
            let rest = s.step(pose_time(0), dt)[Bone::LeftFoot.index()].head;
            let target = rest + Vector::Y.scale(lift);
            s.set_rotation(Bone::LeftFoot, pose_time(4), Orientation::IDENTITY);
            s.set_position(Bone::LeftFoot, target);
            s.options.knee_separation_deg = angle;
            let pose = s.step(pose_time(4), dt);
            assert!(pose[Bone::LeftFoot.index()].head.distance(target) < 1e-4);
            pose[Bone::LeftUpperLeg.index()].tail
        };
        assert_eq!(solve(0.0, 0.0), solve(8.0, 0.0));
        assert!(solve(8.0, 0.2).0[0] < solve(0.0, 0.2).0[0] - 0.04);
    }

    #[test]
    fn knee_separation_constrains_tracked_foot_against_adjusted_shin() {
        let mut s = solver();
        s.options.knee_separation_deg = 8.0;
        for bone in [Bone::LeftUpperLeg, Bone::LeftLowerLeg] {
            s.set_rotation(bone, pose_time(0), Orientation::IDENTITY);
        }
        s.set_rotation(
            Bone::LeftFoot,
            pose_time(0),
            Orientation::from_axis_angle(Vector::Z, -40.0_f32.to_radians()),
        );
        let pose = s.step(pose_time(0), Duration::from_millis(4));
        let shin = pose[Bone::LeftLowerLeg.index()].rotation;
        let foot = pose[Bone::LeftFoot.index()].rotation;
        let local = shin.inverse() * foot;
        assert!((local.angle_between(LocalRotation::IDENTITY).to_degrees() - 30.0).abs() < 0.1);
    }

    #[test]
    fn knee_alignment_zero_offsets_are_bit_for_bit_identical() {
        let mut a = solver();
        let mut b = solver();
        b.options.knee_valgus_standing_deg = [0.0, 0.0];
        b.options.knee_valgus_bent_deg = [0.0, 0.0];
        let thigh_sit = Orientation::from_axis_angle(Vector::X, 90.0_f32.to_radians());
        for s in [&mut a, &mut b] {
            let eye_height = s.eye_height;
            s.set_position(Bone::Head, Point::new(0.0, eye_height, 0.0));
            s.set_rotation(Bone::UpperChest, pose_time(0), Orientation::IDENTITY);
            s.set_rotation(Bone::Hip, pose_time(0), Orientation::IDENTITY);
            s.set_rotation(Bone::LeftUpperLeg, pose_time(0), thigh_sit);
            s.set_rotation(Bone::RightUpperLeg, pose_time(0), thigh_sit);
            s.set_rotation(Bone::LeftLowerLeg, pose_time(0), Orientation::IDENTITY);
            s.set_rotation(Bone::RightLowerLeg, pose_time(0), Orientation::IDENTITY);
        }
        let pose_a = a.step(pose_time(0), Duration::from_millis(2));
        let pose_b = b.step(pose_time(0), Duration::from_millis(2));
        for (ba, bb) in pose_a.iter().zip(pose_b.iter()) {
            assert_eq!(ba.head.0, bb.head.0);
            assert_eq!(ba.tail.0, bb.tail.0);
            assert_eq!(ba.rotation.xyzw(), bb.rotation.xyzw());
        }

        let mut raw_rots = [None; 13];
        raw_rots[2] = Some(Orientation::IDENTITY);
        raw_rots[6] = Some(Orientation::IDENTITY);
        raw_rots[7] = Some(thigh_sit);
        raw_rots[8] = Some(Orientation::IDENTITY);
        raw_rots[10] = Some(thigh_sit);
        raw_rots[11] = Some(Orientation::IDENTITY);
        let ab_a = impute_autobone_frame(&raw_rots, &SkeletonOptions::default());
        let ab_b = impute_autobone_frame(&raw_rots, &b.options);
        for (ra, rb) in ab_a.iter().zip(ab_b.iter()) {
            assert_eq!(ra.xyzw(), rb.xyzw());
        }
    }

    #[test]
    fn knee_alignment_standing_moves_ankles_outward_for_positive_and_inward_for_negative() {
        let setup = |standing: [f32; 2]| {
            let mut s = solver();
            s.set_floor_level(Metres(0.0));
            s.options.skating_correction = false;
            s.options.floor_clip = false;
            s.options.knee_valgus_standing_deg = standing;
            let eye_height = s.eye_height;
            s.set_position(Bone::Head, Point::new(0.0, eye_height, 0.0));
            for bone in [
                Bone::UpperChest,
                Bone::Hip,
                Bone::LeftUpperLeg,
                Bone::LeftLowerLeg,
                Bone::RightUpperLeg,
                Bone::RightLowerLeg,
            ] {
                s.set_rotation(bone, pose_time(0), Orientation::IDENTITY);
            }
            s.step(pose_time(0), Duration::from_millis(2)).to_owned()
        };

        let neutral = setup([0.0, 0.0]);
        let outward = setup([8.0, 8.0]);
        let inward = setup([-5.0, 0.0]);

        let neutral_sep = neutral[Bone::RightLowerLeg.index()].tail.0[0]
            - neutral[Bone::LeftLowerLeg.index()].tail.0[0];
        let outward_sep = outward[Bone::RightLowerLeg.index()].tail.0[0]
            - outward[Bone::LeftLowerLeg.index()].tail.0[0];
        let lower_len = (neutral[Bone::RightLowerLeg.index()].head.0[1]
            - neutral[Bone::RightLowerLeg.index()].tail.0[1])
            .abs();
        let expected_delta = 2.0 * lower_len * 8.0_f32.to_radians().sin();
        assert!(
            ((outward_sep - neutral_sep) - expected_delta).abs() < 1e-4,
            "standing +8 deg valgus ankle widening mismatch: got {}, expected {expected_delta}",
            outward_sep - neutral_sep
        );
        // Knee centers remain fixed while shins tilt outward.
        assert!(
            (outward[Bone::LeftUpperLeg.index()].tail.0[0]
                - neutral[Bone::LeftUpperLeg.index()].tail.0[0])
                .abs()
                < 1e-5
        );
        // Independent left-only inward (-5 deg) moves left ankle toward +X midline and leaves right untouched.
        assert!(
            inward[Bone::LeftLowerLeg.index()].tail.0[0]
                > neutral[Bone::LeftLowerLeg.index()].tail.0[0] + 0.03
        );
        assert!(
            (inward[Bone::RightLowerLeg.index()].tail.0[0]
                - neutral[Bone::RightLowerLeg.index()].tail.0[0])
                .abs()
                < 1e-5
        );
    }

    #[test]
    fn knee_alignment_bent_90_separates_ankles_while_keeping_knee_centers_fixed() {
        let run_pose = |thigh_deg: f32, shin_deg: f32, standing: [f32; 2], bent: [f32; 2]| {
            let mut s = solver();
            s.options.skating_correction = false;
            s.options.floor_clip = false;
            s.options.foot_plant = false;
            s.options.toe_snap = false;
            s.options.knee_valgus_standing_deg = standing;
            s.options.knee_valgus_bent_deg = bent;
            let eye_height = s.eye_height;
            s.set_position(Bone::Head, Point::new(0.0, eye_height, 0.0));
            s.set_rotation(Bone::UpperChest, pose_time(0), Orientation::IDENTITY);
            s.set_rotation(Bone::Hip, pose_time(0), Orientation::IDENTITY);
            let thigh_rot = Orientation::from_axis_angle(Vector::X, thigh_deg.to_radians());
            let shin_rot = Orientation::from_axis_angle(Vector::X, shin_deg.to_radians());
            s.set_rotation(Bone::LeftUpperLeg, pose_time(0), thigh_rot);
            s.set_rotation(Bone::RightUpperLeg, pose_time(0), thigh_rot);
            s.set_rotation(Bone::LeftLowerLeg, pose_time(0), shin_rot);
            s.set_rotation(Bone::RightLowerLeg, pose_time(0), shin_rot);
            s.step(pose_time(0), Duration::from_millis(2)).to_owned()
        };

        // 1. Seated 90 deg knee flexion: thighs horizontal forward (+90 X), shins vertical down (0 X).
        let sit_neutral = run_pose(90.0, 0.0, [0.0, 0.0], [0.0, 0.0]);
        let sit_wide = run_pose(90.0, 0.0, [0.0, 0.0], [10.0, 10.0]);
        let sit_knee_neutral = sit_neutral[Bone::RightUpperLeg.index()].tail.0[0]
            - sit_neutral[Bone::LeftUpperLeg.index()].tail.0[0];
        let sit_knee_wide = sit_wide[Bone::RightUpperLeg.index()].tail.0[0]
            - sit_wide[Bone::LeftUpperLeg.index()].tail.0[0];
        assert!(
            (sit_knee_wide - sit_knee_neutral).abs() < 1e-5,
            "shin alignment must not move knee centers: {sit_knee_neutral} -> {sit_knee_wide}"
        );
        let sit_ankle_neutral = sit_neutral[Bone::RightLowerLeg.index()].tail.0[0]
            - sit_neutral[Bone::LeftLowerLeg.index()].tail.0[0];
        let sit_ankle_wide = sit_wide[Bone::RightLowerLeg.index()].tail.0[0]
            - sit_wide[Bone::LeftLowerLeg.index()].tail.0[0];
        let lower_len = (sit_neutral[Bone::RightLowerLeg.index()].head.0[1]
            - sit_neutral[Bone::RightLowerLeg.index()].tail.0[1])
            .abs();
        let expected_delta = 2.0 * lower_len * 10.0_f32.to_radians().sin();
        assert!(
            ((sit_ankle_wide - sit_ankle_neutral) - expected_delta).abs() < 1e-4,
            "seated 90 deg ankle separation mismatch: got {}, expected {expected_delta}",
            sit_ankle_wide - sit_ankle_neutral
        );

        // 2. Standing 90 deg heel kick (thigh vertical, shin -90 X back): post-multiply still widens ankles laterally.
        let kick_neutral = run_pose(0.0, -90.0, [0.0, 0.0], [0.0, 0.0]);
        let kick_wide = run_pose(0.0, -90.0, [0.0, 0.0], [10.0, 10.0]);
        let kick_ankle_neutral = kick_neutral[Bone::RightLowerLeg.index()].tail.0[0]
            - kick_neutral[Bone::LeftLowerLeg.index()].tail.0[0];
        let kick_ankle_wide = kick_wide[Bone::RightLowerLeg.index()].tail.0[0]
            - kick_wide[Bone::LeftLowerLeg.index()].tail.0[0];
        assert!(
            ((kick_ankle_wide - kick_ankle_neutral) - expected_delta).abs() < 1e-4,
            "heel-kick 90 deg post-multiply ankle separation mismatch: got {}, expected {expected_delta}",
            kick_ankle_wide - kick_ankle_neutral
        );

        // 3. Opposite standing (-6 deg) and bent (+10 deg) blend cleanly through smoothstep midpoint (+2 deg) at 45 deg flexion.
        let mid_neutral = run_pose(45.0, 0.0, [0.0, 0.0], [0.0, 0.0]);
        let mid_blended = run_pose(45.0, 0.0, [-6.0, -6.0], [10.0, 10.0]);
        let mid_delta = (mid_blended[Bone::RightLowerLeg.index()].tail.0[0]
            - mid_blended[Bone::LeftLowerLeg.index()].tail.0[0])
            - (mid_neutral[Bone::RightLowerLeg.index()].tail.0[0]
                - mid_neutral[Bone::LeftLowerLeg.index()].tail.0[0]);
        let expected_mid = 2.0 * lower_len * 2.0_f32.to_radians().sin();
        assert!(
            (mid_delta - expected_mid).abs() < 1e-4,
            "45 deg midpoint interpolation mismatch: got {mid_delta}, expected {expected_mid}"
        );
    }

    #[test]
    fn knee_alignment_untracked_foot_inherits_compensated_shin_and_autobone_matches() {
        // Untracked LeftFoot inherits compensated LeftLowerLeg; tracked RightFoot retains its own observation.
        let mut raw_rots = [None; 13];
        raw_rots[2] = Some(Orientation::IDENTITY); // UpperChest
        raw_rots[6] = Some(Orientation::IDENTITY); // Hip
        raw_rots[7] = Some(Orientation::IDENTITY); // LeftUpperLeg
        raw_rots[8] = Some(Orientation::IDENTITY); // LeftLowerLeg (untracked LeftFoot)
        raw_rots[10] = Some(Orientation::IDENTITY); // RightUpperLeg
        raw_rots[11] = Some(Orientation::IDENTITY); // RightLowerLeg
        raw_rots[12] = Some(Orientation::IDENTITY); // RightFoot (tracked)

        let options = SkeletonOptions {
            knee_valgus_standing_deg: [9.0, 9.0],
            knee_valgus_bent_deg: [0.0, 0.0],
            enforce_constraints: true,
            ..SkeletonOptions::default()
        };
        let imputed = impute_autobone_frame(&raw_rots, &options);
        // AUTOBONE_BONES: [7]=LeftUpperLeg, [8]=LeftLowerLeg, [9]=LeftFoot, [10]=RightUpperLeg, [11]=RightLowerLeg, [12]=RightFoot
        assert!(
            imputed[8].angle_between(imputed[9]) < 1e-5,
            "untracked LeftFoot must inherit compensated LeftLowerLeg rotation"
        );
        assert!(
            imputed[8].angle_between(Orientation::IDENTITY).to_degrees() > 8.5,
            "compensated LeftLowerLeg should rotate by ~9 deg"
        );
        assert!(
            imputed[12]
                .angle_between(Orientation::IDENTITY)
                .to_degrees()
                < 0.1,
            "tracked RightFoot must retain its independent observation"
        );

        let mut live = solver();
        live.options = options;
        let eye_height = live.eye_height;
        live.set_position(Bone::Head, Point::new(0.0, eye_height, 0.0));
        live.set_rotation(Bone::UpperChest, pose_time(0), Orientation::IDENTITY);
        live.set_rotation(Bone::Hip, pose_time(0), Orientation::IDENTITY);
        live.set_rotation(Bone::LeftUpperLeg, pose_time(0), Orientation::IDENTITY);
        live.set_rotation(Bone::LeftLowerLeg, pose_time(0), Orientation::IDENTITY);
        live.set_rotation(Bone::RightUpperLeg, pose_time(0), Orientation::IDENTITY);
        live.set_rotation(Bone::RightLowerLeg, pose_time(0), Orientation::IDENTITY);
        live.set_rotation(Bone::RightFoot, pose_time(0), Orientation::IDENTITY);
        let pose = live.step(pose_time(0), Duration::from_millis(2));
        assert!(
            pose[Bone::LeftLowerLeg.index()]
                .rotation
                .angle_between(imputed[8])
                < 1e-4,
            "live solver and impute_autobone_frame must apply identical LeftLowerLeg compensation"
        );
    }

    #[test]
    fn fallback_arm_anchors_use_direct_observations_and_end_at_the_wrist() {
        let mut s = solver();
        let at = pose_time(0);
        for bone in [Bone::LeftUpperArm, Bone::RightUpperArm] {
            s.set_rotation(bone, at, Orientation::IDENTITY);
        }
        s.step(at, Duration::from_millis(10));
        for arm in s.last_fallback_arms() {
            assert_eq!(arm.unwrap().direct_obs_mask, FALLBACK_OBS_UPPER_ARM);
        }

        s.set_rotation(Bone::UpperChest, at, Orientation::IDENTITY);
        for (side, [_, _, lower, _]) in FALLBACK_ARMS.into_iter().enumerate() {
            s.set_rotation(lower, at, Orientation::IDENTITY);
            s.set_hand_imu_rotation(side, at, Orientation::IDENTITY);
        }
        s.step(pose_time(10), Duration::from_millis(10));
        for (side, [_, _, lower, hand]) in FALLBACK_ARMS.into_iter().enumerate() {
            let arm = s.last_fallback_arms()[side].unwrap();
            assert_eq!(
                arm.direct_obs_mask,
                FALLBACK_OBS_UPPER_ARM
                    | FALLBACK_OBS_LOWER_ARM
                    | FALLBACK_OBS_HAND
                    | FALLBACK_OBS_TORSO
            );
            assert_eq!(arm.wrist_pos, s.latest()[lower.index()].tail.0);
            assert_ne!(arm.wrist_pos, s.last_fallback_hands()[side].unwrap().tail.0);
            assert_eq!(s.last_wrist_dependencies()[side] & (1 << hand.index()), 0);
            assert_ne!(s.last_hand_dependencies()[side] & (1 << hand.index()), 0);
            assert_eq!(s.last_elbow_dependencies()[side] & (1 << lower.index()), 0);
        }
    }

    #[test]
    fn dual_lane_wrist_keeps_tracked_arm_fk_and_isolates_controller_rotation() {
        for prediction_strength in [0.0_f32, 0.25_f32] {
            let mut s = solver();
            s.options.prediction_strength = prediction_strength;
            s.options.use_tracker_positions = true;
            let t0 = pose_time(0);
            let t1 = pose_time(10);
            let t2 = pose_time(20);
            let head_pos = Point::new(0.0, 1.65, 0.0);
            s.set_position(Bone::Head, head_pos);
            s.set_rotation(Bone::Head, t0, Orientation::IDENTITY);
            s.set_rotation(Bone::UpperChest, t0, Orientation::IDENTITY);
            s.set_rotation(Bone::LeftUpperArm, t0, Orientation::IDENTITY);
            s.set_rotation(Bone::LeftLowerArm, t0, Orientation::IDENTITY);
            let imu_rot = Orientation::from_axis_angle(Vector::X, 0.35);
            s.set_hand_imu_rotation(0, t0, imu_rot);

            // Baseline with no controller active: main wrist == fallback wrist (pure FK).
            s.set_hand_controller_active(0, false);
            let baseline_main = s.step(t0, Duration::from_millis(10))[Bone::LeftHand.index()];
            let baseline_fb = s.last_fallback_hands()[0].expect("fallback left hand");
            assert!(baseline_main.tail.distance(baseline_fb.tail) < 1e-4);

            s.set_hand_controller_active(0, true);
            let ctrl_pos = Point::new(-0.35, 1.35, -0.42);
            let ctrl_rot = Orientation::from_axis_angle(Vector::X, 0.75);
            s.set_position_at(Bone::LeftHand, t1, ctrl_pos);
            s.set_rotation(Bone::LeftHand, t1, ctrl_rot);
            let with_ctrl_main = s.step(t1, Duration::from_millis(10))[Bone::LeftHand.index()];
            let with_ctrl_fb = s.last_fallback_hands()[0].expect("fallback left hand");
            assert!(
                with_ctrl_main.head.distance(baseline_main.head) < 1e-5,
                "controller position moved the tracked wrist (pred={prediction_strength})"
            );
            assert!(with_ctrl_main.rotation.angle_between(ctrl_rot) < 1e-4);
            assert!(
                with_ctrl_fb.tail.distance(baseline_fb.tail) < 1e-5,
                "controller changed fallback FK (pred={prediction_strength})"
            );
            assert!(
                with_ctrl_fb.rotation.angle_between(baseline_fb.rotation) < 1e-5,
                "fallback FK rotation must be invariant to controller rotation"
            );

            s.set_hand_controller_active(0, false);
            s.set_hand_imu_rotation(0, t2, imu_rot);
            let after_loss_main = s.step(t2, Duration::from_millis(10))[Bone::LeftHand.index()];
            assert!(after_loss_main.rotation.angle_between(imu_rot) < 1e-4);
            assert!(after_loss_main.tail.distance(baseline_fb.tail) < 1e-4);
        }
    }

    #[test]
    fn fallback_tracks_new_hand_imu_rotation_while_controller_owns_wrist() {
        let mut s = solver();
        s.options.use_tracker_positions = true;
        s.options.enforce_constraints = false;
        let dt = Duration::from_millis(10);
        s.set_position(Bone::Head, Point::new(0.0, 1.65, 0.0));
        s.set_hand_imu_rotation(0, pose_time(0), Orientation::IDENTITY);
        s.step(pose_time(0), dt);

        s.set_hand_controller_active(0, true);
        let controller = Point::new(-0.35, 1.35, -0.42);
        s.set_position_at(Bone::LeftHand, pose_time(10), controller);
        s.set_rotation(Bone::LeftHand, pose_time(10), Orientation::IDENTITY);
        s.step(pose_time(10), dt);

        let rotation = Orientation::from_axis_angle(Vector::X, 0.6);
        s.set_hand_imu_rotation(0, pose_time(20), rotation);
        let pose = s.step(pose_time(20), dt);
        assert!(pose[Bone::LeftLowerArm.index()].tail.distance(controller) < 0.05);
        let fallback = s.last_fallback_hands()[0].expect("fallback left hand");
        assert!(fallback.rotation.angle_between(rotation) < 1e-4);
    }

    #[test]
    fn half_squat_and_kneeling_keep_tracked_and_untracked_feet_flat_without_tiptoeing() {
        let rad = f32::to_radians;
        // 1. Tracked feet (`LeftFoot` / `RightFoot` active and flat on floor with 25 deg natural
        //    toe-out) during a deep half-squat & single-knee kneel where headset drop triggers
        //    `floor_clip` ankle lift and > 65 deg forward shin tilt: feet MUST stay flat (< 2 deg
        //    pitch), never forced onto tiptoes (`点地`).
        for (hmd_drop, thigh_deg, shin_deg) in [
            (0.42_f32, 65.0_f32, -55.0_f32), // half-squat with toe-out + floor_clip lift
            (0.68_f32, 85.0_f32, -72.0_f32), // deep squat / single-knee front leg with flat outward-turned foot
            (0.45_f32, 14.0_f32, -94.0_f32), // bilateral floor kneel where floor_clip pitches shin past -90 deg
        ] {
            let mut s = solver();
            s.set_floor_level(Metres(0.0));
            s.options.floor_clip = true;
            s.options.skating_correction = false;
            let eye_height = s.eye_height;
            s.set_position(Bone::Head, Point::new(0.0, eye_height - hmd_drop, 0.0));
            s.set_rotation(Bone::Head, pose_time(0), Orientation::IDENTITY);
            s.set_rotation(
                Bone::UpperChest,
                pose_time(0),
                Orientation::from_axis_angle(Vector::X, rad(-12.0)),
            );
            s.set_rotation(Bone::Hip, pose_time(0), Orientation::IDENTITY);
            let thigh_rot = Orientation::from_axis_angle(Vector::X, rad(thigh_deg));
            let shin_rot = Orientation::from_axis_angle(Vector::X, rad(shin_deg));
            let left_foot_flat = Orientation::from_axis_angle(Vector::Y, rad(24.0));
            let right_foot_flat = Orientation::from_axis_angle(Vector::Y, rad(-24.0));
            s.set_rotation(Bone::LeftUpperLeg, pose_time(0), thigh_rot);
            s.set_rotation(Bone::RightUpperLeg, pose_time(0), thigh_rot);
            s.set_rotation(Bone::LeftLowerLeg, pose_time(0), shin_rot);
            s.set_rotation(Bone::RightLowerLeg, pose_time(0), shin_rot);
            s.set_rotation(Bone::LeftFoot, pose_time(0), left_foot_flat);
            s.set_rotation(Bone::RightFoot, pose_time(0), right_foot_flat);

            let pose = s.step(pose_time(0), Duration::from_millis(2));
            for (foot, expected_flat) in [
                (Bone::LeftFoot, left_foot_flat),
                (Bone::RightFoot, right_foot_flat),
            ] {
                let solved = pose[foot.index()].rotation;
                let fwd = solved.rotate_vector(Vector::new(0.0, 0.0, -1.0));
                let pitch_deg = fwd.0[1].clamp(-1.0, 1.0).asin().to_degrees().abs();
                assert!(
                    pitch_deg < 2.0 && solved.angle_between(expected_flat).to_degrees() < 2.5,
                    "tracked {foot:?} tiptoed in squat/kneel (drop={hmd_drop}, shin={shin_deg}): pitch={pitch_deg:.2} deg"
                );
            }
        }

        // 2. Untracked feet (`LeftFoot` / `RightFoot` inherited from shins) during both:
        //    (a) half-squat where FK leaves feet ~7 cm above floor (proportion mismatch), and
        //    (b) deep kneel (`-68 deg` shin lean) contacting floor:
        //    both must plant flat (< 8 deg pitch) rather than snapping to -45 deg / -68 deg tiptoe!
        for (hmd_drop, thigh_deg, shin_deg) in [
            (0.18_f32, 48.0_f32, -38.0_f32), // half-squat with ~7 cm FK hover above floor
            (0.62_f32, 82.0_f32, -68.0_f32), // deep squat on floor
            (0.45_f32, 14.0_f32, -94.0_f32), // bilateral floor kneel (horizontal / >90 deg shin)
        ] {
            let mut s = solver();
            s.set_floor_level(Metres(0.0));
            s.options.floor_clip = true;
            s.options.foot_plant = true;
            s.options.toe_snap = true;
            s.options.skating_correction = false;
            let eye_height = s.eye_height;
            s.set_position(Bone::Head, Point::new(0.0, eye_height - hmd_drop, 0.0));
            s.set_rotation(Bone::Head, pose_time(0), Orientation::IDENTITY);
            s.set_rotation(Bone::UpperChest, pose_time(0), Orientation::IDENTITY);
            s.set_rotation(Bone::Hip, pose_time(0), Orientation::IDENTITY);
            let thigh_rot = Orientation::from_axis_angle(Vector::X, rad(thigh_deg));
            let shin_rot = Orientation::from_axis_angle(Vector::X, rad(shin_deg));
            s.set_rotation(Bone::LeftUpperLeg, pose_time(0), thigh_rot);
            s.set_rotation(Bone::RightUpperLeg, pose_time(0), thigh_rot);
            s.set_rotation(Bone::LeftLowerLeg, pose_time(0), shin_rot);
            s.set_rotation(Bone::RightLowerLeg, pose_time(0), shin_rot);

            let pose = s.step(pose_time(0), Duration::from_millis(2));
            for foot in [Bone::LeftFoot, Bone::RightFoot] {
                let fwd = pose[foot.index()]
                    .rotation
                    .rotate_vector(Vector::new(0.0, 0.0, -1.0));
                let pitch_deg = fwd.0[1].clamp(-1.0, 1.0).asin().to_degrees().abs();
                assert!(
                    pitch_deg < 8.0,
                    "untracked {foot:?} tiptoed in squat/kneel (drop={hmd_drop}, shin={shin_deg}): pitch={pitch_deg:.2} deg"
                );
            }
        }
    }

    #[test]
    fn disabling_enforce_constraints_in_anatomical_mode_matches_classic_and_skips_constrain_feet() {
        let rad = f32::to_radians;
        let run = |mode: JointConstraintMode| {
            let mut s = solver();
            s.options.enforce_constraints = false;
            s.options.constraint_mode = mode;
            s.options.floor_clip = false;
            s.options.foot_plant = false;
            s.options.toe_snap = false;
            s.options.skating_correction = false;
            let shin = Orientation::from_euler_yxz(rad(72.0), rad(35.0), rad(48.0));
            let extreme_foot = shin
                * LocalRotation::from_axis_angle(Vector::Y, rad(68.0))
                * LocalRotation::from_axis_angle(Vector::Z, rad(-58.0));
            s.set_rotation(Bone::LeftUpperLeg, pose_time(0), shin);
            s.set_rotation(Bone::LeftLowerLeg, pose_time(0), shin);
            s.set_rotation(Bone::LeftFoot, pose_time(0), extreme_foot);
            (
                *s.step(pose_time(0), Duration::from_millis(2)),
                extreme_foot,
            )
        };

        let (pose_anat, extreme_foot) = run(JointConstraintMode::Anatomical);
        let (pose_classic, _) = run(JointConstraintMode::Classic);
        let diff_deg = pose_anat[Bone::LeftFoot.index()]
            .rotation
            .angle_between(pose_classic[Bone::LeftFoot.index()].rotation)
            .to_degrees();
        assert!(
            diff_deg < 1e-3,
            "Anatomical mode with enforce_constraints=false must match Classic, diff={diff_deg:.5} deg"
        );
        let unclamped_err_deg = pose_anat[Bone::LeftFoot.index()]
            .rotation
            .angle_between(extreme_foot)
            .to_degrees();
        assert!(
            unclamped_err_deg < 0.5,
            "enforce_constraints=false must not clamp tracked ankle rotation, err={unclamped_err_deg:.2} deg"
        );
    }

    #[test]
    fn standing_reset_recovers_measured_floor_after_large_upward_playspace_shift() {
        let mut solver = solver();
        let eye_height = solver.eye_height;
        solver.set_floor_level(Metres(0.02));
        solver.set_rotation(Bone::Head, pose_time(0), Rotation::IDENTITY);

        // Within +0.15 m tolerance, keep controller-measured Absolute floor.
        solver.set_position(Bone::Head, Point::new(0.0, eye_height + 0.12, 0.0));
        assert!(!solver.reset_floor_level_if_standing(None));
        assert_eq!(solver.floor_level(), Metres(0.02));

        // Upward playspace shift beyond +0.15 m recovers to Inferred floor.
        solver.set_position(Bone::Head, Point::new(0.0, eye_height + 0.30, 0.0));
        assert!(solver.reset_floor_level_if_standing(None));
        assert!((solver.floor_level().0 - 0.30).abs() < 1e-5);
    }

    #[test]
    fn height_edit_and_standing_reset_prevent_floor_induced_sitting_pose() {
        // 1. Live standing headset with an Absolute floor: increasing height immediately lowers
        //    the floor so standing feet do not sink underground into a sitting pose.
        let mut solver = solver();
        let short = SkeletonProportions::for_eye_height(Metres(1.45));
        solver.set_proportions(short);
        solver.set_floor_level(Metres(0.0));
        solver.set_rotation(Bone::Head, pose_time(0), Rotation::IDENTITY);
        solver.set_position(Bone::Head, Point::new(0.0, 1.45, 0.0));

        let tall = SkeletonProportions::for_eye_height(Metres(1.75));
        let prev_eye = solver.eye_height().0;
        solver.set_proportions(tall);
        assert!(solver.on_height_edited(prev_eye));
        assert!((solver.floor_level().0 - (-0.30)).abs() < 1e-5);

        // 2. Offline height increase (head absent during edit) with Absolute floor:
        //    subsequent standing Full Reset recovers the floor instead of staying at 0.0.
        let mut offline = self::solver();
        offline.set_proportions(short);
        offline.set_floor_level(Metres(0.0));
        let prev_eye = offline.eye_height().0;
        offline.set_proportions(tall);
        assert!(!offline.on_height_edited(prev_eye));
        offline.set_rotation(Bone::Head, pose_time(0), Rotation::IDENTITY);
        offline.set_position(Bone::Head, Point::new(0.0, 1.45, 0.0));
        assert!(offline.reset_floor_level_if_standing(None));
        assert!((offline.floor_level().0 - (-0.30)).abs() < 1e-5);

        // 3. Large height decrease after a higher Inferred floor: set_proportions raises floor,
        //    and the next standing Full Reset recovers to real floor 0.0.
        let mut lowered = self::solver();
        lowered.set_proportions(tall);
        lowered.set_inferred_floor_level(Metres(0.0), Metres(1.75));
        let prev_eye = lowered.eye_height().0;
        lowered.set_proportions(short);
        lowered.on_height_edited(prev_eye);
        assert!((lowered.floor_level().0 - 0.30).abs() < 1e-5);
        lowered.set_rotation(Bone::Head, pose_time(0), Rotation::IDENTITY);
        lowered.set_position(Bone::Head, Point::new(0.0, 1.45, 0.0));
        assert!(lowered.reset_floor_level_if_standing(None));
        assert!(lowered.floor_level().0.abs() < 1e-5);

        // 4. Small +1 cm tweak while seated must NOT defeat seated Full Reset protection.
        let mut seated = self::solver();
        seated.set_proportions(short);
        seated.set_inferred_floor_level(Metres(0.0), Metres(1.45));
        seated.set_rotation(Bone::Head, pose_time(0), Rotation::IDENTITY);
        seated.set_position(Bone::Head, Point::new(0.0, 1.00, 0.0));
        let slightly_taller = SkeletonProportions::for_eye_height(Metres(1.46));
        let prev_eye = seated.eye_height().0;
        seated.set_proportions(slightly_taller);
        assert!(!seated.on_height_edited(prev_eye));
        assert!(!seated.reset_floor_level_if_standing(None));
        assert!((seated.floor_level().0 - (-0.01)).abs() < 1e-5);

        // 5. Calibrated upright thighs override a badly elevated floor during standing reset.
        let mut elevated = self::solver();
        elevated.set_proportions(short);
        elevated.set_floor_level(Metres(0.45));
        elevated.set_rotation(Bone::Head, pose_time(0), Rotation::IDENTITY);
        elevated.set_position(Bone::Head, Point::new(0.0, 1.45, 0.0));
        assert!(!elevated.reset_floor_level_if_standing_with_posture(None, false));
        assert!(elevated.reset_floor_level_if_standing_with_posture(None, true));
        assert!(elevated.floor_level().0.abs() < 1e-5);
    }

    #[test]
    fn recenter_mocap_and_disabling_skating_clear_stale_anchors() {
        let mut solver = solver();
        solver.set_floor_level(Metres(0.0));
        solver.options.skating_correction = true;
        let eye_height = solver.eye_height;
        solver.set_position(Bone::Head, Point::new(0.0, eye_height, 0.0));
        for bone in [
            Bone::Head,
            Bone::UpperChest,
            Bone::Hip,
            Bone::LeftUpperLeg,
            Bone::LeftLowerLeg,
            Bone::LeftFoot,
            Bone::RightUpperLeg,
            Bone::RightLowerLeg,
            Bone::RightFoot,
        ] {
            solver.set_rotation(bone, pose_time(0), Orientation::IDENTITY);
            solver.set_acceleration(bone, Vector::ZERO);
        }
        for tick in 0..80 {
            let at = pose_time(tick * 2);
            solver.step(at, Duration::from_millis(2));
        }
        assert!(
            solver.recording_diagnostics().contains("locked=true"),
            "expected foot to lock during stance"
        );

        // Disabling skating_correction clears stale anchors immediately.
        solver.options.skating_correction = false;
        solver.step(pose_time(162), Duration::from_millis(2));
        assert!(
            !solver.recording_diagnostics().contains("locked=true"),
            "disabling skating_correction must clear stale anchors"
        );

        // Re-lock under real mocap root at non-zero XZ, recenter, and verify anchors + velocity histories reset cleanly.
        solver.clear_position(Bone::Head);
        solver.options.mocap_mode = true;
        solver.options.skating_correction = true;
        solver.localizer.root = Some(Point::new(1.0, eye_height, -0.5));
        for tick in 82..170 {
            solver.step(pose_time(tick * 2), Duration::from_millis(2));
        }
        assert!(solver.recording_diagnostics().contains("locked=true"));
        solver.recenter_mocap();
        assert!(
            !solver.recording_diagnostics().contains("locked=true"),
            "recenter_mocap must clear stale skating anchors"
        );
        let after = *solver.step(pose_time(342), Duration::from_millis(2));
        let head_speed = after[Bone::Head.index()].linear_velocity.length();
        let hand_speed =
            solver.last_fallback_hands()[0].map_or(0.0, |h| h.linear_velocity.length());
        assert!(
            head_speed < 1.0 && hand_speed < 1.0,
            "recenter_mocap must clear world velocity histories: head={head_speed:.2} m/s hand={hand_speed:.2} m/s"
        );
        assert!(
            after[Bone::Head.index()].head.0[0].abs() < 0.05,
            "mocap root must remain centered after recenter: x={}",
            after[Bone::Head.index()].head.0[0]
        );
    }

    #[test]
    fn fallback_upper_body_partial_rebuild_matches_full_61_bone_solve() {
        let rad = f32::to_radians;
        for (enforce, mode) in [
            (false, JointConstraintMode::Classic),
            (true, JointConstraintMode::Classic),
            (true, JointConstraintMode::Anatomical),
        ] {
            let options = SkeletonOptions {
                enforce_constraints: enforce,
                constraint_mode: mode,
                ..SkeletonOptions::default()
            };
            let geometry = Bone::ALL.map(|b| Geometry::new(SkeletonProportions::DEFAULT, b));
            let mut full_samples = [InputSample::default(); BONE_COUNT];
            for (bone, rot) in [
                (
                    Bone::Head,
                    Orientation::from_euler_yxz(rad(-15.0), rad(20.0), rad(5.0)),
                ),
                (
                    Bone::UpperChest,
                    Orientation::from_euler_yxz(rad(10.0), rad(15.0), rad(-8.0)),
                ),
                (
                    Bone::Hip,
                    Orientation::from_euler_yxz(rad(5.0), rad(10.0), rad(0.0)),
                ),
                (
                    Bone::LeftUpperLeg,
                    Orientation::from_euler_yxz(rad(25.0), rad(10.0), rad(0.0)),
                ),
                (
                    Bone::RightUpperLeg,
                    Orientation::from_euler_yxz(rad(-10.0), rad(10.0), rad(0.0)),
                ),
                (
                    Bone::LeftUpperArm,
                    Orientation::from_euler_yxz(rad(35.0), rad(-20.0), rad(25.0)),
                ),
                (
                    Bone::LeftLowerArm,
                    Orientation::from_euler_yxz(rad(60.0), rad(-10.0), rad(15.0)),
                ),
                (
                    Bone::LeftHand,
                    Orientation::from_euler_yxz(rad(45.0), rad(0.0), rad(30.0)),
                ),
                (
                    Bone::RightUpperArm,
                    Orientation::from_euler_yxz(rad(-25.0), rad(30.0), rad(-20.0)),
                ),
                (
                    Bone::RightLowerArm,
                    Orientation::from_euler_yxz(rad(40.0), rad(25.0), rad(-10.0)),
                ),
                (
                    Bone::RightHand,
                    Orientation::from_euler_yxz(rad(20.0), rad(15.0), rad(-25.0)),
                ),
            ] {
                full_samples[bone.index()].rotation = rot;
                full_samples[bone.index()].rotation_active = true;
            }
            let mut partial_samples = full_samples;
            let root = Point::new(0.1, 1.55, -0.2);

            input::impute(&mut full_samples, &options, input::SeatedWeights::default());
            if enforce {
                kinematics::constrain_observations(&mut full_samples, mode);
            }
            let mut full_bones = [BoneState::DEFAULT; BONE_COUNT];
            kinematics::build_all(&mut full_bones, &geometry, &full_samples, root);

            input::impute_fallback_upper_body(&mut partial_samples, &options, 0.0);
            if enforce {
                kinematics::constrain_upper_body_observations(&mut partial_samples, mode);
            }
            let mut partial_bones = [BoneState::DEFAULT; BONE_COUNT];
            kinematics::build_fallback_arms(&mut partial_bones, &geometry, &partial_samples, root);

            for bone in [
                Bone::LeftShoulder,
                Bone::LeftUpperArm,
                Bone::LeftLowerArm,
                Bone::LeftHand,
                Bone::RightShoulder,
                Bone::RightUpperArm,
                Bone::RightLowerArm,
                Bone::RightHand,
            ] {
                let i = bone.index();
                assert!(
                    full_bones[i].head.distance(partial_bones[i].head) < 1e-5,
                    "head mismatch on {bone:?} ({enforce}, {mode:?})"
                );
                assert!(
                    full_bones[i].tail.distance(partial_bones[i].tail) < 1e-5,
                    "tail mismatch on {bone:?} ({enforce}, {mode:?})"
                );
                assert!(
                    full_bones[i]
                        .rotation
                        .angle_between(partial_bones[i].rotation)
                        < 1e-5,
                    "rot mismatch on {bone:?} ({enforce}, {mode:?})"
                );
            }
        }
    }

    #[test]
    fn squat_and_stand_up_keeps_tracked_and_untracked_feet_anchored_without_floating() {
        let rad = f32::to_radians;
        let dt = Duration::from_millis(4);
        for tracked_feet in [true, false] {
            let mut s = solver();
            s.set_floor_level(Metres(0.0));
            s.options.floor_clip = true;
            s.options.skating_correction = true;
            s.options.foot_plant = true;
            s.options.toe_snap = true;
            let eye_h = s.eye_height;

            // Stand upright for 240 ms so both feet lock cleanly.
            let mut initial_ankles = [Point::ORIGIN; 2];
            let mut prev_ankles = [Point::ORIGIN; 2];
            let mut max_xz_drift = 0.0_f32;
            let mut max_drift_info = String::new();
            let mut max_step_jump = 0.0_f32;
            let mut max_sole_lift = 0.0_f32;
            let mut min_squat_support = 1.0_f32;

            for step in 0..560_u64 {
                let ms = step * 4;
                let at = pose_time(ms);
                // Smooth squat profile: 0..240 ms stand, 240..840 ms descend, 840..1240 ms hold,
                // 1240..1840 ms stand up, 1840..2240 ms settle.
                let phase = if ms < 240 {
                    0.0
                } else if ms < 840 {
                    let u = (ms - 240) as f32 / 600.0;
                    u * u * (3.0 - 2.0 * u)
                } else if ms < 1240 {
                    1.0
                } else if ms < 1840 {
                    let u = 1.0 - (ms - 1240) as f32 / 600.0;
                    u * u * (3.0 - 2.0 * u)
                } else {
                    0.0
                };

                // Deep squat: torso leans 32 deg forward, thighs rotate 100 deg forward
                // (past parallel, thigh.y ~ +0.17) with slight outward bow asymmetry,
                // shins dorsiflex 36 deg forward, feet remain flat on the floor.
                let chest_rot = Orientation::from_axis_angle(Vector::X, rad(-32.0 * phase));
                let hip_rot = Orientation::from_axis_angle(Vector::X, rad(-20.0 * phase));
                let left_thigh = Orientation::from_euler_yxz(
                    rad(100.0 * phase),
                    rad(12.0 * phase),
                    rad(-6.0 * phase),
                );
                let right_thigh = Orientation::from_euler_yxz(
                    rad(100.0 * phase),
                    rad(-8.0 * phase),
                    rad(4.0 * phase),
                );
                let left_shin =
                    Orientation::from_euler_yxz(rad(-36.0 * phase), rad(6.0 * phase), rad(0.0));
                let right_shin =
                    Orientation::from_euler_yxz(rad(-36.0 * phase), rad(-4.0 * phase), rad(0.0));

                // Build a physically consistent HMD position up from the midpoint of both
                // planted real feet whose thigh/shin/spine proportions differ slightly from
                // the solver's model (producing ~9 cm XZ and ~2.5 cm Y FK drift in a squat).
                let real_shin = 0.41_f32;
                let real_thigh = 0.45_f32;
                let real_torso =
                    eye_h - SkeletonProportions::DEFAULT.foot_distance - real_shin - real_thigh;
                let foot_y = SkeletonProportions::DEFAULT.foot_distance;
                let l_hip = Point::new(-0.115, foot_y, 0.0)
                    + left_shin.rotate_vector(Vector::new(0.0, real_shin, 0.0))
                    + left_thigh.rotate_vector(Vector::new(0.0, real_thigh, 0.0));
                let r_hip = Point::new(0.115, foot_y, 0.0)
                    + right_shin.rotate_vector(Vector::new(0.0, real_shin, 0.0))
                    + right_thigh.rotate_vector(Vector::new(0.0, real_thigh, 0.0));
                let hip_pos = l_hip.lerp(r_hip, 0.5);
                let torso_rot = chest_rot.slerp(hip_rot, 0.4);
                let head_pos = hip_pos
                    + torso_rot.rotate_vector(Vector::new(0.0, real_torso, 0.0))
                    + Vector::new(0.01 * phase, 0.0, -0.05 * phase);
                s.set_position(Bone::Head, head_pos);
                s.set_rotation(Bone::Head, at, Orientation::IDENTITY);
                s.set_rotation(Bone::UpperChest, at, chest_rot);
                s.set_rotation(Bone::Hip, at, hip_rot);
                s.set_rotation(Bone::LeftUpperLeg, at, left_thigh);
                s.set_rotation(Bone::RightUpperLeg, at, right_thigh);
                s.set_rotation(Bone::LeftLowerLeg, at, left_shin);
                s.set_rotation(Bone::RightLowerLeg, at, right_shin);
                // Realistic shin linear accel during squat descent/ascent.
                let move_accel = if (240..840).contains(&ms) || (1240..1840).contains(&ms) {
                    Vector::Z.scale(-0.75)
                } else {
                    Vector::ZERO
                };
                s.set_acceleration(Bone::LeftLowerLeg, move_accel);
                s.set_acceleration(Bone::RightLowerLeg, move_accel);
                if tracked_feet {
                    s.set_rotation(Bone::LeftFoot, at, Orientation::IDENTITY);
                    s.set_rotation(Bone::RightFoot, at, Orientation::IDENTITY);
                    s.set_acceleration(Bone::LeftFoot, Vector::Z.scale(0.25 * phase));
                    s.set_acceleration(Bone::RightFoot, Vector::Z.scale(0.25 * phase));
                }

                s.step(at, dt);
                let bones = s.latest();
                let ankles = [
                    bones[Bone::LeftLowerLeg.index()].tail,
                    bones[Bone::RightLowerLeg.index()].tail,
                ];
                if ms == 236 {
                    initial_ankles = ankles;
                    prev_ankles = ankles;
                } else if ms >= 240 {
                    for (side, [_, _, foot]) in LEGS.into_iter().enumerate() {
                        let drift = (ankles[side] - initial_ankles[side]).project_xz().length();
                        if drift > max_xz_drift {
                            max_xz_drift = drift;
                            max_drift_info = format!(
                                "ms={ms} phase={phase:.2} side={side} locked={} ankle={:.4?} init={:.4?}",
                                s.skating.is_locked(side),
                                ankles[side].0,
                                initial_ankles[side].0
                            );
                        }
                        let jump = ankles[side].distance(prev_ankles[side]);
                        max_step_jump = max_step_jump.max(jump);
                        let foot_geo = &s.geometry[foot.index()];
                        let sole_y = foot_geo
                            .collider
                            .lowest_contact(&bones[foot.index()], foot_geo.tail)
                            .min_y;
                        max_sole_lift = max_sole_lift.max(sole_y);
                    }
                    if (840..1240).contains(&ms) {
                        for sup in s.game_support() {
                            min_squat_support = min_squat_support.min(sup.foot);
                        }
                    }
                    prev_ankles = ankles;
                }
            }

            assert!(
                max_xz_drift < 0.020,
                "tracked_feet={tracked_feet}: feet drifted {:.1} mm during squat/stand-up ({max_drift_info})",
                max_xz_drift * 1000.0
            );
            assert!(
                max_step_jump < 0.012,
                "tracked_feet={tracked_feet}: ankle jumped {:.1} mm in one 4 ms frame",
                max_step_jump * 1000.0
            );
            assert!(
                max_sole_lift < 0.045,
                "tracked_feet={tracked_feet}: foot floated {:.1} mm off floor during squat",
                max_sole_lift * 1000.0
            );
            assert!(
                min_squat_support > 0.5,
                "tracked_feet={tracked_feet}: foot support collapsed to {min_squat_support:.2} in deep squat"
            );
        }
    }

    #[test]
    fn deep_squat_with_sunk_fk_ankles_pins_soles_without_seated_hug_lift() {
        let rad = f32::to_radians;
        let dt = Duration::from_millis(4);
        let mut s = solver();
        s.set_floor_level(Metres(0.0));
        s.options.floor_clip = true;
        s.options.skating_correction = true;
        let eye_h = s.eye_height;

        // First stand to lock feet.
        for step in 0..60_u64 {
            let at = pose_time(step * 4);
            s.set_position(Bone::Head, Point::new(0.0, eye_h, 0.0));
            for bone in [
                Bone::Head,
                Bone::UpperChest,
                Bone::Hip,
                Bone::LeftUpperLeg,
                Bone::RightUpperLeg,
                Bone::LeftLowerLeg,
                Bone::RightLowerLeg,
                Bone::LeftFoot,
                Bone::RightFoot,
            ] {
                s.set_rotation(bone, at, Orientation::IDENTITY);
                s.set_acceleration(bone, Vector::ZERO);
            }
            s.step(at, dt);
        }
        let locked_l = s.latest()[Bone::LeftLowerLeg.index()].tail;

        // Deep squat where HMD drops low enough that FK ankles sink 4 cm below floor.
        let thigh = Orientation::from_axis_angle(Vector::X, rad(102.0));
        let shin = Orientation::from_axis_angle(Vector::X, rad(-38.0));
        let chest = Orientation::from_axis_angle(Vector::X, rad(-28.0));
        for step in 60..160_u64 {
            let at = pose_time(step * 4);
            let u = ((step - 60) as f32 / 60.0).min(1.0);
            s.set_position(Bone::Head, Point::new(0.0, eye_h - 0.68 * u, -0.08 * u));
            s.set_rotation(Bone::UpperChest, at, Orientation::IDENTITY.slerp(chest, u));
            s.set_rotation(
                Bone::LeftUpperLeg,
                at,
                Orientation::IDENTITY.slerp(thigh, u),
            );
            s.set_rotation(
                Bone::RightUpperLeg,
                at,
                Orientation::IDENTITY.slerp(thigh, u),
            );
            s.set_rotation(Bone::LeftLowerLeg, at, Orientation::IDENTITY.slerp(shin, u));
            s.set_rotation(
                Bone::RightLowerLeg,
                at,
                Orientation::IDENTITY.slerp(shin, u),
            );
            s.step(at, dt);
        }
        let bones = s.latest();
        let foot_geo = &s.geometry[Bone::LeftFoot.index()];
        let sole_y = foot_geo
            .collider
            .lowest_contact(&bones[Bone::LeftFoot.index()], foot_geo.tail)
            .min_y;
        let xz_drift = (bones[Bone::LeftLowerLeg.index()].tail - locked_l)
            .project_xz()
            .length();
        assert!(
            sole_y.abs() < 0.006,
            "sunk deep squat sole should stay pinned to floor, got sole_y={:.1} mm",
            sole_y * 1000.0
        );
        assert!(
            xz_drift < 0.030,
            "sunk deep squat lost XZ anchor (likely lift_seated_hug), drift={:.1} mm",
            xz_drift * 1000.0
        );
    }
}
