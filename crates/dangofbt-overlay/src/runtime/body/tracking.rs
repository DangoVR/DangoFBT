use std::ffi::{CStr, c_char, c_void};
use std::mem::{offset_of, size_of};
use std::path::Path;
use std::time::{Duration, Instant};

use openvr_chaperone::{default_chaperone_path_from, default_openvrpaths_path, search_universes};
use openvr_overlay::TRACKING_UNIVERSE_STANDING as STANDING;

use super::{Direction, GetInterface, Transform, WorldQuad, interface};

type Slot = *const c_void;
type GetHandle = unsafe extern "system" fn(*const c_char, *mut u64) -> i32;

// OpenVR v2.12.14, openvr_capi.h: IVRInput_010 and IVRSystem_023.
#[repr(C)]
struct InputTable {
    _set_manifest: Slot,
    action_set: GetHandle,
    action: GetHandle,
    source: GetHandle,
    update: unsafe extern "system" fn(*mut ActiveSet, u32, u32) -> i32,
    digital: unsafe extern "system" fn(u64, *mut Digital, u32, u64) -> i32,
}

#[repr(C)]
#[derive(Default)]
struct ActiveSet {
    set: u64,
    device: u64,
    secondary: u64,
    padding: u32,
    priority: i32,
}

#[repr(C)]
#[derive(Default)]
struct TrackedPose {
    transform: Transform,
    velocity: [f32; 3],
    angular_velocity: [f32; 3],
    result: i32,
    valid: bool,
    connected: bool,
}

impl TrackedPose {
    fn tracked_matrix(&self) -> Option<&Transform> {
        const RUNNING_OK: i32 = 200;
        (self.valid
            && self.connected
            && self.result == RUNNING_OK
            && self.transform.iter().flatten().all(|v| v.is_finite()))
        .then_some(&self.transform)
    }
}

#[repr(C)]
#[derive(Default)]
struct Digital {
    active: bool,
    origin: u64,
    down: bool,
    changed: bool,
    time: f32,
}

const VR_EVENT_QUIT: u32 = 700;
const HMD: u32 = 0;

#[repr(C)]
#[derive(Default)]
struct Event {
    kind: u32,
    device: u32,
    age: f32,
    // VREvent_Data_t is eight-byte aligned on Windows and packed to four on Linux.
    #[cfg(windows)]
    data: [u64; 6],
    #[cfg(target_os = "linux")]
    data: [u32; 12],
}

#[repr(C)]
struct HmdMatrix34(Transform);

#[repr(C)]
struct SystemTable {
    _before_projection: [Slot; 2],
    projection_raw: unsafe extern "system" fn(i32, *mut f32, *mut f32, *mut f32, *mut f32),
    _compute_distortion: Slot,
    eye_to_head: unsafe extern "system" fn(i32) -> HmdMatrix34,
    _before_poses: [Slot; 6],
    poses: unsafe extern "system" fn(i32, f32, *mut TrackedPose, u32),
    _seated_to_standing: Slot,
    raw_to_standing: unsafe extern "system" fn() -> HmdMatrix34,
    _before_uint64: [Slot; 10],
    uint64_property: unsafe extern "system" fn(u32, i32, *mut i32) -> u64,
    _before_string: [Slot; 2],
    string_property: unsafe extern "system" fn(u32, i32, *mut c_char, u32, *mut i32) -> u32,
    _before_poll: Slot,
    poll_next_event: unsafe extern "system" fn(*mut Event, u32) -> bool,
    _before_available: [Slot; 9],
    input_available: unsafe extern "system" fn() -> bool,
    _before_ack: [Slot; 4],
    acknowledge_quit_exiting: unsafe extern "system" fn(),
}

const _: () = {
    #[cfg(windows)]
    assert!(size_of::<Event>() == 64 && offset_of!(Event, data) == 16);
    #[cfg(target_os = "linux")]
    assert!(size_of::<Event>() == 60 && offset_of!(Event, data) == 12);
    assert!(offset_of!(SystemTable, projection_raw) == 2 * size_of::<Slot>());
    assert!(offset_of!(SystemTable, eye_to_head) == 4 * size_of::<Slot>());
    assert!(offset_of!(SystemTable, raw_to_standing) == 13 * size_of::<Slot>());
    assert!(offset_of!(SystemTable, uint64_property) == 24 * size_of::<Slot>());
    assert!(offset_of!(SystemTable, string_property) == 27 * size_of::<Slot>());
    assert!(offset_of!(SystemTable, poll_next_event) == 29 * size_of::<Slot>());
    assert!(offset_of!(SystemTable, acknowledge_quit_exiting) == 44 * size_of::<Slot>());
    assert!(offset_of!(SystemTable, poses) == 11 * size_of::<Slot>());
    assert!(offset_of!(SystemTable, input_available) == 39 * size_of::<Slot>());
    assert!(offset_of!(InputTable, action_set) == size_of::<Slot>());
    assert!(offset_of!(InputTable, action) == 2 * size_of::<Slot>());
    assert!(offset_of!(InputTable, source) == 3 * size_of::<Slot>());
    assert!(offset_of!(InputTable, update) == 4 * size_of::<Slot>());
    assert!(offset_of!(InputTable, digital) == 5 * size_of::<Slot>());
    assert!(size_of::<ActiveSet>() == 32 && size_of::<TrackedPose>() == 80);
    assert!(size_of::<Digital>() == 24 && offset_of!(Digital, down) == 16);
};

struct Input {
    api: *const InputTable,
    set: u64,
    click: u64,
    hands: [Option<u64>; 2],
}

impl Input {
    fn guided(get: GetInterface) -> Option<Self> {
        let api = interface(get, c"FnTable:IVRInput_010")
            .ok()?
            .cast::<InputTable>();
        // SAFETY: The presentation loop keeps the session and library alive through drop.
        let table = unsafe { &*api };
        let handle = |get: GetHandle, name: &CStr| {
            let mut value = 0;
            // SAFETY: The action path is NUL-terminated and the handle output is writable.
            let error = unsafe { get(name.as_ptr(), &mut value) };
            (error == 0 && value != 0).then_some(value)
        };
        Some(Self {
            api,
            set: handle(table.action_set, c"/actions/guided")?,
            click: handle(table.action, c"/actions/guided/in/click")?,
            hands: [
                handle(table.source, c"/user/hand/left"),
                handle(table.source, c"/user/hand/right"),
            ],
        })
    }
}

pub(super) struct Tracking {
    system: *const SystemTable,
    input: Option<Input>,
    room: Option<Calibration>,
    optics: Option<Optics>,
}

impl Tracking {
    pub(super) fn new(get: GetInterface) -> Result<Self, String> {
        Ok(Self {
            system: interface(get, c"FnTable:IVRSystem_023")?.cast(),
            input: Input::guided(get),
            room: None,
            optics: None,
        })
    }

    pub(super) fn triggers(&self, wanted: [bool; 2]) -> [Option<bool>; 2] {
        let Some(input) = self.input.as_ref() else {
            return [None; 2];
        };
        if !wanted[0] && !wanted[1] {
            return [None; 2];
        }
        // SAFETY: Both tables belong to the active overlay session.
        if !unsafe { ((*self.system).input_available)() } {
            return [None; 2];
        }
        // poll_input reports menu presses, not update failures. Never sample a stale click.
        let mut set = ActiveSet {
            set: input.set,
            ..Default::default()
        };
        // SAFETY: The session owns IVRInput_010 and the buffer holds one active set.
        let api = unsafe { &*input.api };
        // SAFETY: The byte count and set count match the writable buffer.
        if unsafe { (api.update)(&mut set, size_of::<ActiveSet>() as u32, 1) } != 0 {
            return [None; 2];
        }
        let mut out = [None; 2];
        for hand in 0..2 {
            if !wanted[hand] {
                continue;
            }
            let Some(source) = input.hands[hand] else {
                continue;
            };
            let mut click = Digital::default();
            // SAFETY: The nonzero source selects one hand. Digital matches the output ABI.
            let error = unsafe {
                (api.digital)(input.click, &mut click, size_of::<Digital>() as u32, source)
            };
            out[hand] = (error == 0 && click.active).then_some(click.down);
        }
        out
    }

    pub(super) fn quit_requested(&mut self) -> bool {
        let mut event = Event::default();
        // SAFETY: Event matches this platform's VREvent_t layout.
        unsafe {
            let system = &*self.system;
            while (system.poll_next_event)(&mut event, size_of::<Event>() as u32) {
                if reference_changed(&event) {
                    self.room = None;
                }
                // IPD, lens distortion, display reconnect or an updated HMD.
                if matches!(event.kind, 105 | 110 | 1413)
                    || (event.device == HMD && matches!(event.kind, 100..=102))
                {
                    self.optics = None;
                }
                if event.kind == VR_EVENT_QUIT {
                    (system.acknowledge_quit_exiting)();
                    return true;
                }
            }
        }
        false
    }

    pub(super) fn room_view(&mut self) -> Option<RoomView> {
        let mut pose = TrackedPose::default();
        // SAFETY: The session owns IVRSystem. A single pose requests only the HMD.
        let system = unsafe { &*self.system };
        // SAFETY: `pose` holds one TrackedDevicePose_t.
        unsafe { (system.poses)(STANDING, 0.0, &mut pose, 1) };
        let head = pose.tracked_matrix()?;
        let now = Instant::now();
        if self
            .room
            .as_ref()
            .is_some_and(|c| c.retry.is_some_and(|at| at <= now))
        {
            self.room = None;
        }
        let calibration = self.room.get_or_insert_with(|| system.calibration(now));
        // SAFETY: IVRSystem_023 returns HmdMatrix34_t by value. Playspace movers can
        // change it without changing the saved chaperone or emitting a reset event.
        let live = unsafe { (system.raw_to_standing)() }.0;
        // Some drivers change projection without a corresponding lens event.
        let optics = self.optics.get_or_insert_with(|| system.optics(now));
        if now >= optics.refresh {
            *optics = system.optics(now);
        }
        Some(RoomView::new(
            head,
            &live,
            &calibration.room_to_raw,
            optics.eyes.as_ref(),
        ))
    }
}

struct Calibration {
    room_to_raw: Transform,
    retry: Option<Instant>,
}

// Match the driver's invalidation on chaperone changes, origin resets and HMD reconnects.
fn reference_changed(event: &Event) -> bool {
    matches!(event.kind, 800 | 801 | 804 | 808)
        || (event.device == HMD && matches!(event.kind, 100 | 101))
}

impl SystemTable {
    fn optics(&self, now: Instant) -> Optics {
        let [left, right] = [0, 1].map(|eye| {
            let mut raw = [0.; 4];
            let [l, r, t, b] = &mut raw;
            // SAFETY: EVREye is left (0) or right (1), with four distinct float outputs.
            let transform = unsafe {
                (self.projection_raw)(eye, l, r, t, b);
                (self.eye_to_head)(eye).0
            };
            Lens::new(transform, raw)
        });
        Optics {
            eyes: left.zip(right).map(|(l, r)| [l, r]),
            refresh: now + Duration::from_secs(1),
        }
    }

    fn hmd_string(&self, property: i32) -> Option<String> {
        let mut error = 0;
        // SAFETY: A null buffer requests the byte count including the terminator.
        let size =
            unsafe { (self.string_property)(HMD, property, std::ptr::null_mut(), 0, &mut error) };
        if size <= 1 {
            return None;
        }
        let mut bytes = vec![0; size as usize];
        // SAFETY: The property buffer holds exactly `size` writable bytes.
        let written = unsafe {
            (self.string_property)(HMD, property, bytes.as_mut_ptr().cast(), size, &mut error)
        };
        if error != 0 || written <= 1 || written > size {
            return None;
        }
        bytes.truncate(written as usize - 1);
        String::from_utf8(bytes).ok()
    }

    fn calibration(&self, now: Instant) -> Calibration {
        const CURRENT_UNIVERSE: i32 = 2004;
        const CHAPERONE_PATH: i32 = 2048;
        const CHAPERONE_JSON: i32 = 2095;
        let mut error = 0;
        // SAFETY: The HMD property is uint64 and the error output is writable.
        let id = unsafe { (self.uint64_property)(HMD, CURRENT_UNIVERSE, &mut error) };
        let origin = if error == 0 {
            let default = default_openvrpaths_path().and_then(|p| default_chaperone_path_from(&p));
            search_universes(
                id,
                self.hmd_string(CHAPERONE_JSON).as_deref(),
                self.hmd_string(CHAPERONE_PATH).as_deref().map(Path::new),
                default.as_deref(),
            )
        } else {
            None
        };
        // The feeder passes raw poses through until it resolves a nonzero universe.
        Calibration {
            room_to_raw: origin.unwrap_or_default().to_raw(),
            retry: (origin.is_none() && (error != 0 || id != 0))
                .then_some(now + Duration::from_secs(3)),
        }
    }
}

struct Optics {
    eyes: Option<[Lens; 2]>,
    refresh: Instant,
}

struct Lens {
    eye_to_head: Transform,
    slopes: [f32; 4],
}

fn column(matrix: &Transform, i: usize) -> Direction {
    Direction::new(matrix[0][i], matrix[1][i], matrix[2][i])
}

impl Lens {
    fn new(eye_to_head: Transform, [left, right, top, bottom]: [f32; 4]) -> Option<Self> {
        // OpenVR calls the -Y tangent "top" and the +Y tangent "bottom".
        let slopes = [-left, right, -top, bottom];
        if !slopes.iter().all(|s| s.is_finite() && *s > 0.)
            || !eye_to_head.iter().flatten().all(|v| v.is_finite())
        {
            return None;
        }
        let [x, y, z] = [0, 1, 2].map(|i| column(&eye_to_head, i));
        if (x.cross(y).dot(z) - 1.).abs() > 0.01 {
            return None;
        }
        Some(Self {
            eye_to_head,
            slopes,
        })
    }

    fn in_room(&self, head: &Transform) -> Frustum {
        let eye = compose(head, &self.eye_to_head);
        let [x, y, z, origin] = [0, 1, 2, 3].map(|i| column(&eye, i));
        // Rotate normals for head motion without taking tan(half-FOV + 5°) near 90°.
        const MARGIN: f32 = 0.087_488_666; // tan(5°)
        let inward = |axis: Direction, slope: f32| {
            axis.scale((1. - slope * MARGIN).max(0.)) - z.scale(slope + MARGIN)
        };
        let [left, right, down, up] = self.slopes;
        Frustum {
            origin,
            normals: [
                z.scale(-1.),
                inward(x, left),
                inward(x.scale(-1.), right),
                inward(y, down),
                inward(y.scale(-1.), up),
            ],
        }
    }
}

#[derive(PartialEq)]
struct Frustum {
    origin: Direction,
    normals: [Direction; 5],
}

/// Head pose and display transform for one frame of the physical skeleton.
#[derive(PartialEq)]
pub(super) struct RoomView {
    pub(super) head: Transform,
    pub(super) room_to_standing: Transform,
    eyes: Option<[Frustum; 2]>,
}

impl RoomView {
    fn new(
        head: &Transform,
        raw_to_standing: &Transform,
        room_to_raw: &Transform,
        lenses: Option<&[Lens; 2]>,
    ) -> Self {
        let room_to_standing = compose(raw_to_standing, room_to_raw);
        let head = compose(&inverse(&room_to_standing), head);
        Self {
            head,
            room_to_standing,
            eyes: lenses.map(|eyes| eyes.each_ref().map(|lens| lens.in_room(&head))),
        }
    }

    #[cfg(test)]
    pub(super) fn stereo(head: Transform, eye_to_head: [Transform; 2], raw: [[f32; 4]; 2]) -> Self {
        let identity = openvr_chaperone::StandingOrigin::default().to_raw();
        let [left, right] = [0, 1].map(|i| Lens::new(eye_to_head[i], raw[i]));
        let lenses = left.zip(right).map(|(l, r)| [l, r]);
        Self::new(&head, &identity, &identity, lenses.as_ref())
    }

    pub(super) fn visible(&self, quad: &WorldQuad) -> bool {
        let Some(eyes) = &self.eyes else {
            return true;
        };
        let center = column(&quad.transform, 3);
        let x = column(&quad.transform, 0).scale(quad.width_m * 0.5);
        let y = column(&quad.transform, 1).scale(quad.height_m() * 0.5);
        eyes.iter().any(|eye| {
            let offset = center - eye.origin;
            // Only reject if all four corners lie outside the same plane.
            eye.normals
                .iter()
                .all(|n| n.dot(offset) + n.dot(x).abs() + n.dot(y).abs() >= 0.)
        })
    }

    pub(super) fn in_standing(&self, mut quad: WorldQuad) -> WorldQuad {
        quad.transform = compose(&self.room_to_standing, &quad.transform);
        quad
    }
}

fn compose(a: &Transform, b: &Transform) -> Transform {
    a.map(|[x, y, z, t]| {
        let mut row = std::array::from_fn(|i| x * b[0][i] + y * b[1][i] + z * b[2][i]);
        row[3] += t;
        row
    })
}

fn inverse(m: &Transform) -> Transform {
    std::array::from_fn(|i| {
        let [x, y, z] = m.map(|row| row[i]);
        [x, y, z, -(x * m[0][3] + y * m[1][3] + z * m[2][3])]
    })
}

#[cfg(test)]
mod tests {
    use super::super::WorldTexture;
    use super::*;
    use openvr_chaperone::StandingOrigin;

    const IDENTITY: Transform = [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.]];
    const RAW: [f32; 4] = [-1., 1., -1., 1.];

    fn marker(x: f32, y: f32, z: f32) -> WorldQuad {
        static IMAGE: WorldTexture = WorldTexture {
            width: 1,
            height: 1,
            rgba: Vec::new(),
        };
        WorldQuad {
            transform: [[1., 0., 0., x], [0., 1., 0., y], [0., 0., 1., z]],
            width_m: 0.01,
            image: super::super::QuadImage::Static(&IMAGE),
            order: super::super::world::Order::Tool,
        }
    }

    #[test]
    fn asymmetric_frusta_keep_either_eye_and_use_openvr_vertical_tangents() {
        let raw = [[-1., 0.45, -0.4, 1.], [-0.45, 1., -0.4, 1.]];
        let view = RoomView::stereo(IDENTITY, [IDENTITY; 2], raw);
        for x in [-0.95, 0.95] {
            assert!(view.visible(&marker(x, 0., -1.)));
        }
        assert!(view.visible(&marker(0., 0.9, -1.)));
        assert!(!view.visible(&marker(0., -0.9, -1.)));
        assert!(!view.visible(&marker(1.4, 0., -1.)));
        assert!(!view.visible(&marker(0., 0., 0.1)));
    }

    #[test]
    fn ipd_and_cant_move_the_view_with_the_head() {
        let head = [[0., 0., 1., 1.], [0., 1., 0., 1.6], [-1., 0., 0., 2.]];
        let mut eyes = [IDENTITY; 2];
        eyes[0][0][3] = -0.032;
        eyes[1][0][3] = 0.032;
        let centered = RoomView::stereo(head, [IDENTITY; 2], [RAW; 2]);
        let parallel = RoomView::stereo(head, eyes, [RAW; 2]);
        let near = marker(0.9, 1.6, 1.86);
        assert!(!centered.visible(&near));
        assert!(parallel.visible(&near));
        let (s, c) = 20_f32.to_radians().sin_cos();
        eyes[1] = [[c, 0., -s, 0.032], [0., 1., 0., 0.], [s, 0., c, 0.]];
        let canted = RoomView::stereo(head, eyes, [RAW; 2]);
        let right = marker(0., 1.6, 0.3);
        assert!(!parallel.visible(&right));
        assert!(canted.visible(&right));
        assert!(!canted.visible(&marker(0., 1.6, 3.7)));
        assert!(canted != parallel);
    }

    #[test]
    fn motion_margin_and_oriented_extents_keep_partial_quads() {
        let view = RoomView::stereo(IDENTITY, [IDENTITY; 2], [RAW; 2]);
        assert!(view.visible(&marker(1.1, 0., -1.)));
        let mut edge = marker(1.35, 0., -1.);
        assert!(!view.visible(&edge));
        edge.width_m = 0.8;
        assert!(view.visible(&edge));
        edge.transform[0][3] = 0.;
        edge.transform[1][3] = 1.35;
        assert!(view.visible(&edge));

        static STRIP: WorldTexture = WorldTexture {
            width: 100,
            height: 1,
            rgba: Vec::new(),
        };
        // Both ends are outside the frustum, but the middle crosses the view.
        let mut long = WorldQuad {
            width_m: 1.,
            image: super::super::QuadImage::Static(&STRIP),
            ..marker(0., 0., -0.25)
        };
        assert!(view.visible(&long));
        long.transform[1][3] = 0.4;
        assert!(!view.visible(&long));
        long.transform = [[0., -1., 0., 0.], [1., 0., 0., 0.4], [0., 0., 1., -0.25]];
        assert!(view.visible(&long));
        long.transform = [[0., 0., 1., 0.], [0., 1., 0., 0.], [-1., 0., 0., 0.2]];
        assert!(view.visible(&long));
        long.transform[2][3] = 0.6;
        assert!(!view.visible(&long));
    }

    #[test]
    fn invalid_optics_in_one_eye_disable_culling() {
        let behind = marker(0., 0., 1.);
        for raw in [[0.; 4], [1., -1., -1., 1.], [-1., 1., f32::NAN, 1.]] {
            assert!(RoomView::stereo(IDENTITY, [IDENTITY; 2], [RAW, raw]).visible(&behind));
        }
        let mut invalid = IDENTITY;
        invalid[0][3] = f32::INFINITY;
        for eye in [invalid, [[0.; 4]; 3]] {
            assert!(RoomView::stereo(IDENTITY, [eye, IDENTITY], [RAW; 2]).visible(&behind));
        }
    }

    #[test]
    fn standing_overlays_require_a_connected_fully_tracked_head() {
        let mut head = TrackedPose {
            valid: true,
            connected: true,
            result: 200,
            transform: [[1., 0., 0., 0.], [0., 1., 0., 1.7], [0., 0., 1., 0.]],
            ..Default::default()
        };
        assert_eq!(head.tracked_matrix(), Some(&head.transform));
        head.result = 201;
        assert!(head.tracked_matrix().is_none());
        head.result = 200;
        head.connected = false;
        assert!(head.tracked_matrix().is_none());
        head.connected = true;
        head.valid = false;
        assert!(head.tracked_matrix().is_none());
        head.valid = true;
        head.transform[0][3] = f32::NAN;
        assert!(head.tracked_matrix().is_none());
    }

    fn close(actual: Transform, expected: Transform) {
        for (a, b) in actual.iter().flatten().zip(expected.iter().flatten()) {
            assert!((a - b).abs() < 1e-5, "{actual:?} != {expected:?}");
        }
    }

    #[test]
    #[ignore = "requires a tracked HMD, running SteamVR and the OpenVR library beside the test executable"]
    fn live_room_view_matches_raw_head() {
        use openvr_overlay::{Application, Config, Geometry, Overlay};

        let _overlay = Overlay::connect_as(
            Application::Background,
            Config {
                key: c"dev.dangovr.dangofbt.room-test",
                name: c"Room transform test",
                pixels: [1, 1],
                dashboard: None,
                input: None,
            },
            Geometry {
                width: 1.,
                height: 1.,
                y: 0.,
                z: -1.,
            },
            false,
        )
        .unwrap()
        .expect("SteamVR is shutting down");
        let (_library, get) = super::super::openvr().unwrap();
        let mut tracking = Tracking::new(get).unwrap();
        let view = tracking.room_view().expect("HMD not tracked");
        let mut raw = TrackedPose::default();
        // SAFETY: Origin 2 is TrackingUniverseRawAndUncalibrated. One pose requests the HMD.
        unsafe { ((*tracking.system).poses)(2, 0., &mut raw, 1) };
        let raw = raw.tracked_matrix().unwrap();
        let calibration = tracking.room.as_ref().unwrap();
        assert!(calibration.retry.is_none(), "room calibration unavailable");
        let projected = compose(&calibration.room_to_raw, &view.head);
        let error = projected
            .iter()
            .zip(raw)
            .map(|(a, b)| (a[3] - b[3]).powi(2))
            .sum::<f32>()
            .sqrt();
        eprintln!(
            "Room to standing: {:?}; HMD error {error} m",
            view.room_to_standing
        );
        assert!(error < 0.01);
    }

    #[test]
    fn playspace_motion_moves_the_probe_once_and_keeps_the_view_in_the_room() {
        let lenses = [RAW; 2].map(|raw| Lens::new(IDENTITY, raw).unwrap());
        let room_to_raw = StandingOrigin {
            translation: [1.0, 0.2, -2.0],
            yaw: std::f32::consts::FRAC_PI_2,
        }
        .to_raw();
        let head = [[1., 0., 0., 0.1], [0., 1., 0., 1.6], [0., 0., 1., -0.2]];
        let probe = WorldQuad {
            width_m: 0.015,
            ..marker(0.3, 0.9, -0.4)
        };
        let original = [[0., 0., -1., 2.], [0., 1., 0., 0.2], [1., 0., 0., 1.]];
        let shifted = [[0., 0., -1., 3.], [0., 1., 0., 0.6], [1., 0., 0., 0.5]];
        let turned = [[1., 0., 0., 2.], [0., 1., 0., 0.6], [0., 0., 1., -2.5]];
        for (live, display_head, expected) in [
            (original, head, probe.transform),
            (
                shifted,
                [[1., 0., 0., 1.1], [0., 1., 0., 2.], [0., 0., 1., -0.7]],
                [[1., 0., 0., 1.3], [0., 1., 0., 1.3], [0., 0., 1., -0.9]],
            ),
            (
                turned,
                [[0., 0., 1., 0.8], [0., 1., 0., 2.], [-1., 0., 0., -0.6]],
                [[0., 0., 1., 0.6], [0., 1., 0., 1.3], [-1., 0., 0., -0.8]],
            ),
            (original, head, probe.transform),
        ] {
            let view = RoomView::new(&display_head, &live, &room_to_raw, Some(&lenses));
            close(view.head, head);
            assert!(view.visible(&marker(0.1, 1.6, -1.)));
            assert!(!view.visible(&marker(0.1, 1.6, 1.)));
            close(view.in_standing(probe).transform, expected);
        }
    }
}
