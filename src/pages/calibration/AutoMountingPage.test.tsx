import { expect, open, test } from "nsh/test";

const fixture = "../../test/fixtures/poseMounting.tsx";

test("Pose mounting waits for a confirmed full reset and stops when readiness expires", async () => {
  const app = await open(fixture, { width: 900, height: 800, platform: "linux", reducedMotion: true, host: {} });
  await app.host.send("settings", { mountingAvailability: "NeedsFullReset", fullResetDelayMs: 0 });
  await app.waitFor("id:motion-guide-keyframes-Stand");
  expect(app.enabled("id:start-pose-mounting")).toBe(false);
  await app.press("id:mounting-prep-full-reset");
  await app.waitFor("text:Full");
  expect(app.enabled("id:start-pose-mounting")).toBe(false);
  await app.host.send("settings", { mountingAvailability: "Available" });
  await app.waitFor("id:motion-guide-keyframes-PoseBack");
  expect(app.enabled("id:mounting-prep-full-reset")).toBe(true);
  await app.press("id:start-pose-mounting");
  await app.waitFor("id:start-pose-mounting-countdown");
  await app.host.send("settings", { mountingAvailability: "NeedsFullReset" });
  await app.waitFor("id:motion-guide-keyframes-Stand");
  expect(app.shows("id:start-pose-mounting-countdown")).toBe(false);
  expect(app.enabled("id:start-pose-mounting")).toBe(false);
  await app.host.send("settings", { mountingAvailability: "NoTrackers" });
  expect(app.shows("id:mounting-prep-full-reset")).toBe(false);
});

test("The skier follows the configured arms and heels and holds still during mounting", async () => {
  const app = await open(fixture, { width: 900, height: 800, platform: "linux", reducedMotion: true, host: {} });
  await app.waitFor("id:motion-guide-keyframes-PoseBack");
  const front = app.layout("id:guide-view-front")!;
  const side = app.layout("id:guide-view-side")!;
  const live = app.layout("id:pose-live")!;
  expect(front.x + front.width).toBeLessThanOrEqual(side.x);
  expect(side.x + side.width).toBeLessThanOrEqual(live.x);
  expect(front.width / front.height).toBeGreaterThanOrEqual(1.1);
  expect(side.clipped).toBe(false);
  for (const armsPose of ["Back", "Forward", "Side"]) {
    for (const mountingFeet of [false, true]) {
      await app.host.send("settings", { armsPose, mountingFeet });
      await app.waitFor(`id:motion-guide-keyframes-Pose${armsPose}${mountingFeet ? "Tiptoe" : ""}`);
      expect(app.shows("id:pose-feet")).toBe(!mountingFeet);
      expect(app.shows("id:guide-view-feet")).toBe(mountingFeet);
    }
  }
  await app.press("id:replay-motion-guide-PoseSideTiptoe");
  await app.waitFor("id:motion-guide-playback-PoseSideTiptoe");
  await app.press("id:start-pose-mounting");
  await app.waitFor("id:motion-guide-keyframes-PoseSideTiptoe");
  await app.press("id:start-pose-mounting-countdown");
  await app.press("id:mounting-prep-full-reset");
  await app.waitFor("id:motion-guide-keyframes-Stand");
  expect(app.shows("id:guide-view-feet")).toBe(false);
  await app.press("id:mounting-prep-full-reset");
  await app.waitFor("id:motion-guide-keyframes-PoseSideTiptoe");
  expect(app.shows("id:reset-target")).toBe(false);
});

test("Separate heel raise resets only feet and changing the target cancels a pending reset", async () => {
  const app = await open(fixture, { width: 800, height: 800, platform: "linux", host: {} });
  await app.waitFor("id:motion-guide-playback-PoseBack");
  await app.press("id:pose-feet");
  await app.waitFor("id:motion-guide-playback-PoseFeet");
  const detail = app.layout("id:guide-view-feet")!;
  expect(detail.width).toBeGreaterThanOrEqual(detail.height);
  expect(detail.clipped).toBe(false);
  await app.press("id:start-pose-mounting");
  await app.waitFor("id:motion-guide-keyframes-PoseFeet");
  await app.host.send("settings", { mountingFeet: true, countdownMs: 0 });
  await app.waitFor("id:motion-guide-playback-PoseBackTiptoe");
  expect(app.shows("id:start-pose-mounting-countdown")).toBe(false);
  expect(app.shows("id:reset-target")).toBe(false);
  await app.press("id:start-pose-mounting");
  await app.waitFor("text:body");
  await app.host.send("settings", { countdownMs: 150 });
  await app.press("id:pose-feet");
  await app.press("id:start-pose-mounting");
  await app.waitFor("text:LeftFoot,RightFoot");
  await app.host.send("unassign", true);
  await app.waitFor("id:motion-guide-playback-PoseBack");
  expect(app.shows("id:pose-feet")).toBe(false);
});
