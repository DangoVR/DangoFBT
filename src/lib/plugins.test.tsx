import { cleanup, host, mount, nativeModule, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import type { ExtensionActivation, ExtensionInfo } from "nsh/extensions";
import type * as Test from "nsh/test";
import { NativeI18n } from "dangofbt-native";
import {
  PLUGIN_HOST_API_VERSION,
  activateHostExtensions,
  classifyPluginTier,
  createPluginHostDevices,
  createPluginHostDevTools,
  createPluginHostI18n,
  createPluginHostStore,
  devicesWorkspacePluginTabs,
  donglePluginPanels,
  executePluginMenuAction,
  getPluginActivationScope,
  installHostExtension,
  installedExtensions,
  isPluginTabVisible,
  navPluginPages,
  nshExtensionActivations,
  quickCommandPluginEntries,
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
  setDeviceActionConfirmForTest,
  setExtensionsRuntimeForTest,
  settingsPluginPanels,
  trackerMenuPluginActions,
  trackerPluginPanels,
  uninstallHostExtension,
  unregisterPluginByOwner,
  unregisterPluginPanel,
  type DangoFbtPluginApi,
  type HostExtensionsRuntime,
  type PluginDeviceConfirmRequest,
} from "./plugins";
import { QuickSearchDialog } from "../components/QuickSearchDialog";
import { createAppRuntime } from "../app/AppControllers";
import { AppRoutes } from "../app/AppRoutes";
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
          renderCalibration={() => <Text testID="builtin-cal-body">Built-in Calibration</Text>}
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
          renderCalibration={() => <Text testID="r2-builtin-cal-body">Built-in Cal</Text>}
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
      // Tier classification checks.
      expect(classifyPluginTier("dev.dangovr.slimenrf")).toBe("official");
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

      // Tier A official bypasses confirmation completely.
      const promptsBeforeOfficial = prompts.length;
      await expect(
        devices.executeReceiverAction("RX-TEST-1", "reboot", { pluginId: "dev.dangovr.slimenrf" }),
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

    // 1. DevicesWorkspacePage: visible plugin "calibration" tab overrides built-in fallback
    // and seamlessly restores built-in calibration when unregistered; custom RF Lab tab reconciles
    // back to "overview" when hidden (never jumping back when visible returns); throwing Broken Tab
    // is isolated by ErrorBoundary with Retry.
    await app.waitFor("id:devices-tab-rf-lab");
    expect(app.shows("id:devices-tab-plugin-cal")).toBe(true);
    expect(app.shows("id:devices-tab-calibration")).toBe(false);
    await app.press("id:devices-tab-plugin-cal");
    await app.waitFor("Plugin Calibration Body");
    expect(app.shows("Built-in Calibration")).toBe(false);

    // Unregistering the plugin calibration tab restores the built-in calibration view cleanly.
    await app.host.send("unregisterCalTab", true);
    await app.waitFor("id:devices-tab-calibration");
    expect(app.shows("id:devices-tab-plugin-cal")).toBe(false);
    await app.waitFor("Built-in Calibration");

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
    expect(app.shows("id:r2-builtin-cal-body")).toBe(false);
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
}
