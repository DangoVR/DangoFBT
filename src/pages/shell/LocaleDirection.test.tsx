import { NativeI18n } from "dangofbt-native";
import { expect, open, test, type App } from "nsh/test";

const entry = "../../test/fixtures/configuredApp.tsx";

async function expectDesktopOrder(app: App, rtl: boolean) {
  await app.waitFor("id:desktop-navbar");
  await app.waitFor("id:checklist-sidebar");
  await app.waitUntil(() => (app.layout("id:desktop-navbar")!.x > app.layout("id:checklist-sidebar")!.x) === rtl);
  const shell = app.layout("id:main-layout")!;
  const middle = shell.x + shell.width / 2;
  const nav = app.layout("id:desktop-navbar")!;
  const checklist = app.layout("id:checklist-sidebar")!;
  const [left, right] = rtl ? [checklist, nav] : [nav, checklist];
  expect(left.x + left.width).toBeLessThan(middle);
  expect(right.x).toBeGreaterThan(middle);
}

test("switching English to Arabic and back moves the navigation and checklist in place", async () => {
  const app = await open(entry, { width: 1280, height: 800, platform: "linux", reducedMotion: true });
  await expectDesktopOrder(app, false);
  for (const [label, rtl] of [["العربية", true], ["English", false]] as const) {
    await app.press("id:topbar-language");
    await app.waitFor(`text:${label}`);
    await app.press(`text:${label}`);
    await expectDesktopOrder(app, rtl);
  }
});

for (const uiLocale of ["he-IL", "fa_IR", "ur-PK", "pa-Arab-PK", "ar-Latn"]) {
  test(`desktop layout follows the configured script and language: ${uiLocale}`, async () => {
    const app = await open(entry, {
      width: 1280, height: 800, platform: "linux", host: { params: { uiLocale } },
    });
    await expectDesktopOrder(app, uiLocale !== "ar-Latn");
  });
}

test("Arabic settings and the search dialog put their leading content on the right", async () => {
  const app = await open(entry, {
    width: 1280, height: 800, platform: "linux", reducedMotion: true, host: { params: { uiLocale: "ar" } },
  });
  await expectDesktopOrder(app, true);
  await app.press("id:nav-/settings");
  await app.waitFor("id:settings-section-heading");
  expect(app.layout("id:settings-sidebar-search")!.x).toBeGreaterThan(app.layout("id:settings-section-heading")!.x);
  await app.press("id:settings-sidebar-search");
  const close = `role:button[${NativeI18n.format("ar", "settings-sidebar-search-close")}]`;
  await app.waitFor(close);
  const title = `role:header[${NativeI18n.format("ar", "settings-sidebar-search")}]`;
  expect(app.layout(close)!.x).toBeLessThan(app.layout(title)!.x);
});

test("compact Arabic navigation puts Home first on the right", async () => {
  const app = await open(entry, {
    width: 640, height: 800, platform: "linux", host: { params: { uiLocale: "ar-EG" } },
  });
  await app.waitFor("id:compact-navbar");
  expect(app.layout("id:nav-/")!.x).toBeGreaterThan(app.layout("id:nav-/settings")!.x);
});
