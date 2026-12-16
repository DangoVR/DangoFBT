use dangofbt_overlay::{Button, HeightPose, Menu, Metric, Motion, Prompt};

use super::*;

fn pixel(frame: &[u8], x: usize, y: usize) -> [u8; 4] {
    frame.as_chunks::<4>().0[y * WIDTH as usize + x]
}

#[test]
fn controller_feedback_clears_when_a_slot_is_reused() -> Result<(), String> {
    let panel = Panel {
        prompt: Prompt {
            title: "DangoFBT".into(),
            detail: "全身トラッキング".into(),
        },
        menu: Some(Menu {
            metrics: vec![Metric {
                label: "Batterie".into(),
                value: "74 %".into(),
            }],
        }),
        buttons: vec![Button {
            action: "start".into(),
            label: "Kalibrierung starten".into(),
        }],
        ..Panel::default()
    };
    let mut renderer = Renderer::new(0)?;
    let scene = renderer.prepare(&panel)?;
    let (_, [left, top, _, bottom]) = controls(&panel).next().unwrap();
    let x = left as usize + 28;
    let y = ((top + bottom) * 0.5) as usize;
    let pressed = Cursor {
        points: [Some([50, 60]), Some([1550, 60])],
        hover: Some(0),
        pressed: true,
        ..Cursor::default()
    };
    let frame = renderer.draw(&scene, 0, 0.5, pressed)?;
    let ink = [255, 249, 242, 255];
    assert_eq!(pixel(frame, x, y), ink);
    assert_eq!(pixel(frame, 50, 60), ink);
    assert_eq!(pixel(frame, 1550, 60), ink);
    let frame = renderer.draw(&scene, 0, 0.5, Cursor::default())?;
    assert_eq!(pixel(frame, 0, 0), [0; 4]);
    assert_eq!(pixel(frame, x, y), [54, 217, 217, 255]);
    let [r, g, b, a] = pixel(frame, 50, 60);
    assert!(r < g && g < b && b < 43 && (238..=241).contains(&a));
    Ok(())
}

#[test]
fn guide_animates_inside_its_column_and_returns_to_standing() -> Result<(), String> {
    let mut renderer = Renderer::new(0)?;
    let panel = Panel {
        motion: Some(Motion::Bend),
        ..Panel::default()
    };
    let scene = renderer.prepare(&panel)?;
    let standing = renderer.draw(&scene, 0, 0.0, Cursor::default())?.to_vec();
    let mut body_rows = standing
        .as_chunks::<{ WIDTH as usize * 4 }>()
        .0
        .iter()
        .enumerate()
        .filter_map(|(y, row)| {
            row[..GUIDE_RIGHT as usize * 4]
                .as_chunks::<4>()
                .0
                .iter()
                .any(|p| p[3] == 255)
                .then_some(y)
        });
    let top = body_rows.next().expect("missing guide");
    let height = body_rows.next_back().unwrap() + 1 - top;
    assert!((540..=620).contains(&height), "guide height {height}");
    assert!(
        standing
            .as_chunks::<4>()
            .0
            .iter()
            .any(|&[r, g, b, a]| a == 255 && b > r && r > g.saturating_add(30)),
        "missing purple paint on the articulated mesh"
    );
    let bent = renderer.draw(&scene, 1, 0.5, Cursor::default())?;
    let mut changed = 0;
    for (i, (a, b)) in standing
        .as_chunks::<4>()
        .0
        .iter()
        .zip(bent.as_chunks::<4>().0)
        .enumerate()
    {
        if a != b {
            assert!((12..GUIDE_RIGHT as usize).contains(&(i % WIDTH as usize)));
            assert!((10..FOOTER[1] as usize).contains(&(i / WIDTH as usize)));
            changed += 1;
        }
    }
    assert!(changed > 4000);
    let end = renderer.draw(&scene, 1, 1.0, Cursor::default())?;
    assert!(end == standing.as_slice());

    let menu = renderer.prepare(&Panel::default())?;
    assert!(renderer.guide.is_none());
    assert!(renderer.draw(&menu, 0, 0.0, Cursor::default())? != standing.as_slice());
    let resumed = renderer.prepare(&panel)?;
    assert!(renderer.draw(&resumed, 0, 0.0, Cursor::default())? == standing.as_slice());
    Ok(())
}

#[test]
fn height_illustrations_show_the_requested_pose() -> Result<(), String> {
    let mut renderer = Renderer::new(0)?;
    let mut previous = Vec::new();
    for pose in [
        HeightPose::TouchFloor,
        HeightPose::PointDown,
        HeightPose::StandTall,
        HeightPose::LookForward,
    ] {
        let scene = renderer.prepare(&Panel {
            motion: Some(Motion::Height(pose)),
            ..Panel::default()
        })?;
        let frame = renderer.draw(&scene, 0, 0.5, Cursor::default())?;
        let mut illustration = Vec::new();
        for row in frame.as_chunks::<{ WIDTH as usize * 4 }>().0 {
            illustration.extend_from_slice(&row[48 * 4..508 * 4]);
        }
        let painted = illustration
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] == 255)
            .count();
        assert!(painted > 1000, "{pose:?} has no visible illustration");
        assert!(
            previous != illustration,
            "{pose:?} still shows the previous image"
        );
        previous = illustration;
    }
    Ok(())
}

#[test]
fn right_to_left_cues_keep_terminal_punctuation_on_the_left() {
    let cr = Context::new(surface().unwrap()).unwrap();
    for cue in ["AutoBone جاهز.", "3 שניות."] {
        let layout = text::paragraph(&cr, cue, 1000.0, "en");
        let period = layout.index_to_pos((cue.len() - 1) as i32);
        assert!(period.x() < layout.index_to_pos(0).x(), "{cue}");
    }
}
