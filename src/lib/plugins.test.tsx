import { expect, open, test } from "nsh/test";
import { Text } from "nsh";
import {
  PLUGIN_HOST_API_VERSION,
  activateHostExtensions,
  createPluginHostStore,
  donglePluginPanels,
  navPluginPages,
  registerDonglePanel,
  registerNavPage,
  registerSettingsPanel,
  registerTrackerPanel,
  settingsPluginPanels,
  trackerPluginPanels,
  unregisterPluginByOwner,
  unregisterPluginPanel,
  type DangoFbtPluginApi,
} from "./plugins";
import { createEngineStore, parseDongleRoute, parsePluginRoute, parseRoute, type OverviewDelta, type TrackerSummary } from "../store";
import { isIconName } from "../ui";
import type { DangoFbtPluginApi as SdkPluginApi } from "../../sdk/dango-plugin-api";
import type { DangoFbtPluginApi as TemplatePluginApi } from "../../examples/plugin-template/host";

// Compile-time drift guards: the host API implemented by src/lib/plugins.ts
// must stay assignable to both the SDK declaration and the template copy.
const _assertSdkMatchesHost = (api: DangoFbtPluginApi): SdkPluginApi => api;
const _assertTemplateMatchesHost = (api: DangoFbtPluginApi): TemplatePluginApi => api;
void _assertSdkMatchesHost;
void _assertTemplateMatchesHost;

test("plugin host API version is 1.1", () => {
  expect(PLUGIN_HOST_API_VERSION).toBe("1.1");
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
  expect(navPluginPages().some((p) => p.id === idA && p.pluginId === "test.sdk" && p.title === "A3")).toBe(true);
  expect(settingsPluginPanels().some((p) => p.id === idA)).toBe(false);

  unregisterPluginPanel(idC);
  disposeA2();
  disposeReusedNew();
  disposeB();
  expect(navPluginPages().filter((p) => p.pluginId === "test.sdk")).toEqual([]);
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

  unregisterPluginByOwner("dev.bad");

  expect(navPluginPages().some((p) => p.pluginId === "dev.bad")).toBe(false);
  expect(donglePluginPanels().some((p) => p.pluginId === "dev.bad")).toBe(false);
  expect(trackerPluginPanels().some((p) => p.pluginId === "dev.bad")).toBe(false);
  expect(settingsPluginPanels().some((p) => p.pluginId === "dev.bad")).toBe(false);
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
