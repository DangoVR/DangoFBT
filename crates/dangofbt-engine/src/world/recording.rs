use std::collections::BTreeMap;
use std::fmt::Write;

use dangofbt_domain::RecordingAliases;

use super::{TOPOLOGY_CAPACITY, World};
use crate::{HostChecklistFacts, ImportedConfigPayload};

fn redact_profiles<T>(
    profiles: &mut BTreeMap<String, T>,
    aliases: &mut RecordingAliases,
    redact: fn(&mut T, &mut RecordingAliases),
) {
    *profiles = std::mem::take(profiles)
        .into_iter()
        .map(|(name, mut profile)| {
            redact(&mut profile, aliases);
            (aliases.profile(&name), profile)
        })
        .collect();
}

impl ImportedConfigPayload {
    pub(crate) fn redact_recording(&mut self, aliases: &mut RecordingAliases) {
        self.global.redact_recording(aliases);
        self.active_settings.redact_recording(aliases);
        self.active_user.redact_recording(aliases);
        self.devices.redact_recording(aliases);
        redact_profiles(
            &mut self.extra_settings_profiles,
            aliases,
            dangofbt_state::SettingsProfile::redact_recording,
        );
        redact_profiles(
            &mut self.extra_user_profiles,
            aliases,
            dangofbt_state::UserProfile::redact_recording,
        );
    }
}

impl HostChecklistFacts {
    pub(crate) fn redact_recording(&mut self, aliases: &mut RecordingAliases) {
        if let Some(networks) = &mut self.public_networks {
            for name in networks.iter_mut().flatten() {
                *name = aliases.network(name).into();
            }
        }
    }
}

impl World {
    pub(crate) fn recording_checkpoint(&mut self) -> Self {
        // The TSV journal is output only. A clip must not inherit raw samples from an earlier step.
        let journal = std::mem::take(&mut self.calibration.step_recorder);
        let state = self.clone();
        self.calibration.step_recorder = journal;
        state
    }

    pub(crate) fn redact_recording(&mut self, aliases: &mut RecordingAliases) {
        let profiles = &mut self.profiles;
        profiles.global.redact_recording(aliases);
        profiles.settings.redact_recording(aliases);
        profiles.user.redact_recording(aliases);
        profiles.devices.redact_recording(aliases);
        redact_profiles(
            &mut profiles.settings_profiles,
            aliases,
            dangofbt_state::SettingsProfile::redact_recording,
        );
        redact_profiles(
            &mut profiles.user_profiles,
            aliases,
            dangofbt_state::UserProfile::redact_recording,
        );
        for edit in profiles.profile_edits.values_mut() {
            edit.redact_recording(aliases);
        }
        self.trackers.redact_recording(aliases);
        self.dongles.redact_recording(aliases);
        for session in self.sessions.values_mut() {
            if let Some(dongle) = &mut session.dongle {
                dongle.0 = aliases.dongle(&dongle.0).into();
            }
        }
        self.handoff.redact_recording(aliases);
        self.host_checklist.redact_recording(aliases);
    }

    pub(crate) fn validate_recording(&self) -> Result<(), &'static str> {
        self.trackers.validate_recording()?;
        self.dongles.validate_recording()?;
        self.topology.validate_recording(TOPOLOGY_CAPACITY)?;
        self.validate_recording_telemetry()?;
        for (key, input) in &self.inputs {
            let channel = input.channel;
            if self.trackers.get(*key).is_none()
                || self
                    .sessions
                    .get(&channel.session)
                    .and_then(|session| session.channels.get(&channel.channel))
                    != Some(key)
            {
                return Err("invalid tracker input channel");
            }
        }
        if self
            .sessions
            .values()
            .map(|session| session.channels.len())
            .sum::<usize>()
            != self.inputs.len()
        {
            return Err("invalid session channel count");
        }
        Ok(())
    }

    pub(crate) fn recording_diagnostics(&self) -> String {
        let calibration = self.calibration_status();
        let mut text = format!(
            "Profile epoch {} · settings revision {} · saved {}\nTracking {} · continuous calibration {}\nReset {:?} · mounting {:?} · height {:?} · AutoBone {:?}",
            self.profiles.epoch.0,
            self.revisions.accepted_revision.0,
            self.revisions.durable_revision.0,
            if self.paused { "paused" } else { "active" },
            if self.continuous_calibration_bypassed {
                "bypassed"
            } else if self.profiles.continuous_calibration_enabled {
                "on"
            } else {
                "off"
            },
            self.calibration.resets.lifecycle(),
            calibration.step_mounting_status,
            calibration.height_status,
            calibration.autobone.phase
        );
        for row in self.trackers.iter() {
            let _ = write!(
                text,
                "\n#{}:{} · {:?} · ",
                row.key.slot, row.key.generation, row.status
            );
            if let Some(bone) = row.assigned_bone {
                let _ = write!(text, "{bone:?}");
            } else {
                text.push_str("unassigned");
            }
        }
        text
    }
}
