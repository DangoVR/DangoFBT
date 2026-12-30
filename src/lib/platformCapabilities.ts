import { platform, type OS } from "nsh";
import type { RouteId, SettingsRoute } from "../store/types";

export interface PlatformCapabilities {
  readonly os: OS;
  readonly isAndroid: boolean;
  readonly isMobile: boolean;
  /** Desktop SteamVR driver, bindings provider, and SteamVR checklist/maintenance controls. */
  readonly steamvr: boolean;
  /** Desktop OS global keyboard shortcuts (`Settings -> Keybinds`). */
  readonly globalShortcuts: boolean;
  /** Desktop tray, close behavior, launch-at-login, Discord RPC, and desktop gamepad polling. */
  readonly desktopLifecycle: boolean;
  /** Native desktop folder open (`explorer`/`xdg-open`/`open`) and OS folder/save dialogs. */
  readonly desktopFileDialogs: boolean;
  /** Desktop `.zip` configuration backup export via native save dialog (NSH 0.11.1 has no mobile file-share/save API). */
  readonly configBackupExport: boolean;
  /** Desktop USB serial console (`serialport-rs`) and USB firmware flashing workflow. */
  readonly desktopSerialAndFlash: boolean;
  readonly wiredUf2AndOpenDfu: boolean;
  readonly wirelessDeviceManagement: boolean;
  readonly developerRawTools: boolean;
  readonly appUpdateCheck: boolean;
  readonly desktopSelfUpdate: boolean;
}

/**
 * The Apple mobile bundle targets iPad only. Check UIKit's idiom independently
 * of window width. NSH also reports iOS with the phone idiom in headless tests.
 */
export function getPlatformCapabilities(
  os: OS = platform.os,
  idiom: typeof platform.idiom = platform.idiom,
): PlatformCapabilities {
  const isAndroid = os === "android";
  const isMobile = isAndroid || (os === "ios" && idiom === "pad");
  const isDesktopOs = !isMobile;
  const desktopSelfUpdate = isDesktopOs && (os === "windows" || os === "linux" || os === "macos");
  return {
    os,
    isAndroid,
    isMobile,
    steamvr: isDesktopOs,
    globalShortcuts: isDesktopOs,
    desktopLifecycle: isDesktopOs,
    desktopFileDialogs: isDesktopOs,
    configBackupExport: isDesktopOs,
    desktopSerialAndFlash: isDesktopOs,
    wiredUf2AndOpenDfu: isDesktopOs,
    wirelessDeviceManagement: true,
    developerRawTools: isDesktopOs,
    appUpdateCheck: isMobile || desktopSelfUpdate,
    desktopSelfUpdate,
  };
}

export function isDesktopSelfUpdateSupported(
  caps: PlatformCapabilities = getPlatformCapabilities(),
): boolean {
  return caps.desktopSelfUpdate;
}

export function supportsSteamVrOutputs(caps: PlatformCapabilities = getPlatformCapabilities()): boolean {
  return caps.steamvr && (caps.os === "windows" || caps.os === "linux");
}

/** Returns whether desktop SteamVR/lifecycle/maintenance tools exist on the given platform. */
export function hasDesktopMaintenanceFeatures(
  caps: PlatformCapabilities = getPlatformCapabilities(),
): boolean {
  return caps.steamvr || caps.desktopLifecycle || caps.desktopFileDialogs;
}

/** Returns the default Home tracker list layout for the given platform. */
export function defaultHomeLayout(
  caps: PlatformCapabilities = getPlatformCapabilities(),
): "cards" | "table" {
  return caps.isMobile ? "cards" : "table";
}

/** Returns whether a settings route is supported on the given platform. */
export function isSettingsRouteSupported(
  route: SettingsRoute,
  caps: PlatformCapabilities = getPlatformCapabilities(),
): boolean {
  switch (route) {
    case "/settings/keybinds":
      return caps.globalShortcuts;
    case "/settings/driver":
    case "/settings/vrc-warnings":
      return caps.steamvr;
    case "/settings/serial":
    case "/settings/firmware-tool":
      return caps.desktopSerialAndFlash;
    case "/settings/plugins":
      return caps.desktopLifecycle;
    case "/settings/remote-receivers":
      return caps.os !== "ios";
    default:
      return true;
  }
}

/** Returns whether a top-level or settings route should be offered on the given platform. */
export function isDestinationRouteSupported(
  route: RouteId,
  caps: PlatformCapabilities = getPlatformCapabilities(),
): boolean {
  switch (route) {
    case "/devices":
    case "/devices/calibration":
    case "/devices/firmware":
    case "/firmware-update":
      return caps.wirelessDeviceManagement;
    case "/devices/dev-tools":
      return caps.developerRawTools;
    case "/onboarding/firmware-tool":
      return caps.desktopSerialAndFlash;
    case "/onboarding/quiz/runtime":
      return caps.steamvr;
  }
  if (route.startsWith("/settings/")) {
    return isSettingsRouteSupported(route as SettingsRoute, caps);
  }
  return true;
}
