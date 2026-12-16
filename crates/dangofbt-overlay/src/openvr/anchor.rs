use dangofbt_overlay::Panel;

use super::input::{Hand, Input, Matrix, TrackedPose};
use super::{Geometry, OverlayTable, STANDING};
use crate::pointer::{HEADROOM, HEIGHT, Ray, TEXT_LEFT, TOOL_BOTTOM, WIDTH, controls};

#[derive(Default)]
pub(super) struct Anchor {
    enabled: bool,
    pose: Option<Matrix>,
    released: [bool; 2],
    drag: Option<Drag>,
}

struct Drag {
    hand: usize,
    panel_in_hand: Matrix,
}

impl Anchor {
    pub(super) fn set_enabled(&mut self, enabled: bool) {
        if self.enabled != enabled {
            self.enabled = enabled;
            self.reset();
        }
    }

    pub(super) fn pinned(&self) -> bool {
        self.pose.is_some()
    }

    pub(super) fn reset(&mut self) {
        self.pose = None;
        self.cancel_drag();
    }

    pub(super) fn cancel_drag(&mut self) {
        self.drag = None;
        self.released = [false; 2];
    }

    pub(super) fn sample(
        &mut self,
        input: &Input,
        head: &TrackedPose,
        geometry: Geometry,
        api: &OverlayTable,
        handle: u64,
        panel: &Panel,
    ) -> Option<[Option<Ray>; 2]> {
        let Some(head) = head.matrix() else {
            self.cancel_drag();
            return None;
        };
        let Some(hands) = input.sample() else {
            self.cancel_drag();
            return None;
        };
        Some(self.update(head, geometry, hands, panel, |pose| {
            // SAFETY: The live overlay owns the handle. OpenVR borrows one HmdMatrix34_t.
            unsafe { (api.set_absolute)(handle, STANDING, pose) == 0 }
        }))
    }

    fn update(
        &mut self,
        head: &Matrix,
        geometry: Geometry,
        hands: [Option<Hand>; 2],
        panel: &Panel,
        mut place: impl FnMut(&Matrix) -> bool,
    ) -> [Option<Ray>; 2] {
        let mut pose = self.pose.unwrap_or_else(|| geometry.pose(head));
        if self.enabled && !self.pinned() && place(&pose) {
            self.pose = Some(pose);
        }
        if let Some(drag) = &self.drag {
            if let Some(hand) = hands[drag.hand].filter(|hand| hand.down) {
                let next = compose(&hand.tip, &drag.panel_in_hand);
                if place(&next) {
                    self.pose = Some(next);
                    pose = next;
                }
            } else {
                self.cancel_drag();
            }
        }
        let mut rays = hands.map(|hand| hand.map(|hand| hand.ray(&pose, geometry)));
        if !self.pinned() {
            return rays;
        }
        if self.drag.is_none() {
            for (i, hand) in hands.iter().enumerate() {
                if self.released[i]
                    && let Some(hand) = hand
                    && hand.down
                    && hand.changed
                    && let Some(point) = rays[i].and_then(|ray| ray.point)
                    && title_hit(panel, point)
                    && !rays[1 - i].is_some_and(|ray| {
                        ray.down && ray.point.is_some_and(|point| button_hit(panel, point))
                    })
                {
                    self.drag = Some(Drag {
                        hand: i,
                        panel_in_hand: compose(&inverse(&hand.tip), &pose),
                    });
                    break;
                }
            }
        }
        if let Some(drag) = &self.drag {
            // The other trigger cannot click a control swept under it by the moving panel.
            rays[1 - drag.hand] = None;
        }
        self.released = rays.map(|ray| ray.is_some_and(|ray| !ray.down));
        rays
    }
}

fn button_hit(panel: &Panel, [u, v]: [f32; 2]) -> bool {
    controls(panel).any(|(_, [left, top, right, bottom])| {
        (left..right).contains(&(u * WIDTH as f32)) && (top..bottom).contains(&(v * HEIGHT as f32))
    })
}

fn title_hit(panel: &Panel, [u, v]: [f32; 2]) -> bool {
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
    (left..1280.0).contains(&(u * WIDTH as f32))
        && band.contains(&(v * HEIGHT as f32))
        && !button_hit(panel, [u, v])
}

fn compose(a: &Matrix, b: &Matrix) -> Matrix {
    a.map(|[x, y, z, t]| {
        let mut row = std::array::from_fn(|i| x * b[0][i] + y * b[1][i] + z * b[2][i]);
        row[3] += t;
        row
    })
}

fn inverse(m: &Matrix) -> Matrix {
    std::array::from_fn(|i| {
        let [x, y, z] = m.map(|row| row[i]);
        [x, y, z, -(x * m[0][3] + y * m[1][3] + z * m[2][3])]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pointer::Pointer;
    use dangofbt_overlay::Button;

    const HEAD: Matrix = [
        [1.0, 0.0, 0.0, 1.0],
        [0.0, 1.0, 0.0, 1.5],
        [0.0, 0.0, 1.0, 2.0],
    ];
    const PANEL: Geometry = Geometry {
        width: 1.6,
        height: 0.86,
        y: 0.0,
        z: -1.0,
    };

    fn hand(tip: Matrix, down: bool) -> Option<Hand> {
        Some(Hand {
            tip,
            down,
            changed: true,
        })
    }

    #[test]
    fn either_hand_keeps_the_grab_point_through_rotation_and_release() {
        for owner in 0..2 {
            let mut anchor = Anchor::default();
            anchor.set_enabled(true);
            let mut tip = HEAD;
            tip[0][3] += 0.2;
            let rotated = [
                [0.0, 0.0, 1.0, 2.0],
                [0.0, 1.0, 0.0, 1.7],
                [-1.0, 0.0, 0.0, 2.0],
            ];
            let panel = Panel::default();
            let mut poses = Vec::new();
            let mut sample = |head: &Matrix, tip, down| {
                let mut hands = [None; 2];
                hands[owner] = hand(tip, down);
                let rays = anchor.update(head, PANEL, hands, &panel, |pose| {
                    poses.push(*pose);
                    true
                });
                let [u, v] = rays[owner].unwrap().point.unwrap();
                assert!((u - 0.625).abs() < 0.001 && (v - 0.5).abs() < 0.001);
            };
            sample(&HEAD, tip, false);
            sample(&HEAD, tip, true);
            sample(&HEAD, rotated, true);
            sample(&HEAD, rotated, false);
            sample(&rotated, rotated, false);
            assert_eq!(poses.len(), 2);
            assert_eq!(poses[0][2][3], 1.0);
            assert!((poses[1][0][3] - 1.0).abs() < 0.001);
            assert!((poses[1][2][3] - 2.2).abs() < 0.001);
            anchor.set_enabled(true);
            assert!(anchor.pinned());
            anchor.set_enabled(false);
            assert!(!anchor.pinned());
        }
    }

    #[test]
    fn loss_cancels_capture_without_handing_it_to_a_held_trigger() {
        let mut anchor = Anchor::default();
        let panel = Panel::default();
        let up = hand(HEAD, false);
        let down = hand(HEAD, true);
        let mut moved = HEAD;
        moved[0][3] += 0.4;
        let held = hand(moved, true);
        let reject = |_: &Matrix| -> bool { panic!("unexpected move") };
        anchor.update(&HEAD, PANEL, [up, up], &panel, reject);
        anchor.set_enabled(true);
        anchor.update(&HEAD, PANEL, [down, down], &panel, |_| true);
        anchor.update(&HEAD, PANEL, [held, held], &panel, reject);
        anchor.update(&HEAD, PANEL, [up, up], &panel, reject);
        anchor.update(&HEAD, PANEL, [down, down], &panel, reject);
        anchor.update(&HEAD, PANEL, [None, held], &panel, reject);
        anchor.update(&HEAD, PANEL, [down, down], &panel, reject);
        let rays = anchor.update(&moved, PANEL, [held, held], &panel, reject);
        let [u, v] = rays[0].unwrap().point.unwrap();
        assert!((u - 0.75).abs() < 0.001 && (v - 0.5).abs() < 0.001);
    }

    #[test]
    fn picking_uses_only_accepted_poses() {
        let mut anchor = Anchor::default();
        anchor.set_enabled(true);
        let panel = Panel::default();
        let hands = [None, hand(HEAD, false)];
        anchor.update(&HEAD, PANEL, hands, &panel, |_| false);
        assert!(!anchor.pinned());
        anchor.update(&HEAD, PANEL, hands, &panel, |_| true);
        anchor.update(&HEAD, PANEL, [None, hand(HEAD, true)], &panel, |_| true);
        let mut moved = HEAD;
        moved[0][3] += 1.0;
        let rays = anchor.update(&HEAD, PANEL, [None, hand(moved, true)], &panel, |_| false);
        assert!(rays[1].unwrap().point.is_none());
        anchor.cancel_drag();
        let rays = anchor.update(&moved, PANEL, hands, &panel, |_| false);
        assert_eq!(rays[1].unwrap().point, Some([0.5, 0.5]));
        anchor.reset();
        let rays = anchor.update(&moved, PANEL, hands, &panel, |_| true);
        assert!(anchor.pinned());
        assert!(rays[1].unwrap().point.is_none());
    }

    #[test]
    fn simultaneous_button_press_wins_over_a_title_grab() {
        let panel = Panel {
            buttons: vec![Button {
                action: "exit".into(),
                label: "Exit".into(),
            }],
            ..Panel::default()
        };
        let mut anchor = Anchor::default();
        anchor.set_enabled(true);
        let mut pointer = Pointer::default();
        let mut button = HEAD;
        button[1][3] -= 0.34;
        let mut sample = |title, down| {
            let hands = [hand(title, down), hand(button, down)];
            let rays = anchor.update(&HEAD, PANEL, hands, &panel, |_| true);
            pointer.sample(rays, &panel)
        };
        sample(HEAD, false);
        assert!(sample(HEAD, true).0.pressed);
        let mut moved = HEAD;
        moved[0][3] += 0.5;
        assert!(sample(moved, true).0.pressed);
        assert_eq!(sample(moved, false).1, Some(0));
    }
}
