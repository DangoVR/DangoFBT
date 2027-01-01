import { cleanup, effect, host, mount, nativeModule, signal, Storage, View } from "nsh";
import { Window } from "nsh/desktop";
import type * as Test from "nsh/test";
import activateSlimeNrfManager, {
  analyzeThermalDump,
  createCalibrationWorkspaceState,
  formatAxisBounds,
  parseThermalDumpText,
  PLUGIN_ID as SLIMENRF_PLUGIN_ID,
  rememberCalibrationPoses,
  renderThermalAxisPreviewSvg,
  renderThermalDumpSvg,
  SlimeNrfCalibrationTab,
  ThermalCurveChart,
} from "../../../extensions/slimenrf-manager/index";
import { renderCalibrationPreview3D } from "../../app/AppRoutes";
import type { CalibrationCoverageEvent } from "../../components/Viewport3D";
import {
  createPluginHostDevices,
  createPluginHostI18n,
  createPluginHostPlatform,
  createPluginHostStore,
  devicesWorkspacePluginTabs,
  donglePluginPanels,
  PLUGIN_HOST_API_VERSION,
  receiverMenuPluginActions,
  registerDevicesWorkspaceTab,
  registerDonglePanel,
  registerNavPage,
  registerOfficialPluginId,
  registerQuickCommand,
  registerReceiverMenuAction,
  registerSettingsPanel,
  registerTrackerMenuAction,
  registerTrackerPanel,
  trackerMenuPluginActions,
  unregisterPluginByOwner,
  unregisterPluginPanel,
  type DangoFbtPluginApi,
} from "../../lib/plugins";
import { createPluginUiHost, type CalibrationPreview3DProps } from "../../lib/pluginUi";
import {
  createDeviceManagementController, type CalibrationSessionSnapshot, type CalibrationStage,
  type DeviceManagementBridge, type DeviceManagementSnapshot, type ThermalAxisSnapshot, type TrackerCapabilities,
} from "../../store/deviceManagement";
import {
  persistentTrackerId, trackerKeyId, type EngineStore, type TrackerSummary, type Translate,
} from "../../store";
import { createTestStore } from "../../test/fixtures/engineStore";
import { applyDangoFbtTheme } from "../../themes/presets";

const usb = { directSerial: { portId: "ttyACM1", portGen: 7, identity: "board" } } as const;
const dump = "TCAL\r\n0 20 1 2 3\r\n2 25 2 4 6\r\n5 30 3 6 9\r\n";
const svgPath = "/tmp/Board temperature.svg";

function capabilities(link: TrackerCapabilities["link"]): TrackerCapabilities {
  const wired = typeof link === "object" && "directUsb" in link;
  return {
    family: wired ? "slimeNrfUsbDirect" : "slimeNrfCustom", link,
    identify: false, power: { womSleep: false, womTimeout: false, shutdown: false, reboot: false },
    scanImu: false, unpair: false, forget: false, wifiProvisioning: false,
    calibrations: {
      zro: "available", accel18pose: "available", gyroSensAuto: "available", gyroSensManual: "available",
      magCal: "available", magToggle: "available", magOnline: "available", tcalSettings: "available",
      tcalHeat: "available", tcalDumpChart: wired ? "available" : "requiresWiredUsb",
    },
    resets: { zro: true, acc: true, bat: false, mag: true, tcal: true, fusion: false, factoryReset: false },
    firmwareUpdate: { esbApp: false, esbBootloader: false, uf2: "unsupported", espArduinoOta: "unsupported", espSerial: "unsupported" },
    enterDfu: { uf2: false, ble: false },
    debug: { testMode: false, tdma: false, meow: false },
  };
}

function wireless(persistentId: string, slot: number) {
  const receiverSerial = "radio";
  return {
    persistentId, online: true, firmwareVersion: null, batteryPct: 75, rssiDbm: -50,
    capabilities: capabilities({ wirelessViaReceiver: { receiverSerial, slot } }),
    target: { wireless: { receiverSerial, persistentId, slot, rfAddr: [1, 2, 3, 4, 5, slot] } } as const,
  };
}

const chest = wireless("hid:010203040501", 1);
const hip = wireless("hid:010203040502", 2);

function liveTracker(device: typeof chest, slot: number): TrackerSummary {
  return {
    key: { slot, generation: 3 }, rowRevision: 1, tps: 100, status: { kind: "Active", status: "Ok" },
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadio", wirelessAddr: device.target.wireless.rfAddr } },
  };
}

function CalibrationViewport(props: CalibrationPreview3DProps) {
  effect(() => {
    void Storage.setItem("viewport", JSON.stringify({
      scene: "imu",
      trackerKey: props.trackerKey,
      calibrationGuide: {
        mode: props.mode,
        sessionKey: props.sessionKey,
        axis: props.axis,
        targetTurns: props.targetTurns,
        firmwareCompletedCount: props.firmwareCompletedCount,
        active: props.active,
        resetToken: props.resetToken,
      },
      resetCamera: props.resetCamera ?? 0,
    }));
  });
  cleanup(host.on<CalibrationCoverageEvent>("coverage", (event) => props.onCalibrationCoverage?.(event)));
  return <View testID="fixture-viewport" class={props.class} />;
}

function axis(scale: number): ThermalAxisSnapshot {
  const raw = [[20, scale], [25, 2 * scale], [30, 3 * scale]] as const;
  return {
    raw, linear: raw, mls: raw,
    mlsBand: raw.map(([temp, bias]) => [temp, bias - 0.01, bias + 0.01]),
    extrapolationLow: [[15, 0], raw[0]], extrapolationHigh: [raw[2], [35, 4 * scale]],
    statistics: {
      linearSlope: scale / 5, linearResidualSumSquares: 0, mlsResidualSumSquares: 0,
      adjacentSlopeRange: [scale / 5, scale / 5], biasRange: 2 * scale,
    },
  };
}

const t: Translate = (key, args) => {
  switch (key) {
    case "devices-cal-phase": return `Phase ${args?.phase}, detail ${args?.detail}`;
    case "devices-cal-phase-wait-still": return "Keep the tracker still";
    case "devices-cal-phase-wait-pose": return `Hold pose ${args?.pose}`;
    case "devices-cal-phase-capture-pose": return `Recording pose ${args?.pose}`;
    case "devices-cal-phase-pose-done": return `Recorded ${args?.count} poses`;
    case "devices-cal-phase-wait-rotation": return "Start rotating around the selected axis";
    case "devices-cal-batch-progress": return `Batch ${args?.current} of ${args?.total}`;
    case "devices-cal-poses": return `${args?.count} of 18 poses`;
    case "devices-cal-3d-poses": return `Covered ${args?.covered} poses`;
    case "devices-cal-3d-patches": return `${args?.percent}% (${args?.covered}/${args?.total})`;
    case "devices-cal-3d-turns": return `${args?.turns} of ${args?.target} turns`;
    case "devices-cal-3d-rate": return `${args?.rate} °/s`;
    case "devices-cal-send-on": return "Turn on";
    case "devices-cal-send-off": return "Turn off";
    case "devices-cal-curve-summary": return `${Number(args?.min)}–${Number(args?.max)} °C, ${args?.count} samples`;
    case "devices-cal-curve-axis": return `${String(args?.axis).toUpperCase()} axis`;
    case "devices-cal-curve-slope": return `Slope ${Number(args?.value)}`;
    default: return key;
  }
};

function Fixture() {
  applyDangoFbtTheme("dango-dark", { locale: "en" });
  let current: CalibrationSessionSnapshot;
  let sessionId = 40;
  let stage: CalibrationStage = "dispatched";
  let warning = false;
  let observing: boolean | undefined;
  let curveText = dump;
  cleanup(host.on<boolean>("observing", (value) => { observing = value; }));
  cleanup(host.on<string>("curveText", (value) => { curveText = value; }));
  const trackers = signal<readonly TrackerSummary[]>([liveTracker(hip, 17), liveTracker(chest, 42)]);
  const velocities = signal<Record<string, number>>({});
  const magEnabled = signal<boolean | null>(null);
  const workspace = createCalibrationWorkspaceState();
  const initialTarget = signal<string | null>(chest.persistentId);
  const visible = signal(true);
  let publishSnapshot: ((snap: DeviceManagementSnapshot) => void) | null = null;
  let lastSnapshot: DeviceManagementSnapshot = {
    trackers: [chest, hip], receivers: [],
    untrackedDevices: [{ wiredUsbTracker: {
      ...usb.directSerial, capabilities: capabilities({ directUsb: { portId: usb.directSerial.portId } }),
    } }],
  };
  cleanup(host.on<string>("target", id => initialTarget.set(id)));
  cleanup(host.on<boolean>("visible", value => visible.set(value)));
  cleanup(host.on<TrackerSummary[]>("trackers", (rows) => trackers.set(rows)));
  cleanup(host.on<Record<string, number>>("velocities", (next) => velocities.set(next)));
  cleanup(host.on<boolean>("magEnabled", (enabled) => {
    magEnabled.set(enabled);
    lastSnapshot = {
      ...lastSnapshot,
      trackers: lastSnapshot.trackers.map((row) =>
        row.persistentId === chest.persistentId ? { ...row, magEnabled: enabled } : row,
      ),
    };
    publishSnapshot?.(lastSnapshot);
  }));
  cleanup(host.on<CalibrationStage>("stage", (next) => { stage = next; }));
  cleanup(host.on<boolean>("storageWarning", (next) => { warning = next; }));
  let holdBatchCall: string | undefined;
  cleanup(host.on<string>("holdBatchCall", name => { holdBatchCall = name; }));
  function waitForBatchCall(name: string) {
    holdBatchCall = undefined;
    return new Promise<void>((resolve, reject) => {
      const off = host.on<boolean>(`finish-${name}`, success => {
        off();
        if (success) resolve();
        else reject(new Error(`${name} failed`));
      });
    });
  }
  const calls: Record<string, unknown[]> = {};
  function record(name: string, data: unknown) {
    const history = calls[name] ??= [];
    history.push(data);
    return Storage.setItem(name, JSON.stringify(history));
  }
  const bridge: Partial<DeviceManagementBridge> = {
    onSnapshot(listener) {
      publishSnapshot = listener;
      listener(lastSnapshot);
      return host.on<DeviceManagementSnapshot>("inventory", (next) => {
        lastSnapshot = {
          ...next,
          trackers: next.trackers.map((row) =>
            row.persistentId === chest.persistentId && row.magEnabled === undefined && magEnabled() !== null
              ? { ...row, magEnabled: magEnabled() }
              : row,
          ),
        };
        listener(lastSnapshot);
      });
    },
    async startCalibration(target, kind) {
      if (current?.observing) throw new Error("Busy");
      await record("start", { target, kind });
      if (holdBatchCall === "start") await waitForBatchCall("start");
      observing = undefined;
      stage = "dispatched";
      current = {
        sessionId: ++sessionId, target, kind, stage,
        evidence: { writeReceipt: true, trackerAccepted: false, applied: false, storageWarning: false, details: [] },
      };
      return current;
    },
    async pollCalibration(id) {
      await record("poll", id);
      if (holdBatchCall === "poll") await waitForBatchCall("poll");
      const storageWarning = warning || stage === "appliedWithStorageWarning";
      const applied = stage === "appliedWithStorageWarning" || stage === "applied";
      const trackerAccepted = applied || stage === "accepted" || (typeof stage === "object" && "running" in stage);
      current = { ...current, stage, observing, evidence: { ...current.evidence, trackerAccepted, applied, storageWarning } };
      return current;
    },
    async stopCalibrationObservation(id) {
      await record("stop", id);
      if (holdBatchCall === "stop") await waitForBatchCall("stop");
      const terminal = current.evidence.applied || (typeof current.stage === "object"
        && ("failed" in current.stage || "rejected" in current.stage));
      current = { ...current, observing: false, stage: terminal ? current.stage : "observingStopped" };
      return current;
    },
    async executeAction(action) {
      await record("action", action);
      return "accepted";
    },
    async readDirectTcalDump(target) {
      await record("read", target);
      if (holdBatchCall === "read") await waitForBatchCall("read");
      return curveText;
    },
    async analyzeTcalDump(text) {
      await record("analyze", text);
      if (text === "incomplete") throw new Error("Incomplete dump");
      return { temperatureRangeC: [20, 30], slotIndices: [0, 2, 5], axes: [axis(1), axis(2), axis(3)] };
    },
    async exportTcalSvg(text, path) { await record("export", { text, path }); },
  };
  const controller = createDeviceManagementController(bridge as DeviceManagementBridge);
  const testStore = createTestStore();
  cleanup(() => testStore.store.dispose());
  const engineStore: EngineStore = {
    ...testStore.store,
    t,
    deviceMgmt: controller,
    trackerKeys: () => trackers().map((row) => trackerKeyId(row.key)),
    tracker: (key) => {
      const target = typeof key === "string" ? key : trackerKeyId(key);
      return trackers().find((row) => trackerKeyId(row.key) === target);
    },
  };
  const customNames: Readonly<Record<string, string>> = {
    [chest.persistentId]: "Chest",
    [hip.persistentId]: "Hip",
    board: "Board",
  };
  const pluginUi = createPluginUiHost({
    renderCalibrationPreview3D: host.params.nativeViewport
      ? (previewProps) => renderCalibrationPreview3D(previewProps, {
          t,
          windowVisible: () => true,
          windowForeground: () => true,
        })
      : (previewProps) => <CalibrationViewport {...previewProps} />,
  });
  const hostBusy = signal(false);
  cleanup(host.on<boolean>("hostBusy", (value) => hostBusy.set(value)));
  const baseDevices = createPluginHostDevices(engineStore, {
    pendingCalibrationTarget: () => initialTarget(),
    consumePendingCalibrationTarget: () => {
      void record("consumed", initialTarget());
      initialTarget.set(null);
    },
    trackerDisplayName: (id) => customNames[id] ?? id,
    trackerKey: (id) => {
      const match = trackers().find((row) => persistentTrackerId(row) === id);
      return match ? trackerKeyId(match.key) : null;
    },
    trackerVelocity: (id) => velocities()[id] ?? 0,
    onCalibrationPoseSnapshot: (snapshot) => {
      void record("poseSnapshot", { sessionId: snapshot.sessionId, stage: snapshot.stage });
    },
  });
  const pluginHost: DangoFbtPluginApi = {
    apiVersion: PLUGIN_HOST_API_VERSION,
    platform: createPluginHostPlatform(),
    store: createPluginHostStore(engineStore),
    ui: pluginUi,
    i18n: createPluginHostI18n(engineStore),
    devices: {
      ...baseDevices,
      busy: () => (host.params.ignoreBusy ? false : hostBusy() || controller.busy()),
    },
    registerDonglePanel,
    registerTrackerPanel,
    registerSettingsPanel,
    registerNavPage,
    registerDevicesWorkspaceTab,
    registerReceiverMenuAction,
    registerTrackerMenuAction,
    registerQuickCommand,
    unregister: unregisterPluginPanel,
  };
  cleanup(host.on("pollWhileHidden", async () => {
    const result = await controller.pollCalibration(current.sessionId);
    rememberCalibrationPoses(workspace, result);
    await record("hiddenPoll", result.stage);
  }));
  cleanup(host.on("busyRead", () => {
    holdBatchCall = "read";
    void controller.readDirectTcalDump(usb);
  }));
  cleanup(controller.dispose);
  cleanup(registerOfficialPluginId(SLIMENRF_PLUGIN_ID));
  if (typeof host.params.chartDump === "string") {
    const analysis = analyzeThermalDump(host.params.chartDump);
    return (
      <View class="flex-1 bg-background p-4">
        <ThermalCurveChart analysis={analysis} ui={pluginUi} t={t} />
      </View>
    );
  }
  if (host.params.viaActivate) {
    const dispose = activateSlimeNrfManager(pluginHost);
    cleanup(() => {
      dispose();
      unregisterPluginByOwner(SLIMENRF_PLUGIN_ID);
    });
    const tab = devicesWorkspacePluginTabs().find(
      (entry) => entry.pluginId === SLIMENRF_PLUGIN_ID && entry.value === "calibration",
    );
    return (
      <If when={visible()}>
        {tab ? tab.render() : null}
      </If>
    );
  }
  return (
    <If when={visible()}>
      <SlimeNrfCalibrationTab
        host={pluginHost}
        workspaceState={workspace}
        isBusy={host.params.ignoreBusy ? () => false : () => controller.busy()}
        saveSvgPath={async () => svgPath}
        analyzeTcalDump={(text) => controller.analyzeTcalDump(text)}
        exportTcalSvg={(text, path) => controller.exportTcalSvg(text, path)}
      />
    </If>
  );
}

if (host.params.fixture) {
  mount(() => <Window id="main" title="Calibration"><Fixture /></Window>);
} else {
  const { expect, open, test } = nativeModule<typeof Test>("nsh/test");
  const launch = (
    width = 1280,
    nativeViewport = false,
    extraParams?: Record<string, unknown>,
  ) => open("./CalibrationTab.test.tsx", {
    platform: "linux",
    width,
    height: 2200,
    clock: {},
    host: { params: { fixture: true, nativeViewport, ...extraParams } },
  });
  const sent = (app: Test.App, name: string): unknown[] => JSON.parse(app.storage()[name] ?? "[]");
  const viewport = (app: Test.App) => JSON.parse(app.storage().viewport ?? "null");
  async function sendSetting(app: Test.App, id: string, enabled: boolean) {
    const on = `id:${id}-on`;
    const off = `id:${id}-off`;
    expect(app.accessibility(on)?.role).toBe("button");
    expect(app.accessibility(off)?.role).toBe("button");
    if (enabled) {
      expect(app.accessibility(on)?.selected).not.toBe(true);
      expect(app.accessibility(off)?.selected).not.toBe(true);
    }
    await app.press(enabled ? on : off);
    await app.waitUntil(() => app.accessibility(enabled ? on : off)?.selected === true);
    expect(app.accessibility(enabled ? off : on)?.selected).not.toBe(true);
  }
  async function enterNumber(app: Test.App, selector: string, value: number) {
    await app.clear(selector);
    await app.type(selector, String(value));
    await app.submit(selector);
  }
  async function observe(app: Test.App, stage: CalibrationStage, label: string) {
    await app.host.send("stage", stage);
    if (stage === "applied") await app.waitFor("id:cal-stop", { state: "gone" });
    await app.waitFor(label);
  }
  async function openAdvancedCal(app: Test.App) {
    if (!app.shows("id:devices-cal-advanced-content")) {
      await app.press("devices-cal-advanced-section");
    }
  }
  async function running(app: Test.App, phase: number, active: boolean, label: string, detail = 0) {
    await observe(app, { running: { phase, detail } }, label);
    expect(viewport(app).calibrationGuide.active).toBe(active);
  }

  test("the picker switches between wireless and direct USB without mixing target identities", async () => {
    const app = await launch(1280, true);
    await app.waitFor("Chest · devices-cal-wireless");
    expect(app.shows("devices-cal-bias")).toBe(false);
    expect(app.shows("devices-cal-requires-usb")).toBe(true);
    await openAdvancedCal(app);
    for (const guide of ["gyro", "mag", "accel"]) {
      await app.press(`devices-cal-${guide}`);
      await app.waitFor("label:preview-tracking");
      await app.press("id:cal-3d-camera");
    }
    await app.press("devices-cal-tcal");
    await app.waitFor("devices-cal-requires-usb");
    expect(app.shows("id:cal-read-curve")).toBe(false);
    await app.press("id:cal-target");
    await app.press("Board · devices-cal-usb");
    await app.press("devices-cal-accel");
    await app.waitFor("devices-cal-3d-wireless");
    expect(app.layout("label:preview-tracking")).toBeNull();
    await app.press("devices-cal-zro");
    await app.press("id:cal-zro-start");
    expect(sent(app, "start")).toEqual([{ target: usb, kind: "gyroZro" }]);
    await observe(app, "applied", "devices-cal-applied");
    await app.press("id:cal-target");
    await app.press("Chest · devices-cal-wireless");
    await app.press("id:cal-zro-start");
    expect(sent(app, "start")[1]).toEqual({ target: chest.target, kind: "gyroZro" });
  });

  test("compact picker and gyro controls send the selected axis and turns to the chosen tracker", async () => {
    const app = await launch(390);
    await app.press("id:cal-target");
    await app.press("Hip · devices-cal-wireless");
    await openAdvancedCal(app);
    await app.press("devices-cal-gyro");
    await app.press("id:cal-gyro-z");
    await enterNumber(app, "id:cal-revolutions", 9);
    expect(viewport(app)).toMatchObject({
      trackerKey: "17:3", calibrationGuide: { mode: "gyroAxis", axis: "z", targetTurns: 9 },
    });
    const stage = app.layout("id:fixture-viewport")!;
    const start = app.layout("id:cal-gyro-start")!;
    expect(stage.height).toBeGreaterThan(0);
    expect(start.y + start.height).toBeLessThanOrEqual(stage.y);
    await app.press("id:cal-gyro-start");
    await app.waitFor("devices-cal-received");
    expect(sent(app, "start")).toEqual([
      { target: hip.target, kind: { gyroSensitivity: { axis: "z", revolutions: 9 } } },
    ]);
  });

  test("returning to calibration restores the tracker, guide, axis, turns and batch selection without replaying a target", async () => {
    const app = await launch();
    await app.press("id:cal-target");
    await app.press("Hip · devices-cal-wireless");
    await app.press("id:cal-batch-board");
    await openAdvancedCal(app);
    await app.press("devices-cal-gyro");
    await app.press("id:cal-gyro-y");
    await enterNumber(app, "id:cal-revolutions", 8);
    await app.host.send("visible", false);
    expect(app.shows("id:cal-target")).toBe(false);
    await app.host.send("visible", true);
    await app.waitFor("Hip · devices-cal-wireless");
    expect(app.shows("id:cal-gyro-start")).toBe(true);
    expect(app.accessibility("id:cal-batch-board")?.checked).toBe("false");
    expect(viewport(app)).toMatchObject({ trackerKey: "17:3", calibrationGuide: { axis: "y", targetTurns: 8 } });
    expect(sent(app, "consumed")).toEqual([chest.persistentId]);
    await app.host.send("target", "board");
    await app.waitFor("Board · devices-cal-usb");
    expect(sent(app, "consumed")).toEqual([chest.persistentId, "board"]);
    expect(sent(app, "start")).toEqual([]);
  });

  test("a disconnected, external or unsupported tracker never offers a calibration command", async () => {
    const app = await launch();
    const wifi = capabilities({ wifiUdp: { host: "tracker.local" } });
    const unavailable = {
      ...wifi, family: "espWifi", calibrations: Object.fromEntries(Object.keys(wifi.calibrations).map((key) => [key, "unsupported"])),
      resets: { ...wifi.resets, acc: false, zro: false, mag: false, tcal: false },
    };
    for (const [tracker, explanation] of [
      [{ ...chest, online: false }, "devices-cal-reconnect"],
      [{ ...chest, target: null, capabilities: { ...unavailable, family: { external: "VMC" }, link: "external" } }, "devices-cal-managed-elsewhere"],
      [{ ...chest, target: { wifiUdp: { deviceId: chest.persistentId, host: "tracker.local" } }, capabilities: unavailable }, "devices-cal-unavailable"],
    ] as const) {
      await app.host.send("inventory", { receivers: [], trackers: [tracker], untrackedDevices: [] });
      await app.waitFor(explanation);
      expect(app.shows("id:cal-zro-start")).toBe(false);
      expect(app.shows("id:cal-batch-start")).toBe(false);
    }
  });

  test("a write receipt or tracker acceptance alone never reports an applied calibration", async () => {
    const app = await launch();
    await app.waitFor("devices-cal-still");
    await app.press("id:cal-zro-start");
    await app.waitFor("devices-cal-received");
    expect(app.shows("devices-cal-applied")).toBe(false);
    expect(app.enabled("id:cal-zro-start")).toBe(false);
    expect(app.accessibility("id:cal-session-progress")?.role).toBe("progressbar");
    await observe(app, "accepted", "devices-cal-accepted");
    expect(app.shows("devices-cal-applied")).toBe(false);
    await observe(app, "appliedWithStorageWarning", "devices-cal-storage-warning");
    expect(app.shows("id:cal-session-progress")).toBe(false);
    expect(app.shows("devices-cal-applied")).toBe(false);
    await app.press("id:cal-zro-start");
    await observe(app, { uncertain: { reason: "TRACKER_EVENT_TIMEOUT" } }, "devices-cal-uncertain");
    expect(app.shows("devices-cal-applied")).toBe(false);
    expect(app.shows("TRACKER_EVENT_TIMEOUT")).toBe(false);
  });

  test("observation continues through preparation and stops on each terminal result, including storage warnings in evidence", async () => {
    const app = await launch();
    for (const [stage, label] of [
      [{ rejected: { reason: "busy" } }, "devices-cal-rejected"],
      [{ failed: { reason: "movement" } }, "devices-cal-failed"],
      [{ uncertain: { reason: "timeout" } }, "devices-cal-uncertain"],
      ["appliedWithStorageWarning", "devices-cal-storage-warning"],
      ["applied", "devices-cal-applied"],
    ] as const) {
      await app.press("id:cal-zro-start");
      await observe(app, "preparing", "devices-cal-preparing");
      await observe(app, stage, label);
      const polls = sent(app, "poll");
      await app.clock!.runFor(1000);
      expect(sent(app, "poll")).toEqual(polls);
    }
    await app.press("id:cal-zro-start");
    await app.host.send("storageWarning", true);
    await observe(app, "applied", "devices-cal-storage-warning");
    expect(app.shows("devices-cal-applied")).toBe(false);
  });

  test("an uncertain lease keeps polling and can be stopped after late confirmation without losing the result", async () => {
    const app = await launch();
    await app.press("id:cal-zro-start");
    await app.host.send("observing", true);
    await observe(app, { uncertain: { reason: "timeout" } }, "devices-cal-uncertain");
    expect(app.enabled("id:cal-stop")).toBe(true);
    expect(app.enabled("id:cal-zro-start")).toBe(false);
    await app.host.send("stage", "applied");
    await app.waitFor("devices-cal-applied");
    expect(app.enabled("id:cal-stop")).toBe(true);
    await app.press("id:cal-stop");
    await app.waitFor("id:cal-stop", { state: "gone" });
    expect(sent(app, "stop")).toEqual([41]);
    expect(app.shows("devices-cal-applied")).toBe(true);
    expect(app.shows("devices-cal-stopped")).toBe(false);
    const polls = sent(app, "poll");
    await app.clock!.runFor(1000);
    expect(sent(app, "poll")).toEqual(polls);
  });

  test("an explicit end of observation overrides an otherwise active stage", async () => {
    const app = await launch();
    await app.press("id:cal-zro-start");
    await app.host.send("observing", false);
    await observe(app, "accepted", "devices-cal-accepted");
    expect(app.shows("id:cal-stop")).toBe(false);
    expect(app.enabled("id:cal-zro-start")).toBe(true);
  });

  test("next axis releases the lease without starting, and retry waits for release before starting", async () => {
    const app = await launch();
    await openAdvancedCal(app);
    await app.press("devices-cal-gyro");
    await app.press("id:cal-gyro-start");
    await app.host.send("observing", true);
    await observe(app, "appliedWithStorageWarning", "devices-cal-storage-warning");
    await app.press("id:cal-next-axis");
    await app.waitUntil(() => viewport(app).calibrationGuide.axis === "y");
    expect(sent(app, "stop")).toEqual([41]);
    expect(sent(app, "start")).toHaveLength(1);
    expect(app.shows("devices-cal-storage-warning")).toBe(true);
    await app.press("id:cal-gyro-start");
    await app.host.send("observing", true);
    await observe(app, { failed: { reason: "motion" } }, "devices-cal-failed");
    await app.press("devices-cal-retry");
    await app.waitUntil(() => sent(app, "start").length === 3);
    expect(sent(app, "stop")).toEqual([41, 42]);
    expect(sent(app, "start")[2]).toEqual(sent(app, "start")[1]);
  });

  test("firmware steps use localized instructions and preserve unknown phase and detail numbers", async () => {
    const app = await launch();
    await app.press("id:cal-zro-start");
    for (const [phase, label] of [
      [1, "identify"], [3, "retrim"], [8, "retry"], [12, "freeze"], [14, "probation"],
      [17, "confirm"], [18, "storage"], [19, "coverage"],
    ] as const) {
      await observe(app, { running: { phase, detail: 0 } }, `devices-cal-phase-${label}`);
    }
    await observe(app, { running: { phase: 42, detail: 123 } }, "Phase 42, detail 123");
    expect(app.enabled("id:cal-stop")).toBe(true);
  });

  test("gyro calibration sends the selected PCB axis and turns, and preparing another axis does not start it", async () => {
    const app = await launch();
    await openAdvancedCal(app);
    await app.press("devices-cal-gyro");
    expect(viewport(app)).toEqual({
      scene: "imu", trackerKey: "42:3", resetCamera: 0,
      calibrationGuide: { mode: "gyroAxis", sessionKey: `manual:${chest.persistentId}`, axis: "x", targetTurns: 10, resetToken: 0, active: false },
    });
    const stage = app.layout("id:fixture-viewport")!;
    const start = app.layout("id:cal-gyro-start")!;
    expect(stage.width).toBeGreaterThan(0);
    expect(start.x + start.width).toBeLessThanOrEqual(stage.x);
    await app.press("id:cal-3d-reset");
    expect(viewport(app).calibrationGuide.resetToken).toBe(1);
    await app.press("id:cal-gyro-y");
    await enterNumber(app, "id:cal-revolutions", 12);
    expect(viewport(app).calibrationGuide).toMatchObject({ axis: "y", targetTurns: 12, resetToken: 1, active: false });
    await app.press("id:cal-gyro-start");
    const first = { target: chest.target, kind: { gyroSensitivity: { axis: "y", revolutions: 12 } } };
    expect(sent(app, "start")).toEqual([first]);
    expect(viewport(app).calibrationGuide).toMatchObject({ resetToken: 2, active: true });
    await running(app, 2, false, "Keep the tracker still");
    await running(app, 4, false, "devices-cal-phase-collect");
    await running(app, 9, true, "Start rotating around the selected axis");
    await app.host.send("coverage", {
      mode: "gyroAxis", covered: 3, total: 12, turns: 3.96, targetTurns: 12, rateDps: -42.7,
    } satisfies CalibrationCoverageEvent);
    await app.waitFor("4.0 of 12 turns");
    expect(app.shows("-43 °/s")).toBe(true);
    await running(app, 13, false, "devices-cal-phase-validate");
    await running(app, 15, false, "devices-cal-phase-apply-pending");
    await running(app, 16, false, "devices-cal-applied");
    await observe(app, "applied", "devices-cal-applied");
    expect(viewport(app).calibrationGuide.active).toBe(false);
    await app.press("id:cal-next-axis");
    expect(viewport(app).calibrationGuide).toMatchObject({ axis: "z", resetToken: 2, active: false });
    expect(app.shows("4.0 of 12 turns")).toBe(false);
    expect(app.shows("-43 °/s")).toBe(false);
    expect(sent(app, "start")).toEqual([first]);
    await app.press("id:cal-gyro-start");
    expect(sent(app, "start")[1]).toMatchObject({ kind: { gyroSensitivity: { axis: "z" } } });
    expect(viewport(app).calibrationGuide).toMatchObject({ resetToken: 3, active: true });
  });

  test("gyro coverage survives remounts and completion uses the recorded goal, not the next request", async () => {
    const app = await launch();
    await openAdvancedCal(app);
    await app.press("devices-cal-gyro");
    await app.press("id:cal-gyro-start");
    const event = { mode: "gyroAxis", covered: 10, total: 10, turns: 10, targetTurns: 10, rateDps: 0 } as const;
    await app.host.send("coverage", event);
    await app.waitFor("10.0 of 10 turns");
    const guide = viewport(app).calibrationGuide;
    expect(guide).toMatchObject({ sessionKey: "41", resetToken: 1 });
    await app.host.send("visible", false);
    await app.host.send("visible", true);
    await app.waitFor("id:fixture-viewport");
    expect(viewport(app).calibrationGuide).toEqual(guide);
    expect(app.shows("10.0 of 10 turns")).toBe(true);
    await app.host.send("coverage", { ...event, covered: 0, turns: 0 });
    await app.waitFor("0.0 of 10 turns");
    await app.host.send("coverage", event);
    await observe(app, "applied", "devices-cal-applied");
    await enterNumber(app, "id:cal-revolutions", 15);
    expect(viewport(app).calibrationGuide).toMatchObject({ sessionKey: "41", targetTurns: 10, active: false });
    expect(app.shows("10.0 of 10 turns")).toBe(true);
    expect(app.shows("devices-cal-3d-done")).toBe(true);
    await app.press("id:cal-gyro-y");
    expect(viewport(app).calibrationGuide.targetTurns).toBe(15);
    await app.press("id:cal-gyro-x");
    expect(viewport(app).calibrationGuide.targetTurns).toBe(10);
    await app.press("id:cal-gyro-start");
    await app.waitFor("0.0 of 15 turns");
    expect(viewport(app).calibrationGuide).toMatchObject({ sessionKey: "42", targetTurns: 15 });
    expect(app.shows("devices-cal-3d-done")).toBe(false);
  });

  test("both one turn and a hundred turns are valid gyro calibration requests", async () => {
    const app = await launch();
    await openAdvancedCal(app);
    await app.press("devices-cal-gyro");
    await app.press("id:cal-gyro-x");
    for (const revolutions of [1, 100]) {
      await enterNumber(app, "id:cal-revolutions", revolutions);
      if (revolutions === 100) {
        expect(viewport(app).calibrationGuide.targetTurns).toBe(1);
        await app.press("id:cal-3d-reset");
      }
      expect(viewport(app).calibrationGuide).toMatchObject({ mode: "gyroAxis", axis: "x", targetTurns: revolutions });
      await app.press("id:cal-gyro-start");
      await app.waitFor("devices-cal-received");
      await observe(app, "applied", "devices-cal-applied");
    }
    expect(sent(app, "start")).toEqual([1, 100].map((revolutions) => ({
      target: chest.target, kind: { gyroSensitivity: { axis: "x", revolutions } },
    })));
  });

  test("manual gyro adjustments retain signed centidegrees and reset only on confirmation", async () => {
    const app = await launch();
    await openAdvancedCal(app);
    await app.press("devices-cal-gyro");
    expect(app.shows("devices-cal-manual-section")).toBe(true);
    expect(app.shows("id:cal-manual-apply")).toBe(true);
    await enterNumber(app, "id:cal-manual-x", -15);
    await enterNumber(app, "id:cal-manual-y", 3);
    await enterNumber(app, "id:cal-manual-z", 0);
    await app.press("id:cal-manual-apply");
    const adjustment = { tracker: { target: chest.target, action: {
      setGyroSensitivity: { xCdeg: -15, yCdeg: 3, zCdeg: 0 },
    } } };
    app.onDialog(() => "devices-cal-cancel");
    await app.press("id:cal-manual-reset");
    expect(sent(app, "action")).toEqual([adjustment]);
    app.onDialog(() => "devices-cal-gyro-reset");
    await app.press("id:cal-manual-reset");
    expect(sent(app, "action")).toEqual([
      adjustment, { tracker: { target: chest.target, action: "resetGyroSensitivity" } },
    ]);
  });

  test("manual-only gyros expose offsets directly and a single eligible tracker needs no bulk controls", async () => {
    const app = await launch();
    await app.host.send("inventory", {
      receivers: [], untrackedDevices: [], trackers: [{ ...chest, capabilities: {
        ...chest.capabilities, calibrations: { ...chest.capabilities.calibrations, gyroSensAuto: "unsupported" },
      } }],
    });
    expect(app.shows("id:cal-batch-select-all")).toBe(false);
    expect(app.shows("id:cal-batch-clear")).toBe(false);
    await openAdvancedCal(app);
    await app.press("devices-cal-gyro");
    expect(app.shows("devices-cal-manual-section")).toBe(false);
    expect(app.shows("id:cal-gyro-start")).toBe(false);
    expect(app.enabled("id:cal-manual-apply")).toBe(true);
  });

  test("magnetic coverage rounds the percentage and camera reset leaves coverage intact", async () => {
    const app = await launch();
    expect(app.layout("id:fixture-viewport")).toBeNull();
    await app.press("devices-cal-mag");
    const initial = { scene: "imu", trackerKey: "42:3", resetCamera: 0,
      calibrationGuide: { mode: "magSphere", sessionKey: `manual:${chest.persistentId}`, resetToken: 0, active: false } };
    expect(viewport(app)).toEqual(initial);
    expect(app.shows("devices-cal-3d-idle")).toBe(true);
    await app.press("id:cal-mag-start");
    expect(app.shows("devices-cal-3d-recording")).toBe(true);
    expect(app.shows("devices-cal-3d-idle")).toBe(false);
    const collecting = { mode: "magSphere", sessionKey: "41", resetToken: 1, active: true };
    expect(viewport(app).calibrationGuide).toEqual(collecting);
    await observe(app, "preparing", "devices-cal-preparing");
    expect(viewport(app).calibrationGuide).toEqual(collecting);
    await observe(app, "accepted", "devices-cal-accepted");
    expect(viewport(app).calibrationGuide).toEqual(collecting);
    await running(app, 10, true, "devices-cal-phase-record-rotation");
    await app.host.send("coverage", {
      mode: "magSphere", covered: 17, total: 32, turns: 0, targetTurns: 0, rateDps: 0,
    } satisfies CalibrationCoverageEvent);
    await app.waitFor("53% (17/32)");
    await app.press("id:cal-3d-camera");
    expect(viewport(app)).toEqual({ ...initial, resetCamera: 1, calibrationGuide: collecting });
    expect(app.shows("53% (17/32)")).toBe(true);
    await app.press("id:cal-3d-reset");
    expect(viewport(app)).toEqual({ ...initial, resetCamera: 1, calibrationGuide: { ...collecting, resetToken: 2 } });
    expect(app.shows("53% (17/32)")).toBe(false);
    expect(sent(app, "action")).toEqual([]);
    expect(sent(app, "start")).toEqual([{ target: chest.target, kind: "magnetometerManual" }]);
    await running(app, 11, false, "devices-cal-phase-fit");
    await running(app, 15, false, "devices-cal-phase-apply-pending");
    await running(app, 16, false, "devices-cal-applied");
    await observe(app, { failed: { reason: "movement" } }, "devices-cal-failed");
    expect(viewport(app).calibrationGuide.active).toBe(false);
    await app.press("devices-cal-mag");
    await app.waitUntil(() => app.layout("id:fixture-viewport") === null);
  });

  test("magnetic coverage keeps its native run across sections and accepts zero and explicit resets", async () => {
    const app = await launch();
    await app.press("devices-cal-mag");
    await app.press("id:cal-mag-start");
    const event = { mode: "magSphere", covered: 17, total: 32, turns: 0, targetTurns: 0, rateDps: 0 } as const;
    await app.host.send("coverage", event);
    await app.waitFor("53% (17/32)");
    const guide = viewport(app).calibrationGuide;
    await app.press("devices-cal-accel");
    await app.waitFor("Covered 0 poses");
    expect(viewport(app).calibrationGuide.sessionKey).toBe(`manual:${chest.persistentId}`);
    await app.press("devices-cal-mag");
    expect(viewport(app).calibrationGuide).toEqual(guide);
    expect(app.shows("53% (17/32)")).toBe(true);
    await app.host.send("coverage", { ...event, covered: 0 });
    await app.waitFor("0% (0/32)");
    await app.host.send("coverage", event);
    await app.press("id:cal-3d-reset");
    await app.host.send("visible", false);
    await app.host.send("visible", true);
    await app.waitFor("0% (0/32)");
    expect(viewport(app).calibrationGuide).toEqual({ ...guide, resetToken: guide.resetToken + 1 });
  });

  test("an unconfirmed magnetometer switch reverts to live telemetry after five seconds", async () => {
    const app = await launch();
    await app.host.send("magEnabled", false);
    await app.press("devices-cal-mag");
    await app.press("id:cal-mag-toggle");
    await app.clock!.runFor(4000);
    expect(app.accessibility("id:cal-mag-toggle")?.checked).toBe("true");
    await app.clock!.runFor(1100);
    expect(app.accessibility("id:cal-mag-toggle")?.checked).toBe("false");
    expect(app.shows("devices-cal-mag-unconfirmed")).toBe(true);
    expect(app.shows("devices-cal-mag-disabled-hint")).toBe(true);
    await app.press("id:cal-mag-toggle");
    await app.host.send("magEnabled", true);
    await app.clock!.runFor(5100);
    expect(app.shows("devices-cal-mag-unconfirmed")).toBe(false);
    expect(app.accessibility("id:cal-mag-toggle")?.checked).toBe("true");
  });

  test("magnetometer requests survive stale inventory until live state catches up on that tracker", async () => {
    const app = await launch();
    const toggle = "id:cal-mag-toggle";
    const checked = () => app.accessibility(toggle)?.checked;
    const inventory = (magEnabled: boolean) => app.host.send("inventory", {
      receivers: [], untrackedDevices: [],
      trackers: [{ ...wireless(chest.persistentId, 1), magEnabled }, { ...hip, magEnabled: true }],
    });
    await app.host.send("magEnabled", false);
    await inventory(false);
    await app.press("devices-cal-mag");
    expect(checked()).toBe("false");
    expect(app.shows("devices-cal-mag-disabled-hint")).toBe(true);
    await app.press(toggle);
    expect(checked()).toBe("true");
    expect(app.shows("devices-cal-mag-disabled-hint")).toBe(false);
    await inventory(false);
    expect(checked()).toBe("true");
    await inventory(true);
    expect(checked()).toBe("true");
    await inventory(false);
    expect(checked()).toBe("false");
    await inventory(true);
    expect(checked()).toBe("true");
    await app.press(toggle);
    expect(checked()).toBe("false");
    expect(sent(app, "action")).toEqual([true, false].map((enabled) => ({
      tracker: { target: chest.target, action: { setMagnetometer: { enabled } } },
    })));
    await app.press("id:cal-target");
    await app.press("Hip · devices-cal-wireless");
    expect(checked()).toBe("true");
    expect(app.shows("devices-cal-mag-disabled-hint")).toBe(false);
  });

  test("live magnetometer state overrides a request and auto commands do not start manual calibration", async () => {
    const app = await launch();
    await app.press("devices-cal-mag");
    expect(app.shows("devices-cal-write-only")).toBe(true);
    expect(app.shows("Turn on")).toBe(true);
    expect(app.shows("Turn off")).toBe(true);
    expect(app.accessibility("id:cal-mag-toggle")?.role).toBe("switch");
    await app.press("id:cal-mag-toggle");
    await app.waitUntil(() => app.accessibility("id:cal-mag-toggle")?.checked === "true");
    await app.host.send("magEnabled", false);
    await app.waitUntil(() => app.accessibility("id:cal-mag-toggle")?.checked === "false");
    await sendSetting(app, "cal-mag-auto", true);
    await sendSetting(app, "cal-mag-auto", false);
    app.onDialog(() => "devices-cal-clear-confirm");
    await app.press("id:cal-mag-clear");
    expect(app.dialogs()[0].buttons).toContain("devices-cal-clear-confirm");
    expect(sent(app, "action")).toEqual([
      { tracker: { target: chest.target, action: { setMagnetometer: { enabled: true } } } },
      { tracker: { target: chest.target, action: { setMagnetometerAuto: { enabled: true } } } },
      { tracker: { target: chest.target, action: { setMagnetometerAuto: { enabled: false } } } },
      { tracker: { target: chest.target, action: "clearMagnetometerCalibration" } },
    ]);
    expect(sent(app, "start")).toEqual([]);
    await app.press("id:cal-mag-start");
    expect(sent(app, "start")).toEqual([{ target: chest.target, kind: "magnetometerManual" }]);
  });

  test("temperature compensation, sampling and startup settings change independently without heating", async () => {
    const app = await launch();
    await openAdvancedCal(app);
    await app.press("devices-cal-tcal");
    expect(app.shows("devices-cal-write-only")).toBe(true);
    const settings = ["compensation", "autoSampling", "onBoot"];
    for (const enabled of [true, false]) {
      for (const setting of settings) await sendSetting(app, `cal-tcal-${setting}`, enabled);
      for (const setting of settings) {
        expect(app.accessibility(`id:cal-tcal-${setting}-${enabled ? "on" : "off"}`)?.selected).toBe(true);
      }
    }
    expect(sent(app, "action")).toEqual([true, false].flatMap((enabled) => settings.map((setting) => ({
      tracker: {
        target: chest.target,
        action: {
          custom: {
            namespace: "slimenrf",
            command: "setTcal",
            lease: "exclusiveControl",
            payload: { setting, enabled },
          },
        },
      },
    }))));
    expect(sent(app, "start")).toEqual([]);
  });

  test("heated T-Cal requires explicit confirmation even after a cancelled attempt", async () => {
    const app = await launch();
    await openAdvancedCal(app);
    await app.press("devices-cal-tcal");
    app.onDialog(() => "devices-cal-cancel");
    await app.press("id:cal-heat");
    expect(app.dialogs()[0].buttons).toContain("devices-cal-heat-confirm");
    expect(sent(app, "start")).toEqual([]);
    app.onDialog(() => "devices-cal-heat-confirm");
    await app.press("id:cal-heat");
    expect(app.dialogs()).toHaveLength(2);
    expect(sent(app, "start")).toEqual([{ target: chest.target, kind: "tcalHeated" }]);
  });

  test("USB curve shows three distinct fits and exports the original dump to the chosen path", async () => {
    const app = await launch();
    await app.press("id:cal-target");
    await app.press("Board · devices-cal-usb");
    await openAdvancedCal(app);
    await app.press("devices-cal-tcal");
    await app.press("id:cal-read-curve");
    await app.waitFor("20–30 °C, 3 samples");
    expect(sent(app, "read")).toEqual([usb]);
    expect(sent(app, "analyze")).toEqual([dump]);
    for (const [index, name] of ["x", "y", "z"].entries()) {
      expect(app.shows(`id:cal-curve-${name}`)).toBe(true);
      expect(app.shows(`${name.toUpperCase()} axis`)).toBe(true);
      expect(app.shows(`Slope ${(index + 1) / 5}`)).toBe(true);
    }
    await app.press("id:cal-export-svg");
    expect(sent(app, "export")).toEqual([{ text: dump, path: svgPath }]);
  });

  test("a failed dump replacement keeps the exportable curve and calibration disables its export", async () => {
    const app = await launch();
    await app.press("id:cal-target");
    await app.press("Board · devices-cal-usb");
    await openAdvancedCal(app);
    await app.press("devices-cal-tcal");
    await app.press("id:cal-read-curve");
    await app.waitFor("20–30 °C, 3 samples");
    await app.host.send("curveText", "incomplete");
    await app.press("id:cal-read-curve");
    await app.waitFor("devices-cal-request-failed");
    expect(app.shows("20–30 °C, 3 samples")).toBe(true);
    await app.press("id:cal-export-svg");
    expect(sent(app, "export")).toEqual([{ text: dump, path: svgPath }]);
    app.onDialog(() => "devices-cal-heat-confirm");
    await app.press("id:cal-heat");
    await app.waitFor("id:cal-stop");
    expect(app.shows("id:cal-export-svg")).toBe(true);
    expect(app.enabled("id:cal-export-svg")).toBe(false);
    await app.press("id:cal-stop");
    expect(app.enabled("id:cal-export-svg")).toBe(true);
    const replacement = dump.replace("1 2 3", "2 3 4");
    await app.host.send("curveText", replacement);
    await app.press("id:cal-read-curve");
    await app.press("id:cal-export-svg");
    expect(sent(app, "export")[1]).toEqual({ text: replacement, path: svgPath });
  });

  test("a missing live tracker hides only the 3D guide, even when another tracker is live", async () => {
    const app = await launch();
    await app.host.send("trackers", [liveTracker(hip, 17)]);
    await app.press("devices-cal-accel");
    await app.waitFor("devices-cal-3d-wireless");
    expect(app.layout("id:fixture-viewport")).toBeNull();
    expect(app.enabled("id:cal-accel-start")).toBe(true);
    await app.host.send("trackers", [liveTracker(hip, 17), liveTracker(chest, 53)]);
    await app.waitFor("id:fixture-viewport");
    expect(viewport(app).trackerKey).toBe("53:3");
    expect(app.shows("devices-cal-3d-wireless")).toBe(false);
  });

  test("the 18-pose guide follows firmware progress and stops polling when observation ends", async () => {
    const app = await launch();
    await app.press("devices-cal-accel");
    const guide = { mode: "accel18", sessionKey: `manual:${chest.persistentId}`, resetToken: 0, active: false };
    expect(viewport(app)).toEqual({ scene: "imu", trackerKey: "42:3", resetCamera: 0, calibrationGuide: guide });
    await app.press("id:cal-3d-reset");
    expect(viewport(app).calibrationGuide.resetToken).toBe(1);
    await app.press("id:cal-accel-start");
    expect(sent(app, "start")).toEqual([{ target: chest.target, kind: "accel18Pose" }]);
    expect(viewport(app).calibrationGuide).toMatchObject({ resetToken: 2, active: true });
    await app.press("devices-cal-mag");
    expect(viewport(app).calibrationGuide).toEqual({ mode: "magSphere", sessionKey: guide.sessionKey, resetToken: 0, active: false });
    await openAdvancedCal(app);
    await app.press("devices-cal-gyro");
    expect(viewport(app).calibrationGuide).toMatchObject({ mode: "gyroAxis", resetToken: 0, active: false });
    await app.press("devices-cal-accel");
    await running(app, 2, true, "Keep the tracker still", 7);
    expect(viewport(app).calibrationGuide.firmwareCompletedCount).toBe(undefined);
    expect(app.shows("7 of 18 poses")).toBe(false);
    for (const [phase, detail, completed, label] of [
      [5, 0, 0, "Hold pose 1"], [6, 1, 0, "Recording pose 1"], [5, 17, 16, "Hold pose 17"], [6, 17, 16, "Recording pose 17"],
      [6, 30, 18, "Recording pose 18"], [7, 30, 18, "Recorded 18 poses"], [7, 17, 17, "Recorded 17 poses"],
    ] as const) {
      await running(app, phase, true, label, detail);
      expect(viewport(app).calibrationGuide).toMatchObject({ resetToken: 2, firmwareCompletedCount: completed });
      expect(app.shows(`${completed} of 18 poses`)).toBe(true);
    }
    await app.host.send("coverage", {
      mode: "accel18", covered: 5, total: 18, turns: 0, targetTurns: 0, rateDps: 0,
    } satisfies CalibrationCoverageEvent);
    await app.waitFor("Covered 5 poses");
    expect(sent(app, "poll")).toContain(41);
    await app.press("id:cal-target");
    await app.press("Hip · devices-cal-wireless");
    expect(viewport(app)).toEqual({ scene: "imu", trackerKey: "17:3", resetCamera: 0,
      calibrationGuide: { ...guide, sessionKey: `manual:${hip.persistentId}` } });
    expect(app.shows("17 of 18 poses")).toBe(true);
    expect(app.shows("Covered 5 poses")).toBe(false);
    await app.press("id:cal-stop");
    await app.waitFor("devices-cal-stopped");
    expect(sent(app, "stop")).toEqual([41]);
    const polls = sent(app, "poll");
    await app.host.send("stage", "applied");
    await app.clock!.runFor(2000);
    expect(sent(app, "poll")).toEqual(polls);
    expect(app.shows("devices-cal-applied")).toBe(false);
  });

  test("resetting 3D progress keeps a pose baseline across polls and remounts without changing firmware totals", async () => {
    const app = await launch();
    await app.press("devices-cal-accel");
    await app.press("id:cal-accel-start");
    await running(app, 7, true, "Recorded 8 poses", 8);
    const event = { mode: "accel18", covered: 8, total: 18, turns: 0, targetTurns: 0, rateDps: 0 } as const;
    await app.host.send("coverage", event);
    await app.waitFor("Covered 8 poses");
    await app.press("id:cal-3d-reset");
    await app.waitFor("Covered 0 poses");
    await app.clock!.runFor(800);
    const reset = viewport(app).calibrationGuide;
    expect(reset).toMatchObject({ sessionKey: "41", resetToken: 2, firmwareCompletedCount: 0 });
    expect(app.shows("8 of 18 poses")).toBe(true);
    await app.host.send("visible", false);
    await app.host.send("visible", true);
    await app.waitFor("id:fixture-viewport");
    expect(viewport(app).calibrationGuide).toEqual(reset);
    await running(app, 5, true, "Hold pose 9", 9);
    expect(viewport(app).calibrationGuide.firmwareCompletedCount).toBe(0);
    await running(app, 7, true, "Recorded 9 poses", 9);
    expect(viewport(app).calibrationGuide.firmwareCompletedCount).toBe(1);
    expect(app.shows("9 of 18 poses")).toBe(true);
    await app.host.send("coverage", { ...event, covered: 1 });
    await app.waitFor("Covered 1 poses");
    await running(app, 5, true, "Hold pose 1", 1);
    expect(viewport(app).calibrationGuide.firmwareCompletedCount).toBe(0);
    await app.host.send("coverage", { ...event, covered: 0 });
    await app.waitFor("Covered 0 poses");
    await running(app, 7, true, "Recorded 1 poses", 1);
    expect(viewport(app).calibrationGuide.firmwareCompletedCount).toBe(1);
  });

  test("poses recorded off-tab survive fitting and keep the 3D reset baseline only for that session", async () => {
    const app = await launch();
    await app.press("devices-cal-accel");
    await app.press("id:cal-accel-start");
    await running(app, 7, true, "Recorded 8 poses", 8);
    await app.press("id:cal-3d-reset");
    await app.host.send("visible", false);
    await app.waitFor("id:fixture-viewport", { state: "gone" });
    await app.host.send("stage", { running: { phase: 7, detail: 10 } });
    await app.host.send("pollWhileHidden", true);
    await app.waitUntil(() => sent(app, "hiddenPoll").length === 1);
    await app.host.send("stage", { running: { phase: 11, detail: 0 } });
    await app.host.send("pollWhileHidden", true);
    await app.waitUntil(() => sent(app, "hiddenPoll").length === 2);
    await app.host.send("visible", true);
    await app.waitFor("10 of 18 poses");
    expect(viewport(app).calibrationGuide).toMatchObject({ firmwareCompletedCount: 2, active: false });
    await observe(app, "applied", "devices-cal-applied");
    await app.press("id:cal-accel-start");
    await running(app, 7, true, "Recorded 10 poses", 10);
    expect(viewport(app).calibrationGuide.firmwareCompletedCount).toBe(10);
  });

  test("fitting and application retain the last confirmed pose count, including partial calibrations", async () => {
    const app = await launch();
    await app.press("devices-cal-accel");
    await app.press("id:cal-accel-start");
    await running(app, 7, true, "Recorded 18 poses", 18);
    await app.host.send("coverage", {
      mode: "accel18", covered: 18, total: 18, turns: 0, targetTurns: 0, rateDps: 0,
    } satisfies CalibrationCoverageEvent);
    await app.waitFor("Covered 18 poses");
    expect(app.shows("devices-cal-3d-done")).toBe(true);
    expect(app.shows("devices-cal-3d-recording")).toBe(false);
    const finished = () => {
      expect(viewport(app).calibrationGuide).toMatchObject({ firmwareCompletedCount: 18, active: false });
      expect(app.shows("18 of 18 poses")).toBe(true);
    };
    for (const [phase, label] of [
      [11, "devices-cal-phase-fit"], [13, "devices-cal-phase-validate"],
      [15, "devices-cal-phase-apply-pending"], [16, "devices-cal-applied"],
    ] as const) {
      await running(app, phase, false, label);
      finished();
    }
    await observe(app, "applied", "devices-cal-applied");
    finished();
    expect(app.shows("Covered 18 poses")).toBe(true);
    await app.press("id:cal-accel-start");
    expect(viewport(app).calibrationGuide).toMatchObject({ resetToken: 2, active: true });
    expect(app.shows("Covered 0 poses")).toBe(true);
    expect(app.shows("devices-cal-3d-recording")).toBe(true);
    await running(app, 7, true, "Recorded 8 poses", 8);
    for (const [phase, label] of [
      [11, "devices-cal-phase-fit"], [13, "devices-cal-phase-validate"],
      [15, "devices-cal-phase-apply-pending"], [16, "devices-cal-applied"],
    ] as const) {
      await running(app, phase, false, label);
      expect(viewport(app).calibrationGuide.firmwareCompletedCount).toBe(8);
      expect(app.shows("8 of 18 poses")).toBe(true);
    }
    await observe(app, "appliedWithStorageWarning", "devices-cal-storage-warning");
    await app.host.send("visible", false);
    await app.host.send("visible", true);
    await app.waitFor("8 of 18 poses");
    expect(viewport(app).calibrationGuide).toMatchObject({ sessionKey: "42", firmwareCompletedCount: 8, active: false });
    await app.press("id:cal-accel-start");
    await observe(app, "applied", "devices-cal-applied");
    expect(viewport(app).calibrationGuide.firmwareCompletedCount).toBe(undefined);
    expect(app.shows("18 of 18 poses")).toBe(false);
    expect(app.shows("8 of 18 poses")).toBe(false);
  });

  test("the batch grid reflows from one to three columns and the running session spans the window", async () => {
    const app = await launch(390);
    const chestBox = () => app.layout(`id:cal-batch-${chest.persistentId}`)!;
    const hipBox = () => app.layout(`id:cal-batch-${hip.persistentId}`)!;
    const boardBox = () => app.layout("id:cal-batch-board")!;
    expect(hipBox().y).toBeGreaterThan(chestBox().y);
    await app.setViewport(800, 1200);
    expect(hipBox().y).toBe(chestBox().y);
    expect(boardBox().y).toBeGreaterThan(chestBox().y);
    await app.setViewport(1440, 1200);
    expect(boardBox().y).toBe(chestBox().y);
    expect(boardBox().x).toBeGreaterThan(hipBox().x);
    await app.press("id:cal-batch-start");
    await app.waitFor("Batch 1 of 3");
    expect(app.layout("id:cal-session")?.width).toBe(1440);
    expect(app.layout("id:cal-session-progress")!.width).toBeLessThan(1440);
  });

  test("batch ZRO honors bulk selection and waits for the first tracker before starting the next one", async () => {
    const app = await launch();
    await app.press("id:cal-batch-clear");
    expect(app.enabled("id:cal-batch-start")).toBe(false);
    expect(app.accessibility("id:cal-batch-board")?.checked).toBe("false");
    await app.press("id:cal-batch-select-all");
    expect(app.accessibility("id:cal-batch-board")?.checked).toBe("true");
    await app.press("id:cal-batch-board");
    await app.press("id:cal-batch-start");
    await observe(app, "accepted", "devices-cal-accepted");
    expect(app.shows("Batch 1 of 2")).toBe(true);
    expect(app.enabled("id:cal-batch-clear")).toBe(false);
    await app.host.send("visible", false);
    await app.host.send("visible", true);
    await app.waitFor("Batch 1 of 2");
    const first = { target: chest.target, kind: "gyroZro" };
    expect(sent(app, "start")).toEqual([first]);
    await app.host.send("stage", "applied");
    await app.waitUntil(() => sent(app, "start").length === 2);
    expect(sent(app, "start")).toEqual([first, { target: hip.target, kind: "gyroZro" }]);
    await app.waitUntil(() => sent(app, "poll").includes(42));
    expect(app.shows("Batch 2 of 2")).toBe(true);
    expect(app.accessibility("id:cal-session-progress")?.label).toBe("Batch 2 of 2");
    await app.press("id:cal-stop");
    expect(sent(app, "stop")).toEqual([42]);
    expect(app.shows("Batch 2 of 2")).toBe(false);
  });

  test("a queued batch resumes once the controller becomes idle after a busy remount", async () => {
    const app = await launch();
    await app.host.send("holdBatchCall", "start");
    await app.press("id:cal-batch-start");
    await app.waitUntil(() => sent(app, "start").length === 1);
    await app.host.send("visible", false);
    await app.host.send("finish-start", false);
    await app.host.send("busyRead", true);
    await app.waitUntil(() => sent(app, "read").length === 1);
    await app.host.send("visible", true);
    await app.waitFor("devices-cal-request-failed");
    await app.clock!.runFor(500);
    expect(sent(app, "start")).toEqual([{ target: chest.target, kind: "gyroZro" }]);
    await app.host.send("finish-read", true);
    await app.waitFor("Batch 2 of 3");
    expect(sent(app, "start")).toEqual([chest, hip].map(({ target }) => ({ target, kind: "gyroZro" })));
  });

  test("remounting during a batch start or terminal poll never duplicates the request", async () => {
    const app = await launch();
    await app.host.send("holdBatchCall", "start");
    await app.press("id:cal-batch-start");
    await app.waitUntil(() => sent(app, "start").length === 1);
    await app.host.send("visible", false);
    await app.host.send("visible", true);
    await app.host.send("finish-start", true);
    await app.waitFor("Batch 1 of 3");
    await app.host.send("holdBatchCall", "poll");
    await app.host.send("stage", "applied");
    await app.waitUntil(() => sent(app, "poll").length === 1);
    await app.host.send("visible", false);
    await app.host.send("visible", true);
    await app.clock!.runFor(1000);
    expect(sent(app, "poll")).toEqual([41]);
    expect(sent(app, "start")).toEqual([{ target: chest.target, kind: "gyroZro" }]);
    await app.host.send("finish-poll", true);
    await app.waitFor("Batch 2 of 3");
    await app.waitFor("devices-cal-received");
    expect(sent(app, "start")).toEqual([chest, hip].map(({ target }) => ({ target, kind: "gyroZro" })));
  });

  test("Select All restores automatic selection even with every visible tracker checked", async () => {
    const app = await launch();
    await app.press("id:cal-batch-board");
    await app.press("id:cal-batch-board");
    expect(app.accessibility("id:cal-batch-board")?.checked).toBe("true");
    expect(app.enabled("id:cal-batch-select-all")).toBe(true);
    await app.press("id:cal-batch-select-all");
    expect(app.enabled("id:cal-batch-select-all")).toBe(false);
    const waking = wireless("hid:010203040503", 3);
    await app.host.send("inventory", { receivers: [], trackers: [chest, hip, waking], untrackedDevices: [] });
    expect(app.accessibility(`id:cal-batch-${waking.persistentId}`)?.checked).toBe("true");
  });

  test("a checkbox edit or Clear excludes waking trackers until Select All", async () => {
    const app = await launch();
    const waking = wireless("hid:010203040503", 3);
    const inventory = (online: boolean) => app.host.send("inventory", {
      receivers: [], trackers: [chest, hip, { ...waking, online }], untrackedDevices: [],
    });
    const id = `id:cal-batch-${waking.persistentId}`;
    await inventory(false);
    await inventory(true);
    expect(app.accessibility(id)?.checked).toBe("true");
    await inventory(false);
    await app.press(`id:cal-batch-${hip.persistentId}`);
    await inventory(true);
    expect(app.accessibility(id)?.checked).toBe("false");
    await app.press("id:cal-batch-select-all");
    expect(app.accessibility(id)?.checked).toBe("true");
    await inventory(false);
    await app.press("id:cal-batch-clear");
    await inventory(true);
    expect(app.accessibility(id)?.checked).toBe("false");
    expect(app.enabled("id:cal-batch-start")).toBe(false);
    await app.press(`id:cal-batch-${chest.persistentId}`);
    await app.press("id:cal-batch-start");
    await app.waitFor("Batch 1 of 1");
  });

  test("batch ZRO waits through uncertainty and releases each terminal lease before moving on", async () => {
    const app = await launch();
    const trackers = [chest, hip, wireless("hid:010203040503", 3), wireless("hid:010203040504", 4)];
    await app.host.send("inventory", { receivers: [], trackers, untrackedDevices: [] });
    await app.press("id:cal-batch-start");
    await app.host.send("observing", true);
    await observe(app, { uncertain: { reason: "timeout" } }, "devices-cal-uncertain");
    expect(sent(app, "stop")).toEqual([]);
    expect(sent(app, "start")).toHaveLength(1);
    for (const [index, stage] of (["applied", "appliedWithStorageWarning", { failed: { reason: "movement" } },
      { rejected: { reason: "busy" } }] as const).entries()) {
      await app.waitFor(`Batch ${index + 1} of 4`);
      await app.host.send("observing", true);
      await app.host.send("stage", stage);
      await app.waitUntil(() => sent(app, "stop").length === index + 1);
    }
    await app.waitFor("id:cal-stop", { state: "gone" });
    expect(sent(app, "start")).toEqual(trackers.map(({ target }) => ({ target, kind: "gyroZro" })));
    expect(sent(app, "stop")).toEqual([41, 42, 43, 44]);
    for (const label of ["applied", "storage-warning", "failed", "rejected"]) expect(app.shows(`devices-cal-${label}`)).toBe(true);
    expect(app.shows("devices-cal-stopped")).toBe(false);
  });

  test("a rejected stop across remounts skips remaining trackers only for the current batch", async () => {
    const app = await launch();
    await app.press("id:cal-batch-start");
    await app.waitFor("Batch 1 of 3");
    await app.host.send("holdBatchCall", "stop");
    await app.press("id:cal-stop");
    await app.waitUntil(() => sent(app, "stop").length === 1);
    await app.host.send("visible", false);
    await app.host.send("visible", true);
    await app.host.send("stage", "applied");
    await app.host.send("finish-stop", false);
    await app.waitFor("devices-cal-applied");
    await app.waitUntil(() => app.enabled("id:cal-batch-start"));
    expect(sent(app, "start")).toEqual([{ target: chest.target, kind: "gyroZro" }]);
    expect(app.shows("devices-cal-idle")).toBe(true);
    await app.press("id:cal-batch-start");
    await app.waitFor("Batch 1 of 3");
    await app.waitFor("devices-cal-received");
    await app.host.send("stage", "applied");
    await app.waitFor("Batch 2 of 3");
    await app.waitFor("devices-cal-received");
    expect(sent(app, "start")).toEqual([chest, chest, hip].map(({ target }) => ({ target, kind: "gyroZro" })));
  });

  test("stopping a full batch leaves waiting trackers alone", async () => {
    const app = await launch();
    await app.press("id:cal-batch-start");
    await app.waitFor("devices-cal-received");
    await app.press("id:cal-stop");
    await app.clock!.runFor(1000);
    expect(sent(app, "start")).toEqual([{ target: chest.target, kind: "gyroZro" }]);
    expect(sent(app, "poll")).toEqual([]);
    expect(app.shows("devices-cal-stopped")).toBe(true);
  });

  test("reset clears only the confirmed scope on the selected tracker", async () => {
    const app = await launch();
    expect(app.shows("devices-cal-zro")).toBe(true);
    expect(app.shows("devices-cal-accel")).toBe(true);
    expect(app.shows("devices-cal-mag")).toBe(true);
    expect(app.shows("id:devices-cal-advanced-content")).toBe(false);
    await openAdvancedCal(app);
    expect(app.shows("id:devices-cal-advanced-content")).toBe(true);
    await app.press("devices-cal-reset");
    await app.press("id:cal-reset-zro");
    expect(sent(app, "action")).toEqual([]);
    app.onDialog(() => "devices-cal-reset-confirm");
    await app.press("id:cal-reset-confirm");
    expect(app.dialogs()[0].buttons).toContain("devices-cal-reset-confirm");
    expect(sent(app, "action")).toEqual([
      { tracker: { target: chest.target, action: { resetCalibration: { scopes: ["zro"] } } } },
    ]);
  });

  test("terminal stages hide the session progress bar immediately even while observation stays active", async () => {
    const app = await launch();
    for (const [terminalStage, label] of [
      ["applied", "devices-cal-applied"],
      ["appliedWithStorageWarning", "devices-cal-storage-warning"],
      [{ failed: { reason: "movement" } }, "devices-cal-failed"],
      [{ rejected: { reason: "busy" } }, "devices-cal-rejected"],
    ] as const) {
      await app.press("id:cal-zro-start");
      await app.waitFor("id:cal-session-progress");
      await app.host.send("observing", true);
      await app.host.send("stage", terminalStage);
      await app.waitFor(label);
      expect(app.shows("id:cal-stop")).toBe(true);
      expect(app.shows("id:cal-session-progress")).toBe(false);
      await app.press("id:cal-stop");
      await app.waitFor("id:cal-stop", { state: "gone" });
    }
  });

  test("finished single-tracker banners auto-dismiss after observation stops, while active or non-terminal banners stay", async () => {
    const app = await launch();
    await app.press("id:cal-zro-start");
    await app.host.send("observing", true);
    await app.host.send("stage", "applied");
    await app.waitFor("devices-cal-applied");
    await app.clock!.runFor(5000);
    expect(app.shows("id:cal-session")).toBe(true);

    await app.host.send("observing", false);
    await app.waitFor("id:cal-stop", { state: "gone" });
    expect(app.shows("id:cal-dismiss")).toBe(true);
    await app.clock!.runFor(3900);
    expect(app.shows("id:cal-session")).toBe(true);
    await app.clock!.runFor(200);
    expect(app.shows("id:cal-session")).toBe(false);

    for (const [terminalStage, label] of [
      [{ failed: { reason: "movement" } }, "devices-cal-failed"],
      [{ rejected: { reason: "busy" } }, "devices-cal-rejected"],
      ["appliedWithStorageWarning", "devices-cal-storage-warning"],
    ] as const) {
      await app.press("id:cal-zro-start");
      await app.host.send("observing", false);
      await observe(app, terminalStage, label);
      await app.clock!.runFor(5900);
      expect(app.shows("id:cal-session")).toBe(true);
      await app.clock!.runFor(200);
      expect(app.shows("id:cal-session")).toBe(false);
    }

    await app.press("id:cal-zro-start");
    await app.waitFor("id:cal-stop");
    await app.press("id:cal-stop");
    await app.waitFor("devices-cal-stopped");
    await app.clock!.runFor(10000);
    expect(app.shows("id:cal-session")).toBe(true);
    await app.press("id:cal-dismiss");
    expect(app.shows("id:cal-session")).toBe(false);

    await app.press("id:cal-zro-start");
    await app.host.send("observing", false);
    await observe(app, { uncertain: { reason: "timeout" } }, "devices-cal-uncertain");
    await app.clock!.runFor(10000);
    expect(app.shows("id:cal-session")).toBe(true);
    await app.press("id:cal-dismiss");
    expect(app.shows("id:cal-session")).toBe(false);

    const startsBeforeBatch = sent(app, "start").length;
    await app.press("id:cal-batch-start");
    await app.waitFor("Batch 1 of 3");
    await app.host.send("holdBatchCall", "start");
    await app.host.send("stage", "applied");
    await app.waitUntil(() => sent(app, "start").length === startsBeforeBatch + 2);
    await app.clock!.runFor(5000);
    expect(app.shows("id:cal-session")).toBe(true);
    await app.host.send("finish-start", true);
    await app.waitFor("Batch 2 of 3");
    await app.press("id:cal-stop");
  });

  test("calibration batch cards highlight moving trackers without glowing the target panel", async () => {
    const app = await launch();
    const chestBatchId = `id:cal-batch-card-${chest.persistentId}`;
    const hipBatchId = `id:cal-batch-card-${hip.persistentId}`;
    await app.waitFor(chestBatchId);
    await app.waitFor("id:cal-target-card");

    expect(app.viewStyle(chestBatchId)?.boxShadow).toBeFalsy();
    expect(app.viewStyle(hipBatchId)?.boxShadow).toBeFalsy();
    expect(app.viewStyle("id:cal-target-card")?.boxShadow).toBeFalsy();

    await app.host.send("velocities", { [chest.persistentId]: 0.8 });
    const activeBatch = app.viewStyle(chestBatchId);
    expect(activeBatch?.boxShadow?.length).toBe(1);
    expect(activeBatch?.boxShadow?.[0]?.blur).toBeGreaterThan(0);
    expect(activeBatch?.boxShadow?.[0]?.spread).toBeGreaterThan(0);
    expect(activeBatch?.borderWidths?.[0]).toBeGreaterThanOrEqual(1);

    expect(app.viewStyle("id:cal-target-card")?.boxShadow).toBeFalsy();
    expect(app.viewStyle(hipBatchId)?.boxShadow).toBeFalsy();

    await app.press("id:cal-target");
    await app.press("Hip · devices-cal-wireless");
    expect(app.viewStyle("id:cal-target-card")?.boxShadow).toBeFalsy();
    expect(app.viewStyle(chestBatchId)?.boxShadow?.length).toBe(1);

    await app.host.send("velocities", {});
    expect(app.viewStyle(chestBatchId)?.boxShadow).toBeFalsy();
  });

  test("calibration lists show assigned body parts for assigned trackers only", async () => {
    const app = await launch();
    const chestPartId = `id:cal-batch-part-${chest.persistentId}`;
    const hipPartId = `id:cal-batch-part-${hip.persistentId}`;
    await app.waitFor(`id:cal-batch-${chest.persistentId}`);

    expect(app.shows(chestPartId)).toBe(false);
    expect(app.shows(hipPartId)).toBe(false);
    expect(app.shows("id:cal-target-part")).toBe(false);

    await app.host.send("trackers", [
      liveTracker(hip, 17),
      { ...liveTracker(chest, 42), assignedBone: "LeftFoot" },
    ]);
    await app.waitFor(chestPartId);
    expect(app.texts(chestPartId)).toEqual(["body_part-LEFT_FOOT"]);
    expect(app.shows(hipPartId)).toBe(false);
    expect(app.texts("id:cal-target-part")).toEqual(["body_part-LEFT_FOOT"]);

    const row = app.layout(`id:cal-batch-${chest.persistentId}`)!;
    const partBadge = app.layout(chestPartId)!;
    expect(Math.abs((partBadge.y + partBadge.height / 2) - (row.y + row.height / 2))).toBeLessThanOrEqual(2);

    await app.press("id:cal-target");
    expect(app.shows("Chest · body_part-LEFT_FOOT · devices-cal-wireless")).toBe(true);
    await app.press("Hip · devices-cal-wireless");
    expect(app.shows("id:cal-target-part")).toBe(false);
  });

  test("dismissed terminal calibration banners stay hidden across tab switches until a new session starts", async () => {
    const app = await launch();

    // Auto-dismissed terminal banner stays hidden after unmounting and remounting with shared workspaceState.
    await app.press("id:cal-zro-start");
    await app.host.send("observing", false);
    await observe(app, "applied", "devices-cal-applied");
    await app.clock!.runFor(4100);
    expect(app.shows("id:cal-session")).toBe(false);
    await app.host.send("visible", false);
    await app.host.send("visible", true);
    await app.waitFor("id:cal-target");
    expect(app.shows("id:cal-session")).toBe(false);

    // Manually dismissed banner also stays hidden across tab switches.
    await app.press("id:cal-zro-start");
    await app.waitFor("id:cal-stop");
    await app.press("id:cal-stop");
    await app.waitFor("devices-cal-stopped");
    await app.press("id:cal-dismiss");
    expect(app.shows("id:cal-session")).toBe(false);
    await app.host.send("visible", false);
    await app.host.send("visible", true);
    await app.waitFor("id:cal-target");
    expect(app.shows("id:cal-session")).toBe(false);

    // Starting a new session displays the banner again.
    await app.press("id:cal-zro-start");
    await app.waitFor("id:cal-session");
  });

  test("slimenrf-manager activate(host) registers calibration tab, channel panel, and SlimeNRF custom commands and disposes cleanly", () => {
    const testStore = createTestStore();
    const controller = createDeviceManagementController({
      onSnapshot(listener: (snapshot: DeviceManagementSnapshot) => void) {
        listener({ receivers: [], trackers: [chest], untrackedDevices: [] });
        return () => {};
      },
      async executeAction() { return "accepted"; },
    } as unknown as DeviceManagementBridge);
    const engineStore: EngineStore = {
      ...testStore.store,
      t,
      deviceMgmt: controller,
    };
    const pluginHost: DangoFbtPluginApi = {
      apiVersion: PLUGIN_HOST_API_VERSION,
      platform: createPluginHostPlatform(),
      store: createPluginHostStore(engineStore),
      ui: createPluginUiHost(),
      i18n: createPluginHostI18n(engineStore),
      devices: createPluginHostDevices(engineStore),
      registerDonglePanel,
      registerTrackerPanel,
      registerSettingsPanel,
      registerNavPage,
      registerDevicesWorkspaceTab,
      registerReceiverMenuAction,
      registerTrackerMenuAction,
      registerQuickCommand,
      unregister: unregisterPluginPanel,
    };

    const disposeOfficial = registerOfficialPluginId(SLIMENRF_PLUGIN_ID);
    try {
      const dispose = activateSlimeNrfManager(pluginHost);
      expect(devicesWorkspacePluginTabs().some((tab) => tab.id === `${SLIMENRF_PLUGIN_ID}.calibration` && tab.value === "calibration")).toBe(true);
      expect(donglePluginPanels().some((panel) => panel.id === `${SLIMENRF_PLUGIN_ID}.channel` && panel.placement === "both")).toBe(true);
      expect(trackerMenuPluginActions().some((action) => action.id === `${SLIMENRF_PLUGIN_ID}.meow`)).toBe(true);
      expect(receiverMenuPluginActions().some((action) => action.id === `${SLIMENRF_PLUGIN_ID}.capabilities`)).toBe(true);
      expect(pluginHost.i18n.t("slimenrf.capabilities.action")).toBe("Inspect SlimeNRF capabilities");

      dispose();
      expect(devicesWorkspacePluginTabs().some((tab) => tab.pluginId === SLIMENRF_PLUGIN_ID)).toBe(false);
      expect(donglePluginPanels().some((panel) => panel.pluginId === SLIMENRF_PLUGIN_ID)).toBe(false);
      expect(trackerMenuPluginActions().some((action) => action.pluginId === SLIMENRF_PLUGIN_ID)).toBe(false);
      expect(receiverMenuPluginActions().some((action) => action.pluginId === SLIMENRF_PLUGIN_ID)).toBe(false);
      expect(pluginHost.i18n.t("slimenrf.capabilities.action")).toBe("slimenrf.capabilities.action");
    } finally {
      disposeOfficial();
      unregisterPluginByOwner(SLIMENRF_PLUGIN_ID);
      controller.dispose();
      testStore.store.dispose();
    }
  });

  test("switching trackers while a calibration start is pending disables the other tracker until it settles", async () => {
    const app = await launch(1280, false, { ignoreBusy: true });
    await app.waitFor("Chest · devices-cal-wireless");
    await app.host.send("holdBatchCall", "start");
    await app.press("id:cal-zro-start");
    await app.waitUntil(() => sent(app, "start").length === 1);

    await app.press("id:cal-target");
    await app.press("Hip · devices-cal-wireless");
    expect(app.enabled("id:cal-zro-start")).toBe(false);
    await app.press("devices-cal-accel");
    expect(app.enabled("id:cal-accel-start")).toBe(false);
    await app.press("devices-cal-zro");
    expect(app.enabled("id:cal-zro-start")).toBe(false);

    // Rejecting tracker A releases the in-flight owner so tracker B re-enables.
    await app.host.send("finish-start", false);
    await app.waitUntil(() => app.enabled("id:cal-zro-start"));
    await app.press("id:cal-zro-start");
    await app.waitUntil(() => sent(app, "start").length === 2);
    expect(sent(app, "start")[1]).toEqual({ target: hip.target, kind: "gyroZro" });

    // Resolving tracker A keeps tracker B disabled until tracker A's active session stops.
    await app.press("id:cal-stop");
    await app.waitFor("id:cal-stop", { state: "gone" });
    await app.press("id:cal-target");
    await app.press("Chest · devices-cal-wireless");
    await app.host.send("holdBatchCall", "start");
    await app.press("id:cal-zro-start");
    await app.waitUntil(() => sent(app, "start").length === 3);
    await app.press("id:cal-target");
    await app.press("Hip · devices-cal-wireless");
    expect(app.enabled("id:cal-zro-start")).toBe(false);
    await app.host.send("finish-start", true);
    await app.waitFor("id:cal-stop");
    expect(app.enabled("id:cal-zro-start")).toBe(false);
    await app.press("id:cal-stop");
    await app.waitUntil(() => app.enabled("id:cal-zro-start"));
  });

  test("activate(host) calibration tab waits for host.devices.busy() before advancing batch calibration", async () => {
    const app = await launch(1280, false, { viaActivate: true });
    await app.waitFor("id:cal-batch-start");

    await app.host.send("hostBusy", true);
    await app.waitUntil(() => !app.enabled("id:cal-batch-start"));
    await app.host.send("hostBusy", false);
    await app.waitUntil(() => app.enabled("id:cal-batch-start"));

    await app.host.send("holdBatchCall", "start");
    await app.press("id:cal-batch-start");
    await app.waitUntil(() => sent(app, "start").length === 1);
    await app.host.send("visible", false);
    await app.host.send("finish-start", false);
    await app.host.send("hostBusy", true);
    await app.host.send("visible", true);
    await app.waitFor("devices-cal-request-failed");
    await app.clock!.runFor(500);
    expect(sent(app, "start")).toEqual([{ target: chest.target, kind: "gyroZro" }]);

    await app.host.send("hostBusy", false);
    await app.waitFor("Batch 2 of 3");
    expect(sent(app, "start")).toEqual([chest, hip].map(({ target }) => ({ target, kind: "gyroZro" })));
  });

  test("calibration start and poll do not trigger duplicate onCalibrationPoseSnapshot notifications", async () => {
    const app = await launch();
    await app.press("devices-cal-accel");
    await app.press("id:cal-accel-start");
    await app.waitFor("devices-cal-received");
    expect(sent(app, "poseSnapshot")).toHaveLength(1);
    await app.host.send("stage", { running: { phase: 7, detail: 3 } });
    await app.waitFor("3 of 18 poses");
    expect(sent(app, "poseSnapshot")).toHaveLength(1 + sent(app, "poll").length);
  });

  test("slimenrf-manager meow menu action matches standalone wiredUsbTracker and invokes directSerial custom command", async () => {
    const testStore = createTestStore();
    const wiredTarget = { identity: "USB-BOARD-1", portId: "ttyACM9", portGen: 4 } as const;
    const wiredCaps: TrackerCapabilities = {
      ...capabilities({ directUsb: { portId: wiredTarget.portId } }),
      debug: { testMode: false, tdma: false, meow: true },
    };
    const customCalls: unknown[] = [];
    const controller = createDeviceManagementController({
      onSnapshot(listener: (snapshot: DeviceManagementSnapshot) => void) {
        listener({
          receivers: [],
          trackers: [],
          untrackedDevices: [{ wiredUsbTracker: { ...wiredTarget, capabilities: wiredCaps } }],
        });
        return () => {};
      },
      async executeAction(action: unknown) {
        customCalls.push(action);
        return "accepted";
      },
    } as unknown as DeviceManagementBridge);
    const engineStore: EngineStore = { ...testStore.store, t, deviceMgmt: controller };
    const pluginHost: DangoFbtPluginApi = {
      apiVersion: PLUGIN_HOST_API_VERSION,
      platform: createPluginHostPlatform(),
      store: createPluginHostStore(engineStore),
      ui: createPluginUiHost(),
      i18n: createPluginHostI18n(engineStore),
      devices: createPluginHostDevices(engineStore),
      registerDonglePanel,
      registerTrackerPanel,
      registerSettingsPanel,
      registerNavPage,
      registerDevicesWorkspaceTab,
      registerReceiverMenuAction,
      registerTrackerMenuAction,
      registerQuickCommand,
      unregister: unregisterPluginPanel,
    };

    const disposeOfficial = registerOfficialPluginId(SLIMENRF_PLUGIN_ID);
    try {
      const dispose = activateSlimeNrfManager(pluginHost);
      const meowAction = trackerMenuPluginActions().find((action) => action.id === `${SLIMENRF_PLUGIN_ID}.meow`);
      expect(meowAction).toBeDefined();
      const context = {
        key: { slot: 0, generation: 0 },
        persistentId: "usb-board-1",
        connected: true,
        capabilities: {
          family: "slimeNrfUsbDirect",
          link: "directUsb" as const,
          identify: false,
          powerControl: false,
          calibration: true,
          firmwareUpdate: false,
        },
      };
      expect(meowAction!.matches?.(context)).toBe(true);
      await meowAction!.onRun(context);
      expect(customCalls).toEqual([
        {
          tracker: {
            target: { directSerial: wiredTarget },
            action: {
              custom: {
                namespace: "slimenrf",
                command: "meow",
                lease: "exclusiveControl",
              },
            },
          },
        },
      ]);
      dispose();
    } finally {
      disposeOfficial();
      unregisterPluginByOwner(SLIMENRF_PLUGIN_ID);
      controller.dispose();
      testStore.store.dispose();
    }
  });

  test("slimenrf-manager capabilities query suppresses AlertDialog after plugin dispose", async () => {
    const testStore = createTestStore();
    let resolveCustom!: (outcome: unknown) => void;
    const customPromise = new Promise((resolve) => { resolveCustom = resolve; });
    const controller = createDeviceManagementController({
      onSnapshot(listener: (snapshot: DeviceManagementSnapshot) => void) {
        listener({
          receivers: [{
            serial: "RX-01",
            dongleId: "RX-01",
            online: true,
            firmwareVersion: "1.0.0",
            capabilities: {
              family: "slimeNrfCustom",
              channels: { mainHidOut: true, hidConsole: true, cdcSerial: false, remoteForwarded: false },
              pairing: { fullBinary: { maxSlots: 20 } },
              channel: { coordinatedAll: { min: 0, max: 80 } },
              rssiScan: "available",
              autoChannel: "available",
              trackerEvents: true,
              remoteTrackerCommands: {
                womSleep: false, womTimeout: false, shutdown: false, reboot: false,
                identify: false, unpair: false, scanImu: false, fusionReset: false,
                calZro: false, calAccel: false, calGyroSens: false, magToggle: false,
                magCal: false, magAuto: false, tcalSettings: false, tcalHeat: false,
                resetScopes: false, enterDfuUf2: false, enterDfuBle: false,
                testMode: true, tdma: false, meow: true,
              },
              firmwareUpdate: "none",
              actions: { reboot: false, enterDfu: false, clearAllPairings: false, relayDiag: false },
            },
            pairing: "idle",
            channel: { currentChannel: 12, autoChannel: false, onlineTrackers: 0 },
            rssiScan: "idle",
          }],
          trackers: [],
          untrackedDevices: [],
        });
        return () => {};
      },
      executeAction() {
        return customPromise as ReturnType<DeviceManagementBridge["executeAction"]>;
      },
    } as unknown as DeviceManagementBridge);
    const engineStore: EngineStore = { ...testStore.store, t, deviceMgmt: controller };
    const ui = createPluginUiHost();
    let alertShowCalls = 0;
    const spiedUi = {
      ...ui,
      AlertDialog: {
        ...ui.AlertDialog,
        show: async (...args: Parameters<typeof ui.AlertDialog.show>) => {
          alertShowCalls += 1;
          return ui.AlertDialog.show(...args);
        },
      },
    };
    const pluginHost: DangoFbtPluginApi = {
      apiVersion: PLUGIN_HOST_API_VERSION,
      platform: createPluginHostPlatform(),
      store: createPluginHostStore(engineStore),
      ui: spiedUi,
      i18n: createPluginHostI18n(engineStore),
      devices: { ...createPluginHostDevices(engineStore), busy: () => controller.busy() },
      registerDonglePanel,
      registerTrackerPanel,
      registerSettingsPanel,
      registerNavPage,
      registerDevicesWorkspaceTab,
      registerReceiverMenuAction,
      registerTrackerMenuAction,
      registerQuickCommand,
      unregister: unregisterPluginPanel,
    };

    const disposeOfficial = registerOfficialPluginId(SLIMENRF_PLUGIN_ID);
    try {
      const dispose = activateSlimeNrfManager(pluginHost);
      const capAction = receiverMenuPluginActions().find(
        (action) => action.id === `${SLIMENRF_PLUGIN_ID}.capabilities`,
      );
      expect(capAction).toBeDefined();
      const dongle = { id: "RX-01", connected: true };
      expect(capAction!.matches?.(dongle)).toBe(true);

      const pendingRun = capAction!.onRun(dongle);
      dispose();
      resolveCustom({ customPayload: { namespace: "slimenrf", data: { family: "slimeNrfCustom" } } });
      await pendingRun;
      expect(alertShowCalls).toBe(0);
    } finally {
      disposeOfficial();
      unregisterPluginByOwner(SLIMENRF_PLUGIN_ID);
      controller.dispose();
      testStore.store.dispose();
    }
  });

  test("thermal dump parser rejects malformed non-decimal numeric literals and enforces UTF-8 byte limits", () => {
    const wrapRow = (row: string) =>
      `T-Cal dump (1 pts):\nIdx | Temp(C) | Bias X | Bias Y | Bias Z\n${row}\nTotal: 1\n`;

    for (const badRow of [
      "3 | 25 | 0x10 | 0 | 0",
      "3 | 25 | 0b10 | 0 | 0",
      "3 | 25 | 0o10 | 0 | 0",
      "3 | 25 | 1_000 | 0 | 0",
      "3 | 25 | Infinity | 0 | 0",
      "3 | 25 | NaN | 0 | 0",
    ]) {
      expect(() => parseThermalDumpText(wrapRow(badRow))).toThrow();
      expect(() => analyzeThermalDump(wrapRow(badRow))).toThrow();
    }

    const valid = parseThermalDumpText(wrapRow("3 | 25.5 | -0.125 | +1.5e-2 | .25"));
    expect(valid.points).toEqual([
      { slotIndex: 3, temperatureC: 25.5, biasDps: [-0.125, 0.015, 0.25] },
    ]);

    // 2,000 Chinese chars = 6,000 UTF-8 bytes (> 4,096-byte line limit) despite UTF-16 length 2,000.
    const longUtf8Line = `T-Cal dump (1 pts):\n${"中".repeat(2000)}\n0 | 25 | 0 | 0 | 0\nTotal: 1\n`;
    expect(() => parseThermalDumpText(longUtf8Line)).toThrow(/4096/);

    // 1,025 4-byte emoji (2,050 UTF-16 code units, 4,100 UTF-8 bytes > 4,096).
    const longSurrogateLine = `T-Cal dump (1 pts):\n${"😀".repeat(1025)}\n0 | 25 | 0 | 0 | 0\nTotal: 1\n`;
    expect(() => parseThermalDumpText(longSurrogateLine)).toThrow(/4096/);

    // 90 lines * 1,000 Chinese chars = 270,000 UTF-8 bytes (> 262,144-byte total limit) despite UTF-16 length ~90k.
    const hugeUtf8Dump = `${`${"中".repeat(1000)}\n`.repeat(90)}T-Cal dump (1 pts):\n0 | 25 | 0 | 0 | 0\nTotal: 1\n`;
    expect(() => parseThermalDumpText(hugeUtf8Dump)).toThrow(/262144/);

    // 1,365 Chinese chars = 4,095 UTF-8 bytes (<= 4,096-byte line limit) is accepted.
    const withinLimit = parseThermalDumpText(
      `T-Cal dump (1 pts):\n${"中".repeat(1365)}\n0 | 25 | 0 | 0 | 0\nTotal: 1\n`,
    );
    expect(withinLimit.points).toHaveLength(1);
  });

  test("thermal preview and exported SVG produce distinct finite axis endpoint labels for constant 1e16 and -1e16 values", async () => {
    applyDangoFbtTheme("dango-dark", { locale: "en" });
    const hugeConstantDump = [
      "T-Cal dump (2 pts):",
      "Idx | Temp(C) | Bias X | Bias Y | Bias Z",
      "0 | 1e16 | 1e16 | -1e16 | 0",
      "1 | 1e16 | 1e16 | -1e16 | 0",
      "Total: 2",
    ].join("\n");
    const analysis = analyzeThermalDump(hugeConstantDump);

    const [posMin, posMax] = formatAxisBounds(9999999999990000, 10000000000010000);
    expect(posMin).not.toBe(posMax);
    expect(Number.isFinite(Number(posMin))).toBe(true);
    expect(Number.isFinite(Number(posMax))).toBe(true);

    const [negMin, negMax] = formatAxisBounds(-10000000000010000, -9999999999990000);
    expect(negMin).not.toBe(negMax);
    expect(Number.isFinite(Number(negMin))).toBe(true);
    expect(Number.isFinite(Number(negMax))).toBe(true);

    for (const axisSnapshot of analysis.axes) {
      const previewUri = renderThermalAxisPreviewSvg(axisSnapshot, 400);
      expect(previewUri.startsWith("data:image/svg+xml,")).toBe(true);
      const previewSvg = decodeURIComponent(previewUri.slice("data:image/svg+xml,".length));
      expect(previewSvg).not.toContain("NaN");
      expect(previewSvg).not.toContain("Infinity");
      expect(previewSvg).toMatch(/cx="\d+\.\d{2}" cy="\d+\.\d{2}"/);
    }

    const exportedSvg = renderThermalDumpSvg(analysis);
    expect(exportedSvg).not.toContain("NaN");
    expect(exportedSvg).not.toContain("Infinity");
    // Exported SVG axis endpoint tick labels for 1e16 and -1e16 must be distinct finite strings.
    const yTickMatches = [...exportedSvg.matchAll(/<text x="78" y="[^"]+" dy="5" text-anchor="end">([^<]+)<\/text>/g)].map((m) => m[1]!);
    expect(yTickMatches.length).toBe(15);
    // Axis X (constant +1e16): indices 0..4
    expect(yTickMatches[0]).not.toBe(yTickMatches[4]);
    expect(Number.isFinite(Number(yTickMatches[0]))).toBe(true);
    expect(Number.isFinite(Number(yTickMatches[4]))).toBe(true);
    // Axis Y (constant -1e16): indices 5..9
    expect(yTickMatches[5]).not.toBe(yTickMatches[9]);
    expect(Number.isFinite(Number(yTickMatches[5]))).toBe(true);
    expect(Number.isFinite(Number(yTickMatches[9]))).toBe(true);
    // X temperature axis (constant +1e16): indices 0..4
    const xTickMatches = [...exportedSvg.matchAll(/<text x="[^"]+" y="416" text-anchor="middle">([^<]+)<\/text>/g)].map((m) => m[1]!);
    expect(xTickMatches[0]).not.toBe(xTickMatches[4]);
    expect(Number.isFinite(Number(xTickMatches[0]))).toBe(true);
    expect(Number.isFinite(Number(xTickMatches[4]))).toBe(true);

    // Rendered preview UI also displays two distinct finite endpoint labels for +1e16 and -1e16.
    const app = await launch(1024, false, { chartDump: hugeConstantDump });
    await app.waitFor("id:cal-curve-x");
    const xYMin = app.texts("id:cal-curve-x-y-min")[0]!;
    const xYMax = app.texts("id:cal-curve-x-y-max")[0]!;
    const yYMin = app.texts("id:cal-curve-y-y-min")[0]!;
    const yYMax = app.texts("id:cal-curve-y-y-max")[0]!;
    const xXMin = app.texts("id:cal-curve-x-x-min")[0]!;
    const xXMax = app.texts("id:cal-curve-x-x-max")[0]!;
    expect(xYMin).not.toBe(xYMax);
    expect(yYMin).not.toBe(yYMax);
    expect(xXMin).not.toBe(xXMax);
    for (const label of [xYMin, xYMax, yYMin, yYMax, xXMin, xXMax]) {
      expect(Number.isFinite(Number(label))).toBe(true);
    }
  });
}
