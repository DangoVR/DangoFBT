import { cleanup, effect, host, mount, nativeModule, signal, Storage, Text } from "nsh";
import { Window } from "nsh/desktop";
import type * as Testing from "nsh/test";
import activateSlimeNrfDevTools from "../../../extensions/slimenrf-devtools/index";
import activateSlimeNrfManager from "../../../extensions/slimenrf-manager/index";
import { getPlatformCapabilities } from "../../lib/platformCapabilities";
import {
  createPluginHostDevices,
  createPluginHostDevTools,
  createPluginHostI18n,
  createPluginHostPlatform,
  createPluginHostStore,
  PLUGIN_HOST_API_VERSION,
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
  SLIMENRF_DEVTOOLS_EXTENSION_ID,
  SLIMENRF_EXTENSION_ID,
  unregisterPluginByOwner,
  unregisterPluginPanel,
  type DangoFbtPluginApi,
  type PluginTrackerContext,
} from "../../lib/plugins";
import { createPluginUiHost } from "../../lib/pluginUi";
import {
  createDeviceManagementController, createDevToolsController, persistentTrackerId, trackerKeyId,
  type CalibrationSessionSnapshot, type DeviceManagementBridge, type DeviceManagementSnapshot,
  type DevToolsBridge, type DongleSummary, type EngineStore, type PairedTrackerNotice,
  type ReceiverManagementSnapshot, type TrackerManagementSnapshot, type TrackerSummary, type Translate,
} from "../../store";
import { createTestStore } from "../../test/fixtures/engineStore";
import { applyDangoFbtTheme, DANGOFBT_THEMES } from "../../themes/presets";
import { DevicesWorkspacePage, type DevicesWorkspaceTab } from "./DevicesWorkspacePage";
import { capabilityAvailabilityReasonKey, formatActionError, formatRfAddr } from "./deviceHelpers";

const receiver: ReceiverManagementSnapshot = {
  serial: "RX42", online: true, firmwareVersion: "1.4.8", pairing: "idle", rssiScan: "idle",
  channel: { currentChannel: 12, autoChannel: false, onlineTrackers: 1 },
  capabilities: {
    family: "slimeNrfCustom", pairing: { fullBinary: { maxSlots: 20 } },
    channel: { coordinatedAll: { min: 2, max: 80 } }, rssiScan: "available", autoChannel: "available",
    channels: { mainHidOut: true, hidConsole: true, cdcSerial: false, remoteForwarded: false },
    trackerEvents: true, firmwareUpdate: "none",
    actions: { reboot: true, enterDfu: true, clearAllPairings: true, relayDiag: true },
    remoteTrackerCommands: {
      identify: true, unpair: false, scanImu: true, fusionReset: true, calZro: true, calAccel: true,
      calGyroSens: true, magToggle: true, magCal: true, magAuto: true, tcalSettings: true, tcalHeat: true,
      resetScopes: true, enterDfuUf2: true, enterDfuBle: true, womSleep: true, womTimeout: true, shutdown: true, reboot: true,
      testMode: true, tdma: true, meow: true,
    },
  },
};
const paired: PairedTrackerNotice = { persistentId: "hid:00010203ABCE", rfAddr: [0, 1, 2, 3, 171, 206], slot: 4 };
const tracker: TrackerManagementSnapshot = {
  persistentId: paired.persistentId, online: true, firmwareVersion: "1.4.3", batteryPct: 86, rssiDbm: -47,
  target: { wireless: { ...paired, receiverSerial: receiver.serial } },
  capabilities: {
    family: "slimeNrfCustom", link: { wirelessViaReceiver: { receiverSerial: receiver.serial, slot: paired.slot } },
    identify: true, forget: true, unpair: false, scanImu: true, wifiProvisioning: false,
    power: { womSleep: true, womTimeout: true, shutdown: true, reboot: true },
    calibrations: {
      zro: "available", accel18pose: "available", gyroSensAuto: "available", gyroSensManual: "available",
      magCal: "unsupported", magToggle: "unsupported", magOnline: "unsupported", tcalSettings: "unsupported",
      tcalHeat: "requiresWiredUsb", tcalDumpChart: "requiresWiredUsb",
    },
    resets: { zro: true, acc: true, bat: true, mag: false, tcal: true, fusion: true, factoryReset: false },
    firmwareUpdate: { esbApp: true, esbBootloader: true, uf2: "requiresWiredUsb", espSerial: "unsupported", espArduinoOta: "unsupported" },
    enterDfu: { uf2: true, ble: false },
    debug: { testMode: true, tdma: true, meow: true },
  },
};
const live: TrackerSummary = {
  key: { slot: 1, generation: 1 }, rowRevision: 1, dongleId: receiver.serial, tps: 100,
  identity: { kind: "Persistent", hardwareId: { kind: "HidRadio", wirelessAddr: paired.rfAddr } },
  status: { kind: "Active", status: "Ok" },
};
const other: PairedTrackerNotice = { persistentId: "hid:00010203ABCF", rfAddr: [0, 1, 2, 3, 171, 207], slot: 5 };
const second: TrackerManagementSnapshot = {
  ...tracker, persistentId: other.persistentId, target: { wireless: { ...other, receiverSerial: receiver.serial } },
  capabilities: { ...tracker.capabilities, link: { wirelessViaReceiver: { receiverSerial: receiver.serial, slot: other.slot } } },
};
const otherLive: TrackerSummary = {
  ...live, key: { slot: 2, generation: 1 },
  identity: { kind: "Persistent", hardwareId: { kind: "HidRadio", wirelessAddr: other.rfAddr } },
};
const empty: DeviceManagementSnapshot = { receivers: [], trackers: [], untrackedDevices: [] };
const inventory: DeviceManagementSnapshot = { ...empty, receivers: [receiver], trackers: [tracker] };
const active: ReceiverManagementSnapshot = {
  ...receiver, pairing: { active: { receiverSerial: receiver.serial, targetCount: null, startedAtMs: 15, newlyPaired: [paired] } },
};
const scan = {
  currentChannel: 35, channelRange: [2, 80], excludedChannels: [7],
  samples: [{ channel: 12, peakDbm: -36 }, { channel: 35, peakDbm: -94 }],
} as const;

function Fixture() {
  applyDangoFbtTheme(host.params.light ? "hanami" : "dango-dark", { uiScalePercent: host.params.large ? 150 : 100 });
  const tab = signal<DevicesWorkspaceTab>("overview");
  const developer = signal(false);
  const trackers = signal<readonly TrackerSummary[]>([live]);
  const dongles = signal<readonly DongleSummary[]>([]);
  const velocities = signal<Record<string, number>>({});
  cleanup(host.on<readonly DongleSummary[]>("dongles", (rows) => dongles.set(rows)));
  cleanup(host.on<readonly TrackerSummary[]>("trackers", (rows) => trackers.set(rows)));
  cleanup(host.on<readonly TrackerSummary[]>("nextTrackers", (rows) => setTimeout(() => trackers.set(rows), 1000)));
  cleanup(host.on<boolean>("developer", (enabled) => developer.set(enabled)));
  cleanup(host.on<Record<string, number>>("velocities", (next) => velocities.set(next)));
  let inspections = 0;
  const actions: unknown[] = [];
  const record = (action: unknown) => {
    actions.push(action);
    return Storage.setItem("actions", JSON.stringify(actions));
  };
  let operationsActive = false;
  let firmwareReads = 0;
  let session: CalibrationSessionSnapshot;
  const bridge: Partial<DeviceManagementBridge> = {
    async startCalibration(target, kind) {
      session = {
        sessionId: 42, target, kind, stage: "accepted", observing: true,
        evidence: { writeReceipt: true, trackerAccepted: true, applied: false, storageWarning: false, details: [] },
      };
      return session;
    },
    async pollCalibration(id) {
      await record({ poll: id });
      const running = session.stage === "accepted" ? { phase: 7, detail: 8 } : { phase: 11, detail: 0 };
      session = { ...session, stage: { running }, observing: operationsActive };
      return session;
    },
    async firmwareJobs() { return []; },
    async hasActiveFirmwareJobs() {
      await record("firmware");
      if (host.params.retryFirmware && firmwareReads++ === 0) throw new Error("device response timed out");
      return operationsActive;
    },
    async inspect() {
      if (host.params.retry && inspections++ === 0) throw new Error("device response timed out");
      return host.params.empty ? empty : inventory;
    },
    onSnapshot(listener) {
      if (host.params.cached) listener(empty);
      return host.on<DeviceManagementSnapshot>("snapshot", listener);
    },
    async executeAction(action) {
      await record(action);
      if (host.params.failAction) throw new Error("device response timed out");
      if ("receiver" in action) {
        const command = action.receiver.action;
        if (host.params.delayStop && command === "stopPairing") {
          const stopped = await new Promise<boolean>((resolve) => {
            const stop = host.on<boolean>("stopResult", (result) => { stop(); resolve(result); });
          });
          if (!stopped) throw new Error("timedOut");
          return "complete";
        }
        if (typeof command === "object") {
          const ack = host.params.delayStart && "startPairing" in command ? "ack"
            : host.params.delayChannel && ("setChannel" in command || "clearChannel" in command) ? "channelAck" : null;
          if (ack) await new Promise<void>((resolve) => {
            const stop = host.on(ack, () => { stop(); resolve(); });
          });
        }
      }
      return host.params.accepted ? "accepted" : "dispatched";
    },
    async executeBatchActions(targets, action) {
      await record({ targets, action });
      return targets.map(() => ({ Ok: "dispatched" }));
    },
  };
  const controller = createDeviceManagementController(bridge as DeviceManagementBridge);
  cleanup(controller.dispose);
  const visible = signal(true);
  const returnContext = signal(
    host.params.returnContext
      ? { route: "/tracker/1/1" as const, label: String(host.params.returnContext) }
      : null,
  );
  const pluginContextsSeen: PluginTrackerContext[] = [];
  let pluginOwner: string | null = null;
  cleanup(() => {
    if (pluginOwner) unregisterPluginByOwner(pluginOwner);
  });
  cleanup(host.on("unmount", () => visible.set(false)));
  cleanup(host.on<string>("enablePluginTrackerActions", (owner) => {
    if (pluginOwner) unregisterPluginByOwner(pluginOwner);
    pluginOwner = owner;
    registerTrackerMenuAction({
      id: `${owner}.any`,
      pluginId: owner,
      label: "Any Tracker Action",
      testID: "plugin-trk-any",
      matches: (ctx) => {
        pluginContextsSeen.push(ctx);
        void Storage.setItem("pluginContexts", JSON.stringify(pluginContextsSeen));
        return true;
      },
      onRun: (ctx) => {
        void record({
          pluginAction: "any",
          key: ctx.key,
          persistentId: ctx.persistentId,
          link: ctx.capabilities?.link,
        });
      },
    });
    registerTrackerMenuAction({
      id: `${owner}.usb`,
      pluginId: owner,
      label: "Direct USB Plugin Action",
      testID: "plugin-trk-usb",
      matches: (ctx) => ctx.capabilities?.link === "directUsb",
      onRun: (ctx) => {
        void record({
          pluginAction: "usb",
          key: ctx.key,
          persistentId: ctx.persistentId,
          link: ctx.capabilities?.link,
        });
      },
    });
    registerTrackerMenuAction({
      id: `${owner}.fail`,
      pluginId: owner,
      label: "Failing Tracker Action",
      testID: "plugin-trk-fail",
      onRun: async () => {
        throw new Error("device response timed out");
      },
    });
  }));
  cleanup(host.on<boolean>("operations", (active) => {
    operationsActive = active;
    if (active) {
      void controller.startCalibration(tracker.target!, "accel18Pose");
      void controller.refreshFirmwareJobs().catch(() => undefined);
    }
  }));
  const labels: Record<string, string> = {
    "devices-channel-invalid-range": "Enter a whole number from { $min } to { $max }.",
    ...host.params.labels as Record<string, string>,
  };
  const t: Translate = (key, args) => labels[key]?.replace(/\{ \$(\w+) \}/g, (_, name) => String(args?.[name]))
    ?? [key, ...Object.values(args ?? {})].join(" ");
  const devToolsBridge: DevToolsBridge = {
    async queryHidLog() { return { entries: [], total: 0, dropped: 0, recording: false }; },
    async exportHidLogRecent() { return { records: 0, reports: 0, bytes: 0, dropped: 0, sources: 0 }; },
    async startHidLogRecording() {},
    async stopHidLogRecording() { return { records: 0, reports: 0, bytes: 0, dropped: 0, sources: 0 }; },
    async listRawCaptureSources() { return []; },
    async startRawCapture() { return { sampleCount: 0, tracks: [], warnings: [], error: null }; },
    async pollRawCapture() { return { sampleCount: 0, tracks: [], warnings: [], error: null }; },
    async stopRawCapture() { return { path: "", sampleCount: 0, trackCount: 0, warnings: [] }; },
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
  const devToolsController = createDevToolsController(devToolsBridge);
  const testStore = createTestStore();
  cleanup(() => testStore.store.dispose());
  effect(() => {
    testStore.pushOverview({
      initial: true,
      profileEpoch: 1,
      updatedTrackers: trackers(),
      removedTrackers: [],
      dongles: dongles(),
    });
  });
  const engineStore: EngineStore = {
    ...testStore.store,
    t,
    deviceMgmt: controller,
    devTools: devToolsController,
  };
  const slimeNrfEnabled = signal(!host.params.disableSlimeNrf);
  const metadata = {
    dongles: { RX42: { customName: "Desk receiver" } },
    trackers: { [paired.persistentId]: { customName: "Left ankle" } },
  };
  const platformCaps = getPlatformCapabilities();
  const pluginHost: DangoFbtPluginApi = {
    apiVersion: PLUGIN_HOST_API_VERSION,
    platform: createPluginHostPlatform(platformCaps),
    store: createPluginHostStore(engineStore),
    ui: createPluginUiHost(),
    i18n: createPluginHostI18n(engineStore),
    devices: createPluginHostDevices(engineStore, {
      openCalibrationFor: (id) => void record({ calibration: id }),
      openFirmwareFor: (id) => void record({ firmware: id }),
      trackerDisplayName: (id) => (id === paired.persistentId ? "Left ankle" : id),
      receiverDisplayName: (serial) => (serial === receiver.serial ? "Desk receiver" : serial),
      deviceMetadata: () => metadata,
      trackerKey: (id) => {
        const match = trackers().find((row) => persistentTrackerId(row) === id);
        return match ? trackerKeyId(match.key) : null;
      },
      trackerVelocity: (id) => velocities()[id] ?? 0,
    }),
    ...(platformCaps.developerRawTools
      ? { devtools: createPluginHostDevTools(devToolsController, () => developer()) }
      : {}),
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
  const activateSlimeNrf = () => activateSlimeNrfManager(pluginHost);
  const disposeSlimeNrfOfficial = registerOfficialPluginId(SLIMENRF_EXTENSION_ID);
  const disposeDevToolsOfficial = registerOfficialPluginId(SLIMENRF_DEVTOOLS_EXTENSION_ID);
  let disposeSlimeNrf: (() => void) | null = slimeNrfEnabled() ? activateSlimeNrf() : null;
  const disposeDevTools = activateSlimeNrfDevTools(pluginHost);
  cleanup(host.on<boolean>("slimeNrfEnabled", (enabled) => {
    slimeNrfEnabled.set(enabled);
    if (!enabled && disposeSlimeNrf) {
      disposeSlimeNrf();
      disposeSlimeNrf = null;
    } else if (enabled && !disposeSlimeNrf) {
      disposeSlimeNrf = activateSlimeNrf();
    }
  }));
  function performHotReload() {
    const previous = disposeSlimeNrf;
    slimeNrfEnabled.set(true);
    disposeSlimeNrf = activateSlimeNrf();
    previous?.();
    void Storage.setItem("hotReloaded", "true");
  }
  cleanup(host.on("hotReloadSlimeNrf", performHotReload));
  cleanup(host.on("nextHotReloadSlimeNrf", () => {
    setTimeout(performHotReload, 1000);
  }));
  cleanup(() => {
    disposeDevTools();
    disposeSlimeNrf?.();
    disposeDevToolsOfficial();
    disposeSlimeNrfOfficial();
  });
  return (
    <If when={visible()}>
      <DevicesWorkspacePage
        controller={controller} t={t} trackers={trackers()} dongles={dongles()} developerMode={developer()}
        velocityFor={(id) => velocities()[id] ?? 0}
        metadata={metadata}
        activeTab={tab()} onTabChange={(value) => tab.set(value)}
        onOpenDongle={(id) => void record({ dongle: id })} onOpenTracker={(id) => void record({ tracker: id })}
        onOpenConsole={() => void record("console")} onOpenWifiConnect={() => void record("wifi")}
        onOpenRemoteReceivers={() => void record("remote")} onStartCalibrationFor={(id) => void record({ calibration: id })}
        onOpenFirmwareFor={(id) => void record({ firmware: id })}
        returnContext={returnContext()}
        onReturnToDetail={() => void record({ returnTo: returnContext()?.route })}
        onDismissReturnContext={() => returnContext.set(null)}
        renderFirmware={() => <Text>Firmware content</Text>}
      />
    </If>
  );
}

// The fixture opens this same entry in an app VM, where the test runner module isn't registered.
if (host.params.devicesFixture) {
  mount(() => <Window id="main" title="Devices"><Fixture /></Window>);
} else {
  const { expect, open, test } = nativeModule<typeof Testing>("nsh/test");
  const workspace = (params: Record<string, unknown> = {}, mobile = false, options: Testing.OpenOptions = {}) => open("./DevicesOverview.test.tsx", {
    platform: mobile ? "android" : "linux", width: mobile ? 390 : 1024, height: 1280, ...options,
    host: { params: { ...params, devicesFixture: true } },
  });
  const commands = (app: Testing.App) => JSON.parse(app.storage().actions ?? "[]");
  const update = (app: Testing.App, rx: ReceiverManagementSnapshot) => app.host.send("snapshot", { ...inventory, receivers: [rx] });
  const pairedPluginAction = (name: string, id: string) =>
    `id:devices-plugin-tracker-${SLIMENRF_EXTENSION_ID}.tracker-${name}-${id}`;
  const rxMaintAction = (action: string, serial = receiver.serial) =>
    `id:devices-plugin-rx-${SLIMENRF_EXTENSION_ID}.rx-${action}-${serial}`;
  async function openBatchDialog(app: Testing.App, serial = receiver.serial) {
    await app.press(`id:devices-more-${serial}`);
    await app.press(rxMaintAction("batch-commands", serial));
    await app.waitFor("id:receiver-batch-dialog");
  }
  async function openBatchAdvanced(app: Testing.App) {
    if (!app.shows("id:batch-advanced-content")) {
      await app.press("devices-batch-advanced-section");
    }
  }

  test("Custom SlimeNRF exposes only live command targets and confirms clearing pairings", async () => {
    const app = await workspace();
    await app.waitFor("Desk receiver");
    expect(app.shows("id:devices-beta-badge")).toBe(true);
    expect(app.shows("id:devices-beta-notice")).toBe(false);
    expect(app.shows("Left ankle")).toBe(true);
    expect(app.shows("1.4.8")).toBe(true);
    expect(app.shows("devices-family-custom")).toBe(true);
    expect(app.shows("id:devices-pair-RX42")).toBe(true);
    await app.press("id:devices-details-RX42");
    await app.press(`id:devices-tracker-details-${paired.persistentId}`);
    await app.press("id:devices-identify-all-RX42");
    app.onDialog(() => "devices-sleep");
    await app.press("id:devices-sleep-all-RX42");
    expect(app.dialogs().at(-1)?.message).toContain("devices-sleep-warning Left ankle");
    expect(commands(app)).toEqual([
      { dongle: "RX42" }, { tracker: paired.persistentId },
      { targets: [tracker.target], action: "identify" }, { targets: [tracker.target], action: "enterWomSleep" },
    ]);
    expect(app.shows("id:slimenrf-rx-more-RX42")).toBe(false);
    await app.press("id:devices-more-RX42");
    for (const action of ["reboot", "enterDfu", "relayDiagnostics", "clearAllPairings"]) {
      expect(app.shows(rxMaintAction(action))).toBe(true);
    }
    app.onDialog(() => "settings-profiles-cancel");
    await app.press(rxMaintAction("clearAllPairings"));
    expect(app.dialogs().at(-1)?.message).toContain("RX42");
    expect(commands(app)).toHaveLength(4);
    app.onDialog(() => "devices-clear-all");
    await app.press("id:devices-more-RX42");
    await app.press(rxMaintAction("clearAllPairings"));
    expect(commands(app)[4]).toEqual({ receiver: { receiverSerial: "RX42", action: "clearAllPairings" } });
    await app.press("id:devices-channel-RX42");
    expect(app.shows("id:devices-scan-start")).toBe(true);
  });

  test("Sleep All confirms the eligible tracker by name or the eligible group by count", async () => {
    const app = await workspace();
    await app.host.send("snapshot", { ...inventory, trackers: [tracker, second] });
    const sleeping = { ...otherLive, status: { kind: "Active", status: "Sleeping" } };
    await app.host.send("trackers", [live, sleeping]);
    expect(app.shows("devices-identify-all 1")).toBe(true);
    expect(app.shows("devices-sleep-all 1")).toBe(true);
    for (const [row, awake] of [[paired, true], [other, false]] as const) {
      expect(app.enabled(`id:devices-paired-identify-${row.persistentId}`)).toBe(awake);
      await app.press(`id:devices-paired-more-${row.persistentId}`);
      expect(app.enabled(pairedPluginAction("sleep", row.persistentId))).toBe(awake);
      await app.keyboard.press("escape");
    }
    await app.press("id:devices-identify-all-RX42");
    await app.press("id:devices-sleep-all-RX42");
    expect(app.dialogs().at(-1)?.message).toContain("devices-sleep-warning Left ankle");
    expect(commands(app)).toEqual([{ targets: [tracker.target], action: "identify" }]);
    for (const rows of [
      [sleeping, { ...live, status: { kind: "Active", status: "TimedOut" } }],
      [{ ...live, status: { kind: "Disconnected" } }], [],
    ]) {
      await app.host.send("trackers", rows);
      expect(app.enabled("id:devices-identify-all-RX42")).toBe(false);
      expect(app.enabled("id:devices-sleep-all-RX42")).toBe(false);
      expect(app.shows("devices-online-count 0")).toBe(true);
    }
    await app.host.send("trackers", [live, otherLive]);
    await app.press("id:devices-sleep-all-RX42");
    expect(app.dialogs().at(-1)?.message).toContain("devices-sleep-all-warning 2");
    expect(commands(app)).toHaveLength(1);
    app.onDialog(() => "devices-sleep");
    await app.press("id:devices-sleep-all-RX42");
    expect(commands(app)[1]).toEqual({ targets: [tracker.target, second.target], action: "enterWomSleep" });
  });

  test("Sleep All rejects a changed target during single and group confirmation", async () => {
    const app = await workspace({}, false, { clock: {} });
    await app.host.send("snapshot", { ...inventory, trackers: [tracker, second] });
    app.onDialog(async () => {
      await app.waitUntil(() => !app.shows(`id:devices-tracker-details-${paired.persistentId}`));
      return "devices-sleep";
    });
    for (const rows of [[live], [live, otherLive]]) {
      await app.host.send("trackers", rows);
      await app.host.send("nextTrackers", [otherLive]);
      await app.press("id:devices-sleep-all-RX42");
      expect(app.shows("devices-error-changed")).toBe(true);
      expect(commands(app)).toEqual([]);
    }
    expect(app.dialogs()).toHaveLength(2);
  });

  test("Details follows engine keys while wireless commands also require a matching radio target", async () => {
    const app = await workspace();
    const details = `id:devices-tracker-details-${paired.persistentId}`;
    const identify = `id:devices-paired-identify-${paired.persistentId}`;
    for (const rows of [[], [{ ...live, dongleId: "RX99" }]]) {
      await app.host.send("trackers", rows);
      expect(app.shows(details)).toBe(false);
      expect(app.enabled("id:devices-identify-all-RX42")).toBe(false);
    }
    await app.host.send("trackers", [live]);
    await app.host.send("snapshot", { ...inventory, trackers: [{
      ...tracker, target: { wireless: { ...paired, receiverSerial: receiver.serial, slot: paired.slot + 1 } },
    }] });
    expect(app.enabled(identify)).toBe(false);
    expect(app.enabled("id:devices-sleep-all-RX42")).toBe(false);
    await app.press(details);
    expect(commands(app)).toEqual([{ tracker: paired.persistentId }]);
    const direct = { ...tracker, capabilities: { ...tracker.capabilities, link: { directUsb: { portId: "usb" } } } };
    await app.host.send("snapshot", { ...empty, trackers: [direct] });
    expect(app.shows(details)).toBe(true);
    await app.host.send("trackers", []);
    expect(app.shows(details)).toBe(false);
  });

  test("V3 Details uses the engine dongle ID while Identify keeps the USB receiver serial", async () => {
    const app = await workspace();
    const dongleId = "engine-RX42";
    const rx = { ...receiver, dongleId, capabilities: { ...receiver.capabilities, family: "slimeNrfV3", pairing: "clearOnlyV3" } };
    const persistentId = "hid:00010203ABCE0405";
    const target = { wireless: { ...paired, persistentId, receiverSerial: receiver.serial } };
    await app.host.send("snapshot", { ...inventory, receivers: [rx], trackers: [{ ...tracker, persistentId, target }] });
    await app.host.send("trackers", [{
      ...live, dongleId, identity: { kind: "Persistent", hardwareId: { kind: "HidRadioV3", hardwareId: [...paired.rfAddr, 4, 5] } },
    }]);
    expect(app.shows("devices-online-count 1")).toBe(true);
    await app.press("id:devices-details-RX42");
    await app.press(`id:devices-tracker-details-${persistentId}`);
    await app.press(`id:devices-paired-identify-${persistentId}`);
    await app.press("id:devices-identify-all-RX42");
    expect(commands(app)).toEqual([
      { dongle: dongleId }, { tracker: persistentId }, { tracker: { target, action: "identify" } }, { targets: [target], action: "identify" },
    ]);
  });

  test("Tracker menu shortcuts use the persistent ID and receiver firmware uses the serial", async () => {
    const app = await workspace();
    expect(app.shows("id:devices-firmware-RX42")).toBe(false);
    await update(app, { ...receiver, capabilities: {
      ...receiver.capabilities, firmwareUpdate: { selfOta: { app: true, uf2Bootloader: false } },
    } });
    await app.press("id:devices-firmware-RX42");
    const menu = `id:devices-paired-more-${paired.persistentId}`;
    expect(app.accessibility(menu)?.label).toBe("devices-row-more Left ankle");
    for (const action of ["calibrate", "firmware"]) {
      const item = pairedPluginAction(action, paired.persistentId);
      expect(app.shows(item)).toBe(false);
      await app.press(menu);
      await app.press(item);
      await app.waitUntil(() => !app.shows(item));
    }
    expect(commands(app)).toEqual([
      { firmware: "RX42" }, { calibration: paired.persistentId }, { firmware: paired.persistentId },
    ]);
  });

  test("Receiver success expires after four seconds but errors stay until dismissed", async () => {
    const app = await workspace({ failAction: true }, false, { clock: {}, reducedMotion: true });
    const feedback = "id:devices-feedback-RX42";
    await app.press("id:devices-identify-all-RX42");
    expect(app.texts(feedback)).toEqual(["devices-command-sent devices-identify"]);
    await app.clock!.runFor(3_999);
    expect(app.shows(feedback)).toBe(true);
    await app.clock!.runFor(1);
    expect(app.shows(feedback)).toBe(false);
    await app.press(`id:devices-paired-identify-${paired.persistentId}`);
    expect(app.accessibility(feedback)?.role).toBe("alert");
    await app.clock!.runFor(5_000);
    expect(app.texts(feedback)).toEqual(["devices-error-timeout"]);
    expect(app.shows("id:devices-error")).toBe(false);
    await app.press("label:devices-dismiss");
    expect(app.shows(feedback)).toBe(false);
  });

  test("Paired rows expose identify inline, hide single-tracker unpair, and confirm sleep or shutdown by name", async () => {
    const app = await workspace();
    const menu = `id:devices-paired-more-${paired.persistentId}`;
    await app.press(`id:devices-paired-identify-${paired.persistentId}`);
    expect(commands(app)).toEqual([{ tracker: { target: tracker.target, action: "identify" } }]);
    await app.press(menu);
    expect(app.shows(`id:devices-paired-unpair-${paired.persistentId}`)).toBe(false);
    await app.keyboard.press("escape");
    await app.waitUntil(() => !app.shows(pairedPluginAction("sleep", paired.persistentId)));
    for (const [action, warning, cmd] of [
      ["sleep", "devices-sleep-warning Left ankle", "enterWomSleep"],
      ["shutdown", "devices-shutdown-tracker-warning Left ankle", "shutdown"],
    ] as const) {
      const button = pairedPluginAction(action, paired.persistentId);
      app.onDialog(() => "settings-profiles-cancel");
      const count = commands(app).length;
      expect(app.shows(button)).toBe(false);
      await app.press(menu);
      await app.press(button);
      expect(app.shows(button)).toBe(false);
      expect(app.dialogs().at(-1)?.message).toContain(warning);
      expect(commands(app)).toHaveLength(count);
      app.onDialog(() => `devices-${action}`);
      await app.press(menu);
      await app.press(button);
      expect(commands(app)[count]).toEqual({ tracker: { target: tracker.target, action: cmd } });
    }
  });

  test("Shut down all confirms active-only deep sleep for single and multiple trackers", async () => {
    const app = await workspace();
    await app.host.send("snapshot", { ...inventory, trackers: [tracker, second] });
    const sleeping = { ...otherLive, status: { kind: "Active", status: "Sleeping" } };
    await app.host.send("trackers", [live, sleeping]);
    expect(app.shows("devices-shutdown-all 1")).toBe(true);
    app.onDialog(() => "settings-profiles-cancel");
    await app.press("id:devices-shutdown-all-RX42");
    expect(app.dialogs().at(-1)?.message).toContain("devices-shutdown-tracker-warning Left ankle");
    expect(commands(app)).toEqual([]);
    await app.host.send("trackers", [live, otherLive]);
    expect(app.shows("devices-shutdown-all 2")).toBe(true);
    app.onDialog(() => "devices-shutdown");
    await app.press("id:devices-shutdown-all-RX42");
    expect(app.dialogs().at(-1)?.message).toContain("devices-shutdown-all-warning 2");
    expect(commands(app)).toEqual([{ targets: [tracker.target, second.target], action: "shutdown" }]);
    await app.host.send("trackers", [sleeping]);
    expect(app.enabled("id:devices-shutdown-all-RX42")).toBe(false);
  });

  test("ReceiverBatchCommandsDialog runs sticky-all test mode with zero online trackers and subset debug/shutdown commands", async () => {
    const app = await workspace();
    await app.host.send("snapshot", { ...inventory, trackers: [tracker, second] });
    await app.host.send("trackers", []);
    await openBatchDialog(app);
    expect(app.shows("id:batch-no-online")).toBe(true);
    expect(app.shows("id:batch-advanced-content")).toBe(false);
    await openBatchAdvanced(app);
    expect(app.shows("id:batch-test-mode-all-note")).toBe(true);
    expect(app.enabled("id:batch-test-mode-enable")).toBe(true);
    expect(app.enabled("id:batch-test-mode-disable")).toBe(true);
    await app.press("id:batch-test-mode-tps-200");
    await app.press("id:batch-test-mode-enable");
    expect(app.texts("id:batch-feedback")[0]).toContain("devices-batch-test-all-sent");
    await app.press("id:batch-test-mode-disable");
    expect(commands(app)).toEqual([
      { receiver: { receiverSerial: "RX42", action: { setAllTestMode: { enabled: true, tps: 200 } } } },
      { receiver: { receiverSerial: "RX42", action: { setAllTestMode: { enabled: false, tps: null } } } },
    ]);

    await app.host.send("trackers", [live, otherLive]);
    expect(app.shows("id:batch-no-online")).toBe(false);
    expect(app.texts("id:batch-target-summary")[0]).toBe("devices-batch-target-all 2");
    await app.press(`id:batch-target-${other.persistentId}`);
    expect(app.shows("id:batch-test-mode-all-note")).toBe(false);
    expect(app.texts("id:batch-target-summary")[0]).toBe("devices-batch-target-selected 1 2");
    await app.press("id:batch-test-mode-tps-100");
    await app.press("id:batch-test-mode-enable");
    await app.press("id:batch-meow");
    await app.press("id:batch-tdma-on");
    app.onDialog(() => "settings-profiles-cancel");
    await app.press("id:batch-tdma-off");
    expect(app.dialogs().at(-1)?.message).toContain("devices-tdma-off-warning");
    app.onDialog(() => "devices-tdma");
    await app.press("id:batch-tdma-off");
    app.onDialog(() => "devices-shutdown");
    await app.press("id:batch-shutdown");
    expect(app.dialogs().at(-1)?.message).toContain("devices-receiver-shutdown-one-warning Desk receiver Left ankle");
    expect(commands(app).slice(2)).toEqual([
      { targets: [tracker.target], action: { setTestMode: { enabled: true, tps: 100 } } },
      { targets: [tracker.target], action: "meow" },
      { targets: [tracker.target], action: { setTdma: { enabled: true } } },
      { targets: [tracker.target], action: { setTdma: { enabled: false } } },
      { targets: [tracker.target], action: "shutdown" },
    ]);
    await app.press("id:batch-close");
    expect(app.shows("id:receiver-batch-dialog")).toBe(false);
  });

  test("ReceiverBatchCommandsDialog filters calibration reset targets by every selected scope", async () => {
    const app = await workspace();
    const magTracker: TrackerManagementSnapshot = {
      ...second,
      capabilities: {
        ...second.capabilities,
        resets: { ...second.capabilities.resets, mag: true },
      },
    };
    await app.host.send("snapshot", { ...inventory, trackers: [tracker, magTracker] });
    await app.host.send("trackers", [live, otherLive]);
    await openBatchDialog(app);

    await app.press("id:batch-reset-zro");
    expect(app.shows("id:batch-reset-mag-eligible")).toBe(false);
    expect(app.enabled("id:batch-reset-cal")).toBe(true);

    await app.press("id:batch-reset-mag");
    expect(app.texts("id:batch-reset-mag-eligible")[0]).toBe("devices-batch-mag-eligible 1");
    expect(app.enabled("id:batch-reset-cal")).toBe(true);

    app.onDialog(() => "devices-cal-reset-confirm");
    await app.press("id:batch-reset-cal");
    expect(app.dialogs().at(-1)?.message).toContain("devices-cal-reset-warning");
    expect(app.dialogs().at(-1)?.message).not.toContain("devices-batch-reset-cal-warning");
    expect(commands(app)).toEqual([
      { targets: [magTracker.target], action: { resetCalibration: { scopes: ["zro", "mag"] } } },
    ]);

    // Selecting only the non-mag tracker disables reset and shows 0 eligible.
    await app.press(`id:batch-target-${other.persistentId}`);
    expect(app.texts("id:batch-reset-mag-eligible")[0]).toBe("devices-batch-mag-eligible 0");
    expect(app.enabled("id:batch-reset-cal")).toBe(false);
  });

  test("ReceiverBatchCommandsDialog prunes offline custom selections so reconnecting trackers do not resurrect", async () => {
    const app = await workspace();
    await app.host.send("snapshot", { ...inventory, trackers: [tracker, second] });
    await app.host.send("trackers", [live, otherLive]);
    await openBatchDialog(app);

    // Deselect second tracker so custom selection contains only the first tracker.
    await app.press(`id:batch-target-${other.persistentId}`);
    expect(app.texts("id:batch-target-summary")[0]).toBe("devices-batch-target-selected 1 2");
    expect(app.accessibility(`id:batch-target-${paired.persistentId}`)?.checked).toBe("true");

    // Take the first tracker offline; custom selection prunes it.
    await app.host.send("trackers", [otherLive]);
    expect(app.texts("id:batch-target-summary")[0]).toBe("devices-batch-target-selected 0 1");
    expect(app.enabled("id:batch-target-clear")).toBe(false);
    expect(app.enabled("id:batch-identify")).toBe(false);

    // Reconnecting the first tracker keeps it unchecked instead of resurrecting selection.
    await app.host.send("trackers", [live, otherLive]);
    expect(app.texts("id:batch-target-summary")[0]).toBe("devices-batch-target-selected 0 2");
    expect(app.accessibility(`id:batch-target-${paired.persistentId}`)?.checked).toBe("false");
    expect(app.enabled("id:batch-identify")).toBe(false);
  });

  test("DevicesOverviewTab applies movement glow style when velocityFor reports motion", async () => {
    const app = await workspace();
    const rowId = `id:devices-tracker-${paired.persistentId}`;
    await app.waitFor(rowId);
    const ringColor = `${DANGOFBT_THEMES["dango-dark"].colors.ring.toLowerCase()}ff`;
    expect(app.viewStyle(rowId)?.boxShadow).toBeFalsy();
    expect(app.viewStyle(rowId)?.borderColors?.[0]?.toLowerCase()).not.toBe(ringColor);
    await app.host.send("velocities", { [paired.persistentId]: 0.75 });
    const moving = app.viewStyle(rowId);
    expect(moving?.borderColors?.[0]?.toLowerCase()).toBe(ringColor);
    expect(moving?.boxShadow?.length).toBe(1);
    await app.host.send("velocities", { [paired.persistentId]: 0 });
    expect(app.viewStyle(rowId)?.boxShadow).toBeFalsy();
    expect(app.viewStyle(rowId)?.borderColors?.[0]?.toLowerCase()).not.toBe(ringColor);
  });

  test("Legacy and clear-only v3 receivers explain pairing limits without unsupported controls", async () => {
    const app = await workspace();
    const legacy: ReceiverManagementSnapshot = {
      ...receiver, capabilities: {
        ...receiver.capabilities, family: "slimeNrfLegacy", pairing: "physicalButtonOnly", channel: "none",
        rssiScan: "unsupported", autoChannel: "unsupported", actions: { reboot: false, enterDfu: false, relayDiag: false, clearAllPairings: false },
        remoteTrackerCommands: {
          ...receiver.capabilities.remoteTrackerCommands,
          identify: false, womSleep: false, shutdown: false,
        },
      },
    };
    await update(app, legacy);
    expect(app.shows("devices-pair-physical")).toBe(true);
    for (const action of ["pair", "channel", "identify-all", "sleep-all", "shutdown-all"]) {
      expect(app.shows(`id:devices-${action}-RX42`)).toBe(false);
    }
    expect(app.shows("id:slimenrf-rx-more-RX42")).toBe(false);
    await app.press("id:devices-more-RX42");
    expect(app.shows(rxMaintAction("clearAllPairings"))).toBe(false);
    expect(app.shows(rxMaintAction("reboot"))).toBe(false);
    await app.keyboard.press("escape");
    await update(app, { ...legacy, capabilities: {
      ...legacy.capabilities, family: "slimeNrfV3", pairing: "clearOnlyV3",
      actions: { ...legacy.capabilities.actions, clearAllPairings: true },
      channels: { ...legacy.capabilities.channels, remoteForwarded: true },
    } });
    expect(app.shows("devices-pair-clear-only")).toBe(true);
    expect(app.shows("devices-remote-forwarded")).toBe(true);
    expect(app.shows("id:devices-pair-RX42")).toBe(false);
    await app.press("id:devices-more-RX42");
    expect(app.shows(rxMaintAction("clearAllPairings"))).toBe(true);
    expect(app.shows(rxMaintAction("reboot"))).toBe(false);
  });

  test("External trackers are read-only even when the source reports tracker controls", async () => {
    const app = await workspace();
    await app.host.send("snapshot", { ...empty, trackers: [{
      ...tracker, persistentId: "Chest (OSC)", target: null, capabilities: {
        ...tracker.capabilities, family: { external: "OSC" }, link: "external",
        firmwareUpdate: { ...tracker.capabilities.firmwareUpdate, espArduinoOta: "available" },
      },
    }] });
    expect(app.shows("Chest (OSC)")).toBe(true);
    expect(app.shows("devices-external-hint")).toBe(true);
    expect(app.shows("id:devices-tracker-details-Chest (OSC)")).toBe(false);
    expect(app.shows("id:devices-firmware-Chest (OSC)")).toBe(false);
    expect(app.shows("id:devices-pair-RX42")).toBe(false);
  });

  test("USB, UF2, OpenDFU and Wi-Fi shortcuts retain the device identity", async () => {
    const app = await workspace();
    const wifiId = "udp:192.168.0.8:0";
    const devices: DeviceManagementSnapshot = {
      receivers: [], trackers: [{ ...tracker, persistentId: wifiId, target: null, capabilities: {
        ...tracker.capabilities, family: "espWifi", link: { wifiUdp: { host: "192.168.0.8" } },
        firmwareUpdate: { ...tracker.capabilities.firmwareUpdate, esbApp: false, esbBootloader: false, espArduinoOta: "available" },
      } }],
      untrackedDevices: [
        { wiredUsbTracker: { identity: "USB42", portId: "usb", portGen: 7, capabilities: {
          ...tracker.capabilities, family: "slimeNrfUsbDirect", link: { directUsb: { portId: "usb" } },
          firmwareUpdate: { ...tracker.capabilities.firmwareUpdate, uf2: "available" },
        } } },
        { uf2Volume: { volumeIdentity: "BOOT", boardId: "Chrysalis" } },
        { openDfuBootloader: { identity: "DFU42", portId: "usb2" } },
      ],
    };
    await app.host.send("snapshot", devices);
    expect(app.shows("Chrysalis")).toBe(true);
    await app.press("id:devices-calibrate-USB42");
    for (const id of ["USB42", "BOOT", "DFU42"]) await app.press(`id:devices-firmware-${id}`);
    await app.press("id:devices-wifi-setup");
    await app.press(`id:devices-firmware-${wifiId}`);
    expect(app.shows(`id:devices-tracker-details-${wifiId}`)).toBe(false);
    await app.host.send("trackers", [{
      ...live, dongleId: null, identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "192.168.0.8", sensorIndex: 0 } },
    }]);
    await app.press(`id:devices-tracker-details-${wifiId}`);
    expect(commands(app)).toEqual([
      { calibration: "USB42" }, { firmware: "USB42" }, { firmware: "BOOT" }, { firmware: "DFU42" }, "wifi",
      { firmware: wifiId }, { tracker: wifiId },
    ]);
  });

  test("Wi-Fi and unassigned trackers show engine status unless management reports them offline", async () => {
    const app = await workspace();
    const host = "192.168.0.8";
    const wifi = {
      ...tracker, persistentId: `udp:${host}:0`, target: null,
      capabilities: { ...tracker.capabilities, family: "espWifi", link: { wifiUdp: { host } } },
    };
    await app.host.send("snapshot", { ...empty, trackers: [wifi, tracker] });
    await app.host.send("trackers", [
      { ...live, status: { kind: "Active", status: "Sleeping" } },
      { ...otherLive, dongleId: null, status: { kind: "Active", status: "TimedOut" },
        identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: host, sensorIndex: 0 } } },
    ]);
    expect(app.texts("id:devices-wifi")[0]).toContain("tracker-status-timed_out");
    expect(app.texts("id:devices-unassigned")[0]).toContain("tracker-status-sleeping");
    await app.host.send("snapshot", { ...empty, trackers: [wifi, tracker].map(row => ({ ...row, online: false })) });
    for (const row of [wifi, tracker]) {
      expect(app.texts(`id:devices-tracker-${row.persistentId}`)[0]).toContain("tracker-status-disconnected");
      expect(app.shows(`id:devices-tracker-details-${row.persistentId}`)).toBe(true);
    }
  });

  test("Overview polls active operations at their own cadence and clears both badges on completion", async () => {
    const app = await workspace({}, false, { clock: {} });
    const calibration = "id:devices-tab-calibration";
    const firmware = "id:devices-tab-firmware";
    await app.host.send("operations", true);
    expect(app.texts(calibration)).toEqual(["devices-tab-active devices-tab-calibration"]);
    expect(app.texts(firmware)).toEqual(["devices-tab-active devices-tab-firmware"]);
    await app.clock!.runFor(499);
    expect(commands(app)).toEqual(["firmware"]);
    await app.clock!.runFor(1);
    expect(commands(app)).toEqual(["firmware", { poll: 42 }]);
    await app.clock!.runFor(499);
    expect(commands(app)).toHaveLength(2);
    await app.host.send("operations", false);
    await app.clock!.runFor(1);
    expect(app.texts(calibration)).toEqual(["devices-tab-calibration"]);
    expect(app.texts(firmware)).toEqual(["devices-tab-firmware"]);
    await app.clock!.runFor(2000);
    expect(commands(app)).toHaveLength(4);
  });

  test("Leaving Firmware retries a stale queue and marks the tab active only after recovery", async () => {
    const app = await workspace({ retryFirmware: true }, false, { clock: {} });
    const firmware = "id:devices-tab-firmware";
    await app.press(firmware);
    await app.host.send("operations", true);
    await app.press("id:devices-tab-calibration");
    expect(app.texts(firmware)).toEqual(["devices-tab-firmware"]);
    expect(commands(app)).toEqual(["firmware"]);
    await app.clock!.runFor(1000);
    expect(commands(app)).toEqual(["firmware", { poll: 42 }, { poll: 42 }, "firmware"]);
    expect(app.texts(firmware)).toEqual(["devices-tab-active devices-tab-firmware"]);
  });

  test("Calibration retains poses confirmed off-tab after the tracker starts fitting", async () => {
    const app = await workspace({}, false, { clock: {} });
    const calibration = "id:devices-tab-calibration";
    await app.press(calibration);
    await app.host.send("operations", true);
    await app.press("id:devices-tab-overview");
    await app.clock!.runFor(1000);
    await app.press(calibration);
    expect(app.shows("devices-cal-phase-fit")).toBe(true);
    expect(app.shows("devices-cal-poses 8")).toBe(true);
  });

  test("Workspace delegates polling to the selected tab and releases both timers on unmount", async () => {
    const app = await workspace({}, false, { clock: {} });
    await app.host.send("operations", true);
    await app.press("id:devices-tab-firmware");
    await app.clock!.runFor(1000);
    expect(commands(app)).toEqual(["firmware", { poll: 42 }, { poll: 42 }]);
    await app.press("id:devices-tab-calibration");
    await app.clock!.runFor(1000);
    // SlimeNrfCalibrationTab owns calibration polling (350ms -> 2 polls in 1000ms) while
    // DevicesWorkspacePage skips its 500ms calibration poller and polls firmware once at 1000ms.
    expect(commands(app)).toEqual(["firmware", { poll: 42 }, { poll: 42 }, { poll: 42 }, { poll: 42 }, "firmware"]);
    await app.press("id:devices-tab-overview");
    await app.host.send("unmount");
    await app.clock!.runFor(2000);
    expect(commands(app)).toHaveLength(6);
  });

  test("Only desktop developer mode can open and retain the developer tab", async () => {
    const app = await workspace();
    expect(app.shows("id:devices-tab-dev-tools")).toBe(false);
    expect(app.shows("id:devices-beta-notice")).toBe(false);
    await app.press("id:devices-tab-calibration");
    expect(app.shows("id:devices-calibration")).toBe(true);
    expect(app.shows("id:devices-beta-notice")).toBe(false);
    expect(app.shows("id:devices-beta-badge")).toBe(true);
    await app.press("id:devices-tab-firmware");
    expect(app.shows("Firmware content")).toBe(true);
    expect(app.shows("id:devices-beta-notice")).toBe(false);
    await app.host.send("developer", true);
    await app.press("id:devices-tab-dev-tools");
    expect(app.shows("id:dev-tab-hidlog")).toBe(true);
    expect(app.shows("id:devices-beta-notice")).toBe(false);
    expect(app.shows("id:devices-beta-badge")).toBe(true);
    await app.host.send("developer", false);
    expect(app.shows("id:dev-tab-hidlog")).toBe(false);
    expect(app.shows("id:devices-overview")).toBe(true);
    const mobile = await workspace({}, true);
    await mobile.host.send("developer", true);
    expect(mobile.shows("id:devices-tab-overview")).toBe(true);
    expect(mobile.shows("id:devices-tab-dev-tools")).toBe(false);
    expect(mobile.shows("id:devices-console")).toBe(false);
  });

  for (const fontScale of [1, 1.5]) {
    test(`Narrow receiver and tracker controls fit at ${fontScale * 100}% text size`, async () => {
      const app = await workspace({ labels: {
        "overlay-details": "Details", "dongle-status-connected": "Connected",
        "devices-identify": "Identify", "devices-sleep": "Sleep", "devices-shutdown": "Shut down",
      } }, true, { fontScale });
      const menu = app.layout("id:devices-more-RX42")!;
      const details = app.layout("id:devices-details-RX42")!;
      expect(menu.x).toBeGreaterThan(details.x);
      expect(menu.y + menu.height / 2).toBe(details.y + details.height / 2);
      const card = app.layout("id:devices-receiver-RX42")!;
      for (const id of ["paired-identify", "tracker-details", "paired-more"]) {
        const button = app.layout(`id:devices-${id}-${paired.persistentId}`)!;
        expect(button.x).toBeGreaterThanOrEqual(card.x);
        expect(button.x + button.width).toBeLessThan(card.x + card.width);
        expect(button.height).toBeGreaterThanOrEqual(48);
      }
      await app.press(`id:devices-paired-more-${paired.persistentId}`);
      for (const id of ["sleep", "shutdown"]) {
        const button = app.layout(pairedPluginAction(id, paired.persistentId))!;
        expect(button.clipped).toBe(false);
        expect(button.height).toBeGreaterThanOrEqual(48);
      }
    });
  }

  test("A cached empty snapshot offers setup; refresh recovers after inspection fails", async () => {
    const app = await workspace({ cached: true });
    await app.press("id:devices-wifi-connect");
    await app.press("id:devices-remote");
    expect(commands(app)).toEqual(["wifi", "remote"]);
    await app.press("id:devices-empty-refresh");
    expect(app.shows("Desk receiver")).toBe(true);
    const retry = await workspace({ retry: true, empty: true });
    await retry.waitFor("devices-error-timeout");
    expect(retry.accessibility("id:devices-error >> role:alert")?.name).toBe("devices-error-timeout");
    expect(retry.count("id:devices-refresh")).toBe(1);
    await retry.press("id:devices-tab-calibration");
    await retry.press("id:devices-refresh");
    expect(retry.shows("id:devices-error")).toBe(false);
    expect(retry.shows("id:devices-calibration")).toBe(true);
    await retry.press("id:devices-tab-overview");
    expect(retry.shows("id:devices-empty")).toBe(true);
  });

  const stopPairing = { receiver: { receiverSerial: "RX42", action: "stopPairing" } };
  const startUnlimited = { receiver: { receiverSerial: "RX42", action: { startPairing: { targetCount: null } } } };
  const identifyArrival = `id:devices-identify-${paired.persistentId}`;
  const arrivalDetails = `id:devices-pair-details-${paired.persistentId}`;

  test("Binary pairing limits the target to free slots and blocks a full receiver", async () => {
    const app = await workspace();
    const slots = (maxSlots: number) => update(app, {
      ...receiver, capabilities: { ...receiver.capabilities, pairing: { fullBinary: { maxSlots } } },
    });
    await slots(1);
    await app.press("id:devices-pair-RX42");
    expect(app.shows("devices-pair-full 1")).toBe(true);
    expect(app.shows("id:devices-pair-count")).toBe(false);
    expect(app.shows("id:devices-pair-start")).toBe(false);
    await slots(3);
    await app.press("id:devices-pair-count");
    expect(app.shows("text:3")).toBe(false);
    await app.press("text:2");
    await slots(2);
    await app.press("id:devices-pair-start");
    expect(commands(app)).toEqual([
      { receiver: { receiverSerial: "RX42", action: { startPairing: { targetCount: 1 } } } },
    ]);
  });

  test("Authoritative occupancy leaves one slot free despite a full historical count", async () => {
    const dongleId = "engine-RX42";
    const app = await workspace();
    await app.host.send("dongles", [{ id: dongleId, connected: true, pairedCount: 16 }]);
    const rx = { ...receiver, dongleId, capabilities: { ...receiver.capabilities, pairing: { fullBinary: { maxSlots: 16 } } } };
    await update(app, { ...rx, pairedSlotCount: null });
    await app.press("id:devices-pair-RX42");
    expect(app.shows("devices-pair-full 16")).toBe(true);
    await update(app, { ...rx, pairedSlotCount: 0 });
    expect(app.shows("devices-pair-slots 0 16")).toBe(true);
    await update(app, { ...rx, pairedSlotCount: 15 });
    expect(app.shows("devices-pair-slots 15 16")).toBe(true);
    await app.press("id:devices-pair-count");
    expect(app.shows("text:2")).toBe(false);
    await app.press("text:1");
    await app.press("id:devices-pair-start");
    expect(commands(app)).toEqual([{ receiver: { receiverSerial: "RX42", action: { startPairing: { targetCount: 1 } } } }]);
  });

  test("Console pairing offers up to 16 new trackers regardless of occupied slots", async () => {
    const app = await workspace();
    await update(app, { ...receiver, capabilities: { ...receiver.capabilities, pairing: "consoleOnly" } });
    await app.press("id:devices-pair-RX42");
    await app.press("id:devices-pair-count");
    await app.scroll("text:2", 1000);
    expect(app.shows("text:17")).toBe(false);
    await app.press("text:16");
    await app.press("id:devices-pair-start");
    expect(commands(app)).toEqual([
      { receiver: { receiverSerial: "RX42", action: { startPairing: { targetCount: 16 } } } },
    ]);
  });

  test("Unlimited pairing retains arrivals and enables Identify only after Stop succeeds", async () => {
    const app = await workspace();
    await app.press("id:devices-pair-RX42");
    expect(app.texts("id:devices-pair-receiver")).toEqual(["Desk receiver"]);
    expect(app.shows("devices-pair-slots 1 20")).toBe(true);
    await app.press("id:devices-pair-start");
    await update(app, active);
    await app.waitFor("text:00:01:02:03:AB:CE");
    expect(app.shows("devices-pair-slot 4")).toBe(true);
    expect(app.shows(`text:${paired.persistentId}`)).toBe(true);
    expect(app.enabled(identifyArrival)).toBe(false);
    expect(app.shows("devices-pair-identify-hint")).toBe(true);
    expect(app.shows(arrivalDetails)).toBe(false);
    await app.press("id:devices-pair-stop");
    expect(app.enabled(identifyArrival)).toBe(true);
    expect(app.shows("devices-pair-identify-hint")).toBe(false);
    await update(app, receiver);
    await app.press(identifyArrival);
    await app.press("id:devices-pair-close");
    expect(commands(app)).toEqual([startUnlimited, stopPairing, { tracker: { target: tracker.target, action: "identify" } }]);
  });

  test("An accepted Stop keeps pairing open and retryable until the receiver confirms completion", async () => {
    const app = await workspace({ accepted: true });
    await update(app, active);
    await app.press("id:devices-pair-RX42");
    for (const path of ["Stop", "Close", "Escape", "Backdrop"]) {
      if (path === "Stop") await app.press("id:devices-pair-stop");
      if (path === "Close") await app.press("id:devices-pair-close");
      if (path === "Escape") await app.keyboard.press("escape");
      if (path === "Backdrop") await app.press("id:devices-pair-backdrop", { position: { x: 8, y: 8 } });
      if (path === "Stop") await update(app, receiver);
      expect(app.shows("id:devices-pair-close")).toBe(true);
      expect(app.enabled("id:devices-pair-stop")).toBe(true);
      expect(app.shows("devices-pair-identify-hint")).toBe(true);
      expect(app.enabled(identifyArrival)).toBe(false);
      expect(app.shows(arrivalDetails)).toBe(false);
    }
    await update(app, { ...receiver, pairing: "completed" });
    expect(app.shows("devices-pair-completed")).toBe(true);
    expect(app.enabled(identifyArrival)).toBe(true);
    expect(app.shows(arrivalDetails)).toBe(true);
    await app.press("id:devices-pair-close");
    expect(app.shows("id:devices-pair-close")).toBe(false);
    expect(commands(app)).toEqual([stopPairing, stopPairing, stopPairing, stopPairing]);
  });

  test("Completed pairing opens only a live arrival and closes without stopping again", async () => {
    const app = await workspace();
    await update(app, active);
    await app.press("id:devices-pair-RX42");
    await app.host.send("trackers", [otherLive]);
    await update(app, { ...receiver, pairing: "completed" });
    expect(app.shows("devices-pair-completed")).toBe(true);
    expect(app.enabled(identifyArrival)).toBe(true);
    expect(app.shows(arrivalDetails)).toBe(false);
    await app.press(identifyArrival);
    await app.host.send("trackers", [live]);
    await app.press(arrivalDetails);
    expect(app.shows("id:devices-pair-close")).toBe(false);
    expect(commands(app)).toEqual([{ tracker: { target: tracker.target, action: "identify" } }, { tracker: paired.persistentId }]);
  });

  test("Reaching the pairing target prompts Stop and completion retains each final arrival once", async () => {
    const app = await workspace();
    const session = { receiverSerial: receiver.serial, startedAtMs: 15, targetCount: 1, newlyPaired: [] };
    await update(app, { ...receiver, pairing: { active: session } });
    await app.press("id:devices-pair-RX42");
    expect(app.shows("devices-pair-target-reached")).toBe(false);
    await update(app, { ...receiver, pairing: { active: { ...session, newlyPaired: [paired] } } });
    expect(app.shows("devices-pair-target-reached")).toBe(true);
    expect(app.shows("devices-pair-identify-hint")).toBe(false);
    expect(app.enabled("id:devices-pair-stop")).toBe(true);
    await app.host.send("trackers", [live, otherLive]);
    await update(app, { ...receiver, pairing: "completed", lastPaired: [paired, other] });
    expect(app.shows("devices-pair-target-reached")).toBe(false);
    expect(app.count(identifyArrival)).toBe(1);
    await app.press(`id:devices-identify-${other.persistentId}`);
    await app.press(`id:devices-pair-details-${other.persistentId}`);
    expect(commands(app)).toEqual([{ tracker: { target: second.target, action: "identify" } }, { tracker: other.persistentId }]);
  });

  test("Stop survives an idle snapshot, retries on timeout and merges the last arrival before acknowledgement", async () => {
    const app = await workspace({ delayStop: true });
    await update(app, active);
    await app.press("id:devices-pair-RX42");
    expect(app.shows("devices-pair-target-reached")).toBe(false);
    await app.press("id:devices-pair-stop");
    await update(app, receiver);
    await app.host.send("stopResult", false);
    expect(app.shows("devices-error-timeout")).toBe(true);
    expect(app.enabled("id:devices-pair-stop")).toBe(true);
    expect(app.enabled(identifyArrival)).toBe(false);
    await app.press("id:devices-pair-stop");
    await app.host.send("trackers", [live, otherLive]);
    await update(app, { ...receiver, lastPaired: [other] });
    await app.host.send("stopResult", true);
    expect(app.enabled(identifyArrival)).toBe(true);
    expect(app.shows("devices-error-timeout")).toBe(false);
    await app.press(`id:devices-identify-${other.persistentId}`);
    await app.press(`id:devices-pair-details-${other.persistentId}`);
    expect(commands(app)).toEqual([stopPairing, stopPairing, { tracker: { target: second.target, action: "identify" } }, { tracker: other.persistentId }]);
  });

  test("A final snapshot after Stop updates retained results and a new pairing starts empty", async () => {
    const app = await workspace();
    await update(app, active);
    await app.press("id:devices-pair-RX42");
    await app.press("id:devices-pair-stop");
    await update(app, { ...receiver, lastPaired: [other] });
    expect(app.enabled(identifyArrival)).toBe(true);
    expect(app.enabled(`id:devices-identify-${other.persistentId}`)).toBe(true);
    await app.press("id:devices-pair-start");
    expect(app.shows(identifyArrival)).toBe(false);
    expect(app.shows(`id:devices-identify-${other.persistentId}`)).toBe(false);
    expect(commands(app)).toEqual([stopPairing, startUnlimited]);
  });

  test("Closing during Start waits for acknowledgement and a single successful Stop", async () => {
    const app = await workspace({ delayStart: true, delayStop: true, accepted: true });
    await app.press("id:devices-pair-RX42");
    await app.press("id:devices-pair-count");
    await app.press("text:2");
    await app.press("id:devices-pair-start");
    await app.press("id:devices-pair-close");
    await app.keyboard.press("escape");
    const startTwo = { receiver: { receiverSerial: "RX42", action: { startPairing: { targetCount: 2 } } } };
    expect(commands(app)).toEqual([startTwo]);
    expect(app.shows("id:devices-pair-close")).toBe(true);
    await app.host.send("ack");
    expect(app.shows("id:devices-pair-close")).toBe(true);
    await app.host.send("stopResult", true);
    expect(app.shows("id:devices-pair-close")).toBe(false);
    expect(commands(app)).toEqual([startTwo, stopPairing]);
  });

  test("Unmounting the receiver during Start stops pairing once after acknowledgement", async () => {
    const app = await workspace({ delayStart: true, accepted: true });
    await app.press("id:devices-pair-RX42");
    await app.press("id:devices-pair-start");
    await app.host.send("snapshot", empty);
    expect(app.shows("id:devices-pair-close")).toBe(false);
    expect(commands(app)).toEqual([startUnlimited]);
    await app.host.send("ack");
    expect(commands(app)).toEqual([startUnlimited, stopPairing]);
  });

  for (const path of ["Close", "Escape", "Backdrop"]) {
    test(`${path} waits for pairing to stop and allows retry after a timeout`, async () => {
      const app = await workspace({ delayStop: true });
      await update(app, active);
      await app.press("id:devices-pair-RX42");
      if (path === "Close") await app.press("id:devices-pair-close");
      if (path === "Escape") await app.keyboard.press("escape");
      if (path === "Backdrop") await app.press("id:devices-pair-backdrop", { position: { x: 8, y: 8 } });
      expect(commands(app)).toEqual([stopPairing]);
      expect(app.shows("id:devices-pair-close")).toBe(true);
      expect(app.enabled(identifyArrival)).toBe(false);
      await update(app, receiver);
      await app.host.send("stopResult", false);
      expect(app.shows("devices-error-timeout")).toBe(true);
      expect(app.enabled("id:devices-pair-stop")).toBe(true);
      await app.press("id:devices-pair-stop");
      await app.press("id:devices-pair-close");
      await app.keyboard.press("escape");
      expect(app.shows("id:devices-pair-close")).toBe(true);
      await app.host.send("stopResult", true);
      expect(app.shows("id:devices-pair-close")).toBe(false);
      expect(commands(app)).toEqual([stopPairing, stopPairing]);
    });
  }

  test("Going offline clears accepted pairing starts and stops and ignores stale active snapshots", async () => {
    const app = await workspace({ accepted: true });
    await app.press("id:devices-pair-RX42");
    await app.press("id:devices-pair-start");
    expect(app.shows("id:devices-pair-stop")).toBe(true);
    await update(app, { ...receiver, online: false });
    expect(app.shows("devices-pair-offline")).toBe(true);
    expect(app.shows("id:devices-pair-stop")).toBe(false);
    await update(app, receiver);
    expect(app.enabled("id:devices-pair-start")).toBe(true);
    await app.press("id:devices-pair-start");
    await app.press("id:devices-pair-stop");
    expect(app.enabled("id:devices-pair-stop")).toBe(true);
    await update(app, { ...active, online: false });
    expect(app.shows("id:devices-pair-stop")).toBe(false);
    expect(app.shows("id:devices-pair-start")).toBe(false);
    await app.press("id:devices-pair-close");
    expect(app.shows("id:devices-pair-close")).toBe(false);
    expect(commands(app)).toEqual([startUnlimited, startUnlimited, stopPairing]);
  });

  test("RSSI progress becomes a measured chart and the recommendation switches all online trackers", async () => {
    const app = await workspace();
    await app.press("id:devices-channel-RX42");
    await app.press("id:devices-scan-start");
    await update(app, { ...receiver, rssiScan: { scanning: scan } });
    expect(app.shows("devices-scan-running")).toBe(true);
    expect(app.shows("devices-scan-count 2")).toBe(true);
    expect(app.shows("devices-channel-current 12")).toBe(true);
    expect(app.shows("devices-scan-progress 35")).toBe(false);
    expect(app.enabled("id:devices-scan-start")).toBe(false);
    expect(app.enabled("id:devices-channel-apply")).toBe(false);
    expect(app.shows("id:devices-scan-apply")).toBe(false);
    await update(app, { ...receiver, rssiScan: { complete: { ...scan, recommendedChannel: 35 } } });
    expect(app.shows("devices-scan-running")).toBe(false);
    expect(app.enabled("id:devices-scan-start")).toBe(true);
    expect(app.shows("devices-scan-excluded 7")).toBe(true);
    expect(app.layout("id:devices-sample-12")!.height).toBeGreaterThan(app.layout("id:devices-sample-35")!.height);
    await app.press("id:devices-scan-apply");
    expect(commands(app)).toEqual([
      { receiver: { receiverSerial: "RX42", action: "startRssiScan" } },
      { receiver: { receiverSerial: "RX42", action: { setChannel: { scope: "coordinatedAll", channel: 35 } } } },
    ]);
    await update(app, { ...receiver, rssiScan: { complete: { ...scan, recommendedChannel: 7 } } });
    expect(app.shows("id:devices-scan-apply")).toBe(false);
    await update(app, { ...receiver, rssiScan: { failed: { reason: "Disconnected" } } });
    expect(app.shows("devices-scan-failed Disconnected")).toBe(true);
    expect(app.enabled("id:devices-scan-start")).toBe(true);
  });

  test("RSSI uses the severity thresholds and a stable hover strip for measured, skipped and unsampled channels", async () => {
    const app = await workspace();
    const peaks: Record<number, number> = { 12: -36, 20: -85, 21: -84, 22: -65, 23: -64, 35: -94 };
    const samples = [];
    for (let channel = 2; channel <= 80; channel++) {
      if (channel === 7 || channel === 8) continue;
      samples.push({ channel, peakDbm: peaks[channel] ?? -90 + (channel % 19) });
    }
    await update(app, { ...receiver, rssiScan: { complete: { ...scan, samples, recommendedChannel: 35 } } });
    await app.press("id:devices-channel-RX42");
    const colors = DANGOFBT_THEMES["dango-dark"].colors;
    for (const [channel, token] of [[20, "success"], [21, "warning"], [22, "warning"], [23, "destructive"]] as const) {
      expect(app.viewStyle(`id:devices-sample-${channel}`)?.backgroundColor?.toLowerCase()).toBe(`${colors[token].toLowerCase()}ff`);
    }
    for (const channel of [1, 6, 11]) expect(app.shows(`devices-scan-wifi ${channel}`)).toBe(true);
    const readout = () => app.texts("id:devices-scan-readout").join("");
    const top = app.layout("id:devices-scan-plot")!.y;
    expect(readout()).toContain("devices-scan-quiet-limit");
    await app.hover("id:devices-sample-35");
    for (const text of ["devices-scan-channel 35 2435", "devices-scan-peak -94", "devices-scan-quiet", "devices-scan-best", "devices-scan-fill"]) {
      expect(readout()).toContain(text);
    }
    expect(app.viewStyle("id:devices-sample-35")?.opacity).toBe(1);
    expect(app.viewStyle("id:devices-sample-12")?.opacity).toBe(0.75);
    expect(app.layout("id:devices-scan-plot")!.y).toBe(top);
    await app.hover("id:devices-bin-12");
    expect(readout()).toContain("devices-scan-current");
    expect(readout()).toContain("devices-scan-strong");
    await app.hover("id:devices-bin-7");
    expect(readout()).toContain("devices-scan-skipped");
    await app.hover("id:devices-bin-8");
    expect(readout()).toContain("devices-scan-unmeasured");
    expect(readout()).not.toContain("devices-scan-fill");
    await app.hover("id:devices-scan-start");
    expect(readout()).toContain("devices-scan-inspect");
    expect(app.viewStyle("id:devices-sample-12")?.opacity).toBe(1);
    expect(app.layout("id:devices-scan-plot")!.y).toBe(top);
  });

  test("Resizing the RSSI plot remaps a stationary pointer and a click fills the displayed channel", async () => {
    const app = await workspace({}, false, { width: 600, height: 1800 });
    const samples = [12, 13, 14].map((channel) => ({ channel, peakDbm: -82 }));
    await update(app, { ...receiver, rssiScan: { complete: {
      ...scan, channelRange: [12, 14], samples, excludedChannels: [], recommendedChannel: null,
    } } });
    await app.press("id:devices-channel-RX42");
    const plot = "id:devices-scan-plot";
    const bin = app.layout("id:devices-bin-14")!;
    const x = bin.x + bin.width / 2 - app.layout(plot)!.x;
    await app.hover("id:devices-bin-14");
    expect(app.texts("id:devices-scan-readout").join("")).toContain("devices-scan-channel 14 2414");
    await app.setViewport(1024, 1800);
    const middle = app.layout("id:devices-bin-13")!;
    const point = app.layout(plot)!.x + x;
    expect(point).toBeGreaterThan(middle.x);
    expect(point).toBeLessThan(middle.x + middle.width);
    expect(app.texts("id:devices-scan-readout").join("")).toContain("devices-scan-channel 13 2413");
    await app.press(plot, { position: { x, y: 60 } });
    expect(app.value("id:devices-channel-input")).toBe("13");
  });

  test("RSSI follows the latest keyboard or pointer movement and Enter fills the visible bin", async () => {
    const app = await workspace();
    await update(app, { ...receiver, rssiScan: { complete: {
      ...scan, channelRange: [12, 35], excludedChannels: [], recommendedChannel: 35,
    } } });
    await app.press("id:devices-channel-RX42");
    const readout = () => app.texts("id:devices-scan-readout").join("");
    await app.hover("id:devices-bin-20");
    await app.press("id:devices-bin-20");
    await app.hover("id:devices-scan-start");
    expect(readout()).toContain("devices-scan-inspect");
    await app.keyboard.press("end");
    expect(readout()).toContain("devices-scan-channel 35 2435");
    await app.hover("id:devices-bin-12");
    expect(readout()).toContain("devices-scan-channel 12 2412");
    await app.keyboard.press("left");
    expect(readout()).toContain("devices-scan-channel 34 2434");
    await app.keyboard.press("right");
    await app.hover("id:devices-bin-12");
    expect(readout()).toContain("devices-scan-channel 35 2435");
    await app.keyboard.press("enter");
    expect(app.value("id:devices-channel-input")).toBe("35");
    await app.hover("id:devices-bin-20");
    expect(readout()).toContain("devices-scan-channel 20 2420");
    await app.keyboard.press("home");
    expect(readout()).toContain("devices-scan-channel 12 2412");
    await app.keyboard.press("end");
    expect(readout()).toContain("devices-scan-channel 35 2435");
    await app.hover("id:devices-scan-start");
    await app.keyboard.press("escape");
    expect(readout()).toContain("devices-scan-inspect");
    await app.keyboard.press("home");
    expect(readout()).toContain("devices-scan-channel 12 2412");
    await app.clear("id:devices-channel-input");
    expect(readout()).toContain("devices-scan-inspect");
  });

  test("Narrow RSSI readouts at 150% keep the channel hint above the plot and select the edge bins", async () => {
    const hint = "Click a measured channel to fill its number, then apply it to switch the receiver and online trackers.";
    const strength = "Strong interference";
    const app = await workspace({ large: true, light: true, labels: {
      "devices-scan-inspect": hint, "devices-scan-strong": strength, "devices-scan-wifi": "Wi-Fi { $channel }",
    } }, false, { width: 390, height: 2400, clock: {}, reducedMotion: true });
    const samples = [{ channel: 1, peakDbm: -60 }, { channel: 80, peakDbm: -90 }];
    await update(app, { ...receiver, rssiScan: { complete: {
      ...scan, channelRange: [1, 80], samples, excludedChannels: [7, 8, 9], recommendedChannel: 80,
    } } });
    await app.press("id:devices-channel-RX42");
    const text = app.layout(`text:${hint}`)!;
    expect(text.y + text.height).toBeLessThanOrEqual(app.layout("id:devices-scan-plot")!.y);
    await app.hover("id:devices-bin-1");
    expect(app.texts("id:devices-scan-readout").join("")).toContain("devices-scan-channel 1 2401");
    const readout = app.layout("id:devices-scan-readout")!;
    const level = app.layout(`text:${strength}`)!;
    expect(level.x + level.width).toBeLessThanOrEqual(readout.x + readout.width);
    expect(level.y + level.height).toBeLessThanOrEqual(readout.y + readout.height);
    await app.press("id:devices-bin-80");
    expect(app.value("id:devices-channel-input")).toBe("80");
    expect(app.shows("devices-channel-filled 80")).toBe(true);
    await app.clock!.runFor(3000);
    expect(app.shows("devices-channel-filled 80")).toBe(false);
    expect(app.value("id:devices-channel-input")).toBe("80");
  });

  test("Picking a measured channel only fills the draft; excluded, unsampled and out-of-range bins never overwrite it", async () => {
    const app = await workspace();
    const rx = { ...receiver, capabilities: { ...receiver.capabilities, channel: { coordinatedAll: { min: 2, max: 40 } } } };
    const data = { ...scan, samples: [...scan.samples, { channel: 7, peakDbm: -50 }, { channel: 80, peakDbm: -91 }] };
    await update(app, { ...rx, rssiScan: { scanning: data } });
    await app.press("id:devices-channel-RX42");
    await app.press("id:devices-sample-35");
    expect(app.value("id:devices-channel-input")).toBe("35");
    expect(app.shows("devices-channel-filled 35")).toBe(true);
    expect(app.enabled("id:devices-channel-apply")).toBe(false);
    await update(app, { ...rx, rssiScan: { complete: { ...data, recommendedChannel: 12 } } });
    await app.clear("id:devices-channel-input");
    expect(app.shows("devices-channel-filled 35")).toBe(false);
    expect(app.shows("Enter a whole number from 2 to 40.")).toBe(true);
    expect(app.enabled("id:devices-channel-apply")).toBe(false);
    await app.type("id:devices-channel-input", "7");
    expect(app.shows("devices-channel-invalid-excluded 7")).toBe(true);
    expect(app.enabled("id:devices-channel-apply")).toBe(false);
    await app.press("id:devices-sample-35");
    expect(app.shows("devices-channel-invalid-excluded 7")).toBe(false);
    expect(app.shows("devices-channel-filled 35")).toBe(true);
    for (const channel of [7, 8, 80]) await app.press(`id:devices-bin-${channel}`);
    expect(app.value("id:devices-channel-input")).toBe("35");
    expect(commands(app)).toEqual([]);
    await app.press("id:devices-channel-apply");
    expect(app.shows("devices-channel-filled 35")).toBe(false);
    expect(commands(app)).toEqual([{ receiver: { receiverSerial: "RX42", action: { setChannel: { scope: "coordinatedAll", channel: 35 } } } }]);
  });

  test("Collapsing channel settings preserves the draft, local scope and in-flight command", async () => {
    const app = await workspace({ delayChannel: true });
    const toggle = "id:devices-channel-RX42";
    await app.press(toggle);
    await app.press("label:devices-channel-advanced");
    await app.press("id:devices-channel-local");
    await app.clear("id:devices-channel-input");
    await app.type("id:devices-channel-input", "19");
    await app.press(toggle);
    expect(app.shows("id:devices-channel-panel")).toBe(false);
    await app.press(toggle);
    expect(app.value("id:devices-channel-input")).toBe("19");
    expect(app.shows("devices-channel-local-warning")).toBe(true);
    await app.press("id:devices-channel-apply");
    await app.press(toggle);
    await app.press(toggle);
    expect(app.enabled("id:devices-channel-apply")).toBe(false);
    expect(app.enabled("id:devices-channel-clear")).toBe(false);
    await app.host.send("channelAck");
    expect(app.enabled("id:devices-channel-apply")).toBe(true);
    expect(app.value("id:devices-channel-input")).toBe("19");
    expect(commands(app)).toEqual([{ receiver: { receiverSerial: "RX42", action: { setChannel: { scope: "local", channel: 19 } } } }]);
  });

  for (const accepted of [false, true]) {
    test(`${accepted ? "Accepted" : "Dispatched"} channel changes wait for confirmation unless edited or reset`, async () => {
      const app = await workspace({ accepted });
      const input = "id:devices-channel-input";
      const reset = "id:devices-channel-reset";
      const rx: ReceiverManagementSnapshot = { ...receiver, rssiScan: { complete: { ...scan, recommendedChannel: 35 } } };
      await update(app, rx);
      await app.press("id:devices-channel-RX42");
      expect(app.shows("id:devices-channel-auto-active")).toBe(false);
      await app.clear(input);
      await app.type(input, "22");
      await app.press("id:devices-channel-apply");
      await update(app, { ...rx, channel: { ...rx.channel, autoChannel: true } });
      expect(app.shows("id:devices-channel-auto-active")).toBe(true);
      expect(app.shows("id:devices-channel-auto")).toBe(false);
      expect(app.value(input)).toBe("22");
      await update(app, { ...rx, channel: { ...rx.channel, currentChannel: 22 } });
      expect(app.shows(reset)).toBe(false);
      await update(app, rx);
      expect(app.value(input)).toBe("12");
      await app.press("id:devices-scan-apply");
      expect(app.value(input)).toBe("35");
      await app.press(reset);
      expect(app.value(input)).toBe("12");
      await app.press("id:devices-scan-apply");
      await app.clear(input);
      await app.type(input, "24");
      await update(app, { ...rx, channel: { ...rx.channel, currentChannel: 35 } });
      expect(app.value(input)).toBe("24");
      expect(app.shows(reset)).toBe(false);
      app.onDialog(() => "devices-channel-clear");
      await app.press("id:devices-channel-clear");
      await update(app, { ...rx, channel: { ...rx.channel, currentChannel: 35 } });
      expect(app.value(input)).toBe("");
      expect(app.enabled("id:devices-channel-apply")).toBe(false);
      expect(app.shows("Enter a whole number from 2 to 80.")).toBe(false);
      await update(app, rx);
      expect(app.value(input)).toBe("");
      expect(app.shows(reset)).toBe(true);
      await update(app, { ...rx, channel: { ...rx.channel, currentChannel: null } });
      expect(app.shows(reset)).toBe(false);
      expect(app.value(input)).toBe("");
      await update(app, rx);
      expect(app.value(input)).toBe("12");
    });
  }

  test("Only a reported channel can reset a pending change, and clearing invalidates a completed scan", async () => {
    const app = await workspace();
    const channel = { ...receiver.channel, currentChannel: null };
    const rx = { ...receiver, channel };
    const input = "id:devices-channel-input";
    const reset = "id:devices-channel-reset";
    await update(app, rx);
    await app.press("id:devices-channel-RX42");
    await app.type(input, "19");
    await app.press("id:devices-channel-apply");
    expect(app.shows(reset)).toBe(false);
    const complete = { ...scan, recommendedChannel: 35 };
    const scanned = { ...rx, rssiScan: { complete } };
    await update(app, scanned);
    expect(app.shows("devices-channel-current 35")).toBe(true);
    await app.press(reset);
    expect(app.value(input)).toBe("35");
    await app.clear(input);
    await app.type(input, "22");
    await app.press("id:devices-channel-apply");
    await app.press(reset);
    expect(app.value(input)).toBe("35");
    await update(app, { ...scanned, channel: { ...channel, currentChannel: 22 } });
    expect(app.shows("devices-channel-current 22")).toBe(true);
    expect(app.shows("devices-channel-current 35")).toBe(false);
    app.onDialog(() => "devices-channel-clear");
    await app.press("id:devices-channel-clear");
    await update(app, scanned);
    expect(app.value(input)).toBe("");
    expect(app.shows(reset)).toBe(false);
    expect(app.shows("devices-channel-current 35")).toBe(false);
    await app.hover("id:devices-bin-35");
    expect(app.texts("id:devices-scan-readout")[0]).not.toContain("devices-scan-current");
    await update(app, { ...rx, rssiScan: { scanning: scan } });
    await update(app, scanned);
    expect(app.shows("devices-channel-current 35")).toBe(true);
  });

  test("Manual channels enforce receiver limits and honor local scope and automatic mode", async () => {
    const app = await workspace();
    await update(app, { ...receiver, channel: { ...receiver.channel, currentChannel: null } });
    await app.press("id:devices-channel-RX42");
    await app.press("label:devices-channel-advanced");
    await app.press("id:devices-channel-auto");
    await app.press("id:devices-channel-local");
    expect(app.shows("devices-channel-local-warning")).toBe(true);
    await app.type("id:devices-channel-input", "1");
    expect(app.shows("Enter a whole number from 2 to 80.")).toBe(true);
    expect(app.enabled("id:devices-channel-apply")).toBe(false);
    await app.type("id:devices-channel-input", "5");
    expect(app.shows("Enter a whole number from 2 to 80.")).toBe(false);
    await app.press("id:devices-channel-apply");
    expect(app.value("id:devices-channel-input")).toBe("15");
    await app.clear("id:devices-channel-input");
    await app.type("id:devices-channel-input", "81");
    expect(app.shows("Enter a whole number from 2 to 80.")).toBe(true);
    expect(app.enabled("id:devices-channel-apply")).toBe(false);
    app.onDialog(() => "settings-profiles-cancel");
    await app.press("id:devices-channel-clear");
    expect(app.dialogs().at(-1)?.message).toContain("devices-channel-clear-warning");
    expect(app.value("id:devices-channel-input")).toBe("81");
    expect(commands(app)).toHaveLength(2);
    app.onDialog(() => "devices-channel-clear");
    await app.press("id:devices-channel-clear");
    expect(commands(app)).toEqual([
      { receiver: { receiverSerial: "RX42", action: { setAutoChannel: { enabled: true } } } },
      { receiver: { receiverSerial: "RX42", action: { setChannel: { scope: "local", channel: 15 } } } },
      { receiver: { receiverSerial: "RX42", action: { clearChannel: { scope: "local" } } } },
    ]);
  });

  test("Local-only receivers keep manual controls without advertising unavailable scans or automatic mode", async () => {
    const app = await workspace();
    await update(app, { ...receiver, capabilities: {
      ...receiver.capabilities, channel: { localOnly: { min: 1, max: 40 } },
      rssiScan: "requiresDesktopConsole", autoChannel: "unsupported",
    } });
    await app.press("id:devices-channel-RX42");
    expect(app.shows("devices-requires-desktop")).toBe(true);
    expect(app.shows("id:devices-scan-start")).toBe(false);
    expect(app.shows("id:devices-channel-auto")).toBe(false);
    expect(app.shows("devices-channel-local-warning")).toBe(true);
    await app.press("id:devices-channel-apply");
    expect(commands(app)).toEqual([
      { receiver: { receiverSerial: "RX42", action: { setChannel: { scope: "local", channel: 12 } } } },
    ]);
  });

  test("Action failures and capability limits use user-facing messages", () => {
    const t: Translate = (key, args) => [key, ...Object.values(args ?? {})].join(" ");
    expect(formatActionError({ abortCooldown: { remainingMs: 1050 } }, t)).toBe("devices-error-cooldown 2");
    expect(formatActionError(new Error("device identity or connection changed"), t)).toBe("devices-error-changed");
    expect(formatActionError({ busy: { operation: "pairing" } }, t)).toBe("devices-error-busy");
    expect(formatActionError("Reconnect the receiver.", t)).toBe("Reconnect the receiver.");
    expect(capabilityAvailabilityReasonKey("requiresDesktopConsole")).toBe("devices-requires-desktop");
    expect(capabilityAvailabilityReasonKey("available")).toBeNull();
    expect(formatRfAddr(paired.rfAddr)).toBe("00:01:02:03:AB:CE");
  });

  test("Management-only trackers without engine summaries never invoke tracker plugin actions with fabricated keys", async () => {
    const app = await workspace({ empty: true });
    const wifiId = "udp:192.168.0.55:0";
    const wifiTracker: TrackerManagementSnapshot = {
      ...tracker,
      persistentId: wifiId,
      target: null,
      capabilities: {
        ...tracker.capabilities,
        family: "espWifi",
        link: { wifiUdp: { host: "192.168.0.55" } },
      },
    };
    await app.host.send("trackers", []);
    await app.host.send("snapshot", {
      receivers: [receiver],
      trackers: [tracker, wifiTracker],
      untrackedDevices: [],
    });
    await app.host.send("enablePluginTrackerActions", "test.overview.nofab");

    // Neither management-only paired tracker nor standalone Wi-Fi tracker may synthesize a key or show plugin actions.
    expect(app.shows(`id:devices-tracker-more-${wifiId}`)).toBe(false);
    expect(app.shows(`id:devices-paired-more-${paired.persistentId}`)).toBe(false);
    const seenBefore = JSON.parse(app.storage().pluginContexts ?? "[]") as PluginTrackerContext[];
    expect(seenBefore).toEqual([]);

    // Once a real engine TrackerSummary arrives, tracker plugin actions receive its exact key.
    await app.host.send("trackers", [live]);
    await app.waitFor(`id:devices-paired-more-${paired.persistentId}`);
    await app.press(`id:devices-paired-more-${paired.persistentId}`);
    await app.waitFor("id:plugin-trk-any");
    const seenAfter = JSON.parse(app.storage().pluginContexts ?? "[]") as PluginTrackerContext[];
    expect(seenAfter.length).toBeGreaterThan(0);
    expect(seenAfter.every((ctx) => ctx.key !== null && ctx.key.slot === live.key.slot && ctx.key.generation === live.key.generation)).toBe(true);
  });

  test("Standalone untracked wiredUsbTracker exposes SlimeNRF Meow action with explicit null engine key", async () => {
    const app = await workspace({ empty: true });
    const usbId = "hid:00010203ABDD";
    const directCaps = {
      ...tracker.capabilities,
      family: "slimeNrfUsbDirect" as const,
      link: { directUsb: { portId: "COM9" } },
      debug: { testMode: true, tdma: true, meow: true },
    };

    await app.host.send("trackers", []);
    await app.host.send("snapshot", {
      receivers: [],
      trackers: [],
      untrackedDevices: [
        { wiredUsbTracker: { identity: usbId, portId: "COM9", portGen: 4, capabilities: directCaps } },
      ],
    });
    await app.host.send("enablePluginTrackerActions", "test.overview.untracked-usb");

    await app.waitFor(`id:devices-tracker-more-${usbId}`);
    const seen = JSON.parse(app.storage().pluginContexts ?? "[]") as PluginTrackerContext[];
    expect(seen.length).toBeGreaterThan(0);
    expect(seen.every((ctx) => ctx.key === null && ctx.persistentId === usbId && ctx.connected === true && ctx.capabilities?.link === "directUsb")).toBe(true);

    await app.press(`id:devices-tracker-more-${usbId}`);
    await app.waitFor(`id:devices-plugin-tracker-${SLIMENRF_EXTENSION_ID}.meow-${usbId}`);
    await app.press(`id:devices-plugin-tracker-${SLIMENRF_EXTENSION_ID}.meow-${usbId}`);
    await app.waitUntil(() => commands(app).length === 1);
    expect(commands(app)[0]).toEqual({
      tracker: {
        target: { directSerial: { identity: usbId, portId: "COM9", portGen: 4 } },
        action: { custom: { namespace: "slimenrf", command: "meow", lease: "exclusiveControl" } },
      },
    });
  });

  test("Direct-USB wired trackers expose matching plugin tracker menu actions when an engine summary exists", async () => {
    const app = await workspace({ empty: true });
    const usbAddr: readonly [number, number, number, number, number, number] = [0, 1, 2, 3, 171, 208];
    const usbId = "hid:00010203ABD0";
    const usbTracker: TrackerManagementSnapshot = {
      ...tracker,
      persistentId: usbId,
      target: { directSerial: { portId: "COM7", portGen: 2, identity: usbId } },
      capabilities: {
        ...tracker.capabilities,
        family: "slimeNrfUsbDirect",
        link: { directUsb: { portId: "COM7" } },
      },
    };
    const usbLive: TrackerSummary = {
      ...live,
      key: { slot: 9, generation: 3 },
      dongleId: null,
      identity: { kind: "Persistent", hardwareId: { kind: "HidRadio", wirelessAddr: usbAddr } },
    };

    await app.host.send("trackers", [usbLive]);
    await app.host.send("snapshot", { receivers: [], trackers: [usbTracker], untrackedDevices: [] });
    await app.host.send("enablePluginTrackerActions", "test.overview.usb");

    await app.waitFor(`id:devices-tracker-more-${usbId}`);
    await app.press(`id:devices-tracker-more-${usbId}`);
    await app.waitFor("id:plugin-trk-usb");
    await app.press("id:plugin-trk-usb");
    await app.waitUntil(() => commands(app).length === 1);
    expect(commands(app)[0]).toEqual({
      pluginAction: "usb",
      key: { slot: 9, generation: 3 },
      persistentId: usbId,
      link: "directUsb",
    });
  });

  test("Standalone overview tracker plugin actions render formatted row-level errors on failure", async () => {
    const app = await workspace({ empty: true });
    const wifiHost = "192.168.0.66";
    const wifiId = `udp:${wifiHost}:0`;
    const wifiTracker: TrackerManagementSnapshot = {
      ...tracker,
      persistentId: wifiId,
      target: null,
      capabilities: {
        ...tracker.capabilities,
        family: "espWifi",
        link: { wifiUdp: { host: wifiHost } },
      },
    };
    const wifiLive: TrackerSummary = {
      ...live,
      key: { slot: 5, generation: 2 },
      dongleId: null,
      identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: wifiHost, sensorIndex: 0 } },
    };

    await app.host.send("trackers", [wifiLive]);
    await app.host.send("snapshot", { receivers: [], trackers: [wifiTracker], untrackedDevices: [] });
    await app.host.send("enablePluginTrackerActions", "test.overview.err");

    await app.waitFor(`id:devices-tracker-more-${wifiId}`);
    await app.press(`id:devices-tracker-more-${wifiId}`);
    await app.waitFor("id:plugin-trk-fail");
    await app.press("id:plugin-trk-fail");
    await app.waitFor(`id:devices-tracker-feedback-${wifiId}`);
    expect(app.texts(`id:devices-tracker-feedback-${wifiId}`)[0]).toContain("devices-error-timeout");
  });

  test("Overview channel panel clears stale expanded state when receiver goes offline and shows current-channel badge while collapsed", async () => {
    const app = await workspace();
    await update(app, receiver);

    // Initially collapsed: header current-channel badge is visible and channel panel is hidden.
    expect(app.shows("id:devices-channel-badge-RX42")).toBe(true);
    expect(app.shows("id:devices-channel-panel")).toBe(false);

    // Expand channel panel: panel opens and header current-channel badge is suppressed while expanded.
    await app.press("id:devices-channel-RX42");
    await app.waitFor("id:devices-channel-panel");
    expect(app.shows("id:devices-channel-badge-RX42")).toBe(false);

    // Take receiver offline: panel stops matching, so header current-channel badge reappears cleanly.
    await update(app, { ...receiver, online: false });
    await app.waitUntil(() => !app.shows("id:devices-channel-panel"));
    expect(app.shows("id:devices-channel-badge-RX42")).toBe(true);

    // Bring receiver back online: panel must NOT unexpectedly auto-reopen and header badge stays visible while collapsed.
    await update(app, receiver);
    await app.waitFor("id:devices-channel-RX42");
    expect(app.shows("id:devices-channel-panel")).toBe(false);
    expect(app.shows("id:devices-channel-badge-RX42")).toBe(true);
  });

  test("Overview gates wired and paired calibration buttons reactively on calibration extension tab availability", async () => {
    const app = await workspace();
    const withWired: DeviceManagementSnapshot = {
      ...inventory,
      untrackedDevices: [
        {
          wiredUsbTracker: {
            identity: "USB-CAL",
            portId: "usb",
            portGen: 1,
            capabilities: {
              ...tracker.capabilities,
              family: "slimeNrfUsbDirect",
              link: { directUsb: { portId: "usb" } },
            },
          },
        },
      ],
    };
    await app.host.send("snapshot", withWired);
    await app.waitFor("id:devices-calibrate-USB-CAL");

    // Disable SlimeNRF extension: calibration tab disappears along with wired & paired calibrate actions.
    await app.host.send("slimeNrfEnabled", false);
    await app.waitUntil(() => !app.shows("id:devices-calibrate-USB-CAL"));
    expect(app.shows(`id:devices-paired-more-${paired.persistentId}`)).toBe(false);

    // Re-enable SlimeNRF extension: calibration actions reappear reactively.
    await app.host.send("slimeNrfEnabled", true);
    await app.waitFor("id:devices-calibrate-USB-CAL");
    await app.press(`id:devices-paired-more-${paired.persistentId}`);
    await app.waitFor(pairedPluginAction("calibrate", paired.persistentId));
  });

  test("DevicesOverviewTab hides all SlimeNRF remote controls when dev.dangovr.dangofbt.slimenrf is inactive", async () => {
    const app = await workspace({ disableSlimeNrf: true });
    await app.waitFor("Desk receiver");
    expect(app.shows("id:devices-receiver-RX42")).toBe(true);
    expect(app.shows("id:devices-pair-RX42")).toBe(true);
    expect(app.shows(`id:devices-tracker-${paired.persistentId}`)).toBe(true);
    expect(app.shows(`id:devices-tracker-details-${paired.persistentId}`)).toBe(true);
    for (const selector of [
      "id:slimenrf-rx-controls-RX42",
      "id:devices-batch-commands-RX42",
      "id:devices-identify-all-RX42",
      "id:devices-sleep-all-RX42",
      "id:devices-shutdown-all-RX42",
      "id:devices-firmware-RX42",
      "id:devices-more-RX42",
      "id:slimenrf-rx-more-RX42",
      "id:devices-channel-RX42",
      `id:devices-paired-identify-${paired.persistentId}`,
      `id:devices-paired-more-${paired.persistentId}`,
      "id:devices-tab-calibration",
    ]) {
      expect(app.shows(selector)).toBe(false);
    }
    expect(app.shows("devices-batch-commands")).toBe(false);
  });

  test("ReceiverBatchCommandsDialog stays open and preserves selections across same-serial snapshot refreshes, closing on receiver removal or replacement", async () => {
    const app = await workspace();
    await app.host.send("trackers", [live, otherLive]);
    await app.host.send("snapshot", { receivers: [receiver], trackers: [tracker, second], untrackedDevices: [] });
    await app.waitFor("id:devices-more-RX42");

    await openBatchDialog(app);
    await app.press(`id:batch-target-${other.persistentId}`);
    await openBatchAdvanced(app);
    await app.press("id:batch-test-mode-tps-50");
    expect(app.accessibility(`id:batch-target-${other.persistentId}`)?.checked).toBe("false");
    expect(app.accessibility("id:batch-test-mode-tps-50")?.selected).toBe(true);

    // Same-serial snapshot refresh (channel + pairedSlotCount updated) must NOT close the dialog or lose drafts.
    await app.host.send("snapshot", {
      receivers: [{
        ...receiver,
        pairedSlotCount: 2,
        channel: { ...receiver.channel, currentChannel: 44 },
      }],
      trackers: [tracker, second],
      untrackedDevices: [],
    });
    await app.waitFor("id:devices-channel-badge-RX42");
    expect(app.shows("id:receiver-batch-dialog")).toBe(true);
    expect(app.accessibility(`id:batch-target-${other.persistentId}`)?.checked).toBe("false");
    expect(app.accessibility("id:batch-test-mode-tps-50")?.selected).toBe(true);

    // Removing or replacing the receiver closes the batch dialog cleanly.
    await app.host.send("snapshot", {
      receivers: [{ ...receiver, serial: "RX99" }],
      trackers: [],
      untrackedDevices: [],
    });
    await app.waitUntil(() => !app.shows("id:receiver-batch-dialog"));
  });

  test("wiredOnly SlimeNRF receiver preserves OpenDFU firmware navigation when dev.dangovr.dangofbt.slimenrf is disabled and avoids duplicate buttons when enabled", async () => {
    const app = await workspace({ disableSlimeNrf: true });
    const wiredOnlyRx: ReceiverManagementSnapshot = {
      ...receiver,
      capabilities: {
        ...receiver.capabilities,
        firmwareUpdate: { wiredOnly: { kind: "openDfu", reason: null } },
      },
    };
    await update(app, wiredOnlyRx);
    await app.waitFor("id:devices-firmware-RX42");
    expect(app.shows("id:slimenrf-rx-controls-RX42")).toBe(false);
    await app.press("id:devices-firmware-RX42");
    expect(commands(app)).toEqual([{ firmware: "RX42" }]);

    // Enabling Manager must NOT render a duplicate firmware button alongside host's wiredOnly button.
    await app.host.send("slimeNrfEnabled", true);
    await app.waitFor("id:slimenrf-rx-controls-RX42");
    expect(app.texts().filter((text) => text === "firmware-update-title")).toEqual(["firmware-update-title"]);
    await app.press("id:devices-firmware-RX42");
    expect(commands(app)).toEqual([{ firmware: "RX42" }, { firmware: "RX42" }]);
  });

  test("hot-reloading dev.dangovr.dangofbt.slimenrf during an open batch dialog disposes the old dialog and keeps a single replacement panel", async () => {
    const app = await workspace();
    await app.waitFor("id:devices-more-RX42");
    await openBatchDialog(app);

    await app.host.send("hotReloadSlimeNrf", true);
    await app.waitUntil(() => !app.shows("id:receiver-batch-dialog"));
    expect(app.shows("id:slimenrf-rx-controls-RX42")).toBe(true);

    // Replacement panel remains fully usable after hot-reload.
    await openBatchDialog(app);
  });

  test("hot-reloading dev.dangovr.dangofbt.slimenrf during receiver maintenance confirmation dispatches nothing and shows no false success feedback", async () => {
    const app = await workspace({}, false, { clock: {} });
    await app.waitFor("id:devices-more-RX42");

    await app.press("id:devices-more-RX42");
    await app.waitFor(rxMaintAction("clearAllPairings"));
    app.onDialog(async () => {
      await app.waitUntil(() => app.storage().hotReloaded === "true");
      return "devices-clear-all";
    });
    await app.host.send("nextHotReloadSlimeNrf");
    await app.press(rxMaintAction("clearAllPairings"));

    expect(commands(app)).toEqual([]);
    expect(app.shows("id:devices-feedback-RX42")).toBe(false);

    // The newly registered replacement action still dispatches and reports success normally.
    app.onDialog(() => "devices-clear-all");
    await app.press("id:devices-more-RX42");
    await app.press(rxMaintAction("clearAllPairings"));
    expect(commands(app)).toEqual([{ receiver: { receiverSerial: "RX42", action: "clearAllPairings" } }]);
    expect(app.texts("id:devices-feedback-RX42")).toEqual(["devices-command-sent devices-clear-all"]);
  });

  test("paired-row SlimeNRF Meow validates live wireless target and disables when tracker is sleeping or link-mismatched", async () => {
    const app = await workspace();
    const menu = `id:devices-paired-more-${paired.persistentId}`;
    const meowBtn = `id:devices-plugin-tracker-${SLIMENRF_EXTENSION_ID}.meow-${paired.persistentId}`;
    await app.waitFor(menu);

    // Awake, matched wireless tracker enables Meow and dispatches verified target.
    await app.press(menu);
    await app.waitFor(meowBtn);
    expect(app.enabled(meowBtn)).toBe(true);
    await app.press(meowBtn);
    await app.waitUntil(() => commands(app).length === 1);
    expect(commands(app)[0]).toEqual({
      tracker: {
        target: tracker.target,
        action: { custom: { namespace: "slimenrf", command: "meow", lease: "exclusiveControl" } },
      },
    });

    // Sleeping wireless tracker disables Meow even though management snapshot still says online.
    await app.host.send("trackers", [{ ...live, status: { kind: "Active", status: "Sleeping" } }]);
    await app.press(menu);
    await app.waitFor(meowBtn);
    expect(app.enabled(meowBtn)).toBe(false);
    await app.keyboard.press("escape");

    // Link-mismatched wireless tracker (different RF address in management target vs live summary) also disables Meow.
    await app.host.send("trackers", [live]);
    await app.host.send("snapshot", {
      receivers: [receiver],
      trackers: [{
        ...tracker,
        target: {
          wireless: {
            ...paired,
            receiverSerial: receiver.serial,
            rfAddr: [0, 1, 2, 3, 171, 255],
          },
        },
      }],
      untrackedDevices: [],
    });
    await app.press(menu);
    await app.waitFor(meowBtn);
    expect(app.enabled(meowBtn)).toBe(false);
  });

  test("Top bar groups remote receivers and serial console under More tools and shows return context bar", async () => {
    const app = await workspace({ returnContext: "Left ankle" });
    await app.waitFor("id:devices-return-bar");
    expect(app.texts("id:devices-return-bar")[0]).toContain("Left ankle");
    expect(app.shows("id:devices-remote")).toBe(false);
    expect(app.shows("id:devices-console")).toBe(false);
    await app.press("id:devices-more-tools");
    await app.waitFor("id:devices-remote");
    expect(app.shows("id:devices-console")).toBe(true);
    await app.press("id:devices-remote");
    await app.press("id:devices-more-tools");
    await app.press("id:devices-console");
    await app.press("id:devices-return-detail");
    expect(commands(app)).toEqual(["remote", "console", { returnTo: "/tracker/1/1" }]);
    await app.press("id:devices-return-dismiss");
    expect(app.shows("id:devices-return-bar")).toBe(false);
  });

  test("Devices header beta badge aligns vertically with title and tracker rows show assigned body part", async () => {
    const app = await workspace();
    await app.waitFor("id:devices-title");
    await app.waitFor("id:devices-beta-badge");
    const title = app.layout("id:devices-title")!;
    const badge = app.layout("id:devices-beta-badge")!;
    expect(Math.abs((badge.y + badge.height / 2) - (title.y + title.height / 2))).toBeLessThanOrEqual(2);

    const partId = `id:devices-tracker-part-${paired.persistentId}`;
    expect(app.shows(partId)).toBe(false);
    await app.host.send("trackers", [{ ...live, assignedBone: "LeftFoot" }]);
    await app.waitFor(partId);
    expect(app.texts(partId)).toEqual(["body_part-LEFT_FOOT"]);
  });
}
