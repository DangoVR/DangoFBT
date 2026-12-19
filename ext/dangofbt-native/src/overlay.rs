mod actions;
mod app;
#[cfg(any(windows, target_os = "linux"))]
mod body;
mod display;
mod notifications;
#[cfg(any(windows, target_os = "linux"))]
mod supervisor;

#[cfg(any(windows, target_os = "linux"))]
pub(crate) use supervisor::Supervisor;

#[cfg(any(windows, target_os = "linux"))]
const PROCESS_ARG: &str = "--overlay";

#[cfg(windows)]
const OPENVR_ACCESS_DENIED: i32 = 5;

#[cfg(any(windows, target_os = "linux"))]
pub(super) fn run_if_requested() {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new(PROCESS_ARG)) {
        return;
    }
    let args = args.collect::<Vec<_>>();
    #[cfg(windows)]
    {
        use dangofbt_host::steamvr_status::{check_openvr_access, steamvr_process_pid};

        let mode = args.iter().find(|arg| *arg != "--centered");
        if mode.is_none_or(|arg| arg != "--preview") {
            match steamvr_process_pid() {
                Some(pid) => {
                    if let Err(err) = check_openvr_access(pid) {
                        eprintln!(
                            "SteamVR overlay (PID {}) cannot access vrserver PID {pid}: {err}",
                            std::process::id()
                        );
                        std::process::exit(if err.kind() == std::io::ErrorKind::PermissionDenied {
                            OPENVR_ACCESS_DENIED
                        } else {
                            1
                        });
                    }
                }
                None if mode.is_none_or(|arg| arg != "--show") => std::process::exit(1),
                None => {}
            }
        }
    }
    let code = match dangofbt_overlay::run(&args) {
        Ok(dangofbt_overlay::Exit::Finished) => 0,
        Ok(dangofbt_overlay::Exit::SteamVrQuit) => dangofbt_overlay::STEAMVR_QUIT_EXIT_CODE,
        Err(err) => {
            eprintln!("SteamVR guidance: {err}");
            1
        }
    };
    std::process::exit(code);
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
