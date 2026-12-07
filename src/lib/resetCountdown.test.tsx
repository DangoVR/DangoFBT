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
