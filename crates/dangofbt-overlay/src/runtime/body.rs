use std::ffi::{CStr, c_char, c_void};
use std::time::{Duration, Instant};

use artwork::BoneStyle;
use dangofbt_domain::{Point, Vector, WorldSpace};
use libloading::Library;
use openvr_overlay::Overlay;
use tracking::{RoomView, Tracking};
use world::{Order, QuadImage, World, WorldQuad, WorldTexture};

use crate::{BodyFrame, ClientEvent, Panel, ProbeStatus, Surface};

mod artwork;
#[cfg(test)]
mod tests;
mod tracking;
mod world;

type GetInterface = unsafe extern "C" fn(*const c_char, *mut i32) -> *const c_void;

fn openvr() -> Result<(Library, GetInterface), String> {
    let name = if cfg!(windows) {
        "openvr_api.dll"
    } else {
        "libopenvr_api.so"
    };
    let path = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name(name);
    // SAFETY: Reuse the packaged library already initialized by Overlay::connect_as.
    let library = unsafe { Library::new(path) }.map_err(|e| e.to_string())?;
    // SAFETY: This is OpenVR's C entry point. The returned library outlives the tables.
    let get = unsafe { library.get::<GetInterface>(c"VR_GetGenericInterface".to_bytes_with_nul()) }
        .map_err(|e| e.to_string())?;
    let get = *get;
    Ok((library, get))
}

fn interface(get: GetInterface, version: &CStr) -> Result<*const c_void, String> {
    let mut error = 0;
    // SAFETY: The presentation loop owns the live session and passes a terminated table name.
    let table = unsafe { get(version.as_ptr(), &mut error) };
    if error != 0 || table.is_null() {
        return Err(format!("OpenVR {version:?} unavailable ({error})"));
    }
    Ok(table)
}

struct Standing {
    world: World,
    tracking: Tracking,
    _library: Library,
}

impl Standing {
    fn new() -> Result<Self, String> {
        let (library, get) = openvr()?;
        Ok(Self {
            world: World::new(get)?,
            tracking: Tracking::new(get)?,
            _library: library,
        })
    }
}

const MAX_AGE: Duration = Duration::from_millis(250);

#[derive(Default)]
struct BoneSpans {
    physical: Vec<Option<usize>>,
    game: Vec<Option<usize>>,
    tape: Option<usize>,
}

impl BoneSpans {
    fn clear(&mut self) {
        self.physical.clear();
        self.game.clear();
        self.tape = None;
    }
}

#[derive(Default)]
pub(super) struct Body {
    standing: Option<Standing>,
    marker: Marker,
    retry: Option<Instant>,
    displayed: Option<(Instant, RoomView)>,
    bone_spans: BoneSpans,
}

fn active(panel: &Panel, dashboard: bool, age: Duration) -> Option<&BodyFrame> {
    panel.body.as_ref().filter(|body| {
        (panel.surface == Surface::Idle || body.allow_with_panel) && !dashboard && age < MAX_AGE
    })
}

impl Body {
    pub(super) fn quit_requested(&mut self, overlay: &Overlay) -> bool {
        match &mut self.standing {
            Some(standing) => standing.tracking.quit_requested(),
            None => overlay.quit_requested(),
        }
    }

    pub(super) fn present(
        &mut self,
        overlay: &mut Overlay,
        panel: &Panel,
        dashboard: bool,
        changed: Instant,
        panel_hits: [bool; 2],
    ) -> Result<Option<Instant>, String> {
        let now = Instant::now();
        let Some(frame) = active(panel, dashboard, now.saturating_duration_since(changed)) else {
            self.hide();
            return Ok(None);
        };
        if self.retry.is_some_and(|at| now < at) {
            return Ok(None);
        }
        let standing = match &mut self.standing {
            Some(standing) => standing,
            None => self.standing.insert(Standing::new()?),
        };
        let Some(view) = standing.tracking.room_view() else {
            self.hide();
            return Ok(None);
        };
        let deadline = changed + MAX_AGE;
        if self
            .displayed
            .as_ref()
            .is_none_or(|(last, previous)| *last != changed || *previous != view)
        {
            let layers = visible_quads(frame, &view, &mut self.bone_spans);
            if let Err(error) = standing.world.submit(overlay, layers) {
                eprintln!("OpenVR body overlay unavailable: {error}");
                self.hide();
                self.retry = Some(now + Duration::from_secs(1));
                return Ok(None);
            }
            self.displayed = Some((changed, view));
        }
        if Instant::now() >= deadline {
            self.hide();
            return Ok(None);
        }
        let wanted_hands = if frame.probe.is_none() {
            [false; 2]
        } else if frame.tape_mode || !frame.any_hand_trigger {
            let mut wanted = [false; 2];
            let h = frame.hand.min(1);
            wanted[h] = !panel_hits[h];
            wanted
        } else {
            [!panel_hits[0], !panel_hits[1]]
        };
        let triggers = standing.tracking.triggers(wanted_hands);
        if let Some((hand, event)) = self
            .marker
            .mark_with_hits(frame, panel_hits, |hand| triggers[hand])
        {
            super::send(&event)?;
            overlay.pulse(hand, true);
        }
        Ok(Some(deadline.min(now + Duration::from_millis(16))))
    }

    fn hide(&mut self) {
        if self.displayed.take().is_some()
            && let Some(standing) = &mut self.standing
        {
            standing.world.clear();
        }
        self.bone_spans.clear();
        self.marker.released = [false; 2];
        self.marker.tape_held = None;
    }
}

#[derive(Default)]
struct Marker {
    released: [bool; 2],
    tape_held: Option<usize>,
}

impl Marker {
    #[cfg(test)]
    fn mark(
        &mut self,
        frame: &BodyFrame,
        trigger: impl FnMut(usize) -> Option<bool>,
    ) -> Option<ClientEvent> {
        self.mark_with_hits(frame, [false; 2], trigger)
            .map(|(_, ev)| ev)
    }

    fn mark_with_hits(
        &mut self,
        frame: &BodyFrame,
        panel_hits: [bool; 2],
        mut trigger: impl FnMut(usize) -> Option<bool>,
    ) -> Option<(usize, ClientEvent)> {
        if frame.tape_mode {
            let hand = frame.hand.min(1);
            let armed = self.released[hand];
            let held = self.tape_held == Some(hand);
            if frame.probe.is_none() || panel_hits[hand] {
                self.released[hand] = false;
                self.tape_held = None;
                return None;
            }
            match trigger(hand) {
                Some(false) => {
                    self.released[hand] = true;
                    if held {
                        self.tape_held = None;
                        return Some((
                            hand,
                            ClientEvent::BodyTape {
                                body_tape: frame.sample,
                                held: false,
                            },
                        ));
                    }
                }
                Some(true) if armed && !held => {
                    self.released[hand] = false;
                    self.tape_held = Some(hand);
                    return Some((
                        hand,
                        ClientEvent::BodyTape {
                            body_tape: frame.sample,
                            held: true,
                        },
                    ));
                }
                Some(true) => {}
                None => {
                    self.released[hand] = false;
                    self.tape_held = None;
                }
            }
            return None;
        }

        self.tape_held = None;
        if frame.probe.is_none() || (frame.target.is_none() && !frame.allow_with_panel) {
            self.released = [false; 2];
            return None;
        }

        let hands: &[usize] = if frame.any_hand_trigger {
            &[0, 1]
        } else {
            &[frame.hand.min(1)]
        };
        let mut fired = None;
        for &hand in hands {
            if panel_hits[hand] {
                self.released[hand] = false;
                continue;
            }
            let armed = std::mem::take(&mut self.released[hand]);
            match trigger(hand) {
                Some(false) => self.released[hand] = true,
                Some(true) if armed && fired.is_none() => {
                    fired = Some((
                        hand,
                        ClientEvent::BodyMark {
                            body_mark: frame.sample,
                        },
                    ));
                }
                _ => {}
            }
        }
        if !frame.any_hand_trigger {
            self.released[1 - frame.hand.min(1)] = false;
        }
        fired
    }
}

type Position = Point<WorldSpace>;
type Direction = Vector<WorldSpace>;
type Transform = [[f32; 4]; 3];

fn meters([x, y, z]: [i32; 3]) -> Position {
    Position::new(x as f32 * 0.001, y as f32 * 0.001, z as f32 * 0.001)
}

fn segment(
    [a, b]: [[i32; 3]; 2],
    eye: Position,
    style: BoneStyle,
    previous_span: &mut Option<usize>,
) -> Option<WorldQuad> {
    let (a, b) = (meters(a), meters(b));
    let length = a.distance(b);
    if length < 0.001 {
        *previous_span = None;
        return None;
    }
    let center = a.lerp(b, 0.5);
    let x = (b - a).scale(length.recip());
    // Rotate only about the bone axis. Both joint centers stay fixed in room space.
    let mut y = (eye - center).cross(x);
    if y.length_sq() < 1e-10 {
        let up = if x.0[1].abs() < 0.9 {
            Direction::Y
        } else {
            Direction::X
        };
        y = up.cross(x);
    }
    let y = y.normalize_or_zero();
    let z = x.cross(y);
    let (span_index, image) = artwork::bone(length, style, *previous_span);
    *previous_span = Some(span_index);
    Some(WorldQuad {
        transform: std::array::from_fn(|i| [x.0[i], y.0[i], z.0[i], center.0[i]]),
        // The end dots are inset half a texture height from either edge.
        width_m: length * image.width as f32 / (image.width - image.height) as f32,
        image: QuadImage::Static(image),
        order: match style {
            BoneStyle::Physical | BoneStyle::Both => Order::Physical,
            BoneStyle::Game => Order::Game,
            BoneStyle::Tape => Order::Tool,
        },
    })
}

fn visible_quads<'a>(
    frame: &'a BodyFrame,
    view: &'a RoomView,
    spans: &'a mut BoneSpans,
) -> impl Iterator<Item = WorldQuad> + 'a {
    quads(frame, view.head, spans)
        .filter(|quad| view.visible(quad))
        .map(|quad| view.in_standing(quad))
}

fn quads<'a>(
    frame: &'a BodyFrame,
    head: Transform,
    spans: &'a mut BoneSpans,
) -> impl Iterator<Item = WorldQuad> + 'a {
    if spans.physical.len() != frame.segments.len() || spans.game.len() != frame.game.len() {
        spans.clear();
    }
    spans.physical.resize(frame.segments.len(), None);
    spans.game.resize(frame.game.len(), None);
    let eye = Position::new(head[0][3], head[1][3], head[2][3]);
    let marker = move |p, width_m, image: QuadImage, order| {
        let center = meters(p);
        let mut transform = head;
        for (row, value) in transform.iter_mut().zip(center.0) {
            row[3] = value;
        }
        WorldQuad {
            transform,
            width_m,
            image,
            order,
        }
    };
    let static_marker = move |p, width_m, image: &'static WorldTexture, order| {
        marker(p, width_m, QuadImage::Static(image), order)
    };
    let BoneSpans {
        physical: physical_spans,
        game: game_spans,
        tape,
    } = spans;
    let bones = (0..frame.segments.len().max(frame.game.len())).flat_map(move |i| {
        let physical = frame.segments.get(i).and_then(|&s| {
            let shared = frame
                .game
                .iter()
                .zip(game_spans.iter())
                .any(|(game, span)| span.is_none() && *game == s);
            let style = if shared {
                BoneStyle::Both
            } else {
                BoneStyle::Physical
            };
            segment(s, eye, style, &mut physical_spans[i])
        });
        let game = frame.game.get(i).and_then(|&s| {
            // Once separated, keep this slot even during a one-frame millimeter tie.
            // Otherwise every following handle changes artwork and the last marker blinks.
            let prev = &mut game_spans[i];
            if prev.is_none() && frame.segments.contains(&s) {
                return None;
            }
            segment(s, eye, BoneStyle::Game, prev)
        });
        [physical, game].into_iter().flatten()
    });
    let tape_seg = frame
        .tape
        .and_then(|t| segment(t, eye, BoneStyle::Tape, tape));
    let tape_anchor = frame
        .tape
        .map(|[start, _]| static_marker(start, 0.036, &artwork::TAPE_ANCHOR, Order::Tool));
    let tape_label = frame.tape.zip(frame.tape_mm).map(|([a, b], mm)| {
        let mid = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2 + 45, (a[2] + b[2]) / 2];
        marker(mid, 0.14, QuadImage::TapeLabel { mm }, Order::Tool)
    });
    let probe_tex = match frame.probe_status {
        ProbeStatus::Neutral => &*artwork::PROBE,
        ProbeStatus::Ok => &*artwork::PROBE_OK,
        ProbeStatus::Warn => &*artwork::PROBE_WARN,
        ProbeStatus::Error => &*artwork::PROBE_ERROR,
    };
    let probe_width = if frame.allow_with_panel { 0.026 } else { 0.015 };
    let rings = frame.rings.iter().map(move |ring| {
        let center = meters(ring.center);
        let flip = if eye.0[1] >= center.0[1] { 1.0 } else { -1.0 };
        let transform = [
            [1.0, 0.0, 0.0, center.0[0]],
            [0.0, 0.0, flip, center.0[1]],
            [0.0, -flip, 0.0, center.0[2]],
        ];
        let image = match ring.status {
            ProbeStatus::Neutral => &*artwork::RING_TARGET,
            ProbeStatus::Ok => &*artwork::RING_OK,
            ProbeStatus::Warn => &*artwork::RING_WARN,
            ProbeStatus::Error => &*artwork::RING_ERROR,
        };
        WorldQuad {
            transform,
            width_m: (ring.radius_mm.max(40) as f32 * 0.002),
            image: QuadImage::Static(image),
            order: Order::Tool,
        }
    });
    let tool =
        move |p, width, image: &'static WorldTexture| static_marker(p, width, image, Order::Tool);
    tape_seg
        .into_iter()
        .chain(tape_anchor)
        .chain(tape_label)
        .chain(rings)
        .chain(frame.target.map(|p| tool(p, 0.060, &artwork::TARGET)))
        .chain(frame.probe.map(|p| tool(p, probe_width, probe_tex)))
        .chain(
            frame
                .extra_probes
                .iter()
                .map(move |&p| tool(p, probe_width, probe_tex)),
        )
        .chain(frame.mark.map(|p| tool(p, 0.042, &artwork::MARK)))
        .chain(
            frame
                .bindings
                .iter()
                .map(move |&p| static_marker(p, 0.036, &artwork::BINDING, Order::Binding)),
        )
        .chain(bones)
        .chain(
            frame
                .measured
                .iter()
                .map(move |&p| static_marker(p, 0.027, &artwork::MEASURED, Order::Tracker)),
        )
        .chain(
            frame
                .estimated
                .iter()
                .map(move |&p| static_marker(p, 0.027, &artwork::ESTIMATED, Order::Tracker)),
        )
}
