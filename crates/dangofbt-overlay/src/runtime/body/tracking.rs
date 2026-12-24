use std::ffi::{CStr, c_char, c_void};
use std::mem::{offset_of, size_of};
use std::path::Path;
use std::time::{Duration, Instant};

use openvr_chaperone::{default_chaperone_path_from, default_openvrpaths_path, search_universes};
use openvr_overlay::TRACKING_UNIVERSE_STANDING as STANDING;

use super::{GetInterface, Transform, WorldQuad, interface};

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
    _before_poses: [Slot; 11],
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
}

impl Tracking {
    pub(super) fn new(get: GetInterface) -> Result<Self, String> {
        Ok(Self {
            system: interface(get, c"FnTable:IVRSystem_023")?.cast(),
            input: Input::guided(get),
            room: None,
        })
    }

    pub(super) fn trigger(&self, hand: usize) -> Option<bool> {
        let input = self.input.as_ref()?;
        let &Some(source) = input.hands.get(hand)? else {
            return None;
        };
        // SAFETY: Both tables belong to the active overlay session.
        if !unsafe { ((*self.system).input_available)() } {
            return None;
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
            return None;
        }
        let mut click = Digital::default();
        // SAFETY: The nonzero source selects one hand. Digital matches the output ABI.
        let error =
            unsafe { (api.digital)(input.click, &mut click, size_of::<Digital>() as u32, source) };
        (error == 0 && click.active).then_some(click.down)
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
        Some(RoomView::new(head, &live, &calibration.room_to_raw))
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

/// Head pose and display transform for one frame of the physical skeleton.
pub(super) struct RoomView {
    pub(super) head: Transform,
    pub(super) room_to_standing: Transform,
}

impl RoomView {
    fn new(head: &Transform, raw_to_standing: &Transform, room_to_raw: &Transform) -> Self {
        let room_to_standing = compose(raw_to_standing, room_to_raw);
        Self {
            head: compose(&inverse(&room_to_standing), head),
            room_to_standing,
        }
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
        static IMAGE: WorldTexture = WorldTexture {
            width: 1,
            height: 1,
            rgba: Vec::new(),
        };
        let room_to_raw = StandingOrigin {
            translation: [1.0, 0.2, -2.0],
            yaw: std::f32::consts::FRAC_PI_2,
        }
        .to_raw();
        let head = [[1., 0., 0., 0.1], [0., 1., 0., 1.6], [0., 0., 1., -0.2]];
        let probe = WorldQuad {
            transform: [[1., 0., 0., 0.3], [0., 1., 0., 0.9], [0., 0., 1., -0.4]],
            width_m: 0.015,
            image: super::super::QuadImage::Static(&IMAGE),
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
            let view = RoomView::new(&display_head, &live, &room_to_raw);
            close(view.head, head);
            close(view.in_standing(probe).transform, expected);
        }
    }
}
