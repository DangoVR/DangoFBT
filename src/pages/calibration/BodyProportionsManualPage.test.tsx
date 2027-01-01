import { expect, open, test } from "nsh/test";
import { NativeI18n } from "dangofbt-native";
import legacyProportions from "../../test/fixtures/body-proportions-v21.json";
import { computeMeasuredHeightsPlan, type ProportionMeasurement } from "./BodyProportionsManualPage";
import { createLiveProportionsAdapter, parseImportedProportions, resolveProportionUpdate } from "./liveProportions";

const fixture = "../../test/fixtures/proportionsTransfer.tsx";
const message = (key: string, args?: Record<string, string>) => NativeI18n.format("en", key, args);
const editorOptions = { width: 1280, height: 800, platform: "linux" as const };

const ankleMeasurements: readonly ProportionMeasurement[] = [
  { bone: "LOWER_LEG", metres: 0.42, minMetres: 0.1, maxMetres: 1 },
  { bone: "FOOT_DISTANCE", metres: 0.04, minMetres: 0, maxMetres: 0.5 },
  { bone: "HAND", metres: 0.1, minMetres: 0, maxMetres: 0.5 },
];

test("native v21 import preserves knee-to-floor length and editor ranges without converting controller Z into hand length", () => {
  const converted = parseImportedProportions(JSON.stringify(legacyProportions), ankleMeasurements, 1.6);
  expect(Math.abs(converted.FOOT_DISTANCE! - 0.06314)).toBeLessThan(1e-6);
  expect(Math.abs(converted.LOWER_LEG! + converted.FOOT_DISTANCE! - 0.435)).toBeLessThan(1e-6);
  expect(converted.HAND).toBeUndefined();

  const clamped = parseImportedProportions(JSON.stringify({
    version: 2, bones: { LOWER_LEG: 2, FOOT_DISTANCE: 0.7 },
  }), ankleMeasurements);
  expect(clamped).toEqual({ LOWER_LEG: 1, FOOT_DISTANCE: 0.5 });
});

test("live export requires a save picker instead of writing to a default location", async () => {
  let writes = 0;
  const live = createLiveProportionsAdapter({
    store: { profileEpoch: () => 3 },
    getUserProportions: () => ({ eyeHeightMetres: 1.6, measurements: ankleMeasurements }),
    setUserHeight: () => null,
    setBoneProportions: () => null,
    cancelHeightCalibration: () => null,
    cancelStepMounting: () => null,
    exportProportions: () => { writes += 1; return "body-proportions.json"; },
  });
  await expect(live.onExport({ suggestedName: "body-proportions.json", mimeType: "application/json", epoch: 3 }))
    .rejects.toThrow("Exporting body proportions is unavailable.");
  expect(writes).toBe(0);
  live.dispose();
});

test("manual height follows skeleton updates without a change in saved height", async () => {
  const app = await open(fixture, editorOptions);
  await app.waitFor("text:163.5 cm");
  await app.host.send("skeletonHeight", 1.652);
  await app.waitFor("text:165.2 cm");
  await app.host.send("skeletonHeight", 1.627);
  await app.waitFor("text:162.7 cm");
});

test("manual toolbar defaults to current export and reports the selected saved path", async () => {
  const app = await open(fixture, editorOptions);
  const path = "D:\\Profiles\\Body proportions\\body-proportions.json";
  expect(app.shows("id:proportions-export")).toBe(false);
  await app.press("id:proportions-transfer-tools");
  await app.waitFor(`text:${message("calibration-proportions-export_format_current")}`);
  await app.host.send("exportPicker", { path, hold: true });
  await app.press("id:proportions-export");
  await app.waitFor("id:proportions-fixture-picker");
  expect(app.enabled("id:proportions-export")).toBe(false);
  expect(app.enabled("id:proportions-import")).toBe(false);
  expect(app.enabled(`label:${message("calibration-proportions-export_format")}`)).toBe(false);
  expect(app.shows("id:proportions-transfer-status")).toBe(false);
  expect(app.shows("text:Saved files: 0")).toBe(true);

  await app.host.send("pickerResult", path);
  await app.waitFor(`text:${message("calibration-proportions-export_saved", { path })}`);
  expect(app.shows("text:Last format: current")).toBe(true);
  expect(app.shows("text:Saved files: 1")).toBe(true);
});

test("saved paths wrap inside a compact toolbar", async () => {
  const app = await open(fixture, { ...editorOptions, width: 640 });
  const path = `/home/calibration/${"long-export-folder".repeat(10)}/body-proportions.json`;
  await app.host.send("exportPicker", { path });
  await app.press("id:proportions-transfer-tools");
  await app.press("id:proportions-export");
  await app.waitFor(`text:${message("calibration-proportions-export_saved", { path })}`);
  const status = app.layout("id:proportions-transfer-status");
  expect(status).not.toBeNull();
  expect(status!.x).toBeGreaterThanOrEqual(0);
  expect(status!.x + status!.width).toBeLessThanOrEqual(640);
  expect(status!.height).toBeGreaterThan(32);
  expect(status!.clipped).toBe(false);
});

test("manual toolbar selects v21 export and shows the geometry limitation", async () => {
  const app = await open(fixture, editorOptions);
  await app.press("id:proportions-transfer-tools");
  await app.press(`label:${message("calibration-proportions-export_format")}`);
  await app.press(`role:option[${message("calibration-proportions-export_format_v21")}]`);
  await app.waitFor(`text:${message("calibration-proportions-export_v21_note")}`);
  await app.press("id:proportions-export");
  await app.waitFor("text:Last format: v21");
  await app.waitFor(`text:${message("calibration-proportions-export_saved", { path: "/tmp/body-proportions.json" })}`);
});

test("canceling export clears old success and never writes another file", async () => {
  const app = await open(fixture, editorOptions);
  await app.press("id:proportions-transfer-tools");
  await app.press("id:proportions-export");
  await app.waitFor("id:proportions-transfer-status");
  await app.host.send("exportPicker", { path: null });
  await app.press("id:proportions-transfer-tools");
  await app.press("id:proportions-export");
  await app.waitFor("id:proportions-transfer-status", { state: "gone" });
  expect(app.shows("text:Saved files: 1")).toBe(true);
  expect(app.texts().some((text) => text.startsWith(message("calibration-proportions-export_error")))).toBe(false);
  expect(app.enabled("id:proportions-export")).toBe(true);
});

test("failed export replaces old success with a localized write error", async () => {
  const app = await open(fixture, editorOptions);
  await app.press("id:proportions-transfer-tools");
  await app.press("id:proportions-export");
  await app.waitFor("id:proportions-transfer-status");
  await app.host.send("writeFailure", true);
  await app.press("id:proportions-transfer-tools");
  await app.press("id:proportions-export");
  await app.waitFor(`text:${message("calibration-proportions-export_error")} Permission denied.`);
  expect(app.shows("id:proportions-transfer-status")).toBe(false);
  expect(app.shows("text:Saved files: 1")).toBe(true);
});

test("changing profiles while the export picker is open prevents writing or success", async () => {
  const app = await open(fixture, editorOptions);
  await app.host.send("exportPicker", { path: "/tmp/old-profile.json", hold: true });
  await app.press("id:proportions-transfer-tools");
  await app.press("id:proportions-export");
  await app.waitFor("id:proportions-fixture-picker");
  await app.host.send("epoch", 4);
  await app.host.send("pickerResult", "/tmp/old-profile.json");
  await app.waitFor(`text:${message("calibration-proportions-export_error")} The active profile changed.`);
  expect(app.shows("id:proportions-transfer-status")).toBe(false);
  expect(app.shows("text:Saved files: 0")).toBe(true);
});

test("v21 import visibly discloses conversion and keeps the current hand geometry", async () => {
  const app = await open(fixture, editorOptions);
  // Manual proportions opens in L2 grouped view by default; switch to L3 all-bones view to inspect individual limbs.
  await app.press("id:proportions-toggle-grouped");
  await app.press("id:proportions-transfer-tools");
  await app.press("id:proportions-import");
  await app.waitFor(`text:${message("calibration-proportions-import_converted")}`);
  expect(app.shows("id:proportion-HAND >> text:10 cm")).toBe(true);
  expect(app.shows("id:proportion-UPPER_ARM >> text:26 cm")).toBe(true);

  await app.host.send("importPicker", { raw: JSON.stringify({ version: 2, bones: { HAND: 0.12 } }) });
  await app.press("id:proportions-transfer-tools");
  await app.press("id:proportions-import");
  await app.waitFor(`text:${message("calibration-proportions-import_applied")}`);
  expect(app.shows("id:proportion-HAND >> text:12 cm")).toBe(true);
});

test("partial legacy import uses the current eye height after the picker closes", async () => {
  const app = await open(fixture, editorOptions);
  await app.press("id:proportions-toggle-grouped");
  const raw = JSON.stringify({ version: 1, skeletonParts: [{ bone: "WAIST", value: 0.24 }, { bone: "LOWER_LEG", value: 0.45 }] });
  await app.host.send("importPicker", { raw, hold: true });
  await app.press("id:proportions-transfer-tools");
  await app.press("id:proportions-import");
  await app.waitFor("id:proportions-fixture-picker");
  await app.host.send("eyeHeight", 1.8);
  await app.host.send("pickerResult", raw);
  await app.waitFor(`text:${message("calibration-proportions-import_converted")}`);
  expect(app.shows("id:proportion-FOOT_DISTANCE >> text:7.9 cm")).toBe(true);
  expect(app.shows("id:proportion-LOWER_LEG >> text:37.1 cm")).toBe(true);
});

test("canceling import or changing profiles in its picker leaves measurements unchanged", async () => {
  const app = await open(fixture, editorOptions);
  await app.press("id:proportions-toggle-grouped");
  await app.host.send("importPicker", { raw: null });
  await app.press("id:proportions-transfer-tools");
  await app.press("id:proportions-import");
  expect(app.shows("id:proportions-transfer-status")).toBe(false);
  expect(app.shows("id:proportion-UPPER_ARM >> text:29 cm")).toBe(true);

  await app.host.send("importPicker", { raw: JSON.stringify(legacyProportions), hold: true });
  await app.press("id:proportions-import");
  await app.waitFor("id:proportions-fixture-picker");
  await app.host.send("epoch", 4);
  await app.host.send("pickerResult", JSON.stringify(legacyProportions));
  await app.waitFor(`text:${message("calibration-proportions-import_error")} The active profile changed.`);
  expect(app.shows("id:proportions-transfer-status")).toBe(false);
  expect(app.shows("id:proportion-UPPER_ARM >> text:29 cm")).toBe(true);
});

test("measured heights calculation matches quick leg measure geometry and rejects implausible input", () => {
  const rows: readonly ProportionMeasurement[] = [
    { bone: "NECK", metres: 0.10, minMetres: 0, maxMetres: 1.5 },
    { bone: "UPPER_CHEST", metres: 0.17, minMetres: 0, maxMetres: 1.5 },
    { bone: "LOWER_CHEST", metres: 0.17, minMetres: 0, maxMetres: 1.5 },
    { bone: "UPPER_WAIST", metres: 0.11, minMetres: 0, maxMetres: 1.5 },
    { bone: "LOWER_WAIST", metres: 0.11, minMetres: 0, maxMetres: 1.5 },
    { bone: "HIP", metres: 0.05, minMetres: 0, maxMetres: 1.5 },
    { bone: "UPPER_LEG", metres: 0.43, minMetres: 0, maxMetres: 1.5 },
    { bone: "LOWER_LEG", metres: 0.44, minMetres: 0, maxMetres: 1.5 },
    { bone: "FOOT_DISTANCE", metres: 0.07, minMetres: 0, maxMetres: 0.5 },
  ];
  const byBone = new Map(rows.map((row) => [row.bone, row] as const));
  const result = computeMeasuredHeightsPlan(byBone, { eyeCm: "165", hipCm: "90", kneeCm: "50" });
  expect(result.ok).toBe(true);
  if (result.ok) {
    expect(Math.abs(result.plan.lowerLegMetres - 0.43)).toBeLessThan(1e-6);
    expect(Math.abs(result.plan.upperLegMetres - 0.40)).toBeLessThan(1e-6);
    expect(Math.abs(result.plan.inferredTorsoMetres - 0.65)).toBeLessThan(1e-6);
    const updates = resolveProportionUpdate(rows, {
      kind: "measuredHeights",
      lowerLegMetres: result.plan.lowerLegMetres,
      upperLegMetres: result.plan.upperLegMetres,
      torsoMetres: result.plan.inferredTorsoMetres,
    });
    expect(Math.abs(updates.LOWER_LEG! - 0.43)).toBeLessThan(1e-6);
    expect(Math.abs(updates.UPPER_LEG! - 0.40)).toBeLessThan(1e-6);
    const torsoSum = updates.UPPER_CHEST! + updates.LOWER_CHEST! + updates.UPPER_WAIST! + updates.LOWER_WAIST! + updates.HIP!;
    expect(Math.abs(torsoSum - 0.65)).toBeLessThan(1e-5);
  }
  expect(computeMeasuredHeightsPlan(byBone, { eyeCm: "165", hipCm: "50", kneeCm: "50" }).ok).toBe(false);
  expect(computeMeasuredHeightsPlan(byBone, { eyeCm: "165", hipCm: "145", kneeCm: "50" }).ok).toBe(false);
  expect(computeMeasuredHeightsPlan(byBone, { eyeCm: "165", hipCm: "abc", kneeCm: "50" }).ok).toBe(false);
});

test("measured heights panel computes and applies hip, knee, and eye heights atomically", async () => {
  const app = await open(fixture, editorOptions);
  await app.press(`label:${message("calibration-measured_heights-title")}`);
  await app.waitFor("id:measured-heights-panel");
  expect(app.enabled("id:measured-heights-apply")).toBe(false);

  // Fixture starts with NECK=0.10, torso=0.55, UPPER_LEG=0.42, LOWER_LEG=0.42, FOOT_DISTANCE=0.04
  // (eye=153.0 cm, hip=88.0 cm, knee=46.0 cm).
  await app.clear("id:measured-heights-hip");
  await app.type("id:measured-heights-hip", "90");
  await app.clear("id:measured-heights-knee");
  await app.type("id:measured-heights-knee", "50");
  await app.clear("id:measured-heights-eye");
  await app.type("id:measured-heights-eye", "165");

  expect(app.shows("id:measured-heights-preview")).toBe(true);
  expect(app.texts()).toContain(message("calibration-measured_heights-preview", {
    thighCm: "40.0",
    shinCm: "46.0",
    torsoCm: "65.0",
  }));
  expect(app.enabled("id:measured-heights-apply")).toBe(true);
  await app.press("id:measured-heights-apply");
  await app.waitFor("id:measured-heights-applied");
  expect(app.shows("text:Eye height: 1.65")).toBe(true);
  expect(app.shows("id:proportion-torso >> text:65 cm")).toBe(true);
  expect(app.shows("id:proportion-legs >> text:86 cm")).toBe(true);

  await app.press("id:proportions-toggle-grouped");
  expect(app.shows("id:proportion-UPPER_LEG >> text:40 cm")).toBe(true);
  expect(app.shows("id:proportion-LOWER_LEG >> text:46 cm")).toBe(true);

  // Invalid geometry disables apply and shows validation copy.
  await app.clear("id:measured-heights-knee");
  await app.type("id:measured-heights-knee", "95");
  expect(app.shows("id:measured-heights-error")).toBe(true);
  expect(app.enabled("id:measured-heights-apply")).toBe(false);
});

test("measured heights panel keeps eye height source intact when only hip or knee is edited", async () => {
  const app = await open(fixture, editorOptions);
  await app.press(`label:${message("calibration-measured_heights-title")}`);
  await app.waitFor("id:measured-heights-panel");
  expect(app.enabled("id:measured-heights-apply")).toBe(false);
  expect(app.shows("text:Eye height: 1.60")).toBe(true);

  await app.clear("id:measured-heights-hip");
  await app.type("id:measured-heights-hip", "90");
  expect(app.enabled("id:measured-heights-apply")).toBe(true);
  await app.press("id:measured-heights-apply");
  await app.waitFor("id:measured-heights-applied");
  expect(app.shows("text:Eye height: 1.60")).toBe(true);
});

test("manual transfer popover locks Import/Export and Full Reset during Arms countdown and auto-cancels if controllers drop", async () => {
  const app = await open(fixture, editorOptions);
  await app.press("id:proportions-transfer-tools");
  await app.waitFor("id:manual-arms-from-controllers");

  await app.press("id:manual-arms-from-controllers");
  await app.waitFor("id:manual-arms-from-controllers >> text:3s");
  expect(app.enabled("id:proportions-import")).toBe(false);
  expect(app.enabled("id:proportions-export")).toBe(false);
  expect(app.enabled("id:manual-full-reset")).toBe(false);
  expect(app.enabled("id:manual-arms-from-controllers")).toBe(true);

  await app.host.send("armAvailable", false);
  await app.waitUntil(() => app.enabled("id:proportions-import"));
  expect(app.enabled("id:proportions-export")).toBe(true);
  expect(app.enabled("id:manual-full-reset")).toBe(true);
  expect(app.enabled("id:manual-arms-from-controllers")).toBe(false);
});
