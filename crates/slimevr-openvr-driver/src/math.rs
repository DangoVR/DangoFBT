//! Coordinate conversion and OpenVR universe standing-origin transforms.

/// Standing-universe translation and yaw offset from `chaperone_info.vrchap`.
#[derive(Debug, Clone, Copy, PartialEq)]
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

    let w = (1.0 + m00 + m11 + m22).max(0.0).sqrt() * 0.5;
    let x = ((1.0 + m00 - m11 - m22).max(0.0).sqrt() * 0.5).copysign(m21 - m12);
    let y = ((1.0 - m00 + m11 - m22).max(0.0).sqrt() * 0.5).copysign(m02 - m20);
    let z = ((1.0 - m00 - m11 + m22).max(0.0).sqrt() * 0.5).copysign(m10 - m01);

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
