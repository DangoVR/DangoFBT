use nsh_core::{
    EventKind, EventPayload, MouseEvent, Point, Points, PressEvent,
    input::reported_states,
    platform::InputModality,
    tailwind::state::{FOCUSED, HOVERED, PRESSED},
};
use nsh_engine::EngineControl;
use openvr_overlay::{Pointer, Ray};
use tiny_skia::{Paint, PathBuilder, Pixmap, Transform};

use crate::{Surface, Target};

#[derive(Default)]
pub(super) struct Input {
    pointer: Pointer,
    hover: Option<Target>,
    pressed: bool,
    focused: Option<Target>,
    tips: [Option<[u32; 2]>; 2],
    page: Point<Points>,
}

impl Target {
    fn event(self, control: &EngineControl, kind: EventKind, page: Point<Points>, clicks: u32) {
        if !self.events.contains(kind) {
            return;
        }
        let position = Point::new(
            Points(page.x.0 - self.origin[0]),
            Points(page.y.0 - self.origin[1]),
        );
        let payload = match kind {
            EventKind::MouseEnter | EventKind::MouseLeave | EventKind::MouseMove => {
                EventPayload::Mouse(MouseEvent::new(position, page, Default::default(), None))
            }
            EventKind::Focus | EventKind::Blur => EventPayload::None,
            _ => EventPayload::Press(PressEvent {
                position,
                page_position: page,
                clicks,
                ..Default::default()
            }),
        };
        control.dispatch_event(self.id, kind, payload);
    }
}

impl Input {
    fn states(&self, target: Target, control: &EngineControl) {
        let mut bits = 0;
        if self.hover.is_some_and(|t| t.id == target.id) {
            bits |= HOVERED;
            if self.pressed {
                bits |= PRESSED;
            }
        }
        if self.focused.is_some_and(|t| t.id == target.id) {
            bits |= FOCUSED;
        }
        control.set_states(target.id, bits & reported_states(target.tracked));
    }

    fn focus(&mut self, next: Option<Target>, control: &EngineControl) {
        let old = std::mem::replace(&mut self.focused, next);
        if old.map(|t| t.id) == next.map(|t| t.id) {
            return;
        }
        if let Some(target) = old {
            self.states(target, control);
            target.event(control, EventKind::Blur, self.page, 0);
        }
        if let Some(target) = next {
            self.states(target, control);
            target.event(control, EventKind::Focus, self.page, 0);
        }
    }

    fn update(
        &mut self,
        control: &EngineControl,
        hover: Option<Target>,
        pressed: bool,
        click: bool,
        page: Point<Points>,
    ) -> bool {
        let changed = self.hover.map(|t| t.id) != hover.map(|t| t.id);
        let moved = self.page != page;
        let old = std::mem::replace(&mut self.hover, hover);
        let was_pressed = std::mem::replace(&mut self.pressed, pressed);
        if let Some(target) = old {
            if was_pressed && (!pressed || changed) {
                target.event(control, EventKind::PressUp, page, 1);
            }
            if changed {
                target.event(control, EventKind::MouseLeave, self.page, 0);
                self.states(target, control);
            }
        }
        self.page = page;
        if let Some(target) = hover {
            if changed {
                target.event(control, EventKind::MouseEnter, page, 0);
            }
            if moved {
                target.event(control, EventKind::MouseMove, page, 0);
            }
            if pressed && !was_pressed {
                control.set_input_modality(InputModality::Pointer);
                self.focus(Some(target), control);
                target.event(control, EventKind::PressDown, page, 1);
            }
            if changed || pressed != was_pressed {
                self.states(target, control);
            }
            if click {
                target.event(control, EventKind::Press, page, 1);
            }
        }
        changed
    }

    pub(super) fn deleted(&mut self, id: nsh_core::NodeId) {
        if self.focused.is_some_and(|t| t.id == id) {
            self.focused = None;
        }
        if self.hover.is_some_and(|t| t.id == id) {
            self.hover = None;
            self.pressed = false;
            self.pointer = Pointer::default();
        }
    }

    pub(super) fn clear(&mut self, control: &EngineControl) {
        self.update(control, None, false, false, self.page);
        self.focus(None, control);
        *self = Self::default();
    }

    pub(super) fn draw(&self, canvas: &mut Pixmap, scale: f32) {
        for [x, y] in self.tips.into_iter().flatten() {
            for (radius, value) in [(7.0, 0), (5.0, 255)] {
                if let Some(path) = PathBuilder::from_circle(x as f32, y as f32, radius * scale) {
                    let mut paint = Paint::default();
                    paint.set_color_rgba8(value, value, value, 255);
                    canvas.fill_path(
                        &path,
                        &paint,
                        Default::default(),
                        Transform::identity(),
                        None,
                    );
                }
            }
        }
    }
}

impl Surface {
    /// Normalized top-left rays. Hide tips when the dashboard draws its own pointer.
    /// A new hover or a click returns the originating hand and whether it clicked.
    pub fn point(&mut self, rays: [Option<Ray>; 2], show_tips: bool) -> Option<(usize, bool)> {
        let scene = &self.scene;
        let scale = self.scale;
        let (cursor, click) = self.input.pointer.sample(rays, self.pixels, |[x, y]| {
            scene
                .hit([x / scale, y / scale])
                .map(|t| (t.id as usize, "press"))
        });
        let tips = if show_tips { cursor.points } else { [None; 2] };
        self.dirty |= self.input.tips != tips;
        self.input.tips = tips;
        let position = cursor
            .hand
            .and_then(|hand| rays[hand]?.point)
            .map(|[u, v]| {
                [
                    u * self.pixels[0] as f32 / scale,
                    v * self.pixels[1] as f32 / scale,
                ]
            });
        let target = position.and_then(|p| scene.hit(p));
        let page = position.map_or(self.input.page, |[x, y]| Point::new(Points(x), Points(y)));
        let entered =
            self.input
                .update(&self.control, target, cursor.pressed, click.is_some(), page);
        cursor
            .hand
            .filter(|_| entered || click.is_some())
            .map(|hand| (hand, click.is_some()))
    }

    /// Move keyboard focus in the visible tree's tab order.
    pub fn focus_next(&mut self, backwards: bool) {
        self.control.set_input_modality(InputModality::Keyboard);
        let mut targets = self.scene.targets();
        if backwards {
            targets.reverse();
        }
        let next = self
            .input
            .focused
            .and_then(|old| targets.iter().position(|t| t.id == old.id))
            .and_then(|i| targets.get(i + 1))
            .or_else(|| targets.first());
        self.input.focus(next.copied(), &self.control);
    }

    /// Enter or Space on the current button. A removed or disabled control cannot fire.
    pub fn activate(&mut self) {
        if let Some(focused) = self.input.focused
            && let Some(target) = self
                .scene
                .targets()
                .into_iter()
                .find(|t| t.id == focused.id)
        {
            self.control.set_input_modality(InputModality::Keyboard);
            let page = Point::new(
                Points(target.origin[0] + target.size[0] * 0.5),
                Points(target.origin[1] + target.size[1] * 0.5),
            );
            for kind in [EventKind::PressDown, EventKind::PressUp, EventKind::Press] {
                target.event(&self.control, kind, page, 0);
            }
        }
    }

    /// Call after `Overlay::poll_input`. The host owns menu bindings and visibility.
    /// Returns whether OpenVR received a new image.
    #[cfg(any(windows, target_os = "linux"))]
    pub fn present(
        &mut self,
        overlay: &mut openvr_overlay::Overlay,
        dashboard: bool,
    ) -> Result<bool, String> {
        use openvr_overlay::Hit;
        self.resize(overlay.pixels())?;
        if self.submitted_dashboard.is_some_and(|old| old != dashboard) {
            overlay.hide();
            self.input.clear(&self.control);
            self.submitted_dashboard = None;
        }
        let visible = overlay.dashboard_visible();
        let open = dashboard && visible && overlay.dashboard_active();
        let rays = if dashboard {
            [overlay.dashboard_ray(open), None]
        } else if !visible {
            overlay
                .pointers(|[u, v]| {
                    let point = [
                        u * self.pixels[0] as f32 / self.scale,
                        v * self.pixels[1] as f32 / self.scale,
                    ];
                    if self.scene.hit(point).is_some() {
                        Hit::Control
                    } else {
                        Hit::Empty
                    }
                })
                .unwrap_or_default()
        } else {
            [None; 2]
        };
        if (dashboard && !open) || (!dashboard && visible) {
            if self.canvas.is_some() {
                overlay.hide();
                self.suspend();
            }
            return Ok(false);
        }
        if let Some((hand, click)) = self.point(rays, !dashboard)
            && let Some(hand) = if dashboard {
                overlay.dashboard_hand()
            } else {
                Some(hand)
            }
        {
            overlay.pulse(hand, click);
        }
        self.dirty |= self.submitted_dashboard.is_none();
        let Some(frame) = self.render()? else {
            return Ok(false);
        };
        if let Err(error) = overlay.submit_rgba(frame, dashboard) {
            self.dirty = true;
            return Err(error);
        }
        self.submitted_dashboard = Some(dashboard);
        Ok(true)
    }
}
