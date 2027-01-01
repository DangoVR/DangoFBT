import { NativeI18n } from "dangofbt-native";
import { expect, open, test } from "nsh/test";

const fixture = "./BodyCheck.harness.tsx";
const globalFixture = "../../test/fixtures/bodyCheckGlobal.tsx";
const desktop = { width: 1080, height: 900, platform: "linux", reducedMotion: true, clock: {}, host: {} } as const;
const message = (key: string, args?: Record<string, string>) => NativeI18n.format("en", `body-check-${key}`, args);

async function switchToJointMode(app: Awaited<ReturnType<typeof open>>) {
  await app.press("id:body-check-mode");
  await app.press(`role:option[${message("joint")}]`);
  await app.waitFor("id:body-check-target");
}

test("compact VR check starts in free tape mode and closing the dialog keeps comparison active for live proportion edits", async () => {
  const app = await open(fixture, { ...desktop, width: 390, height: 540 });
  await app.press("id:body-check-start");
  await app.waitFor(`text:${message("waiting")}`);
  expect(app.shows("id:body-check-tape-card")).toBe(true);
  expect(app.shows(`text:${message("tape-free")}`)).toBe(true);
  const stop = app.layout("id:body-check-stop")!;
  const hide = app.layout("id:body-check-hide")!;
  expect(stop.clipped).toBe(false);
  expect(hide.clipped).toBe(false);
  expect(stop.x + stop.width).toBeLessThanOrEqual(390);
  expect(stop.y + stop.height).toBeLessThanOrEqual(540);
  const scroll = app.layout("id:body-check-scroll")!;
  expect(scroll.y + scroll.height).toBeLessThanOrEqual(Math.min(hide.y, stop.y));
  await app.scroll("id:body-check-scroll", 1000);
  expect(app.layout(`text:${message("tape-how")}`)!.clipped).toBe(false);
  expect(app.layout("id:body-check-stop")).toEqual(stop);
  expect(app.layout("id:body-check-hide")).toEqual(hide);

  // Escape dismisses the floating dialog without stopping the active VR comparison.
  await app.keyboard.press("Escape");
  await app.waitFor("id:body-check-active-bar");
  expect(app.shows("id:body-check-scroll")).toBe(false);
  expect(app.texts().some((line) => line.startsWith("Stops 0 · Reads "))).toBe(true);

  // Manual proportions remain directly editable while VR comparison stays active.
  await app.press("id:proportions-toggle-grouped");
  await app.press(`label:${NativeI18n.format("en", "skeleton_bone-LOWER_LEG")} +1 cm`);
  await app.waitFor("id:proportion-LOWER_LEG >> text:42 cm");
  expect(app.texts().some((line) => line.startsWith("Stops 0 · Reads "))).toBe(true);

  // Reopening the floating dialog restores the running session, and Stop ends it explicitly.
  await app.press("id:body-check-open");
  await app.waitFor("id:body-check-scroll");
  expect(app.shows("id:body-check-active-bar")).toBe(false);
  await app.press("id:body-check-hide");
  await app.waitFor("id:body-check-active-bar");
  await app.press("id:body-check-stop");
  await app.waitFor("id:body-check-start");
  await app.waitFor("text:right tape FREE 0,0,0");
  const stopped = app.texts().find((line) => line.startsWith("Stops 1 · Reads "));
  expect(stopped).toBeDefined();
  await app.clock!.runFor(600);
  expect(app.texts()).toContain(stopped);
});

test("compact hidden-dialog bar leaves room for proportion rows above the 3D preview", async () => {
  const app = await open(fixture, { ...desktop, width: 760, height: 640 });
  await app.host.send("skeleton", true);
  await app.waitFor("id:skeleton-slot-placeholder");
  await app.press("id:body-check-start");
  await app.press("id:body-check-hide");
  await app.waitFor("id:body-check-active-bar");
  expect(app.shows("id:body-check-bar-physical")).toBe(false);
  await app.press("id:proportions-toggle-grouped");
  const firstRow = app.layout("id:proportion-UPPER_LEG")!;
  expect(firstRow.clipped).toBe(false);
  await app.press(`label:${NativeI18n.format("en", "skeleton_bone-UPPER_LEG")} +1 cm`);
  await app.waitFor("id:proportion-UPPER_LEG >> text:43 cm");
});

test("wide VR check docks beside proportions for live editing and survives switching to 3D preview", async () => {
  const app = await open(fixture, { ...desktop, width: 1280, height: 800 });
  await app.host.send("skeleton", true);
  await app.waitFor("id:skeleton-slot-placeholder");

  await app.press("id:body-check-start");
  await app.waitFor("id:body-check-panel");
  expect(app.shows("id:body-check-pane-tabs")).toBe(true);
  expect(app.shows("id:skeleton-slot-placeholder")).toBe(false);
  expect(app.shows("id:body-check-active-bar")).toBe(false);

  // Proportions stay directly editable side-by-side without closing anything.
  await app.host.send("frame", { state: "ready", probeCm: 45.1, targetCm: 47.0, deltaCm: -1.9 });
  await app.clock!.runFor(210);
  await app.press("id:proportions-toggle-grouped");
  await app.press(`label:${NativeI18n.format("en", "skeleton_bone-LOWER_LEG")} +1 cm`);
  await app.waitFor("id:proportion-LOWER_LEG >> text:42 cm");
  expect(app.shows("id:body-check-panel")).toBe(true);
  expect(app.texts().some((line) => line.startsWith("Stops 0 · Reads "))).toBe(true);

  // Switching to the 3D preview tab keeps VR comparison active and exposes single-row quick layer toggles.
  await app.press(`role:tab[${message("preview-tab")}]`);
  await app.waitFor("id:skeleton-slot-placeholder");
  await app.waitFor("id:body-check-active-bar");
  const bar = app.layout("id:body-check-active-bar")!;
  const gameToggle = app.layout("id:body-check-bar-game")!;
  const stopBtn = app.layout("id:body-check-stop")!;
  expect(bar.height).toBeLessThanOrEqual(46);
  expect(Math.abs(gameToggle.y - stopBtn.y)).toBeLessThanOrEqual(4);
  expect(gameToggle.clipped).toBe(false);
  expect(stopBtn.clipped).toBe(false);
  expect(app.shows("id:body-check-bar-summary")).toBe(true);
  expect(app.shows("id:body-check-bar-game")).toBe(true);
  expect(app.texts().some((line) => line.startsWith("Stops 0 · Reads "))).toBe(true);

  await app.press("id:body-check-bar-game");
  expect(app.texts()).toContain("Layers physical game · Applied 0");
  await app.press(`label:${NativeI18n.format("en", "skeleton_bone-LOWER_LEG")} +1 cm`);
  await app.waitFor("id:proportion-LOWER_LEG >> text:43 cm");

  // Returning to the VR panel preserves state and Stop restores the single 3D preview.
  await app.press("id:body-check-open");
  await app.waitFor("id:body-check-panel");
  expect(app.shows("id:body-check-active-bar")).toBe(false);
  await app.press("id:body-check-stop");
  await app.waitFor("id:body-check-start");
  await app.waitFor("id:skeleton-slot-placeholder");
  expect(app.shows("id:body-check-pane-tabs")).toBe(false);
  expect(app.texts().some((line) => line.startsWith("Stops 1 · Reads "))).toBe(true);
});

test("a trigger mark stays separate from live heights and can be saved after controller tracking drops", async () => {
  const app = await open(fixture, desktop);
  await app.press("id:body-check-start");
  expect(app.shows("id:body-check-save")).toBe(false);
  await app.press("id:body-check-mode");
  await app.press(`role:option[${message("mount")}]`);
  expect(app.enabled("id:body-check-save")).toBe(false);
  const mark = { probeCm: 45.12, targetCm: 47, deltaCm: -1.88, localCm: [1, 2, 3] };
  const frozen = `text:${message("values", { probe: "45.1", target: "47.0", delta: "-1.9" })}`;
  await app.host.send("frame", { state: "ready", probeCm: 53, targetCm: 50, deltaCm: 3, mark });
  await app.clock!.runFor(210);
  expect(app.shows(`text:${message("values", { probe: "53.0", target: "50.0", delta: "+3.0" })}`)).toBe(true);
  expect(app.shows(frozen)).toBe(true);
  await app.host.send("frame", { state: "hand", mark });
  await app.clock!.runFor(210);
  expect(app.shows(`text:${message("hand")}`)).toBe(true);
  expect(app.shows(frozen)).toBe(true);
  await app.press("id:body-check-save");
  await app.waitFor(`text:${message("saved")}`);
  await app.press("id:body-check-clear");
  expect(app.shows(`text:${message("saved")}`)).toBe(false);
  await app.press("id:body-check-hand");
  await app.press("role:option[Left]");
  expect(app.shows(frozen)).toBe(false);
  expect(app.enabled("id:body-check-save")).toBe(false);
  await app.press("id:body-check-stop");
  await app.waitFor("text:left mount LeftLowerLeg 0,0,0");
});

test("the probe uses the selected joint and holds typed contact offsets to the controller range", async () => {
  const app = await open(fixture, desktop);
  await app.press("id:body-check-start");
  await switchToJointMode(app);
  expect(app.shows(`text:${message("knee", { side: "Left" })}`)).toBe(true);
  await app.press("id:body-check-target");
  await app.press(`role:option[${message("hip", { side: "Right" })}]`);
  expect(app.shows("id:body-check-tip-Z")).toBe(false);
  if (app.layout("id:body-check-tip-offset")!.clipped) await app.scroll("id:body-check-scroll", 1200);
  await app.press("id:body-check-tip-offset");
  await app.waitFor("id:body-check-tip-Z");
  if (app.layout("id:body-check-tip-Z")!.clipped) await app.scroll("id:body-check-scroll", 1200);
  await app.type("id:body-check-tip-Z", "25");
  await app.submit("id:body-check-tip-Z");
  await app.press("id:body-check-stop");
  await app.waitFor("text:right joint RightUpperLeg 0,0,20");
});

test("layer switches preserve the physical measurement and a new mark revokes confirmation", async () => {
  const app = await open(fixture, { ...desktop, height: 1280 });
  await app.press("id:body-check-start");
  await switchToJointMode(app);
  const frame = {
    state: "ready", sample: 5, marked: ["LeftLowerLeg", "LeftFoot"],
    mark: { probeCm: 47, targetCm: 48, deltaCm: -1 },
    counts: { LeftLowerLeg: 3, LeftFoot: 1 },
    lengths: [{ bone: "LOWER_LEG", before: 0.43, after: 0.41, left: 0.41, count: 1, spread: 0.006, confidence: "single" }],
  };
  await app.host.send("frame", frame);
  await app.clock!.runFor(210);
  await app.press("id:body-check-game");
  await app.press("id:body-check-physical");
  await app.press("id:body-check-bindings");
  expect(app.texts()).toContain("Layers game bindings · Applied 0");
  expect(app.texts()).toContain(message("values", { probe: "47.0", target: "48.0", delta: "-1.0" }));
  expect(app.texts()).toContain("43.0 cm → 41.0 cm");
  expect(app.texts()).toContain(message("single"));
  expect(app.texts()).toContain("Left 41.0 cm");
  expect(app.texts()).toContain(message("marked", {
    joints: `${message("knee", { side: "Left" })} ×3 · ${message("ankle", { side: "Left" })} ×1`,
  }));
  await app.press("id:body-check-preview");
  expect(app.texts()).toContain("Layers game bindings preview · Applied 0");
  expect(app.texts()).toContain(message("preview-help"));
  for (const layer of ["physical", "game", "bindings"]) expect(app.enabled(`id:body-check-${layer}`)).toBe(false);
  await app.press("id:body-check-preview");
  expect(app.texts()).toContain("Layers game bindings · Applied 0");
  expect(app.enabled("id:body-check-game")).toBe(true);
  expect(app.enabled("id:body-check-apply")).toBe(false);
  await app.press("id:body-check-confirm");
  expect(app.enabled("id:body-check-apply")).toBe(true);
  await app.host.send("frame", { ...frame, sample: 6 });
  await app.clock!.runFor(210);
  expect(app.enabled("id:body-check-apply")).toBe(false);
  await app.press("id:body-check-confirm");
  await app.press("id:body-check-apply");
  await app.waitFor(`text:${message("applied")}`);
  await app.press("id:body-check-stop");
  await app.waitFor("text:Layers game bindings · Applied 1");
});

test("inconsistent joint marks can be cleared but never applied", async () => {
  const app = await open(fixture, { ...desktop, height: 1280 });
  await app.press("id:body-check-start");
  await switchToJointMode(app);
  await app.host.send("frame", {
    state: "ready", sample: 8, marked: ["LeftLowerLeg", "LeftFoot"],
    counts: { LeftLowerLeg: 4, LeftFoot: 3 },
    lengths: [{ bone: "LOWER_LEG", before: 0.43, after: null, count: 3, spread: 0.06, confidence: "unstable" }],
  });
  await app.clock!.runFor(210);
  expect(app.shows(`text:${message("remeasure")}`)).toBe(true);
  expect(app.texts()).toContain(message("unstable"));
  expect(app.shows("id:body-check-preview")).toBe(false);
  expect(app.shows("id:body-check-apply")).toBe(false);
  await app.press("id:body-check-reset");
  expect(app.shows("id:body-check-reset")).toBe(false);
});

test("unchanged widths, torso and conflicting limbs remain visible without authorizing a change", async () => {
  const app = await open(fixture, { ...desktop, height: 1600 });
  await app.press("id:body-check-start");
  await switchToJointMode(app);
  const counts = { LeftUpperArm: 4, RightUpperArm: 3, LeftLowerArm: 3, RightLowerArm: 3,
    LeftUpperLeg: 3, RightUpperLeg: 3, UpperChest: 3, Hip: 2 };
  const stable = { count: 3, spread: 0.007, confidence: "stable" };
  const frame = {
    state: "ready", sample: 9, marked: Object.keys(counts), counts,
    lengths: [
      { ...stable, bone: "SHOULDERS_WIDTH", before: 0.38, after: 0.38 },
      { ...stable, bone: "HIPS_WIDTH", before: 0.27, after: 0.27 },
      { ...stable, bone: "TORSO", before: 0.54, after: 0.54, count: 2, confidence: "repeat" },
      { ...stable, bone: "UPPER_ARM", before: 0.29, after: null, left: 0.27, right: 0.33, confidence: "unstable" },
    ],
  };
  await app.host.send("frame", frame);
  await app.clock!.runFor(210);
  for (const bone of ["SHOULDERS_WIDTH", "HIPS_WIDTH", "torso_group"]) {
    expect(app.texts()).toContain(NativeI18n.format("en", `skeleton_bone-${bone}`));
  }
  expect(app.texts()).toContain("54.0 cm");
  expect(app.texts()).toContain(message("stable"));
  expect(app.texts()).toContain(message("repeat"));
  expect(app.texts()).toContain(message("stats", { count: "2", spread: "0.7 cm" }));
  expect(app.texts()).toContain(`Left 27.0 cm · Right 33.0 cm · ${message("difference", { delta: "6.0 cm" })}`);
  expect(app.shows("id:body-check-preview")).toBe(false);
  expect(app.shows("id:body-check-apply")).toBe(false);
});

test("a compact preview releases layer controls when its marks expire", async () => {
  const app = await open(fixture, { ...desktop, width: 390, height: 540 });
  await app.press("id:body-check-start");
  await app.host.send("frame", {
    state: "ready", sample: 10, marked: ["UpperChest", "Hip"], counts: { UpperChest: 3, Hip: 3 },
    lengths: [{ bone: "TORSO", before: 0.54, after: 0.56, count: 3, spread: 0.005, confidence: "stable" }],
  });
  await app.clock!.runFor(210);
  const scroll = app.layout("id:body-check-scroll")!;
  const preview = app.layout("id:body-check-preview")!;
  if (preview.clipped) await app.scroll("id:body-check-scroll", preview.y - scroll.y - 50);
  await app.press("id:body-check-preview");
  expect(app.enabled("id:body-check-bindings")).toBe(false);
  expect(app.layout("id:body-check-stop")!.clipped).toBe(false);
  await app.host.send("frame", { state: "ready" });
  await app.clock!.runFor(210);
  expect(app.shows("id:body-check-preview")).toBe(false);
  expect(app.enabled("id:body-check-bindings")).toBe(true);
});

test("unpackaged Linux explains how to enable the overlay and never polls it", async () => {
  const app = await open(fixture, desktop);
  await app.host.send("frame", { state: "unavailable" });
  await app.press("id:body-check-start");
  await app.waitFor(`text:${message("unavailable")}`);
  await app.clock!.runFor(600);
  expect(app.shows("id:body-check-mode")).toBe(false);
  await app.press("id:body-check-stop");
  await app.waitFor("text:Stops 0 · Reads 0");
});

test("compact unavailable dialog closes on Escape without leaving an active bar", async () => {
  const app = await open(fixture, { ...desktop, width: 390, height: 540 });
  await app.host.send("frame", { state: "unavailable" });
  await app.press("id:body-check-start");
  await app.waitFor(`text:${message("unavailable")}`);
  await app.keyboard.press("Escape");
  await app.waitFor("id:body-check-start");
  expect(app.shows("id:body-check-active-bar")).toBe(false);
  await app.waitFor("text:Stops 0 · Reads 0");
});

test("profile switch and leaving the manual page release the probe", async () => {
  const app = await open(fixture, desktop);
  await app.press("id:body-check-start");
  await app.host.send("profile", 2);
  await app.waitFor("id:body-check-stop", { state: "gone" });
  await app.press("id:body-check-start");
  await app.host.send("visible", false);
  expect(app.texts().some((line) => line.startsWith("Stops 2 · Reads "))).toBe(true);
});

test("an ended native session closes the panel and stops reading", async () => {
  const app = await open(fixture, desktop);
  await app.press("id:body-check-start");
  await app.host.send("frame", { state: "off" });
  await app.clock!.runFor(210);
  expect(app.shows("id:body-check-stop")).toBe(false);
  const stopped = app.texts().find((line) => line.startsWith("Stops "));
  expect(stopped).toBeDefined();
  await app.clock!.runFor(600);
  expect(app.texts()).toContain(stopped);
});

test("free tape mode is selected by default, displays live 3D span and axes, and applies targeted hip width", async () => {
  const app = await open(fixture, { ...desktop, height: 1280 });
  await app.press("id:body-check-start");
  await app.waitFor("id:body-check-tape-card");
  expect(app.shows("text:right tape FREE 0,0,0")).toBe(true);

  await app.press("id:body-check-tape-target");
  await app.press(`role:option[${NativeI18n.format("en", "skeleton_bone-HIPS_WIDTH")}]`);
  await app.waitFor("text:right tape HIPS_WIDTH 0,0,0");

  await app.host.send("frame", {
    state: "ready",
    sample: 14,
    tapeDragging: true,
    tapeLive: { distanceCm: 30.3, dyCm: 4.0, horizontalCm: 30.0 },
    tapeLast: { distanceCm: 30.3, dyCm: 4.0, horizontalCm: 30.0 },
    tapeHistory: [{ distanceCm: 30.3, dyCm: 4.0, horizontalCm: 30.0 }],
    lengths: [{ bone: "HIPS_WIDTH", before: 0.26, after: 0.303, count: 1, spread: 0.0, confidence: "single" }],
  });
  await app.clock!.runFor(210);
  expect(app.shows("id:body-check-tape-card >> text:30.3 cm")).toBe(true);
  expect(app.texts()).toContain(message("tape-dragging"));
  expect(app.texts()).toContain(message("tape-axes", { dy: "+4.0", horizontal: "30.0" }));
  expect(app.texts()).toContain("26.0 cm → 30.3 cm");
  await app.press("id:body-check-confirm");
  expect(app.enabled("id:body-check-apply")).toBe(true);
  await app.press("id:body-check-apply");
  await app.waitFor(`text:${message("applied")}`);
  await app.press("id:body-check-stop");
});

test("FOOT_SHIFT rows render localized label and signed negative centimetre values cleanly", async () => {
  const app = await open(fixture, { ...desktop, height: 1280 });
  await app.press("id:body-check-start");
  await switchToJointMode(app);
  await app.host.send("frame", {
    state: "ready",
    sample: 21,
    marked: ["LeftLowerLeg", "LeftFoot", "RightLowerLeg", "RightFoot"],
    counts: { LeftLowerLeg: 3, LeftFoot: 3, RightLowerLeg: 3, RightFoot: 3 },
    lengths: [
      {
        bone: "FOOT_SHIFT",
        before: -0.0001,
        after: -0.02,
        left: -0.024,
        right: -0.016,
        count: 3,
        spread: 0.004,
        confidence: "stable",
      },
    ],
  });
  await app.clock!.runFor(210);
  expect(app.texts()).toContain(NativeI18n.format("en", "skeleton_bone-FOOT_SHIFT"));
  expect(app.texts()).toContain("0.0 cm → -2.0 cm");
  expect(app.texts().some((line) => line.includes("-0.0 cm"))).toBe(false);
  expect(app.texts()).toContain(`Left -2.4 cm · Right -1.6 cm · ${message("difference", { delta: "0.8 cm" })}`);
  expect(app.enabled("id:body-check-apply")).toBe(false);
  await app.press("id:body-check-confirm");
  expect(app.enabled("id:body-check-apply")).toBe(true);
  await app.press("id:body-check-apply");
  await app.waitFor(`text:${message("applied")}`);
  await app.press("id:body-check-stop");
});

test("global VR compare persists across Settings navigation, shows a slim single-row bar at the bottom, and opens a dialog outside Body Proportions", async () => {
  const app = await open(globalFixture, { ...desktop, width: 1280, height: 800, host: { params: { locale: "zh-Hans", theme: "dango-dark" } } });
  const zh = (key: string) => NativeI18n.format("zh-Hans", `body-check-${key}`);

  await app.press("id:body-check-start");
  await app.waitFor("id:body-check-panel");
  expect(app.shows("id:body-check-tape-card")).toBe(true);
  expect(app.shows("id:body-check-active-bar")).toBe(false);

  // Switch docked right pane to 3D preview -> single-row slim bar appears at the bottom of the shell.
  await app.press(`role:tab[${zh("preview-tab")}]`);
  await app.waitFor("id:skeleton-slot-placeholder");
  await app.waitFor("id:body-check-active-bar");

  const topBar = app.layout("id:top-bar")!;
  const bar = app.layout("id:body-check-active-bar")!;
  const physical = app.layout("id:body-check-bar-physical")!;
  const game = app.layout("id:body-check-bar-game")!;
  const bindings = app.layout("id:body-check-bar-bindings")!;
  const openBtn = app.layout("id:body-check-open")!;
  const stopBtn = app.layout("id:body-check-stop")!;

  expect(bar.y).toBeGreaterThan(topBar.y + topBar.height + 400);
  expect(bar.y + bar.height).toBeGreaterThanOrEqual(798);
  expect(bar.y + bar.height).toBeLessThanOrEqual(800);
  expect(bar.height).toBeLessThanOrEqual(46);
  for (const item of [physical, game, bindings, openBtn, stopBtn]) {
    expect(item.clipped).toBe(false);
    expect(Math.abs(item.y - stopBtn.y)).toBeLessThanOrEqual(4);
    expect(item.x + item.width).toBeLessThanOrEqual(1280);
  }

  // Navigate to Settings -> VR compare stays active globally without stopping or popping up a modal.
  await app.host.send("navigate", { route: "/settings/tracking" });
  await app.waitFor("id:other-route-page");
  expect(app.shows("id:body-check-active-bar")).toBe(true);
  expect(app.shows("id:body-check-scroll")).toBe(false);
  expect(app.texts().some((line) => line.startsWith("Stops 0 · Reads "))).toBe(true);

  // Toggle layers directly from the global slim bar while on Settings.
  await app.press("id:body-check-bar-game");
  expect(app.texts()).toContain("Layers physical game · Applied 0");

  // Clicking Show panel on Settings opens the floating BodyCheckDialog over Settings.
  await app.press("id:body-check-open");
  await app.waitFor("id:body-check-scroll");
  expect(app.shows("id:body-check-tape-card")).toBe(true);
  expect(app.shows("id:body-check-active-bar")).toBe(false);

  // Escape dismisses the dialog back to the slim bar while keeping VR compare running.
  await app.keyboard.press("Escape");
  await app.waitFor("id:body-check-active-bar");
  expect(app.shows("id:body-check-scroll")).toBe(false);
  expect(app.texts().some((line) => line.startsWith("Stops 0 · Reads "))).toBe(true);

  // Return to Body Proportions, re-open docked panel, then navigate directly to Settings ->
  // docked panel collapses cleanly into the global slim bar with no modal popup.
  await app.host.send("navigate", { route: "/onboarding/body-proportions/manual", alonePage: true });
  await app.waitFor("id:body-check-active-bar");
  await app.press("id:body-check-open");
  await app.waitFor("id:body-check-panel");
  expect(app.shows("id:body-check-active-bar")).toBe(false);

  await app.host.send("navigate", { route: "/settings/routing" });
  await app.waitFor("id:other-route-page");
  await app.waitFor("id:body-check-active-bar");
  expect(app.shows("id:body-check-scroll")).toBe(false);
  expect(app.texts().some((line) => line.startsWith("Stops 0 · Reads "))).toBe(true);

  // Explicit Stop ends the global VR compare session cleanly.
  await app.press("id:body-check-stop");
  await app.waitFor("id:body-check-active-bar", { state: "gone" });
  expect(app.texts().some((line) => line.startsWith("Stops 1 · Reads "))).toBe(true);
});

test("global slim bar stays single-row and unclipped at 1024px in English light theme and hides quick layers on narrow viewports", async () => {
  const wide = await open(globalFixture, { ...desktop, width: 1024, height: 768, host: { params: { locale: "en", theme: "hanami" } } });
  await wide.press("id:body-check-start");
  await wide.waitFor("id:body-check-panel");
  await wide.host.send("frame", {
    state: "ready",
    sample: 4,
    tapeLast: { distanceCm: 31.2, dyCm: 0.4, horizontalCm: 31.2 },
    lengths: [{ bone: "HIPS_WIDTH", before: 0.27, after: 0.312, count: 1, spread: 0.0, confidence: "single" }],
  });
  await wide.clock!.runFor(210);
  await wide.press(`role:tab[${message("preview-tab")}]`);
  await wide.waitFor("id:body-check-active-bar");

  const bar = wide.layout("id:body-check-active-bar")!;
  const openBtn = wide.layout("id:body-check-open")!;
  const stopBtn = wide.layout("id:body-check-stop")!;
  expect(bar.height).toBeLessThanOrEqual(46);
  expect(openBtn.clipped).toBe(false);
  expect(stopBtn.clipped).toBe(false);
  expect(stopBtn.x + stopBtn.width).toBeLessThanOrEqual(1024);

  const narrow = await open(globalFixture, { ...desktop, width: 760, height: 640, host: { params: { locale: "zh-Hans", theme: "dango-dark" } } });
  await narrow.press("id:body-check-start");
  await narrow.waitFor("id:body-check-scroll");
  await narrow.press("id:body-check-hide");
  await narrow.waitFor("id:body-check-active-bar");
  expect(narrow.shows("id:body-check-bar-physical")).toBe(false);
  const narrowBar = narrow.layout("id:body-check-active-bar")!;
  const narrowStop = narrow.layout("id:body-check-stop")!;
  expect(narrowBar.height).toBeLessThanOrEqual(46);
  expect(narrowStop.clipped).toBe(false);
  expect(narrowStop.x + narrowStop.width).toBeLessThanOrEqual(760);
});
