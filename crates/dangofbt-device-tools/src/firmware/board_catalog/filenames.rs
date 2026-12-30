use super::{BoardTarget, OpenDfuTarget};

fn digits(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_digit() || ('０'..='９').contains(&c))
}

fn peel_copy(stem: &str) -> Option<&str> {
    for (open, close) in [('(', ')'), ('[', ']'), ('（', '）')] {
        if let Some((prefix, number)) = stem.strip_suffix(close).and_then(|s| s.rsplit_once(open))
            && digits(number)
        {
            return Some(prefix.strip_suffix(' ').unwrap_or(prefix));
        }
    }
    let stem = stem
        .rsplit_once(' ')
        .filter(|(_, n)| digits(n))
        .map_or(stem, |(s, _)| s);
    let (prefix, word) = stem.rsplit_once(' ')?;
    (word.eq_ignore_ascii_case("copy") || matches!(word, "副本" | "拷贝"))
        .then(|| prefix.strip_suffix(" -").unwrap_or(prefix))
}

fn parts(name: &str) -> Option<(&str, Option<&str>)> {
    if name.len() > 512 || name.contains(['/', '\\', ':']) || name.chars().any(char::is_control) {
        return None;
    }
    let (mut stem, ext) = name
        .rsplit_once('.')
        .map_or((name, None), |(s, e)| (s, Some(e)));
    while let Some(shorter) = peel_copy(stem) {
        stem = shorter;
    }
    Some((stem, ext))
}

pub(super) fn artifact_parts(name: &str) -> Option<(&str, Option<&str>)> {
    let (stem, ext) = parts(name)?;
    let (name, stem, ext) = if ext.is_some_and(|ext| ext.eq_ignore_ascii_case("zip")) {
        let (base, suffix) = parts(stem)?;
        (stem, base, suffix)
    } else {
        (name, stem, ext)
    };
    if ext.is_some_and(|ext| {
        !["uf2", "hex", "bin"]
            .iter()
            .any(|e| ext.eq_ignore_ascii_case(e))
    }) {
        return Some((name, None));
    }
    Some((stem, ext))
}

fn release_version(version: &str) -> bool {
    if version.len() == 6 && version.bytes().all(|b| b.is_ascii_digit()) {
        return true;
    }
    let version = version.strip_prefix('v').unwrap_or(version);
    let mut segments = version.split(['+', '-']);
    let mut numbers = segments.next().unwrap_or_default().split('.');
    (0..3).all(|_| numbers.next().is_some_and(digits))
        && numbers.next().is_none()
        && segments.flat_map(|s| s.split('.')).all(|part| {
            digits(part)
                || part == "dirty"
                || part.strip_prefix('g').is_some_and(|hash| {
                    !hash.is_empty() && hash.bytes().all(|b| b.is_ascii_hexdigit())
                })
                || [
                    "alpha", "beta", "rc", "pre", "preview", "dev", "nightly", "build",
                ]
                .iter()
                .any(|prefix| {
                    part.strip_prefix(prefix)
                        .is_some_and(|n| n.is_empty() || digits(n))
                })
        })
}

fn matches_stem(alias: &str, stem: &str) -> bool {
    let Some(prefix) = stem.get(..alias.len()) else {
        return false;
    };
    prefix.eq_ignore_ascii_case(alias)
        && (prefix == stem
            || stem[alias.len()..]
                .strip_prefix(['-', '_'])
                .is_some_and(release_version))
}

impl OpenDfuTarget {
    #[cfg(any(feature = "slimenrf", feature = "opendfu"))]
    pub(in crate::firmware) fn matches_filename(&self, name: &str) -> bool {
        let Some((stem, Some(ext))) = parts(name) else {
            return false;
        };
        self.matches_parts(stem, Some(ext))
    }

    pub(super) fn matches_parts(&self, stem: &str, ext: Option<&str>) -> bool {
        std::iter::once(&self.firmware)
            .chain(&self.firmware_aliases)
            .any(|alias| {
                alias.rsplit_once('.').is_some_and(|(base, expected)| {
                    ext.is_none_or(|ext| expected.eq_ignore_ascii_case(ext))
                        && matches_stem(base, stem)
                })
            })
    }
}

impl BoardTarget {
    /// Filename hints never establish image purpose, family, or device compatibility.
    pub fn matches_filename(&self, name: &str) -> bool {
        let Some((stem, Some(ext))) = parts(name) else {
            return false;
        };
        self.matches_parts(stem, Some(ext))
    }

    pub(super) fn matches_parts(&self, stem: &str, ext: Option<&str>) -> bool {
        self.firmware
            .iter()
            .chain(&self.firmware_aliases)
            .any(|alias| {
                let (base, expected) = alias.rsplit_once('.').unwrap_or((alias, "uf2"));
                if ext.is_some_and(|ext| !expected.eq_ignore_ascii_case(ext)) {
                    return false;
                }
                if matches_stem(base, stem) {
                    return true;
                }
                let Some(base) = base.strip_suffix("_DataCollect_CDC") else {
                    return false;
                };
                let Some(split) = stem.len().checked_sub("_DataCollect_CDC".len()) else {
                    return false;
                };
                stem.get(split..)
                    .is_some_and(|tail| tail.eq_ignore_ascii_case("_DataCollect_CDC"))
                    && matches_stem(base, &stem[..split])
            })
    }
}

/// Recognizes only the self-updating no-SoftDevice UF2 artifact name.
pub fn bootloader_board(filename: &str) -> Option<&str> {
    let (stem, ext) = parts(filename)?;
    if !ext?.eq_ignore_ascii_case("uf2") {
        return None;
    }
    let (board, version) = stem
        .strip_prefix("update-")?
        .strip_suffix("_nosd")?
        .split_once("_bootloader-")?;
    let forbidden = [
        "nosd",
        "s132",
        "s140",
        "sense",
        "spi",
        "i2c",
        "tracker",
        "receiver",
        "datacollect",
        "cdc",
        "hid",
        "mcuboot",
        "update",
    ];
    if !board.as_bytes().first()?.is_ascii_alphanumeric()
        || !board
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        || !version.as_bytes().first()?.is_ascii_alphanumeric()
        || !version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'+'))
        || version.split(['.', '-', '+']).any(|part| {
            forbidden.iter().any(|word| part.eq_ignore_ascii_case(word))
                || (part.get(..3).is_some_and(|s| s.eq_ignore_ascii_case("nrf"))
                    && part.as_bytes().get(3).is_some_and(u8::is_ascii_digit))
        })
    {
        return None;
    }
    Some(board)
}

#[cfg(test)]
mod tests {
    use super::super::{
        BoardCatalog,
        FirmwareUpdateKind::{Application, Bootloader},
        PROMICRO,
    };

    #[test]
    fn application_artifacts_preserve_wiring_and_role() {
        let catalog = BoardCatalog::load().unwrap();
        for (name, target) in [
            (
                "SlimeNRF_ProMicro_StackedSmol_Tracker_SPI.uf2",
                "promicro_uf2/nrf52840/spi",
            ),
            (
                "SlimeNRF_ProMicro_StackedSmol_Tracker_SPI.zip",
                "promicro_uf2/nrf52840/spi",
            ),
            (
                "SlimeNRF_ProMicro_StackedSmol_Tracker_SPI",
                "promicro_uf2/nrf52840/spi",
            ),
            ("Styria_Mini_Tracker.uf2", "styria_mini_uf2/nrf52840/spi"),
            ("SlimeNRF_Styria_R1_Receiver.uf2", "styria_r1_uf2/nrf52840"),
            (
                "SlimeNRF_Styria_R1_Receiver-261223.uf2",
                "styria_r1_uf2/nrf52840",
            ),
            ("Mochi_Tracker.uf2", "mochi_uf2/nrf52833"),
        ] {
            assert_eq!(
                catalog.matching_board_targets(name, Application),
                [target],
                "{name}"
            );
        }
        for name in [
            "SlimeNRF_Styria_R1_Tracker.zip",
            "SlimeNRF_Styria_R1_Receiver-261223-Pro.uf2",
            "SlimeNRF_Styria_R1_Receiver.hex.zip",
            "update-slimenrf_promicro_bootloader-0.11.4_nosd.uf2",
        ] {
            assert!(
                catalog.matching_board_targets(name, Application).is_empty(),
                "{name}"
            );
        }
        assert!(
            !catalog
                .targets()
                .any(|t| t.matches_filename("Styria_Mini_Tracker.zip"))
        );
    }

    #[test]
    fn dangofbt_artifacts_keep_open_dfu_separate_from_radio_applications() {
        let catalog = BoardCatalog::load().unwrap();
        for filename in [
            "SlimeNRF_Holyiot_Dongle_Receiver.hex",
            "dangofbt-receiver-holyiot_21017.hex",
            "dangofbt-receiver-holyiot_21017-261230 (2).hex",
            "dangofbt-receiver-holyiot_21017.hex.zip",
        ] {
            assert_eq!(
                catalog.matching_board_targets(filename, Application),
                ["holyiot-21017"]
            );
        }
        for filename in [
            "dangofbt-tracker-promicro_spi.uf2",
            "dangofbt-tracker-promicro_spi-v1.2.3-beta.1.uf2",
            "dangofbt-tracker-promicro_spi-v1.2.3.zip",
            "dangofbt-tracker-promicro_spi",
        ] {
            assert_eq!(
                catalog.matching_board_targets(filename, Application),
                ["dangofbt_promicro_spi/nrf52840/uf2"]
            );
        }
        for filename in [
            "dangofbt-tracker-promicro_spi_i2c.uf2",
            "dangofbt-receiver-promicro_spi.uf2",
            "dangofbt-receiver-holyiot_21017.uf2",
            "dangofbt-tracker-holyiot_21017.hex",
            "dangofbt-receiver-sk_cheesecake_recv33.hex.zip",
        ] {
            assert!(
                catalog
                    .matching_board_targets(filename, Application)
                    .is_empty(),
                "{filename}"
            );
        }
    }

    #[test]
    fn downloaded_receiver_accepts_six_digit_release_only_with_image_extension() {
        let catalog = BoardCatalog::load().unwrap();
        let receiver = catalog
            .by_esb("styria_r1_uf2/nrf52840", super::super::EsbOtaKind::Receiver)
            .unwrap();
        assert!(receiver.matches_filename("SlimeNRF_Styria_R1_Receiver-261223.uf2"));
        for name in [
            "SlimeNRF_Styria_R1_Receiver-261223",
            "SlimeNRF_Styria_R1_Receiver-261223.zip",
            "SlimeNRF_Styria_R1_Receiver-26122.uf2",
            "SlimeNRF_Styria_R1_Receiver-2612234.uf2",
            "SlimeNRF_Styria_R1_Receiver-26122a.uf2",
        ] {
            assert!(!receiver.matches_filename(name), "{name}");
        }
    }

    #[test]
    fn promicro_bootloader_matches_exact_targets_and_ids_once() {
        let catalog = BoardCatalog::load().unwrap();
        let mut matched = catalog.matching_board_targets(
            "update-slimenrf_promicro_bootloader-0.11.4_nosd.uf2",
            Bootloader,
        );
        matched.sort();
        assert_eq!(
            matched,
            [
                "Convert nice!nano to SlimeNRF ProMicro",
                PROMICRO,
                "nRF52840-nicenano",
                "promicro_uf2/nrf52840",
                "promicro_uf2/nrf52840/601n1",
                "promicro_uf2/nrf52840/chrysalis",
                "promicro_uf2/nrf52840/default_i2c",
                "promicro_uf2/nrf52840/default_spi",
                "promicro_uf2/nrf52840/i2c",
                "promicro_uf2/nrf52840/lwkj_icm45v1",
                "promicro_uf2/nrf52840/smspi",
                "promicro_uf2/nrf52840/spi",
            ]
        );
        for name in [
            "SlimeNRF_ProMicro_StackedSmol_Tracker_SPI.uf2",
            "update-slimenrf_promicro_bootloader-0.11.4_nosd.zip",
            "update-slimenrf_promicro_bootloader-0.11.4_s140.uf2",
        ] {
            assert!(
                catalog.matching_board_targets(name, Bootloader).is_empty(),
                "{name}"
            );
        }
    }
}
