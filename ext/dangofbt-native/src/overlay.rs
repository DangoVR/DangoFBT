mod actions;
mod app;
mod display;
mod notifications;
#[cfg(any(windows, target_os = "linux"))]
mod supervisor;

#[cfg(any(windows, target_os = "linux"))]
pub(crate) use supervisor::Supervisor;

#[cfg(any(windows, target_os = "linux"))]
const PROCESS_ARG: &str = "--overlay";

#[cfg(any(windows, target_os = "linux"))]
pub(super) fn run_if_requested() {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new(PROCESS_ARG)) {
        return;
    }
    if let Err(err) = dangofbt_overlay::run(&args.collect::<Vec<_>>()) {
        eprintln!("SteamVR guidance: {err}");
        std::process::exit(1);
    }
    std::process::exit(0);
}

const RESULT_DWELL: std::time::Duration = std::time::Duration::from_secs(20);

use serde::{Deserialize, Serialize};

pub(crate) type Button = dangofbt_overlay::Button<Action>;
pub(crate) type Panel = dangofbt_overlay::Panel<Action>;
type Click = dangofbt_overlay::Click<Action>;
type Update = dangofbt_overlay::Update<Action>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Action {
    Pause,
    Resume,
    RetrySave,
    Retry,
    FullReset,
    Exit,
    Cancel,
    Replay,
    RepeatMotion,
    RetryUnapplied,
    Details,
    ArmSwap,
    DisarmSwap,
    UndoSwap,
    AutoBoneApply,
    AutoBoneDiscard,
    Previous,
    Next,
    Back,
    Settings,
    TogglePin,
    Decrease,
    Increase,
    Defaults,
}
