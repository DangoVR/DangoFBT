import type { Bone, Translate } from "../../store";
import { boneLabel } from "./bodyFigures";

const SPINE_IMPUTED_PARTS: readonly Bone[] = [
  "UpperChest",
  "LowerChest",
  "UpperWaist",
  "LowerWaist",
  "Hip",
];

const SPINE_SET = new Set<Bone>(SPINE_IMPUTED_PARTS);

const COMMON_PARTS: readonly Bone[] = ["Head", "LeftHand", "RightHand"];

export const ALL_BODY_ASSIGNABLE_PARTS: readonly Bone[] = [
  "Head",
  "Neck",
  "LeftShoulder",
  "RightShoulder",
  "LeftUpperArm",
  "RightUpperArm",
  "LeftLowerArm",
  "RightLowerArm",
  "LeftHand",
  "RightHand",
  "UpperChest",
  "LowerChest",
  "UpperWaist",
  "LowerWaist",
  "Hip",
  "LeftUpperLeg",
  "RightUpperLeg",
  "LeftLowerLeg",
  "RightLowerLeg",
  "LeftFoot",
  "RightFoot",
];

const BODY_ASSIGNABLE_SET = new Set<Bone>(ALL_BODY_ASSIGNABLE_PARTS);

type SetupRegionName =
  | "legs"
  | "upperChest"
  | "hip"
  | "upperWaist"
  | "lowerChest"
  | "lowerWaist"
  | "feet"
  | "upperArms"
  | "lowerArms"
  | "shoulders"
  | "neck";

/** Upstream progressive region offer order (SlimeVR tracker-picker.ts). */
const SETUP_REGIONS: readonly {
  readonly id: SetupRegionName;
  readonly parts: readonly Bone[];
  readonly needs: readonly SetupRegionName[];
}[] = [
  { id: "legs", parts: ["LeftUpperLeg", "RightUpperLeg", "LeftLowerLeg", "RightLowerLeg"], needs: [] },
  { id: "upperChest", parts: ["UpperChest"], needs: [] },
  { id: "hip", parts: ["Hip"], needs: ["upperChest"] },
  { id: "upperWaist", parts: ["UpperWaist"], needs: ["hip"] },
  { id: "lowerChest", parts: ["LowerChest"], needs: ["upperWaist"] },
  { id: "lowerWaist", parts: ["LowerWaist"], needs: ["lowerChest"] },
  { id: "feet", parts: ["LeftFoot", "RightFoot"], needs: ["legs"] },
  { id: "upperArms", parts: ["LeftUpperArm", "RightUpperArm"], needs: ["legs", "upperChest"] },
  { id: "lowerArms", parts: ["LeftLowerArm", "RightLowerArm"], needs: ["upperArms"] },
  { id: "shoulders", parts: ["LeftShoulder", "RightShoulder"], needs: ["upperArms"] },
  { id: "neck", parts: ["Neck"], needs: ["upperArms"] },
];

const CANONICAL_PARTS: readonly Bone[] = SETUP_REGIONS.flatMap((region) => region.parts);
const OFFERED_OPEN_REGIONS = 3;

function sideOf(bone: Bone): "Left" | "Right" | null {
  if (bone.startsWith("Left")) return "Left";
  if (bone.startsWith("Right")) return "Right";
  return null;
}

/**
 * Upstream body-part prerequisite rules matching `body-part-prerequisites.kt`.
 * Each inner array is an OR-group (any assigned bone in the group satisfies it);
 * every group in the outer array must be satisfied.
 */
export function bodyPartPrerequisites(bone: Bone): readonly (readonly Bone[])[] {
  if (bone === "Head" || bone === "Neck" || SPINE_SET.has(bone)) return [];
  const side = sideOf(bone);
  if (!side) return [SPINE_IMPUTED_PARTS];

  const limb: Bone[][] = [];
  if (bone === `${side}LowerLeg`) {
    limb.push([`${side}UpperLeg` as Bone]);
  } else if (bone === `${side}Foot`) {
    limb.push([`${side}LowerLeg` as Bone], [`${side}UpperLeg` as Bone]);
  } else if (bone.endsWith("Toe")) {
    limb.push([`${side}Foot` as Bone], [`${side}LowerLeg` as Bone], [`${side}UpperLeg` as Bone]);
  } else if (bone === `${side}LowerArm`) {
    limb.push([`${side}UpperArm` as Bone]);
  } else if (bone === `${side}Hand`) {
    limb.push([`${side}LowerArm` as Bone], [`${side}UpperArm` as Bone]);
  } else if (
    bone.includes("Thumb") || bone.includes("Index") || bone.includes("Middle")
    || bone.includes("Ring") || bone.includes("Little")
  ) {
    limb.push([`${side}Hand` as Bone], [`${side}LowerArm` as Bone], [`${side}UpperArm` as Bone]);
  }

  return [...limb, SPINE_IMPUTED_PARTS];
}

function unmetRequirements(groups: readonly (readonly Bone[])[], assigned: ReadonlySet<Bone>): readonly (readonly Bone[])[] {
  return groups.filter((group) => !group.some((part) => assigned.has(part)));
}

function suggestedPart(group: readonly Bone[]): Bone | undefined {
  return CANONICAL_PARTS.find((candidate) => group.includes(candidate)) ?? group[0];
}

/** Progressive body parts offered when `Show all parts` is off. */
export function getOfferedBodyParts(assignedRoles: ReadonlySet<Bone>): ReadonlySet<Bone> {
  const offered = new Set<Bone>(COMMON_PARTS);

  for (const part of assignedRoles) {
    if (BODY_ASSIGNABLE_SET.has(part)) offered.add(part);
    for (const group of unmetRequirements(bodyPartPrerequisites(part), assignedRoles)) {
      const suggestion = suggestedPart(group);
      if (suggestion && BODY_ASSIGNABLE_SET.has(suggestion)) offered.add(suggestion);
    }
  }

  const finished = (id: SetupRegionName) =>
    SETUP_REGIONS.find((region) => region.id === id)?.parts.every((part) => assignedRoles.has(part)) ?? false;

  let open = 0;
  for (const region of SETUP_REGIONS) {
    if (!region.needs.every(finished)) continue;
    if (!finished(region.id)) {
      if (open >= OFFERED_OPEN_REGIONS) continue;
      open += 1;
    }
    for (const part of region.parts) offered.add(part);
  }

  return offered;
}

export interface AssignmentWarnings {
  readonly warningsByPart: Readonly<Partial<Record<Bone, string>>>;
  readonly requiredRoles: ReadonlySet<Bone>;
  readonly summary: string | null;
}

/** Compute per-card prerequisite warnings and bottom-left required-parts banner text. */
export function computeAssignmentWarnings(assignedRoles: ReadonlySet<Bone>, t: Translate): AssignmentWarnings {
  const warningsByPart: Partial<Record<Bone, string>> = {};
  const required = new Set<Bone>();

  for (const role of assignedRoles) {
    const unmet = unmetRequirements(bodyPartPrerequisites(role), assignedRoles);
    if (unmet.length === 0) continue;
    const missing = unmet
      .map(suggestedPart)
      .filter((part): part is Bone => part !== undefined);
    if (missing.length === 0) continue;
    for (const part of missing) required.add(part);
    warningsByPart[role] = t("onboarding-assign_trackers-warning", {
      part: boneLabel(t, role),
      missing: missing.map((part) => boneLabel(t, part)).join(", "),
    });
  }

  const requiredList = [...required];
  const summary = requiredList.length > 0
    ? t("onboarding-assign_trackers-warning-required", {
        parts: requiredList.map((part) => boneLabel(t, part)).join(", "),
        count: requiredList.length,
      })
    : null;

  return { warningsByPart, requiredRoles: required, summary };
}
