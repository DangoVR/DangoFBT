mod history;

use std::collections::VecDeque;
use std::io;
use std::path::Path;
use std::sync::{Arc, Mutex, Weak};
use std::thread;
use std::time::{Duration, Instant};

use dangofbt_host::{
    EngineHandle,
    recording::{Marker, TakePlayer},
};
use dangofbt_state::ConfigStore;
use dangofbt_viewport::{StagedSkeletonPose, camera::OrbitCamera};
use history::{Entry, History};
use nsh_core::JsonValue;
use serde_json::json;

use crate::viewport_presenter::{GameInputs, ViewportPresenter};

const FRAME: Duration = Duration::from_millis(25);
const STATUS: Duration = Duration::from_millis(100);
const BUILD: &str = concat!(
    env!("DANGOFBT_APP_VERSION"),
    " ",
    env!("DANGOFBT_BUILD_GIT_SHA")
);

// A surface may outlive the window that opened the file. It must not own the player.
static ACTIVE: Mutex<Weak<Mutex<Mailbox>>> = Mutex::new(Weak::new());

pub(crate) fn refresh_replay(
    presenter: &mut ViewportPresenter,
    inputs: &mut GameInputs,
    follower: Option<&mut OrbitCamera>,
) -> bool {
    let active = ACTIVE.lock().unwrap().upgrade();
    let state = active.as_ref().map(|mail| mail.lock().unwrap());
    let mut changed = false;
    let frame = state.as_ref().and_then(|s| s.frame(follower, &mut changed));
    let next = frame.map_or_else(GameInputs::default, |(_, inputs)| *inputs);
    changed |= *inputs != next;
    *inputs = next;
    presenter.stage_replay(frame.map(|(pose, _)| pose)) || changed
}

// B needs A's frozen pan center and solve even if decoding advances between surface draws.
pub(crate) fn share_replay(
    pose: Option<&StagedSkeletonPose>,
    inputs: GameInputs,
    camera: &OrbitCamera,
) {
    let active = ACTIVE.lock().unwrap().upgrade();
    if let Some(mail) = active {
        mail.lock().unwrap().presented = pose.map(|pose| ((*pose, inputs), camera.clone()));
    }
}

#[derive(Default)]
pub(super) struct MotionSession {
    replay: Arc<Mutex<Mailbox>>,
    capture_error: Option<String>,
    history: History,
}

impl Drop for MotionSession {
    fn drop(&mut self) {
        self.replay.lock().unwrap().close();
    }
}

fn output_path(mut path: String) -> Result<String, String> {
    if path.trim().is_empty() {
        return Err("Select a recording path".into());
    }
    if !Path::new(&path)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("dangofbt_rec"))
    {
        path.push_str(".dangofbt_rec");
    }
    Ok(path)
}

impl MotionSession {
    pub(super) fn request(
        &mut self,
        config: &ConfigStore,
        engine: Option<&EngineHandle>,
        action: &str,
        path: String,
        value: f64,
        end: f64,
    ) -> JsonValue {
        let mut mail = self.replay.lock().unwrap();
        if action == "markers" {
            return JsonValue::Array(std::mem::take(&mut mail.markers));
        }
        if !mail.completed.is_empty() {
            let completed = std::mem::take(&mut mail.completed);
            drop(mail);
            for entry in completed {
                self.history.remember(config, entry);
            }
            mail = self.replay.lock().unwrap();
        }
        let mut replay = match action {
            "recent" | "forget" => {
                drop(mail);
                if let Some(handle) = engine {
                    self.history.capture(config, &handle.capture_status());
                }
                return self
                    .history
                    .query(config, (action == "forget").then_some(&path));
            }
            "record" | "stop" => {
                let status = mail.status.clone();
                drop(mail);
                self.capture_error = engine
                    .ok_or_else(|| "Tracking server is offline".to_owned())
                    .and_then(|handle| {
                        if action == "record" {
                            self.history.capture(config, &handle.capture_status());
                            handle.start_capture(output_path(path)?.into(), BUILD.to_owned())
                        } else {
                            handle.stop_capture()
                        }
                    })
                    .err();
                status
            }
            _ => {
                let status = self.transport(&mut mail, action, path, value, end);
                drop(mail);
                status
            }
        };
        if replay.is_null() {
            replay = empty_status("closed", "", None);
        }
        let capture = if let Some(handle) = engine {
            let status = handle.capture_status();
            self.history.capture(config, &status);
            json!({"phase": status.phase, "elapsedMs": status.elapsed_ms, "path": status.path,
                "error": self.capture_error.as_ref().or(status.error.as_ref())})
        } else {
            json!({"phase": "idle", "elapsedMs": 0, "path": "", "error": self.capture_error})
        };
        JsonValue::Object(
            [
                (String::from("capture"), capture),
                (String::from("replay"), replay),
            ]
            .into_iter()
            .collect(),
        )
    }

    fn transport(
        &self,
        mail: &mut Mailbox,
        action: &str,
        path: String,
        value: f64,
        end: f64,
    ) -> JsonValue {
        let command = match action {
            "status" => return mail.status.clone(),
            "close" => {
                mail.close();
                return JsonValue::Null;
            }
            "open" => {
                mail.clear_take();
                mail.status = empty_status("loading", &path, None);
                *ACTIVE.lock().unwrap() = Arc::downgrade(&self.replay);
                if mail.worker.is_none() {
                    let mailbox = Arc::clone(&self.replay);
                    match thread::Builder::new()
                        .name("motion-replay".into())
                        .stack_size(32 * 1024 * 1024)
                        .spawn(move || run(&mailbox))
                    {
                        Ok(task) => mail.worker = Some(task.thread().clone()),
                        Err(err) => {
                            mail.status = empty_status("error", &path, Some(err.to_string()));
                            return mail.status.clone();
                        }
                    }
                }
                Action::Open(path)
            }
            _ if !matches!(mail.status["phase"].as_str(), Some("paused" | "playing")) => {
                return mail.status.clone();
            }
            "play" => Action::Play,
            "pause" => Action::Pause,
            "prev" | "next" => Action::Step(action == "next"),
            "speed" if value.is_finite() => Action::Speed(value.clamp(0.1, 4.0)),
            "seek" => Action::Seek(value as u64),
            "excerpt" => Action::Excerpt(path, value as u64, end as u64),
            _ => {
                let mut status = mail.status.clone();
                status["error"] = json!("Invalid playback action");
                return status;
            }
        };
        mail.enqueue(command);
        mail.status.clone()
    }
}

enum Action {
    Open(String),
    Close,
    Play,
    Pause,
    Step(bool),
    Seek(u64),
    Speed(f64),
    Excerpt(String, u64, u64),
}

type ReplayFrame = (StagedSkeletonPose, GameInputs);

#[derive(Default)]
struct Mailbox {
    worker: Option<thread::Thread>,
    queue: VecDeque<Action>,
    completed: Vec<Entry>,
    status: JsonValue,
    markers: Vec<JsonValue>,
    pose: Option<ReplayFrame>,
    presented: Option<(ReplayFrame, OrbitCamera)>,
}

impl Mailbox {
    fn frame(
        &self,
        follower: Option<&mut OrbitCamera>,
        changed: &mut bool,
    ) -> Option<&ReplayFrame> {
        let Some(camera) = follower else {
            return self.pose.as_ref();
        };
        let (frame, primary) = self.presented.as_ref()?;
        if *camera != *primary {
            camera.clone_from(primary);
            *changed = true;
        }
        Some(frame)
    }

    fn clear_take(&mut self) {
        self.markers.clear();
        self.pose = None;
        self.presented = None;
        self.queue.clear();
    }

    fn close(&mut self) {
        self.clear_take();
        self.status = JsonValue::Null;
        if self.worker.is_some() {
            self.enqueue(Action::Close);
        }
    }

    fn enqueue(&mut self, command: Action) {
        if matches!(command, Action::Seek(_)) && matches!(self.queue.back(), Some(Action::Seek(_)))
        {
            self.queue.pop_back();
        }
        if self.queue.len() >= 32 {
            self.status["error"] = json!("Playback queue full");
            return;
        }
        if matches!(command, Action::Excerpt(..)) {
            self.status["phase"] = json!("saving");
            self.status["error"] = JsonValue::Null;
        }
        self.queue.push_back(command);
        if let Some(worker) = &self.worker {
            worker.unpark();
        }
    }
}

fn empty_status(phase: &str, path: &str, error: Option<String>) -> JsonValue {
    json!({"phase": phase, "path": path, "positionMs": 0, "durationMs": 0, "speed": 1.0,
        "incomplete": false, "build": "", "platform": "", "trackerCount": 0,
        "events": [], "diagnostics": "", "error": error})
}

fn operation_label(raw: &str) -> Option<&str> {
    let Some((_, input)) = raw.split_once(" · ") else {
        return matches!(
            raw,
            "Yaw reset" | "Full reset" | "Mounting reset" | "BVH started" | "BVH stopped"
        )
        .then_some(raw);
    };
    if let Some(ticket) = input.strip_prefix('#') {
        let (_, command) = ticket.split_once(' ')?;
        return (!command.starts_with("Settings imported: ")
            && command != "AutoBone(QueryAvailability)")
            .then_some(command);
    }
    if input.starts_with("ButtonAction {") {
        return Some("Tracker button");
    }
    let (_, firmware) = input
        .strip_prefix("Tracker ")?
        .split_once(" · TrackerFirmwareEvent { ")?;
    let (_, kind) = firmware.split_once(", kind: ")?;
    if kind.starts_with("ButtonClickGroup {") {
        return kind.strip_suffix(" }");
    }
    let (sensor, _) = kind
        .strip_prefix("Calibration { kind: ")?
        .split_once(", auto_origin: false, event: Begin,")?;
    Some(sensor)
}

fn operation_markers(events: &[Marker]) -> Vec<JsonValue> {
    let mut markers: Vec<JsonValue> = Vec::new();
    for Marker { ms, label } in events {
        let Some(label) = operation_label(label) else {
            continue;
        };
        let kind = match label {
            "Reset(Yaw)" | "Yaw reset" => Some("reset-yaw"),
            "Reset(Full)" | "Full reset" => Some("reset-full"),
            "Reset(MountingStep)" | "Mounting reset" => Some("reset-mounting"),
            s if s.starts_with("Reset(MountingPose {") => Some("reset-mounting"),
            "StartHeightCalibration" | "StartEyeMeasurement" => Some("overlay-height-calibration"),
            s if s.starts_with("CalibrateGlove {") => Some("glove_calibration-title"),
            s if s.starts_with("ManualMounting {") || s.starts_with("ManualMountingAtEpoch {") => {
                Some("mounting_method-manual")
            }
            _ => None,
        };
        if let Some(kind) = kind {
            if label.ends_with(" reset")
                && markers
                    .iter()
                    .rev()
                    .take_while(|m| m["ms"] == *ms)
                    .any(|m| m["kind"] == kind)
            {
                continue;
            }
            markers.push(json!({"ms": ms, "label": label, "kind": kind}));
        } else {
            markers.push(json!({"ms": ms, "label": label}));
        }
    }
    markers
}

struct Playback {
    player: TakePlayer,
    path: String,
    speed: f64,
    anchor: Option<(Instant, u64)>,
}

impl Playback {
    fn apply(&mut self, command: Option<Action>) -> io::Result<Option<Entry>> {
        let player = &mut self.player;
        match command {
            Some(Action::Play) => {
                if player.position_ms() >= player.duration_ms() {
                    player.seek(0)?;
                }
                self.anchor = Some((Instant::now(), player.position_ms()));
            }
            Some(Action::Pause) => self.anchor = None,
            Some(Action::Seek(ms)) => {
                self.anchor = None;
                player.seek(ms.min(player.duration_ms()))?;
            }
            Some(Action::Step(forward)) => {
                self.anchor = None;
                player.step(forward)?;
            }
            Some(Action::Speed(speed)) => {
                self.speed = speed;
                if self.anchor.is_some() {
                    self.anchor = Some((Instant::now(), player.position_ms()));
                }
            }
            Some(Action::Excerpt(path, start, end)) => {
                self.anchor = None;
                let path = output_path(path).map_err(io::Error::other)?;
                player.excerpt(Path::new(&path), start, end)?;
                return Ok(Some(Entry {
                    path,
                    duration_ms: end - start,
                    recorded_at_ms: player.recording_time_ms(start),
                }));
            }
            None => {
                if let Some((start, position)) = self.anchor {
                    let elapsed = (start.elapsed().as_secs_f64() * 1000.0 * self.speed) as u64;
                    let target = position.saturating_add(elapsed).min(player.duration_ms());
                    player.seek(target)?;
                    if target == player.duration_ms() {
                        self.anchor = None;
                    }
                }
            }
            Some(Action::Open(_) | Action::Close) => unreachable!(),
        }
        Ok(None)
    }

    fn snapshot(&self, error: Option<String>) -> JsonValue {
        let player = &self.player;
        let position = player.position_ms();
        let events = player.events();
        let before = events.partition_point(|event| event.ms < position);
        let after = events.partition_point(|event| event.ms <= position);
        let markers = events[before.saturating_sub(4)..after.min(before + 8)]
            .iter()
            .chain(events[after..].iter().take(4))
            .map(|event| json!({"ms": event.ms, "label": event.label}))
            .collect();
        let mut status = json!({
            "phase": if self.anchor.is_some() { "playing" } else { "paused" },
            "path": self.path, "positionMs": position, "durationMs": player.duration_ms(),
            "speed": self.speed, "incomplete": player.incomplete(), "build": player.build(),
            "comparison": player.build() != BUILD || player.platform().split_once('-') != Some((std::env::consts::OS, std::env::consts::ARCH)),
            "platform": player.platform(), "trackerCount": player.tracker_count(),
            "diagnostics": player.diagnostics(), "error": error
        });
        status["events"] = JsonValue::Array(markers);
        status
    }
}

fn run(mailbox: &Mutex<Mailbox>) {
    let mut playback: Option<Playback> = None;
    let mut last_status = Instant::now();
    loop {
        let command = {
            let mut mail = mailbox.lock().unwrap();
            let command = mail.queue.pop_front();
            if command.is_none() && playback.is_none() {
                mail.worker = None;
                return;
            }
            command
        };
        if command.is_none() && playback.as_ref().is_some_and(|p| p.anchor.is_none()) {
            thread::park();
            continue;
        }
        let started = Instant::now();
        let requested = command.is_some();
        let mut error = None;
        let mut markers = None;
        let mut completed = None;
        match command {
            Some(Action::Close) => {
                playback = None;
                continue;
            }
            Some(Action::Open(path)) => {
                playback = None;
                match TakePlayer::open(Path::new(&path)) {
                    Ok(player) => {
                        markers = Some(operation_markers(player.events()));
                        completed = Some(Entry {
                            path: path.clone(),
                            duration_ms: player.duration_ms(),
                            recorded_at_ms: player.recording_time_ms(0),
                        });
                        playback = Some(Playback {
                            player,
                            path,
                            speed: 1.0,
                            anchor: None,
                        })
                    }
                    Err(err) => error = Some(empty_status("error", &path, Some(err.to_string()))),
                }
            }
            _ => {
                let Some(current) = playback.as_mut() else {
                    continue;
                };
                let exporting = matches!(command, Some(Action::Excerpt(..)));
                match current.apply(command) {
                    Ok(entry) => completed = entry,
                    Err(err) if exporting => error = Some(current.snapshot(Some(err.to_string()))),
                    Err(err) => {
                        error = Some(empty_status("error", &current.path, Some(err.to_string())));
                        playback = None;
                    }
                }
            }
        }
        let playing = playback.as_ref().is_some_and(|p| p.anchor.is_some());
        let status = error.or_else(|| {
            if requested || !playing || last_status.elapsed() >= STATUS {
                last_status = Instant::now();
                playback.as_ref().map(|p| p.snapshot(None))
            } else {
                None
            }
        });
        {
            let mut mail = mailbox.lock().unwrap();
            if let Some(entry) = completed {
                mail.completed.push(entry);
            }
            // A close or replacement submitted during decoding supersedes this result.
            if matches!(mail.queue.front(), Some(Action::Open(_) | Action::Close)) {
                continue;
            }
            if playback.is_none() {
                mail.clear_take();
            } else if !mail.queue.is_empty() {
                continue;
            }
            if let Some(markers) = markers {
                mail.markers = markers;
            }
            mail.pose = playback.as_ref().and_then(|p| {
                let pose = StagedSkeletonPose::from_pose_frame(p.player.pose()?);
                let (wrists, support) = p.player.game_inputs();
                let inputs = GameInputs {
                    wrists: wrists.map(|wrist| wrist.map(|w| w.position)),
                    support,
                };
                Some((pose, inputs))
            });
            if let Some(status) = status {
                mail.status = status;
            }
        }
        if playing {
            thread::park_timeout(FRAME.saturating_sub(started.elapsed()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::TestConfigDir;
    use super::*;

    #[test]
    fn second_view_joins_the_panned_camera_and_displayed_solve_not_the_next_decode() {
        use dangofbt_viewport::{CameraPreset, guide::GuideMotion};

        let first = GuideMotion::Step.sample(0.0);
        let next = GuideMotion::Step.sample(0.25);
        let mut camera = OrbitCamera::new(CameraPreset::DesktopSidebar, 1.7);
        let mut follower = camera.clone();
        camera.follow_pose(&first, Duration::ZERO);
        camera.on_pan(25.0, 30.0, 400.0);
        let mut inputs = GameInputs::default();
        inputs.support[0].knee = 0.8;
        let mut mail = Mailbox {
            pose: Some((next, GameInputs::default())),
            presented: Some(((first, inputs), camera.clone())),
            ..Default::default()
        };
        let mut changed = false;
        let (pose, paired) = mail.frame(Some(&mut follower), &mut changed).unwrap();
        assert!(changed);
        assert_eq!(follower, camera);
        assert_eq!(pose.bones, first.bones);
        assert_eq!(paired.support[0].knee, 0.8);
        assert_eq!(mail.frame(None, &mut changed).unwrap().0.bones, next.bones);
        mail.clear_take();
        assert!(mail.frame(Some(&mut follower), &mut changed).is_none());
    }

    fn event(ms: u64, label: &str) -> Marker {
        Marker {
            ms,
            label: label.into(),
        }
    }

    #[test]
    fn operations_keep_settings_and_device_resets_without_receipts_or_telemetry() {
        let markers = operation_markers(&[
            event(4, "10 · #1 Reset(Full)"),
            event(4, "11 · #2 skeleton.foo = \"a · b\""),
            event(4, "Command #1: applied r2"),
            event(4, "Full reset"),
            event(4, "Yaw reset"),
            event(4, "Yaw reset"),
            event(5, "12 · Tracker 1:2 · Ok"),
            event(6, "13 · Tracker 1:2 · lost 4 packets"),
            event(7, "14 · #3 AutoBone(QueryAvailability)"),
            event(8, "15 · #4 Settings imported: true"),
            event(9, "Skipped 1 pose slots"),
            event(10, "Save requested r2"),
            event(11, "16 · #5 Reset(MountingPose { parts: None })"),
            event(11, "Mounting reset"),
            event(12, "17 · #6 StartHeightCalibration"),
            event(13, "18 · #7 Reset(MountingStep)"),
            event(14, "19 · #8 SetPauseTracking(true)"),
            event(80000, "Full reset"),
        ]);
        assert_eq!(
            JsonValue::Array(markers),
            json!([
                {"ms":4,"label":"Reset(Full)","kind":"reset-full"},
                {"ms":4,"label":"skeleton.foo = \"a · b\""},
                {"ms":4,"label":"Yaw reset","kind":"reset-yaw"},
                {"ms":11,"label":"Reset(MountingPose { parts: None })","kind":"reset-mounting"},
                {"ms":12,"label":"StartHeightCalibration","kind":"overlay-height-calibration"},
                {"ms":13,"label":"Reset(MountingStep)","kind":"reset-mounting"},
                {"ms":14,"label":"SetPauseTracking(true)"},
                {"ms":80000,"label":"Full reset","kind":"reset-full"},
            ])
        );
    }

    #[test]
    fn tracker_operations_exclude_rest_and_automatic_calibration_reports() {
        let firmware = "3 · Tracker 1:2 · TrackerFirmwareEvent { source: Tracker, boot_nonce: 123, event_seq: 5, kind: ";
        let markers = operation_markers(&[
            event(
                1,
                &format!("{firmware}FusionRest {{ state: Rest, backend: Vqf }} }}"),
            ),
            event(
                2,
                &format!(
                    "{firmware}Calibration {{ kind: TcalBoot, auto_origin: true, event: Begin, outcome: None, operation_id: 2, phase: 1, detail: 0 }} }}"
                ),
            ),
            event(3, &format!("{firmware}ButtonClickGroup {{ count: 2 }} }}")),
            event(
                4,
                &format!(
                    "{firmware}Calibration {{ kind: MagManual, auto_origin: false, event: Begin, outcome: None, operation_id: 3, phase: 1, detail: 0 }} }}"
                ),
            ),
        ]);
        assert_eq!(
            JsonValue::Array(markers),
            json!([
                {"ms":3,"label":"ButtonClickGroup { count: 2 }"},
                {"ms":4,"label":"MagManual"},
            ])
        );
    }

    #[test]
    fn markers_survive_seeking_and_are_consumed_once_per_take() {
        let mut session = MotionSession::default();
        let dir = TestConfigDir::new();
        let config = ConfigStore::new(&dir.0);
        let request = |session: &mut MotionSession, action| {
            session.request(&config, None, action, String::new(), 60000.0, 0.0)
        };
        {
            let mut mail = session.replay.lock().unwrap();
            mail.status = empty_status("paused", "walk.dangofbt_rec", None);
            mail.markers = operation_markers(&[event(0, "Mounting reset")]);
        }
        request(&mut session, "seek");
        let status = request(&mut session, "status");
        assert!(status["replay"].get("markers").is_none());
        assert_eq!(
            request(&mut session, "markers"),
            json!([{"ms":0,"label":"Mounting reset","kind":"reset-mounting"}])
        );
        assert_eq!(request(&mut session, "markers"), json!([]));
        {
            let mut mail = session.replay.lock().unwrap();
            mail.markers = operation_markers(&[event(1, "Full reset")]);
            mail.clear_take();
        }
        assert_eq!(request(&mut session, "markers"), json!([]));
        session.replay.lock().unwrap().markers = operation_markers(&[event(2, "Yaw reset")]);
        request(&mut session, "close");
        assert_eq!(request(&mut session, "markers"), json!([]));
    }

    #[test]
    fn recent_takes_persist_in_usage_order_and_forget_only_removes_the_entry() {
        let dir = TestConfigDir::new();
        let config = ConfigStore::new(&dir.0);
        let mut session = MotionSession::default();
        let request = |session: &mut MotionSession, action, path| {
            session.request(&config, None, action, path, 0.0, 0.0)
        };
        let file = dir.0.join("Walk.dangofbt_rec");
        std::fs::write(&file, b"media").unwrap();
        let path = file.to_str().unwrap();
        let mut completed = vec![Entry {
            path: path.into(),
            duration_ms: 1,
            recorded_at_ms: 1_700_000_000_000,
        }];
        for i in 0..10 {
            completed.push(Entry {
                path: format!("{i}.dangofbt_rec"),
                duration_ms: i,
                recorded_at_ms: 1_700_000_000_000,
            });
        }
        completed.push(Entry {
            path: path.into(),
            duration_ms: 20,
            recorded_at_ms: 1_700_000_000_000,
        });
        completed.push(Entry {
            path: if cfg!(windows) {
                path.to_lowercase()
            } else {
                path.into()
            },
            duration_ms: 30,
            recorded_at_ms: 1_700_000_000_000,
        });
        session.replay.lock().unwrap().completed = completed;
        request(&mut session, "close", String::new());
        let mut fresh = MotionSession::default();
        let recent = request(&mut fresh, "recent", String::new());
        let entries = recent["entries"].as_array().unwrap();
        assert_eq!(entries.len(), 10);
        assert_eq!(entries[0]["durationMs"], 30);
        assert_eq!(entries[1]["path"], "9.dangofbt_rec");
        assert_eq!(entries[9]["path"], "1.dangofbt_rec");
        let after = request(&mut fresh, "forget", path.into());
        assert_eq!(after["entries"], json!(&entries[1..]));
        request(&mut session, "status", String::new());
        assert_eq!(request(&mut session, "recent", String::new()), after);
        assert_eq!(std::fs::read(file).unwrap(), b"media");
    }

    #[test]
    fn history_replaces_recording_time_for_the_same_path_and_duration() {
        let dir = TestConfigDir::new();
        let config = ConfigStore::new(&dir.0);
        let mut history = History::default();
        for ms in [1_700_000_000_000, 1_700_000_060_000] {
            history.remember(
                &config,
                Entry {
                    path: "walk.dangofbt_rec".into(),
                    duration_ms: 500,
                    recorded_at_ms: ms,
                },
            );
            assert_eq!(
                history.query(&config, None)["entries"],
                json!([{"path":"walk.dangofbt_rec","durationMs":500,"recordedAtMs":ms}])
            );
        }
    }

    #[test]
    fn failed_open_and_failed_capture_are_not_recent_and_saved_is_consumed_once() {
        use dangofbt_host::recording::CaptureStatus;

        let dir = TestConfigDir::new();
        let config = ConfigStore::new(&dir.0);
        let mut session = MotionSession::default();
        let missing = dir
            .0
            .join("missing.dangofbt_rec")
            .to_str()
            .unwrap()
            .to_owned();
        session
            .replay
            .lock()
            .unwrap()
            .enqueue(Action::Open(missing));
        run(&session.replay);
        let request = |session: &mut MotionSession, action| {
            session.request(&config, None, action, "take.dangofbt_rec".into(), 0.0, 0.0)
        };
        assert_eq!(request(&mut session, "status")["replay"]["phase"], "error");
        let mut capture = CaptureStatus {
            phase: "saving",
            path: "take.dangofbt_rec".into(),
            elapsed_ms: 1200,
            recorded_at_ms: 1_700_000_000_000,
            error: None,
        };
        session.history.capture(&config, &capture);
        capture.phase = "error";
        session.history.capture(&config, &capture);
        assert_eq!(request(&mut session, "recent")["entries"], json!([]));
        capture.phase = "recording";
        session.history.capture(&config, &capture);
        capture.phase = "saved";
        session.history.capture(&config, &capture);
        assert_eq!(
            request(&mut session, "recent")["entries"],
            json!([{"path":"take.dangofbt_rec","durationMs":1200,"recordedAtMs":1_700_000_000_000_u64}])
        );
        request(&mut session, "forget");
        session.history.capture(&config, &capture);
        assert_eq!(request(&mut session, "recent")["entries"], json!([]));
    }

    #[test]
    fn history_write_errors_are_reported_separately_from_playback() {
        let dir = TestConfigDir::new();
        let config = ConfigStore::new(&dir.0);
        let index = dir.0.join("recording_history.json");
        std::fs::create_dir(&index).unwrap();
        let mut session = MotionSession::default();
        {
            let mut mail = session.replay.lock().unwrap();
            mail.status = empty_status("paused", "walk.dangofbt_rec", None);
            mail.completed.push(Entry {
                path: "walk.dangofbt_rec".into(),
                duration_ms: 50,
                recorded_at_ms: 1_700_000_000_000,
            });
        }
        let request = |session: &mut MotionSession, action| {
            session.request(&config, None, action, String::new(), 0.0, 0.0)
        };
        let status = request(&mut session, "status");
        assert!(status["replay"]["error"].is_null());
        std::fs::remove_dir(index).unwrap();
        assert!(request(&mut session, "recent")["error"].is_string());
        assert!(request(&mut session, "recent")["error"].is_null());
    }

    #[test]
    fn scrubbing_coalesces_without_losing_ordered_steps() {
        let mut mail = Mailbox::default();
        for ms in 0..80 {
            mail.enqueue(Action::Seek(ms));
        }
        mail.enqueue(Action::Step(false));
        mail.enqueue(Action::Seek(350));
        assert!(matches!(
            mail.queue.make_contiguous(),
            [Action::Seek(79), Action::Step(false), Action::Seek(350)]
        ));
    }

    #[test]
    fn recording_paths_append_the_extension_once_and_reject_empty_paths() {
        for (input, expected) in [
            ("walk", "walk.dangofbt_rec"),
            ("walk.001", "walk.001.dangofbt_rec"),
            ("walk.dangofbt_rec", "walk.dangofbt_rec"),
            ("WALK.DANGOFBT_REC", "WALK.DANGOFBT_REC"),
        ] {
            assert_eq!(output_path(input.into()).unwrap(), expected);
        }
        assert!(output_path(String::new()).is_err());
        assert!(output_path("  ".into()).is_err());
    }
}
