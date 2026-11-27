import { open, test } from "nsh/test";
import { NativeI18n } from "slimevr-native";

test("mounts SlimeVR shell with native Rust Fluent i18n", async () => {
  const locales = NativeI18n.locales();
  if (!locales.includes("en") || !locales.includes("zh-Hans")) {
    throw new Error(`Expected en and zh-Hans locales, got: ${locales.join(", ")}`);
  }
  const app = await open("./App.tsx");
  await app.waitFor("main-layout");
});
