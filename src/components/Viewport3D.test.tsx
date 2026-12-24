import { expect, open, test } from "nsh/test";
import { activeViewportAccent, applyDangoFbtTheme, DANGOFBT_THEMES, DEFAULT_THEME_ID } from "../themes/presets";
import { createViewportCamera } from "./Viewport3D";

const point = (pageX: number, pageY: number) => ({ pageX, pageY });

test("a headless preview keeps its size when the software renderer takes over", async () => {
  const app = await open("../test/fixtures/configuredApp.tsx", { width: 1280, height: 800 });
  await app.waitFor("id:checklist-toggle");
  await app.press("id:checklist-toggle");
  const target = "id:viewport-skeleton-sidebar";
  await app.waitFor(target);
  const frame = app.layout(target)!;
  expect(frame.height).toBeGreaterThan(0);
  await app.wait(500);
  expect(app.shows(`${target}-software`)).toBe(false);
  await app.waitFor(`${target}-software`, { timeout: 3000 });
  expect(app.layout(`${target}-software`)).toEqual(frame);
  await app.press("id:sidebar-toggle-preview");
  expect(app.shows(`${target}-software`)).toBe(false);
});

test("a touch at the center of the front preview selects the hip in the software view", async () => {
  const app = await open("../pages/settings/fixtures/gameOffsets.tsx", { width: 960, height: 920, platform: "linux" });
  const target = "id:game-offsets-preview";
  await app.press("id:game-offsets-knee");
  await app.waitFor(`${target}-software`);
  expect(app.accessibility("id:game-offsets-knee")!.selected).toBe(true);
  await app.touch([{ id: 1, actions: [{ type: "down", target }, { type: "up" }] }]);
  await app.waitUntil(() => app.accessibility("id:game-offsets-hip")?.selected === true);
  expect(app.shows("id:game-offsets-side-1")).toBe(false);
});

test("a pinch pans around its moving midpoint without orbiting when one finger lifts", () => {
  const camera = createViewportCamera();
  camera.start([point(50, 50)]);
  camera.move([point(60, 55)], false, true);
  camera.start([point(60, 55), point(100, 55)]);
  camera.move([point(60, 65), point(140, 65)], false, true);
  expect(camera.end([point(60, 65)], 100)).toBe(false);
  camera.move([point(10, 10)], false, true);
  expect(camera.end([], 110)).toBe(false);
  expect(camera.state().camera).toEqual({ orbitX: 10, orbitY: 5, panX: 20, panY: 10, zoom: Math.log(2) });
});

test("only a single pointer tap can select a marker", () => {
  const camera = createViewportCamera();
  const here = point(100, 50);
  camera.start([here]);
  camera.move([here], false, false);
  expect(camera.end([], 10, here)).toBe(true);
  camera.start([here]);
  camera.move([point(104, 50)], false, false);
  camera.move([here], false, false);
  expect(camera.end([], 20, here)).toBe(false);
  camera.start([here], true);
  expect(camera.end([], 30, here)).toBe(false);
  camera.start([here]);
  camera.pinch(0.2);
  expect(camera.end([], 40, here)).toBe(false);
  camera.start([here]);
  camera.cancel();
  expect(camera.end([], 50, here)).toBe(false);
  camera.start([here]);
  expect(camera.end([], 60, point(115, 50))).toBe(false);
  camera.start([here]);
  camera.move([point(101, 51)], false, true);
  expect(camera.end([], 70, point(101, 51))).toBe(true);
});

test("mouse pan and wheel zoom accumulate until a deliberate double tap", () => {
  const camera = createViewportCamera(2);
  camera.start([point(4, 5)]);
  camera.move([point(16, 7)], true, false);
  expect(camera.end([], 50)).toBe(false);
  camera.mouseMove({ pagePosition: { x: 16, y: 7 }, pressedButton: null });
  camera.mouseMove({ pagePosition: { x: 10, y: 2 }, pressedButton: "middle" });
  camera.wheel(-1, true);
  camera.wheel(50, false);
  camera.pinch(0.25);
  camera.start([point(10, 20)]);
  camera.end([], 100);
  expect(camera.state().camera).toEqual({
    orbitX: 0, orbitY: 0, panX: 6, panY: -3, zoom: Math.log1p(0.25) - Math.log(0.95) / 2,
  });
  camera.start([point(12, 20)]);
  expect(camera.end([], 300)).toBe(false);
  expect(camera.state()).toEqual({
    resetCamera: 3, camera: { orbitX: 0, orbitY: 0, panX: 0, panY: 0, zoom: 0 },
  });
});

test("applyDangoFbtTheme updates activeViewportAccent for 3D skeleton joints", () => {
  applyDangoFbtTheme("sakura-dark");
  expect(activeViewportAccent()).toBe(DANGOFBT_THEMES["sakura-dark"].colors.primary);
  applyDangoFbtTheme("matcha-light");
  expect(activeViewportAccent()).toBe(DANGOFBT_THEMES["matcha-light"].colors.primary);
  applyDangoFbtTheme(DEFAULT_THEME_ID);
  expect(activeViewportAccent()).toBe(DANGOFBT_THEMES[DEFAULT_THEME_ID].colors.primary);
});
