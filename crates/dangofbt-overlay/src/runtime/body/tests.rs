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
    for surface in [Surface::Floating, Surface::Centered] {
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

#[test]
fn end_dots_remain_at_the_solved_joints_even_when_looking_along_the_bone() {
    let a = [600, 1200, -300];
    let b = [800, 900, -600];
    for eye in [Position::ORIGIN, Position::new(0.4, 1.5, 0.0)] {
        let q = segment([a, b], eye, BoneStyle::Physical, &mut None).unwrap();
        let game = segment([a, b], eye, BoneStyle::Game, &mut None).unwrap();
        assert_eq!(game.transform, q.transform);
        assert_eq!(game.width_m, q.width_m);
        assert_ne!(game.image.rgba, q.image.rgba);
        let inset = q.width_m * 0.5 * q.image.height as f32 / q.image.width as f32;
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
        let inset = q.width_m * 0.5 * q.image.height as f32 / q.image.width as f32;
        let axis =
            |i: usize| Direction::new(q.transform[0][i], q.transform[1][i], q.transform[2][i]);
        let end = axis(3) + axis(0).scale(q.width_m * 0.5 - inset);
        assert!((end.0[0] - mm as f32 * 0.001).abs() < 1e-5);
        q.image.width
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
    let (pixels, _) = scene.next().unwrap().image.rgba.as_chunks::<4>();
    assert!(scene.next().is_none());
    assert!(pixels.contains(&[255, 134, 201, 255]));
    assert!(pixels.contains(&[48, 170, 255, 255]));
}

#[test]
fn full_preview_shares_unchanged_bones_and_keeps_the_last_marker() {
    let mut frame = BodyFrame {
        segments: vec![[[0, 500, 0], [0, 200, 0]]; 23],
        game: vec![[[0, 500, 0], [0, 250, 0]]; 23],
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
    assert_eq!(scene.len(), 23 + 23 + 21 + 3);
    assert!(std::ptr::eq(scene.last().unwrap().image, &*artwork::MARK));

    frame.game[0] = frame.segments[0];
    assert_eq!(quads(&frame, head, &mut spans).count(), scene.len() - 1);
}

#[test]
fn crowded_scene_keeps_every_binding_and_measurement_in_room_space() {
    let frame = BodyFrame {
        segments: vec![[[0, 500, 0], [0, 200, 0]]; 23],
        game: vec![[[0, 500, 0], [0, 250, 0]]; 19],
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
    assert_eq!(scene.len(), 23 + 19 + 8 + 21 + 3);
    assert!(scene.len() <= world::MAX_LAYERS);
    let end = scene.len() - 3;
    for q in &scene[end - frame.bindings.len()..end] {
        for (row, expected) in q.transform.iter().zip([0.25, 0.5, -0.75]) {
            assert!((row[3] - expected).abs() < 1e-6);
        }
        assert!(std::ptr::eq(q.image, &*artwork::BINDING));
    }
    assert!(std::ptr::eq(scene[end].image, &*artwork::TARGET));
    assert!(std::ptr::eq(scene[end + 1].image, &*artwork::PROBE));
    assert!(std::ptr::eq(scene[end + 2].image, &*artwork::MARK));
}

// Intersect a pinhole eye ray with the exact matrices and RGBA textures submitted to OpenVR.
fn sample(q: &WorldQuad, eye: Position, ray: Direction) -> Option<[u8; 3]> {
    let axis = |i: usize| Direction::new(q.transform[0][i], q.transform[1][i], q.transform[2][i]);
    let to_center = axis(3) - (eye - Position::ORIGIN);
    let depth = to_center.dot(axis(2)) / ray.dot(axis(2));
    let local = ray.scale(depth) - to_center;
    let image = q.image;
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
    let scene: Vec<_> = quads(&frame, head, &mut spans).collect();
    let pixel = |eye_x, x: i32, y: i32| {
        let eye = Position::new(eye_x, 1.0, 0.0);
        let ray = Direction::new(x as f32, y as f32, -500.0);
        scene.iter().rev().find_map(|q| sample(q, eye, ray))
    };
    // 64 mm IPD and 500 px focal length: 64 px disparity at 0.5 m, 32 px at 1 m.
    for (eye, near, far) in [(-0.032, -18, 96), (0.032, -82, 64)] {
        assert_eq!(pixel(eye, near, 0), Some([255; 3]));
        let [r, g, b] = pixel(eye, far, 0).unwrap();
        assert!(r > g && g > b);
        assert_eq!(pixel(eye, -50, 0), None);
    }
    if let Some(path) = std::env::var_os("DANGOFBT_BODY_PREVIEW") {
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
