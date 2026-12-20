import { expect, open, test } from "nsh/test";
import { NativeI18n } from "dangofbt-native";

const fixture = "./fixtures/gameOffsets.tsx";
const options = { width: 960, height: 920, platform: "linux" as const };
const writes = (texts: readonly string[]) =>
  texts.filter((line) => line.startsWith('{"epoch":')).map((line) => JSON.parse(line));
const preview = (texts: readonly string[]) =>
  JSON.parse(texts.find((line) => line.startsWith("preview:"))!.slice("preview:".length));
const message = (id: string) => `text:${NativeI18n.format("en", `game-offsets-${id}`)}`;
const up = "id:game-offsets-up";
const forward = "id:game-offsets-forward";
const apply = "id:game-offsets-apply";
const reset = "id:game-offsets-reset";
const proportions = "id:game-offsets-proportions-enabled";
const points = "id:game-offsets-points-enabled";
const initial = { enabled: true, armPercent: 100, elbowShiftCm: 0, kneeShiftCm: 0, proportionsEnabled: true, pointsEnabled: true };

test("relinking asymmetric knees copies only the next edited axis and bypass uses saved points", async () => {
  const app = await open(fixture, options);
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
  await app.press("id:game-offsets-foot");
  const thumb = `label:${NativeI18n.format("en", "game-offsets-up")}`;
  await app.drag(thumb, { x: app.layout("id:game-offsets-up-slider")!.width, y: 0 });
  expect(preview(app.texts()).points.slice(1, 3)).toEqual([{ up: 10, forward: 0 }, { up: 10, forward: 0 }]);
  expect(app.value(up)).toBe("10");
  await app.press("id:game-offsets-side-1");
  expect(app.value(up)).toBe("10");
  await app.press("id:game-offsets-link");
  await app.press(reset);
  expect(app.value(up)).toBe("0");
  await app.press("id:game-offsets-side-0");
  expect(app.value(up)).toBe("10");
  expect(preview(app.texts()).points.slice(1, 3)).toEqual([{ up: 10, forward: 0 }, { up: 0, forward: 0 }]);
  expect(writes(app.texts())).toHaveLength(1);
  await app.press("id:game-offsets-enabled");
  expect(preview(app.texts())).toBeNull();
  expect(writes(app.texts())[1].points.slice(1, 3)).toEqual([{ up: 0, forward: 0 }, { up: 0, forward: 0 }]);
});

test("leaving the editor restores saved output even if the old view stays mounted", async () => {
  const app = await open(fixture, options);
  await app.press("id:game-offsets-enabled");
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

test("invalid input and rejection preserve edits but switching profiles discards them", async () => {
  const app = await open(fixture, options);
  await app.clear(forward);
  await app.type(forward, "10.1");
  expect(app.shows(message("invalid"))).toBe(true);
  expect(app.enabled(apply)).toBe(false);
  await app.clear(forward);
  await app.type(forward, "-2,75");
  await app.host.send("reject", true);
  await app.press(apply);
  expect(app.shows(message("failed"))).toBe(true);
  expect(app.value(forward)).toBe("-2,75");
  expect(app.enabled(apply)).toBe(true);
  await app.host.send("profile");
  expect(app.enabled(apply)).toBe(false);
  expect(app.shows(message("failed"))).toBe(false);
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
  await app.press("id:game-offsets-elbow");
  await app.clear(up);
  await app.type(up, "2");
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
  await app.clear(up);
  await app.type(up, "1.5");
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
  await app.press(points);
  await app.press(proportions);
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
  await app.press("id:game-offsets-leg");
  await app.press("id:game-knee-shift-more");
  await app.press(apply);
  expect(writes(app.texts())[1]).toMatchObject({ proportionsEnabled: false, kneeShiftCm: 0.1 });
  expect(app.shows(message("recalibrate"))).toBe(false);
  await app.press(proportions);
  expect(preview(app.texts())).toMatchObject({ proportionsEnabled: true, kneeShiftCm: 0.1 });
  await app.press(apply);
  expect(app.shows(message("recalibrate"))).toBe(true);
});

test("joint sliders stop at the shift limits in a narrow editor", async () => {
  const app = await open(fixture, { ...options, width: 360, height: 1400 });
  await app.press("id:game-offsets-enabled");
  await app.press("id:game-offsets-arm");
  const elbow = `label:${NativeI18n.format("en", "game-offsets-elbow-shift")}`;
  await app.drag(elbow, { x: app.layout("id:game-elbow-shift-slider")!.width, y: 0 });
  expect(preview(app.texts()).elbowShiftCm).toBe(5);
  expect(app.enabled("id:game-elbow-shift-more")).toBe(false);
  await app.press("id:game-offsets-leg");
  const knee = `label:${NativeI18n.format("en", "game-offsets-knee-shift")}`;
  await app.drag(knee, { x: -app.layout("id:game-knee-shift-slider")!.width, y: 0 });
  expect(preview(app.texts())).toMatchObject({ elbowShiftCm: 5, kneeShiftCm: -5 });
  expect(app.enabled("id:game-knee-shift-less")).toBe(false);
  await app.press("id:game-knee-shift-more");
  expect(preview(app.texts()).kneeShiftCm).toBe(-4.9);
});

test("preview distinguishes examples from live tracking and only names the selected game routes", async () => {
  const app = await open(fixture, options);
  expect(app.shows(message("example"))).toBe(true);
  expect(app.enabled("id:game-offsets-view-live")).toBe(false);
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
