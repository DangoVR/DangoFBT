import { NativeI18n } from "dangofbt-native";
import { expect, open, test } from "nsh/test";

const fixture = "../../test/fixtures/digitMounting.tsx";
const desktop = { width: 1080, height: 900, platform: "linux", reducedMotion: true } as const;
const warning = `text:${NativeI18n.format("en", "settings-general-step_mounting_algorithm-quick-warning")}`;
const failure = `text:${NativeI18n.format("en", "calibration-mounting-select_error")} Save failed`;

test("Home gear changes the next reset, without starting one or shadowing later settings", async () => {
  const app = await open(fixture, { ...desktop, width: 390, host: {} });
  await app.press("id:mounting-method-gear");
  await app.press("id:mounting-modal-select-step");
  await app.waitFor(warning);
  expect(app.shows("id:saved-method")).toBe(false);
  await app.press("id:step-choice-back");
  await app.waitFor("id:mounting-modal-select-step");
  expect(app.shows("id:saved-method")).toBe(false);
  await app.press("id:mounting-modal-select-step");
  await app.press("id:step-choice-quick");
  await app.waitFor("text:saved:step:quick");
  expect(app.shows("id:dispatch-result")).toBe(false);
  await app.press("id:reset-mounting");
  await app.waitFor("text:MountingStep");
  await app.host.send("method", "pose");
  await app.press("id:reset-mounting");
  await app.waitFor("text:body");
});

test("Home's unconfigured reset waits for a successful choice and stays unconfigured on failure", async () => {
  const app = await open(fixture, { ...desktop, host: { params: { method: "unknown", hold: true } }, clock: {} });
  await app.host.send("fail", "Save failed");
  await app.press("id:reset-mounting");
  await app.press("id:mounting-modal-select-step");
  expect(app.shows("id:dispatch-result")).toBe(false);
  await app.press("id:step-choice-quick");
  await app.clock!.runFor(500);
  await app.waitFor(failure);
  await app.keyboard.press("Escape");
  expect(app.shows("id:saved-method")).toBe(false);
  expect(app.shows("id:dispatch-result")).toBe(false);
  await app.press("id:reset-mounting");
  await app.press("id:mounting-modal-select-step");
  await app.press("id:step-choice-enhanced");
  expect(app.enabled("id:step-choice-quick")).toBe(false);
  expect(app.shows("id:dispatch-result")).toBe(false);
  await app.clock!.runFor(500);
  await app.waitFor("text:saved:step:enhanced");
  await app.waitFor("text:MountingStep");
});

test("On narrow calibration, Back abandons Step and a failed save keeps the choices available", async () => {
  const app = await open(fixture, { ...desktop, width: 390, host: { params: { page: "choose" } } });
  await app.press("id:mounting-choose-step");
  await app.waitFor(warning);
  const quick = app.layout("id:step-choice-quick")!;
  expect(app.layout("id:step-choice-enhanced")!.y).toBeLessThan(quick.y);
  expect(app.layout(warning)!.y).toBeGreaterThanOrEqual(quick.y + quick.height);
  expect(app.layout("id:step-choice-back")!.y).toBeGreaterThan(app.layout(warning)!.y);
  await app.press("id:step-choice-back");
  expect(app.shows("id:saved-method")).toBe(false);
  expect(app.shows("id:destination")).toBe(false);
  await app.host.send("fail", "Save failed");
  await app.press("id:mounting-choose-step");
  await app.press("id:step-choice-enhanced");
  await app.waitFor(failure);
  expect(app.shows("id:destination")).toBe(false);
  await app.press("id:step-choice-quick");
  await app.waitFor("text:saved:step:quick");
  expect(app.accessibility("id:destination")?.name).toBe("/onboarding/mounting/step");
});

test("Calibration waits for Guided to persist before entering Step", async () => {
  const app = await open(fixture, { ...desktop, host: { params: { page: "choose", hold: true } }, clock: {} });
  await app.press("id:mounting-choose-step");
  await app.press("id:step-choice-enhanced");
  expect(app.enabled("id:step-choice-back")).toBe(false);
  expect(app.shows("id:destination")).toBe(false);
  await app.clock!.runFor(500);
  await app.waitFor("text:saved:step:enhanced");
  expect(app.accessibility("id:destination")?.name).toBe("/onboarding/mounting/step");
});
