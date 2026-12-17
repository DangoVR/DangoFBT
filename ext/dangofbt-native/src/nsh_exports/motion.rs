use std::collections::VecDeque;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Weak};
use std::thread;
use std::time::{Duration, Instant};

use dangofbt_host::{EngineHandle, recording::TakePlayer};
use dangofbt_viewport::StagedSkeletonPose;
use nsh_core::JsonValue;
use serde_json::json;

use crate::viewport_presenter::ViewportPresenter;

const FRAME: Duration = Duration::from_millis(25);
const STATUS: Duration = Duration::from_millis(100);
const BUILD: &str = concat!(
    env!("DANGOFBT_APP_VERSION"),
    " ",
    env!("DANGOFBT_BUILD_GIT_SHA")
);

// A surface may outlive the window that opened the file. It must not own the player.
static ACTIVE: Mutex<Weak<Mutex<Mailbox>>> = Mutex::new(Weak::new());

pub(crate) fn refresh_replay(presenter: &mut ViewportPresenter) -> bool {
    let active = ACTIVE.lock().unwrap().upgrade();
    let state = active.as_ref().map(|mail| mail.lock().unwrap());
    presenter.stage_replay(state.as_ref().and_then(|s| s.pose.as_ref()))
}

#[derive(Default)]
pub(super) struct MotionSession {
    replay: Arc<Mutex<Mailbox>>,
    capture_error: Option<String>,
}

impl Drop for MotionSession {
    fn drop(&mut self) {
        self.replay.lock().unwrap().close();
    }
}

fn output_path(mut path: String) -> Result<PathBuf, String> {
    if path.trim().is_empty() {
        return Err("Select a recording path".into());
    }
    if !Path::new(&path)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("dango"))
    {
        path.push_str(".dango");
    }
    Ok(path.into())
}

impl MotionSession {
    pub(super) fn request(
        &mut self,
        engine: Option<&EngineHandle>,
        action: &str,
        path: String,
        value: f64,
        end: f64,
    ) -> JsonValue {
        let mut replay = match action {
            "record" | "stop" => {
                self.capture_error = engine
                    .ok_or_else(|| "Tracking server is offline".to_owned())
                    .and_then(|handle| {
                        if action == "record" {
                            handle.start_capture(output_path(path)?, BUILD.to_owned())
                        } else {
                            handle.stop_capture()
                        }
                    })
                    .err();
                self.replay.lock().unwrap().status.clone()
            }
            _ => self.transport(action, path, value, end),
        };
        if replay.is_null() {
            replay = empty_status("closed", "", None);
        }
        let capture = if let Some(handle) = engine {
            let status = handle.capture_status();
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

    fn transport(&self, action: &str, path: String, value: f64, end: f64) -> JsonValue {
        let mut mail = self.replay.lock().unwrap();
        let command = match action {
            "status" => return mail.status.clone(),
            "close" => {
                mail.close();
                return JsonValue::Null;
            }
            "open" => {
                mail.queue.clear();
                mail.pose = None;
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

#[derive(Default)]
struct Mailbox {
    worker: Option<thread::Thread>,
    queue: VecDeque<Action>,
    status: JsonValue,
    pose: Option<StagedSkeletonPose>,
}

impl Mailbox {
    fn close(&mut self) {
        self.status = JsonValue::Null;
        self.pose = None;
        self.queue.clear();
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

struct Playback {
    player: TakePlayer,
    path: String,
    speed: f64,
    anchor: Option<(Instant, u64)>,
}

impl Playback {
    fn apply(&mut self, command: Option<Action>) -> io::Result<Option<String>> {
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
                return Ok(output_path(path)
                    .and_then(|path| player.excerpt(&path, start, end).map_err(|e| e.to_string()))
                    .err());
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
        match command {
            Some(Action::Close) => {
                playback = None;
                continue;
            }
            Some(Action::Open(path)) => {
                playback = None;
                match TakePlayer::open(Path::new(&path)) {
                    Ok(player) => {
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
                match current.apply(command) {
                    Ok(Some(message)) => error = Some(current.snapshot(Some(message))),
                    Ok(None) => {}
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
            // A close or replacement submitted during decoding supersedes this result.
            if matches!(mail.queue.front(), Some(Action::Open(_) | Action::Close)) {
                continue;
            }
            if playback.is_none() {
                mail.queue.clear();
            } else if !mail.queue.is_empty() {
                continue;
            }
            mail.pose = playback
                .as_ref()
                .and_then(|p| p.player.pose())
                .map(StagedSkeletonPose::from_pose_frame);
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
    use super::*;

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
    fn excerpt_paths_preserve_user_suffixes_and_reject_empty_paths() {
        assert_eq!(
            output_path("walk.001".into()).unwrap(),
            Path::new("walk.001.dango")
        );
        assert_eq!(
            output_path("WALK.DANGO".into()).unwrap(),
            Path::new("WALK.DANGO")
        );
        assert!(output_path(String::new()).is_err());
    }
}
