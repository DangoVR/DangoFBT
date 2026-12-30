import { expect, open, test } from "nsh/test";
import {
  defaultHomeLayout,
  getPlatformCapabilities,
  hasDesktopMaintenanceFeatures,
  isDestinationRouteSupported,
  isSettingsRouteSupported,
} from "./platformCapabilities";

test("getPlatformCapabilities gates desktop-only features on Android", () => {
  const android = getPlatformCapabilities("android", "phone");
  expect(android.isAndroid).toBe(true);
  expect(android.isMobile).toBe(true);
  expect(android.steamvr).toBe(false);
  expect(android.globalShortcuts).toBe(false);
  expect(android.desktopLifecycle).toBe(false);
  expect(android.desktopFileDialogs).toBe(false);
  expect(android.configBackupExport).toBe(false);
  expect(hasDesktopMaintenanceFeatures(android)).toBe(false);
  expect(android.desktopSerialAndFlash).toBe(false);
  expect(android.wiredUf2AndOpenDfu).toBe(false);
  expect(android.wirelessDeviceManagement).toBe(true);
  expect(android.developerRawTools).toBe(false);
  expect(android.appUpdateCheck).toBe(true);
  expect(android.desktopSelfUpdate).toBe(false);

  expect(isSettingsRouteSupported("/settings/driver", android)).toBe(false);
  expect(isSettingsRouteSupported("/settings/maintenance", android)).toBe(true);
  expect(isSettingsRouteSupported("/settings/keybinds", android)).toBe(false);
  expect(isSettingsRouteSupported("/settings/vrc-warnings", android)).toBe(false);
  expect(isSettingsRouteSupported("/settings/serial", android)).toBe(false);
  expect(isSettingsRouteSupported("/settings/firmware-tool", android)).toBe(false);
  expect(isDestinationRouteSupported("/firmware-update", android)).toBe(true);
  expect(isDestinationRouteSupported("/devices", android)).toBe(true);
  expect(isDestinationRouteSupported("/devices/calibration", android)).toBe(true);
  expect(isDestinationRouteSupported("/devices/firmware", android)).toBe(true);
  expect(isDestinationRouteSupported("/devices/dev-tools", android)).toBe(false);
  expect(isDestinationRouteSupported("/onboarding/quiz/runtime", android)).toBe(false);

  expect(isSettingsRouteSupported("/settings/tracking", android)).toBe(true);
  expect(isSettingsRouteSupported("/settings/remote-receivers", android)).toBe(true);
  expect(isSettingsRouteSupported("/settings/osc/vrchat", android)).toBe(true);
  expect(isSettingsRouteSupported("/settings/osc/vmc", android)).toBe(true);
  expect(isSettingsRouteSupported("/settings/routing", android)).toBe(true);
  expect(isSettingsRouteSupported("/settings/logs", android)).toBe(true);
  expect(isSettingsRouteSupported("/settings/about", android)).toBe(true);
  expect(isDestinationRouteSupported("/vr-mode", android)).toBe(true);
  expect(isDestinationRouteSupported("/checklist", android)).toBe(true);
  expect(defaultHomeLayout(android)).toBe("cards");

  const windows = getPlatformCapabilities("windows", "desktop");
  expect(windows.isAndroid).toBe(false);
  expect(windows.isMobile).toBe(false);
  expect(windows.steamvr).toBe(true);
  expect(windows.globalShortcuts).toBe(true);
  expect(windows.desktopLifecycle).toBe(true);
  expect(windows.desktopFileDialogs).toBe(true);
  expect(windows.configBackupExport).toBe(true);
  expect(hasDesktopMaintenanceFeatures(windows)).toBe(true);
  expect(hasDesktopMaintenanceFeatures(getPlatformCapabilities("macos", "desktop"))).toBe(true);
  expect(windows.desktopSerialAndFlash).toBe(true);
  expect(windows.wiredUf2AndOpenDfu).toBe(true);
  expect(windows.wirelessDeviceManagement).toBe(true);
  expect(windows.developerRawTools).toBe(true);
  expect(windows.appUpdateCheck).toBe(true);
  expect(windows.desktopSelfUpdate).toBe(true);
  expect(isDestinationRouteSupported("/devices", windows)).toBe(true);
  expect(isDestinationRouteSupported("/devices/dev-tools", windows)).toBe(true);
  expect(isSettingsRouteSupported("/settings/driver", windows)).toBe(true);
  expect(isSettingsRouteSupported("/settings/remote-receivers", windows)).toBe(true);
  expect(isSettingsRouteSupported("/settings/keybinds", windows)).toBe(true);
  expect(defaultHomeLayout(windows)).toBe("table");
  expect(isSettingsRouteSupported("/settings/serial", windows)).toBe(true);
});

test("iPad uses mobile features at any width without Android service or desktop routes", () => {
  const ipad = getPlatformCapabilities("ios", "pad");
  expect(ipad.isAndroid).toBe(false);
  expect(ipad.isMobile).toBe(true);
  expect(ipad.desktopLifecycle).toBe(false);
  expect(ipad.desktopFileDialogs).toBe(false);
  expect(ipad.configBackupExport).toBe(false);
  expect(hasDesktopMaintenanceFeatures(ipad)).toBe(false);
  expect(isSettingsRouteSupported("/settings/driver", ipad)).toBe(false);
  expect(isSettingsRouteSupported("/settings/keybinds", ipad)).toBe(false);
  expect(isSettingsRouteSupported("/settings/serial", ipad)).toBe(false);
  expect(isSettingsRouteSupported("/settings/remote-receivers", ipad)).toBe(false);
  expect(isDestinationRouteSupported("/settings/remote-receivers", ipad)).toBe(false);
  expect(isDestinationRouteSupported("/firmware-update", ipad)).toBe(true);
  expect(isDestinationRouteSupported("/devices", ipad)).toBe(true);
  expect(isDestinationRouteSupported("/devices/calibration", ipad)).toBe(true);
  expect(isDestinationRouteSupported("/devices/firmware", ipad)).toBe(true);
  expect(isDestinationRouteSupported("/devices/dev-tools", ipad)).toBe(false);
  expect(ipad.wiredUf2AndOpenDfu).toBe(false);
  expect(ipad.wirelessDeviceManagement).toBe(true);
  expect(ipad.developerRawTools).toBe(false);
  expect(ipad.appUpdateCheck).toBe(true);
  expect(ipad.desktopSelfUpdate).toBe(false);
  expect(isSettingsRouteSupported("/settings/osc/vrchat", ipad)).toBe(true);
  expect(isSettingsRouteSupported("/settings/maintenance", ipad)).toBe(true);
  expect(isDestinationRouteSupported("/vr-mode", ipad)).toBe(true);
  expect(defaultHomeLayout(ipad)).toBe("cards");
});

test("compact 390x844 mobile viewport renders onboarding, bottom nav, stacked reset strip, and VR mode", async () => {
  const app = await open("../test/fixtures/configuredApp.tsx", {
    width: 390, height: 844,
    host: { params: { startInSetup: true } },
  });
  await app.waitFor("id:top-bar");
  await app.waitFor("id:onboarding-skip");
  app.onDialog((dialog) => dialog.buttons.at(-1) ?? null);
  await app.press("id:onboarding-skip");
  await app.waitFor("id:compact-navbar");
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
