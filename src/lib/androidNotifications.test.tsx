import { expect, test } from "nsh/test";
import { NativeI18n } from "dangofbt-native";
import { formatAndroidTrackingNotification, type AndroidNotificationPermission } from "./androidNotifications";
import { getPlatformCapabilities } from "./platformCapabilities";
import { ANDROID_NOTIFICATION_CHECKLIST_ID, readChecklist, setSessionMute } from "../pages/checklist/checklist";
import { createEngineStore, createRouter, type EngineStore, type DangoFbtNativeBridge } from "../store";

function createTestStore(locale = "en"): EngineStore {
  const bridge: DangoFbtNativeBridge = {
    onOverview: () => () => {},
    onUiState: () => () => {},
    dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
    format: (_loc, key, args) => NativeI18n.format(locale, key, args ?? null),
    formatRich: (_loc, key, args) => NativeI18n.formatRich(locale, key, args ?? null) as ReturnType<DangoFbtNativeBridge["formatRich"]>,
    availableLocales: () => NativeI18n.locales(),
  };
  const store = createEngineStore(bridge);
  store.setLocale(locale);
  return store;
}

test("formatAndroidTrackingNotification formats 0, 1, and multiple connected trackers across locales", () => {
  const enStore = createTestStore("en");
  expect(formatAndroidTrackingNotification(enStore.t, 0)).toEqual({
    body: "No trackers connected · running in background",
    exitLabel: "Exit",
  });
  expect(formatAndroidTrackingNotification(enStore.t, 1).body).toContain("1 tracker connected");
  expect(formatAndroidTrackingNotification(enStore.t, 5).body).toContain("5 trackers connected");

  const zhStore = createTestStore("zh-Hans");
  const zhZero = formatAndroidTrackingNotification(zhStore.t, 0);
  expect(zhZero.exitLabel).toBe("退出");
  expect(zhZero.body).toContain("未连接追踪器");
  expect(formatAndroidTrackingNotification(zhStore.t, 3).body).toContain("3");
});

test("Tracking Checklist surfaces Android notification permission check until granted and stays hidden on desktop", () => {
  const store = createTestStore("en");
  const router = createRouter("/checklist", 412);
  const androidCaps = getPlatformCapabilities("android");
  const linuxCaps = getPlatformCapabilities("linux");

  let perm: AndroidNotificationPermission = "default";
  const reportDefault = readChecklist({
    store,
    router,
    capabilities: androidCaps,
    androidNotificationPermission: () => perm,
  });
  const defaultRow = reportDefault.active.find((row) => row.step.id === ANDROID_NOTIFICATION_CHECKLIST_ID);
  expect(defaultRow).toBeDefined();
  expect(defaultRow!.status).toBe("warning");
  expect(defaultRow!.step.fix?.kind).toBe("request-android-notifications");
  expect(defaultRow!.step.fix?.label).toBe("android-notification-permission-request");

  perm = "denied";
  const reportDenied = readChecklist({
    store,
    router,
    capabilities: androidCaps,
    androidNotificationPermission: () => perm,
  });
  const deniedRow = reportDenied.active.find((row) => row.step.id === ANDROID_NOTIFICATION_CHECKLIST_ID);
  expect(deniedRow?.step.fix?.label).toBe("android-notification-permission-open_settings");

  // Session mute moves the Android notification step into muted steps.
  setSessionMute(store, deniedRow!.step, true);
  const reportMuted = readChecklist({
    store,
    router,
    capabilities: androidCaps,
    androidNotificationPermission: () => perm,
  });
  expect(reportMuted.active.some((row) => row.step.id === ANDROID_NOTIFICATION_CHECKLIST_ID)).toBe(false);
  expect(reportMuted.muted.some((row) => row.step.id === ANDROID_NOTIFICATION_CHECKLIST_ID)).toBe(true);
  setSessionMute(store, deniedRow!.step, false);

  // Granting permission clears the step automatically.
  perm = "granted";
  const reportGranted = readChecklist({
    store,
    router,
    capabilities: androidCaps,
    androidNotificationPermission: () => perm,
  });
  expect(reportGranted.active.some((row) => row.step.id === ANDROID_NOTIFICATION_CHECKLIST_ID)).toBe(false);

  // Desktop never surfaces the Android notification step even if a permission callback is passed.
  perm = "denied";
  const reportDesktop = readChecklist({
    store,
    router,
    capabilities: linuxCaps,
    androidNotificationPermission: () => perm,
  });
  expect(reportDesktop.active.some((row) => row.step.id === ANDROID_NOTIFICATION_CHECKLIST_ID)).toBe(false);
});
