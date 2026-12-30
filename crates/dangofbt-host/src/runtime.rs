#[cfg(any(feature = "bridge-osc", feature = "bridge-vmc"))]
mod bridge_supervisor;
mod checklist;
mod handle;
mod saver;
mod server;
mod solver_worker;
#[cfg(test)]
mod tests;
#[cfg(all(
    test,
    feature = "transport-slimenrf-legacy",
    feature = "transport-slimenrf-v3"
))]
mod tests_hid;
#[cfg(all(
    test,
    any(feature = "bridge-solarxr-ipc", feature = "bridge-solarxr-ws")
))]
mod tests_solarxr;
#[cfg(all(test, feature = "transport-udp"))]
mod tests_udp;

pub use handle::EngineHandle;
pub use saver::PersistenceLockGuard;
pub use server::{RunningServer, ServerBuilder};
