import { cleanup, host, mount, nativeModule, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import type { ExtensionActivation, ExtensionInfo } from "nsh/extensions";
import type * as Test from "nsh/test";
import { NativeI18n } from "dangofbt-native";
import activateSlimeNrfManager, {
  PLUGIN_ID as SLIMENRF_MANAGER_PLUGIN_ID,
} from "../../extensions/slimenrf-manager/index";
import {
  OFFICIAL_EXTENSION_IDS,
  PLUGIN_HOST_API_VERSION,
  PREINSTALLED_EXTENSION_BUILDS_STORAGE_KEY,
  UNINSTALLED_OFFICIAL_EXTENSIONS_STORAGE_KEY,
  activateHostExtensions,
  beginUserExtensionLifecycleMutation,
  classifyPluginTier,
  clearOfficialExtensionUninstalled,
  createPluginHostDevices,
  createPluginHostDevTools,
  createPluginHostI18n,
  createPluginHostPlatform,
  createPluginHostStore,
  devicesWorkspacePluginTabs,
  donglePluginPanels,
  executePluginMenuAction,
  findVisibleDevicesWorkspaceTab,
  getPluginActivationScope,
  getUninstalledOfficialExtensions,
  hostExtensionsReady,
  installHostExtension,
  installedExtensions,
  isPluginTabVisible,
  markOfficialExtensionUninstalled,
  navPluginPages,
  nshExtensionActivations,
  preinstallBundledExtensions,
  quickCommandPluginEntries,
  readPreinstalledExtensionBuildsResult,
  readUninstalledOfficialExtensionsResult,
  receiverMenuPluginActions,
  registerDevicesWorkspaceTab,
  registerDonglePanel,
  registerNavPage,
  registerOfficialPluginId,
  registerPluginCleanup,
  registerQuickCommand,
  registerReceiverMenuAction,
  registerSettingsPanel,
  registerTrackerMenuAction,
  registerTrackerPanel,
  registerVendorPluginNamespace,
  releaseHostExtensionsForStore,
  setDeviceActionConfirmForTest,
  setExtensionsRuntimeForTest,
  settingsPluginPanels,
  trackerMenuPluginActions,
  trackerPluginPanels,
  uninstallHostExtension,
  unregisterPluginByOwner,
  unregisterPluginPanel,
  type BundledExtensionEntry,
  type DangoFbtPluginApi,
  type HostExtensionsRuntime,
  type PluginDeviceConfirmRequest,
  type StorageLike,
} from "./plugins";
import { QuickSearchDialog } from "../components/QuickSearchDialog";
import { createAppRuntime } from "../app/AppControllers";
import { AppRoutes } from "../app/AppRoutes";
import { DevicesOverviewTab } from "../pages/devices/DevicesOverviewTab";
import { DevicesWorkspacePage, type DevicesWorkspaceTab } from "../pages/devices/DevicesWorkspacePage";
import { DongleDetailPage, TrackerDetailPage } from "../pages/tracker";
import {
  createDeviceManagementController,
  createDevToolsController,
  createEngineStore,
  createRouter,
  parseDongleRoute,
  parsePluginRoute,
  parseRoute,
  type CalibrationSessionSnapshot,
  type CustomCommandLease,
  type DeviceAction,
  type DeviceActionOutcome,
  type DeviceManagementBridge,
  type DeviceManagementSnapshot,
  type DeviceOperation,
  type DevToolsBridge,
  type DevToolsController,
  type FrozenTrackerTarget,
  type OverviewDelta,
  type PairedTrackerNotice,
  type ReceiverAction,
  type ReceiverManagementSnapshot,
  type TrackerAction,
  type TrackerManagementSnapshot,
  type TrackerSummary,
} from "../store";
import { applyDangoFbtTheme } from "../themes/presets";
import { mockStore } from "../test/fixtures/engineStore";
import { Button, isIconName } from "../ui";
import type {
  CustomCommandLease as SdkCustomCommandLease,
  DangoFbtPluginActivate as SdkPluginActivate,
  DangoFbtPluginApi as SdkPluginApi,
  DeviceActionOutcome as SdkDeviceActionOutcome,
  DeviceManagementSnapshot as SdkDeviceManagementSnapshot,
  DeviceOperation as SdkDeviceOperation,
  PluginDevToolsController as SdkPluginDevToolsController,
  ReceiverAction as SdkReceiverAction,
  TrackerAction as SdkTrackerAction,
} from "../../sdk/dango-plugin-api";
import type {
  DangoFbtPluginActivate as TemplatePluginActivate,
  DangoFbtPluginApi as TemplatePluginApi,
} from "../../examples/plugin-template/host";

// Compile-time drift guards: the host API implemented by src/lib/plugins.ts and
// store wire types must stay assignable to both the SDK declaration and template copy.
const _assertSdkMatchesHost = (api: DangoFbtPluginApi): SdkPluginApi => api;
const _assertTemplateMatchesHost = (api: DangoFbtPluginApi): TemplatePluginApi => api;
const _assertWireLease = (v: CustomCommandLease): SdkCustomCommandLease => v;
const _assertWireOp = (v: DeviceOperation): SdkDeviceOperation => v;
const _assertWireOutcome = (v: DeviceActionOutcome): SdkDeviceActionOutcome => v;
const _assertWireRxAction = (v: ReceiverAction): SdkReceiverAction => v;
const _assertWireTrkAction = (v: TrackerAction): SdkTrackerAction => v;
const _assertWireSnapshot = (v: DeviceManagementSnapshot): SdkDeviceManagementSnapshot => v;
const _assertDevToolsToSdk = (v: DevToolsController): SdkPluginDevToolsController => v;
const _assertSdkToDevTools = (v: SdkPluginDevToolsController): DevToolsController => v;
const _assertSyncVoid: SdkPluginActivate = () => {};
const _assertSyncDisposer: SdkPluginActivate = () => () => {};
const _assertAsyncVoid: SdkPluginActivate = async () => {};
const _assertAsyncDisposer: SdkPluginActivate = async () => () => {};
const _assertTemplateSyncDisposer: TemplatePluginActivate = () => () => {};
const _assertTemplateAsyncDisposer: TemplatePluginActivate = async () => () => {};
void _assertSdkMatchesHost;
void _assertTemplateMatchesHost;
void _assertWireLease;
void _assertWireOp;
void _assertWireOutcome;
void _assertWireRxAction;
void _assertWireTrkAction;
void _assertWireSnapshot;
void _assertDevToolsToSdk;
void _assertSdkToDevTools;
void _assertSyncVoid;
void _assertSyncDisposer;
void _assertAsyncVoid;
void _assertAsyncDisposer;
void _assertTemplateSyncDisposer;
void _assertTemplateAsyncDisposer;

const samplePaired: PairedTrackerNotice = {
  persistentId: "hid:001122334455",
  rfAddr: [0, 17, 34, 51, 68, 85],
  slot: 1,
};

const sampleReceiver: ReceiverManagementSnapshot = {
  serial: "RX-TEST-1",
  dongleId: "rx-test-1",
  online: true,
  firmwareVersion: "1.5.0",
  pairing: "idle",
  rssiScan: "idle",
  channel: { currentChannel: 12, autoChannel: false, onlineTrackers: 1 },
  capabilities: {
    family: "slimeNrfCustom",
    pairing: { fullBinary: { maxSlots: 20 } },
    channel: { coordinatedAll: { min: 2, max: 80 } },
    rssiScan: "available",
    autoChannel: "available",
    channels: { mainHidOut: true, hidConsole: true, cdcSerial: false, remoteForwarded: false },
    trackerEvents: true,
    firmwareUpdate: "none",
    actions: { reboot: true, enterDfu: true, clearAllPairings: true, relayDiag: true },
    remoteTrackerCommands: {
      identify: true, unpair: true, scanImu: true, fusionReset: true, calZro: true, calAccel: true,
      calGyroSens: true, magToggle: true, magCal: true, magAuto: true, tcalSettings: true, tcalHeat: true,
      resetScopes: true, enterDfuUf2: true, enterDfuBle: true, womSleep: true, womTimeout: true,
      shutdown: true, reboot: true, testMode: true, tdma: true, meow: true,
    },
    extensions: { slimenrf: { tdma: true } },
  },
};

const sampleWirelessTarget: FrozenTrackerTarget = {
  wireless: { ...samplePaired, receiverSerial: sampleReceiver.serial },
};

const sampleTracker: TrackerManagementSnapshot = {
  persistentId: samplePaired.persistentId,
  online: true,
  firmwareVersion: "1.5.0",
  batteryPct: 88,
  rssiDbm: -45,
  target: sampleWirelessTarget,
  capabilities: {
    family: "slimeNrfCustom",
    link: { wirelessViaReceiver: { receiverSerial: sampleReceiver.serial, slot: samplePaired.slot } },
    identify: true,
    forget: true,
    unpair: true,
    scanImu: true,
    wifiProvisioning: false,
    power: { womSleep: true, womTimeout: true, shutdown: true, reboot: true },
    calibrations: {
      zro: "available", accel18pose: "available", gyroSensAuto: "available", gyroSensManual: "available",
      magCal: "available", magToggle: "available", magOnline: "available", tcalSettings: "available",
      tcalHeat: "requiresWiredUsb", tcalDumpChart: "requiresWiredUsb",
    },
    resets: { zro: true, acc: true, bat: true, mag: true, tcal: true, fusion: true, factoryReset: true },
    firmwareUpdate: { esbApp: true, esbBootloader: true, uf2: "requiresWiredUsb", espSerial: "unsupported", espArduinoOta: "unsupported" },
    enterDfu: { uf2: true, ble: true },
    debug: { testMode: true, tdma: true, meow: true },
    extensions: { slimenrf: { protocol: 2 } },
  },
};

const sampleLiveTracker: TrackerSummary = {
  key: { slot: 1, generation: 1 },
  rowRevision: 1,
  dongleId: sampleReceiver.dongleId,
  tps: 100,
  identity: { kind: "Persistent", hardwareId: { kind: "HidRadio", wirelessAddr: samplePaired.rfAddr } },
  status: { kind: "Active", status: "Ok" },
};

const sampleSnapshot: DeviceManagementSnapshot = {
  receivers: [sampleReceiver],
  trackers: [sampleTracker],
  untrackedDevices: [],
};

function createStubDeviceBridge(overrides?: Partial<DeviceManagementBridge>) {
  let pushSnapshot: ((snapshot: DeviceManagementSnapshot) => void) | null = null;
  const actions: DeviceAction[] = [];
  const batchActions: { targets: readonly FrozenTrackerTarget[]; action: TrackerAction }[] = [];
  const calibrationCalls: string[] = [];
  let activeSession: CalibrationSessionSnapshot = {
    sessionId: 7,
    target: sampleWirelessTarget,
    kind: "gyroZro",
    stage: "accepted",
    observing: true,
    evidence: { writeReceipt: true, trackerAccepted: true, applied: false, storageWarning: false, details: [] },
  };

  const bridge: DeviceManagementBridge = {
    inspect: async () => sampleSnapshot,
    onSnapshot(listener) {
      pushSnapshot = listener;
      listener(sampleSnapshot);
      return () => { pushSnapshot = null; };
    },
    async executeAction(action) {
      actions.push(action);
      if ("receiver" in action && typeof action.receiver.action === "object" && "custom" in action.receiver.action) {
        return {
          customPayload: {
            namespace: action.receiver.action.custom.namespace,
            data: { ok: true, command: action.receiver.action.custom.command },
          },
        };
      }
      if ("tracker" in action && typeof action.tracker.action === "object" && "custom" in action.tracker.action) {
        return {
          customPayload: {
            namespace: action.tracker.action.custom.namespace,
            data: { ok: true, command: action.tracker.action.custom.command },
          },
        };
      }
      return "accepted";
    },
    async executeBatchActions(targets, action) {
      batchActions.push({ targets, action });
      return targets.map(() => ({ Ok: "accepted" as const }));
    },
    async startCalibration(target, kind) {
      calibrationCalls.push(`start:${typeof kind === "string" ? kind : "gyro"}`);
      activeSession = { ...activeSession, target, kind, stage: "accepted" };
      return activeSession;
    },
    async pollCalibration(sessionId) {
      calibrationCalls.push(`poll:${sessionId}`);
      activeSession = { ...activeSession, sessionId, stage: "applied", observing: false };
      return activeSession;
    },
    async stopCalibrationObservation(sessionId) {
      calibrationCalls.push(`stop:${sessionId}`);
      activeSession = { ...activeSession, sessionId, stage: "observingStopped", observing: false };
      return activeSession;
    },
    readDirectTcalDump: async () => "tcal-dump-line",
    analyzeTcalDump: async () => { throw new Error("unused"); },
    exportTcalSvg: async () => {},
    discoverFirmware: async () => [],
    listRemoteVersions: async () => [],
    listRemoteArtifacts: async () => [],
    downloadRemoteFirmware: async () => [],
    stageLocalFirmware: async () => "img-1",
    matchLocalFirmwareBatch: async () => [],
    enqueueFirmware: async () => [],
    firmwareJobs: async () => [],
    cancelFirmwareJob: async () => {},
    reconcileFirmwareActivation: async () => "complete",
    enterDfu: async () => "accepted",
    exitUf2Dfu: async () => "complete",
    startUf2Batch: async () => ({ active: false, state: "complete" }),
    stopUf2Batch: async () => {},
    uf2BatchStatus: async () => null,
    hasActiveFirmwareJobs: async () => false,
    ...overrides,
  };

  return {
    bridge,
    actions,
    batchActions,
    calibrationCalls,
    emitSnapshot: (snap: DeviceManagementSnapshot) => pushSnapshot?.(snap),
  };
}

function createStubDevToolsBridge() {
  const calls: string[] = [];
  const bridge: DevToolsBridge = {
    async queryHidLog() {
      calls.push("queryHidLog");
      return { entries: [], total: 0, dropped: 0, recording: false };
    },
    async exportHidLogRecent(path) {
      calls.push(`exportHidLogRecent:${path}`);
      return { records: 0, reports: 0, bytes: 0, dropped: 0, sources: 0 };
    },
    async startHidLogRecording(path) { calls.push(`startHidLogRecording:${path}`); },
    async stopHidLogRecording() {
      calls.push("stopHidLogRecording");
      return { records: 0, reports: 0, bytes: 0, dropped: 0, sources: 0 };
    },
    async listRawCaptureSources() { calls.push("listRawCaptureSources"); return []; },
    async startRawCapture() {
      calls.push("startRawCapture");
      return { sampleCount: 0, tracks: [], warnings: [], error: null };
    },
    async pollRawCapture() {
      calls.push("pollRawCapture");
      return { sampleCount: 0, tracks: [], warnings: [], error: null };
    },
    async stopRawCapture() {
      calls.push("stopRawCapture");
      return { path: "", sampleCount: 0, trackCount: 0, warnings: [] };
    },
    async loadVqfRecording() { throw new Error("unused"); },
    async pollVqfReplay() { throw new Error("unused"); },
    async selectVqfTrack() { throw new Error("unused"); },
    async updateVqfSettings() { throw new Error("unused"); },
    async vqfChartPoints() { return []; },
    async vqfDrift() { throw new Error("unused"); },
    async importVqfPreset() { throw new Error("unused"); },
    async exportVqfPreset() {},
    async exportVqfZip() {},
  };
  return { bridge, calls };
}

function PluginSlotsFixture() {
  applyDangoFbtTheme("dango-dark");
  const mode = signal<"workspace" | "workspace-phase4" | "dongle" | "tracker" | "quick-search">("workspace");
  const tab = signal<DevicesWorkspaceTab>("overview");
  const rfTabVisible = signal(true);
  const events = signal<readonly string[]>([]);
  const tabChanges = signal<readonly DevicesWorkspaceTab[]>([]);
  let throwWorkspaceTab = true;
  const record = (entry: string) => events.update((list) => [...list, entry]);
  const handleTabChange = (next: DevicesWorkspaceTab) => {
    tab.set(next);
    tabChanges.update((list) => [...list, next]);
  };

  const { bridge } = createStubDeviceBridge();
  const controller = createDeviceManagementController(bridge);
  const store = createEngineStore({
    onOverview(listener) {
      listener({
        initial: true,
        profileEpoch: 1,
        updatedTrackers: [sampleLiveTracker],
        removedTrackers: [],
        dongles: [{ id: sampleReceiver.dongleId!, connected: true, pairedCount: 1 }],
      });
      return () => {};
    },
    onUiState(listener) {
      listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
      return () => {};
    },
    async dispatchCommand() { throw new Error("unexpected"); },
    format: (locale, key, args) => NativeI18n.format(locale, key, args),
    formatRich: (locale, key, args) => [{ kind: "Text", text: NativeI18n.format(locale, key, args) }],
    deviceMgmt: bridge,
  });
  const router = createRouter("/devices");

  const owner = "test.slots.ui";
  registerDevicesWorkspaceTab({
    id: `${owner}.tab-good`,
    pluginId: owner,
    value: "rf-tools",
    label: "RF Lab",
    order: 10,
    testID: "devices-tab-rf-lab",
    visible: () => rfTabVisible(),
    render: () => <Text testID="plugin-tab-rf-body">RF Lab Active</Text>,
  });
  registerDevicesWorkspaceTab({
    id: `${owner}.tab-bad`,
    pluginId: owner,
    value: "broken-tab",
    label: "Broken Tab",
    order: 20,
    testID: "devices-tab-broken",
    render: () => {
      if (throwWorkspaceTab) throw new Error("workspace-tab-boom");
      return <Text testID="plugin-tab-broken-ok">Broken Tab Recovered</Text>;
    },
  });
  let disposeCalTab: (() => void) | null = registerDevicesWorkspaceTab({
    id: `${owner}.tab-cal`,
    pluginId: owner,
    value: "calibration",
    label: "Plugin Calibration",
    order: 5,
    testID: "devices-tab-plugin-cal",
    render: () => <Text testID="plugin-tab-cal-body">Plugin Calibration Body</Text>,
  });

  registerReceiverMenuAction({
    id: `${owner}.rx-good`,
    pluginId: owner,
    label: "RX Ping Plugin",
    icon: "radio",
    order: 10,
    testID: "plugin-rx-good",
    onRun: (dongle) => { record(`rx-good:${dongle.id}`); },
  });
  registerReceiverMenuAction({
    id: `${owner}.rx-board-match`,
    pluginId: owner,
    label: "Board Specific Action",
    icon: "sliders",
    order: 12,
    testID: "plugin-rx-board-match",
    matches: (dongle) =>
      dongle.board === "nRF52840-Dongle"
      && dongle.manufacturer === "DangoLab"
      && dongle.model === "RxPro",
    onRun: (dongle) => { record(`rx-board:${dongle.board}`); },
  });
  registerReceiverMenuAction({
    id: `${owner}.rx-destructive`,
    pluginId: owner,
    label: "RX Wipe Plugin",
    icon: "trash",
    tone: "destructive",
    destructive: true,
    confirmMessage: (dongle) => `Wipe ${dongle.id}?`,
    order: 15,
    testID: "plugin-rx-destructive",
    onRun: (dongle) => { record(`rx-wipe:${dongle.id}`); },
  });
  registerReceiverMenuAction({
    id: `${owner}.rx-destructive-direct`,
    pluginId: owner,
    label: "RX Direct Destructive",
    icon: "trash",
    destructive: true,
    order: 16,
    testID: "plugin-rx-destructive-direct",
    onRun: (dongle) => { record(`rx-direct:${dongle.id}`); },
  });
  registerReceiverMenuAction({
    id: `${owner}.rx-bad`,
    pluginId: owner,
    label: () => { throw new Error("rx-menu-boom"); },
    order: 20,
    onRun: () => {},
  });

  registerTrackerMenuAction({
    id: `${owner}.trk-good`,
    pluginId: owner,
    label: "Tracker Ping Plugin",
    icon: "zap",
    order: 10,
    testID: "plugin-trk-good",
    onRun: (tracker) => { record(`trk-good:${tracker.persistentId}`); },
  });
  registerTrackerMenuAction({
    id: `${owner}.trk-bad`,
    pluginId: owner,
    label: () => { throw new Error("trk-menu-boom"); },
    order: 20,
    onRun: () => {},
  });

  registerQuickCommand({
    id: `${owner}.quick-ping`,
    pluginId: owner,
    title: "Run Plugin Diagnostic",
    description: "Executes the registered plugin quick command",
    keywords: ["slime-diag", "plugin-cmd"],
    onSelect: () => { record("quick-cmd-ran"); },
  });

  cleanup(() => {
    unregisterPluginByOwner(owner);
    controller.dispose();
    store.dispose();
  });

  host.on("mode", (next) => {
    mode.set(next as "workspace" | "workspace-phase4" | "dongle" | "tracker" | "quick-search");
    tab.set("overview");
  });
  host.on("clearBrokenTab", () => {
    throwWorkspaceTab = false;
  });
  host.on("unregisterCalTab", () => {
    disposeCalTab?.();
    disposeCalTab = null;
  });
  host.on("setRfTabVisible", (next) => {
    rfTabVisible.set(Boolean(next));
  });

  return (
    <View class="flex-1 bg-background p-2 gap-2">
      <Text testID="slot-events">{events().join("|") || "none"}</Text>
      <Text testID="slot-tab">{tab()}</Text>
      <Text testID="slot-tab-changes">{tabChanges().join("|") || "none"}</Text>
      <If when={mode() === "workspace"}>
        <DevicesWorkspacePage
          activeTab={tab()}
          onTabChange={handleTabChange}
          developerMode={false}
          controller={controller}
          trackers={[sampleLiveTracker]}
          dongles={[{ id: sampleReceiver.dongleId!, connected: true, pairedCount: 1 }]}
          t={store.t}
          onOpenDongle={() => {}}
          onOpenTracker={() => {}}
          onOpenWifiConnect={() => {}}
          onOpenRemoteReceivers={() => {}}
          renderFirmware={() => <Text testID="builtin-fw-body">Built-in Firmware</Text>}
        />
      </If>
      <If when={mode() === "workspace-phase4"}>
        <DevicesWorkspacePage
          activeTab={tab()}
          onTabChange={handleTabChange}
          developerMode={false}
          controller={controller}
          trackers={[sampleLiveTracker]}
          dongles={[{ id: sampleReceiver.dongleId!, connected: true, pairedCount: 1 }]}
          t={store.t}
          onOpenDongle={() => {}}
          onOpenTracker={() => {}}
          onOpenWifiConnect={() => {}}
          onOpenRemoteReceivers={() => {}}
          renderFirmware={() => <Text testID="builtin-fw-body">Built-in Firmware</Text>}
        />
      </If>
      <If when={mode() === "dongle"}>
        <DongleDetailPage
          store={store}
          router={router}
          id={sampleReceiver.serial}
          source={{
            onDetails: (_id, publish) => {
              publish({
                displayName: "Lab Receiver",
                manufacturer: "DangoLab",
                model: "RxPro",
                board: "nRF52840-Dongle",
              });
              return () => {};
            },
          }}
          deviceMgmt={controller}
          charts={() => <View />}
        />
      </If>
      <If when={mode() === "tracker"}>
        <TrackerDetailPage
          store={store}
          router={router}
          trackerKey={sampleLiveTracker.key}
          deviceMgmt={controller}
          charts={() => <View />}
        />
      </If>
      <If when={mode() === "quick-search"}>
        <QuickSearchDialog
          t={store.t}
          navigate={(route) => record(`nav:${route}`)}
          renderTrigger={(openSearch) => (
            <Button testID="open-quick-search" label="Open Quick Search" onPress={openSearch} />
          )}
        />
      </If>
    </View>
  );
}

function Round2RegressionFixture() {
  applyDangoFbtTheme("dango-dark");
  const mode = String(host.params.round2Mode ?? "cal-polling");

  if (mode === "cal-polling") {
    const pollCount = signal(0);
    const { bridge } = createStubDeviceBridge({
      async pollCalibration(sessionId) {
        const next = pollCount() + 1;
        pollCount.set(next);
        return {
          sessionId,
          target: sampleWirelessTarget,
          kind: "gyroZro",
          stage: { running: { phase: 1, detail: next } },
          observing: true,
          evidence: { writeReceipt: true, trackerAccepted: true, applied: false, storageWarning: false, details: [] },
        };
      },
    });
    const controller = createDeviceManagementController(bridge);
    const store = createEngineStore({
      onOverview(listener) {
        listener({
          initial: true,
          profileEpoch: 1,
          updatedTrackers: [sampleLiveTracker],
          removedTrackers: [],
          dongles: [{ id: sampleReceiver.dongleId!, connected: true, pairedCount: 1 }],
        });
        return () => {};
      },
      onUiState(listener) {
        listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
        return () => {};
      },
      async dispatchCommand() { throw new Error("unexpected"); },
      format: (locale, key, args) => NativeI18n.format(locale, key, args),
      formatRich: (locale, key, args) => [{ kind: "Text", text: NativeI18n.format(locale, key, args) }],
      deviceMgmt: bridge,
    });
    const owner = "test.r2.cal-poll";
    registerDevicesWorkspaceTab({
      id: `${owner}.cal`,
      pluginId: owner,
      value: "calibration",
      label: "Plugin Cal Override",
      testID: "r2-tab-plugin-cal",
      render: () => <Text testID="r2-plugin-cal-body">Plugin Cal Active</Text>,
    });
    void controller.startCalibration(sampleWirelessTarget, "gyroZro");
    cleanup(() => {
      unregisterPluginByOwner(owner);
      controller.dispose();
      store.dispose();
    });
    return (
      <View class="flex-1 bg-background p-2 gap-2">
        <Text testID="cal-poll-count">{String(pollCount())}</Text>
        <DevicesWorkspacePage
          activeTab="calibration"
          onTabChange={() => {}}
          developerMode={false}
          controller={controller}
          trackers={[sampleLiveTracker]}
          dongles={[{ id: sampleReceiver.dongleId!, connected: true, pairedCount: 1 }]}
          t={store.t}
          onOpenDongle={() => {}}
          onOpenTracker={() => {}}
          onOpenWifiConnect={() => {}}
          onOpenRemoteReceivers={() => {}}
          renderFirmware={() => <Text>Firmware</Text>}
        />
      </View>
    );
  }

  if (mode === "quick-search-devices-tab") {
    const { bridge: deviceBridge } = createStubDeviceBridge();
    const runtime = createAppRuntime({
      initialRoute: "/devices",
      bridge: {
        onOverview(listener) {
          listener({
            initial: true,
            profileEpoch: 1,
            updatedTrackers: [sampleLiveTracker],
            removedTrackers: [],
            dongles: [{ id: sampleReceiver.dongleId!, connected: true, pairedCount: 1 }],
          });
          return () => {};
        },
        onUiState(listener) {
          listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
          return () => {};
        },
        async dispatchCommand() { throw new Error("unexpected"); },
        format: (locale, key, args) => NativeI18n.format(locale, key, args),
        formatRich: (locale, key, args) => [{ kind: "Text", text: NativeI18n.format(locale, key, args) }],
        deviceMgmt: deviceBridge,
      },
    });
    const owner = "test.r2.qs-devices";
    const rfVisible = signal(true);
    const rfThrows = signal(false);
    const installed: ExtensionInfo[] = [
      { id: owner, version: "1.0.0", build: 1, api: "2.0", state: "running" },
    ];
    let releaseUpgrade: (() => void) | null = null;

    setExtensionsRuntimeForTest({
      list: () => installed,
      activate: async () => [{ id: owner, ok: true }],
      install: async () => {
        // Keep v1 (now throwing/hidden) and v2 (visible) concurrently registered while upgrade is in flight.
        registerDevicesWorkspaceTab({
          id: `${owner}.rf-v2`,
          pluginId: owner,
          value: "rf-tools",
          label: "RF Lab v2",
          order: 20,
          testID: "r2-tab-rf-lab-v2",
          visible: () => true,
          render: () => <Text testID="r2-plugin-rf-v2-body">RF Lab v2 Body</Text>,
        });
        await new Promise<void>((resolve) => {
          releaseUpgrade = resolve;
        });
        return { id: owner, ok: true };
      },
      uninstall: async () => {},
    });

    registerDevicesWorkspaceTab({
      id: `${owner}.rf-v1`,
      pluginId: owner,
      value: "rf-tools",
      label: "RF Lab",
      order: 10,
      testID: "r2-tab-rf-lab",
      visible: () => {
        if (rfThrows()) throw new Error("visible-boom");
        return rfVisible();
      },
      render: () => <Text testID="r2-plugin-rf-body">RF Lab Body</Text>,
    });

    host.on("setRfVisible", (next) => { rfVisible.set(Boolean(next)); });
    host.on("setRfThrows", (next) => { rfThrows.set(Boolean(next)); });
    host.on("startInFlightUpgrade", () => {
      void installHostExtension(new Uint8Array([1]), runtime.store);
    });
    host.on("finishInFlightUpgrade", () => {
      releaseUpgrade?.();
      releaseUpgrade = null;
    });

    cleanup(() => {
      releaseUpgrade?.();
      releaseUpgrade = null;
      unregisterPluginByOwner(owner);
      setExtensionsRuntimeForTest(null);
    });

    return (
      <View class="flex-1 bg-background p-2 gap-2">
        <Text testID="r2-route">{runtime.router.route()}</Text>
        <Text testID="r2-active-tab">{runtime.activeDevicesTab()}</Text>
        <QuickSearchDialog
          t={runtime.store.t}
          navigate={(route, options) => runtime.router.navigate(route, options)}
          renderTrigger={(openSearch) => (
            <Button testID="r2-open-quick-search" label="Open Quick Search" onPress={openSearch} />
          )}
        />
        <AppRoutes runtime={runtime} />
      </View>
    );
  }

  if (mode === "dongle-panel-placement") {
    const baseSnapshot: DeviceManagementSnapshot = {
      receivers: [sampleReceiver],
      trackers: [sampleTracker],
      untrackedDevices: [],
    };
    const { bridge } = createStubDeviceBridge({
      inspect: async () => baseSnapshot,
      onSnapshot(listener) {
        listener(baseSnapshot);
        return () => {};
      },
    });
    const controller = createDeviceManagementController(bridge);
    const store = createEngineStore({
      onOverview(listener) {
        listener({
          initial: true,
          profileEpoch: 1,
          updatedTrackers: [sampleLiveTracker],
          removedTrackers: [],
          dongles: [{ id: sampleReceiver.dongleId!, connected: true, pairedCount: 1 }],
        });
        return () => {};
      },
      onUiState(listener) {
        listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
        return () => {};
      },
      async dispatchCommand() { throw new Error("unexpected"); },
      format: (locale, key, args) => NativeI18n.format(locale, key, args),
      formatRich: (locale, key, args) => [{ kind: "Text", text: NativeI18n.format(locale, key, args) }],
      deviceMgmt: bridge,
    });
    const router = createRouter(`/dongle/${sampleReceiver.dongleId!}`);
    const view = signal<"overview" | "detail">("overview");
    const owner = "test.r2.placement";
    const officialOwner = "dev.dangovr.slimenrf";
    let disposeChannelPlugin: (() => void) | null = null;

    function StatefulBothPanel(panelProps: { dongleId: string }) {
      const count = signal(0);
      return (
        <View testID="r2-panel-both-body" class="gap-1">
          <Text testID="r2-panel-both-count">{`both:${panelProps.dongleId}:${count()}`}</Text>
          <Button testID="r2-panel-both-inc" size="sm" label="Inc Both" onPress={() => count.update((n) => n + 1)} />
        </View>
      );
    }

    registerDonglePanel({
      id: `${owner}.detail-default`,
      pluginId: owner,
      title: "Detail Default Panel",
      order: 10,
      render: (dongle) => <Text testID="r2-panel-detail-body">{`detail:${dongle.id}`}</Text>,
    });
    registerDonglePanel({
      id: `${owner}.overview-inline`,
      pluginId: owner,
      title: "Overview Inline Panel",
      order: 20,
      placement: "overview",
      render: (dongle) => <Text testID="r2-panel-overview-body">{`overview:${dongle.id}`}</Text>,
    });
    registerDonglePanel({
      id: `${owner}.both-toggle`,
      pluginId: owner,
      title: "Both Toggle Panel",
      order: 30,
      placement: "both",
      overviewToggle: {
        label: () => "Toggle Both Panel",
        icon: "radio",
        testID: (dongle) => `r2-toggle-both-${dongle.id}`,
      },
      render: (dongle) => <StatefulBothPanel dongleId={dongle.id} />,
    });
    registerDonglePanel({
      id: `${owner}.overview-boom`,
      pluginId: owner,
      title: "Throwing Overview Panel",
      order: 40,
      placement: "overview",
      render: () => {
        throw new Error("overview-panel-boom");
      },
    });

    cleanup(
      host.on<"overview" | "detail">("setPlacementView", (next) => {
        view.set(next);
      }),
    );
    cleanup(
      host.on<boolean>("setOfficialChannelPanel", (enabled) => {
        if (enabled && !disposeChannelPlugin) {
          disposeChannelPlugin = registerDonglePanel({
            id: "dev.dangovr.slimenrf.channel",
            pluginId: officialOwner,
            title: "Plugin RF Channel",
            order: 5,
            placement: "both",
            overviewToggle: {
              label: "Plugin Channel Toggle",
              icon: "radio",
              testID: (dongle) => `plugin-channel-toggle-${dongle.id}`,
            },
            render: (dongle) => <Text testID="plugin-channel-body">{`plugin-channel:${dongle.id}`}</Text>,
          });
        } else if (!enabled && disposeChannelPlugin) {
          disposeChannelPlugin();
          disposeChannelPlugin = null;
        }
      }),
    );

    cleanup(() => {
      disposeChannelPlugin?.();
      disposeChannelPlugin = null;
      unregisterPluginByOwner(owner);
      unregisterPluginByOwner(officialOwner);
      controller.dispose();
      store.dispose();
    });

    return (
      <View class="flex-1 bg-background p-2 gap-2">
        <If when={view() === "overview"} else={(
          <DongleDetailPage
            store={store}
            router={router}
            id={sampleReceiver.dongleId!}
            deviceMgmt={controller}
            charts={() => <View />}
          />
        )}>
          <DevicesOverviewTab
            controller={controller}
            trackers={[sampleLiveTracker]}
            dongles={[{ id: sampleReceiver.dongleId!, connected: true, pairedCount: 1 }]}
            t={store.t}
            onOpenDongle={() => {}}
            onOpenTracker={() => {}}
            onOpenWifiConnect={() => {}}
            onOpenRemoteReceivers={() => {}}
          />
        </If>
      </View>
    );
  }

  if (mode === "cal-polling-errored") {
    const pollCount = signal(0);
    const shouldThrow = signal(true);
    const { bridge } = createStubDeviceBridge({
      async pollCalibration(sessionId) {
        const next = pollCount() + 1;
        pollCount.set(next);
        return {
          sessionId,
          target: sampleWirelessTarget,
          kind: "gyroZro",
          stage: { running: { phase: 1, detail: next } },
          observing: true,
          evidence: { writeReceipt: true, trackerAccepted: true, applied: false, storageWarning: false, details: [] },
        };
      },
    });
    const controller = createDeviceManagementController(bridge);
    const store = createEngineStore({
      onOverview(listener) {
        listener({
          initial: true,
          profileEpoch: 1,
          updatedTrackers: [sampleLiveTracker],
          removedTrackers: [],
          dongles: [{ id: sampleReceiver.dongleId!, connected: true, pairedCount: 1 }],
        });
        return () => {};
      },
      onUiState(listener) {
        listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
        return () => {};
      },
      async dispatchCommand() { throw new Error("unexpected"); },
      format: (locale, key, args) => NativeI18n.format(locale, key, args),
      formatRich: (locale, key, args) => [{ kind: "Text", text: NativeI18n.format(locale, key, args) }],
      deviceMgmt: bridge,
    });
    const officialOwner = "dev.dangovr.slimenrf";
    registerDevicesWorkspaceTab({
      id: `${officialOwner}.calibration`,
      pluginId: officialOwner,
      value: "calibration",
      label: "SlimeNRF Cal",
      testID: "r2-tab-slimenrf-cal",
      render: () => {
        if (shouldThrow()) throw new Error("slimenrf-cal-render-boom");
        return <Text testID="r2-slimenrf-cal-ok">SlimeNRF Cal Healthy</Text>;
      },
    });
    cleanup(host.on<boolean>("setCalThrows", (next) => shouldThrow.set(Boolean(next))));
    void controller.startCalibration(sampleWirelessTarget, "gyroZro");
    cleanup(() => {
      unregisterPluginByOwner(officialOwner);
      controller.dispose();
      store.dispose();
    });
    return (
      <View class="flex-1 bg-background p-2 gap-2">
        <Text testID="cal-poll-count">{String(pollCount())}</Text>
        <DevicesWorkspacePage
          activeTab="calibration"
          onTabChange={() => {}}
          developerMode={false}
          controller={controller}
          trackers={[sampleLiveTracker]}
          dongles={[{ id: sampleReceiver.dongleId!, connected: true, pairedCount: 1 }]}
          t={store.t}
          onOpenDongle={() => {}}
          onOpenTracker={() => {}}
          onOpenWifiConnect={() => {}}
          onOpenRemoteReceivers={() => {}}
          renderFirmware={() => <Text>Firmware</Text>}
        />
      </View>
    );
  }

  if (mode === "external-cal-replace") {
    const { bridge } = createStubDeviceBridge();
    const controller = createDeviceManagementController(bridge);
    const store = createEngineStore({
      onOverview(listener) {
        listener({
          initial: true,
          profileEpoch: 1,
          updatedTrackers: [sampleLiveTracker],
          removedTrackers: [],
          dongles: [{ id: sampleReceiver.dongleId!, connected: true, pairedCount: 1 }],
        });
        return () => {};
      },
      onUiState(listener) {
        listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
        return () => {};
      },
      async dispatchCommand() { throw new Error("unexpected"); },
      format: (locale, key, args) => NativeI18n.format(locale, key, args),
      formatRich: (locale, key, args) => [{ kind: "Text", text: NativeI18n.format(locale, key, args) }],
      deviceMgmt: bridge,
    });
    const activeTab = signal<DevicesWorkspaceTab>("calibration");
    const externalVisible = signal(true);
    const extId = "com.thirdparty.cal-ui";
    const officialId = "dev.dangovr.slimenrf";
    let hostApi: DangoFbtPluginApi | null = null;
    let officialDispose: (() => void) | null = null;
    let extDispose: (() => void) | null = null;
    const installed = new Map<string, ExtensionInfo>([
      [officialId, { id: officialId, version: "1.0.0", build: 1, api: "2.0", state: "running" }],
    ]);

    setExtensionsRuntimeForTest({
      list: () => Array.from(installed.values()),
      activate: async (api) => {
        hostApi = api as DangoFbtPluginApi;
        const dTab = hostApi.registerDevicesWorkspaceTab({
          id: `${officialId}.calibration`,
          pluginId: officialId,
          value: "calibration",
          label: "Official Cal",
          order: 10,
          testID: "r2-official-cal-tab",
          render: () => <Text testID="r2-official-cal-body">Official Cal Body</Text>,
        });
        const dPanel = hostApi.registerDonglePanel({
          id: `${officialId}.channel`,
          pluginId: officialId,
          title: "Official RF",
          order: 10,
          placement: "overview",
          render: (dongle) => <Text testID="r2-official-rf-body">{`RF:${dongle.id}`}</Text>,
        });
        officialDispose = () => {
          dTab();
          dPanel();
        };
        return [{ id: officialId, ok: true }];
      },
      install: async (source) => {
        const code = source instanceof Uint8Array ? source[0] : -1;
        if (!hostApi) return { id: "unused", ok: false, error: new Error("not activated") };
        if (code === 1) {
          installed.set(extId, { id: extId, version: "1.0.0", build: 1, api: "2.0", state: "running" });
          extDispose = hostApi.registerDevicesWorkspaceTab({
            id: `${extId}.cal`,
            pluginId: extId,
            value: "calibration",
            label: "Third-Party Cal",
            order: 100,
            testID: "r2-ext-cal-tab",
            visible: () => externalVisible(),
            render: () => <Text testID="r2-ext-cal-body">Third-Party Cal Body</Text>,
          });
          return { id: extId, ok: true };
        }
        return { id: "unused", ok: false };
      },
      uninstall: async (id) => {
        if (id === officialId) {
          officialDispose?.();
          officialDispose = null;
          installed.delete(id);
        } else if (id === extId) {
          extDispose?.();
          extDispose = null;
          installed.delete(id);
        }
      },
    });
    void activateHostExtensions(store);

    cleanup(host.on<boolean>("setExternalVisible", (next) => externalVisible.set(Boolean(next))));
    cleanup(host.on("uninstallOfficial", () => { void uninstallHostExtension(officialId); }));
    cleanup(host.on("installThirdParty", () => { void installHostExtension(new Uint8Array([1])); }));
    cleanup(host.on("uninstallExternal", () => { void uninstallHostExtension(extId); }));
    cleanup(host.on<DevicesWorkspaceTab>("setActiveTab", (next) => activeTab.set(next)));
    cleanup(() => {
      extDispose?.();
      officialDispose?.();
      unregisterPluginByOwner(extId);
      unregisterPluginByOwner(officialId);
      releaseHostExtensionsForStore(store);
      setExtensionsRuntimeForTest(null);
      controller.dispose();
      store.dispose();
    });

    return (
      <View class="flex-1 bg-background p-2 gap-2">
        <Text testID="r2-active-tab">{activeTab()}</Text>
        <DevicesWorkspacePage
          activeTab={activeTab()}
          onTabChange={(next) => activeTab.set(next)}
          developerMode={false}
          controller={controller}
          trackers={[sampleLiveTracker]}
          dongles={[{ id: sampleReceiver.dongleId!, connected: true, pairedCount: 1 }]}
          t={store.t}
          onOpenDongle={() => {}}
          onOpenTracker={() => {}}
          onOpenWifiConnect={() => {}}
          onOpenRemoteReceivers={() => {}}
          renderFirmware={() => <Text>Firmware</Text>}
        />
      </View>
    );
  }

  if (mode === "startup-pending-cal-target") {
    const { bridge } = createStubDeviceBridge();
    const controller = createDeviceManagementController(bridge);
    const store = createEngineStore({
      onOverview(listener) {
        listener({
          initial: true,
          profileEpoch: 1,
          updatedTrackers: [sampleLiveTracker],
          removedTrackers: [],
          dongles: [{ id: sampleReceiver.dongleId!, connected: true, pairedCount: 1 }],
        });
        return () => {};
      },
      onUiState(listener) {
        listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
        return () => {};
      },
      async dispatchCommand() { throw new Error("unexpected"); },
      format: (locale, key, args) => NativeI18n.format(locale, key, args),
      formatRich: (locale, key, args) => [{ kind: "Text", text: NativeI18n.format(locale, key, args) }],
      deviceMgmt: bridge,
    });
    const initialTab = String(host.params.initialTab ?? "calibration") as DevicesWorkspaceTab;
    const activeTab = signal<DevicesWorkspaceTab>(initialTab);
    const pendingTarget = signal<string | null>(samplePaired.persistentId);
    const extId = "dev.dangovr.slimenrf";
    let releaseActivation: (() => void) | null = null;
    let disposeExtTab: (() => void) | null = null;
    const installed: ExtensionInfo[] = [];

    setExtensionsRuntimeForTest({
      list: () => installed,
      activate: async (api) => {
        await new Promise<void>((resolve) => {
          releaseActivation = resolve;
        });
        const hostApi = api as DangoFbtPluginApi;
        installed.push({ id: extId, version: "1.0.0", build: 1, api: "2.0", state: "running" });
        disposeExtTab = hostApi.registerDevicesWorkspaceTab({
          id: `${extId}.calibration`,
          pluginId: extId,
          value: "calibration",
          label: "Cal",
          render: () => (
            <Text testID="r2-cal-received-target">
              {`target:${hostApi.devices.pendingCalibrationTarget() ?? "none"}`}
            </Text>
          ),
        });
        return [{ id: extId, ok: true }];
      },
      install: async () => ({ id: "unused", ok: false }),
      uninstall: async () => {},
    });
    void activateHostExtensions(store, {
      pendingCalibrationTarget: () => pendingTarget(),
      consumePendingCalibrationTarget: () => pendingTarget.set(null),
    });

    cleanup(host.on("resolveExtensions", () => {
      releaseActivation?.();
      releaseActivation = null;
    }));
    cleanup(() => {
      releaseActivation?.();
      releaseActivation = null;
      disposeExtTab?.();
      unregisterPluginByOwner(extId);
      releaseHostExtensionsForStore(store);
      setExtensionsRuntimeForTest(null);
      controller.dispose();
      store.dispose();
    });

    return (
      <View class="flex-1 bg-background p-2 gap-2">
        <Text testID="r2-ready">{String(hostExtensionsReady())}</Text>
        <Text testID="r2-active-tab">{activeTab()}</Text>
        <Text testID="r2-pending-target">{pendingTarget() ?? "none"}</Text>
        <DevicesWorkspacePage
          activeTab={activeTab()}
          onTabChange={(next) => {
            pendingTarget.set(null);
            activeTab.set(next);
          }}
          developerMode={false}
          controller={controller}
          trackers={[sampleLiveTracker]}
          dongles={[{ id: sampleReceiver.dongleId!, connected: true, pairedCount: 1 }]}
          t={store.t}
          onOpenDongle={() => {}}
          onOpenTracker={() => {}}
          onOpenWifiConnect={() => {}}
          onOpenRemoteReceivers={() => {}}
          renderFirmware={() => <Text>Firmware</Text>}
        />
      </View>
    );
  }

  if (mode === "app-tracker-key") {
    const mkTracker = (slot: number, byte: number, status: TrackerSummary["status"]): TrackerSummary => ({
      ...sampleLiveTracker,
      key: { slot, generation: 1 },
      identity: { kind: "Persistent", hardwareId: { kind: "HidRadio", wirelessAddr: [0, 17, 34, 51, 68, byte] } },
      status,
    });
    const trackers: TrackerSummary[] = [
      mkTracker(1, 0x11, { kind: "Disconnected" }),
      mkTracker(2, 0x12, { kind: "Active", status: "TimedOut" }),
      mkTracker(3, 0x13, { kind: "Error" }),
      mkTracker(4, 0x14, { kind: "Active", status: "Ok" }),
      mkTracker(5, 0x15, { kind: "Occluded" }),
      mkTracker(6, 0x16, { kind: "Busy" }),
    ];
    const resolved = signal("pending");
    const probeId = "dev.dangovr.probe.tracker-key";
    setExtensionsRuntimeForTest({
      list: () => [{ id: probeId, version: "1.0.0", build: 1, api: "2.0", state: "running" }],
      activate: async (api) => {
        const hostApi = api as DangoFbtPluginApi;
        resolved.set(JSON.stringify([
          hostApi.devices.trackerKey("hid:001122334411"),
          hostApi.devices.trackerKey("hid:001122334412"),
          hostApi.devices.trackerKey("hid:001122334413"),
          hostApi.devices.trackerKey("hid:001122334414"),
          hostApi.devices.trackerKey("hid:001122334415"),
          hostApi.devices.trackerKey("hid:001122334416"),
        ]));
        return [{ id: probeId, ok: true }];
      },
      install: async () => ({ id: "unused", ok: false }),
      uninstall: async () => {},
    });
    const { bridge: deviceBridge } = createStubDeviceBridge();
    createAppRuntime({
      initialRoute: "/devices",
      bridge: {
        onOverview(listener) {
          listener({ initial: true, profileEpoch: 1, updatedTrackers: trackers, removedTrackers: [], dongles: [] });
          return () => {};
        },
        onUiState(listener) {
          listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
          return () => {};
        },
        async dispatchCommand() { throw new Error("unexpected"); },
        format: (locale, key, args) => NativeI18n.format(locale, key, args),
        formatRich: (locale, key, args) => [{ kind: "Text", text: NativeI18n.format(locale, key, args) }],
        deviceMgmt: deviceBridge,
      },
    });
    cleanup(() => {
      unregisterPluginByOwner(probeId);
      setExtensionsRuntimeForTest(null);
    });
    return (
      <View class="flex-1 bg-background p-2">
        <Text testID="r2-app-tracker-keys">{resolved()}</Text>
      </View>
    );
  }

  if (mode === "hot-replace-calibration") {
    const { bridge } = createStubDeviceBridge();
    const controller = createDeviceManagementController(bridge);
    const store = createEngineStore({
      onOverview(listener) {
        listener({
          initial: true,
          profileEpoch: 1,
          updatedTrackers: [sampleLiveTracker],
          removedTrackers: [],
          dongles: [{ id: sampleReceiver.dongleId!, connected: true, pairedCount: 1 }],
        });
        return () => {};
      },
      onUiState(listener) {
        listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
        return () => {};
      },
      async dispatchCommand() { throw new Error("unexpected"); },
      format: (locale, key, args) => NativeI18n.format(locale, key, args),
      formatRich: (locale, key, args) => [{ kind: "Text", text: NativeI18n.format(locale, key, args) }],
      deviceMgmt: bridge,
    });
    const activeTab = signal<DevicesWorkspaceTab>("calibration");
    const pendingTarget = signal<string | null>(samplePaired.persistentId);
    const tabChanges = signal<readonly string[]>([]);
    const extId = "dev.dangovr.slimenrf";
    const installed = new Map<string, ExtensionInfo>([
      [extId, { id: extId, version: "1.0.0", build: 1, api: "2.0", state: "running" }],
    ]);
    let extApi: DangoFbtPluginApi | null = null;
    let disposeV1: (() => void) | null = null;
    let releaseReplacement: (() => void) | null = null;

    setExtensionsRuntimeForTest({
      list: () => Array.from(installed.values()),
      activate: async (api) => {
        extApi = api as DangoFbtPluginApi;
        disposeV1 = extApi.registerDevicesWorkspaceTab({
          id: `${extId}.calibration`,
          pluginId: extId,
          value: "calibration",
          label: "Cal v1",
          render: () => <Text testID="r2-hot-cal-body">cal-v1</Text>,
        });
        return [{ id: extId, ok: true }];
      },
      install: async () => {
        // Old disposer removes the calibration tab BEFORE the replacement registers after an async gap.
        disposeV1?.();
        disposeV1 = null;
        await new Promise<void>((resolve) => {
          releaseReplacement = resolve;
        });
        installed.set(extId, { id: extId, version: "2.0.0", build: 2, api: "2.0", state: "running" });
        disposeV1 = extApi!.registerDevicesWorkspaceTab({
          id: `${extId}.calibration`,
          pluginId: extId,
          value: "calibration",
          label: "Cal v2",
          render: () => (
            <Text testID="r2-hot-cal-body">
              {`cal-v2:${extApi!.devices.pendingCalibrationTarget() ?? "none"}`}
            </Text>
          ),
        });
        return { id: extId, ok: true };
      },
      uninstall: async () => {},
    });
    void activateHostExtensions(store, {
      pendingCalibrationTarget: () => pendingTarget(),
      consumePendingCalibrationTarget: () => pendingTarget.set(null),
    });

    cleanup(host.on("startHotReplace", () => {
      void installHostExtension(new Uint8Array([1]));
    }));
    cleanup(host.on("finishHotReplace", () => {
      releaseReplacement?.();
      releaseReplacement = null;
    }));
    cleanup(() => {
      releaseReplacement?.();
      releaseReplacement = null;
      disposeV1?.();
      unregisterPluginByOwner(extId);
      releaseHostExtensionsForStore(store);
      setExtensionsRuntimeForTest(null);
      controller.dispose();
      store.dispose();
    });

    return (
      <View class="flex-1 bg-background p-2 gap-2">
        <Text testID="r2-ready">{String(hostExtensionsReady())}</Text>
        <Text testID="r2-active-tab">{activeTab()}</Text>
        <Text testID="r2-pending-target">{pendingTarget() ?? "none"}</Text>
        <Text testID="r2-tab-changes">{tabChanges().join("|") || "none"}</Text>
        <DevicesWorkspacePage
          activeTab={activeTab()}
          onTabChange={(next) => {
            tabChanges.update((list) => [...list, next]);
            pendingTarget.set(null);
            activeTab.set(next);
          }}
          developerMode={false}
          controller={controller}
          trackers={[sampleLiveTracker]}
          dongles={[{ id: sampleReceiver.dongleId!, connected: true, pairedCount: 1 }]}
          t={store.t}
          onOpenDongle={() => {}}
          onOpenTracker={() => {}}
          onOpenWifiConnect={() => {}}
          onOpenRemoteReceivers={() => {}}
          renderFirmware={() => <Text>Firmware</Text>}
        />
      </View>
    );
  }

  if (mode === "dongle-channel-self-titled") {
    const { bridge } = createStubDeviceBridge();
    const controller = createDeviceManagementController(bridge);
    let publishUiState: ((state: { bvhRecording: boolean; themeId: "dango-dark"; locale: string; fastMode: boolean }) => void) | null = null;
    const store = createEngineStore({
      onOverview(listener) {
        listener({
          initial: true,
          profileEpoch: 1,
          updatedTrackers: [sampleLiveTracker],
          removedTrackers: [],
          dongles: [{ id: sampleReceiver.dongleId!, connected: true, pairedCount: 1 }],
        });
        return () => {};
      },
      onUiState(listener) {
        publishUiState = listener;
        listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
        return () => {};
      },
      async dispatchCommand() { throw new Error("unexpected"); },
      format: (locale, key, args) => NativeI18n.format(locale, key, args),
      formatRich: (locale, key, args) => [{ kind: "Text", text: NativeI18n.format(locale, key, args) }],
      deviceMgmt: bridge,
    });
    const router = createRouter(`/dongle/${sampleReceiver.dongleId}`);
    const titledOwner = "test.r2.reactive-title";
    let disposeSlimeNrf: (() => void) | null = null;
    const disposeReactivePanel = registerDonglePanel({
      id: `${titledOwner}.panel`,
      pluginId: titledOwner,
      title: () => (store.locale() === "zh-Hans" ? "动态面板标题" : "Dynamic Panel Title"),
      order: 90,
      placement: "detail",
      render: () => <Text testID="r2-reactive-panel-body">Reactive Body</Text>,
    });
    setExtensionsRuntimeForTest({
      list: () => [
        { id: SLIMENRF_MANAGER_PLUGIN_ID, version: "1.0.0", build: 1, api: "2.0", state: "running" },
      ],
      activate: async (api) => {
        disposeSlimeNrf = activateSlimeNrfManager(api as DangoFbtPluginApi);
        return [{ id: SLIMENRF_MANAGER_PLUGIN_ID, ok: true }];
      },
      install: async () => ({ id: "unused", ok: false }),
      uninstall: async () => {},
    });
    void activateHostExtensions(store);
    cleanup(host.on<string>("setLocale", (nextLocale) => {
      publishUiState?.({ bvhRecording: false, themeId: "dango-dark", locale: nextLocale, fastMode: false });
    }));
    cleanup(() => {
      disposeReactivePanel();
      disposeSlimeNrf?.();
      unregisterPluginByOwner(titledOwner);
      unregisterPluginByOwner(SLIMENRF_MANAGER_PLUGIN_ID);
      releaseHostExtensionsForStore(store);
      setExtensionsRuntimeForTest(null);
      controller.dispose();
      store.dispose();
    });

    return (
      <View class="flex-1 bg-background p-2 gap-2">
        <Text testID="r2-locale">{store.locale()}</Text>
        <DongleDetailPage
          store={store}
          router={router}
          id={sampleReceiver.dongleId!}
          source={{
            onDetails: (_id, publish) => {
              publish({ displayName: "SlimeNRF Dongle" });
              return () => {};
            },
          }}
          deviceMgmt={controller}
          charts={() => <View />}
        />
      </View>
    );
  }

  // mode === "dongle-split-metadata"
  const splitReceiver: ReceiverManagementSnapshot = {
    ...sampleReceiver,
    serial: "SER-1",
    dongleId: "DONGLE-9",
  };
  const splitTarget: FrozenTrackerTarget = {
    wireless: { ...samplePaired, receiverSerial: splitReceiver.serial },
  };
  const splitTracker: TrackerManagementSnapshot = {
    ...sampleTracker,
    target: splitTarget,
    capabilities: {
      ...sampleTracker.capabilities,
      link: { wirelessViaReceiver: { receiverSerial: splitReceiver.serial, slot: samplePaired.slot } },
    },
  };
  const splitLiveTracker: TrackerSummary = {
    ...sampleLiveTracker,
    dongleId: splitReceiver.dongleId,
  };
  const splitSnapshot: DeviceManagementSnapshot = {
    receivers: [splitReceiver],
    trackers: [splitTracker],
    untrackedDevices: [],
  };
  const { bridge } = createStubDeviceBridge({
    inspect: async () => splitSnapshot,
    onSnapshot(listener) {
      listener(splitSnapshot);
      return () => {};
    },
  });
  const controller = createDeviceManagementController(bridge);
  const store = createEngineStore({
    onOverview(listener) {
      listener({
        initial: true,
        profileEpoch: 1,
        updatedTrackers: [splitLiveTracker],
        removedTrackers: [],
        dongles: [{ id: splitReceiver.dongleId!, connected: true, pairedCount: 1 }],
      });
      return () => {};
    },
    onUiState(listener) {
      listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
      return () => {};
    },
    async dispatchCommand() { throw new Error("unexpected"); },
    format: (locale, key, args) => NativeI18n.format(locale, key, args),
    formatRich: (locale, key, args) => [{ kind: "Text", text: NativeI18n.format(locale, key, args) }],
    deviceMgmt: bridge,
  });
  const router = createRouter("/dongle/DONGLE-9");
  const events = signal<readonly string[]>([]);
  const owner = "test.r2.split-meta";
  registerReceiverMenuAction({
    id: `${owner}.board-match`,
    pluginId: owner,
    label: "Split Board Action",
    icon: "sliders",
    testID: "r2-plugin-rx-board-match",
    matches: (dongle) =>
      dongle.board === "nRF52840-Dongle"
      && dongle.manufacturer === "DangoLab"
      && dongle.model === "RxPro",
    onRun: (dongle) => {
      events.update((list) => [...list, `rx-split:${dongle.id}:${dongle.board}`]);
    },
  });
  cleanup(() => {
    unregisterPluginByOwner(owner);
    controller.dispose();
    store.dispose();
  });

  return (
    <View class="flex-1 bg-background p-2 gap-2">
      <Text testID="r2-events">{events().join("|") || "none"}</Text>
      <DongleDetailPage
        store={store}
        router={router}
        id="DONGLE-9"
        metadata={{
          trackers: {},
          dongles: {
            "SER-1": { board: "nRF52840-Dongle", manufacturer: "DangoLab" },
            "DONGLE-9": { customName: "Dongle Nine" },
          },
        }}
        source={{
          onDetails: (_id, publish) => {
            publish({
              displayName: "Dongle Nine",
              model: "RxPro",
            });
            return () => {};
          },
        }}
        deviceMgmt={controller}
        charts={() => <View />}
      />
    </View>
  );
}

if (host.params.pluginSlotsFixture) {
  mount(() => (
    <Window id="main" title="Plugin Slots Fixture">
      <PluginSlotsFixture />
    </Window>
  ));
} else if (host.params.round2Fixture) {
  mount(() => (
    <Window id="main" title="Round 2 Regression Fixture">
      <Round2RegressionFixture />
    </Window>
  ));
} else {
  const { expect, open, test } = nativeModule<typeof Test>("nsh/test");

  test("plugin host API version is 2.0", () => {
    expect(PLUGIN_HOST_API_VERSION).toBe("2.0");
  });

  test("registrations sort by order then id, preserve replacements from stale disposers, and block cross-owner overwrites", () => {
    const idA = "test.sdk.a";
    const idB = "test.sdk.b";
    const idC = "test.sdk.c";
    const render = () => <Text>ok</Text>;

    const disposeB = registerNavPage({ id: idB, pluginId: "test.sdk", title: "B", order: 10, render });
    const disposeA1 = registerNavPage({ id: idA, pluginId: "test.sdk", title: "A", order: 10, render });
    registerNavPage({ id: idC, pluginId: "test.sdk", title: "C", order: 5, render });
    const disposeA2 = registerNavPage({ id: idA, pluginId: "test.sdk", title: "A2", order: 20, render });

    const nav = navPluginPages().filter((p) => p.pluginId === "test.sdk");
    expect(nav.map((p) => `${p.id}:${p.title}`)).toEqual([
      `${idC}:C`,
      `${idB}:B`,
      `${idA}:A2`,
    ]);

    // Stale disposer from the superseded registration must not remove the replacement,
    // even when the caller reuses the exact same descriptor object.
    disposeA1();
    expect(navPluginPages().some((p) => p.id === idA && p.title === "A2")).toBe(true);

    const reused = { id: idA, pluginId: "test.sdk", title: "A3", order: 20, render };
    const disposeReusedOld = registerNavPage(reused);
    const disposeReusedNew = registerNavPage(reused);
    disposeReusedOld();
    expect(navPluginPages().some((p) => p.id === idA && p.title === "A3")).toBe(true);

    // Another plugin cannot clobber an id owned by test.sdk — neither in the same registry nor across registries.
    expect(() =>
      registerNavPage({ id: idA, pluginId: "test.other", title: "Hijack", render }),
    ).toThrow();
    expect(() =>
      registerSettingsPanel({ id: idA, pluginId: "test.other", title: "Cross-Registry Hijack", render }),
    ).toThrow();
    expect(() =>
      registerDevicesWorkspaceTab({ id: idA, pluginId: "test.other", value: "hijack", label: "Hijack", render }),
    ).toThrow();
    expect(() =>
      registerReceiverMenuAction({ id: idA, pluginId: "test.other", label: "Hijack", onRun: () => {} }),
    ).toThrow();
    expect(() =>
      registerTrackerMenuAction({ id: idA, pluginId: "test.other", label: "Hijack", onRun: () => {} }),
    ).toThrow();
    expect(() =>
      registerQuickCommand({ id: idA, pluginId: "test.other", title: "Hijack", onSelect: () => {} }),
    ).toThrow();
    expect(navPluginPages().some((p) => p.id === idA && p.pluginId === "test.sdk" && p.title === "A3")).toBe(true);
    expect(settingsPluginPanels().some((p) => p.id === idA)).toBe(false);

    unregisterPluginPanel(idC);
    disposeA2();
    disposeReusedNew();
    disposeB();
    expect(navPluginPages().filter((p) => p.pluginId === "test.sdk")).toEqual([]);
  });

  test("API 2.0 UI slots sort by order then id, guard against stale disposers and hijacks, and clean up via unregister and scope", () => {
    const owner = "test.api2.slots";
    const render = () => <Text>tab</Text>;

    try {
      const disposeTabB = registerDevicesWorkspaceTab({
        id: `${owner}.tab.b`, pluginId: owner, value: "b", label: "B", order: 20, render,
      });
      const disposeTabA1 = registerDevicesWorkspaceTab({
        id: `${owner}.tab.a`, pluginId: owner, value: "a", label: "A1", order: 10, render,
      });
      const disposeTabA2 = registerDevicesWorkspaceTab({
        id: `${owner}.tab.a`, pluginId: owner, value: "a", label: "A2", order: 5, render,
      });
      disposeTabA1();
      expect(devicesWorkspacePluginTabs().filter((t) => t.pluginId === owner).map((t) => `${t.id}:${t.label}`)).toEqual([
        `${owner}.tab.a:A2`,
        `${owner}.tab.b:B`,
      ]);

      const disposeRxB = registerReceiverMenuAction({
        id: `${owner}.rx.b`, pluginId: owner, label: "RX B", order: 30, onRun: () => {},
      });
      const disposeRxA = registerReceiverMenuAction({
        id: `${owner}.rx.a`, pluginId: owner, label: "RX A", order: 10, onRun: () => {},
      });
      expect(receiverMenuPluginActions().filter((a) => a.pluginId === owner).map((a) => a.id)).toEqual([
        `${owner}.rx.a`,
        `${owner}.rx.b`,
      ]);

      const disposeTrkB = registerTrackerMenuAction({
        id: `${owner}.trk.b`, pluginId: owner, label: "TRK B", order: 15, onRun: () => {},
      });
      const disposeTrkA = registerTrackerMenuAction({
        id: `${owner}.trk.a`, pluginId: owner, label: "TRK A", order: 15, onRun: () => {},
      });
      expect(trackerMenuPluginActions().filter((a) => a.pluginId === owner).map((a) => a.id)).toEqual([
        `${owner}.trk.a`,
        `${owner}.trk.b`,
      ]);

      const disposeCmdB = registerQuickCommand({
        id: `${owner}.cmd.b`, pluginId: owner, title: "Cmd B", order: 50, onSelect: () => {},
      });
      const disposeCmdA = registerQuickCommand({
        id: `${owner}.cmd.a`, pluginId: owner, title: "Cmd A", order: 1, onSelect: () => {},
      });
      expect(quickCommandPluginEntries().filter((c) => c.pluginId === owner).map((c) => c.id)).toEqual([
        `${owner}.cmd.a`,
        `${owner}.cmd.b`,
      ]);

      // Cross-owner hijack is rejected across new slots as well.
      expect(() =>
        registerQuickCommand({ id: `${owner}.tab.a`, pluginId: "test.attacker", title: "Steal", onSelect: () => {} }),
      ).toThrow();

      // Activation scope tracks all 4 new registries.
      const scope = getPluginActivationScope(owner);
      expect(scope).not.toBeNull();
      expect(Array.from(scope!.devicesWorkspaceTabIds).sort()).toEqual([`${owner}.tab.a`, `${owner}.tab.b`]);
      expect(Array.from(scope!.receiverMenuActionIds).sort()).toEqual([`${owner}.rx.a`, `${owner}.rx.b`]);
      expect(Array.from(scope!.trackerMenuActionIds).sort()).toEqual([`${owner}.trk.a`, `${owner}.trk.b`]);
      expect(Array.from(scope!.quickCommandIds).sort()).toEqual([`${owner}.cmd.a`, `${owner}.cmd.b`]);

      // unregister(id) removes individual entries across any of the 4 new registries.
      unregisterPluginPanel(`${owner}.tab.b`);
      unregisterPluginPanel(`${owner}.rx.b`);
      unregisterPluginPanel(`${owner}.trk.b`);
      unregisterPluginPanel(`${owner}.cmd.b`);
      expect(devicesWorkspacePluginTabs().some((t) => t.id === `${owner}.tab.b`)).toBe(false);
      expect(receiverMenuPluginActions().some((a) => a.id === `${owner}.rx.b`)).toBe(false);
      expect(trackerMenuPluginActions().some((a) => a.id === `${owner}.trk.b`)).toBe(false);
      expect(quickCommandPluginEntries().some((c) => c.id === `${owner}.cmd.b`)).toBe(false);

      // unregisterPluginByOwner cleans everything remaining.
      unregisterPluginByOwner(owner);
      expect(devicesWorkspacePluginTabs().some((t) => t.pluginId === owner)).toBe(false);
      expect(receiverMenuPluginActions().some((a) => a.pluginId === owner)).toBe(false);
      expect(trackerMenuPluginActions().some((a) => a.pluginId === owner)).toBe(false);
      expect(quickCommandPluginEntries().some((c) => c.pluginId === owner)).toBe(false);
      expect(getPluginActivationScope(owner)).toBeNull();

      // Disposing after owner teardown is a safe no-op.
      disposeTabA2();
      disposeTabB();
      disposeRxA();
      disposeRxB();
      disposeTrkA();
      disposeTrkB();
      disposeCmdA();
      disposeCmdB();
    } finally {
      unregisterPluginByOwner(owner);
    }
  });

  test("host.i18n resolves active locale -> base tag -> en -> host store.t, interpolates { $var }, and cleans up on owner teardown", () => {
    const activeLocale = signal("en");
    const baseStore = mockStore();
    const store = {
      ...baseStore,
      locale: () => activeLocale(),
      setLocale: (next: string) => activeLocale.set(next),
    };
    const i18n = createPluginHostI18n(store);
    const owner = "test.i18n.owner";

    try {
      const dispose = i18n.registerCatalog(owner, {
        en: {
          "plugin.hello": "Hello { $name } ({ $count })",
          "plugin.en_only": "English fallback: {$item}",
        },
        zh: {
          "plugin.base_zh": "中文基线 { $n }",
        },
        "zh-Hans": {
          "plugin.hello": "你好 { $name }（{ $count }）",
        },
      });

      expect(getPluginActivationScope(owner)?.i18nCatalogCount).toBe(1);

      // Default locale is "en".
      expect(i18n.locale()).toBe("en");
      expect(i18n.t("plugin.hello", { name: "Dango", count: 3 })).toBe("Hello Dango (3)");
      expect(i18n.t("plugin.en_only", { item: "IMU" })).toBe("English fallback: IMU");
      // Unknown placeholder stays intact; unknown key falls through to host store.t.
      expect(i18n.t("plugin.hello", { name: "Dango" })).toBe("Hello Dango ({ $count })");
      expect(i18n.t("host-only-key")).toBe("host-only-key");

      // Switch to zh-Hans: resolves exact locale, falls back to base "zh" and then "en".
      store.setLocale?.("zh-Hans");
      expect(i18n.locale()).toBe("zh-Hans");
      expect(i18n.t("plugin.hello", { name: "团子", count: 5 })).toBe("你好 团子（5）");
      expect(i18n.t("plugin.base_zh", { n: 2 })).toBe("中文基线 2");
      expect(i18n.t("plugin.en_only", { item: "IMU" })).toBe("English fallback: IMU");

      // Owner teardown removes catalog automatically (even without calling dispose).
      unregisterPluginByOwner(owner);
      expect(getPluginActivationScope(owner)).toBeNull();
      expect(i18n.t("plugin.hello", { name: "团子", count: 5 })).toBe("plugin.hello");

      // Stale disposer after owner teardown is safe.
      dispose();
    } finally {
      unregisterPluginByOwner(owner);
      store.dispose();
    }
  });

  test("host.devices enforces Tier A/B/C confirmation guards, supports invokeCustom/calibration, and cleans up onSnapshot on unload", async () => {
    const { bridge, actions, batchActions, calibrationCalls, emitSnapshot } = createStubDeviceBridge();
    const store = createEngineStore({
      onOverview: () => () => {},
      onUiState: (listener) => {
        listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
        return () => {};
      },
      dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
      format: (_locale, key) => key,
      formatRich: (_locale, key) => [{ kind: "Text", text: key }],
      deviceMgmt: bridge,
    });
    const devices = createPluginHostDevices(store);
    const prompts: PluginDeviceConfirmRequest[] = [];
    let allowConfirm = false;

    setExtensionsRuntimeForTest({
      list: () => [
        { id: "dev.dangovr.active-official", version: "1.0.0", build: 1, api: "2.0", state: "running" },
        { id: "com.vendor.acme", version: "1.0.0", build: 1, api: "2.0", state: "running" },
        { id: "com.community.helper", version: "1.0.0", build: 1, api: "2.0", state: "running" },
      ],
      activate: async () => [],
      install: async () => ({ id: "unused", ok: false }),
      uninstall: async () => {},
    });
    setDeviceActionConfirmForTest(async (req) => {
      prompts.push(req);
      return allowConfirm;
    });
    const disposeVendorNs = registerVendorPluginNamespace("com.vendor.acme", "acme");
    const disposeCustomOfficial = registerOfficialPluginId("dev.dangovr.custom-builtin");

    try {
      // Tier classification checks: known official IDs stay "community" until active in Extensions.list().
      expect(classifyPluginTier("dev.dangovr.slimenrf")).toBe("community");
      expect(classifyPluginTier("dev.dangovr.slimenrf.devtools")).toBe("community");
      expect(classifyPluginTier("dev.dangovr.active-official")).toBe("official");
      expect(classifyPluginTier("dev.dangovr.custom-builtin")).toBe("official");
      expect(classifyPluginTier("dev.dangovr.spoofed-inactive")).toBe("community");
      expect(classifyPluginTier("com.vendor.acme")).toBe("vendor");
      expect(classifyPluginTier("com.community.helper")).toBe("community");
      expect(classifyPluginTier(undefined)).toBe("community");

      // Snapshot & inspect.
      expect(devices.snapshot()?.receivers[0]?.serial).toBe("RX-TEST-1");
      expect((await devices.inspect()).trackers[0]?.persistentId).toBe(samplePaired.persistentId);

      // onSnapshot delivers initial + push snapshots and stops after unregisterPluginByOwner.
      const seenReceivers: (string | undefined)[] = [];
      devices.onSnapshot("com.community.helper", (snap) => {
        seenReceivers.push(snap?.receivers[0]?.serial);
      });
      expect(seenReceivers).toEqual(["RX-TEST-1"]);
      emitSnapshot({
        ...sampleSnapshot,
        receivers: [{ ...sampleReceiver, serial: "RX-TEST-2" }],
      });
      expect(seenReceivers).toEqual(["RX-TEST-1", "RX-TEST-2"]);
      unregisterPluginByOwner("com.community.helper");
      emitSnapshot({
        ...sampleSnapshot,
        receivers: [{ ...sampleReceiver, serial: "RX-TEST-3" }],
      });
      expect(seenReceivers).toEqual(["RX-TEST-1", "RX-TEST-2"]);

      // Non-destructive actions and sharedRead invokeCustom execute without prompting even for Tier C.
      await expect(
        devices.executeTrackerAction(sampleWirelessTarget, "identify", { pluginId: "com.community.helper" }),
      ).resolves.toBe("accepted");
      const sharedOutcome = await devices.invokeCustom(
        { kind: "receiver", receiverSerial: "RX-TEST-1" },
        { namespace: "slimenrf", command: "getDiag", lease: "sharedRead" },
        { pluginId: "com.community.helper" },
      );
      expect(sharedOutcome).toEqual({
        customPayload: { namespace: "slimenrf", data: { ok: true, command: "getDiag" } },
      });
      expect(prompts.length).toBe(0);

      // Tier C destructive actions: cancel aborts without calling bridge!
      allowConfirm = false;
      const beforeCancelCount = actions.length;
      await expect(
        devices.executeReceiverAction("RX-TEST-1", "reboot", { pluginId: "com.community.helper" }),
      ).rejects.toThrow("Device action cancelled by user");
      await expect(
        devices.executeTrackerAction(sampleWirelessTarget, "shutdown", { pluginId: "com.community.helper" }),
      ).rejects.toThrow("Device action cancelled by user");
      await expect(
        devices.executeTrackerAction(sampleWirelessTarget, "factoryReset", { pluginId: "com.community.helper" }),
      ).rejects.toThrow("Device action cancelled by user");
      await expect(
        devices.executeReceiverAction("RX-TEST-1", "clearAllPairings", { pluginId: "com.community.helper" }),
      ).rejects.toThrow("Device action cancelled by user");
      await expect(
        devices.executeTrackerAction(sampleWirelessTarget, "unpair", { pluginId: "com.community.helper" }),
      ).rejects.toThrow("Device action cancelled by user");
      await expect(
        devices.executeTrackerAction(sampleWirelessTarget, { enterDfu: { mode: "uf2" } }, { pluginId: "com.community.helper" }),
      ).rejects.toThrow("Device action cancelled by user");
      await expect(
        devices.executeTrackerAction(sampleWirelessTarget, { resetCalibration: { scopes: ["zro"] } }, { pluginId: "com.community.helper" }),
      ).rejects.toThrow("Device action cancelled by user");
      await expect(
        devices.invokeCustom(
          { kind: "tracker", target: sampleWirelessTarget },
          { namespace: "slimenrf", command: "setTdma", payload: { enabled: true } },
          { pluginId: "com.community.helper" },
        ),
      ).rejects.toThrow("Device action cancelled by user");
      await expect(
        devices.executeBatchTrackerActions([sampleWirelessTarget], "reboot", { pluginId: "com.community.helper" }),
      ).rejects.toThrow("Device action cancelled by user");
      // Spoofed inactive dev.dangovr.* id is NOT Tier A and must also prompt.
      await expect(
        devices.executeReceiverAction("RX-TEST-1", "reboot", { pluginId: "dev.dangovr.spoofed-inactive" }),
      ).rejects.toThrow("Device action cancelled by user");

      expect(actions.length).toBe(beforeCancelCount);
      expect(batchActions.length).toBe(0);
      expect(prompts.length).toBe(10);

      // Tier C approve executes!
      allowConfirm = true;
      const approvedCustom = await devices.invokeCustom(
        { kind: "tracker", target: sampleWirelessTarget },
        { namespace: "slimenrf", command: "setTdma", payload: { enabled: true } },
        { pluginId: "com.community.helper", reason: "Enable TDMA" },
      );
      expect(approvedCustom).toEqual({
        customPayload: { namespace: "slimenrf", data: { ok: true, command: "setTdma" } },
      });
      const lastAction = actions.at(-1)!;
      expect("tracker" in lastAction && lastAction.tracker.action).toEqual({
        custom: { namespace: "slimenrf", command: "setTdma", lease: "exclusiveControl", payload: { enabled: true } },
      });

      // Tier B vendor: matching namespace bypasses prompt; foreign namespace & standard reboot still prompt.
      const promptsBeforeVendor = prompts.length;
      allowConfirm = false;
      await expect(
        devices.invokeCustom(
          { kind: "receiver", receiverSerial: "RX-TEST-1" },
          { namespace: "acme", command: "calibrateRadio", lease: "exclusiveSession" },
          { pluginId: "com.vendor.acme" },
        ),
      ).resolves.toEqual({
        customPayload: { namespace: "acme", data: { ok: true, command: "calibrateRadio" } },
      });
      expect(prompts.length).toBe(promptsBeforeVendor);

      await expect(
        devices.invokeCustom(
          { kind: "receiver", receiverSerial: "RX-TEST-1" },
          { namespace: "slimenrf", command: "setAllTestMode", lease: "exclusiveControl" },
          { pluginId: "com.vendor.acme" },
        ),
      ).rejects.toThrow("Device action cancelled by user");
      await expect(
        devices.executeReceiverAction("RX-TEST-1", "reboot", { pluginId: "com.vendor.acme" }),
      ).rejects.toThrow("Device action cancelled by user");
      expect(prompts.length).toBe(promptsBeforeVendor + 2);

      // Inactive known official ID must NOT bypass confirmation when absent from Extensions.list().
      const promptsBeforeInactiveOfficial = prompts.length;
      await expect(
        devices.executeReceiverAction("RX-TEST-1", "reboot", { pluginId: "dev.dangovr.slimenrf" }),
      ).rejects.toThrow("Device action cancelled by user");
      expect(prompts.length).toBe(promptsBeforeInactiveOfficial + 1);

      // Active Tier A official (and explicitly registered official ID) bypasses confirmation completely.
      const promptsBeforeOfficial = prompts.length;
      await expect(
        devices.executeReceiverAction("RX-TEST-1", "reboot", { pluginId: "dev.dangovr.custom-builtin" }),
      ).resolves.toBe("accepted");
      await expect(
        devices.invokeCustom(
          { kind: "tracker", target: sampleWirelessTarget },
          { namespace: "slimenrf", command: "setTdma", lease: "exclusiveSession" },
          { pluginId: "dev.dangovr.active-official" },
        ),
      ).resolves.toEqual({
        customPayload: { namespace: "slimenrf", data: { ok: true, command: "setTdma" } },
      });
      expect(prompts.length).toBe(promptsBeforeOfficial);

      // Calibration facade delegates cleanly.
      expect(devices.calibration.active()).toBeNull();
      const started = await devices.calibration.start(sampleWirelessTarget, "gyroZro");
      expect(started.sessionId).toBe(7);
      expect(devices.calibration.active()?.sessionId).toBe(7);
      const polled = await devices.calibration.poll(7);
      expect(polled.stage).toBe("applied");
      const stopped = await devices.calibration.stopObservation(7);
      expect(stopped.stage).toBe("observingStopped");
      expect(calibrationCalls).toEqual(["start:gyroZro", "poll:7", "stop:7"]);
    } finally {
      disposeVendorNs();
      disposeCustomOfficial();
      unregisterPluginByOwner("com.community.helper");
      setExtensionsRuntimeForTest(null);
      store.dispose();
    }
  });

  test("host.devtools exposes reactive developerMode and gates controller acquisition to Tier A official extensions", async () => {
    const { bridge, calls } = createStubDevToolsBridge();
    const ctrl = createDevToolsController(bridge);
    const devMode = signal(false);
    const devtools = createPluginHostDevTools(ctrl, () => devMode());

    setExtensionsRuntimeForTest({
      list: () => [
        { id: "dev.dangovr.slimenrf.devtools", version: "1.0.0", build: 1, api: "2.0", state: "running" },
        { id: "com.community.curious", version: "1.0.0", build: 1, api: "2.0", state: "running" },
      ],
      activate: async () => [],
      install: async () => ({ id: "unused", ok: false }),
      uninstall: async () => {},
    });

    try {
      expect(devtools.developerMode()).toBe(false);
      devMode.set(true);
      expect(devtools.developerMode()).toBe(true);

      expect(() => devtools.acquire("com.community.curious")).toThrow(/DevTools access denied/);
      expect(() => devtools.acquire("dev.dangovr.fake-unregistered")).toThrow(/DevTools access denied/);
      expect(() => devtools.acquire("dev.dangovr.slimenrf")).toThrow(/DevTools access denied/);

      const handle = devtools.acquire("dev.dangovr.slimenrf.devtools");
      expect(Object.isFrozen(handle)).toBe(true);
      await handle.queryHidLog({
        receiverSerial: null,
        trackerSlot: null,
        category: null,
        direction: null,
        afterSeq: 0,
        limit: 50,
      });
      expect(calls).toEqual(["queryHidLog"]);
    } finally {
      setExtensionsRuntimeForTest(null);
    }
  });

  test("dongle, tracker, and settings panels register and unregister cleanly", () => {
    const render = () => <Text>panel</Text>;
    const disposeDongle = registerDonglePanel({
      id: "test.sdk.dongle",
      pluginId: "test.sdk",
      title: "Dongle",
      render,
    });
    const disposeTracker = registerTrackerPanel({
      id: "test.sdk.tracker",
      pluginId: "test.sdk",
      title: "Tracker",
      render,
    });
    const disposeSettings = registerSettingsPanel({
      id: "test.sdk.settings",
      pluginId: "test.sdk",
      title: "Settings",
      render,
    });

    expect(donglePluginPanels().some((p) => p.id === "test.sdk.dongle")).toBe(true);
    expect(trackerPluginPanels().some((p) => p.id === "test.sdk.tracker")).toBe(true);
    expect(settingsPluginPanels().some((p) => p.id === "test.sdk.settings")).toBe(true);

    disposeDongle();
    disposeTracker();
    disposeSettings();

    expect(donglePluginPanels().some((p) => p.id === "test.sdk.dongle")).toBe(false);
    expect(trackerPluginPanels().some((p) => p.id === "test.sdk.tracker")).toBe(false);
    expect(settingsPluginPanels().some((p) => p.id === "test.sdk.settings")).toBe(false);
  });

  test("unregisterPluginByOwner rolls back only the failing plugin's registrations", () => {
    const render = () => <Text>panel</Text>;
    const disposeGoodNav = registerNavPage({ id: "good.nav", pluginId: "dev.good", title: "Good", render });
    const disposeGoodDongle = registerDonglePanel({ id: "good.dongle", pluginId: "dev.good", title: "Good", render });

    registerNavPage({ id: "bad.nav", pluginId: "dev.bad", title: "Bad", render });
    registerDonglePanel({ id: "bad.dongle", pluginId: "dev.bad", title: "Bad", render });
    registerTrackerPanel({ id: "bad.tracker", pluginId: "dev.bad", title: "Bad", render });
    registerSettingsPanel({ id: "bad.settings", pluginId: "dev.bad", title: "Bad", render });
    registerDevicesWorkspaceTab({ id: "bad.tab", pluginId: "dev.bad", value: "bad", label: "Bad", render });
    registerReceiverMenuAction({ id: "bad.rx", pluginId: "dev.bad", label: "Bad", onRun: () => {} });
    registerTrackerMenuAction({ id: "bad.trk", pluginId: "dev.bad", label: "Bad", onRun: () => {} });
    registerQuickCommand({ id: "bad.cmd", pluginId: "dev.bad", title: "Bad", onSelect: () => {} });

    unregisterPluginByOwner("dev.bad");

    expect(navPluginPages().some((p) => p.pluginId === "dev.bad")).toBe(false);
    expect(donglePluginPanels().some((p) => p.pluginId === "dev.bad")).toBe(false);
    expect(trackerPluginPanels().some((p) => p.pluginId === "dev.bad")).toBe(false);
    expect(settingsPluginPanels().some((p) => p.pluginId === "dev.bad")).toBe(false);
    expect(devicesWorkspacePluginTabs().some((p) => p.pluginId === "dev.bad")).toBe(false);
    expect(receiverMenuPluginActions().some((p) => p.pluginId === "dev.bad")).toBe(false);
    expect(trackerMenuPluginActions().some((p) => p.pluginId === "dev.bad")).toBe(false);
    expect(quickCommandPluginEntries().some((p) => p.pluginId === "dev.bad")).toBe(false);
    expect(navPluginPages().some((p) => p.id === "good.nav")).toBe(true);
    expect(donglePluginPanels().some((p) => p.id === "good.dongle")).toBe(true);

    disposeGoodNav();
    disposeGoodDongle();
  });

  test("createPluginHostStore exposes only read-only public fields and caches projected snapshots", () => {
    let pushOverview!: (delta: OverviewDelta) => void;
    const row1: TrackerSummary = {
      key: { slot: 3, generation: 2 },
      rowRevision: 1,
      identity: { kind: "Persistent", hardwareId: { kind: "Driver", hardwareId: "drv-1" } },
      status: { kind: "Active", status: "Ok" },
      tps: 90,
      batteryPct: 0.8,
      dongleId: "rx-a",
    };
    const store = createEngineStore({
      onOverview(listener) {
        pushOverview = listener;
        listener({
          initial: true,
          profileEpoch: 1,
          updatedTrackers: [row1],
          removedTrackers: [],
          dongles: [{ id: "rx-a", connected: true, pairedCount: 2 }],
        });
        return () => {};
      },
      onUiState(listener) {
        listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
        return () => {};
      },
      async dispatchCommand() { throw new Error("should not be called"); },
      format: (_locale, key) => key,
      formatRich: (_locale, key) => [{ kind: "Text", text: key }],
    });

    try {
      const hostStore = createPluginHostStore(store) as unknown as Record<string, unknown>;
      expect(hostStore.applyDelta).toBeUndefined();
      expect(hostStore.dispose).toBeUndefined();
      expect(hostStore.requestReset).toBeUndefined();
      expect(hostStore.setLocale).toBeUndefined();

      const snapA = createPluginHostStore(store);
      const t1 = snapA.tracker("3:2");
      const t2 = snapA.tracker({ slot: 3, generation: 2 });
      expect(t1).toBe(t2);
      expect(t1?.tps).toBe(90);
      expect((t1 as unknown as Record<string, unknown>).identity).toBeUndefined();
      expect((t1 as unknown as Record<string, unknown>).rowRevision).toBeUndefined();

      const d1 = snapA.dongles();
      const d2 = snapA.dongles();
      expect(d1).toBe(d2);
      expect(d1).toEqual([{ id: "rx-a", connected: true, pairedCount: 2 }]);

      pushOverview({
        initial: false,
        profileEpoch: 1,
        updatedTrackers: [{ ...row1, rowRevision: 2, tps: 120 }],
        removedTrackers: [],
      });
      const t3 = snapA.tracker("3:2");
      expect(t3).not.toBe(t1);
      expect(t3?.tps).toBe(120);

      // Concurrent activation calls share the exact same promise instance.
      const p1 = activateHostExtensions(store);
      const p2 = activateHostExtensions(store);
      expect(p1).toBe(p2);
    } finally {
      setExtensionsRuntimeForTest(null);
      store.dispose();
    }
  });

  test("plugin and dongle routes reject malformed percent-encoding and icon guard rejects unknown names", () => {
    expect(parseRoute("/plugin/dev.example.demo")).toBe("/plugin/dev.example.demo");
    expect(parsePluginRoute("/plugin/dev.example%2Fdemo")).toBe("dev.example/demo");
    expect(parsePluginRoute("/plugin/%E0%A4%A")).toBeNull();
    expect(parseRoute("/plugin/%E0%A4%A")).toBeNull();
    expect(parseDongleRoute("/dongle/%E0%A4%A")).toBeNull();
    expect(parseRoute("/dongle/%E0%A4%A")).toBeNull();
    expect(isIconName("sliders")).toBe(true);
    expect(isIconName("plug")).toBe(true);
    expect(isIconName("does-not-exist")).toBe(false);
  });

  test("mounted detail pages keep plugin state across telemetry ticks, update on metadata/connection changes, and recover from errors", async () => {
    const app = await open("../test/fixtures/pluginHostUi.tsx", {
      width: 1120, height: 900, platform: "linux", host: {},
    });

    // Tracker detail: canonical UDP persistentId includes sensorIndex, sibling panel survives flaky errors.
    await app.waitFor("renders=1|id=udp:AA:BB:CC:DD:EE:FF:2|conn=true|mfr=|model=|clicks=0");
    expect(app.shows("Plugin panel failed to render: Error: boom-once")).toBe(true);
    expect(app.shows("Plugin panel failed to render: Error: boom-replace")).toBe(true);

    // Increment local plugin state, then send telemetry ticks: renderer must NOT rerun.
    await app.press("id:tracker-plugin-inc");
    await app.waitFor("renders=1|id=udp:AA:BB:CC:DD:EE:FF:2|conn=true|mfr=|model=|clicks=1");
    await app.host.send("trackerTelemetryTick", true);
    await app.host.send("trackerTelemetryTick", true);
    await app.waitFor("renders=1|id=udp:AA:BB:CC:DD:EE:FF:2|conn=true|mfr=|model=|clicks=1");

    // Async metadata arrival updates rendered context; identical repeat publish does NOT rerun renderer.
    await app.host.send("trackerRepeatDetails", true);
    await app.waitFor("renders=2|id=udp:AA:BB:CC:DD:EE:FF:2|conn=true|mfr=DangoLab|model=SmolV2|clicks=1");
    await app.host.send("trackerRepeatDetails", true);
    await app.waitFor("renders=2|id=udp:AA:BB:CC:DD:EE:FF:2|conn=true|mfr=DangoLab|model=SmolV2|clicks=1");

    // TimedOut status reflects as connected=false, then recovers to connected=true.
    await app.host.send("trackerTimeout", true);
    await app.waitFor("renders=3|id=udp:AA:BB:CC:DD:EE:FF:2|conn=false|mfr=DangoLab|model=SmolV2|clicks=1");
    await app.host.send("trackerTimeout", false);
    await app.waitFor("renders=4|id=udp:AA:BB:CC:DD:EE:FF:2|conn=true|mfr=DangoLab|model=SmolV2|clicks=1");

    // ErrorBoundary recovery via replacing a STILL-ERRORING panel (without pressing Retry first),
    // and via Retry button on a separate failing panel.
    await app.host.send("replaceFlaky", true);
    await app.waitFor("Replaced OK");
    expect(app.shows("Plugin panel failed to render: Error: boom-replace")).toBe(false);
    expect(app.shows("Plugin panel failed to render: Error: boom-once")).toBe(true);
    await app.host.send("clearFlaky", true);
    await app.press("label:Retry");
    await app.waitFor("Flaky OK");

    // Dongle detail: pairedCount ticks do not rerun renderer; metadata & disconnect update it.
    await app.host.send("mode", "dongle");
    await app.waitFor("renders=1|id=rx-plugin-1|conn=true|mfr=|model=|board=|clicks=0");
    await app.press("id:dongle-plugin-inc");
    await app.waitFor("renders=1|id=rx-plugin-1|conn=true|mfr=|model=|board=|clicks=1");
    await app.host.send("donglePairedTick", true);
    await app.host.send("donglePairedTick", true);
    await app.waitFor("renders=1|id=rx-plugin-1|conn=true|mfr=|model=|board=|clicks=1");
    await app.host.send("dongleDetails", { manufacturer: "DangoLab", model: "RxPro", board: "nRF52840" });
    await app.waitFor("renders=2|id=rx-plugin-1|conn=true|mfr=DangoLab|model=RxPro|board=nRF52840|clicks=1");
    await app.host.send("dongleDetails", { manufacturer: "DangoLab", model: "RxPro", board: "nRF52840" });
    await app.waitFor("renders=2|id=rx-plugin-1|conn=true|mfr=DangoLab|model=RxPro|board=nRF52840|clicks=1");
    await app.host.send("dongleConnected", false);
    await app.waitFor("renders=3|id=rx-plugin-1|conn=false|mfr=DangoLab|model=RxPro|board=nRF52840|clicks=1");

    // Navbar: unknown plugin icon falls back cleanly and updates on re-registration (desktop & compact sheet).
    await app.host.send("mode", "navbar");
    await app.waitFor("Unknown Icon Page");
    await app.host.send("updateNavPage", true);
    await app.waitFor("Updated Nav Page");
    await app.host.send("mode", "compact-navbar");
    await app.press("label:More");
    await app.waitFor("Updated Nav Page");

    // Settings -> Plugins renders registered settings panels.
    await app.host.send("mode", "settings");
    await app.waitFor("Fixture Settings Card");
    expect(app.shows("Fixture Settings Body")).toBe(true);
  });

  test("API 2.0 UI slots isolate throwing tabs and menu actions in ErrorBoundary and run QuickSearch commands", async () => {
    const dialogChoices = ["cancel", "confirm"];
    const app = await open("./plugins.test.tsx", {
      width: 1120,
      height: 900,
      platform: "linux",
      host: { params: { pluginSlotsFixture: true } },
      modules: {
        "nsh/base": {
          "AlertDialog.show": async () => ({ action: dialogChoices.shift() ?? "cancel", value: null }),
        },
      },
    });

    // 1. DevicesWorkspacePage: calibration is 100% plugin-owned; unregistering the active
    // calibration tab reconciles back to "overview". Custom RF Lab tab also reconciles back
    // to "overview" when hidden (never jumping back when visible returns), and throwing Broken
    // Tab is isolated by ErrorBoundary with Retry.
    await app.waitFor("id:devices-tab-rf-lab");
    expect(app.shows("id:devices-tab-plugin-cal")).toBe(true);
    expect(app.shows("id:devices-tab-calibration")).toBe(false);
    await app.press("id:devices-tab-plugin-cal");
    await app.waitFor("Plugin Calibration Body");

    // Unregistering the plugin calibration tab hides the tab and reconciles activeTab back to "overview".
    await app.host.send("unregisterCalTab", true);
    await app.waitUntil(() => app.texts("id:slot-tab")[0] === "overview");
    expect(app.shows("id:devices-tab-plugin-cal")).toBe(false);
    expect(app.shows("id:devices-tab-calibration")).toBe(false);
    expect(app.shows("id:devices-overview")).toBe(true);

    // Selecting RF Lab then hiding it reconciles activeTab back to "overview" via onTabChange,
    // and restoring visibility keeps the workspace on "overview".
    await app.press("id:devices-tab-rf-lab");
    await app.waitFor("id:plugin-tab-rf-body");
    expect(app.shows("RF Lab Active")).toBe(true);
    await app.host.send("setRfTabVisible", false);
    await app.waitUntil(() => app.texts("id:slot-tab")[0] === "overview");
    expect((app.texts("id:slot-tab-changes")[0] ?? "").split("|").at(-1)).toBe("overview");
    expect(app.shows("id:devices-overview")).toBe(true);
    await app.host.send("setRfTabVisible", true);
    await app.waitFor("id:devices-tab-rf-lab");
    expect(app.texts("id:slot-tab")[0]).toBe("overview");
    expect(app.shows("id:devices-overview")).toBe(true);
    expect(app.shows("id:plugin-tab-rf-body")).toBe(false);

    await app.press("id:devices-tab-broken");
    await app.waitFor("Plugin panel failed to render: Error: workspace-tab-boom");
    await app.host.send("clearBrokenTab", true);
    await app.press("label:Retry");
    await app.waitFor("Broken Tab Recovered");

    // Return to Overview: receiver menu & paired tracker menu isolate throwing actions while good actions run.
    await app.press("id:devices-tab-overview");
    await app.waitFor("id:devices-more-RX-TEST-1");
    await app.press("id:devices-more-RX-TEST-1");
    await app.waitFor("id:plugin-rx-good");
    expect(app.shows("Plugin panel failed to render: Error: rx-menu-boom")).toBe(true);
    const hasEvent = (name: string) =>
      (app.texts("id:slot-events")[0] ?? "").split("|").includes(name);

    await app.press("id:plugin-rx-good");
    await app.waitUntil(() => hasEvent("rx-good:rx-test-1"));

    // Paired tracker more menu isolates throwing tracker action while good action runs.
    await app.press(`id:devices-paired-more-${samplePaired.persistentId}`);
    await app.waitFor("id:plugin-trk-good");
    expect(app.shows("Plugin panel failed to render: Error: trk-menu-boom")).toBe(true);
    await app.press("id:plugin-trk-good");
    await app.waitUntil(() => hasEvent(`trk-good:${samplePaired.persistentId}`));

    // ReceiverBatchCommandsDialog renders receiver plugin actions inside ErrorBoundary too.
    await app.press("id:devices-batch-commands-RX-TEST-1");
    await app.waitFor("id:batch-plugin-actions");
    expect(app.shows("Plugin panel failed to render: Error: rx-menu-boom")).toBe(true);
    await app.press("id:batch-close");

    // 2. DongleDetailPage: destructive receiver action with confirmMessage prompts (cancel aborts, confirm runs),
    // bare destructive action without confirmMessage runs directly without a menu prompt, and
    // ReceiverBatchCommandsDialog receives hardware metadata (board/manufacturer/model) from DongleDetailPage.
    await app.host.send("mode", "dongle");
    await app.waitFor("id:dongle-maintenance-menu");
    await app.press("id:dongle-maintenance-menu");
    await app.waitFor("id:plugin-rx-destructive");
    expect(app.shows("Plugin panel failed to render: Error: rx-menu-boom")).toBe(true);
    await app.press("id:plugin-rx-destructive");
    // First dialog choice is "cancel" -> rx-wipe must NOT run.
    expect(hasEvent("rx-wipe:rx-test-1")).toBe(false);
    await app.press("id:dongle-maintenance-menu");
    await app.waitFor("id:plugin-rx-destructive");
    await app.press("id:plugin-rx-destructive");
    // Second dialog choice is "confirm" -> rx-wipe runs.
    await app.waitUntil(() => hasEvent("rx-wipe:rx-test-1"));
    // Bare destructive action without confirmMessage executes directly without consuming another dialog choice.
    await app.press("id:dongle-maintenance-menu");
    await app.waitFor("id:plugin-rx-destructive-direct");
    await app.press("id:plugin-rx-destructive-direct");
    await app.waitUntil(() => hasEvent("rx-direct:rx-test-1"));
    // ReceiverBatchCommandsDialog opened from DongleDetailPage exposes dongle hardware metadata.
    await app.press("id:dongle-batch-commands");
    await app.waitFor("id:plugin-rx-board-match");
    await app.press("id:plugin-rx-board-match");
    await app.waitUntil(() => hasEvent("rx-board:nRF52840-Dongle"));
    await app.press("id:batch-close");

    // 4. TrackerDetailPage: maintenance menu renders good tracker action & isolates throwing sibling.
    await app.host.send("mode", "tracker");
    await app.waitFor("id:tracker-maintenance-menu");
    await app.press("id:tracker-maintenance-menu");
    await app.waitFor("id:plugin-trk-good");
    expect(app.shows("Plugin panel failed to render: Error: trk-menu-boom")).toBe(true);

    // 5. QuickSearchDialog: searching and pressing a PluginQuickCommand runs onSelect and closes the dialog.
    await app.host.send("mode", "quick-search");
    await app.waitFor("id:open-quick-search");
    await app.press("id:open-quick-search");
    await app.waitFor("id:quick-search-input");
    await app.type("id:quick-search-input", "slime-diag");
    await app.waitFor("id:quick-search-plugin-test.slots.ui.quick-ping");
    await app.press("id:quick-search-plugin-test.slots.ui.quick-ping");
    await app.waitUntil(() => hasEvent("quick-cmd-ran"));
    await app.waitUntil(() => !app.shows("id:quick-search-input"));
  });

  test("PluginActivationScope tracks slots and cleanup callbacks and disposes everything even if one cleanup throws", () => {
    const pluginId = "test.scope.owner";
    const render = () => <Text>scoped</Text>;
    const cleanupEvents: string[] = [];

    registerDonglePanel({ id: `${pluginId}.dongle`, pluginId, title: "D", render });
    registerTrackerPanel({ id: `${pluginId}.tracker`, pluginId, title: "T", render });
    registerSettingsPanel({ id: `${pluginId}.settings`, pluginId, title: "S", render });
    registerNavPage({ id: `${pluginId}.nav`, pluginId, title: "N", render });
    registerDevicesWorkspaceTab({ id: `${pluginId}.tab`, pluginId, value: "scoped", label: "Tab", render });
    registerReceiverMenuAction({ id: `${pluginId}.rx`, pluginId, label: "RX", onRun: () => {} });
    registerTrackerMenuAction({ id: `${pluginId}.trk`, pluginId, label: "TRK", onRun: () => {} });
    registerQuickCommand({ id: `${pluginId}.cmd`, pluginId, title: "Cmd", onSelect: () => {} });
    registerPluginCleanup(pluginId, () => {
      cleanupEvents.push("throwing");
      throw new Error("cleanup boom");
    });
    registerPluginCleanup(pluginId, () => {
      cleanupEvents.push("second");
    });

    const scope = getPluginActivationScope(pluginId);
    expect(scope).not.toBeNull();
    expect(Array.from(scope!.donglePanelIds)).toEqual([`${pluginId}.dongle`]);
    expect(Array.from(scope!.trackerPanelIds)).toEqual([`${pluginId}.tracker`]);
    expect(Array.from(scope!.settingsPanelIds)).toEqual([`${pluginId}.settings`]);
    expect(Array.from(scope!.navPageIds)).toEqual([`${pluginId}.nav`]);
    expect(Array.from(scope!.devicesWorkspaceTabIds)).toEqual([`${pluginId}.tab`]);
    expect(Array.from(scope!.receiverMenuActionIds)).toEqual([`${pluginId}.rx`]);
    expect(Array.from(scope!.trackerMenuActionIds)).toEqual([`${pluginId}.trk`]);
    expect(Array.from(scope!.quickCommandIds)).toEqual([`${pluginId}.cmd`]);
    expect(scope!.cleanupCount).toBe(2);

    scope!.dispose();
    expect(cleanupEvents).toEqual(["throwing", "second"]);
    expect(getPluginActivationScope(pluginId)).toBeNull();
    expect(donglePluginPanels().some((p) => p.pluginId === pluginId)).toBe(false);
    expect(trackerPluginPanels().some((p) => p.pluginId === pluginId)).toBe(false);
    expect(settingsPluginPanels().some((p) => p.pluginId === pluginId)).toBe(false);
    expect(navPluginPages().some((p) => p.pluginId === pluginId)).toBe(false);
    expect(devicesWorkspacePluginTabs().some((p) => p.pluginId === pluginId)).toBe(false);
    expect(receiverMenuPluginActions().some((p) => p.pluginId === pluginId)).toBe(false);
    expect(trackerMenuPluginActions().some((p) => p.pluginId === pluginId)).toBe(false);
    expect(quickCommandPluginEntries().some((p) => p.pluginId === pluginId)).toBe(false);
  });

  test("hot-install ensures host activation, supports upgrades with orphan pruning, rolls back failed activations, and hot-uninstall cleans orphan slots", async () => {
    const store = mockStore();
    const render = (label: string) => () => <Text>{label}</Text>;
    const events: string[] = [];
    let hostApi: DangoFbtPluginApi | null = null;
    const installed = new Map<string, ExtensionInfo>();
    const disposers = new Map<string, (() => void) | null>();
    const modules = new Map<string, (api: DangoFbtPluginApi) => void | (() => void)>();
    let v2ActivationCount = 0;

    const runtime: HostExtensionsRuntime = {
      list: () => Array.from(installed.values()).sort((a, b) => a.id.localeCompare(b.id)),
      activate: async (api) => {
        events.push("activate");
        hostApi = api as DangoFbtPluginApi;
        return [];
      },
      install: async (source): Promise<ExtensionActivation> => {
        const code = source instanceof Uint8Array ? source[0] : -1;
        events.push(`install:${code}`);
        if (!hostApi) throw new Error("Extensions.install: call Extensions.activate(api) first");

        // 1: Fresh leaky v1 (omits cleanup disposer)
        if (code === 1) {
          const id = "dev.hot.leaky";
          const activateV1 = (api: DangoFbtPluginApi) => {
            api.registerNavPage({ id: `${id}.nav-v1`, pluginId: id, title: "V1", render: render("v1") });
            api.registerSettingsPanel({ id: `${id}.settings-v1`, pluginId: id, title: "S1", render: render("s1") });
            api.registerDevicesWorkspaceTab({ id: `${id}.tab-v1`, pluginId: id, value: "v1", label: "V1", render: render("t1") });
            api.registerQuickCommand({ id: `${id}.cmd-v1`, pluginId: id, title: "V1 Cmd", onSelect: () => {} });
            api.i18n.registerCatalog(id, { en: { "hot.msg": "v1-msg" } });
          };
          activateV1(hostApi);
          modules.set(id, activateV1);
          disposers.set(id, null);
          installed.set(id, { id, version: "1.0.0", build: 1, api: "2.0", state: "trial" });
          return { id, ok: true };
        }

        // 2: Hot upgrade of leaky v1 -> v2 (conditionally registers different panels when re-activated!)
        if (code === 2) {
          const id = "dev.hot.leaky";
          disposers.get(id)?.();
          const activateV2 = (api: DangoFbtPluginApi) => {
            v2ActivationCount += 1;
            const run = v2ActivationCount;
            if (run === 1) {
              const dNav = api.registerNavPage({ id: `${id}.nav-v2`, pluginId: id, title: "V2", render: render("v2") });
              const dDongle = api.registerDonglePanel({
                id: `${id}.dongle-v2`,
                pluginId: id,
                title: "D2",
                render: render("d2"),
              });
              const dTab = api.registerDevicesWorkspaceTab({
                id: `${id}.tab-v2`,
                pluginId: id,
                value: "v2",
                label: "V2",
                render: render("t2"),
              });
              const dCat = api.i18n.registerCatalog(id, { en: { "hot.msg": "v2-msg" } });
              return () => {
                events.push("v2-dispose-1");
                dNav();
                dDongle();
                dTab();
                dCat();
              };
            }
            // Restored generation conditionally registers a brand-new panel ID and drops `dongle-v2`.
            const dNav = api.registerNavPage({
              id: `${id}.nav-v2-restored`,
              pluginId: id,
              title: "V2 Restored",
              render: render("v2-restored"),
            });
            registerPluginCleanup(id, () => events.push("v2-restored-cleanup"));
            return () => {
              events.push("v2-dispose-restored");
              dNav();
            };
          };
          const dispose = activateV2(hostApi);
          modules.set(id, activateV2);
          disposers.set(id, typeof dispose === "function" ? dispose : null);
          installed.set(id, { id, version: "2.0.0", build: 2, api: "2.0", state: "running" });
          return { id, ok: true };
        }

        // 3: Failed upgrade of v2 -> v3 mirroring NSH 0.11.1 rollback:
        // disposes v2 -> runs v3 (registers partial brand-new ID AND same ID `dongle-v2`, then throws)
        // -> NSH marks state="failed" -> re-activates v2 (restoredPhase) -> NSH restores state="running".
        if (code === 3) {
          const id = "dev.hot.leaky";
          const prevInfo = installed.get(id)!;
          disposers.get(id)?.();
          hostApi.registerNavPage({ id: `${id}.nav-v3-partial`, pluginId: id, title: "V3 Bad", render: render("v3") });
          hostApi.registerDonglePanel({
            id: `${id}.dongle-v2`,
            pluginId: id,
            title: "V3 Hijacked Same ID",
            render: render("v3-dongle"),
          });
          hostApi.registerQuickCommand({ id: `${id}.cmd-v3`, pluginId: id, title: "V3 Bad Cmd", onSelect: () => {} });
          registerPluginCleanup(id, () => events.push("v3-partial-cleanup"));
          // NSH 0.11.1 calls `failed(id, err, false)` before re-activating `prev.module.default`.
          installed.set(id, { ...prevInfo, state: "failed" });
          const restored = modules.get(id)?.(hostApi);
          disposers.set(id, typeof restored === "function" ? restored : null);
          // NSH 0.11.1 calls `restored(id)` once re-activation finishes.
          installed.set(id, prevInfo);
          return { id, ok: false, error: new Error("v3 init failed") };
        }

        // 6: Pre-activation module validation failure (NSH `kept_previous = true`, never touches v2).
        if (code === 6) {
          return { id: "dev.hot.leaky", ok: false, error: new Error("no default export") };
        }

        // 4: Failed fresh install (registers partial panel + cleanup then fails)
        if (code === 4) {
          const id = "dev.hot.broken";
          hostApi.registerTrackerPanel({ id: `${id}.tracker`, pluginId: id, title: "Broken", render: render("broken") });
          registerPluginCleanup(id, () => events.push("broken-cleanup"));
          return { id, ok: false, error: new Error("broken startup") };
        }

        // 5: Fresh install with NO disposer (for orphan-cleanup uninstall check)
        if (code === 5) {
          const id = "dev.hot.orphan";
          hostApi.registerNavPage({ id: `${id}.page`, pluginId: id, title: "Orphan", render: render("orphan") });
          hostApi.registerTrackerPanel({ id: `${id}.tracker`, pluginId: id, title: "OrphanT", render: render("orphan-t") });
          hostApi.registerReceiverMenuAction({ id: `${id}.rx`, pluginId: id, label: "OrphanRX", onRun: () => {} });
          registerPluginCleanup(id, () => events.push("orphan-scope-cleanup"));
          disposers.set(id, null);
          installed.set(id, { id, version: "1.0.0", build: 1, api: "2.0", state: "running" });
          return { id, ok: true };
        }

        throw new Error(`unexpected package code ${code}`);
      },
      uninstall: async (id) => {
        events.push(`uninstall:${id}`);
        disposers.get(id)?.();
        disposers.delete(id);
        modules.delete(id);
        installed.delete(id);
      },
    };

    setExtensionsRuntimeForTest(runtime);
    try {
      // Calling installHostExtension before activation without a store rejects clearly.
      await expect(installHostExtension(new Uint8Array([1]))).rejects.toThrow(
        "Host extensions must be activated before installing an extension.",
      );

      // Passing store auto-activates the host first, then installs leaky v1.
      const r1 = await installHostExtension(new Uint8Array([1]), store);
      expect(r1).toEqual({ id: "dev.hot.leaky", ok: true });
      expect(events.slice(0, 2)).toEqual(["activate", "install:1"]);
      expect(installedExtensions().map((e) => `${e.id}@${e.build}:${e.state}`)).toEqual([
        "dev.hot.leaky@1:trial",
      ]);
      expect(navPluginPages().map((p) => p.id)).toContain("dev.hot.leaky.nav-v1");
      expect(settingsPluginPanels().map((p) => p.id)).toContain("dev.hot.leaky.settings-v1");
      expect(devicesWorkspacePluginTabs().map((p) => p.id)).toContain("dev.hot.leaky.tab-v1");
      expect(quickCommandPluginEntries().map((p) => p.id)).toContain("dev.hot.leaky.cmd-v1");
      expect(hostApi!.i18n.t("hot.msg")).toBe("v1-msg");

      // Hot upgrade from leaky v1 -> v2 prunes stale v1 panels, tabs, commands, and i18n catalogs!
      const r2 = await installHostExtension(new Uint8Array([2]));
      expect(r2).toEqual({ id: "dev.hot.leaky", ok: true });
      expect(navPluginPages().some((p) => p.id === "dev.hot.leaky.nav-v1")).toBe(false);
      expect(settingsPluginPanels().some((p) => p.id === "dev.hot.leaky.settings-v1")).toBe(false);
      expect(devicesWorkspacePluginTabs().some((p) => p.id === "dev.hot.leaky.tab-v1")).toBe(false);
      expect(quickCommandPluginEntries().some((p) => p.id === "dev.hot.leaky.cmd-v1")).toBe(false);
      expect(navPluginPages().some((p) => p.id === "dev.hot.leaky.nav-v2")).toBe(true);
      expect(donglePluginPanels().some((p) => p.id === "dev.hot.leaky.dongle-v2")).toBe(true);
      expect(devicesWorkspacePluginTabs().some((p) => p.id === "dev.hot.leaky.tab-v2")).toBe(true);
      expect(hostApi!.i18n.t("hot.msg")).toBe("v2-msg");

      // Failed hot upgrade v2 -> v3:
      // - strips v3's partial `nav-v3-partial`, `cmd-v3`, AND v3's same-ID `dongle-v2` registration,
      // - runs v3's partial cleanup,
      // - retains v2's newly restored conditional panel `nav-v2-restored`,
      // - never resurrects v2's disposed pre-upgrade `nav-v2` / `dongle-v2` objects!
      await expect(installHostExtension(new Uint8Array([3]))).rejects.toThrow("v3 init failed");
      expect(events).toContain("v2-dispose-1");
      expect(events).toContain("v3-partial-cleanup");
      expect(events).not.toContain("v2-restored-cleanup");
      expect(navPluginPages().filter((p) => p.pluginId === "dev.hot.leaky").map((p) => p.id)).toEqual([
        "dev.hot.leaky.nav-v2-restored",
      ]);
      expect(donglePluginPanels().filter((p) => p.pluginId === "dev.hot.leaky")).toEqual([]);
      expect(quickCommandPluginEntries().filter((p) => p.pluginId === "dev.hot.leaky")).toEqual([]);

      // Pre-activation module validation failure (kept_previous=true) leaves restored v2 untouched.
      await expect(installHostExtension(new Uint8Array([6]))).rejects.toThrow("no default export");
      expect(navPluginPages().filter((p) => p.pluginId === "dev.hot.leaky").map((p) => p.id)).toEqual([
        "dev.hot.leaky.nav-v2-restored",
      ]);

      // Failed fresh install cleans up its partial tracker panel + scope cleanup and records failure.
      await expect(installHostExtension(new Uint8Array([4]))).rejects.toThrow("broken startup");
      expect(events).toContain("broken-cleanup");
      expect(trackerPluginPanels().some((p) => p.pluginId === "dev.hot.broken")).toBe(false);
      expect(getPluginActivationScope("dev.hot.broken")).toBeNull();
      expect(nshExtensionActivations().find((a) => a.id === "dev.hot.broken")).toEqual({
        id: "dev.hot.broken",
        ok: false,
        error: "broken startup",
      });

      // Hot uninstall of restored v2 runs restored disposer + live restored cleanup and clears list.
      await uninstallHostExtension("dev.hot.leaky");
      expect(events).toContain("v2-dispose-restored");
      expect(events).toContain("v2-restored-cleanup");
      expect(navPluginPages().some((p) => p.pluginId === "dev.hot.leaky")).toBe(false);
      expect(donglePluginPanels().some((p) => p.pluginId === "dev.hot.leaky")).toBe(false);
      expect(installedExtensions().some((e) => e.id === "dev.hot.leaky")).toBe(false);

      // Hot uninstall of an extension with NO disposer still tears down orphan nav pages, panels, actions, and cleanups!
      await installHostExtension(new Uint8Array([5]));
      expect(navPluginPages().some((p) => p.id === "dev.hot.orphan.page")).toBe(true);
      expect(receiverMenuPluginActions().some((p) => p.id === "dev.hot.orphan.rx")).toBe(true);
      await uninstallHostExtension("dev.hot.orphan");
      expect(events).toContain("orphan-scope-cleanup");
      expect(navPluginPages().some((p) => p.pluginId === "dev.hot.orphan")).toBe(false);
      expect(trackerPluginPanels().some((p) => p.pluginId === "dev.hot.orphan")).toBe(false);
      expect(receiverMenuPluginActions().some((p) => p.pluginId === "dev.hot.orphan")).toBe(false);
      expect(getPluginActivationScope("dev.hot.orphan")).toBeNull();
      expect(installedExtensions()).toEqual([]);
    } finally {
      unregisterPluginByOwner("dev.hot.leaky");
      unregisterPluginByOwner("dev.hot.broken");
      unregisterPluginByOwner("dev.hot.orphan");
      setExtensionsRuntimeForTest(null);
      store.dispose();
    }
  });

  test("failed hot-uninstall that disposed the plugin before failing removal cleans orphan slots and marks activation failed", async () => {
    const store = mockStore();
    const render = () => <Text>locked</Text>;
    const id = "dev.hot.locked";
    const events: string[] = [];
    let hostApi: DangoFbtPluginApi | null = null;
    let pluginDispose: (() => void) | null = null;
    const installed: ExtensionInfo[] = [
      { id, version: "1.0.0", build: 1, api: "2.0", state: "running" },
    ];

    const runtime: HostExtensionsRuntime = {
      list: () => [...installed],
      activate: async (api) => {
        hostApi = api as DangoFbtPluginApi;
        const disposeNav = hostApi.registerNavPage({ id: `${id}.nav`, pluginId: id, title: "Locked", render });
        hostApi.registerSettingsPanel({ id: `${id}.orphan-settings`, pluginId: id, title: "Orphan", render });
        registerPluginCleanup(id, () => events.push("host-cleanup"));
        pluginDispose = () => {
          events.push("plugin-dispose");
          disposeNav();
        };
        return [{ id, ok: true }];
      },
      install: async () => {
        throw new Error("unused");
      },
      uninstall: async (targetId) => {
        // Mirrors NSH 0.11.1 (`nsh-js/src/extensions.rs:459-465`): runs disposer BEFORE
        // filesystem removal, and leaves `targetId` in `list()` when removal rejects.
        if (targetId === id && pluginDispose) {
          const fn = pluginDispose;
          pluginDispose = null;
          fn();
        }
        throw new Error("EBUSY: extension directory locked");
      },
    };

    setExtensionsRuntimeForTest(runtime);
    try {
      await activateHostExtensions(store);
      expect(navPluginPages().some((p) => p.id === `${id}.nav`)).toBe(true);
      expect(settingsPluginPanels().some((p) => p.id === `${id}.orphan-settings`)).toBe(true);

      await expect(uninstallHostExtension(id)).rejects.toThrow("EBUSY: extension directory locked");
      expect(events).toEqual(["plugin-dispose", "host-cleanup"]);
      // Zero orphan slots or scopes survive after the half-disposed uninstall failure.
      expect(navPluginPages().some((p) => p.pluginId === id)).toBe(false);
      expect(settingsPluginPanels().some((p) => p.pluginId === id)).toBe(false);
      expect(getPluginActivationScope(id)).toBeNull();
      // Runtime still lists the extension, and activationResults truthfully marks it Failed.
      expect(installedExtensions().some((ext) => ext.id === id)).toBe(true);
      expect(nshExtensionActivations().find((entry) => entry.id === id)).toEqual({
        id,
        ok: false,
        error: "EBUSY: extension directory locked",
      });
    } finally {
      unregisterPluginByOwner(id);
      setExtensionsRuntimeForTest(null);
      store.dispose();
    }
  });

  test("confirmed rollback reactivation clears stale Failed activation status after an earlier failed uninstall", async () => {
    const store = mockStore();
    const render = () => <Text>restored</Text>;
    const id = "dev.hot.recover";
    let hostApi: DangoFbtPluginApi | null = null;
    let pluginDispose: (() => void) | null = null;
    const installed = new Map<string, ExtensionInfo>([
      [id, { id, version: "1.0.0", build: 1, api: "2.0", state: "running" }],
    ]);

    const activateV1 = (api: DangoFbtPluginApi) => {
      const disposeNav = api.registerNavPage({ id: `${id}.nav`, pluginId: id, title: "Recover", render });
      pluginDispose = () => {
        disposeNav();
      };
    };

    const runtime: HostExtensionsRuntime = {
      list: () => Array.from(installed.values()),
      activate: async (api) => {
        hostApi = api as DangoFbtPluginApi;
        activateV1(hostApi);
        return [{ id, ok: true }];
      },
      install: async (source) => {
        const code = source instanceof Uint8Array ? source[0] : -1;
        if (!hostApi) throw new Error("not activated");
        if (code === 1) {
          // Pre-activation rejection (`kept_previous = true`): never re-activates v1.
          return { id, ok: false, error: new Error("missing default export") };
        }
        // Failed upgrade where NSH rolls back and re-activates v1 cleanly.
        const prevInfo = installed.get(id)!;
        installed.set(id, { ...prevInfo, state: "failed" });
        activateV1(hostApi);
        installed.set(id, prevInfo);
        return { id, ok: false, error: new Error("v2 init failed") };
      },
      uninstall: async () => {
        const fn = pluginDispose;
        pluginDispose = null;
        fn?.();
        throw new Error("EBUSY: extension directory locked");
      },
    };

    setExtensionsRuntimeForTest(runtime);
    try {
      await activateHostExtensions(store);
      await expect(uninstallHostExtension(id)).rejects.toThrow("EBUSY: extension directory locked");
      expect(nshExtensionActivations().find((entry) => entry.id === id)).toEqual({
        id,
        ok: false,
        error: "EBUSY: extension directory locked",
      });

      // A pre-activation rejection (`kept_previous`) must NOT clear the Failed status.
      await expect(installHostExtension(new Uint8Array([1]))).rejects.toThrow("missing default export");
      expect(nshExtensionActivations().find((entry) => entry.id === id)?.ok).toBe(false);

      // Once rollback actually re-activates v1 and NSH reports it active again, Failed clears to ok.
      await expect(installHostExtension(new Uint8Array([2]))).rejects.toThrow("v2 init failed");
      expect(navPluginPages().some((page) => page.id === `${id}.nav`)).toBe(true);
      expect(nshExtensionActivations().find((entry) => entry.id === id)).toEqual({
        id,
        ok: true,
      });
    } finally {
      unregisterPluginByOwner(id);
      setExtensionsRuntimeForTest(null);
      store.dispose();
    }
  });

  test("zero-registration rollback reactivation prunes obsolete panels from a disposer-less extension", async () => {
    const store = mockStore();
    const render = () => <Text>conditional</Text>;
    const id = "dev.hot.conditional";
    let hostApi: DangoFbtPluginApi | null = null;
    let showConditionalPanel = true;
    const installed = new Map<string, ExtensionInfo>([
      [id, { id, version: "1.0.0", build: 1, api: "2.0", state: "running" }],
    ]);

    // No disposer returned; reads `host.store` on every activation and only registers
    // its panel when `showConditionalPanel` is true.
    const activateV1 = (api: DangoFbtPluginApi) => {
      void api.store.locale();
      if (showConditionalPanel) {
        api.registerNavPage({ id: `${id}.cond`, pluginId: id, title: "Conditional", render });
      }
    };

    const runtime: HostExtensionsRuntime = {
      list: () => Array.from(installed.values()),
      activate: async (api) => {
        hostApi = api as DangoFbtPluginApi;
        activateV1(hostApi);
        return [{ id, ok: true }];
      },
      install: async () => {
        if (!hostApi) throw new Error("not activated");
        const prevInfo = installed.get(id)!;
        // Replacement v2 throws immediately before registering anything.
        // NSH marks state `"failed"` right before re-activating v1, which reads
        // `host.store` and registers zero panels, then NSH restores `"running"`.
        installed.set(id, { ...prevInfo, state: "failed" });
        activateV1(hostApi);
        installed.set(id, prevInfo);
        return { id, ok: false, error: new Error("v2 threw immediately") };
      },
      uninstall: async () => {
        installed.delete(id);
      },
    };

    setExtensionsRuntimeForTest(runtime);
    try {
      await activateHostExtensions(store);
      expect(navPluginPages().some((page) => page.id === `${id}.cond`)).toBe(true);

      showConditionalPanel = false;
      await expect(installHostExtension(new Uint8Array([1]))).rejects.toThrow("v2 threw immediately");

      // Because `sawRestoredInvocation` detected the restored run via `host.store`,
      // the obsolete pre-upgrade panel is pruned despite zero new registrations.
      expect(navPluginPages().some((page) => page.pluginId === id)).toBe(false);
      expect(getPluginActivationScope(id)).toBeNull();
      expect(nshExtensionActivations().find((entry) => entry.id === id)).toEqual({
        id,
        ok: true,
      });
    } finally {
      unregisterPluginByOwner(id);
      setExtensionsRuntimeForTest(null);
      store.dispose();
    }
  });

  test("host.devices snapshots mutable targets, batch arrays, actions, and custom payloads before confirmation", async () => {
    const { bridge, actions, batchActions } = createStubDeviceBridge();
    const store = createEngineStore({
      onOverview: () => () => {},
      onUiState: (listener) => {
        listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
        return () => {};
      },
      dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
      format: (_locale, key) => key,
      formatRich: (_locale, key) => [{ kind: "Text", text: key }],
      deviceMgmt: bridge,
    });
    const devices = createPluginHostDevices(store);

    const expectedTarget: FrozenTrackerTarget = {
      wireless: {
        persistentId: "hid:0102030405AB",
        rfAddr: [1, 2, 3, 4, 5, 171],
        receiverSerial: "RX-TEST-1",
        slot: 2,
      },
    };
    const mutableTarget = {
      wireless: {
        persistentId: "hid:0102030405AB",
        rfAddr: [1, 2, 3, 4, 5, 171] as [number, number, number, number, number, number],
        receiverSerial: "RX-TEST-1",
        slot: 2,
      },
    };
    const mutableTargets: FrozenTrackerTarget[] = [mutableTarget];
    const mutableScopes = ["zro"] as ("zro" | "mag")[];
    const mutableAction = { resetCalibration: { scopes: mutableScopes } };
    const mutablePayload = { enabled: true, nested: { step: 1 } };
    const mutableCustomTarget = { kind: "tracker" as const, target: mutableTarget };
    const mutableCustomReq = {
      namespace: "slimenrf",
      command: "setTdma",
      lease: "exclusiveControl" as const,
      payload: mutablePayload,
    };

    let confirmStep = 0;
    const prompts: PluginDeviceConfirmRequest[] = [];
    setDeviceActionConfirmForTest(async (req) => {
      prompts.push(req);
      confirmStep += 1;
      if (confirmStep === 1) {
        // Mutate caller's batch array, target object, and action scopes while confirmation is pending.
        mutableTargets.push({
          wireless: {
            persistentId: "hid:999999999999",
            rfAddr: [9, 9, 9, 9, 9, 9],
            receiverSerial: "RX-HIJACK",
            slot: 9,
          },
        });
        mutableTarget.wireless.persistentId = "hid:MUTATED";
        mutableScopes.push("mag");
      } else if (confirmStep === 2) {
        // Mutate caller's custom request, nested payload, and target while confirmation is pending.
        mutableCustomReq.command = "factoryWipe";
        mutablePayload.enabled = false;
        mutablePayload.nested.step = 999;
        mutableTarget.wireless.slot = 99;
      }
      return true;
    });

    try {
      await devices.executeBatchTrackerActions(mutableTargets, mutableAction, {
        pluginId: "com.community.helper",
      });
      expect(prompts[0]?.targetLabel).toBe("1 tracker(s)");
      expect(prompts[0]?.actionLabel).toBe("resetCalibration (zro)");
      expect(batchActions).toHaveLength(1);
      expect(batchActions[0]?.targets).toEqual([expectedTarget]);
      expect(batchActions[0]?.action).toEqual({ resetCalibration: { scopes: ["zro"] } });
      expect(Object.isFrozen(batchActions[0]?.targets)).toBe(true);
      expect(Object.isFrozen(batchActions[0]?.action)).toBe(true);

      // Reset mutableTarget for custom command check.
      mutableTarget.wireless.persistentId = "hid:0102030405AB";
      mutableTarget.wireless.slot = 2;
      await devices.invokeCustom(mutableCustomTarget, mutableCustomReq, {
        pluginId: "com.community.helper",
      });
      expect(prompts[1]?.actionLabel).toBe("slimenrf:setTdma");
      expect(prompts[1]?.targetLabel).toBe("tracker hid:0102030405AB");
      const dispatched = actions.at(-1)!;
      expect("tracker" in dispatched && dispatched.tracker.target).toEqual(expectedTarget);
      expect("tracker" in dispatched && dispatched.tracker.action).toEqual({
        custom: {
          namespace: "slimenrf",
          command: "setTdma",
          lease: "exclusiveControl",
          payload: { enabled: true, nested: { step: 1 } },
        },
      });
    } finally {
      setExtensionsRuntimeForTest(null);
      store.dispose();
    }
  });

  test("failed hot-upgrade rollback preserves host.i18n translation precedence relative to newer plugins", async () => {
    const store = mockStore();
    const idA = "dev.i18n.first";
    const idB = "dev.i18n.second";
    let hostApi: DangoFbtPluginApi | null = null;
    const installed = new Map<string, ExtensionInfo>();
    const disposers = new Map<string, (() => void) | null>();

    const activateA = (api: DangoFbtPluginApi) => {
      const dispose = api.i18n.registerCatalog(idA, {
        en: { shared: "from-A", onlyA: "a-value" },
      });
      return () => dispose();
    };
    const activateB = (api: DangoFbtPluginApi) => {
      const dispose = api.i18n.registerCatalog(idB, {
        en: { shared: "from-B" },
      });
      return () => dispose();
    };

    const runtime: HostExtensionsRuntime = {
      list: () => Array.from(installed.values()),
      activate: async (api) => {
        hostApi = api as DangoFbtPluginApi;
        disposers.set(idA, activateA(hostApi));
        installed.set(idA, { id: idA, version: "1.0.0", build: 1, api: "2.0", state: "running" });
        disposers.set(idB, activateB(hostApi));
        installed.set(idB, { id: idB, version: "1.0.0", build: 1, api: "2.0", state: "running" });
        return [
          { id: idA, ok: true },
          { id: idB, ok: true },
        ];
      },
      install: async () => {
        if (!hostApi) throw new Error("not activated");
        const prevInfo = installed.get(idA)!;
        // Mirror NSH 0.11.1 rollback: dispose A v1, run failing A v2, mark state="failed", re-activate A v1.
        disposers.get(idA)?.();
        hostApi.i18n.registerCatalog(idA, { en: { shared: "from-A-v2-failed" } });
        installed.set(idA, { ...prevInfo, state: "failed" });
        disposers.set(idA, activateA(hostApi));
        installed.set(idA, prevInfo);
        return { id: idA, ok: false, error: new Error("A v2 failed") };
      },
      uninstall: async (id) => {
        disposers.get(id)?.();
        installed.delete(id);
      },
    };

    setExtensionsRuntimeForTest(runtime);
    try {
      await activateHostExtensions(store);
      expect(hostApi!.i18n.t("shared")).toBe("from-B");
      expect(hostApi!.i18n.t("onlyA")).toBe("a-value");

      await expect(installHostExtension(new Uint8Array([1]))).rejects.toThrow("A v2 failed");
      // Rolled-back plugin A must remain in its original precedence slot behind newer plugin B.
      expect(hostApi!.i18n.t("shared")).toBe("from-B");
      expect(hostApi!.i18n.t("onlyA")).toBe("a-value");
    } finally {
      unregisterPluginByOwner(idA);
      unregisterPluginByOwner(idB);
      setExtensionsRuntimeForTest(null);
      store.dispose();
    }
  });

  test("host.devices and host.devtools expose deeply frozen isolated snapshots with cached reactive reads", async () => {
    const liveSnapshot: DeviceManagementSnapshot = {
      receivers: [
        { ...sampleReceiver, capabilities: { ...sampleReceiver.capabilities, actions: { ...sampleReceiver.capabilities.actions } } },
        { ...sampleReceiver, serial: "RX-TEST-2" },
      ],
      trackers: [{ ...sampleTracker }],
      untrackedDevices: [],
    };
    const { bridge: deviceBridge } = createStubDeviceBridge({
      inspect: async () => liveSnapshot,
      onSnapshot(listener) {
        listener(liveSnapshot);
        return () => {};
      },
    });
    const store = createEngineStore({
      onOverview: () => () => {},
      onUiState: (listener) => {
        listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
        return () => {};
      },
      dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
      format: (_locale, key) => key,
      formatRich: (_locale, key) => [{ kind: "Text", text: key }],
      deviceMgmt: deviceBridge,
    });
    const devices = createPluginHostDevices(store);

    const liveSources = [{ transport: "hid" as const, serial: "RX-A" }, { transport: "cdc" as const, serial: "RX-B" }];
    const liveLog = { entries: [], total: 2, dropped: 0, recording: false };
    const { bridge: baseDevToolsBridge } = createStubDevToolsBridge();
    const devToolsCtrl = createDevToolsController({
      ...baseDevToolsBridge,
      queryHidLog: async () => liveLog,
      listRawCaptureSources: async () => liveSources,
    });
    const devtools = createPluginHostDevTools(devToolsCtrl, () => true);

    setExtensionsRuntimeForTest({
      list: () => [
        { id: "dev.dangovr.slimenrf.devtools", version: "1.0.0", build: 1, api: "2.0", state: "running" },
      ],
      activate: async () => [],
      install: async () => ({ id: "unused", ok: false }),
      uninstall: async () => {},
    });

    try {
      // host.devices.snapshot() returns cached deeply frozen copies isolated from controller state.
      const snap1 = devices.snapshot()!;
      const snap2 = devices.snapshot()!;
      expect(snap1).toBe(snap2);
      expect(Object.isFrozen(snap1)).toBe(true);
      expect(Object.isFrozen(snap1.receivers)).toBe(true);
      expect(Object.isFrozen(snap1.receivers[0]!.capabilities)).toBe(true);
      expect(() => {
        (snap1.receivers as ReceiverManagementSnapshot[]).sort((a, b) => b.serial.localeCompare(a.serial));
      }).toThrow();
      expect(() => {
        (snap1.receivers as ReceiverManagementSnapshot[]).push(sampleReceiver);
      }).toThrow();
      expect(() => {
        (snap1.receivers[0]!.capabilities.actions as { reboot: boolean }).reboot = false;
      }).toThrow();
      expect(store.deviceMgmt!.snapshot()!.receivers[0]!.capabilities.actions.reboot).toBe(true);

      // onSnapshot & inspect & calibration also return deeply frozen copies.
      let delivered: DeviceManagementSnapshot | undefined;
      const unsub = devices.onSnapshot("com.test.freeze", (snap) => { delivered = snap; });
      expect(Object.isFrozen(delivered)).toBe(true);
      expect(Object.isFrozen(delivered?.receivers)).toBe(true);
      unsub();

      const inspected = await devices.inspect();
      expect(Object.isFrozen(inspected)).toBe(true);
      expect(Object.isFrozen(inspected.trackers)).toBe(true);

      const started = await devices.calibration.start(sampleWirelessTarget, "gyroZro");
      expect(Object.isFrozen(started)).toBe(true);
      expect(Object.isFrozen(started.evidence.details)).toBe(true);
      const active1 = devices.calibration.active()!;
      const active2 = devices.calibration.active()!;
      expect(active1).toBe(active2);
      expect(Object.isFrozen(active1)).toBe(true);

      // host.devtools reactive getters & async methods return deeply frozen isolated copies.
      const handle = devtools.acquire("dev.dangovr.slimenrf.devtools");
      const queriedLog = await handle.queryHidLog({
        receiverSerial: null,
        trackerSlot: null,
        category: null,
        direction: null,
        afterSeq: 0,
        limit: 50,
      });
      expect(Object.isFrozen(queriedLog)).toBe(true);
      expect(Object.isFrozen(queriedLog.entries)).toBe(true);
      expect(handle.hidLog()).toBe(handle.hidLog());
      expect(Object.isFrozen(handle.hidLog())).toBe(true);

      const listedSources = await handle.listRawCaptureSources();
      expect(Object.isFrozen(listedSources)).toBe(true);
      expect(Object.isFrozen(listedSources[0])).toBe(true);
      expect(() => {
        (listedSources as { transport: string; serial: string }[]).sort((a, b) => b.serial.localeCompare(a.serial));
      }).toThrow();
      expect(() => {
        (listedSources[0] as { serial: string }).serial = "MUTATED";
      }).toThrow();
      expect(liveSources[0]!.serial).toBe("RX-A");
      expect(handle.rawCaptureSources()).toBe(handle.rawCaptureSources());
      expect(Object.isFrozen(handle.rawCaptureSources())).toBe(true);
    } finally {
      unregisterPluginByOwner("com.test.freeze");
      setExtensionsRuntimeForTest(null);
      store.dispose();
    }
  });

  test("registerDevicesWorkspaceTab reserves overview/firmware and rejects cross-owner value collisions", () => {
    const render = () => <Text>tab</Text>;
    const ownerA = "test.tab.ownerA";
    const ownerB = "test.tab.ownerB";
    try {
      expect(() =>
        registerDevicesWorkspaceTab({ id: `${ownerA}.ov`, pluginId: ownerA, value: "overview", label: "OV", render }),
      ).toThrow(/reserved/i);
      expect(() =>
        registerDevicesWorkspaceTab({ id: `${ownerA}.fw`, pluginId: ownerA, value: "firmware", label: "FW", render }),
      ).toThrow(/reserved/i);

      const disposeA = registerDevicesWorkspaceTab({
        id: `${ownerA}.custom`,
        pluginId: ownerA,
        value: "rf-spectrum",
        label: "RF Spectrum",
        render,
      });
      // Different plugin cannot register the same workspace tab value.
      expect(() =>
        registerDevicesWorkspaceTab({
          id: `${ownerB}.custom`,
          pluginId: ownerB,
          value: "rf-spectrum",
          label: "Duplicate RF",
          render,
        }),
      ).toThrow(/already owned/i);
      // Same owner updating its own tab keeps working.
      const disposeA2 = registerDevicesWorkspaceTab({
        id: `${ownerA}.custom`,
        pluginId: ownerA,
        value: "rf-spectrum",
        label: "RF Spectrum v2",
        render,
      });
      disposeA();
      expect(devicesWorkspacePluginTabs().some((t) => t.id === `${ownerA}.custom`)).toBe(true);
      disposeA2();
      // Once unregistered, another plugin may claim the value.
      const disposeB = registerDevicesWorkspaceTab({
        id: `${ownerB}.custom`,
        pluginId: ownerB,
        value: "rf-spectrum",
        label: "RF by B",
        render,
      });
      expect(devicesWorkspacePluginTabs().some((t) => t.id === `${ownerB}.custom`)).toBe(true);
      disposeB();
    } finally {
      unregisterPluginByOwner(ownerA);
      unregisterPluginByOwner(ownerB);
    }
  });

  test("executePluginMenuAction avoids double confirmation for bare destructive actions delegating to host.devices", async () => {
    const { bridge, actions } = createStubDeviceBridge();
    const store = createEngineStore({
      onOverview: () => () => {},
      onUiState: (listener) => {
        listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
        return () => {};
      },
      dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
      format: (_locale, key) => key,
      formatRich: (_locale, key) => [{ kind: "Text", text: key }],
      deviceMgmt: bridge,
    });
    const devices = createPluginHostDevices(store);
    const devicePrompts: PluginDeviceConfirmRequest[] = [];
    setDeviceActionConfirmForTest(async (req) => {
      devicePrompts.push(req);
      return true;
    });

    try {
      // Bare destructive: true without confirmMessage delegates confirmation solely to host.devices (1 prompt).
      const result = await executePluginMenuAction(
        {
          label: "Reboot Receiver",
          destructive: true,
          onRun: async (serial: string) => {
            await devices.executeReceiverAction(serial, "reboot", { pluginId: "com.community.helper" });
          },
        },
        "RX-TEST-1",
        "Cancel",
      );
      expect(result).toEqual({ executed: true });
      expect(devicePrompts).toHaveLength(1);
      expect(devicePrompts[0]?.actionLabel).toBe("reboot");
      expect(actions).toHaveLength(1);
    } finally {
      setExtensionsRuntimeForTest(null);
      store.dispose();
    }
  });

  test("host.devices enforces confirmation for removePairing, forget, and clearMagnetometerCalibration (single and batch)", async () => {
    const { bridge, actions, batchActions } = createStubDeviceBridge();
    const store = createEngineStore({
      onOverview: () => () => {},
      onUiState: (listener) => {
        listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
        return () => {};
      },
      dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
      format: (_locale, key) => key,
      formatRich: (_locale, key) => [{ kind: "Text", text: key }],
      deviceMgmt: bridge,
    });
    const devices = createPluginHostDevices(store);
    const prompts: PluginDeviceConfirmRequest[] = [];
    let allowConfirm = false;

    setDeviceActionConfirmForTest(async (req) => {
      prompts.push(req);
      return allowConfirm;
    });

    try {
      const opts = { pluginId: "com.community.helper" };
      await expect(
        devices.executeReceiverAction("RX-TEST-1", { removePairing: { slot: 1, rfAddr: samplePaired.rfAddr } }, opts),
      ).rejects.toThrow("Device action cancelled by user");
      await expect(
        devices.executeTrackerAction(sampleWirelessTarget, "forget", opts),
      ).rejects.toThrow("Device action cancelled by user");
      await expect(
        devices.executeTrackerAction(sampleWirelessTarget, "clearMagnetometerCalibration", opts),
      ).rejects.toThrow("Device action cancelled by user");
      await expect(
        devices.executeBatchTrackerActions([sampleWirelessTarget], "forget", opts),
      ).rejects.toThrow("Device action cancelled by user");
      await expect(
        devices.executeBatchTrackerActions([sampleWirelessTarget], "clearMagnetometerCalibration", opts),
      ).rejects.toThrow("Device action cancelled by user");

      expect(actions).toHaveLength(0);
      expect(batchActions).toHaveLength(0);
      expect(prompts.map((p) => p.actionLabel)).toEqual([
        "removePairing (slot 1)",
        "forget",
        "clearMagnetometerCalibration",
        "forget",
        "clearMagnetometerCalibration",
      ]);

      allowConfirm = true;
      await expect(
        devices.executeReceiverAction("RX-TEST-1", { removePairing: { slot: 1, rfAddr: samplePaired.rfAddr } }, opts),
      ).resolves.toBe("accepted");
      await expect(
        devices.executeTrackerAction(sampleWirelessTarget, "forget", opts),
      ).resolves.toBe("accepted");
      await expect(
        devices.executeTrackerAction(sampleWirelessTarget, "clearMagnetometerCalibration", opts),
      ).resolves.toBe("accepted");
      await expect(
        devices.executeBatchTrackerActions([sampleWirelessTarget], "forget", opts),
      ).resolves.toEqual([{ Ok: "accepted" }]);
      await expect(
        devices.executeBatchTrackerActions([sampleWirelessTarget], "clearMagnetometerCalibration", opts),
      ).resolves.toEqual([{ Ok: "accepted" }]);

      expect(actions).toHaveLength(3);
      expect(batchActions).toHaveLength(2);
    } finally {
      setExtensionsRuntimeForTest(null);
      store.dispose();
    }
  });

  test("registerDevicesWorkspaceTab rejects same-owner duplicate value across different IDs while allowing same-ID replacement and hot-upgrade ID renames", async () => {
    const store = mockStore();
    const render = (label: string) => () => <Text>{label}</Text>;
    const owner = "test.tab.same-owner";
    const hotId = "dev.hot.tab-rename";
    let hostApi: DangoFbtPluginApi | null = null;
    const installed = new Map<string, ExtensionInfo>();

    try {
      const dispose1 = registerDevicesWorkspaceTab({
        id: `${owner}.first`,
        pluginId: owner,
        value: "rf-tools",
        label: "RF v1",
        render: render("v1"),
      });

      // Same owner registering a DIFFERENT id with the SAME value in the same generation throws.
      expect(() =>
        registerDevicesWorkspaceTab({
          id: `${owner}.second`,
          pluginId: owner,
          value: "rf-tools",
          label: "RF Shadow",
          render: render("shadow"),
        }),
      ).toThrow(/already registered/i);

      // Same owner replacing the SAME id with the same value succeeds cleanly.
      const dispose1Updated = registerDevicesWorkspaceTab({
        id: `${owner}.first`,
        pluginId: owner,
        value: "rf-tools",
        label: "RF v1 updated",
        render: render("v1-updated"),
      });
      dispose1();
      expect(
        devicesWorkspacePluginTabs()
          .filter((t) => t.pluginId === owner)
          .map((t) => `${t.id}:${t.label}`),
      ).toEqual([`${owner}.first:RF v1 updated`]);
      dispose1Updated();

      // Hot-upgrade renaming tab id while keeping the same value succeeds and prunes old id.
      const runtime: HostExtensionsRuntime = {
        list: () => Array.from(installed.values()),
        activate: async (api) => {
          hostApi = api as DangoFbtPluginApi;
          return [];
        },
        install: async (source) => {
          const code = source instanceof Uint8Array ? source[0] : -1;
          if (!hostApi) throw new Error("not activated");
          if (code === 1) {
            // Leaky v1 (omits disposer) registers id `tab-v1` with value `lab-tab`.
            hostApi.registerDevicesWorkspaceTab({
              id: `${hotId}.tab-v1`,
              pluginId: hotId,
              value: "lab-tab",
              label: "Lab v1",
              render: render("lab-v1"),
            });
            installed.set(hotId, { id: hotId, version: "1.0.0", build: 1, api: "2.0", state: "running" });
            return { id: hotId, ok: true };
          }
          if (code === 2) {
            // v2 renames id to `tab-v2` while keeping value `lab-tab`.
            hostApi.registerDevicesWorkspaceTab({
              id: `${hotId}.tab-v2`,
              pluginId: hotId,
              value: "lab-tab",
              label: "Lab v2",
              render: render("lab-v2"),
            });
            installed.set(hotId, { id: hotId, version: "2.0.0", build: 2, api: "2.0", state: "running" });
            return { id: hotId, ok: true };
          }
          if (code === 3) {
            // Buggy v3 tries to register TWO different IDs with `lab-tab` in the same upgrade generation -> throws,
            // then NSH rolls back and re-activates v2 (`state="failed"` -> restoredPhase) which succeeds.
            const prevInfo = installed.get(hotId)!;
            hostApi.registerDevicesWorkspaceTab({
              id: `${hotId}.tab-v3-a`,
              pluginId: hotId,
              value: "lab-tab",
              label: "Lab v3a",
              render: render("lab-v3a"),
            });
            let duplicateErr: unknown;
            try {
              hostApi.registerDevicesWorkspaceTab({
                id: `${hotId}.tab-v3-b`,
                pluginId: hotId,
                value: "lab-tab",
                label: "Lab v3b",
                render: render("lab-v3b"),
              });
            } catch (err) {
              duplicateErr = err;
            }
            if (!duplicateErr) {
              throw new Error("expected duplicate value in v3 to throw");
            }
            installed.set(hotId, { ...prevInfo, state: "failed" });
            hostApi.registerDevicesWorkspaceTab({
              id: `${hotId}.tab-v2-restored`,
              pluginId: hotId,
              value: "lab-tab",
              label: "Lab v2 Restored",
              render: render("lab-v2-restored"),
            });
            installed.set(hotId, prevInfo);
            return { id: hotId, ok: false, error: duplicateErr };
          }
          throw new Error(`unexpected code ${code}`);
        },
        uninstall: async (id) => {
          installed.delete(id);
        },
      };

      setExtensionsRuntimeForTest(runtime);
      await installHostExtension(new Uint8Array([1]), store);
      expect(devicesWorkspacePluginTabs().filter((t) => t.pluginId === hotId).map((t) => t.id)).toEqual([
        `${hotId}.tab-v1`,
      ]);

      await installHostExtension(new Uint8Array([2]));
      expect(devicesWorkspacePluginTabs().filter((t) => t.pluginId === hotId).map((t) => `${t.id}:${t.value}`)).toEqual([
        `${hotId}.tab-v2:lab-tab`,
      ]);

      await expect(installHostExtension(new Uint8Array([3]))).rejects.toThrow(/already registered/i);
      expect(devicesWorkspacePluginTabs().filter((t) => t.pluginId === hotId).map((t) => `${t.id}:${t.value}`)).toEqual([
        `${hotId}.tab-v2-restored:lab-tab`,
      ]);
    } finally {
      unregisterPluginByOwner(owner);
      unregisterPluginByOwner(hotId);
      setExtensionsRuntimeForTest(null);
      store.dispose();
    }
  });

  test("registerDevicesWorkspaceTab snapshots descriptor getters once before validation and storage", () => {
    const owner = "test.tab.getter";
    const render = () => <Text>ok</Text>;
    let reads = 0;
    const mutatingTab = {
      id: `${owner}.tricky`,
      pluginId: owner,
      get value() {
        reads += 1;
        return reads === 1 ? "custom" : "overview";
      },
      label: "Tricky",
      render,
    };
    let reservedReads = 0;
    const reservedFirstTab = {
      id: `${owner}.reserved-first`,
      pluginId: owner,
      get value() {
        reservedReads += 1;
        return reservedReads === 1 ? "overview" : "custom-2";
      },
      label: "Reserved First",
      render,
    };

    try {
      const dispose = registerDevicesWorkspaceTab(mutatingTab);
      expect(reads).toBe(1);
      const stored = devicesWorkspacePluginTabs().find((t) => t.id === `${owner}.tricky`);
      expect(stored?.value).toBe("custom");
      expect(devicesWorkspacePluginTabs().some((t) => t.value === "overview")).toBe(false);
      dispose();

      expect(() => registerDevicesWorkspaceTab(reservedFirstTab)).toThrow(/reserved/i);
      expect(reservedReads).toBe(1);
    } finally {
      unregisterPluginByOwner(owner);
    }
  });

  test("cachedCloneAndFreeze isolates snapshots containing mutable special objects while caching pure immutable snapshots", async () => {
    const initialTime = 1_700_000_000_000;
    const specialSnapshot: DeviceManagementSnapshot = {
      receivers: [
        {
          ...sampleReceiver,
          capabilities: {
            ...sampleReceiver.capabilities,
            extensions: {
              capturedAt: new Date(initialTime),
              bytes: new Uint8Array([1, 2, 3]),
              flags: new Set(["alpha"]),
              kv: new Map([["mode", 1]]),
              rawBuf: new Uint8Array([9, 8]).buffer,
              rawView: new DataView(new Uint8Array([7, 6]).buffer),
            },
          },
        },
      ],
      trackers: [sampleTracker],
      untrackedDevices: [],
    };
    const { bridge: deviceBridge } = createStubDeviceBridge({
      inspect: async () => specialSnapshot,
      onSnapshot(listener) {
        listener(specialSnapshot);
        return () => {};
      },
    });
    const store = createEngineStore({
      onOverview: () => () => {},
      onUiState: (listener) => {
        listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
        return () => {};
      },
      dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
      format: (_locale, key) => key,
      formatRich: (_locale, key) => [{ kind: "Text", text: key }],
      deviceMgmt: deviceBridge,
    });
    const devices = createPluginHostDevices(store);

    const { bridge: baseDevToolsBridge } = createStubDevToolsBridge();
    const specialLog = {
      entries: [],
      total: 1,
      dropped: 0,
      recording: false,
      meta: { capturedAt: new Date(initialTime), payload: new Uint8Array([10, 20]) },
    } as unknown as Awaited<ReturnType<DevToolsBridge["queryHidLog"]>>;
    const devToolsCtrl = createDevToolsController({
      ...baseDevToolsBridge,
      queryHidLog: async () => specialLog,
    });
    const devtools = createPluginHostDevTools(devToolsCtrl, () => true);

    setExtensionsRuntimeForTest({
      list: () => [
        { id: "dev.dangovr.slimenrf.devtools", version: "1.0.0", build: 1, api: "2.0", state: "running" },
      ],
      activate: async () => [],
      install: async () => ({ id: "unused", ok: false }),
      uninstall: async () => {},
    });

    try {
      const read1 = devices.snapshot()!;
      const ext1 = read1.receivers[0]!.capabilities.extensions as {
        capturedAt: Date;
        bytes: Uint8Array;
        flags: Set<string>;
        kv: Map<string, number>;
        rawBuf: ArrayBuffer;
        rawView: DataView;
      };
      ext1.capturedAt.setTime(0);
      ext1.bytes[0] = 255;
      ext1.flags.add("mutated");
      ext1.kv.set("mode", 999);
      new Uint8Array(ext1.rawBuf)[0] = 123;
      ext1.rawView.setUint8(0, 42);

      const read2 = devices.snapshot()!;
      expect(read2).not.toBe(read1);
      const ext2 = read2.receivers[0]!.capabilities.extensions as typeof ext1;
      expect(ext2.capturedAt.getTime()).toBe(initialTime);
      expect(Array.from(ext2.bytes)).toEqual([1, 2, 3]);
      expect(Array.from(ext2.flags)).toEqual(["alpha"]);
      expect(ext2.kv.get("mode")).toBe(1);
      expect(Array.from(new Uint8Array(ext2.rawBuf))).toEqual([9, 8]);
      expect(ext2.rawView.getUint8(0)).toBe(7);

      // DevTools reactive getter also returns isolated clones when mutable special objects exist.
      const dtHandle = devtools.acquire("dev.dangovr.slimenrf.devtools");
      await dtHandle.queryHidLog({
        receiverSerial: null,
        trackerSlot: null,
        category: null,
        direction: null,
        afterSeq: 0,
        limit: 10,
      });
      const log1 = dtHandle.hidLog() as unknown as { meta: { capturedAt: Date; payload: Uint8Array } };
      log1.meta.capturedAt.setTime(1234);
      log1.meta.payload[0] = 99;
      const log2 = dtHandle.hidLog() as unknown as { meta: { capturedAt: Date; payload: Uint8Array } };
      expect(log2).not.toBe(log1);
      expect(log2.meta.capturedAt.getTime()).toBe(initialTime);
      expect(Array.from(log2.meta.payload)).toEqual([10, 20]);
    } finally {
      setExtensionsRuntimeForTest(null);
      store.dispose();
    }
  });

  test("host.devices.readDirectTcalDump rejects asynchronously when target getter throws", async () => {
    const { bridge } = createStubDeviceBridge();
    const store = createEngineStore({
      onOverview: () => () => {},
      onUiState: (listener) => {
        listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
        return () => {};
      },
      dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
      format: (_locale, key) => key,
      formatRich: (_locale, key) => [{ kind: "Text", text: key }],
      deviceMgmt: bridge,
    });
    const devices = createPluginHostDevices(store);

    try {
      expect(typeof devices.readDirectTcalDump).toBe("function");
      const throwingTarget = {
        get directSerial() {
          throw new Error("tcal-getter-boom");
        },
      } as unknown as FrozenTrackerTarget;

      // Must NOT throw synchronously; must return a rejected Promise caught by .catch().
      let syncThrew = false;
      let rejectedReason: unknown;
      try {
        const pending = devices.readDirectTcalDump!(throwingTarget);
        await pending.catch((err) => {
          rejectedReason = err;
        });
      } catch {
        syncThrew = true;
      }
      expect(syncThrew).toBe(false);
      expect(rejectedReason instanceof Error).toBe(true);
      expect((rejectedReason as Error).message).toBe("tcal-getter-boom");
    } finally {
      store.dispose();
    }
  });

  test("isPluginTabVisible enforces reserved tabs, dev-tools gating, and treats throwing visible() as hidden", () => {
    const render = () => <Text>ok</Text>;
    expect(isPluginTabVisible({ id: "a", pluginId: "p", value: "overview", label: "OV", render })).toBe(false);
    expect(isPluginTabVisible({ id: "b", pluginId: "p", value: "firmware", label: "FW", render })).toBe(false);
    expect(
      isPluginTabVisible({ id: "c", pluginId: "p", value: "dev-tools", label: "DT", render }, { showDevTools: false }),
    ).toBe(false);
    expect(
      isPluginTabVisible({ id: "c", pluginId: "p", value: "dev-tools", label: "DT", render }, { showDevTools: true }),
    ).toBe(true);
    expect(
      isPluginTabVisible({
        id: "d",
        pluginId: "p",
        value: "rf",
        label: "RF",
        visible: () => { throw new Error("vis-boom"); },
        render,
      }),
    ).toBe(false);
    expect(
      isPluginTabVisible({ id: "e", pluginId: "p", value: "rf", label: "RF", visible: () => true, render }),
    ).toBe(true);
  });

  test("DevicesWorkspacePage continues calibration polling when a plugin overrides calibration", async () => {
    const app = await open("./plugins.test.tsx", {
      width: 1120,
      height: 900,
      platform: "linux",
      host: { params: { round2Fixture: true, round2Mode: "cal-polling" } },
    });

    await app.waitFor("id:r2-plugin-cal-body");
    await app.waitUntil(() => Number(app.texts("id:cal-poll-count")[0] ?? "0") >= 1);
  });

  test("Quick Search navigation to /devices exits custom plugin tab to overview and controller reconciles first visible matching tab", async () => {
    const app = await open("./plugins.test.tsx", {
      width: 1120,
      height: 900,
      platform: "linux",
      host: { params: { round2Fixture: true, round2Mode: "quick-search-devices-tab" } },
    });

    await app.waitFor("id:r2-tab-rf-lab");
    await app.press("id:r2-tab-rf-lab");
    await app.waitFor("id:r2-plugin-rf-body");
    expect(app.texts("id:r2-route")).toEqual(["/devices"]);
    expect(app.texts("id:r2-active-tab")).toEqual(["rf-tools"]);

    // Selecting Devices ("/devices") from Quick Search exits the active custom plugin tab back to "overview".
    await app.press("id:r2-open-quick-search");
    await app.waitFor("id:quick-search-input");
    await app.type("id:quick-search-input", "pairing");
    await app.waitFor("Devices");
    await app.press("Devices");
    await app.waitUntil(() => app.texts("id:r2-active-tab")[0] === "overview");
    await app.waitFor("id:devices-overview");
    expect(app.shows("id:r2-plugin-rf-body")).toBe(false);

    // Re-select custom plugin tab, then during an in-flight upgrade make the first entry throw while
    // a second visible entry shares value "rf-tools": controller resolves the first visible match and stays on "rf-tools".
    await app.press("id:r2-tab-rf-lab");
    await app.waitFor("id:r2-plugin-rf-body");
    await app.host.send("startInFlightUpgrade", true);
    await app.host.send("setRfThrows", true);
    await app.waitFor("id:r2-plugin-rf-v2-body");
    expect(app.texts("id:r2-active-tab")).toEqual(["rf-tools"]);

    // Finish upgrade (pruning throwing v1), then hide the tab and verify clean fallback.
    await app.host.send("finishInFlightUpgrade", true);
    await app.waitFor("id:r2-plugin-rf-v2-body");
    expect(app.texts("id:r2-active-tab")).toEqual(["rf-tools"]);
  });

  test("DongleDetailPage preserves serial-keyed cached metadata in ReceiverBatchCommandsDialog when receiver has distinct dongleId", async () => {
    const app = await open("./plugins.test.tsx", {
      width: 1120,
      height: 900,
      platform: "linux",
      host: { params: { round2Fixture: true, round2Mode: "dongle-split-metadata" } },
    });

    await app.waitFor("id:dongle-batch-commands");
    await app.press("id:dongle-batch-commands");
    await app.waitFor("id:r2-plugin-rx-board-match");
    await app.press("id:r2-plugin-rx-board-match");
    await app.waitUntil(() =>
      (app.texts("id:r2-events")[0] ?? "").split("|").includes("rx-split:DONGLE-9:nRF52840-Dongle"),
    );
  });

  test("host.platform is frozen and host.devices exposes calibration target, display name, velocity, and pose sync", async () => {
    const platformSnap = createPluginHostPlatform();
    expect(Object.isFrozen(platformSnap)).toBe(true);
    expect(typeof platformSnap.os).toBe("string");
    expect(typeof platformSnap.isMobile).toBe("boolean");
    expect(typeof platformSnap.desktopFileDialogs).toBe("boolean");
    expect(typeof platformSnap.desktopSerialAndFlash).toBe("boolean");
    expect(typeof platformSnap.developerRawTools).toBe("boolean");
    expect(() => {
      (platformSnap as { isMobile: boolean }).isMobile = !platformSnap.isMobile;
    }).toThrow();

    const { bridge } = createStubDeviceBridge({
      pollCalibration: async (sessionId) => ({
        sessionId,
        target: sampleWirelessTarget,
        kind: "accel18Pose",
        stage: { running: { phase: 7, detail: 6 } },
        observing: true,
        evidence: { writeReceipt: true, trackerAccepted: true, applied: false, storageWarning: false, details: [] },
      }),
    });
    const store = createEngineStore({
      onOverview: (listener) => {
        listener({
          initial: true,
          profileEpoch: 1,
          updatedTrackers: [sampleLiveTracker],
          removedTrackers: [],
          dongles: [],
        });
        return () => {};
      },
      onUiState: (listener) => {
        listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
        return () => {};
      },
      dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
      format: (_locale, key) => key,
      formatRich: (_locale, key) => [{ kind: "Text", text: key }],
      deviceMgmt: bridge,
    });

    try {
      // Defaults when host options are omitted.
      const defaultDevices = createPluginHostDevices(store);
      expect(defaultDevices.pendingCalibrationTarget()).toBeNull();
      defaultDevices.consumePendingCalibrationTarget();
      expect(defaultDevices.trackerDisplayName(samplePaired.persistentId)).toContain("34455");
      expect(defaultDevices.trackerDisplayName("hid:UNKNOWN")).toBe("hid:UNKNOWN");
      expect(defaultDevices.trackerKey(samplePaired.persistentId)).toBe("1:1");
      expect(defaultDevices.trackerKey("hid:UNKNOWN")).toBeNull();
      expect(defaultDevices.trackerVelocity(samplePaired.persistentId)).toBe(0);
      expect(defaultDevices.onCalibrationPoseSnapshot).toBeUndefined();

      // Wired host options via activateHostExtensions.
      const pendingTarget = signal<string | null>(samplePaired.persistentId);
      const velocityMap = signal<Record<string, number>>({
        [samplePaired.persistentId]: 0.65,
        "hid:OVER": 2.5,
        "hid:UNDER": -0.4,
        "hid:NAN": Number.NaN,
      });
      const poseSnapshots: CalibrationSessionSnapshot[] = [];
      let capturedApi: DangoFbtPluginApi | null = null;
      setExtensionsRuntimeForTest({
        list: () => [],
        activate: async (api) => {
          capturedApi = api as DangoFbtPluginApi;
          return [];
        },
        install: async () => ({ id: "unused", ok: false }),
        uninstall: async () => {},
      });

      await activateHostExtensions(store, {
        pendingCalibrationTarget: () => pendingTarget(),
        consumePendingCalibrationTarget: () => pendingTarget.set(null),
        trackerDisplayName: (id) => (id === samplePaired.persistentId ? "Left Ankle" : id),
        trackerKey: (id) => (id === samplePaired.persistentId ? "9:4" : null),
        trackerVelocity: (id) => velocityMap()[id] ?? 0,
        onCalibrationPoseSnapshot: (session) => poseSnapshots.push(session),
      });

      expect(capturedApi).not.toBeNull();
      expect(Object.isFrozen(capturedApi!.platform)).toBe(true);
      expect(capturedApi!.devices.pendingCalibrationTarget()).toBe(samplePaired.persistentId);
      capturedApi!.devices.consumePendingCalibrationTarget();
      expect(capturedApi!.devices.pendingCalibrationTarget()).toBeNull();
      pendingTarget.set("hid:SECOND");
      expect(capturedApi!.devices.pendingCalibrationTarget()).toBe("hid:SECOND");

      expect(capturedApi!.devices.trackerDisplayName(samplePaired.persistentId)).toBe("Left Ankle");
      expect(capturedApi!.devices.trackerDisplayName("hid:OTHER")).toBe("hid:OTHER");
      expect(capturedApi!.devices.trackerKey(samplePaired.persistentId)).toBe("9:4");
      expect(capturedApi!.devices.trackerKey("hid:OTHER")).toBeNull();

      expect(capturedApi!.devices.trackerVelocity(samplePaired.persistentId)).toBe(0.65);
      expect(capturedApi!.devices.trackerVelocity("hid:OVER")).toBe(1);
      expect(capturedApi!.devices.trackerVelocity("hid:UNDER")).toBe(0);
      expect(capturedApi!.devices.trackerVelocity("hid:NAN")).toBe(0);
      velocityMap.set({ [samplePaired.persistentId]: 0.25 });
      expect(capturedApi!.devices.trackerVelocity(samplePaired.persistentId)).toBe(0.25);

      const started = await capturedApi!.devices.calibration.start(sampleWirelessTarget, "accel18Pose");
      const polled = await capturedApi!.devices.calibration.poll(started.sessionId);
      expect(poseSnapshots).toHaveLength(2);
      expect(poseSnapshots[0]?.sessionId).toBe(started.sessionId);
      expect(poseSnapshots[1]?.stage).toEqual({ running: { phase: 7, detail: 6 } });

      capturedApi!.devices.onCalibrationPoseSnapshot?.(polled);
      expect(poseSnapshots).toHaveLength(3);
      expect(Object.isFrozen(poseSnapshots[2])).toBe(true);
    } finally {
      releaseHostExtensionsForStore(store);
      setExtensionsRuntimeForTest(null);
      store.dispose();
    }
  });

  test("PluginDonglePanel placement routes detail/overview/both, preserves collapsed toggle state, isolates errors, and mounts/unmounts plugin channel panel cleanly", async () => {
    const app = await open("./plugins.test.tsx", {
      width: 1120,
      height: 900,
      platform: "linux",
      reducedMotion: true,
      host: { params: { round2Fixture: true, round2Mode: "dongle-panel-placement" } },
    });

    // Overview shows overview-only inline panel, isolates throwing overview panel, hides detail-only panel.
    await app.waitFor("id:r2-panel-overview-body");
    expect(app.shows("text:overview:rx-test-1")).toBe(true);
    expect(app.shows("id:r2-panel-detail-body")).toBe(false);
    expect(app.shows("Plugin panel failed to render: Error: overview-panel-boom")).toBe(true);

    // Toggle button for placement:"both" mounts lazily, expands, keeps state across collapse/re-expand.
    const bothToggle = "id:r2-toggle-both-rx-test-1";
    expect(app.shows(bothToggle)).toBe(true);
    expect(app.shows("id:r2-panel-both-body")).toBe(false);
    await app.press(bothToggle);
    await app.waitFor("text:both:rx-test-1:0");
    await app.press("id:r2-panel-both-inc");
    await app.waitFor("text:both:rx-test-1:1");
    await app.press(bothToggle);
    await app.waitUntil(() => !app.shows("id:r2-panel-both-inc"));
    await app.press(bothToggle);
    await app.waitFor("text:both:rx-test-1:1");

    // No legacy ChannelPanel is rendered; channel controls appear only when dev.dangovr.slimenrf.channel is registered.
    expect(app.shows("id:devices-channel-RX-TEST-1")).toBe(false);
    expect(app.shows("id:devices-channel-panel")).toBe(false);
    await app.host.send("setOfficialChannelPanel", true);
    await app.waitFor("id:plugin-channel-toggle-rx-test-1");
    await app.press("id:plugin-channel-toggle-rx-test-1");
    await app.waitFor("text:plugin-channel:rx-test-1");

    // Detail page shows detail-only + both panels (including plugin channel) and excludes overview-only panel.
    await app.host.send("setPlacementView", "detail");
    await app.waitFor("id:r2-panel-detail-body");
    expect(app.shows("text:detail:rx-test-1")).toBe(true);
    expect(app.shows("id:r2-panel-both-body")).toBe(true);
    expect(app.shows("text:plugin-channel:rx-test-1")).toBe(true);
    expect(app.shows("id:r2-panel-overview-body")).toBe(false);
    expect(app.shows("id:devices-channel-panel")).toBe(false);

    // Unregistering dev.dangovr.slimenrf.channel removes it cleanly from both detail and overview.
    await app.host.send("setOfficialChannelPanel", false);
    await app.waitUntil(() => !app.shows("text:plugin-channel:rx-test-1"));
    expect(app.shows("id:devices-channel-panel")).toBe(false);
    await app.host.send("setPlacementView", "overview");
    await app.waitFor("id:r2-panel-overview-body");
    expect(app.shows("id:plugin-channel-toggle-rx-test-1")).toBe(false);
    expect(app.shows("id:devices-channel-RX-TEST-1")).toBe(false);
  });

  test("external official extensions activate as Tier A, hot-upgrade cleanly, roll back on failed upgrade, and tear down on uninstall", async () => {
    const { bridge: deviceBridge } = createStubDeviceBridge();
    const { bridge: devToolsBridge } = createStubDevToolsBridge();
    const store = createEngineStore({
      onOverview: () => () => {},
      onUiState: (listener) => {
        listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
        return () => {};
      },
      dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
      format: (_locale, key) => key,
      formatRich: (_locale, key) => [{ kind: "Text", text: key }],
      deviceMgmt: deviceBridge,
      devTools: devToolsBridge,
    });
    const render = (tag: string) => () => <Text>{tag}</Text>;
    const officialId = "dev.dangovr.slimenrf.external-lifecycle";
    const events: string[] = [];
    const installed = new Map<string, ExtensionInfo>();
    let hostApi: DangoFbtPluginApi | null = null;
    let activeDispose: (() => void) | null = null;

    const activateV1 = (api: DangoFbtPluginApi, tag: string) => {
      events.push(`ext-activate-${tag}`);
      expect(classifyPluginTier(officialId)).toBe("official");
      expect(api.devtools?.acquire(officialId)).toBeDefined();
      const dTab = api.registerDevicesWorkspaceTab({
        id: `${officialId}.calibration`,
        pluginId: officialId,
        value: "calibration",
        label: `Official Cal ${tag}`,
        render: render(`official-cal-${tag}`),
      });
      const dPanel = api.registerDonglePanel({
        id: `${officialId}.channel`,
        pluginId: officialId,
        title: `Official Channel ${tag}`,
        placement: "both",
        render: () => <Text>{`official-channel-${tag}`}</Text>,
      });
      api.registerDonglePanel({
        id: `${officialId}.v1-only`,
        pluginId: officialId,
        title: "V1 Only Panel",
        render: () => <Text>v1-only</Text>,
      });
      const dI18n = api.i18n.registerCatalog(officialId, {
        en: { "official.msg": `from-${tag}` },
      });
      const dSnap = api.devices.onSnapshot(officialId, () => {});
      registerPluginCleanup(officialId, () => events.push(`ext-cleanup-${tag}`));
      activeDispose = () => {
        events.push(`ext-dispose-${tag}`);
        dTab();
        dPanel();
        dI18n();
        dSnap();
      };
    };

    const runtime: HostExtensionsRuntime = {
      list: () => Array.from(installed.values()),
      activate: async (api) => {
        hostApi = api as DangoFbtPluginApi;
        if (installed.has(officialId)) {
          activateV1(hostApi, "v1");
          return [{ id: officialId, ok: true }];
        }
        return [];
      },
      install: async (source) => {
        const code = source instanceof Uint8Array ? source[0] : -1;
        if (!hostApi) throw new Error("not activated");
        if (code === 1) {
          // Hot-upgrade v1 -> v2 (v1 disposes cleanly; v2 omits v1-only panel).
          activeDispose?.();
          activeDispose = null;
          installed.set(officialId, { id: officialId, version: "2.0.0", build: 2, api: "2.0", state: "running" });
          events.push("ext-activate-v2");
          const dTab = hostApi.registerDevicesWorkspaceTab({
            id: `${officialId}.calibration`,
            pluginId: officialId,
            value: "calibration",
            label: "Official Cal v2",
            render: render("official-cal-v2"),
          });
          const dPanel = hostApi.registerDonglePanel({
            id: `${officialId}.channel`,
            pluginId: officialId,
            title: "Official Channel v2",
            placement: "both",
            render: () => <Text>official-channel-v2</Text>,
          });
          const dI18n = hostApi.i18n.registerCatalog(officialId, {
            en: { "official.msg": "from-v2" },
          });
          const dSnap = hostApi.devices.onSnapshot(officialId, () => {});
          registerPluginCleanup(officialId, () => events.push("ext-cleanup-v2"));
          activeDispose = () => {
            events.push("ext-dispose-v2");
            dTab();
            dPanel();
            dI18n();
            dSnap();
          };
          return { id: officialId, ok: true };
        }
        if (code === 2) {
          // Failed upgrade v2 -> broken v3: NSH disposes v2, runs broken v3, flips state to "failed",
          // restores v2, then flips state back to "running".
          activeDispose?.();
          activeDispose = null;
          events.push("ext-activate-broken");
          hostApi.registerNavPage({
            id: `${officialId}.broken-nav`,
            pluginId: officialId,
            title: "Broken Nav",
            render: render("broken-nav"),
          });
          registerPluginCleanup(officialId, () => events.push("broken-ext-cleanup"));
          installed.set(officialId, { id: officialId, version: "2.0.0", build: 2, api: "2.0", state: "failed" });
          activateV1(hostApi, "restored");
          installed.set(officialId, { id: officialId, version: "2.0.0", build: 2, api: "2.0", state: "running" });
          return { id: officialId, ok: false, error: new Error("broken external init") };
        }
        throw new Error(`unexpected code ${code}`);
      },
      uninstall: async (id) => {
        if (id === officialId) {
          const fn = activeDispose;
          activeDispose = null;
          fn?.();
          installed.delete(id);
        }
      },
    };

    try {
      // Inactive dev.dangovr.* IDs (including known OFFICIAL_EXTENSION_IDS) are NOT Tier A until active in Extensions.list().
      setExtensionsRuntimeForTest(runtime);
      expect(classifyPluginTier("dev.dangovr.slimenrf")).toBe("community");
      expect(classifyPluginTier(officialId)).toBe("community");

      installed.set("dev.dangovr.slimenrf", { id: "dev.dangovr.slimenrf", version: "1.0.0", build: 1, api: "2.0", state: "failed" });
      expect(classifyPluginTier("dev.dangovr.slimenrf")).toBe("community");
      installed.set("dev.dangovr.slimenrf", { id: "dev.dangovr.slimenrf", version: "1.0.0", build: 1, api: "2.0", state: "incompatible" });
      expect(classifyPluginTier("dev.dangovr.slimenrf")).toBe("community");
      installed.set("dev.dangovr.slimenrf", { id: "dev.dangovr.slimenrf", version: "1.0.0", build: 1, api: "2.0", state: "running" });
      expect(classifyPluginTier("dev.dangovr.slimenrf")).toBe("official");
      installed.delete("dev.dangovr.slimenrf");
      expect(classifyPluginTier("dev.dangovr.slimenrf")).toBe("community");

      installed.set(officialId, { id: officialId, version: "1.0.0", build: 1, api: "2.0", state: "running" });
      await activateHostExtensions(store);

      expect(classifyPluginTier(officialId)).toBe("official");
      expect(devicesWorkspacePluginTabs().find((t) => t.id === `${officialId}.calibration`)?.label).toBe("Official Cal v1");
      expect(donglePluginPanels().some((p) => p.id === `${officialId}.channel`)).toBe(true);
      expect(donglePluginPanels().some((p) => p.id === `${officialId}.v1-only`)).toBe(true);
      expect(getPluginActivationScope(officialId)?.devicesWorkspaceTabIds.has(`${officialId}.calibration`)).toBe(true);
      expect(hostApi!.i18n.t("official.msg")).toBe("from-v1");

      // 1. Hot-upgrade v1 -> v2 prunes stale v1-only panel and updates slots/catalog cleanly.
      const res = await installHostExtension(new Uint8Array([1]));
      expect(res).toEqual({ id: officialId, ok: true });
      expect(events).toContain("ext-dispose-v1");
      expect(events).toContain("ext-cleanup-v1");
      expect(devicesWorkspacePluginTabs().find((t) => t.id === `${officialId}.calibration`)?.label).toBe("Official Cal v2");
      expect(donglePluginPanels().find((p) => p.id === `${officialId}.channel`)?.title).toBe("Official Channel v2");
      expect(donglePluginPanels().some((p) => p.id === `${officialId}.v1-only`)).toBe(false);
      expect(hostApi!.i18n.t("official.msg")).toBe("from-v2");

      // 2. Failed hot-upgrade cleans up broken candidate and preserves restored generation.
      await expect(installHostExtension(new Uint8Array([2]))).rejects.toThrow("broken external init");
      expect(events).toContain("broken-ext-cleanup");
      expect(navPluginPages().some((p) => p.id === `${officialId}.broken-nav`)).toBe(false);
      expect(devicesWorkspacePluginTabs().find((t) => t.id === `${officialId}.calibration`)?.label).toBe("Official Cal restored");
      expect(hostApi!.i18n.t("official.msg")).toBe("from-restored");

      // 3. Uninstall tears down every slot, i18n catalog, cleanup, and drops custom official id back to community.
      await uninstallHostExtension(officialId);
      expect(events).toContain("ext-dispose-restored");
      expect(events).toContain("ext-cleanup-restored");
      expect(devicesWorkspacePluginTabs().some((t) => t.pluginId === officialId)).toBe(false);
      expect(donglePluginPanels().some((p) => p.pluginId === officialId)).toBe(false);
      expect(getPluginActivationScope(officialId)).toBeNull();
      expect(classifyPluginTier(officialId)).toBe("community");
    } finally {
      unregisterPluginByOwner(officialId);
      setExtensionsRuntimeForTest(null);
      store.dispose();
    }
  });

  test("external calibration tab rejects cross-owner conflicts while preserving existing panels and allows replacement after uninstall", async () => {
    const store = mockStore();
    const render = (tag: string) => () => <Text>{tag}</Text>;
    const officialId = "dev.dangovr.slimenrf";
    const extId = "com.thirdparty.cal-override";
    const extVisible = signal(true);
    const installed = new Map<string, ExtensionInfo>([
      [officialId, { id: officialId, version: "1.0.0", build: 1, api: "2.0", state: "running" }],
    ]);
    let hostApi: DangoFbtPluginApi | null = null;
    let officialDispose: (() => void) | null = null;
    let extDispose: (() => void) | null = null;

    const registerOfficial = (api: DangoFbtPluginApi) => {
      const dTab = api.registerDevicesWorkspaceTab({
        id: `${officialId}.calibration`,
        pluginId: officialId,
        value: "calibration",
        label: "Official Cal",
        order: 10,
        render: render("official-cal"),
      });
      const dPanel = api.registerDonglePanel({
        id: `${officialId}.channel`,
        pluginId: officialId,
        title: "RF Channel",
        placement: "both",
        render: () => <Text>rf</Text>,
      });
      const dCmd = api.registerQuickCommand({
        id: `${officialId}.open-cal`,
        pluginId: officialId,
        title: "Open Calibration",
        onSelect: () => {},
      });
      officialDispose = () => {
        dTab();
        dPanel();
        dCmd();
      };
    };

    const registerThirdPartyCal = (api: DangoFbtPluginApi) => {
      extDispose = api.registerDevicesWorkspaceTab({
        id: `${extId}.calibration`,
        pluginId: extId,
        value: "calibration",
        label: "Third-Party Cal",
        order: 90,
        visible: () => extVisible(),
        render: render("thirdparty-cal"),
      });
    };

    const runtime: HostExtensionsRuntime = {
      list: () => Array.from(installed.values()),
      activate: async (api) => {
        hostApi = api as DangoFbtPluginApi;
        if (installed.has(officialId)) {
          registerOfficial(hostApi);
          return [{ id: officialId, ok: true }];
        }
        return [];
      },
      install: async (source) => {
        const code = source instanceof Uint8Array ? source[0] : -1;
        if (!hostApi) throw new Error("not activated");
        if (code === 1) {
          try {
            registerThirdPartyCal(hostApi);
            installed.set(extId, { id: extId, version: "1.0.0", build: 1, api: "2.0", state: "running" });
            return { id: extId, ok: true };
          } catch (error) {
            return { id: extId, ok: false, error };
          }
        }
        throw new Error(`unexpected code ${code}`);
      },
      uninstall: async (id) => {
        if (id === officialId) {
          officialDispose?.();
          officialDispose = null;
          installed.delete(id);
        } else if (id === extId) {
          extDispose?.();
          extDispose = null;
          installed.delete(id);
        }
      },
    };

    try {
      setExtensionsRuntimeForTest(runtime);
      await activateHostExtensions(store);

      const officialTab = findVisibleDevicesWorkspaceTab("calibration");
      expect(officialTab?.pluginId).toBe(officialId);
      expect(donglePluginPanels().some((p) => p.id === `${officialId}.channel`)).toBe(true);
      expect(quickCommandPluginEntries().some((c) => c.id === `${officialId}.open-cal`)).toBe(true);

      // Cross-owner conflict throws without disturbing the active official extension.
      await expect(installHostExtension(new Uint8Array([1]))).rejects.toThrow(/already owned/);
      expect(findVisibleDevicesWorkspaceTab("calibration")?.pluginId).toBe(officialId);
      expect(donglePluginPanels().some((p) => p.id === `${officialId}.channel`)).toBe(true);

      // After uninstalling official, third-party can claim "calibration" cleanly.
      await uninstallHostExtension(officialId);
      expect(findVisibleDevicesWorkspaceTab("calibration")).toBeUndefined();
      const res = await installHostExtension(new Uint8Array([1]));
      expect(res).toEqual({ id: extId, ok: true });
      expect(findVisibleDevicesWorkspaceTab("calibration")?.pluginId).toBe(extId);

      extVisible.set(false);
      expect(findVisibleDevicesWorkspaceTab("calibration")).toBeUndefined();
      extVisible.set(true);
      expect(findVisibleDevicesWorkspaceTab("calibration")?.pluginId).toBe(extId);

      await uninstallHostExtension(extId);
      expect(findVisibleDevicesWorkspaceTab("calibration")).toBeUndefined();
    } finally {
      unregisterPluginByOwner(extId);
      unregisterPluginByOwner(officialId);
      setExtensionsRuntimeForTest(null);
      store.dispose();
    }
  });

  test("DevicesWorkspacePage renders external calibration replacement cleanly and falls back to overview when hidden or uninstalled", async () => {
    const app = await open("./plugins.test.tsx", {
      width: 1120,
      height: 900,
      platform: "linux",
      host: { params: { round2Fixture: true, round2Mode: "external-cal-replace" } },
    });

    await app.waitFor("id:r2-official-cal-body");
    expect(app.shows("id:r2-official-cal-tab")).toBe(true);

    // Official RF overview panel renders cleanly.
    await app.host.send("setActiveTab", "overview");
    await app.waitFor("id:r2-official-rf-body");
    await app.host.send("setActiveTab", "calibration");
    await app.waitFor("id:r2-official-cal-body");

    // Uninstalling official removes its calibration tab & RF panel and falls back to overview;
    // installing third-party makes its calibration tab selectable.
    await app.host.send("uninstallOfficial");
    await app.waitUntil(() => app.texts("id:r2-active-tab")[0] === "overview");
    expect(app.shows("id:r2-official-rf-body")).toBe(false);

    await app.host.send("installThirdParty");
    await app.waitFor("id:r2-ext-cal-tab");
    await app.host.send("setActiveTab", "calibration");
    await app.waitFor("id:r2-ext-cal-body");

    // Hiding or uninstalling the replacement tab reconciles back to overview cleanly.
    await app.host.send("setExternalVisible", false);
    await app.waitUntil(() => app.texts("id:r2-active-tab")[0] === "overview");
    await app.host.send("setExternalVisible", true);
    await app.host.send("setActiveTab", "calibration");
    await app.waitFor("id:r2-ext-cal-body");
    await app.host.send("uninstallExternal");
    await app.waitUntil(() => app.texts("id:r2-active-tab")[0] === "overview");
    expect(app.shows("id:r2-ext-cal-tab")).toBe(false);
  });

  test("failed uninstall leaving external dev.dangovr.slimenrf in state:failed clears orphaned slots and records failed status", async () => {
    const store = mockStore();
    const officialId = "dev.dangovr.slimenrf";
    const installed = new Map<string, ExtensionInfo>([
      [officialId, { id: officialId, version: "2.0.0", build: 2, api: "2.0", state: "running" }],
    ]);
    let extDispose: (() => void) | null = null;

    const runtime: HostExtensionsRuntime = {
      list: () => Array.from(installed.values()),
      activate: async (api) => {
        const hostApi = api as DangoFbtPluginApi;
        const dTab = hostApi.registerDevicesWorkspaceTab({
          id: `${officialId}.calibration`,
          pluginId: officialId,
          value: "calibration",
          label: "External Cal",
          render: () => <Text>ext-cal</Text>,
        });
        const dPanel = hostApi.registerDonglePanel({
          id: `${officialId}.channel`,
          pluginId: officialId,
          title: "External RF",
          placement: "both",
          render: () => <Text>ext-rf</Text>,
        });
        extDispose = () => {
          dTab();
          dPanel();
        };
        return [{ id: officialId, ok: true }];
      },
      install: async () => ({ id: "unused", ok: false }),
      uninstall: async (id) => {
        if (id === officialId) {
          extDispose?.();
          extDispose = null;
          installed.set(id, { id, version: "2.0.0", build: 2, api: "2.0", state: "failed" });
          throw new Error("EBUSY: directory locked");
        }
      },
    };

    try {
      setExtensionsRuntimeForTest(runtime);
      await activateHostExtensions(store);
      expect(devicesWorkspacePluginTabs().find((t) => t.id === `${officialId}.calibration`)?.label).toBe("External Cal");

      await expect(uninstallHostExtension(officialId)).rejects.toThrow("EBUSY: directory locked");

      // Failed uninstall status stays visible AND zero orphaned slots remain.
      expect(nshExtensionActivations().find((entry) => entry.id === officialId)).toEqual({
        id: officialId,
        ok: false,
        error: "EBUSY: directory locked",
      });
      expect(devicesWorkspacePluginTabs().some((t) => t.pluginId === officialId)).toBe(false);
      expect(donglePluginPanels().some((p) => p.pluginId === officialId)).toBe(false);
    } finally {
      unregisterPluginByOwner(officialId);
      setExtensionsRuntimeForTest(null);
      store.dispose();
    }
  });

  test("stale async external activation resolving or rejecting after store swap never erases the next store's registrations", async () => {
    const extId = "dev.dangovr.slimenrf.async-epoch";
    for (const outcome of ["resolve", "reject"] as const) {
      const { bridge: bridgeA } = createStubDeviceBridge();
      const { bridge: bridgeB } = createStubDeviceBridge();
      const storeA = createEngineStore({
        onOverview: () => () => {},
        onUiState: (l) => { l({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false }); return () => {}; },
        dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
        format: (_l, key) => key,
        formatRich: (_l, key) => [{ kind: "Text", text: key }],
        deviceMgmt: bridgeA,
      });
      const storeB = createEngineStore({
        onOverview: () => () => {},
        onUiState: (l) => { l({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false }); return () => {}; },
        dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
        format: (_l, key) => key,
        formatRich: (_l, key) => [{ kind: "Text", text: key }],
        deviceMgmt: bridgeB,
      });

      let settleStoreA: ((mode: "resolve" | "reject") => void) | null = null;
      let runCount = 0;
      let storeBApi: SdkPluginApi | null = null;
      const storeBEvents: string[] = [];

      try {
        setExtensionsRuntimeForTest({
          list: () => [{ id: extId, version: "1.0.0", build: 1, api: "2.0", state: "running" }],
          activate: async (rawApi) => {
            const api = rawApi as DangoFbtPluginApi;
            runCount += 1;
            if (runCount === 1) {
              await new Promise<void>((resolve, reject) => {
                settleStoreA = (mode) => (mode === "resolve" ? resolve() : reject(new Error("store-a-failed")));
              });
              // Stale Store A late registration/unregistration must be ignored after Store B took over!
              api.registerDonglePanel({
                id: `${extId}.stale-panel`,
                pluginId: extId,
                title: "Stale Store A Late Panel",
                render: () => <Text>stale-A</Text>,
              });
              api.unregister(`${extId}.panel`);
              return [{ id: extId, ok: true }];
            }
            storeBApi = api;
            api.registerDevicesWorkspaceTab({
              id: `${extId}.tab`,
              pluginId: extId,
              value: "calibration",
              label: "Store B Cal",
              render: () => <Text>B</Text>,
            });
            api.registerDonglePanel({
              id: `${extId}.panel`,
              pluginId: extId,
              title: "Store B Panel",
              render: () => <Text>B</Text>,
            });
            api.i18n.registerCatalog(extId, { en: { "epoch.msg": "store-b-ok" } });
            api.devices.onSnapshot(extId, () => {});
            registerPluginCleanup(extId, () => storeBEvents.push("store-b-cleanup"));
            return [{ id: extId, ok: true }];
          },
          install: async () => ({ id: "unused", ok: false }),
          uninstall: async () => {},
        });

        const promiseA = activateHostExtensions(storeA);
        await Promise.resolve();
        await Promise.resolve();
        expect(settleStoreA).not.toBeNull();

        releaseHostExtensionsForStore(storeA);
        await activateHostExtensions(storeB);
        expect(devicesWorkspacePluginTabs().find((t) => t.id === `${extId}.tab`)?.label).toBe("Store B Cal");
        expect(donglePluginPanels().find((p) => p.id === `${extId}.panel`)?.title).toBe("Store B Panel");
        expect(storeBApi!.i18n.t("epoch.msg")).toBe("store-b-ok");
        expect(getPluginActivationScope(extId)?.cleanupCount).toBeGreaterThanOrEqual(2);

        // Now settle Store A's stale async activation.
        settleStoreA!(outcome);
        await promiseA;
        await Promise.resolve();

        // Store B's slots, i18n catalog, and cleanups must remain 100% intact.
        expect(donglePluginPanels().some((p) => p.id === `${extId}.stale-panel`)).toBe(false);
        expect(devicesWorkspacePluginTabs().find((t) => t.id === `${extId}.tab`)?.label).toBe("Store B Cal");
        expect(donglePluginPanels().find((p) => p.id === `${extId}.panel`)?.title).toBe("Store B Panel");
        expect(storeBApi!.i18n.t("epoch.msg")).toBe("store-b-ok");
        expect(storeBEvents).toEqual([]);
        expect(getPluginActivationScope(extId)?.cleanupCount).toBeGreaterThanOrEqual(2);
      } finally {
        unregisterPluginByOwner(extId);
        releaseHostExtensionsForStore(storeB);
        setExtensionsRuntimeForTest(null);
        storeA.dispose();
        storeB.dispose();
      }
    }
  });

  test("activating a second store replaces host context cleanly and releasing the old store does not tear down the active store", async () => {
    const extId = "dev.dangovr.slimenrf.store-switch";
    const storeA = mockStore();
    const storeB = { ...mockStore(), locale: () => "ja" };
    let capturedApi: DangoFbtPluginApi | null = null;

    try {
      setExtensionsRuntimeForTest({
        list: () => [{ id: extId, version: "1.0.0", build: 1, api: "2.0", state: "running" }],
        activate: async (rawApi) => {
          if (!capturedApi) {
            capturedApi = rawApi as DangoFbtPluginApi;
            capturedApi.registerDevicesWorkspaceTab({
              id: `${extId}.tab`,
              pluginId: extId,
              value: "calibration",
              label: () => `Store ${capturedApi!.store.locale()} Cal`,
              render: () => <Text>{capturedApi!.store.locale()}</Text>,
            });
          }
          return [{ id: extId, ok: true }];
        },
        install: async () => ({ id: "unused", ok: false }),
        uninstall: async () => {},
      });

      await activateHostExtensions(storeA);
      expect(capturedApi!.store.locale()).toBe("en");

      // Activating Store B cleanly switches the live host context to Store B.
      await activateHostExtensions(storeB);
      expect(capturedApi!.store.locale()).toBe("ja");

      // Releasing Store A afterwards must NOT tear down Store B.
      releaseHostExtensionsForStore(storeA);
      expect(capturedApi!.store.locale()).toBe("ja");

      // Releasing Store B clears the active host context cleanly.
      releaseHostExtensionsForStore(storeB);
      expect(capturedApi!.store.locale()).toBe("");
    } finally {
      unregisterPluginByOwner(extId);
      setExtensionsRuntimeForTest(null);
      storeA.dispose();
      storeB.dispose();
    }
  });

  test("DevicesWorkspacePage preserves activeTab and pendingCalibrationTarget while host extensions are still activating", async () => {
    const app = await open("./plugins.test.tsx", {
      width: 1120,
      height: 900,
      platform: "linux",
      host: { params: { round2Fixture: true, round2Mode: "startup-pending-cal-target" } },
    });

    await app.waitFor("id:r2-ready");
    expect(app.texts("id:r2-ready")).toEqual(["false"]);
    expect(app.texts("id:r2-active-tab")).toEqual(["calibration"]);
    expect(app.texts("id:r2-pending-target")).toEqual([samplePaired.persistentId]);

    // Give microtask reconciliation a chance to run while extensions are still loading.
    await new Promise((resolve) => setTimeout(resolve, 60));
    expect(app.texts("id:r2-active-tab")).toEqual(["calibration"]);
    expect(app.texts("id:r2-pending-target")).toEqual([samplePaired.persistentId]);

    // Once activation settles, built-in calibration tab renders with the preserved target.
    await app.host.send("resolveExtensions");
    await app.waitUntil(() => app.texts("id:r2-ready")[0] === "true");
    await app.waitFor("id:r2-cal-received-target");
    expect(app.texts("id:r2-cal-received-target")).toEqual([`target:${samplePaired.persistentId}`]);
    expect(app.texts("id:r2-active-tab")).toEqual(["calibration"]);
  });

  test("DevicesWorkspacePage reconciles an unknown tab to overview once host extensions finish activating", async () => {
    const app = await open("./plugins.test.tsx", {
      width: 1120,
      height: 900,
      platform: "linux",
      host: { params: { round2Fixture: true, round2Mode: "startup-pending-cal-target", initialTab: "nonexistent-tab" } },
    });

    await app.waitFor("id:r2-ready");
    expect(app.texts("id:r2-ready")).toEqual(["false"]);
    expect(app.texts("id:r2-active-tab")).toEqual(["nonexistent-tab"]);

    await app.host.send("resolveExtensions");
    await app.waitUntil(() => app.texts("id:r2-ready")[0] === "true");
    await app.waitUntil(() => app.texts("id:r2-active-tab")[0] === "overview");
  });

  test("DevicesWorkspacePage keeps host background calibration polling running when the SlimeNRF calibration tab throws and pauses again after retry recovers", async () => {
    const app = await open("./plugins.test.tsx", {
      width: 1120,
      height: 900,
      platform: "linux",
      clock: {},
      host: { params: { round2Fixture: true, round2Mode: "cal-polling-errored" } },
    });

    await app.waitFor("id:devices-plugin-tab-error-calibration");
    await app.clock!.runFor(1200);
    const countWhileErrored = Number(app.texts("id:cal-poll-count")[0] ?? "0");
    expect(countWhileErrored).toBeGreaterThanOrEqual(2);

    // Recover tab render and press Retry -> SlimeNRF calibration tab mounts healthy and host background polling stops.
    await app.host.send("setCalThrows", false);
    await app.press("Retry");
    await app.waitFor("id:r2-slimenrf-cal-ok");
    const countAfterRecover = Number(app.texts("id:cal-poll-count")[0] ?? "0");
    await app.clock!.runFor(1200);
    expect(Number(app.texts("id:cal-poll-count")[0] ?? "0")).toBe(countAfterRecover);
  });

  test("host.devices.busy tracks in-flight actions and calibration.poll skips onCalibrationPoseSnapshot for stale unaccepted responses", async () => {
    let resolveInspect: ((snap: DeviceManagementSnapshot) => void) | null = null;
    const pollResolvers: Array<(snap: CalibrationSessionSnapshot) => void> = [];
    const { bridge } = createStubDeviceBridge({
      inspect: () => new Promise<DeviceManagementSnapshot>((resolve) => {
        resolveInspect = resolve;
      }),
      pollCalibration: () => new Promise<CalibrationSessionSnapshot>((resolve) => {
        pollResolvers.push(resolve);
      }),
    });
    const store = createEngineStore({
      onOverview: () => () => {},
      onUiState: (l) => { l({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false }); return () => {}; },
      dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
      format: (_l, key) => key,
      formatRich: (_l, key) => [{ kind: "Text", text: key }],
      deviceMgmt: bridge,
    });
    const poseSnapshots: CalibrationSessionSnapshot[] = [];
    const devices = createPluginHostDevices(store, {
      onCalibrationPoseSnapshot: (snap) => poseSnapshots.push(snap),
    });

    try {
      expect(devices.busy()).toBe(false);
      const inspectPromise = devices.inspect();
      expect(devices.busy()).toBe(true);
      resolveInspect!(sampleSnapshot);
      await inspectPromise;
      expect(devices.busy()).toBe(false);

      const started = await devices.calibration.start(sampleWirelessTarget, "accel18Pose");
      expect(poseSnapshots).toHaveLength(1);

      // Fire two overlapping polls; resolve the newer one FIRST, then the older stale one SECOND.
      const poll1 = devices.calibration.poll(started.sessionId);
      const poll2 = devices.calibration.poll(started.sessionId);
      expect(pollResolvers).toHaveLength(2);

      pollResolvers[1]!({
        sessionId: started.sessionId,
        target: sampleWirelessTarget,
        kind: "accel18Pose",
        stage: { running: { phase: 9, detail: 2 } },
        observing: true,
        evidence: { writeReceipt: true, trackerAccepted: true, applied: false, storageWarning: false, details: [] },
      });
      await poll2;
      expect(poseSnapshots).toHaveLength(2);
      expect(poseSnapshots[1]?.stage).toEqual({ running: { phase: 9, detail: 2 } });

      // Stale poll #1 resolves late -> controller rejects it as older revision -> onCalibrationPoseSnapshot must NOT fire.
      pollResolvers[0]!({
        sessionId: started.sessionId,
        target: sampleWirelessTarget,
        kind: "accel18Pose",
        stage: { running: { phase: 3, detail: 1 } },
        observing: true,
        evidence: { writeReceipt: true, trackerAccepted: true, applied: false, storageWarning: false, details: [] },
      });
      await poll1;
      expect(poseSnapshots).toHaveLength(2);
    } finally {
      store.dispose();
    }
  });

  test("host.devices.trackerKey returns null for disconnected, timed-out, and errored trackers and keys for active/occluded/busy trackers", async () => {
    const mkTracker = (slot: number, byte: number, status: TrackerSummary["status"]): TrackerSummary => ({
      ...sampleLiveTracker,
      key: { slot, generation: 1 },
      identity: { kind: "Persistent", hardwareId: { kind: "HidRadio", wirelessAddr: [0, 17, 34, 51, 68, byte] } },
      status,
    });
    const trackers: TrackerSummary[] = [
      mkTracker(1, 0x01, { kind: "Disconnected" }),
      mkTracker(2, 0x02, { kind: "Active", status: "TimedOut" }),
      mkTracker(3, 0x03, { kind: "Error" }),
      mkTracker(4, 0x04, { kind: "Active", status: "Ok" }),
      mkTracker(5, 0x05, { kind: "Occluded" }),
      mkTracker(6, 0x06, { kind: "Busy" }),
    ];
    const store = createEngineStore({
      onOverview: (l) => {
        l({ initial: true, profileEpoch: 1, updatedTrackers: trackers, removedTrackers: [], dongles: [] });
        return () => {};
      },
      onUiState: (l) => { l({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false }); return () => {}; },
      dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
      format: (_l, key) => key,
      formatRich: (_l, key) => [{ kind: "Text", text: key }],
    });

    try {
      const devices = createPluginHostDevices(store);
      expect(devices.trackerKey("hid:001122334401")).toBeNull();
      expect(devices.trackerKey("hid:001122334402")).toBeNull();
      expect(devices.trackerKey("hid:001122334403")).toBeNull();
      expect(devices.trackerKey("hid:001122334404")).toBe("4:1");
      expect(devices.trackerKey("hid:001122334405")).toBe("5:1");
      expect(devices.trackerKey("hid:001122334406")).toBe("6:1");
    } finally {
      store.dispose();
    }

    const app = await open("./plugins.test.tsx", {
      width: 800,
      height: 600,
      platform: "linux",
      host: { params: { round2Fixture: true, round2Mode: "app-tracker-key" } },
    });
    await app.waitUntil(() => app.texts("id:r2-app-tracker-keys")[0] !== "pending");
    expect(JSON.parse(app.texts("id:r2-app-tracker-keys")[0]!)).toEqual([
      null,
      null,
      null,
      "4:1",
      "5:1",
      "6:1",
    ]);
  });

  test("external extensions surviving store replacement delegate live store/devices/i18n/devtools to Store B and block stale Store A async registrations", async () => {
    const extId = "com.test.live-delegate";
    const snapshotA: DeviceManagementSnapshot = {
      receivers: [{ ...sampleReceiver, serial: "RX-STORE-A", dongleId: "rx-a" }],
      trackers: [],
      untrackedDevices: [],
    };
    const snapshotB: DeviceManagementSnapshot = {
      receivers: [{ ...sampleReceiver, serial: "RX-STORE-B", dongleId: "rx-b" }],
      trackers: [],
      untrackedDevices: [],
    };
    const { bridge: bridgeA } = createStubDeviceBridge({
      inspect: async () => snapshotA,
      onSnapshot: (listener) => {
        listener(snapshotA);
        return () => {};
      },
    });
    const { bridge: bridgeB } = createStubDeviceBridge({
      inspect: async () => snapshotB,
      onSnapshot: (listener) => {
        listener(snapshotB);
        return () => {};
      },
    });
    const { bridge: devToolsBridgeA } = createStubDevToolsBridge();
    const { bridge: devToolsBridgeB } = createStubDevToolsBridge();
    const storeA = createEngineStore({
      onOverview: () => () => {},
      onUiState: (l) => { l({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false }); return () => {}; },
      dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
      format: (_l, key) => `A:${key}`,
      formatRich: (_l, key) => [{ kind: "Text", text: `A:${key}` }],
      deviceMgmt: bridgeA,
      devTools: devToolsBridgeA,
    });
    const storeB = createEngineStore({
      onOverview: () => () => {},
      onUiState: (l) => { l({ bvhRecording: false, themeId: "hanami", locale: "ja", fastMode: false }); return () => {}; },
      dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
      format: (_l, key) => `B:${key}`,
      formatRich: (_l, key) => [{ kind: "Text", text: `B:${key}` }],
      deviceMgmt: bridgeB,
      devTools: devToolsBridgeB,
    });

    const installed = new Map<string, ExtensionInfo>([
      [extId, { id: extId, version: "1.0.0", build: 1, api: "2.0", state: "running" }],
    ]);
    let capturedHostFromA: DangoFbtPluginApi | null = null;
    let activateCalls = 0;
    const seenSnapshotSerials: Array<string | undefined> = [];
    const extCleanups: string[] = [];

    const runtime: HostExtensionsRuntime = {
      list: () => Array.from(installed.values()),
      activate: async (api) => {
        activateCalls += 1;
        // Real NSH only activates external extensions once; Store B's activate call
        // leaves the running extension holding the `host` handed to it under Store A.
        if (activateCalls === 1) {
          capturedHostFromA = api as DangoFbtPluginApi;
          capturedHostFromA.registerDonglePanel({
            id: `${extId}.live-panel`,
            pluginId: extId,
            title: "Live External Panel",
            render: () => <Text>live</Text>,
          });
          capturedHostFromA.i18n.registerCatalog(extId, {
            en: { "ext.greeting": "Hello EN" },
            ja: { "ext.greeting": "こんにちは JA" },
          });
          capturedHostFromA.devices.onSnapshot(extId, (snap) => {
            seenSnapshotSerials.push(snap?.receivers[0]?.serial);
          });
          registerPluginCleanup(extId, () => extCleanups.push("manual-cleanup"));
        }
        return [{ id: extId, ok: true }];
      },
      install: async () => ({ id: "unused", ok: false }),
      uninstall: async () => {},
    };

    try {
      setExtensionsRuntimeForTest(runtime);
      await activateHostExtensions(storeA, { developerMode: () => false });
      expect(capturedHostFromA).not.toBeNull();
      const capturedStore = capturedHostFromA!.store;
      const capturedDevices = capturedHostFromA!.devices;
      const capturedI18n = capturedHostFromA!.i18n;
      const capturedDevTools = capturedHostFromA!.devtools;

      expect(capturedStore.locale()).toBe("en");
      expect(capturedStore.themeId()).toBe("dango-dark");
      expect(capturedDevices.snapshot()?.receivers[0]?.serial).toBe("RX-STORE-A");
      expect(capturedI18n.t("host-only-key")).toBe("A:host-only-key");
      expect(capturedI18n.t("ext.greeting")).toBe("Hello EN");
      expect(capturedDevTools?.developerMode()).toBe(false);
      expect(seenSnapshotSerials).toEqual(["RX-STORE-A"]);

      // Switch to Store B while the external extension remains active from Store A.
      await activateHostExtensions(storeB, { developerMode: () => true });

      // Existing external panel and i18n catalog survive live store rebind, and ALL host
      // facades (including previously captured sub-objects) read live Store B state.
      expect(donglePluginPanels().some((p) => p.id === `${extId}.live-panel`)).toBe(true);
      expect(capturedHostFromA!.store.locale()).toBe("ja");
      expect(capturedStore.locale()).toBe("ja");
      expect(capturedStore.themeId()).toBe("hanami");
      expect(capturedHostFromA!.devices.snapshot()?.receivers[0]?.serial).toBe("RX-STORE-B");
      expect(capturedDevices.snapshot()?.receivers[0]?.serial).toBe("RX-STORE-B");
      expect(capturedHostFromA!.i18n.t("host-only-key")).toBe("B:host-only-key");
      expect(capturedI18n.t("host-only-key")).toBe("B:host-only-key");
      expect(capturedI18n.t("ext.greeting")).toBe("こんにちは JA");
      expect(capturedDevTools?.developerMode()).toBe(true);
      expect(seenSnapshotSerials).toEqual(["RX-STORE-A", "RX-STORE-B"]);

      // Stale late async registration/unregistration via Store A's superseded epoch facade is ignored!
      capturedHostFromA!.registerDonglePanel({
        id: `${extId}.stale-panel`,
        pluginId: extId,
        title: "Stale Panel From Store A",
        render: () => <Text>stale</Text>,
      });
      capturedHostFromA!.registerDevicesWorkspaceTab({
        id: `${extId}.stale-tab`,
        pluginId: extId,
        value: "stale-tab",
        label: "Stale Tab",
        render: () => <Text>stale</Text>,
      });
      capturedHostFromA!.i18n.registerCatalog(extId, {
        ja: { "ext.greeting": "STALE OVERWRITE" },
      });
      capturedHostFromA!.unregister(`${extId}.live-panel`);

      expect(donglePluginPanels().some((p) => p.id === `${extId}.stale-panel`)).toBe(false);
      expect(devicesWorkspacePluginTabs().some((t) => t.id === `${extId}.stale-tab`)).toBe(false);
      expect(donglePluginPanels().some((p) => p.id === `${extId}.live-panel`)).toBe(true);
      expect(capturedI18n.t("ext.greeting")).toBe("こんにちは JA");

      // Explicit test runtime reset cleans all external-hosted slots, catalogs, and cleanups.
      setExtensionsRuntimeForTest(null);
      expect(donglePluginPanels().some((p) => p.pluginId === extId)).toBe(false);
      expect(capturedI18n.t("ext.greeting")).toBe("ext.greeting");
    } finally {
      unregisterPluginByOwner(extId);
      releaseHostExtensionsForStore(storeB);
      setExtensionsRuntimeForTest(null);
      storeA.dispose();
      storeB.dispose();
    }
  });

  test("pending uninstallHostExtension and installHostExtension from Store A reject as stale after store switch without touching Store B's registry", async () => {
    const extId = "dev.dangovr.slimenrf.lifecycle-epoch";

    for (const op of ["uninstall-resolve", "uninstall-reject", "install-resolve", "install-reject"] as const) {
      const storeA = mockStore();
      const storeB = { ...mockStore(), locale: () => "ja" };
      const installed = new Map<string, ExtensionInfo>([
        [extId, { id: extId, version: "1.0.0", build: 1, api: "2.0", state: "running" }],
      ]);
      let settlePendingOp: ((mode: "resolve" | "reject") => void) | null = null;
      let activateCount = 0;

      const runtime: HostExtensionsRuntime = {
        list: () => Array.from(installed.values()),
        activate: async (rawApi) => {
          const api = rawApi as DangoFbtPluginApi;
          activateCount += 1;
          const tag = activateCount === 1 ? "StoreA" : "StoreB";
          api.registerDevicesWorkspaceTab({
            id: `${extId}.calibration`,
            pluginId: extId,
            value: "calibration",
            label: `${tag} Cal`,
            render: () => <Text>{tag}</Text>,
          });
          api.registerDonglePanel({
            id: `${extId}.channel`,
            pluginId: extId,
            title: `${tag} RF`,
            render: () => <Text>{tag}</Text>,
          });
          return [{ id: extId, ok: true }];
        },
        install: async () => {
          await new Promise<void>((resolve, reject) => {
            settlePendingOp = (mode) => (mode === "resolve" ? resolve() : reject(new Error("install-io-fail")));
          });
          return { id: extId, ok: true };
        },
        uninstall: async () => {
          await new Promise<void>((resolve, reject) => {
            settlePendingOp = (mode) => (mode === "resolve" ? resolve() : reject(new Error("uninstall-io-fail")));
          });
        },
      };

      try {
        setExtensionsRuntimeForTest(runtime);
        await activateHostExtensions(storeA);
        expect(devicesWorkspacePluginTabs().find((t) => t.id === `${extId}.calibration`)?.label).toBe("StoreA Cal");

        const pendingPromise = op.startsWith("uninstall")
          ? uninstallHostExtension(extId)
          : installHostExtension(new Uint8Array([1]));
        // Allow queued lifecycle task to enter runtime.install / runtime.uninstall.
        await Promise.resolve();
        await Promise.resolve();
        await Promise.resolve();
        expect(settlePendingOp).not.toBeNull();
        expect(hostExtensionsReady()).toBe(false);

        // Switch from Store A to Store B while Store A's lifecycle op is still pending.
        await activateHostExtensions(storeB);
        expect(hostExtensionsReady()).toBe(true);
        expect(devicesWorkspacePluginTabs().find((t) => t.id === `${extId}.calibration`)?.label).toBe("StoreB Cal");
        expect(donglePluginPanels().find((p) => p.id === `${extId}.channel`)?.title).toBe("StoreB RF");

        // Now settle Store A's pending NSH promise.
        settlePendingOp!(op.endsWith("reject") ? "reject" : "resolve");
        await expect(pendingPromise).rejects.toThrow("Host extension runtime was replaced during lifecycle operation.");

        // Store B's slots and readiness must remain 100% intact.
        expect(hostExtensionsReady()).toBe(true);
        expect(devicesWorkspacePluginTabs().find((t) => t.id === `${extId}.calibration`)?.label).toBe("StoreB Cal");
        expect(donglePluginPanels().find((p) => p.id === `${extId}.channel`)?.title).toBe("StoreB RF");
      } finally {
        unregisterPluginByOwner(extId);
        releaseHostExtensionsForStore(storeB);
        setExtensionsRuntimeForTest(null);
        storeA.dispose();
        storeB.dispose();
      }
    }
  });

  test("DevicesWorkspacePage does not redirect calibration tab to overview during async hot replacement gap", async () => {
    const app = await open("./plugins.test.tsx", {
      width: 1120,
      height: 900,
      platform: "linux",
      host: { params: { round2Fixture: true, round2Mode: "hot-replace-calibration" } },
    });

    await app.waitFor("id:r2-hot-cal-body");
    expect(app.texts("id:r2-hot-cal-body")).toEqual(["cal-v1"]);
    expect(app.texts("id:r2-ready")).toEqual(["true"]);
    expect(app.texts("id:r2-active-tab")).toEqual(["calibration"]);
    expect(app.texts("id:r2-pending-target")).toEqual([samplePaired.persistentId]);

    // Begin async hot-install: old disposer removes calibration tab immediately before replacement activates.
    await app.host.send("startHotReplace");
    await app.waitUntil(() => app.texts("id:r2-ready")[0] === "false");

    // Let microtasks and timers run during the tab-removal gap: onTabChange("overview") must NOT fire!
    await new Promise((resolve) => setTimeout(resolve, 60));
    expect(app.texts("id:r2-ready")).toEqual(["false"]);
    expect(app.texts("id:r2-active-tab")).toEqual(["calibration"]);
    expect(app.texts("id:r2-pending-target")).toEqual([samplePaired.persistentId]);
    expect(app.texts("id:r2-tab-changes")).toEqual(["none"]);

    // Complete replacement: readiness returns to true, calibration stays active, target is preserved!
    await app.host.send("finishHotReplace");
    await app.waitUntil(() => app.texts("id:r2-ready")[0] === "true");
    await app.waitFor("id:r2-hot-cal-body");
    expect(app.texts("id:r2-hot-cal-body")).toEqual([`cal-v2:${samplePaired.persistentId}`]);
    expect(app.texts("id:r2-active-tab")).toEqual(["calibration"]);
    expect(app.texts("id:r2-tab-changes")).toEqual(["none"]);
  });

  test("DongleDetailPage renders selfTitled SlimeNRF channel heading once and updates both channel and reactive panel titles on locale switch", async () => {
    const app = await open("./plugins.test.tsx", {
      width: 1120,
      height: 900,
      platform: "linux",
      host: { params: { round2Fixture: true, round2Mode: "dongle-channel-self-titled" } },
    });

    await app.waitFor("id:devices-channel-panel");
    await app.waitFor("id:r2-reactive-panel-body");

    const enHeading = NativeI18n.format("en", "devices-channel-manage");
    const zhHeading = NativeI18n.format("zh-Hans", "devices-channel-manage");
    expect(enHeading).not.toBe(zhHeading);

    // Channel heading appears ONCE (not duplicated by an outer CardTitle).
    expect(app.texts().filter((text) => text === enHeading)).toHaveLength(1);
    expect(app.texts()).toContain("Dynamic Panel Title");

    // Switch locale to zh-Hans: both the self-titled channel heading and the reactive titled panel update cleanly.
    await app.host.send("setLocale", "zh-Hans");
    await app.waitUntil(() => app.texts("id:r2-locale")[0] === "zh-Hans");
    expect(app.texts().filter((text) => text === zhHeading)).toHaveLength(1);
    expect(app.texts().filter((text) => text === enHeading)).toHaveLength(0);
    expect(app.texts()).toContain("动态面板标题");
    expect(app.texts()).not.toContain("Dynamic Panel Title");
  });

  test("OFFICIAL_EXTENSION_IDS and explicit-uninstall storage helpers persist, ignore non-official IDs, clear on install, and fail closed on corrupt/unreadable storage", async () => {
    expect(OFFICIAL_EXTENSION_IDS).toEqual([
      "dev.dangovr.slimenrf",
      "dev.dangovr.slimenrf.devtools",
    ]);

    const backing = new Map<string, string>();
    let setCalls = 0;
    const storage: StorageLike = {
      getItem: async (key) => backing.get(key) ?? null,
      setItem: async (key, value) => {
        setCalls += 1;
        backing.set(key, value);
      },
      removeItem: async (key) => { backing.delete(key); },
    };

    expect(await readUninstalledOfficialExtensionsResult(storage)).toEqual({ ok: true, value: [] });
    expect(await readPreinstalledExtensionBuildsResult(storage)).toEqual({ ok: true, value: {} });
    expect(await getUninstalledOfficialExtensions(storage)).toEqual([]);

    // Non-official IDs are ignored.
    expect(await markOfficialExtensionUninstalled("com.thirdparty.foo", storage)).toEqual({ ok: true });
    expect(await getUninstalledOfficialExtensions(storage)).toEqual([]);

    // Official IDs are recorded once and sorted cleanly.
    expect(await markOfficialExtensionUninstalled("dev.dangovr.slimenrf.devtools", storage)).toEqual({ ok: true });
    expect(await markOfficialExtensionUninstalled("dev.dangovr.slimenrf", storage)).toEqual({ ok: true });
    expect(await markOfficialExtensionUninstalled("dev.dangovr.slimenrf", storage)).toEqual({ ok: true });
    expect(await getUninstalledOfficialExtensions(storage)).toEqual([
      "dev.dangovr.slimenrf",
      "dev.dangovr.slimenrf.devtools",
    ]);

    // Clearing removes only the requested ID.
    expect(await clearOfficialExtensionUninstalled("dev.dangovr.slimenrf", storage)).toEqual({ ok: true });
    expect(await getUninstalledOfficialExtensions(storage)).toEqual([
      "dev.dangovr.slimenrf.devtools",
    ]);

    // Corrupt JSON fails closed and refuses to overwrite corrupt storage on mark/clear.
    backing.set(UNINSTALLED_OFFICIAL_EXTENSIONS_STORAGE_KEY, "{not-valid-json");
    const corruptRead = await readUninstalledOfficialExtensionsResult(storage);
    expect(corruptRead.ok).toBe(false);
    expect(await getUninstalledOfficialExtensions(storage)).toBeNull();
    const setsBeforeCorruptWrite = setCalls;
    const corruptMark = await markOfficialExtensionUninstalled("dev.dangovr.slimenrf", storage);
    expect(corruptMark.ok).toBe(false);
    const corruptClear = await clearOfficialExtensionUninstalled("dev.dangovr.slimenrf", storage);
    expect(corruptClear.ok).toBe(false);
    expect(setCalls).toBe(setsBeforeCorruptWrite);
    expect(backing.get(UNINSTALLED_OFFICIAL_EXTENSIONS_STORAGE_KEY)).toBe("{not-valid-json");

    // Non-array JSON also fails closed.
    backing.set(UNINSTALLED_OFFICIAL_EXTENSIONS_STORAGE_KEY, JSON.stringify({ wrong: true }));
    expect((await readUninstalledOfficialExtensionsResult(storage)).ok).toBe(false);
    expect(await getUninstalledOfficialExtensions(storage)).toBeNull();

    // Corrupt preinstalled builds JSON fails closed too.
    backing.set(PREINSTALLED_EXTENSION_BUILDS_STORAGE_KEY, "{not-valid-json");
    expect((await readPreinstalledExtensionBuildsResult(storage)).ok).toBe(false);
    backing.set(PREINSTALLED_EXTENSION_BUILDS_STORAGE_KEY, JSON.stringify([]));
    expect((await readPreinstalledExtensionBuildsResult(storage)).ok).toBe(false);

    // Valid JSON array filters out unexpected entries while preserving official IDs.
    backing.set(
      UNINSTALLED_OFFICIAL_EXTENSIONS_STORAGE_KEY,
      JSON.stringify(["com.bad.id", 42, "dev.dangovr.slimenrf", "dev.dangovr.slimenrf"]),
    );
    expect(await getUninstalledOfficialExtensions(storage)).toEqual(["dev.dangovr.slimenrf"]);

    // Throwing storage reports errors instead of silently succeeding.
    const brokenReadStorage: StorageLike = {
      getItem: async () => { throw new Error("disk error"); },
      setItem: async () => { throw new Error("quota exceeded"); },
    };
    const brokenRead = await readUninstalledOfficialExtensionsResult(brokenReadStorage);
    expect(brokenRead.ok).toBe(false);
    expect(await getUninstalledOfficialExtensions(brokenReadStorage)).toBeNull();
    const brokenMark = await markOfficialExtensionUninstalled("dev.dangovr.slimenrf", brokenReadStorage);
    expect(brokenMark.ok).toBe(false);
    const brokenClear = await clearOfficialExtensionUninstalled("dev.dangovr.slimenrf", brokenReadStorage);
    expect(brokenClear.ok).toBe(false);

    // Readable storage with failing setItem reports write failures clearly.
    const writeFailStorage: StorageLike = {
      getItem: async () => JSON.stringify(["dev.dangovr.slimenrf.devtools"]),
      setItem: async () => { throw new Error("quota exceeded"); },
    };
    const markWriteFail = await markOfficialExtensionUninstalled("dev.dangovr.slimenrf", writeFailStorage);
    expect(markWriteFail).toEqual({ ok: false, error: "quota exceeded" });
    const clearWriteFail = await clearOfficialExtensionUninstalled("dev.dangovr.slimenrf.devtools", writeFailStorage);
    expect(clearWriteFail).toEqual({ ok: false, error: "quota exceeded" });
  });

  test("preinstallBundledExtensions covers fresh install, disabled skip/abort, build upgrades, uninstall respect, loop guard, failure isolation, and manual reinstall recovery", async () => {
    const createMemoryStorage = (): StorageLike & { data: Map<string, string> } => {
      const data = new Map<string, string>();
      return {
        data,
        getItem: async (key) => data.get(key) ?? null,
        setItem: async (key, value) => { data.set(key, value); },
        removeItem: async (key) => { data.delete(key); },
      };
    };

    const makeEntry = (id: string, build: number): BundledExtensionEntry => ({
      id,
      name: id,
      version: `1.0.${build}`,
      build,
      api: "2.0",
      signer: "official-root",
    });

    const store = mockStore();
    const installed = new Map<string, ExtensionInfo>();
    const installedBytesLog: string[] = [];
    let failInstallForId: string | null = null;

    const runtime: HostExtensionsRuntime = {
      list: () => Array.from(installed.values()),
      activate: async () => [],
      install: async (source) => {
        const text = new TextDecoder().decode(source as Uint8Array);
        const [id, buildStr] = text.split("@");
        const build = Number(buildStr);
        installedBytesLog.push(text);
        if (id === failInstallForId) {
          return { id, ok: false, error: new Error(`install boom for ${id}`) };
        }
        installed.set(id!, {
          id: id!,
          version: `1.0.${build}`,
          build,
          api: "2.0",
          state: "running",
        });
        return { id: id!, ok: true };
      },
      uninstall: async (id) => {
        installed.delete(id);
      },
    };

    const encodePkg = (id: string, build: number) => new TextEncoder().encode(`${id}@${build}`);

    try {
      setExtensionsRuntimeForTest(runtime);
      await activateHostExtensions(store);

      // 1. Fresh install of both official bundled extensions; ignores non-official and invalid builds.
      const storage = createMemoryStorage();
      const fresh = await preinstallBundledExtensions(store, {
        listBundledExtensions: async () => [
          makeEntry("dev.dangovr.slimenrf", 2),
          makeEntry("dev.dangovr.slimenrf.devtools", 1),
          makeEntry("com.thirdparty.untrusted", 5),
          { ...makeEntry("dev.dangovr.badbuild", 0), build: 0 },
        ],
        readBundledExtensionBytes: async (id) => encodePkg(id, id.endsWith("devtools") ? 1 : 2),
        listDisabledExtensions: async () => [],
        storage,
      });
      expect(fresh).toEqual({
        installedIds: ["dev.dangovr.slimenrf", "dev.dangovr.slimenrf.devtools"],
        skippedIds: ["com.thirdparty.untrusted", "dev.dangovr.badbuild"],
        failed: [],
      });
      expect(JSON.parse(storage.data.get(PREINSTALLED_EXTENSION_BUILDS_STORAGE_KEY)!)).toEqual({
        "dev.dangovr.slimenrf": 2,
        "dev.dangovr.slimenrf.devtools": 1,
      });

      // 2. Skip when installed build >= bundled build (and record observed build in storage).
      const storageExisting = createMemoryStorage();
      installed.set("dev.dangovr.slimenrf", {
        id: "dev.dangovr.slimenrf",
        version: "1.0.5",
        build: 5,
        api: "2.0",
        state: "running",
      });
      const skipExisting = await preinstallBundledExtensions(store, {
        listBundledExtensions: async () => [makeEntry("dev.dangovr.slimenrf", 3)],
        readBundledExtensionBytes: async () => { throw new Error("should not read"); },
        listDisabledExtensions: async () => [],
        storage: storageExisting,
      });
      expect(skipExisting).toEqual({
        installedIds: [],
        skippedIds: ["dev.dangovr.slimenrf"],
        failed: [],
      });
      expect(JSON.parse(storageExisting.data.get(PREINSTALLED_EXTENSION_BUILDS_STORAGE_KEY)!)).toEqual({
        "dev.dangovr.slimenrf": 3,
      });

      // 3. Upgrade when bundled build > installed build.
      const upgrade = await preinstallBundledExtensions(store, {
        listBundledExtensions: async () => [makeEntry("dev.dangovr.slimenrf", 6)],
        readBundledExtensionBytes: async (id) => encodePkg(id, 6),
        listDisabledExtensions: async () => [],
        storage: storageExisting,
      });
      expect(upgrade).toEqual({
        installedIds: ["dev.dangovr.slimenrf"],
        skippedIds: [],
        failed: [],
      });
      expect(installed.get("dev.dangovr.slimenrf")?.build).toBe(6);
      expect(JSON.parse(storageExisting.data.get(PREINSTALLED_EXTENSION_BUILDS_STORAGE_KEY)!)).toEqual({
        "dev.dangovr.slimenrf": 6,
      });

      // 4. Skip disabled extensions (even when bundled build is newer).
      installed.delete("dev.dangovr.slimenrf");
      const skipDisabled = await preinstallBundledExtensions(store, {
        listBundledExtensions: async () => [makeEntry("dev.dangovr.slimenrf", 10)],
        readBundledExtensionBytes: async () => { throw new Error("should not read disabled"); },
        listDisabledExtensions: async () => [{ id: "dev.dangovr.slimenrf" }],
        storage: createMemoryStorage(),
      });
      expect(skipDisabled).toEqual({
        installedIds: [],
        skippedIds: ["dev.dangovr.slimenrf"],
        failed: [],
      });
      expect(installed.has("dev.dangovr.slimenrf")).toBe(false);

      // 5. Abort completely if listDisabledExtensions throws (never re-enable a disabled extension!).
      let readAttempted = false;
      const aborted = await preinstallBundledExtensions(store, {
        listBundledExtensions: async () => [makeEntry("dev.dangovr.slimenrf", 10)],
        readBundledExtensionBytes: async () => {
          readAttempted = true;
          return encodePkg("dev.dangovr.slimenrf", 10);
        },
        listDisabledExtensions: async () => {
          throw new Error("permission denied reading disabled dir");
        },
        storage: createMemoryStorage(),
      });
      expect(aborted).toEqual({ installedIds: [], skippedIds: [], failed: [] });
      expect(readAttempted).toBe(false);
      expect(installed.has("dev.dangovr.slimenrf")).toBe(false);

      // 6. Skip after explicit user uninstall EVEN on a higher bundled build;
      // manual reinstall via installHostExtension clears the uninstalled mark cleanly!
      const uninstallStorage = createMemoryStorage();
      await markOfficialExtensionUninstalled("dev.dangovr.slimenrf", uninstallStorage);
      const afterUninstall = await preinstallBundledExtensions(store, {
        listBundledExtensions: async () => [makeEntry("dev.dangovr.slimenrf", 99)],
        readBundledExtensionBytes: async () => { throw new Error("should not reinstall after user uninstall"); },
        listDisabledExtensions: async () => [],
        storage: uninstallStorage,
      });
      expect(afterUninstall).toEqual({
        installedIds: [],
        skippedIds: ["dev.dangovr.slimenrf"],
        failed: [],
      });

      // Manual reinstall clears the explicit-uninstall mark automatically!
      await installHostExtension(encodePkg("dev.dangovr.slimenrf", 7), store, { storage: uninstallStorage });
      expect(await getUninstalledOfficialExtensions(uninstallStorage)).toEqual([]);
      const upgradeAfterManual = await preinstallBundledExtensions(store, {
        listBundledExtensions: async () => [makeEntry("dev.dangovr.slimenrf", 8)],
        readBundledExtensionBytes: async (id) => encodePkg(id, 8),
        listDisabledExtensions: async () => [],
        storage: uninstallStorage,
      });
      expect(upgradeAfterManual.installedIds).toEqual(["dev.dangovr.slimenrf"]);
      expect(installed.get("dev.dangovr.slimenrf")?.build).toBe(8);

      // 7. Skip same build already preinstalled when not currently installed (no reinstall loop!).
      installed.delete("dev.dangovr.slimenrf");
      const noLoop = await preinstallBundledExtensions(store, {
        listBundledExtensions: async () => [makeEntry("dev.dangovr.slimenrf", 8)],
        readBundledExtensionBytes: async () => { throw new Error("must not loop-reinstall build 8"); },
        listDisabledExtensions: async () => [],
        storage: uninstallStorage,
      });
      expect(noLoop).toEqual({
        installedIds: [],
        skippedIds: ["dev.dangovr.slimenrf"],
        failed: [],
      });
      expect(installed.has("dev.dangovr.slimenrf")).toBe(false);

      // 8. Continue to next bundled extension when one package fails to read or install (never throws).
      installed.clear();
      failInstallForId = "dev.dangovr.slimenrf";
      const partialStorage = createMemoryStorage();
      const partial = await preinstallBundledExtensions(store, {
        listBundledExtensions: async () => [
          makeEntry("dev.dangovr.slimenrf", 2),
          makeEntry("dev.dangovr.slimenrf.devtools", 2),
        ],
        readBundledExtensionBytes: async (id) => encodePkg(id, 2),
        listDisabledExtensions: async () => [],
        storage: partialStorage,
      });
      failInstallForId = null;
      expect(partial.installedIds).toEqual(["dev.dangovr.slimenrf.devtools"]);
      expect(partial.skippedIds).toEqual([]);
      expect(partial.failed).toEqual([
        { id: "dev.dangovr.slimenrf", error: "install boom for dev.dangovr.slimenrf" },
      ]);
      expect(installed.has("dev.dangovr.slimenrf.devtools")).toBe(true);
      expect(installed.has("dev.dangovr.slimenrf")).toBe(false);

      // 9. Bundled source install NEVER clears explicit-uninstall markers; corrupt/unreadable storage fails closed.
      const bundledMarkerStorage = createMemoryStorage();
      await markOfficialExtensionUninstalled("dev.dangovr.slimenrf", bundledMarkerStorage);
      await installHostExtension(encodePkg("dev.dangovr.slimenrf", 2), store, {
        source: "bundled",
        storage: bundledMarkerStorage,
      });
      expect(await getUninstalledOfficialExtensions(bundledMarkerStorage)).toEqual([
        "dev.dangovr.slimenrf",
      ]);

      installed.clear();
      const corruptUninstallStorage = createMemoryStorage();
      corruptUninstallStorage.data.set(UNINSTALLED_OFFICIAL_EXTENSIONS_STORAGE_KEY, "{corrupt");
      let corruptReadBytes = false;
      const corruptResult = await preinstallBundledExtensions(store, {
        listBundledExtensions: async () => [makeEntry("dev.dangovr.slimenrf", 2)],
        readBundledExtensionBytes: async () => {
          corruptReadBytes = true;
          return encodePkg("dev.dangovr.slimenrf", 2);
        },
        listDisabledExtensions: async () => [],
        storage: corruptUninstallStorage,
      });
      expect(corruptResult).toEqual({ installedIds: [], skippedIds: [], failed: [] });
      expect(corruptReadBytes).toBe(false);
      expect(installed.has("dev.dangovr.slimenrf")).toBe(false);

      const unreadableStorage: StorageLike = {
        getItem: async () => { throw new Error("storage offline"); },
        setItem: async () => {},
      };
      const unreadableResult = await preinstallBundledExtensions(store, {
        listBundledExtensions: async () => [makeEntry("dev.dangovr.slimenrf", 2)],
        readBundledExtensionBytes: async () => {
          corruptReadBytes = true;
          return encodePkg("dev.dangovr.slimenrf", 2);
        },
        listDisabledExtensions: async () => [],
        storage: unreadableStorage,
      });
      expect(unreadableResult).toEqual({ installedIds: [], skippedIds: [], failed: [] });
      expect(corruptReadBytes).toBe(false);

      // 10. Non-running installed states ("trial", "failed", "incompatible") do NOT advance
      // preinstalledExtensionBuilds, so rolling back a trial to empty still allows bundled preinstall.
      for (const state of ["trial", "failed", "incompatible"] as const) {
        const trialStorage = createMemoryStorage();
        installed.clear();
        installed.set("dev.dangovr.slimenrf", {
          id: "dev.dangovr.slimenrf",
          version: "1.0.4",
          build: 4,
          api: "2.0",
          state,
        });
        const observed = await preinstallBundledExtensions(store, {
          listBundledExtensions: async () => [makeEntry("dev.dangovr.slimenrf", 4)],
          readBundledExtensionBytes: async () => { throw new Error("should not read while build>=4 present"); },
          listDisabledExtensions: async () => [],
          storage: trialStorage,
        });
        expect(observed).toEqual({ installedIds: [], skippedIds: ["dev.dangovr.slimenrf"], failed: [] });
        expect(trialStorage.data.get(PREINSTALLED_EXTENSION_BUILDS_STORAGE_KEY)).toBeUndefined();

        // Next launch after trial rollback to empty: bundled build 4 can still install!
        installed.delete("dev.dangovr.slimenrf");
        const afterRollback = await preinstallBundledExtensions(store, {
          listBundledExtensions: async () => [makeEntry("dev.dangovr.slimenrf", 4)],
          readBundledExtensionBytes: async (id) => encodePkg(id, 4),
          listDisabledExtensions: async () => [],
          storage: trialStorage,
        });
        expect(afterRollback).toEqual({ installedIds: ["dev.dangovr.slimenrf"], skippedIds: [], failed: [] });
        expect(installed.get("dev.dangovr.slimenrf")?.build).toBe(4);
      }

      // 11. Concurrency regression: user uninstall or disable occurring while readBundledExtensionBytes
      // is pending must NOT be undone by startup preinstall.
      {
        const raceStorage = createMemoryStorage();
        installed.clear();
        installed.set("dev.dangovr.slimenrf", {
          id: "dev.dangovr.slimenrf",
          version: "1.0.1",
          build: 1,
          api: "2.0",
          state: "running",
        });

        let resolveRead!: (bytes: Uint8Array) => void;
        let readStarted!: () => void;
        const readStartedPromise = new Promise<void>((r) => { readStarted = r; });

        const preinstallPromise = preinstallBundledExtensions(store, {
          listBundledExtensions: async () => [makeEntry("dev.dangovr.slimenrf", 2)],
          readBundledExtensionBytes: async () => {
            readStarted();
            return await new Promise<Uint8Array>((resolve) => { resolveRead = resolve; });
          },
          listDisabledExtensions: async () => [],
          storage: raceStorage,
        });

        await readStartedPromise;
        // User uninstalls while bundled bytes are still being read from disk.
        await uninstallHostExtension("dev.dangovr.slimenrf");
        await markOfficialExtensionUninstalled("dev.dangovr.slimenrf", raceStorage);

        // Bundled bytes finish reading: serialized preinstall must skip and preserve uninstall!
        resolveRead(encodePkg("dev.dangovr.slimenrf", 2));
        const raceResult = await preinstallPromise;
        expect(raceResult).toEqual({ installedIds: [], skippedIds: ["dev.dangovr.slimenrf"], failed: [] });
        expect(installed.has("dev.dangovr.slimenrf")).toBe(false);
        expect(await getUninstalledOfficialExtensions(raceStorage)).toEqual(["dev.dangovr.slimenrf"]);
      }

      {
        // Also verify an in-progress disable (before disabled backup even finishes) blocks preinstall.
        const disableRaceStorage = createMemoryStorage();
        installed.clear();
        let resolveRead!: (bytes: Uint8Array) => void;
        let readStarted!: () => void;
        const readStartedPromise = new Promise<void>((r) => { readStarted = r; });

        const preinstallPromise = preinstallBundledExtensions(store, {
          listBundledExtensions: async () => [makeEntry("dev.dangovr.slimenrf", 2)],
          readBundledExtensionBytes: async () => {
            readStarted();
            return await new Promise<Uint8Array>((resolve) => { resolveRead = resolve; });
          },
          listDisabledExtensions: async () => [],
          storage: disableRaceStorage,
        });

        await readStartedPromise;
        const endUserDisable = beginUserExtensionLifecycleMutation();
        resolveRead(encodePkg("dev.dangovr.slimenrf", 2));
        const disableRaceResult = await preinstallPromise;
        endUserDisable();
        expect(disableRaceResult).toEqual({ installedIds: [], skippedIds: ["dev.dangovr.slimenrf"], failed: [] });
        expect(installed.has("dev.dangovr.slimenrf")).toBe(false);
      }
    } finally {
      unregisterPluginByOwner("dev.dangovr.slimenrf");
      unregisterPluginByOwner("dev.dangovr.slimenrf.devtools");
      setExtensionsRuntimeForTest(null);
      store.dispose();
    }
  });
}
