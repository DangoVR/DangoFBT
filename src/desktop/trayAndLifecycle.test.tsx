import { expect, open, test } from "nsh/test";
import type { MenuItem, TrayOptions } from "nsh/desktop";
import { mockStore } from "../test/fixtures/engineStore";
import { createAudioController } from "./audio";
import { countConnectedTrackers, formatNshShortcut, setupDesktopIntegrations } from "./trayAndLifecycle";
import { formatLocalLogTimestamp } from "../pages/settings/DiagnosticsSettings";
import { NativeI18n } from "dangofbt-native";
import { APP_NAME, APP_VERSION } from "../brand";
import manifest from "../../nsh.json";
import roundedIcon from "../../assets/icons/icon-rounded.png";
import squareIcon from "../../assets/icons/icon-square.png";
import iconIcoUrl from "../../assets/icon.ico?url";
import iconIcnsUrl from "../../assets/icons/icon.icns?url";
import iconSvg from "../../assets/icons/icon.svg";
import icon32 from "../../assets/icons/32x32.png";
import icon128 from "../../assets/icons/128x128.png";

test("nsh.json selects the square icon for iPad and the rounded icon elsewhere", () => {
  expect(manifest.name).toBe(APP_NAME);
  expect(manifest.version).toBe(APP_VERSION);
  for (const os of ["windows", "macos", "linux", "android", "web"] as const) {
    expect(manifest.icon[os]).toBe("assets/icons/icon-rounded.png");
  }
  expect(manifest.icon.ios).toBe("assets/icons/icon-square.png");
  expect(squareIcon.size).toEqual({ width: 1024, height: 1024 });
  expect(manifest.ios.infoPlist.UIDeviceFamily).toEqual([2]);
  expect(roundedIcon.url).toMatch(/\.png$/);
  expect(roundedIcon.size).toEqual({ width: 512, height: 512 });
  expect(icon32.size).toEqual({ width: 32, height: 32 });
  expect(icon128.size).toEqual({ width: 128, height: 128 });
  expect(iconSvg.url).toMatch(/\.svg$/);
  expect(iconIcoUrl).toMatch(/\.ico$/);
  expect(iconIcnsUrl).toMatch(/\.icns$/);
});

test("tray actions and connected-warning disable option have English and Simplified Chinese labels", () => {
  expect(NativeI18n.format("en", "tray_menu-show")).toBe("Show");
  expect(NativeI18n.format("en", "tray_menu-hide")).toBe("Hide");
  expect(NativeI18n.format("en", "tray_menu-quit")).toBe("Quit");
  expect(NativeI18n.format("en", "exit_warning-disable")).toBe("Don't warn me again when trackers are connected");
  expect(NativeI18n.format("zh-Hans", "tray_menu-show")).toBe("显示窗口");
  expect(NativeI18n.format("zh-Hans", "tray_menu-hide")).toBe("隐藏窗口");
  expect(NativeI18n.format("zh-Hans", "tray_menu-quit")).toBe(`退出 ${APP_NAME}`);
  expect(NativeI18n.format("zh-Hans", "exit_warning-disable")).toBe("以后不再提示追踪器仍已连接");
});

test("desktop shortcut formatter and connected tracker counter", () => {
  expect(formatNshShortcut([])).toBeNull();
  expect(formatNshShortcut(["CTRL", "ALT", "SHIFT", "Y"])).toBe("ctrl+alt+shift+y");
  expect(formatNshShortcut(["SUPER", "1"])).toBe("meta+1");
  expect(countConnectedTrackers(mockStore())).toBe(1);
});

test("desktop startup registers the rounded tray icon and localized actions even when minimizeToTray is false", async () => {
  const trayCalls: (TrayOptions | null)[] = [];
  const quitModes: string[] = [];

  const app = await open("../../App.tsx", {
    platform: "windows",
    locale: "en-US",
    width: 1280,
    height: 800,
    modules: {
      "nsh/desktop": {
        "Tray.set": (options: TrayOptions | null) => {
          trayCalls.push(options);
        },
        "Application.setQuitMode": (mode: string) => {
          quitModes.push(mode);
        },
      },
    },
  });
  await app.waitFor("main-layout");

  expect(trayCalls.length).toBeGreaterThan(0);
  expect(trayCalls.every((call) => call !== null)).toBe(true);
  const latest = trayCalls[trayCalls.length - 1];
  expect(latest).not.toBeNull();

  // Verify the tray icon is the 512x512 PNG raster asset rather than an opaque SVG (which NSH tints monochrome).
  const iconAsset = latest?.icon;
  const iconUrl = typeof iconAsset === "string" ? iconAsset : iconAsset?.url ?? "";
  expect(iconUrl).toBe(roundedIcon.url);
  if (typeof iconAsset === "object" && iconAsset !== null) {
    expect(iconAsset.size).toEqual({ width: 512, height: 512 });
  }

  const labels = (latest?.menu ?? []).flatMap((item: MenuItem | null | undefined | false) =>
    item && "label" in item && typeof item.label === "string" ? [item.label] : [],
  );
  const matchingLocale = ["en", "zh-Hans", ...NativeI18n.locales()].find(
    (loc) =>
      NativeI18n.format(loc, "tray-tooltip") === latest?.tooltip
      && labels.includes(NativeI18n.format(loc, "tray_menu-show")),
  ) ?? "en";
  expect(latest?.tooltip).toBe(NativeI18n.format(matchingLocale, "tray-tooltip"));
  expect(labels).toContain(NativeI18n.format(matchingLocale, "tray_menu-show"));
  expect(labels).toContain(NativeI18n.format(matchingLocale, "tray_menu-hide"));
  expect(labels).toContain(NativeI18n.format(matchingLocale, "reset-full"));
  expect(labels).toContain(NativeI18n.format(matchingLocale, "reset-yaw"));
  expect(labels).toContain(NativeI18n.format(matchingLocale, "reset-mounting"));
  expect(labels).toContain(NativeI18n.format(matchingLocale, "tracking-unpaused"));
  expect(labels).toContain(NativeI18n.format(matchingLocale, "tray_menu-quit"));
  const quitItem = (latest?.menu ?? []).find((item: MenuItem | null | undefined | false) =>
    item && "label" in item && item.label === NativeI18n.format(matchingLocale, "tray_menu-quit"),
  );
  expect(quitItem && "destructive" in quitItem ? quitItem.destructive : false).toBe(true);
  expect(quitModes[quitModes.length - 1]).toBe("lastWindowClosed");
});

test("desktop main window closes cleanly when minimizeToTray is false and zero trackers are connected", async () => {
  const app = await open("../../App.tsx", {
    platform: "windows",
    locale: "en-US",
    width: 1280,
    height: 800,
  });
  await app.waitFor("main-layout");

  const mainWin = app.window("main");
  expect(mainWin.state()?.visible).toBe(true);
  expect(app.quit()).toBe(false);

  await mainWin.pressClose();
  await app.waitFor("id:close-confirm-dialog");
  await app.press("id:close-confirm-quit");
  await app.waitUntil(() => app.quit());
  expect(app.quit()).toBe(true);
});

test("close confirmation dialog remembers minimize preference only when checked and not cancelled", async () => {
  const app = await open("./fixtures/closePromptApp.tsx", {
    platform: "windows",
    locale: "en-US",
    width: 1280,
    height: 800,
  });
  await app.waitFor("main-layout");
  const mainWin = app.window("main");

  // 1. Toggle "Remember my choice" on then off and minimize -> dialog stays open while toggling and next close still prompts.
  await mainWin.pressClose();
  await app.waitFor("id:close-confirm-dialog");
  expect(app.shows("id:close-confirm-remember")).toBe(true);
  await app.press("id:close-confirm-remember");
  expect(app.shows("id:close-confirm-dialog")).toBe(true);
  await app.press("id:close-confirm-remember");
  expect(app.shows("id:close-confirm-dialog")).toBe(true);
  await app.press("id:close-confirm-minimize");
  await app.waitUntil(() => mainWin.state()?.visible === false);
  expect(app.quit()).toBe(false);

  await app.reopen();
  await app.waitUntil(() => mainWin.state()?.visible === true);

  // 2. Check "Remember my choice" then cancel -> preference must NOT be saved.
  await mainWin.pressClose();
  await app.waitFor("id:close-confirm-dialog");
  await app.press("id:close-confirm-remember");
  await app.press("id:close-confirm-cancel");
  await app.waitUntil(() => !app.shows("id:close-confirm-dialog"));
  expect(mainWin.state()?.visible).toBe(true);

  // 3. Close again -> dialog still opens; check "Remember my choice" and minimize -> persists "minimize".
  await mainWin.pressClose();
  await app.waitFor("id:close-confirm-dialog");
  await app.press("id:close-confirm-remember");
  await app.press("id:close-confirm-minimize");
  await app.waitUntil(() => mainWin.state()?.visible === false);
  expect(app.quit()).toBe(false);

  // 4. Re-show and press close -> hides immediately without reopening the confirmation dialog.
  await app.reopen();
  await app.waitUntil(() => mainWin.state()?.visible === true);
  await mainWin.pressClose();
  await app.waitUntil(() => mainWin.state()?.visible === false);
  expect(app.shows("id:close-confirm-dialog")).toBe(false);
  expect(app.quit()).toBe(false);
});

test("close confirmation dialog remembers quit preference when checked", async () => {
  const app = await open("./fixtures/connectedWarningFixture.tsx", {
    platform: "windows",
    locale: "en-US",
    width: 1100,
    height: 760,
    modules: {
      "nsh/desktop": {
        "Tray.set": () => {},
        "Application.setQuitMode": () => {},
        "Application.setQuitRequestOptions": () => {},
      },
    },
  });
  await app.waitFor("id:connected-warning-fixture");
  const mainWin = app.window("main");

  await app.press("id:mode-ask");
  await mainWin.pressClose();
  await app.waitFor("id:close-confirm-dialog");
  expect(app.shows("id:close-confirm-remember")).toBe(true);
  expect(app.shows("id:close-confirm-disable-warning")).toBe(false);
  await app.press("id:close-confirm-remember");
  await app.press("id:close-confirm-quit");
  await app.waitUntil(() => app.shows("id:state-quit-calls >> text:1"));
  expect(app.shows("id:state-close-behavior >> text:quit")).toBe(true);
  expect(app.shows("id:state-choose-calls >> text:quit")).toBe(true);
  expect(app.shows("id:state-disable-calls >> text:0")).toBe(true);
  expect(app.shows("id:state-warning-enabled >> text:true")).toBe(true);
});

test("connected-warning dialog hides remember-choice and only disables warning when checked on quit", async () => {
  const app = await open("./fixtures/connectedWarningFixture.tsx", {
    platform: "windows",
    locale: "en-US",
    width: 1100,
    height: 760,
    modules: {
      "nsh/desktop": {
        "Tray.set": () => {},
        "Application.setQuitMode": () => {},
        "Application.setQuitRequestOptions": () => {},
      },
    },
  });
  await app.waitFor("id:connected-warning-fixture");
  const mainWin = app.window("main");

  // 1. Connected-warning hides "Remember my choice" and shows the dedicated disable-warning checkbox.
  await mainWin.pressClose();
  await app.waitFor("id:close-confirm-dialog");
  expect(app.shows("id:close-confirm-remember")).toBe(false);
  expect(app.shows("id:close-confirm-disable-warning")).toBe(true);
  expect(app.shows("id:close-confirm-minimize")).toBe(true);

  // Even a direct programmatic call to setClosePromptRemember(true) is ignored on connected-warning.
  await app.host.send("try-set-remember");

  // Checking disable-warning and cancelling must NOT persist anything.
  await app.press("id:close-confirm-disable-warning");
  await app.press("id:close-confirm-cancel");
  await app.waitUntil(() => !app.shows("id:close-confirm-dialog"));
  expect(app.shows("id:state-remember-value >> text:false")).toBe(true);
  expect(app.shows("id:state-warning-enabled >> text:true")).toBe(true);
  expect(app.shows("id:state-disable-calls >> text:0")).toBe(true);
  expect(app.shows("id:state-choose-count >> text:0")).toBe(true);

  // 2. Checking disable-warning and minimizing hides the window without disabling warning or overwriting closeBehavior.
  await mainWin.pressClose();
  await app.waitFor("id:close-confirm-dialog");
  await app.press("id:close-confirm-disable-warning");
  await app.press("id:close-confirm-minimize");
  await app.waitUntil(() => mainWin.state()?.visible === false);

  // 3. Reopen, verify nothing was persisted on minimize, then check disable-warning and quit -> persists false and quits.
  await app.reopen();
  await app.waitUntil(() => mainWin.state()?.visible === true);
  expect(app.shows("id:state-warning-enabled >> text:true")).toBe(true);
  expect(app.shows("id:state-disable-calls >> text:0")).toBe(true);
  expect(app.shows("id:state-close-behavior >> text:quit")).toBe(true);
  expect(app.shows("id:state-choose-count >> text:0")).toBe(true);
  await mainWin.pressClose();
  await app.waitFor("id:close-confirm-dialog");
  expect(app.shows("id:close-confirm-remember")).toBe(false);
  await app.press("id:close-confirm-disable-warning");
  await app.press("id:close-confirm-quit");
  await app.waitUntil(() => app.shows("id:state-quit-calls >> text:1"));
  expect(app.shows("id:state-warning-enabled >> text:false")).toBe(true);
  expect(app.shows("id:state-disable-calls >> text:1")).toBe(true);
  expect(app.shows("id:state-close-behavior >> text:quit")).toBe(true);
  expect(app.shows("id:state-choose-count >> text:0")).toBe(true);
});

test("connected-warning dialog supports disabling warning from tray quit and OS quitRequest, and cancels pending quitRequest on minimize or re-entry", async () => {
  let cancelQuitRequests = 0;

  const app = await open("./fixtures/connectedWarningFixture.tsx", {
    platform: "windows",
    locale: "en-US",
    width: 1100,
    height: 760,
    modules: {
      "nsh/desktop": {
        "Tray.set": () => {},
        "Application.setQuitMode": () => {},
        "Application.setQuitRequestOptions": () => {},
        "Application.cancelQuitRequest": () => {
          cancelQuitRequests += 1;
        },
      },
    },
  });
  await app.waitFor("id:connected-warning-fixture");
  const mainWin = app.window("main");

  // 1. OS quitRequest opens connected-warning; a re-entrant quitRequest while open cancels immediately.
  await app.quitRequest();
  await app.waitFor("id:close-confirm-dialog");
  expect(app.shows("id:close-confirm-remember")).toBe(false);
  expect(app.shows("id:close-confirm-disable-warning")).toBe(true);
  await app.quitRequest();
  expect(cancelQuitRequests).toBe(1);
  await app.press("id:close-confirm-cancel");
  await app.waitUntil(() => !app.shows("id:close-confirm-dialog"));
  expect(cancelQuitRequests).toBe(2);
  expect(app.shows("id:state-warning-enabled >> text:true")).toBe(true);
  expect(app.shows("id:state-choose-count >> text:0")).toBe(true);

  // 2. When closeBehavior is "minimize", OS quitRequest allows minimize (cancelling quitRequest without persisting)
  //    and pressing window close while the prompt is open cancels the pending quitRequest before hiding.
  await app.press("id:mode-minimize");
  await app.quitRequest();
  await app.waitFor("id:close-confirm-dialog");
  expect(app.shows("id:close-confirm-minimize")).toBe(true);
  await app.press("id:close-confirm-disable-warning");
  await app.press("id:close-confirm-minimize");
  await app.waitUntil(() => mainWin.state()?.visible === false);
  expect(cancelQuitRequests).toBe(3);
  await app.reopen();
  await app.waitUntil(() => mainWin.state()?.visible === true);
  expect(app.shows("id:state-warning-enabled >> text:true")).toBe(true);
  expect(app.shows("id:state-disable-calls >> text:0")).toBe(true);
  expect(app.shows("id:state-choose-count >> text:0")).toBe(true);

  await app.quitRequest();
  await app.waitFor("id:close-confirm-dialog");
  await mainWin.pressClose();
  await app.waitUntil(() => mainWin.state()?.visible === false);
  expect(cancelQuitRequests).toBe(4);
  await app.reopen();
  await app.waitUntil(() => mainWin.state()?.visible === true);
  expect(app.shows("id:close-confirm-dialog")).toBe(false);

  // 3. When choose dialog is already open, an OS quitRequest cancels immediately and preserves choose.
  await app.press("id:mode-ask");
  await mainWin.pressClose();
  await app.waitFor("id:close-confirm-dialog");
  expect(app.shows("id:close-confirm-remember")).toBe(true);
  await app.quitRequest();
  expect(cancelQuitRequests).toBe(5);
  expect(app.shows("id:close-confirm-remember")).toBe(true);
  await app.press("id:close-confirm-cancel");
  await app.waitUntil(() => !app.shows("id:close-confirm-dialog"));

  // 4. OS quitRequest -> check disable-warning -> confirm quit disables warning without cancelling quitRequest.
  await app.press("id:mode-quit");
  await app.quitRequest();
  await app.waitFor("id:close-confirm-dialog");
  expect(app.shows("id:close-confirm-remember")).toBe(false);
  expect(app.shows("id:close-confirm-disable-warning")).toBe(true);
  await app.press("id:close-confirm-disable-warning");
  await app.press("id:close-confirm-quit");
  await app.waitUntil(() => app.shows("id:state-quit-calls >> text:1"));
  expect(cancelQuitRequests).toBe(5);
  expect(app.shows("id:state-warning-enabled >> text:false")).toBe(true);
  expect(app.shows("id:state-disable-calls >> text:1")).toBe(true);
  expect(app.shows("id:state-choose-count >> text:0")).toBe(true);

  // 5. Re-enable warning in a fresh integration instance, then verify Tray Quit hides minimize button
  //    and persists connectedTrackersWarning = false when checked + quit.
  await app.press("id:enable-warning");
  await app.press("id:restart-session");
  await app.press("id:trigger-tray-quit");
  await app.waitFor("id:close-confirm-dialog");
  expect(app.shows("id:close-confirm-remember")).toBe(false);
  expect(app.shows("id:close-confirm-minimize")).toBe(false);
  expect(app.shows("id:close-confirm-disable-warning")).toBe(true);
  await app.press("id:close-confirm-disable-warning");
  await app.press("id:close-confirm-quit");
  await app.waitUntil(() => app.shows("id:state-quit-calls >> text:2"));
  expect(app.shows("id:state-warning-enabled >> text:false")).toBe(true);
  expect(app.shows("id:state-disable-calls >> text:2")).toBe(true);
  expect(app.shows("id:state-choose-count >> text:0")).toBe(true);
});

test("connected-warning quit without checking disable-warning keeps warning enabled and skips prompt once disabled", async () => {
  const app = await open("./fixtures/connectedWarningFixture.tsx", {
    platform: "windows",
    locale: "en-US",
    width: 1100,
    height: 760,
    modules: {
      "nsh/desktop": {
        "Tray.set": () => {},
        "Application.setQuitMode": () => {},
        "Application.setQuitRequestOptions": () => {},
      },
    },
  });
  await app.waitFor("id:connected-warning-fixture");
  const mainWin = app.window("main");

  // 1. Unchecked quit keeps connectedTrackersWarning enabled (and setClosePromptRemember is ignored).
  await mainWin.pressClose();
  await app.waitFor("id:close-confirm-dialog");
  expect(app.shows("id:close-confirm-remember")).toBe(false);
  expect(app.shows("id:close-confirm-disable-warning")).toBe(true);
  await app.press("id:close-confirm-quit");
  await app.waitUntil(() => app.shows("id:state-quit-calls >> text:1"));
  expect(app.shows("id:state-disable-calls >> text:0")).toBe(true);
  expect(app.shows("id:state-warning-enabled >> text:true")).toBe(true);

  // 2. In a fresh session with the same preferences, closing still warns; checking disable-warning + quit persists false.
  await app.press("id:restart-session");
  await mainWin.pressClose();
  await app.waitFor("id:close-confirm-dialog");
  await app.press("id:close-confirm-disable-warning");
  await app.press("id:close-confirm-quit");
  await app.waitUntil(() => app.shows("id:state-quit-calls >> text:2"));
  expect(app.shows("id:state-disable-calls >> text:1")).toBe(true);
  expect(app.shows("id:state-warning-enabled >> text:false")).toBe(true);

  // 3. In the next session, warning is disabled so closing quits directly without reopening the dialog.
  await app.press("id:restart-session");
  await mainWin.pressClose();
  await app.waitUntil(() => app.shows("id:state-quit-calls >> text:3"));
  expect(app.shows("id:close-confirm-dialog")).toBe(false);
});

test("formatLocalLogTimestamp converts UTC/offset timestamps to local time and preserves timezone-less strings", () => {
  expect(formatLocalLogTimestamp("")).toBe("");
  expect(formatLocalLogTimestamp("2026-11-28 10:00:00")).toBe("2026-11-28 10:00:00");
  const iso = formatLocalLogTimestamp("2026-11-28T12:00:00.123Z");
  expect(iso).toMatch(/^\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}\.123$/);
  const ext = formatLocalLogTimestamp("2026-11-28 12:00:00.123456+0000");
  expect(ext).toBe(iso);
  const noMs = formatLocalLogTimestamp("2026-11-28T12:00:00Z", false);
  expect(noMs).toMatch(/^\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}$/);
});

test("SteamVR overlay and calibration guide can each run on their own", async () => {
  const app = await open("./fixtures/steamvrLifecycleFixture.tsx", {
    platform: "linux",
    width: 1100,
    height: 1800,
  });
  const overlay = `label:${NativeI18n.format("en", "settings-interface-behavior-steamvr_overlay")}`;
  const guide = `label:${NativeI18n.format("en", "settings-interface-behavior-steamvr_calibration_guide")}`;
  await app.waitFor(guide);
  expect(app.accessibility(overlay)?.checked).toBe("true");
  expect(app.accessibility(guide)?.checked).toBe("true");
  await app.press(overlay);
  await app.waitUntil(() => app.accessibility(overlay)?.checked === "false");
  expect(app.accessibility(guide)?.checked).toBe("true");
  await app.press(guide);
  await app.waitUntil(() => app.accessibility(guide)?.checked === "false");
  expect(app.accessibility(overlay)?.checked).toBe("false");
  await app.press(overlay);
  await app.waitUntil(() => app.accessibility(overlay)?.checked === "true");
  expect(app.accessibility(guide)?.checked).toBe("false");
});

test("SteamVR offline alerts retain the HID opt-in and leave low battery alerts independent", async () => {
  const app = await open("./fixtures/steamvrLifecycleFixture.tsx", { platform: "windows", width: 1100, height: 1800 });
  const overlay = `label:${NativeI18n.format("en", "settings-interface-behavior-steamvr_overlay")}`;
  const alerts = `label:${NativeI18n.format("en", "settings-interface-behavior-steamvr_tracker_alerts")}`;
  const hid = `label:${NativeI18n.format("en", "settings-interface-behavior-steamvr_hid_tracker_alerts")}`;
  const battery = `label:${NativeI18n.format("en", "settings-interface-behavior-steamvr_low_battery_alerts")}`;
  await app.waitFor(hid);
  expect(app.accessibility(alerts)?.checked).toBe("true");
  expect(app.accessibility(hid)?.checked).toBe("false");
  await app.press(hid);
  await app.waitUntil(() => app.accessibility(hid)?.checked === "true");
  await app.press(alerts);
  await app.waitUntil(() => !app.shows(hid));
  expect(app.accessibility(battery)?.checked).toBe("true");
  await app.press(battery);
  await app.waitUntil(() => app.accessibility(battery)?.checked === "false");
  expect(app.accessibility(alerts)?.checked).toBe("false");
  await app.press(overlay);
  await app.waitUntil(() => !app.shows(alerts));
  expect(app.shows(battery)).toBe(false);
  await app.press(overlay);
  await app.waitFor(alerts);
  expect(app.accessibility(alerts)?.checked).toBe("false");
  expect(app.shows(hid)).toBe(false);
  await app.press(alerts);
  await app.waitUntil(() => app.accessibility(hid)?.checked === "true");
  expect(app.accessibility(battery)?.checked).toBe("false");
});

test("macOS omits SteamVR overlay controls", async () => {
  const app = await open("./fixtures/steamvrLifecycleFixture.tsx", { platform: "macos", width: 1100, height: 1800 });
  await app.waitFor(`label:${NativeI18n.format("en", "settings-interface-behavior-close_with_steamvr")}`);
  expect(app.shows(`label:${NativeI18n.format("en", "settings-interface-behavior-steamvr_overlay")}`)).toBe(false);
  expect(app.shows(`label:${NativeI18n.format("en", "settings-interface-behavior-steamvr_tracker_alerts")}`)).toBe(false);
  expect(app.shows(`label:${NativeI18n.format("en", "settings-interface-behavior-steamvr_hid_tracker_alerts")}`)).toBe(false);
  expect(app.shows(`label:${NativeI18n.format("en", "settings-interface-behavior-steamvr_low_battery_alerts")}`)).toBe(false);
  expect(app.shows(`label:${NativeI18n.format("en", "settings-interface-behavior-steamvr_calibration_guide")}`)).toBe(false);
});

test("closeWithSteamVr quits directly on SteamVR exit even with connected trackers and minimizeToTray, without retroactive quit", async () => {
  let quitCalls = 0;
  const app = await open("./fixtures/steamvrLifecycleFixture.tsx", {
    platform: "windows",
    locale: "en-US",
    width: 1100,
    height: 760,
    modules: {
      "nsh/desktop": {
        "Tray.set": () => {},
        "Application.setQuitMode": () => {},
        "Application.setQuitRequestOptions": () => {},
        "Application.quit": () => { quitCalls += 1; },
      },
    },
  });

  await app.waitFor("id:behavior-settings-fixture");
  const startLabel = NativeI18n.format("en", "settings-interface-behavior-start_with_steamvr");
  const closeLabel = NativeI18n.format("en", "settings-interface-behavior-close_with_steamvr");
  expect(app.shows(`text:${startLabel}`)).toBe(true);
  expect(app.shows(`text:${closeLabel}`)).toBe(true);

  // SteamVR exit while closeWithSteamVr is disabled must NOT quit, and enabling afterwards must NOT retroactively quit.
  await app.press("id:emit-steamvr-exit");
  await app.wait(20);
  expect(quitCalls).toBe(0);
  expect(app.shows("id:before-quit-count >> text:0")).toBe(true);

  await app.press("id:toggle-close-with-steamvr");
  await app.wait(20);
  expect(quitCalls).toBe(0);
  expect(app.shows("id:before-quit-count >> text:0")).toBe(true);

  // Next SteamVR exit awaits deferred driver reconciliation (`beforeSteamVrClose`) BEFORE `beforeQuit` and `Application.quit()`.
  await app.press("id:emit-steamvr-exit");
  await app.waitFor("text:driver-start");
  expect(quitCalls).toBe(0);
  expect(app.shows("id:before-quit-count >> text:0")).toBe(true);

  await app.press("id:finish-driver-sync");
  await app.waitUntil(() => quitCalls === 1);
  expect(app.shows("id:before-quit-count >> text:1")).toBe(true);
  expect(app.shows("id:lifecycle-events >> text:driver-start,driver-done,before-quit")).toBe(true);

  // Hiding unsupported SteamVR lifecycle removes both Behavior controls cleanly.
  await app.press("id:toggle-steamvr-supported");
  await app.waitUntil(() => !app.shows(`text:${startLabel}`));
  expect(app.shows(`text:${closeLabel}`)).toBe(false);
});

test("quitForCommittedUpdate runs beforeQuit at most once and still quits even if beforeQuit rejects", async () => {
  const store = mockStore();
  const audio = createAudioController({ enabled: () => false, volumePercent: () => 0 });
  let beforeQuitCalls = 0;
  let quitCalls = 0;

  const handle = setupDesktopIntegrations({
    store,
    audio,
    getWindow: () => null,
    minimizeToTray: () => false,
    connectedTrackersWarning: () => false,
    shortcuts: () => [],
    shortcutRecording: () => false,
    resetDelaysMs: () => ({ full: 0, yaw: 0, mounting: 0 }),
    beforeQuit: async () => {
      beforeQuitCalls += 1;
      throw new Error("server drain interrupted");
    },
    quitApp: () => {
      quitCalls += 1;
    },
  });

  // Committed handoff is irreversible: shutdown errors are swallowed so Application.quit() always runs,
  // and subsequent calls are ignored by the shared quitting guard.
  await handle.quitForCommittedUpdate();
  expect(beforeQuitCalls).toBe(1);
  expect(quitCalls).toBe(1);

  await handle.quitForCommittedUpdate();
  expect(beforeQuitCalls).toBe(1);
  expect(quitCalls).toBe(1);

  handle.dispose();
  store.dispose();
});

test("restartApp enforces dev mode, blockers, update busy, connected tracker confirm, post-confirm recheck, and single shutdown", async () => {
  const store = mockStore();
  store.applyDelta({
    initial: true,
    profileEpoch: 1,
    updatedTrackers: [
      {
        key: { slot: 1, generation: 1 },
        rowRevision: 1,
        identity: { kind: "Persistent", hardwareId: { kind: "Driver", hardwareId: "t1" } },
        status: { kind: "Active", status: "Ok" },
        tps: 90,
      },
    ],
    removedTrackers: [],
    dongles: [],
  });
  const audio = createAudioController({ enabled: () => false, volumePercent: () => 0 });

  let canRestart = false;
  let updateBusy = false;
  let blockers = {
    firmwareFlashing: false,
    bvhRecording: false,
    motionRecording: false,
    calibrating: false,
    steamvrRunning: true,
    connectedTrackers: 1,
  };
  let confirmCounts: number[] = [];
  let confirmAnswer = false;
  let mutateDuringConfirm: (() => void) | null = null;
  let failBeforeQuit = false;
  let beforeQuitCalls = 0;
  let restartCalls = 0;
  let quitCalls = 0;
  let waitBeforeQuitGate: Promise<void> | null = null;
  let waitBlockerGate: Promise<void> | null = null;

  const handle = setupDesktopIntegrations({
    store,
    audio,
    getWindow: () => null,
    minimizeToTray: () => false,
    connectedTrackersWarning: () => true,
    shortcuts: () => [],
    shortcutRecording: () => false,
    resetDelaysMs: () => ({ full: 0, yaw: 0, mounting: 0 }),
    canRestart: () => canRestart,
    isAppUpdateBusy: () => updateBusy,
    readActivityBlockers: async () => {
      if (waitBlockerGate) await waitBlockerGate;
      return { ...blockers };
    },
    confirmConnectedRestart: async (count) => {
      confirmCounts.push(count);
      mutateDuringConfirm?.();
      return confirmAnswer;
    },
    beforeQuit: async () => {
      beforeQuitCalls += 1;
      if (failBeforeQuit) throw new Error("shutdown timed out");
      if (waitBeforeQuitGate) await waitBeforeQuitGate;
    },
    restartApp: () => {
      restartCalls += 1;
    },
    quitApp: () => {
      quitCalls += 1;
    },
  });

  // 1. Dev mode refuses to exit/restart.
  await expect(handle.restartApp()).rejects.toThrow("settings-plugins-runtime-dev_restart_hint");
  expect(beforeQuitCalls).toBe(0);
  expect(restartCalls).toBe(0);

  // 2. Active app update blocks restart.
  canRestart = true;
  updateBusy = true;
  await expect(handle.restartApp()).rejects.toThrow("settings-plugins-restart-blocked_update");
  updateBusy = false;

  // 3. Firmware flashing blocks restart (SteamVR alone does NOT block plugin restart).
  blockers.firmwareFlashing = true;
  await expect(handle.restartApp()).rejects.toThrow("settings-about-updates-blocked");
  blockers.firmwareFlashing = false;

  // 4. Connected tracker cancel uses fresh connectedTrackers count (3, not stale mirror 1)
  // and concurrent calls during async blocker query are deduplicated by restartInFlight.
  blockers.connectedTrackers = 3;
  confirmAnswer = false;
  let releaseBlocker!: () => void;
  waitBlockerGate = new Promise<void>((resolve) => { releaseBlocker = resolve; });
  const slowFirst = handle.restartApp();
  const overlappedSecond = handle.restartApp();
  expect(await overlappedSecond).toBe(false);
  releaseBlocker();
  waitBlockerGate = null;
  expect(await slowFirst).toBe(false);
  expect(confirmCounts).toEqual([3]);
  expect(beforeQuitCalls).toBe(0);
  expect(restartCalls).toBe(0);

  // 5. Blocker starting while confirmation dialog is open is caught on post-confirm re-check.
  confirmAnswer = true;
  mutateDuringConfirm = () => {
    blockers.bvhRecording = true;
  };
  await expect(handle.restartApp()).rejects.toThrow("settings-about-updates-blocked");
  expect(beforeQuitCalls).toBe(0);
  expect(restartCalls).toBe(0);
  mutateDuringConfirm = null;
  blockers.bvhRecording = false;

  // 6. beforeQuit failure surfaces error without calling restartApp() or quitApp().
  failBeforeQuit = true;
  await expect(handle.restartApp()).rejects.toThrow("shutdown timed out");
  expect(beforeQuitCalls).toBe(1);
  expect(restartCalls).toBe(0);
  expect(quitCalls).toBe(0);
  failBeforeQuit = false;

  // 7. Concurrent restartApp calls share the quitting guard: shutdown runs once, restartApp once, quitApp never.
  let releaseBeforeQuit!: () => void;
  waitBeforeQuitGate = new Promise<void>((resolve) => { releaseBeforeQuit = resolve; });
  const first = handle.restartApp();
  const second = handle.restartApp();
  expect(await second).toBe(false);
  releaseBeforeQuit();
  waitBeforeQuitGate = null;
  expect(await first).toBe(true);
  expect(beforeQuitCalls).toBe(2);
  expect(restartCalls).toBe(1);
  expect(quitCalls).toBe(0);

  handle.dispose();
  store.dispose();
});
