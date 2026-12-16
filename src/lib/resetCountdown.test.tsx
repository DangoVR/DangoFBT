import { expect, open, test } from "nsh/test";

test("HomePage full reset and mounting buttons display countdown and cancel on second press", async () => {
  const app = await open("./resetCountdown.harness.tsx", { width: 1280, height: 800, platform: "linux" });
  await app.waitFor("id:reset-full");

  await app.press("id:reset-full");
  await app.waitFor("3s");
  expect(app.shows("text:resets:0")).toBe(true);

  // Pressing the same button again cancels the countdown without dispatching a reset.
  await app.press("id:reset-full");
  await app.waitFor("reset-full");
  expect(app.shows("text:resets:0")).toBe(true);

  // Mounting pose button also switches to show its countdown.
  await app.press("id:reset-mounting");
  await app.waitFor("2s");
  await app.press("id:reset-mounting");
  await app.waitFor("toolbar-mounting_calibration-default");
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
