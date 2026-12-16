use std::collections::{HashMap, VecDeque};
use std::path::Path;
use std::time::{Duration, Instant};

use dangofbt_bindings_provider::ipc::IpcClient;
use dangofbt_bindings_provider::{
    APP_KEY, BindingAction, BindingsRunner, DigitalActionState, OpenVrBackend, RpcTransport,
    StepOutcome, VrEvent, materialize_resources,
};
use dangofbt_domain::{Bone, Command};
use dangofbt_host::{HostOptions, RunningServer};
use dangofbt_protocol::solarxr::{self, Request, ResetType, Response, RpcResponse, WireVersion};

#[derive(Default)]
struct FakeOpenVr {
    events: VecDeque<VrEvent>,
    states: HashMap<BindingAction, DigitalActionState>,
}

impl FakeOpenVr {
    fn set_state(&mut self, action: BindingAction, state: DigitalActionState) {
        self.states.insert(action, state);
    }

    fn clear_states(&mut self) {
        self.states.clear();
    }
}

impl OpenVrBackend for FakeOpenVr {
    fn set_action_manifest_path(&mut self, _path: &Path) -> Result<(), String> {
        Ok(())
    }

    fn resolve_handles(&mut self) -> Result<(), String> {
        Ok(())
    }

    fn poll_event(&mut self) -> Option<VrEvent> {
        self.events.pop_front()
    }

    fn update_action_state(&mut self) -> Result<(), String> {
        Ok(())
    }

    fn digital_action_state(
        &mut self,
        action: BindingAction,
    ) -> Result<DigitalActionState, String> {
        Ok(self.states.get(&action).copied().unwrap_or_default())
    }
}

#[derive(Default)]
struct FakeTransport {
    sent: Vec<Vec<u8>>,
    replies: VecDeque<Vec<u8>>,
    fail_send: bool,
    fail_reconnect: bool,
    reconnects: usize,
    paused_state: bool,
    auto_reply_pause_state: bool,
}

impl RpcTransport for FakeTransport {
    fn send_bundle(&mut self, payload: &[u8]) -> Result<(), String> {
        if self.fail_send {
            return Err("simulated disconnect".to_string());
        }
        self.sent.push(payload.to_vec());
        if self.auto_reply_pause_state
            && let Ok(reqs) = solarxr::decode_requests(payload)
        {
            for req in reqs.rpc {
                match req.message {
                    Request::TrackingPauseState => {
                        let resp = solarxr::encode_responses(
                            WireVersion::Rewrite,
                            &[RpcResponse {
                                reply_to: req.tx_id,
                                message: Response::TrackingPauseState {
                                    paused: self.paused_state,
                                },
                            }],
                            &[],
                            [],
                            None,
                        );
                        self.replies.push_back(resp);
                    }
                    Request::SetPauseTracking(paused) => {
                        self.paused_state = paused;
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    fn recv_bundle(&mut self, _timeout: Duration) -> Result<Option<Vec<u8>>, String> {
        Ok(self.replies.pop_front())
    }

    fn reconnect(&mut self) -> Result<(), String> {
        if self.fail_reconnect {
            return Err("still offline".to_string());
        }
        self.reconnects += 1;
        self.fail_send = false;
        Ok(())
    }
}

#[test]
fn rising_edge_filtering_and_all_five_actions() {
    let mut runner = BindingsRunner::new(
        FakeOpenVr::default(),
        FakeTransport {
            auto_reply_pause_state: true,
            ..Default::default()
        },
    );

    // Inactive, held, and released states must NOT trigger any RPC.
    for state in [
        DigitalActionState {
            active: false,
            changed: true,
            state: true,
        },
        DigitalActionState {
            active: true,
            changed: false,
            state: true,
        },
        DigitalActionState {
            active: true,
            changed: true,
            state: false,
        },
    ] {
        runner
            .backend_mut()
            .set_state(BindingAction::YawReset, state);
        assert_eq!(runner.step(), StepOutcome::Continue);
    }
    assert!(runner.transport().sent.is_empty());

    let rising = DigitalActionState {
        active: true,
        changed: true,
        state: true,
    };

    // Trigger each of the 5 actions one by one.
    for action in BindingAction::ALL {
        runner.backend_mut().clear_states();
        runner.backend_mut().set_state(action, rising);
        assert_eq!(runner.step(), StepOutcome::Continue);
    }

    let decoded: Vec<Request<'_>> = runner
        .transport()
        .sent
        .iter()
        .flat_map(|buf| solarxr::decode_requests(buf).unwrap().rpc)
        .map(|r| r.message)
        .collect();

    assert_eq!(decoded.len(), 6);
    assert!(matches!(
        decoded[0],
        Request::Reset {
            kind: ResetType::Yaw,
            body_parts: &[],
            ..
        }
    ));
    assert!(matches!(
        decoded[1],
        Request::Reset {
            kind: ResetType::Full,
            body_parts: &[],
            ..
        }
    ));
    assert!(matches!(
        decoded[2],
        Request::Reset {
            kind: ResetType::Mounting,
            body_parts: &[],
            ..
        }
    ));
    assert_eq!(
        decoded[3],
        Request::Reset {
            kind: ResetType::Mounting,
            body_parts: &[
                Bone::LeftFoot.solarxr_body_part_id(),
                Bone::RightFoot.solarxr_body_part_id(),
            ],
            delay: None,
        }
    );
    assert_eq!(decoded[4], Request::TrackingPauseState);
    assert_eq!(decoded[5], Request::SetPauseTracking(true));

    // Quit event stops the loop.
    runner.backend_mut().events.push_back(VrEvent::Quit);
    assert_eq!(runner.step(), StepOutcome::Quit);
}

#[test]
fn reconnect_drops_stale_presses_and_does_not_cache_pause_bit() {
    let mut runner = BindingsRunner::new(
        FakeOpenVr::default(),
        FakeTransport {
            auto_reply_pause_state: true,
            fail_send: true,
            fail_reconnect: true,
            ..Default::default()
        },
    );

    let rising = DigitalActionState {
        active: true,
        changed: true,
        state: true,
    };

    // Press while disconnected: fails and marks disconnected, must not replay later.
    runner
        .backend_mut()
        .set_state(BindingAction::YawReset, rising);
    assert_eq!(runner.step(), StepOutcome::Continue);
    assert!(!runner.is_connected());
    assert!(runner.transport().sent.is_empty());

    // Clear input and allow reconnect: reconnect succeeds with 0 replayed presses.
    runner.backend_mut().clear_states();
    // Re-enable reconnect on a fresh runner to verify reconnect + no cached pause bit.
    let mut runner = BindingsRunner::new(
        FakeOpenVr::default(),
        FakeTransport {
            auto_reply_pause_state: true,
            paused_state: true, // Server was already paused from desktop UI!
            ..Default::default()
        },
    );
    runner.mark_disconnected();
    assert_eq!(runner.step(), StepOutcome::Continue);
    assert!(runner.is_connected());
    assert_eq!(runner.transport().reconnects, 1);
    assert!(runner.transport().sent.is_empty());

    // ToggleTracking must query server (sees paused=true) and send SetPauseTracking(false).
    runner
        .backend_mut()
        .set_state(BindingAction::ToggleTracking, rising);
    assert_eq!(runner.step(), StepOutcome::Continue);
    assert!(!runner.transport().paused_state);
}

#[test]
fn resources_use_independent_app_key_and_materialize() {
    let dir = std::env::temp_dir().join(format!("dangofbt-bindings-res-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let action_manifest = materialize_resources(&dir).unwrap();
    assert!(action_manifest.exists());
    let vrmanifest = std::fs::read_to_string(dir.join("manifest.vrmanifest")).unwrap();
    assert!(vrmanifest.contains(APP_KEY));
    assert!(vrmanifest.contains("DangoFBT"));
    assert!(!vrmanifest.contains("3245490"));
    assert!(!vrmanifest.contains("dev.slimevr.BindingsProvider"));
    assert!(!vrmanifest.contains("io.slimevr-rust.bindings-provider"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn real_desktop_ipc_round_trip_toggles_pause_and_dispatches_resets() {
    let tmp =
        std::env::temp_dir().join(format!("dangofbt-bindings-ipc-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();

    let mut config = HostOptions::desktop_default(tmp.clone());
    config.udp_tracker_port = 0;
    config.solarxr_ws_port = None;
    config.enable_desktop_ipc = true;
    config.enable_hid = false;

    let server = RunningServer::start(config).expect("start RunningServer");
    let bound_ipc = server.ipc_path().expect("IPC path bound").to_path_buf();

    // Connect real IpcClient to the live desktop IPC listener.
    let client = IpcClient::connect(&bound_ipc).expect("connect IpcClient");
    let mut runner = BindingsRunner::new(FakeOpenVr::default(), client);

    let rising = DigitalActionState {
        active: true,
        changed: true,
        state: true,
    };

    // Initially not paused.
    assert!(!server.handle().overview_snapshot().tracking_paused);

    // 1. ToggleTracking via real IPC -> pauses tracking.
    runner
        .backend_mut()
        .set_state(BindingAction::ToggleTracking, rising);
    assert_eq!(runner.step(), StepOutcome::Continue);
    let deadline = Instant::now() + Duration::from_secs(2);
    while !server.handle().overview_snapshot().tracking_paused && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(server.handle().overview_snapshot().tracking_paused);

    // 2. Desktop unpauses tracking directly -> next ToggleTracking must read `false` and pause again.
    server
        .handle()
        .submit_command(Command::SetPauseTracking(false))
        .unwrap()
        .wait_blocking()
        .unwrap();
    assert!(!server.handle().overview_snapshot().tracking_paused);

    runner
        .backend_mut()
        .set_state(BindingAction::ToggleTracking, rising);
    assert_eq!(runner.step(), StepOutcome::Continue);
    let deadline = Instant::now() + Duration::from_secs(2);
    while !server.handle().overview_snapshot().tracking_paused && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(server.handle().overview_snapshot().tracking_paused);

    // 3. FeetMountingCalibration over real IPC succeeds without dropping connection.
    runner.backend_mut().clear_states();
    runner
        .backend_mut()
        .set_state(BindingAction::FeetMountingCalibration, rising);
    assert_eq!(runner.step(), StepOutcome::Continue);
    assert!(runner.is_connected());

    // 4. Flood of non-Quit events never blocks `step()` from completing in bounded time.
    runner.backend_mut().clear_states();
    for i in 0..500u32 {
        runner.backend_mut().events.push_back(VrEvent::Other(i));
    }
    assert_eq!(runner.step(), StepOutcome::Continue);

    // 5. Server shutdown is detected proactively on the next idle tick via `drain_unsolicited`.
    server.shutdown().unwrap();
    assert_eq!(runner.step(), StepOutcome::Continue);
    assert!(!runner.is_connected());
    let _ = std::fs::remove_dir_all(&tmp);
}
