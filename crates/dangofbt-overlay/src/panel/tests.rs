use std::process::Command;
use std::sync::LazyLock;
use std::time::Instant;

use openvr_overlay::{Hit, Ray};

use super::*;
use crate::runtime::{controls_changed, visible_panel};
use crate::{Button, HeightPose, Menu, Metric, Motion, Prompt, Update};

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
    let mut view = PanelView::new(SOURCE.clone(), &panel.locale, None).unwrap();
    view.update(panel).unwrap();
    view.guide.set(panel.motion, 0.0).unwrap();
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
fn dashboard_rows_and_drag_area_follow_the_rendered_controls() {
    let mut panel = Panel {
        prompt: Prompt {
            title: "DangoFBT".into(),
            detail: "Tracking paused".into(),
        },
        menu: Some(Menu {
            metrics: vec![
                Metric {
                    label: "Niedrigster Akkuladestand".into(),
                    value: "Derzeit nicht verfügbar".into()
                };
                3
            ],
        }),
        buttons: controls(["Calibrate", "Resets", "Exit"]),
        tools: controls(["Devices", "Results", "Settings", "ToggleTracking"]),
        ..Default::default()
    };
    let mut view = mounted(&panel);
    assert!(view.surface.render().unwrap().is_none());
    assert_eq!(view.surface.hit(uv(800, 112)), Hit::Drag);
    for point in [uv(260, 340), uv(800, 550), uv(800, 632)] {
        assert_ne!(view.surface.hit(point), Hit::Control);
    }
    for (button, (x, y)) in panel.controls().zip([
        (310, 720),
        (800, 720),
        (1290, 720),
        (250, 550),
        (620, 550),
        (980, 550),
        (1350, 550),
    ]) {
        assert_eq!(
            click(&mut view, &panel, uv(x, y)).as_ref(),
            Some(&button.action)
        );
        assert!(view.selection(&panel).is_none());
    }
    let mid = uv(800, 720);
    view.surface.point([aim(mid, false), None], false);
    view.surface.point([aim(mid, true), None], false);
    let old = Update {
        attempt: 1,
        revision: 1,
        panel: panel.clone(),
    };
    panel.menu = None;
    panel.buttons = controls(["Confirm"]);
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
    assert_eq!(
        click(&mut view, &panel, uv(800, 770)).as_deref(),
        Some("Confirm")
    );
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
        tools: controls(["Details", "Back", "Replay", "Settings"]),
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
        view.guide.set(panel.motion, phase).unwrap();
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
    view.update(&Panel::default()).unwrap();
    assert!(view.surface.snapshot(TIMEOUT).unwrap() != standing);
}
