import { signal, View } from "nsh";
import { NativeI18n } from "dangofbt-native";
import { expect, test } from "nsh/test";
import { getPlatformCapabilities } from "../lib/platformCapabilities";
import {
  quickCommandPluginEntries,
  registerDevicesWorkspaceTab,
  registerQuickCommand,
  unregisterPluginByOwner,
} from "../lib/plugins";
import {
  buildPluginQuickCommandIndex,
  buildSearchDestinationsIndex,
  filterIndexedDestinations,
  getSettingsSearchDestinations,
  SETTINGS_SEARCH_DESTINATIONS,
} from "./QuickSearchDialog";

test("QuickSearch indexes new settings, sections, and top-level pages", () => {
  const desktopCaps = getPlatformCapabilities("windows", "desktop");
  const destinations = getSettingsSearchDestinations(desktopCaps);
  const indexed = buildSearchDestinationsIndex(destinations, (key) => NativeI18n.format("en", key));

  const cases: readonly (readonly [string, string])[] = [
    ["Remote receivers", "/settings/remote-receivers"],
    ["Motion redundancy", "/settings/remote-receivers"],
    ["App updates", "/settings/about"],
    ["Subscribed channel", "/settings/about"],
    ["SlimeNRF firmware", "/settings/about"],
    ["About", "/settings/about"],
    ["Controller tracking fallback", "/settings/driver"],
    ["Smooth handover", "/settings/driver"],
    ["Step mounting algorithm", "/settings/resets"],
    ["Right lower leg (standing)", "/settings/tracking"],
    ["Custom fallback fonts", "/settings/appearance"],
    ["Date format", "/settings/appearance"],
    ["Gamepad navigation", "/settings/behavior"],
    ["Tracker offline alerts", "/settings/behavior"],
    ["Include HID trackers", "/settings/behavior"],
    [NativeI18n.format("en", "settings-interface-behavior-steamvr_low_battery_alerts"), "/settings/behavior"],
    ["Custom feedback sounds", "/settings/behavior"],
    ["Show right panel", "/settings/home"],
    ["Setup Wizard", "/onboarding/home"],
    ["Tracker Assignment", "/onboarding/trackers-assign"],
    ["Firmware update", "/firmware-update"],
    ["Recordings", "/recordings"],
    ["VR mode", "/vr-mode"],
    ["Game offsets", "/onboarding/body-proportions/game-offsets"],
    ["Torso length", "/onboarding/body-proportions/game-offsets"],
    ["Foot output position", "/onboarding/body-proportions/game-offsets"],
  ];

  for (const [query, expectedRoute] of cases) {
    const hits = filterIndexedDestinations(indexed, query);
    expect(hits.some((entry) => entry.route === expectedRoute)).toBe(true);
  }
  expect(destinations.some((entry) => (entry.route as string) === "/settings/game-offsets")).toBe(false);

  // AutoBone and dev-only avatar alignment options are hidden unless Developer Mode is enabled.
  expect(destinations.some((entry) => entry.route === "/onboarding/body-proportions/auto")).toBe(false);
  expect(SETTINGS_SEARCH_DESTINATIONS.some((entry) => entry.route === "/onboarding/body-proportions/auto")).toBe(false);
  for (const hiddenKey of [
    "game-offsets-leg-length",
    "game-offsets-shoulder-width",
    "game-offsets-hip-width",
    "game-offsets-hip-anchor",
    "game-offsets-hip-position",
    "game-offsets-points-enabled",
  ]) {
    expect(destinations.some((entry) => entry.highlightKey === hiddenKey)).toBe(false);
  }

  const devDestinations = getSettingsSearchDestinations(desktopCaps, true);
  const devIndexed = buildSearchDestinationsIndex(devDestinations, (key) => NativeI18n.format("en", key));
  expect(filterIndexedDestinations(devIndexed, "Measure your body").some((e) => e.route === "/onboarding/body-proportions/auto")).toBe(true);
  expect(devDestinations.some((entry) => entry.highlightKey === "game-offsets-leg-length")).toBe(true);
  expect(devDestinations.some((entry) => entry.highlightKey === "game-offsets-points-enabled")).toBe(true);
});

test("QuickSearch opens mocap controls before pages that only mention VMC", () => {
  for (const caps of [getPlatformCapabilities("windows", "desktop"), getPlatformCapabilities("android", "phone")]) {
    const destinations = getSettingsSearchDestinations(caps);
    for (const locale of ["en", "zh-Hans"]) {
      const t = (key: string) => NativeI18n.format(locale, key);
      const indexed = buildSearchDestinationsIndex(destinations, t);
      for (const query of [locale === "en" ? "mocap" : "动捕", "BVH", "VMC"]) {
        expect(filterIndexedDestinations(indexed, query)[0]?.route).toBe("/settings/osc/vmc");
      }
      for (const key of ["settings-general-fk_settings-self_localization-title", "settings-interface-behavior-bvh_directory"]) {
        const hit = filterIndexedDestinations(indexed, t(key))[0];
        expect(hit?.route).toBe("/settings/osc/vmc");
        expect(hit?.highlightLabel).toBe(t(key));
      }
    }
  }
});

test("QuickSearch matches device aliases independently of the display language", () => {
  const owner = "test.qs.aliases";
  registerDevicesWorkspaceTab({
    id: `${owner}.calibration`,
    pluginId: owner,
    value: "calibration",
    label: "Calibration",
    render: () => <View />,
  });
  registerDevicesWorkspaceTab({
    id: `${owner}.dev-tools`,
    pluginId: owner,
    value: "dev-tools",
    label: "Dev Tools",
    render: () => <View />,
  });
  try {
    const destinations = getSettingsSearchDestinations(getPlatformCapabilities("windows", "desktop"), true);
    const cases = [
      ["/devices", "pairing", "receiver", "channel", "RSSI scan"],
      ["/devices/calibration", "ZRO", "accel", "gyro sensitivity", "magnetometer", "T-Cal"],
      ["/devices/firmware", "ESB OTA", "UF2", "OpenDFU", "bootloader"],
      ["/devices/dev-tools", ".hidlog", ".slimecap", "VQF replay"],
    ] as const;

    for (const locale of ["en", "zh-Hans"]) {
      const indexed = buildSearchDestinationsIndex(destinations, (key) => NativeI18n.format(locale, key));
      for (const [route, ...queries] of cases) {
        for (const query of queries) {
          expect(filterIndexedDestinations(indexed, query).some((hit) => hit.route === route)).toBe(true);
        }
      }
    }
  } finally {
    unregisterPluginByOwner(owner);
  }
});

test("QuickSearch gates device tools by extension tab availability, mode, and platform even for custom destinations", () => {
  const owner = "test.qs.gating";
  const calVisible = signal(true);
  const devVisible = signal(true);
  expect(SETTINGS_SEARCH_DESTINATIONS.some((entry) => entry.route === "/devices/dev-tools")).toBe(false);
  expect(SETTINGS_SEARCH_DESTINATIONS.some((entry) => entry.route === "/devices/calibration")).toBe(false);

  const platforms = [
    getPlatformCapabilities("windows", "desktop"),
    getPlatformCapabilities("linux", "desktop"),
    getPlatformCapabilities("macos", "desktop"),
    getPlatformCapabilities("android", "phone"),
    getPlatformCapabilities("ios", "pad"),
  ];

  // Without extension-provided tabs, neither /devices/calibration nor /devices/dev-tools is advertised.
  for (const caps of platforms) {
    const withoutTabs = getSettingsSearchDestinations(caps, true);
    expect(withoutTabs.some((entry) => entry.route === "/devices/calibration")).toBe(false);
    expect(withoutTabs.some((entry) => entry.route === "/devices/dev-tools")).toBe(false);
  }

  registerDevicesWorkspaceTab({
    id: `${owner}.calibration`,
    pluginId: owner,
    value: "calibration",
    label: "Calibration",
    visible: () => calVisible(),
    render: () => <View />,
  });
  registerDevicesWorkspaceTab({
    id: `${owner}.dev-tools`,
    pluginId: owner,
    value: "dev-tools",
    label: "Dev Tools",
    visible: () => devVisible(),
    render: () => <View />,
  });

  try {
    const overrides = getSettingsSearchDestinations(getPlatformCapabilities("windows", "desktop"), true);
    for (const caps of platforms) {
      const desktop = !caps.isMobile;
      const defaults = getSettingsSearchDestinations(caps);
      for (const route of ["/devices", "/devices/calibration", "/devices/firmware", "/firmware-update"]) {
        expect(defaults.filter((entry) => entry.route === route).length).toBe(1);
      }
      expect(defaults.filter((entry) => entry.route === "/settings/firmware-tool").length).toBe(desktop ? 1 : 0);
      for (const source of [undefined, overrides]) {
        const disabled = getSettingsSearchDestinations(caps, undefined, source);
        const enabled = getSettingsSearchDestinations(caps, true, source);
        expect(disabled.some((entry) => entry.route === "/devices/dev-tools")).toBe(false);
        expect(enabled.some((entry) => entry.route === "/devices/dev-tools")).toBe(desktop);
        expect(enabled.some((entry) => entry.route === "/settings/firmware-tool")).toBe(desktop || source !== undefined);
      }
    }

    // Hiding either tab dynamically removes its destination from QuickSearch.
    const desktopCaps = getPlatformCapabilities("windows", "desktop");
    calVisible.set(false);
    expect(getSettingsSearchDestinations(desktopCaps, true).some((entry) => entry.route === "/devices/calibration")).toBe(false);
    expect(getSettingsSearchDestinations(desktopCaps, true).some((entry) => entry.route === "/devices/dev-tools")).toBe(true);
    devVisible.set(false);
    expect(getSettingsSearchDestinations(desktopCaps, true).some((entry) => entry.route === "/devices/dev-tools")).toBe(false);
  } finally {
    unregisterPluginByOwner(owner);
  }
});

test("getSettingsSearchDestinations filters platform-specific routes and keywords", () => {
  const desktop = getSettingsSearchDestinations(getPlatformCapabilities("windows", "desktop"));
  const android = getSettingsSearchDestinations(getPlatformCapabilities("android", "phone"));
  const ios = getSettingsSearchDestinations(getPlatformCapabilities("ios", "pad"));
  const mac = getSettingsSearchDestinations(getPlatformCapabilities("macos", "desktop"));

  for (const destinations of [mac, android, ios]) {
    expect(destinations.some((d) => d.titleKey === "settings-interface-behavior-steamvr_tracker_alerts")).toBe(false);
    expect(destinations.some((d) => d.titleKey === "settings-interface-behavior-steamvr_hid_tracker_alerts")).toBe(false);
    expect(destinations.some((d) => d.titleKey === "settings-interface-behavior-steamvr_low_battery_alerts")).toBe(false);
  }

  expect(desktop.some((d) => d.route === "/settings/remote-receivers")).toBe(true);
  expect(android.some((d) => d.route === "/settings/remote-receivers")).toBe(true);
  expect(ios.some((d) => d.route === "/settings/remote-receivers")).toBe(false);

  for (const destinations of [desktop, android, ios]) {
    expect(destinations.find((d) => d.route === "/settings/about" && !d.id)?.titleKey).toBe("settings-sidebar-about_updates");
    const indexed = buildSearchDestinationsIndex(destinations, (key) => NativeI18n.format("en", key));
    expect(filterIndexedDestinations(indexed, "Check for updates").some((hit) => hit.route === "/settings/about")).toBe(true);
  }

  expect(desktop.some((d) => d.id === "/settings/home#settings-home-sidebar")).toBe(true);
  expect(android.some((d) => d.id === "/settings/home#settings-home-sidebar")).toBe(false);
  expect(desktop.some((d) => d.id === "/settings/home#settings-home-sidebar_layout")).toBe(true);
  expect(android.some((d) => d.id === "/settings/home#settings-home-sidebar_layout")).toBe(false);
  expect(desktop.some((d) => d.id === "/settings/home#settings-home-preview_height")).toBe(true);
  expect(android.some((d) => d.id === "/settings/home#settings-home-preview_height")).toBe(false);
  expect(desktop.some((d) => d.id === "/settings/remote-receivers#hid-forward-battery")).toBe(false);
  expect(android.some((d) => d.id === "/settings/remote-receivers#hid-forward-battery")).toBe(true);
  expect(desktop.some((d) => d.id === "/settings/behavior#settings-interface-behavior-close_behavior")).toBe(true);
  expect(android.some((d) => d.id === "/settings/behavior#settings-interface-behavior-close_behavior")).toBe(false);
  expect(ios.some((d) => d.id === "/settings/trackers#settings-ipad-hid-title")).toBe(true);
  expect(android.some((d) => d.id === "/settings/behavior#android-notification-permission-title")).toBe(true);

  // Desktop maintenance indexes SteamVR drivers/shortcuts/export/import; mobile indexes backup-only copy without SteamVR or export.
  expect(desktop.find((d) => d.route === "/settings/maintenance" && !d.id)?.titleKey).toBe("settings-sidebar-maintenance");
  expect(desktop.some((d) => d.id === "/settings/maintenance#settings-maintenance-backup-export")).toBe(true);
  expect(desktop.some((d) => d.id === "/settings/maintenance#settings-maintenance-driver-title")).toBe(true);
  for (const mobile of [android, ios]) {
    const entry = mobile.find((d) => d.route === "/settings/maintenance" && !d.id);
    expect(entry?.titleKey).toBe("settings-maintenance-backup-mobile_title");
    expect(entry?.descriptionKey).toBe("settings-maintenance-backup-mobile_description");
    expect(mobile.some((d) => d.id === "/settings/maintenance#settings-maintenance-backup-import")).toBe(true);
    expect(mobile.some((d) => d.id === "/settings/maintenance#settings-maintenance-backup-export")).toBe(false);
    expect(mobile.some((d) => d.id === "/settings/maintenance#settings-maintenance-driver-title")).toBe(false);
    const mobileIndexed = buildSearchDestinationsIndex(mobile, (key) => NativeI18n.format("en", key));
    expect(filterIndexedDestinations(mobileIndexed, "SteamVR").some((hit) => hit.route === "/settings/maintenance")).toBe(false);
    expect(filterIndexedDestinations(mobileIndexed, "backup").some((hit) => hit.route === "/settings/maintenance")).toBe(true);
  }
});

test("every FTL key referenced by QuickSearch destinations resolves cleanly in en catalog", () => {
  const owner = "test.qs.ftl";
  registerDevicesWorkspaceTab({
    id: `${owner}.calibration`,
    pluginId: owner,
    value: "calibration",
    label: "Calibration",
    render: () => <View />,
  });
  registerDevicesWorkspaceTab({
    id: `${owner}.dev-tools`,
    pluginId: owner,
    value: "dev-tools",
    label: "Dev Tools",
    render: () => <View />,
  });
  try {
    const allDestinations = [
      ...SETTINGS_SEARCH_DESTINATIONS,
      ...getSettingsSearchDestinations(getPlatformCapabilities("windows", "desktop"), true),
      ...getSettingsSearchDestinations(getPlatformCapabilities("android", "phone")),
      ...getSettingsSearchDestinations(getPlatformCapabilities("ios", "pad")),
    ];
    const keys = new Set<string>();
    for (const destination of allDestinations) {
      keys.add(destination.titleKey);
      keys.add(destination.descriptionKey);
      if (destination.highlightKey) keys.add(destination.highlightKey);
      for (const kw of destination.keywordKeys ?? []) keys.add(kw);
    }

    const missing: string[] = [];
    const unresolvedVars: string[] = [];
    for (const key of keys) {
      const formatted = NativeI18n.format("en", key);
      if (formatted === key || formatted.trim().length === 0) {
        missing.push(key);
      } else if (/\{\s*\$/.test(formatted)) {
        unresolvedVars.push(`${key} => ${formatted}`);
      }
    }

    expect(unresolvedVars).toEqual([]);
    expect(missing).toEqual([]);
  } finally {
    unregisterPluginByOwner(owner);
  }
});

test("QuickSearch indexes visible plugin quick commands, filters hidden/throwing ones, and matches keywords", () => {
  const calls: string[] = [];
  let showDynamic = true;
  registerQuickCommand({
    id: "test.qs.ping",
    pluginId: "test.qs",
    title: () => "Ping SlimeNRF Receiver",
    description: () => "Send a quick diagnostic ping",
    keywords: () => ["rf", "diagnostic", "meow"],
    visible: () => showDynamic,
    onSelect: () => { calls.push("ping"); },
  });
  registerQuickCommand({
    id: "test.qs.hidden",
    pluginId: "test.qs",
    title: "Hidden Command",
    visible: () => false,
    onSelect: () => { calls.push("hidden"); },
  });
  registerQuickCommand({
    id: "test.qs.bad-vis",
    pluginId: "test.qs",
    title: "Broken Visibility",
    visible: () => { throw new Error("vis boom"); },
    onSelect: () => { calls.push("bad"); },
  });
  registerQuickCommand({
    id: "test.qs.bad-title",
    pluginId: "test.qs",
    title: () => { throw new Error("title boom"); },
    onSelect: () => { calls.push("bad-title"); },
  });

  try {
    const indexed = buildPluginQuickCommandIndex(quickCommandPluginEntries().filter((c) => c.pluginId === "test.qs"));
    expect(indexed.map((entry) => entry.pluginCommandId)).toEqual(["test.qs.ping"]);

    const byKeyword = filterIndexedDestinations(indexed, "meow");
    expect(byKeyword.length).toBe(1);
    expect(byKeyword[0]?.title).toBe("Ping SlimeNRF Receiver");
    byKeyword[0]?.onSelect();
    expect(calls).toEqual(["ping"]);

    showDynamic = false;
    const afterHide = buildPluginQuickCommandIndex(quickCommandPluginEntries().filter((c) => c.pluginId === "test.qs"));
    expect(afterHide).toEqual([]);
  } finally {
    unregisterPluginByOwner("test.qs");
  }
});
