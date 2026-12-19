use std::ffi::{CStr, c_char, c_void};
use std::mem::{offset_of, size_of};

use openvr_overlay::TRACKING_UNIVERSE_STANDING as STANDING;

use super::{GetInterface, Transform, interface};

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

#[repr(C)]
struct SystemTable {
    _before_poses: [Slot; 11],
    poses: unsafe extern "system" fn(i32, f32, *mut TrackedPose, u32),
    _before_available: [Slot; 27],
    input_available: unsafe extern "system" fn() -> bool,
}

const _: () = {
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
}

impl Tracking {
    pub(super) fn new(get: GetInterface) -> Result<Self, String> {
        Ok(Self {
            system: interface(get, c"FnTable:IVRSystem_023")?.cast(),
            input: Input::guided(get),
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

    pub(super) fn standing_head(&self) -> Option<Transform> {
        let mut pose = TrackedPose::default();
        // SAFETY: The session owns IVRSystem. Device zero is the HMD.
        unsafe { ((*self.system).poses)(STANDING, 0.0, &mut pose, 1) };
        pose.tracked_matrix().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
