import { expect, open, test } from "nsh/test";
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

test("a pinch pans around its moving midpoint without orbiting when one finger lifts", () => {
  const camera = createViewportCamera();
  camera.start([point(50, 50)]);
  camera.move([point(60, 55)], false, true);
  camera.start([point(60, 55), point(100, 55)]);
  camera.move([point(60, 65), point(140, 65)], false, true);
  camera.end([point(60, 65)], 100);
  camera.move([point(10, 10)], false, true);
  camera.end([], 110);
  expect(camera.state().camera).toEqual({ orbitX: 10, orbitY: 5, panX: 20, panY: 10, zoom: Math.log(2) });
});

test("mouse pan and wheel zoom accumulate until a deliberate double tap", () => {
  const camera = createViewportCamera(2);
  camera.start([point(4, 5)]);
  camera.move([point(16, 7)], true, false);
  camera.end([], 50);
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
  camera.end([], 300);
  expect(camera.state()).toEqual({
    resetCamera: 3, camera: { orbitX: 0, orbitY: 0, panX: 0, panY: 0, zoom: 0 },
  });
});
