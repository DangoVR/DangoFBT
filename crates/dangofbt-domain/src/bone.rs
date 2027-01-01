//! Canonical anatomical topology and rest geometry.

use crate::{BoneSpace, Metres, ParentSpace, Point, Rotation, Vector, WorldSpace};

/// Number of canonical anatomical bones in the SlimeVR head-rooted rig.
pub const BONE_COUNT: usize = 61;

/// Anatomical side, independent of the viewer or camera orientation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoneSide {
    Center,
    Left,
    Right,
}

/// Non-overlapping anatomical groups. Hands include fingers; toes are separate from feet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoneRegion {
    Head,
    Torso,
    LeftLeg,
    RightLeg,
    LeftArm,
    RightArm,
    LeftHand,
    RightHand,
    Feet,
    Toes,
}

macro_rules! define_topology {
    ($($bone:ident => ($parent:expr, $wire:literal, $side:ident, $region:ident, $mirror:expr)),+ $(,)?) => {
        /// Canonical 61-bone topological enum (parents always precede children).
        /// SolarXR `BodyPart::NONE` (`0`) does not exist in [`Bone`]; use `Option<Bone>`.
        #[repr(u8)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, bincode::Encode, bincode::Decode)]
        pub enum Bone {
            $($bone),+
        }

        impl Bone {
            /// All 61 bones in strict parent-before-child topological order.
            pub const ALL: [Self; BONE_COUNT] = [$(Self::$bone),+];

            /// Zero-based index into `[T; BONE_COUNT]`.
            #[inline]
            #[must_use]
            pub const fn index(self) -> usize {
                self as usize
            }

            /// Direct anatomical parent (`None` only for [`Bone::Head`]).
            #[inline]
            #[must_use]
            pub const fn parent(self) -> Option<Self> {
                const PARENTS: [Option<Bone>; BONE_COUNT] = [$($parent),+];
                PARENTS[self.index()]
            }

            /// Opposite-side counterpart. Midline bones have no counterpart.
            pub const fn mirror(self) -> Option<Self> {
                const MIRRORS: [Option<Bone>; BONE_COUNT] = [$($mirror),+];
                MIRRORS[self.index()]
            }

            pub const fn side(self) -> BoneSide {
                const SIDES: [BoneSide; BONE_COUNT] = [$(BoneSide::$side),+];
                SIDES[self.index()]
            }

            pub const fn region(self) -> BoneRegion {
                const REGIONS: [BoneRegion; BONE_COUNT] = [$(BoneRegion::$region),+];
                REGIONS[self.index()]
            }

            /// Wire `BodyPart` discriminant, not the topological index.
            pub const fn solarxr_body_part_id(self) -> u8 {
                const IDS: [u8; BONE_COUNT] = [$($wire),+];
                IDS[self.index()]
            }

            /// Decodes a SolarXR `BodyPart`. `NONE` and unrecognized IDs yield `None`.
            pub const fn from_solarxr_body_part_id(id: u8) -> Option<Self> {
                match id {
                    $($wire => Some(Self::$bone),)+
                    _ => None,
                }
            }
        }
    };
}

use Bone::*;

// Parents: skeleton/bodypart-structure.kt BODY_PART_HIERARCHY_MAP.
// Wire IDs: solarxr-protocol/schema/datatypes/datatypes.fbs BodyPart.
define_topology! {
    Head => (None, 1, Center, Head, None),
    Neck => (Some(Head), 2, Center, Head, None),
    UpperChest => (Some(Neck), 3, Center, Torso, None),
    LowerChest => (Some(UpperChest), 4, Center, Torso, None),
    UpperWaist => (Some(LowerChest), 5, Center, Torso, None),
    LowerWaist => (Some(UpperWaist), 6, Center, Torso, None),
    Hip => (Some(LowerWaist), 7, Center, Torso, None),
    LeftUpperLeg => (Some(Hip), 8, Left, LeftLeg, Some(RightUpperLeg)),
    LeftLowerLeg => (Some(LeftUpperLeg), 10, Left, LeftLeg, Some(RightLowerLeg)),
    LeftFoot => (Some(LeftLowerLeg), 12, Left, Feet, Some(RightFoot)),
    RightUpperLeg => (Some(Hip), 9, Right, RightLeg, Some(LeftUpperLeg)),
    RightLowerLeg => (Some(RightUpperLeg), 11, Right, RightLeg, Some(LeftLowerLeg)),
    RightFoot => (Some(RightLowerLeg), 13, Right, Feet, Some(LeftFoot)),
    LeftShoulder => (Some(Neck), 20, Left, LeftArm, Some(RightShoulder)),
    LeftUpperArm => (Some(LeftShoulder), 14, Left, LeftArm, Some(RightUpperArm)),
    LeftLowerArm => (Some(LeftUpperArm), 16, Left, LeftArm, Some(RightLowerArm)),
    LeftHand => (Some(LeftLowerArm), 18, Left, LeftHand, Some(RightHand)),
    RightShoulder => (Some(Neck), 21, Right, RightArm, Some(LeftShoulder)),
    RightUpperArm => (Some(RightShoulder), 15, Right, RightArm, Some(LeftUpperArm)),
    RightLowerArm => (Some(RightUpperArm), 17, Right, RightArm, Some(LeftLowerArm)),
    RightHand => (Some(RightLowerArm), 19, Right, RightHand, Some(LeftHand)),
    LeftThumbMetacarpal => (Some(LeftHand), 22, Left, LeftHand, Some(RightThumbMetacarpal)),
    LeftThumbProximal => (Some(LeftThumbMetacarpal), 23, Left, LeftHand, Some(RightThumbProximal)),
    LeftThumbDistal => (Some(LeftThumbProximal), 24, Left, LeftHand, Some(RightThumbDistal)),
    LeftIndexProximal => (Some(LeftHand), 25, Left, LeftHand, Some(RightIndexProximal)),
    LeftIndexIntermediate => (Some(LeftIndexProximal), 26, Left, LeftHand, Some(RightIndexIntermediate)),
    LeftIndexDistal => (Some(LeftIndexIntermediate), 27, Left, LeftHand, Some(RightIndexDistal)),
    LeftMiddleProximal => (Some(LeftHand), 28, Left, LeftHand, Some(RightMiddleProximal)),
    LeftMiddleIntermediate => (Some(LeftMiddleProximal), 29, Left, LeftHand, Some(RightMiddleIntermediate)),
    LeftMiddleDistal => (Some(LeftMiddleIntermediate), 30, Left, LeftHand, Some(RightMiddleDistal)),
    LeftRingProximal => (Some(LeftHand), 31, Left, LeftHand, Some(RightRingProximal)),
    LeftRingIntermediate => (Some(LeftRingProximal), 32, Left, LeftHand, Some(RightRingIntermediate)),
    LeftRingDistal => (Some(LeftRingIntermediate), 33, Left, LeftHand, Some(RightRingDistal)),
    LeftLittleProximal => (Some(LeftHand), 34, Left, LeftHand, Some(RightLittleProximal)),
    LeftLittleIntermediate => (Some(LeftLittleProximal), 35, Left, LeftHand, Some(RightLittleIntermediate)),
    LeftLittleDistal => (Some(LeftLittleIntermediate), 36, Left, LeftHand, Some(RightLittleDistal)),
    RightThumbMetacarpal => (Some(RightHand), 37, Right, RightHand, Some(LeftThumbMetacarpal)),
    RightThumbProximal => (Some(RightThumbMetacarpal), 38, Right, RightHand, Some(LeftThumbProximal)),
    RightThumbDistal => (Some(RightThumbProximal), 39, Right, RightHand, Some(LeftThumbDistal)),
    RightIndexProximal => (Some(RightHand), 40, Right, RightHand, Some(LeftIndexProximal)),
    RightIndexIntermediate => (Some(RightIndexProximal), 41, Right, RightHand, Some(LeftIndexIntermediate)),
    RightIndexDistal => (Some(RightIndexIntermediate), 42, Right, RightHand, Some(LeftIndexDistal)),
    RightMiddleProximal => (Some(RightHand), 43, Right, RightHand, Some(LeftMiddleProximal)),
    RightMiddleIntermediate => (Some(RightMiddleProximal), 44, Right, RightHand, Some(LeftMiddleIntermediate)),
    RightMiddleDistal => (Some(RightMiddleIntermediate), 45, Right, RightHand, Some(LeftMiddleDistal)),
    RightRingProximal => (Some(RightHand), 46, Right, RightHand, Some(LeftRingProximal)),
    RightRingIntermediate => (Some(RightRingProximal), 47, Right, RightHand, Some(LeftRingIntermediate)),
    RightRingDistal => (Some(RightRingIntermediate), 48, Right, RightHand, Some(LeftRingDistal)),
    RightLittleProximal => (Some(RightHand), 49, Right, RightHand, Some(LeftLittleProximal)),
    RightLittleIntermediate => (Some(RightLittleProximal), 50, Right, RightHand, Some(LeftLittleIntermediate)),
    RightLittleDistal => (Some(RightLittleIntermediate), 51, Right, RightHand, Some(LeftLittleDistal)),
    LeftBigToe => (Some(LeftFoot), 52, Left, Toes, Some(RightBigToe)),
    LeftIndexToe => (Some(LeftFoot), 53, Left, Toes, Some(RightIndexToe)),
    LeftMiddleToe => (Some(LeftFoot), 54, Left, Toes, Some(RightMiddleToe)),
    LeftRingToe => (Some(LeftFoot), 55, Left, Toes, Some(RightRingToe)),
    LeftLittleToe => (Some(LeftFoot), 56, Left, Toes, Some(RightLittleToe)),
    RightBigToe => (Some(RightFoot), 57, Right, Toes, Some(LeftBigToe)),
    RightIndexToe => (Some(RightFoot), 58, Right, Toes, Some(LeftIndexToe)),
    RightMiddleToe => (Some(RightFoot), 59, Right, Toes, Some(LeftMiddleToe)),
    RightRingToe => (Some(RightFoot), 60, Right, Toes, Some(LeftRingToe)),
    RightLittleToe => (Some(RightFoot), 61, Right, Toes, Some(LeftLittleToe)),
}

impl Bone {
    /// Direct anatomical children, in topological order.
    pub fn children(self) -> &'static [Self] {
        const TABLE: ([Bone; BONE_COUNT - 1], [usize; BONE_COUNT + 1]) = {
            let mut children = [Head; BONE_COUNT - 1];
            let mut starts = [0; BONE_COUNT + 1];
            let mut next = 0;
            let mut parent = 0;
            while parent < BONE_COUNT {
                starts[parent] = next;
                let mut child = parent + 1;
                while child < BONE_COUNT {
                    let bone = Bone::ALL[child];
                    if let Some(p) = bone.parent()
                        && p.index() == parent
                    {
                        children[next] = bone;
                        next += 1;
                    }
                    child += 1;
                }
                parent += 1;
            }
            starts[BONE_COUNT] = next;
            (children, starts)
        };
        let i = self.index();
        &TABLE.0[TABLE.1[i]..TABLE.1[i + 1]]
    }

    /// Default resolved head-to-tail distance divided by default standing eye height.
    /// Includes the shoulder diagonal and the lower leg's signed foot shift.
    pub fn default_length_ratio(self) -> f32 {
        SkeletonProportions::DEFAULT.bone_length(self).0 / SkeletonProportions::DEFAULT_HEIGHT.0
    }
}

/// SolarXR `SkeletonBone` measurements in metres. Unlike [`Bone`], measurements
/// can control both sides at once, or specify widths rather than tail lengths.
#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub struct SkeletonProportions {
    pub neck: f32,
    pub upper_chest: f32,
    pub lower_chest: f32,
    pub upper_waist: f32,
    pub lower_waist: f32,
    pub hip: f32,
    pub hips_width: f32,
    pub upper_leg: f32,
    pub lower_leg: f32,
    pub foot_distance: f32,
    pub foot_length: f32,
    pub foot_shift: f32,
    pub shoulders_distance: f32,
    pub shoulders_width: f32,
    pub upper_arm: f32,
    pub lower_arm: f32,
    pub hand: f32,
}

impl SkeletonProportions {
    /// `BONE_SPECS.default` and `DEFAULT_PROPORTIONS` from `skeleton/proportions.kt`, with the
    /// ankle vertical offset separated into `foot_distance` (`lower_leg + foot_distance == 0.50`).
    pub const DEFAULT: Self = Self {
        neck: 0.1,
        upper_chest: 0.168,
        lower_chest: 0.168,
        upper_waist: 0.105,
        lower_waist: 0.105,
        hip: 0.05,
        hips_width: 0.23,
        upper_leg: 0.4,
        lower_leg: 0.43,
        foot_distance: 0.07,
        foot_length: 0.115,
        foot_shift: -0.02,
        shoulders_distance: 0.05,
        shoulders_width: 0.35,
        upper_arm: 0.29,
        lower_arm: 0.27,
        hand: 0.073,
    };

    /// `DEFAULT_HEIGHT` in `skeleton/proportions.kt`: neck through hip plus one leg's vertical lengths.
    pub const DEFAULT_HEIGHT: Metres = Self::DEFAULT.eye_height();

    /// Fraction of standing stature used for the headset's eye height.
    pub const EYE_HEIGHT_TO_HEIGHT_RATIO: f32 = 0.936;

    /// Standing eye height; measures vertical components, not lengths of diagonals.
    pub const fn eye_height(self) -> Metres {
        // Match HeightContributingBones.sumOf { it.toDouble() }.toFloat().
        Metres(
            (self.neck as f64
                + self.upper_chest as f64
                + self.lower_chest as f64
                + self.upper_waist as f64
                + self.lower_waist as f64
                + self.hip as f64
                + self.upper_leg as f64
                + self.lower_leg as f64
                + self.foot_distance as f64) as f32,
        )
    }

    /// Default measurements for a standing eye height, using the survey curves and
    /// trunk/leg renormalization from `skeleton/proportions.kt` (`computeDefaultProportionsByBone`).
    pub fn for_eye_height(height: Metres) -> Self {
        let stature = height.0 / Self::EYE_HEIGHT_TO_HEIGHT_RATIO;
        let d = Self::DEFAULT;
        let reference = Self::DEFAULT_HEIGHT.0;
        let scale = |metres| metres / reference;
        let mut weights = Self {
            neck: scale(d.neck),
            upper_chest: scale(d.upper_chest),
            lower_chest: scale(d.lower_chest),
            upper_waist: scale(d.upper_waist),
            lower_waist: scale(d.lower_waist),
            hip: scale(d.hip),
            hips_width: scale(d.hips_width),
            upper_leg: scale(d.upper_leg) * interpolate(UPPER_LEG_LENGTH_BY_STATURE, stature),
            lower_leg: scale(d.lower_leg) * interpolate(LOWER_LEG_LENGTH_BY_STATURE, stature),
            foot_distance: scale(d.foot_distance),
            foot_length: scale(d.foot_length) * interpolate(FOOT_LENGTH_BY_STATURE, stature),
            foot_shift: scale(d.foot_shift),
            shoulders_distance: scale(d.shoulders_distance),
            shoulders_width: scale(d.shoulders_width)
                * interpolate(SHOULDERS_WIDTH_BY_STATURE, stature),
            upper_arm: scale(d.upper_arm) * interpolate(UPPER_ARM_LENGTH_BY_STATURE, stature),
            lower_arm: scale(d.lower_arm) * interpolate(LOWER_ARM_LENGTH_BY_STATURE, stature),
            hand: scale(d.hand) * interpolate(HAND_LENGTH_BY_STATURE, stature),
        };
        let height_weight = weights.eye_height().0;
        for weight in [
            &mut weights.neck,
            &mut weights.upper_chest,
            &mut weights.lower_chest,
            &mut weights.upper_waist,
            &mut weights.lower_waist,
            &mut weights.hip,
            &mut weights.upper_leg,
            &mut weights.lower_leg,
            &mut weights.foot_distance,
        ] {
            *weight = height.0 * (*weight / height_weight);
        }
        for weight in [
            &mut weights.hips_width,
            &mut weights.foot_length,
            &mut weights.foot_shift,
            &mut weights.shoulders_distance,
            &mut weights.shoulders_width,
            &mut weights.upper_arm,
            &mut weights.lower_arm,
            &mut weights.hand,
        ] {
            *weight *= height.0;
        }
        weights
    }

    /// Head-to-tail vector in the bone's rest frame (`skeleton/proportions.kt` `toBoneOffsets`).
    pub fn tail_offset(self, bone: Bone) -> Vector<BoneSpace> {
        let dir = match bone {
            Head => return Vector::ZERO,
            Neck => self.neck,
            UpperChest => self.upper_chest,
            LowerChest => self.lower_chest,
            UpperWaist => self.upper_waist,
            LowerWaist => self.lower_waist,
            Hip => self.hip,
            LeftUpperLeg | RightUpperLeg => self.upper_leg,
            LeftLowerLeg | RightLowerLeg => {
                return Vector::new(0.0, -self.lower_leg, -self.foot_shift);
            }
            LeftFoot | RightFoot => {
                return Vector::new(0.0, -self.foot_distance, -self.foot_length);
            }
            LeftShoulder | RightShoulder => {
                return Vector::new(
                    sideways(bone, -0.5 * self.shoulders_width),
                    -self.shoulders_distance,
                    0.0,
                );
            }
            LeftUpperArm | RightUpperArm => self.upper_arm,
            LeftLowerArm | RightLowerArm => self.lower_arm,
            LeftHand | RightHand => self.hand,
            _ => {
                let Some((finger, segment)) = finger_segment(bone) else {
                    let toe = toe_index(bone);
                    return Vector::new(0.0, 0.0, -self.foot_length * TOE_LENGTH_FRACTIONS[toe]);
                };
                let length = self.hand * finger.length_fraction * PHALANX_RATIOS[segment];
                let [x, y, z] = finger.direction.0;
                return Vector::new(sideways(bone, x) * length, y * length, z * length);
            }
        };
        Vector::new(0.0, -dir, 0.0)
    }

    /// Offset from the parent tail to this bone's head, in the parent's rest frame.
    pub fn head_offset(self, bone: Bone) -> Vector<ParentSpace> {
        // BONE_VALUE_TO_HEAD_OFFSETS, getFingerHeadOffsets, and getToeHeadOffsets.
        match bone {
            LeftUpperLeg | RightUpperLeg => {
                Vector::new(sideways(bone, -0.5 * self.hips_width), 0.0, 0.0)
            }
            _ if bone.region() == BoneRegion::Toes => {
                let x = sideways(bone, TOE_HEAD_OFFSETS_X[toe_index(bone)] * self.foot_length);
                Vector::new(x, 0.0, 0.0)
            }
            _ => match finger_segment(bone) {
                Some((finger, 0)) => {
                    let [x, y, z] = finger.knuckle;
                    Vector::new(sideways(bone, x) * self.hand, y * self.hand, z * self.hand)
                }
                _ => Vector::ZERO,
            },
        }
    }

    /// Resolved head-to-tail length. Head offsets are not part of bone length.
    pub fn bone_length(self, bone: Bone) -> Metres {
        Metres(self.tail_offset(bone).length())
    }
}

impl Default for SkeletonProportions {
    fn default() -> Self {
        Self::DEFAULT
    }
}

fn sideways(bone: Bone, left_x: f32) -> f32 {
    if bone.side() == BoneSide::Right {
        -left_x
    } else {
        left_x
    }
}

// Finger and toe constants from `skeleton/proportions.kt` FINGERS, PHALANX_RATIOS,
// and TOES. Thumb direction is unit(0.05, -1.0, -0.7), as in getFingerOffsets.
const PHALANX_RATIOS: [f32; 3] = [0.5, 0.283, 0.217];
const TOE_LENGTH_FRACTIONS: [f32; 5] = [0.27, 0.24, 0.23, 0.21, 0.18];
const TOE_HEAD_OFFSETS_X: [f32; 5] = [0.23, 0.106, -0.01, -0.122, -0.23];

struct Finger {
    length_fraction: f32,
    knuckle: [f32; 3],
    direction: Vector<BoneSpace>,
}

static FINGERS: [Finger; 5] = [
    Finger {
        length_fraction: 0.72,
        knuckle: [0.16, 0.6, -0.4],
        direction: Vector::new(0.040_927_276, -0.818_545_46, -0.572_981_83),
    },
    Finger {
        length_fraction: 0.805,
        knuckle: [0.03, 0.05, -0.34],
        direction: Vector::new(0.0, -1.0, 0.0),
    },
    Finger {
        length_fraction: 0.92,
        knuckle: [0.04, 0.0, -0.11],
        direction: Vector::new(0.0, -1.0, 0.0),
    },
    Finger {
        length_fraction: 0.805,
        knuckle: [0.03, 0.03, 0.11],
        direction: Vector::new(0.0, -1.0, 0.0),
    },
    Finger {
        length_fraction: 0.67,
        knuckle: [0.0, 0.1, 0.31],
        direction: Vector::new(0.0, -1.0, 0.0),
    },
];

fn finger_segment(bone: Bone) -> Option<(&'static Finger, usize)> {
    let index = bone.index();
    let within_hand = match index {
        i if (LeftThumbMetacarpal.index()..=LeftLittleDistal.index()).contains(&i) => {
            i - LeftThumbMetacarpal.index()
        }
        i if (RightThumbMetacarpal.index()..=RightLittleDistal.index()).contains(&i) => {
            i - RightThumbMetacarpal.index()
        }
        _ => return None,
    };
    Some((&FINGERS[within_hand / 3], within_hand % 3))
}

fn toe_index(bone: Bone) -> usize {
    (bone.index() - LeftBigToe.index()) % TOE_LENGTH_FRACTIONS.len()
}

// `skeleton/proportions.kt` survey curves, keyed by stature, not by eye height.
const UPPER_LEG_LENGTH_BY_STATURE: &[(f32, f32)] = &[
    (0.9, 0.864),
    (1.0, 0.889),
    (1.1, 0.927),
    (1.2, 0.964),
    (1.3, 0.980),
    (1.4, 0.990),
    (1.5, 0.990),
    (1.6, 1.000),
];
const LOWER_LEG_LENGTH_BY_STATURE: &[(f32, f32)] = &[
    (0.9, 0.872),
    (1.0, 0.893),
    (1.1, 0.922),
    (1.2, 0.953),
    (1.3, 0.983),
    (1.4, 1.000),
];
const UPPER_ARM_LENGTH_BY_STATURE: &[(f32, f32)] = &[
    (0.8, 0.917),
    (0.9, 0.929),
    (1.0, 0.933),
    (1.1, 0.938),
    (1.2, 0.947),
    (1.3, 0.960),
    (1.4, 0.979),
    (1.5, 1.000),
];
const LOWER_ARM_LENGTH_BY_STATURE: &[(f32, f32)] = &[
    (0.9, 0.950),
    (1.0, 0.961),
    (1.1, 0.971),
    (1.2, 0.970),
    (1.3, 0.975),
    (1.4, 0.982),
    (1.5, 0.986),
    (1.6, 1.000),
];
const HAND_LENGTH_BY_STATURE: &[(f32, f32)] = &[
    (0.8, 1.045),
    (0.9, 1.046),
    (1.0, 1.041),
    (1.1, 1.031),
    (1.2, 1.019),
    (1.3, 1.011),
    (1.4, 1.012),
    (1.5, 1.010),
    (1.6, 1.000),
];
const FOOT_LENGTH_BY_STATURE: &[(f32, f32)] = &[
    (0.8, 1.039),
    (0.9, 1.049),
    (1.0, 1.048),
    (1.1, 1.041),
    (1.2, 1.039),
    (1.3, 1.040),
    (1.4, 1.039),
    (1.5, 1.026),
    (1.6, 1.000),
];
const SHOULDERS_WIDTH_BY_STATURE: &[(f32, f32)] = &[
    (0.9, 1.053),
    (1.0, 1.043),
    (1.1, 1.031),
    (1.2, 1.019),
    (1.3, 1.000),
];

fn interpolate(curve: &[(f32, f32)], stature: f32) -> f32 {
    let upper = curve.partition_point(|&(height, _)| height <= stature);
    if upper == 0 {
        curve[0].1
    } else if upper == curve.len() {
        curve[upper - 1].1
    } else {
        let (x0, y0) = curve[upper - 1];
        let (x1, y1) = curve[upper];
        y0 + (y1 - y0) * (stature - x0) / (x1 - x0)
    }
}

/// State of a solved bone. Output-only orientation corrections do not alter geometry.
#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub struct BoneState {
    pub head: Point<WorldSpace>,
    pub tail: Point<WorldSpace>,
    pub length: Metres,
    /// Post-twist segment world rotation (identity at rest for all 61 bones; SolarXR `Bone.rotation`, OSC, VMC, BVH).
    pub rotation: Rotation<BoneSpace, WorldSpace>,
    /// Pre-twist bone-aligned orientation (`Q * O`; satisfies `head + geometric_orientation * (0, -length, 0) == tail`).
    pub geometric_orientation: Rotation<BoneSpace, WorldSpace>,
    /// Post-twist bone-aligned orientation (`Q' * O`; SolarXR `Bone.orientation` / OpenVR driver, 3D viewport).
    pub output_orientation: Rotation<BoneSpace, WorldSpace>,
    pub linear_velocity: Vector<WorldSpace>,
    pub angular_velocity: Vector<WorldSpace>,
}

impl BoneState {
    /// Empty bone at the origin with identity rotations and zero velocity.
    pub const DEFAULT: Self = Self {
        head: Point::ORIGIN,
        tail: Point::ORIGIN,
        length: Metres(0.0),
        rotation: Rotation::IDENTITY,
        geometric_orientation: Rotation::IDENTITY,
        output_orientation: Rotation::IDENTITY,
        linear_velocity: Vector::ZERO,
        angular_velocity: Vector::ZERO,
    };

    /// Creates a stationary bone from its solved geometry and its initial output orientation.
    pub fn new(
        head: Point<WorldSpace>,
        tail: Point<WorldSpace>,
        orientation: Rotation<BoneSpace, WorldSpace>,
    ) -> Self {
        Self {
            head,
            tail,
            length: Metres(head.distance(tail)),
            rotation: orientation,
            geometric_orientation: orientation,
            output_orientation: orientation,
            ..Self::DEFAULT
        }
    }

    /// Changes the emitted segment rotation without moving endpoints or changing geometric orientation.
    pub const fn with_rotation(self, rotation: Rotation<BoneSpace, WorldSpace>) -> Self {
        Self { rotation, ..self }
    }

    /// Changes the emitted orientation without moving endpoints or changing the solved rotation.
    pub const fn with_output_orientation(
        self,
        output_orientation: Rotation<BoneSpace, WorldSpace>,
    ) -> Self {
        Self {
            output_orientation,
            ..self
        }
    }
}

impl Default for BoneState {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Adjustable virtual tracker points, in the order used by the editor.
pub const GAME_OFFSET_BONES: [Bone; 8] = [
    Bone::Hip,
    Bone::LeftFoot,
    Bone::RightFoot,
    Bone::LeftUpperLeg,
    Bone::RightUpperLeg,
    Bone::UpperChest,
    Bone::LeftUpperArm,
    Bone::RightUpperArm,
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
pub enum HipOutputAnchor {
    #[default]
    Legs,
    Pelvis,
    Waist,
    Custom(u8),
}

impl HipOutputAnchor {
    #[must_use]
    pub const fn from_percent(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Legs),
            50 => Some(Self::Pelvis),
            100 => Some(Self::Waist),
            1..=49 | 51..=99 => Some(Self::Custom(value)),
            _ => None,
        }
    }

    #[must_use]
    pub const fn percent(self) -> u8 {
        match self {
            Self::Legs => 0,
            Self::Pelvis => 50,
            Self::Waist => 100,
            Self::Custom(value) => value,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Legs => "legs",
            Self::Pelvis => "pelvis",
            Self::Waist => "waist",
            Self::Custom(_) => "custom",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "legs" => Some(Self::Legs),
            "pelvis" => Some(Self::Pelvis),
            "waist" => Some(Self::Waist),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
pub enum ChestOutputAnchor {
    Upper,
    #[default]
    Center,
    Lower,
}

impl ChestOutputAnchor {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Upper => "upper",
            Self::Center => "center",
            Self::Lower => "lower",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "upper" => Some(Self::Upper),
            "center" => Some(Self::Center),
            "lower" => Some(Self::Lower),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, bincode::Encode, bincode::Decode)]
pub enum AnkleOffsetMode {
    #[default]
    Skeleton,
    Tracker,
}

impl AnkleOffsetMode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Skeleton => "skeleton",
            Self::Tracker => "tracker",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "skeleton" => Some(Self::Skeleton),
            "tracker" => Some(Self::Tracker),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct GameAvatar {
    pub proportions: GameProportions,
    pub points: Option<[BindingOffset; GAME_OFFSET_BONES.len()]>,
}

impl GameAvatar {
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.proportions.is_valid() && self.points.as_ref().is_none_or(valid_game_points)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub struct GameProportions {
    pub arm_percent: u8,
    pub elbow_shift: Metres,
    pub leg_percent: u8,
    pub knee_shift: Metres,
    pub ankle_height: Metres,
    pub ankle_shift: Metres,
    pub torso_percent: u8,
    pub chest_shift: Metres,
    pub shoulder_percent: u8,
    pub hip_percent: u8,
    pub hip_anchor: HipOutputAnchor,
    pub ankle_mode: AnkleOffsetMode,
    pub chest_anchor: ChestOutputAnchor,
    pub chest_rotation_percent: u8,
}

#[derive(bincode::Encode, bincode::Decode)]
struct LegacyGameProportions {
    arm_percent: u8,
    elbow_shift: Metres,
    leg_percent: u8,
    knee_shift: Metres,
    chest_shift: Metres,
    shoulder_percent: u8,
    hip_percent: u8,
}

impl From<GameProportions> for LegacyGameProportions {
    fn from(p: GameProportions) -> Self {
        Self {
            arm_percent: p.arm_percent,
            elbow_shift: p.elbow_shift,
            leg_percent: p.leg_percent,
            knee_shift: p.knee_shift,
            chest_shift: p.chest_shift,
            shoulder_percent: p.shoulder_percent,
            hip_percent: p.hip_percent,
        }
    }
}

impl From<LegacyGameProportions> for GameProportions {
    fn from(p: LegacyGameProportions) -> Self {
        Self {
            arm_percent: p.arm_percent,
            elbow_shift: p.elbow_shift,
            leg_percent: p.leg_percent,
            knee_shift: p.knee_shift,
            chest_shift: p.chest_shift,
            shoulder_percent: p.shoulder_percent,
            hip_percent: p.hip_percent,
            ..Self::PHYSICAL_IDENTITY
        }
    }
}

impl Default for GameProportions {
    fn default() -> Self {
        GameOffsets::default().proportions()
    }
}

impl GameProportions {
    /// Proportions that match the physical skeleton with zero remapping (upper chest anchor, 0% lower-chest blend).
    pub const PHYSICAL_IDENTITY: Self = Self {
        arm_percent: 100,
        elbow_shift: Metres(0.0),
        leg_percent: 100,
        knee_shift: Metres(0.0),
        ankle_height: Metres(0.0),
        ankle_shift: Metres(0.0),
        torso_percent: 100,
        chest_shift: Metres(0.0),
        shoulder_percent: 100,
        hip_percent: 100,
        hip_anchor: HipOutputAnchor::Legs,
        ankle_mode: AnkleOffsetMode::Skeleton,
        chest_anchor: ChestOutputAnchor::Upper,
        chest_rotation_percent: 0,
    };

    /// Returns true when these proportions leave every game bone identical to the physical skeleton.
    #[must_use]
    pub fn is_physical_identity(self) -> bool {
        self == Self::PHYSICAL_IDENTITY
    }

    #[must_use]
    pub fn is_valid(&self) -> bool {
        let scale = GameOffsets::MIN_ARM_PERCENT..=GameOffsets::MAX_ARM_PERCENT;
        let shift = GameOffsets::SHIFT_LIMIT_CM / 100.0;
        scale.contains(&self.arm_percent)
            && scale.contains(&self.shoulder_percent)
            && scale.contains(&self.hip_percent)
            && self.hip_anchor.percent() <= 100
            && self.chest_rotation_percent <= 100
            && (GameOffsets::MIN_LEG_PERCENT..=GameOffsets::MAX_LEG_PERCENT)
                .contains(&self.leg_percent)
            && (GameOffsets::MIN_TORSO_PERCENT..=GameOffsets::MAX_TORSO_PERCENT)
                .contains(&self.torso_percent)
            && self.elbow_shift.0.abs() <= shift
            && self.knee_shift.0.abs() <= shift
            && self.ankle_height.0.abs() <= shift
            && self.ankle_shift.0.abs() <= shift
            && self.chest_shift.0.abs() <= shift
    }
}

pub const MAX_GAME_AVATAR_NAME_CHARS: usize = 64;

pub fn valid_game_avatar_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

/// Validates and trims a user-assigned remark for a VRChat/game avatar ID.
///
/// Empty or whitespace-only input normalizes to `Ok(None)` (clear remark).
pub fn normalize_game_avatar_name(raw: &str) -> Result<Option<String>, &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > MAX_GAME_AVATAR_NAME_CHARS || trimmed.chars().any(char::is_control)
    {
        return Err("invalid avatar remark");
    }
    Ok(Some(trimmed.to_owned()))
}

/// Anchor point along the foot bone (`head` = ankle, `tail` = ball) used as the base
/// for foot tracker output before applying [`BindingOffset`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum FootOutputAnchor {
    /// Upper instep near the ankle (30% from `head` toward `tail`).
    Instep,
    /// Ankle joint (`head`).
    #[default]
    Ankle,
    /// Legacy SlimeVR ball-of-foot endpoint (`tail`).
    Classic,
}

impl FootOutputAnchor {
    /// Fraction from `head` (ankle) toward `tail` (ball) for [`Self::Instep`].
    pub const INSTEP_FRACTION: f32 = 0.30;

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Instep => "instep",
            Self::Ankle => "ankle",
            Self::Classic => "classic",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "instep" => Some(Self::Instep),
            "ankle" => Some(Self::Ankle),
            "classic" => Some(Self::Classic),
            _ => None,
        }
    }

    /// Interpolation fraction along `head -> tail`: `0.0` at ankle, `0.30` at instep, `1.0` at ball.
    #[must_use]
    pub const fn tail_fraction(self) -> f32 {
        match self {
            Self::Instep => Self::INSTEP_FRACTION,
            Self::Ankle => 0.0,
            Self::Classic => 1.0,
        }
    }

    /// World-space anchor point on `state`.
    #[must_use]
    pub fn position(self, state: &BoneState) -> Point<WorldSpace> {
        match self {
            Self::Ankle => state.head,
            Self::Classic => state.tail,
            Self::Instep => state.head.lerp(state.tail, Self::INSTEP_FRACTION),
        }
    }

    /// Vector from `state.tail` to [`Self::position`].
    #[must_use]
    pub fn displacement_from_tail(self, state: &BoneState) -> Vector<WorldSpace> {
        match self {
            Self::Classic => Vector::ZERO,
            Self::Ankle => state.head - state.tail,
            Self::Instep => (state.head - state.tail).scale(1.0 - Self::INSTEP_FRACTION),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GameOffsets {
    pub enabled: bool,
    pub arm_percent: u8,
    pub leg_percent: u8,
    pub torso_percent: u8,
    pub shoulder_percent: u8,
    pub hip_percent: u8,
    /// Positive shifts transfer length from the upper to the lower segment after scaling.
    pub elbow_shift: Metres,
    pub knee_shift: Metres,
    /// Local +Y and -Z use the shin in skeleton mode and the foot in tracker mode.
    pub ankle_height: Metres,
    pub ankle_shift: Metres,
    pub ankle_mode: AnkleOffsetMode,
    pub hip_anchor: HipOutputAnchor,
    pub chest_anchor: ChestOutputAnchor,
    pub chest_rotation_percent: u8,
    /// Positive shifts transfer length from waist to chest.
    pub chest_shift: Metres,
    pub proportions_enabled: bool,
    pub points_enabled: bool,
    /// SetAvatarGameOffsets writes the full point set to this avatar instead of global settings.
    pub avatar_points: bool,
    pub foot_anchor: FootOutputAnchor,
    pub points: [BindingOffset; GAME_OFFSET_BONES.len()],
}

impl Default for GameOffsets {
    fn default() -> Self {
        Self {
            enabled: false,
            arm_percent: 100,
            leg_percent: 100,
            torso_percent: 100,
            shoulder_percent: 100,
            hip_percent: 100,
            elbow_shift: Metres(0.0),
            knee_shift: Metres(0.0),
            ankle_height: Metres(0.0),
            ankle_shift: Metres(0.0),
            ankle_mode: AnkleOffsetMode::Skeleton,
            hip_anchor: HipOutputAnchor::Legs,
            chest_anchor: ChestOutputAnchor::Center,
            chest_rotation_percent: Self::DEFAULT_CHEST_ROTATION_PERCENT,
            chest_shift: Metres(0.0),
            proportions_enabled: true,
            points_enabled: true,
            avatar_points: false,
            foot_anchor: FootOutputAnchor::Ankle,
            points: [BindingOffset::default(); GAME_OFFSET_BONES.len()],
        }
    }
}

impl GameOffsets {
    pub const LIMIT_CM: f32 = 15.0;
    pub const SHIFT_LIMIT_CM: f32 = 10.0;
    pub const MIN_ARM_PERCENT: u8 = 80;
    pub const MAX_ARM_PERCENT: u8 = 120;
    pub const MIN_LEG_PERCENT: u8 = 75;
    pub const MAX_LEG_PERCENT: u8 = 125;
    pub const MIN_TORSO_PERCENT: u8 = 75;
    pub const MAX_TORSO_PERCENT: u8 = 125;
    pub const DEFAULT_CHEST_ROTATION_PERCENT: u8 = 50;

    #[must_use]
    pub fn proportions(self) -> GameProportions {
        GameProportions {
            arm_percent: self.arm_percent,
            elbow_shift: self.elbow_shift,
            leg_percent: self.leg_percent,
            knee_shift: self.knee_shift,
            ankle_height: self.ankle_height,
            ankle_shift: self.ankle_shift,
            torso_percent: self.torso_percent,
            chest_shift: self.chest_shift,
            shoulder_percent: self.shoulder_percent,
            hip_percent: self.hip_percent,
            hip_anchor: self.hip_anchor,
            ankle_mode: self.ankle_mode,
            chest_anchor: self.chest_anchor,
            chest_rotation_percent: self.chest_rotation_percent,
        }
    }

    #[must_use]
    pub fn with_proportions(self, p: GameProportions) -> Self {
        Self {
            arm_percent: p.arm_percent,
            elbow_shift: p.elbow_shift,
            leg_percent: p.leg_percent,
            knee_shift: p.knee_shift,
            ankle_height: p.ankle_height,
            ankle_shift: p.ankle_shift,
            torso_percent: p.torso_percent,
            chest_shift: p.chest_shift,
            shoulder_percent: p.shoulder_percent,
            hip_percent: p.hip_percent,
            hip_anchor: p.hip_anchor,
            ankle_mode: p.ankle_mode,
            chest_anchor: p.chest_anchor,
            chest_rotation_percent: p.chest_rotation_percent,
            ..self
        }
    }

    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.proportions().is_valid() && valid_game_points(&self.points)
    }
}

fn valid_game_points(points: &[BindingOffset; GAME_OFFSET_BONES.len()]) -> bool {
    let limit = GameOffsets::LIMIT_CM / 100.0;
    points
        .iter()
        .all(|p| p.up.0.abs() <= limit && p.forward.0.abs() <= limit)
}

fn encode_foot_anchor(anchor: FootOutputAnchor) -> u8 {
    match anchor {
        FootOutputAnchor::Classic => 0,
        FootOutputAnchor::Instep => 1,
        FootOutputAnchor::Ankle => 2,
    }
}

fn decode_foot_anchor(tag: u8) -> Result<FootOutputAnchor, bincode::error::DecodeError> {
    match tag {
        0 => Ok(FootOutputAnchor::Classic),
        1 => Ok(FootOutputAnchor::Instep),
        2 => Ok(FootOutputAnchor::Ankle),
        other => Err(bincode::error::DecodeError::UnexpectedVariant {
            type_name: "FootOutputAnchor",
            allowed: &bincode::error::AllowedEnumVariants::Range { min: 0, max: 2 },
            found: u32::from(other),
        }),
    }
}

// The epoch follows the points in recordings. Keep the original bool and scale-only tags.
impl bincode::Encode for GameOffsets {
    fn encode<E: bincode::enc::Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), bincode::error::EncodeError> {
        let tag = if self.avatar_points
            || self.chest_anchor != ChestOutputAnchor::Upper
            || self.chest_rotation_percent != 0
            || matches!(self.hip_anchor, HipOutputAnchor::Custom(_))
        {
            Some(8_u8)
        } else if self.hip_anchor != HipOutputAnchor::Legs
            || self.ankle_mode != AnkleOffsetMode::Skeleton
        {
            Some(7)
        } else if self.torso_percent != 100
            || self.ankle_height.0 != 0.0
            || self.ankle_shift.0 != 0.0
        {
            Some(6)
        } else {
            None
        };
        if let Some(tag) = tag {
            (
                tag,
                self.enabled,
                self.arm_percent,
                self.elbow_shift,
                self.leg_percent,
                self.knee_shift,
                self.ankle_height,
                self.ankle_shift,
                self.torso_percent,
                self.chest_shift,
                self.shoulder_percent,
                self.hip_percent,
            )
                .encode(encoder)?;
            if tag >= 7 {
                (self.hip_anchor, self.ankle_mode).encode(encoder)?;
            }
            if tag == 8 {
                (
                    self.chest_anchor,
                    self.chest_rotation_percent,
                    self.avatar_points,
                )
                    .encode(encoder)?;
            }
            (
                self.proportions_enabled,
                self.points_enabled,
                encode_foot_anchor(self.foot_anchor),
            )
                .encode(encoder)?;
        } else if self.foot_anchor != FootOutputAnchor::Classic {
            (
                5_u8,
                self.enabled,
                LegacyGameProportions::from(self.proportions()),
                self.proportions_enabled,
                self.points_enabled,
                encode_foot_anchor(self.foot_anchor),
            )
                .encode(encoder)?;
        } else if self.leg_percent != 100
            || self.shoulder_percent != 100
            || self.hip_percent != 100
            || self.chest_shift.0 != 0.0
        {
            (
                4_u8,
                self.enabled,
                LegacyGameProportions::from(self.proportions()),
                self.proportions_enabled,
                self.points_enabled,
            )
                .encode(encoder)?;
        } else if self.elbow_shift.0 != 0.0
            || self.knee_shift.0 != 0.0
            || !self.proportions_enabled
            || !self.points_enabled
        {
            (
                3_u8,
                self.enabled,
                self.arm_percent,
                self.elbow_shift,
                self.knee_shift,
                self.proportions_enabled,
                self.points_enabled,
            )
                .encode(encoder)?;
        } else if self.arm_percent == 100 {
            self.enabled.encode(encoder)?;
        } else {
            (2_u8, self.enabled, self.arm_percent).encode(encoder)?;
        }
        self.points.encode(encoder)
    }
}

impl<C> bincode::Decode<C> for GameOffsets {
    fn decode<D: bincode::de::Decoder<Context = C>>(
        decoder: &mut D,
    ) -> Result<Self, bincode::error::DecodeError> {
        let mut offsets = Self {
            foot_anchor: FootOutputAnchor::Classic,
            chest_anchor: ChestOutputAnchor::Upper,
            chest_rotation_percent: 0,
            ..Self::default()
        };
        match u8::decode(decoder)? {
            tag @ 0..=1 => offsets.enabled = tag == 1,
            2 => (offsets.enabled, offsets.arm_percent) = bincode::Decode::decode(decoder)?,
            3 => {
                (
                    offsets.enabled,
                    offsets.arm_percent,
                    offsets.elbow_shift,
                    offsets.knee_shift,
                    offsets.proportions_enabled,
                    offsets.points_enabled,
                ) = bincode::Decode::decode(decoder)?;
            }
            4 => {
                let proportions: LegacyGameProportions;
                (
                    offsets.enabled,
                    proportions,
                    offsets.proportions_enabled,
                    offsets.points_enabled,
                ) = bincode::Decode::decode(decoder)?;
                offsets = offsets.with_proportions(proportions.into());
            }
            5 => {
                let proportions: LegacyGameProportions;
                let anchor_tag: u8;
                (
                    offsets.enabled,
                    proportions,
                    offsets.proportions_enabled,
                    offsets.points_enabled,
                    anchor_tag,
                ) = bincode::Decode::decode(decoder)?;
                offsets = offsets.with_proportions(proportions.into());
                offsets.foot_anchor = decode_foot_anchor(anchor_tag)?;
            }
            tag @ 6..=8 => {
                (
                    offsets.enabled,
                    offsets.arm_percent,
                    offsets.elbow_shift,
                    offsets.leg_percent,
                    offsets.knee_shift,
                    offsets.ankle_height,
                    offsets.ankle_shift,
                    offsets.torso_percent,
                    offsets.chest_shift,
                    offsets.shoulder_percent,
                    offsets.hip_percent,
                ) = bincode::Decode::decode(decoder)?;
                if tag >= 7 {
                    (offsets.hip_anchor, offsets.ankle_mode) = bincode::Decode::decode(decoder)?;
                    if let HipOutputAnchor::Custom(value) = offsets.hip_anchor
                        && (tag == 7 || value > 100)
                    {
                        return Err(bincode::error::DecodeError::Other("invalid hip anchor"));
                    }
                }
                if tag == 8 {
                    (
                        offsets.chest_anchor,
                        offsets.chest_rotation_percent,
                        offsets.avatar_points,
                    ) = bincode::Decode::decode(decoder)?;
                    if offsets.chest_rotation_percent > 100 {
                        return Err(bincode::error::DecodeError::Other("invalid chest rotation"));
                    }
                }
                let anchor_tag: u8;
                (
                    offsets.proportions_enabled,
                    offsets.points_enabled,
                    anchor_tag,
                ) = bincode::Decode::decode(decoder)?;
                offsets.foot_anchor = decode_foot_anchor(anchor_tag)?;
            }
            tag => return Err(bincode::error::DecodeError::InvalidBooleanValue(tag)),
        }
        offsets.points = bincode::Decode::decode(decoder)?;
        Ok(offsets)
    }
}

bincode::impl_borrow_decode!(GameOffsets);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ArmReachError {
    MissingWrist,
    Ambiguous,
    Unreachable { gap: Metres },
}

pub(crate) enum JointTarget {
    Wrist(Point<WorldSpace>),
    Ankle,
}

/// Places the elbow toward the tracked wrist without moving the controller.
pub fn game_arm(
    upper: &BoneState,
    lower: &BoneState,
    wrist: Option<Point<WorldSpace>>,
    percent: u8,
    shift: Metres,
) -> Result<BoneState, ArmReachError> {
    if percent == 100 && shift.0 == 0.0 {
        return Ok(*upper);
    }
    game_joint(
        upper,
        lower,
        JointTarget::Wrist(wrist.ok_or(ArmReachError::MissingWrist)?),
        f32::from(percent) / 100.0,
        shift,
    )
    .map(|(arm, _)| arm)
}

/// Places the game knee before binding offsets, keeping the physical hip and ankle fixed.
pub fn game_leg(
    upper: &BoneState,
    lower: &BoneState,
    shift: Metres,
) -> Result<BoneState, ArmReachError> {
    if shift.0 == 0.0 {
        return Ok(*upper);
    }
    game_joint(upper, lower, JointTarget::Ankle, 1.0, shift).map(|(leg, _)| leg)
}

pub(crate) fn game_joint(
    upper: &BoneState,
    lower: &BoneState,
    target: JointTarget,
    scale: f32,
    shift: Metres,
) -> Result<(BoneState, Metres), ArmReachError> {
    let reach = match target {
        JointTarget::Wrist(wrist) => wrist,
        JointTarget::Ankle => lower.tail,
    } - upper.head;
    let distance = reach.length();
    let a = upper.length.0 * scale - shift.0;
    let b = lower.length.0 * scale + shift.0;
    if !distance.is_finite()
        || distance <= 1e-6
        || upper.length.0 <= 0.0
        || lower.length.0 <= 0.0
        || !a.is_finite()
        || !b.is_finite()
        || a <= 0.0
        || b <= 0.0
    {
        return Err(ArmReachError::Ambiguous);
    }

    let outer = a + b;
    let inner = (a - b).abs();
    let d = distance.clamp(inner, outer);
    let gap = Metres((distance - d).abs());
    let arm = matches!(target, JointTarget::Wrist(_));
    if !arm && gap.0 > 0.0005 {
        return Err(ArmReachError::Unreachable { gap });
    }

    let axis = reach.scale(distance.recip());
    let physical = upper.tail - upper.head;
    let bend = axis.cross(physical).cross(axis);
    let radius = bend.length();
    if !radius.is_finite() || physical.length_sq() <= 1e-12 {
        return Err(ArmReachError::Ambiguous);
    }

    let axial = physical.dot(axis);
    if (!arm && radius < 0.001 && (outer - d > 1e-5 || axial < 0.0))
        || (radius == 0.0 && axial < 0.0)
    {
        return Err(ArmReachError::Ambiguous);
    }
    let corrected = if d >= outer || radius == 0.0 || (!arm && radius < 0.001) {
        axis.scale(a)
    } else {
        let along = ((a - b) * outer + d * d) / (2.0 * d);
        // Factored triangle altitude avoids cancellation near full extension.
        let height = ((outer - d) * (outer + d) * (d - inner) * (d + inner)).sqrt() / (2.0 * d);
        // Limit the elbow arc to twice the observed bend and 4 mm per mm of spare reach.
        // Near extension, normalizing a tiny bend otherwise turns wrist noise into a flip.
        let (along, height) = if arm {
            let limit = (2.0 * radius.atan2(axial)).min(4.0 * (outer - d) / a);
            if height.atan2(along) > limit {
                let (sin, cos) = limit.sin_cos();
                (a * cos, a * sin)
            } else {
                (along, height)
            }
        } else {
            (along, height)
        };
        axis.scale(along) + bend.scale(height / radius)
    };
    let swing = Rotation::from_two_vectors(physical, corrected);
    let joint = BoneState {
        tail: upper.head + corrected,
        length: Metres(a),
        rotation: swing * upper.rotation,
        geometric_orientation: swing * upper.geometric_orientation,
        output_orientation: swing * upper.output_orientation,
        ..*upper
    };
    Ok((joint, gap))
}

/// Displacement from the solved tail along the segment's local +Y and -Z axes.
#[derive(Debug, Clone, Copy, PartialEq, bincode::Encode, bincode::Decode)]
pub struct BindingOffset {
    pub up: Metres,
    pub forward: Metres,
}

impl Default for BindingOffset {
    fn default() -> Self {
        Self {
            up: Metres(0.0),
            forward: Metres(0.0),
        }
    }
}

impl BindingOffset {
    /// Uses the post-twist segment rotation, without the mesh alignment.
    pub fn position(self, state: &BoneState) -> Point<WorldSpace> {
        if self == Self::default() {
            return state.tail;
        }
        state.tail + self.displacement(state)
    }

    pub fn displacement(self, state: &BoneState) -> Vector<WorldSpace> {
        state
            .rotation
            .rotate_vector(Vector::new(0.0, self.up.0, -self.forward.0))
    }
}
