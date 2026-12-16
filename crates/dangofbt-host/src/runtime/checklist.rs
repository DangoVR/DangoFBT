#[cfg(any(target_os = "linux", windows))]
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use dangofbt_engine::{AsyncOutcome, HostChecklistFacts, WorldInput};

use super::control::Control;
use super::handle::EngineHandle;
use super::types::VrchatOscTrackingDataState;

pub(super) fn run_host_checklist_observer(engine: &EngineHandle, control: &Control) {
    const POLL_INTERVAL: Duration = Duration::from_secs(3);

    let desktop_steamvr_supported = cfg!(any(target_os = "linux", windows));
    let mut last_facts: Option<HostChecklistFacts> = None;
    let mut cached_steamvr = crate::steamvr_status::SteamVrDriversReport::default();
    let mut steamvr_queried_this_session = false;
    let mut conflict_warned = false;
    let mut steamvr_exit_tracker =
        crate::steamvr_status::SteamVrExitTracker::new(Duration::from_secs(3));
    #[cfg(any(target_os = "linux", windows))]
    let mut bindings_supervisor = crate::bindings_provider::BindingsProviderSupervisor::new(
        Arc::clone(&engine.inner.bindings_provider_health),
        Arc::clone(&engine.inner.logs),
    );
    struct ObserverRunningGuard<'a>(&'a AtomicBool);
    impl Drop for ObserverRunningGuard<'_> {
        fn drop(&mut self) {
            self.0.store(false, Ordering::Release);
        }
    }
    engine
        .inner
        .observer_running
        .store(desktop_steamvr_supported, Ordering::Release);
    let _observer_guard = ObserverRunningGuard(&engine.inner.observer_running);
    let mut wake_gen = control.observer_wake_gen.load(Ordering::Acquire);

    loop {
        if control.is_stopping() {
            break;
        }
        let driver_enabled = engine.driver_enabled();
        let driver_connected = engine.calibration_status().driver_connected;
        let steamvr_pid = desktop_steamvr_supported
            .then(crate::steamvr_status::steamvr_process_pid)
            .flatten();
        let steamvr_process_running = steamvr_pid.is_some();
        engine
            .inner
            .steamvr_running
            .store(steamvr_process_running, Ordering::Release);
        if steamvr_exit_tracker.observe(steamvr_process_running, Instant::now()) {
            engine
                .inner
                .steamvr_exit_generation
                .fetch_add(1, Ordering::AcqRel);
            engine.log_buffer().info("steamvr", "SteamVR exited");
        }
        if !driver_enabled || !steamvr_process_running {
            cached_steamvr = crate::steamvr_status::SteamVrDriversReport::default();
            steamvr_queried_this_session = false;
        } else if (!driver_connected || !steamvr_queried_this_session)
            && let Ok(report) = crate::steamvr_status::fetch_steamvr_drivers()
        {
            if report.conflict_both_enabled && !conflict_warned {
                conflict_warned = true;
                engine.log_buffer().warn(
                        "steamvr",
                        format!(
                            "Both bundled ({}) and upstream ({}) SteamVR drivers are enabled; disable one to avoid duplicate virtual trackers",
                            crate::brand::BUNDLED_DRIVER_ID,
                            crate::steamvr_status::UPSTREAM_DRIVER_ID,
                        ),
                    );
            } else if !report.conflict_both_enabled {
                conflict_warned = false;
            }
            cached_steamvr = report;
            steamvr_queried_this_session = true;
        }

        #[cfg(any(target_os = "linux", windows))]
        {
            if engine
                .inner
                .bindings_provider_clear_override
                .swap(false, Ordering::AcqRel)
            {
                bindings_supervisor.clear_manual_override();
            }
            let pending_cmd = engine
                .inner
                .bindings_provider_cmd
                .lock()
                .ok()
                .and_then(|mut slot| slot.take())
                .filter(|pending| !pending.expired());
            let command = pending_cmd.as_ref().map(|pending| pending.command);
            if command == Some(crate::bindings_provider::BindingsProviderCommand::Disable) {
                engine
                    .inner
                    .bindings_provider_auto_start
                    .store(false, Ordering::Release);
            }
            bindings_supervisor.reconcile(engine, driver_enabled, steamvr_pid, command);
            if let Some((_, tx)) = pending_cmd.and_then(|pending| pending.reply) {
                let _ = tx.try_send(());
            }
        }

        let public_networks = crate::network_profile::query_public_networks();
        let vrchat_settings_valid = engine
            .vrc_warnings()
            .map(|warnings| warnings.iter().all(|w| w.valid || w.muted));
        let vrc_osc = engine.vrchat_osc_status();
        let osc_tracking_disabled_in_vrchat =
            vrc_osc.tracking_data_state == VrchatOscTrackingDataState::DisabledInVrchat;

        let facts = HostChecklistFacts {
            public_networks,
            vrchat_settings_valid,
            osc_tracking_disabled_in_vrchat,
            desktop_steamvr_supported,
            steamvr_driver_installed: cached_steamvr.compatible_driver_installed,
            steamvr_driver_blocked: cached_steamvr.compatible_driver_blocked_by_safe_mode,
            steamvr_driver_enabled_in_steamvr: cached_steamvr.compatible_driver_enabled,
            standable_installed: cached_steamvr.standable_installed,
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

        let wait_dur = if steamvr_exit_tracker.pending_exit() {
            Duration::from_millis(1500)
        } else {
            POLL_INTERVAL
        };
        if control.wait_stopping_or_wake(wait_dur, &mut wake_gen) {
            break;
        }
    }
}
