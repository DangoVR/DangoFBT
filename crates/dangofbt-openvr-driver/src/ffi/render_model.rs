use openvr_chaperone::{OpenXrHandRotation, parse_openxr_hand_rotation};

use crate::math::{quat_mul, quat_y};

pub(super) fn load(path: &str) -> Option<[f32; 4]> {
    device_from_hand(&std::fs::read_to_string(path).ok()?)
}

fn device_from_hand(json: &str) -> Option<[f32; 4]> {
    let xyz = match parse_openxr_hand_rotation(json)? {
        // Map hand -Y to palm -Z by appending Rx(90°) to Rz · Ry · Rx.
        OpenXrHandRotation::Palm([x, y, z]) => [x + 90.0, y, z],
        // Grip -Z runs from little finger to thumb, so grip only approximates the hand.
        OpenXrHandRotation::Grip(xyz) => xyz,
    };
    let [x, y, z] = xyz.map(f64::to_radians);
    let (sx, cx) = (x * 0.5).sin_cos();
    let (sz, cz) = (z * 0.5).sin_cos();
    let rx = [cx, sx, 0.0, 0.0];
    let rz = [cz, 0.0, 0.0, sz];
    let [w, x, y, z] = quat_mul(rz, quat_mul(quat_y(y), rx));
    Some([x, y, z, w].map(|v| v as f32))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_rotation(actual: [f32; 4], expected: [f32; 4]) {
        for (a, b) in actual.into_iter().zip(expected) {
            assert!((a - b).abs() < 1e-6, "{actual:?} != {expected:?}");
        }
    }

    fn quest_rotation() -> [f32; 4] {
        let (s, c) = (50.6_f32.to_radians() * 0.5).sin_cos();
        [s, 0.0, 0.0, c]
    }

    #[test]
    fn prefers_palm_to_grip_and_aim() {
        let model = r#"{"components":{
            "tip":{"component_local":{"rotate_xyz":[-37.4,0,0]}},
            "openxr_grip":{"component_local":{"rotate_xyz":[20.6,0,0]}},
            "openxr_handmodel":{"component_local":{"rotate_xyz":[-39.4,0,0]}}
        }}"#;
        assert_rotation(device_from_hand(model).unwrap(), quest_rotation());
    }

    #[test]
    fn palm_basis_is_local_to_the_component() {
        let model = r#"{"components":{
            "openxr_handmodel":{"component_local":{"rotate_xyz":[0,90,0]}}
        }}"#;
        assert_rotation(device_from_hand(model).unwrap(), [0.5, 0.5, -0.5, 0.5]);
    }

    #[test]
    fn invalid_palm_falls_back_to_unmodified_grip() {
        let model = r#"{"components":{
            "openxr_handmodel":{"component_local":{"rotate_xyz":[0,0,1e999]}},
            "openxr_grip":{"component_local":{"rotate_xyz":[90,90,0]}}
        }}"#;
        assert_rotation(device_from_hand(model).unwrap(), [0.5, 0.5, -0.5, 0.5]);
    }

    #[test]
    fn missing_or_invalid_hand_components_leave_pose_uncorrected() {
        for model in [
            "{",
            "{}",
            r#"{"components":{"openxr_grip":{"component_local":{"rotate_xyz":[0,0]}}}}"#,
            r#"{"components":{"openxr_handmodel":{"component_local":{"rotate_xyz":[0,0,0,1]}}}}"#,
            r#"{"components":{
                "openxr_aim":{"component_local":{"rotate_xyz":[10,0,0]}},
                "tip":{"component_local":{"rotate_xyz":[20,0,0]}},
                "grip":{"component_local":{"rotate_xyz":[30,0,0]}}
            }}"#,
        ] {
            assert_eq!(device_from_hand(model), None, "{model}");
        }
    }

    #[test]
    #[ignore = "requires DANGOFBT_QUEST_RENDER_MODEL pointing to a Quest Plus controller JSON"]
    fn installed_quest_plus_hand_rotation() {
        let path = std::env::var("DANGOFBT_QUEST_RENDER_MODEL").unwrap();
        assert_rotation(load(&path).unwrap(), quest_rotation());
    }
}
