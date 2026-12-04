mod colliders;
mod input;
mod kinematics;
mod leg_tweaks;

use std::time::Duration;

use slimevr_domain::{
    BONE_COUNT, Bone, BoneSpace, BoneState, Metres, Point, PoseTime, Rotation, SkeletonProportions,
    Vector, WorldSpace,
};

use self::input::{Input, InputSample};
use self::kinematics::{Geometry, VelocityHistory};
use self::leg_tweaks::{Localizer, SkatingCorrection, SkatingFrame};

type Orientation = Rotation<BoneSpace, WorldSpace>;
type LocalRotation = Rotation<BoneSpace, BoneSpace>;
type Displacement = Vector<WorldSpace>;
type Position = Point<WorldSpace>;
type Targets = [Option<Position>; BONE_COUNT];

const LEGS: [[Bone; 3]; 2] = [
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum JointConstraintMode {
    /// Decoupled anatomical limits (AAOS / Norkin & White ROM + VR margins) and post-IK ankle re-constraint.
    #[default]
    Anatomical,
    /// Upstream `SlimeVR-Server-rewrite` constraint cones (with the finger radian typo fixed).
    Classic,
}

/// Tuning for input resampling and optional pose processors, with server defaults.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkeletonOptions {
    pub floor_clip: bool,
    pub skating_correction: bool,
    pub toe_snap: bool,
    pub foot_plant: bool,
    pub mocap_mode: bool,
    pub use_tracker_positions: bool,
    pub enforce_constraints: bool,
    pub constraint_mode: JointConstraintMode,
    pub smoothing_strength: f32,
    pub prediction_strength: f32,
    pub spine_curvature: f32,
    pub spine_upper_to_lower: f32,
    pub upper_legs_twist: f32,
    pub skating_strength: f32,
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
            smoothing_strength: 0.15,
            prediction_strength: 0.25,
            spine_curvature: 0.75,
            spine_upper_to_lower: 0.5,
            upper_legs_twist: 0.85,
            skating_strength: 0.5,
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
    input::impute(&mut samples, options);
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

/// Contiguous zero-allocation 61-bone forward/inverse kinematics solver.
#[derive(Debug)]
pub struct SkeletonSolver {
    pub options: SkeletonOptions,
    geometry: [Geometry; BONE_COUNT],
    eye_height: f32,
    floor: f32,
    floor_calibrated: bool,
    initial_head: Option<Position>,
    inputs: [Input; BONE_COUNT],
    seed_rotations: [Orientation; BONE_COUNT],
    fk_velocity: VelocityHistory,
    ik_velocity: VelocityHistory,
    localizer: Localizer,
    skating: SkatingCorrection,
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
            floor_calibrated: initial_head.is_some(),
            initial_head,
            inputs: std::array::from_fn(|_| Input::default()),
            seed_rotations,
            fk_velocity: VelocityHistory::default(),
            ik_velocity: VelocityHistory::default(),
            localizer: Localizer::default(),
            skating: SkatingCorrection::default(),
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
    }

    /// Reports whether rotation and position inputs are currently active for `bone`.
    #[must_use]
    pub fn has_active_input(&self, bone: Bone) -> (bool, bool) {
        self.inputs[bone.index()].is_active()
    }

    /// Applies new proportions while retaining observations in their existing coordinate frame.
    pub fn set_proportions(&mut self, proportions: SkeletonProportions) {
        self.geometry = Bone::ALL.map(|bone| Geometry::new(proportions, bone));
        self.eye_height = proportions.eye_height().0;
        self.initial_head = None;
        self.reset_filters();
    }

    /// Current absolute ground height used for leg tweaks and head position fallback.
    #[must_use]
    pub const fn floor_level(&self) -> Metres {
        Metres(self.floor)
    }

    /// Sets the absolute ground height for leg tweaks and the head position fallback.
    pub fn set_floor_level(&mut self, level: Metres) {
        self.floor = level.0;
        self.floor_calibrated = true;
        self.skating = SkatingCorrection::default();
    }

    /// Recomputes floor height from the latest positional headset and current eye height.
    pub fn reset_floor_level(&mut self) {
        self.set_floor_level(Metres(
            self.inputs[Bone::Head.index()]
                .position()
                .map_or(0.0, |head| head.0[1] - self.eye_height),
        ));
    }

    /// Updates floor height from the headset only when the user appears upright and standing.
    /// Returns `false` (preserving the prior floor) when no head position is present, the head is
    /// tilted sharply (lying down), or the implied floor drops by more than 25 cm below a prior
    /// calibrated floor (seated/kneeling).
    pub fn reset_floor_level_if_standing(
        &mut self,
        pre_reset_head_rotation: Option<Orientation>,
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
        if self.floor_calibrated && proposed < self.floor - 0.25 {
            return false;
        }
        self.set_floor_level(Metres(proposed));
        true
    }

    /// Clears kinematic and resampling history after calibration or a continuity break.
    pub fn reset_filters(&mut self) {
        for input in &mut self.inputs {
            input.reset_filter();
        }
        self.fk_velocity = VelocityHistory::default();
        self.ik_velocity = VelocityHistory::default();
        self.localizer = Localizer::default();
        self.skating = SkatingCorrection::default();
        self.last_poles = [None; 4];
    }

    /// Freezes the processed body pose after the next solve while head and neck stay live.
    pub fn set_paused(&mut self, paused: bool) {
        if self.paused != paused {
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
        self.localizer = Localizer::default();
        if let Some(y) = current_y {
            self.localizer.root = Some(Point::new(0.0, y, 0.0));
        }
    }

    /// Runs resampling, FK, floor and limb target processing, constrained CCD IK,
    /// and orientation-only upper-leg twist in that order.
    pub fn step(&mut self, at: PoseTime, dt: Duration) -> &[BoneState; BONE_COUNT] {
        let dt = dt.as_secs_f32();
        let mut samples = std::array::from_fn(|i| {
            self.inputs[i].resample(at, dt, Bone::ALL[i], self.seed_rotations[i], &self.options)
        });
        let raw_hand_rotations = [
            samples[Bone::LeftHand.index()]
                .rotation_active
                .then_some(samples[Bone::LeftHand.index()].rotation),
            samples[Bone::RightHand.index()]
                .rotation_active
                .then_some(samples[Bone::RightHand.index()].rotation),
        ];
        input::impute(&mut samples, &self.options);
        if !self.leg_tweaks_suppressed {
            leg_tweaks::apply_bilateral_knee_adduction(&self.geometry, &mut samples);
        }

        let explicit_head = samples[Bone::Head.index()].position;
        let root = explicit_head
            .or(self.initial_head)
            .unwrap_or_else(|| Point::new(0.0, self.floor + self.eye_height, 0.0));
        let mut root = if self.options.mocap_mode && explicit_head.is_none() {
            self.localizer.root.unwrap_or(root)
        } else {
            root
        };
        kinematics::build_all(&mut self.published, &self.geometry, &samples, root);
        self.fk_velocity.update(&mut self.published, dt);

        if self.options.mocap_mode && explicit_head.is_none() {
            let travel = self.localizer.travel(
                at,
                dt,
                self.floor,
                &self.geometry,
                &samples,
                &self.published,
            );
            root = root + travel;
            self.localizer.root = Some(root);
            for bone in &mut self.published {
                bone.head = bone.head + travel;
                bone.tail = bone.tail + travel;
            }
        } else if self.localizer.root.is_some() {
            self.localizer = Localizer::default();
        }

        if let Some(frozen) = &self.frozen_body {
            for (input, &saved) in samples[PAUSED_BODY_START..].iter_mut().zip(frozen) {
                *input = saved;
            }
            kinematics::build_all(&mut self.published, &self.geometry, &samples, root);
        } else {
            if !self.leg_tweaks_suppressed {
                for [_, shin, foot] in LEGS {
                    if let Some(rotation) = leg_tweaks::foot_attitude(
                        &self.geometry,
                        &samples,
                        &self.published,
                        self.floor,
                        shin,
                        foot,
                        &self.options,
                    ) {
                        samples[foot.index()].rotation = rotation;
                        kinematics::build_subtree(
                            &mut self.published,
                            &self.geometry,
                            &samples,
                            root,
                            foot,
                        );
                    }
                }
            }
            let mut targets =
                kinematics::positional_targets(&samples, self.options.use_tracker_positions);
            let positional_legs = [
                targets[Bone::LeftLowerLeg.index()].is_some(),
                targets[Bone::RightLowerLeg.index()].is_some(),
            ];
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
            }
            if !self.leg_tweaks_suppressed && self.options.floor_clip {
                leg_tweaks::floor_clip(
                    &mut targets,
                    &self.geometry,
                    &samples,
                    &self.published,
                    self.floor,
                    0.0,
                );
            }
            if !self.leg_tweaks_suppressed {
                leg_tweaks::separate_feet(
                    &mut targets,
                    positional_legs,
                    &self.geometry,
                    &self.published,
                );
            }
            kinematics::solve_targets(
                &mut self.published,
                &self.geometry,
                &mut samples,
                &targets,
                root,
                kinematics::IkState {
                    constrained: true,
                    constraint_mode: self.options.constraint_mode,
                    last_poles: &mut self.last_poles,
                    raw_hand_rotations,
                },
            );
            if self.options.constraint_mode == JointConstraintMode::Anatomical {
                kinematics::constrain_feet(
                    &mut self.published,
                    &self.geometry,
                    &mut samples,
                    root,
                    self.options.constraint_mode,
                );
            }
            if !self.leg_tweaks_suppressed && self.options.floor_clip {
                let mut post_targets = [None; BONE_COUNT];
                if leg_tweaks::floor_clip(
                    &mut post_targets,
                    &self.geometry,
                    &samples,
                    &self.published,
                    self.floor,
                    1e-3,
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
                            constrained: true,
                            constraint_mode: self.options.constraint_mode,
                            last_poles: &mut self.last_poles,
                            raw_hand_rotations,
                        },
                    );
                    if self.options.constraint_mode == JointConstraintMode::Anatomical {
                        kinematics::constrain_feet(
                            &mut self.published,
                            &self.geometry,
                            &mut samples,
                            root,
                            self.options.constraint_mode,
                        );
                    }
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
        &self.published
    }

    #[inline]
    #[must_use]
    pub const fn latest(&self) -> &[BoneState; BONE_COUNT] {
        &self.published
    }
}

fn remap(value: f32, min: f32, max: f32, from: f32, to: f32) -> f32 {
    let ratio = ((value - min) / (max - min)).clamp(0.0, 1.0);
    from + (to - from) * ratio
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
    use slimevr_domain::MonoTime;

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
    fn standing_floor_guard_preserves_floor_when_seated_or_lying() {
        let mut solver = solver();
        solver.set_floor_level(Metres(0.0));
        let eye_height = solver.eye_height;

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
    fn forearm_only_imu_pronation_does_not_rotate_ik_elbow_in_step() {
        let solve_with_roll = |roll_deg: f32| {
            let mut solver = solver();
            solver.set_position(Bone::Head, Point::new(0.0, 1.6, 0.0));
            let base = Orientation::from_axis_angle(Vector::X, 45.0_f32.to_radians());
            let roll = LocalRotation::from_axis_angle(Vector::Y, roll_deg.to_radians());
            solver.set_rotation(Bone::LeftLowerArm, pose_time(0), base * roll);
            solver.set_position(Bone::LeftHand, Point::new(-0.18, 1.15, -0.25));
            let pose = solver.step(pose_time(0), Duration::from_millis(2));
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
    fn standing_legs_together_converges_knees_and_separates_feet() {
        // Case 1: Thighs adducted 5 deg inward with vertical shins converges knees to <= 0.11 m.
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
        assert!(
            converged_knee_sep <= 0.11,
            "knees did not converge when squeezed together: sep={converged_knee_sep}"
        );

        // Case 2: Shins tilted inward 4 deg so feet would overlap (~4.0 cm) separates feet to >= 0.085 m.
        let mut foot_solver = solver();
        foot_solver.set_floor_level(Metres(0.0));
        foot_solver.options.skating_correction = false;
        foot_solver.set_position(Bone::Head, Point::new(0.0, eye_height, 0.0));
        foot_solver.set_rotation(Bone::UpperChest, pose_time(0), Orientation::IDENTITY);
        foot_solver.set_rotation(Bone::Hip, pose_time(0), Orientation::IDENTITY);
        foot_solver.set_rotation(
            Bone::LeftUpperLeg,
            pose_time(0),
            Orientation::from_axis_angle(Vector::Z, 5.0_f32.to_radians()),
        );
        foot_solver.set_rotation(
            Bone::RightUpperLeg,
            pose_time(0),
            Orientation::from_axis_angle(Vector::Z, (-5.0_f32).to_radians()),
        );
        foot_solver.set_rotation(
            Bone::LeftLowerLeg,
            pose_time(0),
            Orientation::from_axis_angle(Vector::Z, 4.0_f32.to_radians()),
        );
        foot_solver.set_rotation(
            Bone::RightLowerLeg,
            pose_time(0),
            Orientation::from_axis_angle(Vector::Z, (-4.0_f32).to_radians()),
        );

        let pose = foot_solver.step(pose_time(0), Duration::from_millis(2));
        let knee_sep = pose[Bone::RightUpperLeg.index()].tail.0[0]
            - pose[Bone::LeftUpperLeg.index()].tail.0[0];
        let ankle_sep = pose[Bone::RightLowerLeg.index()].tail.0[0]
            - pose[Bone::LeftLowerLeg.index()].tail.0[0];
        assert!(
            knee_sep <= 0.145,
            "knees widened unexpectedly during foot separation: sep={knee_sep}"
        );
        assert!(
            ankle_sep >= 0.085,
            "feet still overlapped when standing with legs together: ankle_sep={ankle_sep}"
        );
    }
}
