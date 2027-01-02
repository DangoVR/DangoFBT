import { expect, open, test } from "nsh/test";

const fixture = "../../test/fixtures/assignmentAndArms.tsx";
const desktop = { width: 1280, height: 720, platform: "linux", reducedMotion: true, clock: {} } as const;

test("the initial height hint disappears for a saved standing height or measured eye height", async () => {
  const app = await open(fixture, desktop);
  await app.host.send("heightState", { hasStanding: false, eyeSource: "estimated" });
  await app.press("id:tab-scaled-props");
  await app.waitFor("calibration-height-tip");
  await app.press("id:height-step-plus-small");
  await app.waitFor("calibration-height-tip", { state: "gone" });
  await app.host.send("heightState", { hasStanding: false, eyeSource: "measured" });
  expect(app.shows("calibration-height-tip")).toBe(false);
});

test("a symptom reveals the matching adjustment and gives keyboard control to that slider", async () => {
  const app = await open(fixture, { ...desktop, height: 480 });
  await app.press("id:tab-scaled-props");
  expect(app.shows("id:scaled-symptom-hip")).toBe(false);
  const slidersBefore = app.layout("id:macro-proportions-section")!;
  const toolsBefore = app.layout("id:scaled-guided-tools")!;
  expect(slidersBefore.y + slidersBefore.height).toBeLessThanOrEqual(toolsBefore.y + 1);
  await app.press("id:proportions-guide");
  await app.press("id:guide-symptom-hip");
  await app.waitFor("calibration-guide-hip_fix");
  await app.keyboard.press("left");
  await app.waitFor("text:88.5 cm");
  expect(app.shows("text:49.0 cm")).toBe(true);
  await app.press("id:proportions-guide");
  await app.press("id:guide-symptom-knee");
  await app.waitFor("calibration-guide-knee_fix");
  expect(app.shows("calibration-guide-hip_fix")).toBe(false);
  await app.keyboard.press("right");
  await app.waitFor("text:49.5 cm");
  await app.clock!.fastForward(3100);
  expect(app.shows("calibration-guide-knee_fix")).toBe(false);
  await app.press("id:proportions-guide");
  await app.press("id:guide-symptom-height");
  await app.waitFor("calibration-guide-height");
  const measure = app.layout("id:start-height-calibration")!;
  const bar = app.layout("id:proportions-workspace-bar")!;
  expect(measure.y).toBeGreaterThanOrEqual(bar.y + bar.height);
  expect(measure.y + measure.height).toBeLessThanOrEqual(480);
  await app.keyboard.press("enter");
  await app.waitFor("id:height-calibration-pose");
});

test("the workspace guide opens the correct physical mode and sends avatar issues to Game offsets", async () => {
  const app = await open("../../test/fixtures/configuredApp.tsx", { width: 1280, height: 720, platform: "linux", reducedMotion: true });
  await app.press("id:nav-/onboarding/body-proportions/scaled");
  await app.waitFor("id:macro-knee-slider");
  await app.waitFor("id:macro-hips-width-slider");
  await app.waitUntil(() => app.enabled("id:macro-hips-width-slider"));
  const knee = app.layout("id:macro-knee-slider")!;
  const preview = app.layout("id:scaled-preview-pane")!;
  expect(knee.x + knee.width).toBeLessThanOrEqual(preview.x);
  expect(knee.y + knee.height).toBeLessThanOrEqual(preview.y + preview.height);
  expect(preview.y + preview.height).toBeLessThanOrEqual(720);
  expect(app.accessibility("id:proportions-tab-scaled")?.selected).toBe(true);

  // AutoBone is hidden by default until Developer Mode is enabled.
  expect(app.shows("id:proportions-tab-auto")).toBe(false);
  const initialHipsWidth = app.texts("id:macro-hips-width-readout")[0];
  await app.drag("label:Hips Width", { x: 40, y: 0 });
  await app.waitUntil(() => app.texts("id:macro-hips-width-readout")[0] !== initialHipsWidth);

  // Enable Developer Mode and confirm AutoBone becomes reachable.
  await app.press("id:nav-/settings");
  await app.waitFor("id:settings-nav--settings-advanced");
  await app.press("id:settings-nav--settings-advanced");
  await app.waitFor("label:Developer mode");
  await app.press("label:Developer mode");
  await app.press("id:nav-/onboarding/body-proportions/scaled");
  await app.waitFor("id:proportions-tab-auto");
  await app.press("id:proportions-tab-auto");
  await app.waitFor("id:body-proportions-auto");
  expect(app.accessibility("id:proportions-tab-scaled")?.selected).toBe(true);
  expect(app.shows("id:autobone-back-scaled")).toBe(true);
  expect(app.shows("id:auto-reset-camera")).toBe(true);
  await app.press("id:autobone-back-scaled");
  await app.waitFor("id:macro-knee-slider");
  await app.press("id:proportions-tab-manual");
  await app.waitFor("id:body-proportions-manual");
  expect(app.accessibility("id:proportions-tab-manual")?.selected).toBe(true);
  await app.press("id:proportions-guide");
  await app.press("id:guide-symptom-knee");
  await app.waitFor("id:scaled-knee-advice");
  await app.press("id:proportions-guide");
  await app.press("id:guide-symptom-game-offsets");
  await app.waitFor("id:body-proportions-game-offsets");
  expect(app.accessibility("id:proportions-tab-game-offsets")?.selected).toBe(true);
  await app.setViewport(410, 860);
  await app.waitUntil(() => app.layout("id:proportions-tab-game-offsets")?.clipped === false);
  expect(app.layout("id:proportions-tab-game-offsets")!.x).toBeGreaterThan(0);
});

test("compact mocap setup shows only physical advice and pauses Continue while measuring", async () => {
  const app = await open(fixture, { ...desktop, width: 640 });
  await app.host.send("scaledMode", "mocap");
  await app.press("id:tab-scaled-props");
  await app.waitFor("Can continue");
  expect(app.shows("id:proportions-tab-game-offsets")).toBe(false);
  await app.press("id:proportions-guide");
  await app.waitFor("calibration-guide-legs-title");
  expect(app.shows("calibration-guide-game-title")).toBe(false);
  expect(app.shows("id:guide-symptom-game-offsets")).toBe(false);
  await app.press("id:guide-symptom-hip");
  await app.waitFor("calibration-guide-hip_fix");
  expect(app.shows("id:guide-symptoms-list")).toBe(false);
  await app.press("id:start-height-calibration");
  await app.waitFor("Measuring");
  await app.press("id:cancel-height-calibration");
  await app.waitFor("Can continue");
  await app.host.send("scaledMode", "game");
  await app.press("id:proportions-guide");
  await app.waitFor("id:guide-symptom-game-offsets");
  await app.press("id:proportions-guide-close");
  expect(app.shows("id:guide-symptoms-list")).toBe(false);
});

test("arm length and upper-arm ratio sliders appear only when an active arm tracker is worn", async () => {
  const app = await open(fixture, desktop);
  await app.press("id:tab-scaled-props");

  // Default fixture includes active physical wrist trackers, so arm sliders appear.
  await app.waitFor("id:macro-arm-proportions");
  await app.waitFor("id:macro-arm-length-slider");
  await app.waitFor("id:macro-upper-arm-slider");
  expect(app.texts("id:macro-arm-length-readout")[0]).toBe("56.0 cm");
  expect(app.texts("id:macro-upper-arm-readout")[0]).toBe("28.0 cm (50%)");

  // Dragging Arm Length scales total length while preserving the 50% upper-arm split.
  await app.drag("label:skeleton_bone-arm_group", { x: 40, y: 0 });
  await app.waitUntil(() => app.texts("id:macro-arm-length-readout")[0] !== "56.0 cm");
  const scaledTotal = app.texts("id:macro-arm-length-readout")[0]!;
  expect(app.texts("id:macro-upper-arm-readout")[0]).toContain("(50%)");

  // Dragging Upper Arm shifts elbow split while keeping total arm length locked.
  await app.drag("label:skeleton_bone-UPPER_ARM", { x: 40, y: 0 });
  await app.waitUntil(() => !app.texts("id:macro-upper-arm-readout")[0]!.includes("(50%)"));
  expect(app.texts("id:macro-arm-length-readout")[0]).toBe(scaledTotal);

  // External VR controllers alone (no worn physical arm/wrist trackers) hide the arm sliders.
  await app.host.send("armTrackers", "controllersOnly");
  await app.waitFor("id:macro-arm-proportions", { state: "gone" });
  expect(app.shows("id:macro-arm-length-slider")).toBe(false);
  expect(app.shows("id:macro-upper-arm-slider")).toBe(false);

  // Wearing an upper-arm tracker brings the arm sliders back.
  await app.host.send("armTrackers", "upperArm");
  await app.waitFor("id:macro-arm-proportions");
  expect(app.shows("id:macro-arm-length-slider")).toBe(true);
  expect(app.shows("id:macro-upper-arm-slider")).toBe(true);
});
