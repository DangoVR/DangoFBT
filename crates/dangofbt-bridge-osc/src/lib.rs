//! VRChat OSC pose bridge, OSCQuery/mDNS discovery, binding trial, and VRChat config warnings.

#![deny(unsafe_code)]

pub mod osc;
pub mod oscquery_http;
pub mod pose;
pub mod vrc_warnings;
pub mod vrchat_trial;

pub use osc::VrchatOscSharedState;
pub use oscquery_http::{OSCQUERY_THREAD_NAME, OscQuery};
pub use pose::{
    VRCHAT_OSC_ORIGIN, VRCHAT_OSC_THREAD_NAME, VrchatOscBridgeConfig, VrchatOscPoseBridge,
    encode_vrchat,
};
pub use vrc_warnings::{
    VrcAvatarMeasurementType, VrcConfigValues, VrcSpineMode, VrcTrackerModel, VrcWarningKind,
    VrcWarningReport, VrcWarningValue, evaluate_vrc_warnings, parse_wine_user_reg,
    read_system_vrc_config,
};
