import body from "../../../assets/images/assignment-pose.webp";
import hand from "../../../assets/images/hand-pose.webp";
import foot from "../../../assets/images/foot-pose.webp";
import type { Bone, Translate } from "../../store";

export type Side = "Left" | "Right";
export type FigureTab = "body" | "fingers" | "toes";
export type Hotspot = { readonly bone: Bone; readonly x: number; readonly y: number };
export type Region = { readonly id: string; readonly label: string; readonly side?: Side; readonly points: readonly Hotspot[] };

export function boneLabel(t: Translate, bone: Bone | null | undefined): string {
  return t(`body_part-${bone?.replace(/([a-z])([A-Z])/g, "$1_$2").toUpperCase() ?? "NONE"}`);
}

export function boneSide(bone: Bone): Side | undefined {
  return bone.startsWith("Left") ? "Left" : bone.startsWith("Right") ? "Right" : undefined;
}

function point(bone: Bone, x: number, y: number): Hotspot { return { bone, x, y }; }

const center: readonly Region[] = [
  { id: "head", label: "body_part-HEAD", points: [point("Head", 82, 68), point("Neck", 82, 112)] },
  { id: "torso", label: "settings-routing-group-spine", points: [
    point("UpperChest", 82, 130), point("LowerChest", 82, 148), point("UpperWaist", 82, 166),
    point("LowerWaist", 82, 184), point("Hip", 82, 200),
  ] },
];

const limbs = (side: Side): readonly Region[] => {
  const x = (near: number) => side === "Left" ? 163 - near : near;
  return [
    { id: `${side}-arm`, label: "settings-routing-group-arms", side, points: [
      point(`${side}Shoulder`, x(54), 126), point(`${side}UpperArm`, x(46), 162),
      point(`${side}LowerArm`, x(32), 192), point(`${side}Hand`, x(20), 208),
    ] },
    { id: `${side}-leg`, label: "settings-routing-group-legs", side, points: [
      point(`${side}UpperLeg`, x(66), 266), point(`${side}LowerLeg`, x(65), 332), point(`${side}Foot`, x(67), 360),
    ] },
  ];
};

const left = limbs("Left");
const right = limbs("Right");
export const bodyRegions = { center, left, right };

const joints = ["Distal", "Intermediate", "Proximal"] as const;
const fingers = [
  { digit: "Index", marks: [[86, 60], [91, 102], [98, 146]] },
  { digit: "Middle", marks: [[139, 46], [138, 92], [138, 140]] },
  { digit: "Ring", marks: [[187, 64], [181, 106], [175, 150]] },
  { digit: "Little", marks: [[227, 114], [217, 146], [207, 176]] },
] as const;

const handRegions = (side: Side): readonly Region[] => [
  { id: "hand", label: `body_part-${side.toUpperCase()}_HAND`, side, points: [point(`${side}Hand`, 138, 246)] },
  { id: "thumb", label: "onboarding-assign_trackers-finger-thumb", side, points: [
    point(`${side}ThumbDistal`, 38, 168), point(`${side}ThumbProximal`, 52, 196),
    point(`${side}ThumbMetacarpal`, 70, 232),
  ] },
  ...fingers.map((finger): Region => ({
    id: finger.digit,
    label: `onboarding-assign_trackers-finger-${finger.digit.toLowerCase()}`,
    side,
    points: joints.map((joint, index) => {
      const [x, y] = finger.marks[index]!;
      return point(`${side}${finger.digit}${joint}`, x, y);
    }),
  })),
];

const footRegions = (side: Side): readonly Region[] => [
  { id: "foot", label: `body_part-${side.toUpperCase()}_FOOT`, side, points: [point(`${side}Foot`, 60, 175)] },
  { id: "toes", label: "onboarding-assign_trackers-tab-toes", side, points: [
    point(`${side}BigToe`, 28, 294), point(`${side}IndexToe`, 54, 294), point(`${side}MiddleToe`, 70, 290),
    point(`${side}RingToe`, 85, 282), point(`${side}LittleToe`, 99, 270),
  ] },
];

export const figures = {
  body: { src: body, width: 163, height: 392, regions: [...center, ...right, ...left] },
  fingers: { src: hand, width: 262, height: 428, regions: { Left: handRegions("Left"), Right: handRegions("Right") } },
  toes: { src: foot, width: 120, height: 327, regions: { Left: footRegions("Left"), Right: footRegions("Right") } },
};
