import { NativeI18n } from "dangofbt-native";
import { expect, open, test } from "nsh/test";
import {
  buildSearchDestinationsIndex,
  filterIndexedDestinations,
  SETTINGS_SEARCH_DESTINATIONS,
} from "../components/QuickSearchDialog";
import { createEngineStore, type OverviewDelta, type DangoFbtNativeBridge } from "../store";
import { createNativeSettingsBackend } from "./settings/liveSettingsBackend";

function createMockStore() {
  const overviewRef: { current: ((delta: OverviewDelta) => void) | null } = { current: null };
  const bridge: DangoFbtNativeBridge = {
    onOverview(listener) {
      overviewRef.current = listener;
      return () => { overviewRef.current = null; };
    },
    onUiState(listener) {
      listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
      return () => {};
    },
    async dispatchCommand() {
      return { kind: "Applied", acceptedRev: 1 };
    },
    format: (_locale, key) => key,
    formatRich: (_locale, key) => [{ kind: "Text", text: key }],
  };
  const store = createEngineStore(bridge);
  overviewRef.current?.({
    initial: true,
    profileEpoch: 1,
    activeSettingsProfile: "default",
    activeUserProfile: "default",
    updatedTrackers: [],
    removedTrackers: [],
  });
  return store;
}

test("liveSettingsBackend wires bvhDirectory, errorReportingConsent, vmcStatus, selectVrcOscTarget, and dev toggles", async () => {
  const store = createMockStore();
  let prefs: Record<string, unknown> = { bvhDirectory: "" };
  let consent = false;
  let selectedTarget = "vrc-1";

  const engineSnap = () => ({
    values: { errorReportingConsent: consent, vrcEnabled: true, vmcEnabled: true },
    errorReportingConfigured: false,
    profiles: { settings: ["default"], user: ["default"] },
    mutedChecklist: [] as number[],
    vrcOscStatus: {
      enabled: true,
      avatarId: "avtr_test",
      avatarEyeHeightM: 1.58,
      headsetHeightM: 1.71,
      wristDistanceM: null,
      inputState: "listening",
      inputPort: 51234,
      inputError: null,
      lastInputElapsedMs: 250,
      trackingDataState: "received",
      lastTrackingElapsedMs: 250,
      outputState: "ready",
      outputAddress: "127.0.0.1",
      outputPort: selectedTarget === "vrc-2" ? 9002 : 9000,
      targetSource: "auto",
      lastFrameSentElapsedMs: 16,
      oscqueryState: "found",
      oscqueryPort: 45123,
      discoveredTargets: [
        { id: "vrc-1", name: "VRChat-Client-A", address: "127.0.0.1", port: 9000, selected: selectedTarget === "vrc-1" },
        { id: "vrc-2", name: "VRChat-Client-B", address: "127.0.0.1", port: 9002, selected: selectedTarget === "vrc-2" },
      ],
    },
    vmcStatus: {
      enabled: true,
      inputState: "listening",
      inputPort: 39540,
      inputError: null,
      lastInputElapsedMs: 120,
      outputState: "ready",
      outputAddress: "127.0.0.1",
      outputPort: 39539,
      outputError: null,
      lastFrameSentElapsedMs: 16,
      vrmState: "loaded",
      vrmError: null,
    },
  });

  const backend = createNativeSettingsBackend({
    store,
    getPreferences: () => prefs,
    setPreference: (k, v) => {
      prefs = { ...prefs, [k]: v };
      return prefs;
    },
    getEngineSettings: () => engineSnap(),
    setEngineSetting: (k, v) => {
      if (k === "errorReportingConsent") consent = Boolean(v);
      return engineSnap();
    },
    createProfile: () => engineSnap(),
    deleteProfile: () => engineSnap(),
    setChecklistMuted: () => engineSnap(),
    serialStart: () => ({ ports: [], selection: null, openedPort: null, lines: [] }),
    serialPoll: () => ({ ports: [], selection: null, openedPort: null, lines: [] }),
    serialSendCommand: () => {},
    serialStop: () => {},
    openConfigDirectory: () => {},
    readRawConfig: () => "{}",
    pickDirectory: async () => "/tmp/bvh-captures",
    selectVrcOscTarget: (targetId) => {
      selectedTarget = targetId;
      return engineSnap();
    },
  });

  expect(backend.values?.()?.bvhDirectory).toBe("");
  expect(backend.errorReportingConfigured?.()).toBe(false);
  expect(backend.values?.()?.errorReportingConsent).toBe(false);
  expect(backend.values?.()?.highContrast).toBe(false);
  expect(backend.values?.()?.preciseRotation).toBe(false);
  expect(backend.values?.()?.rawSlimeRotation).toBe(false);

  const pickedDir = await backend.pickBvhDirectory?.();
  expect(pickedDir).toBe("/tmp/bvh-captures");
  await backend.set?.("bvhDirectory", pickedDir!, store.profileEpoch());
  expect(backend.values?.()?.bvhDirectory).toBe("/tmp/bvh-captures");

  await backend.set?.("errorReportingConsent", true, store.profileEpoch());
  expect(backend.values?.()?.errorReportingConsent).toBe(true);

  await backend.set?.("highContrast", true, store.profileEpoch());
  await backend.set?.("preciseRotation", true, store.profileEpoch());
  await backend.set?.("rawSlimeRotation", true, store.profileEpoch());
  expect(backend.values?.()?.highContrast).toBe(true);
  expect(backend.values?.()?.preciseRotation).toBe(true);
  expect(backend.values?.()?.rawSlimeRotation).toBe(true);

  expect(backend.vmcStatus?.()?.vrmState).toBe("loaded");
  expect(backend.vmcStatus?.()?.outputPort).toBe(39539);
  expect(backend.vrcOscStatus?.()?.discoveredTargets?.length).toBe(2);

  await backend.selectVrcOscTarget?.("vrc-2");
  expect(backend.vrcOscStatus?.()?.outputPort).toBe(9002);
  expect(backend.vrcOscStatus?.()?.discoveredTargets?.find((t) => t.id === "vrc-2")?.selected).toBe(true);
  store.dispose();
});

test("Desktop pickers keep localized titles and file filters, and cancel without changing the selection", async () => {
  const files: unknown[] = [];
  const folders: unknown[] = [];
  const t = (key: string) => NativeI18n.format("zh-Hans", key);
  const app = await open("../test/fixtures/configuredApp.tsx", {
    platform: "linux", width: 1280, height: 1600, host: { params: { uiLocale: "zh-Hans" } },
    modules: {
      "nsh/desktop": {
        "FileDialog.openFile": (options: unknown) => { files.push(options); return null; },
        "FileDialog.openFolder": (options: unknown) => {
          folders.push(options);
          return folders.length === 1 ? "/tmp/captures" : null;
        },
      },
    },
  });
  await app.press("id:nav-/recordings");
  await app.press("id:motion-open");
  await app.waitUntil(() => app.enabled("id:motion-open"));
  expect(app.shows("id:motion-viewport")).toBe(false);

  await app.press("id:nav-/settings");
  await app.press("id:settings-nav--settings-behavior");
  await app.press("id:behavior-bvh-directory-browse");
  await app.waitUntil(() => app.value("id:behavior-bvh-directory-input") === "/tmp/captures");
  await app.press("id:behavior-bvh-directory-browse");
  await app.waitUntil(() => app.enabled("id:behavior-bvh-directory-browse"));
  expect(app.value("id:behavior-bvh-directory-input")).toBe("/tmp/captures");
  const title = t("settings-interface-behavior-bvh_directory-label");
  expect(folders).toEqual([{ title }, { title }]);

  await app.press("id:settings-nav--settings-profiles");
  await app.waitUntil(() => app.enabled("id:official-import-pick"));
  await app.press("id:official-import-pick");
  await app.waitUntil(() => app.enabled("id:official-import-pick"));
  expect(app.shows("id:official-import-result")).toBe(false);
  expect(files).toEqual([
    { title: t("motion-open"), filters: [{ name: "DangoFBT", extensions: ["dangofbt_rec"] }] },
    { title: t("official-import-choose_file"), filters: [{ name: "SlimeVR", extensions: ["yml", "yaml", "json"] }] },
  ]);
});

test("Settings UI renders Behavior BVH/privacy, VMC/VRC status cards, and gated Developer Mode sub-toggles", async () => {
  const app = await open("../test/fixtures/configuredApp.tsx", { width: 1280, height: 800, platform: "linux" });
  const pickLabel = (en: string, zh: string) => (app.shows(`label:${en}`) ? `label:${en}` : `label:${zh}`);

  await app.waitFor("id:nav-/settings");
  await app.press("id:nav-/settings");
  await app.waitFor("id:settings-layout");

  // 1. Behavior settings: BVH folder input/browse + unconfigured error reporting switch
  await app.press("id:settings-nav--settings-behavior");
  await app.waitFor("id:behavior-bvh-directory-input");
  expect(app.shows("id:behavior-bvh-directory-browse")).toBe(true);
  const errToggle = pickLabel("Send errors to developers", "向开发人员发送错误信息");
  expect(app.shows(errToggle)).toBe(true);
  expect(app.enabled(errToggle)).toBe(false);

  // 2. VRChat OSC & VMC status cards
  await app.press("id:settings-nav--settings-osc-vrchat");
  await app.waitFor("id:vrc-osc-status-card");
  const osc = pickLabel("OSC trackers", "OSC 追踪器");
  const info = pickLabel("Receive avatar information", "接收模型信息");
  expect(app.accessibility(info)?.checked).toBe("true");
  expect(app.accessibility(osc)?.checked).toBe("false");
  await app.press(osc);
  await app.waitFor("id:dual-output-title");
  await app.press(pickLabel("Cancel", "取消"));
  expect(app.accessibility(osc)?.checked).toBe("false");
  await app.press(osc);
  await app.press(pickLabel("Keep both outputs", "保留两路输出"));
  await app.waitFor("id:dual-output-notice");
  await app.press(pickLabel("Use OSC only", "只用 OSC 输出"));
  await app.waitUntil(() => !app.shows("id:dual-output-notice"));
  expect(app.accessibility(osc)?.checked).toBe("true");
  await app.press(pickLabel("Use SteamVR only", "只用 SteamVR 输出"));
  await app.waitUntil(() => app.accessibility(osc)?.checked === "false");
  expect(app.accessibility(info)?.checked).toBe("true");
  await app.press("id:settings-nav--settings-osc-vmc");
  await app.waitFor("id:vmc-status-card");

  // 3. Advanced settings: Developer mode gates sub-toggles
  await app.press("id:settings-nav--settings-advanced");
  // Wait for either locale's label before choosing; deciding first races the page render.
  await app.waitUntil(() => app.shows("label:Developer mode") || app.shows("label:开发者模式"));
  const devSelector = pickLabel("Developer mode", "开发者模式");
  const highContrastSelector = pickLabel("High contrast", "高对比度");
  const preciseRotSelector = pickLabel("Precise rotation", "显示精确旋转");
  const rawRotSelector = pickLabel("Raw rotation", "显示原始旋转");
  expect(app.shows(highContrastSelector)).toBe(true);
  expect(app.shows(preciseRotSelector)).toBe(true);
  expect(app.shows(rawRotSelector)).toBe(true);

  const wasDevEnabled = app.accessibility(devSelector)?.checked === "true";
  if (wasDevEnabled) {
    await app.press(devSelector);
    await app.waitUntil(() => !app.enabled(highContrastSelector));
  }
  expect(app.enabled(highContrastSelector)).toBe(false);

  await app.press(devSelector);
  await app.waitUntil(() => app.enabled(highContrastSelector));
  expect(app.enabled(preciseRotSelector)).toBe(true);
  expect(app.enabled(rawRotSelector)).toBe(true);

  if (!wasDevEnabled) {
    await app.press(devSelector);
    await app.waitUntil(() => !app.enabled(highContrastSelector));
  }
});

test("VRChat Auto shows the live input port and reserves saved network fields for Manual", async () => {
  const app = await open("../test/fixtures/configuredApp.tsx", { width: 1280, height: 1800, platform: "linux" });
  await app.waitFor("id:nav-/settings");
  await app.press("id:nav-/settings");
  await app.waitFor("id:settings-nav--settings-osc-vrchat");
  await app.press("id:settings-nav--settings-osc-vrchat");
  await app.waitFor("id:vrc-osc-status-card");

  const en = app.shows("label:Network mode");
  const mode = en ? "label:Network mode" : "label:网络模式";
  const fields = en ? ["label:Port In", "label:Port Out", "label:Network address"] : ["label:输入端口", "label:输出端口", "label:网络地址"];
  const listening = () => app.texts().some((text) => {
    const match = /^(?:Listening on port|正在监听端口)\D*(\d+)/.exec(text);
    return match && Number(match[1]) > 0 && !["9000", "9001"].includes(match[1]);
  });

  await app.waitUntil(listening);
  for (const field of fields) expect(app.shows(field)).toBe(false);
  await app.press(mode);
  await app.press(en ? "role:option[Manual]" : "role:option[手动]");
  await app.waitUntil(() => fields.every((field) => app.shows(field) && app.enabled(field)));
  expect(app.value(fields[0])).toBe("9001");
  expect(app.value(fields[1])).toBe("9000");
  expect(app.value(fields[2])).toBe("127.0.0.1");

  await app.press(mode);
  await app.press(en ? "role:option[Automatic]" : "role:option[自动]");
  await app.waitUntil(() => fields.every((field) => !app.shows(field)));
  await app.waitUntil(listening);
});

for (const platform of ["android", "macos", "ios", "web"] as const) {
  test(`OSC trackers toggle directly without SteamVR choices on ${platform}`, async () => {
    const app = await open("../test/fixtures/configuredApp.tsx", { width: 1280, height: 900, platform });
    await app.waitFor("id:nav-/settings");
    await app.press("id:nav-/settings");
    await app.waitFor("id:settings-nav--settings-osc-vrchat");
    await app.press("id:settings-nav--settings-osc-vrchat");
    await app.waitFor("id:vrc-wrist-distance");
    const osc = app.shows("label:OSC trackers") ? "label:OSC trackers" : "label:OSC 追踪器";
    expect(app.shows("label:Use OSC only") || app.shows("label:只用 OSC 输出")).toBe(false);
    await app.press(osc);
    await app.waitUntil(() => app.accessibility(osc)?.checked === "true");
    expect(app.shows("id:dual-output-title")).toBe(false);
    expect(app.shows("id:dual-output-notice")).toBe(false);
    await app.press(osc);
    await app.waitUntil(() => app.accessibility(osc)?.checked === "false");
  });
}

test("SETTINGS_SEARCH_DESTINATIONS indexes Developer Mode sub-toggles and per-page settings", () => {
  const mockTranslations: Readonly<Record<string, string>> = {
    "settings-general-interface-dev_mode": "开发者模式 Developer Mode",
    "widget-developer_mode-high_contrast": "高对比度 High contrast",
    "widget-developer_mode-precise_rotation": "显示精确旋转 Precise rotation",
    "widget-developer_mode-raw_slime_rotation": "显示原始旋转 Raw rotation",
    "settings-interface-behavior-bvh_directory": "BVH 记录保存目录",
    "settings-general-interface-discord_presence": "向Discord发送状态",
  };
  const indexed = buildSearchDestinationsIndex(
    SETTINGS_SEARCH_DESTINATIONS,
    (key) => mockTranslations[key] ?? key,
  );
  for (const query of ["开发者模式", "高对比度", "precise rotation", "原始旋转"]) {
    const hits = filterIndexedDestinations(indexed, query);
    expect(hits.some((entry) => entry.route === "/settings/advanced")).toBe(true);
  }
  expect(
    filterIndexedDestinations(indexed, "bvh").some((entry) => entry.route === "/settings/behavior"),
  ).toBe(true);
  expect(
    filterIndexedDestinations(indexed, "discord").some((entry) => entry.route === "/settings/behavior"),
  ).toBe(true);
});
