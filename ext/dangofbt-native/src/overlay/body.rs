use std::collections::VecDeque;
use std::time::{Duration, Instant};

use dangofbt_domain::{
    Bone, Command, FallbackFrameMeta, GameOffsets, Point, PoseFrame, ProfileEpoch,
    SkeletonProportions, TrackerKey, Vector, WorldSpace,
};
use dangofbt_host::EngineHandle;
use dangofbt_overlay::BodyFrame;
use dangofbt_state::TrackerSummary;
use dangofbt_viewport::{StagedSkeletonPose, skeleton_scene::mount_centers};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::nsh_exports::wire::WireBone;
use crate::viewport_presenter::tracker_mounts;

mod layers;
mod lengths;

use layers::Layers;
use lengths::Measurements;

const FRESH: Duration = Duration::from_millis(250);

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Mode {
    Joint,
    Mount,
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
    layers: Layers,
}

#[derive(Debug, Clone, Copy)]
struct Reading {
    probe: Point<WorldSpace>,
    target: Point<WorldSpace>,
    mount: Option<(TrackerKey, [f32; 3])>,
    parent_offset: f32,
    child_offset: f32,
}

impl Reading {
    fn write(self, value: &mut Value) {
        let cm = |m: f32| (m * 1000.0).round() / 10.0;
        value["probeCm"] = cm(self.probe.0[1]).into();
        value["targetCm"] = cm(self.target.0[1]).into();
        value["deltaCm"] = cm(self.probe.0[1] - self.target.0[1]).into();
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
        let selection: Selection = serde_json::from_value(options).ok()?;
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
        next.measurements.baseline = self.measurements.baseline;
        if next.hand == self.hand && next.tip_cm == self.tip_cm && next.mode == self.mode {
            next.measurements = std::mem::take(&mut self.measurements);
            next.mark = next.measurements.marks.get(&next.bone).copied();
        }
        *self = next;
    }

    fn clear_marks(&mut self) {
        self.mark = None;
        self.measurements.marks.clear();
        self.recent.clear();
        self.save_failed = false;
    }

    fn sync_reset(&mut self, reset: Option<u64>) {
        if self.reset != reset {
            self.clear_marks();
            self.reset = reset;
        }
    }

    fn sync_lengths(&mut self, current: SkeletonProportions) {
        if current != self.measurements.baseline {
            self.clear_marks();
            self.measurements.baseline = current;
        }
    }

    fn status(&self) -> Value {
        let state = if self.save_failed {
            "error"
        } else {
            self.state
        };
        let mut out = json!({"state": state, "saved": self.saved});
        self.measurements.write(&mut out);
        if self.state == "ready"
            && let Some((_, _, live)) = self.recent.back()
        {
            live.write(&mut out);
        }
        if let Some(mark) = self.mark {
            mark.write(&mut out["mark"]);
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
        self.layers.project(frame, pose, meta, &self.offsets);
        frame.estimated.clear();
        frame.measured.clear();
        frame.hand = self.hand as usize;
        let bone = &pose.bones[self.bone.index()];
        let mut target = None;
        self.saved = false;
        if self.layers.physical || self.mode == Mode::Mount {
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
                if self.layers.physical {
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
        let probe = meta.room_controllers[frame.hand].map(|hand| {
            let [x, y, z] = self.tip_cm;
            hand.position
                + hand
                    .rotation
                    .rotate_vector(Vector::new(x, y, z).scale(0.01))
        });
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
        let along = |site: Bone| {
            let segment = &pose.bones[site.index()];
            let axis = segment.rotation.rotate_vector(Vector::Y);
            (target - probe).dot(axis)
        };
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
                parent_offset: self.bone.parent().map_or(0.0, along),
                child_offset: along(self.bone),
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
            if !session.measurements.marks.is_empty() {
                session.sync_lengths(engine.persistent_snapshot().user().skeleton_proportions());
            }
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
                next.measurements.baseline =
                    engine.persistent_snapshot().user().skeleton_proportions();
                self.session = Some(next);
            }
        } else if let Some(session) = &mut self.session {
            match action {
                "layers" => {
                    if let Ok(layers) = serde_json::from_value(options) {
                        session.layers = layers;
                    }
                }
                "reset" => session.clear_marks(),
                "apply" => {
                    let applied = session.mode == Mode::Joint
                        && session.state != "busy"
                        && !overview.tracking_paused
                        && options["sample"]
                            .as_u64()
                            .and_then(|id| session.measurements.command(epoch, id))
                            .and_then(|command| engine.submit_command(command).ok())
                            .is_some_and(|ticket| ticket.wait_blocking().is_ok());
                    if applied {
                        session.clear_marks();
                        session.measurements.baseline =
                            engine.persistent_snapshot().user().skeleton_proportions();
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

    pub(super) fn capture(&mut self, id: u64, now: Instant) {
        if let Some(s) = &mut self.session
            && let Some((_, _, reading)) = s
                .recent
                .iter()
                .find(|(sample, at, _)| *sample == id && now.duration_since(*at) < FRESH)
        {
            s.mark = Some(*reading);
            if s.mode == Mode::Joint {
                s.measurements.marks.insert(s.bone, *reading);
                s.measurements.sample = id;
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
        if session.layers.uses_game() {
            session.offsets = engine.effective_game_offsets(session.epoch);
        }
        let height = engine.user_eye_height() / SkeletonProportions::EYE_HEIGHT_TO_HEIGHT_RATIO;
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
        ActiveStatus, BONE_COUNT, BoneState, HardwareTrackerId, MonoTime, PoseTime, Revision,
        RoomController, Rotation, TrackerIdentity, TrackerStatus,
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
        assert!(session.measurements.command(epoch, 8).is_none());
        let Some(Command::SetBoneProportions {
            epoch: ProfileEpoch(2),
            reset_to_defaults: false,
            updates,
        }) = session.measurements.command(epoch, 9)
        else {
            panic!("missing lower leg update");
        };
        assert_eq!(&*updates, &[(Box::<str>::from("LOWER_LEG"), 0.4)]);
        session.sync_reset(Some(1));
        assert!(session.measurements.command(epoch, 9).is_none());
        assert!(session.status().get("marked").is_none());
        assert!(session.mark.is_none());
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
}
