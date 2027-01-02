use super::*;

#[test]
fn body_expires_without_a_new_pose_and_never_covers_a_guide_or_dashboard() {
    let mut panel = Panel {
        surface: Surface::Idle,
        body: Some(BodyFrame::default()),
        ..Panel::default()
    };
    assert!(active(&panel, false, Duration::from_millis(249)).is_some());
    assert!(active(&panel, false, Duration::from_millis(251)).is_none());
    assert!(active(&panel, true, Duration::ZERO).is_none());
    for surface in [Surface::Floating, Surface::Centered, Surface::Notification] {
        panel.surface = surface;
        assert!(active(&panel, false, Duration::ZERO).is_none());
    }
}

#[test]
fn press_requires_release_on_the_selected_hand_after_activation_or_loss() {
    let mut body = Marker::default();
    let mut frame = BodyFrame {
        probe: Some([0, 100, 0]),
        target: Some([0, 105, 0]),
        sample: 42,
        ..BodyFrame::default()
    };
    let held = |_| Some(true);
    let released = |_| Some(false);
    assert_eq!(body.mark(&frame, held), None);
    assert_eq!(body.mark(&frame, released), None);
    frame.hand = 1;
    assert_eq!(body.mark(&frame, held), None);
    assert_eq!(body.mark(&frame, released), None);
    assert_eq!(body.mark(&frame, |_| None), None);
    assert_eq!(body.mark(&frame, held), None);
    assert_eq!(body.mark(&frame, released), None);
    frame.probe = None;
    assert_eq!(body.mark(&frame, |_| panic!("probe lost")), None);
    frame.probe = Some([0, 110, 0]);
    assert_eq!(body.mark(&frame, held), None);
    assert_eq!(body.mark(&frame, released), None);
    frame.sample += 1;
    let mark = body.mark(&frame, |hand| Some(hand == 1)).unwrap();
    assert_eq!(serde_json::to_string(&mark).unwrap(), r#"{"body_mark":43}"#);
    assert_eq!(body.mark(&frame, held), None);
    assert_eq!(body.mark(&frame, released), None);
    frame.target = None;
    assert_eq!(body.mark(&frame, held), None);
}

fn static_texture(image: QuadImage) -> &'static WorldTexture {
    match image {
        QuadImage::Static(tex) => tex,
        QuadImage::TapeLabel { .. } => panic!("expected static texture"),
    }
}

#[test]
fn tape_mode_emits_press_and_release_without_requiring_a_bone_target() {
    let mut marker = Marker::default();
    let mut frame = BodyFrame {
        hand: 1,
        probe: Some([0, 1000, 0]),
        target: None,
        tape_mode: true,
        sample: 10,
        ..BodyFrame::default()
    };
    let held = |_| Some(true);
    let released = |_| Some(false);
    // Must observe release first before arming press.
    assert_eq!(marker.mark(&frame, held), None);
    assert_eq!(marker.mark(&frame, released), None);
    frame.sample = 11;
    let press = marker.mark(&frame, held).unwrap();
    assert_eq!(
        serde_json::to_string(&press).unwrap(),
        r#"{"body_tape":11,"held":true}"#
    );
    // Holding continuously emits nothing extra.
    frame.sample = 12;
    assert_eq!(marker.mark(&frame, held), None);
    // Releasing emits the end event and re-arms for the next pull.
    frame.sample = 13;
    let release = marker.mark(&frame, released).unwrap();
    assert_eq!(
        serde_json::to_string(&release).unwrap(),
        r#"{"body_tape":13,"held":false}"#
    );
    frame.sample = 14;
    assert_eq!(
        marker.mark(&frame, held),
        Some(ClientEvent::BodyTape {
            body_tape: 14,
            held: true
        })
    );
}

#[test]
fn tape_renders_segment_anchor_and_midpoint_label_with_distinct_digits() {
    let frame = BodyFrame {
        tape_mode: true,
        tape: Some([[0, 1000, -500], [384, 1000, -500]]),
        tape_mm: Some(384),
        probe: Some([384, 1000, -500]),
        ..BodyFrame::default()
    };
    let head = [[1., 0., 0., 0.], [0., 1., 0., 1.], [0., 0., 1., 0.]];
    let mut spans = BoneSpans::default();
    let scene: Vec<_> = quads(&frame, head, &mut spans).collect();
    assert_eq!(scene.len(), 4);
    assert!(matches!(scene[2].image, QuadImage::TapeLabel { mm: 384 }));
    assert!((scene[2].transform[0][3] - 0.192).abs() < 1e-5);
    assert!((scene[2].transform[1][3] - 1.045).abs() < 1e-5);
    let visible: Vec<_> = visible_quads(&frame, &stereo_view(head), &mut spans).collect();
    assert_eq!(visible.len(), 3, "only the probe is outside both eyes");
    assert_eq!(visible[0].transform, scene[0].transform);
    assert!(matches!(visible[2].image, QuadImage::TapeLabel { mm: 384 }));

    let a = artwork::tape_label(384);
    let b = artwork::tape_label(1205);
    assert_eq!(a.width, artwork::TAPE_LABEL_WIDTH);
    assert_eq!(a.height, artwork::TAPE_LABEL_HEIGHT);
    assert_eq!(a.rgba.len(), (a.width * a.height * 4) as usize);
    assert_ne!(a.rgba, b.rgba);
}

#[test]
fn end_dots_remain_at_the_solved_joints_even_when_looking_along_the_bone() {
    let a = [600, 1200, -300];
    let b = [800, 900, -600];
    for eye in [Position::ORIGIN, Position::new(0.4, 1.5, 0.0)] {
        let q = segment([a, b], eye, BoneStyle::Physical, &mut None).unwrap();
        let game = segment([a, b], eye, BoneStyle::Game, &mut None).unwrap();
        assert_eq!(game.transform, q.transform);
        assert_eq!(game.width_m, q.width_m);
        let q_img = static_texture(q.image);
        let game_img = static_texture(game.image);
        assert_ne!(game_img.rgba, q_img.rgba);
        let inset = q.width_m * 0.5 * q_img.height as f32 / q_img.width as f32;
        let axis =
            |i: usize| Direction::new(q.transform[0][i], q.transform[1][i], q.transform[2][i]);
        assert!((axis(0).cross(axis(1)).dot(axis(2)) - 1.0).abs() < 1e-5);
        for (sign, expected) in [(-1.0, [0.6, 1.2, -0.3]), (1.0, [0.8, 0.9, -0.6])] {
            let point = axis(3) + axis(0).scale(sign * (q.width_m * 0.5 - inset));
            for (actual, expected) in point.0.into_iter().zip(expected) {
                assert!((actual - expected).abs() < 1e-5);
            }
        }
    }
    assert!(segment([a, a], Position::ORIGIN, BoneStyle::Physical, &mut None).is_none());
}

#[test]
fn bone_texture_bucket_uses_hysteresis_and_keeps_end_dots_exact() {
    let head = [[1., 0., 0., 0.], [0., 1., 0., 1.], [0., 0., 1., 0.]];
    let mut spans = BoneSpans::default();
    let width_for_mm = |spans: &mut BoneSpans, mm: i32| {
        let frame = BodyFrame {
            segments: vec![[[0, 0, 0], [mm, 0, 0]]],
            ..BodyFrame::default()
        };
        let q = quads(&frame, head, spans).next().unwrap();
        let q_img = static_texture(q.image);
        let inset = q.width_m * 0.5 * q_img.height as f32 / q_img.width as f32;
        let axis =
            |i: usize| Direction::new(q.transform[0][i], q.transform[1][i], q.transform[2][i]);
        let end = axis(3) + axis(0).scale(q.width_m * 0.5 - inset);
        assert!((end.0[0] - mm as f32 * 0.001).abs() < 1e-5);
        q_img.width
    };

    // Nominal 90 mm threshold sits between 80x16 (4 spans) and 112x16 (6 spans).
    assert_eq!(width_for_mm(&mut spans, 89), 80);
    assert_eq!(width_for_mm(&mut spans, 90), 80);
    assert_eq!(width_for_mm(&mut spans, 94), 80);
    assert_eq!(width_for_mm(&mut spans, 95), 112);
    assert_eq!(width_for_mm(&mut spans, 90), 112);
    assert_eq!(width_for_mm(&mut spans, 86), 112);
    assert_eq!(width_for_mm(&mut spans, 85), 80);

    spans.clear();
    assert_eq!(width_for_mm(&mut spans, 91), 112);
}

#[test]
fn coincident_segments_share_one_layer_and_keep_both_colors() {
    let line = [[0, 500, 0], [0, 200, 0]];
    let frame = BodyFrame {
        segments: vec![line],
        game: vec![line],
        ..BodyFrame::default()
    };
    let head = [[1., 0., 0., 0.], [0., 1., 0., 1.], [0., 0., 1., 0.]];
    let mut spans = BoneSpans::default();
    let mut scene = quads(&frame, head, &mut spans);
    let (pixels, _) = static_texture(scene.next().unwrap().image)
        .rgba
        .as_chunks::<4>();
    assert!(scene.next().is_none());
    assert!(pixels.contains(&[255, 134, 201, 255]));
    assert!(pixels.contains(&[48, 170, 255, 255]));
}

#[test]
fn full_preview_shares_unchanged_bones_and_keeps_the_mark() {
    let mut frame = BodyFrame {
        segments: vec![[[0, 500, 0], [0, 200, 0]]; 29],
        game: vec![[[0, 500, 0], [0, 250, 0]]; 29],
        measured: vec![[0; 3]; 21],
        target: Some([0, 500, 0]),
        probe: Some([0, 490, 0]),
        mark: Some([0, 480, 0]),
        ..BodyFrame::default()
    };
    let head = [[1., 0., 0., 0.], [0., 1., 0., 1.], [0., 0., 1., 0.]];
    let mut spans = BoneSpans::default();
    let scene: Vec<_> = quads(&frame, head, &mut spans)
        .take(world::MAX_LAYERS)
        .collect();
    assert_eq!(scene.len(), 29 + 29 + 21 + 3);
    assert!(std::ptr::eq(
        static_texture(scene[2].image),
        &*artwork::MARK
    ));

    frame.game[0] = frame.segments[0];
    assert_eq!(quads(&frame, head, &mut spans).count(), scene.len());
    spans.clear();
    assert_eq!(quads(&frame, head, &mut spans).count(), scene.len() - 1);
}

#[test]
fn crowded_scene_keeps_every_binding_and_measurement_in_room_space() {
    let mut frame = BodyFrame {
        segments: vec![[[0, 500, 0], [0, 200, 0]]; 29],
        game: vec![[[0, 500, 0], [0, 250, 0]]; 25],
        bindings: vec![[250, 500, -750]; 8],
        estimated: vec![[0; 3]; 10],
        measured: vec![[0; 3]; 11],
        target: Some([0, 500, 0]),
        probe: Some([0, 490, 0]),
        mark: Some([0, 480, 0]),
        ..BodyFrame::default()
    };
    let head = [[1., 0., 0., 0.], [0., 1., 0., 1.], [0., 0., 1., 0.]];
    let mut spans = BoneSpans::default();
    let scene: Vec<_> = quads(&frame, head, &mut spans).collect();
    assert_eq!(scene.len(), 29 + 25 + 8 + 21 + 3);
    assert!(scene.len() <= world::MAX_LAYERS);
    for q in &scene[3..3 + frame.bindings.len()] {
        for (row, expected) in q.transform.iter().zip([0.25, 0.5, -0.75]) {
            assert!((row[3] - expected).abs() < 1e-6);
        }
        assert!(std::ptr::eq(static_texture(q.image), &*artwork::BINDING));
    }
    assert!(std::ptr::eq(
        static_texture(scene[0].image),
        &*artwork::TARGET
    ));
    assert!(std::ptr::eq(
        static_texture(scene[1].image),
        &*artwork::PROBE
    ));
    assert!(std::ptr::eq(
        static_texture(scene[2].image),
        &*artwork::MARK
    ));

    frame.tape_mode = true;
    frame.target = None;
    frame.mark = None;
    frame.tape = Some([[0, 190, 0], frame.probe.unwrap()]);
    frame.tape_mm = Some(300);
    let tape: Vec<_> = quads(&frame, head, &mut spans).collect();
    assert_eq!(tape.len(), 29 + 25 + 8 + 21 + 4);
    assert!(tape.len() <= world::MAX_LAYERS);
    assert!(matches!(tape[2].image, QuadImage::TapeLabel { mm: 300 }));
    assert!(std::ptr::eq(
        static_texture(tape[3].image),
        &*artwork::PROBE
    ));
}

fn full_comparison() -> BodyFrame {
    let mut frame = BodyFrame {
        tape_mode: true,
        tape: Some([[-120, 950, -500], [120, 950, -500]]),
        tape_mm: Some(240),
        probe: Some([120, 950, -500]),
        ..BodyFrame::default()
    };
    for side in [-1, 1] {
        let hip = [100 * side, 920, 0];
        let knee = [320 * side, 540, -120];
        let ankle = [70 * side, 200, -340];
        let heel = [70 * side, 130, -300];
        let ball = [70 * side, 130, -470];
        let toe = [40 * side, 130, -525];
        frame.segments.extend([
            [hip, knee],
            [knee, ankle],
            [ankle, heel],
            [heel, ball],
            [ball, toe],
        ]);
        frame.bindings.extend([knee, ball]);
        frame.estimated.extend([hip, knee, ankle, ball]);
    }
    for i in 0..5 {
        let y = 1420 - i * 100;
        frame.segments.push([[0, y, 0], [0, y - 100, 0]]);
    }
    for side in [-1, 1] {
        let shoulder = [180 * side, 1420, 0];
        let elbow = [310 * side, 1180, -80];
        let wrist = [300 * side, 960, -270];
        frame.segments.extend([
            [shoulder, elbow],
            [elbow, wrist],
            [[0, 920, 0], [100 * side, 920, 0]],
        ]);
        frame.bindings.extend([elbow, wrist]);
        frame.measured.extend([shoulder, elbow]);
    }
    for side in [-1, 1] {
        frame.segments.push([[0, 1420, 0], [180 * side, 1420, 0]]);
        frame
            .segments
            .push([[70 * side, 200, -340], [70 * side, 130, -470]]);
    }
    frame.game = frame
        .segments
        .iter()
        .map(|s| s.map(|[x, y, z]| [x + x.signum() * 45, y - 20, z]))
        .collect();
    frame.segments.extend([
        [[0, 1420, 0], [0, 1540, 0]],
        [[-300, 960, -270], [-290, 920, -320]],
        [[300, 960, -270], [290, 920, -320]],
    ]);

    frame
}

#[test]
fn shared_overlay_limit_keeps_both_skeletons_bindings_and_tape_across_rounding_ties() {
    let mut frame = full_comparison();
    let head = [[1., 0., 0., 0.], [0., 1., 0., 1.6], [0., 0., 1., 0.]];
    let split = frame.game[0];
    for available in [54, 32] {
        let mut spans = BoneSpans::default();
        let mut limit = world::MAX_LAYERS;
        let mut denied = 0;
        let mut initial = Vec::new();
        for first in [split, frame.segments[0], split] {
            frame.game[0] = first;
            let scene: Vec<_> = quads(&frame, head, &mut spans).collect();
            let visible = world::fit_layers(&mut limit, &scene, initial.len(), |i| {
                if i == available {
                    denied += 1;
                    return 13;
                }
                0
            })
            .unwrap();
            assert_eq!(visible.len(), available);
            assert_eq!(denied, 1);
            assert!(matches!(visible[2].image, QuadImage::TapeLabel { mm: 240 }));
            for (point, quad) in frame.bindings.iter().zip(&visible[4..12]) {
                assert_eq!(quad.order, Order::Binding);
                assert_eq!(quad.transform.map(|row| row[3]), meters(*point).0);
            }
            for (i, pair) in visible[12..].as_chunks::<2>().0.iter().enumerate() {
                assert_eq!(
                    (pair[0].order, pair[1].order),
                    (Order::Physical, Order::Game)
                );
                for (q, [a, b]) in pair.iter().zip([frame.segments[i], frame.game[i]]) {
                    assert_eq!(
                        q.transform.map(|row| row[3]),
                        meters(a).lerp(meters(b), 0.5).0
                    );
                }
            }
            if initial.is_empty() {
                initial.extend_from_slice(visible);
            } else {
                for (before, after) in initial[14..].iter().zip(&visible[14..]) {
                    assert_eq!(before.transform, after.transform);
                    assert!(std::ptr::eq(
                        static_texture(before.image),
                        static_texture(after.image)
                    ));
                }
            }
        }
    }
}

#[test]
fn no_available_handles_and_other_creation_errors_still_fail_submission() {
    let segment = segment(
        [[0, 500, 0], [0, 200, 0]],
        Position::ORIGIN,
        BoneStyle::Physical,
        &mut None,
    )
    .unwrap();
    for (existing, error) in [(0, 13), (1, 12)] {
        let mut limit = world::MAX_LAYERS;
        assert!(world::fit_layers(&mut limit, &[segment; 2], existing, |_| error).is_err());
        assert_eq!(limit, world::MAX_LAYERS);
    }
}

// Intersect a pinhole eye ray with the exact matrices and RGBA textures submitted to OpenVR.
fn sample(q: &WorldQuad, eye: Position, ray: Direction) -> Option<[u8; 3]> {
    let axis = |i: usize| Direction::new(q.transform[0][i], q.transform[1][i], q.transform[2][i]);
    let to_center = axis(3) - (eye - Position::ORIGIN);
    let depth = to_center.dot(axis(2)) / ray.dot(axis(2));
    let local = ray.scale(depth) - to_center;
    let owned;
    let image = match q.image {
        QuadImage::Static(tex) => tex,
        QuadImage::TapeLabel { mm } => {
            owned = artwork::tape_label(mm);
            &owned
        }
    };
    let scale = image.width as f32 / q.width_m;
    let u = image.width as f32 * 0.5 + local.dot(axis(0)) * scale;
    let v = image.height as f32 * 0.5 - local.dot(axis(1)) * scale;
    if depth <= 0.0
        || !(0.0..image.width as f32).contains(&u)
        || !(0.0..image.height as f32).contains(&v)
    {
        return None;
    }
    let offset = (v as usize * image.width as usize + u as usize) * 4;
    let rgba = &image.rgba[offset..offset + 4];
    (rgba[3] >= 128).then(|| [rgba[0], rgba[1], rgba[2]])
}

fn stereo_view(head: Transform) -> RoomView {
    let eyes = [-0.032, 0.032].map(|x| [[1., 0., 0., x], [0., 1., 0., 0.], [0., 0., 1., 0.]]);
    // Match the 512 × 680 viewport and 500 px focal length used by stereo_pixels.
    RoomView::stereo(head, eyes, [[-0.512, 0.512, -0.68, 0.68]; 2])
}

fn stereo_pixels(
    scene: &mut [WorldQuad],
    head: Transform,
) -> impl Fn(f32, i32, i32) -> Option<[u8; 3]> + '_ {
    scene.sort_by_key(|q| q.order as u32);
    move |eye_x, x, y| {
        let eye = Position::new(head[0][3] + eye_x, head[1][3], head[2][3]);
        let ray = Direction::new(x as f32, y as f32, -500.0);
        scene.iter().rev().find_map(|q| sample(q, eye, ray))
    }
}

#[test]
fn turning_back_to_the_feet_recovers_visible_trackers_before_the_overlay_limit() {
    let mut frame = full_comparison();
    frame.tape = None;
    frame.tape_mm = None;
    frame.measured.push([0, 180, -360]);
    let head = [[1., 0., 0., 0.], [0., 1., 0., 0.18], [0., 0., 1., 0.28]];
    let away = [[-1., 0., 0., 0.], head[1], [0., 0., -1., 0.28]];
    let mut spans = BoneSpans::default();
    let mut all: Vec<_> = quads(&frame, head, &mut spans).collect();
    assert!(all.len() > 54);
    assert_eq!(
        visible_quads(&frame, &stereo_view(away), &mut spans).count(),
        0
    );
    let mut scene: Vec<_> = visible_quads(&frame, &stereo_view(head), &mut spans).collect();
    assert!(scene.len() < 54);
    if std::env::var_os("DANGOFBT_BODY_FEET_PREVIEW").is_some() {
        eprintln!("Foot view: {} of {} layers", scene.len(), all.len());
    }
    let pixel = stereo_pixels(&mut scene, head);
    let reference = stereo_pixels(&mut all, head);
    for eye in [-0.032, 0.032] {
        let center = if eye < 0.0 { 25 } else { -25 };
        assert_eq!(pixel(eye, center, 0), Some([49, 240, 130]));
        for x in (-256..256).step_by(13) {
            for y in (-340..340).step_by(13) {
                assert_eq!(pixel(eye, x, y), reference(eye, x, y), "{eye} at {x},{y}");
            }
        }
    }
    export_stereo("DANGOFBT_BODY_FEET_PREVIEW", pixel);
}

#[test]
fn limited_stereo_comparison_keeps_solid_and_dashed_shins_and_soles_visible() {
    let mut frame = full_comparison();
    frame.tape_mode = false;
    frame.tape = None;
    frame.tape_mm = None;
    frame.target = Some([-120, 950, -500]);
    frame.mark = Some([0, 950, -500]);
    let head = [[1., 0., 0., 0.], [0., 1., 0., 0.84], [0., 0., 1., 1.24]];
    let mut spans = BoneSpans::default();
    let mut scene: Vec<_> = visible_quads(&frame, &stereo_view(head), &mut spans).collect();
    let mut limit = world::MAX_LAYERS;
    let visible = world::fit_layers(&mut limit, &scene, 0, |i| if i == 54 { 13 } else { 0 })
        .unwrap()
        .len();
    assert_eq!(visible, 54);
    let pixel = stereo_pixels(&mut scene[..visible], head);
    export_stereo("DANGOFBT_BODY_COMPARISON_PREVIEW", &pixel);
    for eye in [-0.032, 0.032] {
        let project = |p| {
            let [x, y, z] = meters(p).0;
            let scale = 500.0 / (head[2][3] - z);
            [(x - eye) * scale, (y - head[1][3]) * scale]
        };
        for bone in [1, 3, 6, 8] {
            for (line, color, dashed) in [
                (frame.segments[bone], [48, 170, 255], false),
                (frame.game[bone], [255, 134, 201], true),
            ] {
                let [[x, y], [u, v]] = line.map(project);
                let (dx, dy) = (u - x, v - y);
                let steps = dx.abs().max(dy.abs()).round() as i32;
                let (sx, sy) = if dx.abs() > dy.abs() { (0, 1) } else { (1, 0) };
                let mut runs = 0;
                let mut lit = 0;
                let mut longest = 0;
                for step in 2..steps - 1 {
                    let t = step as f32 / steps as f32;
                    let px = (x + dx * t).round() as i32;
                    let py = (y + dy * t).round() as i32;
                    let hit = (-1..=1).any(|d| pixel(eye, px + d * sx, py + d * sy) == Some(color));
                    if hit {
                        lit += 1;
                        longest = longest.max(lit);
                    } else if lit != 0 {
                        runs += 1;
                        lit = 0;
                    }
                }
                runs += i32::from(lit != 0);
                assert!(
                    if dashed {
                        runs >= 2
                    } else {
                        longest >= steps / 2
                    },
                    "eye {eye}, bone {bone}, color {color:?}: {runs} runs, longest {longest}/{steps}"
                );
            }
        }
    }
}

#[test]
fn stereo_placement() {
    let frame = BodyFrame {
        segments: vec![
            [[0, 1750, -1500], [0, 1450, -1500]],
            [[0, 1450, -1500], [-240, 1450, -1500]],
            [[0, 1450, -1500], [240, 1450, -1500]],
            [[-240, 1450, -1500], [-350, 1100, -1250]],
            [[240, 1450, -1500], [350, 1100, -1250]],
            [[0, 1450, -1500], [0, 920, -1500]],
            [[0, 920, -1500], [-130, 510, -1450]],
            [[0, 920, -1500], [130, 510, -1450]],
            [[-130, 510, -1450], [-160, 80, -1480]],
            [[130, 510, -1450], [160, 80, -1480]],
        ],
        estimated: vec![[160, 1000, -1000]],
        measured: vec![[-120, 670, -1370]],
        target: Some([160, 1000, -1000]),
        probe: Some([-50, 1000, -500]),
        mark: Some([100, 950, -800]),
        ..BodyFrame::default()
    };
    let head = [[1., 0., 0., 0.], [0., 1., 0., 1.], [0., 0., 1., 0.]];
    let mut spans = BoneSpans::default();
    let mut scene: Vec<_> = visible_quads(&frame, &stereo_view(head), &mut spans).collect();
    let pixel = stereo_pixels(&mut scene, head);
    // 64 mm IPD and 500 px focal length: 64 px disparity at 0.5 m, 32 px at 1 m.
    for (eye, near, far) in [(-0.032, -18, 96), (0.032, -82, 64)] {
        assert_eq!(pixel(eye, near, 0), Some([255; 3]));
        let [r, g, b] = pixel(eye, far, 0).unwrap();
        assert!(r > g && g > b);
        assert_eq!(pixel(eye, -50, 0), None);
    }
    export_stereo("DANGOFBT_BODY_PREVIEW", pixel);
}

fn export_stereo(variable: &str, pixel: impl Fn(f32, i32, i32) -> Option<[u8; 3]>) {
    if let Some(path) = std::env::var_os(variable) {
        let mut image = tiny_skia::Pixmap::new(1024, 680).unwrap();
        for (i, out) in image
            .data_mut()
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .enumerate()
        {
            let eye = if i % 1024 < 512 { -0.032 } else { 0.032 };
            let rgb = pixel(eye, (i % 512) as i32 - 256, 340 - (i / 1024) as i32);
            out[..3].copy_from_slice(&rgb.unwrap_or([30, 42, 56]));
            out[3] = 255;
        }
        image.save_png(path).unwrap();
    }
}

#[test]
fn allow_with_panel_renders_markers_and_blocks_trigger_when_ray_hits_panel() {
    let mut panel = Panel {
        surface: Surface::Centered,
        body: Some(BodyFrame {
            sample: 99,
            hand: 1,
            probe: Some([100, 500, -100]),
            allow_with_panel: true,
            any_hand_trigger: true,
            ..BodyFrame::default()
        }),
        ..Panel::default()
    };
    assert!(active(&panel, false, Duration::from_millis(50)).is_some());
    assert!(active(&panel, true, Duration::from_millis(50)).is_none());
    panel.body.as_mut().unwrap().allow_with_panel = false;
    assert!(active(&panel, false, Duration::from_millis(50)).is_none());

    let frame = BodyFrame {
        sample: 99,
        hand: 1,
        probe: Some([100, 500, -100]),
        allow_with_panel: true,
        any_hand_trigger: true,
        ..BodyFrame::default()
    };
    let mut marker = Marker::default();
    // Aiming at the panel suppresses room-space trigger sampling on that hand.
    assert_eq!(
        marker.mark_with_hits(&frame, [false, true], |_| Some(false)),
        None
    );
    assert_eq!(
        marker.mark_with_hits(&frame, [false, true], |h| Some(h == 1)),
        None
    );
    // Once aimed away from the panel, release -> pull triggers cleanly on either hand.
    assert_eq!(
        marker.mark_with_hits(&frame, [false, false], |_| Some(false)),
        None
    );
    let (hand, event) = marker
        .mark_with_hits(&frame, [false, false], |h| Some(h == 0))
        .unwrap();
    assert_eq!(hand, 0);
    assert_eq!(event, ClientEvent::BodyMark { body_mark: 99 });
}
