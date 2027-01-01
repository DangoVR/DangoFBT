import { cleanup, computed, host, mount, nativeModule, signal, Storage, View } from "nsh";
import { Window } from "nsh/desktop";
import type * as Testing from "nsh/test";
import activateSlimeNrfManager, { registerSlimeNrfRemoteControlPanels } from "../../../extensions/slimenrf-manager/index";
import {
  createPluginHostDevices,
  createPluginHostI18n,
  createPluginHostPlatform,
  createPluginHostStore,
  PLUGIN_HOST_API_VERSION,
  receiverQuickPluginActions,
  registerDevicesWorkspaceTab,
  registerDonglePanel,
  registerFirmwarePanel,
  registerNavPage,
  registerOfficialPluginId,
  registerQuickCommand,
  registerReceiverMenuAction,
  registerReceiverQuickAction,
  registerSettingsPanel,
  registerTrackerMenuAction,
  registerTrackerPanel,
  SLIMENRF_EXTENSION_ID,
  summarizeReceiverCapabilities,
  unregisterPluginPanel,
  type DangoFbtPluginApi,
} from "../../lib/plugins";
import { createPluginUiHost } from "../../lib/pluginUi";
import {
  createEngineStore,
  createRouter,
  type DangoFbtNativeBridge,
  type DeviceActionResult,
  type DeviceManagementBridge,
  type DeviceManagementSnapshot,
  type OverviewDelta,
  type PairedTrackerNotice,
  type ReceiverManagementSnapshot,
  type TrackerManagementSnapshot,
  type TrackerSummary,
} from "../../store";
import { applyDangoFbtTheme } from "../../themes/presets";
import { createNativeSettingsBackend } from "../settings/liveSettingsBackend";
import { batteryIcon, batteryTone, signalIcon, signalTone } from "./TrackerCard";
import {
  boneSortRank,
  clampColumnWidth,
  createStablePersistentSummaries,
  DEFAULT_HOME_COLUMN_ORDER,
  normalizeHomeTableColumnOrder,
  parseHomeTableColumnOrder,
  parseHomeTableColumnWidths,
  parseHomeTableSort,
  ReceiverSummarySection,
  reorderHomeTableColumns,
  serializeHomeTableColumnOrder,
  serializeHomeTableColumnWidths,
  serializeHomeTableSort,
  TrackerTable,
  type TrackerGroup,
} from "./TrackerTable";

const RX_CAPABLE_ID = "RX42";
const RX_CAPABLE_LABEL = "Desk Receiver #RX42";
const RX_SLEEP_ONLY_ID = "RX_SLEEP";
const RX_OFFLINE_ID = "RX_OFF";
const RX_LEGACY_ID = "RX_LEG";
const RX_NON_SLIMENRF_ID = "RX_EXT";
const RX_NON_SLIMENRF_LABEL = "External Receiver #RX_EXT";

function makeReceiver(
  serial: string,
  options: {
    online: boolean;
    womSleep: boolean;
    shutdown: boolean;
    family?: ReceiverManagementSnapshot["capabilities"]["family"];
  },
): ReceiverManagementSnapshot {
  return {
    serial,
    online: options.online,
    firmwareVersion: "1.4.8",
    pairing: "idle",
    rssiScan: "idle",
    channel: { currentChannel: 12, autoChannel: false, onlineTrackers: 2 },
    capabilities: {
      family: options.family ?? "slimeNrfCustom",
      pairing: { fullBinary: { maxSlots: 20 } },
      channel: { coordinatedAll: { min: 2, max: 80 } },
      rssiScan: "available",
      autoChannel: "available",
      channels: { mainHidOut: true, hidConsole: true, cdcSerial: false, remoteForwarded: false },
      trackerEvents: true,
      firmwareUpdate: "none",
      actions: { reboot: true, enterDfu: true, clearAllPairings: true, relayDiag: true },
      remoteTrackerCommands: {
        identify: true,
        unpair: true,
        scanImu: true,
        fusionReset: true,
        calZro: true,
        calAccel: true,
        calGyroSens: true,
        magToggle: true,
        magCal: true,
        magAuto: true,
        tcalSettings: true,
        tcalHeat: true,
        resetScopes: true,
        enterDfuUf2: true,
        enterDfuBle: true,
        womSleep: options.womSleep,
        womTimeout: options.womSleep,
        shutdown: options.shutdown,
        reboot: true,
        testMode: false,
        tdma: false,
        meow: false,
      },
    },
  };
}

const POWER_PAIRED_1: PairedTrackerNotice = {
  persistentId: "hid:00010203ABCE",
  rfAddr: [0, 1, 2, 3, 0xab, 0xce],
  slot: 1,
};
const POWER_PAIRED_2: PairedTrackerNotice = {
  persistentId: "hid:00010203ABCF",
  rfAddr: [0, 1, 2, 3, 0xab, 0xcf],
  slot: 2,
};

function makeManagedTracker(
  receiverSerial: string,
  paired: PairedTrackerNotice,
  online = true,
  family: TrackerManagementSnapshot["capabilities"]["family"] = "slimeNrfCustom",
): TrackerManagementSnapshot {
  return {
    persistentId: paired.persistentId,
    online,
    firmwareVersion: "1.4.3",
    batteryPct: 86,
    rssiDbm: -45,
    target: { wireless: { ...paired, receiverSerial } },
    capabilities: {
      family,
      link: { wirelessViaReceiver: { receiverSerial, slot: paired.slot } },
      identify: true,
      forget: true,
      unpair: true,
      scanImu: true,
      wifiProvisioning: false,
      power: { womSleep: true, womTimeout: true, shutdown: true, reboot: true },
      calibrations: {
        zro: "available",
        accel18pose: "available",
        gyroSensAuto: "available",
        gyroSensManual: "available",
        magCal: "unsupported",
        magToggle: "unsupported",
        magOnline: "unsupported",
        tcalSettings: "unsupported",
        tcalHeat: "requiresWiredUsb",
        tcalDumpChart: "requiresWiredUsb",
      },
      resets: { zro: true, acc: true, bat: true, mag: false, tcal: true, fusion: true, factoryReset: false },
      firmwareUpdate: {
        esbApp: true,
        esbBootloader: true,
        uf2: "requiresWiredUsb",
        espSerial: "unsupported",
        espArduinoOta: "unsupported",
      },
      enterDfu: { uf2: true, ble: false },
      debug: { testMode: false, tdma: false, meow: false },
    },
  };
}

const POWER_SUMMARY_1: TrackerSummary = {
  key: { slot: 0, generation: 1 },
  rowRevision: 1,
  dongleId: RX_CAPABLE_ID,
  identity: { kind: "Persistent", hardwareId: { kind: "HidRadio", wirelessAddr: POWER_PAIRED_1.rfAddr } },
  status: { kind: "Active", status: "Ok" },
  assignedBone: "LeftFoot",
  batteryPct: 0.85,
  tps: 100,
};
const POWER_SUMMARY_2: TrackerSummary = {
  key: { slot: 1, generation: 1 },
  rowRevision: 1,
  dongleId: RX_CAPABLE_ID,
  identity: { kind: "Persistent", hardwareId: { kind: "HidRadio", wirelessAddr: POWER_PAIRED_2.rfAddr } },
  status: { kind: "Active", status: "Ok" },
  assignedBone: "Hip",
  batteryPct: 0.72,
  tps: 100,
};

const POWER_INITIAL_SNAPSHOT: DeviceManagementSnapshot = {
  receivers: [
    makeReceiver(RX_CAPABLE_ID, { online: true, womSleep: true, shutdown: true }),
    makeReceiver(RX_SLEEP_ONLY_ID, { online: true, womSleep: true, shutdown: false }),
    makeReceiver(RX_OFFLINE_ID, { online: false, womSleep: true, shutdown: true }),
    makeReceiver(RX_LEGACY_ID, { online: true, womSleep: false, shutdown: false }),
  ],
  trackers: [
    makeManagedTracker(RX_CAPABLE_ID, POWER_PAIRED_1),
    makeManagedTracker(RX_CAPABLE_ID, POWER_PAIRED_2),
  ],
  untrackedDevices: [],
};

const EXT_PAIRED: PairedTrackerNotice = {
  persistentId: "hid:00010203ABD1",
  rfAddr: [0, 1, 2, 3, 0xab, 0xd1],
  slot: 1,
};
const EXT_SUMMARY: TrackerSummary = {
  key: { slot: 2, generation: 1 },
  rowRevision: 1,
  dongleId: RX_NON_SLIMENRF_ID,
  identity: { kind: "Persistent", hardwareId: { kind: "HidRadio", wirelessAddr: EXT_PAIRED.rfAddr } },
  status: { kind: "Active", status: "Ok" },
  assignedBone: "RightFoot",
  batteryPct: 0.9,
  tps: 100,
};

function HomePowerFixture() {
  applyDangoFbtTheme("dango-dark");
  const overviewRef: { current: ((delta: OverviewDelta) => void) | null } = { current: null };
  const snapshotRef: { current: ((snapshot: DeviceManagementSnapshot) => void) | null } = { current: null };
  let batchMode: "ok" | "partial" | "fail" | "throw" = "ok";
  const dispatched: unknown[] = [];
  const mode = signal<"table" | "receivers">("table");
  const visible = signal(true);
  const withNonSlimeNrf = Boolean(host.params.withNonSlimeNrf);
  const initialSnapshot: DeviceManagementSnapshot = withNonSlimeNrf
    ? {
        receivers: [
          ...POWER_INITIAL_SNAPSHOT.receivers,
          makeReceiver(RX_NON_SLIMENRF_ID, {
            online: true,
            womSleep: true,
            shutdown: true,
            family: { external: "custom-rf" },
          }),
        ],
        trackers: [
          ...POWER_INITIAL_SNAPSHOT.trackers,
          makeManagedTracker(RX_NON_SLIMENRF_ID, EXT_PAIRED, true, { external: "custom-rf" }),
        ],
        untrackedDevices: [],
      }
    : POWER_INITIAL_SNAPSHOT;

  const deviceMgmtBridge: Partial<DeviceManagementBridge> = {
    async inspect() { return initialSnapshot; },
    onSnapshot(listener) {
      snapshotRef.current = listener;
      listener(initialSnapshot);
      return () => { snapshotRef.current = null; };
    },
    async executeBatchActions(targets, action) {
      dispatched.push({ targets, action });
      await Storage.setItem("powerDispatched", JSON.stringify(dispatched));
      if (batchMode === "throw") throw new Error("device response timed out");
      if (batchMode === "partial") {
        return targets.map((_, index): DeviceActionResult => (index === 0 ? { Ok: "dispatched" } : { Err: "timedOut" }));
      }
      if (batchMode === "fail") {
        return targets.map((): DeviceActionResult => ({ Err: { rejected: { reason: "busy" } } }));
      }
      return targets.map((): DeviceActionResult => ({ Ok: "dispatched" }));
    },
  };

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
    format: (_locale, key, args) => {
      if (!args || Object.keys(args).length === 0) return key;
      const parts = Object.entries(args).map(([name, value]) => `${name}=${String(value)}`);
      return `${key} ${parts.join(" ")}`;
    },
    formatRich: (_locale, key) => [{ kind: "Text", text: key }],
    deviceMgmt: deviceMgmtBridge as DeviceManagementBridge,
  };

  const store = createEngineStore(bridge);
  cleanup(() => store.dispose());
  const router = createRouter("/");

  const slimeNrfEnabled = signal(!host.params.disableSlimeNrf);
  const pluginHost: DangoFbtPluginApi = {
    apiVersion: PLUGIN_HOST_API_VERSION,
    platform: createPluginHostPlatform(),
    store: createPluginHostStore(store),
    ui: createPluginUiHost(),
    i18n: createPluginHostI18n(store),
    devices: createPluginHostDevices(store, {
      receiverDisplayName: (serial) => (serial === RX_CAPABLE_ID ? RX_CAPABLE_LABEL : serial),
      trackerDisplayName: (id) => (id === POWER_PAIRED_1.persistentId ? "Left ankle" : id),
    }),
    isExtensionActive: (id) => (id === SLIMENRF_EXTENSION_ID ? slimeNrfEnabled() : true),
    registerDonglePanel,
    registerTrackerPanel,
    registerSettingsPanel,
    registerNavPage,
    registerDevicesWorkspaceTab,
    registerFirmwarePanel,
    registerReceiverMenuAction,
    registerReceiverQuickAction,
    registerTrackerMenuAction,
    registerQuickCommand,
    unregister: unregisterPluginPanel,
  };
  const disposeOfficial = registerOfficialPluginId(SLIMENRF_EXTENSION_ID);
  let disposeSlimeNrf: (() => void) | null = slimeNrfEnabled() ? activateSlimeNrfManager(pluginHost) : null;
  function setSlimeNrfEnabled(enabled: boolean) {
    slimeNrfEnabled.set(enabled);
    if (!enabled && disposeSlimeNrf) {
      disposeSlimeNrf();
      disposeSlimeNrf = null;
    } else if (enabled && !disposeSlimeNrf) {
      disposeSlimeNrf = activateSlimeNrfManager(pluginHost);
    }
  }
  cleanup(host.on<boolean>("slimeNrfEnabled", setSlimeNrfEnabled));
  cleanup(host.on<boolean>("nextSlimeNrfEnabled", (enabled) => {
    setTimeout(() => setSlimeNrfEnabled(enabled), 1000);
  }));
  cleanup(host.on<boolean>("visible", (next) => visible.set(next)));
  cleanup(host.on<boolean>("nextVisible", (next) => {
    setTimeout(() => visible.set(next), 1000);
  }));
  cleanup(() => {
    disposeSlimeNrf?.();
    disposeOfficial();
  });

  overviewRef.current?.({
    initial: true,
    profileEpoch: 1,
    updatedTrackers: withNonSlimeNrf
      ? [POWER_SUMMARY_1, POWER_SUMMARY_2, EXT_SUMMARY]
      : [POWER_SUMMARY_1, POWER_SUMMARY_2],
    removedTrackers: [],
    dongles: [
      { id: RX_CAPABLE_ID, connected: true, pairedCount: 2 },
      { id: RX_SLEEP_ONLY_ID, connected: true, pairedCount: 0 },
      { id: RX_OFFLINE_ID, connected: false, pairedCount: 0 },
      { id: RX_LEGACY_ID, connected: true, pairedCount: 0 },
      ...(withNonSlimeNrf ? [{ id: RX_NON_SLIMENRF_ID, connected: true, pairedCount: 1 }] : []),
    ],
  });

  cleanup(host.on<readonly TrackerSummary[]>("overview", (rows) => {
    overviewRef.current?.({ initial: true, profileEpoch: 1, updatedTrackers: rows, removedTrackers: [] });
  }));
  cleanup(host.on<readonly TrackerSummary[]>("nextOverview", (rows) => {
    setTimeout(() => {
      overviewRef.current?.({ initial: true, profileEpoch: 1, updatedTrackers: rows, removedTrackers: [] });
    }, 1000);
  }));
  cleanup(host.on<DeviceManagementSnapshot>("snapshot", (snapshot) => {
    snapshotRef.current?.(snapshot);
  }));
  cleanup(host.on<DeviceManagementSnapshot>("nextSnapshot", (snapshot) => {
    setTimeout(() => {
      snapshotRef.current?.(snapshot);
    }, 1000);
  }));
  cleanup(host.on<"ok" | "partial" | "fail" | "throw">("batchMode", (next) => {
    batchMode = next;
  }));
  cleanup(host.on<"table" | "receivers">("mode", (next) => {
    mode.set(next);
  }));

  const groups: readonly TrackerGroup[] = [
    { id: `dongle:${RX_CAPABLE_ID}`, dongleId: RX_CAPABLE_ID, label: RX_CAPABLE_LABEL, icon: "usb", connected: true, trackerKeys: ["0:1", "1:1"] },
    { id: `dongle:${RX_SLEEP_ONLY_ID}`, dongleId: RX_SLEEP_ONLY_ID, label: "Sleep Only #RX_SLEEP", icon: "usb", connected: true, trackerKeys: [] },
    { id: `dongle:${RX_OFFLINE_ID}`, dongleId: RX_OFFLINE_ID, label: "Offline Receiver #RX_OFF", icon: "usb", connected: false, trackerKeys: [] },
    { id: `dongle:${RX_LEGACY_ID}`, dongleId: RX_LEGACY_ID, label: "Legacy Receiver #RX_LEG", icon: "usb", connected: true, trackerKeys: [] },
    ...(withNonSlimeNrf
      ? [{ id: `dongle:${RX_NON_SLIMENRF_ID}`, dongleId: RX_NON_SLIMENRF_ID, label: RX_NON_SLIMENRF_LABEL, icon: "usb" as const, connected: true, trackerKeys: ["2:1" as const] }]
      : []),
    { id: "transport:wifi", label: "Wi-Fi", icon: "wifi", trackerKeys: [] },
  ];

  return (
    <View class="flex-1 bg-background p-4">
      <If when={visible()}>
        <If when={mode() === "table"} else={(
          <ReceiverSummarySection
            store={store}
            router={router}
            receivers={groups.filter((g) => Boolean(g.dongleId))}
            trackerDetails={(key) => (key === "0:1" ? { name: "Left ankle" } : undefined)}
          />
        )}>
          <TrackerTable
            store={store}
            router={router}
            groups={groups}
            layout="table"
            trackerDetails={(key) => (key === "0:1" ? { name: "Left ankle" } : undefined)}
          />
        </If>
      </If>
    </View>
  );
}

if (host.params.homePowerFixture) {
  mount(() => <Window id="main" title="HomePower"><HomePowerFixture /></Window>);
} else {
const { expect, open, test } = nativeModule<typeof Testing>("nsh/test");

function createTestStore() {
  let deliverOverview: ((delta: OverviewDelta) => void) | null = null;
  const bridge: DangoFbtNativeBridge = {
    onOverview(listener) {
      deliverOverview = listener;
      return () => { deliverOverview = null; };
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
  return {
    store,
    pushOverview: (delta: OverviewDelta) => deliverOverview?.(delta),
  };
}

test("battery default width fits runtime + percentage and width serialization clamps and strips defaults", () => {
  expect(clampColumnWidth("battery", 128)).toBe(128);
  expect(clampColumnWidth("battery", 20)).toBe(80);
  expect(clampColumnWidth("battery", 999)).toBe(320);

  const parsed = parseHomeTableColumnWidths(
    JSON.stringify({
      battery: 152,
      ping: 128,
      tps: 10,
      unknownCol: 200,
      badType: "140",
      nanVal: null,
    }),
  );
  expect(parsed).toEqual({ battery: 152, tps: 44 });
  expect(parseHomeTableColumnWidths("not-json")).toEqual({});
  expect(parseHomeTableColumnWidths("[1,2]")).toEqual({});

  expect(serializeHomeTableColumnWidths({})).toBe("");
  expect(serializeHomeTableColumnWidths({ battery: 128 })).toBe("");
  expect(serializeHomeTableColumnWidths({ battery: 164, ping: 128 })).toBe(JSON.stringify({ battery: 164 }));
});

test("liveSettingsBackend persists homeTableColumnWidths preference", async () => {
  const { store } = createTestStore();
  const savedPrefs: Record<string, unknown> = {};
  const backend = createNativeSettingsBackend({
    store,
    getPreferences: () => savedPrefs,
    setPreference: (key, value) => { savedPrefs[key] = value; return { ...savedPrefs }; },
    getEngineSettings: () => ({ values: {}, profiles: { settings: ["default"], user: ["default"] }, mutedChecklist: [] }),
    setEngineSetting: () => ({ values: {}, profiles: { settings: ["default"], user: ["default"] }, mutedChecklist: [] }),
    createProfile: () => ({}),
    deleteProfile: () => ({}),
    setChecklistMuted: () => ({}),
    serialStart: () => ({ ports: [], selection: null, openedPort: null, lines: [] }),
    serialPoll: () => ({ ports: [], selection: null, openedPort: null, lines: [] }),
    serialSendCommand: () => {},
    serialStop: () => {},
    openConfigDirectory: () => {},
    readRawConfig: () => "",
  });

  expect(backend.values?.()?.homeTableColumnWidths).toBe("");
  await backend.set?.("homeTableColumnWidths", JSON.stringify({ battery: 160 }), 1);
  expect(backend.values?.()?.homeTableColumnWidths).toBe(JSON.stringify({ battery: 160 }));
  await backend.set?.("homeTableColumnWidths", "", 1);
  expect(backend.values?.()?.homeTableColumnWidths).toBe("");

  expect(backend.values?.()?.homeTableColumnOrder).toBe("");
  await backend.set?.("homeTableColumnOrder", JSON.stringify(["ping", "battery"]), 1);
  expect(backend.values?.()?.homeTableColumnOrder).toBe(JSON.stringify(["ping", "battery"]));
  await backend.set?.("homeTableColumnOrder", "", 1);
  expect(backend.values?.()?.homeTableColumnOrder).toBe("");
  store.dispose();
});

test("column order helpers normalize, parse, serialize, and reorder columns", () => {
  expect(normalizeHomeTableColumnOrder(undefined)).toEqual(DEFAULT_HOME_COLUMN_ORDER);
  expect(normalizeHomeTableColumnOrder(["ping", "battery", "ping", "unknown"])).toEqual([
    "ping",
    "battery",
    "type",
    "tps",
    "rotation",
    "temperature",
    "linearAcceleration",
    "position",
    "continuousCalibration",
    "url",
    "pairingId",
  ]);
  expect(parseHomeTableColumnOrder("not-json")).toEqual(DEFAULT_HOME_COLUMN_ORDER);
  expect(parseHomeTableColumnOrder(JSON.stringify(["url", "tps"]))[0]).toBe("url");
  expect(serializeHomeTableColumnOrder(DEFAULT_HOME_COLUMN_ORDER)).toBe("");
  const swapped = reorderHomeTableColumns(DEFAULT_HOME_COLUMN_ORDER, "battery", "ping");
  expect(swapped.slice(0, 3)).toEqual(["type", "ping", "battery"]);
  expect(serializeHomeTableColumnOrder(swapped)).toBe(JSON.stringify(swapped));
});

test("battery and signal icons and tones scale dynamically with level", () => {
  expect(batteryIcon({ batteryPct: 0.9, batteryVolts: 4.35 })).toBe("battery-charging");
  expect(batteryTone({ batteryPct: 0.9, batteryVolts: 4.35 })).toBe("success");
  expect(batteryIcon({ batteryPct: 1.0, batteryVolts: 4.15 })).toBe("battery");
  expect(batteryTone({ batteryPct: 1.0, batteryVolts: 4.15 })).toBe("success");
  expect(batteryIcon({ batteryPct: 0.6, batteryVolts: 3.85 })).toBe("battery-2");
  expect(batteryTone({ batteryPct: 0.6, batteryVolts: 3.85 })).toBe("success");
  expect(batteryIcon({ batteryPct: 0.3, batteryVolts: 3.7 })).toBe("battery-1");
  expect(batteryTone({ batteryPct: 0.3, batteryVolts: 3.7 })).toBe("warning");
  expect(batteryIcon({ batteryPct: 0.1, batteryVolts: 3.5 })).toBe("battery-0");
  expect(batteryTone({ batteryPct: 0.1, batteryVolts: 3.5 })).toBe("destructive");
  expect(batteryIcon({ batteryPct: null, batteryVolts: null })).toBe("battery-0");
  expect(batteryTone({ batteryPct: null, batteryVolts: null })).toBe("muted-foreground");

  expect(signalIcon({ rssiDbm: -35 })).toBe("wifi");
  expect(signalTone({ rssiDbm: -35 })).toBe("success");
  expect(signalIcon({ rssiDbm: -60 })).toBe("wifi-2");
  expect(signalTone({ rssiDbm: -60 })).toBe("success");
  expect(signalIcon({ rssiDbm: -78 })).toBe("wifi-1");
  expect(signalTone({ rssiDbm: -78 })).toBe("warning");
  expect(signalIcon({ rssiDbm: -90 })).toBe("wifi-0");
  expect(signalTone({ rssiDbm: -90 })).toBe("destructive");
  expect(signalIcon({ pingMs: 5 })).toBe("wifi");
  expect(signalTone({ pingMs: 5 })).toBe("success");
  expect(signalIcon({})).toBe("wifi-0");
  expect(signalTone({})).toBe("muted-foreground");
});

test("TrackerTable widens battery column by default and supports drag, keyboard, and reset resizing", async () => {
  const app = await open("./TrackerTable.harness.tsx", { width: 1280, height: 800, platform: "linux" });
  await app.waitFor("id:tracker-col-resize-battery");

  expect(app.shows("text:27h 23m")).toBe(true);
  expect(app.shows("text:58% · 3.74V")).toBe(true);

  const initialNameHeader = app.layout("id:tracker-col-header-name");
  const initialBatteryHeader = app.layout("id:tracker-col-header-battery");
  const initialPingHeader = app.layout("id:tracker-col-header-ping");
  const initialNameHandle = app.layout("id:tracker-col-resize-name");
  const initialBatteryHandle = app.layout("id:tracker-col-resize-battery");
  expect(initialNameHeader).not.toBeNull();
  expect(initialBatteryHeader).not.toBeNull();
  expect(initialPingHeader).not.toBeNull();
  expect(initialNameHandle).not.toBeNull();
  expect(initialBatteryHandle).not.toBeNull();
  expect(initialBatteryHeader!.width).toBe(128);
  expect(initialNameHandle!.width).toBe(8);
  expect(initialNameHandle!.x).toBe(initialNameHeader!.x + initialNameHeader!.width);
  expect(initialBatteryHeader!.x).toBe(initialNameHandle!.x + initialNameHandle!.width);
  expect(initialBatteryHandle!.x).toBe(initialBatteryHeader!.x + initialBatteryHeader!.width);
  expect(initialPingHeader!.x).toBe(initialBatteryHandle!.x + initialBatteryHandle!.width);
  const initialBatterySpan = initialBatteryHandle!.x - initialNameHandle!.x;

  // Drag battery resize handle right by 40px.
  await app.drag("id:tracker-col-resize-battery", { x: 40, y: 0 });
  const afterDragName = app.layout("id:tracker-col-resize-name");
  const afterDragBattery = app.layout("id:tracker-col-resize-battery");
  const afterDragSpan = afterDragBattery!.x - afterDragName!.x;
  expect(afterDragSpan).toBeGreaterThan(initialBatterySpan + 30);

  // Press on handle (focuses) and adjust with ArrowLeft / ArrowRight / Home.
  await app.press("id:tracker-col-resize-battery");
  await app.keyboard.press("right");
  const afterArrowRight = app.layout("id:tracker-col-resize-battery")!.x - app.layout("id:tracker-col-resize-name")!.x;
  expect(afterArrowRight).toBeGreaterThan(afterDragSpan);

  await app.keyboard.press("left");
  const afterArrowLeft = app.layout("id:tracker-col-resize-battery")!.x - app.layout("id:tracker-col-resize-name")!.x;
  expect(afterArrowLeft).toBe(afterDragSpan);

  await app.keyboard.press("home");
  const afterHome = app.layout("id:tracker-col-resize-battery")!.x - app.layout("id:tracker-col-resize-name")!.x;
  expect(afterHome).toBe(initialBatterySpan);

  // Double-tap reset after keyboard resize.
  await app.keyboard.press("right");
  expect(app.layout("id:tracker-col-resize-battery")!.x - app.layout("id:tracker-col-resize-name")!.x).toBeGreaterThan(initialBatterySpan);
  await app.press("id:tracker-col-resize-battery");
  await app.press("id:tracker-col-resize-battery");
  expect(app.layout("id:tracker-col-resize-battery")!.x - app.layout("id:tracker-col-resize-name")!.x).toBe(initialBatterySpan);

  // Clicking a sortable column header still sorts without reordering.
  await app.press("id:tracker-col-header-battery >> text:tracker-table-column-battery");
  expect(app.layout("id:tracker-col-header-battery")!.x).toBeLessThan(app.layout("id:tracker-col-header-ping")!.x);

  // Dragging battery header rightwards past ping reorders ping before battery in both header and rows.
  await app.drag("id:tracker-col-header-battery", { x: 160, y: 0 });
  expect(app.layout("id:tracker-col-header-ping")!.x).toBeLessThan(app.layout("id:tracker-col-header-battery")!.x);
  expect(app.layout("text:-38 dBm")!.x).toBeLessThan(app.layout("text:27h 23m")!.x);
});

test("RTL column handles grow toward the left and drag past the next column", async () => {
  const app = await open("./TrackerTable.harness.tsx", {
    width: 1280, height: 800, platform: "linux", host: { params: { uiLocale: "ar" } },
  });
  const handle = "id:tracker-col-resize-battery";
  const battery = "id:tracker-col-header-battery";
  const ping = "id:tracker-col-header-ping";
  await app.waitFor(handle);
  expect(app.layout(handle)!.x).toBeLessThan(app.layout(battery)!.x);
  const width = app.layout(battery)!.width;
  await app.drag(handle, { x: -40, y: 0 });
  const wider = app.layout(battery)!.width;
  expect(wider).toBeGreaterThan(width + 30);
  await app.press(handle);
  await app.keyboard.press("right");
  expect(app.layout(battery)!.width).toBeLessThan(wider);
  await app.drag(battery, { x: -160, y: 0 });
  expect(app.layout(ping)!.x).toBeGreaterThan(app.layout(battery)!.x);
  expect(app.layout("text:-38 dBm")!.x).toBeGreaterThan(app.layout("text:27h 23m")!.x);
});

test("home table sort helpers, boneSortRank hierarchy, and homeTableSort/dateFormat persistence", async () => {
  expect(parseHomeTableSort("")).toBeNull();
  expect(parseHomeTableSort(null)).toBeNull();
  expect(parseHomeTableSort("invalid")).toBeNull();
  expect(parseHomeTableSort("unknown:asc")).toBeNull();
  expect(parseHomeTableSort("bodyPart:sideways")).toBeNull();

  const sort = { key: "bodyPart" as const, dir: "asc" as const };
  const serialized = serializeHomeTableSort(sort);
  expect(serialized).toBe("bodyPart:asc");
  expect(parseHomeTableSort(serialized)).toEqual(sort);
  expect(serializeHomeTableSort(null)).toBe("");

  expect(boneSortRank("Head")).toBeLessThan(boneSortRank("Neck"));
  expect(boneSortRank("Neck")).toBeLessThan(boneSortRank("UpperChest"));
  expect(boneSortRank("UpperChest")).toBeLessThan(boneSortRank("LowerWaist"));
  expect(boneSortRank("LowerWaist")).toBeLessThan(boneSortRank("Hip"));
  expect(boneSortRank("Hip")).toBeLessThan(boneSortRank("LeftUpperLeg"));
  expect(boneSortRank("LeftUpperLeg")).toBeLessThan(boneSortRank("RightFoot"));
  expect(boneSortRank("RightFoot")).toBeLessThan(boneSortRank("LeftShoulder"));
  expect(boneSortRank("LeftShoulder")).toBeLessThan(boneSortRank("RightThumbDistal"));
  expect(boneSortRank("RightThumbDistal")).toBeLessThan(boneSortRank("RightLittleDistal"));
  expect(boneSortRank("RightLittleDistal")).toBeLessThan(boneSortRank(null));
  expect(boneSortRank(null)).toBe(boneSortRank(undefined));

  const { store } = createTestStore();
  const savedPrefs: Record<string, unknown> = {};
  const backend = createNativeSettingsBackend({
    store,
    getPreferences: () => savedPrefs,
    setPreference: (key, value) => { savedPrefs[key] = value; return { ...savedPrefs }; },
    getEngineSettings: () => ({ values: {}, profiles: { settings: ["default"], user: ["default"] }, mutedChecklist: [] }),
    setEngineSetting: () => ({ values: {}, profiles: { settings: ["default"], user: ["default"] }, mutedChecklist: [] }),
    createProfile: () => ({}),
    deleteProfile: () => ({}),
    setChecklistMuted: () => ({}),
    serialStart: () => ({ ports: [], selection: null, openedPort: null, lines: [] }),
    serialPoll: () => ({ ports: [], selection: null, openedPort: null, lines: [] }),
    serialSendCommand: () => {},
    serialStop: () => {},
    openConfigDirectory: () => {},
    readRawConfig: () => "",
  });

  await backend.set?.("showMountingAngle", false, 1);
  await backend.set?.("showTrackerStatusDetails", true, 1);
  expect(savedPrefs.showMountingAngle).toBe(false);
  expect(savedPrefs.showTrackerStatusDetails).toBe(true);
  await backend.set?.("developerMode", true, 1);
  await backend.set?.("developerMode", false, 1);
  expect(backend.values?.()?.showTrackerStatusDetails).toBe(true);
  expect(backend.values?.()?.showMountingAngle).toBe(false);

  await backend.set?.("homeTableSort", serialized, 1);
  expect(backend.values?.()?.homeTableSort).toBe(serialized);
  expect(parseHomeTableSort(backend.values?.()?.homeTableSort)).toEqual(sort);

  await backend.set?.("dateFormat", "DD.MM.YYYY", 1);
  expect(backend.values?.()?.dateFormat).toBe("DD.MM.YYYY");
  store.dispose();
});

test("Home shows the calibrated mount in rows and cards without the continuous calibration column", async () => {
  const app = await open("./TrackerTableSort.harness.tsx", { width: 960, height: 800, platform: "linux" });
  await app.waitFor("id:tracker-row-0:1 >> text:-179.9 deg");
  expect(app.shows("text:0.0 deg")).toBe(false);
  await app.press("id:home-layout-toggle");
  await app.waitFor("id:tracker-card-0:1 >> text:-179.9 deg");
  await app.press("id:mount-back");
  await app.waitFor("id:tracker-card-0:1 >> text:0.0 deg");
  expect(app.shows("id:tracker-card-1:1 >> text:0.0 deg")).toBe(false);
  await app.press("id:home-layout-toggle");
  await app.waitFor("id:tracker-row-0:1 >> text:0.0 deg");
});

test("Home toggles mounting and firmware details independently without hiding connection state", async () => {
  const app = await open("./TrackerTableSort.harness.tsx", { width: 960, height: 800, platform: "linux" });
  for (const layout of ["row", "card"]) {
    const cell = `id:tracker-${layout}-0:1 >> text:`;
    await app.waitFor(`${cell}-179.9 deg`);
    const height = app.layout(`id:tracker-${layout}-0:1`)!.height;
    await app.press("id:toggle-details");
    await app.waitFor(`${cell}OK · Moving · VQF Rest`);
    const name = app.layout(`${cell}Right foot`)!;
    const angle = app.layout(`${cell}-179.9 deg`)!;
    expect(angle.x).toBeGreaterThan(name.x + name.width);
    expect(angle.y).toBeLessThan(name.y + name.height);
    expect(app.layout(`id:tracker-${layout}-0:1`)!.height).toBe(height);
    expect(app.shows(`${cell}-179.9 deg`)).toBe(true);
    await app.press("id:toggle-angle");
    await app.waitUntil(() => !app.shows(`${cell}-179.9 deg`));
    expect(app.shows(`${cell}OK · Moving · VQF Rest`)).toBe(true);
    await app.press("id:toggle-details");
    await app.waitUntil(() => !app.shows(`${cell}OK · Moving · VQF Rest`));
    expect(app.shows(`${cell}OK`)).toBe(true);
    expect(app.shows(`${cell}-179.9 deg`)).toBe(false);
    await app.press("id:toggle-angle");
    if (layout === "row") await app.press("id:home-layout-toggle");
  }
});

test("TrackerTable renders flat body-order sorting across groups and reverses cleanly", async () => {
  const app = await open("./TrackerTableSort.harness.tsx", { width: 1280, height: 800, platform: "linux" });
  await app.waitFor("text:90%");

  // Default grouped order places GroupA (RightFoot / 90%) above GroupB (Head / 20%).
  expect(app.layout("text:90%")!.y).toBeLessThan(app.layout("text:20%")!.y);

  // Body-part asc flattens groups and sorts Head (20%) before RightFoot (90%).
  await app.press("id:sort-body-asc");
  await app.waitUntil(() => app.layout("text:20%")!.y < app.layout("text:90%")!.y);
  expect(app.layout("text:20%")!.y).toBeLessThan(app.layout("text:90%")!.y);

  // Body-part desc reverses to RightFoot (90%) before Head (20%).
  await app.press("id:sort-body-desc");
  await app.waitUntil(() => app.layout("text:90%")!.y < app.layout("text:20%")!.y);
  expect(app.layout("text:90%")!.y).toBeLessThan(app.layout("text:20%")!.y);

  // Clearing sort restores original group ordering.
  await app.press("id:sort-clear");
  expect(app.layout("text:90%")!.y).toBeLessThan(app.layout("text:20%")!.y);
});

test("Home shows readable receiver model with ID and keeps Receivers section visible in bodyPart sort", async () => {
  const app = await open("./TrackerTableSort.harness.tsx", { width: 1280, height: 800, platform: "linux" });
  const dongleLabel = "SlimeNRF Receiver ProMicro #2EEA292D0E56F7D4";
  const receiverRow = "id:home-receiver-row-2EEA292D0E56F7D4";

  // Default grouped view displays the readable receiver model + ID and hides the bodyPart Receivers section.
  await app.waitFor(`text:${dongleLabel}`);
  expect(app.shows("id:home-body-part-receivers")).toBe(false);

  // Switching to bodyPart sort keeps body-ordered trackers at the top and renders Receivers below them.
  await app.press("id:sort-body-asc");
  await app.waitFor("id:home-body-part-receivers");
  await app.waitFor("id:home-body-part-receivers >> text:devices-receivers");
  await app.waitFor(`${receiverRow} >> text:${dongleLabel}`);
  expect(app.layout("text:20%")!.y).toBeLessThan(app.layout("text:75%")!.y);
  expect(app.layout("text:75%")!.y).toBeLessThan(app.layout("text:90%")!.y);
  expect(app.layout("text:90%")!.y).toBeLessThan(app.layout("id:home-body-part-receivers")!.y);
  expect(app.shows(`${receiverRow} >> label:tracker-connection-collapse`)).toBe(false);
  expect(app.shows(`${receiverRow} >> label:tracker-connection-expand`)).toBe(false);

  // Opening the receiver's live radio metrics chart from the Receivers section works.
  await app.press(`${receiverRow} >> label:tracker-connection-metrics`);
  await app.waitFor("label:home-settings-close");
  await app.press("label:home-settings-close");
  await app.waitUntil(() => !app.shows("label:home-settings-close"));

  // Pressing the receiver pill navigates to the receiver detail route; duplicate wrench icon is removed.
  expect(app.shows("label:tracker-connection-dongle_settings")).toBe(false);
  await app.press(`${receiverRow} >> id:home-receiver-pill-2EEA292D0E56F7D4`);
  await app.waitFor("text:route:/dongle/2EEA292D0E56F7D4");

  // Clearing sort hides the bodyPart Receivers section and restores grouped view.
  await app.press("id:sort-clear");
  await app.waitUntil(() => !app.shows("id:home-body-part-receivers"));
  expect(app.shows(`text:${dongleLabel}`)).toBe(true);
});

const openHomePower = (
  options: Testing.OpenOptions = {},
  params: Record<string, unknown> = {},
) => open("./TrackerTable.test.tsx", {
  platform: "linux",
  width: 1280,
  height: 800,
  ...options,
  host: { params: { homePowerFixture: true, ...params } },
});
const powerDispatched = (app: Testing.App) => JSON.parse(app.storage().powerDispatched ?? "[]");

test("Home receiver quick power buttons render only for online capable receivers and disable with 0 online trackers", async () => {
  const app = await openHomePower();
  const sleepBtn = `id:home-receiver-sleep-${RX_CAPABLE_ID}`;
  const shutdownBtn = `id:home-receiver-shutdown-${RX_CAPABLE_ID}`;
  await app.waitFor(sleepBtn);

  // Online capable receiver shows both buttons positioned to the left of the metrics/settings pill.
  expect(app.shows(shutdownBtn)).toBe(true);
  expect(app.enabled(sleepBtn)).toBe(true);
  expect(app.enabled(shutdownBtn)).toBe(true);
  expect(app.accessibility(sleepBtn)?.label).toBe("home-receiver-sleep-all-tooltip count=2");
  expect(app.accessibility(shutdownBtn)?.label).toBe("home-receiver-shutdown-all-tooltip count=2");
  expect(app.layout(sleepBtn)!.x).toBeLessThan(app.layout(shutdownBtn)!.x);

  // Sleep-only receiver shows only moon (disabled with 0 online trackers), not shutdown.
  expect(app.shows(`id:home-receiver-sleep-${RX_SLEEP_ONLY_ID}`)).toBe(true);
  expect(app.enabled(`id:home-receiver-sleep-${RX_SLEEP_ONLY_ID}`)).toBe(false);
  expect(app.shows(`id:home-receiver-shutdown-${RX_SLEEP_ONLY_ID}`)).toBe(false);

  // Offline, legacy, and non-receiver groups omit quick power buttons completely.
  expect(app.shows(`id:home-receiver-sleep-${RX_OFFLINE_ID}`)).toBe(false);
  expect(app.shows(`id:home-receiver-shutdown-${RX_OFFLINE_ID}`)).toBe(false);
  expect(app.shows(`id:home-receiver-sleep-${RX_LEGACY_ID}`)).toBe(false);
  expect(app.shows(`id:home-receiver-shutdown-${RX_LEGACY_ID}`)).toBe(false);
  expect(app.shows("id:home-receiver-sleep-transport:wifi")).toBe(false);

  // When all trackers sleep or disconnect, the online capable receiver keeps the buttons disabled at 0 online.
  await app.host.send("overview", [
    { ...POWER_SUMMARY_1, rowRevision: 2, status: { kind: "Active", status: "Sleeping" } },
    { ...POWER_SUMMARY_2, rowRevision: 2, status: { kind: "Disconnected" } },
  ]);
  await app.waitUntil(() => !app.enabled(sleepBtn));
  expect(app.shows(sleepBtn)).toBe(true);
  expect(app.shows(shutdownBtn)).toBe(true);
  expect(app.enabled(shutdownBtn)).toBe(false);
  expect(app.accessibility(sleepBtn)?.label).toBe("home-receiver-sleep-all-tooltip count=0");
  expect(app.accessibility(shutdownBtn)?.label).toBe("home-receiver-shutdown-all-tooltip count=0");

  // Also renders consistently in bodyPart Receivers summary section and stays reactive after remount.
  await app.host.send("overview", [POWER_SUMMARY_1, POWER_SUMMARY_2]);
  await app.host.send("mode", "receivers");
  await app.waitFor("id:home-body-part-receivers");
  expect(app.enabled(sleepBtn)).toBe(true);
  expect(app.enabled(shutdownBtn)).toBe(true);
  expect(app.layout(sleepBtn)!.x).toBeLessThan(
    app.layout(`id:home-receiver-row-${RX_CAPABLE_ID} >> label:tracker-connection-metrics`)!.x,
  );
  await app.host.send("overview", [POWER_SUMMARY_1]);
  await app.waitUntil(() => app.accessibility(sleepBtn)?.label === "home-receiver-sleep-all-tooltip count=1");
});

test("Home quick WoM sleep confirms receiver & count/name, ignores cancel, and dispatches enterWomSleep on confirm", async () => {
  const app = await openHomePower();
  const sleepBtn = `id:home-receiver-sleep-${RX_CAPABLE_ID}`;
  await app.waitFor(sleepBtn);

  // Canceling confirmation sends nothing.
  app.onDialog(() => "settings-profiles-cancel");
  await app.press(sleepBtn);
  expect(app.dialogs().at(-1)?.message).toBe(
    `devices-receiver-sleep-all-warning receiver=${RX_CAPABLE_LABEL} count=2`,
  );
  expect(powerDispatched(app)).toEqual([]);

  // Confirming dispatches enterWomSleep for both live wireless targets and shows a receipt.
  app.onDialog(() => "devices-sleep");
  await app.press(sleepBtn);
  await app.waitFor(`id:home-receiver-feedback-${RX_CAPABLE_ID}`);
  expect(app.shows("text:devices-batch-sent-count action=devices-sleep count=2")).toBe(true);
  expect(powerDispatched(app)).toEqual([
    {
      targets: [
        { wireless: { ...POWER_PAIRED_1, receiverSerial: RX_CAPABLE_ID } },
        { wireless: { ...POWER_PAIRED_2, receiverSerial: RX_CAPABLE_ID } },
      ],
      action: "enterWomSleep",
    },
  ]);

  // With one online tracker, confirmation names that tracker and the receiver.
  await app.host.send("overview", [POWER_SUMMARY_1]);
  await app.waitUntil(() => app.accessibility(sleepBtn)?.label === "home-receiver-sleep-all-tooltip count=1");
  app.onDialog(() => "devices-sleep");
  await app.press(sleepBtn);
  expect(app.dialogs().at(-1)?.message).toBe(
    `devices-receiver-sleep-one-warning receiver=${RX_CAPABLE_LABEL} name=Left ankle`,
  );
  expect(powerDispatched(app)).toHaveLength(2);
  expect(powerDispatched(app)[1]).toEqual({
    targets: [{ wireless: { ...POWER_PAIRED_1, receiverSerial: RX_CAPABLE_ID } }],
    action: "enterWomSleep",
  });
});

test("Home quick shutdown shows active-only warning naming receiver, dispatches shutdown on confirm, and surfaces partial errors", async () => {
  const app = await openHomePower();
  const shutdownBtn = `id:home-receiver-shutdown-${RX_CAPABLE_ID}`;
  await app.waitFor(shutdownBtn);

  // Cancel leaves bridge untouched.
  app.onDialog(() => "settings-profiles-cancel");
  await app.press(shutdownBtn);
  expect(app.dialogs().at(-1)?.message).toBe(
    `devices-receiver-shutdown-all-warning receiver=${RX_CAPABLE_LABEL} count=2`,
  );
  expect(powerDispatched(app)).toEqual([]);

  // Confirm dispatches shutdown for both active wireless targets.
  app.onDialog(() => "devices-shutdown");
  await app.press(shutdownBtn);
  await app.waitFor(`id:home-receiver-feedback-${RX_CAPABLE_ID}`);
  expect(app.shows("text:devices-batch-sent-count action=devices-shutdown count=2")).toBe(true);
  expect(powerDispatched(app)).toEqual([
    {
      targets: [
        { wireless: { ...POWER_PAIRED_1, receiverSerial: RX_CAPABLE_ID } },
        { wireless: { ...POWER_PAIRED_2, receiverSerial: RX_CAPABLE_ID } },
      ],
      action: "shutdown",
    },
  ]);

  // Partial failure displays summary + first error and is dismissible.
  await app.host.send("batchMode", "partial");
  await app.press(shutdownBtn);
  await app.waitFor(`id:home-receiver-feedback-dismiss-${RX_CAPABLE_ID}`);
  expect(
    app.shows("text:devices-batch-partial-failure action=devices-shutdown ok=1 total=2 devices-error-timeout"),
  ).toBe(true);
  await app.press(`id:home-receiver-feedback-dismiss-${RX_CAPABLE_ID}`);
  await app.waitUntil(() => !app.shows(`id:home-receiver-feedback-${RX_CAPABLE_ID}`));
});

test("Home quick power aborts with devices-error-changed when targets change during confirmation", async () => {
  const app = await openHomePower({ clock: {} });
  const sleepBtn = `id:home-receiver-sleep-${RX_CAPABLE_ID}`;
  const shutdownBtn = `id:home-receiver-shutdown-${RX_CAPABLE_ID}`;
  await app.waitFor(sleepBtn);

  // Tracker 1 disconnects while the confirmation dialog is open.
  app.onDialog(async () => {
    await app.waitUntil(() => app.accessibility(sleepBtn)?.label === "home-receiver-sleep-all-tooltip count=1");
    return "devices-sleep";
  });
  await app.host.send("nextOverview", [POWER_SUMMARY_2]);
  await app.press(sleepBtn);
  await app.waitFor(`id:home-receiver-feedback-${RX_CAPABLE_ID}`);
  expect(app.shows("text:devices-error-changed")).toBe(true);
  expect(powerDispatched(app)).toEqual([]);

  // Dismissing clears the alert, and going offline during shutdown confirmation also aborts safely.
  await app.press(`id:home-receiver-feedback-dismiss-${RX_CAPABLE_ID}`);
  await app.waitUntil(() => !app.shows(`id:home-receiver-feedback-${RX_CAPABLE_ID}`));
  app.onDialog(async () => {
    await app.waitUntil(() => !app.shows(shutdownBtn));
    return "devices-shutdown";
  });
  await app.host.send("nextSnapshot", {
    ...POWER_INITIAL_SNAPSHOT,
    receivers: POWER_INITIAL_SNAPSHOT.receivers.map((rx) => (
      rx.serial === RX_CAPABLE_ID ? { ...rx, online: false } : rx
    )),
  });
  await app.press(shutdownBtn);
  await app.waitFor(`id:home-receiver-feedback-${RX_CAPABLE_ID}`);
  expect(app.shows("text:devices-error-changed")).toBe(true);
  expect(powerDispatched(app)).toEqual([]);
});

test("createStablePersistentSummaries skips downstream recomputation on pose-only ticks and pauses when inactive", () => {
  const { store, pushOverview } = createTestStore();
  pushOverview({ initial: true, updatedTrackers: [POWER_SUMMARY_1, POWER_SUMMARY_2], removedTrackers: [] });
  const active = signal(true);
  const summaries = createStablePersistentSummaries(store, active);
  let downstreamRuns = 0;
  const activeCount = computed(() => {
    downstreamRuns += 1;
    let count = 0;
    for (const entry of summaries().values()) {
      if (entry.row.status.kind === "Active" && entry.row.status.status === "Ok") count += 1;
    }
    return count;
  });

  expect(activeCount()).toBe(2);
  const runsAfterInit = downstreamRuns;
  const initialMap = summaries();

  // 90 Hz pose/telemetry churn with unchanged identity, status, dongleId, and bone must keep the exact Map reference.
  for (let rev = 2; rev <= 10; rev++) {
    pushOverview({
      initial: false,
      updatedTrackers: [{
        ...POWER_SUMMARY_1,
        rowRevision: rev,
        rotationDeg: [rev, rev * 2, rev * 3],
        rotationXyzw: [0, Math.sin(rev * 0.05), 0, Math.cos(rev * 0.05)],
        accelMps2: [0.1 * rev, 0, 0],
        tps: 90 + (rev % 5),
        batteryPct: 0.85 - rev * 0.001,
      }],
      removedTrackers: [],
    });
  }
  expect(summaries()).toBe(initialMap);
  expect(activeCount()).toBe(2);
  expect(downstreamRuns).toBe(runsAfterInit);

  // Structural status change invalidates downstream once.
  pushOverview({
    initial: false,
    updatedTrackers: [{ ...POWER_SUMMARY_1, rowRevision: 11, status: { kind: "Active", status: "Sleeping" } }],
    removedTrackers: [],
  });
  expect(activeCount()).toBe(1);
  expect(downstreamRuns).toBe(runsAfterInit + 1);

  // Pausing active stops tracking updates until active becomes true again.
  active.set(false);
  expect(activeCount()).toBe(1);
  expect(downstreamRuns).toBe(runsAfterInit + 1);
  pushOverview({
    initial: false,
    updatedTrackers: [{ ...POWER_SUMMARY_1, rowRevision: 12, status: { kind: "Active", status: "Ok" } }],
    removedTrackers: [],
  });
  expect(activeCount()).toBe(1);
  expect(downstreamRuns).toBe(runsAfterInit + 1);

  active.set(true);
  expect(activeCount()).toBe(2);
  expect(downstreamRuns).toBe(runsAfterInit + 2);
  store.dispose();
});

test("Home quick power buttons meet the 48dp touch target minimum on coarse pointer platforms", async () => {
  const app = await openHomePower({ platform: "android", width: 412, height: 915 });
  const sleepBtn = `id:home-receiver-sleep-${RX_CAPABLE_ID}`;
  const shutdownBtn = `id:home-receiver-shutdown-${RX_CAPABLE_ID}`;
  await app.waitFor(sleepBtn);
  const sleepLayout = app.layout(sleepBtn)!;
  const shutdownLayout = app.layout(shutdownBtn)!;
  expect(sleepLayout.width).toBeGreaterThanOrEqual(48);
  expect(sleepLayout.height).toBeGreaterThanOrEqual(48);
  expect(shutdownLayout.width).toBeGreaterThanOrEqual(48);
  expect(shutdownLayout.height).toBeGreaterThanOrEqual(48);
});

test("Home hides SlimeNRF sleep/shutdown quick buttons when dev.dangovr.dangofbt.slimenrf is disabled while keeping navigation, metrics, and non-SlimeNRF receivers intact", async () => {
  const app = await openHomePower({}, { disableSlimeNrf: true, withNonSlimeNrf: true });
  await app.waitFor(`text:${RX_CAPABLE_LABEL}`);

  // SlimeNRF quick power buttons are hidden when the extension is inactive.
  expect(app.shows(`id:home-receiver-sleep-${RX_CAPABLE_ID}`)).toBe(false);
  expect(app.shows(`id:home-receiver-shutdown-${RX_CAPABLE_ID}`)).toBe(false);
  expect(app.shows(`id:home-receiver-sleep-${RX_SLEEP_ONLY_ID}`)).toBe(false);

  // Receiver navigation pill, grouping, and metrics remain intact without duplicate wrench icon.
  expect(app.shows(`id:home-receiver-pill-${RX_CAPABLE_ID}`)).toBe(true);
  expect(app.shows(`text:${RX_CAPABLE_LABEL}`)).toBe(true);
  expect(app.shows("text:Left ankle")).toBe(true);
  expect(app.shows("label:tracker-connection-metrics")).toBe(true);
  expect(app.shows("label:tracker-connection-dongle_settings")).toBe(false);

  // Unassigned trackers surface an inline Assign parts CTA right on the unassigned divider.
  await app.host.send("overview", [
    POWER_SUMMARY_1,
    { ...POWER_SUMMARY_2, rowRevision: 3, assignedBone: null },
    EXT_SUMMARY,
  ]);
  await app.waitFor("id:home-assign-unassigned");
  expect(app.shows("text:home-assign-unassigned-cta")).toBe(true);
  await app.host.send("overview", [POWER_SUMMARY_1, POWER_SUMMARY_2, EXT_SUMMARY]);
  await app.waitUntil(() => !app.shows("id:home-assign-unassigned"));

  // Non-SlimeNRF receivers retain host sleep/shutdown quick buttons.
  const extSleepBtn = `id:home-receiver-sleep-${RX_NON_SLIMENRF_ID}`;
  const extShutdownBtn = `id:home-receiver-shutdown-${RX_NON_SLIMENRF_ID}`;
  expect(app.shows(extSleepBtn)).toBe(true);
  expect(app.shows(extShutdownBtn)).toBe(true);
  expect(app.enabled(extSleepBtn)).toBe(true);
  app.onDialog(() => "devices-sleep");
  await app.press(extSleepBtn);
  await app.waitFor(`id:home-receiver-feedback-${RX_NON_SLIMENRF_ID}`);
  expect(powerDispatched(app)).toEqual([
    {
      targets: [{ wireless: { ...EXT_PAIRED, receiverSerial: RX_NON_SLIMENRF_ID } }],
      action: "enterWomSleep",
    },
  ]);

  // Enabling SlimeNRF Manager restores SlimeNRF Home quick buttons reactively, and disabling hides them again.
  await app.host.send("slimeNrfEnabled", true);
  await app.waitFor(`id:home-receiver-sleep-${RX_CAPABLE_ID}`);
  expect(app.shows(`id:home-receiver-shutdown-${RX_CAPABLE_ID}`)).toBe(true);
  expect(app.enabled(`id:home-receiver-sleep-${RX_CAPABLE_ID}`)).toBe(true);

  await app.host.send("slimeNrfEnabled", false);
  await app.waitUntil(() => !app.shows(`id:home-receiver-sleep-${RX_CAPABLE_ID}`));
  expect(app.shows(`id:home-receiver-shutdown-${RX_CAPABLE_ID}`)).toBe(false);
  expect(app.shows(extSleepBtn)).toBe(true);
});

test("Home quick shutdown dispatches nothing if Home unmounts or SlimeNRF Manager disposes during confirmation, and surfaces full-failure and thrown errors", async () => {
  const sleepBtn = `id:home-receiver-sleep-${RX_CAPABLE_ID}`;
  const shutdownBtn = `id:home-receiver-shutdown-${RX_CAPABLE_ID}`;
  const feedbackId = `id:home-receiver-feedback-${RX_CAPABLE_ID}`;
  const dismissId = `id:home-receiver-feedback-dismiss-${RX_CAPABLE_ID}`;

  // 1. Unmounting Home while the shutdown confirmation dialog is open must dispatch ZERO batch commands.
  const unmountApp = await openHomePower({ clock: {} });
  await unmountApp.waitFor(shutdownBtn);
  unmountApp.onDialog(async () => {
    await unmountApp.waitUntil(() => !unmountApp.shows(shutdownBtn));
    return "devices-shutdown";
  });
  await unmountApp.host.send("nextVisible", false);
  await unmountApp.press(shutdownBtn);
  expect(unmountApp.dialogs()).toHaveLength(1);
  expect(powerDispatched(unmountApp)).toEqual([]);

  // 2. Disposing SlimeNRF Manager while Home confirmation is open must also dispatch ZERO batch commands.
  const disposeApp = await openHomePower({ clock: {} });
  await disposeApp.waitFor(shutdownBtn);
  disposeApp.onDialog(async () => {
    await disposeApp.waitUntil(() => !disposeApp.shows(shutdownBtn));
    return "devices-shutdown";
  });
  await disposeApp.host.send("nextSlimeNrfEnabled", false);
  await disposeApp.press(shutdownBtn);
  expect(disposeApp.dialogs()).toHaveLength(1);
  expect(powerDispatched(disposeApp)).toEqual([]);

  // 3. Full batch failure and thrown errors surface dismissible alert feedback.
  const errorApp = await openHomePower();
  await errorApp.waitFor(shutdownBtn);
  errorApp.onDialog(() => "devices-shutdown");
  await errorApp.host.send("batchMode", "fail");
  await errorApp.press(shutdownBtn);
  await errorApp.waitFor(dismissId);
  expect(errorApp.shows("text:devices-error-rejected")).toBe(true);
  expect(errorApp.accessibility(`${feedbackId} >> role:alert`)?.name).toContain("devices-error-rejected");
  await errorApp.press(dismissId);
  await errorApp.waitUntil(() => !errorApp.shows(feedbackId));

  errorApp.onDialog(() => "devices-sleep");
  await errorApp.host.send("batchMode", "throw");
  await errorApp.press(sleepBtn);
  await errorApp.waitFor(dismissId);
  expect(errorApp.shows("text:devices-error-timeout")).toBe(true);
  expect(errorApp.accessibility(`${feedbackId} >> role:alert`)?.name).toContain("devices-error-timeout");
  await errorApp.press(dismissId);
  await errorApp.waitUntil(() => !errorApp.shows(feedbackId));
});

test("Home quick actions deduplicate target lookups across tooltip/disabled and skip downstream recomputation on pose-only churn", () => {
  const overviewRef: { current: ((delta: OverviewDelta) => void) | null } = { current: null };
  const deviceMgmtBridge: Partial<DeviceManagementBridge> = {
    async inspect() { return POWER_INITIAL_SNAPSHOT; },
    onSnapshot(listener) {
      listener(POWER_INITIAL_SNAPSHOT);
      return () => {};
    },
  };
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
    format: (_locale, key, args) => {
      if (!args || Object.keys(args).length === 0) return key;
      return `${key} ${Object.entries(args).map(([k, v]) => `${k}=${String(v)}`).join(" ")}`;
    },
    formatRich: (_locale, key) => [{ kind: "Text", text: key }],
    deviceMgmt: deviceMgmtBridge as DeviceManagementBridge,
  };
  const store = createEngineStore(bridge);
  overviewRef.current?.({
    initial: true,
    profileEpoch: 1,
    updatedTrackers: [POWER_SUMMARY_1, POWER_SUMMARY_2],
    removedTrackers: [],
    dongles: [{ id: RX_CAPABLE_ID, connected: true, pairedCount: 2 }],
  });

  const baseDevices = createPluginHostDevices(store);
  let resolveTargetCalls = 0;
  const spiedDevices = {
    ...baseDevices,
    resolveWirelessTrackerTarget: (receiverSerial: string, persistentId: string) => {
      resolveTargetCalls += 1;
      return baseDevices.resolveWirelessTrackerTarget!(receiverSerial, persistentId);
    },
  };
  const pluginHost: DangoFbtPluginApi = {
    apiVersion: PLUGIN_HOST_API_VERSION,
    platform: createPluginHostPlatform(),
    store: createPluginHostStore(store),
    ui: createPluginUiHost(),
    i18n: createPluginHostI18n(store),
    devices: spiedDevices,
    registerDonglePanel,
    registerTrackerPanel,
    registerSettingsPanel,
    registerNavPage,
    registerDevicesWorkspaceTab,
    registerFirmwarePanel,
    registerReceiverMenuAction,
    registerReceiverQuickAction,
    registerTrackerMenuAction,
    registerQuickCommand,
    unregister: unregisterPluginPanel,
  };

  const disposeOfficial = registerOfficialPluginId(SLIMENRF_EXTENSION_ID);
  const dispose = registerSlimeNrfRemoteControlPanels(pluginHost, SLIMENRF_EXTENSION_ID);
  try {
    const sleepAction = receiverQuickPluginActions().find((a) => a.id === `${SLIMENRF_EXTENSION_ID}.home-sleep-all`)!;
    expect(sleepAction).toBeDefined();
    const dongle = {
      id: RX_CAPABLE_ID,
      connected: true,
      capabilities: summarizeReceiverCapabilities(POWER_INITIAL_SNAPSHOT.receivers[0]!.capabilities),
    };

    let downstreamRuns = 0;
    const summaryView = computed(() => {
      downstreamRuns += 1;
      const tip = typeof sleepAction.tooltip === "function" ? sleepAction.tooltip(dongle) : sleepAction.tooltip;
      const disabled = Boolean(sleepAction.disabled?.(dongle));
      return `${tip}|${disabled}`;
    });

    // Both tooltip() and disabled() share ONE computation (2 paired trackers -> 2 target resolutions, NOT 4).
    expect(summaryView()).toBe("home-receiver-sleep-all-tooltip count=2|false");
    expect(resolveTargetCalls).toBe(2);
    const runsAfterInit = downstreamRuns;

    // Pose-only updates with unchanged online/slot/RF target must not trigger downstream recomputation.
    for (let rev = 2; rev <= 10; rev++) {
      overviewRef.current?.({
        initial: false,
        updatedTrackers: [{
          ...POWER_SUMMARY_1,
          rowRevision: rev,
          rotationDeg: [rev, rev * 2, rev * 3],
          tps: 90 + (rev % 5),
          batteryPct: 0.85 - rev * 0.001,
        }],
        removedTrackers: [],
      });
    }
    expect(summaryView()).toBe("home-receiver-sleep-all-tooltip count=2|false");
    expect(downstreamRuns).toBe(runsAfterInit);

    // Structural change (tracker goes to sleep) invalidates downstream once.
    overviewRef.current?.({
      initial: false,
      updatedTrackers: [{ ...POWER_SUMMARY_1, rowRevision: 11, status: { kind: "Active", status: "Sleeping" } }],
      removedTrackers: [],
    });
    expect(summaryView()).toBe("home-receiver-sleep-all-tooltip count=1|false");
    expect(downstreamRuns).toBe(runsAfterInit + 1);
  } finally {
    dispose();
    disposeOfficial();
    store.dispose();
  }
});

test("Home receiver telemetry button opens a full-height dialog with visible radio charts", async () => {
  const app = await open("./TrackerTable.test.tsx", {
    width: 1200,
    height: 760,
    platform: "linux",
    reducedMotion: true,
    host: { params: { homePowerFixture: true } },
  });
  await app.host.send("mode", "receivers");
  const chartBtn = `id:home-receiver-chart-${RX_CAPABLE_ID}`;
  await app.waitFor(chartBtn);
  await app.press(chartBtn);
  await app.waitFor("id:home-receiver-chart-dialog");
  await app.waitFor("id:home-receiver-chart-scroll");
  await app.waitFor("text:charts-radio_rssi_loss");
  const dialog = app.layout("id:home-receiver-chart-dialog")!;
  const scroll = app.layout("id:home-receiver-chart-scroll")!;
  expect(dialog.height).toBeGreaterThanOrEqual(500);
  expect(scroll.height).toBeGreaterThanOrEqual(400);
});
}
