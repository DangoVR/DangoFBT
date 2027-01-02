use std::process::Command;
use std::sync::LazyLock;
use std::time::Instant;

use openvr_overlay::{Hit, Ray};

use super::*;
use crate::runtime::{controls_changed, visible_panel};
use crate::{Button, HeightPose, Motion, Prompt, Update};

const TIMEOUT: Duration = Duration::from_secs(12);

pub(crate) fn mounted(panel: &Panel) -> PanelView {
    static SOURCE: LazyLock<String> = LazyLock::new(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/overlay-ui");
        assert!(
            Command::new("nsh")
                .args(["build", "ui", "--out"])
                .arg(&dir)
                .status()
                .unwrap()
                .success()
        );
        std::fs::read_to_string(dir.join("bundle.js")).unwrap()
    });
    let mut view = PanelView::new(SOURCE.clone(), &panel.locale, &[]).unwrap();
    view.update(panel).unwrap();
    let _ = view.guide.set(panel.motion, Some(0.0)).unwrap();
    view.surface.render().unwrap().unwrap();
    view
}

fn controls<const N: usize>(ids: [&str; N]) -> Vec<Button> {
    ids.map(|id| Button {
        action: id.into(),
        label: id.into(),
    })
    .into()
}

fn uv(x: u32, y: u32) -> [f32; 2] {
    [x as f32 / WIDTH as f32, y as f32 / HEIGHT as f32]
}

fn aim(point: [f32; 2], down: bool) -> Option<Ray> {
    Some(Ray {
        point: Some(point),
        down,
    })
}

pub(crate) fn click(view: &mut PanelView, panel: &Panel, point: [f32; 2]) -> Option<String> {
    for down in [false, true, true, false] {
        view.surface.point([None, aim(point, down)], false);
    }
    view.surface.render().unwrap();
    view.selection(panel)
}

#[test]
#[ignore = "requires the NSH CLI to build the panel"]
fn tracker_alerts_stay_below_the_guide_and_leave_the_pointer_free() {
    let mut panel = Panel {
        prompt: Prompt {
            title: "Low battery".into(),
            detail: "Left lower leg  #3 · 15%  +2".into(),
        },
        ..Panel::default()
    };
    let mut view = mounted(&panel);
    assert_eq!(view.surface.hit(uv(800, 450)), Hit::Drag);
    panel.surface = crate::Surface::Notification;
    view.update(&panel).unwrap();
    let pixels = view.surface.snapshot(TIMEOUT).unwrap();
    let mut left = WIDTH;
    let mut right = 0;
    let mut top = HEIGHT;
    let mut bottom = 0;
    for (i, pixel) in pixels.as_chunks::<4>().0.iter().enumerate() {
        if pixel[3] != 0 {
            let x = i as u32 % WIDTH;
            let y = i as u32 / WIDTH;
            left = left.min(x);
            right = right.max(x);
            top = top.min(y);
            bottom = bottom.max(y);
        }
    }
    assert!(left < right && right - left < WIDTH / 2);
    assert!((left + right).abs_diff(WIDTH) <= 2);
    assert!(top > HEIGHT / 2 && bottom < HEIGHT - 1);
    for y in [450, (top + bottom) / 2] {
        assert_eq!(view.surface.hit(uv(WIDTH / 2, y)), Hit::Empty);
    }
}

#[test]
#[ignore = "requires the NSH CLI to build the panel"]
fn calibration_results_release_held_controls_before_the_reset_countdown() {
    let mut panel = Panel {
        prompt: Prompt {
            title: "Calibration results".into(),
            detail: "Some trackers need another measurement".into(),
        },
        buttons: controls(["Retry", "FullReset", "Exit"]),
        tools: controls(["Details", "RetryUnapplied"]),
        ..Default::default()
    };
    let mut view = mounted(&panel);
    assert!(view.surface.render().unwrap().is_none());
    assert_eq!(view.surface.hit(uv(800, 340)), Hit::Drag);
    for point in [uv(260, 340), uv(800, 90), uv(800, 632)] {
        assert_ne!(view.surface.hit(point), Hit::Control);
    }
    for (button, (x, y)) in
        panel
            .controls()
            .zip([(310, 770), (800, 770), (1290, 770), (560, 90), (1040, 90)])
    {
        assert_eq!(
            click(&mut view, &panel, uv(x, y)).as_ref(),
            Some(&button.action)
        );
        assert!(view.selection(&panel).is_none());
    }
    let mid = uv(800, 770);
    view.surface.point([aim(mid, false), None], false);
    view.surface.point([aim(mid, true), None], false);
    let old = Update {
        attempt: 1,
        revision: 1,
        panel: panel.clone(),
    };
    panel.prompt = Prompt {
        title: "3".into(),
        detail: "Full reset".into(),
    };
    panel.buttons = controls(["Cancel"]);
    panel.tools.clear();
    let next = Update {
        attempt: 1,
        revision: 2,
        panel: panel.clone(),
    };
    assert!(controls_changed(&old, &next));
    view.surface.cancel_input();
    view.update(&panel).unwrap();
    view.surface.render().unwrap();
    view.surface.point([aim(uv(800, 770), false), None], false);
    view.surface.render().unwrap();
    assert!(view.selection(&panel).is_none());
    assert_eq!(view.surface.hit(uv(800, 450)), Hit::Drag);
    assert_eq!(click(&mut view, &panel, mid).as_deref(), Some("Cancel"));
}

#[test]
#[ignore = "requires the NSH CLI to build the panel"]
fn a_held_action_cannot_move_between_rows_or_hands_or_survive_tracking_loss() {
    let panel = Panel {
        buttons: controls(["Redo", "Reset", "Exit"]),
        tools: controls(["Back"]),
        ..Default::default()
    };
    let mut view = mounted(&panel);
    let reset = uv(800, 770);
    let back = uv(800, 90);
    for miss in [None, aim(back, false), aim(uv(300, 770), true)] {
        for ray in [aim(reset, false), aim(reset, true), miss, aim(reset, false)] {
            view.surface.point([ray, None], false);
        }
        view.surface.render().unwrap();
        assert!(view.selection(&panel).is_none());
    }
    for (left, right) in [(false, false), (true, false), (true, true), (false, false)] {
        view.surface
            .point([aim(reset, left), aim(back, right)], false);
        view.surface.render().unwrap();
    }
    assert_eq!(view.selection(&panel).as_deref(), Some("Reset"));
    assert!(view.selection(&panel).is_none());
}

#[test]
#[ignore = "requires the NSH CLI to build the panel"]
fn height_cue_and_input_hint_replace_each_other_without_hidden_actions() {
    let mut panel = Panel {
        prompt: Prompt {
            title: "Height".into(),
            detail: "Look forward".into(),
        },
        buttons: controls(["Retry", "Reset", "Exit"]),
        tools: controls(["Details", "Back", "Replay", "Pause"]),
        motion: Some(Motion::Height(HeightPose::LookForward)),
        input_hint: "Use the desktop".into(),
        ..Default::default()
    };
    let mut view = mounted(&panel);
    assert_eq!(view.surface.hit(uv(360, 370)), Hit::Empty);
    assert_eq!(view.surface.hit(uv(1010, 370)), Hit::Drag);
    for (button, x) in panel.tools.iter().zip([700, 940, 1180, 1420]) {
        assert_eq!(
            click(&mut view, &panel, uv(x, 90)).as_ref(),
            Some(&button.action)
        );
    }
    let illustration = |view: &mut PanelView| {
        view.surface
            .snapshot(TIMEOUT)
            .unwrap()
            .as_chunks::<6400>()
            .0
            .iter()
            .take(690)
            .flat_map(|row| &row[40 * 4..510 * 4])
            .copied()
            .collect::<Vec<_>>()
    };
    let first = illustration(&mut view);
    panel.motion = Some(Motion::Height(HeightPose::TouchFloor));
    view.update(&panel).unwrap();
    assert!(first != illustration(&mut view));
    view.update(&visible_panel(&panel, true)).unwrap();
    view.surface.render().unwrap();
    assert_ne!(view.surface.hit(uv(800, 770)), Hit::Control);
    assert_ne!(view.surface.hit(uv(940, 90)), Hit::Control);
    view.update(&panel).unwrap();
    view.surface.render().unwrap();
    assert_eq!(
        click(&mut view, &panel, uv(800, 770)).as_deref(),
        Some("Reset")
    );
}

#[test]
#[ignore = "requires the NSH CLI and a graphics adapter"]
fn gpu_guide_replays_in_the_left_column_and_recovers_from_suspend() {
    let panel = Panel {
        motion: Some(Motion::Bend),
        buttons: controls(["Back"]),
        ..Default::default()
    };
    let mut view = mounted(&panel);
    let standing = view.surface.snapshot(TIMEOUT).unwrap().to_vec();
    let mut rows = standing
        .as_chunks::<6400>()
        .0
        .iter()
        .enumerate()
        .filter_map(|(y, row)| {
            row[..530 * 4]
                .as_chunks::<4>()
                .0
                .iter()
                .any(|p| p[3] == 255)
                .then_some(y)
        });
    let top = rows.next().expect("missing body");
    let height = rows.next_back().unwrap() + 1 - top;
    assert!((540..=620).contains(&height), "guide height: {height}");
    for phase in [0.5, 1.0] {
        let _ = view.guide.set(panel.motion, Some(phase)).unwrap();
        let until = Instant::now() + TIMEOUT;
        loop {
            if let Some(frame) = view.surface.render().unwrap() {
                let mut changed = 0;
                for (i, (a, b)) in standing
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .zip(frame.as_chunks::<4>().0)
                    .enumerate()
                {
                    if a != b {
                        assert!((12..544).contains(&(i % 1600)) && i / 1600 < 722);
                        changed += 1;
                    }
                }
                if (phase == 0.5 && changed > 4000) || (phase == 1.0 && changed == 0) {
                    break;
                }
            }
            assert!(Instant::now() < until, "guide did not reach phase {phase}");
            std::thread::park_timeout(Duration::from_millis(10));
        }
    }
    view.surface.suspend();
    assert!(view.surface.snapshot(TIMEOUT).unwrap() == standing);

    let bend = view.guide.renderer_lifetime();
    assert!(bend.upgrade().is_some());
    view.update(&Panel {
        prompt: Prompt {
            title: "Ready".into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .unwrap();
    let first_cleared = view
        .surface
        .render()
        .unwrap()
        .expect("expected immediate frame for the text prompt");
    assert!(
        first_cleared.as_chunks::<6400>().0.iter().all(|row| {
            row[..200 * 4].as_chunks::<4>().0.iter().all(|p| p[3] == 0)
                && row[..530 * 4]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .all(|p| p[3] != 255)
        }),
        "guide leaked stale pixels on the first text frame"
    );
    assert!(bend.upgrade().is_none(), "text retained the 3D renderer");

    view.update(&panel).unwrap();
    let _ = view.guide.set(panel.motion, Some(0.5)).unwrap();
    let until = Instant::now() + TIMEOUT;
    loop {
        if let Some(frame) = view.surface.render().unwrap()
            && frame.as_chunks::<6400>().0.iter().any(|row| {
                row[..530 * 4]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|p| p[3] == 255)
            })
        {
            break;
        }
        assert!(Instant::now() < until, "guide did not resume Bend");
        std::thread::park_timeout(Duration::from_millis(10));
    }

    let resumed = view.guide.renderer_lifetime();
    assert!(resumed.upgrade().is_some());
    let height_panel = Panel {
        motion: Some(Motion::Height(HeightPose::TouchFloor)),
        buttons: controls(["Back"]),
        ..Default::default()
    };
    let mut fresh_height = mounted(&height_panel);
    let expected_height: Vec<u8> = fresh_height
        .surface
        .snapshot(TIMEOUT)
        .unwrap()
        .as_chunks::<6400>()
        .0
        .iter()
        .take(690)
        .flat_map(|row| &row[40 * 4..510 * 4])
        .copied()
        .collect();
    view.update(&height_panel).unwrap();
    let first_height: Vec<u8> = view
        .surface
        .render()
        .unwrap()
        .expect("expected immediate frame for Height transition")
        .as_chunks::<6400>()
        .0
        .iter()
        .take(690)
        .flat_map(|row| &row[40 * 4..510 * 4])
        .copied()
        .collect();
    assert_eq!(
        first_height, expected_height,
        "guide bled through the first Height illustration frame"
    );
    assert!(
        resumed.upgrade().is_none(),
        "Height retained the 3D renderer"
    );

    let next = Panel {
        motion: Some(Motion::Step),
        buttons: controls(["Back"]),
        ..Default::default()
    };
    let mut fresh_step = mounted(&next);
    let initial_step = fresh_step.surface.snapshot(TIMEOUT).unwrap().to_vec();
    fresh_step.guide.set(next.motion, Some(0.5)).unwrap();
    let expected_step: Vec<u8> = {
        let until = Instant::now() + TIMEOUT;
        loop {
            if let Some(frame) = fresh_step.surface.render().unwrap()
                && frame != initial_step.as_slice()
            {
                break frame
                    .as_chunks::<6400>()
                    .0
                    .iter()
                    .take(722)
                    .flat_map(|row| &row[12 * 4..544 * 4])
                    .copied()
                    .collect();
            }
            assert!(
                Instant::now() < until,
                "fresh Step guide did not reach phase 0.5"
            );
            std::thread::park_timeout(Duration::from_millis(10));
        }
    };
    view.update(&next).unwrap();
    let _ = view.guide.set(next.motion, Some(0.5)).unwrap();
    let until = Instant::now() + TIMEOUT;
    loop {
        if let Some(frame) = view.surface.render().unwrap() {
            let actual: Vec<u8> = frame
                .as_chunks::<6400>()
                .0
                .iter()
                .take(722)
                .flat_map(|row| &row[12 * 4..544 * 4])
                .copied()
                .collect();
            if actual == expected_step {
                break;
            }
        }
        assert!(
            Instant::now() < until,
            "guide did not render Step pose after motion resumed"
        );
        std::thread::park_timeout(Duration::from_millis(10));
    }
    assert_eq!(view.surface.hit(uv(360, 370)), Hit::Empty);
    assert_eq!(view.surface.hit(uv(1010, 370)), Hit::Drag);
    let step = view.guide.renderer_lifetime();
    view.update(&panel).unwrap();
    assert!(view.guide.set(panel.motion, Some(0.0)).unwrap());
    let until = Instant::now() + TIMEOUT;
    loop {
        if let Some(frame) = view.surface.render().unwrap()
            && frame == standing.as_slice()
        {
            break;
        }
        assert!(Instant::now() < until, "Step did not switch to Bend");
        std::thread::park_timeout(Duration::from_millis(10));
    }
    assert!(
        step.upgrade().is_some(),
        "adjacent motions remounted the guide"
    );
    assert_eq!(
        click(&mut view, &panel, uv(800, 770)).as_deref(),
        Some("Back")
    );
}
