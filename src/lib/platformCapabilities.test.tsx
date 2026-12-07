import { expect, open, test } from "nsh/test";
import {
  defaultHomeLayout,
  getPlatformCapabilities,
  isDestinationRouteSupported,
  isSettingsRouteSupported,
} from "./platformCapabilities";

test("getPlatformCapabilities gates desktop-only features on Android", () => {
  const android = getPlatformCapabilities("android", false);
  expect(android.isAndroid).toBe(true);
  expect(android.isMobile).toBe(true);
  expect(android.steamvr).toBe(false);
  expect(android.globalShortcuts).toBe(false);
  expect(android.desktopLifecycle).toBe(false);
  expect(android.desktopFileDialogs).toBe(false);
  expect(android.desktopSerialAndFlash).toBe(false);

  expect(isSettingsRouteSupported("/settings/driver", android)).toBe(false);
  expect(isSettingsRouteSupported("/settings/maintenance", android)).toBe(false);
  expect(isSettingsRouteSupported("/settings/keybinds", android)).toBe(false);
  expect(isSettingsRouteSupported("/settings/vrc-warnings", android)).toBe(false);
  expect(isSettingsRouteSupported("/settings/serial", android)).toBe(false);
  expect(isSettingsRouteSupported("/settings/firmware-tool", android)).toBe(false);
  expect(isDestinationRouteSupported("/firmware-update", android)).toBe(false);
  expect(isDestinationRouteSupported("/onboarding/quiz/runtime", android)).toBe(false);

  expect(isSettingsRouteSupported("/settings/tracking", android)).toBe(true);
  expect(isSettingsRouteSupported("/settings/osc/vrchat", android)).toBe(true);
  expect(isSettingsRouteSupported("/settings/osc/vmc", android)).toBe(true);
  expect(isSettingsRouteSupported("/settings/routing", android)).toBe(true);
  expect(isSettingsRouteSupported("/settings/logs", android)).toBe(true);
  expect(isSettingsRouteSupported("/settings/about", android)).toBe(true);
  expect(isDestinationRouteSupported("/vr-mode", android)).toBe(true);
  expect(isDestinationRouteSupported("/checklist", android)).toBe(true);
  expect(defaultHomeLayout(android)).toBe("cards");

  const windows = getPlatformCapabilities("windows", true);
  expect(windows.isAndroid).toBe(false);
  expect(windows.isMobile).toBe(false);
  expect(windows.steamvr).toBe(true);
  expect(windows.globalShortcuts).toBe(true);
  expect(windows.desktopLifecycle).toBe(true);
  expect(windows.desktopFileDialogs).toBe(true);
  expect(windows.desktopSerialAndFlash).toBe(true);
  expect(isSettingsRouteSupported("/settings/driver", windows)).toBe(true);
  expect(isSettingsRouteSupported("/settings/keybinds", windows)).toBe(true);
  expect(defaultHomeLayout(windows)).toBe("table");
  expect(isSettingsRouteSupported("/settings/serial", windows)).toBe(true);
});

test("compact 390x844 mobile viewport renders onboarding, bottom nav, stacked reset strip, and VR mode", async () => {
  const app = await open("../../App.tsx", { width: 390, height: 844 });
  await app.waitFor("id:top-bar");

  // Fresh isolated config starts in Onboarding; skip cleanly into Home if shown.
  if (app.shows("id:onboarding-skip")) {
    app.onDialog((dialog) => dialog.buttons.at(-1) ?? null);
    await app.press("id:onboarding-skip");
    await app.waitFor("id:compact-navbar");
  } else {
    await app.waitFor("id:compact-navbar");
  }
  await app.waitFor("id:home-reset-strip");

  const fullBtn = app.layout("id:reset-full")!;
  const mountingBtn = app.layout("id:reset-mounting")!;
  expect(fullBtn.width).toBeGreaterThan(80);
  expect(mountingBtn.y).toBeGreaterThan(fullBtn.y);

  // Navigate to Settings via bottom bar and verify compact section dropdown
  await app.press("id:nav-/settings");
  await app.waitFor("id:settings-section-select");

  // Navigate to VR Mode via bottom bar
  await app.press("id:nav-/vr-mode");
  await app.waitFor("id:vr-mode-page");
  expect(app.shows("id:vr-mode-pause")).toBe(true);
});
