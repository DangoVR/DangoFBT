//! Head-rooted BVH recording from ordered DangoFBT pose snapshots.

use std::io::{self, Seek, SeekFrom, Write};

use dangofbt_domain::{BONE_COUNT, Bone, PoseFrame, PoseTime, SkeletonProportions};

const COUNT_WIDTH: usize = 19;
const TIME_WIDTH: usize = 9;
const DEFAULT_INTERVAL: f64 = 0.01;
const DEFAULT_T_POSE_INTERVAL: f64 = 0.008;

/// Writes one head-rooted BVH stream into a caller-owned seekable sink.
///
/// Use a buffered sink for files. Call [`Self::finish`] to patch the motion header.
#[derive(Debug)]
pub struct BvhWriter<W> {
    output: W,
    order: [Bone; BONE_COUNT],
    count_offset: u64,
    time_offset: u64,
    count: i64,
    motion_count: i64,
    default_interval: f64,
    times: Option<(PoseTime, PoseTime)>,
}

impl<W: Write + Seek> BvhWriter<W> {
    /// Writes the hierarchy and a placeholder motion header at the current sink position.
    ///
    /// # Errors
    /// Propagates errors from the sink.
    pub fn new(output: W, proportions: &SkeletonProportions) -> io::Result<Self> {
        Self::create(output, proportions, DEFAULT_INTERVAL)
    }

    /// Writes the hierarchy, placeholder motion header, and an initial T-pose reference frame
    /// using the provided `proportions`.
    ///
    /// # Errors
    /// Propagates errors from the sink.
    pub fn new_with_t_pose(output: W, proportions: &SkeletonProportions) -> io::Result<Self> {
        let mut writer = Self::create(output, proportions, DEFAULT_T_POSE_INTERVAL)?;
        writer.write_t_pose_frame(proportions)?;
        Ok(writer)
    }

    fn create(
        mut output: W,
        proportions: &SkeletonProportions,
        default_interval: f64,
    ) -> io::Result<Self> {
        let mut order = [Bone::Head; BONE_COUNT];
        output.write_all(b"HIERARCHY\n")?;
        write_joint(&mut output, proportions, Bone::Head, 0, &mut order)?;
        output.write_all(b"MOTION\nFrames: ")?;
        let count_offset = output.stream_position()?;
        write!(output, "{:<COUNT_WIDTH$}\nFrame Time: ", 0)?;
        let time_offset = output.stream_position()?;
        output.write_all(&frame_interval(default_interval)?)?;
        output.write_all(b"\n")?;

        Ok(Self {
            output,
            order,
            count_offset,
            time_offset,
            count: 0,
            motion_count: 0,
            default_interval,
            times: None,
        })
    }

    /// Writes a standing T-pose frame for `proportions` without affecting motion frame timing.
    ///
    /// # Errors
    /// Propagates errors from the sink.
    pub fn write_t_pose_frame(&mut self, proportions: &SkeletonProportions) -> io::Result<()> {
        let head_y = proportions.eye_height().0;
        write!(self.output, "{:?} {:?} {:?}", 0.0_f32, head_y, 0.0_f32)?;
        for &bone in &self.order {
            let z = match bone {
                Bone::LeftUpperArm => -90.0_f32,
                Bone::RightUpperArm => 90.0_f32,
                _ => 0.0_f32,
            };
            write!(self.output, " {z:?} {:?} {:?}", 0.0_f32, 0.0_f32)?;
        }
        self.output.write_all(b"\n")?;
        self.count += 1;
        Ok(())
    }

    /// Writes a frame using its solved timestamp and the head bone's world position.
    ///
    /// # Errors
    /// Rejects timestamps earlier than the last recorded frame and propagates sink errors.
    pub fn write_frame(&mut self, frame: &PoseFrame) -> io::Result<()> {
        let time = frame.solved_at;
        if self.times.is_some_and(|(_, last)| time < last) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "BVH frame time precedes the previous frame",
            ));
        }
        let [x, y, z] = frame.bones[Bone::Head.index()].head.0;
        write!(self.output, "{x:?} {y:?} {z:?}")?;
        for &bone in &self.order {
            let bone_rot = frame.bones[bone.index()].rotation;
            let local = match bone.parent() {
                Some(parent) => frame.bones[parent.index()].rotation.inverse() * bone_rot,
                None => bone_rot.into_space(),
            };
            let [x, y, z] = local.to_euler_zxy().map(f32::to_degrees);
            write!(self.output, " {z:?} {x:?} {y:?}")?;
        }
        self.output.write_all(b"\n")?;
        self.count += 1;
        self.motion_count += 1;
        self.times = Some((self.times.map_or(time, |(first, _)| first), time));
        Ok(())
    }

    /// Patches the frame count and mean frame interval, leaving the sink after the last row.
    ///
    /// Streams with fewer than two motion frames use the writer's default interval.
    ///
    /// # Errors
    /// Propagates sink errors or reports an interval that does not fit the header field.
    pub fn finish(mut self) -> io::Result<W> {
        let interval = match self.times {
            Some((first, last)) if self.motion_count > 1 => {
                let duration = last.0.as_duration() - first.0.as_duration();
                duration.as_secs_f64() / (self.motion_count - 1) as f64
            }
            _ => self.default_interval,
        };
        let interval = frame_interval(interval)?;
        let end = self.output.stream_position()?;
        self.output.seek(SeekFrom::Start(self.count_offset))?;
        write!(self.output, "{:<COUNT_WIDTH$}", self.count)?;
        self.output.seek(SeekFrom::Start(self.time_offset))?;
        self.output.write_all(&interval)?;
        self.output.seek(SeekFrom::Start(end))?;
        self.output.flush()?;
        Ok(self.output)
    }
}

fn frame_interval(seconds: f64) -> io::Result<[u8; TIME_WIDTH]> {
    let mut field = [b' '; TIME_WIDTH];
    write!(&mut &mut field[..], "{seconds:.4}").map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "BVH frame interval is too large",
        )
    })?;
    Ok(field)
}

fn write_joint<'a>(
    output: &mut impl Write,
    proportions: &SkeletonProportions,
    bone: Bone,
    depth: usize,
    order: &'a mut [Bone],
) -> io::Result<&'a mut [Bone]> {
    let (slot, mut remaining) = order
        .split_first_mut()
        .expect("BVH topology exceeds BONE_COUNT");
    *slot = bone;
    let name = joint_name(bone);
    indent(output, depth)?;
    if bone.parent().is_none() {
        writeln!(output, "ROOT {name}")?;
    } else {
        writeln!(output, "JOINT {name}")?;
    }
    indent(output, depth)?;
    output.write_all(b"{\n")?;
    indent(output, depth + 1)?;
    if let Some(parent) = bone.parent() {
        let offset = proportions.tail_offset(parent) + proportions.head_offset(bone).into_space();
        let [x, y, z] = offset.0;
        writeln!(output, "OFFSET {x:?} {y:?} {z:?}")?;
        indent(output, depth + 1)?;
        output.write_all(b"CHANNELS 3 Zrotation Xrotation Yrotation\n")?;
    } else {
        output.write_all(b"OFFSET 0.0 0.0 0.0\n")?;
        indent(output, depth + 1)?;
        output.write_all(
            b"CHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation Yrotation\n",
        )?;
    }
    let children = bone.children();
    if children.is_empty() {
        indent(output, depth + 1)?;
        output.write_all(b"End Site\n")?;
        indent(output, depth + 1)?;
        output.write_all(b"{\n")?;
        indent(output, depth + 2)?;
        output.write_all(b"OFFSET 0.0 0.0 0.0\n")?;
        indent(output, depth + 1)?;
        output.write_all(b"}\n")?;
    } else {
        for &child in children {
            remaining = write_joint(output, proportions, child, depth + 1, remaining)?;
        }
    }
    indent(output, depth)?;
    output.write_all(b"}\n")?;
    Ok(remaining)
}

fn indent(output: &mut impl Write, depth: usize) -> io::Result<()> {
    output.write_all(&[b'\t'; BONE_COUNT + 1][..depth])
}

fn joint_name(bone: Bone) -> &'static str {
    use Bone::*;
    match bone {
        Head => "HEAD",
        Neck => "NECK",
        UpperChest => "UPPER_CHEST",
        LowerChest => "LOWER_CHEST",
        UpperWaist => "UPPER_WAIST",
        LowerWaist => "LOWER_WAIST",
        Hip => "HIP",
        LeftUpperLeg => "LEFT_UPPER_LEG",
        LeftLowerLeg => "LEFT_LOWER_LEG",
        LeftFoot => "LEFT_FOOT",
        RightUpperLeg => "RIGHT_UPPER_LEG",
        RightLowerLeg => "RIGHT_LOWER_LEG",
        RightFoot => "RIGHT_FOOT",
        LeftShoulder => "LEFT_SHOULDER",
        LeftUpperArm => "LEFT_UPPER_ARM",
        LeftLowerArm => "LEFT_LOWER_ARM",
        LeftHand => "LEFT_HAND",
        RightShoulder => "RIGHT_SHOULDER",
        RightUpperArm => "RIGHT_UPPER_ARM",
        RightLowerArm => "RIGHT_LOWER_ARM",
        RightHand => "RIGHT_HAND",
        LeftThumbMetacarpal => "LEFT_THUMB_METACARPAL",
        LeftThumbProximal => "LEFT_THUMB_PROXIMAL",
        LeftThumbDistal => "LEFT_THUMB_DISTAL",
        LeftIndexProximal => "LEFT_INDEX_PROXIMAL",
        LeftIndexIntermediate => "LEFT_INDEX_INTERMEDIATE",
        LeftIndexDistal => "LEFT_INDEX_DISTAL",
        LeftMiddleProximal => "LEFT_MIDDLE_PROXIMAL",
        LeftMiddleIntermediate => "LEFT_MIDDLE_INTERMEDIATE",
        LeftMiddleDistal => "LEFT_MIDDLE_DISTAL",
        LeftRingProximal => "LEFT_RING_PROXIMAL",
        LeftRingIntermediate => "LEFT_RING_INTERMEDIATE",
        LeftRingDistal => "LEFT_RING_DISTAL",
        LeftLittleProximal => "LEFT_LITTLE_PROXIMAL",
        LeftLittleIntermediate => "LEFT_LITTLE_INTERMEDIATE",
        LeftLittleDistal => "LEFT_LITTLE_DISTAL",
        RightThumbMetacarpal => "RIGHT_THUMB_METACARPAL",
        RightThumbProximal => "RIGHT_THUMB_PROXIMAL",
        RightThumbDistal => "RIGHT_THUMB_DISTAL",
        RightIndexProximal => "RIGHT_INDEX_PROXIMAL",
        RightIndexIntermediate => "RIGHT_INDEX_INTERMEDIATE",
        RightIndexDistal => "RIGHT_INDEX_DISTAL",
        RightMiddleProximal => "RIGHT_MIDDLE_PROXIMAL",
        RightMiddleIntermediate => "RIGHT_MIDDLE_INTERMEDIATE",
        RightMiddleDistal => "RIGHT_MIDDLE_DISTAL",
        RightRingProximal => "RIGHT_RING_PROXIMAL",
        RightRingIntermediate => "RIGHT_RING_INTERMEDIATE",
        RightRingDistal => "RIGHT_RING_DISTAL",
        RightLittleProximal => "RIGHT_LITTLE_PROXIMAL",
        RightLittleIntermediate => "RIGHT_LITTLE_INTERMEDIATE",
        RightLittleDistal => "RIGHT_LITTLE_DISTAL",
        LeftBigToe => "LEFT_BIG_TOE",
        LeftIndexToe => "LEFT_INDEX_TOE",
        LeftMiddleToe => "LEFT_MIDDLE_TOE",
        LeftRingToe => "LEFT_RING_TOE",
        LeftLittleToe => "LEFT_LITTLE_TOE",
        RightBigToe => "RIGHT_BIG_TOE",
        RightIndexToe => "RIGHT_INDEX_TOE",
        RightMiddleToe => "RIGHT_MIDDLE_TOE",
        RightRingToe => "RIGHT_RING_TOE",
        RightLittleToe => "RIGHT_LITTLE_TOE",
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;
    use std::time::Duration;

    use dangofbt_domain::{
        BoneSpace, BoneState, Metres, MonoTime, Point, ProfileEpoch, Revision, Rotation, Vector,
    };

    use super::*;

    fn orientation_offset(
        proportions: &SkeletonProportions,
        bone: Bone,
    ) -> Rotation<BoneSpace, dangofbt_domain::WorldSpace> {
        Rotation::<BoneSpace, BoneSpace>::from_two_vectors(
            Vector::Y.scale(-1.0),
            proportions.tail_offset(bone),
        )
        .into_space()
    }

    fn rest_frame(millis: u64, xyz: [f32; 3], proportions: &SkeletonProportions) -> PoseFrame {
        let [x, y, z] = xyz;
        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        bones[Bone::Head.index()].head = Point::new(x, y, z);
        for bone in Bone::ALL {
            bones[bone.index()].output_orientation = orientation_offset(proportions, bone);
        }
        PoseFrame {
            sequence: 0,
            profile_epoch: ProfileEpoch(0),
            topology_revision: Revision(0),
            solved_at: PoseTime(MonoTime::from_elapsed(Duration::from_millis(millis))),
            bones,
            head_position: None,
        }
    }

    fn write_single_frame(proportions: &SkeletonProportions, pose: &PoseFrame) -> String {
        let mut writer = BvhWriter::new(Cursor::new(Vec::new()), proportions).unwrap();
        writer.write_frame(pose).unwrap();
        String::from_utf8(writer.finish().unwrap().into_inner()).unwrap()
    }

    fn parse_motion_channels(bvh: &str) -> Vec<f32> {
        let mut motion = bvh.split_once("MOTION\n").unwrap().1.lines();
        assert_eq!(motion.next(), Some("Frames: 1                  "));
        assert_eq!(motion.next(), Some("Frame Time: 0.0100   "));
        motion
            .next()
            .unwrap()
            .split_whitespace()
            .map(|number| number.parse().unwrap())
            .collect()
    }

    fn hierarchy_joint_offsets(hierarchy: &str) -> Vec<(String, [f32; 3])> {
        let mut offsets = Vec::new();
        let mut current_joint: Option<String> = None;
        for line in hierarchy.lines().map(str::trim) {
            if let Some(name) = line
                .strip_prefix("ROOT ")
                .or_else(|| line.strip_prefix("JOINT "))
            {
                current_joint = Some(name.to_owned());
            } else if line == "End Site" {
                current_joint = None;
            } else if let Some(coords) = line.strip_prefix("OFFSET ")
                && let Some(joint) = current_joint.take()
            {
                let parsed: Vec<f32> = coords
                    .split_whitespace()
                    .map(|value| value.parse().unwrap())
                    .collect();
                offsets.push((joint, [parsed[0], parsed[1], parsed[2]]));
            }
        }
        offsets
    }

    #[test]
    fn patches_motion_at_the_original_offset_without_touching_rows() {
        let mut sink = Cursor::new(b"prefix\n".to_vec());
        sink.set_position(7);
        let proportions = SkeletonProportions::DEFAULT;
        let mut writer = BvhWriter::new(sink, &proportions).unwrap();
        writer
            .write_frame(&rest_frame(10, [1.0, 2.0, 3.0], &proportions))
            .unwrap();
        writer
            .write_frame(&rest_frame(20, [4.0, 5.0, 6.0], &proportions))
            .unwrap();
        writer
            .write_frame(&rest_frame(50, [7.0, 8.0, 9.0], &proportions))
            .unwrap();
        let sink = writer.finish().unwrap();
        assert_eq!(sink.position(), sink.get_ref().len() as u64);
        let text = str::from_utf8(sink.get_ref()).unwrap();
        let (hierarchy, motion) = text.split_once("MOTION\n").unwrap();
        assert!(hierarchy.starts_with(concat!(
            "prefix\nHIERARCHY\nROOT HEAD\n{\n",
            "\tOFFSET 0.0 0.0 0.0\n",
            "\tCHANNELS 6 Xposition Yposition Zposition Zrotation Xrotation Yrotation\n",
            "\tJOINT NECK\n\t{\n\t\tOFFSET 0.0 0.0 0.0\n",
            "\t\tCHANNELS 3 Zrotation Xrotation Yrotation\n",
            "\t\tJOINT UPPER_CHEST\n\t\t{\n\t\t\tOFFSET 0.0 -0.1 0.0\n",
        )));
        assert_eq!(hierarchy.matches("JOINT ").count(), 60);
        assert_eq!(hierarchy.matches("End Site\n").count(), 20);
        assert!(
            hierarchy.find("JOINT LEFT_BIG_TOE").unwrap()
                < hierarchy.find("JOINT RIGHT_UPPER_LEG").unwrap()
        );
        let angles = " -0.0 0.0 0.0".repeat(61);
        let golden = format!(
            "Frames: 3                  \nFrame Time: 0.0200   \n1.0 2.0 3.0{angles}\n4.0 5.0 6.0{angles}\n7.0 8.0 9.0{angles}\n"
        );
        assert_eq!(motion.as_bytes(), golden.as_bytes());
    }

    #[test]
    fn emits_parent_local_output_rotations_in_zxy_channel_order() {
        let proportions = SkeletonProportions::DEFAULT;
        let mut pose = rest_frame(1, [0.0; 3], &proportions);
        let root = Rotation::from_euler_zxy(0.2, -0.3, 0.4);
        pose.bones[Bone::Head.index()].rotation = root;
        pose.bones[Bone::Neck.index()].rotation = root * Rotation::from_euler_zxy(-0.5, 0.6, 0.7);
        let text = write_single_frame(&proportions, &pose);
        let channels = parse_motion_channels(&text);
        assert_eq!(channels.len(), 186);
        for (actual, expected) in channels[3..9]
            .iter()
            .zip([0.4_f32, 0.2, -0.3, 0.7, -0.5, 0.6])
        {
            assert!((actual - expected.to_degrees()).abs() < 1e-4);
        }
    }

    #[test]
    fn writes_parent_tail_plus_child_head_offsets_for_hips_fingers_and_toes() {
        let proportions = SkeletonProportions::DEFAULT;
        let pose = rest_frame(1, [0.0; 3], &proportions);
        let text = write_single_frame(&proportions, &pose);
        let hierarchy = text.split_once("MOTION\n").unwrap().0;
        let offsets = hierarchy_joint_offsets(hierarchy);
        assert_eq!(offsets.len(), BONE_COUNT);

        let find_offset = |name: &str| {
            offsets
                .iter()
                .find_map(|(joint, offset)| (joint == name).then_some(*offset))
                .unwrap()
        };

        for bone in Bone::ALL {
            let expected = match bone.parent() {
                Some(parent) => {
                    (proportions.tail_offset(parent) + proportions.head_offset(bone).into_space()).0
                }
                None => [0.0, 0.0, 0.0],
            };
            let actual = find_offset(joint_name(bone));
            for (a, e) in actual.iter().zip(expected) {
                assert!((a - e).abs() < 1e-6, "{bone:?}: {actual:?} vs {expected:?}");
            }
        }

        // Spot-check hip-to-thigh, hand-to-finger, and foot-to-toe attachment points.
        let left_hip = find_offset("LEFT_UPPER_LEG");
        assert!((left_hip[0] - (-0.5 * proportions.hips_width)).abs() < 1e-6);
        assert!((left_hip[1] - (-proportions.hip)).abs() < 1e-6);
        assert_ne!(
            find_offset("LEFT_THUMB_METACARPAL"),
            [0.0, -proportions.hand, 0.0]
        );
        assert_ne!(
            find_offset("LEFT_BIG_TOE"),
            [0.0, 0.0, -proportions.foot_length]
        );
    }

    #[test]
    fn emits_zero_neutral_angles_for_all_joints_at_rest_pose() {
        let proportions = SkeletonProportions::for_eye_height(Metres(1.75));
        let pose = rest_frame(1, [0.0; 3], &proportions);
        let text = write_single_frame(&proportions, &pose);
        let channels = parse_motion_channels(&text);
        assert_eq!(channels.len(), 3 + BONE_COUNT * 3);

        for (i, angle) in channels[3..].iter().enumerate() {
            assert!(angle.abs() < 1e-4, "channel {i} non-zero at rest: {angle}");
        }
    }

    #[test]
    fn preserves_upper_legs_twist_in_output_angles() {
        let proportions = SkeletonProportions::DEFAULT;
        let writer_probe = BvhWriter::new(Cursor::new(Vec::new()), &proportions).unwrap();
        let order = writer_probe.order;

        let mut pose = rest_frame(1, [0.0; 3], &proportions);
        let twist_rad = 0.35_f32;
        let twist = Rotation::from_axis_angle(Vector::Y, twist_rad);
        pose.bones[Bone::LeftUpperLeg.index()].rotation = twist;
        pose.bones[Bone::LeftUpperLeg.index()].output_orientation =
            twist * orientation_offset(&proportions, Bone::LeftUpperLeg).into_space();

        let text = write_single_frame(&proportions, &pose);
        let channels = parse_motion_channels(&text);
        let leg_pos = order
            .iter()
            .position(|&bone| bone == Bone::LeftUpperLeg)
            .unwrap();
        let shin_pos = order
            .iter()
            .position(|&bone| bone == Bone::LeftLowerLeg)
            .unwrap();

        let leg_zxy = &channels[3 + leg_pos * 3..6 + leg_pos * 3];
        assert!(leg_zxy[0].abs() < 1e-4);
        assert!(leg_zxy[1].abs() < 1e-4);
        assert!((leg_zxy[2] - twist_rad.to_degrees()).abs() < 1e-4);

        let shin_zxy = &channels[3 + shin_pos * 3..6 + shin_pos * 3];
        assert!(shin_zxy[0].abs() < 1e-4);
        assert!(shin_zxy[1].abs() < 1e-4);
        assert!((shin_zxy[2] + twist_rad.to_degrees()).abs() < 1e-4);
    }

    #[test]
    fn t_pose_uses_current_proportions_and_excludes_reference_frame_from_interval() {
        let proportions = SkeletonProportions::for_eye_height(Metres(1.82));
        let mut writer = BvhWriter::new_with_t_pose(Cursor::new(Vec::new()), &proportions).unwrap();
        let order = writer.order;
        writer
            .write_frame(&rest_frame(100, [0.1, 1.7, 0.2], &proportions))
            .unwrap();
        writer
            .write_frame(&rest_frame(110, [0.1, 1.7, 0.2], &proportions))
            .unwrap();
        writer
            .write_frame(&rest_frame(124, [0.1, 1.7, 0.2], &proportions))
            .unwrap();
        let sink = writer.finish().unwrap();
        let text = str::from_utf8(sink.get_ref()).unwrap();
        let (_, motion) = text.split_once("MOTION\n").unwrap();
        let mut lines = motion.lines();
        assert_eq!(lines.next().unwrap().trim_end(), "Frames: 4");
        assert_eq!(lines.next().unwrap().trim_end(), "Frame Time: 0.0120");

        let t_pose_vals: Vec<f32> = lines
            .next()
            .unwrap()
            .split_whitespace()
            .map(|token| token.parse::<f32>().unwrap())
            .collect();
        assert_eq!(t_pose_vals.len(), 3 + BONE_COUNT * 3);
        assert_eq!(t_pose_vals[0], 0.0);
        assert!((t_pose_vals[1] - proportions.eye_height().0).abs() < 1e-5);
        assert_eq!(t_pose_vals[2], 0.0);

        for (index, &bone) in order.iter().enumerate() {
            let zxy = &t_pose_vals[3 + index * 3..6 + index * 3];
            let expected_z = match bone {
                Bone::LeftUpperArm => -90.0,
                Bone::RightUpperArm => 90.0,
                _ => 0.0,
            };
            assert!(
                (zxy[0] - expected_z).abs() < 1e-5 && zxy[1] == 0.0 && zxy[2] == 0.0,
                "{bone:?}: unexpected T-pose angles {zxy:?}"
            );
        }
    }

    #[test]
    fn t_pose_only_and_single_motion_frame_use_default_125hz_interval() {
        let proportions = SkeletonProportions::DEFAULT;
        let t_pose_only = BvhWriter::new_with_t_pose(Cursor::new(Vec::new()), &proportions)
            .unwrap()
            .finish()
            .unwrap();
        let text = str::from_utf8(t_pose_only.get_ref()).unwrap();
        assert!(text.lines().any(|line| line.trim_end() == "Frames: 1"));
        assert!(
            text.lines()
                .any(|line| line.trim_end() == "Frame Time: 0.0080")
        );

        let mut with_one =
            BvhWriter::new_with_t_pose(Cursor::new(Vec::new()), &proportions).unwrap();
        with_one
            .write_frame(&rest_frame(500, [0.0, 1.5, 0.0], &proportions))
            .unwrap();
        let with_one = with_one.finish().unwrap();
        let text = str::from_utf8(with_one.get_ref()).unwrap();
        assert!(text.lines().any(|line| line.trim_end() == "Frames: 2"));
        assert!(
            text.lines()
                .any(|line| line.trim_end() == "Frame Time: 0.0080")
        );
    }
}
