mod actions;
mod display;
#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub(crate) use windows::Supervisor;

const RESULT_DWELL: std::time::Duration = std::time::Duration::from_secs(20);
