import { expect, open, test } from "nsh/test";

test("Quick is available only for step mounting and replaces the previous algorithm", async () => {
  const app = await open("./fixtures/resets.tsx", { width: 1100, height: 900, platform: "windows" });
  const quick = "id:step-mounting-quick";
  const guided = "id:step-mounting-enhanced";
  const classic = "id:step-mounting-classic";
  await app.waitFor(quick);
  expect(app.enabled(quick)).toBe(false);
  await app.press("id:mounting-method-step");
  expect(app.enabled(quick)).toBe(true);
  expect(app.accessibility(quick)!.selected).toBe(true);
  await app.press(guided);
  expect(app.accessibility(guided)!.selected).toBe(true);
  expect(app.accessibility(quick)!.selected).toBe(false);
  await app.press(quick);
  expect(app.accessibility(quick)!.selected).toBe(true);
  expect(app.accessibility(guided)!.selected).toBe(false);
  await app.press(classic);
  expect(app.accessibility(classic)!.selected).toBe(true);
  expect(app.accessibility(quick)!.selected).toBe(false);
});
