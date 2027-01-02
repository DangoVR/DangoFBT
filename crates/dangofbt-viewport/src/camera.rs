//! Orbit controls and framing for the skeleton preview.

use std::f32::consts::{FRAC_PI_2, TAU};
use std::time::Duration;

use dangofbt_domain::Bone;

use crate::math::{self, Vec3};
use crate::{CameraPreset, StagedSkeletonPose};

/// Vertical field of view before the page-specific optical zoom is applied.
pub const FOV_Y_DEGREES: f32 = 20.0;
/// Vertical field of view of the IMU tracker preview.
pub const IMU_FOV_Y_DEGREES: f32 = 60.0;
const NEAR: f32 = 0.1;
const FAR: f32 = 1000.0;
const HOME_EYE: Vec3 = [3.0, 2.5, -3.0];
const IMU_HOME_EYE: Vec3 = [0.0, 0.0, 7.0];
const MIN_DISTANCE: f32 = NEAR * 1.01;
const MAX_DISTANCE: f32 = 20.0;
const EYE_HEIGHT_RATIO: f32 = 0.936;
pub(crate) const REFERENCE_HEIGHT_M: f32 = 1.691;

/// Fixed framing for calibration demonstrations.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum GuideView {
    #[default]
    ThreeQuarter,
    Front,
    Side,
    Feet,
}

/// Right-handed orbit camera; panning freezes the HMD follow center until re-enabled.
#[derive(Debug, Clone, PartialEq)]
pub struct OrbitCamera {
    preset: CameraPreset,
    eye: Vec3,
    target: Vec3,
    height_m: f32,
    lens_zoom: f32,
    follow_center: Vec3,
    latest_follow: Option<Vec3>,
    follow_locked: bool,
}

impl OrbitCamera {
    /// Starts with the page's initial eye and the target/zoom for the given full stature.
    #[must_use]
    pub fn new(preset: CameraPreset, height_m: f32) -> Self {
        let height_m = valid_height(height_m);
        let (target, lens_zoom) = framing(preset, height_m);
        Self {
            preset,
            eye: HOME_EYE,
            target,
            height_m,
            lens_zoom,
            follow_center: [0.0; 3],
            latest_follow: None,
            follow_locked: true,
        }
    }

    /// Keeps the framing fixed as the demonstrator moves.
    #[must_use]
    pub fn new_guide(view: GuideView) -> Self {
        Self::new_guide_for_motion(view, None)
    }

    /// Keeps the framing fixed, tuning camera distance for wide T-pose or lower-body measurement demos.
    #[must_use]
    pub fn new_guide_for_motion(
        view: GuideView,
        motion: Option<crate::guide::GuideMotion>,
    ) -> Self {
        use crate::guide::GuideMotion;

        let height = crate::guide::HEIGHT_M;
        let mut camera = Self::new(CameraPreset::CompletionDefault, height);
        let (target, offset) = match (view, motion) {
            (GuideView::ThreeQuarter, Some(GuideMotion::MeasureArms)) => {
                // Keep full bilateral T-pose span + controllers inside narrow VR and card viewports.
                ([0.0, height * 0.54, 0.0], [1.05, 0.35, -6.4])
            }
            (
                GuideView::ThreeQuarter,
                Some(GuideMotion::MeasureArmsForward | GuideMotion::MeasureArmsBent),
            ) => {
                // Angled side-front view so forward reach depth and 90-degree elbow bend read clearly.
                ([0.0, height * 0.54, -0.18], [3.85, 0.55, -3.45])
            }
            (
                GuideView::ThreeQuarter,
                Some(
                    GuideMotion::MeasureLegFloor
                    | GuideMotion::MeasureLegKnee
                    | GuideMotion::MeasureLegHip,
                ),
            ) => ([0.08, height * 0.44, -0.04], [3.65, 0.92, -2.55]),
            (GuideView::ThreeQuarter, _) => ([0.0, height * 0.48, -0.15], [4.2, 1.25, -2.75]),
            (GuideView::Front, _) => ([0.0, 0.89, 0.0], [0.0, 0.0, -5.2]),
            (GuideView::Side, _) => ([0.0, 0.89, -0.12], [5.05, 0.32, -1.25]),
            // Look from behind the ankles so the toes don't hide heel lift.
            (GuideView::Feet, _) => ([0.0, 0.15, -0.05], [1.02, 0.42, 0.94]),
        };
        camera.target = target;
        camera.eye = math::add(target, offset);
        camera.follow_locked = false;
        camera
    }

    #[must_use]
    pub fn focused(center: Vec3, direction: Vec3, vertical_span: f32) -> Self {
        let distance = vertical_span * 0.5 / (FOV_Y_DEGREES.to_radians() * 0.5).tan();
        let mut camera = Self::default();
        camera.follow_center = [center[0], 0.0, center[2]];
        camera.target = [0.0, center[1], 0.0];
        camera.eye = math::add(camera.target, math::scale(math::unit(direction), distance));
        camera.lens_zoom = 1.0;
        camera.follow_locked = false;
        camera
    }

    /// Starts at `[0, 0, 7]` facing the origin with the IMU visualizer's 60-degree vertical FOV.
    #[must_use]
    pub fn new_imu() -> Self {
        let lens_zoom =
            (FOV_Y_DEGREES.to_radians() * 0.5).tan() / (IMU_FOV_Y_DEGREES.to_radians() * 0.5).tan();
        Self {
            preset: CameraPreset::CompletionDefault,
            eye: IMU_HOME_EYE,
            target: [0.0; 3],
            height_m: REFERENCE_HEIGHT_M,
            lens_zoom,
            follow_center: [0.0; 3],
            latest_follow: None,
            follow_locked: false,
        }
    }

    /// Restores the specified page's home orientation and locks onto the latest HMD position.
    pub fn reset_to_preset(&mut self, preset: CameraPreset, height_m: f32) {
        let latest_follow = self.latest_follow;
        *self = Self::new(preset, height_m);
        self.latest_follow = latest_follow;
        self.follow_center = latest_follow.unwrap_or([0.0; 3]);
    }

    /// Recenters on the current HMD while preserving the current orbit angle.
    pub fn recenter(&mut self) {
        let direction = math::unit(math::sub(self.eye, self.target));
        self.reset_to_preset(self.preset, self.height_m);
        self.eye = math::add(self.target, math::scale(direction, math::length(HOME_EYE)));
    }

    /// Reframes at the new stature without discarding the current eye position.
    pub fn set_framing_height(&mut self, height_m: f32) {
        let height_m = valid_height(height_m);
        if height_m != self.height_m {
            self.height_m = height_m;
            if self.follow_locked {
                (self.target, self.lens_zoom) = framing(self.preset, height_m);
                self.dolly(1.0);
            }
        }
    }

    /// Updates the horizontal center and frames at HMD eye height (or standing bone lengths).
    pub fn follow_pose(&mut self, pose: &StagedSkeletonPose, elapsed: Duration) {
        let head = pose.bones[Bone::Head.index()].head.0;
        self.set_framing_height(if head[1] > 0.0 {
            head[1] / EYE_HEIGHT_RATIO
        } else {
            stature_from_bones(pose)
        });
        self.follow_hmd(head, elapsed);
    }

    /// Translates both eye and target toward the HMD's X/Z position, ignoring its Y.
    ///
    /// The first sample acquires the center immediately; subsequent motion uses
    /// frame-rate-independent damping, with 20% of a step at 60 Hz.
    pub fn follow_hmd(&mut self, hmd: [f32; 3], elapsed: Duration) {
        let [x, _, z] = hmd;
        if !x.is_finite() || !z.is_finite() {
            return;
        }
        let desired = [x, 0.0, z];
        let first = self.latest_follow.replace(desired).is_none();
        if self.follow_locked && self.follow_center != desired {
            let weight = if first {
                1.0
            } else {
                1.0 - 0.8_f32.powf(elapsed.as_secs_f32() * 60.0)
            };
            let next = math::add(
                self.follow_center,
                math::scale(math::sub(desired, self.follow_center), weight),
            );
            let rem = math::sub(desired, next);
            self.follow_center = if rem[0] * rem[0] + rem[2] * rem[2] <= 2.5e-7 {
                desired
            } else {
                next
            };
        }
    }

    /// Enables HMD following, or freezes its current horizontal center when disabled.
    pub const fn set_follow_locked(&mut self, locked: bool) {
        self.follow_locked = locked;
    }

    /// Whether HMD motion translates the camera and floor together.
    #[must_use]
    pub const fn follow_locked(&self) -> bool {
        self.follow_locked
    }

    /// World-space horizontal center of the radial floor.
    #[must_use]
    pub const fn follow_center(&self) -> [f32; 3] {
        self.follow_center
    }

    /// Eye position in world space.
    #[must_use]
    pub fn position(&self) -> [f32; 3] {
        math::add(self.eye, self.follow_center)
    }

    /// Orbit target in world space.
    #[must_use]
    pub fn target(&self) -> [f32; 3] {
        math::add(self.target, self.follow_center)
    }

    /// Orbits by the pointer displacement, with a full turn per viewport height.
    ///
    /// The deltas and viewport height must use the same pixel units; Y grows down.
    pub fn on_orbit(&mut self, dx: f32, dy: f32, viewport_height: f32) {
        if !valid_drag(dx, dy, viewport_height) {
            return;
        }
        let [x, y, z] = math::sub(self.eye, self.target);
        let horizontal = x.hypot(z);
        let distance = horizontal.hypot(y);
        let radians_per_pixel = TAU / viewport_height;
        let yaw = x.atan2(z) - dx * radians_per_pixel;
        let pole = FRAC_PI_2 - 1e-4;
        let pitch = (y.atan2(horizontal) + dy * radians_per_pixel).clamp(-pole, pole);
        let (sin_yaw, cos_yaw) = yaw.sin_cos();
        let (sin_pitch, cos_pitch) = pitch.sin_cos();
        self.eye = math::add(
            self.target,
            math::scale(
                [sin_yaw * cos_pitch, sin_pitch, cos_yaw * cos_pitch],
                distance,
            ),
        );
    }

    /// Pans in the view plane with 1:1 cursor tracking at the orbit target depth and unlocks HMD follow.
    pub fn on_pan(&mut self, dx: f32, dy: f32, viewport_height: f32) {
        if !valid_drag(dx, dy, viewport_height) || (dx == 0.0 && dy == 0.0) {
            return;
        }
        let back = math::sub(self.eye, self.target);
        let distance = math::length(back);
        if !distance.is_finite() || distance <= 0.0 {
            return;
        }
        let horizontal = back[0].hypot(back[2]);
        let right = if horizontal > 1e-6 {
            [back[2] / horizontal, 0.0, -back[0] / horizontal]
        } else {
            [1.0, 0.0, 0.0]
        };
        let up = math::cross(math::scale(back, distance.recip()), right);
        let focal = self.lens_zoom / (FOV_Y_DEGREES.to_radians() * 0.5).tan();
        if !focal.is_finite() || focal <= 0.0 {
            return;
        }
        let metres_per_pixel = 2.0 * distance / (focal * viewport_height);
        let shift = math::scale(
            math::add(math::scale(right, -dx), math::scale(up, dy)),
            metres_per_pixel,
        );
        self.eye = math::add(self.eye, shift);
        self.target = math::add(self.target, shift);
        self.follow_locked = false;
    }

    /// Applies a wheel delta in logical pixels; positive scroll dollies away from the target.
    pub fn on_zoom(&mut self, scroll_delta_y: f32) {
        if scroll_delta_y.is_finite() {
            self.dolly(0.95_f32.powf(-scroll_delta_y * 0.01));
        }
    }

    /// Applies a pinch ratio (current span divided by previous span); spreading zooms in.
    pub fn on_pinch(&mut self, span_ratio: f32) {
        if span_ratio.is_finite() && span_ratio > 0.0 {
            self.dolly(span_ratio.recip());
        }
    }

    fn dolly(&mut self, ratio: f32) {
        let offset = math::sub(self.eye, self.target);
        let distance = math::length(offset);
        let new_distance = (distance * ratio).clamp(MIN_DISTANCE, MAX_DISTANCE);
        if new_distance != distance {
            self.eye = math::add(self.target, math::scale(offset, new_distance / distance));
        }
    }

    /// Column-major world-to-view matrix. Points in front of the eye have negative view Z.
    #[must_use]
    pub fn view_matrix(&self) -> [[f32; 4]; 4] {
        math::view_rh(self.position(), self.target())
    }

    /// Column-major right-handed perspective matrix with WebGPU depth in `[0, 1]`.
    #[must_use]
    pub fn projection_matrix(&self, aspect: f32) -> [[f32; 4]; 4] {
        let focal = self.lens_zoom / (FOV_Y_DEGREES.to_radians() / 2.0).tan();
        math::perspective_rh(focal, aspect, NEAR, FAR)
    }

    /// Column-major world-to-clip transform for the given width-to-height ratio.
    #[must_use]
    pub fn view_projection_matrix(&self, aspect: f32) -> [[f32; 4]; 4] {
        math::view_projection(&self.projection_matrix(aspect), self.view_matrix())
    }
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self::new(CameraPreset::CompletionDefault, REFERENCE_HEIGHT_M)
    }
}

pub(crate) fn stature_from_bones(pose: &StagedSkeletonPose) -> f32 {
    const STANDING_CHAIN: [Bone; 8] = [
        Bone::Neck,
        Bone::UpperChest,
        Bone::LowerChest,
        Bone::UpperWaist,
        Bone::LowerWaist,
        Bone::Hip,
        Bone::LeftUpperLeg,
        Bone::LeftLowerLeg,
    ];
    STANDING_CHAIN
        .iter()
        .map(|bone| pose.bones[bone.index()].length.0)
        .sum::<f32>()
        / EYE_HEIGHT_RATIO
}

fn valid_height(height_m: f32) -> f32 {
    if height_m.is_finite() && height_m > 0.0 {
        height_m
    } else {
        REFERENCE_HEIGHT_M
    }
}

fn valid_drag(dx: f32, dy: f32, viewport_height: f32) -> bool {
    dx.is_finite() && dy.is_finite() && viewport_height.is_finite() && viewport_height > 0.0
}

fn framing(preset: CameraPreset, height_m: f32) -> (Vec3, f32) {
    let (height_divisor, target_z, zoom_reference) = match preset {
        CameraPreset::DesktopSidebar => (2.2, 0.1, 1.3),
        CameraPreset::NarrowVrMode => (2.4, 0.1, 1.0),
        CameraPreset::ManualProportions => (1.7, 0.0, 1.2),
        CameraPreset::ScaledProportions => (2.9, 0.0, 1.0),
        CameraPreset::CompletionDefault => (2.0, 0.0, 1.5),
    };
    (
        [0.0, height_m / height_divisor, target_z],
        zoom_reference / height_m.max(1.0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::{Mat4, assert_near, mul_vec4};

    #[test]
    fn measurement_guide_views_keep_full_t_pose_and_controller_in_frame() {
        use crate::guide::GuideMotion::*;

        for motion in [
            MeasureLegFloor,
            MeasureLegKnee,
            MeasureLegHip,
            MeasureArms,
            MeasureArmsForward,
            MeasureArmsBent,
        ] {
            let camera = OrbitCamera::new_guide_for_motion(GuideView::ThreeQuarter, Some(motion));
            // Verify both desktop card aspect (1.35) and narrow VR overlay slot aspect (266/360).
            for aspect in [1.35_f32, 266.0 / 360.0] {
                let clip = camera.view_projection_matrix(aspect);
                let pose = motion.sample(motion.key_phase());
                for bone in Bone::ALL {
                    for pt in [
                        pose.bones[bone.index()].head.0,
                        pose.bones[bone.index()].tail.0,
                    ] {
                        let [cx, cy, cz, w] = mul_vec4(&clip, [pt[0], pt[1], pt[2], 1.0]);
                        assert!(
                            (0.0..w).contains(&cz) && cx.abs().max(cy.abs()) < 0.98 * w,
                            "{motion:?} aspect={aspect:.2} {bone:?} clipped: ndc=({}, {})",
                            cx / w,
                            cy / w
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn mounting_views_keep_the_pose_and_heel_lift_in_frame() {
        use crate::guide::GuideMotion::*;
        use dangofbt_domain::BoneRegion;

        for (view, aspect) in [
            (GuideView::Front, 1.1),
            (GuideView::Side, 1.0),
            (GuideView::Feet, 1.0),
        ] {
            let camera = OrbitCamera::new_guide(view);
            let clip = camera.view_projection_matrix(aspect);
            for motion in [
                PoseDown,
                PoseDownTiptoe,
                PoseBack,
                PoseForward,
                PoseSide,
                PoseBackTiptoe,
                PoseForwardTiptoe,
                PoseSideTiptoe,
                PoseFeet,
            ] {
                for phase in [0.0, 0.2, 0.3, 0.5] {
                    let pose = motion.sample(phase);
                    let check = |[x, y, z]: Vec3| {
                        let [cx, cy, cz, w] = mul_vec4(&clip, [x, y, z, 1.0]);
                        assert!(
                            (0.0..w).contains(&cz) && cx.abs().max(cy.abs()) < 0.96 * w,
                            "{view:?} {motion:?} at {phase}: {x}, {y}, {z}"
                        );
                    };
                    for bone in Bone::ALL {
                        let state = pose.bones[bone.index()];
                        if view == GuideView::Feet
                            && !matches!(bone.region(), BoneRegion::Feet | BoneRegion::Toes)
                        {
                            continue;
                        }
                        check(state.head.0);
                        check(state.tail.0);
                        if bone == Bone::Head {
                            check(math::add(state.head.0, [0.0, 0.14, 0.0]));
                        }
                        if bone.region() == BoneRegion::Feet {
                            let [x, _, z] = state.head.0;
                            check([x, 0.0, z + 0.05]);
                        }
                    }
                }
            }
        }
    }

    fn determinant(mut cols: Mat4) -> f32 {
        let mut determinant = 1.0;
        for i in 0..cols.len() {
            let pivot = (i..cols.len())
                .max_by(|&a, &b| cols[a][i].abs().total_cmp(&cols[b][i].abs()))
                .expect("each column has a pivot candidate");
            if pivot != i {
                cols.swap(i, pivot);
                determinant = -determinant;
            }
            let leading = cols[i][i];
            if leading == 0.0 {
                return 0.0;
            }
            determinant *= leading;
            let pivot_col = cols[i];
            for col in &mut cols[i + 1..] {
                let ratio = col[i] / leading;
                for (entry, pivot_entry) in col.iter_mut().zip(pivot_col) {
                    *entry -= ratio * pivot_entry;
                }
            }
        }
        determinant
    }

    #[test]
    fn page_presets_match_framing_and_webgpu_depth() {
        let height = 1.8;
        for (preset, target_y, target_z, zoom_reference) in [
            (CameraPreset::DesktopSidebar, 1.8 / 2.2, 0.1, 1.3),
            (CameraPreset::NarrowVrMode, 0.75, 0.1, 1.0),
            (CameraPreset::ManualProportions, 1.8 / 1.7, 0.0, 1.2),
            (CameraPreset::ScaledProportions, 1.8 / 2.9, 0.0, 1.0),
            (CameraPreset::CompletionDefault, 0.9, 0.0, 1.5),
        ] {
            let camera = OrbitCamera::new(preset, height);
            assert_eq!(camera.position(), [3.0, 2.5, -3.0]);
            assert_near(camera.target()[0], 0.0);
            assert_near(camera.target()[1], target_y);
            assert_near(camera.target()[2], target_z);
            let clip = camera.view_projection_matrix(16.0 / 9.0);
            assert!(clip.iter().flatten().all(|entry| entry.is_finite()));
            assert!(determinant(clip).abs() > 0.1);
            assert_near(
                camera.projection_matrix(1.0)[1][1],
                5.671_282 * zoom_reference / height,
            );
            let eye = camera.position();
            let forward = math::unit(math::sub(camera.target(), eye));
            for (distance, expected_depth) in [(0.1, 0.0), (1000.0, 1.0)] {
                let [x, y, z] = math::add(eye, math::scale(forward, distance));
                let [cx, cy, cz, w] = mul_vec4(&clip, [x, y, z, 1.0]);
                assert!((cx / w).abs() < 5e-5);
                assert!((cy / w).abs() < 5e-5);
                assert!((cz / w - expected_depth).abs() < 5e-5);
            }
        }
    }

    #[test]
    fn follow_damps_horizontal_motion_and_pan_freezes_the_floor() {
        let mut camera = OrbitCamera::default();
        camera.follow_hmd([1.0, 1.7, -2.0], Duration::ZERO);
        assert_eq!(camera.follow_center(), [1.0, 0.0, -2.0]);
        let mut faster = camera.clone();
        for _ in 0..2 {
            faster.follow_hmd([6.0, 7.0, 3.0], Duration::from_secs_f64(1.0 / 60.0));
        }
        camera.follow_hmd([6.0, -5.0, 3.0], Duration::from_secs_f64(1.0 / 30.0));
        for (slow, fast) in camera
            .follow_center()
            .into_iter()
            .zip(faster.follow_center())
        {
            assert_near(slow, fast);
        }
        assert_near(camera.follow_center()[0], 2.8);
        assert_eq!(camera.position()[1], 2.5);
        camera.on_pan(10.0, 20.0, 400.0);
        assert!(!camera.follow_locked());
        let panned = camera.position();
        camera.follow_hmd([8.0, 0.1, -1.0], Duration::from_secs(1));
        assert_eq!(camera.position(), panned);
        camera.reset_to_preset(CameraPreset::NarrowVrMode, 1.8);
        assert_eq!(camera.follow_center(), [8.0, 0.0, -1.0]);
        assert_eq!(camera.position(), [11.0, 2.5, -4.0]);
    }

    #[test]
    fn orbit_wheel_and_pinch_move_the_eye_as_expected() {
        let mut camera = OrbitCamera::default();
        let focus = camera.target();
        let old_eye = camera.position();
        let distance = math::length(math::sub(old_eye, focus));
        camera.on_orbit(100.0, 0.0, 400.0);
        assert_near(camera.position()[0], -old_eye[2]);
        assert_near(camera.position()[2], old_eye[0]);
        assert_near(math::length(math::sub(camera.position(), focus)), distance);
        camera.on_zoom(100.0);
        assert_near(
            math::length(math::sub(camera.position(), focus)),
            distance / 0.95,
        );
        camera.on_pinch(2.0);
        assert_near(
            math::length(math::sub(camera.position(), focus)),
            distance / 1.9,
        );
        assert_eq!(camera.target(), focus);
    }

    #[test]
    fn follow_hmd_snaps_within_sub_millimeter_epsilon_and_stops_mutating() {
        let mut camera = OrbitCamera::default();
        camera.follow_hmd([0.0, 1.6, 0.0], Duration::from_millis(33));
        let mut ticks = 0usize;
        while camera.follow_center() != [1.0, 0.0, -0.5] {
            let before = camera.clone();
            camera.follow_hmd([1.0, 1.6, -0.5], Duration::from_millis(33));
            assert_ne!(camera, before);
            ticks += 1;
            assert!(ticks <= 45, "camera damping did not snap within 45 frames");
        }
        let settled = camera.clone();
        camera.follow_hmd([1.0, 1.6, -0.5], Duration::from_millis(33));
        assert_eq!(camera, settled);
    }

    fn project_screen(camera: &OrbitCamera, point: Vec3, width: f32, height: f32) -> [f32; 2] {
        let clip = camera.view_projection_matrix(width / height);
        let [x, y, _, w] = mul_vec4(&clip, [point[0], point[1], point[2], 1.0]);
        [(1.0 + x / w) * 0.5 * width, (1.0 - y / w) * 0.5 * height]
    }

    #[test]
    fn pan_tracks_cursor_one_to_one_across_presets_angles_and_zoom() {
        let (width, height) = (640.0, 480.0);
        for preset in [
            CameraPreset::DesktopSidebar,
            CameraPreset::NarrowVrMode,
            CameraPreset::ManualProportions,
            CameraPreset::ScaledProportions,
            CameraPreset::CompletionDefault,
        ] {
            let mut camera = OrbitCamera::new(preset, 1.82);
            camera.on_orbit(55.0, -32.0, height);
            camera.on_zoom(140.0);
            let anchor = camera.target();
            let before = project_screen(&camera, anchor, width, height);
            let (dx, dy) = (48.0, -36.0);
            camera.on_pan(dx, dy, height);
            let after = project_screen(&camera, anchor, width, height);
            assert!(
                (after[0] - (before[0] + dx)).abs() < 1e-3,
                "preset {preset:?} X shift {} != {dx}",
                after[0] - before[0]
            );
            assert!(
                (after[1] - (before[1] + dy)).abs() < 1e-3,
                "preset {preset:?} Y shift {} != {dy}",
                after[1] - before[1]
            );
        }
    }

    #[test]
    fn imu_camera_pans_one_to_one_at_sixty_degree_fov() {
        let (width, height) = (400.0, 208.0);
        let mut camera = OrbitCamera::new_imu();
        assert_eq!(camera.position(), [0.0, 0.0, 7.0]);
        assert_eq!(camera.target(), [0.0, 0.0, 0.0]);
        assert!(!camera.follow_locked());
        let before = project_screen(&camera, [0.0, 0.0, 0.0], width, height);
        assert_near(before[0], width * 0.5);
        assert_near(before[1], height * 0.5);

        camera.on_orbit(-24.0, 18.0, height);
        camera.on_zoom(-80.0);
        let anchor = camera.target();
        let pre_pan = project_screen(&camera, anchor, width, height);
        let (dx, dy) = (-30.0, 22.0);
        camera.on_pan(dx, dy, height);
        let post_pan = project_screen(&camera, anchor, width, height);
        assert!((post_pan[0] - (pre_pan[0] + dx)).abs() < 1e-3);
        assert!((post_pan[1] - (pre_pan[1] + dy)).abs() < 1e-3);
    }

    #[test]
    fn reset_to_preset_clears_pan_offset_orbit_zoom_and_relocks_hmd_follow() {
        let mut camera = OrbitCamera::new(CameraPreset::ScaledProportions, 1.75);
        camera.follow_hmd([0.4, 1.64, -0.3], Duration::ZERO);
        camera.on_orbit(75.0, 25.0, 500.0);
        camera.on_zoom(200.0);
        camera.on_pan(60.0, -40.0, 500.0);
        assert!(!camera.follow_locked());

        // While unlocked by manual pan, HMD walk does not move camera/floor, but latest_follow tracks it.
        camera.follow_hmd([1.2, 1.64, 0.8], Duration::from_millis(33));
        assert_eq!(camera.follow_center(), [0.4, 0.0, -0.3]);

        // Reset restores default orbit angles, home distance, zero pan offset, and snaps to latest HMD.
        camera.reset_to_preset(CameraPreset::ScaledProportions, 1.75);
        assert!(camera.follow_locked());
        assert_eq!(camera.follow_center(), [1.2, 0.0, 0.8]);
        let fresh = OrbitCamera::new(CameraPreset::ScaledProportions, 1.75);
        for (actual, expected) in math::sub(camera.position(), camera.follow_center())
            .into_iter()
            .zip(fresh.position())
        {
            assert_near(actual, expected);
        }
        for (actual, expected) in math::sub(camera.target(), camera.follow_center())
            .into_iter()
            .zip(fresh.target())
        {
            assert_near(actual, expected);
        }
    }
}
