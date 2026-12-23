use std::time::Duration;
#[cfg(feature = "steamvr")]
use std::time::Instant;

use dangofbt_engine::{AsyncOutcome, HostChecklistFacts, WorldInput};
#[cfg(feature = "bridge-osc")]
use dangofbt_host_core::VrchatOscTrackingDataState;
use dangofbt_host_core::{Control, CoreHandle, network_profile};

use super::handle::EngineHandle;

pub(super) fn run_host_checklist_observer(engine: &EngineHandle, control: &Control) {
    const POLL_INTERVAL: Duration = Duration::from_secs(3);

    let desktop_steamvr_supported =
        cfg!(all(feature = "steamvr", any(target_os = "linux", windows)));
    let mut last_facts: Option<HostChecklistFacts> = None;

    #[cfg(feature = "steamvr")]
    let mut cached_steamvr = dangofbt_steamvr::SteamVrDriversReport::default();
    #[cfg(feature = "steamvr")]
    let mut steamvr_queried_this_session = false;
    #[cfg(feature = "steamvr")]
    let mut conflict_warned = false;
    #[cfg(feature = "steamvr")]
    let mut steamvr_exit_tracker =
        dangofbt_steamvr::SteamVrExitTracker::new(Duration::from_secs(3));
    #[cfg(all(feature = "steamvr", any(target_os = "linux", windows)))]
    let mut bindings_supervisor = dangofbt_steamvr::BindingsProviderSupervisor::new(
        engine.services.bindings_provider.clone(),
        engine.core.log_buffer(),
    );

    struct ObserverRunningGuard<'a>(&'a CoreHandle);
    impl Drop for ObserverRunningGuard<'_> {
        fn drop(&mut self) {
            self.0.set_observer_running(false);
        }
    }
    engine.core.set_observer_running(desktop_steamvr_supported);
    let _observer_guard = ObserverRunningGuard(&engine.core);
    let mut wake_gen = control.observer_wake_gen();

    loop {
        if control.is_stopping() {
            break;
        }

        #[cfg(feature = "steamvr")]
        let (
            steamvr_driver_installed,
            steamvr_driver_blocked,
            steamvr_driver_enabled_in_steamvr,
            standable_installed,
            driver_enabled,
            steamvr_pid,
        ) = {
            let driver_enabled = engine.driver_enabled();
            let driver_connected = engine.calibration_status().driver_connected;
            let steamvr_pid = desktop_steamvr_supported
                .then(dangofbt_steamvr::steamvr_process_pid)
                .flatten();
            let steamvr_process_running = steamvr_pid.is_some();
            engine.core.set_steamvr_running(steamvr_process_running);
            if steamvr_exit_tracker.observe(steamvr_process_running, Instant::now()) {
                engine.core.bump_steamvr_exit_generation();
                engine.log_buffer().info("steamvr", "SteamVR exited");
            }
            if !driver_enabled || !steamvr_process_running {
                cached_steamvr = dangofbt_steamvr::SteamVrDriversReport::default();
                steamvr_queried_this_session = false;
            } else if (!driver_connected || !steamvr_queried_this_session)
                && let Ok(report) = dangofbt_steamvr::fetch_steamvr_drivers()
            {
                if report.conflict_both_enabled && !conflict_warned {
                    conflict_warned = true;
                    engine.log_buffer().warn(
                        "steamvr",
                        format!(
                            "Both bundled ({}) and upstream ({}) SteamVR drivers are enabled; disable one to avoid duplicate virtual trackers",
                            dangofbt_host_core::brand::BUNDLED_DRIVER_ID,
                            dangofbt_steamvr::UPSTREAM_DRIVER_ID,
                        ),
                    );
                } else if !report.conflict_both_enabled {
                    conflict_warned = false;
                }
                cached_steamvr = report;
                steamvr_queried_this_session = true;
            }
            (
                cached_steamvr.compatible_driver_installed,
                cached_steamvr.compatible_driver_blocked_by_safe_mode,
                cached_steamvr.compatible_driver_enabled,
                cached_steamvr.standable_installed,
                driver_enabled,
                steamvr_pid,
            )
        };
        #[cfg(not(feature = "steamvr"))]
        let (
            steamvr_driver_installed,
            steamvr_driver_blocked,
            steamvr_driver_enabled_in_steamvr,
            standable_installed,
        ) = (false, false, false, false);

        let public_networks = network_profile::query_public_networks();

        #[cfg(feature = "bridge-osc")]
        let (vrchat_settings_valid, osc_tracking_disabled_in_vrchat) = {
            let valid = engine
                .vrc_warnings()
                .map(|warnings| warnings.iter().all(|w| w.valid || w.muted));
            let disabled = engine.vrchat_osc_status().tracking_data_state
                == VrchatOscTrackingDataState::DisabledInVrchat;
            (valid, disabled)
        };
        #[cfg(not(feature = "bridge-osc"))]
        let (vrchat_settings_valid, osc_tracking_disabled_in_vrchat) = (None, false);

        let facts = HostChecklistFacts {
            public_networks,
            vrchat_settings_valid,
            osc_tracking_disabled_in_vrchat,
            desktop_steamvr_supported,
            steamvr_driver_installed,
            steamvr_driver_blocked,
            steamvr_driver_enabled_in_steamvr,
            standable_installed,
        };
        if last_facts.as_ref() != Some(&facts) {
            last_facts = Some(facts.clone());
            if control
                .admit(
                    WorldInput::AsyncCompleted(AsyncOutcome::HostChecklistUpdated(facts)),
                    false,
                )
                .is_err()
            {
                break;
            }
        }

        #[cfg(all(feature = "steamvr", any(target_os = "linux", windows)))]
        bindings_supervisor.poll(&engine.core, driver_enabled, steamvr_pid);

        #[cfg(all(feature = "steamvr", not(any(target_os = "linux", windows))))]
        let _ = (driver_enabled, steamvr_pid);

        #[cfg(feature = "steamvr")]
        let wait_dur = if steamvr_exit_tracker.pending_exit() {
            Duration::from_millis(1500)
        } else {
            POLL_INTERVAL
        };
        #[cfg(not(feature = "steamvr"))]
        let wait_dur = POLL_INTERVAL;

        if control.wait_stopping_or_wake(wait_dur, &mut wake_gen) {
            break;
        }
    }
}
