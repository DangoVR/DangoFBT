//! Coordinate conversion and OpenVR universe standing-origin transforms.

/// Standing-universe translation and yaw offset from `chaperone_info.vrchap`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct UniverseTranslation {
    pub translation: [f32; 3],
    pub yaw: f32,
}

impl UniverseTranslation {
    /// Converts a raw SteamVR world pose into standing space before sending to the server.
    ///
    /// Matches `SlimeVR-OpenVR-Driver`'s `UniverseTranslation::apply`:
    /// `p_standing = R_y(-yaw) * (p_world + t)`, `q_standing = R_y(-yaw) * q_world`.
    pub fn apply_to_feeder(&self, pos: &mut [f32; 3], rot_xyzw: &mut [f32; 4]) {
        pos[0] += self.translation[0];
        pos[1] += self.translation[1];
        pos[2] += self.translation[2];

        let half = f64::from(-self.yaw) * 0.5;
        let tmp_w = half.cos();
        let tmp_y = half.sin();
        let qx = f64::from(rot_xyzw[0]);
        let qy = f64::from(rot_xyzw[1]);
        let qz = f64::from(rot_xyzw[2]);
        let qw = f64::from(rot_xyzw[3]);

        let new_w = tmp_w * qw - tmp_y * qy;
        let new_x = tmp_w * qx + tmp_y * qz;
        let new_y = tmp_w * qy + tmp_y * qw;
        let new_z = tmp_w * qz - tmp_y * qx;

        rot_xyzw[0] = new_x as f32;
        rot_xyzw[1] = new_y as f32;
        rot_xyzw[2] = new_z as f32;
        rot_xyzw[3] = new_w as f32;

        let yaw_neg = f64::from(-self.yaw);
        let s = yaw_neg.sin();
        let c = yaw_neg.cos();
        let px = f64::from(pos[0]);
        let pz = f64::from(pos[2]);
        pos[0] = (px * c + pz * s) as f32;
        pos[2] = (px * -s + pz * c) as f32;
    }

    /// Rotates raw OpenVR linear and angular velocities into standing space (`R_y(-yaw)`).
    pub fn apply_velocity_to_feeder(&self, vel: &mut [f32; 3], ang_vel: &mut [f32; 3]) {
        let yaw_neg = f64::from(-self.yaw);
        let s = yaw_neg.sin();
        let c = yaw_neg.cos();
        for v in [vel, ang_vel] {
            let vx = f64::from(v[0]);
            let vz = f64::from(v[2]);
            v[0] = (vx * c + vz * s) as f32;
            v[2] = (vx * -s + vz * c) as f32;
        }
    }

    /// Converts a raw-world `f64` pose `(pos, rot_wxyz)` into standing space.
    #[must_use]
    pub fn raw_to_standing_pose(&self, pos: Vec3, rot_wxyz: Quat) -> RigidPose {
        let shifted = [
            pos[0] + f64::from(self.translation[0]),
            pos[1] + f64::from(self.translation[1]),
            pos[2] + f64::from(self.translation[2]),
        ];
        let q_neg = quat_y(f64::from(-self.yaw));
        RigidPose {
            pos: quat_rotate(q_neg, shifted),
            rot: quat_normalize(quat_mul(q_neg, rot_wxyz)).unwrap_or(QUAT_IDENTITY),
        }
    }

    /// Converts a standing-space `f64` pose `(pos, rot_wxyz)` into OpenVR raw world space.
    #[must_use]
    pub fn standing_to_raw_pose(&self, pose: RigidPose) -> RigidPose {
        let q_pos = quat_y(f64::from(self.yaw));
        let rot_pos = quat_rotate(q_pos, pose.pos);
        RigidPose {
            pos: [
                rot_pos[0] - f64::from(self.translation[0]),
                rot_pos[1] - f64::from(self.translation[1]),
                rot_pos[2] - f64::from(self.translation[2]),
            ],
            rot: quat_normalize(quat_mul(q_pos, pose.rot)).unwrap_or(QUAT_IDENTITY),
        }
    }

    /// Rotates a 3D vector (e.g. velocity or angular velocity) from raw world to standing space.
    #[must_use]
    pub fn raw_to_standing_vec(&self, v: Vec3) -> Vec3 {
        quat_rotate(quat_y(f64::from(-self.yaw)), v)
    }

    /// Rotates a 3D vector (e.g. velocity or angular velocity) from standing space to raw world.
    #[must_use]
    pub fn standing_to_raw_vec(&self, v: Vec3) -> Vec3 {
        quat_rotate(quat_y(f64::from(self.yaw)), v)
    }

    /// Computes `(vecWorldFromDriverTranslation, qWorldFromDriverRotation [w, x, y, z])`
    /// for outgoing OpenVR `DriverPose_t`.
    #[must_use]
    pub fn world_from_driver(&self) -> ([f64; 3], [f64; 4]) {
        let half = f64::from(self.yaw) * 0.5;
        let translation = [
            sanitize_f64(-f64::from(self.translation[0])),
            sanitize_f64(-f64::from(self.translation[1])),
            sanitize_f64(-f64::from(self.translation[2])),
        ];
        let rotation_wxyz = [sanitize_f64(half.cos()), 0.0, sanitize_f64(half.sin()), 0.0];
        (translation, rotation_wxyz)
    }
}

/// Replaces `NaN` or infinite values with `0.0`.
#[inline]
#[must_use]
pub fn sanitize_f64(v: f64) -> f64 {
    if v.is_finite() { v } else { 0.0 }
}

/// 3D vector in double precision (`[x, y, z]`).
pub type Vec3 = [f64; 3];

/// Unit quaternion in double precision (`[w, x, y, z]`).
pub type Quat = [f64; 4];

pub const QUAT_IDENTITY: Quat = [1.0, 0.0, 0.0, 0.0];

/// Rigid 6DoF pose `(position, unit quaternion [w, x, y, z])`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RigidPose {
    pub pos: Vec3,
    pub rot: Quat,
}

impl Default for RigidPose {
    fn default() -> Self {
        Self {
            pos: [0.0; 3],
            rot: QUAT_IDENTITY,
        }
    }
}

#[inline]
#[must_use]
pub fn vec3_finite(v: Vec3) -> bool {
    v[0].is_finite() && v[1].is_finite() && v[2].is_finite()
}

#[inline]
#[must_use]
pub fn vec3_add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[inline]
#[must_use]
pub fn vec3_sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
#[must_use]
pub fn vec3_scale(v: Vec3, s: f64) -> Vec3 {
    [v[0] * s, v[1] * s, v[2] * s]
}

#[inline]
#[must_use]
pub fn vec3_cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
#[must_use]
pub fn vec3_norm_sq(v: Vec3) -> f64 {
    v[0] * v[0] + v[1] * v[1] + v[2] * v[2]
}

#[inline]
#[must_use]
pub fn vec3_norm(v: Vec3) -> f64 {
    vec3_norm_sq(v).sqrt()
}

#[inline]
#[must_use]
pub fn vec3_clamp_norm(v: Vec3, max_norm: f64) -> Vec3 {
    let n = vec3_norm(v);
    if n > max_norm && n > 1e-12 {
        vec3_scale(v, max_norm / n)
    } else if n.is_finite() {
        v
    } else {
        [0.0; 3]
    }
}

#[inline]
#[must_use]
pub fn quat_y(angle_rad: f64) -> Quat {
    let half = angle_rad * 0.5;
    [half.cos(), 0.0, half.sin(), 0.0]
}

/// Normalizes a finite non-degenerate quaternion, returning `None` if corrupt/near-zero.
#[inline]
#[must_use]
pub fn quat_normalize(q: Quat) -> Option<Quat> {
    if !q.iter().all(|c| c.is_finite()) {
        return None;
    }
    let norm = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if norm < 1e-6 || !norm.is_finite() {
        return None;
    }
    Some([q[0] / norm, q[1] / norm, q[2] / norm, q[3] / norm])
}

#[inline]
#[must_use]
pub fn quat_inv(q: Quat) -> Quat {
    [q[0], -q[1], -q[2], -q[3]]
}

#[inline]
#[must_use]
pub fn quat_dot(a: Quat, b: Quat) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]
}

#[inline]
#[must_use]
pub fn quat_mul(a: Quat, b: Quat) -> Quat {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}

#[inline]
#[must_use]
pub fn quat_rotate(q: Quat, v: Vec3) -> Vec3 {
    let u = [q[1], q[2], q[3]];
    let s = q[0];
    let t = vec3_scale(vec3_cross(u, v), 2.0);
    vec3_add(vec3_add(v, vec3_scale(t, s)), vec3_cross(u, t))
}

#[inline]
#[must_use]
pub fn quat_canonical_hemisphere(q: Quat, reference: Quat) -> Quat {
    if quat_dot(q, reference) < 0.0 {
        [-q[0], -q[1], -q[2], -q[3]]
    } else {
        q
    }
}

#[inline]
#[must_use]
pub fn quat_angle(a: Quat, b: Quat) -> f64 {
    2.0 * quat_dot(a, b).abs().clamp(0.0, 1.0).acos()
}

/// Maps unit quaternion `q` to its shortest-arc SO(3) rotation vector `phi` (radians).
#[must_use]
pub fn quat_log_so3(q: Quat) -> Vec3 {
    let q = if q[0] < 0.0 {
        [-q[0], -q[1], -q[2], -q[3]]
    } else {
        q
    };
    let v = [q[1], q[2], q[3]];
    let sin_half = vec3_norm(v);
    if sin_half < 1e-12 {
        vec3_scale(v, 2.0)
    } else {
        let angle = 2.0 * sin_half.atan2(q[0].clamp(0.0, 1.0));
        vec3_scale(v, angle / sin_half)
    }
}

/// Maps an SO(3) rotation vector `phi` (radians) to a unit quaternion `[w, x, y, z]`.
#[must_use]
pub fn quat_exp_so3(phi: Vec3) -> Quat {
    let theta = vec3_norm(phi);
    if theta < 1e-12 {
        let half = vec3_scale(phi, 0.5);
        quat_normalize([1.0, half[0], half[1], half[2]]).unwrap_or(QUAT_IDENTITY)
    } else {
        let half = theta * 0.5;
        let s = half.sin() / theta;
        [half.cos(), phi[0] * s, phi[1] * s, phi[2] * s]
    }
}

/// Complete OpenVR `DriverPose_t` representation in Rust (includes `DriverFromHead` & accel).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FullDriverPose {
    pub pose_time_offset: f64,
    pub world_from_driver_rot_wxyz: Quat,
    pub world_from_driver_pos: Vec3,
    pub driver_from_head_rot_wxyz: Quat,
    pub driver_from_head_pos: Vec3,
    pub pos: Vec3,
    pub vel: Vec3,
    pub acc: Vec3,
    pub rot_wxyz: Quat,
    pub ang_vel: Vec3,
    pub ang_acc: Vec3,
    pub tracking_result: i32,
    pub pose_is_valid: bool,
    pub will_drift_in_yaw: bool,
    pub should_apply_head_model: bool,
    pub device_is_connected: bool,
}

impl Default for FullDriverPose {
    fn default() -> Self {
        Self {
            pose_time_offset: 0.0,
            world_from_driver_rot_wxyz: QUAT_IDENTITY,
            world_from_driver_pos: [0.0; 3],
            driver_from_head_rot_wxyz: QUAT_IDENTITY,
            driver_from_head_pos: [0.0; 3],
            pos: [0.0; 3],
            vel: [0.0; 3],
            acc: [0.0; 3],
            rot_wxyz: QUAT_IDENTITY,
            ang_vel: [0.0; 3],
            ang_acc: [0.0; 3],
            tracking_result: 1,
            pose_is_valid: false,
            will_drift_in_yaw: false,
            should_apply_head_model: false,
            device_is_connected: false,
        }
    }
}

/// Decoded raw-world kinematics of a native `DriverPose_t`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DecodedRawPose {
    /// Final tracked-origin pose `T_{W <- H}` in OpenVR raw world.
    pub pose: RigidPose,
    /// Tracking-reference origin position `R_W * p_D + t_W` in OpenVR raw world (excludes `t_H`).
    pub ref_pos_raw: Vec3,
    /// Tracked-origin linear velocity in OpenVR raw world.
    pub vel_raw: Vec3,
    /// Rigid-body angular velocity in OpenVR raw world.
    pub ang_vel_raw: Vec3,
    /// Validated normalized `W = T_{W <- D}` and `H = T_{R <- H}` transforms.
    pub q_w: Quat,
    pub t_w: Vec3,
    pub q_h: Quat,
    pub t_h: Vec3,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct DecodedNativeComponents {
    pub transform_valid: bool,
    pub q_w: Option<Quat>,
    pub t_w: Option<Vec3>,
    pub q_h: Option<Quat>,
    pub t_h: Option<Vec3>,
    pub orientation_raw: Option<Quat>,
    pub pos_raw: Option<Vec3>,
    pub ref_pos_raw: Option<Vec3>,
    pub vel_raw: Option<Vec3>,
    pub ang_vel_raw: Option<Vec3>,
    pub represented_time_ns: Option<u64>,
}

impl FullDriverPose {
    #[must_use]
    pub fn has_transform_fault(&self) -> bool {
        self.should_apply_head_model
            || !vec3_finite(self.world_from_driver_pos)
            || !vec3_finite(self.driver_from_head_pos)
            || quat_normalize(self.world_from_driver_rot_wxyz).is_none()
            || quat_normalize(self.driver_from_head_rot_wxyz).is_none()
    }

    #[must_use]
    pub fn represented_time_ns(&self, rx_ns: u64) -> Option<u64> {
        if !(-0.5..=0.5).contains(&self.pose_time_offset) {
            return None;
        }
        rx_ns.checked_add_signed((self.pose_time_offset * 1e9).round() as i64)
    }

    #[must_use]
    pub fn decode_components(&self, rx_ns: u64) -> DecodedNativeComponents {
        let mut out = DecodedNativeComponents {
            q_w: quat_normalize(self.world_from_driver_rot_wxyz),
            q_h: quat_normalize(self.driver_from_head_rot_wxyz),
            t_w: vec3_finite(self.world_from_driver_pos).then_some(self.world_from_driver_pos),
            t_h: vec3_finite(self.driver_from_head_pos).then_some(self.driver_from_head_pos),
            represented_time_ns: self.represented_time_ns(rx_ns),
            ..DecodedNativeComponents::default()
        };
        let (Some(q_w), Some(q_h), Some(t_w), Some(t_h)) = (out.q_w, out.q_h, out.t_w, out.t_h)
        else {
            return out;
        };
        if self.should_apply_head_model {
            return out;
        }
        out.transform_valid = true;
        if vec3_finite(self.ang_vel) {
            out.ang_vel_raw = Some(quat_rotate(q_w, self.ang_vel));
        }
        let q_d = quat_normalize(self.rot_wxyz);
        let lever = q_d.map(|q| quat_rotate(q, t_h));
        if let (Some(q_d), Some(lever)) = (q_d, lever) {
            out.orientation_raw = quat_normalize(quat_mul(quat_mul(q_w, q_d), q_h));
            if vec3_finite(self.pos) {
                out.ref_pos_raw = Some(vec3_add(quat_rotate(q_w, self.pos), t_w));
                out.pos_raw = Some(vec3_add(quat_rotate(q_w, vec3_add(self.pos, lever)), t_w));
            }
        }
        if vec3_finite(self.vel) {
            // A coincident tracking origin needs no angular lever-arm correction.
            if t_h == [0.0; 3] {
                out.vel_raw = Some(quat_rotate(q_w, self.vel));
            } else if let Some(lever) = lever
                && out.ang_vel_raw.is_some()
            {
                out.vel_raw = Some(quat_rotate(
                    q_w,
                    vec3_add(self.vel, vec3_cross(self.ang_vel, lever)),
                ));
            }
        }
        out
    }

    /// Forward OpenVR rigid-body chain `W * D * H` from driver pose into raw world space.
    ///
    /// Returns `None` if any required transform or vector component is non-finite or degenerate
    /// (never silently replaces corrupt transforms with identity).
    #[must_use]
    pub fn decode_raw_world(&self) -> Option<DecodedRawPose> {
        let decoded = self.decode_components(0);
        Some(DecodedRawPose {
            pose: RigidPose {
                pos: decoded.pos_raw?,
                rot: decoded.orientation_raw?,
            },
            ref_pos_raw: decoded.ref_pos_raw?,
            vel_raw: decoded.vel_raw?,
            ang_vel_raw: decoded.ang_vel_raw?,
            q_w: decoded.q_w?,
            t_w: decoded.t_w?,
            q_h: decoded.q_h?,
            t_h: decoded.t_h?,
        })
    }

    /// Strategy A (default): Standing-space submission (`W = U`, `H = I`, `shouldApplyHeadModel = false`).
    #[must_use]
    #[allow(
        clippy::too_many_arguments,
        reason = "Encodes full Strategy A OpenVR DriverPose_t kinematics and tracking flags"
    )]
    pub fn encode_standing_strategy_a(
        standing_pose: RigidPose,
        standing_vel: Vec3,
        standing_ang_vel: Vec3,
        universe: UniverseTranslation,
        pose_time_offset: f64,
        tracking_result: i32,
        pose_is_valid: bool,
        device_is_connected: bool,
    ) -> Self {
        let (wfd_pos, wfd_rot) = universe.world_from_driver();
        Self {
            pose_time_offset: sanitize_f64(pose_time_offset),
            world_from_driver_rot_wxyz: wfd_rot,
            world_from_driver_pos: wfd_pos,
            driver_from_head_rot_wxyz: QUAT_IDENTITY,
            driver_from_head_pos: [0.0; 3],
            pos: [
                sanitize_f64(standing_pose.pos[0]),
                sanitize_f64(standing_pose.pos[1]),
                sanitize_f64(standing_pose.pos[2]),
            ],
            vel: [
                sanitize_f64(standing_vel[0]),
                sanitize_f64(standing_vel[1]),
                sanitize_f64(standing_vel[2]),
            ],
            acc: [0.0; 3],
            rot_wxyz: quat_normalize(standing_pose.rot).unwrap_or(QUAT_IDENTITY),
            ang_vel: [
                sanitize_f64(standing_ang_vel[0]),
                sanitize_f64(standing_ang_vel[1]),
                sanitize_f64(standing_ang_vel[2]),
            ],
            ang_acc: [0.0; 3],
            tracking_result,
            pose_is_valid,
            will_drift_in_yaw: false,
            should_apply_head_model: false,
            device_is_connected,
        }
    }

    /// Strategy B (opt-in runtime profile): preserves validated native `(W, H)` and solves
    /// exact inverse for `(p_D, q_D, v_D, omega_D)` including the `-omega_D x (R_D * t_H)` lever term.
    #[must_use]
    #[allow(
        clippy::too_many_arguments,
        reason = "Encodes full Strategy B OpenVR DriverPose_t with native W/H inverse kinematics"
    )]
    pub fn encode_native_frame_strategy_b(
        raw_pose: RigidPose,
        raw_vel: Vec3,
        raw_ang_vel: Vec3,
        q_w: Quat,
        t_w: Vec3,
        q_h: Quat,
        t_h: Vec3,
        pose_time_offset: f64,
        tracking_result: i32,
        pose_is_valid: bool,
        device_is_connected: bool,
    ) -> Option<Self> {
        let q_w = quat_normalize(q_w)?;
        let q_h = quat_normalize(q_h)?;
        let q_w_inv = quat_inv(q_w);
        let q_h_inv = quat_inv(q_h);
        let q_d = quat_normalize(quat_mul(quat_mul(q_w_inv, raw_pose.rot), q_h_inv))?;
        let d_t_h = quat_rotate(q_d, t_h);
        let p_d = vec3_sub(quat_rotate(q_w_inv, vec3_sub(raw_pose.pos, t_w)), d_t_h);
        let ang_vel_d = quat_rotate(q_w_inv, raw_ang_vel);
        let vel_d = vec3_sub(quat_rotate(q_w_inv, raw_vel), vec3_cross(ang_vel_d, d_t_h));
        Some(Self {
            pose_time_offset: sanitize_f64(pose_time_offset),
            world_from_driver_rot_wxyz: q_w,
            world_from_driver_pos: t_w,
            driver_from_head_rot_wxyz: q_h,
            driver_from_head_pos: t_h,
            pos: p_d,
            vel: vel_d,
            acc: [0.0; 3],
            rot_wxyz: q_d,
            ang_vel: ang_vel_d,
            ang_acc: [0.0; 3],
            tracking_result,
            pose_is_valid,
            will_drift_in_yaw: false,
            should_apply_head_model: false,
            device_is_connected,
        })
    }
}

/// Extracts `[x, y, z]` translation from a row-major OpenVR `HmdMatrix34_t`.
#[inline]
#[must_use]
pub fn matrix34_to_position(m: &[f32; 12]) -> [f32; 3] {
    [m[3], m[7], m[11]]
}

/// Extracts a unit quaternion `[x, y, z, w]` from a row-major OpenVR `HmdMatrix34_t`.
#[must_use]
pub fn matrix34_to_rotation_xyzw(m: &[f32; 12]) -> [f32; 4] {
    let m00 = f64::from(m[0]);
    let m01 = f64::from(m[1]);
    let m02 = f64::from(m[2]);
    let m10 = f64::from(m[4]);
    let m11 = f64::from(m[5]);
    let m12 = f64::from(m[6]);
    let m20 = f64::from(m[8]);
    let m21 = f64::from(m[9]);
    let m22 = f64::from(m[10]);

    // The dominant component retains the relative axis signs even at an exact half turn.
    let trace = m00 + m11 + m22;
    let (x, y, z, w) = if trace > 0.0 {
        let s = (1.0 + trace).sqrt() * 2.0;
        ((m21 - m12) / s, (m02 - m20) / s, (m10 - m01) / s, s * 0.25)
    } else if m00 >= m11 && m00 >= m22 {
        let s = (1.0 + m00 - m11 - m22).max(0.0).sqrt() * 2.0;
        (s * 0.25, (m01 + m10) / s, (m02 + m20) / s, (m21 - m12) / s)
    } else if m11 >= m22 {
        let s = (1.0 - m00 + m11 - m22).max(0.0).sqrt() * 2.0;
        ((m01 + m10) / s, s * 0.25, (m12 + m21) / s, (m02 - m20) / s)
    } else {
        let s = (1.0 - m00 - m11 + m22).max(0.0).sqrt() * 2.0;
        ((m02 + m20) / s, (m12 + m21) / s, s * 0.25, (m10 - m01) / s)
    };

    let norm = (w * w + x * x + y * y + z * z).sqrt();
    if norm > 1e-12 {
        [
            (x / norm) as f32,
            (y / norm) as f32,
            (z / norm) as f32,
            (w / norm) as f32,
        ]
    } else {
        [0.0, 0.0, 0.0, 1.0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    fn quat_mul_wxyz(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
        [
            a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
            a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
            a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
            a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
        ]
    }

    fn rotate_vec_wxyz(q: [f64; 4], v: [f64; 3]) -> [f64; 3] {
        let p = [0.0, v[0], v[1], v[2]];
        let q_inv = [q[0], -q[1], -q[2], -q[3]];
        let r = quat_mul_wxyz(quat_mul_wxyz(q, p), q_inv);
        [r[1], r[2], r[3]]
    }

    #[test]
    fn matrix34_extracts_position_and_known_rotations() {
        // 90 deg rotation around Y + translation (1, 2, -3).
        let m = [
            0.0, 0.0, 1.0, 1.0, //
            0.0, 1.0, 0.0, 2.0, //
            -1.0, 0.0, 0.0, -3.0,
        ];
        assert_eq!(matrix34_to_position(&m), [1.0, 2.0, -3.0]);
        let q = matrix34_to_rotation_xyzw(&m);
        let expected_s = (FRAC_PI_2 * 0.5).sin();
        let expected_c = (FRAC_PI_2 * 0.5).cos();
        assert!((q[0]).abs() < 1e-5);
        assert!((q[1] - expected_s).abs() < 1e-5);
        assert!((q[2]).abs() < 1e-5);
        assert!((q[3] - expected_c).abs() < 1e-5);
    }

    #[test]
    fn matrix34_preserves_mixed_axis_half_turns() {
        for axis in [[1.0f64, -1.0, 0.0], [1.0, 2.0, -3.0], [1.0, -3.0, 2.0]] {
            let norm = axis.iter().map(|v| v * v).sum::<f64>().sqrt();
            let n = axis.map(|v| v / norm);
            let mut m = [0.0; 12];
            for row in 0..3 {
                for col in 0..3 {
                    m[row * 4 + col] =
                        (2.0 * n[row] * n[col] - if row == col { 1.0 } else { 0.0 }) as f32;
                }
            }
            let q = matrix34_to_rotation_xyzw(&m);
            let dot = f64::from(q[0]) * n[0] + f64::from(q[1]) * n[1] + f64::from(q[2]) * n[2];
            assert!((dot.abs() - 1.0).abs() < 1e-6, "axis {axis:?}: {q:?}");
            assert!(q[3].abs() < 1e-6, "axis {axis:?}: {q:?}");
        }
    }

    #[test]
    fn universe_translation_round_trips_between_feeder_and_driver_pose() {
        let uni = UniverseTranslation {
            translation: [0.45, -0.12, 1.3],
            yaw: 0.87,
        };
        let orig_pos = [0.75f32, 1.62, -0.4];
        let orig_rot = [0.1f32, -0.2, 0.3, 0.927_361_85]; // unit quaternion

        let mut standing_pos = orig_pos;
        let mut standing_rot = orig_rot;
        uni.apply_to_feeder(&mut standing_pos, &mut standing_rot);

        // OpenVR reconstructs world pose as:
        // p_world = qWorldFromDriver * p_standing + vecWorldFromDriverTranslation
        // q_world = qWorldFromDriver * q_standing
        let (wfd_pos, wfd_rot) = uni.world_from_driver();
        let rot_standing_wxyz = [
            f64::from(standing_rot[3]),
            f64::from(standing_rot[0]),
            f64::from(standing_rot[1]),
            f64::from(standing_rot[2]),
        ];
        let rotated = rotate_vec_wxyz(
            wfd_rot,
            [
                f64::from(standing_pos[0]),
                f64::from(standing_pos[1]),
                f64::from(standing_pos[2]),
            ],
        );
        let recovered_pos = [
            rotated[0] + wfd_pos[0],
            rotated[1] + wfd_pos[1],
            rotated[2] + wfd_pos[2],
        ];
        let recovered_rot = quat_mul_wxyz(wfd_rot, rot_standing_wxyz);

        for i in 0..3 {
            assert!(
                (recovered_pos[i] - f64::from(orig_pos[i])).abs() < 1e-5,
                "pos[{i}] mismatch: {} vs {}",
                recovered_pos[i],
                orig_pos[i]
            );
        }
        let orig_wxyz = [
            f64::from(orig_rot[3]),
            f64::from(orig_rot[0]),
            f64::from(orig_rot[1]),
            f64::from(orig_rot[2]),
        ];
        let dot: f64 = (0..4).map(|i| recovered_rot[i] * orig_wxyz[i]).sum();
        assert!(
            dot.abs() > 0.999_99,
            "quat mismatch: dot={dot}, recovered={recovered_rot:?}, orig={orig_wxyz:?}"
        );
    }
}
