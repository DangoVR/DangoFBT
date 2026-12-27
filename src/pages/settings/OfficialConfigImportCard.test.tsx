import { expect, open, test } from "nsh/test";
import { NativeI18n } from "dangofbt-native";

const fixture = "../../test/fixtures/officialConfigImport.tsx";
const options = { width: 1100, height: 950, platform: "windows" as const };
const message = (key: string, args?: Record<string, string>) => NativeI18n.format("en", key, args);
const result = message("official-import-result-title", { settingsProfile: "imported", userProfile: "imported" });

test("desktop file selection imports into separate profiles and disables imports while the picker is open", async () => {
  const app = await open(fixture, options);
  await app.waitFor("text:/SlimeVR");
  await app.host.send("picker", { path: "C:\\SlimeVR\\settings\\default.json", hold: true });
  await app.press("id:official-import-pick");
  await app.waitFor("id:official-import-picker-open");
  expect(app.enabled("id:official-import-pick")).toBe(false);
  expect(app.enabled("id:official-import-path")).toBe(false);
  expect(app.shows("id:official-import-result")).toBe(false);
  await app.host.send("pickerResult", "C:\\SlimeVR\\settings\\default.json");
  await app.waitFor(`text:${result}`);
  expect(app.shows("text:Imports applied: 1")).toBe(true);
  expect(app.texts().some((text) => text.includes(message("settings-sidebar-continuous_calibration")))).toBe(true);
});

test("canceling another file selection clears the old success without importing", async () => {
  const app = await open(fixture, options);
  await app.press("id:official-import-pick");
  await app.waitFor("id:official-import-result");
  await app.host.send("picker", { path: null });
  await app.press("id:official-import-pick");
  await app.waitFor("id:official-import-result", { state: "gone" });
  expect(app.shows("text:Imports applied: 1")).toBe(true);
  expect(app.enabled("id:official-import-pick")).toBe(true);
});

test("a failed path import replaces old success with its useful error and keeps the entered path", async () => {
  const app = await open(fixture, options);
  await app.press("id:official-import-pick");
  await app.waitFor("id:official-import-result");
  await app.host.send("failure", true);
  const path = "C:\\SlimeVR\\global.json";
  await app.type("id:official-import-path", path);
  await app.press("id:official-import-path-action");
  await app.waitFor("text:The selected user profile is missing.");
  expect(app.shows("id:official-import-result")).toBe(false);
  expect(app.value("id:official-import-path")).toBe(path);
  expect(app.shows("text:Imports applied: 1")).toBe(true);
});

test("detected and manual directory imports both show completion", async () => {
  const app = await open(fixture, options);
  await app.waitFor("text:/SlimeVR");
  await app.press(`role:button[${message("official-import-action")}]`);
  await app.waitFor(`text:${result}`);
  await app.type("id:official-import-path", "C:\\SlimeVR\\config");
  await app.press("id:official-import-path-action");
  await app.waitFor("text:Imports applied: 2");
  expect(app.value("id:official-import-path")).toBe("");
  expect(app.shows(`text:${result}`)).toBe(true);
});

test("Android retains the content picker for standalone YAML", async () => {
  const app = await open(fixture, { ...options, platform: "android" });
  await app.press("id:official-import-pick");
  expect(app.shows("text:Imports applied: 0")).toBe(true);
  app.onPick(() => [{ name: "vrconfig.yml", data: new TextEncoder().encode("modelVersion: 15\n") }]);
  await app.press("id:official-import-pick");
  await app.waitFor("id:official-import-result");
  expect(app.shows("text:Imports applied: 1")).toBe(true);
});
