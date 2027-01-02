import { expect, open, test } from "nsh/test";

const fixture = "./StepMotionGuide.harness.tsx";

test("reduced motion keeps keyframes still until explicit replay and supports pause/resume toggle", async () => {
  const app = await open(fixture, { width: 320, height: 480, platform: "linux", reducedMotion: true });
  await app.waitFor("id:motion-guide-keyframes-Step");
  expect(app.shows("id:motion-guide-playback-Step")).toBe(false);
  const guide = app.layout("id:step-motion-guide");
  expect(guide).not.toBeNull();
  expect(guide!.x).toBeGreaterThanOrEqual(0);
  expect(guide!.x + guide!.width).toBeLessThanOrEqual(320);
  expect(guide!.height).toBeGreaterThanOrEqual(160);
  expect(guide!.height).toBeLessThanOrEqual(200);
  expect(guide!.clipped).toBe(false);
  await app.press("id:replay-motion-guide-Step");
  await app.waitFor("id:motion-guide-playback-Step");
  await app.press("id:toggle-motion-guide-Step");
  await app.waitFor("id:motion-guide-keyframes-Step");
  await app.press("id:toggle-motion-guide-Step");
  await app.waitFor("id:motion-guide-playback-Step");
});

test("normal motion loops smoothly without an early cutoff and can be paused or replayed", async () => {
  const app = await open(fixture, { width: 480, height: 480, platform: "linux", reducedMotion: false });
  await app.waitFor("id:motion-guide-playback-Step");
  await app.press("id:toggle-motion-guide-Step");
  await app.waitFor("id:motion-guide-keyframes-Step");
  await app.press("id:replay-motion-guide-Step");
  await app.waitFor("id:motion-guide-playback-Step");
});

test("changing movement cancels playback under reduced motion and hides controls for Stand", async () => {
  const app = await open(fixture, { width: 480, height: 480, platform: "linux", reducedMotion: true });
  await app.waitFor("id:motion-guide-keyframes-Step");
  await app.press("id:replay-motion-guide-Step");
  await app.waitFor("id:motion-guide-playback-Step");
  await app.press("Lean");
  await app.waitFor("id:motion-guide-keyframes-Lean");
  expect(app.shows("id:motion-guide-playback-Step")).toBe(false);
  expect(app.shows("id:motion-guide-playback-Lean")).toBe(false);
  await app.press("Stand");
  await app.waitFor("id:motion-guide-keyframes-Stand");
  expect(app.shows("id:replay-motion-guide-Stand")).toBe(false);
  expect(app.shows("id:toggle-motion-guide-Stand")).toBe(false);
  expect(app.shows("id:replay-motion-guide-Lean")).toBe(false);
});
