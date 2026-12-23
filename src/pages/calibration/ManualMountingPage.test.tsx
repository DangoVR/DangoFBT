import { expect, open, test } from "nsh/test";

test("Tracker details can fix and release the current orientation without changing the angle or the wizard default", async () => {
  const app = await open("../../test/fixtures/manualMounting.tsx", {
    width: 1280, height: 850, platform: "linux", reducedMotion: true, host: {},
  });
  const edit = "id:edit-tracker-mounting";
  const toggleFixed = "id:toggle-tracker-mounting-fixed";
  const summary = "id:tracker-mounting-summary";
  const fixed = "id:mounting-fixed";
  const apply = "id:apply-mounting-orientation";
  await app.waitFor(edit);
  expect(app.shows("Not fixed")).toBe(true);
  expect(app.shows("Left · 90.0 deg")).toBe(true);
  expect(app.shows(summary)).toBe(true);
  expect(app.accessibility(toggleFixed)?.label).toBe("Fix current orientation");

  // One-click fix and release on the detail page without opening the editor.
  await app.press(toggleFixed);
  await app.waitFor("Fixed orientation");
  expect(app.accessibility(toggleFixed)?.label).toBe("Release fixed orientation");
  await app.press(toggleFixed);
  await app.waitFor("Not fixed");
  expect(app.shows("Fixed orientation")).toBe(false);

  // Custom non-preset angle displays "Custom · <angle>" and quick-fix preserves the exact angle.
  await app.host.send("setYaw", { mountingYawDeg: 37.5, mountingFixed: false });
  await app.waitFor("Custom · 37.5 deg");
  await app.press(toggleFixed);
  await app.waitFor("Fixed orientation");
  expect(app.shows("Custom · 37.5 deg")).toBe(true);
  await app.press(toggleFixed);
  await app.waitFor("Not fixed");
  await app.host.send("setYaw", { mountingYawDeg: 90, mountingFixed: false });
  await app.waitFor("Left · 90.0 deg");

  // Opening the editor defaults to fixing and adapts the primary action label.
  await app.press(edit);
  await app.waitFor(fixed);
  expect(app.accessibility(fixed)?.checked).toBe("true");
  expect(app.accessibility(apply)?.label).toBe("Fix current orientation");
  await app.press(apply);
  await app.waitFor("Fixed orientation");
  await app.press(edit);
  await app.waitFor(fixed);
  expect(app.shows("Left")).toBe(true);
  await app.press(fixed);
  expect(app.accessibility(apply)?.label).toBe("Release fixed orientation");
  await app.press(apply);
  await app.waitUntil(() => !app.shows(fixed));
  expect(app.shows("Fixed orientation")).toBe(false);

  // Without an effective angle, show the empty state and hide the quick-fix button.
  await app.host.send("setYaw", { mountingYawDeg: null, mountingFixed: false });
  await app.waitFor("No orientation reported");
  expect(app.shows(toggleFixed)).toBe(false);
  await app.host.send("setYaw", { mountingYawDeg: 90, mountingFixed: false });
  await app.waitFor("Left · 90.0 deg");

  await app.host.send("wizard", {});
  const row = "id:manual-mounting-1:1";
  await app.waitFor(row);
  await app.press(row);
  await app.waitFor(fixed);
  expect(app.accessibility(fixed)?.checked).toBe("false");
  expect(app.shows("Left")).toBe(true);
  await app.press("id:mounting-wedge-back");
  await app.press(apply);
  await app.waitUntil(() => !app.shows(fixed));
  await app.press(row);
  await app.waitFor(fixed);
  expect(app.shows("Back")).toBe(true);
  expect(app.accessibility(fixed)?.checked).toBe("false");
  await app.press(fixed);
  await app.press(apply);
  await app.waitUntil(() => !app.shows(fixed));
  await app.press(row);
  await app.waitFor(fixed);
  expect(app.accessibility(fixed)?.checked).toBe("true");
});
