use super::{GyroMode, MAX_CHART_POINTS, MAX_YAML_BYTES, VqfReplaySession, VqfSettings};
use dangofbt_slimenrf_recording::{
    capture::{
        Gyro, Sample, SensorMetadata, TrackIdentity, format::Recorder, protocol::ParsedReport,
    },
    replay::{ReplayParams, presets},
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../dangofbt-slimenrf-recording/src/capture/fixtures/decimated_excerpt.csv")
}

fn replay(path: &Path) -> VqfReplaySession {
    let mut session = VqfReplaySession::open(path).unwrap();
    session.wait().unwrap();
    session
}

#[test]
fn csv_and_meta_replay_held_acceleration_and_missing_9d() {
    for path in [fixture(), fixture().with_extension("meta.txt")] {
        let mut session = replay(&path);
        let snapshot = session.snapshot();
        assert_eq!(snapshot.frames, 4);
        assert_eq!(snapshot.active_track, Some(0));
        assert_eq!(snapshot.effective_gyro_mode, Some(GyroMode::Bias));
        assert!(snapshot.effective_accel);
        assert!(!snapshot.has_9d);
        assert!(session.auto_ab().unwrap_err().contains("60 s"));
        let points = session.chart(500_000).unwrap();
        assert!(points[1].linear_accel_magnitude_g.is_some());
        assert!(points[2].linear_accel_magnitude_g.is_none());
        assert!(points.iter().all(|point| point.temperature_c.is_none()));
        assert!(session.chart(0).unwrap().is_empty());
        assert_eq!(session.chart(1).unwrap()[0].frame, 0);
        assert_eq!(session.chart(2).unwrap()[1].frame, 3);
        let interval = session.interval(0, 3).unwrap();
        let rate = interval.rate6_deg_min.unwrap();
        assert!(rate.is_finite());
        assert_eq!(session.interval(3, 0).unwrap().rate6_deg_min, Some(-rate));
        assert_eq!(interval.rate9_deg_min, None);
        assert_eq!(session.interval(2, 2).unwrap().rate6_deg_min, None);
        assert!(session.interval(0, 4).is_err());
        let mut settings = session.settings().clone();
        settings.mode_9d = true;
        session.set_settings(settings).unwrap();
        assert!(
            session
                .chart(4)
                .unwrap()
                .iter()
                .all(|p| p.euler_deg.is_none())
        );
    }
}

#[test]
fn preset_mapping_yaml_round_trip_and_atomic_invalid_updates() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("params.yaml");
    let mut session = replay(&fixture());
    let preset = presets::builtin_presets().remove(1);
    let settings = VqfSettings {
        preset,
        gyro_mode: GyroMode::None,
        accel: false,
        mag: false,
        use_mag: false,
        ..Default::default()
    };
    let json = serde_json::to_value(&settings).unwrap();
    assert_eq!(json["preset"]["params"].as_object().unwrap().len(), 25);
    assert_eq!(json["gyroMode"], "none");
    session
        .set_settings(serde_json::from_value(json).unwrap())
        .unwrap();
    session
        .merge_params(r#"{"tauAcc":2.5,"restBiasEstEnabled":false}"#)
        .unwrap();
    session.wait().unwrap();
    assert!(!session.snapshot().effective_accel);
    assert_eq!(session.snapshot().effective_gyro_mode, Some(GyroMode::None));
    let expected = session.settings().clone();
    assert_eq!(expected.preset.params.tau_acc, 2.5);
    assert!(!expected.preset.params.rest_bias_est_enabled);
    session.export_yaml(&path).unwrap();
    session.set_params(ReplayParams::default()).unwrap();
    session.import_yaml(&path).unwrap();
    session.wait().unwrap();
    let generation = session.snapshot().generation;
    for invalid in [
        "tauAcc: 0",
        "tauMag: 1\nrestMinT: -1",
        "unknown: true",
        "magCurrentTau: .nan",
    ] {
        assert!(session.merge_params(invalid).is_err());
    }
    let mut invalid = expected.clone();
    invalid.preset.params.mag_dip_th = f32::INFINITY;
    assert!(session.set_settings(invalid).is_err());
    fs::write(
        &path,
        format!("tauAcc: 3\n#{}", "x".repeat(MAX_YAML_BYTES as usize)),
    )
    .unwrap();
    assert!(session.import_yaml(&path).is_err());
    assert_eq!(session.settings(), &expected);
    assert_eq!(session.snapshot().generation, generation);
    assert!(session.chart(1).is_ok());
}

#[test]
fn csv_zip_reimport_preserves_frame_timing_and_drift() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("tracks.zip");
    let mut original = replay(&fixture());
    original.export_csv_zip(&path).unwrap();
    assert!(original.export_csv_zip(&path).is_err());
    original.wait_export().unwrap();
    let imported = replay(&path);
    let before = original.interval(0, 3).unwrap();
    let after = imported.interval(0, 3).unwrap();
    assert_eq!(after.duration_s, before.duration_s);
    assert_eq!(after.rate6_deg_min, before.rate6_deg_min);
    original
        .export_csv_zip(&dir.path().join("missing/tracks.zip"))
        .unwrap();
    assert!(original.wait_export().is_err());
    assert!(original.snapshot().export_error.is_some());
}

fn capture(path: &Path) {
    let mut recorder = Recorder::create(path, "bench").unwrap();
    for slot in 0..2 {
        let identity = TrackIdentity {
            receiver: "rx".into(),
            slot,
            rf_address: None,
        };
        recorder.register_track(identity.clone()).unwrap();
        let metadata = SensorMetadata {
            raw_tx_hz: Some(100.),
            accel_hz: Some(100.),
            mag_hz: Some(100.),
            ..Default::default()
        };
        recorder
            .record(&identity, &ParsedReport::Metadata { slot, metadata })
            .unwrap();
        let length = if slot == 0 { 7000 } else { 10 };
        for sequence in 0..length {
            let yaw = if (2000..2100).contains(&sequence) {
                90.
            } else {
                0.
            };
            let sample = Sample {
                sequence,
                gyro: Gyro::RatesDps([0., 0., yaw]),
                acceleration_g: [0., 0., 1.],
                acceleration_fresh: true,
                magnetic_gauss: [0., 0.4, 0.],
                new_mag: true,
                discontinuity: slot == 1 && sequence == 5,
                ..Default::default()
            };
            recorder
                .record(&identity, &ParsedReport::Sample { slot, sample })
                .unwrap();
        }
    }
    recorder.finish().unwrap();
}

#[test]
fn native_auto_ab_uses_original_frames_and_never_crosses_segments() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("turn.slimecap");
    capture(&path);
    let mut session = replay(&path);
    let snapshot = session.snapshot();
    assert_eq!(snapshot.tracks[1].slot, 1);
    assert!(snapshot.has_9d);
    let points = session.chart(500_000).unwrap();
    assert_eq!(points.len(), MAX_CHART_POINTS);
    assert_eq!(points[0].frame, 0);
    assert_eq!(points.last().unwrap().frame, 6999);
    assert!(points.windows(2).all(|pair| pair[0].frame < pair[1].frame));
    let drift = session.auto_ab().unwrap();
    assert!(drift.a < 2000 && drift.b >= 2100);
    assert!((drift.drift6_deg.unwrap() - 90.).abs() < 1.);
    assert!((drift.rate6_deg_min.unwrap() - 5400. / drift.duration_s).abs() < 2.);
    assert!(drift.rate9_deg_min.is_some());
    assert!(session.select_track(2).is_err());
    session.select_track(1).unwrap();
    assert!(session.chart(10).is_err());
    session.wait().unwrap();
    let interval = session.interval(0, 9).unwrap();
    assert!(!interval.continuous);
    assert_eq!(interval.rate6_deg_min, None);
    assert_eq!(interval.rate9_deg_min, None);
}

#[test]
fn rapid_edits_coalesce_and_discard_obsolete_work() {
    let mut session = replay(&fixture());
    session.merge_params("tauAcc: 4").unwrap();
    let previous = Arc::clone(&session.compute.as_ref().unwrap().1.control);
    for i in 5..100 {
        session
            .set_params(ReplayParams {
                tau_acc: i as f32,
                ..Default::default()
            })
            .unwrap();
    }
    assert!(Arc::ptr_eq(
        &previous,
        &session.compute.as_ref().unwrap().1.control
    ));
    assert!(session.interval(0, 3).is_err());
    session.wait().unwrap();
    assert_eq!(session.ready().unwrap().result.options.params.tau_acc, 99.);
}

#[test]
fn shutdown_joins_load_compute_and_zip_workers() {
    let opening = VqfReplaySession::open(&fixture()).unwrap();
    let loading = Arc::downgrade(&opening.load.as_ref().unwrap().control);
    opening.shutdown();
    assert!(loading.upgrade().is_none());
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("capture.zip");
    let mut session = replay(&fixture());
    session.merge_params("tauMag: 7").unwrap();
    session.export_csv_zip(&path).unwrap();
    let recording = Arc::downgrade(session.recording.as_ref().unwrap());
    let computing = Arc::downgrade(&session.compute.as_ref().unwrap().1.control);
    let exporting = Arc::downgrade(&session.export.as_ref().unwrap().control);
    drop(session);
    assert!(recording.upgrade().is_none());
    assert!(computing.upgrade().is_none());
    assert!(exporting.upgrade().is_none());
    if path.exists() {
        assert_eq!(replay(&path).snapshot().frames, 4);
    }
}

#[test]
fn load_errors_are_visible_without_a_chart() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = VqfReplaySession::open(&dir.path().join("missing.csv")).unwrap();
    let error = session.wait().unwrap_err();
    assert_eq!(session.snapshot().error, Some(error.as_str()));
    assert_eq!(session.chart(1).unwrap_err(), error);
}
