//! OpenVR virtual tracker serials, tracker roles, and feeder body-part resolution.

use dangofbt_domain::Bone;

/// OpenVR `ETrackedDeviceClass` constants used across the C ABI boundary.
pub const DEVICE_CLASS_INVALID: i32 = 0;
pub const DEVICE_CLASS_HMD: i32 = 1;
pub const DEVICE_CLASS_CONTROLLER: i32 = 2;
pub const DEVICE_CLASS_GENERIC_TRACKER: i32 = 3;

/// OpenVR `ETrackedControllerRole` constants used across the C ABI boundary.
pub const CONTROLLER_ROLE_LEFT_HAND: i32 = 1;
pub const CONTROLLER_ROLE_RIGHT_HAND: i32 = 2;

/// Returns the stable virtual tracker serial for `bone`, or `None` if unsupported.
#[must_use]
pub const fn serial_for_bone(bone: Bone) -> Option<&'static str> {
    match bone {
        Bone::UpperChest => Some("human://CHEST"),
        Bone::LeftShoulder => Some("human://LEFT_SHOULDER"),
        Bone::RightShoulder => Some("human://RIGHT_SHOULDER"),
        Bone::LeftUpperArm => Some("human://LEFT_ELBOW"),
        Bone::RightUpperArm => Some("human://RIGHT_ELBOW"),
        Bone::LeftLowerArm => Some("human://LEFT_WRIST"),
        Bone::RightLowerArm => Some("human://RIGHT_WRIST"),
        Bone::LeftHand => Some("human://LEFT_HAND"),
        Bone::RightHand => Some("human://RIGHT_HAND"),
        Bone::Hip => Some("human://WAIST"),
        Bone::LeftUpperLeg => Some("human://LEFT_KNEE"),
        Bone::RightUpperLeg => Some("human://RIGHT_KNEE"),
        Bone::LeftFoot => Some("human://LEFT_FOOT"),
        Bone::RightFoot => Some("human://RIGHT_FOOT"),
        _ => None,
    }
}

/// Returns the SteamVR `k_pch_Trackers_Section` role string for `bone`.
#[must_use]
pub const fn openvr_tracker_role(bone: Bone) -> Option<&'static str> {
    match bone {
        Bone::UpperChest => Some("TrackerRole_Chest"),
        Bone::LeftShoulder => Some("TrackerRole_LeftShoulder"),
        Bone::RightShoulder => Some("TrackerRole_RightShoulder"),
        Bone::LeftUpperArm => Some("TrackerRole_LeftElbow"),
        Bone::RightUpperArm => Some("TrackerRole_RightElbow"),
        Bone::LeftLowerArm => Some("TrackerRole_LeftWrist"),
        Bone::RightLowerArm => Some("TrackerRole_RightWrist"),
        Bone::LeftHand => Some("TrackerRole_Handed,TrackedControllerRole_LeftHand"),
        Bone::RightHand => Some("TrackerRole_Handed,TrackedControllerRole_RightHand"),
        Bone::Hip => Some("TrackerRole_Waist"),
        Bone::LeftUpperLeg => Some("TrackerRole_LeftKnee"),
        Bone::RightUpperLeg => Some("TrackerRole_RightKnee"),
        Bone::LeftFoot => Some("TrackerRole_LeftFoot"),
        Bone::RightFoot => Some("TrackerRole_RightFoot"),
        _ => None,
    }
}

/// Resolves a Vive-style `Prop_ControllerType_String` to a SolarXR [`Bone`].
#[must_use]
pub fn bone_from_vive_controller_type(controller_type: &str) -> Option<Bone> {
    match controller_type {
        "vive_tracker_chest" => Some(Bone::UpperChest),
        "vive_tracker_left_shoulder" => Some(Bone::LeftShoulder),
        "vive_tracker_right_shoulder" => Some(Bone::RightShoulder),
        "vive_tracker_left_elbow" => Some(Bone::LeftUpperArm),
        "vive_tracker_right_elbow" => Some(Bone::RightUpperArm),
        "vive_tracker_left_wrist" => Some(Bone::LeftLowerArm),
        "vive_tracker_right_wrist" => Some(Bone::RightLowerArm),
        "vive_tracker_handed" => Some(Bone::LeftHand),
        "vive_tracker_waist" => Some(Bone::Hip),
        "vive_tracker_left_knee" => Some(Bone::LeftUpperLeg),
        "vive_tracker_right_knee" => Some(Bone::RightUpperLeg),
        "vive_tracker_left_foot" => Some(Bone::LeftFoot),
        "vive_tracker_right_foot" => Some(Bone::RightFoot),
        _ => None,
    }
}

/// Resolves the SolarXR `BodyPart` wire ID (`0` for `NONE`) for a physical OpenVR device.
#[must_use]
pub fn feeder_body_part(device_class: i32, controller_role_hint: i32, controller_type: &str) -> u8 {
    match device_class {
        DEVICE_CLASS_HMD => Bone::Head.solarxr_body_part_id(),
        DEVICE_CLASS_CONTROLLER => match controller_role_hint {
            CONTROLLER_ROLE_LEFT_HAND => Bone::LeftHand.solarxr_body_part_id(),
            CONTROLLER_ROLE_RIGHT_HAND => Bone::RightHand.solarxr_body_part_id(),
            _ => 0,
        },
        DEVICE_CLASS_GENERIC_TRACKER => {
            bone_from_vive_controller_type(controller_type).map_or(0, Bone::solarxr_body_part_id)
        }
        _ => 0,
    }
}

/// Returns `true` when `tracking_system` belongs to virtual tracker drivers that must
/// never be fed back into DangoFBT as physical input.
#[must_use]
pub fn is_blacklisted_tracking_system(tracking_system: &str) -> bool {
    matches!(
        tracking_system,
        "dangovr" | "dangofbt" | "slimevr_rust" | "slimevr" | "standable"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serial_and_role_cover_all_supported_virtual_bones() {
        let supported = [
            Bone::UpperChest,
            Bone::LeftShoulder,
            Bone::RightShoulder,
            Bone::LeftUpperArm,
            Bone::RightUpperArm,
            Bone::LeftLowerArm,
            Bone::RightLowerArm,
            Bone::LeftHand,
            Bone::RightHand,
            Bone::Hip,
            Bone::LeftUpperLeg,
            Bone::RightUpperLeg,
            Bone::LeftFoot,
            Bone::RightFoot,
        ];
        for bone in supported {
            assert!(
                serial_for_bone(bone).is_some(),
                "missing serial for {bone:?}"
            );
            assert!(
                openvr_tracker_role(bone).is_some(),
                "missing role for {bone:?}"
            );
        }
        assert_eq!(serial_for_bone(Bone::Head), None);
        assert_eq!(serial_for_bone(Bone::Hip), Some("human://WAIST"));
    }

    #[test]
    fn feeder_role_and_blacklist_match_openvr_conventions() {
        assert_eq!(
            feeder_body_part(DEVICE_CLASS_HMD, 0, ""),
            Bone::Head.solarxr_body_part_id()
        );
        assert_eq!(
            feeder_body_part(DEVICE_CLASS_CONTROLLER, CONTROLLER_ROLE_LEFT_HAND, ""),
            Bone::LeftHand.solarxr_body_part_id()
        );
        assert_eq!(
            feeder_body_part(DEVICE_CLASS_CONTROLLER, CONTROLLER_ROLE_RIGHT_HAND, ""),
            Bone::RightHand.solarxr_body_part_id()
        );
        assert_eq!(
            feeder_body_part(DEVICE_CLASS_GENERIC_TRACKER, 0, "vive_tracker_waist"),
            Bone::Hip.solarxr_body_part_id()
        );
        assert_eq!(
            feeder_body_part(DEVICE_CLASS_GENERIC_TRACKER, 0, "unknown"),
            0
        );
        assert!(is_blacklisted_tracking_system("dangovr"));
        assert!(is_blacklisted_tracking_system("dangofbt"));
        assert!(is_blacklisted_tracking_system("slimevr_rust"));
        assert!(is_blacklisted_tracking_system("slimevr"));
        assert!(is_blacklisted_tracking_system("standable"));
        assert!(!is_blacklisted_tracking_system("lighthouse"));
    }
}
