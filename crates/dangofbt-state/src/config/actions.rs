use dangofbt_domain::Bone;

/// A profile's chosen mounting method, also used to track the last reset on a tracker.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub enum MountingMethod {
    #[default]
    Unknown,
    Pose,
    Step,
    Manual,
}

impl MountingMethod {
    pub(super) fn from_name(name: &str) -> Option<Self> {
        match name {
            "UNKNOWN" => Some(Self::Unknown),
            "POSE" => Some(Self::Pose),
            "STEP" => Some(Self::Step),
            "MANUAL" => Some(Self::Manual),
            _ => None,
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Unknown => "UNKNOWN",
            Self::Pose => "POSE",
            Self::Step => "STEP",
            Self::Manual => "MANUAL",
        }
    }
}

/// How a tracker-mounted action (yaw/full/mounting reset) can be triggered.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum TrackerActionMethod {
    Tap,
    Button,
    #[default]
    Both,
}

impl TrackerActionMethod {
    pub(super) fn from_name(name: &str) -> Self {
        match name.to_ascii_uppercase().as_str() {
            "TAP" => Self::Tap,
            "BUTTON" => Self::Button,
            _ => Self::Both,
        }
    }

    pub const fn allows_tap(self) -> bool {
        matches!(self, Self::Tap | Self::Both)
    }

    pub const fn allows_button(self) -> bool {
        matches!(self, Self::Button | Self::Both)
    }
}

/// One configured tap/button tracker reset action.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackerActionEntry {
    pub enabled: bool,
    pub delay_secs: f32,
    pub body_part: Option<Bone>,
    pub method: TrackerActionMethod,
    pub taps: u8,
}

/// Live tracker action (tap/button reset) settings for the active profile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackerActionConfig {
    pub yaw: TrackerActionEntry,
    pub full: TrackerActionEntry,
    pub mounting: TrackerActionEntry,
    pub taps_trackers_over_threshold: usize,
}

pub(super) const TAP_BODY_PART_CHOICES: &[&str] = &[
    "NONE",
    "UPPER_CHEST",
    "LOWER_CHEST",
    "UPPER_WAIST",
    "LOWER_WAIST",
    "HIP",
    "LEFT_UPPER_ARM",
    "RIGHT_UPPER_ARM",
    "LEFT_UPPER_LEG",
    "RIGHT_UPPER_LEG",
    "LEFT_LOWER_LEG",
    "RIGHT_LOWER_LEG",
    "LEFT_FOOT",
    "RIGHT_FOOT",
];

pub(super) const TAP_METHOD_CHOICES: &[&str] = &["BOTH", "TAP", "BUTTON"];
