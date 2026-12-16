use dangofbt_overlay::{Action, Button};

pub(crate) const WIDTH: u32 = 1600;
pub(crate) const HEADROOM: u32 = 360;
pub(crate) const HEIGHT: u32 = 500 + HEADROOM;
const BUTTON_WIDTH: f32 = 456.0;
const GAP: f32 = 32.0;

/// Drawing and picking use the same top-left texture coordinates.
pub(super) fn bounds(index: usize, count: usize) -> [f32; 4] {
    let stride = BUTTON_WIDTH + GAP;
    let left = (WIDTH as f32 - stride * count as f32 + GAP) * 0.5 + stride * index as f32;
    let offset = HEADROOM as f32;
    [left, offset + 362.0, left + BUTTON_WIDTH, offset + 464.0]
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
    capture: Option<(usize, Action)>,
}

impl Pointer {
    pub(super) fn sample(
        &mut self,
        rays: [Option<Ray>; 2],
        buttons: &[Button],
    ) -> (Cursor, Option<Action>) {
        let mut cursor = Cursor::default();
        let mut hits = [None; 2];
        for (i, ray) in rays.iter().enumerate() {
            if let Some([u, v]) = ray.and_then(|r| r.point) {
                let x = u * WIDTH as f32;
                let y = v * HEIGHT as f32;
                cursor.points[i] = Some([x as u32, y as u32]);
                hits[i] = (0..buttons.len()).find(|&index| {
                    let [left, top, right, bottom] = bounds(index, buttons.len());
                    (left..right).contains(&x) && (top..bottom).contains(&y)
                });
            }
        }
        if self.capture.is_none() {
            for (i, ray) in rays.iter().enumerate() {
                if self.released[i]
                    && ray.is_some_and(|r| r.down)
                    && let Some(hit) = hits[i]
                {
                    self.capture = Some((i, buttons[hit].action));
                    break;
                }
            }
        }
        self.released = rays.map(|ray| ray.is_some_and(|r| !r.down));
        let mut click = None;
        if let Some((hand, action)) = self.capture {
            cursor.hover = hits[hand].filter(|&index| buttons[index].action == action);
            cursor.pressed = cursor.hover.is_some() && !self.released[hand];
            if self.released[hand] && cursor.hover.is_some() {
                click = Some(action);
            }
            if !cursor.pressed {
                self.capture = None;
            }
        } else {
            cursor.hover = hits[0].or(hits[1]);
        }
        (cursor, click)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buttons() -> [Button; 3] {
        [Action::Retry, Action::FullReset, Action::Exit].map(|action| Button {
            action,
            label: String::new(),
        })
    }

    fn aim(x: f32, down: bool) -> Ray {
        Ray {
            point: Some([x, (HEADROOM + 400) as f32 / HEIGHT as f32]),
            down,
        }
    }

    #[test]
    fn either_hand_can_release_each_button_but_holding_never_repeats() {
        let buttons = buttons();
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
        let buttons = buttons();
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
        let buttons = buttons();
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
        let cancel = [Button {
            action: Action::Cancel,
            label: String::new(),
        }];
        assert_eq!(input.sample([None, right(false)], &cancel).1, None);
        input.sample([None, right(true)], &cancel);
        assert_eq!(
            input.sample([None, right(false)], &cancel).1,
            Some(Action::Cancel)
        );
    }
}
