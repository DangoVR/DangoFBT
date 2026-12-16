use dangofbt_overlay::{HeightPose, Motion};
use dangofbt_viewport::camera::{GuideView, OrbitCamera};
use dangofbt_viewport::guide::GuideMotion;

use crate::pointer::GUIDE_RIGHT;

pub(super) const SIDE: u32 = 720;
pub(super) const LEFT: f32 = (12.0 + GUIDE_RIGHT - SIDE as f32) * 0.5;
pub(super) const TOP: f32 = 36.0;

pub(super) fn camera() -> OrbitCamera {
    OrbitCamera::new_guide(GuideView::ThreeQuarter)
}

pub(super) enum Visual {
    Rig(GuideMotion),
    Pose {
        #[cfg(windows)]
        pose: HeightPose,
        width: u32,
        height: u32,
        pixels: Vec<u8>,
    },
}

impl Visual {
    pub(super) fn prepare(motion: Motion) -> Result<Self, String> {
        Ok(Self::Rig(match motion {
            Motion::Stand => GuideMotion::Stand,
            Motion::Step => GuideMotion::Step,
            Motion::Bend => GuideMotion::Bend,
            Motion::ReachLeft => GuideMotion::ReachLeft,
            Motion::ReachRight => GuideMotion::ReachRight,
            Motion::Heels => GuideMotion::Heels,
            Motion::Arms => GuideMotion::Arms,
            Motion::Lean => GuideMotion::Lean,
            Motion::Height(pose) => return Self::pose(pose),
        }))
    }

    fn pose(pose: HeightPose) -> Result<Self, String> {
        let bytes: &[u8] = match pose {
            HeightPose::TouchFloor => {
                include_bytes!("../../../assets/images/user-height/touch-floor.webp")
            }
            HeightPose::PointDown => {
                include_bytes!("../../../assets/images/user-height/controller-ok.webp")
            }
            HeightPose::StandTall => {
                include_bytes!("../../../assets/images/user-height/stand-still.webp")
            }
            HeightPose::LookForward => {
                include_bytes!("../../../assets/images/user-height/look-forward-ok.webp")
            }
        };
        let mut decoder =
            image_webp::WebPDecoder::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
        let (width, height) = decoder.dimensions();
        let mut pixels = vec![0; width as usize * height as usize * 4];
        decoder.read_image(&mut pixels).map_err(|e| e.to_string())?;
        for pixel in pixels.as_chunks_mut::<4>().0 {
            *pixel = premultiply(*pixel);
            #[cfg(windows)]
            pixel.swap(0, 2);
        }
        Ok(Self::Pose {
            #[cfg(windows)]
            pose,
            width,
            height,
            pixels,
        })
    }
}

pub(super) fn premultiply([r, g, b, a]: [u8; 4]) -> [u8; 4] {
    let scale = |c: u8| ((u16::from(c) * u16::from(a) + 127) / 255) as u8;
    [scale(r), scale(g), scale(b), a]
}
