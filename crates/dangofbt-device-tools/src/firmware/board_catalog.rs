//! Exact hardware identities and application filename hints from the bundled catalog.

use std::collections::BTreeMap;

use dangofbt_host_core::{DeviceActionError, FirmwareUpdateKind};
use serde::Deserialize;

use super::invalid;

mod filenames;
pub use filenames::bootloader_board;
#[cfg(any(feature = "slimenrf", feature = "uf2", feature = "opendfu"))]
mod matching;
#[cfg(test)]
mod tests;

const CATALOG: &str = include_str!("../../resources/board_catalog.yaml");
const XIAO: &str = "nRF52840-SeeedXiao-v1";
const PROMICRO: &str = "nRF52840-SlimeNRFTracker-ProMicro";

#[cfg(any(feature = "slimenrf", feature = "uf2", feature = "opendfu"))]
pub(super) fn dangofbt_filename(name: &str) -> bool {
    ["dangofbt-tracker-", "dangofbt-receiver-"]
        .iter()
        .any(|prefix| {
            name.get(..prefix.len())
                .is_some_and(|s| s.eq_ignore_ascii_case(prefix))
        })
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "lowercase")]
pub enum EsbOtaKind {
    Tracker,
    Receiver,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Repo {
    pub owner: String,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ApplicationSources {
    pub releases: Repo,
    pub tracker_ci: Repo,
    pub receiver_ci: Repo,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BootloaderSources {
    pub releases: Repo,
    pub ci: Repo,
}

#[derive(Clone, Debug, Deserialize)]
pub struct RemoteFirmware {
    pub application: ApplicationSources,
    pub bootloader: BootloaderSources,
}

#[derive(Clone, Debug, Deserialize)]
pub struct OpenDfuTarget {
    pub name: String,
    pub firmware: String,
    #[serde(default)]
    pub firmware_aliases: Vec<String>,
    pub hw_version: u32,
    pub app_version: u32,
    #[serde(deserialize_with = "sd_req")]
    pub sd_req: u32,
}

fn sd_req<'de, D: serde::Deserializer<'de>>(input: D) -> Result<u32, D::Error> {
    let value = String::deserialize(input)?;
    match value.strip_prefix("0x") {
        Some(hex) => u32::from_str_radix(hex, 16),
        None => value.parse(),
    }
    .map_err(serde::de::Error::custom)
}

#[cfg(feature = "opendfu")]
impl OpenDfuTarget {
    pub fn options(&self) -> dangofbt_firmware_image::secure_dfu::Options {
        dangofbt_firmware_image::secure_dfu::Options {
            hw_version: self.hw_version,
            app_version: self.app_version,
            sd_req: vec![self.sd_req],
            app_base: 0x1000,
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct BoardTarget {
    #[serde(skip)]
    pub board_id: Option<String>,
    pub uf2_application_id: Option<String>,
    #[serde(default, rename = "name")]
    pub board_target: String,
    pub esb_ota_kind: Option<EsbOtaKind>,
    pub bootloader_board: Option<String>,
    pub bootloader_mcu: Option<String>,
    pub firmware: Option<String>,
    #[serde(default)]
    pub firmware_aliases: Vec<String>,
}

impl BoardTarget {
    fn wired_only(&self) -> bool {
        self.board_id.as_deref() == Some(XIAO) && self.esb_ota_kind == Some(EsbOtaKind::Tracker)
    }

    pub fn accepts_bootloader_id(&self, id: &str) -> bool {
        self.bootloader_board.is_some()
            && (self.board_id.as_deref() == Some(id)
                || (self.board_id.as_deref() == Some(PROMICRO) && id == "nRF52840-nicenano"))
    }
}

#[derive(Deserialize)]
struct Preset {
    #[serde(flatten)]
    parent: BoardTarget,
    #[serde(default)]
    targets: Vec<BoardTarget>,
}

#[derive(Deserialize)]
struct CatalogFile {
    schema_version: u32,
    board_targets: BTreeMap<String, Preset>,
    legacy_targets: BTreeMap<String, BoardTarget>,
    application_targets: BTreeMap<String, BoardTarget>,
    opendfu_targets: Vec<OpenDfuTarget>,
    remote_firmware: RemoteFirmware,
}

#[derive(Clone, Debug)]
pub struct BoardCatalog {
    targets: Vec<BoardTarget>,
    manual: Vec<BoardTarget>,
    pub legacy_targets: BTreeMap<String, BoardTarget>,
    pub opendfu_targets: Vec<OpenDfuTarget>,
    pub remote_firmware: RemoteFirmware,
}

impl BoardCatalog {
    pub fn load() -> Result<Self, DeviceActionError> {
        Self::parse(CATALOG)
    }

    fn parse(text: &str) -> Result<Self, DeviceActionError> {
        // Only two legacy presets are referenced. Anchors must precede all uses,
        // so no alias can introduce a chain of further expansions.
        if text.len() > 64 * 1024 || text.matches('*').count() > 2 || text.matches('&').count() > 2
        {
            return Err(invalid("Board catalog exceeds size or alias limit"));
        }
        for line in text.lines().filter(|line| line.contains(['*', '&'])) {
            if !matches!(
                line,
                "  NICENANO: &nicenano_conversion"
                    | "  MOCHI: &mochi_preset"
                    | "  nRF52840-nicenano: *nicenano_conversion"
                    | "  mochi: *mochi_preset"
            ) {
                return Err(invalid("Unexpected board catalog anchor or alias"));
            }
        }
        let file: CatalogFile = serde_yaml::from_str::<serde_yaml::Value>(text)
            .and_then(serde_yaml::from_value)
            .map_err(|error| invalid(format!("Invalid board catalog: {error}")))?;
        if file.schema_version != 1 {
            return Err(invalid("Unsupported board catalog schema"));
        }
        let mut targets = Vec::new();
        let mut manual = Vec::new();
        for (
            id,
            Preset {
                mut parent,
                targets: children,
            },
        ) in file.board_targets
        {
            if id.is_empty()
                || id.len() > 256
                || children.len() > 64
                || parent.bootloader_board.is_some() != parent.bootloader_mcu.is_some()
                || !matches!(
                    parent.bootloader_mcu.as_deref(),
                    None | Some("nrf52840" | "nrf52833")
                )
            {
                return Err(invalid(format!("Invalid board preset: {id}")));
            }
            parent.board_id = Some(id);
            let manual_name = match parent.board_id.as_deref() {
                Some(XIAO) => Some("xiao_ble/nrf52840"),
                Some(PROMICRO) => Some("promicro_uf2/nrf52840/bao"),
                Some("nRF52840-SlimeNRFTracker-R3") => Some("slimenrf_r3/nrf52840/uf2"),
                _ => None,
            };
            if let Some(name) = manual_name {
                manual.push(BoardTarget {
                    board_target: name.into(),
                    esb_ota_kind: Some(EsbOtaKind::Tracker),
                    firmware: None,
                    firmware_aliases: Vec::new(),
                    board_id: parent.board_id.clone(),
                    uf2_application_id: None,
                    bootloader_board: parent.bootloader_board.clone(),
                    bootloader_mcu: parent.bootloader_mcu.clone(),
                });
            }
            if children.is_empty() {
                targets.push(parent);
            } else {
                for mut child in children {
                    child.board_id.clone_from(&parent.board_id);
                    child.bootloader_board.clone_from(&parent.bootloader_board);
                    child.bootloader_mcu.clone_from(&parent.bootloader_mcu);
                    if child.board_target == "xiao_ble/nrf52840-receiver" {
                        child.board_target = "xiao_ble/nrf52840".into();
                    }
                    targets.push(child);
                }
            }
        }
        for (name, target) in file.application_targets {
            if name != target.board_target {
                return Err(invalid(format!("Conflicting application target: {name}")));
            }
            targets.push(target);
        }
        Ok(Self {
            targets,
            manual,
            legacy_targets: file.legacy_targets,
            opendfu_targets: file.opendfu_targets,
            remote_firmware: file.remote_firmware,
        })
    }

    pub fn targets(&self) -> impl Iterator<Item = &BoardTarget> {
        self.targets.iter().chain(self.legacy_targets.values())
    }

    pub fn matching_board_targets(&self, filename: &str, kind: FirmwareUpdateKind) -> Vec<String> {
        let mut matches = Vec::new();
        let mut add = |name: &str| {
            if !name.is_empty() && !matches.iter().any(|existing| existing == name) {
                matches.push(name.to_owned());
            }
        };
        match kind {
            FirmwareUpdateKind::Application => {
                if let Some((stem, ext)) = filenames::artifact_parts(filename) {
                    for target in self.targets().filter(|t| t.matches_parts(stem, ext)) {
                        add(&target.board_target);
                    }
                    for target in &self.opendfu_targets {
                        if target.matches_parts(stem, ext) {
                            add(&target.name);
                        }
                    }
                }
            }
            FirmwareUpdateKind::Bootloader => {
                if let Some(board) = bootloader_board(filename) {
                    for target in self
                        .targets()
                        .filter(|t| t.bootloader_board.as_deref() == Some(board))
                    {
                        add(&target.board_target);
                        if let Some(id) = &target.board_id {
                            add(id);
                        }
                    }
                }
            }
        }
        matches
    }

    #[cfg(feature = "uf2")]
    pub(super) fn uf2_applications<'a>(
        &'a self,
        id: &'a str,
    ) -> impl Iterator<Item = &'a BoardTarget> {
        self.targets.iter().filter(move |target| {
            (target.board_id.as_deref() == Some(id)
                || target.uf2_application_id.as_deref() == Some(id))
                && (target.firmware.is_some() || !target.firmware_aliases.is_empty())
        })
    }

    pub fn by_board_id<'a>(&'a self, id: &str) -> impl Iterator<Item = &'a BoardTarget> {
        self.targets
            .iter()
            .filter(move |target| target.board_id.as_deref() == Some(id))
    }

    /// A historical selector may describe the same product but cannot authorize a new updater.
    pub fn by_esb(&self, board: &str, kind: EsbOtaKind) -> Option<&BoardTarget> {
        let board = match (board, kind) {
            ("xiao_ble/nrf52840-receiver", EsbOtaKind::Receiver) => "xiao_ble/nrf52840",
            _ => board,
        };
        let mut matches = self.targets.iter().filter(|target| {
            target.esb_ota_kind == Some(kind)
                && target.board_target == board
                && !target.wired_only()
                && !matches!(
                    target.board_id.as_deref(),
                    Some("etee-dongle-receiver" | "kawazu-tracker")
                )
        });
        let target = matches.next()?;
        matches.next().is_none().then_some(target)
    }

    /// Includes hardware identities with no safe automatic application choice.
    pub fn esb_identity(&self, board: &str, kind: EsbOtaKind) -> Option<&BoardTarget> {
        self.by_esb(board, kind).or_else(|| {
            self.manual
                .iter()
                .find(|target| target.board_target == board && target.esb_ota_kind == Some(kind))
        })
    }
}
