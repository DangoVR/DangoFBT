//! VMC pose input/output UDP bridge, shared status state, and VRM offset parsing.

#![forbid(unsafe_code)]

mod pose;
mod vmc;

pub use dangofbt_protocol::vmc::VrmOffsets;
pub use pose::{VMC_THREAD_NAME, VmcPoseBridge, VmcPoseConfig};
pub use vmc::{VmcSharedState, VmcVrmStatus, parse_vrm_offsets};
