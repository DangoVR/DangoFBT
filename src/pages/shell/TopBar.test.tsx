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
