import { cleanup, host, mount, nativeModule, signal, Storage, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import type * as Testing from "nsh/test";
import activateSlimeNrfManager from "../../../extensions/slimenrf-manager/index";
import {
  createPluginHostDevices,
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
  SLIMENRF_EXTENSION_ID,
  unregisterPluginByOwner,
  unregisterPluginPanel,
  type DangoFbtPluginApi,
} from "../../lib/plugins";
import { createPluginUiHost } from "../../lib/pluginUi";
import {
  createDeviceManagementController, createRouter, type AppRouter, type DeviceManagementBridge, type DeviceManagementSnapshot,
  type EngineStore, type ReceiverManagementSnapshot, type TrackerManagementSnapshot, type TrackerSummary, type Translate,
} from "../../store";
import { createTestStore } from "../../test/fixtures/engineStore";
import { applyDangoFbtTheme } from "../../themes/presets";
import { observeDetail } from "./detailState";
import { DongleDetailPage } from "./DongleDetailPage";
import { TrackerDetailPage } from "./TrackerDetailPage";

const receiver: ReceiverManagementSnapshot = {
  serial: "RX42", online: true, firmwareVersion: "1.4.8", pairing: "idle", rssiScan: "idle",
  channel: { currentChannel: 12, autoChannel: false, onlineTrackers: 1 },
  capabilities: {
    family: "slimeNrfCustom", pairing: { fullBinary: { maxSlots: 20 } },
    channel: { coordinatedAll: { min: 2, max: 80 } }, rssiScan: "available", autoChannel: "available",
    channels: { mainHidOut: true, hidConsole: true, cdcSerial: false, remoteForwarded: false },
    trackerEvents: true, firmwareUpdate: { selfOta: { app: true, uf2Bootloader: false } },
    actions: { reboot: true, enterDfu: true, clearAllPairings: true, relayDiag: true },
    remoteTrackerCommands: {
      identify: true, unpair: false, scanImu: true, fusionReset: true, calZro: true, calAccel: true,
      calGyroSens: true, magToggle: true, magCal: true, magAuto: true, tcalSettings: true, tcalHeat: true,
      resetScopes: true, enterDfuUf2: true, enterDfuBle: true, womSleep: true, womTimeout: true, shutdown: true, reboot: true,
      testMode: true, tdma: true, meow: true,
    },
  },
};

const v3 = {
  ...receiver, dongleId: "engine-rx42",
  capabilities: { ...receiver.capabilities, family: "slimeNrfV3", pairing: "clearOnlyV3" },
} as const;
const wireless = { persistentId: "hid:0102030405AB", rfAddr: [1, 2, 3, 4, 5, 171], receiverSerial: receiver.serial, slot: 3 } as const;
const tracker: TrackerManagementSnapshot = {
  persistentId: wireless.persistentId, online: true, firmwareVersion: "1.4.3", batteryPct: 86, rssiDbm: -47, target: { wireless },
  capabilities: {
    family: "slimeNrfCustom", link: { wirelessViaReceiver: { receiverSerial: receiver.serial, slot: wireless.slot } },
    identify: true, forget: false, unpair: false, scanImu: true, wifiProvisioning: false,
    power: { womSleep: true, womTimeout: true, shutdown: true, reboot: true },
    calibrations: {
      zro: "available", accel18pose: "available", gyroSensAuto: "available", gyroSensManual: "available",
      magCal: "available", magToggle: "available", magOnline: "available", tcalSettings: "available",
      tcalHeat: "requiresWiredUsb", tcalDumpChart: "requiresWiredUsb",
    },
    resets: { zro: true, acc: true, bat: true, mag: false, tcal: true, fusion: true, factoryReset: true },
    firmwareUpdate: { esbApp: true, esbBootloader: true, uf2: "requiresWiredUsb", espSerial: "unsupported", espArduinoOta: "unsupported" },
    enterDfu: { uf2: true, ble: true },
    debug: { testMode: true, tdma: true, meow: true },
  },
};

const external: TrackerManagementSnapshot = {
  ...tracker, persistentId: "ext:osc:foot", target: null,
  capabilities: {
    family: { external: "osc" }, link: "external", identify: false, forget: false, unpair: false, scanImu: false, wifiProvisioning: false,
    power: { womSleep: false, womTimeout: false, shutdown: false, reboot: false },
    calibrations: {
      zro: "unsupported", accel18pose: "unsupported", gyroSensAuto: "unsupported", gyroSensManual: "unsupported",
      magCal: "unsupported", magToggle: "unsupported", magOnline: "unsupported", tcalSettings: "unsupported",
      tcalHeat: "unsupported", tcalDumpChart: "unsupported",
    },
    resets: { zro: false, acc: false, bat: false, mag: false, tcal: false, fusion: false, factoryReset: false },
    firmwareUpdate: { esbApp: false, esbBootloader: false, uf2: "unsupported", espSerial: "unsupported", espArduinoOta: "unsupported" },
    enterDfu: { uf2: false, ble: false },
    debug: { testMode: false, tdma: false, meow: false },
  },
};

const secondRadio = { ...wireless, persistentId: "hid:0102030405AC", rfAddr: [1, 2, 3, 4, 5, 172], slot: 4 } as const;
const second: TrackerManagementSnapshot = {
  ...tracker, persistentId: secondRadio.persistentId, target: { wireless: secondRadio },
  capabilities: {
    ...tracker.capabilities, link: { wirelessViaReceiver: { receiverSerial: receiver.serial, slot: secondRadio.slot } },
  },
};

function DetailFixture(props: { router: AppRouter }) {
  applyDangoFbtTheme("dango-dark", { locale: "en" });
  const fixture = createTestStore();
  cleanup(fixture.store.dispose);
  cleanup(host.on("readCommands", () => {
    void Storage.setItem("commands", JSON.stringify(fixture.dispatched));
  }));
  const labels = host.params.labels as Record<string, string> | undefined;
  const t: Translate = (key, args) => labels?.[key]?.replace(/\{ \$(\w+) \}/g, (_, name) => String(args?.[name]))
    ?? [key, ...Object.values(args ?? {})].join(" ");
  const store = { ...fixture.store, t };
  const rx = host.params.v3 ? v3 : receiver;
  const engineId = rx.dongleId || rx.serial;
  const row: TrackerSummary = {
    key: { slot: 1, generation: 1 }, rowRevision: 1, tps: 100, status: { kind: "Active", status: "Ok" },
    identity: { kind: "Persistent", hardwareId: host.params.external
      ? { kind: "External", scheme: "osc", id: "foot" }
      : host.params.udp ? { kind: "Udp", deviceMacOrHost: "AA:BB:CC:DD:EE:FF", sensorIndex: 0 }
        : { kind: "HidRadio", wirelessAddr: wireless.rfAddr } },
    dongleId: host.params.external || host.params.udp ? null : engineId,
  };
  fixture.pushOverview({
    initial: true, profileEpoch: 1, updatedTrackers: [row], removedTrackers: [],
    dongles: [{ id: engineId, connected: true, pairedCount: 1 }],
  });
  let revision = row.rowRevision;
  cleanup(host.on<string | null>("dongleId", (dongleId) => {
    fixture.pushOverview({
      initial: false, removedTrackers: [],
      updatedTrackers: [{ ...row, rowRevision: ++revision, dongleId }],
    });
  }));
  function setStatuses(statuses: TrackerSummary["status"][]) {
    revision++;
    fixture.pushOverview({
      initial: false, removedTrackers: [],
      updatedTrackers: statuses.map<TrackerSummary>((status, index) => ({
        ...row, rowRevision: revision, status, key: { slot: index + 1, generation: 1 },
        identity: { kind: "Persistent", hardwareId: { kind: "HidRadio", wirelessAddr: index ? secondRadio.rfAddr : wireless.rfAddr } },
      })),
    });
  }
  cleanup(host.on("statuses", setStatuses));
  cleanup(host.on<TrackerSummary["status"][]>("nextStatuses", (statuses) => setTimeout(() => setStatuses(statuses), 1000)));
  cleanup(host.on<readonly [number, number, number]>("movePrimary", (rotationDeg) => {
    fixture.pushOverview({
      initial: false, removedTrackers: [],
      updatedTrackers: [{ ...row, rowRevision: ++revision, rotationDeg }],
    });
  }));
  cleanup(host.on<number | null>("anomaly", (accelCalibrationAnomalyMps2) => {
    fixture.pushOverview({
      initial: false, removedTrackers: [],
      updatedTrackers: [{ ...row, rowRevision: ++revision, accelCalibrationAnomalyMps2 }],
    });
  }));
  const actions: unknown[] = [];
  const record = (action: unknown) => {
    actions.push(action);
    return Storage.setItem("actions", JSON.stringify(actions));
  };
  const bridge: Partial<DeviceManagementBridge> = {
    onSnapshot(listener) {
      listener({ receivers: [rx], trackers: [tracker, external], untrackedDevices: [] });
      cleanup(host.on<DeviceManagementSnapshot>("nextSnapshot", (snapshot) => setTimeout(() => listener(snapshot), 1000)));
      return host.on<DeviceManagementSnapshot>("snapshot", listener);
    },
    async executeAction(action) {
      await record(action);
      if (host.params.hold) {
        const ok = await new Promise<boolean>((resolve) => {
          const stop = host.on<boolean>("result", (value) => { stop(); resolve(value); });
        });
        if (!ok) throw new Error("timedOut");
      }
      if ("tracker" in action && action.tracker.action === "queryWomTimeout") return { womTimeout: { minutes: 17 } };
      return "dispatched";
    },
    async executeBatchActions(targets, action) {
      await record({ targets, action });
      return targets.map(() => ({ Ok: "dispatched" as const }));
    },
  };
  const deviceMgmt = createDeviceManagementController(bridge as DeviceManagementBridge);
  cleanup(deviceMgmt.dispose);
  const router = props.router;
  const onOpenFirmware = (firmware?: string) => void record({ firmware });
  const onOpenCalibration = (calibrate: string) => void record({ calibrate });
  const engineStore: EngineStore = {
    ...store,
    deviceMgmt,
  };
  const slimeNrfEnabled = signal(!host.params.disableSlimeNrf);
  const pluginHost: DangoFbtPluginApi = {
    apiVersion: PLUGIN_HOST_API_VERSION,
    platform: createPluginHostPlatform(),
    store: createPluginHostStore(engineStore),
    ui: createPluginUiHost(),
    i18n: createPluginHostI18n(engineStore),
    devices: createPluginHostDevices(engineStore, {
      openCalibrationFor: onOpenCalibration,
      openFirmwareFor: onOpenFirmware,
      trackerDisplayName: (id) => (id === wireless.persistentId ? "Foot" : id),
      receiverDisplayName: (serial) => (serial === rx.serial ? "Studio" : serial),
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
  const activateSlimeNrf = () => activateSlimeNrfManager(pluginHost);
  const disposeOfficial = registerOfficialPluginId(SLIMENRF_EXTENSION_ID);
  let disposeSlimeNrf: (() => void) | null = slimeNrfEnabled() ? activateSlimeNrf() : null;
  const setSlimeNrfEnabled = (enabled: boolean) => {
    slimeNrfEnabled.set(enabled);
    if (!enabled && disposeSlimeNrf) {
      disposeSlimeNrf();
      disposeSlimeNrf = null;
    } else if (enabled && !disposeSlimeNrf) {
      disposeSlimeNrf = activateSlimeNrf();
    }
  };
  cleanup(host.on<boolean>("slimeNrfEnabled", setSlimeNrfEnabled));
  cleanup(host.on<boolean>("nextSlimeNrfEnabled", (enabled) => {
    setTimeout(() => setSlimeNrfEnabled(enabled), 1000);
  }));
  const extraOwners = new Set<string>();
  cleanup(host.on<string>("enableThirdPartyTrackerAction", (owner) => {
    extraOwners.add(owner);
    registerTrackerMenuAction({
      id: `${owner}.custom`,
      pluginId: owner,
      label: "Third-party tracker action",
      testID: "third-party-tracker-action",
      onRun: (ctx) => {
        void record({ thirdPartyAction: ctx.persistentId });
      },
    });
  }));
  cleanup(host.on<string>("enableThrowingTrackerPanel", (owner) => {
    extraOwners.add(owner);
    registerTrackerPanel({
      id: `${owner}.boom`,
      pluginId: owner,
      title: "Broken Plugin Panel",
      order: 5,
      render: () => {
        throw new Error("boom tracker panel");
      },
    });
  }));
  cleanup(() => {
    for (const owner of extraOwners) unregisterPluginByOwner(owner);
    disposeSlimeNrf?.();
    disposeOfficial();
  });
  if (host.params.dongle) {
    return (
      <DongleDetailPage id={host.params.bySerial ? rx.serial : engineId} store={store} router={router} charts={() => <Text testID="dongle-charts-mounted">Charts</Text>}
        deviceMgmt={deviceMgmt} onOpenFirmware={onOpenFirmware}
        source={{ onDetails: (id, publish) => {
          if (id === engineId) publish({ customName: "Studio", pairedTrackers: [{ id: wireless.persistentId, key: row.key, name: "Foot" }] });
          return host.on("details", publish);
        } }} />
    );
  }
  const trackerKey = signal(row.key);
  cleanup(host.on<TrackerSummary["key"]>("selectTracker", (key) => trackerKey.set(key)));
  const calibrationTabVisible = signal(!host.params.noCalibrationTab);
  cleanup(host.on<boolean>("calibrationTabVisible", (visible) => calibrationTabVisible.set(visible)));
  if (host.params.noCalibrationTab) {
    cleanup(registerDevicesWorkspaceTab({
      id: "test.tracker-detail.calibration",
      pluginId: "test.tracker-detail",
      value: "calibration",
      label: "Calibration",
      visible: () => calibrationTabVisible(),
      render: () => <View />,
    }));
  }
  return (
    <TrackerDetailPage trackerKey={trackerKey()} store={store} router={router} charts={() => <Text testID="tracker-charts-mounted">Charts</Text>}
      source={{
        onDetails: (_, publish) => {
          publish({ customName: "Foot" });
          return host.on("details", publish);
        },
        setMagnetometer: async (key, enabled) => { await record({ key, enabled }); },
        forgetWifiDevice: async (device) => { await record({ forget: device }); },
      }}
      deviceMgmt={deviceMgmt} onOpenFirmware={onOpenFirmware} onOpenCalibration={onOpenCalibration} />
  );
}

if (host.params.detailFixture) {
  mount(() => {
    const detail = host.params.dongle ? "/dongle/RX42" : "/tracker/1/1";
    const router = createRouter(host.params.fromDevices ? "/devices" : detail);
    if (host.params.fromDevices) router.navigate(detail);
    return (
      <Window id="main" title="Device details">
        <View class="flex-1 bg-background">
          <If when={router.route() === detail} else={<Text testID="destination">{router.route()}</Text>}>
            <DetailFixture router={router} />
          </If>
        </View>
      </Window>
    );
  });
} else {
  const { expect, open, test } = nativeModule<typeof Testing>("nsh/test");
  const launch = (params: Record<string, unknown> = {}) => open("./TrackerDetailPage.test.tsx", {
    platform: "linux", width: 1120, height: params.magnetometer ? 2300 : 1440, reducedMotion: true, clock: {},
    host: { params: { detailFixture: true, ...params } },
  });
  const sent = (app: Testing.App): unknown[] => JSON.parse(app.storage().actions ?? "[]");
  const toTracker = (action: unknown) => ({ tracker: { target: tracker.target, action } });
  const toReceiver = (action: unknown) => ({ receiver: { receiverSerial: receiver.serial, action } });
  const confirm = (dialog: Testing.Dialog) => dialog.buttons.at(-1) ?? null;
  const rowMore = `id:dongle-row-more-${tracker.persistentId}`;
  const rowIdentify = `id:dongle-paired-identify-${tracker.persistentId}`;
  const rowSleep = `id:dongle-plugin-tracker-${SLIMENRF_EXTENSION_ID}.tracker-sleep-${tracker.persistentId}`;
  const rowShutdown = `id:dongle-plugin-tracker-${SLIMENRF_EXTENSION_ID}.tracker-shutdown-${tracker.persistentId}`;
  const rowUnpair = `id:dongle-unpair-${tracker.persistentId}`;
  const rxIdentifyAll = `id:devices-identify-all-${receiver.serial}`;
  const rxSleepAll = `id:devices-sleep-all-${receiver.serial}`;
  const rxShutdownAll = `id:devices-shutdown-all-${receiver.serial}`;
  const rxBatch = `id:dongle-plugin-rx-${SLIMENRF_EXTENSION_ID}.rx-batch-commands`;
  const rxFirmware = `id:devices-firmware-${receiver.serial}`;
  const rxMore = "id:dongle-maintenance-menu";
  const rxMaint = (action: string) => `id:dongle-plugin-rx-${SLIMENRF_EXTENSION_ID}.rx-${action}`;
  const rxFeedback = "id:dongle-feedback";

  async function pressTrackerMaint(app: Testing.App, id: string) {
    await app.press("id:tracker-maintenance-menu");
    await app.press(`id:tracker-${id}`);
  }
  async function openDongleBatch(app: Testing.App) {
    await app.press(rxMore);
    await app.press(rxBatch);
    await app.waitFor("id:receiver-batch-dialog");
  }

  for (const kind of ["tracker", "dongle"]) {
    test(`${kind} Back returns to Devices or falls back to Home for a direct link`, async () => {
      for (const fromDevices of [true, false]) {
        const app = await launch({ dongle: kind === "dongle", fromDevices });
        await app.press(`label:${kind}-settings-back`);
        expect(app.texts("id:destination")).toEqual([fromDevices ? "/devices" : "/"]);
      }
    });
  }

  test("Assignment search matches canonical bones and selects their localized labels", async () => {
    const app = await launch({ labels: {
      "body_part-LEFT_UPPER_ARM": "左大臂", "body_part-LEFT_FOOT": "左脚",
      "body_part-RIGHT_FOOT": "右脚", "body_part-HIP": "髋部",
    } });
    for (const [query, label] of [["LeftUpperArm", "左大臂"], ["foot", "右脚"], ["hip", "髋部"]] as const) {
      await app.press("id:tracker-assignment");
      await app.type("id:tracker-assignment-search", query);
      await app.waitFor(`text:${label}`);
      expect(app.shows("text:左脚")).toBe(query === "foot");
      await app.press(`text:${label}`);
    }
    await app.host.send("readCommands", null);
    expect(JSON.parse(app.storage().commands ?? "[]")).toEqual(["LeftUpperArm", "RightFoot", "Hip"].map((bone) => ({
      kind: "AssignTracker", tracker: { slot: 1, generation: 1 }, epoch: 1, bone,
    })));
  });

  test("SlimeNRF controls use the selected radio target and open calibration and firmware for its persistent ID", async () => {
    const app = await launch();
    await app.waitFor("id:tracker-device-controls");
    await app.press("id:tracker-identify");
    await pressTrackerMaint(app, "sleep");
    expect(app.dialogs()[0]?.message).toContain("Foot");
    expect(sent(app)).toEqual([toTracker("identify")]);
    app.onDialog(confirm);
    await pressTrackerMaint(app, "sleep");
    await app.press("id:tracker-calibrate");
    await app.press("id:tracker-firmware");
    expect(sent(app)).toEqual([
      toTracker("identify"), toTracker("enterWomSleep"), { calibrate: tracker.persistentId }, { firmware: tracker.persistentId },
    ]);
    await app.host.send("snapshot", { receivers: [receiver], trackers: [external], untrackedDevices: [] });
    expect(app.shows("id:tracker-device-controls")).toBe(false);
  });

  test("a tracker awaiting its radio target still links to supported tools but cannot send hardware commands", async () => {
    const app = await launch();
    await app.host.send("snapshot", { receivers: [receiver], trackers: [{ ...tracker, target: null }], untrackedDevices: [] });
    expect(app.shows("id:tracker-identify")).toBe(false);
    expect(app.shows("id:tracker-maintenance-menu")).toBe(false);
    expect(app.shows("id:tracker-wom-query")).toBe(false);
    await app.press("id:tracker-calibrate");
    await app.press("id:tracker-firmware");
    expect(sent(app)).toEqual([{ calibrate: tracker.persistentId }, { firmware: tracker.persistentId }]);
  });

  test("wireless tracker commands require a matching online receiver, radio slot and active engine row", async () => {
    const app = await launch({ magnetometer: true });
    await app.host.send("details", { magnetometer: { control: "firmware", enabled: false } });
    const toolsOnly = () => {
      for (const id of ["identify", "sleep", "shutdown", "maintenance-menu", "wom-query", "write-only-settings"]) {
        expect(app.shows(`id:tracker-${id}`)).toBe(false);
      }
      expect(app.enabled("id:tracker-magnetometer")).toBe(false);
      expect(app.enabled("id:tracker-firmware")).toBe(true);
      expect(app.enabled("id:tracker-calibrate")).toBe(true);
    };
    for (const receivers of [[], [{ ...receiver, online: false }]]) {
      await app.host.send("snapshot", { receivers, trackers: [tracker], untrackedDevices: [] });
      toolsOnly();
    }
    for (const change of [{ slot: 5 }, { receiverSerial: "RX43" }, { persistentId: second.persistentId }, { rfAddr: secondRadio.rfAddr }]) {
      const device = { ...tracker, target: { wireless: { ...wireless, ...change } } };
      await app.host.send("snapshot", { receivers: [receiver], trackers: [device], untrackedDevices: [] });
      toolsOnly();
    }
    await app.host.send("snapshot", { receivers: [receiver], trackers: [tracker], untrackedDevices: [] });
    for (const status of [{ kind: "Active", status: "Sleeping" }, { kind: "Disconnected" }]) {
      await app.host.send("statuses", [status]);
      toolsOnly();
    }
    await app.host.send("statuses", [{ kind: "Active", status: "Ok" }]);
    await app.press("id:tracker-identify");
    expect(sent(app)).toEqual([toTracker("identify")]);
  });

  test("V3 tracker commands accept the engine ID but require the USB serial on the radio target", async () => {
    const app = await launch({ v3: true });
    await app.press("id:tracker-identify");
    await app.host.send("dongleId", "other-receiver");
    expect(app.shows("id:tracker-identify")).toBe(false);
    await app.host.send("dongleId", receiver.serial);
    await app.press("id:tracker-identify");
    const wrong = { ...tracker, target: { wireless: { ...wireless, receiverSerial: v3.dongleId } } };
    await app.host.send("snapshot", { receivers: [v3], trackers: [wrong], untrackedDevices: [] });
    expect(app.shows("id:tracker-identify")).toBe(false);
    expect(sent(app)).toEqual([toTracker("identify"), toTracker("identify")]);
  });

  test("a paired radio without an engine dongle ID remains usable unless the engine reports a different receiver", async () => {
    const app = await launch();
    await app.host.send("dongleId", "RX43");
    expect(app.shows("id:tracker-identify")).toBe(false);
    await app.host.send("dongleId", null);
    await app.press("id:tracker-identify");
    expect(sent(app)).toEqual([toTracker("identify")]);
  });

  test("wireless tracker controls honor individual receiver commands and recheck sleep after confirmation", async () => {
    const app = await launch({ magnetometer: true });
    const remoteTrackerCommands = {
      ...receiver.capabilities.remoteTrackerCommands, identify: false, shutdown: false, womTimeout: false, unpair: false,
      magToggle: false, magAuto: false, tcalSettings: false, resetScopes: false, reboot: false, scanImu: false,
      fusionReset: false, magCal: false, enterDfuUf2: false, testMode: false, tdma: false, meow: false,
    };
    const rx = { ...receiver, capabilities: { ...receiver.capabilities, remoteTrackerCommands } };
    await app.host.send("details", { magnetometer: { control: "firmware", enabled: false } });
    await app.host.send("snapshot", { receivers: [rx], trackers: [tracker], untrackedDevices: [] });
    expect(app.enabled("id:tracker-magnetometer")).toBe(false);
    for (const id of ["identify", "shutdown", "wom-query", "write-only-settings"]) {
      expect(app.shows(`id:tracker-${id}`)).toBe(false);
    }
    await app.press("id:tracker-maintenance-menu");
    expect(app.shows("id:tracker-dfu-ble")).toBe(true);
    expect(app.shows("id:tracker-sleep")).toBe(true);
    for (const id of ["unpair", "dfu-uf2", "resetCalibration", "clearMagnetometerCalibration", "fusionReset", "scanImu", "meow", "reboot", "factoryReset", "shutdown"]) {
      expect(app.shows(`id:tracker-${id}`)).toBe(false);
    }
    const capabilities = { ...rx.capabilities, remoteTrackerCommands: { ...remoteTrackerCommands, womSleep: false, enterDfuBle: false } };
    await app.host.send("nextSnapshot", { receivers: [{ ...rx, capabilities }], trackers: [tracker], untrackedDevices: [] });
    app.onDialog(async (dialog) => {
      await app.waitUntil(() => !app.shows("id:tracker-maintenance-menu"));
      return confirm(dialog);
    });
    await app.press("id:tracker-sleep");
    expect(app.shows("devices-error-changed")).toBe(true);
    expect(sent(app)).toEqual([]);
  });

  test("standalone Wi-Fi Forget warns before removing the selected device", async () => {
    const app = await launch({ udp: true, magnetometer: true });
    const forget = "tracker-settings-forget-label…";
    await app.press(forget);
    expect(app.dialogs()[0]?.message).toContain("devices-wifi-forget-warning");
    expect(sent(app)).toEqual([]);
    app.onDialog(confirm);
    await app.press(forget);
    expect(sent(app)).toEqual([{ forget: "AA:BB:CC:DD:EE:FF" }]);
  });

  test("maintenance Forget uses the Wi-Fi warning only for Wi-Fi links on a non-UDP identity", async () => {
    const app = await launch();
    const host = "192.168.0.4";
    const portId = "ttyACM0";
    for (const wifi of [true, false]) {
      const link = wifi ? { wifiUdp: { host } } : { directUsb: { portId } };
      const target = wifi ? { wifiUdp: { deviceId: tracker.persistentId, host } }
        : { directSerial: { portId, portGen: 1, identity: tracker.persistentId } };
      const family = wifi ? "espWifi" : "uf2Bootloader";
      const capabilities = { ...tracker.capabilities, family, link, forget: true };
      await app.host.send("snapshot", { receivers: [], trackers: [{ ...tracker, target, capabilities }], untrackedDevices: [] });
      await app.press("id:tracker-maintenance-menu");
      await app.press("id:tracker-forget");
      expect(app.dialogs().at(-1)?.message).toContain(wifi ? "devices-wifi-forget-warning" : "tracker-settings-forget-description");
    }
    expect(sent(app)).toEqual([]);
  });

  test("direct USB factory reset and Wi-Fi forget still work without a receiver", async () => {
    for (const udp of [false, true]) {
      const app = await launch({ udp });
      const persistentId = udp ? "udp:AA:BB:CC:DD:EE:FF:0" : tracker.persistentId;
      const host = "192.168.0.4";
      const portId = "ttyACM0";
      const target = udp ? { wifiUdp: { deviceId: persistentId, host } } : { directSerial: { portId, portGen: 1, identity: persistentId } };
      const link = udp ? { wifiUdp: { host } } : { directUsb: { portId } };
      const family = udp ? "espWifi" : "slimeNrfUsbDirect";
      const capabilities = { ...tracker.capabilities, family, link, forget: udp };
      await app.host.send("snapshot", { receivers: [], trackers: [{ ...tracker, persistentId, target, capabilities }], untrackedDevices: [] });
      const action = udp ? "forget" : "factoryReset";
      await app.press("id:tracker-maintenance-menu");
      await app.press(`id:tracker-${action}`);
      expect(app.dialogs()).toHaveLength(1);
      if (udp) expect(app.dialogs()[0]?.message).toContain("devices-wifi-forget-warning");
      expect(sent(app)).toEqual([]);
      app.onDialog(confirm);
      await app.press("id:tracker-maintenance-menu");
      await app.press(`id:tracker-${action}`);
      expect(sent(app)).toEqual([{ tracker: { target, action } }]);
    }
  });

  test("firmware magnetometer follows live readings, not dispatch or failure", async () => {
    const app = await launch({ magnetometer: true, hold: true });
    const toggle = "id:tracker-magnetometer";
    const report = (enabled: boolean) => app.host.send("details", { magnetometer: { control: "firmware", enabled } });
    await report(false);
    expect(app.enabled(toggle)).toBe(true);
    await app.press(toggle);
    expect(app.enabled(toggle)).toBe(false);
    const busy = app.layout("id:tracker-magnetometer-busy")!;
    const control = app.layout(toggle)!;
    expect(Math.abs(busy.y + busy.height / 2 - (control.y + control.height / 2))).toBeLessThan(1);
    await app.host.send("result", true);
    await app.waitUntil(() => app.enabled(toggle));
    expect(app.accessibility(toggle)?.checked).toBe("false");
    await report(true);
    expect(app.accessibility(toggle)?.checked).toBe("true");
    await app.press(toggle);
    await app.host.send("result", false);
    await app.waitFor("tracker-detail-mag_error");
    expect(app.accessibility(toggle)?.checked).toBe("true");
    expect(sent(app)).toEqual([true, false].map((enabled) => toTracker({ setMagnetometer: { enabled } })));
    await report(false);
    expect(app.accessibility(toggle)?.checked).toBe("false");
  });

  test("firmware magnetometer needs support, a live target and toggle capability", async () => {
    const app = await launch({ magnetometer: true });
    const toggle = "id:tracker-magnetometer";
    const magnetometer = { control: "firmware", enabled: false };
    await app.host.send("details", { magnetometer: { ...magnetometer, supported: false } });
    expect(app.enabled(toggle)).toBe(false);
    await app.host.send("details", { magnetometer: { ...magnetometer, supported: null } });
    expect(app.enabled(toggle)).toBe(true);
    const capabilities = { ...tracker.capabilities, calibrations: { ...tracker.capabilities.calibrations, magToggle: "requiresWiredUsb" } };
    for (const device of [{ ...tracker, capabilities }, { ...tracker, target: null }, { ...tracker, online: false }]) {
      await app.host.send("snapshot", { receivers: [receiver], trackers: [device], untrackedDevices: [] });
      expect(app.enabled(toggle)).toBe(false);
    }
    expect(sent(app)).toEqual([]);
  });

  test("UDP magnetometer uses the tracker key and respects blocked control", async () => {
    const app = await launch({ magnetometer: true, udp: true });
    const toggle = "id:tracker-magnetometer";
    await app.host.send("details", { magnetometer: { control: "allowed", enabled: true } });
    await app.press(toggle);
    expect(sent(app)).toEqual([{ key: { slot: 1, generation: 1 }, enabled: false }]);
    await app.host.send("details", { magnetometer: { control: "blocked", enabled: false } });
    expect(app.enabled(toggle)).toBe(false);
  });

  test("WOM timeout queries, sets and resets the selected tracker", async () => {
    const app = await launch();
    app.onDialog(confirm);
    expect(app.shows("id:tracker-wom-query")).toBe(false);
    await app.press("label:devices-tracker-write-only-settings");
    await app.waitFor("id:tracker-wom-query");
    await app.press("id:tracker-wom-query");
    await app.press("id:tracker-wom-set");
    await app.clear("id:tracker-wom-minutes");
    await app.type("id:tracker-wom-minutes", "25");
    await app.submit("id:tracker-wom-minutes");
    await app.press("id:tracker-wom-set");
    await app.press("id:tracker-wom-reset");
    expect(sent(app)).toEqual([
      "queryWomTimeout", { setWomTimeout: { minutes: 17 } }, { setWomTimeout: { minutes: 25 } }, "resetWomTimeout",
    ].map(toTracker));
  });

  test("write-only settings offer both commands and select only the last successful send", async () => {
    const app = await launch({ hold: true, labels: {
      "devices-cal-send-on": "Turn on", "devices-cal-send-off": "Turn off",
      "devices-cal-mag-auto": "Calibrate magnetometer automatically",
    } });
    const disclosure = "label:devices-tracker-write-only-settings";
    const settings = ["mag", "compensation", "autoSampling", "onBoot"].map((setting) => {
      const id = setting === "mag" ? "id:tracker-mag-auto" : `id:tracker-tcal-${setting}`;
      return { setting, on: `${id}-on`, off: `${id}-off` };
    });
    const expectClosed = () => {
      expect(app.shows("id:tracker-write-only-settings")).toBe(true);
      expect(app.shows(disclosure)).toBe(true);
      expect(app.shows("devices-cal-write-only-note")).toBe(false);
      for (const { on, off } of settings) {
        expect(app.shows(on)).toBe(false);
        expect(app.shows(off)).toBe(false);
      }
    };
    expectClosed();
    await app.press(disclosure);
    await app.waitFor("id:tracker-mag-auto-on");
    expect(app.shows("devices-cal-write-only-note")).toBe(true);
    // Live device snapshots refresh the managed tracker object while keeping the same tracker open.
    await app.host.send("snapshot", {
      receivers: [{ ...receiver }],
      trackers: [{ ...tracker, rssiDbm: -42, batteryPct: 87 }],
      untrackedDevices: [],
    });
    expect(app.shows("devices-cal-write-only-note")).toBe(true);
    expect(app.shows("id:tracker-mag-auto-on")).toBe(true);
    expect(app.shows("label:Calibrate magnetometer automatically · Turn on")).toBe(true);
    expect(app.shows("label:Calibrate magnetometer automatically · Turn off")).toBe(true);
    const expected: unknown[] = [];
    for (const { setting, on, off } of settings) {
      expect(app.accessibility(on)?.selected).toBe(false);
      expect(app.accessibility(off)?.selected).toBe(false);
      for (const enabled of [true, false]) {
        await app.press(enabled ? on : off);
        expect(app.enabled(enabled ? off : on)).toBe(false);
        await app.host.send("result", true);
        await app.waitUntil(() => app.enabled(on));
        expect(app.accessibility(on)?.selected).toBe(enabled);
        expect(app.accessibility(off)?.selected).toBe(!enabled);
        expected.push(toTracker(setting === "mag" ? { setMagnetometerAuto: { enabled } } : { setTcal: { setting, enabled } }));
      }
    }
    expect(sent(app)).toEqual(expected);
    await app.press("id:tracker-mag-auto-on");
    await app.host.send("result", false);
    await app.waitFor("devices-error-timeout");
    expect(app.accessibility("id:tracker-mag-auto-off")?.selected).toBe(true);
    expect(app.accessibility("id:tracker-mag-auto-on")?.selected).toBe(false);

    await app.press(disclosure);
    expectClosed();

    const ok = { kind: "Active", status: "Ok" };
    await app.host.send("snapshot", { receivers: [receiver], trackers: [tracker, second], untrackedDevices: [] });
    await app.host.send("statuses", [ok, ok]);
    await app.press(disclosure);
    await app.waitFor("id:tracker-mag-auto-on");
    await app.host.send("selectTracker", { slot: 2, generation: 1 });
    await app.press("id:tracker-calibrate");
    expect(sent(app).at(-1)).toEqual({ calibrate: second.persistentId });
    expectClosed();
  });

  test("tracker maintenance hides SlimeNRF unpair, confirms disruptive actions, runs meow directly, and resets selected scopes", async () => {
    const app = await launch();
    const maintain = async (name: string) => {
      await app.press("id:tracker-maintenance-menu");
      await app.press(`id:tracker-${name}`);
    };
    await app.press("id:tracker-maintenance-menu");
    expect(app.shows("id:tracker-unpair")).toBe(false);
    expect(app.shows("id:tracker-meow")).toBe(true);
    await app.keyboard.press("escape");
    for (const action of ["shutdown", "reboot", "fusionReset", "dfu-uf2", "dfu-ble"]) await maintain(action);
    expect(app.dialogs()).toHaveLength(5);
    expect(sent(app)).toEqual([]);
    app.onDialog(confirm);
    for (const action of ["shutdown", "reboot", "scanImu", "meow", "fusionReset", "clearMagnetometerCalibration"]) await maintain(action);
    await maintain("resetCalibration");
    expect(app.shows("id:tracker-reset-mag")).toBe(false);
    await app.press("id:tracker-reset-acc");
    await app.press("id:tracker-reset-confirm");
    for (const action of ["dfu-uf2", "dfu-ble"]) await maintain(action);
    expect(sent(app)).toEqual([
      "shutdown", "reboot", "scanImu", "meow", "fusionReset", "clearMagnetometerCalibration", { resetCalibration: { scopes: ["acc"] } },
      { enterDfu: { mode: "uf2" } }, { enterDfu: { mode: "ble" } },
    ].map(toTracker));
  });

  test("tracker debug controls run wireless and direct USB test mode and confirm turning off TDMA", async () => {
    const app = await launch();
    await app.press("label:devices-tracker-write-only-settings");
    await app.waitFor("id:tracker-test-mode-enable");
    expect(app.shows("id:tracker-test-mode-tps")).toBe(true);
    expect(app.shows("devices-test-mode-hint")).toBe(true);
    await app.press("id:tracker-test-mode-tps-200");
    await app.press("id:tracker-test-mode-enable");
    await app.press("id:tracker-test-mode-disable");
    await app.press("id:tracker-tdma-on");
    await app.press("id:tracker-tdma-off");
    expect(app.dialogs().at(-1)?.message).toContain("devices-tdma-off-warning");
    expect(sent(app)).toEqual([
      { setTestMode: { enabled: true, tps: 200 } },
      { setTestMode: { enabled: false, tps: null } },
      { setTdma: { enabled: true } },
    ].map(toTracker));
    app.onDialog(confirm);
    await app.press("id:tracker-tdma-off");
    expect(sent(app).at(-1)).toEqual(toTracker({ setTdma: { enabled: false } }));

    const directTarget = { directSerial: { portId: "ttyACM0", portGen: 1, identity: tracker.persistentId } };
    const directTracker: TrackerManagementSnapshot = {
      ...tracker,
      target: directTarget,
      capabilities: {
        ...tracker.capabilities,
        link: { directUsb: { portId: "ttyACM0" } },
        calibrations: { ...tracker.capabilities.calibrations, magOnline: "unsupported", tcalSettings: "unsupported" },
        debug: { testMode: true, tdma: false, meow: true },
      },
    };
    await app.host.send("snapshot", { receivers: [], trackers: [directTracker], untrackedDevices: [] });
    await app.waitFor("id:tracker-write-only-settings");
    await app.press("label:devices-tracker-write-only-settings");
    await app.waitFor("id:tracker-test-mode-enable");
    expect(app.shows("id:tracker-test-mode-tps")).toBe(false);
    expect(app.shows("devices-test-mode-hint")).toBe(false);
    expect(app.shows("id:tracker-tdma-on")).toBe(false);
    await app.press("id:tracker-test-mode-enable");
    expect(sent(app).at(-1)).toEqual({ tracker: { target: directTarget, action: { setTestMode: { enabled: true, tps: null } } } });
  });

  test("an external OSC tracker's detail stays free of hardware controls", async () => {
    const app = await launch({ external: true });
    expect(app.shows("id:tracker-device-controls")).toBe(false);
    expect(app.shows("id:tracker-maintenance-menu")).toBe(false);
    await app.press("tracker-detail-advanced-diagnostics");
    expect(app.texts()).toContain("ext:osc:foot");
  });

  test("V3 receiver details resolve either route ID and dispatch by USB serial", async () => {
    for (const bySerial of [false, true]) {
      const app = await launch({ dongle: true, v3: true, bySerial });
      await app.waitFor("Studio");
      expect(app.shows("label:dongle-detail-tracker_details: Foot")).toBe(true);
      await app.press(rowIdentify);
      await app.press(rxIdentifyAll);
      app.onDialog(confirm);
      await app.press(rxMore);
      await app.press(rxMaint("clearAllPairings"));
      expect(app.dialogs()[0]?.message).toContain("devices-clear-all-warning RX42");
      expect(sent(app)).toEqual([toTracker("identify"), { targets: [tracker.target], action: "identify" }, toReceiver("clearAllPairings")]);
      await app.host.send("dongleId", "other-receiver");
      expect(app.enabled(rxIdentifyAll)).toBe(false);
      expect(app.shows("dongle-detail-tracker_details")).toBe(false);
    }
  });

  test("receiver pairing uses occupied slots even when the live list contains more rows", async () => {
    const app = await launch({ dongle: true });
    const capabilities = { ...receiver.capabilities, pairing: { fullBinary: { maxSlots: 16 } } };
    await app.host.send("snapshot", { receivers: [{ ...receiver, capabilities, pairedSlotCount: 15 }], trackers: [tracker], untrackedDevices: [] });
    await app.host.send("details", { pairedTrackers: Array.from({ length: 16 }, (_, i) => ({ id: `radio-${i}` })) });
    const texts = app.texts();
    expect(texts[texts.indexOf("dongle-settings-paired_trackers") + 1]).toBe("15");
    await app.press("id:dongle-settings-pair");
    expect(app.shows("devices-pair-slots 15 16")).toBe(true);
    await app.press("id:devices-pair-start");
    expect(sent(app)).toEqual([toReceiver({ startPairing: { targetCount: null } })]);
  });

  test("the receiver opens live pairing and scans on its own channel panel", async () => {
    const app = await launch({ dongle: true });
    await app.waitFor("id:dongle-detail-channel-toggle");
    expect(app.shows("id:devices-channel-panel")).toBe(false);
    await app.press("id:dongle-settings-pair");
    expect(app.texts("id:devices-pair-receiver")).toEqual(["Studio"]);
    expect(app.shows("devices-pair-slots 1 20")).toBe(true);
    await app.press("id:devices-pair-start");
    await app.press("id:devices-pair-stop");
    await app.press("id:devices-pair-close");
    await app.press("id:dongle-detail-channel-toggle");
    await app.waitFor("id:devices-channel-panel");
    await app.press("id:devices-scan-start");
    expect(sent(app)).toEqual([{ startPairing: { targetCount: null } }, "stopPairing", "startRssiScan"].map(toReceiver));
  });

  test("receiver snapshots keep pairing open but reconnecting after removal does not reopen it", async () => {
    const app = await launch({ dongle: true });
    await app.press("id:dongle-settings-pair");
    const inventory = { receivers: [receiver], trackers: [tracker], untrackedDevices: [] };
    await app.host.send("snapshot", inventory);
    expect(app.shows("id:devices-pair-close")).toBe(true);
    await app.host.send("snapshot", { ...inventory, receivers: [] });
    expect(app.shows("id:devices-pair-close")).toBe(false);
    await app.host.send("snapshot", inventory);
    expect(app.enabled("id:dongle-settings-pair")).toBe(true);
    expect(app.shows("id:devices-pair-close")).toBe(false);
  });

  test("completed dongle pairing opens the retained tracker's details when its engine key arrives", async () => {
    const app = await launch({ dongle: true });
    const active = { receiverSerial: receiver.serial, targetCount: 1, startedAtMs: 15, newlyPaired: [secondRadio] };
    const inventory = { trackers: [tracker, second], untrackedDevices: [] };
    const details = `id:devices-pair-details-${second.persistentId}`;
    await app.press("id:dongle-settings-pair");
    await app.host.send("snapshot", { ...inventory, receivers: [{ ...receiver, pairing: { active } }] });
    await app.waitFor(`text:${second.persistentId}`);
    await app.host.send("snapshot", { ...inventory, receivers: [{ ...receiver, pairing: "completed" }] });
    expect(app.shows(details) && app.enabled(details)).toBe(false);
    const ok = { kind: "Active", status: "Ok" };
    await app.host.send("statuses", [ok, ok]);
    await app.press(details);
    expect(app.texts("id:destination")).toEqual(["/tracker/2/1"]);
    expect(sent(app)).toEqual([]);
  });

  test("physical and clear-only receivers give pairing instructions and hide unsupported channels", async () => {
    const app = await launch({ dongle: true });
    for (const [pairing, hint] of [["physicalButtonOnly", "devices-pair-physical"], ["clearOnlyV3", "devices-pair-clear-only"]]) {
      const capabilities = { ...receiver.capabilities, pairing, channel: "none", rssiScan: "unsupported", autoChannel: "unsupported" };
      await app.host.send("snapshot", { receivers: [{ ...receiver, capabilities }], trackers: [], untrackedDevices: [] });
      await app.waitFor(hint);
      expect(app.shows("id:dongle-settings-pair")).toBe(false);
      expect(app.shows("id:devices-channel-panel")).toBe(false);
    }
  });

  test("a scan-only receiver exposes scanning but no channel writes or offline pairing", async () => {
    const app = await launch({ dongle: true });
    const capabilities = { ...receiver.capabilities, channel: "none", autoChannel: "unsupported" };
    const rx = { ...receiver, capabilities };
    await app.host.send("snapshot", { receivers: [rx], trackers: [], untrackedDevices: [] });
    await app.press("id:dongle-detail-channel-toggle");
    await app.waitFor("id:devices-scan-start");
    expect(app.shows("id:devices-channel-apply")).toBe(false);
    await app.press("id:devices-scan-start");
    expect(sent(app)).toEqual([toReceiver("startRssiScan")]);
    await app.host.send("snapshot", { receivers: [{ ...rx, online: false }], trackers: [], untrackedDevices: [] });
    expect(app.shows("id:dongle-settings-pair")).toBe(false);
  });

  test("receiver quick actions expose identify inline, hide single-tracker unpair, and confirm sleep or shutdown before dispatch", async () => {
    const app = await launch({ dongle: true });
    expect(app.shows("label:dongle-detail-tracker_details: Foot")).toBe(true);
    expect(app.accessibility(rowMore)?.label).toBe("devices-row-more Foot");
    expect(app.shows(rowIdentify)).toBe(true);
    expect(app.shows(rowSleep)).toBe(false);
    expect(app.shows(rowShutdown)).toBe(false);
    await app.press(rowMore);
    expect(app.shows(rowUnpair)).toBe(false);
    await app.keyboard.press("escape");
    const select = async (selector: string) => {
      await app.press(rowMore);
      await app.press(selector);
      expect(app.shows(rowSleep)).toBe(false);
      expect(app.shows(rowShutdown)).toBe(false);
    };
    await app.press(rxIdentifyAll);
    await app.press(rowIdentify);
    expect(app.dialogs()).toHaveLength(0);
    await select(rowSleep);
    await select(rowShutdown);
    expect(app.dialogs()[0]?.message).toContain("devices-sleep-warning Foot");
    expect(app.dialogs()[1]?.message).toContain("devices-shutdown-tracker-warning Foot");
    expect(sent(app)).toEqual([{ targets: [tracker.target], action: "identify" }, toTracker("identify")]);
    app.onDialog(confirm);
    await select(rowSleep);
    await select(rowShutdown);
    expect(sent(app)).toEqual([
      { targets: [tracker.target], action: "identify" }, toTracker("identify"), toTracker("enterWomSleep"), toTracker("shutdown"),
    ]);
  });

  test("receiver detail opens batch commands dialog for sticky-all test mode and highlights moving paired trackers", async () => {
    const app = await launch({ dongle: true });
    const rowId = `id:dongle-paired-row-${tracker.persistentId}`;
    await app.waitFor(rowId);
    expect(app.viewStyle(rowId)?.boxShadow).toBeFalsy();
    await app.host.send("movePrimary", [0, 0, 0]);
    await app.host.send("movePrimary", [0, 45, 0]);
    const active = app.viewStyle(rowId);
    expect(active?.borderColors?.[0]?.endsWith("00")).toBe(false);
    expect(active?.boxShadow?.length).toBe(1);
    await app.clock!.runFor(500);
    expect(app.viewStyle(rowId)?.boxShadow).toBeFalsy();

    await openDongleBatch(app);
    await app.press("devices-batch-advanced-section");
    await app.press("id:batch-test-mode-tps-50");
    await app.press("id:batch-test-mode-enable");
    expect(sent(app)).toEqual([toReceiver({ setAllTestMode: { enabled: true, tps: 50 } })]);
    await app.press("id:batch-close");
    expect(app.shows("id:receiver-batch-dialog")).toBe(false);
  });

  test("receiver errors persist until dismissed and successful commands clear after four seconds", async () => {
    const app = await launch({ dongle: true, hold: true });
    const dismiss = "label:devices-dismiss";
    await app.press(rxMore);
    await app.press(rxMaint("relayDiagnostics"));
    await app.host.send("result", false);
    await app.waitFor(rxFeedback);
    expect(app.accessibility(rxFeedback)?.role).toBe("alert");
    expect(app.texts(rxFeedback)).toEqual(["devices-error-timeout"]);
    await app.clock!.runFor(4000);
    await app.press(dismiss);
    expect(app.shows(rxFeedback)).toBe(false);

    await app.press(rxMore);
    await app.press(rxMaint("relayDiagnostics"));
    await app.host.send("result", true);
    await app.waitFor(rxFeedback);
    expect(app.texts(rxFeedback)).toEqual(["devices-command-sent devices-relay-diagnostics"]);
    expect(app.accessibility(rxFeedback)?.role).not.toBe("alert");
    expect(app.shows(dismiss)).toBe(false);
    await app.clock!.runFor(3999);
    expect(app.shows(rxFeedback)).toBe(true);
    await app.clock!.runFor(1);
    expect(app.shows(rxFeedback)).toBe(false);
  });

  test("receiver batch confirms one named tracker or the count of active sleep and shutdown targets", async () => {
    const app = await launch({ dongle: true });
    const ok = { kind: "Active", status: "Ok" };
    const sleeping = { kind: "Active", status: "Sleeping" };
    await app.host.send("snapshot", { receivers: [receiver], trackers: [tracker, second], untrackedDevices: [] });
    await app.host.send("statuses", [ok, sleeping]);
    await app.press(rxIdentifyAll);
    await app.press(rxSleepAll);
    await app.press(rxShutdownAll);
    expect(app.dialogs()[0]?.message).toContain("devices-sleep-warning Foot");
    expect(app.dialogs()[1]?.message).toContain("devices-shutdown-tracker-warning Foot");
    expect(sent(app)).toEqual([{ targets: [tracker.target], action: "identify" }]);
    await app.host.send("statuses", [ok, ok]);
    await app.press(rxSleepAll);
    await app.press(rxShutdownAll);
    expect(app.dialogs()[2]?.message).toContain("devices-sleep-all-warning 2");
    expect(app.dialogs()[3]?.message).toContain("devices-shutdown-all-warning 2");
    expect(sent(app)).toHaveLength(1);
    app.onDialog(confirm);
    await app.press(rxSleepAll);
    await app.press(rxShutdownAll);
    expect(sent(app)[1]).toEqual({ targets: [tracker.target, second.target], action: "enterWomSleep" });
    expect(sent(app)[2]).toEqual({ targets: [tracker.target, second.target], action: "shutdown" });
    await app.host.send("statuses", [ok, sleeping]);
    await app.press(rxSleepAll);
    expect(sent(app)[3]).toEqual({ targets: [tracker.target], action: "enterWomSleep" });
    await app.host.send("statuses", [sleeping, { kind: "Disconnected" }]);
    for (const selector of [rxIdentifyAll, rxSleepAll, rxShutdownAll]) {
      expect(app.shows(selector)).toBe(true);
      expect(app.enabled(selector)).toBe(false);
    }
  });

  test("receiver sleep never substitutes a newly awake tracker during confirmation and disables power actions while sleeping", async () => {
    const app = await launch({ dongle: true });
    const ok = { kind: "Active", status: "Ok" };
    const sleeping = { kind: "Active", status: "Sleeping" };
    await app.host.send("snapshot", { receivers: [receiver], trackers: [tracker, second], untrackedDevices: [] });
    for (const other of [sleeping, ok]) {
      await app.host.send("statuses", [ok, other]);
      await app.host.send("nextStatuses", [sleeping, ok]);
      app.onDialog(async (dialog) => {
        await app.waitUntil(() => app.texts().find((text) => text.startsWith("tracker-status-")) === "tracker-status-sleeping");
        return confirm(dialog);
      });
      await app.press(rxSleepAll);
      expect(app.shows("devices-error-changed")).toBe(true);
      expect(sent(app)).toEqual([]);
    }
    await app.press(rowMore);
    expect(app.shows(rowUnpair)).toBe(false);
    expect(app.enabled(rowSleep)).toBe(false);
    expect(app.enabled(rowShutdown)).toBe(false);
  });

  test("offline receiver actions stay disabled while unsupported actions are hidden", async () => {
    const app = await launch({ dongle: true });
    for (const device of [{ ...tracker, target: null }, { ...tracker, online: false }]) {
      await app.host.send("snapshot", { receivers: [receiver], trackers: [device], untrackedDevices: [] });
      for (const selector of [rxIdentifyAll, rxSleepAll, rxShutdownAll]) {
        expect(app.shows(selector)).toBe(true);
        expect(app.enabled(selector)).toBe(false);
      }
      expect(app.shows(rowIdentify)).toBe(true);
      expect(app.enabled(rowIdentify)).toBe(false);
      expect(app.enabled(rowMore)).toBe(true);
      await app.press(rowMore);
      expect(app.shows(rowSleep)).toBe(true);
      expect(app.enabled(rowSleep)).toBe(false);
      expect(app.shows(rowShutdown)).toBe(true);
      expect(app.enabled(rowShutdown)).toBe(false);
      expect(app.shows(rowUnpair)).toBe(false);
      await app.keyboard.press("escape");
    }
    const capabilities = {
      ...tracker.capabilities,
      identify: false,
      unpair: false,
      power: { ...tracker.capabilities.power, womSleep: false, shutdown: false },
    };
    await app.host.send("snapshot", { receivers: [receiver], trackers: [{ ...tracker, capabilities }], untrackedDevices: [] });
    await app.press(rowMore);
    for (const selector of [rowIdentify, rowSleep, rowShutdown, rowUnpair, rxIdentifyAll, rxSleepAll, rxShutdownAll]) {
      expect(app.shows(selector)).toBe(false);
    }
  });

  test("receiver maintenance keeps clearing all pairings behind confirmation", async () => {
    const app = await launch({ dongle: true });
    const maintain = async (name: string) => {
      await app.press(rxMore);
      await app.press(rxMaint(name));
    };
    expect(app.shows(`id:slimenrf-rx-more-${receiver.serial}`)).toBe(false);
    await maintain("clearAllPairings");
    expect(sent(app)).toEqual([]);
    app.onDialog(confirm);
    const commands = ["relayDiagnostics", "reboot", "enterDfu", "clearAllPairings"];
    for (const command of commands) await maintain(command);
    await app.press(rxFirmware);
    expect(sent(app)).toEqual([...commands.map(toReceiver), { firmware: receiver.serial }]);
  });

  test("a replacement detail feed clears failures and ignores late frames from the old tracker", () => {
    const target = signal<string | undefined>("foot");
    const frames = new Map<string, (value: number) => void>();
    const stopped: string[] = [];
    const detail = observeDetail(target, (key, publish: (value: number) => void) => {
      if (key === "offline") throw new Error("disconnected");
      frames.set(key, publish);
      publish(key === "foot" ? 12 : 34);
      return () => { stopped.push(key); };
    });

    expect(detail.value()).toBe(12);
    target.set("offline");
    expect(detail.value()).toBe(null);
    expect(detail.failed()).toBe(true);
    target.set("hip");
    frames.get("foot")!(56);
    expect(detail.failed()).toBe(false);
    expect(detail.value()).toBe(34);
    frames.get("hip")!(78);
    expect(detail.value()).toBe(78);
    target.set(undefined);
    expect(detail.value()).toBe(null);
    expect(stopped).toEqual(["foot", "hip"]);
  });

  test("Tracker details show the reported UF2 version only while available", async () => {
    const app = await open("../../test/fixtures/manualMounting.tsx", {
      width: 1280, height: 940, platform: "linux", host: {},
    });
    await app.waitFor("Firmware version");
    await app.press("Advanced diagnostics & live charts");
    expect(app.shows("Bootloader")).toBe(false);
    expect(app.accessibility("id:firmware-refresh")).toBeNull();
    await app.host.send("details", { bootloaderVersion: "0.11.0" });
    await app.waitFor("UF2 0.11.0");
    expect(app.shows("Bootloader")).toBe(true);
    await app.host.send("details", { bootloaderVersion: "0.12.1" });
    await app.waitFor("UF2 0.12.1");
    await app.host.send("details", {});
    await app.waitUntil(() => !app.shows("Bootloader"));
    expect(app.shows("UF2 0.12.1")).toBe(false);
  });

  test("firmware details refresh only the selected device and retain its data until a reply", async () => {
    const app = await open("../../test/fixtures/deviceFirmware.tsx", {
      width: 1120, height: 920, platform: "linux", host: {},
    });
    for (const dongle of [false, true]) {
      if (dongle) await app.host.send("dongle", true);
      await app.press(dongle ? "Advanced hardware & RF live charts" : "Advanced diagnostics & live charts");
      const target = dongle ? "promicro_nrf52840/nrf52840/receiver_cdc_usb" : "xiao_ble/nrf54l15/cpuapp/sense_ext_ant_spi_imu";
      await app.waitFor(target);
      expect(app.shows(dongle ? "UF2 0.11.0" : "MCUboot")).toBe(true);
      expect(app.shows("12/17/2026 08:04:31")).toBe(true);
      expect(app.shows("196608 B")).toBe(true);
      expect(app.shows("0x00027000")).toBe(true);
      const texts = app.texts();
      expect(texts[texts.indexOf("Protocol Version") + 1]).toBe("2");
      expect(texts[texts.indexOf("OTA protocol") + 1]).toBe("4");
      const card = app.layout("id:device-hardware")!;
      const board = app.layout("id:firmware-target")!;
      expect(board.x).toBeGreaterThan(card.x);
      expect(board.x + board.width).toBeLessThan(card.x + card.width);
      if (!dongle) expect(board.height).toBeGreaterThan(20);

      await app.press("label:Refresh firmware info");
      await app.waitFor("Refreshing…");
      expect(app.enabled("id:firmware-refresh")).toBe(false);
      expect(app.shows("1.2.3")).toBe(true);
      await app.host.send("result", dongle ? "success" : "failed");
      await app.waitFor(dongle ? "Info refreshed" : "Refresh failed");
      expect(app.enabled("id:firmware-refresh")).toBe(true);
      expect(app.shows(dongle ? "1.2.4" : "1.2.3")).toBe(true);
      expect(app.shows(target)).toBe(true);
    }
  });

  test("Tracker details keep raw rotation, output rotation and position independent", async () => {
    const app = await open("../../test/fixtures/manualMounting.tsx", {
      width: 1280, height: 940, platform: "linux", host: {},
    });
    const reading = (label: string) => {
      const texts = app.texts();
      const index = texts.indexOf(label);
      return index < 0 ? undefined : texts[index + 1];
    };
    await app.press("Advanced diagnostics & live charts");
    await app.waitFor("Raw rotation (°)");
    await app.host.send("pose", {
      rawRotationDeg: [-123.75, 6, 8.25], rotationDeg: [12, -34.5, 0], positionM: [0, 1.625, -0.007],
    });
    await app.waitFor("0.000 / 1.625 / -0.007");
    expect(reading("Raw rotation (°)")).toBe("-123.75 / 6.00 / 8.25");
    expect(reading("Output rotation (°)")).toBe("12.00 / -34.50 / 0.00");
    expect(reading("Position X/Y/Z (m)")).toBe("0.000 / 1.625 / -0.007");

    await app.host.send("pose", { rawRotationDeg: null, rotationDeg: [0, 90, 0], positionM: null });
    await app.waitFor("0.00 / 90.00 / 0.00");
    expect(reading("Raw rotation (°)")).toBe("—");
    expect(reading("Position X/Y/Z (m)")).toBe("—");
  });

  test("TrackerDetailPage reactively hides Calibrate when no calibration extension tab is available", async () => {
    const app = await launch({ udp: true, disableSlimeNrf: true, noCalibrationTab: true });
    const wifiId = "udp:AA:BB:CC:DD:EE:FF:0";
    const wifiTracker: TrackerManagementSnapshot = {
      ...tracker,
      persistentId: wifiId,
      target: { wifiUdp: { deviceId: wifiId, host: "192.168.0.4" } },
      capabilities: {
        ...tracker.capabilities,
        family: "espWifi",
        link: { wifiUdp: { host: "192.168.0.4" } },
        forget: true,
        firmwareUpdate: {
          ...tracker.capabilities.firmwareUpdate,
          esbApp: false,
          esbBootloader: false,
          espArduinoOta: "available",
        },
      },
    };
    await app.host.send("snapshot", { receivers: [], trackers: [wifiTracker], untrackedDevices: [] });
    await app.waitFor("id:tracker-device-controls");
    expect(app.shows("id:tracker-calibrate")).toBe(false);

    await app.host.send("calibrationTabVisible", true);
    await app.waitFor("id:tracker-calibrate");

    await app.host.send("calibrationTabVisible", false);
    await app.waitUntil(() => !app.shows("id:tracker-calibrate"));
  });

  test("TrackerDetailPage hides all SlimeNRF remote controls when dev.dangovr.dangofbt.slimenrf is inactive", async () => {
    const app = await launch({ disableSlimeNrf: true });
    await app.waitFor("Foot");
    for (const selector of [
      "id:tracker-device-controls",
      "id:tracker-wom-minutes",
      "id:tracker-write-only-settings",
      "id:tracker-sleep",
      "id:tracker-shutdown",
      "id:tracker-identify",
      "id:tracker-calibrate",
      "id:tracker-firmware",
      "id:tracker-maintenance-menu",
    ]) {
      expect(app.shows(selector)).toBe(false);
    }

    await app.host.send("slimeNrfEnabled", true);
    await app.waitFor("id:tracker-device-controls");
    expect(app.shows("id:tracker-identify")).toBe(true);
    expect(app.shows("id:tracker-calibrate")).toBe(true);
    expect(app.shows("id:tracker-firmware")).toBe(true);
    expect(app.shows("id:tracker-maintenance-menu")).toBe(true);
    expect(app.shows("id:tracker-write-only-settings")).toBe(true);
    expect(app.shows("id:tracker-sleep")).toBe(false);
    expect(app.shows("id:tracker-shutdown")).toBe(false);
    expect(app.shows("id:tracker-wom-minutes")).toBe(false);

    await app.host.send("slimeNrfEnabled", false);
    await app.waitUntil(() => !app.shows("id:tracker-device-controls"));
    expect(app.shows("id:tracker-wom-minutes")).toBe(false);
    expect(app.shows("id:tracker-write-only-settings")).toBe(false);
    expect(app.shows("id:tracker-sleep")).toBe(false);
    expect(app.shows("id:tracker-shutdown")).toBe(false);
  });

  test("DongleDetailPage hides all SlimeNRF remote controls when dev.dangovr.dangofbt.slimenrf is inactive", async () => {
    const app = await launch({ dongle: true, disableSlimeNrf: true });
    await app.waitFor("Studio");
    expect(app.shows("id:dongle-settings-pair")).toBe(true);
    expect(app.shows(`id:dongle-paired-row-${tracker.persistentId}`)).toBe(true);
    for (const selector of [
      "id:dongle-batch-commands",
      rxBatch,
      "id:dongle-identify-all",
      rxIdentifyAll,
      "id:dongle-sleep-all",
      rxSleepAll,
      "id:dongle-shutdown-all",
      rxShutdownAll,
      "id:dongle-firmware",
      rxFirmware,
      "id:dongle-maintenance-menu",
      `id:slimenrf-rx-more-${receiver.serial}`,
      `id:slimenrf-rx-controls-${receiver.serial}`,
      rowIdentify,
      rowMore,
      "id:dongle-channel-summary",
      "id:devices-channel-panel",
    ]) {
      expect(app.shows(selector)).toBe(false);
    }

    await app.host.send("slimeNrfEnabled", true);
    await app.waitFor(rxIdentifyAll);
    expect(app.shows(rxSleepAll)).toBe(true);
    expect(app.shows(rxShutdownAll)).toBe(true);
    expect(app.shows(rxMore)).toBe(true);
    expect(app.shows(`id:slimenrf-rx-more-${receiver.serial}`)).toBe(false);
    expect(app.shows(rowIdentify)).toBe(true);
    expect(app.shows(rowMore)).toBe(true);
    expect(app.shows("id:dongle-detail-channel-toggle")).toBe(true);
    expect(app.shows("id:devices-channel-panel")).toBe(false);

    await app.host.send("slimeNrfEnabled", false);
    await app.waitUntil(() => !app.shows(rxIdentifyAll));
    expect(app.shows(rxSleepAll)).toBe(false);
    expect(app.shows(rxShutdownAll)).toBe(false);
    expect(app.shows(rxMore)).toBe(false);
    expect(app.shows(rowIdentify)).toBe(false);
    expect(app.shows(rowMore)).toBe(false);
    expect(app.shows("id:dongle-channel-summary")).toBe(false);
  });

  test("firmware magnetometer hides interactive toggle and dispatches nothing when dev.dangovr.dangofbt.slimenrf is disabled", async () => {
    const app = await launch({ magnetometer: true, disableSlimeNrf: true });
    await app.host.send("details", { magnetometer: { control: "firmware", enabled: false } });
    await app.waitFor("tracker-infos-magnetometer-status-v1 DISABLED");
    expect(app.shows("id:tracker-magnetometer")).toBe(false);
    expect(sent(app)).toEqual([]);

    await app.host.send("slimeNrfEnabled", true);
    await app.waitFor("id:tracker-magnetometer");
    expect(app.enabled("id:tracker-magnetometer")).toBe(true);

    await app.host.send("slimeNrfEnabled", false);
    await app.waitUntil(() => !app.shows("id:tracker-magnetometer"));
    expect(app.shows("tracker-infos-magnetometer-status-v1 DISABLED")).toBe(true);
    expect(sent(app)).toEqual([]);
  });

  test("TrackerDetailPage avoids duplicate Tracker controls titles when dev.dangovr.dangofbt.slimenrf and a third-party tracker action are both active", async () => {
    const app = await launch();
    await app.waitFor("id:tracker-device-controls");
    await app.host.send("enableThirdPartyTrackerAction", "test.thirdparty.actions");
    await app.waitFor("id:tracker-host-controls");
    await app.waitFor("id:third-party-tracker-action");

    const controlsTitleCount = app.texts().filter((text) => text === "devices-tracker-controls").length;
    expect(controlsTitleCount).toBe(1);
    expect(app.shows("settings-sidebar-plugins")).toBe(true);

    await app.press("id:tracker-identify");
    await app.press("id:third-party-tracker-action");
    expect(sent(app)).toEqual([
      toTracker("identify"),
      { thirdPartyAction: tracker.persistentId },
    ]);
  });

  test("disabling dev.dangovr.dangofbt.slimenrf during tracker shutdown confirmation dispatches zero commands", async () => {
    const app = await launch();
    await app.waitFor("id:tracker-maintenance-menu");
    app.onDialog(async (dialog) => {
      await app.waitUntil(() => !app.shows("id:tracker-device-controls"));
      return confirm(dialog);
    });
    await app.host.send("nextSlimeNrfEnabled", false);
    await pressTrackerMaint(app, "shutdown");
    expect(sent(app)).toEqual([]);
  });

  test("disabling dev.dangovr.dangofbt.slimenrf during receiver maintenance confirmation dispatches zero commands", async () => {
    for (const action of ["reboot", "enterDfu", "clearAllPairings"] as const) {
      const app = await launch({ dongle: true });
      await app.waitFor(rxMore);
      await app.press(rxMore);
      await app.waitFor(rxMaint(action));
      app.onDialog(async (dialog) => {
        await app.waitUntil(() => !app.shows(rxMore));
        return confirm(dialog);
      });
      await app.host.send("nextSlimeNrfEnabled", false);
      await app.press(rxMaint(action));
      expect(sent(app)).toEqual([]);
    }
  });

  test("replacing slot or RF address during paired-row confirmation aborts without dispatching", async () => {
    for (const mutation of [
      { slot: 9, rfAddr: wireless.rfAddr },
      { slot: wireless.slot, rfAddr: [1, 2, 3, 4, 5, 199] as const },
    ]) {
      const app = await launch({ dongle: true });
      await app.waitFor(rowMore);
      const mutatedWireless = { ...wireless, slot: mutation.slot, rfAddr: mutation.rfAddr };
      const mutatedTracker: TrackerManagementSnapshot = {
        ...tracker,
        rssiDbm: -77,
        target: { wireless: mutatedWireless },
        capabilities: {
          ...tracker.capabilities,
          link: { wirelessViaReceiver: { receiverSerial: receiver.serial, slot: mutation.slot } },
        },
      };
      app.onDialog(async (dialog) => {
        await app.waitUntil(() => app.shows("tracker-detail-rssi devices-rssi-value -77"));
        return confirm(dialog);
      });
      await app.press(rowMore);
      await app.waitFor(rowShutdown);
      await app.host.send("nextSnapshot", {
        receivers: [receiver],
        trackers: [mutatedTracker, external],
        untrackedDevices: [],
      });
      await app.press(rowShutdown);
      await app.waitFor("devices-error-changed");
      expect(sent(app)).toEqual([]);
    }
  });

  test("a throwing third-party tracker panel does not break Manager or generic host tracker controls", async () => {
    const app = await launch();
    await app.waitFor("id:tracker-device-controls");
    await app.host.send("enableThrowingTrackerPanel", "test.broken.panel");
    await app.waitFor("settings-plugins-panel_error Error: boom tracker panel");

    expect(app.shows("id:tracker-device-controls")).toBe(true);
    expect(app.shows("id:tracker-assignment")).toBe(true);
    await app.press("id:tracker-identify");
    expect(sent(app)).toEqual([toTracker("identify")]);
  });

  test("TrackerDetailPage lazy-mounts diagnostic charts and surfaces an inline calibration CTA for accel anomalies", async () => {
    const app = await launch();
    await app.waitFor("id:tracker-core-config");
    expect(app.shows("id:tracker-health-summary")).toBe(true);
    expect(app.shows("id:tracker-charts-mounted")).toBe(false);
    expect(app.shows("id:device-hardware")).toBe(false);

    await app.host.send("anomaly", 1.85);
    await app.waitFor("id:tracker-anomaly-calibrate");
    await app.press("id:tracker-anomaly-calibrate");
    expect(sent(app)).toEqual([{ calibrate: tracker.persistentId }]);

    await app.press("tracker-detail-advanced-diagnostics");
    await app.waitFor("id:tracker-charts-mounted");
    expect(app.shows("id:device-hardware")).toBe(true);
  });

  test("DongleDetailPage lazy-mounts RF charts behind Advanced diagnostics", async () => {
    const app = await launch({ dongle: true });
    await app.waitFor("id:dongle-health-summary");
    expect(app.shows("id:dongle-charts-mounted")).toBe(false);
    expect(app.shows("id:device-hardware")).toBe(false);

    await app.press("dongle-detail-advanced-diagnostics");
    await app.waitFor("id:dongle-charts-mounted");
    expect(app.shows("id:device-hardware")).toBe(true);
  });

  test("DongleDetailPage uses translated auto-channel label, hides duplicate header badges when open, and keeps ChannelPanel open across snapshots", async () => {
    const app = await launch({ dongle: true });
    await app.waitFor("id:dongle-channel-summary");
    await app.host.send("snapshot", {
      receivers: [{ ...receiver, channel: { currentChannel: 18, autoChannel: true, onlineTrackers: 1 } }],
      trackers: [tracker, external],
      untrackedDevices: [],
    });
    await app.waitFor("id:dongle-channel-auto-badge");
    expect(app.texts("id:dongle-channel-auto-badge")[0]).toBe("devices-channel-auto");
    expect(app.shows("devices-channel-auto-active")).toBe(false);

    await app.press("id:dongle-detail-channel-toggle");
    await app.waitFor("id:devices-scan-start");
    expect(app.shows("id:dongle-channel-current-badge")).toBe(false);
    expect(app.shows("id:dongle-channel-auto-badge")).toBe(false);

    // Subsequent snapshot ticks must not collapse the open channel panel.
    await app.host.send("snapshot", {
      receivers: [{ ...receiver, channel: { currentChannel: 18, autoChannel: true, onlineTrackers: 1 } }],
      trackers: [{ ...tracker, rssiDbm: -55 }, external],
      untrackedDevices: [],
    });
    expect(app.shows("id:devices-scan-start")).toBe(true);
  });

  test("TrackerDetailPage preserves open SlimeNRF controls state across magnetometer updates and hides accel CTA for non-calibratable Wi-Fi trackers", async () => {
    const app = await launch({ magnetometer: true });
    await app.waitFor("id:tracker-device-controls");
    await app.host.send("details", { magnetometer: { control: "firmware", enabled: false } });
    await app.waitFor("id:tracker-magnetometer");
    await app.press("devices-tracker-write-only-settings");
    await app.waitFor("id:tracker-wom-minutes");
    await app.press("id:tracker-magnetometer");
    await app.host.send("details", { magnetometer: { control: "firmware", enabled: true } });
    expect(app.accessibility("id:tracker-magnetometer")?.checked).toBe("true");
    expect(app.shows("id:tracker-wom-minutes")).toBe(true);

    const wifiApp = await launch({ udp: true });
    await wifiApp.waitFor("id:tracker-health-summary");
    await wifiApp.host.send("anomaly", 1.9);
    await wifiApp.waitFor("id:tracker-detail-accel-anomaly");
    expect(wifiApp.shows("id:tracker-anomaly-calibrate")).toBe(false);
  });
}
