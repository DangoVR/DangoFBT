use dangofbt_domain::{Bone, Vector};
use dangofbt_viewport::camera::{GuideView, OrbitCamera};
use pangocairo::cairo::{self, LineCap};

use super::{Context, DARK, GUIDE_RIGHT, GuideMotion, INK, PRIMARY, color};

#[derive(Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
    depth: f32,
}

struct Part {
    a: Point,
    b: Point,
    width: f64,
    ink: u32,
}

impl Part {
    fn depth(&self) -> f32 {
        self.a.depth + self.b.depth
    }

    fn draw(&self, cr: &Context) -> Result<(), cairo::Error> {
        cr.move_to(self.a.x, self.a.y);
        cr.line_to(self.b.x, self.b.y);
        cr.set_line_width(self.width + 4.0);
        color(cr, DARK, 1.0);
        cr.stroke_preserve()?;
        cr.set_line_width(self.width);
        color(cr, self.ink, 1.0);
        cr.stroke()?;
        if self.width > 20.0 {
            let offset = self.width * 0.12;
            cr.move_to(self.a.x + offset, self.a.y + offset);
            cr.line_to(self.b.x + offset, self.b.y + offset);
            cr.set_line_width(self.width * 0.58);
            color(cr, DARK, 0.13);
            cr.stroke()?;
        }
        Ok(())
    }
}

pub(super) fn draw(cr: &Context, motion: GuideMotion, phase: f32) -> Result<(), cairo::Error> {
    use Bone::*;

    let pose = motion.sample(phase);
    // A frontal view keeps the reaching hand visible on either side of the torso.
    let view = match motion {
        GuideMotion::ReachLeft | GuideMotion::ReachRight => GuideView::Front,
        _ => GuideView::ThreeQuarter,
    };
    let matrix = OrbitCamera::new_guide(view).view_projection_matrix(1.0);
    let project = |[x, y, z]: [f32; 3]| {
        let clip = |i: usize| x * matrix[0][i] + y * matrix[1][i] + z * matrix[2][i] + matrix[3][i];
        let depth = clip(3);
        Point {
            x: f64::from((12.0 + GUIDE_RIGHT) * 0.5 + 360.0 * clip(0) / depth),
            y: f64::from(386.0 - 360.0 * clip(1) / depth),
            depth,
        }
    };
    let part = |a: Point, b: Point, width: f64, ink| Part {
        a,
        b,
        width: width * 10.4 / f64::from(a.depth + b.depth),
        ink,
    };
    let head = |bone: Bone| project(pose.bones[bone.index()].head.0);
    let tail = |bone: Bone| project(pose.bones[bone.index()].tail.0);
    let limb = |bone, width, ink| part(head(bone), tail(bone), width, ink);
    let face = &pose.bones[Head.index()];
    let visor =
        |x| project((face.head + face.rotation.rotate_vector(Vector::new(x, 0.0, -0.079))).0);
    let far = 0xa4b9c6;
    let near = 0xe3ecf2;
    let active = |side, ink| {
        if motion == side || motion == GuideMotion::Arms {
            PRIMARY
        } else {
            ink
        }
    };
    let left = active(GuideMotion::ReachLeft, far);
    let right = active(GuideMotion::ReachRight, near);
    let toes = if motion == GuideMotion::Heels {
        PRIMARY
    } else {
        near
    };
    let mut parts = [
        limb(Neck, 31.0, far),
        part(head(UpperChest), tail(LowerChest), 76.0, near),
        part(head(UpperWaist), tail(Hip), 64.0, far),
        part(head(LeftUpperLeg), head(RightUpperLeg), 47.0, near),
        limb(LeftShoulder, 31.0, far),
        limb(RightShoulder, 31.0, near),
        limb(LeftUpperArm, 29.0, far),
        limb(RightUpperArm, 29.0, near),
        limb(LeftLowerArm, 24.0, left),
        limb(RightLowerArm, 24.0, right),
        limb(LeftHand, 29.0, left),
        limb(RightHand, 29.0, right),
        limb(LeftUpperLeg, 43.0, far),
        limb(RightUpperLeg, 43.0, near),
        limb(LeftLowerLeg, 32.0, far),
        limb(RightLowerLeg, 32.0, near),
        part(head(LeftFoot), tail(LeftBigToe), 24.0, toes),
        part(head(RightFoot), tail(RightBigToe), 24.0, toes),
        limb(Head, 63.0, INK),
    ];
    parts.sort_unstable_by(|a, b| b.depth().total_cmp(&a.depth()));
    cr.set_line_cap(LineCap::Round);
    for segment in parts {
        segment.draw(cr)?;
    }
    part(visor(-0.05), visor(0.05), 16.0, PRIMARY).draw(cr)
}
