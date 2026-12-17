use std::collections::{BTreeMap, BTreeSet};

use dangofbt_domain::{Bone, BoneSpace, DongleId, HardwareTrackerId, Rotation, SensorSpace};

use crate::codec::{Object, Value};

use super::error::ConfigError;
use super::json::{
    bone_name, coordinates, encode_object, get_opt, object, optional_string, parse_bone,
    parse_object, read_version, string_array, take_object, vector,
};

/// Persisted 2-DoF functional joint axes in the tracker's sensor PCB frame.
#[derive(Debug, Default, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub struct JointAxesConfig {
    /// Axis used when this tracker is the child of a 2-DoF joint (Knee child, Ankle child, Elbow child).
    pub proximal: Option<[f32; 3]>,
    /// Axis used when this tracker is the parent of a 2-DoF joint (Knee parent, Ankle parent, Elbow parent).
    pub distal: Option<[f32; 3]>,
}

impl JointAxesConfig {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.proximal.is_none() && self.distal.is_none()
    }
}

/// Per-tracker preferences shared between profiles. Quaternions are stored in XYZW order.
#[derive(Debug, Clone, PartialEq, bincode::Encode, bincode::Decode)]
pub struct TrackerConfig {
    pub body_part: Option<Bone>,
    pub custom_name: Option<String>,
    pub mounting_orientation: [f32; 4],
    pub mounting_fixed: bool,
    pub mounting_reset_orientation: Option<[f32; 4]>,
    pub full_reset_attitude: Option<[f32; 4]>,
    pub heading_correction: Option<[f32; 4]>,
    pub joint_axes: JointAxesConfig,
    pub mag_enabled: Option<bool>,
    pub bone_offsets: BTreeMap<Bone, [f32; 3]>,
}

impl Default for TrackerConfig {
    fn default() -> Self {
        Self {
            body_part: None,
            custom_name: None,
            mounting_orientation: [0.0, 0.0, 0.0, 1.0],
            mounting_fixed: false,
            mounting_reset_orientation: None,
            full_reset_attitude: None,
            heading_correction: None,
            joint_axes: JointAxesConfig::default(),
            mag_enabled: None,
            bone_offsets: BTreeMap::new(),
        }
    }
}

/// Durable preferences for one receiver.
#[derive(Debug, Default, Clone, PartialEq, Eq, bincode::Encode, bincode::Decode)]
pub struct DongleConfig {
    pub custom_name: Option<String>,
}

/// `devices.json`: the UDP allowlist and hardware preferences shared by all profiles.
#[derive(Debug, Clone, PartialEq, bincode::Encode, bincode::Decode)]
pub struct DevicesConfig {
    version: i32,
    pub allowed_udp_devices: BTreeSet<String>,
    // Strings preserve valid upstream IDs not represented by the live hardware enum.
    pub trackers: BTreeMap<String, TrackerConfig>,
    pub dongles: BTreeMap<String, DongleConfig>,
}

impl Default for DevicesConfig {
    fn default() -> Self {
        Self {
            version: Self::VERSION,
            allowed_udp_devices: BTreeSet::new(),
            trackers: BTreeMap::new(),
            dongles: BTreeMap::new(),
        }
    }
}

impl DevicesConfig {
    pub const VERSION: i32 = 2;

    pub fn version(&self) -> i32 {
        self.version
    }

    pub fn tracker(&self, id: &HardwareTrackerId) -> Option<&TrackerConfig> {
        self.trackers.get(&id.to_string())
    }

    pub fn tracker_by_key(&self, key: &str) -> Option<&TrackerConfig> {
        self.trackers.get(key)
    }

    pub fn dongle(&self, id: &DongleId) -> Option<&DongleConfig> {
        self.dongles.get(id.0.as_ref())
    }

    /// Unions `allowed_udp_devices` and merges `trackers` and `dongles` onto `self`,
    /// preserving existing `bone_offsets` and `mounting_reset_orientation` when absent in `imported`.
    pub fn merge_from(&mut self, imported: &DevicesConfig) {
        self.allowed_udp_devices
            .extend(imported.allowed_udp_devices.iter().cloned());
        for (id, imp_tracker) in &imported.trackers {
            merge_tracker(&mut self.trackers, id, imp_tracker);
        }
        for (id, imp_dongle) in &imported.dongles {
            merge_dongle(&mut self.dongles, id, imp_dongle);
        }
    }

    pub fn set_assignment(&mut self, id: &HardwareTrackerId, bone: Option<Bone>) {
        let tracker = self.trackers.entry(id.to_string()).or_default();
        if tracker.body_part != bone {
            tracker.body_part = bone;
            tracker.mounting_fixed = false;
            tracker.mounting_reset_orientation = None;
            tracker.full_reset_attitude = None;
            tracker.heading_correction = None;
            tracker.joint_axes = JointAxesConfig::default();
        }
    }

    pub fn set_mounting(
        &mut self,
        id: &HardwareTrackerId,
        mounting: Rotation<SensorSpace, BoneSpace>,
        fixed: bool,
    ) {
        let tracker = self.trackers.entry(id.to_string()).or_default();
        tracker.mounting_orientation = mounting.xyzw();
        tracker.mounting_fixed = fixed;
        tracker.mounting_reset_orientation = None;
        tracker.full_reset_attitude = None;
        tracker.heading_correction = None;
        tracker.joint_axes = JointAxesConfig::default();
    }

    pub fn allow_udp_device(&mut self, mac_or_host: &str) -> bool {
        self.allowed_udp_devices
            .insert(mac_or_host.to_ascii_uppercase())
    }

    pub fn forget_tracker(&mut self, id: &HardwareTrackerId) -> bool {
        self.trackers.remove(&id.to_string()).is_some()
    }

    pub fn from_json(raw: &str) -> Result<Self, ConfigError> {
        let mut fields = parse_object(raw)?;
        let input_version = fields
            .get("version")
            .map(|v| {
                v.as_i32()
                    .ok_or_else(|| ConfigError::schema("invalid version"))
            })
            .transpose()?
            .unwrap_or(0);
        let version = read_version(&mut fields, Self::VERSION)?;
        let mut config = Self {
            version,
            ..Self::default()
        };
        if let Some(value) = fields.remove("allowedUdpDevices") {
            config.allowed_udp_devices.extend(
                string_array(&value)?
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned),
            );
        }
        let mut explicit_canonical = BTreeSet::new();
        for (name, value) in take_object(&mut fields, "trackers")? {
            let name = if input_version < Self::VERSION {
                prefix_device_v1(name)
            } else {
                name
            };
            let tracker = parse_tracker_entry(&value)?;
            insert_tracker(&mut config.trackers, &mut explicit_canonical, name, tracker);
        }
        parse_dongles(&mut config.dongles, take_object(&mut fields, "dongles")?)?;
        Ok(config)
    }

    pub fn to_json(&self) -> Result<String, ConfigError> {
        let trackers = self
            .trackers
            .iter()
            .map(|(name, tracker)| Ok((name.clone(), encode_tracker(tracker)?)))
            .collect::<Result<Object, ConfigError>>()?;
        let dongles = self
            .dongles
            .iter()
            .map(|(name, config)| (name.clone(), encode_dongle(config)))
            .collect();
        Ok(encode_object(object([
            ("version", self.version.into()),
            (
                "allowedUdpDevices",
                Value::Array(
                    self.allowed_udp_devices
                        .iter()
                        .map(|value| value.as_str().into())
                        .collect(),
                ),
            ),
            ("trackers", Value::Object(trackers)),
            ("dongles", Value::Object(dongles)),
        ])))
    }
}

fn merge_tracker(
    trackers: &mut BTreeMap<String, TrackerConfig>,
    id: &str,
    imp_tracker: &TrackerConfig,
) {
    let Some(existing) = trackers.get_mut(id) else {
        trackers.insert(id.to_owned(), imp_tracker.clone());
        return;
    };
    if imp_tracker.body_part.is_some() && imp_tracker.body_part != existing.body_part {
        existing.body_part = imp_tracker.body_part;
        existing.mounting_fixed = false;
    }
    if imp_tracker.custom_name.is_some() {
        existing.custom_name = imp_tracker.custom_name.clone();
    }
    if imp_tracker.mounting_fixed
        || (!existing.mounting_fixed && imp_tracker.mounting_orientation != [0.0, 0.0, 0.0, 1.0])
    {
        existing.mounting_orientation = imp_tracker.mounting_orientation;
        existing.mounting_fixed = imp_tracker.mounting_fixed;
    }
    if existing.mounting_fixed {
        existing.mounting_reset_orientation = None;
    } else if imp_tracker.mounting_reset_orientation.is_some() {
        existing.mounting_reset_orientation = imp_tracker.mounting_reset_orientation;
    }
    if imp_tracker.full_reset_attitude.is_some() {
        existing.full_reset_attitude = imp_tracker.full_reset_attitude;
    }
    if imp_tracker.heading_correction.is_some() {
        existing.heading_correction = imp_tracker.heading_correction;
    }
    if imp_tracker.joint_axes.proximal.is_some() {
        existing.joint_axes.proximal = imp_tracker.joint_axes.proximal;
    }
    if imp_tracker.joint_axes.distal.is_some() {
        existing.joint_axes.distal = imp_tracker.joint_axes.distal;
    }
    if imp_tracker.mag_enabled.is_some() {
        existing.mag_enabled = imp_tracker.mag_enabled;
    }
    for (&bone, &offset) in &imp_tracker.bone_offsets {
        existing.bone_offsets.insert(bone, offset);
    }
}

fn merge_dongle(dongles: &mut BTreeMap<String, DongleConfig>, id: &str, imp_dongle: &DongleConfig) {
    match dongles.get_mut(id) {
        None => {
            dongles.insert(id.to_owned(), imp_dongle.clone());
        }
        Some(existing) => {
            if imp_dongle.custom_name.is_some() {
                existing.custom_name = imp_dongle.custom_name.clone();
            }
        }
    }
}

fn parse_tracker_entry(value: &Value) -> Result<TrackerConfig, ConfigError> {
    let fields = value
        .as_object()
        .ok_or_else(|| ConfigError::schema("invalid tracker config"))?;
    let body_part = get_opt(fields, "bodyPart", Value::as_str)?.and_then(parse_bone);
    let mounting_orientation = fields
        .get("mountingOrientation")
        .map(|value| coordinates(value, ["x", "y", "z", "w"]))
        .transpose()?
        .unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let mounting_reset_orientation = match fields.get("mountingResetOrientation") {
        None | Some(Value::Null) => None,
        Some(value) => Some(coordinates(value, ["x", "y", "z", "w"])?),
    };
    let full_reset_attitude = match fields.get("fullResetAttitude") {
        None | Some(Value::Null) => None,
        Some(value) => Some(coordinates(value, ["x", "y", "z", "w"])?),
    };
    let heading_correction = match fields.get("headingCorrection") {
        None | Some(Value::Null) => None,
        Some(value) => Some(coordinates(value, ["x", "y", "z", "w"])?),
    };
    let joint_axes = match fields.get("jointAxes") {
        None | Some(Value::Null) => JointAxesConfig::default(),
        Some(value) => {
            let axes = value
                .as_object()
                .ok_or_else(|| ConfigError::schema("invalid jointAxes"))?;
            let parse_axis = |key: &str| -> Result<Option<[f32; 3]>, ConfigError> {
                match axes.get(key) {
                    None | Some(Value::Null) => Ok(None),
                    Some(val) => {
                        let v = coordinates(val, ["x", "y", "z"])?;
                        let n2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
                        Ok((n2.is_finite() && n2 >= 0.25).then_some(v))
                    }
                }
            };
            JointAxesConfig {
                proximal: parse_axis("proximal")?,
                distal: parse_axis("distal")?,
            }
        }
    };
    let mut bone_offsets = BTreeMap::new();
    if let Some(value) = fields.get("boneOffsets") {
        let fields = value
            .as_object()
            .ok_or_else(|| ConfigError::schema("invalid boneOffsets"))?;
        for (bone, value) in fields {
            if let Some(bone) = parse_bone(bone) {
                bone_offsets.insert(bone, coordinates(value, ["x", "y", "z"])?);
            }
        }
    }
    Ok(TrackerConfig {
        body_part,
        mounting_orientation,
        mounting_fixed: get_opt(fields, "mountingFixed", Value::as_bool)?
            .or(get_opt(fields, "forceManualMounting", Value::as_bool)?)
            .unwrap_or(false),
        mounting_reset_orientation,
        full_reset_attitude,
        heading_correction,
        joint_axes,
        bone_offsets,
        custom_name: get_opt(fields, "customName", Value::as_str)?.map(str::to_owned),
        mag_enabled: get_opt(fields, "magEnabled", Value::as_bool)?,
    })
}

fn insert_tracker(
    trackers: &mut BTreeMap<String, TrackerConfig>,
    explicit_canonical: &mut BTreeSet<String>,
    name: String,
    tracker: TrackerConfig,
) {
    if let Ok(parsed) = name.parse::<HardwareTrackerId>() {
        let canonical = parsed.to_string();
        if canonical == name {
            explicit_canonical.insert(canonical.clone());
            trackers.insert(canonical, tracker);
        } else if !explicit_canonical.contains(&canonical) {
            trackers.entry(canonical).or_insert(tracker);
        }
    } else {
        trackers.insert(name, tracker);
    }
}

fn parse_dongles(
    dongles: &mut BTreeMap<String, DongleConfig>,
    raw_dongles: Object,
) -> Result<(), ConfigError> {
    for (name, value) in raw_dongles {
        let fields = value
            .as_object()
            .ok_or_else(|| ConfigError::schema("invalid dongle config"))?;
        let custom_name = get_opt(fields, "customName", Value::as_str)?.map(str::to_owned);
        dongles.insert(name, DongleConfig { custom_name });
    }
    Ok(())
}

fn encode_tracker(tracker: &TrackerConfig) -> Result<Value, ConfigError> {
    let bone_offsets = tracker
        .bone_offsets
        .iter()
        .map(|(&bone, offset)| {
            Ok((
                bone_name(bone).to_owned(),
                vector(["x", "y", "z"], *offset)?,
            ))
        })
        .collect::<Result<Object, ConfigError>>()?;
    let mounting_reset = tracker
        .mounting_reset_orientation
        .map(|values| vector(["x", "y", "z", "w"], values))
        .transpose()?
        .unwrap_or(Value::Null);
    let mut encoded = object([
        (
            "bodyPart",
            tracker
                .body_part
                .map_or(Value::Null, |bone| bone_name(bone).into()),
        ),
        (
            "customName",
            optional_string(tracker.custom_name.as_deref()),
        ),
        (
            "mountingOrientation",
            vector(["x", "y", "z", "w"], tracker.mounting_orientation)?,
        ),
        ("mountingResetOrientation", mounting_reset),
        (
            "magEnabled",
            tracker.mag_enabled.map_or(Value::Null, Value::from),
        ),
        ("boneOffsets", Value::Object(bone_offsets)),
    ]);
    if tracker.mounting_fixed {
        encoded.insert("mountingFixed".to_owned(), Value::from(true));
    }
    if let Some(attitude) = tracker.full_reset_attitude {
        encoded.insert(
            "fullResetAttitude".to_owned(),
            vector(["x", "y", "z", "w"], attitude)?,
        );
    }
    if let Some(heading) = tracker.heading_correction {
        encoded.insert(
            "headingCorrection".to_owned(),
            vector(["x", "y", "z", "w"], heading)?,
        );
    }
    if !tracker.joint_axes.is_empty() {
        let mut axes = Object::new();
        if let Some(proximal) = tracker.joint_axes.proximal {
            axes.insert("proximal".to_owned(), vector(["x", "y", "z"], proximal)?);
        }
        if let Some(distal) = tracker.joint_axes.distal {
            axes.insert("distal".to_owned(), vector(["x", "y", "z"], distal)?);
        }
        encoded.insert("jointAxes".to_owned(), Value::Object(axes));
    }
    Ok(Value::Object(encoded))
}

fn encode_dongle(config: &DongleConfig) -> Value {
    Value::Object(object([(
        "customName",
        optional_string(config.custom_name.as_deref()),
    )]))
}

fn prefix_device_v1(id: String) -> String {
    if ["vmc:", "vrcosc:", "udp:", "hid:", "driver:"]
        .into_iter()
        .any(|prefix| id.starts_with(prefix))
    {
        return id;
    }
    if let Some((host, sensor)) = id.rsplit_once(':')
        && (is_mac(host) || is_ipv4_shape(host))
        && (1..=9).contains(&sensor.len())
        && sensor.bytes().all(|value| value.is_ascii_digit())
    {
        let sensor = sensor.trim_start_matches('0');
        return format!(
            "udp:{host}:{}",
            if sensor.is_empty() { "0" } else { sensor }
        );
    }
    if matches!(id.len(), 12 | 16) && is_upper_hex(&id) {
        return format!("hid:{id}");
    }
    format!("driver:{id}")
}

fn is_upper_hex(value: &str) -> bool {
    value
        .bytes()
        .all(|byte| byte.is_ascii_digit() || matches!(byte, b'A'..=b'F'))
}

fn is_mac(value: &str) -> bool {
    value.len() == 17
        && value
            .split(':')
            .all(|part| part.len() == 2 && is_upper_hex(part))
}

fn is_ipv4_shape(value: &str) -> bool {
    let mut parts = value.split('.');
    (0..4).all(|_| {
        parts.next().is_some_and(|part| {
            (1..=3).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_digit())
        })
    }) && parts.next().is_none()
}
