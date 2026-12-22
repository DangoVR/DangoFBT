import { NativeI18n } from "dangofbt-native";
import { expect, open, test } from "nsh/test";

test("Title bar lists Simplified Chinese, English and Traditional Chinese first", async () => {
  const app = await open("../../test/fixtures/configuredApp.tsx", { width: 1280, height: 800, platform: "linux" });
  await app.waitFor("id:topbar-language");
  await app.press("id:topbar-language");
  await app.waitFor("text:العربية");
  const languages = ["简体中文", "English", "繁體中文", "العربية", "Čeština"];
  expect(app.texts().filter((text) => languages.includes(text))).toEqual(languages);
});

test("Compact title bar accepts a keyboard selection after searching by native name", async () => {
  const app = await open("../../test/fixtures/configuredApp.tsx", { width: 360, height: 680, platform: "linux" });
  await app.waitFor("id:topbar-language");
  expect(app.layout("id:desktop-navbar")).toBeNull();
  await app.press("id:topbar-language");
  await app.type("id:topbar-language-search", "日本");
  await app.waitFor("text:日本語");
  await app.keyboard.press("enter");
  await app.waitFor(`role:button[${NativeI18n.format("ja", "settings-sidebar-search")}]`);
});

test("Quick search dialog uses a wide command-palette layout on desktop and fits compact viewports", async () => {
  const desktop = await open("../../test/fixtures/configuredApp.tsx", { width: 1280, height: 800, platform: "linux" });
  const trigger = desktop.shows(`role:button[${NativeI18n.format("en", "settings-sidebar-search")}]`)
    ? `role:button[${NativeI18n.format("en", "settings-sidebar-search")}]`
    : `role:button[${NativeI18n.format("zh-Hans", "settings-sidebar-search")}]`;
  await desktop.waitFor(trigger);
  await desktop.press(trigger);
  await desktop.waitFor("id:quick-search-input");
  const input = desktop.layout("id:quick-search-input")!;
  const list = desktop.layout("id:quick-search-list")!;
  expect(input.width).toBeGreaterThanOrEqual(580);
  expect(input.width).toBeLessThanOrEqual(640);
  expect(list.width).toBeGreaterThanOrEqual(580);
  expect(list.height).toBeGreaterThanOrEqual(380);
  expect(input.clipped).toBe(false);
  expect(list.clipped).toBe(false);

  const compact = await open("../../test/fixtures/configuredApp.tsx", { width: 390, height: 640, platform: "linux" });
  const compactTrigger = compact.shows(`role:button[${NativeI18n.format("en", "settings-sidebar-search")}]`)
    ? `role:button[${NativeI18n.format("en", "settings-sidebar-search")}]`
    : `role:button[${NativeI18n.format("zh-Hans", "settings-sidebar-search")}]`;
  await compact.waitFor(compactTrigger);
  await compact.press(compactTrigger);
  await compact.waitFor("id:quick-search-input");
  const compactInput = compact.layout("id:quick-search-input")!;
  const compactList = compact.layout("id:quick-search-list")!;
  expect(compactInput.width).toBeGreaterThanOrEqual(280);
  expect(compactInput.x + compactInput.width).toBeLessThanOrEqual(390);
  expect(compactList.y + compactList.height).toBeLessThanOrEqual(640);
  expect(compactInput.clipped).toBe(false);
  expect(compactList.clipped).toBe(false);
});
