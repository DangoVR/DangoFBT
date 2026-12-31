use std::collections::HashMap;
use std::fmt;

use crate::{
    Command, DongleHardwareMeta, HardwareTrackerId, IngressEvent, TrackerHardwareMeta,
    TrackerIdentity,
};

/// One table per recording, shared by the initial checkpoint and every subsequent batch.
#[derive(Default)]
pub struct RecordingAliases {
    profiles: Names,
    avatars: Names,
    labels: Names,
    dongles: Names,
    hosts: Names,
    drivers: Names,
    external: Names,
    ephemeral: Names,
    unknown: Names,
    radio: HashMap<[u8; 6], [u8; 6]>,
    radio_v3: HashMap<[u8; 8], [u8; 8]>,
}

impl fmt::Debug for RecordingAliases {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RecordingAliases").finish_non_exhaustive()
    }
}

#[derive(Default)]
struct Names(HashMap<Box<str>, String>);

impl Names {
    fn alias(&mut self, prefix: &str, id: &str) -> String {
        if let Some(alias) = self.0.get(id) {
            return alias.clone();
        }
        let mut alias = format!("{prefix}-{}", self.0.len() + 1);
        if alias == id {
            alias.push('x');
        }
        self.0.insert(id.into(), alias.clone());
        alias
    }
}

fn radio_alias<const N: usize>(ids: &mut HashMap<[u8; N], [u8; N]>, id: &mut [u8; N]) {
    let next = ids.len() as u64 + 1;
    *id = *ids.entry(*id).or_insert_with(|| {
        let mut bytes = [0; N];
        bytes.copy_from_slice(&next.to_be_bytes()[8 - N..]);
        if bytes == *id {
            bytes[0] = 0x80;
        }
        bytes
    });
}

impl RecordingAliases {
    pub fn profile(&mut self, name: &str) -> String {
        if name == "default" {
            return name.to_owned();
        }
        self.profiles.alias("profile", name)
    }

    pub fn avatar(&mut self, id: &str) -> String {
        self.avatars.alias("avtr_private", id)
    }

    pub fn label(&mut self, name: &str) -> String {
        if name.trim().is_empty() {
            return String::new();
        }
        self.labels.alias("label", name)
    }

    pub fn dongle(&mut self, id: &str) -> String {
        self.dongles.alias("receiver", id)
    }

    pub fn network(&mut self, id: &str) -> String {
        self.hosts.alias("host", &id.to_ascii_lowercase())
    }

    pub fn tracker(&mut self, id: &str) -> String {
        match id.parse() {
            Ok(mut hardware) => {
                self.hardware(&mut hardware);
                hardware.to_string()
            }
            Err(_) => self.unknown.alias("unknown", id),
        }
    }

    pub fn hardware(&mut self, id: &mut HardwareTrackerId) {
        match id {
            HardwareTrackerId::Udp {
                device_mac_or_host, ..
            } => {
                *device_mac_or_host = self.network(device_mac_or_host).into();
            }
            HardwareTrackerId::HidRadio { wireless_addr } => {
                radio_alias(&mut self.radio, wireless_addr)
            }
            HardwareTrackerId::HidRadioV3 { hardware_id } => {
                radio_alias(&mut self.radio_v3, hardware_id)
            }
            HardwareTrackerId::Driver { hardware_id } => {
                *hardware_id = self.drivers.alias("driver", hardware_id).into();
            }
            HardwareTrackerId::External { id, .. } => {
                *id = self.external.alias("ext", id).into();
            }
        }
    }

    pub fn identity(&mut self, id: &mut TrackerIdentity) {
        match id {
            TrackerIdentity::Persistent(hardware) => self.hardware(hardware),
            TrackerIdentity::Ephemeral { name, .. } => {
                *name = self.ephemeral.alias("source", name).into()
            }
        }
    }

    pub fn tracker_meta(&mut self, meta: &mut TrackerHardwareMeta) {
        meta.custom_board = None;
        meta.manufacturer = None;
        meta.model = None;
        meta.firmware_date = None;
        redact_firmware(&mut meta.firmware);
    }

    pub fn dongle_meta(&mut self, meta: &mut DongleHardwareMeta) {
        meta.manufacturer = None;
        meta.model = None;
        meta.hardware_revision = None;
        redact_firmware(&mut meta.firmware);
    }

    pub fn ingress(&mut self, event: &mut IngressEvent) {
        match event {
            IngressEvent::DongleAttached { dongle, meta, .. } => {
                dongle.0 = self.dongle(&dongle.0).into();
                self.dongle_meta(meta);
            }
            IngressEvent::TrackerRegistered { identity, meta, .. } => {
                self.identity(identity);
                self.tracker_meta(meta);
            }
            _ => {}
        }
    }

    fn edit_label(&mut self, name: &mut Option<Box<str>>) {
        if let Some(text) = name {
            *text = self.label(text).into();
        }
    }

    /// The engine also applies the settings schema to `SetEngineSetting` before encoding.
    pub fn command(&mut self, cmd: &mut Command) {
        match cmd {
            Command::UpdateTracker(update) => self.edit_label(&mut update.name),
            Command::ForgetDevice { hardware_id } => self.hardware(hardware_id),
            Command::AllowWifiDevice { mac_or_host }
            | Command::ForgetWifiDevice { mac_or_host } => {
                *mac_or_host = self.network(mac_or_host).into();
            }
            Command::RenameDongle { id, name } => {
                *id = self.dongle(id).into();
                self.edit_label(name);
            }
            Command::RenameTracker { id, name } => {
                *id = self.tracker(id).into();
                self.edit_label(name);
            }
            Command::SetTrackerMagnetometer { id, .. } => *id = self.tracker(id).into(),
            Command::SetKeybind { id, binding, .. } => {
                if !matches!(
                    &**id,
                    "FULL_RESET"
                        | "YAW_RESET"
                        | "MOUNTING_RESET"
                        | "FEET_MOUNTING_RESET"
                        | "PAUSE_TRACKING"
                ) {
                    *id = self.label(id).into();
                }
                *binding = self.label(binding).into();
            }
            Command::SetBoneProportions { updates, .. }
            | Command::ImportBodyProportions { updates, .. } => {
                for (field, _) in updates {
                    if !matches!(
                        &**field,
                        "NECK"
                            | "UPPER_CHEST"
                            | "LOWER_CHEST"
                            | "UPPER_WAIST"
                            | "LOWER_WAIST"
                            | "HIP"
                            | "HIPS_WIDTH"
                            | "UPPER_LEG"
                            | "LOWER_LEG"
                            | "FOOT_DISTANCE"
                            | "FOOT_LENGTH"
                            | "FOOT_SHIFT"
                            | "SHOULDERS_DISTANCE"
                            | "SHOULDERS_WIDTH"
                            | "UPPER_ARM"
                            | "LOWER_ARM"
                            | "HAND"
                    ) {
                        *field = self.label(field).into();
                    }
                }
            }
            Command::SetChecklistMuted { step, .. } => {
                if !matches!(
                    &**step,
                    "NETWORK_PROFILE_PUBLIC"
                        | "STEAMVR_HANDS_ENABLED"
                        | "TRACKER_ERROR"
                        | "TRACKERS_REST_CALIBRATION"
                        | "FULL_RESET"
                        | "MOUNTING_METHOD"
                        | "MOUNTING_CALIBRATION"
                        | "FEET_MOUNTING_CALIBRATION"
                        | "UNASSIGNED_HMD"
                        | "CONTINUOUS_CALIBRATION_CONFIGURED"
                        | "VRCHAT_OSC_TRACKING_DISABLED"
                        | "VRCHAT_SETTINGS"
                        | "BODY_PROPORTIONS_UNCONFIGURED"
                        | "STEAMVR_DISCONNECTED"
                        | "STANDABLE_INSTALLED"
                        | "FIRMWARE_UPDATE"
                ) {
                    *step = self.label(step).into();
                }
            }
            Command::SetAvatarGameOffsets { avatar_id, .. } => *avatar_id = self.avatar(avatar_id),
            Command::SetGameAvatarName {
                avatar_id, name, ..
            } => {
                *avatar_id = self.avatar(avatar_id);
                if let Some(label) = name.as_mut() {
                    *label = self.label(label);
                }
            }
            Command::SetVmcVrmJson { vrm_json, .. } => *vrm_json = None,
            Command::SetVrcWarningMuted { id, .. } => *id = self.label(id).into(),
            Command::CreateProfile { name, .. }
            | Command::DeleteProfile { name, .. }
            | Command::SwitchSettingsProfile(name)
            | Command::SwitchUserProfile(name) => {
                *name = self.profile(name).into();
            }
            Command::DuplicateProfile { source, name, .. } => {
                *source = self.profile(source).into();
                *name = self.profile(name).into();
            }
            Command::RenameProfile {
                old_name, new_name, ..
            } => {
                *old_name = self.profile(old_name).into();
                *new_name = self.profile(new_name).into();
            }
            Command::StartBvhRecording { path } => *path = "motion.bvh".into(),
            _ => {}
        }
    }
}

fn redact_firmware(version: &mut Box<str>) {
    let digits = version.strip_prefix('v').unwrap_or(version);
    if !(2..=3).contains(&digits.split('.').count())
        || !digits.split('.').all(|part| part.parse::<u16>().is_ok())
    {
        *version = Box::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Bone, ChannelIndex, LiveChannel, ProfileEpoch, SessionId, TrackerKey, TrackerUpdate,
    };
    use std::collections::HashSet;
    use std::num::NonZeroU64;

    #[test]
    fn hardware_keys_and_edits_share_a_collision_free_mapping() {
        let mut aliases = RecordingAliases::default();
        let mut keys = HashSet::new();
        for original in [
            "hid:000000000001",
            "hid:800000000001",
            "hid:0000000000000001",
            "hid:8000000000000001",
            "udp:AA:BB:CC:DD:EE:FF:0",
            "udp:AA:BB:CC:DD:EE:FF:1",
            "driver:driver-1",
            "driver:driver-1x",
            "driver:private",
            "ext:ble:AA:BB:CC:DD:EE:FF",
            "ext:ble:ext-1",
            "ext:ble:ext-1x",
            "ext:custom_bus:private:sensor:0",
        ] {
            let key = aliases.tracker(original);
            assert_ne!(key, original);
            assert!(keys.insert(key.clone()));
            let mut forget = Command::ForgetDevice {
                hardware_id: original.parse().unwrap(),
            };
            aliases.command(&mut forget);
            let Command::ForgetDevice { hardware_id } = forget else {
                unreachable!()
            };
            assert_eq!(hardware_id.to_string(), key);
            assert_eq!(key.parse::<HardwareTrackerId>().unwrap(), hardware_id);
            let mut rename = Command::RenameTracker {
                id: original.into(),
                name: Some("private".into()),
            };
            aliases.command(&mut rename);
            let Command::RenameTracker { id, name } = rename else {
                unreachable!()
            };
            assert_eq!(&*id, key);
            assert_eq!(name.as_deref(), Some(aliases.label("private").as_str()));
        }
        let mut wifi = Command::ForgetWifiDevice {
            mac_or_host: "aa:bb:cc:dd:ee:ff".into(),
        };
        aliases.command(&mut wifi);
        let Command::ForgetWifiDevice { mac_or_host } = wifi else {
            unreachable!()
        };
        assert!(keys.contains(&format!("udp:{mac_or_host}:1")));
        assert!(!format!("{aliases:?}").contains("private"));
    }

    #[test]
    fn external_hardware_and_tracker_aliases_share_table_and_preserve_scheme() {
        let mut aliases = RecordingAliases::default();
        let raw = "ext:ble:AA:BB:CC:DD:EE:FF";
        let from_text = aliases.tracker(raw);
        assert!(from_text.starts_with("ext:ble:"));
        assert!(!from_text.contains("AA:BB"));

        let mut structured = HardwareTrackerId::external("ble", "AA:BB:CC:DD:EE:FF").unwrap();
        aliases.hardware(&mut structured);
        assert_eq!(structured.to_string(), from_text);
        assert_eq!(from_text.parse::<HardwareTrackerId>().unwrap(), structured);

        let mut registration = IngressEvent::TrackerRegistered {
            channel: LiveChannel {
                session: SessionId(NonZeroU64::MIN),
                channel: ChannelIndex(1),
            },
            identity: TrackerIdentity::Persistent(
                HardwareTrackerId::external("ble", "AA:BB:CC:DD:EE:FF").unwrap(),
            ),
            meta: TrackerHardwareMeta::default(),
        };
        aliases.ingress(&mut registration);
        let IngressEvent::TrackerRegistered {
            identity: TrackerIdentity::Persistent(reg_id),
            ..
        } = registration
        else {
            unreachable!()
        };
        assert_eq!(reg_id, structured);
    }

    #[test]
    fn profile_rename_and_switch_share_aliases_even_for_alias_shaped_input() {
        let mut aliases = RecordingAliases::default();
        let old = aliases.profile("private");
        let mut rename = Command::RenameProfile {
            user: true,
            old_name: "private".into(),
            new_name: old.clone().into(),
        };
        let mut switch = Command::SwitchUserProfile(old.clone().into());
        aliases.command(&mut rename);
        aliases.command(&mut switch);
        let Command::RenameProfile {
            old_name, new_name, ..
        } = rename
        else {
            unreachable!()
        };
        let Command::SwitchUserProfile(active) = switch else {
            unreachable!()
        };
        assert_eq!(aliases.profile("default"), "default");
        assert_eq!(&*old_name, old);
        assert_ne!(old_name, new_name);
        assert_eq!(active, new_name);
    }

    #[test]
    fn recording_drops_private_payloads_without_dropping_motion_edits() {
        let mut aliases = RecordingAliases::default();
        let mut registration = IngressEvent::TrackerRegistered {
            channel: LiveChannel {
                session: SessionId(NonZeroU64::MIN),
                channel: ChannelIndex(3),
            },
            identity: TrackerIdentity::Persistent("driver:private".parse().unwrap()),
            meta: TrackerHardwareMeta {
                manufacturer: Some("private".into()),
                custom_board: Some("private".into()),
                model: Some("private".into()),
                firmware: "v1.2.3-private".into(),
                intended_role: Some(Bone::Head),
                reliable_reference: true,
                ..Default::default()
            },
        };
        aliases.ingress(&mut registration);
        let bytes = bincode::encode_to_vec(&registration, bincode::config::standard()).unwrap();
        assert!(!bytes.windows(7).any(|text| text == b"private"));
        let IngressEvent::TrackerRegistered { meta, .. } = registration else {
            unreachable!()
        };
        assert_eq!(meta.intended_role, Some(Bone::Head));
        assert!(meta.reliable_reference);
        let mut edits = [
            Command::UpdateTracker(TrackerUpdate {
                tracker: TrackerKey {
                    slot: 3,
                    generation: NonZeroU64::MIN,
                },
                epoch: ProfileEpoch(4),
                bone: Some(Bone::Head),
                mounting: None,
                fixed: Some(true),
                name: Some("private".into()),
                bone_offset: Some([1., 2., 3.]),
            }),
            Command::StartBvhRecording {
                path: "/private/file.bvh".into(),
            },
            Command::SetVmcVrmJson {
                vrm_json: Some("private".into()),
                epoch: ProfileEpoch(4),
            },
            Command::SetKeybind {
                id: "private".into(),
                binding: "private".into(),
                delay_secs: 0.,
            },
            Command::RenameDongle {
                id: "private".into(),
                name: Some("private".into()),
            },
        ];
        for edit in &mut edits {
            aliases.command(edit);
        }
        let bytes = bincode::encode_to_vec(&edits, bincode::config::standard()).unwrap();
        assert!(!bytes.windows(7).any(|text| text == b"private"));
        let Command::UpdateTracker(update) = &edits[0] else {
            unreachable!()
        };
        assert_eq!(update.bone_offset, Some([1., 2., 3.]));
        assert_eq!(
            update.name.as_deref(),
            Some(aliases.label("private").as_str())
        );
    }
}
