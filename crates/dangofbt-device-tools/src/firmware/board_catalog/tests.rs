use super::{
    BoardCatalog, CATALOG,
    EsbOtaKind::{Receiver, Tracker},
    PROMICRO, XIAO, bootloader_board,
};

#[test]
fn every_catalog_id_and_application_alias_is_addressable() {
    let catalog = BoardCatalog::load().unwrap();
    let yaml: serde_yaml::Value = serde_yaml::from_str(CATALOG).unwrap();
    for (id, preset) in yaml["board_targets"].as_mapping().unwrap() {
        let id = id.as_str().unwrap();
        let mapped: Vec<_> = catalog.by_board_id(id).collect();
        assert_eq!(
            mapped.len(),
            preset["targets"].as_sequence().map_or(1, Vec::len),
            "{id}"
        );
        for target in mapped {
            assert_eq!(
                target.bootloader_board.as_deref(),
                preset["bootloader_board"].as_str(),
                "{id}"
            );
            assert_eq!(
                target.bootloader_mcu.as_deref(),
                preset["bootloader_mcu"].as_str(),
                "{id}"
            );
        }
    }
    for target in catalog.targets() {
        for alias in &target.firmware_aliases {
            let name = if alias.contains('.') {
                alias.clone()
            } else {
                format!("{alias}.uf2")
            };
            assert!(target.matches_filename(&name), "{name}");
            if !target.wired_only() {
                let role = target.esb_ota_kind.unwrap();
                let resolved = catalog.by_esb(&target.board_target, role).unwrap();
                assert!(resolved.matches_filename(&name), "{name}");
            }
        }
    }
    assert_eq!(catalog.legacy_targets["MOCHI"].board_id, None);
    assert!(catalog.by_board_id("NICENANO").next().is_none());
    assert!(
        catalog
            .by_board_id("nini_slimevr_uf2/nrf52833")
            .next()
            .is_none()
    );
    assert_eq!(catalog.opendfu_targets[0].name, "holyiot-21017");
    assert_eq!(catalog.opendfu_targets[0].sd_req, 0);
    assert_eq!(
        catalog.remote_firmware.application.receiver_ci.name,
        "SlimeVR-Tracker-nRF-Receiver"
    );
}

#[test]
fn runtime_identities_do_not_select_wiring_or_invent_bootloader_compatibility() {
    let catalog = BoardCatalog::load().unwrap();
    for (board, role, id) in [
        ("xiao_ble/nrf52840", Receiver, XIAO),
        ("xiao_ble/nrf52840-receiver", Receiver, XIAO),
        ("promicro_uf2/nrf52840", Receiver, PROMICRO),
        ("promicro_uf2/nrf52840/spi", Tracker, PROMICRO),
        ("foxdongleneo_uf2/nrf52840", Receiver, "FoxDongleNEO-v1"),
        (
            "etee_dongle_uf2/nrf52840",
            Receiver,
            "nRF52840-SlimeNRFReceiver-eteeDongle",
        ),
        ("kawazu_uf2/nrf52833", Tracker, "Kawazu"),
    ] {
        assert_eq!(
            catalog.by_esb(board, role).unwrap().board_id.as_deref(),
            Some(id)
        );
    }
    for (board, id) in [
        ("xiao_ble/nrf52840", XIAO),
        ("promicro_uf2/nrf52840/bao", PROMICRO),
        ("slimenrf_r3/nrf52840/uf2", "nRF52840-SlimeNRFTracker-R3"),
    ] {
        assert!(catalog.by_esb(board, Tracker).is_none());
        let identity = catalog.esb_identity(board, Tracker).unwrap();
        assert!(identity.firmware_aliases.is_empty());
        assert!(identity.accepts_bootloader_id(id));
        assert_eq!(
            identity.accepts_bootloader_id("nRF52840-nicenano"),
            id == PROMICRO
        );
    }
    assert!(
        catalog
            .esb_identity("promicro_uf2/nrf52840/spi", Receiver)
            .is_none()
    );
    assert!(
        catalog
            .by_esb("foxdongleneo_uf2/nrf52840", Tracker)
            .is_none()
    );
    assert!(catalog.by_board_id("FoxDongleNEO").next().is_none());
    assert!(
        catalog
            .by_board_id("etee-dongle-receiver")
            .next()
            .unwrap()
            .bootloader_board
            .is_none()
    );
}

#[test]
fn catalog_rejects_expansion_and_duplicate_ids() {
    assert!(BoardCatalog::parse(&" ".repeat(64 * 1024 + 1)).is_err());
    assert!(BoardCatalog::parse(&format!("{CATALOG}\nextra: &a [*a, *a]")).is_err());
    assert!(BoardCatalog::parse(&CATALOG.replace("  FoxSnack-v3:", "  FoxSnackLite-v2:")).is_err());
}

#[test]
fn names_preserve_role_board_profile_and_artifact_purpose() {
    let catalog = BoardCatalog::load().unwrap();
    let target = catalog
        .by_esb("foxdongleneo_uf2/nrf52840", Receiver)
        .unwrap();
    for suffix in [
        " (2)",
        "[2]",
        " - Copy",
        " - 副本",
        " - 拷贝 2",
        "（２）",
        " - Copy (2)",
        "-v1.2.3-beta.1",
    ] {
        assert!(
            target.matches_filename(&format!("SlimeNRF_FoxDongleNEO_Receiver{suffix}.uf2")),
            "{suffix}"
        );
    }
    for name in [
        "SlimeNRF_FoxDongleNEO_Receiver [SPI].uf2",
        "SlimeNRF_FoxDongleNEO_Receiver-1.2.3-Pro.uf2",
        "SlimeNRF_FoxDongleNEO_Receiver.hex",
        "SlimeNRF_FoxDongleNEO_Tracker.uf2",
    ] {
        assert!(!target.matches_filename(name));
    }
    assert_eq!(
        bootloader_board("update-foxdongleneo_nrf52840_bootloader-0.11.4-slimenrf_nosd (2).uf2"),
        Some("foxdongleneo_nrf52840")
    );
    for name in [
        "update-foo_bootloader-0.11.4-sense_nosd.uf2",
        "update-foo_bootloader-0.11.4_s140.uf2",
        "update-foo_bootloader-0.11.4_nosd.hex",
    ] {
        assert!(bootloader_board(name).is_none());
    }
}

#[cfg(any(feature = "slimenrf", feature = "uf2", feature = "opendfu"))]
#[test]
fn local_batches_require_matching_content_and_unique_destinations() {
    use dangofbt_host_core::FirmwareUpdateKind::{Application, Bootloader};
    fn application(family: u32) -> [u8; 512] {
        let mut block = [0; 512];
        for (offset, word) in [
            (0, 0x0a32_4655),
            (4, 0x9e5d_5157),
            (8, 0x2000),
            (12, 0x1000),
            (16, 256),
            (24, 1),
            (28, family),
            (32, 0x2000_8000),
            (36, 0x1041),
            (508, 0x0ab1_6f30),
        ] {
            block[offset..offset + 4].copy_from_slice(&word.to_le_bytes());
        }
        block
    }
    let mut catalog = BoardCatalog::load().unwrap();
    let fox = "SlimeNRF_FoxDongleNEO_Receiver - Copy (2).uf2";
    let mochi = "Mochi_Tracker [2].uf2";
    let large = application(0xada5_2840);
    let small = application(0x621e_937a);
    let files: &[(&str, &[u8])] = &[(fox, &large), (mochi, &small)];
    let matched = catalog.match_local_files(files, Application).unwrap();
    assert_eq!(matched[0].board_id.as_deref(), Some("FoxDongleNEO-v1"));
    assert_eq!(matched[1].board_id.as_deref(), Some("mochi"));
    assert!(catalog.match_local_files(&files[..1], Bootloader).is_err());
    for invalid in [small, application(0xd663_823c), [0; 512]] {
        assert!(
            catalog
                .match_local_files(&[(fox, &invalid)], Application)
                .is_err()
        );
    }
    assert!(
        catalog
            .match_local_files(
                &[
                    (fox, &large),
                    ("SlimeNRF_FoxDongleNEO_Receiver_DataCollect_CDC.uf2", &large)
                ],
                Application
            )
            .is_err()
    );
    assert!(
        catalog
            .match_local_files(&[("SlimeNRF_XIAO_Tracker.uf2", &large)], Application)
            .is_err()
    );
    catalog
        .targets
        .iter_mut()
        .find(|t| t.board_id.as_deref() == Some("FoxSnack-v3"))
        .unwrap()
        .firmware_aliases
        .push("SlimeNRF_FoxDongleNEO_Receiver.uf2".into());
    assert!(catalog.match_local_files(&files[..1], Application).is_err());
}
