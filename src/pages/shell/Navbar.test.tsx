import { expect, open, test } from "nsh/test";

const fixture = "../../test/fixtures/sidebarAutoCollapse.tsx";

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
