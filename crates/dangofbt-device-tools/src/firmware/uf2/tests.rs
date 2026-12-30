use super::*;
use dangofbt_firmware_image::image::Nrf52Chip;

const BOARD: &str = "nRF52840-SlimeNRFReceiver-eteeDongle";
const APP: u32 = 0xada5_2840;

fn fixture() -> (tempfile::TempDir, Uf2Volume) {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("INFO_UF2.TXT"),
        format!("UF2 Bootloader 0.11.4\r\nModel: etee\r\nBoard-ID: {BOARD}\r\n"),
    )
    .unwrap();
    let volume = Uf2Volume::inspect(Mount {
        path: dir.path().to_owned(),
        identity: "selected".into(),
    })
    .unwrap();
    (dir, volume)
}

fn block(family: u32, address: u32, index: u32, count: u32) -> [u8; 512] {
    let mut bytes = [0; 512];
    for (offset, value) in [
        (0, 0x0a32_4655),
        (4, 0x9e5d_5157),
        (8, 0x2000),
        (12, address),
        (16, 256),
        (20, index),
        (24, count),
        (28, family),
        (508, 0x0ab1_6f30),
    ] {
        bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
    bytes
}

fn updater(board: &str) -> Arc<[u8]> {
    let chip = Nrf52Chip::Nrf52840;
    let start = chip.bootloader_start();
    let mut code = block(0xd663_823c, start, 0, 3);
    code[32..36].copy_from_slice(&0x2004_0000u32.to_le_bytes());
    code[36..40].copy_from_slice(&(start + 9).to_le_bytes());
    let marker = format!("Board-ID: {board}\r\n");
    code[64..64 + marker.len()].copy_from_slice(marker.as_bytes());
    let mut cf2 = block(0xd663_823c, chip.cf2_config_start(), 1, 3);
    for (offset, value) in [
        0x1e9e_10f1,
        0x2022_7a79,
        4,
        100,
        204,
        chip.flash_bytes(),
        205,
        chip.ram_bytes(),
        208,
        0x1209_7693,
        209,
        APP,
    ]
    .into_iter()
    .enumerate()
    {
        cf2[32 + 4 * offset..36 + 4 * offset].copy_from_slice(&value.to_le_bytes());
    }
    let mut uicr = block(0xd663_823c, 0x1000_1000, 2, 3);
    uicr[52..56].copy_from_slice(&start.to_le_bytes());
    uicr[56..60].copy_from_slice(&chip.mbr_params_page().to_le_bytes());
    [code, cf2, uicr].concat().into()
}

#[test]
fn dangofbt_wired_names_require_the_physical_board_without_granting_an_updater() {
    use crate::firmware::{FirmwareMethod, UnifiedFirmwareHub};

    let hub = UnifiedFirmwareHub::new().unwrap();
    for target in hub.catalog().targets() {
        if let Some(id) = &target.uf2_application_id {
            let physical = hub.catalog().by_board_id(id).next().unwrap();
            assert_eq!(physical.mcu(), target.mcu(), "{id}");
            assert!(!target.accepts_bootloader_id(id));
        }
    }
    for method in [FirmwareMethod::Uf2Single, FirmwareMethod::Uf2Batch] {
        for (id, filename) in [
            (
                "nRF52840-SK-Cheesecake-P10",
                "dangofbt-tracker-sk_cheesecake_p10.uf2",
            ),
            (
                "nRF52833-sorakage-Cheesecake-R33",
                "dangofbt-receiver-sk_cheesecake_recv33-261230.uf2",
            ),
            (
                "nRF52840-SlimeNRFTracker-ProMicro",
                "dangofbt-tracker-promicro_default_spi.uf2",
            ),
            ("slimevr-receiver-p1", "dangofbt-receiver-butterfly_p1.uf2"),
        ] {
            hub.check_uf2_name(id, filename, method).unwrap();
            assert!(hub.check_uf2_name(BOARD, filename, method).is_err());
        }
        for filename in [
            "dangofbt-tracker-unknown.uf2",
            "dangofbt-receiver-holyiot_21017.uf2",
            "dangofbt-receiver-foxdongle.uf2",
        ] {
            assert!(hub.check_uf2_name(BOARD, filename, method).is_err());
        }
    }
}

#[test]
fn info_requires_one_unambiguous_nonempty_board_id() {
    assert_eq!(
        parse_board_id(b"Model: A\r\n board-id : X-Y \r\n"),
        Some("X-Y")
    );
    for bad in [
        b"Model: X".as_slice(),
        b"Board-ID: \n",
        b"Board-ID: X\nBoard-ID: Y",
        b"Board-ID: x\xff",
    ] {
        assert_eq!(parse_board_id(bad), None);
    }
}

#[test]
fn freezes_catalog_chip_purpose_and_embedded_bootloader_board() {
    use FirmwareUpdateKind::{Application, Bootloader};
    let (_dir, volume) = fixture();
    let catalog = BoardCatalog::load().unwrap();
    let app: Arc<[u8]> = block(APP, 0x1000, 0, 1).into();
    let image = prepare(&catalog, &volume, Application, app.clone()).unwrap();
    assert!(Arc::ptr_eq(&image.bytes, &app));
    assert!(prepare(&catalog, &volume, Bootloader, app).is_err());
    assert!(
        prepare(
            &catalog,
            &volume,
            Application,
            block(0x621e_937a, 0, 0, 1).into()
        )
        .is_err()
    );
    assert!(prepare(&catalog, &volume, Application, updater(BOARD)).is_err());
    assert!(prepare(&catalog, &volume, Bootloader, updater("nRF52840-other")).is_err());
    let bytes = updater(BOARD);
    let image = prepare(&catalog, &volume, Bootloader, bytes.clone()).unwrap();
    assert_eq!(bytes, image.bytes);
}

#[test]
fn rejects_remount_and_marker_change_before_creating_destination() {
    let (_dir, volume) = fixture();
    let write = |live: &str| {
        copy(
            &volume,
            "UPDATE.UF2",
            &block(APP, 0, 0, 1),
            &AtomicBool::new(false),
            &mut |_| {},
            || {
                Ok(vec![Mount {
                    identity: String::from(live),
                    path: volume.path().to_owned(),
                }])
            },
        )
    };
    assert_eq!(write("replacement"), Err(DeviceActionError::TargetChanged));
    fs::write(
        volume.path().join("INFO_UF2.TXT"),
        format!("Board-ID: {BOARD}\nModel: changed"),
    )
    .unwrap();
    assert_eq!(
        write(volume.identity()),
        Err(DeviceActionError::TargetChanged)
    );
    assert!(!volume.path().join("UPDATE.UF2").exists());
}

#[test]
fn reboot_validates_all_blocks_and_never_substitutes_or_overwrites() {
    let (_dir, volume) = fixture();
    let current = volume.path().join("CURRENT.UF2");
    let dest = volume.path().join("REBOOT.UF2");
    let mounts = || Ok(vec![volume.mount.clone()]);
    fs::write(volume.path().join("OTHER.UF2"), block(APP, 0, 0, 1)).unwrap();
    assert!(reboot(&volume, mounts).is_err());
    let mut bytes = block(0x1209_7693, 0, 0, 2).to_vec();
    fs::write(&current, &bytes).unwrap();
    assert!(reboot(&volume, mounts).is_err());
    assert!(!dest.exists());
    bytes.extend(block(0x1209_7693, 256, 1, 2));
    fs::write(&current, &bytes).unwrap();
    fs::remove_file(volume.path().join("INFO_UF2.TXT")).unwrap();
    let current_only = Uf2Volume::inspect(volume.mount.clone()).unwrap();
    assert_eq!(
        reboot(&current_only, mounts).unwrap(),
        FirmwareJobState::Complete
    );
    assert_eq!(fs::read(&current).unwrap(), bytes);
    assert_eq!(fs::read(&dest).unwrap(), bytes);
    assert!(reboot(&current_only, mounts).is_err());
}

struct Writer {
    stage: &'static str,
    accepted: usize,
    code: i32,
}
impl Writer {
    fn fail_at(&self, stage: &str) -> io::Result<()> {
        if self.stage == stage {
            Err(io::Error::from_raw_os_error(self.code))
        } else {
            Ok(())
        }
    }
}
impl Write for Writer {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.accepted > 0 {
            self.fail_at("write")?;
        }
        let len = buf.len().min(16);
        self.accepted += len;
        Ok(len)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.fail_at("flush")
    }
}

#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
#[test]
fn only_disappearance_after_the_last_byte_is_unconfirmed() {
    let codes = if cfg!(windows) { [433, 1167] } else { [19, 6] };
    for code in codes.into_iter().chain([5]) {
        for stage in ["write", "flush", "sync"] {
            for cancel_at_end in [false, true] {
                let mut writer = Writer {
                    stage,
                    accepted: 0,
                    code,
                };
                let cancel = AtomicBool::new(false);
                let mut cleaned = false;
                let outcome = transfer(
                    &mut writer,
                    &[0; 512],
                    &cancel,
                    &mut |_| cancel.store(cancel_at_end, Ordering::Relaxed),
                    || Ok(()),
                    |file| file.fail_at("sync"),
                    |_| {
                        cleaned = true;
                        Err(io::ErrorKind::PermissionDenied.into())
                    },
                );
                assert_eq!(cleaned, stage == "write");
                if stage == "write" || code == 5 {
                    assert_eq!(outcome, Err(transport(io::Error::from_raw_os_error(code))));
                } else {
                    assert_eq!(outcome, Ok(FirmwareJobState::Uf2CopyUnconfirmed));
                }
                assert_eq!(writer.accepted, if stage == "write" { 16 } else { 512 });
            }
        }
    }
}

#[test]
fn batch_skips_live_unselected_drives_and_deduplicates_at_capacity() {
    let (_dir, initial) = fixture();
    let image = prepare(
        &BoardCatalog::load().unwrap(),
        &initial,
        FirmwareUpdateKind::Application,
        block(APP, 0, 0, 1).into(),
    )
    .unwrap();
    let mut batch = Uf2BatchController::new(image);
    let mut volume = initial.clone();
    volume.mount.identity = "unselected".into();
    batch
        .begin(&initial, &[initial.clone(), volume.clone()])
        .unwrap();
    assert!(!batch.admit(&volume).unwrap());
    assert!(!batch.admit(&initial).unwrap());
    volume.mount.identity = "arrival".into();
    volume.board_id = "other".into();
    assert!(!batch.admit(&volume).unwrap());
    volume.board_id = BOARD.into();
    for n in 2..256 {
        volume.mount.identity = n.to_string();
        assert!(batch.admit(&volume).unwrap());
        assert!(!batch.admit(&volume).unwrap());
    }
    volume.mount.identity = "overflow".into();
    assert!(batch.admit(&volume).is_err());
    assert!(!batch.admit(&initial).unwrap());
}

#[test]
fn mid_copy_io_error_removes_partial_file_and_allows_retry() {
    let (_dir, volume) = fixture();
    let path = volume.path().join("UPDATE.UF2");
    let bytes = vec![1; 65536 + 512];
    let fail_next_mount = std::cell::Cell::new(false);
    let write = |fail| {
        copy(
            &volume,
            "UPDATE.UF2",
            &bytes,
            &AtomicBool::new(false),
            &mut |state| {
                if fail && state == progress(65536, bytes.len()) {
                    assert_eq!(fs::read(&path).unwrap(), &bytes[..65536]);
                    fail_next_mount.set(true);
                }
            },
            || {
                if fail_next_mount.replace(false) {
                    return Err(io::Error::other("mount enumeration failed"));
                }
                Ok(vec![volume.mount.clone()])
            },
        )
    };
    assert_eq!(
        write(true),
        Err(transport(io::Error::other("mount enumeration failed")))
    );
    assert!(!path.exists());
    assert_eq!(write(false), Ok(FirmwareJobState::Complete));
    assert_eq!(fs::read(path).unwrap(), bytes);
}

#[test]
fn cancelled_copy_allows_retry_and_final_progress_cannot_cancel_it() {
    let (_dir, volume) = fixture();
    let path = volume.path().join("UPDATE.UF2");
    let bytes = vec![1; 65536 + 512];
    let write = |stop_at| {
        let cancel = AtomicBool::new(false);
        copy(
            &volume,
            "UPDATE.UF2",
            &bytes,
            &cancel,
            &mut |state| {
                if state == progress(stop_at, bytes.len()) {
                    cancel.store(true, Ordering::Relaxed);
                }
            },
            || Ok(vec![volume.mount.clone()]),
        )
    };
    for stop_at in [0, 65536] {
        assert_eq!(write(stop_at), Ok(FirmwareJobState::Cancelled));
        assert!(!path.exists());
    }
    assert_eq!(write(bytes.len()), Ok(FirmwareJobState::Complete));
    assert!(write(0).is_err());
    assert_eq!(fs::read(path).unwrap(), bytes);
}

#[test]
fn cancelled_copy_preserves_replacement_volume_and_file() {
    for replace_volume in [true, false] {
        let (_dir, volume) = fixture();
        let path = volume.path().join("UPDATE.UF2");
        let cancel = AtomicBool::new(false);
        let result = copy(
            &volume,
            "UPDATE.UF2",
            &vec![1; 65536 + 512],
            &cancel,
            &mut |state| {
                if state == progress(65536, 65536 + 512) {
                    if !replace_volume {
                        fs::rename(&path, volume.path().join("OLD.UF2")).unwrap();
                        fs::write(&path, b"replacement").unwrap();
                    }
                    cancel.store(true, Ordering::Relaxed);
                }
            },
            || {
                let mut mount = volume.mount.clone();
                if replace_volume && cancel.load(Ordering::Relaxed) {
                    mount.identity = "replacement".into();
                }
                Ok(vec![mount])
            },
        );
        assert_eq!(result, Ok(FirmwareJobState::Cancelled));
        if replace_volume {
            assert_eq!(fs::read(path).unwrap(), vec![1; 65536]);
        } else {
            assert_eq!(fs::read(path).unwrap(), b"replacement");
        }
    }
}

#[test]
fn cancelled_copy_ignores_disappearance_but_reports_cleanup_errors() {
    for kind in [io::ErrorKind::NotFound, io::ErrorKind::PermissionDenied] {
        let (_dir, volume) = fixture();
        let cancel = AtomicBool::new(false);
        let result = copy(
            &volume,
            "UPDATE.UF2",
            &[1; 512],
            &cancel,
            &mut |_| cancel.store(true, Ordering::Relaxed),
            || {
                if cancel.load(Ordering::Relaxed) {
                    Err(kind.into())
                } else {
                    Ok(vec![volume.mount.clone()])
                }
            },
        );
        if kind == io::ErrorKind::NotFound {
            assert_eq!(result, Ok(FirmwareJobState::Cancelled));
        } else {
            assert!(matches!(result, Err(DeviceActionError::Transport { .. })));
        }
    }
}

#[test]
fn cancellation_stops_writing_before_the_next_chunk() {
    let cancel = AtomicBool::new(false);
    let mut bytes = Vec::new();
    let result = transfer(
        &mut bytes,
        &vec![1; 65537],
        &cancel,
        &mut |_| cancel.store(true, Ordering::Relaxed),
        || Ok(()),
        |_| Ok(()),
        |_| Ok(()),
    );
    assert_eq!(result, Ok(FirmwareJobState::Cancelled));
    assert_eq!(bytes.len(), 65536);
}
