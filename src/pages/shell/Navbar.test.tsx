import { expect, open, test } from "nsh/test";

const fixture = "../../test/fixtures/sidebarAutoCollapse.tsx";

test("finger setup shows one controller warning across navigation and clears on reconnect", async () => {
  const app = await open(fixture, {
    width: 1100, height: 760, platform: "windows", host: { params: { locale: "en" } },
  });
  await app.waitFor("id:nav-/settings");
  const banner = "id:steamvr-fingers-reconnect";
  expect(app.shows(banner)).toBe(false);
  await app.host.send("nativeHandMissing", 1);
  await app.waitFor("text:To enable finger tracking, turn the left controller off and back on.");
  await app.press("id:nav-/settings");
  await app.waitUntil(() => !app.shows("id:sidebar"));
  expect(app.shows(banner)).toBe(true);
  await app.host.send("nativeHandMissing", 3);
  await app.waitFor("text:To enable finger tracking, turn both controllers off and back on.");
  await app.host.send("nativeHandMissing", 2);
  await app.waitFor("text:To enable finger tracking, turn the right controller off and back on.");
  await app.host.send("nativeHandMissing", 0);
  await app.waitUntil(() => !app.shows(banner));
});

test("the recordings rail link replaces the current page and keeps navigation available", async () => {
  const app = await open(fixture, { width: 1280, height: 800, platform: "linux", host: {} });
  await app.waitFor("id:sidebar-bvh");
  await app.press("id:nav-/settings");
  await app.waitUntil(() => !app.shows("id:sidebar"));
  await app.press("id:nav-/recordings");
  await app.waitFor("id:motion-open");
  expect(app.shows("id:motion-record")).toBe(true);
  expect(app.shows("id:fixture-content")).toBe(false);
  expect(app.accessibility("id:nav-/recordings")?.selected).toBe(true);
  await app.press("id:nav-/");
  await app.waitFor("id:sidebar-bvh");
  expect(app.shows("id:motion-open")).toBe(false);
  expect(app.accessibility("id:nav-/recordings")?.selected).toBe(false);
});

test("compact navigation closes More when opening recordings", async () => {
  const app = await open(fixture, { width: 540, height: 760, platform: "linux", host: {}, reducedMotion: true });
  await app.waitFor("id:compact-navbar");
  const more = "role:button[navbar-more]";
  expect(app.shows("id:nav-/recordings")).toBe(false);
  await app.press(more);
  await app.waitFor("id:nav-/recordings");
  await app.press("id:nav-/recordings");
  await app.waitFor("id:motion-open");
  expect(app.shows("id:motion-record")).toBe(true);
  await app.waitUntil(() => !app.shows("id:nav-/recordings"));
  expect(app.accessibility(more)?.selected).toBe(true);
  await app.press("id:nav-/");
  await app.waitFor("id:fixture-content");
  expect(app.shows("id:motion-open")).toBe(false);
  expect(app.accessibility(more)?.selected).toBe(false);
});
