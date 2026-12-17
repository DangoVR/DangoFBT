import { expect, test } from "nsh/test";
import { type Bone } from "../../store";
import { computeAssignmentWarnings, getOfferedBodyParts } from "./bodyPartPrerequisites";

test("assign trackers progressive offered parts and prerequisite warnings match upstream", () => {
  const empty = new Set<Bone>();
  const initialOffered = getOfferedBodyParts(empty);
  expect(initialOffered.has("Head")).toBe(true);
  expect(initialOffered.has("UpperChest")).toBe(true);
  expect(initialOffered.has("LeftUpperLeg")).toBe(true);
  expect(initialOffered.has("LeftLowerLeg")).toBe(true);
  // Hip unlocks only after UpperChest is assigned.
  expect(initialOffered.has("Hip")).toBe(false);

  const withChest = new Set<Bone>(["UpperChest"]);
  expect(getOfferedBodyParts(withChest).has("Hip")).toBe(true);

  // Assigning LeftFoot without leg/spine reports missing LowerLeg, UpperLeg, and UpperChest.
  const footOnly = new Set<Bone>(["LeftFoot"]);
  const warnings = computeAssignmentWarnings(footOnly, (key) => key);
  expect(warnings.warningsByPart.LeftFoot).toBe("onboarding-assign_trackers-warning");
  expect(warnings.requiredRoles.has("LeftLowerLeg")).toBe(true);
  expect(warnings.requiredRoles.has("LeftUpperLeg")).toBe(true);
  expect(warnings.requiredRoles.has("UpperChest")).toBe(true);
  expect(warnings.summary).toBe("onboarding-assign_trackers-warning-required");

  // Once prerequisites are satisfied, warnings clear.
  const satisfied = new Set<Bone>(["UpperChest", "LeftUpperLeg", "LeftLowerLeg", "LeftFoot"]);
  const clean = computeAssignmentWarnings(satisfied, (key) => key);
  expect(clean.summary).toBeNull();
  expect(clean.requiredRoles.size).toBe(0);
});
