use dangofbt_domain::Vector;

/// Ideal controller tilt drift from the reference grip (degrees).
/// Natural vertical grips within 20 deg keep vertical cosine projection error under ~0.5 cm.
pub const QUICK_MEASURE_WARN_TILT_DEG: f32 = 20.0;
/// Maximum allowable controller tilt drift before rejecting as an inverted or flipped grip (degrees).
/// Tilts in `(20, 35]` succeed with `tilt_warning = true` so users can review and apply without retrying.
pub const QUICK_MEASURE_MAX_TILT_DEG: f32 = 35.0;
/// Ideal repeatability spread (max - min) across captures at one landmark (metres).
pub const QUICK_MEASURE_WARN_SPREAD_M: f32 = 0.015;
/// Maximum allowable repeatability spread before rejecting a landmark's captures (metres).
pub const QUICK_MEASURE_MAX_SPREAD_M: f32 = 0.030;
const QUICK_MEASURE_MIN_SHIN_M: f32 = 0.15;
const QUICK_MEASURE_MIN_THIGH_M: f32 = 0.15;
const QUICK_MEASURE_MIN_TORSO_M: f32 = 0.18;

/// One controller height + gravity-axis sample in controller local space.
///
/// Using `gravity_local = R_ctrl^-1 * world_up` makes grip comparison invariant to world yaw:
/// any fixed local contact offset cancels out of `y_b - y_a` whenever `gravity_local` matches.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuickMeasureSample {
    pub side: u8,
    pub y_metres: f32,
    pub gravity_local: [f32; 3],
}

/// Eye-height-conserving lower-body estimate derived from Floor, Knee, and Hip samples.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuickMeasureResult {
    pub hip_height_metres: f32,
    pub knee_height_metres: f32,
    pub lower_leg_metres: f32,
    pub upper_leg_metres: f32,
    pub inferred_torso_metres: f32,
    pub max_tilt_deg: f32,
    pub tilt_warning: bool,
    pub knee_spread_metres: f32,
    pub hip_spread_metres: f32,
    pub spread_warning: bool,
    pub knee_samples: usize,
    pub hip_samples: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum QuickMeasureError {
    InvalidSample,
    MismatchedController,
    GripTiltExceeded { max_tilt_deg: f32 },
    KneeSpreadExceeded { spread_metres: f32 },
    HipSpreadExceeded { spread_metres: f32 },
    ImplausibleGeometry,
}

fn normalized_gravity(
    v: [f32; 3],
) -> Result<Vector<dangofbt_domain::WorldSpace>, QuickMeasureError> {
    if !v.iter().all(|c| c.is_finite()) {
        return Err(QuickMeasureError::InvalidSample);
    }
    let len_sq = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    if len_sq <= 1e-6 {
        return Err(QuickMeasureError::InvalidSample);
    }
    let inv = len_sq.sqrt().recip();
    Ok(Vector::new(v[0] * inv, v[1] * inv, v[2] * inv))
}

/// Yaw-invariant grip tilt difference between two controller samples in degrees.
pub fn quick_measure_tilt_deg(
    reference_gravity: [f32; 3],
    sample_gravity: [f32; 3],
) -> Result<f32, QuickMeasureError> {
    let a = normalized_gravity(reference_gravity)?;
    let b = normalized_gravity(sample_gravity)?;
    Ok(a.dot(b).clamp(-1.0, 1.0).acos().to_degrees())
}

fn median_and_spread(samples: &[QuickMeasureSample]) -> Result<(f32, f32), QuickMeasureError> {
    if samples.is_empty() {
        return Err(QuickMeasureError::InvalidSample);
    }
    let mut ys: Vec<f32> = samples.iter().map(|s| s.y_metres).collect();
    if ys.iter().any(|y| !y.is_finite()) {
        return Err(QuickMeasureError::InvalidSample);
    }
    ys.sort_by(f32::total_cmp);
    let spread = ys[ys.len() - 1] - ys[0];
    let mid = ys.len() / 2;
    let median = if ys.len() % 2 == 1 {
        ys[mid]
    } else {
        0.5 * (ys[mid - 1] + ys[mid])
    };
    Ok((median, spread))
}

/// Evaluates same-grip 3-point vertical height captures (Floor -> Lateral Knee -> Lateral Hip)
/// into eye-height-conserving hip/knee heights and inferred torso length.
pub fn evaluate_quick_leg_measure(
    floor: QuickMeasureSample,
    knee_samples: &[QuickMeasureSample],
    hip_samples: &[QuickMeasureSample],
    eye_height_metres: f32,
    neck_metres: f32,
    foot_distance_metres: f32,
) -> Result<QuickMeasureResult, QuickMeasureError> {
    if !floor.y_metres.is_finite()
        || !eye_height_metres.is_finite()
        || !neck_metres.is_finite()
        || !foot_distance_metres.is_finite()
        || knee_samples.is_empty()
        || hip_samples.is_empty()
    {
        return Err(QuickMeasureError::InvalidSample);
    }
    let _ = normalized_gravity(floor.gravity_local)?;
    let mut max_tilt_deg = 0.0_f32;
    for sample in knee_samples.iter().chain(hip_samples.iter()) {
        if sample.side != floor.side {
            return Err(QuickMeasureError::MismatchedController);
        }
        let tilt = quick_measure_tilt_deg(floor.gravity_local, sample.gravity_local)?;
        max_tilt_deg = max_tilt_deg.max(tilt);
    }
    if max_tilt_deg > QUICK_MEASURE_MAX_TILT_DEG + 1e-4 {
        return Err(QuickMeasureError::GripTiltExceeded { max_tilt_deg });
    }

    let (knee_y, knee_spread) = median_and_spread(knee_samples)?;
    if knee_spread > QUICK_MEASURE_MAX_SPREAD_M + 1e-6 {
        return Err(QuickMeasureError::KneeSpreadExceeded {
            spread_metres: knee_spread,
        });
    }
    let (hip_y, hip_spread) = median_and_spread(hip_samples)?;
    if hip_spread > QUICK_MEASURE_MAX_SPREAD_M + 1e-6 {
        return Err(QuickMeasureError::HipSpreadExceeded {
            spread_metres: hip_spread,
        });
    }

    let knee_height_metres = knee_y - floor.y_metres;
    let hip_height_metres = hip_y - floor.y_metres;
    let lower_leg_metres = knee_height_metres - foot_distance_metres;
    let upper_leg_metres = hip_height_metres - knee_height_metres;
    let inferred_torso_metres = eye_height_metres - neck_metres - hip_height_metres;

    if lower_leg_metres < QUICK_MEASURE_MIN_SHIN_M
        || upper_leg_metres < QUICK_MEASURE_MIN_THIGH_M
        || inferred_torso_metres < QUICK_MEASURE_MIN_TORSO_M
    {
        return Err(QuickMeasureError::ImplausibleGeometry);
    }

    let tilt_warning = max_tilt_deg > QUICK_MEASURE_WARN_TILT_DEG + 1e-4;
    let spread_warning = knee_spread > QUICK_MEASURE_WARN_SPREAD_M + 1e-6
        || hip_spread > QUICK_MEASURE_WARN_SPREAD_M + 1e-6;

    Ok(QuickMeasureResult {
        hip_height_metres,
        knee_height_metres,
        lower_leg_metres,
        upper_leg_metres,
        inferred_torso_metres,
        max_tilt_deg,
        tilt_warning,
        knee_spread_metres: knee_spread,
        hip_spread_metres: hip_spread,
        spread_warning,
        knee_samples: knee_samples.len(),
        hip_samples: hip_samples.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_domain::{Rotation, WorldSpace};

    fn sample_with_tip(
        side: u8,
        tip_y: f32,
        tip_local: [f32; 3],
        rot: Rotation<WorldSpace, WorldSpace>,
    ) -> QuickMeasureSample {
        let tip_world = rot.rotate_vector(Vector::new(tip_local[0], tip_local[1], tip_local[2]));
        let origin_y = tip_y - tip_world.0[1];
        let g = rot.inverse().rotate_vector(Vector::Y);
        QuickMeasureSample {
            side,
            y_metres: origin_y,
            gravity_local: g.0,
        }
    }

    #[test]
    fn same_grip_cancels_unknown_tip_offset_across_world_yaw() {
        let tip = [0.02, -0.08, -0.05];
        let floor_rot = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.2, -0.3, 0.15);
        // Rotate 95 degrees in world yaw while holding the exact same pitch/roll tilt.
        let yaw_95 =
            Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, 95_f32.to_radians(), 0.0);
        let knee_rot = yaw_95 * floor_rot;
        let yaw_180 =
            Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, 180_f32.to_radians(), 0.0);
        let hip_rot = yaw_180 * floor_rot;

        let floor = sample_with_tip(1, 0.03, tip, floor_rot);
        let knee = [
            sample_with_tip(1, 0.03 + 0.50, tip, knee_rot),
            sample_with_tip(1, 0.03 + 0.504, tip, knee_rot),
        ];
        let hip = [
            sample_with_tip(1, 0.03 + 0.92, tip, hip_rot),
            sample_with_tip(1, 0.03 + 0.916, tip, hip_rot),
        ];
        let res = evaluate_quick_leg_measure(floor, &knee, &hip, 1.60, 0.10, 0.07).unwrap();
        assert!((res.knee_height_metres - 0.502).abs() < 1e-4);
        assert!((res.hip_height_metres - 0.918).abs() < 1e-4);
        assert!((res.lower_leg_metres - 0.432).abs() < 1e-4);
        assert!((res.upper_leg_metres - 0.416).abs() < 1e-4);
        assert!((res.inferred_torso_metres - (1.60 - 0.10 - 0.918)).abs() < 1e-4);
        assert!(res.max_tilt_deg < 1e-3);
        assert!(!res.tilt_warning);
        assert!(!res.spread_warning);
    }

    #[test]
    fn accepts_moderate_tilt_and_spread_with_warning_and_rejects_extreme_drift() {
        let floor = QuickMeasureSample {
            side: 0,
            y_metres: 0.08,
            gravity_local: [0.0, 1.0, 0.0],
        };
        let ok_hip = QuickMeasureSample {
            side: 0,
            y_metres: 0.98,
            gravity_local: [0.0, 1.0, 0.0],
        };

        // 25 deg tilt is accepted with a soft warning rather than blocking the user.
        let warn_tilt_rot =
            Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(25_f32.to_radians(), 0.0, 0.0);
        let warn_tilt = QuickMeasureSample {
            side: 0,
            y_metres: 0.58,
            gravity_local: warn_tilt_rot.inverse().rotate_vector(Vector::Y).0,
        };
        let warn_res =
            evaluate_quick_leg_measure(floor, &[warn_tilt], &[ok_hip], 1.60, 0.10, 0.07).unwrap();
        assert!(warn_res.tilt_warning);
        assert!(!warn_res.spread_warning);

        // 40 deg tilt exceeds the 35 deg hard ceiling and is rejected.
        let extreme_rot =
            Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(40_f32.to_radians(), 0.0, 0.0);
        let bad_tilt = QuickMeasureSample {
            side: 0,
            y_metres: 0.58,
            gravity_local: extreme_rot.inverse().rotate_vector(Vector::Y).0,
        };
        assert!(matches!(
            evaluate_quick_leg_measure(floor, &[bad_tilt], &[ok_hip], 1.60, 0.10, 0.07),
            Err(QuickMeasureError::GripTiltExceeded { .. })
        ));

        // 2.2 cm spread succeeds with a soft warning; 3.5 cm exceeds 3.0 cm and is rejected.
        let warn_spread_knee = [
            QuickMeasureSample {
                side: 0,
                y_metres: 0.55,
                gravity_local: [0.0, 1.0, 0.0],
            },
            QuickMeasureSample {
                side: 0,
                y_metres: 0.572,
                gravity_local: [0.0, 1.0, 0.0],
            },
        ];
        let spread_res =
            evaluate_quick_leg_measure(floor, &warn_spread_knee, &[ok_hip], 1.60, 0.10, 0.07)
                .unwrap();
        assert!(!spread_res.tilt_warning);
        assert!(spread_res.spread_warning);

        let bad_spread_knee = [
            QuickMeasureSample {
                side: 0,
                y_metres: 0.55,
                gravity_local: [0.0, 1.0, 0.0],
            },
            QuickMeasureSample {
                side: 0,
                y_metres: 0.585,
                gravity_local: [0.0, 1.0, 0.0],
            },
        ];
        assert!(matches!(
            evaluate_quick_leg_measure(floor, &bad_spread_knee, &[ok_hip], 1.60, 0.10, 0.07),
            Err(QuickMeasureError::KneeSpreadExceeded { .. })
        ));

        let wrong_side = QuickMeasureSample {
            side: 1,
            y_metres: 0.58,
            gravity_local: [0.0, 1.0, 0.0],
        };
        assert_eq!(
            evaluate_quick_leg_measure(floor, &[wrong_side], &[ok_hip], 1.60, 0.10, 0.07),
            Err(QuickMeasureError::MismatchedController)
        );
    }

    #[test]
    fn accepts_exact_spread_and_tilt_boundaries_and_rejects_invalid_inputs() {
        let floor = QuickMeasureSample {
            side: 0,
            y_metres: 0.02,
            gravity_local: [0.0, 1.0, 0.0],
        };
        // Exact decimal 3.0 cm spread must be accepted (with warning); 20 deg has no warning.
        let exact_knee = [
            QuickMeasureSample {
                side: 0,
                y_metres: 0.520,
                gravity_local: [0.0, 1.0, 0.0],
            },
            QuickMeasureSample {
                side: 0,
                y_metres: 0.550,
                gravity_local: [0.0, 1.0, 0.0],
            },
        ];
        let tilt_35 =
            Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(35.0_f32.to_radians(), 0.0, 0.0)
                .inverse()
                .rotate_vector(Vector::Y)
                .0;
        let ok_hip = QuickMeasureSample {
            side: 0,
            y_metres: 0.92,
            gravity_local: tilt_35,
        };
        let boundary =
            evaluate_quick_leg_measure(floor, &exact_knee, &[ok_hip], 1.60, 0.10, 0.07).unwrap();
        assert!(boundary.tilt_warning);
        assert!(boundary.spread_warning);

        // Hip spread above 3.0 cm is rejected with HipSpreadExceeded.
        let bad_hip = [
            ok_hip,
            QuickMeasureSample {
                side: 0,
                y_metres: 0.955,
                gravity_local: [0.0, 1.0, 0.0],
            },
        ];
        assert!(matches!(
            evaluate_quick_leg_measure(floor, &exact_knee, &bad_hip, 1.60, 0.10, 0.07),
            Err(QuickMeasureError::HipSpreadExceeded { .. })
        ));

        // Empty, non-finite, zero-gravity, and implausible geometry inputs are rejected cleanly.
        assert_eq!(
            evaluate_quick_leg_measure(floor, &[], &[ok_hip], 1.60, 0.10, 0.07),
            Err(QuickMeasureError::InvalidSample)
        );
        assert_eq!(
            evaluate_quick_leg_measure(
                QuickMeasureSample {
                    gravity_local: [0.0, 0.0, 0.0],
                    ..floor
                },
                &exact_knee,
                &[ok_hip],
                1.60,
                0.10,
                0.07
            ),
            Err(QuickMeasureError::InvalidSample)
        );
        assert_eq!(
            evaluate_quick_leg_measure(
                floor,
                &[QuickMeasureSample {
                    side: 0,
                    y_metres: 0.95,
                    gravity_local: [0.0, 1.0, 0.0],
                }],
                &[ok_hip],
                1.60,
                0.10,
                0.07
            ),
            Err(QuickMeasureError::ImplausibleGeometry)
        );
    }
}
