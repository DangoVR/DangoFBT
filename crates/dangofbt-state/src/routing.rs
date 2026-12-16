//! Bone routing for bridge transmission and the settings matrix.

use std::collections::BTreeMap;

use dangofbt_domain::{BONE_COUNT, Bone, ROUTE_DRIVER, ROUTE_VMC, ROUTE_VRCHAT, RoutingOutput};

use crate::SettingsProfile;
use crate::codec::{Object, Value};
use crate::config::{bone_name, parse_bone};
use Bone::*;
use RoutingOutput::{Driver, Vmc, VrChat};

pub const DRIVER_SUPPORTED_BONES: &[Bone] = &[
    UpperChest,
    LeftUpperArm,
    RightUpperArm,
    Hip,
    LeftUpperLeg,
    RightUpperLeg,
    LeftFoot,
    RightFoot,
    LeftShoulder,
    RightShoulder,
    LeftHand,
    RightHand,
];

pub const VRC_OSC_SUPPORTED_BONES: &[Bone] = &[
    // Numbered /tracking/trackers/{1..8}, in wire order.
    Hip,
    LeftFoot,
    RightFoot,
    LeftUpperLeg,
    RightUpperLeg,
    UpperChest,
    LeftUpperArm,
    RightUpperArm,
    // The remaining bones drive the mandatory toe parameters.
    LeftBigToe,
    LeftIndexToe,
    LeftMiddleToe,
    LeftRingToe,
    LeftLittleToe,
    RightBigToe,
    RightIndexToe,
    RightMiddleToe,
    RightRingToe,
    RightLittleToe,
];

pub const VMC_SUPPORTED_BONES: &[Bone] = &Bone::ALL;
pub const OVERRIDABLE_BONES: &[Bone] = &[LeftHand, RightHand];

/// Bones the output sends regardless of the user's picks.
pub const fn required_bones(output: RoutingOutput) -> &'static [Bone] {
    match output {
        Driver => &[],
        VrChat => VRC_OSC_SUPPORTED_BONES.split_at(8).1,
        Vmc => VMC_SUPPORTED_BONES,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoutingCell {
    Unsupported,
    Off,
    On,
    Required,
}

const OUTPUTS: [RoutingOutput; 3] = [Driver, VrChat, Vmc];
const ACCEPTED: [u8; BONE_COUNT] = per_bone([
    DRIVER_SUPPORTED_BONES,
    VRC_OSC_SUPPORTED_BONES,
    VMC_SUPPORTED_BONES,
]);
const REQUIRED: [u8; BONE_COUNT] = per_bone([
    required_bones(Driver),
    required_bones(VrChat),
    required_bones(Vmc),
]);

const fn per_bone(lists: [&[Bone]; 3]) -> [u8; BONE_COUNT] {
    let mut bits = [0; BONE_COUNT];
    let mut output = 0;
    while output < OUTPUTS.len() {
        let mut i = 0;
        while i < lists[output].len() {
            bits[lists[output][i].index()] |= OUTPUTS[output].bit();
            i += 1;
        }
        output += 1;
    }
    bits
}

const fn bone_mask(bones: &[Bone]) -> u64 {
    let mut mask = 0;
    let mut i = 0;
    while i < bones.len() {
        mask |= 1 << bones[i].index();
        i += 1;
    }
    mask
}

// Any physical tracker in a candidate's group makes that output bone eligible.
const CANDIDATES: [(Bone, u64); 8] = [
    (UpperChest, bone_mask(&[UpperChest, LowerChest])),
    (LeftUpperArm, bone_mask(&[LeftUpperArm, LeftLowerArm])),
    (RightUpperArm, bone_mask(&[RightUpperArm, RightLowerArm])),
    (
        Hip,
        bone_mask(&[Hip, LowerWaist, UpperWaist, LowerChest, UpperChest]),
    ),
    (LeftUpperLeg, bone_mask(&[LeftUpperLeg])),
    (RightUpperLeg, bone_mask(&[RightUpperLeg])),
    (LeftFoot, bone_mask(&[LeftFoot, LeftLowerLeg, LeftUpperLeg])),
    (
        RightFoot,
        bone_mask(&[RightFoot, RightLowerLeg, RightUpperLeg]),
    ),
];

fn output_name(output: RoutingOutput) -> &'static str {
    match output {
        Driver => "DRIVER",
        VrChat => "VRC_OSC",
        Vmc => "VMC",
    }
}

fn output_mask(value: &Value) -> u8 {
    let mut bits = 0;
    for name in value.as_array().expect("validated manual route") {
        let name = name.as_str().expect("validated output name");
        if let Some(output) = OUTPUTS.iter().find(|&&output| output_name(output) == name) {
            bits |= output.bit();
        }
    }
    bits
}

impl SettingsProfile {
    pub fn automatic_routing(&self) -> bool {
        self.flag("boneRoutingConfig", "automatic")
    }

    pub fn fallback_tracking(&self) -> bool {
        self.flag("boneRoutingConfig", "fallbackTracking")
    }

    pub fn driver_enabled(&self) -> bool {
        self.flag("driverConfig", "enabled")
    }

    pub fn driver_tracker_output(&self) -> bool {
        self.flag("driverConfig", "trackerOutput")
    }

    pub fn driver_send_velocity(&self) -> bool {
        self.flag("driverConfig", "sendVelocity")
    }

    pub fn driver_keep_output_on_exit(&self) -> bool {
        self.flag("driverConfig", "keepOutputOnExit")
    }

    pub fn driver_controller_tracking_fallback(&self) -> bool {
        self.flag("driverConfig", "controllerTrackingFallback")
    }

    pub fn driver_controller_tracking_fallback_pose_deadzone(&self) -> f32 {
        self.field("driverConfig", "controllerTrackingFallbackPoseDeadzone")
            .as_f32()
            .expect("validated controllerTrackingFallbackPoseDeadzone")
    }

    pub fn driver_controller_tracking_fallback_interpolation(&self) -> bool {
        self.flag("driverConfig", "controllerTrackingFallbackInterpolation")
    }

    pub fn driver_controller_tracking_fallback_interpolation_range(&self) -> f32 {
        self.field(
            "driverConfig",
            "controllerTrackingFallbackInterpolationRange",
        )
        .as_f32()
        .expect("validated controllerTrackingFallbackInterpolationRange")
    }

    /// Atomically validates and applies an explicit-presence driver settings patch.
    pub fn apply_driver_settings_patch(
        &mut self,
        patch: dangofbt_domain::DriverSettingsPatch,
    ) -> Result<bool, crate::ConfigError> {
        let next_dz = patch
            .controller_tracking_fallback_pose_deadzone
            .unwrap_or_else(|| self.driver_controller_tracking_fallback_pose_deadzone());
        let next_range = patch
            .controller_tracking_fallback_interpolation_range
            .unwrap_or_else(|| self.driver_controller_tracking_fallback_interpolation_range());
        crate::config::validate_driver_fallback_range(next_dz, next_range)?;

        let mut changed = false;
        if let Some(enabled) = patch.enabled
            && enabled != self.driver_enabled()
        {
            self.set_field("driverConfig", "enabled", enabled.into());
            changed = true;
        }
        if let Some(send_velocity) = patch.send_velocity
            && send_velocity != self.driver_send_velocity()
        {
            self.set_field("driverConfig", "sendVelocity", send_velocity.into());
            changed = true;
        }
        if let Some(fallback) = patch.controller_tracking_fallback
            && fallback != self.driver_controller_tracking_fallback()
        {
            self.set_field(
                "driverConfig",
                "controllerTrackingFallback",
                fallback.into(),
            );
            changed = true;
        }
        if let Some(dz) = patch.controller_tracking_fallback_pose_deadzone
            && (dz - self.driver_controller_tracking_fallback_pose_deadzone()).abs() > 1e-6
        {
            self.set_field(
                "driverConfig",
                "controllerTrackingFallbackPoseDeadzone",
                crate::config::float(dz)?,
            );
            changed = true;
        }
        if let Some(interp) = patch.controller_tracking_fallback_interpolation
            && interp != self.driver_controller_tracking_fallback_interpolation()
        {
            self.set_field(
                "driverConfig",
                "controllerTrackingFallbackInterpolation",
                interp.into(),
            );
            changed = true;
        }
        if let Some(range) = patch.controller_tracking_fallback_interpolation_range
            && (range - self.driver_controller_tracking_fallback_interpolation_range()).abs() > 1e-6
        {
            self.set_field(
                "driverConfig",
                "controllerTrackingFallbackInterpolationRange",
                crate::config::float(range)?,
            );
            changed = true;
        }
        Ok(changed)
    }

    pub fn vmc_enabled(&self) -> bool {
        self.flag("vmcConfig", "enabled")
    }

    fn route_entries(&self) -> impl Iterator<Item = (Bone, u8)> + '_ {
        self.field("boneRoutingConfig", "manualRoutes")
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(name, outputs)| {
                let bone = parse_bone(name)?;
                let bits = output_mask(outputs);
                (bits != 0).then_some((bone, bits))
            })
    }

    /// Stored picks, independent of bridge availability and routing mode.
    pub fn manual_routes(&self) -> BTreeMap<Bone, u8> {
        self.route_entries().collect()
    }

    pub fn manual_tracker_overlap(&self) -> bool {
        const BOTH: u8 = ROUTE_DRIVER | ROUTE_VRCHAT;
        self.route_entries()
            .any(|(bone, bits)| bits & ACCEPTED[bone.index()] & BOTH == BOTH)
    }

    /// Edits one output without clearing picks for another, even when both reach VRChat.
    pub fn set_manual_routing(
        &mut self,
        bones: &[Bone],
        output: RoutingOutput,
        enabled: bool,
    ) -> bool {
        let automatic = self.automatic_routing();
        let bit = output.bit();
        let name = output_name(output);
        let routes = self.field_mut("boneRoutingConfig", "manualRoutes");
        let mut changed = false;
        for &bone in bones {
            let i = bone.index();
            if ACCEPTED[i] & bit == 0
                || REQUIRED[i] & bit != 0
                || (automatic && !OVERRIDABLE_BONES.contains(&bone))
            {
                continue;
            }
            if enabled && *routes == Value::Null {
                *routes = Value::Object(Object::new());
            }
            let Some(routes) = routes.as_object_mut() else {
                continue;
            };
            let key = bone_name(bone);
            match routes.get_mut(key) {
                Some(Value::Array(outputs)) if enabled => {
                    if !outputs.iter().any(|item| item.as_str() == Some(name)) {
                        outputs.push(name.into());
                        changed = true;
                    }
                }
                Some(Value::Array(outputs)) => {
                    let len = outputs.len();
                    outputs.retain(|item| item.as_str() != Some(name));
                    if outputs.len() != len {
                        changed = true;
                        if outputs.is_empty() {
                            routes.remove(key);
                        }
                    }
                }
                None if enabled => {
                    routes.insert(key.to_owned(), Value::Array(vec![name.into()]));
                    changed = true;
                }
                None => (),
                _ => unreachable!("validated manual route"),
            }
        }
        changed
    }

    fn active_outputs(&self, driver: bool, vrc: bool, vmc: bool) -> u8 {
        (u8::from(driver && self.driver_tracker_output()) * ROUTE_DRIVER)
            | (u8::from(vrc) * ROUTE_VRCHAT)
            | (u8::from(vmc) * ROUTE_VMC)
    }

    fn requested_routes(&self, tracked: u64, active: u8) -> [u8; BONE_COUNT] {
        let mut routes = [0; BONE_COUNT];
        if self.automatic_routing() {
            // All eight candidates are accepted by both members of the priority chain.
            let primary = if active & ROUTE_DRIVER != 0 {
                ROUTE_DRIVER
            } else {
                active & ROUTE_VRCHAT
            };
            if primary != 0 {
                for (candidate, group) in CANDIDATES {
                    if tracked & group != 0 {
                        routes[candidate.index()] = primary;
                    }
                }
            }
            if let Some(manual) = self.field("boneRoutingConfig", "manualRoutes").as_object() {
                for &hand in OVERRIDABLE_BONES {
                    if let Some(outputs) = manual.get(bone_name(hand)) {
                        routes[hand.index()] = output_mask(outputs);
                    }
                }
            }
        } else {
            for (bone, bits) in self.route_entries() {
                routes[bone.index()] = bits;
            }
        }
        routes
    }

    /// Routes actually sent; `tracked_physical_bones` uses `1 << Bone::index()`.
    pub fn effective_routes(
        &self,
        tracked_physical_bones: u64,
        driver_active: bool,
        vrc_active: bool,
        vmc_active: bool,
    ) -> [u8; BONE_COUNT] {
        let active = self.active_outputs(driver_active, vrc_active, vmc_active);
        if active == 0 {
            return [0; BONE_COUNT];
        }
        let mut routes = self.requested_routes(tracked_physical_bones, active);
        for (i, bits) in routes.iter_mut().enumerate() {
            *bits = ((*bits & ACCEPTED[i]) | REQUIRED[i]) & active;
        }
        routes
    }

    /// Intended routes, including required and manually selected cells on inactive outputs.
    /// Automatically selected cells follow the live Driver → VRChat priority chain.
    pub fn routing_matrix(
        &self,
        tracked_physical_bones: u64,
        driver_active: bool,
        vrc_active: bool,
        vmc_active: bool,
    ) -> [[RoutingCell; 3]; BONE_COUNT] {
        let active = self.active_outputs(driver_active, vrc_active, vmc_active);
        let routes = self.requested_routes(tracked_physical_bones, active);
        std::array::from_fn(|i| {
            OUTPUTS.map(|output| {
                let bit = output.bit();
                if ACCEPTED[i] & bit == 0 {
                    RoutingCell::Unsupported
                } else if REQUIRED[i] & bit != 0 {
                    RoutingCell::Required
                } else if routes[i] & bit != 0 {
                    RoutingCell::On
                } else {
                    RoutingCell::Off
                }
            })
        })
    }
}

#[cfg(test)]
mod tests;
