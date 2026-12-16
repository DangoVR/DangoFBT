import { expect, open, test } from "nsh/test";
import { NativeI18n } from "dangofbt-native";

const fixture = "../../test/fixtures/poseMounting.tsx";

test("Both the skier and separate heel raise wait three seconds before applying", async () => {
  const app = await open(fixture, {
    width: 900, height: 800, platform: "linux", reducedMotion: true, host: {}, clock: {},
  });
  for (const [target, result] of [["body", "body"], ["feet", "LeftFoot,RightFoot"]]) {
    await app.press(`id:pose-${target}`);
    await app.press("id:start-pose-mounting");
    expect(app.shows("id:start-pose-mounting-countdown")).toBe(true);
    await app.clock!.runFor(2_950);
    expect(app.shows(`text:${result}`)).toBe(false);
    await app.clock!.runFor(100);
    await app.waitFor(`text:${result}`);
  }
});

test("Pose mounting waits for a confirmed full reset and stops when readiness expires", async () => {
  const app = await open(fixture, { width: 900, height: 800, platform: "linux", reducedMotion: true, host: {} });
  await app.host.send("settings", { mountingAvailability: "NeedsFullReset", fullResetDelayMs: 0 });
  await app.waitFor("id:motion-guide-keyframes-Stand");
  expect(app.enabled("id:start-pose-mounting")).toBe(false);
  await app.press("id:mounting-prep-full-reset");
  await app.waitFor("text:Full");
  expect(app.enabled("id:start-pose-mounting")).toBe(false);
  await app.host.send("settings", { mountingAvailability: "Available" });
  await app.waitFor("id:motion-guide-keyframes-PoseDown");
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
  await app.host.send("arm", { assignedBone: "LeftUpperArm" });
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

test("Choice preview and skier describe the same pose as arm trackers come online", async () => {
  const app = await open(fixture, { width: 1000, height: 900, platform: "linux", reducedMotion: true, host: {} });
  const instruction = (arms: string) => NativeI18n.format("zh-Hans", "onboarding-automatic_mounting-mounting_reset-step-0", { arms, feet: "tiptoe" });
  await app.host.send("choose", true);
  await app.host.send("settings", { armsPose: "Side", mountingFeet: true });
  await app.waitFor(`text:${instruction("tpose_down")}`);
  expect(app.accessibility("id:mounting-preview-pose")?.name).toBe(instruction("tpose_down"));
  await app.host.send("arm", { assignedBone: "RightShoulder" });
  await app.waitFor(`text:${instruction("tpose_up")}`);
  expect(app.accessibility("id:mounting-preview-pose")?.name).toBe(instruction("tpose_up"));
  await app.host.send("arm", { assignedBone: "RightShoulder", status: { kind: "Disconnected" } });
  await app.waitFor(`text:${instruction("tpose_down")}`);
  await app.press("id:mounting-choose-pose");
  await app.waitFor("id:motion-guide-keyframes-PoseDownTiptoe");
  expect(app.accessibility("id:motion-guide-keyframes-PoseDownTiptoe")?.name).toBe(instruction("tpose_down"));
  expect(app.shows("id:guide-view-feet")).toBe(true);
  await app.host.send("settings", { armsPose: "Forward", mountingFeet: true });
  await app.host.send("arm", { assignedBone: "RightLowerArm" });
  await app.waitFor("id:motion-guide-keyframes-PoseForwardTiptoe");
  expect(app.accessibility("id:motion-guide-keyframes-PoseForwardTiptoe")?.name).toBe(instruction("forward"));
});

test("Only a usable physical arm sensor changes the skier and interrupts a countdown", async () => {
  const app = await open(fixture, { width: 900, height: 800, platform: "linux", reducedMotion: true, host: {}, clock: {} });
  await app.host.send("settings", { armsPose: "Forward" });
  await app.waitFor("id:motion-guide-keyframes-PoseDown");
  await app.press("id:start-pose-mounting");
  for (const row of [
    { identity: { kind: "Persistent", hardwareId: { kind: "Driver", hardwareId: "left-controller" } } },
    { identity: { kind: "Ephemeral", origin: "VrChatOsc", name: "hand" } },
    { identity: { kind: "Ephemeral", origin: "Vmc", name: "hand" } },
    { positionM: [0, 1, 0] }, { assignedBone: null }, { mountingFixed: true }, { fallbackActive: true },
    { status: { kind: "Active", status: "Sleeping" } }, { status: { kind: "Active", status: "TimedOut" } },
  ]) {
    await app.host.send("arm", row);
    await app.clock!.runFor(100);
    expect(app.shows("id:motion-guide-keyframes-PoseDown")).toBe(true);
    expect(app.shows("id:start-pose-mounting-countdown")).toBe(true);
  }
  await app.host.send("arm", { assignedBone: "LeftHand" });
  await app.waitFor("id:motion-guide-keyframes-PoseForward");
  expect(app.shows("id:start-pose-mounting-countdown")).toBe(false);
  await app.press("id:start-pose-mounting");
  await app.host.send("arm", { tps: 61 });
  await app.clock!.runFor(100);
  expect(app.shows("id:start-pose-mounting-countdown")).toBe(true);
  await app.host.send("arm", { status: { kind: "Disconnected" } });
  await app.waitFor("id:motion-guide-keyframes-PoseDown");
  expect(app.shows("id:start-pose-mounting-countdown")).toBe(false);
});

test("Separate heel raise resets only feet and changing the target cancels a pending reset", async () => {
  const app = await open(fixture, { width: 800, height: 800, platform: "linux", host: {}, clock: {} });
  await app.waitFor("id:motion-guide-playback-PoseDown");
  await app.press("id:pose-feet");
  await app.waitFor("id:motion-guide-playback-PoseFeet");
  const detail = app.layout("id:guide-view-feet")!;
  expect(detail.width).toBeGreaterThanOrEqual(detail.height);
  expect(detail.clipped).toBe(false);
  await app.press("id:start-pose-mounting");
  await app.waitFor("id:motion-guide-keyframes-PoseFeet");
  await app.host.send("arm", { assignedBone: "LeftHand" });
  await app.clock!.runFor(100);
  expect(app.shows("id:start-pose-mounting-countdown")).toBe(true);
  await app.host.send("arm", { assignedBone: null });
  await app.host.send("settings", { mountingFeet: true, countdownMs: 0 });
  await app.waitFor("id:motion-guide-playback-PoseDownTiptoe");
  expect(app.shows("id:start-pose-mounting-countdown")).toBe(false);
  expect(app.shows("id:reset-target")).toBe(false);
  await app.press("id:start-pose-mounting");
  await app.waitFor("text:body");
  await app.host.send("settings", { countdownMs: 150 });
  await app.press("id:pose-feet");
  await app.press("id:start-pose-mounting");
  await app.clock!.runFor(150);
  await app.waitFor("text:LeftFoot,RightFoot");
  await app.host.send("unassign", true);
  await app.waitFor("id:motion-guide-playback-PoseDown");
  expect(app.shows("id:pose-feet")).toBe(false);
});
