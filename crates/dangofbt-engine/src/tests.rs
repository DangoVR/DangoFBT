mod autobone;
mod continuous_calibration;
mod controller_fallback;
mod fallback_and_health;
mod glove;
mod heading_drift;
mod ingress;
mod mounting;
mod profile_controls;
mod profiles_and_config;
mod recording;
mod resets;
mod step_mounting;
mod watchdog_and_replay;
pub(crate) use std::num::NonZeroU64;
pub(crate) use std::time::Duration;

pub(crate) use dangofbt_domain::{
    ActiveStatus, AutoBoneCommand, BONE_COUNT, Bone, BoneState, CaptureTime, ChannelIndex, Command,
    CommandError, CommandReceipt, DongleId, DriverSettingsPatch, FallbackFrameMeta,
    FallbackHandAvailability, HardwareTrackerId, IngressEvent, LiveChannel, MonoTime, PoseFrame,
    PoseTime, ProfileEpoch, RawRotation, RawSample, ResetKind, Rotation, SessionId,
    TrackerHardwareMeta, TrackerIdentity, TrackerStatus, TransportOrigin, Vector, WorldSpace,
};
pub(crate) use dangofbt_solver::SkeletonSolver;
pub(crate) use dangofbt_state::SettingsProfile;

pub(crate) use crate::{
    ACTIVE_TICK, Admission, AdmissionRing, AutoBoneAvailability, EngineEffect, EngineSink,
    IDLE_TICK, ReplayJournal, ReplayRunner, SealedAdvance, TopologyRead, TrackerImuSample,
    TrackingCore, WorldInput,
};

#[derive(Default)]
pub(crate) struct Collect {
    poses: Vec<PoseFrame>,
    fallback_metas: Vec<FallbackFrameMeta>,
    bvh: Vec<u64>,
    effects: Vec<EngineEffect>,
    imu_samples: Vec<TrackerImuSample>,
}

impl EngineSink for Collect {
    fn on_pose_solved(&mut self, frame: &PoseFrame) {
        self.poses.push(*frame);
    }
    fn on_pose_solved_with_fallback(&mut self, frame: &PoseFrame, fallback: &FallbackFrameMeta) {
        self.poses.push(*frame);
        self.fallback_metas.push(*fallback);
    }
    fn on_bvh_frame(&mut self, frame: &PoseFrame) {
        self.bvh.push(frame.sequence);
    }
    fn on_tracker_imu(&mut self, sample: TrackerImuSample) {
        self.imu_samples.push(sample);
    }
    fn on_effect(&mut self, effect: EngineEffect) {
        self.effects.push(effect);
    }
}

fn ms(ms: u64) -> MonoTime {
    MonoTime::from_elapsed(Duration::from_millis(ms))
}

fn channel(session: u64, channel: u16) -> LiveChannel {
    LiveChannel {
        session: SessionId(NonZeroU64::new(session).unwrap()),
        channel: ChannelIndex(channel),
    }
}

fn engine() -> TrackingCore {
    let mut solver = SkeletonSolver::new([BoneState::DEFAULT; BONE_COUNT]);
    solver.options.smoothing_strength = 0.0;
    solver.options.prediction_strength = 0.0;
    TrackingCore::new(solver)
}

fn admit(ring: &mut AdmissionRing, at: u64, input: WorldInput) {
    assert!(matches!(
        ring.admit(ms(at), input).unwrap(),
        Admission::Accepted(_)
    ));
}

fn registered(channel: LiveChannel, id: HardwareTrackerId, bone: Option<Bone>) -> WorldInput {
    WorldInput::Ingress(IngressEvent::TrackerRegistered {
        channel,
        identity: TrackerIdentity::Persistent(id),
        meta: TrackerHardwareMeta {
            imu_type: 3,
            board_type: 0,
            mcu_type: 0,
            firmware: "test".into(),
            intended_role: bone,
            reliable_reference: false,
            has_mag: false,
            ..TrackerHardwareMeta::default()
        },
    })
}

fn open(channel: LiveChannel, origin: TransportOrigin) -> WorldInput {
    WorldInput::Ingress(IngressEvent::SessionOpened {
        session: channel.session,
        origin,
    })
}

fn close(channel: LiveChannel) -> WorldInput {
    WorldInput::Ingress(IngressEvent::SessionClosed {
        session: channel.session,
    })
}

fn sample(channel: LiveChannel, at: u64, yaw: f32) -> WorldInput {
    let rotation = Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, yaw, 0.0);
    WorldInput::Ingress(IngressEvent::Sample {
        channel,
        sample: RawSample {
            captured_at: CaptureTime(ms(at)),
            pose_time: PoseTime(ms(at)),
            rotation: Some(RawRotation::from_wire_xyzw(rotation.xyzw())),
            position: None,
            accel_mps2: None,
            mag_ut: None,
        },
    })
}

fn command(ticket: u64, command: Command) -> WorldInput {
    WorldInput::Command {
        ticket_id: NonZeroU64::new(ticket).unwrap(),
        command,
    }
}

fn start_driver(ring: &mut AdmissionRing, at: u64, channel: LiveChannel) {
    admit(ring, at, open(channel, TransportOrigin::Driver));
    admit(
        ring,
        at,
        registered(
            channel,
            HardwareTrackerId::Driver {
                hardware_id: "T".into(),
            },
            Some(Bone::UpperChest),
        ),
    );
}

fn assert_frame_bits(left: &PoseFrame, right: &PoseFrame) {
    assert_eq!(left.sequence, right.sequence);
    assert_eq!(left.solved_at, right.solved_at);
    assert_eq!(left.profile_epoch, right.profile_epoch);
    assert_eq!(left.topology_revision, right.topology_revision);
    assert_eq!(
        left.head_position.map(|p| p.0.map(f32::to_bits)),
        right.head_position.map(|p| p.0.map(f32::to_bits))
    );
    for (left, right) in left.bones.iter().zip(right.bones.iter()) {
        assert_eq!(
            left.head.0.map(f32::to_bits),
            right.head.0.map(f32::to_bits)
        );
        assert_eq!(
            left.tail.0.map(f32::to_bits),
            right.tail.0.map(f32::to_bits)
        );
        assert_eq!(left.length.0.to_bits(), right.length.0.to_bits());
        assert_eq!(
            left.rotation.xyzw().map(f32::to_bits),
            right.rotation.xyzw().map(f32::to_bits)
        );
        assert_eq!(
            left.geometric_orientation.xyzw().map(f32::to_bits),
            right.geometric_orientation.xyzw().map(f32::to_bits)
        );
        assert_eq!(
            left.output_orientation.xyzw().map(f32::to_bits),
            right.output_orientation.xyzw().map(f32::to_bits)
        );
        assert_eq!(
            left.linear_velocity.0.map(f32::to_bits),
            right.linear_velocity.0.map(f32::to_bits)
        );
        assert_eq!(
            left.angular_velocity.0.map(f32::to_bits),
            right.angular_velocity.0.map(f32::to_bits)
        );
    }
}

fn yaw_sample(channel: LiveChannel, at: u64, yaw_deg: f32) -> WorldInput {
    let orientation =
        Rotation::<WorldSpace, WorldSpace>::from_euler_yxz(0.0, yaw_deg.to_radians(), 0.0);
    WorldInput::Ingress(IngressEvent::Sample {
        channel,
        sample: RawSample {
            captured_at: CaptureTime(ms(at)),
            pose_time: PoseTime(ms(at)),
            rotation: Some(RawRotation::from_wire_xyzw(orientation.xyzw())),
            position: None,
            accel_mps2: None,
            mag_ut: None,
        },
    })
}

fn sample_pose(
    channel: LiveChannel,
    at: u64,
    rotation: Option<Rotation<WorldSpace, WorldSpace>>,
    position: Option<dangofbt_domain::Point<WorldSpace>>,
) -> WorldInput {
    WorldInput::Ingress(IngressEvent::Sample {
        channel,
        sample: RawSample {
            captured_at: CaptureTime(ms(at)),
            pose_time: PoseTime(ms(at)),
            rotation: rotation.map(|r| RawRotation::from_wire_xyzw(r.xyzw())),
            position,
            accel_mps2: None,
            mag_ut: None,
        },
    })
}
