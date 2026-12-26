//! VRChat IK configuration reader (Windows Registry & Linux Proton `user.reg`)
//! and recommended-value validator matching SlimeVR Server.

use std::collections::HashMap;

use dangofbt_domain::Bone;
use dangofbt_state::UserProfile;

const HEIGHT_TOLERANCE_METRES: f64 = 0.1;

/// VRChat's FBT tracker visual model setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VrcTrackerModel {
    #[default]
    Unknown,
    Sphere,
    System,
    Box,
    Axis,
}

impl VrcTrackerModel {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "UNKNOWN",
            Self::Sphere => "SPHERE",
            Self::System => "SYSTEM",
            Self::Box => "BOX",
            Self::Axis => "AXIS",
        }
    }

    fn from_code(code: Option<i32>) -> Self {
        match code {
            Some(0) => Self::Sphere,
            Some(1) => Self::System,
            Some(2) => Self::Box,
            Some(3) => Self::Axis,
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VrcSpineMode {
    #[default]
    Unknown,
    LockHip,
    LockHead,
    LockBoth,
}

impl VrcSpineMode {
    const RECOMMENDED: [Self; 2] = [Self::LockHip, Self::LockHead];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "UNKNOWN",
            Self::LockHip => "LOCK_HIP",
            Self::LockHead => "LOCK_HEAD",
            Self::LockBoth => "LOCK_BOTH",
        }
    }

    fn from_code(code: Option<i32>) -> Self {
        match code {
            Some(0) => Self::LockHip,
            Some(1) => Self::LockHead,
            Some(2) => Self::LockBoth,
            _ => Self::Unknown,
        }
    }
}

/// VRChat's avatar measurement mode (`ARM_SPAN` vs `HEIGHT`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VrcAvatarMeasurementType {
    #[default]
    Unknown,
    Height,
    ArmSpan,
}

impl VrcAvatarMeasurementType {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "UNKNOWN",
            Self::Height => "HEIGHT",
            Self::ArmSpan => "ARM_SPAN",
        }
    }

    fn from_code(code: Option<i32>) -> Self {
        match code {
            Some(0) => Self::ArmSpan,
            Some(1) => Self::Height,
            _ => Self::Unknown,
        }
    }
}

/// Raw VRChat IK preferences read from the host OS.
#[derive(Debug, Clone, PartialEq)]
pub struct VrcConfigValues {
    pub legacy_mode: bool,
    pub shoulder_tracking_disabled: bool,
    pub user_height: Option<f64>,
    pub calibration_visuals: bool,
    pub tracker_model: VrcTrackerModel,
    pub spine_mode: VrcSpineMode,
    pub avatar_measurement_type: VrcAvatarMeasurementType,
}

/// Formatting hint for a VRChat warning entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VrcWarningKind {
    Bool,
    HeightMetres,
    TrackerModel,
    SpineMode,
    AvatarMeasurementType,
}

impl VrcWarningKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Bool => "bool",
            Self::HeightMetres => "heightMetres",
            Self::TrackerModel => "trackerModel",
            Self::SpineMode => "spineMode",
            Self::AvatarMeasurementType => "avatarMeasurementType",
        }
    }
}

/// Typed value reported for either `current` or `recommended` on a VRChat warning.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VrcWarningValue {
    Bool(bool),
    HeightMetres(f64),
    TrackerModel(VrcTrackerModel),
    SpineMode(VrcSpineMode),
    SpineModes([VrcSpineMode; 2]),
    AvatarMeasurementType(VrcAvatarMeasurementType),
    Unknown,
}

/// One evaluated VRChat configuration check matching upstream warning IDs.
#[derive(Debug, Clone, PartialEq)]
pub struct VrcWarningReport {
    pub id: &'static str,
    pub kind: VrcWarningKind,
    pub current: VrcWarningValue,
    pub recommended: VrcWarningValue,
    pub valid: bool,
    pub muted: bool,
}

/// Reads VRChat's current configuration on Windows or Linux, or returns `None` when
/// VRChat is not installed / the platform is unsupported.
#[must_use]
pub fn read_system_vrc_config() -> Option<VrcConfigValues> {
    #[cfg(windows)]
    {
        windows_reg::read_vrc_config()
    }
    #[cfg(target_os = "linux")]
    {
        linux_proton::read_vrc_config()
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        None
    }
}

/// Evaluates the upstream VRChat IK configuration checks.
///
/// `active_bones_mask` encodes currently assigned trackers using `1u64 << Bone::index()`.
#[must_use]
pub fn evaluate_vrc_warnings(
    current: &VrcConfigValues,
    user: &UserProfile,
    active_bones_mask: u64,
    muted: &[String],
) -> Vec<VrcWarningReport> {
    let has = |bone: Bone| (active_bones_mask & (1u64 << bone.index())) != 0;
    let has_left_hand = has(Bone::LeftHand);
    let has_right_hand = has(Bone::RightHand);
    let missing_arm = !has(Bone::LeftLowerArm)
        || !has(Bone::RightLowerArm)
        || !has(Bone::LeftUpperArm)
        || !has(Bone::RightUpperArm);
    let missing_shoulder = !has(Bone::LeftShoulder) || !has(Bone::RightShoulder);
    let recommended_shoulder_disabled = (!has_left_hand || !has_right_hand || missing_arm)
        && ((has_left_hand && has_right_hand) || missing_shoulder);

    let recommended_height = f64::from(user.standing_height_or_estimate());
    let height_valid = current
        .user_height
        .is_some_and(|height| (recommended_height - height).abs() < HEIGHT_TOLERANCE_METRES);
    let is_muted = |id: &str| muted.iter().any(|entry| entry == id);

    vec![
        VrcWarningReport {
            id: "legacyModeOk",
            kind: VrcWarningKind::Bool,
            current: VrcWarningValue::Bool(current.legacy_mode),
            recommended: VrcWarningValue::Bool(false),
            valid: !current.legacy_mode,
            muted: is_muted("legacyModeOk"),
        },
        VrcWarningReport {
            id: "shoulderTrackingOk",
            kind: VrcWarningKind::Bool,
            current: VrcWarningValue::Bool(current.shoulder_tracking_disabled),
            recommended: VrcWarningValue::Bool(recommended_shoulder_disabled),
            valid: current.shoulder_tracking_disabled == recommended_shoulder_disabled,
            muted: is_muted("shoulderTrackingOk"),
        },
        VrcWarningReport {
            id: "userHeightOk",
            kind: VrcWarningKind::HeightMetres,
            current: current
                .user_height
                .map_or(VrcWarningValue::Unknown, VrcWarningValue::HeightMetres),
            recommended: VrcWarningValue::HeightMetres(recommended_height),
            valid: height_valid,
            muted: is_muted("userHeightOk"),
        },
        VrcWarningReport {
            id: "calibrationVisualsOk",
            kind: VrcWarningKind::Bool,
            current: VrcWarningValue::Bool(current.calibration_visuals),
            recommended: VrcWarningValue::Bool(true),
            valid: current.calibration_visuals,
            muted: is_muted("calibrationVisualsOk"),
        },
        VrcWarningReport {
            id: "trackerModelOk",
            kind: VrcWarningKind::TrackerModel,
            current: VrcWarningValue::TrackerModel(current.tracker_model),
            recommended: VrcWarningValue::TrackerModel(VrcTrackerModel::Axis),
            valid: current.tracker_model == VrcTrackerModel::Axis,
            muted: is_muted("trackerModelOk"),
        },
        VrcWarningReport {
            id: "spineModeOk",
            kind: VrcWarningKind::SpineMode,
            current: VrcWarningValue::SpineMode(current.spine_mode),
            recommended: VrcWarningValue::SpineModes(VrcSpineMode::RECOMMENDED),
            valid: VrcSpineMode::RECOMMENDED.contains(&current.spine_mode),
            muted: is_muted("spineModeOk"),
        },
        VrcWarningReport {
            id: "avatarMeasurementTypeOk",
            kind: VrcWarningKind::AvatarMeasurementType,
            current: VrcWarningValue::AvatarMeasurementType(current.avatar_measurement_type),
            recommended: VrcWarningValue::AvatarMeasurementType(VrcAvatarMeasurementType::Height),
            valid: current.avatar_measurement_type == VrcAvatarMeasurementType::Height,
            muted: is_muted("avatarMeasurementTypeOk"),
        },
    ]
}

fn strip_unity_hash(name: &str) -> &str {
    let Some((prefix, suffix)) = name.rsplit_once("_h") else {
        return name;
    };
    if !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit()) {
        prefix
    } else {
        name
    }
}

fn build_values(
    mut int_value: impl FnMut(&str) -> Option<i32>,
    mut double_value: impl FnMut(&str) -> Option<f64>,
) -> VrcConfigValues {
    VrcConfigValues {
        legacy_mode: int_value("VRC_IK_LEGACY") == Some(1),
        shoulder_tracking_disabled: int_value("VRC_IK_DISABLE_SHOULDER_TRACKING") == Some(1),
        user_height: double_value("PlayerHeight").filter(|v| v.is_finite() && *v > 0.0),
        calibration_visuals: int_value("VRC_IK_CALIBRATION_VIS") == Some(1),
        tracker_model: VrcTrackerModel::from_code(int_value("VRC_IK_TRACKER_MODEL")),
        spine_mode: VrcSpineMode::from_code(int_value("VRC_IK_FBT_SPINE_MODE")),
        avatar_measurement_type: VrcAvatarMeasurementType::from_code(int_value(
            "VRC_IK_AVATAR_MEASUREMENT_TYPE",
        )),
    }
}

/// Parses the `[Software\\VRChat\\VRChat]` section of a Wine/Proton `user.reg` file.
#[must_use]
pub fn parse_wine_user_reg(contents: &str) -> Option<VrcConfigValues> {
    let mut in_section = false;
    let mut raw: HashMap<String, String> = HashMap::new();
    for line in contents.lines() {
        let trimmed = line.trim();
        if !in_section {
            if trimmed.starts_with(r"[Software\\VRChat\\VRChat]") {
                in_section = true;
            }
            continue;
        }
        if trimmed.is_empty() {
            break;
        }
        if trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with('[') {
            break;
        }
        let Some(rest) = trimmed.strip_prefix('"') else {
            continue;
        };
        let Some((name, value)) = rest.split_once("\"=") else {
            continue;
        };
        raw.insert(strip_unity_hash(name).to_owned(), value.to_owned());
    }
    if raw.is_empty() {
        return None;
    }
    Some(build_values(
        |key| {
            let value = raw.get(key)?;
            let hex = value.strip_prefix("dword:")?;
            u32::from_str_radix(hex.trim(), 16).ok().map(|v| v as i32)
        },
        |key| {
            let value = raw.get(key)?;
            let hex_bytes = value
                .strip_prefix("hex(4):")
                .or_else(|| value.strip_prefix("hex(b):"))
                .or_else(|| value.strip_prefix("hex:"))?;
            let mut bytes = [0u8; 8];
            let mut count = 0usize;
            for part in hex_bytes.split(',') {
                let part = part.trim();
                if part.is_empty() {
                    continue;
                }
                if count >= 8 {
                    return None;
                }
                bytes[count] = u8::from_str_radix(part, 16).ok()?;
                count += 1;
            }
            (count == 8).then(|| f64::from_le_bytes(bytes))
        },
    ))
}

#[cfg(target_os = "linux")]
mod linux_proton {
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::{VrcConfigValues, parse_wine_user_reg};

    const USER_REG_SUBPATH: &str = "steamapps/compatdata/438100/pfx/user.reg";

    pub(super) fn read_vrc_config() -> Option<VrcConfigValues> {
        let reg_path = find_vrchat_user_reg()?;
        let contents = fs::read_to_string(reg_path).ok()?;
        parse_wine_user_reg(&contents)
    }

    fn find_vrchat_user_reg() -> Option<PathBuf> {
        let home = std::env::var_os("HOME").map(PathBuf::from)?;
        let roots = [
            home.join(".local/share/Steam"),
            home.join(".steam/steam"),
            home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
        ];
        for root in &roots {
            let direct = root.join(USER_REG_SUBPATH);
            if direct.is_file() {
                return Some(direct);
            }
            for library in parse_library_folders(&root.join("steamapps/libraryfolders.vdf")) {
                let candidate = library.join(USER_REG_SUBPATH);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        None
    }

    fn parse_library_folders(vdf_path: &Path) -> Vec<PathBuf> {
        let Ok(contents) = fs::read_to_string(vdf_path) else {
            return Vec::new();
        };
        let mut libs = Vec::new();
        for line in contents.lines() {
            let mut quotes = line.split('"');
            let _ = quotes.next();
            let Some(key) = quotes.next() else {
                continue;
            };
            if !key.eq_ignore_ascii_case("path") {
                continue;
            }
            let _ = quotes.next();
            if let Some(path) = quotes.next()
                && !path.is_empty()
            {
                libs.push(PathBuf::from(path.replace("\\\\", "\\")));
            }
        }
        libs
    }
}

#[cfg(windows)]
#[allow(
    unsafe_code,
    reason = "Win32 registry API calls to read VRChat IK configuration"
)]
mod windows_reg {
    use std::collections::HashMap;
    use std::ffi::c_void;
    use std::ptr;

    use super::{VrcConfigValues, build_values, strip_unity_hash};

    type Hkey = *mut c_void;
    // Win32 defines HKEY_CURRENT_USER as ((HKEY)(ULONG_PTR)((LONG)0x80000001)),
    // sign-extended to 0xFFFF_FFFF_8000_0001 on 64-bit Windows.
    const HKEY_CURRENT_USER: Hkey = (-2_147_483_647_i32 as isize) as Hkey;
    const KEY_READ: u32 = 0x0002_0019;
    const ERROR_SUCCESS: i32 = 0;
    const ERROR_MORE_DATA: i32 = 234;
    const ERROR_NO_MORE_ITEMS: i32 = 259;

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegOpenKeyExW(
            hkey: Hkey,
            sub_key: *const u16,
            options: u32,
            sam_desired: u32,
            result: *mut Hkey,
        ) -> i32;

        fn RegEnumValueW(
            hkey: Hkey,
            index: u32,
            value_name: *mut u16,
            value_name_len: *mut u32,
            reserved: *mut u32,
            value_type: *mut u32,
            data: *mut u8,
            data_len: *mut u32,
        ) -> i32;

        fn RegCloseKey(hkey: Hkey) -> i32;
    }

    struct OwnedKey(Hkey);

    impl Drop for OwnedKey {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: `self.0` is an open registry key returned by `RegOpenKeyExW`.
                unsafe {
                    RegCloseKey(self.0);
                }
            }
        }
    }

    pub(super) fn read_vrc_config() -> Option<VrcConfigValues> {
        let subkey: Vec<u16> = "Software\\VRChat\\VRChat"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let mut raw_key: Hkey = ptr::null_mut();
        // SAFETY: `subkey` is NUL-terminated UTF-16 and `raw_key` is a valid out pointer.
        let status = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                subkey.as_ptr(),
                0,
                KEY_READ,
                &mut raw_key,
            )
        };
        if status != ERROR_SUCCESS || raw_key.is_null() {
            return None;
        }
        let key = OwnedKey(raw_key);

        let mut values: HashMap<String, Vec<u8>> = HashMap::new();
        let mut name_buf = vec![0u16; 512];
        let mut data_buf = vec![0u8; 64];
        let mut index = 0u32;

        loop {
            let mut name_len = name_buf.len() as u32;
            let mut data_len = data_buf.len() as u32;
            let mut value_type = 0u32;
            // SAFETY: Buffers have capacity matching `name_len` and `data_len`.
            let rc = unsafe {
                RegEnumValueW(
                    key.0,
                    index,
                    name_buf.as_mut_ptr(),
                    &mut name_len,
                    ptr::null_mut(),
                    &mut value_type,
                    data_buf.as_mut_ptr(),
                    &mut data_len,
                )
            };
            if rc == ERROR_NO_MORE_ITEMS {
                break;
            }
            if rc == ERROR_MORE_DATA {
                // Skip oversized unrelated registry values cleanly.
                index += 1;
                continue;
            }
            if rc != ERROR_SUCCESS {
                break;
            }
            let name = String::from_utf16_lossy(&name_buf[..name_len as usize]);
            let base = strip_unity_hash(&name);
            values.insert(base.to_owned(), data_buf[..data_len as usize].to_vec());
            index += 1;
        }

        if values.is_empty() {
            return None;
        }

        Some(build_values(
            |name| {
                let bytes = values.get(name)?;
                if bytes.len() >= 4 {
                    Some(i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
                } else {
                    None
                }
            },
            |name| {
                // VRChat writes 64-bit IEEE doubles as 8 raw LE bytes (even with REG_DWORD type).
                let bytes = values.get(name)?;
                let arr: [u8; 8] = bytes.as_slice().try_into().ok()?;
                Some(f64::from_le_bytes(arr))
            },
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_wine_user_reg_and_evaluates_warnings() {
        let height_bytes = 1.75_f64.to_le_bytes();
        let hex = height_bytes
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<Vec<_>>()
            .join(",");
        let reg = format!(
            r#"WINE REGISTRY Version 2
;; All keys relative to \\User\\S-1-5-21

[Software\\VRChat\\VRChat] 1700000000
#time=1da1234567890
"VRC_IK_LEGACY_h123456"=dword:00000001
"VRC_IK_DISABLE_SHOULDER_TRACKING_h654321"=dword:00000000
"PlayerHeight_h999"=hex(4):{hex}
"VRC_IK_TRACKER_MODEL_h777"=dword:00000003
"VRC_IK_CALIBRATION_VIS_h888"=dword:00000001
"VRC_IK_AVATAR_MEASUREMENT_TYPE_h555"=dword:00000000

[Software\\Other] 1700000000
"#
        );
        let parsed = parse_wine_user_reg(&reg).expect("parsed VRChat section");
        assert!(parsed.legacy_mode);
        assert!(!parsed.shoulder_tracking_disabled);
        assert_eq!(parsed.user_height, Some(1.75));
        assert_eq!(parsed.tracker_model, VrcTrackerModel::Axis);
        assert!(parsed.calibration_visuals);
        assert_eq!(
            parsed.avatar_measurement_type,
            VrcAvatarMeasurementType::ArmSpan
        );

        let mut user = UserProfile::default();
        user.set_user_height(1.61).unwrap();
        user.set_standing_height(Some(1.75)).unwrap();
        let hands_only = (1u64 << Bone::LeftHand.index()) | (1u64 << Bone::RightHand.index());
        let muted = vec!["legacyModeOk".to_owned()];
        let reports = evaluate_vrc_warnings(&parsed, &user, hands_only, &muted);
        assert_eq!(reports.len(), 7);
        let by_id = |id: &str| reports.iter().find(|r| r.id == id).unwrap();
        assert!(!by_id("legacyModeOk").valid);
        assert!(by_id("legacyModeOk").muted);
        // Hands present without full arm trackers -> recommends disabling shoulder tracking.
        assert_eq!(
            by_id("shoulderTrackingOk").recommended,
            VrcWarningValue::Bool(true)
        );
        assert!(!by_id("shoulderTrackingOk").valid);
        assert!(by_id("userHeightOk").valid);
        assert_eq!(
            by_id("userHeightOk").recommended,
            VrcWarningValue::HeightMetres(1.75)
        );
        assert!(by_id("calibrationVisualsOk").valid);
        assert!(by_id("trackerModelOk").valid);
        assert_eq!(
            by_id("spineModeOk").current,
            VrcWarningValue::SpineMode(VrcSpineMode::Unknown)
        );
        assert!(!by_id("spineModeOk").valid);
        assert!(!by_id("avatarMeasurementTypeOk").valid);
    }

    #[test]
    fn spine_mode_distinguishes_unavailable_unknown_and_muted_settings() {
        use VrcSpineMode::{LockBoth, LockHead, LockHip, Unknown};

        let section = r"[Software\\VRChat\\VRChat]";
        assert!(parse_wine_user_reg(section).is_none());
        for (code, mode, valid) in [
            (0, LockHip, true),
            (1, LockHead, true),
            (2, LockBoth, false),
            (3, Unknown, false),
        ] {
            let reg = format!("{section}\n\"VRC_IK_FBT_SPINE_MODE_h123\"=dword:{code:08x}");
            let values = parse_wine_user_reg(&reg).unwrap();
            let reports =
                evaluate_vrc_warnings(&values, &UserProfile::default(), 0, &["spineModeOk".into()]);
            let spine = reports.iter().find(|r| r.id == "spineModeOk").unwrap();
            assert_eq!(spine.current, VrcWarningValue::SpineMode(mode));
            assert_eq!(
                spine.recommended,
                VrcWarningValue::SpineModes([LockHip, LockHead])
            );
            assert_eq!(spine.valid, valid);
            assert!(spine.muted);
            assert!(reports.iter().all(|r| !r.muted || r.id == "spineModeOk"));
        }
    }

    #[test]
    fn shoulder_heuristic_enables_shoulder_tracking_when_arms_and_hands_tracked() {
        let values = VrcConfigValues {
            legacy_mode: false,
            shoulder_tracking_disabled: false,
            user_height: Some(1.70),
            calibration_visuals: true,
            tracker_model: VrcTrackerModel::Axis,
            spine_mode: VrcSpineMode::LockHead,
            avatar_measurement_type: VrcAvatarMeasurementType::Height,
        };
        let full_arms = [
            Bone::LeftHand,
            Bone::RightHand,
            Bone::LeftUpperArm,
            Bone::RightUpperArm,
            Bone::LeftLowerArm,
            Bone::RightLowerArm,
        ]
        .into_iter()
        .fold(0u64, |mask, bone| mask | (1u64 << bone.index()));

        let mut user = UserProfile::default();
        user.set_user_height(1.70 * 0.936).unwrap();
        let reports = evaluate_vrc_warnings(&values, &user, full_arms, &[]);
        assert!(reports.iter().all(|r| r.valid));
    }

    #[test]
    fn default_settings_mute_spine_mode_warning_without_hiding_current_value() {
        let values = VrcConfigValues {
            legacy_mode: false,
            shoulder_tracking_disabled: true,
            user_height: Some(1.70),
            calibration_visuals: true,
            tracker_model: VrcTrackerModel::Axis,
            spine_mode: VrcSpineMode::LockBoth,
            avatar_measurement_type: VrcAvatarMeasurementType::Height,
        };
        let mut user = UserProfile::default();
        user.set_standing_height(Some(1.70)).unwrap();

        let mut settings = dangofbt_state::SettingsProfile::default();
        let reports = evaluate_vrc_warnings(&values, &user, 0, &settings.muted_vrc_warnings());
        let spine = reports.iter().find(|r| r.id == "spineModeOk").unwrap();
        assert_eq!(
            spine.current,
            VrcWarningValue::SpineMode(VrcSpineMode::LockBoth)
        );
        assert!(!spine.valid);
        assert!(spine.muted);
        assert!(reports.iter().all(|r| r.valid || r.muted));

        settings.set_vrc_warning_muted("spineModeOk", false);
        let unmuted = evaluate_vrc_warnings(&values, &user, 0, &settings.muted_vrc_warnings());
        let spine = unmuted.iter().find(|r| r.id == "spineModeOk").unwrap();
        assert!(!spine.muted);
        assert!(!unmuted.iter().all(|r| r.valid || r.muted));
    }
}
