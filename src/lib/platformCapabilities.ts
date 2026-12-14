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
  /** Desktop USB serial console (`serialport-rs`) and USB firmware flashing workflow. */
  readonly desktopSerialAndFlash: boolean;
}

/**
 * Resolves platform feature availability for desktop vs Android targets.
 *
 * Note: NSH's headless test runner reports `platform.os === "ios"` when no OS
 * host is mounted, so desktop-only gating keys off `os === "android"` rather
 * than treating headless `ios` as a mobile device.
 */
export function getPlatformCapabilities(
  os: OS = platform.os,
  _desktop: boolean = platform.desktop,
): PlatformCapabilities {
  const isAndroid = os === "android";
  const isMobile = isAndroid;
  const isDesktopOs = !isMobile;
  return {
    os,
    isAndroid,
    isMobile,
    steamvr: isDesktopOs,
    globalShortcuts: isDesktopOs,
    desktopLifecycle: isDesktopOs,
    desktopFileDialogs: isDesktopOs,
    desktopSerialAndFlash: isDesktopOs,
  };
}

export function supportsSteamVrOutputs(caps: PlatformCapabilities = getPlatformCapabilities()): boolean {
  return caps.steamvr && (caps.os === "windows" || caps.os === "linux");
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
    case "/settings/maintenance":
    case "/settings/vrc-warnings":
      return caps.steamvr;
    case "/settings/serial":
    case "/settings/firmware-tool":
      return caps.desktopSerialAndFlash;
    default:
      return true;
  }
}

/** Returns whether a top-level or settings route should be offered on the given platform. */
export function isDestinationRouteSupported(
  route: RouteId,
  caps: PlatformCapabilities = getPlatformCapabilities(),
): boolean {
  if (route === "/firmware-update" || route === "/onboarding/firmware-tool") {
    return caps.desktopSerialAndFlash;
  }
  if (route === "/onboarding/quiz/runtime") {
    return caps.steamvr;
  }
  if (route.startsWith("/settings/")) {
    return isSettingsRouteSupported(route as SettingsRoute, caps);
  }
  return true;
}
