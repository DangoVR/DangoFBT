import { expect, open, test } from "nsh/test";

test("Tracker details can fix and release the current orientation without changing the angle or the wizard default", async () => {
  const app = await open("../../test/fixtures/manualMounting.tsx", {
    width: 1280, height: 850, platform: "linux", reducedMotion: true, host: {},
  });
  const edit = "id:edit-tracker-mounting";
  const fixed = "id:mounting-fixed";
  const apply = "id:apply-mounting-orientation";
  await app.waitFor(edit);
  await app.press(edit);
  await app.waitFor(fixed);
  expect(app.accessibility(fixed)?.checked).toBe("true");
  await app.press(apply);
  await app.waitFor("Fixed orientation");
  await app.press(edit);
  await app.waitFor(fixed);
  expect(app.shows("Left")).toBe(true);
  await app.press(fixed);
  await app.press(apply);
  await app.waitUntil(() => !app.shows(fixed));
  expect(app.shows("Fixed orientation")).toBe(false);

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
