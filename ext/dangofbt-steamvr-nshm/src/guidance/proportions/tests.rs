use dangofbt_domain::SkeletonProportions;
use dangofbt_solver::{
    AutoBoneAppliedValues, AutoBoneBoneEstimate, AutoBoneReadiness, AutoBoneResult, BoneSupport,
    ResetLifecycle,
};

use super::super::tests::guided;
use super::*;

fn ready() -> (Measurement, CalibrationStatusSnapshot) {
    let mut s = guided();
    s.step_mounting_lifecycle = ResetLifecycle::Idle;
    let job = JobId(7.try_into().unwrap());
    let epoch = ProfileEpoch(4);
    let run = Measurement::AutoBone {
        job,
        epoch,
        preserve_user_height: false,
    };
    let ab = &mut s.autobone;
    ab.phase = AutoBonePhase::Ready;
    ab.job_id = Some(job);
    ab.epoch = Some(epoch);
    ab.readiness = AutoBoneReadiness {
        worker_available: true,
        has_head_position: true,
        has_head_rotation: true,
        has_torso: true,
        has_legs: true,
        ..Default::default()
    };
    let base = SkeletonProportions::DEFAULT;
    let applied = AutoBoneAppliedValues {
        neck: 0.11,
        upper_chest: 0.16,
        lower_chest: 0.14,
        upper_waist: 0.13,
        lower_waist: 0.12,
        hip: 0.15,
        hips_width: 0.27,
        upper_leg: 0.42,
        lower_leg: 0.41,
    };
    let estimate = |bone_key, previous_metres, estimated_metres, support| AutoBoneBoneEstimate {
        bone_key,
        previous_metres,
        estimated_metres,
        support,
    };
    ab.result = Some(AutoBoneResult {
        initial_proportions: base,
        proposed_proportions: applied.apply_to(base),
        applied_values: applied,
        updated_eye_height: Some(1.6848),
        height_estimation_fallback: false,
        estimates: [
            estimate("NECK", 0.10, applied.neck, BoneSupport::PriorGuided),
            estimate(
                "UPPER_CHEST",
                base.upper_chest,
                applied.upper_chest,
                BoneSupport::BandCoupled,
            ),
            estimate(
                "LOWER_CHEST",
                base.lower_chest,
                applied.lower_chest,
                BoneSupport::BandCoupled,
            ),
            estimate(
                "UPPER_WAIST",
                base.upper_waist,
                applied.upper_waist,
                BoneSupport::BandCoupled,
            ),
            estimate(
                "LOWER_WAIST",
                base.lower_waist,
                applied.lower_waist,
                BoneSupport::BandCoupled,
            ),
            estimate("HIP", base.hip, applied.hip, BoneSupport::BandCoupled),
            estimate(
                "HIPS_WIDTH",
                base.hips_width,
                applied.hips_width,
                BoneSupport::DataDriven,
            ),
            estimate(
                "UPPER_LEG",
                base.upper_leg,
                applied.upper_leg,
                BoneSupport::DataDriven,
            ),
            estimate("LOWER_LEG", 0.42, applied.lower_leg, BoneSupport::Clamped),
        ],
        ankle_slide_rms_before_m: 0.045,
        ankle_slide_rms_after_m: 0.011,
        ankle_slide_p90_after_m: 0.016,
        fk_slide_rms_before_m: 0.047,
        fk_slide_rms_after_m: 0.013,
        contact_uncertain: true,
        inlier_ratio_left: 0.96,
        inlier_ratio_right: 0.94,
        usable_frames: 680,
        total_frames: 710,
        spine_band_count: 3,
    });
    (run, s)
}

#[test]
fn review_pages_cover_warnings_comparisons_and_all_lengths_without_applying() {
    let (run, s) = ready();
    let first = run.panel(&s, "en").unwrap();
    assert!(first.prompt.detail.contains("4.7 cm → 1.3 cm"));
    assert!(first.prompt.detail.contains("ankle positions varied"));
    let mut page = 0;
    let mut details = String::new();
    loop {
        let panel = run.review(&s, "en", page).unwrap();
        assert!(panel.prompt.title.contains(&format!("{}/", page + 1)));
        assert_eq!(panel.offers(Action::Previous), page > 0);
        assert!(panel.offers(Action::AutoBoneApply));
        assert!(panel.offers(Action::AutoBoneDiscard));
        assert!(panel.offers(Action::Exit));
        details.push_str(&panel.prompt.detail);
        if !panel.offers(Action::Next) {
            break;
        }
        page += 1;
    }
    assert!(run.review(&s, "en", page + 1).is_none());
    for expected in [
        "168.5 cm",
        "typical proportions",
        "4.5 cm → 1.1 cm",
        "680 / 710",
        "Neck Length",
        "Upper Chest Length",
        "Lower Chest Length",
        "Upper Waist Length",
        "Lower Waist Length",
        "Hip Length",
        "Hips Width",
        "Upper Leg Length",
        "Lower Leg Length",
        "10.0 cm → 11.0 cm (+1.0 cm)",
        "42.0 cm → 41.0 cm (-1.0 cm)",
        "Based on typical proportions",
        "Estimated as a group",
        "Data-driven",
        "At a limit",
    ] {
        assert!(
            details.contains(expected),
            "{expected} missing from {details}"
        );
    }
    for action in [Action::Previous, Action::Next, Action::Exit] {
        assert!(run.command(&s, action).is_none());
    }
}

#[test]
fn apply_and_discard_target_the_preview_while_rerecord_requires_live_trackers() {
    let (run, mut s) = ready();
    assert!(run.review(&s, "en", 0).unwrap().offers(Action::Retry));
    assert!(matches!(
        run.command(&s, Action::Retry),
        Some(Command::AutoBone(AutoBoneCommand::StartRecording {
            epoch: ProfileEpoch(4),
            preserve_user_height: false
        }))
    ));
    s.autobone.readiness.has_legs = false;
    assert!(!run.review(&s, "en", 0).unwrap().offers(Action::Retry));
    assert!(run.command(&s, Action::Retry).is_none());
    assert!(
        matches!(run.command(&s, Action::AutoBoneApply), Some(Command::AutoBone(AutoBoneCommand::Apply { job, epoch: ProfileEpoch(4) })) if job.0.get() == 7)
    );
    assert!(
        matches!(run.command(&s, Action::AutoBoneDiscard), Some(Command::AutoBone(AutoBoneCommand::Cancel { job })) if job.0.get() == 7)
    );
    s.autobone.result = None;
    let missing = run.panel(&s, "en").unwrap();
    assert!(missing.offers(Action::Exit));
    assert!(!missing.offers(Action::AutoBoneApply));
    assert!(run.command(&s, Action::AutoBoneApply).is_none());
}

#[test]
fn stale_job_epoch_or_phase_cannot_change_the_profile_or_restart_recording() {
    let (run, mut s) = ready();
    let check = |s: &CalibrationStatusSnapshot| {
        assert!(run.review(s, "en", 0).is_none());
        for action in [
            Action::AutoBoneApply,
            Action::AutoBoneDiscard,
            Action::Retry,
        ] {
            assert!(run.command(s, action).is_none());
        }
    };
    s.autobone.epoch = Some(ProfileEpoch(5));
    check(&s);
    s.autobone.epoch = Some(ProfileEpoch(4));
    s.autobone.job_id = Some(JobId(8.try_into().unwrap()));
    check(&s);
    s.autobone.job_id = Some(JobId(7.try_into().unwrap()));
    s.autobone.phase = AutoBonePhase::Processing;
    check(&s);
}
