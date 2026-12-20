mod game;
mod http;
mod ipc;
mod osc;
mod pose;
mod recording;
#[cfg(test)]
mod tests;
mod vmc;
pub mod vrchat_trial;

pub use ipc::{desktop_ipc_compat_socket_path, desktop_ipc_socket_path};
pub use recording::BvhRecordingStatus;

pub(crate) use game::{GameRouting, GameRoutingState, LimbHistory};
pub(super) use http::{HttpConnection, MAX_HTTP_REQUEST, bind_tcp, serve_tcp};
#[cfg(any(windows, unix))]
pub(super) use ipc::DesktopIpc;
pub(super) use ipc::DesktopIpcWaker;
#[cfg(windows)]
pub(super) use ipc::has_explicit_socket_dir_env;
#[allow(
    unused_imports,
    reason = "used by crate::windows_ipc on Windows; preserve original bridges pub(super) surface"
)]
pub(super) use ipc::{PollInterest, is_ipc_compat_disabled, run_desktop_ipc};
pub(super) use osc::VrchatOscSharedState;
pub(super) use pose::{PoseBridge, pose_origin, pose_thread_name};
pub(super) use recording::{RecordingSink, recording_queue};
#[expect(
    unused_imports,
    reason = "preserve original bridges pub(super) re-export surface"
)]
pub(super) use recording::{RecordingWorker, open_unique_bvh_file};
pub(super) use vmc::{VmcSharedState, VmcVrmStatus};
