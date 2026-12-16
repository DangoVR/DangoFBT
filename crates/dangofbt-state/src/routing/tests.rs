use super::*;
use RoutingCell::{Off, On, Required, Unsupported};
use dangofbt_domain::BoneRegion;

#[test]
fn accepted_and_required_cells_match_the_bridge_bone_sets() {
    let profile = SettingsProfile::default();
    let matrix = profile.routing_matrix(0, false, false, false);
    assert_eq!(
        matrix.iter().filter(|row| row[0] != Unsupported).count(),
        12
    );
    assert_eq!(
        matrix.iter().filter(|row| row[1] != Unsupported).count(),
        18
    );
    assert_eq!(required_bones(Driver), &[]);
    assert_eq!(required_bones(VrChat).len(), 10);
    assert_eq!(required_bones(Vmc), Bone::ALL.as_slice());
    for bone in Bone::ALL {
        let row = matrix[bone.index()];
        assert_ne!(row[0], Required);
        assert_eq!(row[1] == Required, bone.region() == BoneRegion::Toes);
        assert_eq!(row[2], Required);
    }
    for bone in [LeftHand, RightHand, LeftShoulder, RightShoulder] {
        assert_eq!(matrix[bone.index()], [Off, Unsupported, Required]);
    }
    assert_eq!(matrix[Neck.index()], [Unsupported, Unsupported, Required]);
    assert_eq!(matrix[Hip.index()], [Off, Off, Required]);
}

#[test]
fn automatic_candidates_use_fine_body_parts_not_just_matching_bones() {
    let profile = SettingsProfile::default();
    let cases: &[(Bone, &[Bone])] = &[
        (UpperChest, &[UpperChest, Hip]),
        (LowerChest, &[UpperChest, Hip]),
        (LowerWaist, &[Hip]),
        (UpperWaist, &[Hip]),
        (Hip, &[Hip]),
        (LeftUpperArm, &[LeftUpperArm]),
        (LeftLowerArm, &[LeftUpperArm]),
        (RightUpperArm, &[RightUpperArm]),
        (RightLowerArm, &[RightUpperArm]),
        (LeftUpperLeg, &[LeftUpperLeg, LeftFoot]),
        (RightUpperLeg, &[RightUpperLeg, RightFoot]),
        (LeftLowerLeg, &[LeftFoot]),
        (LeftFoot, &[LeftFoot]),
        (RightLowerLeg, &[RightFoot]),
        (RightFoot, &[RightFoot]),
        (LeftHand, &[]),
        (RightHand, &[]),
        (LeftShoulder, &[]),
        (RightShoulder, &[]),
        (Head, &[]),
    ];
    for &(physical, expected) in cases {
        let routes = profile.effective_routes(1 << physical.index(), true, false, false);
        for bone in Bone::ALL {
            let bits = if expected.contains(&bone) {
                ROUTE_DRIVER
            } else {
                0
            };
            assert_eq!(routes[bone.index()], bits, "{physical:?} -> {bone:?}");
        }
    }
}

#[test]
fn automatic_priority_tracks_live_outputs_and_leaves_mandatory_outputs_independent() {
    let profile = SettingsProfile::default();
    let tracked = 1 << LowerChest.index();
    for driver in [false, true] {
        for osc in [false, true] {
            for vmc in [false, true] {
                let routes = profile.effective_routes(tracked, driver, osc, vmc);
                let matrix = profile.routing_matrix(tracked, driver, osc, vmc);
                for bone in Bone::ALL {
                    let mut expected = if vmc { ROUTE_VMC } else { 0 };
                    if matches!(bone, UpperChest | Hip) {
                        expected |= if driver {
                            ROUTE_DRIVER
                        } else if osc {
                            ROUTE_VRCHAT
                        } else {
                            0
                        };
                    }
                    if osc && bone.region() == BoneRegion::Toes {
                        expected |= ROUTE_VRCHAT;
                    }
                    assert_eq!(routes[bone.index()], expected, "{bone:?}");
                }
                assert_eq!(matrix[Hip.index()][0], if driver { On } else { Off });
                assert_eq!(
                    matrix[Hip.index()][1],
                    if !driver && osc { On } else { Off }
                );
                assert_eq!(matrix[Hip.index()][2], Required);
                assert_eq!(matrix[RightLittleToe.index()][1], Required);
            }
        }
    }
}

#[test]
fn manual_overlap_requires_a_shared_supported_bone_even_when_outputs_are_off() {
    let mut profile = SettingsProfile::from_json(
        r#"{
            "driverConfig":{"trackerOutput":false},
            "boneRoutingConfig":{"automatic":false,"manualRoutes":{
                "HEAD":["DRIVER","VRC_OSC"],"HIP":["DRIVER"],"LEFT_FOOT":["VRC_OSC"]
            }}
        }"#,
    )
    .unwrap();
    assert!(!profile.manual_tracker_overlap());
    assert!(profile.set_manual_routing(&[Hip], VrChat, true));
    assert!(profile.manual_tracker_overlap());
    assert_eq!(
        profile.effective_routes(0, true, true, true)[Hip.index()],
        ROUTE_VRCHAT | ROUTE_VMC
    );
    profile
        .set_ui_value_json("automaticRouting", "true")
        .unwrap();
    assert!(profile.manual_tracker_overlap());
    let tracked = 1 << Hip.index();
    assert_eq!(
        profile.routing_matrix(tracked, true, true, false)[Hip.index()],
        [Off, On, Required]
    );
    assert_eq!(
        profile.effective_routes(tracked, true, true, false)[Hip.index()],
        ROUTE_VRCHAT
    );
}

#[test]
fn manual_edits_keep_conflicting_outputs_and_skip_unsupported_or_required_cells() {
    let mut profile = SettingsProfile::default();
    profile
        .set_ui_value_json("automaticRouting", "false")
        .unwrap();
    assert!(!profile.set_manual_routing(&[Hip], Driver, false));
    assert!(!profile.set_manual_routing(&[Hip], Vmc, true));
    assert!(!profile.set_manual_routing(&[LeftHand, LeftBigToe], VrChat, true));
    assert_eq!(
        profile.field("boneRoutingConfig", "manualRoutes"),
        &Value::Null
    );

    assert!(profile.set_manual_routing(&[Hip, Neck, Hip], Driver, true));
    assert!(profile.set_manual_routing(&[Hip, LeftBigToe], VrChat, true));
    assert!(!profile.set_manual_routing(&[Hip], VrChat, true));
    assert_eq!(
        profile.manual_routes(),
        BTreeMap::from([(Hip, ROUTE_DRIVER | ROUTE_VRCHAT)])
    );
    assert_eq!(
        profile.routing_matrix(0, false, false, false)[Hip.index()],
        [On, On, Required]
    );
    assert_eq!(
        profile.effective_routes(0, false, true, false)[Hip.index()],
        ROUTE_VRCHAT
    );
    assert_eq!(
        profile.effective_routes(0, true, true, false)[Hip.index()],
        ROUTE_DRIVER | ROUTE_VRCHAT
    );

    assert!(profile.set_manual_routing(&[Hip], Driver, false));
    assert_eq!(profile.manual_routes()[&Hip], ROUTE_VRCHAT);
    assert!(profile.set_manual_routing(&[Hip], VrChat, false));
    assert!(!profile.set_manual_routing(&[Hip], VrChat, false));
    assert_eq!(
        profile
            .field("boneRoutingConfig", "manualRoutes")
            .as_object()
            .unwrap()
            .len(),
        0
    );
}

#[test]
fn mode_switches_preserve_manual_picks_and_only_hand_overrides_apply_in_automatic() {
    let mut profile = SettingsProfile::default();
    profile
        .set_ui_value_json("automaticRouting", "false")
        .unwrap();
    assert!(profile.set_manual_routing(&[LeftShoulder, LeftHand], Driver, true));
    profile
        .set_ui_value_json("automaticRouting", "true")
        .unwrap();
    assert!(!profile.set_manual_routing(&[LeftShoulder], Driver, false));
    assert!(!profile.set_manual_routing(&[RightHand], VrChat, true));
    assert!(profile.set_manual_routing(&[Hip, RightHand], Driver, true));
    let actual = profile.effective_routes(0, true, false, false);
    assert_eq!(actual[LeftShoulder.index()], 0);
    assert_eq!(actual[Hip.index()], 0);
    assert_eq!(actual[LeftHand.index()], ROUTE_DRIVER);
    assert_eq!(actual[RightHand.index()], ROUTE_DRIVER);
    let offline = profile.routing_matrix(0, false, false, false);
    assert_eq!(offline[LeftHand.index()], [On, Unsupported, Required]);
    assert_eq!(offline[LeftShoulder.index()], [Off, Unsupported, Required]);
    assert_eq!(
        profile.effective_routes(0, false, false, false),
        [0; BONE_COUNT]
    );
    assert!(profile.set_manual_routing(&[LeftHand], Driver, false));
    profile
        .set_ui_value_json("automaticRouting", "false")
        .unwrap();
    assert_eq!(
        profile.manual_routes(),
        BTreeMap::from([(LeftShoulder, ROUTE_DRIVER), (RightHand, ROUTE_DRIVER)])
    );
    assert_eq!(
        profile.effective_routes(0, true, false, false)[LeftShoulder.index()],
        ROUTE_DRIVER
    );
}

#[test]
fn profile_reads_and_writes_upstream_output_names_without_dropping_other_fields() {
    let mut profile = SettingsProfile::from_json(
        r#"{
        "driverConfig":{"enabled":false,"sendVelocity":true},
        "vmcConfig":{"enabled":true},
        "boneRoutingConfig":{"automatic":false,"manualRoutes":{
            "HIP":["VMC"],"HEAD":["DRIVER","VRC_OSC"],"FUTURE_BONE":["FUTURE_OUTPUT"]
        }}
    }"#,
    )
    .unwrap();
    assert!(!profile.automatic_routing());
    assert!(!profile.driver_enabled());
    assert!(profile.driver_send_velocity());
    assert!(profile.vmc_enabled());
    assert!(profile.set_manual_routing(&[Hip], Driver, true));
    assert!(profile.set_manual_routing(&[Hip], VrChat, true));
    let reloaded = SettingsProfile::from_json(&profile.to_json()).unwrap();
    let stored = reloaded
        .field("boneRoutingConfig", "manualRoutes")
        .as_object()
        .unwrap();
    assert_eq!(
        stored["HIP"],
        Value::Array(vec!["VMC".into(), "DRIVER".into(), "VRC_OSC".into()])
    );
    assert_eq!(
        stored["FUTURE_BONE"],
        Value::Array(vec!["FUTURE_OUTPUT".into()])
    );
    assert_eq!(
        reloaded.manual_routes()[&Hip],
        ROUTE_DRIVER | ROUTE_VRCHAT | ROUTE_VMC
    );
    assert_eq!(
        reloaded.effective_routes(0, true, true, true)[Head.index()],
        ROUTE_VMC
    );
    assert_eq!(
        reloaded.routing_matrix(0, true, true, true)[Head.index()],
        [Unsupported, Unsupported, Required]
    );
}
