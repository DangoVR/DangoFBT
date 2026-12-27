use dangofbt_firmware_image::image::{self, FirmwareImage, Nrf52Chip, Uf2ImagePurpose};
use dangofbt_host_core::{DeviceActionError, FirmwareUpdateKind};

use super::{BoardCatalog, BoardTarget, invalid};

impl BoardTarget {
    pub fn mcu(&self) -> Option<Nrf52Chip> {
        let configured = self.bootloader_mcu.as_deref();
        let reported = self.board_target.split('/').nth(1);
        match configured.or(reported)? {
            "nrf52840" => Some(Nrf52Chip::Nrf52840),
            "nrf52833" => Some(Nrf52Chip::Nrf52833),
            _ => None,
        }
    }

    /// Parses an explicitly selected application. The transport must still check
    /// the device's current bootloader, application base and board identity.
    pub fn parse_application(
        &self,
        name: &str,
        bytes: &[u8],
    ) -> Result<FirmwareImage, DeviceActionError> {
        let chip = self
            .mcu()
            .ok_or_else(|| invalid("Unknown application MCU"))?;
        let (_, extension) = name
            .rsplit_once('.')
            .ok_or_else(|| invalid("Missing firmware extension"))?;
        if extension.eq_ignore_ascii_case("uf2") {
            let metadata = image::validate_uf2_content(bytes, Uf2ImagePurpose::Application)
                .map_err(|err| invalid(err.to_string()))?;
            if metadata.actual_family_id != chip.application_family() {
                return Err(invalid("UF2 family does not match the board MCU"));
            }
        } else if !["hex", "ihex", "bin"]
            .iter()
            .any(|ext| extension.eq_ignore_ascii_case(ext))
        {
            return Err(invalid("Unsupported application file extension"));
        }
        let image = image::parse_image(name, bytes).map_err(|err| invalid(err.to_string()))?;
        // A 52833 HEX updater fits inside 52840 flash. Unlike UF2 it has no family tag.
        if image.base_address == Nrf52Chip::Nrf52833.bootloader_start()
            && image::parse_bootloader_image(name, bytes).is_ok()
        {
            return Err(invalid("Bootloader image supplied as an application"));
        }
        if image.base_address as usize + image.data.len() > chip.bootloader_start() as usize {
            return Err(invalid("Application extends into the bootloader region"));
        }
        Ok(image)
    }

    pub fn validate_application(&self, name: &str, bytes: &[u8]) -> Result<(), DeviceActionError> {
        self.parse_application(name, bytes).map(drop)
    }
}

impl BoardCatalog {
    /// Returns one application target per input, in input order. A conflict
    /// invalidates the entire batch, including earlier files.
    pub fn match_local_files(
        &self,
        files: &[(&str, &[u8])],
        kind: FirmwareUpdateKind,
    ) -> Result<Vec<&BoardTarget>, DeviceActionError> {
        if kind != FirmwareUpdateKind::Application {
            return Err(invalid("Select bootloader images manually for one device"));
        }
        if files.is_empty() || files.len() > self.targets.len() {
            return Err(invalid("Invalid application batch size"));
        }
        let mut result = Vec::with_capacity(files.len());
        for &(name, bytes) in files {
            let mut hints = self
                .targets()
                .filter(|target| target.matches_filename(name));
            let hint = hints
                .next()
                .ok_or_else(|| invalid(format!("No application target for {name}")))?;
            if hint.wired_only()
                || hints.any(|other| {
                    other.board_target != hint.board_target
                        || other.esb_ota_kind != hint.esb_ota_kind
                        || other.mcu() != hint.mcu()
                })
            {
                return Err(invalid(format!("Ambiguous application target for {name}")));
            }
            let target = hint
                .esb_ota_kind
                .and_then(|role| self.by_esb(&hint.board_target, role))
                .filter(|target| target.matches_filename(name))
                .ok_or_else(|| invalid(format!("No unique application target for {name}")))?;
            if result.contains(&target) {
                return Err(invalid(format!(
                    "Multiple files for {}",
                    target.board_target
                )));
            }
            target.validate_application(name, bytes)?;
            result.push(target);
        }
        Ok(result)
    }
}
