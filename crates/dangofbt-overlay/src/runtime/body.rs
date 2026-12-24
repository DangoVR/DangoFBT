use std::ffi::{CStr, c_char, c_void};
use std::time::{Duration, Instant};

use artwork::BoneStyle;
use dangofbt_domain::{Point, Vector, WorldSpace};
use libloading::Library;
use openvr_overlay::Overlay;
use tracking::Tracking;
use world::{QuadImage, World, WorldQuad, WorldTexture};

use crate::{BodyFrame, ClientEvent, Panel, Surface};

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
    displayed: Option<(Instant, Transform)>,
    bone_spans: BoneSpans,
}

fn active(panel: &Panel, dashboard: bool, age: Duration) -> Option<&BodyFrame> {
    panel
        .body
        .as_ref()
        .filter(|_| panel.surface == Surface::Idle && !dashboard && age < MAX_AGE)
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
        let scene = (changed, view.room_to_standing);
        if self.displayed != Some(scene) {
            let layers =
                quads(frame, view.head, &mut self.bone_spans).map(|quad| view.in_standing(quad));
            if let Err(error) = standing.world.submit(overlay, layers) {
                eprintln!("OpenVR body overlay unavailable: {error}");
                self.hide();
                self.retry = Some(now + Duration::from_secs(1));
                return Ok(None);
            }
            self.displayed = Some(scene);
        }
        if Instant::now() >= deadline {
            self.hide();
            return Ok(None);
        }
        if let Some(event) = self
            .marker
            .mark(frame, |hand| standing.tracking.trigger(hand))
        {
            super::send(&event)?;
            overlay.pulse(frame.hand, true);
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
        self.marker.released = None;
        self.marker.tape_held = None;
    }
}

#[derive(Default)]
struct Marker {
    released: Option<usize>,
    tape_held: Option<usize>,
}

impl Marker {
    fn mark(
        &mut self,
        frame: &BodyFrame,
        trigger: impl FnOnce(usize) -> Option<bool>,
    ) -> Option<ClientEvent> {
        if frame.tape_mode {
            let armed = self.released == Some(frame.hand);
            let held = self.tape_held == Some(frame.hand);
            if frame.probe.is_none() {
                self.released = None;
                self.tape_held = None;
                return None;
            }
            match trigger(frame.hand) {
                Some(false) => {
                    self.released = Some(frame.hand);
                    if held {
                        self.tape_held = None;
                        return Some(ClientEvent::BodyTape {
                            body_tape: frame.sample,
                            held: false,
                        });
                    }
                }
                Some(true) if armed && !held => {
                    self.released = None;
                    self.tape_held = Some(frame.hand);
                    return Some(ClientEvent::BodyTape {
                        body_tape: frame.sample,
                        held: true,
                    });
                }
                Some(true) => {}
                None => {
                    self.released = None;
                    self.tape_held = None;
                }
            }
            return None;
        }

        self.tape_held = None;
        let armed = self.released.take() == Some(frame.hand);
        frame.probe?;
        frame.target?;
        match trigger(frame.hand) {
            Some(false) => self.released = Some(frame.hand),
            Some(true) if armed => {
                return Some(ClientEvent::BodyMark {
                    body_mark: frame.sample,
                });
            }
            _ => {}
        }
        None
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
    })
}

fn quads<'a>(
    frame: &'a BodyFrame,
    head: Transform,
    spans: &'a mut BoneSpans,
) -> impl Iterator<Item = WorldQuad> + 'a {
    spans.physical.resize(frame.segments.len(), None);
    spans.game.resize(frame.game.len(), None);
    let eye = Position::new(head[0][3], head[1][3], head[2][3]);
    let marker = move |p, width_m, image: QuadImage| {
        let center = meters(p);
        let mut transform = head;
        for (row, value) in transform.iter_mut().zip(center.0) {
            row[3] = value;
        }
        WorldQuad {
            transform,
            width_m,
            image,
        }
    };
    let static_marker = move |p, width_m, image: &'static WorldTexture| {
        marker(p, width_m, QuadImage::Static(image))
    };
    let estimated = frame
        .estimated
        .iter()
        .map(move |&p| static_marker(p, 0.027, &artwork::ESTIMATED));
    let measured = frame
        .measured
        .iter()
        .map(move |&p| static_marker(p, 0.027, &artwork::MEASURED));
    let physical = frame
        .segments
        .iter()
        .zip(spans.physical.iter_mut())
        .filter_map(move |(&s, prev)| {
            let style = if frame.game.contains(&s) {
                BoneStyle::Both
            } else {
                BoneStyle::Physical
            };
            segment(s, eye, style, prev)
        });
    let game = frame
        .game
        .iter()
        .zip(spans.game.iter_mut())
        .filter_map(move |(&s, prev)| {
            if frame.segments.contains(&s) {
                *prev = None;
                return None;
            }
            segment(s, eye, BoneStyle::Game, prev)
        });
    let tape_seg = frame
        .tape
        .and_then(|t| segment(t, eye, BoneStyle::Tape, &mut spans.tape));
    let tape_anchor = frame
        .tape
        .map(|[start, _]| static_marker(start, 0.036, &artwork::TAPE_ANCHOR));
    let tape_label = frame.tape.zip(frame.tape_mm).map(|([a, b], mm)| {
        let mid = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2 + 45, (a[2] + b[2]) / 2];
        marker(mid, 0.14, QuadImage::TapeLabel { mm })
    });
    physical
        .chain(game)
        .chain(measured)
        .chain(estimated)
        .chain(
            frame
                .bindings
                .iter()
                .map(move |&p| static_marker(p, 0.036, &artwork::BINDING)),
        )
        .chain(tape_seg)
        .chain(tape_anchor)
        .chain(tape_label)
        .chain(
            frame
                .target
                .map(|p| static_marker(p, 0.060, &artwork::TARGET)),
        )
        .chain(
            frame
                .probe
                .map(|p| static_marker(p, 0.015, &artwork::PROBE)),
        )
        .chain(frame.mark.map(|p| static_marker(p, 0.042, &artwork::MARK)))
}
