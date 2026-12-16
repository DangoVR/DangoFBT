import { expect, open, test } from "nsh/test";

test("Knee and shin buttons move two degrees without rounding an existing half degree", async () => {
  const app = await open("./fixtures/resets.tsx", { width: 1100, height: 900, platform: "linux", host: {} });
  await app.host.send("tracking", true);
  await app.waitFor("label:Knee separation angle +");
  await app.press("label:Knee separation angle +");
  await app.waitFor("text:+2°");
  await app.press("label:Knee separation angle -");
  await app.press("label:Knee separation angle -");
  await app.waitFor("text:-2°");
  await app.scroll("id:tracking-fields", 2200);
  await app.press("label:Left lower leg (standing) +");
  await app.waitFor("text:-1.5°");
});

test("Pose mounting keeps a saved 15° foot angle until reset to 0°", async () => {
  const app = await open("./fixtures/resets.tsx", { width: 1280, height: 1200, platform: "windows" });
  const reset = "label:Pose mounting foot outward angle: Reset to default";
  await app.waitFor("text:15°");
  await app.press(reset);
  await app.waitFor("text:0°");
  expect(app.enabled(reset)).toBe(false);
  expect(app.enabled("label:Pose mounting foot outward angle -")).toBe(false);
});

test("Step mounting keeps a saved Quick choice, warns about accuracy and resets to Guided", async () => {
  const app = await open("./fixtures/resets.tsx", { width: 1100, height: 900, platform: "windows" });
  const quick = "id:step-mounting-quick";
  const guided = "id:step-mounting-enhanced";
  const classic = "id:step-mounting-classic";
  await app.waitFor(quick);
  expect(app.enabled(quick)).toBe(false);
  await app.press("id:mounting-method-step");
  expect(app.enabled(quick)).toBe(true);
  expect(app.accessibility(quick)!.selected).toBe(true);
  expect(app.shows(`${quick} >> text:Quick Step may be less accurate.`)).toBe(true);
  const reset = "label:Step mounting algorithm: Reset to default";
  await app.press(reset);
  expect(app.accessibility(guided)!.selected).toBe(true);
  expect(app.enabled(reset)).toBe(false);
  expect(app.accessibility(quick)!.selected).toBe(false);
  await app.press(quick);
  expect(app.accessibility(quick)!.selected).toBe(true);
  expect(app.accessibility(guided)!.selected).toBe(false);
  await app.press(classic);
  expect(app.accessibility(classic)!.selected).toBe(true);
  expect(app.accessibility(quick)!.selected).toBe(false);
});
