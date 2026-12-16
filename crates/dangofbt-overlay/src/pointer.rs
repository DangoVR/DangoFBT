use dangofbt_overlay::{Action, Button, Panel};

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
    let [left, top, right, bottom] = FOOTER;
    let (start, span) = if panel.motion.is_some() {
        (TEXT_LEFT, TEXT_WIDTH)
    } else {
        (left, right - left)
    };
    let row = |start: f32, span: f32, count: usize, gap: f32, y, end| {
        let stride = ((span + gap) / count.max(1) as f32).min(456.0 + gap);
        let first = start + (span + gap - stride * count as f32) * 0.5;
        (0..count).map(move |index| {
            let x = first + stride * index as f32;
            [x, y, x + stride - gap, end]
        })
    };
    let buttons = row(left, right - left, panel.buttons.len(), 32.0, top, bottom);
    let tools = row(start, span, panel.tools.len(), 20.0, 40.0, TOOL_BOTTOM);
    panel.controls().zip(buttons.chain(tools))
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Ray {
    pub point: Option<[f32; 2]>,
    pub down: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Cursor {
    pub points: [Option<[u32; 2]>; 2],
    pub hover: Option<usize>,
    pub pressed: bool,
}

#[derive(Default)]
pub(super) struct Pointer {
    // A controller first seen with the trigger down must release before it can click.
    released: [bool; 2],
    capture: Option<(usize, usize, Action)>,
}

impl Pointer {
    pub(super) fn sample(
        &mut self,
        rays: [Option<Ray>; 2],
        panel: &Panel,
    ) -> (Cursor, Option<Action>) {
        let mut cursor = Cursor::default();
        let mut hits = [None; 2];
        for (i, ray) in rays.iter().enumerate() {
            if let Some([u, v]) = ray.and_then(|r| r.point) {
                let x = u * WIDTH as f32;
                let y = v * HEIGHT as f32;
                cursor.points[i] = Some([x as u32, y as u32]);
                hits[i] = controls(panel).enumerate().find_map(
                    |(index, (button, [left, top, right, bottom]))| {
                        ((left..right).contains(&x) && (top..bottom).contains(&y))
                            .then_some((index, button.action))
                    },
                );
            }
        }
        if self.capture.is_none() {
            for (i, ray) in rays.iter().enumerate() {
                if self.released[i]
                    && ray.is_some_and(|r| r.down)
                    && let Some((index, action)) = hits[i]
                {
                    self.capture = Some((i, index, action));
                    break;
                }
            }
        }
        self.released = rays.map(|ray| ray.is_some_and(|r| !r.down));
        let mut click = None;
        if let Some((hand, index, action)) = self.capture {
            cursor.hover = (hits[hand] == Some((index, action))).then_some(index);
            cursor.pressed = cursor.hover.is_some() && !self.released[hand];
            if self.released[hand] && cursor.hover.is_some() {
                click = Some(action);
            }
            if !cursor.pressed {
                self.capture = None;
            }
        } else {
            cursor.hover = hits[0].or(hits[1]).map(|(index, _)| index);
        }
        (cursor, click)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use dangofbt_overlay::Motion;

    fn button(action: Action) -> Button {
        Button {
            action,
            label: String::new(),
        }
    }

    fn panel() -> Panel {
        Panel {
            buttons: [Action::Retry, Action::FullReset, Action::Exit]
                .map(button)
                .into(),
            tools: [
                Action::Details,
                Action::Replay,
                Action::RepeatMotion,
                Action::Settings,
            ]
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
                let mut sample = |down| input.sample([None, Some(tool(x, down))], &panel);
                assert_eq!(sample(false).0.hover, Some(3 + index));
                assert!(sample(true).0.pressed);
                assert_eq!(sample(false).1, Some(panel.tools[index].action));
            }
        }
        let mut input = Pointer::default();
        for x in [260.0, 544.0, 826.0] {
            assert_eq!(
                input.sample([Some(tool(x, false)), None], &panel).0.hover,
                None
            );
        }
    }

    #[test]
    fn changing_a_tool_or_releasing_on_the_other_row_cancels_the_press() {
        let mut panel = panel();
        panel.tools.truncate(1);
        let mut input = Pointer::default();
        let center = |down| Some(tool(800.0, down));
        input.sample([center(false), None], &panel);
        input.sample([center(true), None], &panel);
        panel.tools[0].action = Action::Settings;
        assert_eq!(input.sample([center(false), None], &panel).1, None);
        input.sample([center(true), None], &panel);
        assert_eq!(input.sample([Some(aim(0.5, false)), None], &panel).1, None);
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
            for (x, action) in [
                (0.2, Action::Retry),
                (0.5, Action::FullReset),
                (0.8, Action::Exit),
            ] {
                let mut input = Pointer::default();
                let mut sample = |down| {
                    let mut hands = [None; 2];
                    hands[hand] = Some(aim(x, down));
                    input.sample(hands, &buttons).1
                };
                for down in [true, false, true, true] {
                    assert_eq!(sample(down), None);
                }
                assert_eq!(sample(false), Some(action));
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
            input.sample([Some(aim(0.5, false)), None], &buttons);
            input.sample([Some(aim(0.5, true)), None], &buttons);
            assert_eq!(input.sample([interruption, None], &buttons).1, None);
            assert_eq!(
                input.sample([Some(aim(0.5, false)), None], &buttons).1,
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
        input.sample([left(false), right(false)], &buttons);
        input.sample([left(false), right(true)], &buttons);
        assert_eq!(
            input.sample([left(true), right(true)], &buttons).0.hover,
            Some(1)
        );
        assert_eq!(
            input.sample([left(false), right(false)], &buttons).1,
            Some(Action::FullReset)
        );
        input.sample([None, right(true)], &buttons);
        let cancel = Panel {
            buttons: vec![button(Action::Cancel)],
            ..Panel::default()
        };
        assert_eq!(input.sample([None, right(false)], &cancel).1, None);
        input.sample([None, right(true)], &cancel);
        assert_eq!(
            input.sample([None, right(false)], &cancel).1,
            Some(Action::Cancel)
        );
    }
}
