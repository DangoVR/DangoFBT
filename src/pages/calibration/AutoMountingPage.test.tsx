import { expect, open, test } from "nsh/test";

const fixture = "../../test/fixtures/poseMounting.tsx";

test("The skier follows the configured arms and heels and holds still during mounting", async () => {
  const app = await open(fixture, { width: 900, height: 800, platform: "linux", reducedMotion: true, host: {} });
  await app.waitFor("id:motion-guide-keyframes-PoseBack");
  const example = app.layout("id:step-motion-guide")!;
  const live = app.layout("id:pose-live")!;
  expect(example.x + example.width).toBeLessThanOrEqual(live.x);
  expect(example.clipped).toBe(false);
  for (const armsPose of ["Back", "Forward", "Side"]) {
    for (const mountingFeet of [false, true]) {
      await app.host.send("settings", { armsPose, mountingFeet });
      await app.waitFor(`id:motion-guide-keyframes-Pose${armsPose}${mountingFeet ? "Tiptoe" : ""}`);
      expect(app.shows("id:pose-feet")).toBe(!mountingFeet);
    }
  }
  await app.press("id:replay-motion-guide-PoseSideTiptoe");
  await app.waitFor("id:motion-guide-playback-PoseSideTiptoe");
  await app.press("id:start-pose-mounting");
  await app.waitFor("id:motion-guide-keyframes-PoseSideTiptoe");
  await app.press("id:start-pose-mounting-countdown");
  await app.press("id:mounting-prep-full-reset");
  await app.waitFor("id:motion-guide-keyframes-Stand");
  await app.press("id:mounting-prep-full-reset");
  await app.waitFor("id:motion-guide-keyframes-PoseSideTiptoe");
  expect(app.shows("id:reset-target")).toBe(false);
});

test("Separate heel raise resets only feet and changing the target cancels a pending reset", async () => {
  const app = await open(fixture, { width: 800, height: 800, platform: "linux", host: {} });
  await app.waitFor("id:motion-guide-playback-PoseBack");
  await app.press("id:pose-feet");
  await app.waitFor("id:motion-guide-playback-PoseFeet");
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
