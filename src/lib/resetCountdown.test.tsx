import { expect, open, test } from "nsh/test";

test("HomePage full reset and mounting buttons display countdown, live pose cue, and mode badge", async () => {
  const app = await open("./resetCountdown.harness.tsx", { width: 1280, height: 800, platform: "linux" });
  await app.waitFor("id:reset-full");
  expect(app.shows("id:reset-mounting-mode-badge")).toBe(true);
  expect(app.shows("text:toolbar-mounting-mode-pose")).toBe(true);
  expect(app.shows("id:home-reset-pose-cue")).toBe(false);

  await app.press("id:reset-full");
  await app.waitFor("3s");
  expect(app.shows("id:home-reset-pose-cue")).toBe(true);
  expect(app.shows("text:home-reset-cue-full")).toBe(true);
  expect(app.shows("text:resets:0")).toBe(true);

  // Pressing the same button again cancels the countdown without dispatching a reset.
  await app.press("id:reset-full");
  await app.waitFor("reset-full");
  expect(app.shows("id:home-reset-pose-cue")).toBe(false);
  expect(app.shows("text:resets:0")).toBe(true);

  // Mounting pose button also switches to show its countdown and pose cue.
  await app.press("id:reset-mounting");
  await app.waitFor("2s");
  expect(app.shows("id:home-reset-pose-cue")).toBe(true);
  expect(app.shows("text:home-reset-cue-mounting-pose")).toBe(true);
  await app.press("id:reset-mounting");
  await app.waitFor("toolbar-mounting_calibration-default");
  expect(app.shows("id:home-reset-pose-cue")).toBe(false);
  expect(app.shows("text:resets:0")).toBe(true);
});

test("A zero tracker tap delay cannot skip the VR pose countdown", async () => {
  const app = await open("../test/fixtures/configuredApp.tsx", {
    width: 480, height: 920, platform: "linux", reducedMotion: true, clock: {},
    host: { params: { zeroMountingTapDelay: true } },
  });
  await app.press("id:nav-/vr-mode");
  await app.waitFor("id:vr-mode-page");
  await app.press("id:reset-mounting");
  expect(app.shows("id:reset-mounting >> text:3s")).toBe(true);
  await app.clock!.runFor(2_500);
  expect(app.shows("id:reset-mounting >> text:1s")).toBe(true);
  await app.press("id:reset-mounting");
  expect(app.enabled("id:reset-full")).toBe(true);
});

test("The foot reset in the checklist also waits and can be cancelled", async () => {
  const app = await open("../test/fixtures/sidebarAutoCollapse.tsx", {
    width: 1280, height: 800, platform: "linux", reducedMotion: true, host: {}, clock: {},
  });
  await app.host.send("checklistBits", 1 << 7);
  const button = "id:checklist-fix-9";
  await app.waitFor(button);
  await app.press(button);
  expect(app.shows(`${button} >> text:3s`)).toBe(true);
  await app.press(button);
  expect(app.shows(`${button} >> text:reset-mounting-feet`)).toBe(true);
});

test("BodyProportionsManualPage full reset delays execution and displays countdown on button", async () => {
  const app = await open("./resetCountdown.harness.tsx", { width: 1280, height: 800, platform: "linux" });
  await app.waitFor("id:tab-manual");
  await app.press("id:tab-manual");
  await app.waitFor("id:manual-full-reset");

  await app.press("id:manual-full-reset");
  await app.waitFor("2s");
  expect(app.shows("text:resets:0")).toBe(true);

  await app.press("id:manual-full-reset");
  await app.waitFor("reset-full");
  expect(app.shows("text:resets:0")).toBe(true);
});

test("createResetCountdown keeps 1s audio cadence, skips crowded fractional ticks, and clears audio on cancel or unmount", async () => {
  const app = await open("./resetCountdown.harness.tsx", {
    width: 1280, height: 800, platform: "linux", reducedMotion: true, clock: {},
  });
  await app.waitFor("id:tab-cadence");
  await app.press("id:tab-cadence");
  await app.waitFor("id:cadence-3000");

  // 3_000 ms countdown emits init@0, tick(1)@1000, tick(2)@2000, done@3000.
  await app.press("id:cadence-3000");
  expect(app.shows("text:sec:3")).toBe(true);
  expect(app.shows("text:log:init:full@0")).toBe(true);
  await app.clock!.runFor(999);
  expect(app.shows("text:log:init:full@0")).toBe(true);
  await app.clock!.runFor(1);
  expect(app.shows("text:sec:2")).toBe(true);
  expect(app.shows("text:log:init:full@0,tick:full:1@1000")).toBe(true);
  await app.clock!.runFor(1_000);
  expect(app.shows("text:sec:1")).toBe(true);
  expect(app.shows("text:log:init:full@0,tick:full:1@1000,tick:full:2@2000")).toBe(true);
  await app.clock!.runFor(1_000);
  expect(app.shows("text:sec:none")).toBe(true);
  expect(app.shows("text:log:init:full@0,tick:full:1@1000,tick:full:2@2000,done:full@3000")).toBe(true);

  // Fractional 1_400 ms countdown must not fire a premature tick at 400ms or crowded tick at 1000ms.
  await app.press("id:cadence-1400");
  expect(app.shows("text:sec:2")).toBe(true);
  expect(app.shows("text:log:init:full@0")).toBe(true);
  await app.clock!.runFor(400);
  expect(app.shows("text:sec:1")).toBe(true);
  expect(app.shows("text:log:init:full@0")).toBe(true);
  await app.clock!.runFor(600);
  expect(app.shows("text:log:init:full@0")).toBe(true);
  await app.clock!.runFor(400);
  expect(app.shows("text:sec:none")).toBe(true);
  expect(app.shows("text:log:init:full@0,done:fractional@1400")).toBe(true);

  // Fractional 2_500 ms countdown fires ticks at 1000ms and 2000ms (>= 500ms before end).
  await app.press("id:cadence-2500");
  expect(app.shows("text:sec:3")).toBe(true);
  await app.clock!.runFor(500);
  expect(app.shows("text:sec:2")).toBe(true);
  expect(app.shows("text:log:init:yaw@0")).toBe(true);
  await app.clock!.runFor(500);
  expect(app.shows("text:log:init:yaw@0,tick:yaw:1@1000")).toBe(true);
  await app.clock!.runFor(1_000);
  expect(app.shows("text:log:init:yaw@0,tick:yaw:1@1000,tick:yaw:2@2000")).toBe(true);
  await app.clock!.runFor(500);
  expect(app.shows("text:sec:none")).toBe(true);
  expect(app.shows("text:log:init:yaw@0,tick:yaw:1@1000,tick:yaw:2@2000,done:yaw@2500")).toBe(true);

  // Cancelling mid-way clears the scheduled audioTimer so no stray tick or completion fires.
  await app.press("id:cadence-3000");
  await app.clock!.runFor(500);
  await app.press("id:cadence-cancel");
  expect(app.shows("text:sec:none")).toBe(true);
  await app.clock!.runFor(3_000);
  expect(app.shows("text:log:init:full@0")).toBe(true);

  // Unmounting mid-way also clears the scheduled audioTimer.
  await app.press("id:cadence-3000");
  await app.clock!.runFor(500);
  await app.press("id:cadence-unmount");
  await app.clock!.runFor(3_000);
  expect(app.shows("text:log:init:full@0")).toBe(true);
});

test("HomePage Yaw Reset defaults to 2s and plays yawInit at 0s, yawClick1 at 1s, and yawEnd at 2s", async () => {
  const app = await open("./resetCountdown.harness.tsx", {
    width: 1280, height: 800, platform: "linux", reducedMotion: true, clock: {},
  });
  await app.waitFor("id:reset-yaw");
  // Flush audio preload promises so all built-in cues play synchronously on cue.
  await app.clock!.runFor(10);
  await app.press("id:clear-home-audio");

  await app.press("id:reset-yaw");
  expect(app.shows("id:reset-yaw >> text:2s")).toBe(true);
  expect(app.shows("text:audio:yawInit@0")).toBe(true);
  await app.clock!.runFor(1_000);
  expect(app.shows("id:reset-yaw >> text:1s")).toBe(true);
  expect(app.shows("text:audio:yawInit@0,yawClick1@1000")).toBe(true);
  await app.clock!.runFor(1_000);
  expect(app.shows("text:resets:1")).toBe(true);
  expect(app.shows("text:audio:yawInit@0,yawClick1@1000,yawEnd@2000")).toBe(true);
});

test("On-screen Full Reset runs 3s and Yaw Reset runs 2s regardless of tracker tap delays", async () => {
  const app = await open("../test/fixtures/configuredApp.tsx", {
    width: 480, height: 920, platform: "linux", reducedMotion: true, clock: {},
  });
  await app.press("id:nav-/vr-mode");
  await app.waitFor("id:vr-mode-page");

  // Full Reset ignores default fullResetDelaySeconds (1.4s) and runs a full 3s countdown (3s -> 2s -> 1s).
  await app.press("id:reset-full");
  expect(app.shows("id:reset-full >> text:3s")).toBe(true);
  await app.clock!.runFor(1_000);
  expect(app.shows("id:reset-full >> text:2s")).toBe(true);
  await app.clock!.runFor(1_000);
  expect(app.shows("id:reset-full >> text:1s")).toBe(true);
  await app.press("id:reset-full");
  expect(app.enabled("id:reset-yaw")).toBe(true);

  await app.press("id:reset-yaw");
  expect(app.shows("id:reset-yaw >> text:2s")).toBe(true);
  await app.clock!.runFor(1_000);
  expect(app.shows("id:reset-yaw >> text:1s")).toBe(true);
  await app.clock!.runFor(1_000);
  expect(app.shows("id:reset-yaw >> text:1s")).toBe(false);
});
