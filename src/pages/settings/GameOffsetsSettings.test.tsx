import { expect, open, test } from "nsh/test";
import { NativeI18n } from "dangofbt-native";

const fixture = "./fixtures/gameOffsets.tsx";
const options = { width: 960, height: 920, platform: "linux" as const };
const writes = (texts: readonly string[]) =>
  texts.filter((line) => line.startsWith('{"epoch":')).map((line) => JSON.parse(line));
const preview = (texts: readonly string[]) =>
  JSON.parse(texts.find((line) => line.startsWith("preview:"))!.slice("preview:".length));
const message = (id: string) => `text:${NativeI18n.format("en", `game-offsets-${id}`)}`;
const messageLabel = (id: string) => `label:${NativeI18n.format("en", `game-offsets-${id}`)}`;
const up = "id:game-offsets-up";
const forward = "id:game-offsets-forward";
const apply = "id:game-offsets-apply";
const reset = "id:game-offsets-reset";
const proportions = "id:game-offsets-proportions-enabled";
const points = "id:game-offsets-points-enabled";
const pointTab = "id:game-offsets-tab-points";
const proportionTab = "id:game-offsets-tab-proportions";
const initial = {
  currentAvatarId: null, enabled: true, armPercent: 100, elbowShiftCm: 0, kneeShiftCm: 0,
  ankleHeightCm: 0, ankleShiftCm: 0, legPercent: 100, torsoPercent: 100,
  chestShiftCm: 0, shoulderPercent: 100, hipPercent: 100, proportionsEnabled: true, pointsEnabled: true,
  footAnchor: "ankle", hipAnchor: "legs", chestAnchor: "center", chestRotationPercent: 50, ankleMode: "skeleton",
};

test("relinking asymmetric knees copies only the next edited axis and bypass uses saved points", async () => {
  const app = await open(fixture, options);
  await app.press(pointTab);
  await app.press("id:game-offsets-knee");
  expect(app.shows(message("reset"))).toBe(true);
  await app.press("id:game-offsets-link");
  expect(app.enabled(apply)).toBe(false);
  await app.clear(up);
  await app.type(up, "-1.25");
  await app.press("id:game-offsets-side-1");
  expect(app.value(up)).toBe("-1.25");
  expect(app.value(forward)).toBe("-3");
  expect(writes(app.texts())).toEqual([]);
  expect(preview(app.texts())).toBeNull();
  await app.press("id:game-offsets-enabled");
  const original = Array.from({ length: 8 }, () => ({ up: 0, forward: 0 }));
  original[3] = { up: 1, forward: 3 };
  original[4] = { up: 2, forward: -3 };
  expect(writes(app.texts())).toEqual([{ epoch: 7, ...initial, points: original }]);
  expect(app.value(up)).toBe("-1.25");
  const edited = original.slice();
  edited[3] = { up: -1.25, forward: 3 };
  edited[4] = { up: -1.25, forward: -3 };
  expect(preview(app.texts())).toEqual({ ...initial, points: edited });
  await app.press(apply);
  expect(preview(app.texts())).toBeNull();
  expect(writes(app.texts())).toEqual([
    { epoch: 7, ...initial, points: original }, { epoch: 7, ...initial, points: edited },
  ]);
  expect(app.shows(message("recalibrate"))).toBe(true);
  await app.press(reset);
  expect(preview(app.texts()).points.slice(3, 5)).toEqual([{ up: 0, forward: 0 }, { up: 0, forward: 0 }]);
  await app.press("id:game-offsets-side-0");
  expect(app.value(forward)).toBe("0");
  await app.press("id:game-offsets-cancel");
  expect(app.value(forward)).toBe("3");
  expect(preview(app.texts())).toBeNull();
  expect(app.enabled(apply)).toBe(false);
  expect(writes(app.texts()).length).toBe(2);
});

test("dragging a linked foot slider previews both feet without changing the saved geometry", async () => {
  const app = await open(fixture, { ...options, width: 410, height: 1120 });
  await app.press("id:game-offsets-enabled");
  await app.press(pointTab);
  await app.press("id:game-offsets-foot");
  await app.drag(messageLabel("up"), { x: app.layout("id:game-offsets-up-slider")!.width, y: 0 });
  expect(preview(app.texts()).points.slice(1, 3)).toEqual([{ up: 15, forward: 0 }, { up: 15, forward: 0 }]);
  expect(app.value(up)).toBe("15");
  await app.press("id:game-offsets-side-1");
  expect(app.value(up)).toBe("15");
  await app.press("id:game-offsets-link");
  await app.press(reset);
  expect(app.value(up)).toBe("0");
  await app.press("id:game-offsets-side-0");
  expect(app.value(up)).toBe("15");
  expect(preview(app.texts()).points.slice(1, 3)).toEqual([{ up: 15, forward: 0 }, { up: 0, forward: 0 }]);
  expect(writes(app.texts())).toHaveLength(1);
  await app.press("id:game-offsets-enabled");
  expect(preview(app.texts())).toBeNull();
  expect(writes(app.texts())[1].points.slice(1, 3)).toEqual([{ up: 0, forward: 0 }, { up: 0, forward: 0 }]);
});

test("leaving the editor restores saved output even if the old view stays mounted", async () => {
  const app = await open(fixture, options);
  await app.press("id:game-offsets-enabled");
  await app.press(pointTab);
  await app.clear(forward);
  await app.type(forward, "-2,75");
  expect(preview(app.texts()).points[0].forward).toBe(-2.75);
  await app.host.send("active", false);
  expect(preview(app.texts())).toBeNull();
  await app.host.send("active", true);
  expect(app.value(forward)).toBe("0");
  expect(preview(app.texts())).toBeNull();
  await app.clear(forward);
  await app.type(forward, "3");
  expect(preview(app.texts()).points[0].forward).toBe(3);
  await app.host.send("mounted", false);
  expect(preview(app.texts())).toBeNull();
  expect(writes(app.texts())).toHaveLength(1);
});

test("preview failure removes the previous draft and leaves the new edit available to retry", async () => {
  const app = await open(fixture, options);
  await app.press("id:game-offsets-enabled");
  await app.press("id:game-offsets-arm");
  await app.press("id:game-arm-more");
  expect(preview(app.texts()).armPercent).toBe(101);
  await app.host.send("reject", true);
  await app.press("id:game-arm-more");
  expect(preview(app.texts())).toBeNull();
  expect(app.shows(message("failed"))).toBe(true);
  expect(app.texts()).toContain("102%");
  await app.host.send("reject", false);
  await app.press("id:game-arm-less");
  expect(preview(app.texts()).armPercent).toBe(101);
  expect(app.shows(message("failed"))).toBe(false);
  expect(writes(app.texts())).toHaveLength(1);
});

test("point limits can be saved and cancelling out-of-range edits restores them", async () => {
  const app = await open(fixture, options);
  await app.press("id:game-offsets-enabled");
  await app.press(pointTab);
  await app.clear(up);
  await app.type(up, "15");
  await app.clear(forward);
  await app.type(forward, "-15");
  await app.press(apply);
  expect(writes(app.texts())[1].points[0]).toEqual({ up: 15, forward: -15 });
  const invalid = NativeI18n.format("en", "game-offsets-invalid", { cm: "15" });
  for (const [axis, value] of [[up, "15.1"], [forward, "-15.1"]] as const) {
    await app.press(reset);
    expect(preview(app.texts()).points[0]).toEqual({ up: 0, forward: 0 });
    await app.clear(axis);
    await app.type(axis, value);
    expect(app.shows(`text:${invalid}`)).toBe(true);
    expect(app.enabled(apply)).toBe(false);
    await app.press("id:game-offsets-cancel");
    expect(preview(app.texts())).toBeNull();
    expect(app.value(up)).toBe("15");
    expect(app.value(forward)).toBe("-15");
  }
  expect(writes(app.texts())).toHaveLength(2);
});

test("rejection preserves edits but switching profiles discards them", async () => {
  const app = await open(fixture, options);
  await app.press(pointTab);
  await app.clear(forward);
  await app.type(forward, "-2,75");
  await app.host.send("reject", true);
  await app.press(apply);
  expect(app.shows(message("failed"))).toBe(true);
  expect(app.value(forward)).toBe("-2,75");
  expect(app.texts()).toContain("recalibration:false");
  expect(app.enabled(apply)).toBe(true);
  await app.host.send("profile");
  expect(app.enabled(apply)).toBe(false);
  expect(app.shows(message("failed"))).toBe(false);
  await app.press(pointTab);
  expect(app.value(up)).toBe("4");
  expect(app.value(forward)).toBe("0");
  await app.host.send("reject", false);
  await app.press(reset);
  await app.press(apply);
  expect(app.shows(message("saved"))).toBe(true);
  expect(writes(app.texts())[0]).toMatchObject({ epoch: 8, enabled: false });
});

test("arm reach and elbow offsets share a draft that reaches the game only when enabled", async () => {
  const app = await open(fixture, options);
  await app.press(pointTab);
  await app.press("id:game-offsets-elbow");
  await app.clear(up);
  await app.type(up, "2");
  await app.press(proportionTab);
  await app.press("id:game-offsets-arm");
  expect(app.accessibility("id:game-offsets-view-bend")!.selected).toBe(true);
  await app.press("id:game-arm-more");
  expect(app.texts()).toContain("101%");
  expect(writes(app.texts())).toEqual([]);
  await app.press("id:game-offsets-enabled");
  expect(writes(app.texts())[0].armPercent).toBe(100);
  expect(preview(app.texts()).armPercent).toBe(101);
  await app.press(apply);
  const saved = writes(app.texts())[1];
  expect(saved.armPercent).toBe(101);
  expect(saved.points.slice(6)).toEqual([{ up: 2, forward: 0 }, { up: 2, forward: 0 }]);
  await app.press("id:game-arm-reset");
  expect(preview(app.texts()).armPercent).toBe(100);
  expect(app.texts()).toContain("100%");
  await app.press("id:game-offsets-cancel");
  expect(app.texts()).toContain("101%");
  await app.press("id:game-arm-less");
  await app.host.send("profile");
  expect(preview(app.texts())).toBeNull();
  await app.press("id:game-offsets-arm");
  expect(app.texts()).toContain("97%");
  expect(app.enabled(apply)).toBe(false);
});

test("layer switches preview independently and cancel restores saved proportions and points", async () => {
  const app = await open(fixture, options);
  await app.press("id:game-offsets-enabled");
  await app.press(proportions);
  expect(preview(app.texts())).toMatchObject({ proportionsEnabled: false, pointsEnabled: true });
  await app.press(proportions);
  expect(preview(app.texts())).toBeNull();
  expect(app.enabled(apply)).toBe(false);
  await app.press(pointTab);
  await app.clear(up);
  await app.type(up, "1.5");
  await app.press(proportionTab);
  await app.press("id:game-offsets-arm");
  await app.press("id:game-arm-less");
  await app.press("id:game-elbow-shift-more");
  expect(app.texts()).toContain("+0.1 cm");
  await app.press("id:game-offsets-leg");
  expect(app.accessibility("id:game-offsets-view-lift")!.selected).toBe(true);
  await app.press("id:game-knee-shift-less");
  expect(app.texts()).toContain("-0.1 cm");
  const geometry = { armPercent: 99, elbowShiftCm: 0.1, kneeShiftCm: -0.1 };
  expect(preview(app.texts())).toMatchObject({ ...geometry, proportionsEnabled: true, pointsEnabled: true });
  await app.press(pointTab);
  await app.press(points);
  await app.press(proportionTab);
  await app.press(proportions);
  expect(app.shows(message("status-layers-off"))).toBe(true);
  expect(preview(app.texts())).toMatchObject({ ...geometry, proportionsEnabled: false, pointsEnabled: false });
  expect(preview(app.texts()).points[0].up).toBe(1.5);
  await app.press(proportions);
  expect(preview(app.texts())).toMatchObject({ ...geometry, proportionsEnabled: true, pointsEnabled: false });
  expect(writes(app.texts())).toHaveLength(1);
  await app.press(apply);
  expect(writes(app.texts())[1]).toMatchObject({ ...geometry, proportionsEnabled: true, pointsEnabled: false });
  expect(preview(app.texts())).toBeNull();
  await app.press("id:game-leg-reset");
  expect(preview(app.texts())).toMatchObject({ ...geometry, kneeShiftCm: 0 });
  await app.press("id:game-offsets-arm");
  await app.press("id:game-arm-reset");
  expect(preview(app.texts())).toMatchObject({ ...initial, pointsEnabled: false });
  expect(preview(app.texts()).points[0].up).toBe(1.5);
  await app.press("id:game-offsets-cancel");
  expect(preview(app.texts())).toBeNull();
  expect(app.texts()).toContain("99%");
  expect(app.texts()).toContain("+0.1 cm");
  await app.press(pointTab);
  await app.press(points);
  expect(preview(app.texts())).toMatchObject({ ...geometry, proportionsEnabled: true, pointsEnabled: true });
  await app.press("id:game-offsets-hip");
  expect(app.value(up)).toBe("1.5");
  await app.host.send("profile");
  expect(preview(app.texts())).toBeNull();
  expect(app.enabled(apply)).toBe(false);
  await app.press("id:game-offsets-enabled");
  expect(writes(app.texts())[2]).toMatchObject({
    epoch: 8, armPercent: 97, elbowShiftCm: -1.2, kneeShiftCm: 2.4, proportionsEnabled: false, pointsEnabled: true,
  });
});

test("saving a muted layer keeps its values without requesting recalibration until enabled", async () => {
  const app = await open(fixture, options);
  await app.press("id:game-offsets-enabled");
  await app.press(proportions);
  await app.press(apply);
  await app.host.send("dismissRecalibration");
  await app.press("id:game-offsets-leg");
  await app.press("id:game-knee-shift-more");
  await app.press(apply);
  expect(writes(app.texts())[2]).toMatchObject({ proportionsEnabled: false, kneeShiftCm: 0.1 });
  expect(app.shows(message("recalibrate"))).toBe(false);
  expect(app.texts()).toContain("recalibration:false");
  await app.press(proportions);
  expect(preview(app.texts())).toMatchObject({ proportionsEnabled: true, kneeShiftCm: 0.1 });
  await app.press(apply);
  expect(app.shows(message("recalibrate"))).toBe(true);
});

test("joint sliders stop at the shift limits in a narrow editor", async () => {
  const app = await open(fixture, { ...options, width: 360, height: 1400 });
  await app.press("id:game-offsets-enabled");
  await app.press("id:game-offsets-arm");
  await app.drag(messageLabel("elbow-shift"), { x: app.layout("id:game-elbow-shift-slider")!.width, y: 0 });
  expect(preview(app.texts()).elbowShiftCm).toBe(10);
  expect(app.enabled("id:game-elbow-shift-more")).toBe(false);
  await app.press("id:game-offsets-leg");
  await app.drag(messageLabel("knee-shift"), { x: -app.layout("id:game-knee-shift-slider")!.width, y: 0 });
  expect(preview(app.texts())).toMatchObject({ elbowShiftCm: 10, kneeShiftCm: -10 });
  expect(app.enabled("id:game-knee-shift-less")).toBe(false);
  await app.press("id:game-knee-shift-more");
  expect(preview(app.texts()).kneeShiftCm).toBe(-9.9);
  await app.press("id:game-offsets-torso");
  await app.drag(messageLabel("chest-shift"), { x: app.layout("id:game-chest-shift-slider")!.width, y: 0 });
  expect(app.enabled("id:game-chest-shift-more")).toBe(false);
  await app.press(apply);
  expect(writes(app.texts())[1]).toMatchObject({ chestShiftCm: 10, elbowShiftCm: 10, kneeShiftCm: -9.9 });
});

test("hip and ankle choices preview, reset by section and stay with their avatar", async () => {
  const app = await open(fixture, { ...options, height: 1600 });
  const choose = async (id: string, value: string) => {
    await app.press(`id:game-offsets-${id}`);
    await app.press(`role:option[${NativeI18n.format("en", `game-offsets-${id}-${value}`)}]`);
  };
  await app.host.send("avatar", "avtr_modes");
  await app.press("id:game-offsets-enabled");
  await app.press(pointTab);
  await app.press(points);
  await app.press(apply);
  await app.press(proportionTab);
  await app.press("id:game-offsets-torso");
  await choose("hip-anchor", "pelvis");
  expect(preview(app.texts())).toMatchObject({ hipAnchor: "pelvis", ankleMode: "skeleton", pointsEnabled: false });
  await app.press("id:game-offsets-leg");
  await choose("ankle-mode", "tracker");
  expect(preview(app.texts())).toMatchObject({ hipAnchor: "pelvis", ankleMode: "tracker" });
  expect(writes(app.texts())).toHaveLength(2);
  await app.press("id:game-leg-reset");
  expect(preview(app.texts())).toMatchObject({ hipAnchor: "pelvis", ankleMode: "skeleton" });
  await choose("ankle-mode", "tracker");
  await app.press("id:game-offsets-torso");
  await app.press("id:game-torso-reset");
  expect(preview(app.texts())).toMatchObject({ hipAnchor: "legs", ankleMode: "tracker" });
  await choose("hip-anchor", "waist");
  await app.press("id:game-offsets-avatar-save");
  expect(writes(app.texts())[2]).toMatchObject({
    avatarId: "avtr_modes", hipAnchor: "waist", ankleMode: "tracker", pointsEnabled: false, footAnchor: "ankle",
  });
  expect(app.shows(message("recalibrate"))).toBe(true);
  await app.press("id:game-offsets-edit-general");
  expect(app.shows(message("hip-anchor-legs"))).toBe(true);
  await app.press("id:game-offsets-leg");
  expect(app.shows(message("ankle-mode-skeleton"))).toBe(true);
  await choose("ankle-mode", "tracker");
  await app.press("id:game-offsets-cancel");
  expect(preview(app.texts())).toBeNull();
  expect(app.shows(message("ankle-mode-skeleton"))).toBe(true);
  await app.press("id:game-offsets-edit-general");
  expect(app.shows(message("ankle-mode-tracker"))).toBe(true);
  await app.press("id:game-offsets-torso");
  expect(app.shows(message("hip-anchor-waist"))).toBe(true);
});

test("hip position follows presets and chest rotation stays adjustable after selecting a reference", async () => {
  const app = await open(fixture, { ...options, height: 1900 });
  const choose = async (id: string, value: string) => {
    await app.press(`id:game-offsets-${id}`);
    await app.press(`role:option[${NativeI18n.format("en", `game-offsets-${id}-${value}`)}]`);
  };
  await app.press("id:game-offsets-enabled");
  await app.press("id:game-offsets-torso");
  expect(app.enabled("id:game-hip-position-less")).toBe(false);
  expect(app.shows(message("chest-anchor-center"))).toBe(true);
  await choose("chest-anchor", "upper");
  expect(preview(app.texts())).toMatchObject({ chestAnchor: "upper", chestRotationPercent: 0 });
  await choose("chest-anchor", "center");
  await app.press("id:game-chest-rotation-less");
  await choose("hip-anchor", "pelvis");
  await app.press("id:game-hip-position-more");
  expect(app.shows(message("hip-anchor-custom"))).toBe(true);
  expect(preview(app.texts())).toMatchObject({ hipAnchor: 51, chestAnchor: "center", chestRotationPercent: 49 });
  await app.press("id:game-hip-position-less");
  expect(preview(app.texts()).hipAnchor).toBe("pelvis");
  await app.press("id:game-hip-position-less");
  await choose("hip-anchor", "waist");
  expect(app.enabled("id:game-hip-position-more")).toBe(false);
  await choose("chest-anchor", "lower");
  expect(preview(app.texts())).toMatchObject({ hipAnchor: "waist", chestAnchor: "lower", chestRotationPercent: 100 });
  await app.press("id:game-hip-position-less");
  await app.press("id:game-chest-rotation-less");
  await app.press(apply);
  expect(writes(app.texts())[1]).toMatchObject({ hipAnchor: 99, chestAnchor: "lower", chestRotationPercent: 99 });
  await app.press("id:game-torso-reset");
  expect(preview(app.texts())).toMatchObject({ hipAnchor: "legs", chestAnchor: "center", chestRotationPercent: 50 });
  await app.press("id:game-offsets-cancel");
  expect(app.shows(message("hip-anchor-custom"))).toBe(true);
  expect(app.shows(message("chest-anchor-lower"))).toBe(true);
});

test("saving muted hip and ankle choices only prompts for calibration when proportions resume", async () => {
  const app = await open(fixture, { ...options, height: 1600 });
  await app.press("id:game-offsets-enabled");
  await app.press(proportions);
  await app.press(apply);
  await app.host.send("dismissRecalibration");
  await app.press("id:game-offsets-torso");
  await app.press("id:game-offsets-hip-anchor");
  await app.press(`role:option[${NativeI18n.format("en", "game-offsets-hip-anchor-pelvis")}]`);
  await app.press("id:game-offsets-leg");
  await app.press("id:game-offsets-ankle-mode");
  await app.press(`role:option[${NativeI18n.format("en", "game-offsets-ankle-mode-tracker")}]`);
  await app.press(apply);
  expect(writes(app.texts())[2]).toMatchObject({ proportionsEnabled: false, hipAnchor: "pelvis", ankleMode: "tracker" });
  expect(app.shows(message("recalibrate"))).toBe(false);
  expect(app.texts()).toContain("recalibration:false");
  await app.press(proportions);
  await app.press(apply);
  expect(app.shows(message("recalibrate"))).toBe(true);
});

test("leg length and torso widths preview together and reset by group", async () => {
  const app = await open(fixture, { ...options, height: 1120 });
  await app.press("id:game-offsets-enabled");
  await app.press("id:game-offsets-leg");
  await app.drag(messageLabel("leg-length"), { x: app.layout("id:game-leg-slider")!.width, y: 0 });
  expect(app.enabled("id:game-leg-more")).toBe(false);
  await app.press("id:game-ankle-height-more");
  await app.press("id:game-ankle-shift-less");
  await app.press("id:game-offsets-torso");
  await app.drag(messageLabel("torso-length"), { x: -app.layout("id:game-torso-slider")!.width, y: 0 });
  expect(app.enabled("id:game-torso-less")).toBe(false);
  await app.press("id:game-chest-shift-more");
  await app.drag(messageLabel("shoulder-width"), { x: -app.layout("id:game-shoulder-width-slider")!.width, y: 0 });
  await app.press("id:game-hip-width-more");
  expect(preview(app.texts())).toMatchObject({
    legPercent: 125, ankleHeightCm: 0.1, ankleShiftCm: -0.1,
    torsoPercent: 75, chestShiftCm: 0.1, shoulderPercent: 80, hipPercent: 101,
  });
  await app.press("id:game-torso-reset");
  expect(preview(app.texts())).toMatchObject({ ...initial, legPercent: 125, ankleHeightCm: 0.1, ankleShiftCm: -0.1 });
  await app.press("id:game-offsets-leg");
  await app.press("id:game-leg-reset");
  expect(preview(app.texts())).toBeNull();
  expect(app.enabled(apply)).toBe(false);
});

test("status strip reflects enabled state, scope, muted layer, routing, and VRChat workflow guidance", async () => {
  const app = await open(fixture, { ...options, height: 1400 });
  expect(app.shows(message("status-off"))).toBe(true);
  expect(app.shows(message("status-disabled-hint"))).toBe(true);
  expect(app.shows(message("scope-general"))).toBe(true);

  await app.press("id:game-offsets-fix");
  expect(app.shows(message("status-active"))).toBe(true);
  expect(app.shows("id:game-offsets-status-banner")).toBe(false);
  expect(app.texts().some((line) => line.includes("Sending to"))).toBe(true);

  expect(app.shows(message("vrc-workflow-hint"))).toBe(false);
  await app.press("id:game-offsets-vrc-workflow");
  await app.waitFor(message("vrc-workflow-hint"));
  await app.keyboard.press("escape");
  await app.waitUntil(() => !app.shows(message("vrc-workflow-hint")));
  await app.press("id:game-offsets-leg");
  await app.drag(messageLabel("leg-length"), { x: -app.layout("id:game-leg-slider")!.width, y: 0 });
  expect(preview(app.texts()).legPercent).toBe(75);
  expect(app.enabled("id:game-leg-less")).toBe(false);
  await app.press("id:game-leg-reset");

  await app.press(proportions);
  expect(app.shows(message("status-layer-muted"))).toBe(true);
  expect(app.shows(message("status-layer-muted-hint"))).toBe(true);
  await app.press("id:game-offsets-fix");
  expect(app.shows(message("status-active"))).toBe(true);

  await app.host.send("routing", { Hip: { vmc: "on" } });
  expect(app.shows("id:game-offsets-status-banner")).toBe(false);
  expect(app.shows("id:game-offsets-status-badge")).toBe(false);
  expect(app.shows(message("status-no-route-hint"))).toBe(false);
  expect(app.shows("id:game-offsets-routing")).toBe(true);
  await app.host.send("routing", { Hip: { driver: "on" } });
  expect(app.shows("id:game-offsets-routing")).toBe(false);
  expect(app.shows(message("status-active"))).toBe(true);

  // Avatar scope reflects general vs avatar override vs editing general with override kept (masked ID by default).
  await app.host.send("avatar", "avtr_anime");
  expect(app.texts()).toContain(NativeI18n.format("en", "game-offsets-scope-general-for-avatar", { id: "avtr_an****me" }));
  await app.press("id:game-offsets-leg");
  await app.press("id:game-leg-more");
  await app.press("id:game-offsets-avatar-save");
  expect(app.texts()).toContain(NativeI18n.format("en", "game-offsets-scope-avatar", { id: "avtr_an****me" }));
  await app.press("id:game-offsets-edit-general");
  expect(app.texts()).toContain(NativeI18n.format("en", "game-offsets-scope-general-overridden", { id: "avtr_an****me" }));
});

test("Mod+K selects the target layer and opens saved profiles and VRChat settings without losing the draft", async () => {
  const app = await open(fixture, { ...options, width: 1280, height: 720 });
  await app.host.send("embedded", true);
  const search = async (id: string) => {
    await app.keyboard.press("mod+k");
    await app.waitFor("id:quick-search-input");
    await app.type("id:quick-search-input", NativeI18n.format("en", `game-offsets-${id}`));
    await app.submit("id:quick-search-input");
    await app.waitUntil(() => !app.shows("id:quick-search-input"));
    await app.waitFor("id:game-offsets-highlight");
  };
  await app.press("id:game-offsets-leg");
  await app.press("id:game-leg-more");
  await search("elbow");
  expect(app.accessibility(pointTab)?.selected).toBe(true);
  expect(app.accessibility("id:game-offsets-elbow")?.selected).toBe(true);
  await search("hip-position");
  expect(app.accessibility(proportionTab)?.selected).toBe(true);
  expect(app.accessibility("id:game-offsets-torso")?.selected).toBe(true);
  await app.waitUntil(() => app.layout("id:game-hip-position-slider")?.clipped === false);
  await search("points-enabled");
  expect(app.shows(points)).toBe(true);
  await search("avatar-points");
  expect(app.shows(message("no-avatar"))).toBe(true);
  await search("profiles");
  await app.waitFor(message("empty-profiles"));
  await search("modes");
  await app.waitFor("id:game-offsets-reread");
  await search("leg-length");
  expect(app.texts()).toContain("101%");
  expect(app.enabled(apply)).toBe(true);
});

test("unrouted offsets suggest adjustments only for the untouched draft in the selected scope", async () => {
  const app = await open(fixture, { ...options, height: 1400 });
  const hint = message("status-no-route-hint");
  await app.host.send("zeroPoints");
  await app.host.send("routing", {});
  expect(app.shows(hint)).toBe(false);
  await app.press("id:game-offsets-enabled");
  expect(app.shows(hint)).toBe(true);
  expect(app.shows("id:game-offsets-status-banner")).toBe(false);
  expect(app.shows("id:game-offsets-status-badge")).toBe(false);

  await app.host.send("avatar", "avtr_adjusted");
  await app.press("id:game-offsets-leg");
  await app.press("id:game-leg-more");
  expect(app.shows(hint)).toBe(false);
  await app.press("id:game-offsets-avatar-save");
  expect(app.shows(hint)).toBe(false);
  await app.press("id:game-offsets-edit-general");
  expect(app.shows(hint)).toBe(true);
  await app.press("id:game-offsets-foot-anchor");
  await app.press(`role:option[${NativeI18n.format("en", "game-offsets-foot-anchor-instep")}]`);
  expect(app.shows(hint)).toBe(false);
  expect(app.shows("id:game-offsets-routing")).toBe(true);
});

test("a dirty wizard branch guards the routing link and switching the same editor to standalone", async () => {
  const answers = ["cancel", "save", "discard"];
  const app = await open(fixture, {
    ...options,
    modules: { "nsh/base": { "AlertDialog.show": async () => ({ action: answers.shift(), value: null }) } },
  });
  await app.host.send("wizard");
  await app.waitFor("text:wizard");
  await app.host.send("routing", {});
  await app.press("id:game-offsets-fix");
  await app.press("id:game-offsets-leg");
  await app.press("id:game-leg-more");
  await app.host.send("returnToGameOffsets");
  expect(app.shows("text:wizard")).toBe(true);
  expect(app.texts()).toContain("101%");
  await app.host.send("reject", true);
  await app.press("id:game-offsets-routing");
  await app.waitFor(message("failed"));
  expect(app.shows("text:wizard")).toBe(true);
  expect(app.texts()).toContain("101%");
  await app.host.send("reject", false);
  await app.press("id:game-offsets-routing");
  await app.waitFor("text:route:/settings/routing");
  expect(writes(app.texts())).toHaveLength(1);
  expect(preview(app.texts())).toBeNull();
});

test("avatar IDs mask middle digits by default, toggle full reveal, and allow adding/editing/clearing custom remarks", async () => {
  const app = await open(fixture, { ...options, height: 1400 });
  const fullId = "avtr_12345678-90ab-cdef-1234-567890abcdef";
  const maskedId = "avtr_1234****cdef";
  await app.host.send("avatar", fullId);

  const scope = (id: string) => NativeI18n.format("en", "game-offsets-scope-general-for-avatar", { id });
  await app.waitFor(`text:${scope(maskedId)}`);
  expect(app.accessibility("id:game-offsets-current-avatar-id")?.name).toBe(scope(maskedId));
  expect(app.texts().some((line) => line.includes(fullId))).toBe(false);

  // Eye toggle reveals the full ID and masks it back.
  await app.press("id:game-offsets-toggle-avatar-mask");
  await app.waitFor(`text:${scope(fullId)}`);
  expect(app.accessibility("id:game-offsets-current-avatar-id")?.name).toBe(scope(fullId));
  await app.press("id:game-offsets-toggle-avatar-mask");
  await app.waitFor(`text:${scope(maskedId)}`);
  expect(app.accessibility("id:game-offsets-current-avatar-id")?.name).toBe(scope(maskedId));

  // Add a custom remark for the active avatar even before saving per-avatar offsets.
  await app.press("id:game-offsets-edit-avatar-name");
  await app.waitFor("id:game-offsets-avatar-name-input");
  await app.type("id:game-offsets-avatar-name-input", "Main Cat");
  await app.press("id:game-offsets-avatar-name-save");
  await app.waitFor(`text:${scope(`Main Cat (${maskedId})`)}`);
  expect(app.accessibility("id:game-offsets-current-avatar-id")?.name).toBe(scope(`Main Cat (${maskedId})`));

  // Save per-avatar proportions, switch away, and rename the saved avatar in the Saved avatars list.
  await app.press("id:game-offsets-enabled");
  await app.press("id:game-offsets-leg");
  await app.press("id:game-leg-more");
  await app.press("id:game-offsets-avatar-save");
  await app.host.send("avatar", "avtr_99990000-1111-2222-3333-444455556666");
  await app.press("id:game-offsets-profiles");
  await app.waitFor(`text:Main Cat (${maskedId})`);
  await app.press(`id:game-offsets-rename-${fullId}`);
  await app.clear("id:game-offsets-avatar-name-input");
  await app.type("id:game-offsets-avatar-name-input", "Fox Alt");
  await app.press("id:game-offsets-avatar-name-save");
  await app.waitFor(`text:Fox Alt (${maskedId})`);

  // Clearing the input removes the remark and reverts to the masked ID.
  await app.press(`id:game-offsets-rename-${fullId}`);
  await app.clear("id:game-offsets-avatar-name-input");
  await app.press("id:game-offsets-avatar-name-save");
  await app.waitFor(`text:${maskedId}`);
  expect(app.texts().some((line) => line.includes("Fox Alt"))).toBe(false);
});

test("avatar proportions survive switching while points and switches stay shared", async () => {
  const app = await open(fixture, { ...options, height: 1480 });
  await app.host.send("avatar", "avtr_a");
  await app.press("id:game-offsets-enabled");
  await app.press("id:game-offsets-leg");
  await app.press("id:game-leg-less");
  await app.press(apply);
  expect(writes(app.texts())[1].currentAvatarId).toBe("avtr_a");
  expect(writes(app.texts())[1].avatarId).toBe(undefined);
  await app.press("id:game-leg-less");
  await app.press("id:game-offsets-avatar-save");
  expect(writes(app.texts())[2]).toMatchObject({ avatarId: "avtr_a", legPercent: 98 });
  expect(app.shows(message("avatar"))).toBe(true);
  await app.press(pointTab);
  await app.press("id:game-offsets-hip");
  await app.clear(up);
  await app.type(up, "2");
  await app.press(points);
  await app.press(proportionTab);
  await app.press("id:game-offsets-torso");
  await app.press("id:game-hip-width-more");
  expect(preview(app.texts())).toMatchObject({
    currentAvatarId: "avtr_a", avatarId: "avtr_a", hipPercent: 101, legPercent: 98, pointsEnabled: false,
  });
  await app.press(apply);
  expect(writes(app.texts())[3]).toMatchObject({ avatarId: "avtr_a", hipPercent: 101, pointsEnabled: false });
  await app.press("id:game-hip-width-more");
  await app.press("id:game-offsets-enabled");
  expect(writes(app.texts())[4]).toMatchObject({ avatarId: "avtr_a", hipPercent: 101, enabled: false });
  expect(preview(app.texts())).toBeNull();
  await app.press("id:game-offsets-enabled");
  expect(preview(app.texts())).toMatchObject({ avatarId: "avtr_a", hipPercent: 102 });
  await app.host.send("avatar", "avtr_b");
  expect(preview(app.texts())).toBeNull();
  expect(app.shows(message("discarded"))).toBe(true);
  expect(app.enabled(apply)).toBe(false);
  await app.press(pointTab);
  expect(app.value(up)).toBe("2");
  await app.press(points);
  expect(preview(app.texts())).toMatchObject({ currentAvatarId: "avtr_b", legPercent: 99, hipPercent: 100, pointsEnabled: true });
  expect(preview(app.texts()).avatarId).toBe(undefined);
  await app.host.send("avatar", "avtr_a");
  await app.press("id:game-offsets-leg");
  expect(app.texts()).toContain("98%");
  await app.press("id:game-leg-reset");
  await app.press("id:game-offsets-profiles");
  expect(app.enabled("id:game-offsets-delete-avtr_a")).toBe(false);
  await app.press("id:game-offsets-cancel");
  await app.press("id:game-offsets-delete-avtr_a");
  expect(writes(app.texts())).toHaveLength(6);
  await app.press("id:game-offsets-confirm-avtr_a");
  expect(writes(app.texts())[6]).toMatchObject({
    currentAvatarId: "avtr_a", avatarId: "avtr_a", removeAvatar: true, legPercent: 99, hipPercent: 100, pointsEnabled: false,
  });
  expect(app.texts()).toContain("99%");
  expect(app.texts()).toContain(NativeI18n.format("en", "game-offsets-scope-general-for-avatar", { id: "avtr_a" }));
});

test("avatar-only save leaves shared edits pending and general editing keeps the override", async () => {
  const app = await open(fixture, { ...options, height: 1400 });
  await app.host.send("avatar", "avtr_a");
  expect(app.texts()).toContain(NativeI18n.format("en", "game-offsets-scope-general-for-avatar", { id: "avtr_a" }));
  await app.press("id:game-offsets-enabled");
  await app.press(pointTab);
  await app.clear(up);
  await app.type(up, "3");
  await app.press(points);
  await app.press(proportionTab);
  await app.press("id:game-offsets-arm");
  await app.press("id:game-arm-more");
  await app.press("id:game-offsets-avatar-save");
  const saved = writes(app.texts())[1];
  expect(saved).toMatchObject({ avatarId: "avtr_a", armPercent: 101, pointsEnabled: true });
  expect(saved.points[0].up).toBe(0);
  expect(preview(app.texts())).toMatchObject({ armPercent: 101, pointsEnabled: false });
  expect(preview(app.texts()).points[0].up).toBe(3);
  expect(app.shows(message("shared-dirty"))).toBe(true);
  expect(app.enabled("id:game-offsets-edit-general")).toBe(false);
  await app.press("id:game-offsets-cancel");
  await app.press("id:game-offsets-edit-general");
  expect(app.texts()).toContain("100%");
  await app.press("id:game-arm-less");
  await app.press(apply);
  expect(writes(app.texts())[2].avatarId).toBe(undefined);
  expect(writes(app.texts())[2].armPercent).toBe(99);
  await app.press("id:game-offsets-edit-general");
  expect(app.texts()).toContain("101%");
  await app.press("id:game-offsets-profiles");
  await app.press("id:game-offsets-clear-avatar");
  expect(app.shows(message("scope-general"))).toBe(true);
  await app.press("id:game-offsets-arm");
  expect(app.texts()).toContain("99%");
  await app.host.send("avatar", "avtr_a");
  await app.press("id:game-offsets-arm");
  expect(app.texts()).toContain("101%");
});

test("avatar points isolate the first save, shared switches, general edits and removal", async () => {
  const app = await open(fixture, { ...options, height: 1700 });
  const local = "id:game-offsets-avatar-points";
  const general = "id:game-offsets-edit-general";
  expect(app.shows(local)).toBe(false);
  await app.press("id:game-offsets-enabled");
  await app.host.send("avatar", "avtr_a");
  await app.press(pointTab);
  await app.press(local);
  await app.clear(up);
  await app.type(up, "5");
  expect(preview(app.texts())).toMatchObject({ avatarId: "avtr_a", avatarPoints: true });
  await app.press(points);
  await app.press("id:game-offsets-avatar-save");
  const saved = writes(app.texts())[1];
  expect(saved).toMatchObject({ avatarId: "avtr_a", avatarPoints: true, pointsEnabled: true });
  expect(saved.points[0].up).toBe(5);
  expect(preview(app.texts())).toMatchObject({ avatarPoints: true, pointsEnabled: false });
  await app.press("id:game-offsets-cancel");
  await app.press(general);
  expect(app.shows(local)).toBe(false);
  expect(app.value(up)).toBe("0");
  await app.clear(up);
  await app.type(up, "2");
  await app.press(apply);
  expect(writes(app.texts())[2].avatarId).toBe(undefined);
  await app.press(general);
  expect(app.value(up)).toBe("5");
  await app.press(local);
  expect(app.value(up)).toBe("2");
  await app.press("id:game-offsets-foot-anchor");
  await app.press(`role:option[${NativeI18n.format("en", "game-offsets-foot-anchor-classic")}]`);
  expect(preview(app.texts()).points[0].up).toBe(2);
  await app.press("id:game-offsets-enabled");
  await app.press("id:game-offsets-cancel");
  expect(app.value(up)).toBe("5");
  await app.host.send("avatar", "avtr_b");
  await app.press(pointTab);
  expect(app.value(up)).toBe("2");
  expect(app.shows(message("foot-anchor-classic"))).toBe(true);
  await app.host.send("avatar", "avtr_a");
  await app.press(pointTab);
  expect(app.value(up)).toBe("5");
  await app.press(local);
  await app.press(apply);
  await app.host.send("avatar", "avtr_b");
  await app.press(pointTab);
  await app.clear(up);
  await app.type(up, "4");
  await app.press(apply);
  await app.host.send("avatar", "avtr_a");
  await app.press(pointTab);
  expect(app.value(up)).toBe("4");
});

test("applying independent points directly targets the avatar and copying proportions excludes its points", async () => {
  const app = await open(fixture, { ...options, height: 1700 });
  await app.host.send("avatar", "avtr_a");
  await app.press("id:game-offsets-enabled");
  await app.press(pointTab);
  await app.press("id:game-offsets-avatar-points");
  await app.clear(up);
  await app.type(up, "7");
  await app.press(proportionTab);
  await app.press("id:game-offsets-torso");
  await app.press("id:game-hip-position-more");
  await app.press(apply);
  expect(writes(app.texts())[1]).toMatchObject({ avatarId: "avtr_a", avatarPoints: true, hipAnchor: 1 });
  await app.host.send("avatar", "avtr_b");
  await app.press("id:game-offsets-profiles");
  await app.press("id:game-offsets-copy-avtr_a");
  expect(preview(app.texts()).hipAnchor).toBe(1);
  expect(preview(app.texts()).points[0].up).toBe(0);
  await app.press(apply);
  await app.host.send("avatar", "avtr_a");
  await app.press(pointTab);
  expect(app.value(up)).toBe("7");
  await app.press("id:game-offsets-avatar-points");
  await app.clear(up);
  await app.type(up, "3");
  await app.press("id:game-offsets-avatar-save");
  expect(preview(app.texts()).points[0].up).toBe(3);
  await app.press("id:game-offsets-cancel");
  expect(app.value(up)).toBe("0");
});

test("copying from an inactive avatar changes the draft only and deleting it requires confirmation", async () => {
  const app = await open(fixture, { ...options, height: 1480 });
  await app.host.send("avatar", "avtr_a");
  await app.press("id:game-offsets-arm");
  await app.press("id:game-arm-more");
  await app.press("id:game-offsets-avatar-save");
  await app.host.send("avatar", "avtr_b");
  await app.press("id:game-offsets-arm");
  await app.press("id:game-offsets-profiles");
  await app.press("id:game-offsets-copy-avtr_a");
  expect(app.texts()).toContain("101%");
  expect(writes(app.texts())).toHaveLength(1);
  await app.press("id:game-offsets-avatar-save");
  expect(writes(app.texts())[1]).toMatchObject({ avatarId: "avtr_b", armPercent: 101 });
  await app.press("id:game-offsets-delete-avtr_a");
  expect(writes(app.texts())).toHaveLength(2);
  await app.press("id:game-offsets-confirm-avtr_a");
  expect(writes(app.texts())[2]).toMatchObject({ avatarId: "avtr_a", currentAvatarId: "avtr_b", removeAvatar: true });
  expect(app.shows("id:game-offsets-copy-avtr_a")).toBe(false);
  expect(app.texts()).toContain("101%");
  expect(app.texts()).toContain(NativeI18n.format("en", "game-offsets-scope-avatar", { id: "avtr_b" }));
});

test("reading VRChat modes shows saved values instead of recommendations and does not write offsets", async () => {
  const app = await open(fixture, { ...options, height: 1400 });
  expect(app.shows("id:game-offsets-reread")).toBe(false);
  await app.press("id:game-offsets-modes");
  expect(app.texts()).toContain("Avatar Measurement: Unknown");
  await app.press("id:game-offsets-reread");
  expect(app.texts()).toContain("Avatar Measurement: Arm Span");
  expect(app.texts()).toContain("FBT Spine Mode: Lock Both");
  await app.press("id:game-offsets-modes");
  await app.waitUntil(() => !app.shows("id:game-offsets-reread"));
  expect(app.shows(message("modes-conflict"))).toBe(true);
  expect(writes(app.texts())).toEqual([]);
});

test("preview distinguishes examples from live tracking and only names the selected game routes", async () => {
  const app = await open(fixture, options);
  expect(app.shows(message("example"))).toBe(true);
  expect(app.enabled("id:game-offsets-view-live")).toBe(false);
  await app.press(pointTab);
  const driver = NativeI18n.format("en", "settings-routing-output-driver");
  const connected = NativeI18n.format("en", "settings-driver-status-badge-connected");
  expect(app.texts().some((line) => line.includes(driver) && line.includes(connected))).toBe(true);
  await app.host.send("tracker");
  expect(app.accessibility("id:game-offsets-view-live")!.selected).toBe(true);
  await app.press("id:game-offsets-view-lift");
  expect(app.shows(message("example"))).toBe(true);
  await app.press("id:game-offsets-knee");
  expect(app.texts().some((line) => line.includes("VRChat OSC"))).toBe(true);
  await app.press("id:game-offsets-side-1");
  expect(app.texts().some((line) => line.includes(NativeI18n.format("en", "game-offsets-unrouted")))).toBe(true);
});

test("quick reset and mounting calibration run in place without discarding unsaved offset drafts", async () => {
  const app = await open(fixture, options);
  expect(app.enabled("id:quick-cal-full")).toBe(false);
  expect(app.enabled("id:quick-cal-mounting")).toBe(false);
  await app.host.send("tracker");
  expect(app.enabled("id:quick-cal-full")).toBe(true);
  expect(app.enabled("id:quick-cal-yaw")).toBe(true);
  expect(app.enabled("id:quick-cal-mounting")).toBe(true);

  // Create an unsaved live draft, then trigger Full Reset and Step Mounting in place.
  await app.press("id:game-offsets-enabled");
  await app.press(pointTab);
  await app.clear(up);
  await app.type(up, "2.5");
  expect(preview(app.texts()).points[0].up).toBe(2.5);
  await app.press("id:quick-cal-full");
  await app.waitFor("text:resets:Full");
  await app.press("id:quick-cal-mounting");
  await app.waitFor("text:resets:Full,MountingStep");
  // Unsaved draft and live preview remain intact.
  expect(app.value(up)).toBe("2.5");
  expect(preview(app.texts()).points[0].up).toBe(2.5);
});

test("quick calibration mounting button shows localized label and picker resolves real copy without losing drafts", async () => {
  const app = await open(fixture, options);
  await app.host.send("tracker");
  expect(app.accessibility("id:quick-cal-mounting")?.label).toBe(
    NativeI18n.format("en", "toolbar-mounting_calibration"),
  );

  // Unknown method opens the shared mounting picker with translated titles & descriptions.
  await app.host.send("mountingMethod", "unknown");
  await app.press("id:game-offsets-enabled");
  await app.press(pointTab);
  await app.clear(up);
  await app.type(up, "1.5");
  await app.press("id:quick-cal-mounting");
  await app.waitFor("id:quick-cal-pick-pose");
  expect(app.texts()).toContain(NativeI18n.format("en", "mounting_method-step"));
  expect(app.texts()).toContain(NativeI18n.format("en", "mounting_method-pose"));
  expect(app.texts()).toContain(NativeI18n.format("en", "mounting_method-pose-description"));
  expect(app.texts().some((line) => line.includes("-title") || line.includes("-desc"))).toBe(false);

  // Selecting Pose saves "pose" and runs MountingPose in place without dropping the draft.
  await app.press("id:quick-cal-pick-pose");
  await app.waitFor("text:methods:pose");
  await app.waitFor("text:resets:MountingPose");
  expect(app.value(up)).toBe("1.5");

  // Resetting to unknown and selecting Step uses the shared StepAlgorithmSelector.
  await app.host.send("mountingMethod", "unknown");
  await app.press("id:quick-cal-mounting");
  await app.waitFor("id:quick-cal-pick-step");
  await app.press("id:quick-cal-pick-step");
  await app.waitFor("id:step-choice-enhanced");
  await app.press("id:step-choice-enhanced");
  await app.waitFor("text:methods:pose,step:enhanced");
  await app.waitFor("text:resets:MountingPose,MountingStep");
  expect(app.value(up)).toBe("1.5");
});

test("router leave guard protects all exits and survives avatar remounts", async () => {
  const answers = ["cancel", "save", "discard", "cancel"];
  let promptCount = 0;
  const app = await open(fixture, {
    ...options,
    modules: {
      "nsh/base": {
        "AlertDialog.show": async () => {
          promptCount += 1;
          return { action: answers.shift() ?? null, value: null };
        },
      },
    },
  });
  // Clean state leaves immediately via router without showing a dialog.
  await app.host.send("navigate", "/");
  await app.waitFor("text:route:/");
  expect(promptCount).toBe(0);
  await app.host.send("returnToGameOffsets");
  await app.waitFor("text:route:/onboarding/body-proportions/game-offsets");

  // Dirty state + navbar navigation to "/" + Cancel stays on page and keeps the draft.
  await app.press("id:game-offsets-enabled");
  await app.press(pointTab);
  await app.clear(up);
  await app.type(up, "3");
  await app.host.send("navigate", "/");
  expect(promptCount).toBe(1);
  expect(app.texts()).toContain("route:/onboarding/body-proportions/game-offsets");
  expect(app.value(up)).toBe("3");

  // Dirty state + open proportions button + Save persists edits and navigates.
  await app.press("id:game-offsets-open-proportions");
  await app.waitFor("text:route:/onboarding/body-proportions/manual");
  expect(promptCount).toBe(2);
  expect(writes(app.texts())[1].points[0].up).toBe(3);
  expect(app.texts()).toContain("recalibration:true");

  // Return, edit again, trigger router.goBack(), Discard reverts and navigates back.
  await app.host.send("returnToGameOffsets");
  await app.waitFor("text:route:/onboarding/body-proportions/game-offsets");
  await app.press(pointTab);
  await app.clear(up);
  await app.type(up, "6");
  expect(app.value(up)).toBe("6");
  await app.host.send("goBack");
  await app.waitFor("text:route:/onboarding/body-proportions/manual");
  expect(promptCount).toBe(3);
  expect(writes(app.texts())).toHaveLength(2);

  // Switching avatarId remounts Editor without clobbering the new Editor's leave guard.
  await app.host.send("returnToGameOffsets");
  await app.waitFor("text:route:/onboarding/body-proportions/game-offsets");
  await app.host.send("avatar", "avtr_guard_test");
  await app.press(pointTab);
  await app.clear(up);
  await app.type(up, "4");
  await app.host.send("navigate", "/settings/tracking");
  expect(promptCount).toBe(4);
  expect(app.texts()).toContain("route:/onboarding/body-proportions/game-offsets");
  expect(app.value(up)).toBe("4");
});

test("unified layout places grouped controls left of preview in Settings and pins full-height preview plus action bar in workspace mode", async () => {
  const settingsApp = await open(fixture, { ...options, width: 960, height: 920 });
  const settingsControls = settingsApp.layout("id:game-offsets-controls-pane")!;
  const settingsPreview = settingsApp.layout("id:game-offsets-preview-pane")!;
  expect(settingsApp.shows("id:game-offsets-proportions-group")).toBe(true);
  expect(settingsApp.shows("id:game-offsets-points-group")).toBe(false);
  expect(settingsApp.accessibility("id:game-offsets-torso")?.selected).toBe(true);
  await settingsApp.press("id:game-torso-more");
  await settingsApp.press(pointTab);
  expect(settingsApp.accessibility(proportionTab)?.label).toBe(`${NativeI18n.format("en", "game-offsets-tab-proportions")} (1)`);
  expect(settingsApp.shows("id:game-offsets-points-group")).toBe(true);
  expect(settingsApp.shows("id:game-offsets-proportions-group")).toBe(false);
  await settingsApp.press("id:game-offsets-foot");
  await settingsApp.press(proportionTab);
  expect(settingsApp.texts()).toContain("101%");
  await settingsApp.press(pointTab);
  expect(settingsApp.accessibility("id:game-offsets-foot")?.selected).toBe(true);
  expect(settingsControls.x + settingsControls.width).toBeLessThanOrEqual(settingsPreview.x + 1);

  const wsApp = await open(fixture, { ...options, width: 1280, height: 720 });
  await wsApp.host.send("embedded", true);
  await wsApp.waitFor("id:game-offsets-workspace-split");
  const wsControls = wsApp.layout("id:game-offsets-controls-pane")!;
  const wsPreviewPane = wsApp.layout("id:game-offsets-preview-pane")!;
  const wsViewport = wsApp.layout("id:game-offsets-preview")!;
  const wsActionBar = wsApp.layout("id:game-offsets-action-bar")!;
  const wsQuickCal = wsApp.layout("id:quick-calibration-bar")!;
  expect(wsControls.x + wsControls.width).toBeLessThanOrEqual(wsPreviewPane.x + 1);
  expect(wsPreviewPane.width).toBeGreaterThanOrEqual(380);
  expect(wsViewport.height).toBeGreaterThanOrEqual(360);
  expect(wsActionBar.y + wsActionBar.height).toBeLessThanOrEqual(721);
  for (const slider of ["id:game-torso-slider", "id:game-chest-shift-slider"]) {
    const bounds = wsApp.layout(slider)!;
    expect(bounds.clipped).toBe(false);
    expect(bounds.y + bounds.height).toBeLessThanOrEqual(wsActionBar.y);
  }
  // Quick calibration lives at the top of the right preview pane in workspace mode.
  expect(wsQuickCal.x).toBeGreaterThanOrEqual(wsPreviewPane.x - 1);
  expect(wsQuickCal.y + wsQuickCal.height).toBeLessThanOrEqual(wsViewport.y + 2);

  // Compact workspace stacks preview below controls with a collapse toggle keeping quick calibration visible.
  const compactWs = await open(fixture, { ...options, width: 760, height: 820 });
  await compactWs.host.send("embedded", true);
  await compactWs.waitFor("id:game-offsets-toggle-preview-pane");
  expect(compactWs.layout("id:game-offsets-toggle-preview-pane")!.height).toBeGreaterThanOrEqual(48);
  expect(compactWs.shows("id:game-offsets-preview")).toBe(true);
  await compactWs.press("id:game-offsets-toggle-preview-pane");
  expect(compactWs.shows("id:game-offsets-preview")).toBe(false);
  expect(compactWs.shows("id:quick-calibration-bar")).toBe(true);
});

test("foot output position selector saves immediately even when game offsets are off and triggers recalibration notice", async () => {
  const app = await open(fixture, { ...options, height: 1400 });
  const instepLabel = NativeI18n.format("en", "game-offsets-foot-anchor-instep");
  const ankleLabel = NativeI18n.format("en", "game-offsets-foot-anchor-ankle");
  const classicLabel = NativeI18n.format("en", "game-offsets-foot-anchor-classic");

  expect(app.shows("id:game-offsets-foot-anchor")).toBe(true);
  expect(app.enabled("id:game-offsets-foot-anchor")).toBe(true);
  expect(app.layout("id:game-offsets-foot-anchor")!.clipped).toBe(false);
  expect(app.texts()).toContain(ankleLabel);

  await app.host.send("reject", true);
  await app.press("id:game-offsets-foot-anchor");
  await app.press(`role:option[${instepLabel}]`);
  expect(app.shows(message("failed"))).toBe(true);
  expect(app.texts()).toContain("recalibration:false");
  await app.host.send("reject", false);

  // Switch to instep while Game Offsets is OFF.
  await app.press("id:game-offsets-foot-anchor");
  await app.press(`role:option[${instepLabel}]`);
  expect(writes(app.texts())).toHaveLength(1);
  expect(writes(app.texts())[0]).toMatchObject({ epoch: 7, enabled: false, footAnchor: "instep" });
  expect(app.texts()).toContain(instepLabel);
  expect(app.shows(message("recalibrate"))).toBe(true);
  expect(app.texts()).toContain("recalibration:true");

  // Switch to classic while still OFF and verify persistence.
  await app.press("id:game-offsets-foot-anchor");
  await app.press(`role:option[${classicLabel}]`);
  expect(writes(app.texts())).toHaveLength(2);
  expect(writes(app.texts())[1]).toMatchObject({ epoch: 7, enabled: false, footAnchor: "classic" });
  expect(app.texts()).toContain(classicLabel);
  expect(app.shows(message("recalibrate"))).toBe(true);

  // Wearer-level footAnchor stays preserved across avatar-only saves and profile deletion.
  await app.host.send("avatar", "avtr_foot");
  await app.press("id:game-offsets-enabled");
  await app.press("id:game-offsets-leg");
  await app.press("id:game-leg-more");
  expect(preview(app.texts())).toMatchObject({ footAnchor: "classic", legPercent: 101 });
  await app.press("id:game-offsets-avatar-save");
  expect(writes(app.texts())[3]).toMatchObject({ avatarId: "avtr_foot", footAnchor: "classic", legPercent: 101 });
  await app.press("id:game-offsets-profiles");
  await app.press("id:game-offsets-delete-avtr_foot");
  await app.press("id:game-offsets-confirm-avtr_foot");
  expect(writes(app.texts())[4]).toMatchObject({
    avatarId: "avtr_foot", removeAvatar: true, footAnchor: "classic",
  });
});

test("non-developer mode prioritizes torso with center chest default, hides dev options, shows migration notice, and exposes 3D preview controls", async () => {
  const app = await open(fixture, { ...options, height: 1400 });
  await app.host.send("developerMode", false);
  await app.host.send("migrationNotice", true);

  // Torso is first and selected by default with Center chest reference.
  expect(app.accessibility("id:game-offsets-torso")?.selected).toBe(true);
  expect(app.layout("id:game-offsets-torso")!.x).toBeLessThan(app.layout("id:game-offsets-leg")!.x);
  expect(app.shows(message("chest-anchor-center"))).toBe(true);

  // Dev-only controls and the entire binding-points tab are hidden.
  expect(app.shows(pointTab)).toBe(false);
  expect(app.shows("id:game-shoulder-width-slider")).toBe(false);
  expect(app.shows("id:game-hip-width-slider")).toBe(false);
  expect(app.shows("id:game-offsets-hip-anchor")).toBe(false);
  expect(app.shows("id:game-hip-position-slider")).toBe(false);
  expect(app.shows("id:game-torso-slider")).toBe(true);
  expect(app.shows("id:game-offsets-chest-anchor")).toBe(true);

  // Changed-count badge next to the proportions switch stays vertically centered with the switch.
  await app.press("id:game-torso-more");
  await app.waitFor("id:game-offsets-changed-count");
  const sw = app.layout("id:game-offsets-proportions-enabled")!;
  const badge = app.layout("id:game-offsets-changed-count")!;
  expect(Math.abs((badge.y + badge.height / 2) - (sw.y + sw.height / 2))).toBeLessThanOrEqual(2);
  await app.press("id:game-offsets-cancel");

  await app.press("id:game-offsets-leg");
  expect(app.shows("id:game-leg-slider")).toBe(false);
  expect(app.shows("id:game-knee-shift-slider")).toBe(true);
  expect(app.shows("id:game-ankle-height-slider")).toBe(true);
  expect(app.shows("id:game-ankle-shift-slider")).toBe(true);

  // 3D preview exposes camera reset and render-mode toggle buttons.
  expect(app.shows("id:game-offsets-reset-camera")).toBe(true);
  expect(app.shows("id:game-offsets-render-mode")).toBe(true);
  expect(app.texts()).toContain("skeletonMesh:true");
  await app.press("id:game-offsets-render-mode");
  expect(app.texts()).toContain("skeletonMesh:false");
  await app.press("id:game-offsets-reset-camera");

  // Migration notice displays, links to Developer settings, and persists dismissal.
  expect(app.shows("id:game-offsets-dev-migration-notice")).toBe(true);
  expect(app.shows("id:game-offsets-dev-migration-open-dev")).toBe(true);
  await app.press("id:game-offsets-dev-migration-dismiss");
  expect(app.shows("id:game-offsets-dev-migration-notice")).toBe(false);
  expect(app.texts()).toContain("migrationNotice:false");

  // Re-opening notice and clicking Developer settings navigates to /settings/advanced.
  await app.host.send("migrationNotice", true);
  await app.waitFor("id:game-offsets-dev-migration-open-dev");
  await app.press("id:game-offsets-dev-migration-open-dev");
  await app.waitFor("text:route:/settings/advanced");
});
