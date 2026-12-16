//! Native gamepad/controller polling and navigation state machine.
//!
//! Converts raw controller axes and buttons into discrete directional, confirm,
//! back, and section-switching actions with hysteresis and key-repeat timing
//! matching the upstream UI controller-navigation contract.

use std::collections::HashMap;
use std::time::{Duration, Instant};

const DEADZONE_ENTER: f32 = 0.35;
const DEADZONE_EXIT: f32 = 0.25;
/// How far the other axis must lead before a diagonal hold switches axis.
const AXIS_SWITCH_RATIO: f32 = 1.4;
const REPEAT_DELAY: Duration = Duration::from_millis(400);
const REPEAT_INTERVAL: Duration = Duration::from_millis(120);
#[cfg(any(target_os = "windows", target_os = "linux"))]
const RESCAN_INTERVAL: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GamepadAction {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Back,
    PrevSection,
    NextSection,
}

impl GamepadAction {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
            Self::Left => "left",
            Self::Right => "right",
            Self::Confirm => "confirm",
            Self::Back => "back",
            Self::PrevSection => "prevSection",
            Self::NextSection => "nextSection",
        }
    }
}

impl From<Direction> for GamepadAction {
    fn from(dir: Direction) -> Self {
        match dir {
            Direction::Up => Self::Up,
            Direction::Down => Self::Down,
            Direction::Left => Self::Left,
            Direction::Right => Self::Right,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RawGamepadSnapshot {
    pub dpad_up: bool,
    pub dpad_down: bool,
    pub dpad_left: bool,
    pub dpad_right: bool,
    pub confirm: bool,
    pub back: bool,
    pub prev_section: bool,
    pub next_section: bool,
    /// Left stick X axis in `[-1.0, 1.0]` (`+1.0` = right).
    pub axis_x: f32,
    /// Left stick Y axis in `[-1.0, 1.0]` (`+1.0` = down).
    pub axis_y: f32,
}

#[derive(Debug, Clone, Copy)]
struct HoldState {
    fired_at: Instant,
    repeating: bool,
}

/// Pure state machine translating raw controller frames into discrete nav actions.
#[derive(Debug, Default)]
pub struct GamepadStateMachine {
    stick_dir: Option<Direction>,
    held: HashMap<Direction, HoldState>,
    prev_confirm: bool,
    prev_back: bool,
    prev_prev_section: bool,
    prev_next_section: bool,
}

impl GamepadStateMachine {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Resolves left-stick X/Y axes into a cardinal direction with deadzone hysteresis.
    #[must_use]
    pub fn resolve_stick(ax_x: f32, ax_y: f32, prev: Option<Direction>) -> Option<Direction> {
        let ax = ax_x.abs();
        let ay = ax_y.abs();
        let mag = ax.max(ay);

        if mag < DEADZONE_EXIT {
            return None;
        }
        if mag < DEADZONE_ENTER && prev.is_none() {
            return None;
        }

        let was_horiz = matches!(prev, Some(Direction::Left | Direction::Right));
        let was_vert = matches!(prev, Some(Direction::Up | Direction::Down));
        let horiz = if was_horiz {
            ax * AXIS_SWITCH_RATIO >= ay
        } else if was_vert {
            ax >= ay * AXIS_SWITCH_RATIO
        } else {
            ax > ay
        };

        if horiz {
            Some(if ax_x > 0.0 {
                Direction::Right
            } else {
                Direction::Left
            })
        } else if ax_y > 0.0 {
            Some(Direction::Down)
        } else {
            Some(Direction::Up)
        }
    }

    pub fn update(&mut self, snapshot: &RawGamepadSnapshot, now: Instant) -> Vec<GamepadAction> {
        let mut actions = Vec::new();

        self.stick_dir = Self::resolve_stick(snapshot.axis_x, snapshot.axis_y, self.stick_dir);
        let dirs = [
            (
                Direction::Up,
                snapshot.dpad_up || self.stick_dir == Some(Direction::Up),
            ),
            (
                Direction::Down,
                snapshot.dpad_down || self.stick_dir == Some(Direction::Down),
            ),
            (
                Direction::Left,
                snapshot.dpad_left || self.stick_dir == Some(Direction::Left),
            ),
            (
                Direction::Right,
                snapshot.dpad_right || self.stick_dir == Some(Direction::Right),
            ),
        ];

        for (dir, active) in dirs {
            if !active {
                self.held.remove(&dir);
                continue;
            }
            match self.held.get_mut(&dir) {
                None => {
                    actions.push(GamepadAction::from(dir));
                    self.held.insert(
                        dir,
                        HoldState {
                            fired_at: now,
                            repeating: false,
                        },
                    );
                }
                Some(state) => {
                    let threshold = if state.repeating {
                        REPEAT_INTERVAL
                    } else {
                        REPEAT_DELAY
                    };
                    if now.saturating_duration_since(state.fired_at) >= threshold {
                        actions.push(GamepadAction::from(dir));
                        state.fired_at = now;
                        state.repeating = true;
                    }
                }
            }
        }

        if snapshot.confirm && !self.prev_confirm {
            actions.push(GamepadAction::Confirm);
        }
        if snapshot.back && !self.prev_back {
            actions.push(GamepadAction::Back);
        }
        if snapshot.prev_section && !self.prev_prev_section {
            actions.push(GamepadAction::PrevSection);
        }
        if snapshot.next_section && !self.prev_next_section {
            actions.push(GamepadAction::NextSection);
        }

        self.prev_confirm = snapshot.confirm;
        self.prev_back = snapshot.back;
        self.prev_prev_section = snapshot.prev_section;
        self.prev_next_section = snapshot.next_section;

        actions
    }
}

#[cfg(any(target_os = "windows", target_os = "linux"))]
fn stronger_axis(a: f32, b: f32) -> f32 {
    if a.abs() > b.abs() { a } else { b }
}

#[cfg(target_os = "windows")]
mod platform {
    use std::ffi::{CStr, c_char, c_void};
    use std::sync::OnceLock;
    use std::time::Instant;

    use super::{RESCAN_INTERVAL, RawGamepadSnapshot, stronger_axis};

    const ERROR_SUCCESS: u32 = 0;
    const XINPUT_MAX_COUNT: usize = 4;
    const XINPUT_DPAD_UP: u16 = 0x0001;
    const XINPUT_DPAD_DOWN: u16 = 0x0002;
    const XINPUT_DPAD_LEFT: u16 = 0x0004;
    const XINPUT_DPAD_RIGHT: u16 = 0x0008;
    const XINPUT_LEFT_SHOULDER: u16 = 0x0100;
    const XINPUT_RIGHT_SHOULDER: u16 = 0x0200;
    const XINPUT_A: u16 = 0x1000;
    const XINPUT_B: u16 = 0x2000;

    #[repr(C)]
    #[derive(Default)]
    struct XInputGamepad {
        w_buttons: u16,
        b_left_trigger: u8,
        b_right_trigger: u8,
        s_thumb_lx: i16,
        s_thumb_ly: i16,
        s_thumb_rx: i16,
        s_thumb_ry: i16,
    }

    #[repr(C)]
    #[derive(Default)]
    struct XInputState {
        dw_packet_number: u32,
        gamepad: XInputGamepad,
    }

    type XInputGetStateFn = unsafe extern "system" fn(u32, *mut XInputState) -> u32;

    unsafe extern "system" {
        fn LoadLibraryA(lp_lib_file_name: *const c_char) -> *mut c_void;
        fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const c_char) -> *mut c_void;
    }

    fn load_xinput() -> Option<XInputGetStateFn> {
        static FN: OnceLock<Option<XInputGetStateFn>> = OnceLock::new();
        *FN.get_or_init(|| {
            const DLLS: [&CStr; 3] = [c"xinput1_4.dll", c"xinput9_1_0.dll", c"xinput1_3.dll"];
            for dll in DLLS {
                // SAFETY: `dll` is a static NUL-terminated ASCII CStr; kernel32 returns null on failure.
                let module = unsafe { LoadLibraryA(dll.as_ptr()) };
                if module.is_null() {
                    continue;
                }
                // SAFETY: `module` is a valid loaded DLL handle and `c"XInputGetState"` is NUL-terminated.
                let proc = unsafe { GetProcAddress(module, c"XInputGetState".as_ptr()) };
                if !proc.is_null() {
                    // SAFETY: `XInputGetState` has ABI `extern "system" fn(u32, *mut XInputState) -> u32`.
                    let func: XInputGetStateFn = unsafe { std::mem::transmute(proc) };
                    return Some(func);
                }
            }
            None
        })
    }

    #[derive(Debug)]
    pub(super) struct Backend {
        connected: [bool; XINPUT_MAX_COUNT],
        last_scan: Option<Instant>,
    }

    impl Backend {
        pub(super) fn new() -> Self {
            Self {
                connected: [false; XINPUT_MAX_COUNT],
                last_scan: None,
            }
        }

        pub(super) fn sample(&mut self, now: Instant) -> RawGamepadSnapshot {
            let mut merged = RawGamepadSnapshot::default();
            let Some(get_state) = load_xinput() else {
                return merged;
            };
            let rescan = self
                .last_scan
                .is_none_or(|prev| now.saturating_duration_since(prev) >= RESCAN_INTERVAL);
            if rescan {
                self.last_scan = Some(now);
            }

            for (slot, slot_connected) in self.connected.iter_mut().enumerate() {
                if !*slot_connected && !rescan {
                    continue;
                }
                let mut state = XInputState::default();
                // SAFETY: `state` is properly aligned and zero-initialized `XInputState`.
                let rc = unsafe { get_state(slot as u32, &mut state) };
                if rc != ERROR_SUCCESS {
                    *slot_connected = false;
                    continue;
                }
                *slot_connected = true;
                let gp = &state.gamepad;
                merged.dpad_up |= gp.w_buttons & XINPUT_DPAD_UP != 0;
                merged.dpad_down |= gp.w_buttons & XINPUT_DPAD_DOWN != 0;
                merged.dpad_left |= gp.w_buttons & XINPUT_DPAD_LEFT != 0;
                merged.dpad_right |= gp.w_buttons & XINPUT_DPAD_RIGHT != 0;
                merged.confirm |= gp.w_buttons & XINPUT_A != 0;
                merged.back |= gp.w_buttons & XINPUT_B != 0;
                merged.prev_section |= gp.w_buttons & XINPUT_LEFT_SHOULDER != 0;
                merged.next_section |= gp.w_buttons & XINPUT_RIGHT_SHOULDER != 0;
                let ax_x = (f32::from(gp.s_thumb_lx) / 32768.0).clamp(-1.0, 1.0);
                // XInput Y is positive up; normalize to positive down.
                let ax_y = (-f32::from(gp.s_thumb_ly) / 32768.0).clamp(-1.0, 1.0);
                merged.axis_x = stronger_axis(merged.axis_x, ax_x);
                merged.axis_y = stronger_axis(merged.axis_y, ax_y);
            }
            merged
        }
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use std::fs::{File, OpenOptions};
    use std::io::{self, Read};
    use std::os::unix::fs::OpenOptionsExt;
    use std::time::Instant;

    use super::{RESCAN_INTERVAL, RawGamepadSnapshot, stronger_axis};

    const MAX_SLOTS: usize = 4;
    const JS_EVENT_BUTTON: u8 = 0x01;
    const JS_EVENT_AXIS: u8 = 0x02;
    const JS_EVENT_INIT: u8 = 0x80;

    #[cfg(any(
        target_arch = "x86_64",
        target_arch = "aarch64",
        target_arch = "x86",
        target_arch = "arm",
        target_arch = "riscv64"
    ))]
    const O_NONBLOCK: i32 = 0o4000;

    #[derive(Debug, Default)]
    struct DeviceState {
        file: Option<File>,
        snapshot: RawGamepadSnapshot,
    }

    #[derive(Debug)]
    pub(super) struct Backend {
        slots: [DeviceState; MAX_SLOTS],
        last_scan: Option<Instant>,
    }

    impl Backend {
        pub(super) fn new() -> Self {
            Self {
                slots: std::array::from_fn(|_| DeviceState::default()),
                last_scan: None,
            }
        }

        pub(super) fn sample(&mut self, now: Instant) -> RawGamepadSnapshot {
            let rescan = self
                .last_scan
                .is_none_or(|prev| now.saturating_duration_since(prev) >= RESCAN_INTERVAL);
            if rescan {
                self.last_scan = Some(now);
            }

            let mut merged = RawGamepadSnapshot::default();
            for (idx, slot) in self.slots.iter_mut().enumerate() {
                if slot.file.is_none() && rescan {
                    let path = format!("/dev/input/js{idx}");
                    let mut opts = OpenOptions::new();
                    opts.read(true);
                    #[cfg(any(
                        target_arch = "x86_64",
                        target_arch = "aarch64",
                        target_arch = "x86",
                        target_arch = "arm",
                        target_arch = "riscv64"
                    ))]
                    opts.custom_flags(O_NONBLOCK);
                    if let Ok(file) = opts.open(&path) {
                        slot.file = Some(file);
                        slot.snapshot = RawGamepadSnapshot::default();
                    }
                }

                let Some(file) = slot.file.as_mut() else {
                    continue;
                };

                let mut disconnect = false;
                let mut buf = [0_u8; 8];
                loop {
                    match file.read_exact(&mut buf) {
                        Ok(()) => {
                            let value = i16::from_le_bytes([buf[4], buf[5]]);
                            let kind = buf[6] & !JS_EVENT_INIT;
                            let number = buf[7];
                            match kind {
                                JS_EVENT_BUTTON => {
                                    let pressed = value != 0;
                                    match number {
                                        0 => slot.snapshot.confirm = pressed,
                                        1 => slot.snapshot.back = pressed,
                                        4 => slot.snapshot.prev_section = pressed,
                                        5 => slot.snapshot.next_section = pressed,
                                        _ => {}
                                    }
                                }
                                JS_EVENT_AXIS => match number {
                                    0 => {
                                        slot.snapshot.axis_x =
                                            (f32::from(value) / 32767.0).clamp(-1.0, 1.0);
                                    }
                                    1 => {
                                        slot.snapshot.axis_y =
                                            (f32::from(value) / 32767.0).clamp(-1.0, 1.0);
                                    }
                                    6 => {
                                        slot.snapshot.dpad_left = value < -16384;
                                        slot.snapshot.dpad_right = value > 16384;
                                    }
                                    7 => {
                                        slot.snapshot.dpad_up = value < -16384;
                                        slot.snapshot.dpad_down = value > 16384;
                                    }
                                    _ => {}
                                },
                                _ => {}
                            }
                        }
                        Err(err) if err.kind() == io::ErrorKind::WouldBlock => break,
                        Err(_) => {
                            disconnect = true;
                            break;
                        }
                    }
                }

                if disconnect {
                    slot.file = None;
                    slot.snapshot = RawGamepadSnapshot::default();
                    continue;
                }

                merged.dpad_up |= slot.snapshot.dpad_up;
                merged.dpad_down |= slot.snapshot.dpad_down;
                merged.dpad_left |= slot.snapshot.dpad_left;
                merged.dpad_right |= slot.snapshot.dpad_right;
                merged.confirm |= slot.snapshot.confirm;
                merged.back |= slot.snapshot.back;
                merged.prev_section |= slot.snapshot.prev_section;
                merged.next_section |= slot.snapshot.next_section;
                merged.axis_x = stronger_axis(merged.axis_x, slot.snapshot.axis_x);
                merged.axis_y = stronger_axis(merged.axis_y, slot.snapshot.axis_y);
            }
            merged
        }
    }
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
mod platform {
    use std::time::Instant;

    use super::RawGamepadSnapshot;

    #[derive(Debug)]
    pub(super) struct Backend;

    impl Backend {
        pub(super) fn new() -> Self {
            Self
        }

        pub(super) fn sample(&mut self, _now: Instant) -> RawGamepadSnapshot {
            RawGamepadSnapshot::default()
        }
    }
}

/// Platform-backed gamepad poller emitting discrete navigation actions.
#[derive(Debug)]
pub struct GamepadPoller {
    backend: platform::Backend,
    state: GamepadStateMachine,
}

impl Default for GamepadPoller {
    fn default() -> Self {
        Self::new()
    }
}

impl GamepadPoller {
    #[must_use]
    pub fn new() -> Self {
        Self {
            backend: platform::Backend::new(),
            state: GamepadStateMachine::new(),
        }
    }

    pub fn poll(&mut self) -> Vec<GamepadAction> {
        self.poll_at(Instant::now())
    }

    pub fn poll_at(&mut self, now: Instant) -> Vec<GamepadAction> {
        let raw = self.backend.sample(now);
        self.state.update(&raw, now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stick_deadzone_hysteresis_and_axis_switch() {
        assert_eq!(GamepadStateMachine::resolve_stick(0.20, 0.10, None), None);
        assert_eq!(
            GamepadStateMachine::resolve_stick(0.30, 0.0, Some(Direction::Right)),
            Some(Direction::Right)
        );
        assert_eq!(
            GamepadStateMachine::resolve_stick(0.20, 0.0, Some(Direction::Right)),
            None
        );
        // Diagonal hold keeps horizontal until vertical leads by AXIS_SWITCH_RATIO (1.4).
        assert_eq!(
            GamepadStateMachine::resolve_stick(0.60, 0.70, Some(Direction::Right)),
            Some(Direction::Right)
        );
        assert_eq!(
            GamepadStateMachine::resolve_stick(0.50, 0.80, Some(Direction::Right)),
            Some(Direction::Down)
        );
    }

    #[test]
    fn buttons_edge_trigger_and_direction_repeats_at_configured_cadence() {
        let mut sm = GamepadStateMachine::new();
        let t0 = Instant::now();

        let pressed = RawGamepadSnapshot {
            dpad_down: true,
            confirm: true,
            prev_section: true,
            ..Default::default()
        };
        assert_eq!(
            sm.update(&pressed, t0),
            vec![
                GamepadAction::Down,
                GamepadAction::Confirm,
                GamepadAction::PrevSection
            ]
        );

        // Held before repeat delay: no extra actions.
        assert!(
            sm.update(&pressed, t0 + Duration::from_millis(200))
                .is_empty()
        );
        // After 400ms delay: repeats Down once, buttons do not re-trigger.
        assert_eq!(
            sm.update(&pressed, t0 + Duration::from_millis(410)),
            vec![GamepadAction::Down]
        );
        // After 120ms repeat interval: repeats Down again.
        assert_eq!(
            sm.update(&pressed, t0 + Duration::from_millis(535)),
            vec![GamepadAction::Down]
        );
    }
}
