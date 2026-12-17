import { expect, open, test } from "nsh/test";

const fixture = "../../test/fixtures/sidebarAutoCollapse.tsx";

test("the recordings rail action opens the dialog away from Home", async () => {
  const app = await open(fixture, { width: 1280, height: 800, platform: "linux", host: {} });
  await app.waitFor("id:sidebar-bvh");
  await app.press("id:nav-/settings");
  await app.waitUntil(() => !app.shows("id:sidebar"));
  await app.press("id:nav-recordings");
  await app.waitFor("id:motion-open");
  expect(app.shows("id:motion-record")).toBe(true);
});

test("compact navigation closes More when opening recordings", async () => {
  const app = await open(fixture, { width: 540, height: 760, platform: "linux", host: {}, reducedMotion: true });
  await app.waitFor("id:compact-navbar");
  expect(app.shows("id:nav-recordings")).toBe(false);
  await app.press("role:button[navbar-more]");
  await app.waitFor("id:nav-recordings");
  await app.press("id:nav-recordings");
  await app.waitFor("id:motion-open");
  await app.press("id:motion-close");
  await app.waitUntil(() => !app.shows("id:motion-open"));
  expect(app.shows("id:nav-recordings")).toBe(false);
});
