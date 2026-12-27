use super::*;

#[test]
fn arduino_ota_preserves_progress_and_reconnect_outcome() {
    assert_eq!(
        esp_progress(FirmwareTransferStage::Uploading { percent: 25 }, 4096),
        State::Transferring {
            percent: Some(25),
            bytes_written: 1024,
            total_bytes: Some(4096)
        }
    );
    assert_eq!(
        esp_progress(
            FirmwareTransferStage::Rebooting {
                detail: "waiting".into()
            },
            4096
        ),
        State::Activating
    );
    assert_eq!(
        esp_progress(
            FirmwareTransferStage::Failed {
                error: "no reconnect".into(),
                percent: Some(100)
            },
            4096
        ),
        State::Failed {
            reason: "no reconnect".into()
        }
    );
}

#[cfg(feature = "slimenrf")]
mod radio {
    use super::*;
    use crate::firmware::{FirmwareUpdateProvider, UnifiedFirmwareHub};
    use dangofbt_host_core::ProtocolFamily;
    use dangofbt_protocol::FirmwareInfo;

    fn receiver() -> esb_ota::EsbTarget {
        esb_ota::EsbTarget {
            serial: "radio".into(),
            tracker: None,
            info: FirmwareInfo {
                firmware_version: "1.2.3".into(),
                firmware_date: "2026-12-06".into(),
                build_time: "12:00:00".into(),
                firmware_size: 256,
                bootloader_type: 1,
                bootloader_version: Some([0, 11, 4]),
                ota_protocol_version: 1,
                board_target: "promicro_uf2/nrf52840".into(),
                flash_base: 0x1000,
            },
        }
    }

    fn image() -> Vec<u8> {
        let mut bytes = vec![0; 512];
        for (offset, word) in [
            (0, 0x0a32_4655u32),
            (4, 0x9e5d_5157),
            (8, 0x2000),
            (12, 0x1000),
            (16, 256),
            (24, 1),
            (28, 0xada5_2840),
            (508, 0x0ab1_6f30),
        ] {
            bytes[offset..offset + 4].copy_from_slice(&word.to_le_bytes());
        }
        bytes
    }

    fn hub() -> (UnifiedFirmwareHub, FirmwareCandidateSnapshot) {
        let hub = UnifiedFirmwareHub::new()
            .unwrap()
            .with_receivers(Arc::default());
        let mut inventory = hub.inventory.lock().unwrap();
        inventory.radio(hub.catalog(), receiver(), ProtocolFamily::SlimeNrfCustom);
        let candidates = inventory.snapshots();
        assert_eq!(
            candidates
                .iter()
                .map(|candidate| candidate.kind)
                .collect::<Vec<_>>(),
            [
                FirmwareUpdateKind::Application,
                FirmwareUpdateKind::Bootloader
            ]
        );
        drop(inventory);
        (hub, candidates[0].clone())
    }

    fn hold_dispatch(hub: &UnifiedFirmwareHub) -> mpsc::Receiver<Batch> {
        let (sender, queued) = mpsc::channel();
        let (ready, receiver) = mpsc::channel();
        let worker = thread::spawn(move || {
            for batch in queued {
                ready.send(batch).unwrap();
            }
        });
        hub.queue.lock().unwrap().worker = Some((sender, worker));
        receiver
    }

    #[test]
    fn discarding_a_staged_image_releases_it_without_dispatch() {
        let (hub, candidate) = hub();
        let key = hub
            .stage_image(&candidate, "explicit.uf2", image())
            .unwrap();
        assert!(hub.discard_image(&key));
        assert!(!hub.discard_image(&key));
        assert!(
            hub.enqueue(&DeviceOperationCoordinator::new(), &[(&candidate, &key)])
                .is_err()
        );
        assert!(hub.jobs().is_empty());
    }

    #[test]
    fn selection_rejection_is_atomic_and_cancellation_prevents_dispatch() {
        let (hub, candidate) = hub();
        let coordinator = DeviceOperationCoordinator::new();
        let pending = hold_dispatch(&hub);
        assert!(
            hub.stage_image(&candidate, "explicit.uf2", vec![0; 512])
                .is_err()
        );
        let key = hub
            .stage_image(&candidate, "explicit.uf2", image())
            .unwrap();
        assert!(!hub.has_active_jobs());
        let mut changed = candidate.clone();
        changed.current_version = None;
        assert_eq!(
            hub.start_firmware_update(&coordinator, &changed, &key),
            Err(DeviceActionError::TargetChanged)
        );
        assert!(
            hub.enqueue(&coordinator, &[(&candidate, &key), (&candidate, &key)])
                .is_err()
        );
        let id = hub
            .start_firmware_update(&coordinator, &candidate, &key)
            .unwrap();
        assert!(!hub.discard_image(&key));
        assert!(hub.has_active_jobs());
        hub.cancel_firmware_update(id).unwrap();
        pending.recv().unwrap().run();
        assert_eq!(hub.firmware_job(id), Ok(State::Cancelled));
        assert!(!hub.has_active_jobs());
        hub.shutdown();
        assert!(
            hub.stage_image(&candidate, "explicit.uf2", image())
                .is_err()
        );
    }

    #[test]
    fn disconnected_receiver_fails_job_and_releases_admission() {
        let (hub, candidate) = hub();
        let coordinator = DeviceOperationCoordinator::new();
        let key = hub
            .stage_image(&candidate, "explicit.uf2", image())
            .unwrap();
        let id = hub
            .start_firmware_update(&coordinator, &candidate, &key)
            .unwrap();
        let (sender, worker) = hub.queue.lock().unwrap().worker.take().unwrap();
        drop(sender);
        worker.join().unwrap();
        assert!(matches!(hub.firmware_job(id), Ok(State::Failed { .. })));
        assert!(!hub.has_active_jobs());
        let _guard = coordinator
            .try_acquire_receiver("radio", DeviceOperation::Pairing)
            .unwrap();
    }

    #[test]
    fn late_confirmation_requires_join_and_new_firmware_from_the_same_receiver() {
        let (hub, candidate) = hub();
        let coordinator = DeviceOperationCoordinator::new();
        let pending = hold_dispatch(&hub);
        let key = hub
            .stage_image(&candidate, "explicit.uf2", image())
            .unwrap();
        let id = hub
            .start_firmware_update(&coordinator, &candidate, &key)
            .unwrap();
        let batch = pending.recv().unwrap();
        let job = &batch.jobs[0];
        job.report(State::ActivationUnconfirmed);
        let mut fresh = receiver();
        fresh.info.firmware_version = "1.2.4".into();
        hub.queue.lock().unwrap().reconcile(id, &fresh);
        assert_eq!(hub.firmware_job(id), Ok(State::ActivationUnconfirmed));
        *job.control.phase.lock().unwrap() = Phase::Joined;
        assert!(!hub.has_active_jobs());
        let mut other = fresh.clone();
        other.serial = "another".into();
        for device in [receiver(), other] {
            hub.queue.lock().unwrap().reconcile(id, &device);
            assert_eq!(hub.firmware_job(id), Ok(State::ActivationUnconfirmed));
        }
        hub.queue.lock().unwrap().reconcile(id, &fresh);
        assert_eq!(hub.jobs()[0].state, State::Complete);
    }
}
