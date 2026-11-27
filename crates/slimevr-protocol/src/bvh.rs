//! Head-rooted BVH recording from ordered SlimeVR pose snapshots.

use std::io::{self, Seek, SeekFrom, Write};

use slimevr_domain::{BONE_COUNT, Bone, PoseFrame, PoseTime, SkeletonProportions};

const COUNT_WIDTH: usize = 19;
const TIME_WIDTH: usize = 9;
const DEFAULT_INTERVAL: f64 = 0.01;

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
    times: Option<(PoseTime, PoseTime)>,
}

impl<W: Write + Seek> BvhWriter<W> {
    /// Writes the hierarchy and a placeholder motion header at the current sink position.
    ///
    /// # Errors
    /// Propagates errors from the sink.
    pub fn new(mut output: W, proportions: &SkeletonProportions) -> io::Result<Self> {
        let mut order = [Bone::Head; BONE_COUNT];
        output.write_all(b"HIERARCHY\n")?;
        write_joint(&mut output, proportions, Bone::Head, 0, &mut order)?;
        output.write_all(b"MOTION\nFrames: ")?;
        let count_offset = output.stream_position()?;
        write!(output, "{:<COUNT_WIDTH$}\nFrame Time: ", 0)?;
        let time_offset = output.stream_position()?;
        output.write_all(&frame_interval(DEFAULT_INTERVAL)?)?;
        output.write_all(b"\n")?;

        Ok(Self {
            output,
            order,
            count_offset,
            time_offset,
            count: 0,
            times: None,
        })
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
            let world = frame.bones[bone.index()].output_orientation;
            let local = match bone.parent() {
                Some(parent) => frame.bones[parent.index()].output_orientation.inverse() * world,
                None => world.into_space(),
            };
            let [x, y, z] = local.to_euler_zxy().map(f32::to_degrees);
            write!(self.output, " {z:?} {x:?} {y:?}")?;
        }
        self.output.write_all(b"\n")?;
        self.count += 1;
        self.times = Some((self.times.map_or(time, |(first, _)| first), time));
        Ok(())
    }

    /// Patches the frame count and mean frame interval, leaving the sink after the last row.
    ///
    /// Streams with fewer than two frames use the default interval of 10 ms.
    ///
    /// # Errors
    /// Propagates sink errors or reports an interval that does not fit the header field.
    pub fn finish(mut self) -> io::Result<W> {
        let interval = match self.times {
            Some((first, last)) if self.count > 1 => {
                let duration = last.0.as_duration() - first.0.as_duration();
                duration.as_secs_f64() / (self.count - 1) as f64
            }
            _ => DEFAULT_INTERVAL,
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
        // The upstream BVH rig connects joints at the parent's rest tail.
        let [x, y, z] = proportions.tail_offset(parent).0;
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

    use slimevr_domain::{BoneState, MonoTime, Point, ProfileEpoch, Revision, Rotation};

    use super::*;

    fn frame(millis: u64, xyz: [f32; 3]) -> PoseFrame {
        let [x, y, z] = xyz;
        let mut bones = [BoneState::DEFAULT; BONE_COUNT];
        bones[Bone::Head.index()].head = Point::new(x, y, z);
        PoseFrame {
            sequence: 0,
            profile_epoch: ProfileEpoch(0),
            topology_revision: Revision(0),
            solved_at: PoseTime(MonoTime::from_elapsed(Duration::from_millis(millis))),
            bones,
            head_position: None,
        }
    }

    #[test]
    fn patches_motion_at_the_original_offset_without_touching_rows() {
        let mut sink = Cursor::new(b"prefix\n".to_vec());
        sink.set_position(7);
        let mut writer = BvhWriter::new(sink, &SkeletonProportions::DEFAULT).unwrap();
        writer.write_frame(&frame(10, [1.0, 2.0, 3.0])).unwrap();
        writer.write_frame(&frame(20, [4.0, 5.0, 6.0])).unwrap();
        writer.write_frame(&frame(50, [7.0, 8.0, 9.0])).unwrap();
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
        let mut writer =
            BvhWriter::new(Cursor::new(Vec::new()), &SkeletonProportions::DEFAULT).unwrap();
        let mut pose = frame(1, [0.0; 3]);
        let root = Rotation::from_euler_zxy(0.2, -0.3, 0.4);
        pose.bones[Bone::Head.index()].output_orientation = root;
        pose.bones[Bone::Neck.index()].output_orientation =
            root * Rotation::from_euler_zxy(-0.5, 0.6, 0.7);
        writer.write_frame(&pose).unwrap();
        let bytes = writer.finish().unwrap().into_inner();
        let text = str::from_utf8(&bytes).unwrap();
        let mut motion = text.split_once("MOTION\n").unwrap().1.lines();
        assert_eq!(motion.next(), Some("Frames: 1                  "));
        assert_eq!(motion.next(), Some("Frame Time: 0.0100   "));
        let channels: Vec<f32> = motion
            .next()
            .unwrap()
            .split_whitespace()
            .map(|number| number.parse().unwrap())
            .collect();
        assert_eq!(channels.len(), 186);
        for (actual, expected) in channels[3..9]
            .iter()
            .zip([0.4_f32, 0.2, -0.3, 0.7, -0.5, 0.6])
        {
            assert!((actual - expected.to_degrees()).abs() < 1e-4);
        }
    }
}
