import { Notifications, type NotificationPermission } from "nsh";
import { AppSettings } from "nsh/mobile";
import { getPlatformCapabilities, type PlatformCapabilities } from "./platformCapabilities";
import type { Translate } from "../store";

export type AndroidNotificationPermission = NotificationPermission | "unknown";

/** Checks Android notification permission status without prompting the user. */
export async function checkAndroidNotificationPermission(
  capabilities: PlatformCapabilities = getPlatformCapabilities(),
): Promise<AndroidNotificationPermission> {
  if (!capabilities.isAndroid) return "unavailable";
  try {
    return await Notifications.permission();
  } catch {
    return "unavailable";
  }
}

/**
 * Ensures Android notification permission: requests the system prompt when `"default"`,
 * or opens the app's Android Settings page when previously `"denied"`.
 */
export async function requestAndroidNotificationPermission(
  capabilities: PlatformCapabilities = getPlatformCapabilities(),
): Promise<AndroidNotificationPermission> {
  if (!capabilities.isAndroid) return "unavailable";
  try {
    const current = await Notifications.permission();
    if (current === "granted") return "granted";
    if (current === "default") {
      return await Notifications.requestPermission();
    }
    if (current === "denied") {
      if (await AppSettings.available()) {
        await AppSettings.open();
      }
      return await Notifications.permission();
    }
    return current;
  } catch {
    return "unavailable";
  }
}

/** Opens the Android App Info / Notifications settings screen when available. */
export async function openAndroidNotificationSettings(
  capabilities: PlatformCapabilities = getPlatformCapabilities(),
): Promise<boolean> {
  if (!capabilities.isAndroid) return false;
  try {
    if (!(await AppSettings.available())) return false;
    const result = await AppSettings.open();
    return result.opened;
  } catch {
    return false;
  }
}

/** Formats the localized ongoing Android foreground notification content and Exit action label. */
export function formatAndroidTrackingNotification(
  t: Translate,
  connectedTrackers: number,
): { body: string; exitLabel: string } {
  const count = Math.max(0, Math.floor(connectedTrackers));
  return {
    body: count > 0
      ? t("android-notification-connected", { count })
      : t("android-notification-idle"),
    exitLabel: t("android-notification-exit"),
  };
}
