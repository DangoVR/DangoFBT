use std::collections::VecDeque;
use std::time::{Duration, Instant};

use dangofbt_domain::{
    Bone, Command, FallbackFrameMeta, GameOffsets, Point, PoseFrame, ProfileEpoch, Revision,
    SkeletonProportions, TrackerKey, Vector, WorldSpace,
};
use dangofbt_host::EngineHandle;
use dangofbt_native_core::viewport_presenter::tracker_mounts;
use dangofbt_native_core::wire_core::WireBone;
use dangofbt_overlay::BodyFrame;
use dangofbt_state::TrackerSummary;
use dangofbt_viewport::{StagedSkeletonPose, skeleton_scene::mount_centers};
use serde::Deserialize;
use serde_json::{Value, json};

mod layers;
mod lengths;
mod tape;

use layers::Layers;
use lengths::Measurements;
use tape::{TapeBone, TapeSession};

pub(super) const FRESH: Duration = Duration::from_millis(250);

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Mode {
    Joint,
    Mount,
    Tape,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Hand {
    Left,
    Right,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Selection {
    bone: WireBone,
    mode: Mode,
    hand: Hand,
    tip_cm: [f32; 3],
    #[serde(default)]
    tape_bone: Option<TapeBone>,
    #[serde(default)]
    layers: Layers,
}

#[derive(Debug, Clone, Copy)]
struct Reading {
    probe: Point<WorldSpace>,
    target: Point<WorldSpace>,
    mount: Option<(TrackerKey, [f32; 3])>,
    parent_offset: f32,
    child_offset: f32,
    parent_forward_offset: f32,
    child_forward_offset: f32,
}

impl Reading {
    fn write(self, value: &mut Value) {
        let cm = |m: f32| {
            let v = (m * 1000.0).round() / 10.0;
            if v == 0.0 { 0.0 } else { v }
        };
        let diff = self.probe - self.target;
        value["probeCm"] = cm(self.probe.0[1]).into();
        value["targetCm"] = cm(self.target.0[1]).into();
        value["deltaCm"] = cm(diff.0[1]).into();
        value["distanceCm"] = cm(diff.length()).into();
        value["horizontalCm"] = cm(diff.0[0].hypot(diff.0[2])).into();
        value["parentForwardCm"] = cm(self.parent_forward_offset).into();
        if let Some((_, local)) = self.mount {
            value["localCm"] = json!(local.map(cm));
        }
    }
}

#[derive(Debug)]
struct Session {
    epoch: ProfileEpoch,
    bone: Bone,
    mode: Mode,
    hand: Hand,
    tip_cm: [f32; 3],
    layers: Layers,
    offsets: GameOffsets,
    measurements: Measurements,
    tape: TapeSession,
    profile_revision: Option<Revision>,
    reset: Option<u64>,
    state: &'static str,
    tracker: Option<TrackerKey>,
    saved: bool,
    recent: VecDeque<(u64, Instant, Reading)>,
    mark: Option<Reading>,
    save_failed: bool,
}

fn mm(p: [f32; 3]) -> [i32; 3] {
    p.map(|v| (v * 1000.0).round() as i32)
}

impl Session {
    fn new(options: Value, epoch: ProfileEpoch) -> Option<Self> {
        let mut selection: Selection = serde_json::from_value(options).ok()?;
        selection.layers.preview = false;
        if selection.bone.0 > Bone::RightHand
            || !selection.tip_cm.iter().all(|v| (-20.0..=20.0).contains(v))
        {
            return None;
        }
        Some(Self {
            epoch,
            bone: selection.bone.0,
            mode: selection.mode,
            hand: selection.hand,
            tip_cm: selection.tip_cm,
            layers: selection.layers,
            offsets: GameOffsets::default(),
            measurements: Measurements::default(),
            tape: TapeSession::new(selection.tape_bone),
            profile_revision: None,
            reset: None,
            state: "waiting",
            tracker: None,
            saved: false,
            recent: VecDeque::with_capacity(8),
            mark: None,
            save_failed: false,
        })
    }

    fn select(&mut self, mut next: Self) {
        next.reset = self.reset;
        next.profile_revision = self.profile_revision;
        next.measurements.baseline = self.measurements.baseline;
        if next.hand == self.hand && next.tip_cm == self.tip_cm && next.mode == self.mode {
            if next.mode == Mode::Tape {
                if next.tape.target == self.tape.target {
                    next.tape = std::mem::take(&mut self.tape);
                    next.layers.preview = self.layers.preview;
                }
            } else {
                next.measurements = std::mem::take(&mut self.measurements);
                next.mark = next.measurements.latest(next.bone);
                next.layers.preview = self.layers.preview;
            }
        }
        *self = next;
    }

    fn clear_marks(&mut self) {
        self.mark = None;
        self.measurements = Measurements::new(self.measurements.baseline);
        self.tape.clear();
        self.layers.preview = false;
        self.recent.clear();
        self.save_failed = false;
    }

    fn sync_reset(&mut self, reset: Option<u64>) {
        if self.reset != reset {
            self.clear_marks();
            self.reset = reset;
        }
    }

    fn sync_profile(&mut self, engine: &EngineHandle) -> f32 {
        let snapshot = engine.persistent_snapshot();
        if self.profile_revision != Some(snapshot.revision()) {
            self.sync_lengths(snapshot.user().skeleton_proportions());
            self.profile_revision = Some(snapshot.revision());
        }
        snapshot.user().user_height
    }

    fn sync_lengths(&mut self, current: SkeletonProportions) {
        if current != self.measurements.baseline {
            self.clear_marks();
            self.measurements.baseline = current;
        }
    }

    fn proposed_preview(&self) -> Option<SkeletonProportions> {
        match self.mode {
            Mode::Joint => self.measurements.preview(),
            Mode::Tape => self.tape.preview(&self.measurements.baseline),
            Mode::Mount => None,
        }
    }

    fn status(&self) -> Value {
        let state = if self.save_failed {
            "error"
        } else {
            self.state
        };
        let mut out = json!({"state": state, "saved": self.saved});
        if self.mode == Mode::Tape {
            self.tape.write(&self.measurements.baseline, &mut out);
        } else {
            self.measurements.write(&mut out);
            if self.state == "ready"
                && let Some((_, _, live)) = self.recent.back()
            {
                live.write(&mut out);
            }
            if let Some(mark) = self.mark {
                mark.write(&mut out["mark"]);
            }
        }
        out
    }

    fn command(&self, save: bool) -> Option<Command> {
        if self.mode != Mode::Mount {
            return None;
        }
        let tracker = self.tracker?;
        let position = if save {
            let (source, local) = self.mark?.mount?;
            (source == tracker).then_some(Some(local))?
        } else {
            None
        };
        Some(Command::SetMountPosition {
            tracker,
            epoch: self.epoch,
            bone: self.bone,
            position,
        })
    }

    fn suspend(&mut self, state: &'static str) {
        self.state = state;
        self.recent.clear();
        self.tape.cancel_drag();
    }

    fn sample(
        &mut self,
        frame: &mut BodyFrame,
        pose: &PoseFrame,
        meta: &FallbackFrameMeta,
        trackers: &[TrackerSummary],
        height: f32,
        now: Instant,
    ) {
        let mut layers = self.layers;
        if layers.preview
            && let Some(proposed) = self.proposed_preview()
        {
            layers = Layers::default();
            layers.project(frame, pose, meta, &self.offsets);
            layers::project_preview(frame, pose, &self.measurements.baseline, &proposed);
        } else {
            layers.project(frame, pose, meta, &self.offsets);
        }
        frame.estimated.clear();
        frame.measured.clear();
        frame.hand = self.hand as usize;
        frame.tape_mode = self.mode == Mode::Tape;
        frame.tape = None;
        frame.tape_mm = None;
        let bone = &pose.bones[self.bone.index()];
        let mut target = None;
        self.saved = false;
        if layers.physical || self.mode == Mode::Mount {
            let staged = StagedSkeletonPose {
                sequence: pose.sequence,
                bones: pose.bones,
                mounts: tracker_mounts(trackers),
            };
            mount_centers(&staged, height, |site, center| {
                if site > Bone::RightHand {
                    return;
                }
                let mount = staged.mounts[site.index()].expect("placed tracker");
                if layers.physical {
                    if mount.position.is_some() {
                        frame.measured.push(mm(center));
                    } else {
                        frame.estimated.push(mm(center));
                    }
                }
                if self.mode == Mode::Mount && site == self.bone && mount.sensor_to_bone.is_some() {
                    self.saved = mount.position.is_some();
                    let [x, y, z] = center;
                    target = Some(Point::new(x, y, z));
                }
            });
        }
        let probe = meta.room_controllers[frame.hand].map(|hand| {
            let [x, y, z] = self.tip_cm;
            hand.position
                + hand
                    .rotation
                    .rotate_vector(Vector::new(x, y, z).scale(0.01))
        });

        if self.mode == Mode::Tape {
            frame.target = None;
            frame.mark = None;
            frame.probe = probe.map(|p| mm(p.0));
            if let Some(probe) = probe {
                self.state = "ready";
                self.tape.record_probe(frame.sample, now, probe);
            } else {
                self.suspend("hand");
            }
            if let Some(tape) = self.tape.display() {
                frame.tape = Some([mm(tape.start.0), mm(tape.end.0)]);
                frame.tape_mm = self.tape.label_mm(now);
            }
            return;
        }

        if self.mode == Mode::Joint {
            target = Some(if self.bone == Bone::Hip {
                bone.tail
            } else {
                bone.head
            });
        } else {
            let tracker = target
                .and_then(|_| {
                    trackers.iter().find(|row| {
                        row.assigned_bone == Some(self.bone)
                            && row
                                .mounting
                                .is_some_and(|m| m.yaw_deg.is_some() && m.sensor_to_bone.is_some())
                            && !row.fallback_active
                            && row.status.active() == Some(dangofbt_domain::ActiveStatus::Ok)
                    })
                })
                .map(|row| row.key);
            if self.tracker != tracker {
                self.recent.clear();
                self.mark = None;
                self.save_failed = false;
                self.tracker = tracker;
            }
        }
        frame.target = target.map(|p| mm(p.0));
        frame.probe = probe.map(|p| mm(p.0));
        frame.mark = self.mark.map(|m| mm(m.probe.0));
        let Some(target) = target else {
            self.suspend("tracker");
            return;
        };
        let Some(probe) = probe else {
            self.suspend("hand");
            return;
        };
        let mount = self.tracker.map(|key| {
            let local = bone.rotation.inverse().rotate_vector(probe - bone.head);
            (key, local.0)
        });
        self.state = "ready";
        let error = probe - target;
        let (parent_offset, parent_forward_offset) =
            self.bone.parent().map_or((0.0, 0.0), |parent| {
                let rotation = pose.bones[parent.index()].rotation;
                let parent_offset = match self.bone {
                    Bone::LeftUpperArm
                    | Bone::RightUpperArm
                    | Bone::LeftUpperLeg
                    | Bone::RightUpperLeg => error.dot(rotation.rotate_vector(Vector::X)),
                    _ => -error.dot(rotation.rotate_vector(Vector::Y)),
                };
                let parent_forward_offset = -error.dot(rotation.rotate_vector(Vector::Z));
                (parent_offset, parent_forward_offset)
            });
        // The trigger reports the displayed frame, which may trail the current solve.
        self.recent
            .retain(|(_, at, _)| now.duration_since(*at) < FRESH);
        self.recent.push_back((
            frame.sample,
            now,
            Reading {
                probe,
                target,
                mount,
                parent_offset,
                child_offset: -error.dot(bone.rotation.rotate_vector(Vector::Y)),
                parent_forward_offset,
                child_forward_offset: -error.dot(bone.rotation.rotate_vector(Vector::Z)),
            },
        ));
    }
}

#[derive(Debug, Default)]
pub(super) struct BodyCheck {
    next_sample: u64,
    session: Option<Session>,
}

impl BodyCheck {
    pub(super) fn active(&self) -> bool {
        self.session.is_some()
    }

    pub(super) fn request(&mut self, engine: &EngineHandle, action: &str, options: Value) -> Value {
        let overview = engine.overview_snapshot();
        let epoch = overview.profile_epoch;
        if action == "stop" || self.session.as_ref().is_some_and(|s| s.epoch != epoch) {
            self.session = None;
        }
        if let Some(session) = &mut self.session {
            session.sync_reset(overview.last_reset.map(|event| event.seq));
            session.sync_profile(engine);
        }
        if action == "start" || action == "select" && self.active() {
            let Some(mut next) = Session::new(options, epoch) else {
                self.session = None;
                return json!({"state":"error"});
            };
            if action == "select"
                && let Some(session) = &mut self.session
            {
                session.select(next);
            } else {
                next.reset = overview.last_reset.map(|event| event.seq);
                next.sync_profile(engine);
                self.session = Some(next);
            }
        } else if let Some(session) = &mut self.session {
            match action {
                "layers" => {
                    if let Ok(mut layers) = serde_json::from_value::<Layers>(options) {
                        layers.preview &= session.proposed_preview().is_some();
                        session.layers = layers;
                    }
                }
                "reset" => session.clear_marks(),
                "apply" => {
                    let command = options["sample"]
                        .as_u64()
                        .and_then(|id| match session.mode {
                            Mode::Joint => session.measurements.command(epoch, id),
                            Mode::Tape => {
                                session
                                    .tape
                                    .command(epoch, id, &session.measurements.baseline)
                            }
                            Mode::Mount => None,
                        });
                    let applied = matches!(session.mode, Mode::Joint | Mode::Tape)
                        && session.state != "busy"
                        && !overview.tracking_paused
                        && command
                            .and_then(|cmd| engine.submit_command(cmd).ok())
                            .is_some_and(|ticket| ticket.wait_blocking().is_ok());
                    if applied {
                        session.clear_marks();
                        session.sync_profile(engine);
                    }
                    session.save_failed = !applied;
                    let mut status = session.status();
                    status["applied"] = applied.into();
                    return status;
                }
                _ => {}
            }
        }
        let Some(session) = &mut self.session else {
            return json!({"state":"off"});
        };
        if matches!(action, "save" | "clear") {
            let save = action == "save";
            let result = session
                .command(save)
                .and_then(|command| engine.submit_command(command).ok())
                .and_then(|ticket| ticket.wait_blocking().ok());
            session.save_failed = result.is_none();
            if !session.save_failed {
                session.saved = save;
                session.mark = None;
            }
        }
        session.status()
    }

    pub(super) fn waiting(&mut self) {
        if let Some(s) = &mut self.session {
            s.suspend("waiting");
        }
    }

    pub(super) fn tape_trigger(&mut self, id: u64, held: bool, now: Instant) {
        if let Some(s) = &mut self.session
            && s.mode == Mode::Tape
            && s.tape.trigger(id, held, now)
        {
            s.layers.preview &= s.proposed_preview().is_some();
            s.save_failed = false;
        }
    }

    pub(super) fn capture(&mut self, id: u64, now: Instant) {
        if let Some(s) = &mut self.session
            && let Some((_, _, reading)) = s
                .recent
                .iter()
                .find(|(sample, at, _)| *sample == id && now.duration_since(*at) < FRESH)
        {
            if s.mode == Mode::Joint {
                s.measurements.capture(s.bone, id, *reading);
                s.mark = s.measurements.latest(s.bone);
                s.layers.preview &= s.measurements.preview().is_some();
            } else {
                s.mark = Some(*reading);
            }
            s.save_failed = false;
        }
    }

    pub(super) fn fill(
        &mut self,
        engine: &EngineHandle,
        busy: bool,
        now: Instant,
        frame: &mut BodyFrame,
    ) -> bool {
        let Some(session) = &mut self.session else {
            return false;
        };
        let overview = engine.overview_snapshot();
        if overview.profile_epoch != session.epoch {
            self.session = None;
            return false;
        }
        session.sync_reset(overview.last_reset.map(|event| event.seq));
        if busy || overview.tracking_paused {
            session.suspend("busy");
            return false;
        }
        let height = session.sync_profile(engine) / SkeletonProportions::EYE_HEIGHT_TO_HEIGHT_RATIO;
        if !session.layers.preview && session.layers.uses_game() {
            session.offsets = engine.effective_game_offsets(session.epoch);
        }
        let fresh = engine.latest_pose_age().is_some_and(|age| age < FRESH);
        engine.with_latest_pose_and_fallback(|pair| {
            let Some((pose, meta)) = pair.filter(|(pose, meta)| {
                fresh && meta.room_head && pose.profile_epoch == session.epoch
            }) else {
                session.suspend("head");
                return false;
            };
            self.next_sample += 1;
            frame.sample = self.next_sample;
            session.sample(frame, pose, meta, &overview.trackers, height, now);
            true
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dangofbt_domain::{
        ActiveStatus, BONE_COUNT, BoneState, HardwareTrackerId, MonoTime, PoseTime, RoomController,
        Rotation, TrackerIdentity, TrackerStatus,
    };
    use dangofbt_state::{MountingProjection, TrackerRegistry};
    use std::f32::consts::FRAC_PI_2;

    fn knee(mode: &str) -> (BodyCheck, PoseFrame, FallbackFrameMeta) {
        let session = Session::new(
            json!({
                "hand": "right", "mode": mode, "bone": "LeftLowerLeg", "tipCm": [4, 0, 0]
            }),
            ProfileEpoch(2),
        )
        .unwrap();
        let mut pose = PoseFrame {
            sequence: 3,
            solved_at: PoseTime(MonoTime::ZERO),
            profile_epoch: session.epoch,
            topology_revision: Revision(1),
            bones: [BoneState::DEFAULT; BONE_COUNT],
            head_position: None,
        };
        pose.bones[Bone::LeftLowerLeg.index()] = BoneState {
            head: Point::new(0.0, 0.5, 0.0),
            tail: Point::new(0.0, 0.1, 0.0),
            rotation: Rotation::from_axis_angle(Vector::Y, FRAC_PI_2),
            ..BoneState::DEFAULT
        };
        let meta = FallbackFrameMeta {
            room_head: true,
            room_controllers: [
                None,
                Some(RoomController {
                    position: Point::new(0.02, 0.41, -0.03),
                    rotation: Rotation::from_axis_angle(Vector::Z, FRAC_PI_2),
                }),
            ],
            ..Default::default()
        };
        (
            BodyCheck {
                session: Some(session),
                ..Default::default()
            },
            pose,
            meta,
        )
    }

    #[test]
    fn trigger_freezes_the_displayed_height_even_as_the_hand_moves_or_disappears() {
        let (mut body, pose, mut meta) = knee("joint");
        let now = Instant::now();
        let mut frame = BodyFrame {
            sample: 7,
            ..Default::default()
        };
        let session = body.session.as_mut().unwrap();
        session.sample(&mut frame, &pose, &meta, &[], 1.7, now);
        assert_eq!(frame.target, Some([0, 500, 0]));
        assert_eq!(frame.probe, Some([20, 450, -30]));
        assert!(frame.segments.contains(&[[0, 500, 0], [0, 100, 0]]));
        meta.room_controllers[1].as_mut().unwrap().position.0[1] = 0.54;
        frame.sample = 8;
        session.sample(&mut frame, &pose, &meta, &[], 1.7, now);
        body.capture(7, now);
        body.capture(8, now + FRESH);
        let session = body.session.as_mut().unwrap();
        let status = session.status();
        assert_eq!(status["deltaCm"], 8.0);
        assert_eq!(status["mark"]["deltaCm"], -5.0);
        assert_eq!(status["counts"]["LeftLowerLeg"], 1);
        assert!(session.command(true).is_none());
        meta.room_controllers[1] = None;
        session.sample(&mut frame, &pose, &meta, &[], 1.7, now);
        assert_eq!(frame.probe, None);
        assert_eq!(frame.mark, Some([20, 450, -30]));
        assert_eq!(session.status()["state"], "hand");
        assert!(session.status().get("probeCm").is_none());
    }

    #[test]
    fn room_layers_use_the_same_sample_without_retargeting_the_physical_probe() {
        use dangofbt_domain::Metres;

        let (mut body, mut pose, meta) = knee("joint");
        let session = body.session.as_mut().unwrap();
        let mut frame = BodyFrame::default();
        let knee = pose.bones[Bone::LeftLowerLeg.index()].head;
        pose.bones[Bone::LeftUpperLeg.index()] =
            BoneState::new(Point::new(0.0, 0.9, 0.0), knee, Rotation::IDENTITY);
        pose.bones[Bone::LeftLowerLeg.index()].length = Metres(0.4);
        session.offsets.knee_shift = Metres(0.03);
        session.offsets.points[3].up = Metres(0.02);
        session.layers = serde_json::from_value(json!({
            "physical": false, "game": true, "bindings": true
        }))
        .unwrap();
        let now = Instant::now();
        session.sample(&mut frame, &pose, &meta, &[], 1.7, now);
        assert!(frame.segments.is_empty());
        assert_eq!(frame.bindings[3], [0, 500, 0]);
        assert!(frame.game.contains(&[[0, 900, 0], [0, 500, 0]]));
        session.offsets.enabled = true;
        session.sample(&mut frame, &pose, &meta, &[], 1.7, now);
        assert!(frame.game.contains(&[[0, 900, 0], [0, 530, 0]]));
        assert_eq!(frame.bindings[3], [0, 550, 0]);
        assert_eq!(frame.target, Some([0, 500, 0]));
        assert_eq!(session.status()["deltaCm"], -5.0);
        session.offsets.points_enabled = false;
        session.layers = serde_json::from_value(json!({
            "physical": true, "game": false, "bindings": true
        }))
        .unwrap();
        session.sample(&mut frame, &pose, &meta, &[], 1.7, now);
        assert!(frame.game.is_empty());
        assert!(frame.segments.contains(&[[0, 900, 0], [0, 500, 0]]));
        assert_eq!(frame.bindings[3], [0, 530, 0]);
    }

    #[test]
    fn joint_marks_compare_local_endpoints_and_apply_only_reviewed_valid_pairs() {
        let (mut body, mut pose, mut meta) = knee("joint");
        let now = Instant::now();
        let mut frame = BodyFrame {
            sample: 7,
            ..Default::default()
        };
        let session = body.session.as_mut().unwrap();
        session.sample(&mut frame, &pose, &meta, &[], 1.7, now);
        body.capture(7, now);
        let session = body.session.as_mut().unwrap();
        let epoch = session.epoch;
        assert!(session.measurements.command(epoch, 7).is_none());

        let select = |bone| {
            Session::new(
                json!({"hand":"right", "mode":"joint", "bone":bone, "tipCm":[4,0,0]}),
                epoch,
            )
            .unwrap()
        };
        session.select(select("LeftFoot"));
        // The wearer stepped sideways and bent the shin from vertical to horizontal.
        let ankle = Point::new(0.75, 0.2, -0.03);
        pose.bones[Bone::LeftFoot.index()].head = ankle;
        pose.bones[Bone::LeftLowerLeg.index()] = BoneState::new(
            Point::new(0.32, 0.2, -0.03),
            ankle,
            Rotation::from_axis_angle(Vector::Z, FRAC_PI_2),
        );
        meta.room_controllers[1].as_mut().unwrap().position = Point::new(0.77, 0.16, -0.03);
        frame.sample = 8;
        session.sample(&mut frame, &pose, &meta, &[], 1.7, now);
        body.capture(8, now);
        let session = body.session.as_mut().unwrap();
        session.select(select("LeftUpperLeg"));
        frame.sample = 9;
        session.sample(&mut frame, &pose, &meta, &[], 1.7, now);
        body.capture(9, now);
        let session = body.session.as_mut().unwrap();
        let rows = &session.status()["lengths"];
        assert_eq!(rows[0]["bone"], "UPPER_LEG");
        assert!(rows[0]["after"].is_null());
        assert_eq!(rows[1]["bone"], "LOWER_LEG");
        assert_eq!(rows[2]["bone"], "FOOT_SHIFT");
        assert_eq!(rows[2]["after"], 0.0);
        assert!(session.measurements.command(epoch, 8).is_none());
        let Some(Command::SetBoneProportions {
            epoch: ProfileEpoch(2),
            reset_to_defaults: false,
            updates,
        }) = session.measurements.command(epoch, 9)
        else {
            panic!("missing lower leg update");
        };
        assert_eq!(
            &*updates,
            &[
                (Box::<str>::from("LOWER_LEG"), 0.4),
                (Box::<str>::from("FOOT_SHIFT"), 0.0),
            ]
        );
        session.layers = serde_json::from_value(json!({
            "physical": false, "game": false, "bindings": true, "preview": true
        }))
        .unwrap();
        session.sample(&mut frame, &pose, &meta, &[], 1.7, now);
        assert!(!frame.segments.is_empty() && !frame.game.is_empty());
        assert!(frame.bindings.is_empty());
        session.sync_reset(Some(1));
        assert!(!session.layers.preview);
        session.sample(&mut frame, &pose, &meta, &[], 1.7, now);
        assert!(frame.segments.is_empty() && frame.game.is_empty());
        assert!(!frame.bindings.is_empty());
        assert!(session.measurements.command(epoch, 9).is_none());
        assert!(session.status().get("marked").is_none());
        assert!(session.mark.is_none());
    }

    #[test]
    fn widths_and_torso_use_each_contacts_own_pose_and_apply_the_preview() {
        use Bone::*;
        let (mut body, mut pose, mut meta) = knee("joint");
        let mut frame = BodyFrame::default();
        let now = Instant::now();
        let turn = Rotation::from_axis_angle(Vector::Z, FRAC_PI_2);
        pose.bones[LeftShoulder.index()].rotation = turn;
        pose.bones[UpperChest.index()].rotation = turn;
        pose.bones[Hip.index()].tail = Point::new(0.0, 1.0, 0.0);
        for (bone, point) in [
            (LeftUpperArm, [0.0, -0.02, 0.0]),
            (RightUpperArm, [0.01, 0.0, 0.0]),
            (LeftUpperLeg, [-0.01, 0.0, 0.0]),
            (RightUpperLeg, [0.0, 0.02, 0.0]),
            (UpperChest, [0.01, 0.0, 0.0]),
            (Hip, [0.0, 0.96, 0.0]),
        ] {
            let s = body.session.as_mut().unwrap();
            s.select(Session::new(
                json!({"hand":"right", "mode":"joint", "bone": WireBone(bone), "tipCm":[0,0,0]}),
                s.epoch,
            ).unwrap());
            if bone == RightUpperLeg {
                pose.bones[Hip.index()].rotation = turn;
            } else if bone == Hip {
                pose.bones[Hip.index()].rotation = Rotation::IDENTITY;
            }
            let [x, y, z] = point;
            meta.room_controllers[1].as_mut().unwrap().position = Point::new(x, y, z);
            frame.sample += 1;
            s.sample(&mut frame, &pose, &meta, &[], 1.7, now);
            body.capture(frame.sample, now);
        }
        let s = body.session.as_mut().unwrap();
        let rows = &s.status()["lengths"];
        assert_eq!(rows[2]["bone"], "TORSO");
        assert!(rows[2].get("left").is_none());
        let proposed = s.measurements.preview().unwrap();
        assert_eq!(proposed.shoulders_width, 0.38);
        assert_eq!(proposed.hips_width, 0.26);
        let Some(Command::SetBoneProportions { updates, .. }) =
            s.measurements.command(s.epoch, frame.sample)
        else {
            panic!("missing width and torso updates");
        };
        let mut total = 0.0;
        let base = s.measurements.baseline;
        for (key, before, after) in [
            ("UPPER_CHEST", base.upper_chest, proposed.upper_chest),
            ("LOWER_CHEST", base.lower_chest, proposed.lower_chest),
            ("UPPER_WAIST", base.upper_waist, proposed.upper_waist),
            ("LOWER_WAIST", base.lower_waist, proposed.lower_waist),
            ("HIP", base.hip, proposed.hip),
        ] {
            assert!(updates.contains(&(key.into(), after)));
            assert!((after / before - 0.626 / 0.596).abs() < 1e-6);
            total += after;
        }
        assert!((total - 0.626).abs() < 1e-6);
        assert_eq!(updates.len(), 7);
        s.layers.preview = true;
        s.select(
            Session::new(
                json!({"hand":"left", "mode":"joint", "bone":"Hip", "tipCm":[0,0,0]}),
                s.epoch,
            )
            .unwrap(),
        );
        assert!(!s.layers.preview);
        assert!(s.measurements.command(s.epoch, frame.sample).is_none());
    }

    #[test]
    fn changed_proportions_invalidate_marks_and_pending_trigger_events() {
        let (mut body, pose, meta) = knee("joint");
        let now = Instant::now();
        let mut frame = BodyFrame {
            sample: 1,
            ..Default::default()
        };
        let session = body.session.as_mut().unwrap();
        session.sample(&mut frame, &pose, &meta, &[], 1.7, now);
        body.capture(1, now);
        let session = body.session.as_mut().unwrap();
        assert_eq!(session.status()["marked"], json!(["LeftLowerLeg"]));
        session.sync_lengths(SkeletonProportions {
            lower_leg: 0.36,
            ..session.measurements.baseline
        });
        body.capture(1, now);
        let status = body.session.as_ref().unwrap().status();
        assert!(status.get("marked").is_none());
        assert!(status.get("mark").is_none());
    }

    #[test]
    fn marked_case_round_trips_through_the_local_bone_axes_and_expires_on_reassignment() {
        let (mut body, pose, meta) = knee("mount");
        let mut registry = TrackerRegistry::default();
        let key = registry.register(
            TrackerIdentity::Persistent(HardwareTrackerId::HidRadio {
                wireless_addr: [1; 6],
            }),
            Revision(1),
        );
        let mut row = registry.get(key).unwrap().clone();
        row.status = TrackerStatus::Active(ActiveStatus::Ok);
        row.assigned_bone = Some(Bone::LeftLowerLeg);
        row.mounting = Some(MountingProjection {
            yaw_deg: Some(0.0),
            yaw_offset_deg: 0.0,
            position: None,
            sensor_to_bone: Some(Rotation::IDENTITY),
        });
        let mut frame = BodyFrame {
            sample: 1,
            ..Default::default()
        };
        let now = Instant::now();
        let session = body.session.as_mut().unwrap();
        session.sample(
            &mut frame,
            &pose,
            &meta,
            std::slice::from_ref(&row),
            1.7,
            now,
        );
        assert_eq!(frame.target, frame.estimated.first().copied());
        body.capture(1, now);
        let session = body.session.as_mut().unwrap();
        let Some(Command::SetMountPosition {
            tracker,
            position: Some(local),
            ..
        }) = session.command(true)
        else {
            panic!("missing measured position");
        };
        assert_eq!(tracker, key);
        assert_eq!(mm(local), [30, -50, 20]);
        session.layers = serde_json::from_value(json!({
            "physical": false, "game": false, "bindings": false
        }))
        .unwrap();
        session.sample(
            &mut frame,
            &pose,
            &meta,
            std::slice::from_ref(&row),
            1.7,
            now,
        );
        assert!(frame.segments.is_empty() && frame.estimated.is_empty());
        assert!(frame.target.is_some());
        assert_eq!(frame.mark, frame.probe);
        session.layers = Layers::default();
        row.mounting.as_mut().unwrap().position = Some(local);
        session.sample(&mut frame, &pose, &meta, &[row], 1.7, now);
        assert_eq!(frame.measured, [[20, 450, -30]]);
        assert!(frame.estimated.is_empty());
        assert!(matches!(
            session.command(false),
            Some(Command::SetMountPosition { position: None, .. })
        ));
        session.sample(&mut frame, &pose, &meta, &[], 1.7, now);
        assert_eq!(session.status()["state"], "tracker");
        assert!(session.command(true).is_none());
        assert!(frame.mark.is_none());
    }

    #[test]
    fn tape_mode_measures_3d_distance_ignores_short_taps_and_applies_hip_width() {
        let session = Session::new(
            json!({
                "hand": "right",
                "mode": "tape",
                "bone": "LeftLowerLeg",
                "tapeBone": "HIPS_WIDTH",
                "tipCm": [0, 0, 0]
            }),
            ProfileEpoch(3),
        )
        .unwrap();
        let pose = PoseFrame {
            sequence: 1,
            solved_at: PoseTime(MonoTime::ZERO),
            profile_epoch: session.epoch,
            topology_revision: Revision(1),
            bones: [BoneState::DEFAULT; BONE_COUNT],
            head_position: None,
        };
        let mut meta = FallbackFrameMeta {
            room_head: true,
            room_controllers: [
                None,
                Some(RoomController {
                    position: Point::new(-0.15, 0.90, 0.0),
                    rotation: Rotation::IDENTITY,
                }),
            ],
            ..Default::default()
        };
        let mut body = BodyCheck {
            session: Some(session),
            ..Default::default()
        };
        let now = Instant::now();
        let mut frame = BodyFrame {
            sample: 1,
            ..Default::default()
        };
        // Even with zero assigned trackers, tape mode enters ready when the hand is tracked.
        body.session
            .as_mut()
            .unwrap()
            .sample(&mut frame, &pose, &meta, &[], 1.7, now);
        assert!(frame.tape_mode);
        assert!(frame.target.is_none());
        assert_eq!(body.session.as_ref().unwrap().status()["state"], "ready");

        // Press trigger at x = -0.15, drag to x = +0.15 (30 cm horizontal + 4 cm vertical -> 30.27 cm 3D).
        // While dragging, the VR midpoint label quantizes to 5 mm (305 mm) and throttles updates to 10 Hz.
        body.tape_trigger(1, true, now);
        meta.room_controllers[1].as_mut().unwrap().position = Point::new(0.15, 0.94, 0.0);
        frame.sample = 2;
        body.session
            .as_mut()
            .unwrap()
            .sample(&mut frame, &pose, &meta, &[], 1.7, now);
        assert_eq!(frame.tape, Some([[-150, 900, 0], [150, 940, 0]]));
        assert_eq!(frame.tape_mm, Some(305));
        assert_eq!(
            body.session.as_ref().unwrap().status()["tapeDragging"],
            true
        );

        // Moving 12 mm within the 100 ms throttle keeps the cached 305 mm label until release.
        meta.room_controllers[1].as_mut().unwrap().position = Point::new(0.162, 0.94, 0.0);
        frame.sample = 3;
        body.session.as_mut().unwrap().sample(
            &mut frame,
            &pose,
            &meta,
            &[],
            1.7,
            now + Duration::from_millis(33),
        );
        assert_eq!(frame.tape_mm, Some(305));

        // Release at sample 2's exact position commits and immediately displays exact 303 mm on VR label.
        body.tape_trigger(2, false, now + Duration::from_millis(40));
        frame.sample = 4;
        body.session.as_mut().unwrap().sample(
            &mut frame,
            &pose,
            &meta,
            &[],
            1.7,
            now + Duration::from_millis(40),
        );
        assert_eq!(frame.tape_mm, Some(303));
        let status = body.session.as_ref().unwrap().status();
        assert_eq!(status["tapeDragging"], false);
        assert_eq!(status["tapeLast"]["distanceCm"], 30.3);
        assert_eq!(status["tapeLast"]["dyCm"], 4.0);
        assert_eq!(status["tapeLast"]["horizontalCm"], 30.0);
        assert_eq!(status["lengths"][0]["bone"], "HIPS_WIDTH");
        assert!((status["lengths"][0]["after"].as_f64().unwrap() - 0.303).abs() < 1e-6);

        // A tiny accidental tap (< 2 cm) must not overwrite the saved 30.3 cm measurement.
        body.tape_trigger(4, true, now + Duration::from_millis(50));
        meta.room_controllers[1].as_mut().unwrap().position = Point::new(0.167, 0.94, 0.0);
        frame.sample = 5;
        body.session.as_mut().unwrap().sample(
            &mut frame,
            &pose,
            &meta,
            &[],
            1.7,
            now + Duration::from_millis(50),
        );
        body.tape_trigger(5, false, now + Duration::from_millis(50));
        let status = body.session.as_ref().unwrap().status();
        assert_eq!(status["tapeLast"]["distanceCm"], 30.3);
        assert_eq!(status["tapeHistory"].as_array().unwrap().len(), 1);

        let s = body.session.as_ref().unwrap();
        let Some(Command::SetBoneProportions { updates, .. }) =
            s.tape.command(s.epoch, 2, &s.measurements.baseline)
        else {
            panic!("expected HIPS_WIDTH update command");
        };
        assert_eq!(&*updates, &[(Box::<str>::from("HIPS_WIDTH"), 0.303)]);
    }

    #[test]
    fn knee_and_ankle_marks_measure_foot_shift_and_cancel_shared_fore_aft_drift() {
        let epoch = ProfileEpoch(4);
        let select = |bone| {
            Session::new(
                json!({"hand": "right", "mode": "joint", "bone": bone, "tipCm": [0, 0, 0]}),
                epoch,
            )
            .unwrap()
        };
        let mut pose = PoseFrame {
            sequence: 1,
            solved_at: PoseTime(MonoTime::ZERO),
            profile_epoch: epoch,
            topology_revision: Revision(1),
            bones: [BoneState::DEFAULT; BONE_COUNT],
            head_position: None,
        };
        // Shin yawed 90 deg around +Y so local -Z (forward) points along world -X.
        let shin_rot = Rotation::from_axis_angle(Vector::Y, FRAC_PI_2);
        let knee = Point::new(0.0, 0.50, 0.0);
        let ankle = knee
            + shin_rot.rotate_vector(SkeletonProportions::DEFAULT.tail_offset(Bone::LeftLowerLeg));
        pose.bones[Bone::LeftLowerLeg.index()] = BoneState::new(knee, ankle, shin_rot);
        pose.bones[Bone::LeftFoot.index()] = BoneState::new(
            ankle,
            ankle
                + shin_rot.rotate_vector(SkeletonProportions::DEFAULT.tail_offset(Bone::LeftFoot)),
            shin_rot,
        );
        let mut meta = FallbackFrameMeta {
            room_head: true,
            room_controllers: [
                None,
                Some(RoomController {
                    position: Point::ORIGIN,
                    rotation: Rotation::IDENTITY,
                }),
            ],
            ..Default::default()
        };
        let now = Instant::now();
        let mut frame = BodyFrame::default();

        // Test positive, negative, and zero FOOT_SHIFT with a shared +4 cm fore-aft drift
        // along local -Z (world -X) applied to both knee and ankle probes.
        for (expected_shift, extra_ankle_forward) in
            [(0.015_f32, 0.035_f32), (-0.055, -0.035), (0.0, 0.02)]
        {
            let mut body = BodyCheck {
                session: Some(select("LeftLowerLeg")),
                ..Default::default()
            };
            let shared_drift = Vector::new(-0.04, 0.0, 0.0);
            meta.room_controllers[1].as_mut().unwrap().position = knee + shared_drift;
            frame.sample += 1;
            body.session
                .as_mut()
                .unwrap()
                .sample(&mut frame, &pose, &meta, &[], 1.7, now);
            body.capture(frame.sample, now);

            let s = body.session.as_mut().unwrap();
            s.select(select("LeftFoot"));
            meta.room_controllers[1].as_mut().unwrap().position =
                ankle + shared_drift + Vector::new(-extra_ankle_forward, 0.0, 0.0);
            frame.sample += 1;
            s.sample(&mut frame, &pose, &meta, &[], 1.7, now);
            let status_before = s.status();
            assert!(
                (status_before["parentForwardCm"].as_f64().unwrap()
                    - ((0.04 + extra_ankle_forward) * 100.0) as f64)
                    .abs()
                    < 0.15
            );
            body.capture(frame.sample, now);

            let s = body.session.as_ref().unwrap();
            let Some(Command::SetBoneProportions { updates, .. }) =
                s.measurements.command(epoch, frame.sample)
            else {
                panic!("expected FOOT_SHIFT update for {expected_shift}");
            };
            assert_eq!(
                &*updates,
                &[(Box::<str>::from("FOOT_SHIFT"), expected_shift)]
            );
        }
    }
}
