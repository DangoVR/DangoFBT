import { expect, open, test } from "nsh/test";
import { Text } from "nsh";
import type { ExtensionActivation, ExtensionInfo } from "nsh/extensions";
import {
  PLUGIN_HOST_API_VERSION,
  activateHostExtensions,
  createPluginHostStore,
  donglePluginPanels,
  getPluginActivationScope,
  installHostExtension,
  installedExtensions,
  navPluginPages,
  nshExtensionActivations,
  registerDonglePanel,
  registerNavPage,
  registerPluginCleanup,
  registerSettingsPanel,
  registerTrackerPanel,
  setExtensionsRuntimeForTest,
  settingsPluginPanels,
  trackerPluginPanels,
  uninstallHostExtension,
  unregisterPluginByOwner,
  unregisterPluginPanel,
  type DangoFbtPluginApi,
  type HostExtensionsRuntime,
} from "./plugins";
import { createEngineStore, parseDongleRoute, parsePluginRoute, parseRoute, type OverviewDelta, type TrackerSummary } from "../store";
import { mockStore } from "../test/fixtures/engineStore";
import { isIconName } from "../ui";
import type {
  DangoFbtPluginActivate as SdkPluginActivate,
  DangoFbtPluginApi as SdkPluginApi,
} from "../../sdk/dango-plugin-api";
import type {
  DangoFbtPluginActivate as TemplatePluginActivate,
  DangoFbtPluginApi as TemplatePluginApi,
} from "../../examples/plugin-template/host";

// Compile-time drift guards: the host API implemented by src/lib/plugins.ts
// must stay assignable to both the SDK declaration and the template copy,
// and `DangoFbtPluginActivate` must accept sync/async void and disposer returns.
const _assertSdkMatchesHost = (api: DangoFbtPluginApi): SdkPluginApi => api;
const _assertTemplateMatchesHost = (api: DangoFbtPluginApi): TemplatePluginApi => api;
const _assertSyncVoid: SdkPluginActivate = () => {};
const _assertSyncDisposer: SdkPluginActivate = () => () => {};
const _assertAsyncVoid: SdkPluginActivate = async () => {};
const _assertAsyncDisposer: SdkPluginActivate = async () => () => {};
const _assertTemplateSyncDisposer: TemplatePluginActivate = () => () => {};
const _assertTemplateAsyncDisposer: TemplatePluginActivate = async () => () => {};
void _assertSdkMatchesHost;
void _assertTemplateMatchesHost;
void _assertSyncVoid;
void _assertSyncDisposer;
void _assertAsyncVoid;
void _assertAsyncDisposer;
void _assertTemplateSyncDisposer;
void _assertTemplateAsyncDisposer;

test("plugin host API version is 1.1", () => {
  expect(PLUGIN_HOST_API_VERSION).toBe("1.2");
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

test("PluginActivationScope tracks slots and cleanup callbacks and disposes everything even if one cleanup throws", () => {
  const pluginId = "test.scope.owner";
  const render = () => <Text>scoped</Text>;
  const cleanupEvents: string[] = [];

  registerDonglePanel({ id: `${pluginId}.dongle`, pluginId, title: "D", render });
  registerTrackerPanel({ id: `${pluginId}.tracker`, pluginId, title: "T", render });
  registerSettingsPanel({ id: `${pluginId}.settings`, pluginId, title: "S", render });
  registerNavPage({ id: `${pluginId}.nav`, pluginId, title: "N", render });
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
  expect(scope!.cleanupCount).toBe(2);

  scope!.dispose();
  expect(cleanupEvents).toEqual(["throwing", "second"]);
  expect(getPluginActivationScope(pluginId)).toBeNull();
  expect(donglePluginPanels().some((p) => p.pluginId === pluginId)).toBe(false);
  expect(trackerPluginPanels().some((p) => p.pluginId === pluginId)).toBe(false);
  expect(settingsPluginPanels().some((p) => p.pluginId === pluginId)).toBe(false);
  expect(navPluginPages().some((p) => p.pluginId === pluginId)).toBe(false);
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
        };
        activateV1(hostApi);
        modules.set(id, activateV1);
        disposers.set(id, null);
        installed.set(id, { id, version: "1.0.0", build: 1, api: "1.2", state: "trial" });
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
            return () => {
              events.push("v2-dispose-1");
              dNav();
              dDongle();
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
        installed.set(id, { id, version: "2.0.0", build: 2, api: "1.2", state: "running" });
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
        registerPluginCleanup(id, () => events.push("orphan-scope-cleanup"));
        disposers.set(id, null);
        installed.set(id, { id, version: "1.0.0", build: 1, api: "1.2", state: "running" });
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

    // Hot upgrade from leaky v1 -> v2 prunes stale v1 panels even though v1 had no disposer!
    const r2 = await installHostExtension(new Uint8Array([2]));
    expect(r2).toEqual({ id: "dev.hot.leaky", ok: true });
    expect(navPluginPages().some((p) => p.id === "dev.hot.leaky.nav-v1")).toBe(false);
    expect(settingsPluginPanels().some((p) => p.id === "dev.hot.leaky.settings-v1")).toBe(false);
    expect(navPluginPages().some((p) => p.id === "dev.hot.leaky.nav-v2")).toBe(true);
    expect(donglePluginPanels().some((p) => p.id === "dev.hot.leaky.dongle-v2")).toBe(true);

    // Failed hot upgrade v2 -> v3:
    // - strips v3's partial `nav-v3-partial` AND v3's same-ID `dongle-v2` registration,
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

    // Hot uninstall of an extension with NO disposer still tears down orphan nav pages, panels, and cleanups!
    await installHostExtension(new Uint8Array([5]));
    expect(navPluginPages().some((p) => p.id === "dev.hot.orphan.page")).toBe(true);
    await uninstallHostExtension("dev.hot.orphan");
    expect(events).toContain("orphan-scope-cleanup");
    expect(navPluginPages().some((p) => p.pluginId === "dev.hot.orphan")).toBe(false);
    expect(trackerPluginPanels().some((p) => p.pluginId === "dev.hot.orphan")).toBe(false);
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
    { id, version: "1.0.0", build: 1, api: "1.2", state: "running" },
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
    [id, { id, version: "1.0.0", build: 1, api: "1.2", state: "running" }],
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
    [id, { id, version: "1.0.0", build: 1, api: "1.2", state: "running" }],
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
