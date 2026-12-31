import { cleanup, host, mount, signal, Storage, View } from "nsh";
import { Window } from "nsh/desktop";
import type * as Testing from "nsh/test";
import activateSlimeNrfDevTools, {
  createDevToolsWorkspaceState,
  DevToolsTab,
  PLUGIN_ID as SLIMENRF_DEVTOOLS_PLUGIN_ID,
} from "../../../../extensions/slimenrf-devtools/index";
import { getPlatformCapabilities } from "../../../lib/platformCapabilities";
import {
  SLIMENRF_DEVTOOLS_EXTENSION_ID,
  SLIMENRF_EXTENSION_ID,
  activateHostExtensions,
  clearDevToolsCaptureShutdownError,
  createPluginHostDevices,
  createPluginHostDevTools,
  createPluginHostI18n,
  createPluginHostPlatform,
  createPluginHostStore,
  devToolsCaptureShutdownError,
  devicesWorkspacePluginTabs,
  extensionListError,
  isExtensionActive,
  isPluginTabVisible,
  PLUGIN_HOST_API_VERSION,
  refreshLoadedNshExtensions,
  registerDevicesWorkspaceTab,
  registerDonglePanel,
  registerNavPage,
  registerOfficialPluginId,
  registerQuickCommand,
  registerReceiverMenuAction,
  registerSettingsPanel,
  registerTrackerMenuAction,
  registerTrackerPanel,
  releaseHostExtensionsForStore,
  setExtensionsRuntimeForTest,
  uninstallHostExtension,
  unregisterPluginByOwner,
  unregisterPluginPanel,
  type DangoFbtPluginApi,
  type HostExtensionsRuntime,
} from "../../../lib/plugins";
import { createPluginUiHost } from "../../../lib/pluginUi";
import { createDevToolsController, type DevToolsBridge, type HidLogEntry, type RawCapturePreview, type VqfReplaySnapshot } from "../../../store/devTools";
import type { EngineStore, Translate } from "../../../store";
import { createTestStore } from "../../../test/fixtures/engineStore";

const labels: Record<string, string> = {
  "tab-hidlog": "HID packets / .hidlog", "tab-capture": "Raw capture / .slimecap", "tab-vqf": "Offline VQF replay",
  "hid-serial": "Receiver serial", "hid-slot": "Tracker slot", "hid-recording": "Recording", "hid-all": "All",
  "hid-pause": "Pause updates", "hid-resume": "Resume updates", "hid-export": "Export recent logs",
  "hid-paused": "Paused", "hid-clear": "Clear list", "hid-reset-filters": "Reset filters",
  "hid-cat-pose": "Pose", "hid-cat-status": "Status", "hid-cat-commandAck": "Command ACK",
  "hid-show-hex": "Show raw hex", "hid-copy-visible": "Copy visible packets", "hid-copy-packet": "Copy packet", "hid-copied": "Copied",
  "hid-dir-in": "IN", "hid-dir-out": "OUT", "hid-category": "Packet type", "hid-direction": "Direction",
  "hid-start": "Start recording .hidlog", "hid-stop": "Stop recording", "hid-counts": "Total / dropped",
  "raw-all": "All paired trackers", "raw-single": "Single tracker", "raw-confirm": "Continue", "raw-cancel": "Cancel",
  "raw-source": "Receiver", "raw-target": "Capture from", "raw-slot": "Tracker slot", "raw-refresh": "Refresh",
  "raw-empty": "No receivers found", "raw-recording": "Capturing", "raw-copy-path": "Copy path",
  "raw-manual-slot": "Manual slot", "vqf-discard-load": "Discard & Load", "vqf-retry": "Retry",
  "raw-interruption": "High-rate raw capture from multiple trackers temporarily interrupts normal ESB tracking.",
  "raw-vqf": "Open in VQF replay", "raw-start": "Start capture", "raw-stop": "Stop capture",
  "raw-gyro": "Gyroscope", "raw-accel": "Acceleration", "raw-magnitude": "Raw acceleration magnitude", "raw-temperature": "Temperature",
  "vqf-heading": "Heading difference", "vqf-linear": "Linear acceleration", "vqf-temperature": "Temperature", "vqf-norm": "Magnetic field magnitude",
  "vqf-load": "Load recording", "vqf-zip": "Export CSV + metadata (.zip)", "vqf-time": "Filter time constants",
  "vqf-exporting": "Exporting recording…",
  "vqf-bias": "Gyro bias estimation", "vqf-rest": "Rest detection", "vqf-magnetic": "Magnetic disturbance rejection",
  "vqf-drift": "Calculate interval drift", "vqf-auto": "Auto A/B", "vqf-gyro-bias": "Gyro bias",
  "vqf-frame-a": "Frame A", "vqf-frame-b": "Frame B", "vqf-on": "On", "vqf-off": "Off",
  "vqf-import": "Import YAML", "vqf-preset": "Export YAML", "vqf-thermal": "Temperature compensation",
  "vqf-accel": "Calibrate accelerometer", "vqf-mag": "Calibrate magnetometer", "vqf-use-mag": "Use magnetometer",
  "vqf-mode9d": "Show 9D orientation", "vqf-disturbed": "Magnetic disturbance", "vqf-still": "At rest",
  "vqf-unsaved": "Unapplied changes", "vqf-discard": "Discard changes", "vqf-apply": "Apply settings",
  "vqf-yaml-dirty-hint": "Apply or discard pending changes before importing or exporting YAML.",
  "vqf-legend-lines": "Lines:", "vqf-legend-bands": "Regions:", "vqf-roll": "Roll", "vqf-pitch": "Pitch", "vqf-yaw": "Yaw",
};
const translate: Translate = (key, args) => {
  const id = key.replace(/^devices-dev-/, "");
  if (id === "raw-slot-paired") return `Slot #${args?.slot} · ${args?.name}`;
  if (id === "raw-slot-offline") return `Slot #${args?.slot} · ${args?.name} (offline)`;
  if (id === "raw-disconnected") return `${args?.serial} disconnected`;
  if (id === "raw-datacollect-hint") {
    return `Connected receivers: ${args?.serials}. The current firmware doesn’t expose a raw capture interface (HID 0xFF00 or Raw CDC). Flash receiver firmware built with CONFIG_DATA_COLLECT enabled, then refresh.`;
  }
  return [labels[id] ?? id.replace(/^(hid|raw|vqf)-/, "").replace(/-/g, " "), ...Object.values(args ?? {})].join(" ");
};

const history = new Map<string, unknown[][]>();
function record(name: string, ...args: unknown[]) {
  const events = history.get(name) ?? [];
  events.push(args);
  history.set(name, events);
  void Storage.setItem(name, JSON.stringify(events));
}

function waitForHost(event: string) {
  return new Promise<void>(resolve => {
    const stop = host.on(event, () => { stop(); resolve(); });
  });
}

function fixtureBridge(): DevToolsBridge {
  const stats = { records: 12, reports: 15, bytes: 960, dropped: 2, sources: 1 };
  let recording = false;
  const packets: HidLogEntry[] = [
    {
      seq: 10, elapsedUs: 9200, receiverSerial: null, connectionId: 2, interface: "console", direction: "out",
      hex: "0A FF", error: null, summaries: [{ category: "console", trackerSlot: null }],
    },
    {
      seq: 11, elapsedUs: 11000, receiverSerial: "RX-A", connectionId: 1, interface: "raw", direction: "in",
      hex: "FE 00", decoded: [], error: null, summaries: [{ category: "other", trackerSlot: null }],
    },
    {
      seq: 12, elapsedUs: 12345, receiverSerial: "RX-A", connectionId: 1, interface: "main", direction: "in",
      hex: "01 23 45 67 89 AB CD EF", decoded: ["Pose: q=(0.50, 0.50, 0.50, 0.50)", "Battery: 82%"],
      error: null, summaries: [{ category: "pose", trackerSlot: 0 }, { category: "status", trackerSlot: 0 }],
    },
  ];
  host.on("newPacket", () => {
    packets.push({ ...packets[2]!, seq: 13, elapsedUs: 13500, decoded: ["Battery: 81%"] });
  });
  host.on("packetBurst", () => {
    for (let i = 1; i <= 260; i++) packets.push({ ...packets[2]!, seq: 12 + i * 2, decoded: [`Packet ${i}`] });
  });
  let receiverB = true;
  host.on<boolean>("receiverB", value => { receiverB = value; });
  const preview: RawCapturePreview = {
    sampleCount: 80, warnings: [], error: null,
    tracks: [0, 3].map(slot => ({
      slot, rfAddress: `RF-${slot}`, sampleCount: 40,
      points: Array.from({ length: 40 }, (_, i) => ({
        tSec: i / 100, gyro: { RatesDps: [i, Math.sin(i), -i] }, accelG: [1, 0, Math.cos(i)],
        rawAccelMagG: 1 + 0.2 * Math.sin(i / 3), magGauss: null, tempC: 24 + slot + i / 10,
      })),
    })),
  };
  let replay: VqfReplaySnapshot = {
    generation: 1, loading: false, computing: false, progressPermille: 1000, error: null, activeTrack: 0,
    frames: 101, segments: 1, durationS: 1, profile: "Firmware", warnings: [], autoAbError: null,
    effectiveGyroMode: "thermal", effectiveAccel: true, effectiveMag: true, has9d: true, exporting: false, exportError: null,
    tracks: ["RX-A", "RX-B"].map((receiver, slot) => ({ receiver, slot, rfAddress: `RF-${slot}`, samples: 101,
      rawRateHz: 100, accelRateHz: 100, magRateHz: 50 })),
    settings: {
      accel: true, mag: true, gyroMode: "thermal", useMag: true, mode9d: false,
      rawRateHz: null, gyroRateHz: null, accelRateHz: null, magRateHz: null,
      preset: { name: "Firmware baseline", params: {
        tauAcc: 1.011, tauMag: 9, biasClip: 5, biasSigmaInit: 1.55, biasForgettingTime: 325, biasSigmaMotion: 0.1053,
        biasSigmaRest: 0.0108, biasVerticalForgettingFactor: 0.0001, motionBiasEstEnabled: true, restBiasEstEnabled: true,
        restMinT: 0.25, restFilterTau: 2.6, restThGyr: 0.4, restThAcc: 0.1, magDistRejectionEnabled: true,
        magCurrentTau: 0.2, magRefTau: 10, magNormTh: 0.1, magDipTh: 5, magNewTime: 15, magNewFirstTime: 5,
        magNewMinGyr: 10, magMinUndisturbedTime: 0.5, magMaxRejectionTime: 60, magRejectionFactor: 1000,
      } },
    },
  };
  let exporting = false;
  let holdExport = !!host.params.holdExport;
  let captureError: string | null = null;
  let nextLoadMode: "normal" | "reject" | "poll-error" | "hold" = "normal";
  let pendingLoadError: string | null = null;
  host.on<string | null>("finishExport", error => {
    holdExport = false;
    exporting = false;
    replay = { ...replay, exportError: error ?? null };
  });
  host.on<string | null>("capturePollError", error => {
    captureError = error ?? null;
  });
  host.on<"normal" | "reject" | "poll-error" | "hold">("nextLoadMode", mode => {
    nextLoadMode = mode;
  });
  return {
    async queryHidLog(filter) {
      record("query", filter);
      const entries = packets.filter(entry => entry.seq > filter.afterSeq
        && (!filter.receiverSerial || entry.receiverSerial === filter.receiverSerial)
        && (!filter.direction || entry.direction === filter.direction)
        && (!filter.category || entry.summaries.some(item => item.category === filter.category))
        && (filter.trackerSlot === null || entry.summaries.some(item => item.trackerSlot === filter.trackerSlot)));
      return { total: packets.at(-1)!.seq, dropped: 2, recording, entries: entries.slice(0, filter.limit) };
    },
    async exportHidLogRecent(path) { record("export", path); return stats; },
    async startHidLogRecording(path) { record("record", path); recording = true; },
    async stopHidLogRecording() {
      record("stop");
      recording = false;
      if (host.params.failHidStop) throw new Error("HID flush failed");
      return stats;
    },
    async listRawCaptureSources() {
      record("sources");
      if (host.params.failRefresh && history.get("sources")!.length === 2) throw new Error("Receiver scan failed");
      if (host.params.noRawSources) return [];
      if (!receiverB) return [{ transport: "hid", serial: "RX-A" }];
      return [{ transport: "hid", serial: "RX-A" }, { transport: "cdc", serial: "RX-B" }];
    },
    async startRawCapture(source, target, path) {
      record("capture", source, target, path);
      if (host.params.delayCapture) await waitForHost("completeCaptureCommand");
      return preview;
    },
    async pollRawCapture() {
      record("pollCapture");
      return { ...preview, sampleCount: 104, error: captureError };
    },
    async stopRawCapture() {
      record("finish");
      if (host.params.delayCapture) await waitForHost("completeCaptureCommand");
      if (host.params.failStop && history.get("finish")!.length === 1) throw new Error("Capture write failed");
      return { sampleCount: 108, trackCount: 2, path: "/logs/finished.slimecap", warnings: ["Two missing reports"] };
    },
    async loadVqfRecording(path) {
      record("load", path);
      if (nextLoadMode === "reject") {
        nextLoadMode = "normal";
        throw new Error("Corrupt recording header");
      }
      if (nextLoadMode === "hold") {
        nextLoadMode = "normal";
        await waitForHost("finishLoad");
      }
      if (nextLoadMode === "poll-error") {
        nextLoadMode = "normal";
        pendingLoadError = "Corrupt recording payload";
        return {
          ...replay,
          generation: replay.generation + 1,
          loading: true,
          frames: 0,
          tracks: [],
          activeTrack: null,
          error: null,
          settings: { ...replay.settings, mode9d: true },
        };
      }
      pendingLoadError = null;
      if (path.endsWith(".csv")) replay = { ...replay, autoAbError: "No pair of rest periods" };
      return { ...replay, loading: true, frames: 0, tracks: [], activeTrack: null };
    },
    async pollVqfReplay() {
      record("pollReplay");
      if (exporting && host.params.failExportPoll && history.get("pollReplay")!.length === 2) throw new Error("Export status unavailable");
      if (pendingLoadError !== null) {
        const loadError = pendingLoadError;
        pendingLoadError = null;
        return {
          ...replay,
          loading: false,
          computing: false,
          frames: 0,
          error: loadError,
          exporting,
        };
      }
      const snapshot = { ...replay, exporting };
      if (!holdExport) exporting = false;
      return snapshot;
    },
    async selectVqfTrack(index) {
      record("track", index);
      replay = { ...replay, generation: replay.generation + 1, activeTrack: index };
      return { ...replay, computing: true, frames: 0 };
    },
    async updateVqfSettings(settings) {
      record("settings", settings);
      replay = { ...replay, generation: replay.generation + 1, settings };
      return { ...replay, computing: true, frames: 0 };
    },
    async vqfChartPoints(limit) {
      record("chart", limit);
      if (host.params.failChart && history.get("chart")!.length === 1) throw new Error("Chart read failed");
      return Array.from({ length: 101 }, (_, frame) => ({
        frame, segment: 0, timeS: frame / 100, eulerDeg: [frame, 40 * Math.sin(frame / 6), -frame],
        biasDegS: [0.2, -0.1, 0], temperatureC: 25 + frame / 100, magneticNormGauss: Math.sin(frame / 8),
        headingDifferenceDeg: frame / 2, linearAccelMagnitudeG: 0.5, rest: frame < 15 || frame > 85,
        magDisturbed: frame > 45 && frame < 55,
      }));
    },
    async vqfDrift(...interval) {
      record("drift", ...interval);
      const [a = 8, b = 92] = interval;
      return { a, b, durationS: (b - a) / 100, continuous: true, drift6Deg: 0.12, drift9Deg: 0.08,
        rate6DegMin: 8.57, rate9DegMin: 5.71 };
    },
    async importVqfPreset(path) { record("import", path); return replay; },
    async exportVqfPreset(path) { record("preset", path); },
    async exportVqfZip(path) {
      record("zip", path);
      if (host.params.delayExport) await waitForHost("acceptExport");
      exporting = true;
    },
  };
}

function Fixture() {
  cleanup(registerOfficialPluginId(SLIMENRF_DEVTOOLS_PLUGIN_ID));
  const controller = createDevToolsController(fixtureBridge());
  const generation = signal(0);
  const workspace = signal(createDevToolsWorkspaceState());
  const pluginController = signal(
    createPluginHostDevTools(controller, () => true).acquire(SLIMENRF_DEVTOOLS_PLUGIN_ID),
  );
  const ui = createPluginUiHost();
  const online = signal(true);
  const trackerOnline = signal(true);
  const receiverBOnline = signal(!host.params.noRawSources);
  host.on("trackersOffline", () => trackerOnline.set(false));
  host.on<boolean>("receiverBOnline", value => receiverBOnline.set(value));
  host.on("hotReload", () => {
    workspace.set(createDevToolsWorkspaceState());
    pluginController.set(
      createPluginHostDevTools(controller, () => true).acquire(SLIMENRF_DEVTOOLS_PLUGIN_ID),
    );
    generation.update(n => n + 1);
  });
  host.on("conflictingCommands", () => {
    void Promise.allSettled([
      controller.startRawCapture({ transport: "hid", serial: "RX-A" }, { single: 0 }, "/other.slimecap"),
      controller.stopRawCapture(),
      controller.pollRawCapture(),
    ]);
  });
  const visible = signal(true);
  host.on("disconnect", () => online.set(false));
  host.on<boolean>("visible", value => visible.set(value));
  return (
    <If when={visible()}>
      <Each of={[generation()]}>
        {() => (
          <DevToolsTab ui={ui} t={translate} controller={pluginController()} workspaceState={workspace()}
            connectedTrackers={[
              { persistentId: "waist", name: "Waist", receiverSerial: "RX-A", slot: 0, online: trackerOnline() },
              { persistentId: "ankle", name: "Left ankle", receiverSerial: "RX-A", slot: 3, online: trackerOnline() },
              { persistentId: "knee", name: "Right knee", receiverSerial: "RX-C", slot: 5, online: trackerOnline() },
            ]}
            connectedReceivers={[
              { serial: "RX-A", online: online() }, { serial: "RX-B", online: receiverBOnline() }, { serial: "RX-C", online: online() },
            ]}
            pickOpenFile={async (_title, filters) => {
              const extensions = filters[0]!.extensions;
              record("openFile", extensions);
              if (host.params.cancelSecondFile && history.get("openFile")!.length === 2) return null;
              const format = host.params.recordingFormat;
              return `/logs/input.${typeof format === "string" && extensions.includes(format) ? format : extensions[0]}`;
            }}
            pickSaveFile={async (_title, name, filters) => {
              record("saveFile", name);
              if (host.params.delayPicker) await waitForHost("save");
              return `/logs/output.${filters[0]!.extensions[0]}`;
            }} />
        )}
      </Each>
    </If>
  );
}

function calls(app: Testing.App, name: string): unknown[][] {
  return JSON.parse(app.storage()[name] ?? "[]");
}

async function choose(app: Testing.App, id: string, label: string) {
  await app.press(`id:${id}`);
  await app.press(`text:${label}`);
}

async function input(app: Testing.App, id: string, value: string) {
  await app.clear(`id:${id}`);
  await app.type(`id:${id}`, value);
  await app.submit(`id:${id}`);
}

// The driver and the fixture run in separate engines; only the driver provides nsh/test.
async function driver(specifier: string): Promise<typeof Testing> {
  return import(specifier);
}

if (host.params.devToolsFixture) {
  mount(() => <Window id="main"><View class="flex-1 bg-background"><Fixture /></View></Window>);
} else {
  const { open, test, expect } = await driver("nsh/test");
  const launch = (platform: "linux" | "android" = "linux", params: Testing.HostOptions["params"] = {}) => open("./DevToolsTab.test.tsx", {
    platform, width: 1040, height: 1280, clock: {}, reducedMotion: true,
    host: { params: { devToolsFixture: true, ...params } },
  });

  test("non-desktop platforms do not start a receiver query", async () => {
    const app = await launch("android");
    expect(app.shows("text:desktop only")).toBe(true);
    expect(app.shows("id:dev-tab-hidlog")).toBe(false);
    expect(calls(app, "query")).toHaveLength(0);
  });

  test("HID shows decoded fields first, falls back to hex and copies the displayed packets in order", async () => {
    const app = await launch();
    const hex = "01 23 45 67 89 AB CD EF";
    const pose = "Pose: q=(0.50, 0.50, 0.50, 0.50)";
    const packet = `#12  12.345 ms  main  IN  RX-A  [pose #0, status #0]\n${pose}\nBattery: 82%\nHEX: ${hex}`;
    const receiver = `${packet}\n\n#11  11.000 ms  raw  IN  RX-A  [other]\nHEX: FE 00`;
    expect(app.texts()).toContain(pose);
    expect(app.texts()).toContain("Pose #0");
    expect(app.texts()).toContain("Status #0");
    expect(app.texts()).toContain("Battery: 82%");
    expect(app.texts()).not.toContain(hex);
    expect(app.texts()).toContain("FE 00");
    expect(app.texts()).toContain("0A FF");
    expect(app.shows(`id:dev-hid-text-12 >> text:${pose}`)).toBe(true);
    expect(app.shows("id:dev-hid-text-12 >> id:dev-hid-copy-12")).toBe(false);
    await app.drag(`text:${pose}`, "text:Battery: 82%");
    await app.hover("id:dev-hid-copy-12");
    await app.press("id:dev-hid-copy-12");
    expect(app.clipboard()).toBe(packet);
    await app.press("id:dev-hid-show-hex");
    expect(app.shows(`id:dev-hid-text-12 >> text:${hex}`)).toBe(true);
    expect(app.texts()).toContain(pose);
    await app.press("id:dev-hid-show-hex");
    expect(app.texts()).not.toContain(hex);
    await app.press("id:dev-hid-copy-visible");
    expect(app.clipboard()).toBe(`${receiver}\n\n#10  9.200 ms  console  OUT  #2  [console]\nHEX: 0A FF`);
    expect(app.shows("text:Copied")).toBe(true);
    await app.clock!.runFor(1600);
    expect(app.shows("text:Copy visible packets")).toBe(true);
    await input(app, "dev-hid-serial", "RX-A");
    await app.press("id:dev-hid-pause");
    await app.clock!.runFor(1250);
    await app.press("id:dev-hid-copy-visible");
    expect(app.clipboard()).toBe(receiver);
    expect(app.texts()).not.toContain("0A FF");
  });

  test("HID filters restart the cursor; pause, export, record and tab changes respect the live feed", async () => {
    const app = await launch();
    expect(app.shows("text:Pause updates")).toBe(true);
    await app.clock!.runFor(650);
    expect(calls(app, "query").at(-1)![0]).toMatchObject({ afterSeq: 12, trackerSlot: null });
    await app.press("id:dev-hid-pause");
    expect(app.shows("text:Resume updates")).toBe(true);
    expect(app.shows("text:Paused")).toBe(true);
    const paused = calls(app, "query").length;
    await app.clock!.runFor(1250);
    await input(app, "dev-hid-serial", "RX-A");
    await input(app, "dev-hid-slot", "255");
    await choose(app, "dev-hid-category", "Command ACK");
    await choose(app, "dev-hid-direction", "OUT");
    expect(calls(app, "query")).toHaveLength(paused);
    expect(app.texts()).toContain("Battery: 82%");
    expect(app.texts()).toContain("0A FF");
    await app.press("id:dev-hid-pause");
    expect(app.shows("text:Paused")).toBe(false);
    expect(calls(app, "query").at(-1)![0]).toMatchObject({
      receiverSerial: "RX-A", trackerSlot: 255, category: "commandAck", direction: "out", afterSeq: 0,
    });
    expect(app.enabled("id:dev-hid-copy-visible")).toBe(false);
    expect(app.texts()).not.toContain("Battery: 82%");
    await input(app, "dev-hid-slot", "256");
    const invalid = calls(app, "query").length;
    await app.clock!.runFor(650);
    expect(calls(app, "query")).toHaveLength(invalid);
    await input(app, "dev-hid-slot", "0");
    expect(calls(app, "query").at(-1)![0]).toMatchObject({ trackerSlot: 0 });
    await app.press("id:dev-hid-export");
    expect(calls(app, "export")).toEqual([["/logs/output.hidlog"]]);
    expect(app.texts()).toContain("saved 12 15 960 2");
    await app.press("id:dev-hid-record");
    expect(calls(app, "record")).toEqual([["/logs/output.hidlog"]]);
    expect(app.shows("text:Recording")).toBe(true);
    await app.press("id:dev-hid-record");
    expect(calls(app, "stop")).toHaveLength(1);
    expect(app.shows("text:Recording")).toBe(false);
    await app.press("id:dev-tab-capture");
    const stopped = calls(app, "query").length;
    await app.clock!.runFor(650);
    expect(calls(app, "query")).toHaveLength(stopped);
    await app.press("id:dev-tab-hidlog");
    expect(calls(app, "query").length).toBeGreaterThan(stopped);
    expect(calls(app, "query").at(-1)![0]).toMatchObject({
      receiverSerial: "RX-A", trackerSlot: 0, category: "commandAck", direction: "out",
    });
    expect(app.texts("id:dev-hid-category")).toContain("Command ACK");
    await app.press("id:dev-hid-reset-filters");
    expect(calls(app, "query").at(-1)![0]).toMatchObject({
      receiverSerial: null, trackerSlot: null, category: null, direction: null, afterSeq: 0,
    });
    expect(app.texts()).toContain("Battery: 82%");
    expect(app.texts()).toContain("0A FF");
  });

  test("returning to developer tools restores the active sub-tab and paused hex view", async () => {
    const app = await launch();
    await app.press("id:dev-hid-show-hex");
    await app.press("id:dev-hid-pause");
    await app.press("id:dev-tab-capture");
    await app.host.send("visible", false);
    expect(app.shows("id:dev-raw-start")).toBe(false);
    await app.host.send("visible", true);
    expect(app.shows("id:dev-raw-start")).toBe(true);
    await app.press("id:dev-tab-hidlog");
    expect(app.shows("text:Paused")).toBe(true);
    expect(app.accessibility("id:dev-hid-show-hex")?.checked).toBe("true");
    expect(app.texts()).toContain("01 23 45 67 89 AB CD EF");
    await app.host.send("newPacket");
    await app.press("id:dev-hid-copy-visible");
    expect(app.clipboard()).toContain("Battery: 82%");
    expect(app.clipboard()).not.toContain("Battery: 81%");
    await app.press("id:dev-hid-pause");
    expect(calls(app, "query").at(-1)![0]).toMatchObject({ afterSeq: 12 });
    expect(app.texts()).toContain("Battery: 81%");
    expect(app.texts()).toContain("Battery: 82%");
  });

  test("failed HID flush clears recording while paused without moving the packet cursor", async () => {
    const app = await launch("linux", { failHidStop: true });
    await app.press("id:dev-hid-pause");
    await app.press("id:dev-hid-record");
    await app.host.send("newPacket");
    await app.press("id:dev-hid-record");
    expect(app.texts()).toContain("HID flush failed");
    expect(app.texts()).toContain("Start recording .hidlog");
    expect(app.texts()).not.toContain("Recording");
    await app.host.send("visible", false);
    await app.host.send("visible", true);
    expect(app.texts()).toContain("Start recording .hidlog");
    expect(app.texts()).toContain("Battery: 82%");
    expect(app.texts()).not.toContain("Battery: 81%");
    await app.press("id:dev-hid-record");
    expect(calls(app, "record")).toHaveLength(2);
    await app.press("id:dev-hid-pause");
    expect(calls(app, "query").at(-1)![0]).toMatchObject({ afterSeq: 12 });
    expect(app.texts()).toContain("Battery: 81%");
  });

  test("paused HID filter edits keep the frozen rows across tabs and restart on resume", async () => {
    const app = await launch();
    await app.press("id:dev-hid-pause");
    await choose(app, "dev-hid-category", "Pose");
    await app.press("id:dev-tab-vqf");
    await app.press("id:dev-tab-hidlog");
    await app.press("id:dev-hid-copy-10");
    expect(app.clipboard()).toContain("HEX: 0A FF");
    await app.press("id:dev-hid-pause");
    expect(calls(app, "query").at(-1)![0]).toMatchObject({ afterSeq: 0, category: "pose" });
    expect(app.texts()).not.toContain("0A FF");
    expect(app.texts()).toContain("Battery: 82%");
  });

  test("filtered HID catches up four sparse pages per tick without skipping matches", async () => {
    const app = await launch();
    await choose(app, "dev-hid-category", "Pose");
    const start = calls(app, "query").length;
    await app.host.send("packetBurst");
    await app.clock!.runFor(650);
    const pages = calls(app, "query").slice(start);
    expect(pages).toHaveLength(4);
    for (const [index, page] of pages.entries()) expect(page[0]).toMatchObject({ afterSeq: 12 + index * 128, category: "pose" });
    expect(app.texts()).toContain("Packet 256");
    await app.clock!.runFor(600);
    expect(calls(app, "query").at(-1)![0]).toMatchObject({ afterSeq: 524 });
    await app.press("id:dev-hid-copy-visible");
    expect(app.clipboard()).toContain("Packet 260");
    expect(app.clipboard()).toContain("Packet 197");
    expect(app.clipboard()).not.toContain("Packet 196");
  });

  test("clearing HID packets keeps the watermark across filter and tab changes but accepts new packets", async () => {
    const app = await launch();
    expect(app.texts()).toContain("Battery: 82%");
    await app.press("id:dev-hid-clear");
    expect(app.enabled("id:dev-hid-copy-visible")).toBe(false);
    expect(app.texts()).not.toContain("Battery: 82%");
    await choose(app, "dev-hid-category", "Pose");
    expect(calls(app, "query").at(-1)![0]).toMatchObject({ afterSeq: 12, category: "pose" });
    await app.press("id:dev-hid-reset-filters");
    await app.press("id:dev-tab-capture");
    await app.press("id:dev-tab-hidlog");
    await app.clock!.runFor(650);
    expect(calls(app, "query").at(-1)![0]).toMatchObject({ afterSeq: 12, category: null });
    expect(app.enabled("id:dev-hid-copy-visible")).toBe(false);
    await app.host.send("newPacket");
    await app.clock!.runFor(650);
    expect(app.texts()).toContain("Battery: 81%");
    expect(app.texts()).not.toContain("Battery: 82%");
    expect(app.texts()).not.toContain("0A FF");
  });

  test("raw capture explains missing DataCollect firmware for online receivers only", async () => {
    const app = await launch("linux", { noRawSources: true });
    await app.press("id:dev-tab-capture");
    expect(calls(app, "sources")).toHaveLength(1);
    const hint = "id:dev-raw-datacollect-hint";
    expect(app.shows(hint)).toBe(true);
    expect(app.texts(hint).join(" ")).toContain("RX-A, RX-C");
    expect(app.texts(hint).join(" ")).not.toContain("RX-B");
    expect(app.shows("text:No receivers found")).toBe(false);
    expect(app.enabled("id:dev-raw-start")).toBe(false);
    await app.host.send("disconnect");
    expect(app.shows(hint)).toBe(false);
    expect(app.shows("text:No receivers found")).toBe(true);
  });

  test("single capture starts on slot zero without interrupting the user with a batch warning", async () => {
    const app = await launch();
    await app.press("id:dev-tab-capture");
    expect(app.shows("id:dev-raw-datacollect-hint")).toBe(false);
    await app.press("id:dev-raw-start");
    expect(calls(app, "capture")).toEqual([[{ transport: "hid", serial: "RX-A" }, { single: 0 }, "/logs/output.slimecap"]]);
    expect(app.dialogs()).toHaveLength(0);
    await app.press("id:dev-tab-vqf");
    const paused = calls(app, "pollCapture").length;
    await app.clock!.fastForward(61000);
    expect(calls(app, "pollCapture")).toHaveLength(paused);
    await app.press("id:dev-tab-capture");
    expect(app.texts("id:dev-raw-elapsed")).toEqual(["01:01"]);
    await app.press("id:dev-raw-stop");
    expect(calls(app, "finish")).toHaveLength(1);
  });

  test("single capture uses the paired slot on the selected receiver and times the recording", async () => {
    const app = await launch();
    await app.press("id:dev-tab-capture");
    await app.press("id:dev-raw-paired-slot");
    expect(app.shows("text:Slot #5 · Right knee")).toBe(false);
    await app.press("text:Slot #3 · Left ankle");
    await app.press("id:dev-raw-start");
    expect(calls(app, "capture")).toEqual([[{ transport: "hid", serial: "RX-A" }, { single: 3 }, "/logs/output.slimecap"]]);
    expect(app.shows("text:Capturing")).toBe(true);
    expect(app.texts("id:dev-raw-elapsed")).toEqual(["00:00"]);
    await app.clock!.runFor(1100);
    expect(app.texts("id:dev-raw-elapsed")).toEqual(["00:01"]);
    await app.press("id:dev-raw-stop");
    expect(app.shows("text:Capturing")).toBe(false);
    expect(app.shows("id:dev-raw-elapsed")).toBe(false);
  });

  test("capture resets slots on receiver changes and never replaces a disconnected choice", async () => {
    const app = await launch();
    await app.press("id:dev-tab-capture");
    await choose(app, "dev-raw-paired-slot", "Slot #3 · Left ankle");
    await app.press("id:dev-raw-refresh");
    expect(app.texts("id:dev-raw-paired-slot")).toContain("Slot #3 · Left ankle");
    await choose(app, "dev-raw-source", "USB CDC · RX-B");
    await app.host.send("receiverB", false);
    await app.press("id:dev-raw-refresh");
    expect(app.texts("id:dev-raw-source")).toContain("RX-B disconnected");
    expect(app.enabled("id:dev-raw-source")).toBe(true);
    expect(app.enabled("id:dev-raw-start")).toBe(false);
    await app.host.send("receiverB", true);
    await app.press("id:dev-raw-refresh");
    await app.press("id:dev-raw-start");
    expect(calls(app, "capture")).toEqual([[{ transport: "cdc", serial: "RX-B" }, { single: 0 }, "/logs/output.slimecap"]]);
    await app.press("id:dev-raw-stop");
    await app.host.send("receiverB", false);
    await app.press("id:dev-tab-hidlog");
    await app.press("id:dev-tab-capture");
    expect(app.enabled("id:dev-raw-start")).toBe(false);
    await choose(app, "dev-raw-source", "HID 0xFF00 · RX-A");
    expect(app.enabled("id:dev-raw-start")).toBe(true);
  });

  test("an offline receiver cannot capture even if its raw interface is still enumerated", async () => {
    const app = await launch();
    await app.press("id:dev-tab-capture");
    await choose(app, "dev-raw-source", "USB CDC · RX-B");
    await app.host.send("receiverBOnline", false);
    expect(app.enabled("id:dev-raw-start")).toBe(false);
    await app.press("id:dev-raw-refresh");
    expect(app.texts("id:dev-raw-source")).toContain("RX-B disconnected");
    expect(app.enabled("id:dev-raw-start")).toBe(false);
    await app.host.send("receiverBOnline", true);
    expect(app.texts("id:dev-raw-source")).toContain("USB CDC · RX-B");
    expect(app.enabled("id:dev-raw-start")).toBe(true);
  });

  test("a failed source refresh disables capture until the chosen receiver is found again", async () => {
    const app = await launch("linux", { failRefresh: true });
    await app.press("id:dev-tab-capture");
    await choose(app, "dev-raw-source", "USB CDC · RX-B");
    await app.press("id:dev-raw-refresh");
    expect(app.texts()).toContain("Receiver scan failed");
    expect(app.enabled("id:dev-raw-start")).toBe(false);
    expect(app.enabled("id:dev-raw-source")).toBe(false);
    await app.press("id:dev-raw-refresh");
    expect(app.enabled("id:dev-raw-start")).toBe(true);
    expect(app.texts("id:dev-raw-source")).toContain("USB CDC · RX-B");
  });

  test("the save picker cannot start capture after the receiver or raw interface disappears", async () => {
    const app = await launch("linux", { delayPicker: true });
    await app.press("id:dev-tab-capture");
    await choose(app, "dev-raw-source", "USB CDC · RX-B");
    await app.press("id:dev-raw-start");
    await app.host.send("receiverBOnline", false);
    await app.host.send("save");
    expect(calls(app, "capture")).toHaveLength(0);
    expect(app.enabled("id:dev-raw-start")).toBe(false);
    await app.host.send("receiverBOnline", true);
    await app.press("id:dev-raw-start");
    await app.host.send("receiverB", false);
    await app.host.send("save");
    expect(calls(app, "saveFile")).toHaveLength(2);
    expect(calls(app, "capture")).toHaveLength(0);
    expect(app.texts("id:dev-raw-source")).toContain("RX-B disconnected");
  });

  test("offline paired slots are identified separately from manual capture", async () => {
    const app = await launch();
    await app.press("id:dev-tab-capture");
    await app.host.send("trackersOffline");
    expect(app.texts("id:dev-raw-paired-slot")).toContain("Slot #0 · Waist (offline)");
    expect(app.texts()).toContain("Manual slot");
    await input(app, "dev-raw-slot", "7");
    await app.press("id:dev-raw-start");
    expect(calls(app, "capture")[0]![1]).toEqual({ single: 7 });
  });

  test("remounts, competing commands and polls cannot supersede capture start or stop", async () => {
    const app = await launch("linux", { delayCapture: true });
    await app.press("id:dev-tab-capture");
    await app.press("id:dev-raw-start");
    await app.press("id:dev-tab-hidlog");
    await app.press("id:dev-tab-capture");
    expect(app.enabled("id:dev-raw-start")).toBe(false);
    await app.host.send("conflictingCommands");
    expect(calls(app, "capture")).toHaveLength(1);
    expect(calls(app, "finish")).toHaveLength(0);
    expect(calls(app, "pollCapture")).toHaveLength(0);
    await app.host.send("completeCaptureCommand");
    expect(app.enabled("id:dev-raw-stop")).toBe(true);
    await app.press("id:dev-raw-stop");
    await app.host.send("visible", false);
    await app.host.send("visible", true);
    expect(app.enabled("id:dev-raw-stop")).toBe(false);
    const polls = calls(app, "pollCapture").length;
    await app.host.send("conflictingCommands");
    await app.host.send("completeCaptureCommand");
    expect(calls(app, "capture")).toHaveLength(1);
    expect(calls(app, "finish")).toHaveLength(1);
    expect(calls(app, "pollCapture")).toHaveLength(polls);
    expect(app.texts()).toContain("/logs/finished.slimecap");
    expect(app.enabled("id:dev-raw-start")).toBe(true);
  });

  test("failed capture stop shows the error and lets the user record again", async () => {
    const app = await launch("linux", { failStop: true });
    await app.press("id:dev-tab-capture");
    await app.press("id:dev-raw-start");
    await app.press("id:dev-raw-stop");
    expect(app.texts()).toContain("Capture write failed");
    expect(app.shows("id:dev-raw-stop")).toBe(false);
    expect(app.enabled("id:dev-raw-start")).toBe(true);
    await app.press("id:dev-raw-start");
    expect(calls(app, "capture")).toHaveLength(2);
    expect(app.texts()).not.toContain("Capture write failed");
    await app.press("id:dev-raw-stop");
    expect(app.texts()).toContain("/logs/finished.slimecap");
  });

  test("batch capture needs confirmation before choosing a path and hands the finished file to VQF", async () => {
    const app = await launch();
    await app.press("id:dev-tab-capture");
    expect(calls(app, "sources")).toHaveLength(1);
    await app.press("id:dev-raw-refresh");
    expect(calls(app, "sources")).toHaveLength(2);
    await choose(app, "dev-raw-source", "USB CDC · RX-B");
    await choose(app, "dev-raw-target", "All paired trackers");
    await choose(app, "dev-raw-rate", "200 Hz");
    app.onDialog(() => "Cancel");
    await app.press("id:dev-raw-start");
    expect(app.dialogs()[0]!.message).toContain("ESB");
    expect(calls(app, "saveFile")).toHaveLength(0);
    expect(calls(app, "capture")).toHaveLength(0);
    app.onDialog(() => "Continue");
    await app.press("id:dev-raw-start");
    expect(calls(app, "capture")).toEqual([[{ transport: "cdc", serial: "RX-B" }, { allPaired: { rateHz: 200 } }, "/logs/output.slimecap"]]);
    await app.clock!.runFor(300);
    expect(app.texts()).toContain("samples 104");
    await choose(app, "dev-raw-track", "3 · RF-3");
    expect(app.texts()).toContain("30.900");
    await app.press("id:dev-raw-stop");
    const stopped = calls(app, "pollCapture").length;
    await app.clock!.runFor(600);
    expect(calls(app, "pollCapture")).toHaveLength(stopped);
    expect(app.texts()).toContain("Two missing reports");
    expect(app.texts()).toContain("/logs/finished.slimecap");
    await app.press("id:dev-raw-copy-path");
    expect(app.clipboard()).toBe("/logs/finished.slimecap");
    expect(app.accessibility("id:dev-raw-copy-path")?.label).toBe("Copied");
    await app.press("id:dev-raw-vqf");
    expect(calls(app, "load")).toEqual([["/logs/finished.slimecap"]]);
    expect(calls(app, "openFile")).toHaveLength(0);
    await app.waitFor("id:dev-vqf-auto");
    expect(calls(app, "chart")).toEqual([[512]]);
  });

  test("CSV without a rest pair still supports manual analysis, and ZIP tracks can be plotted", async () => {
    const csv = await launch("linux", { recordingFormat: "csv" });
    await csv.press("id:dev-tab-vqf");
    await csv.press("id:dev-vqf-load");
    await csv.waitFor("text:No pair of rest periods");
    expect(calls(csv, "load")).toEqual([["/logs/input.csv"]]);
    await input(csv, "dev-vqf-a", "0");
    await input(csv, "dev-vqf-b", "100");
    await csv.press("id:dev-vqf-drift");
    expect(calls(csv, "drift").at(-1)).toEqual([0, 100]);
    expect(csv.texts().join(" ")).toContain("1.000 s");

    const zip = await launch("linux", { recordingFormat: "zip" });
    await zip.press("id:dev-tab-vqf");
    await zip.press("id:dev-vqf-load");
    await zip.waitFor("id:dev-vqf-auto");
    expect(calls(zip, "load")).toEqual([["/logs/input.zip"]]);
    for (const label of ["Lines:", "Roll", "Pitch", "Yaw", "Regions:", "At rest", "Magnetic disturbance"]) {
      expect(zip.texts()).toContain(label);
    }
    await choose(zip, "dev-vqf-metric", "Gyro bias (°/s)");
    for (const axis of ["X", "Y", "Z"]) expect(zip.texts()).toContain(axis);
    expect(zip.texts()).not.toContain("Roll");
    await choose(zip, "dev-vqf-metric", "Temperature (°C) + Magnetic field magnitude (G)");
    expect(zip.texts()).not.toContain("Lines:");
    expect(zip.texts()).toContain("Temperature (°C)");
    expect(zip.texts()).toContain("Magnetic field magnitude (G)");
    await choose(zip, "dev-vqf-metric", "Heading difference (°) + Linear acceleration (g)");
    expect(zip.texts()).toContain("Linear acceleration (g)");
    expect(calls(zip, "chart")).toEqual([[512]]);
  });

  test("VQF drafts survive remounts, cancelled file selection and dismissed replacement", async () => {
    const app = await launch("linux", { cancelSecondFile: true });
    await app.press("id:dev-tab-vqf");
    await app.press("id:dev-vqf-load");
    await app.waitFor("id:dev-vqf-auto");
    await app.press("text:Filter time constants");
    await input(app, "dev-vqf-tauAcc", "2.75");
    await app.press("id:dev-tab-hidlog");
    await app.host.send("visible", false);
    await app.host.send("visible", true);
    await app.press("id:dev-tab-vqf");
    expect(app.shows("text:Unapplied changes")).toBe(true);
    await app.press("id:dev-vqf-load");
    expect(app.dialogs()).toHaveLength(0);
    expect(app.enabled("id:dev-vqf-apply")).toBe(true);
    app.onDialog(() => null);
    await app.press("id:dev-vqf-load");
    expect(app.dialogs()[0]!.buttons).toContain("Discard & Load");
    expect(calls(app, "load")).toHaveLength(1);
    await app.press("id:dev-vqf-apply");
    expect(calls(app, "settings")[0]![0]).toMatchObject({ preset: { params: { tauAcc: 2.75 } } });
    await app.waitFor("id:dev-vqf-auto");
    await app.press("id:dev-vqf-mode9d");
    app.onDialog(() => "Discard & Load");
    await app.press("id:dev-vqf-load");
    await app.waitFor("id:dev-vqf-auto");
    expect(calls(app, "load")).toHaveLength(2);
    expect(app.shows("text:Unapplied changes")).toBe(false);
    expect(app.accessibility("id:dev-vqf-mode9d")?.checked).toBe("false");
  });

  test("raw handoff stays locked through ZIP dispatch and export, then resumes without revisiting VQF", async () => {
    const app = await launch("linux", { delayExport: true, holdExport: true });
    await app.press("id:dev-tab-capture");
    await app.press("id:dev-raw-start");
    await app.press("id:dev-raw-stop");
    await app.press("id:dev-raw-vqf");
    await app.waitFor("id:dev-vqf-auto");
    await app.press("id:dev-vqf-zip");
    await app.press("id:dev-tab-capture");
    expect(app.enabled("id:dev-raw-vqf")).toBe(false);
    await app.host.send("acceptExport");
    await app.clock!.runFor(500);
    expect(app.texts()).toContain("Exporting recording…");
    expect(app.enabled("id:dev-raw-vqf")).toBe(false);
    expect(calls(app, "load")).toHaveLength(1);
    await app.host.send("finishExport");
    await app.clock!.runFor(300);
    expect(app.enabled("id:dev-raw-vqf")).toBe(true);
    await app.press("id:dev-raw-vqf");
    expect(calls(app, "load")).toHaveLength(2);
    await app.waitFor("id:dev-vqf-auto");
  });

  test("Raw Capture shows a failed background ZIP export before a saved capture replaces the replay", async () => {
    const app = await launch("linux", { holdExport: true });
    await app.press("id:dev-tab-vqf");
    await app.press("id:dev-vqf-load");
    await app.waitFor("id:dev-vqf-auto");
    await app.press("id:dev-vqf-zip");
    await app.press("id:dev-tab-capture");
    expect(app.texts()).toContain("Exporting recording…");
    await app.host.send("finishExport", "ZIP write failed: disk full");
    await app.clock!.runFor(300);
    expect(app.texts()).toContain("ZIP write failed: disk full");
    expect(app.texts()).not.toContain("Exporting recording…");
    expect(app.shows("text:Retry")).toBe(false);
    await app.press("id:dev-raw-start");
    await app.press("id:dev-raw-stop");
    expect(app.texts()).toContain("ZIP write failed: disk full");
    expect(app.enabled("id:dev-raw-vqf")).toBe(true);
    await app.press("id:dev-raw-vqf");
    expect(calls(app, "load").at(-1)).toEqual(["/logs/finished.slimecap"]);
  });

  test("a failed export status poll does not unlock recording replacement", async () => {
    const app = await launch("linux", { holdExport: true, failExportPoll: true });
    await app.press("id:dev-tab-vqf");
    await app.press("id:dev-vqf-load");
    await app.waitFor("id:dev-vqf-auto");
    await app.press("id:dev-vqf-zip");
    expect(app.texts()).toContain("Export status unavailable");
    expect(app.enabled("id:dev-vqf-load")).toBe(false);
    await app.host.send("finishExport");
    await app.press("text:Retry");
    expect(app.enabled("id:dev-vqf-load")).toBe(true);
  });

  test("capture handoff requires confirmation before replacing a dirty replay", async () => {
    const app = await launch();
    await app.press("id:dev-tab-vqf");
    await app.press("id:dev-vqf-load");
    await app.waitFor("id:dev-vqf-auto");
    await app.press("id:dev-vqf-mode9d");
    await app.press("id:dev-tab-capture");
    await app.press("id:dev-raw-start");
    await app.press("id:dev-raw-stop");
    app.onDialog(() => "Cancel");
    await app.press("id:dev-raw-vqf");
    expect(calls(app, "load")).toHaveLength(1);
    expect(app.shows("id:dev-raw-vqf")).toBe(true);
    await app.press("id:dev-tab-vqf");
    expect(app.accessibility("id:dev-vqf-mode9d")?.checked).toBe("true");
    await app.press("id:dev-tab-capture");
    app.onDialog(() => "Discard & Load");
    await app.press("id:dev-raw-vqf");
    await app.waitFor("id:dev-vqf-auto");
    expect(calls(app, "load").at(-1)).toEqual(["/logs/finished.slimecap"]);
    expect(app.shows("text:Unapplied changes")).toBe(false);
    expect(app.accessibility("id:dev-vqf-mode9d")?.checked).toBe("false");
  });

  test("a failed chart can be retried without polling the replay or recalculating drift", async () => {
    const app = await launch("linux", { failChart: true });
    await app.press("id:dev-tab-vqf");
    await app.press("id:dev-vqf-load");
    await app.waitFor("text:Chart read failed");
    await app.clock!.runFor(650);
    expect(calls(app, "chart")).toEqual([[512]]);
    await app.press("id:dev-vqf-chart-retry");
    expect(calls(app, "chart")).toEqual([[512], [512]]);
    expect(calls(app, "pollReplay")).toHaveLength(1);
    expect(calls(app, "drift")).toEqual([[]]);
    expect(app.shows("text:Chart read failed")).toBe(false);
    expect(app.shows("id:dev-vqf-chart-retry")).toBe(false);
    expect(app.texts()).toContain("100");
  });

  test("discarding VQF edits restores the applied settings and unlocks YAML without recomputing", async () => {
    const app = await launch();
    await app.press("id:dev-tab-vqf");
    await app.press("id:dev-vqf-load");
    await app.waitFor("id:dev-vqf-auto");
    const hint = `text:${labels["vqf-yaml-dirty-hint"]}`;
    expect(app.enabled("id:dev-vqf-apply")).toBe(false);
    await app.press("id:dev-vqf-mode9d");
    expect(app.accessibility("id:dev-vqf-mode9d")?.checked).toBe("true");
    expect(app.shows("text:Unapplied changes")).toBe(true);
    expect(app.shows(hint)).toBe(true);
    expect(app.enabled("id:dev-vqf-apply")).toBe(true);
    expect(app.enabled("id:dev-vqf-import")).toBe(false);
    expect(app.enabled("id:dev-vqf-preset")).toBe(false);
    await app.press("id:dev-vqf-discard");
    expect(app.accessibility("id:dev-vqf-mode9d")?.checked).toBe("false");
    expect(app.shows("text:Unapplied changes")).toBe(false);
    expect(app.shows(hint)).toBe(false);
    expect(app.enabled("id:dev-vqf-apply")).toBe(false);
    expect(app.enabled("id:dev-vqf-import")).toBe(true);
    expect(app.enabled("id:dev-vqf-preset")).toBe(true);
    expect(calls(app, "settings")).toHaveLength(0);
    expect(calls(app, "chart")).toEqual([[512]]);
  });

  test("loading and selecting a track refreshes charts and auto drift; manual A/B and edits use the selected track", async () => {
    const app = await launch();
    await app.press("id:dev-tab-vqf");
    await app.press("id:dev-vqf-load");
    expect(calls(app, "openFile")).toEqual([[["slimecap", "csv", "zip"]]]);
    expect(calls(app, "load")).toEqual([["/logs/input.slimecap"]]);
    await app.waitFor("id:dev-vqf-auto");
    expect(calls(app, "chart")).toEqual([[512]]);
    expect(calls(app, "drift")).toEqual([[]]);
    await choose(app, "dev-vqf-track", "RX-B #1 · RF-1");
    await app.waitFor("id:dev-vqf-auto");
    expect(calls(app, "track")).toEqual([[1]]);
    expect(calls(app, "chart")).toEqual([[512], [512]]);
    await input(app, "dev-vqf-a", "12");
    await input(app, "dev-vqf-b", "75");
    await app.press("id:dev-vqf-drift");
    expect(calls(app, "drift").at(-1)).toEqual([12, 75]);
    expect(app.texts().join(" ")).toContain("0.630 s");
    await app.press("id:dev-vqf-auto");
    expect(calls(app, "drift").at(-1)).toEqual([]);
    expect(app.texts().join(" ")).toContain("0.840 s");
    await app.press("text:Filter time constants");
    expect(app.texts()).toContain("tauAcc (s)");
    await input(app, "dev-vqf-tauAcc", "2.75");
    await app.press("id:dev-vqf-mode9d");
    await app.press("text:Gyro bias estimation");
    expect(app.texts()).toContain("biasClip (°/s)");
    await app.press("id:dev-vqf-motionBiasEstEnabled");
    await app.press("text:Rest detection");
    await input(app, "dev-vqf-restMinT", "0.45");
    await app.press("text:Magnetic disturbance rejection");
    await app.press("id:dev-vqf-magDistRejectionEnabled");
    expect(calls(app, "settings")).toHaveLength(0);
    await app.press("id:dev-vqf-apply");
    expect(calls(app, "settings")[0]![0]).toMatchObject({ mode9d: true, preset: { params: {
      tauAcc: 2.75, tauMag: 9, motionBiasEstEnabled: false, restMinT: 0.45, magDistRejectionEnabled: false,
    } } });
    await app.waitFor("id:dev-vqf-auto");
    expect(app.shows("text:Unapplied changes")).toBe(false);
    expect(app.enabled("id:dev-vqf-apply")).toBe(false);
    await app.press("id:dev-vqf-reset");
    expect(calls(app, "settings")[1]![0]).toMatchObject({ mode9d: false, preset: { params: { tauAcc: 1.011 } } });
    await app.waitFor("id:dev-vqf-auto");
    await app.press("id:dev-vqf-import");
    await app.press("id:dev-vqf-preset");
    await app.press("id:dev-vqf-zip");
    await app.clock!.runFor(500);
    expect(calls(app, "import")).toEqual([["/logs/input.yaml"]]);
    expect(calls(app, "preset")).toEqual([["/logs/output.yaml"]]);
    expect(calls(app, "zip")).toEqual([["/logs/output.zip"]]);
    expect(app.texts()).toContain("saved /logs/output.zip");
  });

  test("slimenrf-devtools activate(host) registers the dev-tools tab gated on developerMode and disposes cleanly", () => {
    const devMode = signal(false);
    const controller = createDevToolsController(fixtureBridge());
    const testStore = createTestStore();
    const engineStore: EngineStore = {
      ...testStore.store,
      t: translate,
      devTools: controller,
    };
    const buildHost = (os: "linux" | "android"): DangoFbtPluginApi => {
      const caps = getPlatformCapabilities(os, os === "android" ? "phone" : "desktop");
      return {
        apiVersion: PLUGIN_HOST_API_VERSION,
        platform: createPluginHostPlatform(caps),
        store: createPluginHostStore(engineStore),
        ui: createPluginUiHost(),
        i18n: createPluginHostI18n(engineStore),
        devices: createPluginHostDevices(engineStore),
        ...(caps.developerRawTools ? { devtools: createPluginHostDevTools(controller, () => devMode()) } : {}),
        isExtensionActive: (id) => id === "dev.dangovr.dangofbt.slimenrf",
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
    };

    const disposeOfficial = registerOfficialPluginId(SLIMENRF_DEVTOOLS_PLUGIN_ID);
    try {
      const disposeMobile = activateSlimeNrfDevTools(buildHost("android"));
      expect(devicesWorkspacePluginTabs().some((tab) => tab.pluginId === SLIMENRF_DEVTOOLS_PLUGIN_ID)).toBe(false);
      disposeMobile();

      const disposeDesktop = activateSlimeNrfDevTools(buildHost("linux"));
      const registered = devicesWorkspacePluginTabs().find((tab) => tab.id === `${SLIMENRF_DEVTOOLS_PLUGIN_ID}.tab`);
      expect(registered?.value).toBe("dev-tools");
      expect(isPluginTabVisible(registered!, { showDevTools: true })).toBe(false);
      devMode.set(true);
      expect(isPluginTabVisible(registered!, { showDevTools: true })).toBe(true);
      expect(isPluginTabVisible(registered!, { showDevTools: false })).toBe(false);

      disposeDesktop();
      expect(devicesWorkspacePluginTabs().some((tab) => tab.pluginId === SLIMENRF_DEVTOOLS_PLUGIN_ID)).toBe(false);
    } finally {
      disposeOfficial();
      unregisterPluginByOwner(SLIMENRF_DEVTOOLS_PLUGIN_ID);
      testStore.store.dispose();
    }
  });

  test("slimenrf-devtools hides the dev-tools tab and avoids acquiring controller when dev.dangovr.dangofbt.slimenrf is inactive", () => {
    const devMode = signal(true);
    const controller = createDevToolsController(fixtureBridge());
    const testStore = createTestStore();
    const engineStore: EngineStore = {
      ...testStore.store,
      t: translate,
      devTools: controller,
    };
    const baseDevTools = createPluginHostDevTools(controller, () => devMode());
    let acquireCalls = 0;
    const devtools = {
      developerMode: () => baseDevTools.developerMode(),
      acquire: (pluginId: string) => {
        acquireCalls += 1;
        return baseDevTools.acquire(pluginId);
      },
    };
    const buildHost = (withActiveCheck: boolean): DangoFbtPluginApi => {
      const caps = getPlatformCapabilities("linux", "desktop");
      return {
        apiVersion: PLUGIN_HOST_API_VERSION,
        platform: createPluginHostPlatform(caps),
        store: createPluginHostStore(engineStore),
        ui: createPluginUiHost(),
        i18n: createPluginHostI18n(engineStore),
        devices: createPluginHostDevices(engineStore),
        devtools,
        ...(withActiveCheck ? { isExtensionActive: () => false } : {}),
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
    };

    const disposeOfficial = registerOfficialPluginId(SLIMENRF_DEVTOOLS_PLUGIN_ID);
    try {
      const disposeInactive = activateSlimeNrfDevTools(buildHost(true));
      const inactiveTab = devicesWorkspacePluginTabs().find((tab) => tab.id === `${SLIMENRF_DEVTOOLS_PLUGIN_ID}.tab`);
      expect(inactiveTab).toBeDefined();
      expect(inactiveTab!.visible?.()).toBe(false);
      expect(isPluginTabVisible(inactiveTab!, { showDevTools: true })).toBe(false);
      expect(inactiveTab!.render()).toBeNull();
      expect(acquireCalls).toBe(0);
      disposeInactive();

      expect(() => activateSlimeNrfDevTools(buildHost(false))).toThrow(/requires host\.isExtensionActive/);
      expect(devicesWorkspacePluginTabs().some((tab) => tab.pluginId === SLIMENRF_DEVTOOLS_PLUGIN_ID)).toBe(false);
      expect(acquireCalls).toBe(0);
    } finally {
      disposeOfficial();
      unregisterPluginByOwner(SLIMENRF_DEVTOOLS_PLUGIN_ID);
      testStore.store.dispose();
    }
  });

  test("slimenrf-devtools reactively stops active HID log recording and raw capture when dev.dangovr.dangofbt.slimenrf becomes inactive and restores visibility on re-enable", async () => {
    const devMode = signal(true);
    const slimenrfActive = signal(true);
    const baseBridge = fixtureBridge();
    let stopHidCalls = 0;
    let stopRawCalls = 0;
    let stopHidSettled: Promise<unknown> | null = null;
    let stopRawSettled: Promise<unknown> | null = null;
    const controller = createDevToolsController({
      ...baseBridge,
      stopHidLogRecording: () => {
        stopHidCalls += 1;
        stopHidSettled = baseBridge.stopHidLogRecording();
        return stopHidSettled as ReturnType<DevToolsBridge["stopHidLogRecording"]>;
      },
      stopRawCapture: () => {
        stopRawCalls += 1;
        stopRawSettled = baseBridge.stopRawCapture();
        return stopRawSettled as ReturnType<DevToolsBridge["stopRawCapture"]>;
      },
    });
    const testStore = createTestStore();
    const engineStore: EngineStore = {
      ...testStore.store,
      t: translate,
      devTools: controller,
    };
    const caps = getPlatformCapabilities("linux", "desktop");
    const pluginHost: DangoFbtPluginApi = {
      apiVersion: PLUGIN_HOST_API_VERSION,
      platform: createPluginHostPlatform(caps),
      store: createPluginHostStore(engineStore),
      ui: createPluginUiHost(),
      i18n: createPluginHostI18n(engineStore),
      devices: createPluginHostDevices(engineStore),
      devtools: createPluginHostDevTools(controller, () => devMode()),
      isExtensionActive: (id) => id === "dev.dangovr.dangofbt.slimenrf" && slimenrfActive(),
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

    const disposeOfficial = registerOfficialPluginId(SLIMENRF_DEVTOOLS_PLUGIN_ID);
    let disposeDesktop: (() => void) | null = null;
    try {
      disposeDesktop = activateSlimeNrfDevTools(pluginHost);
      const registered = devicesWorkspacePluginTabs().find((tab) => tab.id === `${SLIMENRF_DEVTOOLS_PLUGIN_ID}.tab`);
      expect(registered).toBeDefined();
      expect(registered!.visible?.()).toBe(true);

      // Render once while active so the plugin lazily acquires the DevTools controller.
      expect(registered!.render()).not.toBeNull();

      await controller.queryHidLog({
        receiverSerial: null,
        trackerSlot: null,
        category: null,
        direction: null,
        afterSeq: 0,
        limit: 16,
      });
      await controller.startHidLogRecording("/logs/reactive.hidlog");
      await controller.startRawCapture({ transport: "hid", serial: "RX-A" }, { single: 0 }, "/logs/reactive.slimecap");
      expect(controller.hidLog()?.recording).toBe(true);
      expect(controller.rawCaptureStartedAtMs()).not.toBeNull();
      expect(controller.rawCaptureEndedAtMs()).toBeNull();

      slimenrfActive.set(false);
      await Promise.all([stopHidSettled, stopRawSettled]);
      await new Promise((resolve) => setTimeout(resolve, 0));

      expect(registered!.visible?.()).toBe(false);
      expect(stopHidCalls).toBe(1);
      expect(stopRawCalls).toBe(1);
      expect(controller.hidLog()?.recording).toBe(false);
      expect(controller.rawCaptureStartedAtMs()).toBeNull();
      expect(registered!.render()).toBeNull();

      slimenrfActive.set(true);
      expect(registered!.visible?.()).toBe(true);
    } finally {
      disposeDesktop?.();
      disposeOfficial();
      unregisterPluginByOwner(SLIMENRF_DEVTOOLS_PLUGIN_ID);
      testStore.store.dispose();
    }
  });

  test("disposing slimenrf-devtools while dev.dangovr.dangofbt.slimenrf remains active does not stop active captures", async () => {
    const devMode = signal(true);
    const slimenrfActive = signal(true);
    const baseBridge = fixtureBridge();
    let stopHidCalls = 0;
    let stopRawCalls = 0;
    const controller = createDevToolsController({
      ...baseBridge,
      stopHidLogRecording: () => {
        stopHidCalls += 1;
        return baseBridge.stopHidLogRecording();
      },
      stopRawCapture: () => {
        stopRawCalls += 1;
        return baseBridge.stopRawCapture();
      },
    });
    const testStore = createTestStore();
    const engineStore: EngineStore = {
      ...testStore.store,
      t: translate,
      devTools: controller,
    };
    const caps = getPlatformCapabilities("linux", "desktop");
    const pluginHost: DangoFbtPluginApi = {
      apiVersion: PLUGIN_HOST_API_VERSION,
      platform: createPluginHostPlatform(caps),
      store: createPluginHostStore(engineStore),
      ui: createPluginUiHost(),
      i18n: createPluginHostI18n(engineStore),
      devices: createPluginHostDevices(engineStore),
      devtools: createPluginHostDevTools(controller, () => devMode()),
      isExtensionActive: (id) => id === "dev.dangovr.dangofbt.slimenrf" && slimenrfActive(),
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

    const disposeOfficial = registerOfficialPluginId(SLIMENRF_DEVTOOLS_PLUGIN_ID);
    try {
      const disposeDesktop = activateSlimeNrfDevTools(pluginHost);
      const registered = devicesWorkspacePluginTabs().find((tab) => tab.id === `${SLIMENRF_DEVTOOLS_PLUGIN_ID}.tab`);
      expect(registered).toBeDefined();
      expect(registered!.render()).not.toBeNull();

      await controller.queryHidLog({
        receiverSerial: null,
        trackerSlot: null,
        category: null,
        direction: null,
        afterSeq: 0,
        limit: 16,
      });
      await controller.startHidLogRecording("/logs/hotreload.hidlog");
      await controller.startRawCapture({ transport: "hid", serial: "RX-A" }, { single: 0 }, "/logs/hotreload.slimecap");
      expect(controller.hidLog()?.recording).toBe(true);
      expect(controller.rawCaptureStartedAtMs()).not.toBeNull();

      // Dispose slimenrf-devtools (e.g. hot-reload) while dev.dangovr.dangofbt.slimenrf stays active.
      disposeDesktop();
      await new Promise((resolve) => setTimeout(resolve, 0));

      expect(stopHidCalls).toBe(0);
      expect(stopRawCalls).toBe(0);
      expect(controller.hidLog()?.recording).toBe(true);
      expect(controller.rawCaptureStartedAtMs()).not.toBeNull();

      // Subsequent deactivation of dev.dangovr.dangofbt.slimenrf must not fire the disposed watcher either.
      slimenrfActive.set(false);
      await new Promise((resolve) => setTimeout(resolve, 0));

      expect(stopHidCalls).toBe(0);
      expect(stopRawCalls).toBe(0);
    } finally {
      disposeOfficial();
      unregisterPluginByOwner(SLIMENRF_DEVTOOLS_PLUGIN_ID);
      testStore.store.dispose();
    }
  });

  test("disabling Manager mid-start awaits deferred HID and raw capture starts and stops each exactly once after settle", async () => {
    const devMode = signal(true);
    const slimenrfActive = signal(true);
    const baseBridge = fixtureBridge();
    let resolveHidStart!: () => void;
    let resolveRawStart!: (preview: RawCapturePreview) => void;
    let rejectSecondHidStart!: (error: Error) => void;
    let hidStartCalls = 0;
    let stopHidCalls = 0;
    let stopRawCalls = 0;
    let stopHidDone!: () => void;
    let stopRawDone!: () => void;
    const stopHidPromise = new Promise<void>((resolve) => { stopHidDone = resolve; });
    const stopRawPromise = new Promise<void>((resolve) => { stopRawDone = resolve; });
    const preview: RawCapturePreview = { sampleCount: 10, tracks: [], warnings: [], error: null };

    const controller = createDevToolsController({
      ...baseBridge,
      startHidLogRecording: () => {
        hidStartCalls += 1;
        if (hidStartCalls === 1) {
          return new Promise<void>((resolve) => { resolveHidStart = resolve; });
        }
        return new Promise<void>((_resolve, reject) => { rejectSecondHidStart = reject; });
      },
      stopHidLogRecording: async () => {
        stopHidCalls += 1;
        const result = await baseBridge.stopHidLogRecording();
        stopHidDone();
        return result;
      },
      startRawCapture: () => new Promise<RawCapturePreview>((resolve) => { resolveRawStart = resolve; }),
      stopRawCapture: async () => {
        stopRawCalls += 1;
        const result = await baseBridge.stopRawCapture();
        stopRawDone();
        return result;
      },
    });
    const testStore = createTestStore();
    const engineStore: EngineStore = { ...testStore.store, t: translate, devTools: controller };
    const caps = getPlatformCapabilities("linux", "desktop");
    const pluginHost: DangoFbtPluginApi = {
      apiVersion: PLUGIN_HOST_API_VERSION,
      platform: createPluginHostPlatform(caps),
      store: createPluginHostStore(engineStore),
      ui: createPluginUiHost(),
      i18n: createPluginHostI18n(engineStore),
      devices: createPluginHostDevices(engineStore),
      devtools: createPluginHostDevTools(controller, () => devMode()),
      isExtensionActive: (id) => id === SLIMENRF_EXTENSION_ID && slimenrfActive(),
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

    const disposeOfficial = registerOfficialPluginId(SLIMENRF_DEVTOOLS_PLUGIN_ID);
    let disposeDesktop: (() => void) | null = null;
    try {
      clearDevToolsCaptureShutdownError();
      disposeDesktop = activateSlimeNrfDevTools(pluginHost);
      const registered = devicesWorkspacePluginTabs().find((tab) => tab.id === `${SLIMENRF_DEVTOOLS_PLUGIN_ID}.tab`);
      expect(registered!.render()).not.toBeNull();

      // Start both HID recording and raw capture with unresolved start promises.
      const pendingHid = controller.startHidLogRecording("/logs/deferred.hidlog");
      const pendingRaw = controller.startRawCapture({ transport: "hid", serial: "RX-A" }, { single: 0 }, "/logs/deferred.slimecap");
      expect(controller.hidRecordingPending?.()).toBe(true);
      expect(controller.capturePending()).toBe(true);

      // Disable Manager while both starts are still in flight -> must NOT call native stop prematurely.
      slimenrfActive.set(false);
      await new Promise((resolve) => setTimeout(resolve, 0));
      expect(stopHidCalls).toBe(0);
      expect(stopRawCalls).toBe(0);

      // Resolve both starts -> deduplicated teardown stops each exactly once!
      resolveHidStart();
      resolveRawStart(preview);
      await Promise.all([pendingHid, pendingRaw, stopHidPromise, stopRawPromise]);
      await new Promise((resolve) => setTimeout(resolve, 0));

      expect(stopHidCalls).toBe(1);
      expect(stopRawCalls).toBe(1);
      expect(controller.hidRecordingActive?.()).toBe(false);
      expect(controller.rawCapture()).toBeNull();
      expect(devToolsCaptureShutdownError()).toBeNull();

      // If a deferred start rejects while Manager becomes inactive, no stop is invoked and no shutdown error is surfaced.
      slimenrfActive.set(true);
      const failingStart = controller.startHidLogRecording("/logs/fail.hidlog");
      slimenrfActive.set(false);
      rejectSecondHidStart(new Error("cannot open file"));
      await expect(failingStart).rejects.toThrow("cannot open file");
      await new Promise((resolve) => setTimeout(resolve, 0));
      expect(stopHidCalls).toBe(1);
      expect(devToolsCaptureShutdownError()).toBeNull();
    } finally {
      disposeDesktop?.();
      clearDevToolsCaptureShutdownError();
      disposeOfficial();
      unregisterPluginByOwner(SLIMENRF_DEVTOOLS_PLUGIN_ID);
      testStore.store.dispose();
    }
  });

  test("hot-reloaded slimenrf-devtools generation B stops active captures when Manager deactivates even without rendering B", async () => {
    const devMode = signal(true);
    const slimenrfActive = signal(true);
    const baseBridge = fixtureBridge();
    let stopHidCalls = 0;
    let stopRawCalls = 0;
    let stopHidDone!: () => void;
    let stopRawDone!: () => void;
    const stopHidPromise = new Promise<void>((resolve) => { stopHidDone = resolve; });
    const stopRawPromise = new Promise<void>((resolve) => { stopRawDone = resolve; });

    const controller = createDevToolsController({
      ...baseBridge,
      stopHidLogRecording: async () => {
        stopHidCalls += 1;
        const result = await baseBridge.stopHidLogRecording();
        stopHidDone();
        return result;
      },
      stopRawCapture: async () => {
        stopRawCalls += 1;
        const result = await baseBridge.stopRawCapture();
        stopRawDone();
        return result;
      },
    });
    const testStore = createTestStore();
    const engineStore: EngineStore = { ...testStore.store, t: translate, devTools: controller };
    const caps = getPlatformCapabilities("linux", "desktop");
    const pluginHost: DangoFbtPluginApi = {
      apiVersion: PLUGIN_HOST_API_VERSION,
      platform: createPluginHostPlatform(caps),
      store: createPluginHostStore(engineStore),
      ui: createPluginUiHost(),
      i18n: createPluginHostI18n(engineStore),
      devices: createPluginHostDevices(engineStore),
      devtools: createPluginHostDevTools(controller, () => devMode()),
      isExtensionActive: (id) => id === SLIMENRF_EXTENSION_ID && slimenrfActive(),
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

    const disposeOfficial = registerOfficialPluginId(SLIMENRF_DEVTOOLS_PLUGIN_ID);
    let disposeB: (() => void) | null = null;
    try {
      // Generation A activates, renders, and starts both captures.
      const disposeA = activateSlimeNrfDevTools(pluginHost);
      const tabA = devicesWorkspacePluginTabs().find((tab) => tab.id === `${SLIMENRF_DEVTOOLS_PLUGIN_ID}.tab`);
      expect(tabA!.render()).not.toBeNull();
      await controller.startHidLogRecording("/logs/gen-a.hidlog");
      await controller.startRawCapture({ transport: "hid", serial: "RX-A" }, { single: 0 }, "/logs/gen-a.slimecap");

      // Hot-reload: dispose Generation A and activate Generation B WITHOUT rendering B's tab!
      disposeA();
      disposeB = activateSlimeNrfDevTools(pluginHost);
      expect(stopHidCalls).toBe(0);
      expect(stopRawCalls).toBe(0);

      // Disabling Manager must STILL stop both captures cleanly!
      slimenrfActive.set(false);
      await Promise.all([stopHidPromise, stopRawPromise]);
      await new Promise((resolve) => setTimeout(resolve, 0));

      expect(stopHidCalls).toBe(1);
      expect(stopRawCalls).toBe(1);
      expect(controller.hidRecordingActive?.()).toBe(false);
      expect(controller.rawCapture()).toBeNull();
    } finally {
      disposeB?.();
      disposeOfficial();
      unregisterPluginByOwner(SLIMENRF_DEVTOOLS_PLUGIN_ID);
      testStore.store.dispose();
    }
  });

  test("transient Extensions.list() error keeps captures running while failed Manager uninstall hides tab and stops captures", async () => {
    const devMode = signal(true);
    const baseBridge = fixtureBridge();
    let stopHidCalls = 0;
    let stopRawCalls = 0;
    let stopHidDone!: () => void;
    let stopRawDone!: () => void;
    const stopHidPromise = new Promise<void>((resolve) => { stopHidDone = resolve; });
    const stopRawPromise = new Promise<void>((resolve) => { stopRawDone = resolve; });

    const controller = createDevToolsController({
      ...baseBridge,
      stopHidLogRecording: async () => {
        stopHidCalls += 1;
        const result = await baseBridge.stopHidLogRecording();
        stopHidDone();
        return result;
      },
      stopRawCapture: async () => {
        stopRawCalls += 1;
        const result = await baseBridge.stopRawCapture();
        stopRawDone();
        return result;
      },
    });
    const testStore = createTestStore();
    const engineStore: EngineStore = { ...testStore.store, t: translate, devTools: controller };
    let listShouldThrow = false;
    const disposeDevToolsRef: { current: (() => void) | null } = { current: null };
    const loaded: import("nsh/extensions").ExtensionInfo[] = [
      { id: SLIMENRF_EXTENSION_ID, version: "1.0.0", build: 1, api: "2.0", state: "running" },
      { id: SLIMENRF_DEVTOOLS_EXTENSION_ID, version: "1.0.0", build: 1, api: "2.0", state: "running" },
    ];
    const runtime: HostExtensionsRuntime = {
      list: () => {
        if (listShouldThrow) throw new Error("transient IPC timeout");
        return [...loaded];
      },
      activate: async (rawApi) => {
        disposeDevToolsRef.current = activateSlimeNrfDevTools(rawApi as DangoFbtPluginApi);
        return [
          { id: SLIMENRF_EXTENSION_ID, ok: true },
          { id: SLIMENRF_DEVTOOLS_EXTENSION_ID, ok: true },
        ];
      },
      install: async () => ({ id: SLIMENRF_EXTENSION_ID, ok: true }),
      uninstall: async () => {
        // Simulates locked extension directory: uninstall throws while runtime still lists running.
        throw new Error("EBUSY: extension directory locked");
      },
    };

    try {
      setExtensionsRuntimeForTest(runtime);
      await activateHostExtensions(engineStore, { developerMode: () => devMode() });
      const registered = devicesWorkspacePluginTabs().find((tab) => tab.id === `${SLIMENRF_DEVTOOLS_PLUGIN_ID}.tab`);
      expect(registered).toBeDefined();
      expect(registered!.visible?.()).toBe(true);
      expect(registered!.render()).not.toBeNull();

      await controller.startHidLogRecording("/logs/host.hidlog");
      await controller.startRawCapture({ transport: "hid", serial: "RX-A" }, { single: 0 }, "/logs/host.slimecap");

      // Transient Extensions.list() throw preserves last snapshot, records extensionListError, and does NOT stop captures.
      listShouldThrow = true;
      refreshLoadedNshExtensions();
      await new Promise((resolve) => setTimeout(resolve, 0));
      expect(extensionListError()).toContain("transient IPC timeout");
      expect(isExtensionActive(SLIMENRF_EXTENSION_ID)).toBe(true);
      expect(registered!.visible?.()).toBe(true);
      expect(stopHidCalls).toBe(0);
      expect(stopRawCalls).toBe(0);

      // Next successful list clears the error cleanly.
      listShouldThrow = false;
      refreshLoadedNshExtensions();
      expect(extensionListError()).toBeNull();

      // Failed uninstall leaves Manager listed as "running" in Extensions.list(), yet marks activation ok: false ->
      // isExtensionActive becomes false, DevTools tab hides, and both active captures stop!
      await expect(uninstallHostExtension(SLIMENRF_EXTENSION_ID)).rejects.toThrow("EBUSY");
      await Promise.all([stopHidPromise, stopRawPromise]);
      await new Promise((resolve) => setTimeout(resolve, 0));

      expect(isExtensionActive(SLIMENRF_EXTENSION_ID)).toBe(false);
      expect(registered!.visible?.()).toBe(false);
      expect(stopHidCalls).toBe(1);
      expect(stopRawCalls).toBe(1);
    } finally {
      disposeDevToolsRef.current?.();
      releaseHostExtensionsForStore(engineStore);
      setExtensionsRuntimeForTest(null);
      unregisterPluginByOwner(SLIMENRF_DEVTOOLS_PLUGIN_ID);
      testStore.store.dispose();
    }
  });

  test("native stop rejection during dependency shutdown surfaces visible shutdown error instead of swallowing it", async () => {
    const devMode = signal(true);
    const slimenrfActive = signal(true);
    const baseBridge = fixtureBridge();
    let stopAttempted = 0;
    const controller = createDevToolsController({
      ...baseBridge,
      stopHidLogRecording: async () => {
        stopAttempted += 1;
        throw new Error("HID disk full during shutdown");
      },
      stopRawCapture: async () => {
        stopAttempted += 1;
        throw new Error("Raw receiver stop rejected");
      },
    });
    const testStore = createTestStore();
    const engineStore: EngineStore = { ...testStore.store, t: translate, devTools: controller };
    const caps = getPlatformCapabilities("linux", "desktop");
    const pluginHost: DangoFbtPluginApi = {
      apiVersion: PLUGIN_HOST_API_VERSION,
      platform: createPluginHostPlatform(caps),
      store: createPluginHostStore(engineStore),
      ui: createPluginUiHost(),
      i18n: createPluginHostI18n(engineStore),
      devices: createPluginHostDevices(engineStore),
      devtools: createPluginHostDevTools(controller, () => devMode()),
      isExtensionActive: (id) => id === SLIMENRF_EXTENSION_ID && slimenrfActive(),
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

    const disposeOfficial = registerOfficialPluginId(SLIMENRF_DEVTOOLS_PLUGIN_ID);
    let disposeDesktop: (() => void) | null = null;
    try {
      clearDevToolsCaptureShutdownError();
      disposeDesktop = activateSlimeNrfDevTools(pluginHost);
      const registered = devicesWorkspacePluginTabs().find((tab) => tab.id === `${SLIMENRF_DEVTOOLS_PLUGIN_ID}.tab`);
      expect(registered!.render()).not.toBeNull();

      await controller.startHidLogRecording("/logs/reject.hidlog");
      await controller.startRawCapture({ transport: "hid", serial: "RX-A" }, { single: 0 }, "/logs/reject.slimecap");

      slimenrfActive.set(false);
      await new Promise((resolve) => setTimeout(resolve, 20));

      expect(stopAttempted).toBe(2);
      expect(devToolsCaptureShutdownError()).toContain("HID disk full during shutdown");
      expect(devToolsCaptureShutdownError()).toContain("Raw receiver stop rejected");
      expect(controller.error()).toContain("HID disk full during shutdown");

      clearDevToolsCaptureShutdownError();
      expect(devToolsCaptureShutdownError()).toBeNull();
    } finally {
      disposeDesktop?.();
      clearDevToolsCaptureShutdownError();
      disposeOfficial();
      unregisterPluginByOwner(SLIMENRF_DEVTOOLS_PLUGIN_ID);
      testStore.store.dispose();
    }
  });

  test("hot-reloading DevTools preserves unapplied VQF draft, emptyParam, original initial settings, and active raw capture elapsed time", async () => {
    const app = await launch();

    // 1. Start a raw capture and advance time, then hot-reload DevTools over the same host controller.
    await app.press("id:dev-tab-capture");
    await app.press("id:dev-raw-start");
    expect(app.texts("id:dev-raw-elapsed")).toEqual(["00:00"]);
    await app.press("id:dev-tab-vqf");
    await app.clock!.fastForward(61000);
    await app.host.send("hotReload");
    await app.press("id:dev-tab-capture");
    expect(app.texts("id:dev-raw-elapsed")).toEqual(["01:01"]);
    await app.clock!.runFor(1100);
    expect(app.texts("id:dev-raw-elapsed")).toEqual(["01:02"]);
    await app.press("id:dev-raw-stop");
    expect(app.shows("id:dev-raw-elapsed")).toBe(false);

    // 2. Load a VQF recording (baseline: mode9d=false, tauAcc=1.011, accel=true), apply modified settings.
    await app.press("id:dev-tab-vqf");
    await app.press("id:dev-vqf-load");
    await app.waitFor("id:dev-vqf-auto");
    await app.press("text:Filter time constants");
    await input(app, "dev-vqf-tauAcc", "2.75");
    await app.press("id:dev-vqf-mode9d");
    await app.press("id:dev-vqf-apply");
    await app.waitFor("id:dev-vqf-auto");
    expect(app.shows("text:Unapplied changes")).toBe(false);

    // 3. Make unapplied draft edits (toggle accel off + clear tauAcc to empty -> vqfEmptyParam="tauAcc").
    await app.press("id:dev-vqf-accel");
    await app.clear("id:dev-vqf-tauAcc");
    expect(app.shows("text:Unapplied changes")).toBe(true);
    expect(app.accessibility("id:dev-vqf-accel")?.checked).toBe("false");
    expect(app.value("id:dev-vqf-tauAcc")).toBe("");

    // 4. Hot-reload DevTools (fresh workspaceState + fresh PluginDevToolsController wrapper).
    await app.host.send("hotReload");
    await app.press("id:dev-tab-vqf");
    await app.waitFor("id:dev-vqf-auto");

    // Unapplied draft + emptyParam survive hot-reload.
    expect(app.shows("text:Unapplied changes")).toBe(true);
    expect(app.enabled("id:dev-vqf-apply")).toBe(true);
    expect(app.enabled("id:dev-vqf-import")).toBe(false);
    expect(app.accessibility("id:dev-vqf-accel")?.checked).toBe("false");
    await app.press("text:Filter time constants");
    expect(app.value("id:dev-vqf-tauAcc")).toBe("");

    // Restore initial settings restores the ORIGINAL recording baseline (NOT the modified applied preset).
    await app.press("id:dev-vqf-reset");
    expect(calls(app, "settings").at(-1)![0]).toMatchObject({
      mode9d: false,
      accel: true,
      preset: { params: { tauAcc: 1.011 } },
    });
  });

  test("failed VQF recording loads (rejected or async poll error) preserve prior vqfInitialSettings and unapplied vqfDraft", async () => {
    const app = await launch();
    await app.press("id:dev-tab-vqf");
    await app.press("id:dev-vqf-load");
    await app.waitFor("id:dev-vqf-auto");

    // Apply modified settings so applied settings differ from the original recording baseline (tauAcc=1.011, mode9d=false).
    await app.press("text:Filter time constants");
    await input(app, "dev-vqf-tauAcc", "2.75");
    await app.press("id:dev-vqf-mode9d");
    await app.press("id:dev-vqf-apply");
    await app.waitFor("id:dev-vqf-auto");

    // Create an unapplied draft (accel=false).
    await app.press("id:dev-vqf-accel");
    expect(app.shows("text:Unapplied changes")).toBe(true);
    expect(app.accessibility("id:dev-vqf-accel")?.checked).toBe("false");

    // 1. Failing load that rejects immediately: prior draft + initial baseline must stay intact.
    await app.host.send("nextLoadMode", "reject");
    app.onDialog(() => "Discard & Load");
    await app.press("id:dev-vqf-load");
    await app.waitFor("text:Corrupt recording header");
    expect(app.shows("text:Unapplied changes")).toBe(true);
    expect(app.accessibility("id:dev-vqf-accel")?.checked).toBe("false");

    // 2. Failing load that returns loading: true and then settles with snapshot.error:
    // prior draft + original baseline must STILL remain intact.
    await app.host.send("nextLoadMode", "poll-error");
    app.onDialog(() => "Discard & Load");
    await app.press("id:dev-vqf-load");
    await app.clock!.runFor(300);
    await app.waitFor("text:Corrupt recording payload");
    expect(app.shows("text:Unapplied changes")).toBe(true);
    expect(app.accessibility("id:dev-vqf-accel")?.checked).toBe("false");

    // Resetting still restores the ORIGINAL recording baseline (tauAcc=1.011, mode9d=false, accel=true)!
    await app.press("id:dev-vqf-reset");
    expect(calls(app, "settings").at(-1)![0]).toMatchObject({
      mode9d: false,
      accel: true,
      preset: { params: { tauAcc: 1.011 } },
    });
  });

  test("remounting VqfReplayPanel while a recording load is in flight keeps editing controls locked and preserves newer draft revisions", async () => {
    const app = await launch();
    await app.press("id:dev-tab-vqf");
    await app.press("id:dev-vqf-load");
    await app.waitFor("id:dev-vqf-auto");

    // Start a second recording load that suspends while in flight.
    await app.host.send("nextLoadMode", "hold");
    await app.press("id:dev-vqf-load");
    await app.waitUntil(() => calls(app, "load").length === 2);

    // Remount VqfReplayPanel via hotReload while loadVqfRecording is still pending:
    // vqfLoadPending() stays true across remounts so editing controls remain locked!
    await app.host.send("hotReload");
    await app.press("id:dev-tab-vqf");
    expect(app.enabled("id:dev-vqf-mode9d")).toBe(false);
    expect(app.enabled("id:dev-vqf-accel")).toBe(false);
    expect(app.enabled("id:dev-vqf-gyroMode")).toBe(false);
    expect(app.enabled("id:dev-vqf-load")).toBe(false);
    expect(app.enabled("id:dev-vqf-reset")).toBe(false);

    // Once the load finishes and settles, controls unlock again.
    await app.host.send("finishLoad");
    await app.clock!.runFor(300);
    await app.waitFor("id:dev-vqf-auto");
    expect(app.enabled("id:dev-vqf-mode9d")).toBe(true);
    expect(app.enabled("id:dev-vqf-load")).toBe(true);

    // Unit-level revision guard: if vqfDraft is mutated while a load is in flight,
    // settlement must NOT silently erase the newer draft revision.
    let resolveLoad!: (snap: VqfReplaySnapshot) => void;
    const baseSnapshot: VqfReplaySnapshot = {
      generation: 1, loading: false, computing: false, progressPermille: 1000, error: null, activeTrack: 0,
      frames: 50, segments: 1, durationS: 0.5, profile: "Firmware", warnings: [], autoAbError: null,
      effectiveGyroMode: "thermal", effectiveAccel: true, effectiveMag: true, has9d: true, exporting: false, exportError: null,
      tracks: [{ receiver: "RX-A", slot: 0, rfAddress: "RF-0", samples: 50, rawRateHz: 100, accelRateHz: 100, magRateHz: 50 }],
      settings: {
        accel: true, mag: true, gyroMode: "thermal", useMag: true, mode9d: false,
        rawRateHz: null, gyroRateHz: null, accelRateHz: null, magRateHz: null,
        preset: {
          name: "Baseline",
          params: {
            tauAcc: 1.011, tauMag: 9, biasClip: 5, biasSigmaInit: 1.55, biasForgettingTime: 325, biasSigmaMotion: 0.1053,
            biasSigmaRest: 0.0108, biasVerticalForgettingFactor: 0.0001, motionBiasEstEnabled: true, restBiasEstEnabled: true,
            restMinT: 0.25, restFilterTau: 2.6, restThGyr: 0.4, restThAcc: 0.1, magDistRejectionEnabled: true,
            magCurrentTau: 0.2, magRefTau: 10, magNormTh: 0.1, magDipTh: 5, magNewTime: 15, magNewFirstTime: 5,
            magNewMinGyr: 10, magMinUndisturbedTime: 0.5, magMaxRejectionTime: 60, magRejectionFactor: 1000,
          },
        },
      },
    };
    const ctrl = createDevToolsController({
      ...fixtureBridge(),
      loadVqfRecording: () => new Promise<VqfReplaySnapshot>((resolve) => { resolveLoad = resolve; }),
      pollVqfReplay: async () => ({ ...baseSnapshot, generation: 2 }),
    });
    const loadPromise = ctrl.loadVqfRecording("/logs/next.slimecap");
    expect(ctrl.vqfLoadPending()).toBe(true);
    resolveLoad({ ...baseSnapshot, generation: 2, loading: true, frames: 0, tracks: [] });
    await loadPromise;
    expect(ctrl.vqfLoadPending()).toBe(true);
    // Simulate a newer edit made while load was in flight.
    const newerDraft = { ...baseSnapshot.settings, mode9d: true };
    ctrl.setVqfDraft(newerDraft);
    await ctrl.pollVqfReplay();
    expect(ctrl.vqfLoadPending()).toBe(false);
    expect(ctrl.vqfDraft()).toEqual(newerDraft);
  });

  test("terminal raw capture error latches rawCaptureEndedAtMs so remounting does not jump elapsed time forward", async () => {
    const app = await launch();
    await app.press("id:dev-tab-capture");
    await app.press("id:dev-raw-start");
    expect(app.texts("id:dev-raw-elapsed")).toEqual(["00:00"]);

    // Advance 12 seconds of healthy capture, then report a terminal preview.error on poll.
    await app.clock!.fastForward(12000);
    await app.host.send("capturePollError", "USB receiver disconnected");
    await app.clock!.runFor(300);
    await app.waitFor("text:USB receiver disconnected");
    expect(app.texts("id:dev-raw-elapsed")).toEqual(["00:12"]);

    // Advance clock by 60 seconds and remount RawCapturePanel via hotReload:
    // elapsed time must stay frozen at 00:12 (NOT jump forward to 01:12!).
    await app.clock!.fastForward(60000);
    await app.host.send("hotReload");
    await app.press("id:dev-tab-capture");
    await app.waitFor("text:USB receiver disconnected");
    expect(app.texts("id:dev-raw-elapsed")).toEqual(["00:12"]);

    // Stopping clears rawCaptureEndedAtMs and a subsequent capture restarts cleanly at 00:00.
    await app.host.send("capturePollError", null);
    await app.press("id:dev-raw-stop");
    await app.press("id:dev-raw-start");
    expect(app.texts("id:dev-raw-elapsed")).toEqual(["00:00"]);
  });
}
