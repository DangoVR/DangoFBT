use dangofbt_overlay::{Button, Panel};

pub(crate) const WIDTH: u32 = 1600;
pub(crate) const HEADROOM: u32 = 360;
pub(crate) const HEIGHT: u32 = 500 + HEADROOM;
pub(super) const GUIDE_RIGHT: f32 = 544.0;
pub(super) const TEXT_LEFT: f32 = GUIDE_RIGHT + 52.0;
pub(super) const TEXT_WIDTH: f32 = WIDTH as f32 - TEXT_LEFT - 64.0;
pub(super) const FOOTER: [f32; 4] = [84.0, 722.0, 1516.0, 824.0];
pub(super) const TOOL_BOTTOM: f32 = 142.0;

/// Drawing and picking use the same top-left texture coordinates.
pub(super) fn controls(panel: &Panel) -> impl Iterator<Item = (&Button, [f32; 4])> {
    let [left, _, right, _] = FOOTER;
    let (actions, tools, tool_gap, max_width) = if panel.menu.is_some() {
        (
            [left, 654.0, right, 798.0],
            [left, 488.0, right, 612.0],
            28.0,
            700.0,
        )
    } else if panel.motion.is_some() {
        (
            FOOTER,
            [TEXT_LEFT, 40.0, TEXT_LEFT + TEXT_WIDTH, TOOL_BOTTOM],
            20.0,
            456.0,
        )
    } else {
        (FOOTER, [left, 40.0, right, TOOL_BOTTOM], 20.0, 456.0)
    };
    let row = |[start, y, end_x, end]: [f32; 4], count: usize, gap: f32| {
        let span = end_x - start;
        let stride = ((span + gap) / count.max(1) as f32).min(max_width + gap);
        let first = start + (span + gap - stride * count as f32) * 0.5;
        (0..count).map(move |index| {
            let x = first + stride * index as f32;
            [x, y, x + stride - gap, end]
        })
    };
    let buttons = row(actions, panel.buttons.len(), 32.0);
    let tools = row(tools, panel.tools.len(), tool_gap);
    panel.controls().zip(buttons.chain(tools))
}

pub(super) use openvr_overlay::Cursor;
use openvr_overlay::{Hit, Pointer, Ray};

fn button_at(panel: &Panel, [x, y]: [f32; 2]) -> Option<(usize, &str)> {
    controls(panel)
        .enumerate()
        .find_map(|(index, (button, [left, top, right, bottom]))| {
            ((left..right).contains(&x) && (top..bottom).contains(&y))
                .then_some((index, button.action.as_str()))
        })
}

pub(super) fn sample(
    pointer: &mut Pointer,
    rays: [Option<Ray>; 2],
    panel: &Panel,
) -> (Cursor, Option<usize>) {
    pointer.sample(rays, [WIDTH, HEIGHT], |point| button_at(panel, point))
}

pub(super) fn hit(panel: &Panel, [u, v]: [f32; 2]) -> Hit {
    let [x, y] = [u * WIDTH as f32, v * HEIGHT as f32];
    if button_at(panel, [x, y]).is_some() {
        return Hit::Control;
    }
    let left = if panel.motion.is_some() {
        TEXT_LEFT
    } else {
        320.0
    };
    let band = if panel.menu.is_some() {
        30.0..234.0
    } else if panel.motion.is_some() || !panel.tools.is_empty() {
        TOOL_BOTTOM + 32.0..510.0
    } else {
        HEADROOM as f32..640.0
    };
    if (left..1280.0).contains(&x) && band.contains(&y) {
        Hit::Drag
    } else {
        Hit::Empty
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use dangofbt_overlay::{Menu, Motion};

    fn button(action: &str) -> Button {
        Button {
            action: action.into(),
            label: String::new(),
        }
    }

    #[test]
    fn dragging_does_not_cover_button_targets_or_the_motion() {
        let mut panel = panel();
        let hit_at = |p: &Panel, x, y| hit(p, [x / WIDTH as f32, y / HEIGHT as f32]);
        assert_eq!(hit_at(&panel, 800.0, 370.0), Hit::Drag);
        assert_eq!(hit_at(&panel, 800.0, 770.0), Hit::Control);
        panel.motion = Some(Motion::Bend);
        assert_eq!(hit_at(&panel, 380.0, 370.0), Hit::Empty);
        assert_eq!(hit_at(&panel, 1010.0, 370.0), Hit::Drag);
    }

    fn panel() -> Panel {
        Panel {
            buttons: ["retry", "reset", "exit"].map(button).into(),
            tools: ["details", "replay", "repeat", "settings"]
                .map(button)
                .into(),
            ..Panel::default()
        }
    }

    fn tool(x: f32, down: bool) -> Ray {
        Ray {
            point: Some([x / WIDTH as f32, 90.0 / HEIGHT as f32]),
            down,
        }
    }

    #[test]
    fn tool_targets_shift_out_of_the_guide_and_keep_their_actions() {
        let mut panel = panel();
        for (motion, positions) in [
            (None, [260.0, 620.0, 980.0, 1340.0]),
            (Some(Motion::Stand), [700.0, 940.0, 1180.0, 1420.0]),
        ] {
            panel.motion = motion;
            let mut input = Pointer::default();
            for (index, x) in positions.into_iter().enumerate() {
                let mut sample =
                    |down| super::sample(&mut input, [None, Some(tool(x, down))], &panel);
                assert_eq!(sample(false).0.hover, Some(3 + index));
                assert!(sample(true).0.pressed);
                assert_eq!(sample(false).1, Some(3 + index));
            }
        }
        let mut input = Pointer::default();
        for x in [260.0, 544.0, 826.0] {
            assert_eq!(
                super::sample(&mut input, [Some(tool(x, false)), None], &panel)
                    .0
                    .hover,
                None
            );
        }
    }

    #[test]
    fn home_hits_both_rows_but_not_the_status_strip_or_gaps() {
        let mut panel = panel();
        panel.menu = Some(Menu { metrics: vec![] });
        let mut input = Pointer::default();
        let mut sample = |x: f32, y: f32, down| {
            let ray = Ray {
                point: Some([x / WIDTH as f32, y / HEIGHT as f32]),
                down,
            };
            super::sample(&mut input, [None, Some(ray)], &panel)
        };
        for (x, y) in [(260.0, 340.0), (800.0, 550.0), (800.0, 632.0)] {
            let (cursor, _) = sample(x, y, false);
            assert_eq!((cursor.hover, cursor.hand), (None, None));
        }
        for (index, (x, y)) in [
            (310.0, 720.0),
            (800.0, 720.0),
            (1290.0, 720.0),
            (250.0, 550.0),
            (620.0, 550.0),
            (980.0, 550.0),
            (1350.0, 550.0),
        ]
        .into_iter()
        .enumerate()
        {
            let (cursor, _) = sample(x, y, false);
            assert_eq!((cursor.hover, cursor.hand), (Some(index), Some(1)));
            assert!(sample(x, y, true).0.pressed);
            assert_eq!(sample(x, y, false).1, Some(index));
        }
    }

    #[test]
    fn changing_a_tool_or_releasing_on_the_other_row_cancels_the_press() {
        let mut panel = panel();
        panel.tools.truncate(1);
        let mut input = Pointer::default();
        let center = |down| Some(tool(800.0, down));
        super::sample(&mut input, [center(false), None], &panel);
        super::sample(&mut input, [center(true), None], &panel);
        panel.tools[0].action = "settings".into();
        assert_eq!(
            super::sample(&mut input, [center(false), None], &panel).1,
            None
        );
        super::sample(&mut input, [center(true), None], &panel);
        assert_eq!(
            super::sample(&mut input, [Some(aim(0.5, false)), None], &panel).1,
            None
        );
    }

    fn aim(x: f32, down: bool) -> Ray {
        Ray {
            point: Some([x, (HEADROOM + 400) as f32 / HEIGHT as f32]),
            down,
        }
    }

    #[test]
    fn either_hand_can_release_each_button_but_holding_never_repeats() {
        let buttons = panel();
        for hand in 0..2 {
            for (index, x) in [0.2, 0.5, 0.8].into_iter().enumerate() {
                let mut input = Pointer::default();
                let mut sample = |down| {
                    let mut hands = [None; 2];
                    hands[hand] = Some(aim(x, down));
                    super::sample(&mut input, hands, &buttons).1
                };
                for down in [true, false, true, true] {
                    assert_eq!(sample(down), None);
                }
                assert_eq!(sample(false), Some(index));
                assert_eq!(sample(false), None);
            }
        }
    }

    #[test]
    fn crossing_buttons_losing_focus_or_losing_tracking_drops_the_press() {
        let buttons = panel();
        for interruption in [
            None,
            Some(aim(0.2, true)),
            Some(Ray {
                point: None,
                down: false,
            }),
        ] {
            let mut input = Pointer::default();
            super::sample(&mut input, [Some(aim(0.5, false)), None], &buttons);
            super::sample(&mut input, [Some(aim(0.5, true)), None], &buttons);
            assert_eq!(
                super::sample(&mut input, [interruption, None], &buttons).1,
                None
            );
            assert_eq!(
                super::sample(&mut input, [Some(aim(0.5, false)), None], &buttons).1,
                None
            );
        }
    }

    #[test]
    fn other_hand_cannot_steal_a_press_and_a_new_button_cannot_inherit_it() {
        let buttons = panel();
        let mut input = Pointer::default();
        let right = |down| Some(aim(0.5, down));
        let left = |down| Some(aim(0.8, down));
        super::sample(&mut input, [left(false), right(false)], &buttons);
        let (cursor, _) = super::sample(&mut input, [left(false), right(true)], &buttons);
        assert_eq!(cursor.hand, Some(1));
        assert_eq!(
            super::sample(&mut input, [left(true), right(true)], &buttons)
                .0
                .hover,
            Some(1)
        );
        assert_eq!(
            super::sample(&mut input, [left(false), right(false)], &buttons).1,
            Some(1)
        );
        super::sample(&mut input, [None, right(true)], &buttons);
        let cancel = Panel {
            buttons: vec![button("cancel")],
            ..Panel::default()
        };
        assert_eq!(
            super::sample(&mut input, [None, right(false)], &cancel).1,
            None
        );
        super::sample(&mut input, [None, right(true)], &cancel);
        assert_eq!(
            super::sample(&mut input, [None, right(false)], &cancel).1,
            Some(0)
        );
    }
}
