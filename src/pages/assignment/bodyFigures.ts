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
  { id: "head", label: "body_part-HEAD", points: [point("Head", 82, 35), point("Neck", 82, 80)] },
  { id: "torso", label: "settings-routing-group-spine", points: [
    point("UpperChest", 82, 105), point("LowerChest", 82, 120), point("UpperWaist", 82, 155),
    point("LowerWaist", 82, 169), point("Hip", 82, 181),
  ] },
];

const limbs = (side: Side): readonly Region[] => {
  const x = (near: number) => side === "Left" ? 164 - near : near;
  return [
    { id: `${side}-arm`, label: "settings-routing-group-arms", side, points: [
      point(`${side}Shoulder`, x(44), 90), point(`${side}UpperArm`, x(30), 140),
      point(`${side}LowerArm`, x(20), 185), point(`${side}Hand`, x(15), 207),
    ] },
    { id: `${side}-leg`, label: "settings-routing-group-legs", side, points: [
      point(`${side}UpperLeg`, x(63), 267), point(`${side}LowerLeg`, x(52), 355), point(`${side}Foot`, x(62), 372),
    ] },
  ];
};

const left = limbs("Left");
const right = limbs("Right");
export const bodyRegions = { center, left, right };

const joints = ["Distal", "Intermediate", "Proximal"] as const;
const fingers = [
  { digit: "Index", marks: [[48.515, 95.633], [64.194, 132.218], [83.009, 169.847]] },
  { digit: "Middle", marks: [[101.825, 72.636], [107.051, 120.72], [112.278, 164.62]] },
  { digit: "Ring", marks: [[155.134, 83.09], [149.907, 125.944], [144.681, 168.802]] },
  { digit: "Little", marks: [[205.318, 126.999], [191.729, 153.13], [180.231, 181.354]] },
] as const;

const handRegions = (side: Side): readonly Region[] => [
  { id: "hand", label: `body_part-${side.toUpperCase()}_HAND`, side, points: [point(`${side}Hand`, 132.138, 248.248)] },
  { id: "thumb", label: "onboarding-assign_trackers-finger-thumb", side, points: [
    point(`${side}ThumbDistal`, 40.152, 182.392), point(`${side}ThumbProximal`, 54.786, 214.794),
    point(`${side}ThumbMetacarpal`, 67.33, 240.93),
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
  { id: "foot", label: `body_part-${side.toUpperCase()}_FOOT`, side, points: [point(`${side}Foot`, 63, 160)] },
  { id: "toes", label: "onboarding-assign_trackers-tab-toes", side, points: [
    point(`${side}BigToe`, 28.5, 299), point(`${side}IndexToe`, 53, 296.5), point(`${side}MiddleToe`, 70.5, 285),
    point(`${side}RingToe`, 86, 281), point(`${side}LittleToe`, 101, 274),
  ] },
];

export const figures = {
  body: { src: body, width: 163, height: 392, regions: [...center, ...right, ...left] },
  fingers: { src: hand, width: 262, height: 428, regions: { Left: handRegions("Left"), Right: handRegions("Right") } },
  toes: { src: foot, width: 120, height: 327, regions: { Left: footRegions("Left"), Right: footRegions("Right") } },
};
