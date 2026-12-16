use std::cell::Cell;
use std::ffi::{CStr, CString, c_char};
use std::mem::{offset_of, size_of};
use std::path::Path;
use std::time::Duration;

use super::{Geometry, STANDING, Slot};
use crate::pointer::Ray;

const IPC_ERROR: i32 = 7;

pub(super) type Matrix = [[f32; 4]; 3];
type GetHandle = unsafe extern "system" fn(*const c_char, *mut u64) -> i32;

// ValveSoftware/openvr v2.12.14, headers/openvr_capi.h: VR_IVRInput_FnTable (010).
#[repr(C)]
pub(super) struct InputTable {
    set_manifest: unsafe extern "system" fn(*const c_char) -> i32,
    action_set: GetHandle,
    action: GetHandle,
    source: GetHandle,
    update: unsafe extern "system" fn(*mut ActiveSet, u32, u32) -> i32,
    digital: unsafe extern "system" fn(u64, *mut Digital, u32, u64) -> i32,
    _analog: Slot,
    pose_relative_to_now:
        unsafe extern "system" fn(u64, i32, f32, *mut PoseAction, u32, u64) -> i32,
    _before_haptic: [Slot; 13],
    haptic: unsafe extern "system" fn(u64, f32, f32, f32, f32, u64) -> i32,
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
pub(super) struct TrackedPose {
    transform: Matrix,
    velocity: [f32; 3],
    angular_velocity: [f32; 3],
    result: i32,
    valid: bool,
    connected: bool,
}

impl TrackedPose {
    pub(super) fn matrix(&self) -> Option<&Matrix> {
        (self.valid && self.connected).then_some(&self.transform)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Hand {
    pub tip: Matrix,
    pub down: bool,
    pub changed: bool,
}

#[repr(C)]
#[derive(Default)]
struct PoseAction {
    active: bool,
    origin: u64,
    pose: TrackedPose,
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

const _: () = {
    assert!(offset_of!(InputTable, update) == 4 * size_of::<Slot>());
    assert!(offset_of!(InputTable, digital) == 5 * size_of::<Slot>());
    assert!(offset_of!(InputTable, pose_relative_to_now) == 7 * size_of::<Slot>());
    assert!(offset_of!(InputTable, haptic) == 21 * size_of::<Slot>());
    assert!(offset_of!(Digital, changed) == 17 && offset_of!(Digital, time) == 20);
    assert!(size_of::<ActiveSet>() == 32 && size_of::<TrackedPose>() == 80);
    assert!(size_of::<PoseAction>() == 96 && offset_of!(PoseAction, pose) == 16);
    assert!(size_of::<Digital>() == 24 && offset_of!(Digital, down) == 16);
};

pub(super) struct Input {
    api: *const InputTable,
    set: u64,
    aim: u64,
    click: u64,
    menu: Option<u64>,
    haptic: Option<u64>,
    hands: [u64; 2],
    updated: Cell<bool>,
    menu_released: Cell<bool>,
}

impl Input {
    /// # Safety
    /// `api` must be a live IVRInput_010 table until this input is dropped.
    pub(super) unsafe fn connect(api: *const InputTable, manifest: &Path) -> Result<Self, String> {
        let path =
            CString::new(manifest.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
        // SAFETY: The caller keeps the table alive for the session.
        let table = unsafe { &*api };
        // SteamVR's input service can still be starting when the overlay connects.
        for attempt in 0..3 {
            // SAFETY: OpenVR borrows this absolute UTF-8 path for the call.
            let error = unsafe { (table.set_manifest)(path.as_ptr()) };
            if error == 0 {
                break;
            }
            if error != IPC_ERROR || attempt == 2 {
                return Err(format!(
                    "SetActionManifestPath({}) failed (EVRInputError {error})",
                    manifest.display()
                ));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let handle = |get: GetHandle, name: &CStr| {
            let mut value = 0;
            // SAFETY: Each lookup takes a NUL-terminated path and writes one handle.
            let error = unsafe { get(name.as_ptr(), &mut value) };
            if error != 0 || value == 0 {
                return Err(format!(
                    "OpenVR handle {name:?} unavailable (EVRInputError {error})"
                ));
            }
            Ok(value)
        };
        Ok(Self {
            api,
            set: handle(table.action_set, c"/actions/guided")?,
            aim: handle(table.action, c"/actions/guided/in/aim")?,
            click: handle(table.action, c"/actions/guided/in/click")?,
            menu: handle(table.action, c"/actions/guided/in/menu").ok(),
            haptic: handle(table.action, c"/actions/guided/out/haptic").ok(),
            updated: Cell::new(false),
            menu_released: Cell::new(false),
            hands: [
                handle(table.source, c"/user/hand/left")?,
                handle(table.source, c"/user/hand/right")?,
            ],
        })
    }

    /// Refresh once per tick, even when no panel needs pointer samples.
    pub(super) fn menu_pressed(&self) -> bool {
        // Priority zero leaves the game's bindings active.
        let mut set = ActiveSet {
            set: self.set,
            ..Default::default()
        };
        // SAFETY: The overlay's session still owns this table.
        let api = unsafe { &*self.api };
        // SAFETY: The byte count and set count match the writable buffer.
        let updated = unsafe { (api.update)(&mut set, size_of::<ActiveSet>() as u32, 1) } == 0;
        self.updated.set(updated);

        let mut state = Digital::default();
        if updated && let Some(menu) = self.menu {
            // SAFETY: Zero accepts either hand. The output matches InputDigitalActionData_t.
            if unsafe { (api.digital)(menu, &mut state, size_of::<Digital>() as u32, 0) } != 0 {
                state.active = false;
            }
        }
        fresh_press(&self.menu_released, &state)
    }

    pub(super) fn pulse(&self, hand: usize, click: bool) {
        let (Some(action), Some(&source)) = (self.haptic, self.hands.get(hand)) else {
            return;
        };
        if !self.updated.get() {
            return;
        }
        let (duration, amplitude) = if click { (0.035, 0.55) } else { (0.012, 0.18) };
        // SAFETY: The nonzero source limits delivery to that hand's bound actuator.
        unsafe { ((*self.api).haptic)(action, 0.0, duration, 150.0, amplitude, source) };
    }

    pub(super) fn sample(&self) -> Option<[Option<Hand>; 2]> {
        if !self.updated.get() {
            return None;
        }
        // SAFETY: The overlay's session still owns this table.
        let api = unsafe { &*self.api };
        Some(self.hands.map(|hand| {
            let mut aim = PoseAction::default();
            let mut click = Digital::default();
            // SAFETY: Both buffers match the declared action types and use the same hand source.
            unsafe {
                if (api.pose_relative_to_now)(
                    self.aim,
                    STANDING,
                    0.0,
                    &mut aim,
                    size_of::<PoseAction>() as u32,
                    hand,
                ) != 0
                    || (api.digital)(self.click, &mut click, size_of::<Digital>() as u32, hand) != 0
                {
                    return None;
                }
            }
            Hand::from_actions(aim, click)
        }))
    }
}

fn fresh_press(released: &Cell<bool>, state: &Digital) -> bool {
    let was_released = released.replace(state.active && !state.down);
    was_released && state.active && state.down && state.changed
}

impl Hand {
    fn from_actions(aim: PoseAction, click: Digital) -> Option<Self> {
        if !aim.active || !click.active {
            return None;
        }
        Some(Self {
            tip: *aim.pose.matrix()?,
            down: click.down,
            changed: click.changed,
        })
    }

    pub(super) fn ray(&self, pose: &Matrix, panel: Geometry) -> Ray {
        Ray {
            point: project(pose, &self.tip, panel),
            down: self.down,
        }
    }
}

impl Geometry {
    pub(super) fn pose(self, head: &Matrix) -> Matrix {
        head.map(|[x, y, z, t]| [x, y, z, t + y * self.y + z * self.z])
    }
}

fn project(pose: &Matrix, tip: &Matrix, panel: Geometry) -> Option<[f32; 2]> {
    // Project onto the panel's basis columns. The controller points down -Z.
    let local = |axis: usize| {
        let mut origin = 0.0;
        let mut direction = 0.0;
        for (h, t) in pose.iter().zip(tip) {
            origin += h[axis] * (t[3] - h[3]);
            direction -= h[axis] * t[2];
        }
        (origin, direction)
    };
    let (z, dz) = local(2);
    if dz >= 0.0 || z <= 0.0 {
        return None;
    }
    let distance = -z / dz;
    let (x, dx) = local(0);
    let (y, dy) = local(1);
    let u = 0.5 + (x + distance * dx) / panel.width;
    let v = 0.5 - (y + distance * dy) / panel.height;
    ((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v)).then_some([u, v])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pointer::{HEADROOM, HEIGHT, Pointer, WIDTH};
    use dangofbt_overlay::{Button, Panel, Placement};

    #[test]
    fn menu_requires_a_fresh_press_after_startup_or_input_loss() {
        let released = Cell::new(false);
        let poll = |active, down, changed| {
            fresh_press(
                &released,
                &Digital {
                    active,
                    down,
                    changed,
                    ..Default::default()
                },
            )
        };
        assert!(!poll(true, true, true));
        assert!(!poll(true, false, true));
        assert!(poll(true, true, true));
        assert!(!poll(true, true, true));
        assert!(!poll(true, false, true));
        assert!(!poll(false, false, false));
        assert!(!poll(true, true, true));
        assert!(!poll(true, false, true));
        assert!(!poll(true, true, false));
        assert!(!poll(true, false, true));
        assert!(poll(true, true, true));
    }

    // Facing world -X with a translated tracking origin.
    const HEAD: Matrix = [
        [0.0, 0.0, 1.0, 2.0],
        [0.0, 1.0, 0.0, 1.6],
        [-1.0, 0.0, 0.0, 3.0],
    ];

    #[test]
    fn centered_panel_tracks_the_gaze_axis_and_trigger() {
        let panel = Geometry::new(true, Placement::default());
        let [u, v] = project(&panel.pose(&HEAD), &HEAD, panel).unwrap();
        assert!((u - 0.5).abs() < 0.001);
        assert!((v * HEIGHT as f32 - (HEADROOM + 250) as f32).abs() < 0.5);
        let mut tip = HEAD;
        tip[1][3] -= 0.115;
        let [u, v] = project(&panel.pose(&HEAD), &tip, panel).unwrap();
        let controls = Panel {
            buttons: vec![Button {
                action: String::from("exit"),
                label: String::new(),
            }],
            ..Panel::default()
        };
        let [left, top, right, bottom] = crate::pointer::controls(&controls).next().unwrap().1;
        assert!((left..right).contains(&(u * WIDTH as f32)));
        assert!((top..bottom).contains(&(v * HEIGHT as f32)));
    }

    #[test]
    fn scaled_cue_stays_on_its_adjusted_axis_at_both_distance_limits() {
        for (centered, distance_cm, height_cm, width_percent, cue_y, dx, expected_u) in [
            (true, 0, 40, 150, 0.30, 0.46, 0.75),
            (false, 300, -40, 50, -0.60, -0.079333, 0.25),
        ] {
            let panel = Geometry::new(
                centered,
                Placement {
                    distance_cm,
                    height_cm,
                    width_percent,
                    ..Placement::default()
                },
            );
            let mut tip = HEAD;
            tip[1][3] += cue_y;
            tip[2][2] = dx;
            let [u, v] = project(&panel.pose(&HEAD), &tip, panel).unwrap();
            assert!((u - expected_u).abs() < 0.001);
            assert!((v * HEIGHT as f32 - (HEADROOM + 250) as f32).abs() < 0.5);
        }
    }

    #[test]
    fn pinned_menu_and_guidance_share_the_same_ray_target() {
        let placement = Placement {
            pinned: true,
            height_cm: -10,
            ..Placement::default()
        };
        let menu = Geometry::new(true, placement);
        let cue = Geometry::new(false, placement);
        assert_eq!(
            project(&menu.pose(&HEAD), &HEAD, menu),
            project(&cue.pose(&HEAD), &HEAD, cue)
        );
    }

    #[test]
    fn resized_panel_accepts_edges_but_not_rays_outside_or_on_the_plane() {
        let panel = Geometry::new(
            false,
            Placement {
                width_percent: 120,
                distance_cm: 100,
                height_cm: 15,
                ..Placement::default()
            },
        );
        let head = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ];
        let mut tip = head;
        tip[1][3] = panel.y;
        for side in [-1.0, 1.0] {
            tip[0][3] = side * panel.width * 0.5;
            let [u, _] = project(&panel.pose(&head), &tip, panel).unwrap();
            assert!((u - (0.5 + side * 0.5)).abs() < 0.001);
            tip[0][3] += side * 0.001;
            assert!(project(&panel.pose(&head), &tip, panel).is_none());
        }
        tip[0][3] = 0.0;
        tip[2][3] = -1.0;
        assert!(project(&panel.pose(&head), &tip, panel).is_none());
    }

    #[test]
    fn original_lower_right_aim_still_clicks_exit() {
        let geometry = Geometry::new(false, Placement::default());
        let mut tip = HEAD;
        tip[0][3] = 1.5;
        tip[1][3] = 1.3;
        tip[2][3] = 2.716667;
        tip[0][2] = 0.9961;
        tip[1][2] = 0.0882;
        let point = project(&geometry.pose(&HEAD), &tip, geometry);
        let [u, v] = point.unwrap();
        assert!((u - 0.75).abs() < 0.001);
        assert!((v * HEIGHT as f32 - 735.0).abs() < 0.5);
        let buttons = ["retry", "full_reset", "exit"].map(|action| Button {
            action: action.to_owned(),
            label: String::new(),
        });
        let panel = Panel {
            buttons: buttons.into(),
            ..Panel::default()
        };
        let mut pointer = Pointer::default();
        let mut sample = |down| pointer.sample([Some(Ray { point, down }), None], &panel);
        sample(false);
        sample(true);
        assert_eq!(sample(false).1, Some(2));

        tip[0][2] = -1.0;
        assert!(project(&geometry.pose(&HEAD), &tip, geometry).is_none());
        tip[0][2] = 1.0;
        tip[0][3] = 0.4;
        assert!(project(&geometry.pose(&HEAD), &tip, geometry).is_none());
    }

    #[test]
    fn a_miss_preserves_pressed_state_but_input_loss_never_reports_release() {
        let sample = |valid, active| {
            let mut aim = PoseAction {
                active: true,
                pose: TrackedPose {
                    valid,
                    connected: true,
                    transform: HEAD,
                    ..Default::default()
                },
                ..Default::default()
            };
            aim.pose.transform[1][3] = 1.9;
            let click = Digital {
                active,
                down: active,
                ..Default::default()
            };
            Hand::from_actions(aim, click)
        };
        let panel = Geometry::new(false, Placement::default());
        let miss = sample(true, true).unwrap().ray(&panel.pose(&HEAD), panel);
        assert!(miss.down && miss.point.is_none());
        assert!(sample(true, false).is_none());
        assert!(sample(false, true).is_none());
    }
}
