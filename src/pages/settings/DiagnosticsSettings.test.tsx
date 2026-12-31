import { signal } from "nsh";
import { type App, expect, open, test } from "nsh/test";
import { NativeI18n } from "dangofbt-native";
import type { EngineStore, TrackerKeyId, TrackerSummary } from "../../store";
import { createNativeSettingsBackend } from "./liveSettingsBackend";
import type { ScrollEdgeState } from "./SettingsControls";

function mockStore(): EngineStore {
  const trackers = new Map<TrackerKeyId, TrackerSummary>();
  return {
    applyDelta: () => {},
    tracker: (key) => trackers.get(typeof key === "string" ? key : `${key.slot}:${key.generation}`),
    trackerKeys: () => [],
    trackersByKey: () => trackers,
    dongles: () => [],
    activeSettingsProfile: () => "default",
    activeUserProfile: () => "default",
    profileEpoch: () => 1,
    checklistBits: () => 0,
    acceptedRevision: () => 1,
    appliedRevision: () => 1,
    durableRevision: () => 1,
    revisions: () => ({ accepted: 1, applied: 1, durable: 1 }),
    trackingPaused: () => false,
    bvhRecording: () => false,
    themeId: () => "dango-dark",
    locale: () => "en",
    fastMode: () => false,
    availableLocales: () => ["en", "zh-Hans"],
    setThemeId: () => {},
    setLocale: () => {},
    setFastMode: () => {},
    t: (key) => key,
    tRich: (key) => [{ kind: "Text", text: key }],
    requestReset: async () => ({ kind: "Applied", acceptedRev: 1 }),
    calibrateGlove: async () => { throw new Error("Unexpected glove calibration"); },
    assignTracker: async () => ({ kind: "Applied", acceptedRev: 1 }),
    swapTrackerAssignments: async () => { throw new Error("Unexpected assignment swap"); },
    setPauseTracking: async () => ({ kind: "Applied", acceptedRev: 1 }),
    switchSettingsProfile: async () => ({ kind: "Applied", acceptedRev: 1 }),
    switchUserProfile: async () => ({ kind: "Applied", acceptedRev: 1 }),
    toggleBvhRecording: async () => ({ kind: "Applied", acceptedRev: 1 }),
    startHeightCalibration: async () => ({ kind: "Applied", acceptedRev: 1 }),
    recenterMocap: async () => ({ kind: "Applied", acceptedRev: 1 }),
    dispose: () => {},
  };
}

test("LogsSettings toggles asc/desc time order, persists preference, and reports tab view state", async () => {
  const app = await open("./fixtures/logsViewer.tsx", { width: 1200, height: 800 });
  await app.waitFor("id:logs-sort-order");
  await app.waitFor("text:first-entry");
  await app.waitFor("text:third-entry");

  expect(app.shows("text:sort:asc")).toBe(true);
  expect(app.shows("text:view:live")).toBe(true);
  expect(app.shows("id:logs-sort-order >> text:Oldest first")).toBe(true);

  const firstAsc = app.layout("text:first-entry")!;
  const thirdAsc = app.layout("text:third-entry")!;
  expect(firstAsc.y).toBeLessThan(thirdAsc.y);

  // Switch to newest-first (descending)
  await app.press("id:logs-sort-order");
  await app.waitFor("text:sort:desc");
  expect(app.shows("id:logs-sort-order >> text:Newest first")).toBe(true);

  const firstDesc = app.layout("text:first-entry")!;
  const thirdDesc = app.layout("text:third-entry")!;
  expect(thirdDesc.y).toBeLessThan(firstDesc.y);

  // Switch back to oldest-first (ascending)
  await app.press("id:logs-sort-order");
  await app.waitFor("text:sort:asc");
  expect(app.shows("id:logs-sort-order >> text:Oldest first")).toBe(true);

  // Pause -> live-paused; switching to Files clears pause -> files-list; View -> files-view; back to Live -> live
  await app.press("text:Pause");
  await app.waitFor("text:view:live-paused");

  await app.press("text:/Files \\(1\\)/");
  await app.waitFor("text:view:files-list");

  await app.press("text:View");
  await app.waitFor("text:view:files-view");
  await app.waitFor("text:file-entry");

  await app.press("text:Live");
  await app.waitFor("text:view:live");
  expect(app.shows("text:Pause")).toBe(true);
});

function edgeReports(app: App): ScrollEdgeState[] {
  return JSON.parse(app.storage().edges ?? "[]");
}

async function expectEdges(app: App, atTop: boolean, atBottom: boolean) {
  // Advance past the throttled scroll event and the follow-latest lock.
  await app.wait(150);
  expect(edgeReports(app).at(-1)).toEqual({ atTop, atBottom });
}

test("LogsSettings keeps the measured bottom pinned through appends and viewport shrink until the user scrolls up", async () => {
  const app = await open("./fixtures/logsViewer.tsx", { width: 1400, height: 900, clock: {} });
  await app.host.send("append", { count: 18, lines: 1 });
  await expectEdges(app, false, true);
  await app.scroll("id:logs-list", -200);
  await expectEdges(app, false, false);
  await app.scroll("id:logs-list", 10000);
  await expectEdges(app, false, true);

  let start = edgeReports(app).length;
  await app.host.send("append", { count: 4, lines: 1 });
  await expectEdges(app, false, true);
  const appended = edgeReports(app).slice(start);
  expect(appended.length).toBeGreaterThan(0);
  expect(appended.filter((edge) => !edge.atBottom)).toEqual([]);

  start = edgeReports(app).length;
  await app.setViewport(1400, 600);
  await expectEdges(app, false, true);
  const resized = edgeReports(app).slice(start);
  expect(resized.length).toBeGreaterThan(0);
  expect(resized.filter((edge) => !edge.atBottom)).toEqual([]);

  await app.scroll("id:logs-list", -40);
  await expectEdges(app, false, false);
});

test("LogsSettings uses the resized viewport when a throttled descending scroll reaches the old bottom", async () => {
  const app = await open("./fixtures/logsViewer.tsx", { width: 1400, height: 900, clock: {} });
  await app.host.send("append", { count: 18, lines: 1 });
  await app.press("id:logs-sort-order");
  await expectEdges(app, true, false);
  await app.scroll("id:logs-list", 250);
  await expectEdges(app, false, false);
  await app.scroll("id:logs-list", 10000);
  await expectEdges(app, false, true);

  await app.scroll("id:logs-list", -20);
  await expectEdges(app, false, false);
  await app.scroll("id:logs-list", 20);
  const pending = edgeReports(app);
  expect(pending.at(-1)).toEqual({ atTop: false, atBottom: false });
  await app.setViewport(1400, 600);
  await expectEdges(app, false, false);
  const resized = edgeReports(app).slice(pending.length);
  expect(resized.length).toBeGreaterThan(0);
  expect(resized.filter((edge) => edge.atBottom)).toEqual([]);
  await app.setViewport(1400, 900);
  await expectEdges(app, false, true);
});

test("LogsSettings returns to the top of Files after viewing a file at the bottom", async () => {
  const app = await open("./fixtures/logsViewer.tsx", {
    width: 1400, height: 800, clock: {}, host: { params: { fileCount: 24 } },
  });
  await app.press("text:/Files \\(24\\)/");
  await expectEdges(app, true, false);
  await app.scroll("id:logs-files-list", 10000);
  await expectEdges(app, false, true);
  await app.press("id:logs-file-view-openvr_driver:driver-23.log");
  await app.waitFor("text:file-entry");
  await expectEdges(app, true, true);
  await app.press("text:Back to files");
  await app.waitFor("id:logs-files-list");
  await expectEdges(app, true, false);
});

for (const order of ["asc", "desc"]) {
  test(`LogsSettings resumes following after clearing a filter with no matches (${order})`, async () => {
    const app = await open("./fixtures/logsViewer.tsx", { width: 1400, height: 800, clock: {} });
    await app.host.send("append", { count: 18, lines: 1 });
    const ascending = order === "asc";
    if (!ascending) await app.press("id:logs-sort-order");
    await expectEdges(app, !ascending, ascending);
    await app.scroll("id:logs-list", ascending ? -250 : 250);
    await expectEdges(app, false, false);
    expect(app.shows("id:logs-jump-latest")).toBe(true);
    await app.type("label:Search messages", "unmatched");
    await app.waitFor("id:logs-list", { state: "gone" });
    await expectEdges(app, true, true);
    await app.clear("label:Search messages");
    await app.waitFor("id:logs-list");
    await expectEdges(app, !ascending, ascending);
    expect(app.shows("id:logs-jump-latest")).toBe(false);
  });
}

test("LogsSettings reports measured edges while following, reading older entries and pausing", async () => {
  const app = await open("./fixtures/logsViewer.tsx", { width: 1400, height: 1100, clock: {} });
  const short = { count: 4, lines: 1 };
  const tall = { count: 2, lines: 50 };

  await app.host.send("append", short);
  await expectEdges(app, true, true);
  await app.setViewport(1400, 510);
  await expectEdges(app, false, true);
  await app.setViewport(1400, 1100);
  await expectEdges(app, true, true);

  await app.press("text:Clear view");
  await app.host.send("append", tall);
  await expectEdges(app, false, true);
  await app.scroll("id:logs-list", -250);
  await app.waitFor("id:logs-jump-latest");
  await expectEdges(app, false, false);
  await app.host.send("append", short);
  await expectEdges(app, false, false);

  await app.press("text:Pause");
  await app.host.send("append", tall);
  await expectEdges(app, false, false);
  await app.scroll("id:logs-list", -10000);
  await expectEdges(app, true, false);
  await app.press("text:Resume");
  await expectEdges(app, true, false);
  await app.press("id:logs-jump-latest");
  await expectEdges(app, false, true);
  await app.host.send("append", short);
  await expectEdges(app, false, true);

  await app.press("id:logs-sort-order");
  await expectEdges(app, true, false);
  await app.scroll("id:logs-list", 300);
  await expectEdges(app, false, false);
  await app.scroll("id:logs-list", 10000);
  await expectEdges(app, false, true);
  await app.press("text:/Files \\(1\\)/");
  await expectEdges(app, true, true);
  await app.press("text:View");
  await app.waitFor("text:file-entry");
  await expectEdges(app, true, true);
  await app.press("text:Live");
  await expectEdges(app, true, false);
  await app.press("text:Clear view");
  await app.waitFor("id:logs-list", { state: "gone" });
  await expectEdges(app, true, true);
});

test("createNativeSettingsBackend skips inactive log polling, gates by revision, and clears heap on tab/page exit", async () => {
  const store = mockStore();
  const active = signal(false);
  let revision = "rev-1";
  let getLogsCalls = 0;
  let listFilesCalls = 0;

  const backend = createNativeSettingsBackend({
    store,
    getPreferences: () => ({}),
    setPreference: (key, value) => ({ [key]: value }),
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
    logsActive: () => active(),
    getLogsRevision: () => revision,
    getLogs: () => {
      getLogsCalls += 1;
      return [
        { id: "1", timestamp: "2026-11-28T12:00:00.000Z", source: "runtime", level: "info", message: `log-${revision}` },
      ];
    },
    listLogFiles: () => {
      listFilesCalls += 1;
      return [
        { id: "openvr_driver:dangofbt-openvr-driver.log", name: "dangofbt-openvr-driver.log", source: "openvr_driver", sizeBytes: 1024 },
      ];
    },
  });

  // Inactive on startup: zero eager fetches and empty mirrors.
  expect(getLogsCalls).toBe(0);
  expect(listFilesCalls).toBe(0);
  expect(backend.logs?.()).toHaveLength(0);
  expect(backend.logFiles?.()).toHaveLength(0);

  // Opening Logs tab fetches logs + file list once.
  active.set(true);
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(getLogsCalls).toBe(1);
  expect(listFilesCalls).toBe(1);
  expect(backend.logs?.()).toHaveLength(1);
  expect(backend.logFiles?.()).toHaveLength(1);

  // Unchanged revision skips getLogs and listLogFiles across a 600ms interval tick.
  await new Promise((resolve) => setTimeout(resolve, 620));
  expect(getLogsCalls).toBe(1);
  expect(listFilesCalls).toBe(1);

  // Changing revision fetches updated logs without re-scanning logFiles.
  revision = "rev-2";
  await new Promise((resolve) => setTimeout(resolve, 620));
  expect(getLogsCalls).toBe(2);
  expect(listFilesCalls).toBe(1);
  expect(backend.logs?.()[0]?.message).toBe("log-rev-2");

  // Pausing stops polling even when revision changes.
  backend.setLogsViewState?.("live-paused");
  revision = "rev-3";
  await new Promise((resolve) => setTimeout(resolve, 620));
  expect(getLogsCalls).toBe(2);

  // Switching to Files tab releases live log entries from heap and stops live polling.
  backend.setLogsViewState?.("files-list");
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(backend.logs?.()).toHaveLength(0);
  expect(listFilesCalls).toBe(2);

  // Viewing a static file stops polling while keeping live logs empty.
  backend.setLogsViewState?.("files-view");
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(backend.logs?.()).toHaveLength(0);
  expect(getLogsCalls).toBe(2);

  // Leaving Logs releases both logs and logFiles mirrors.
  active.set(false);
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(backend.logs?.()).toHaveLength(0);
  expect(backend.logFiles?.()).toHaveLength(0);

  store.dispose();
});

test("createNativeSettingsBackend skips inactive diagnostics polling, clears events, and releases snapshot on exit", async () => {
  const store = mockStore();
  const active = signal(false);
  let revision = 1;
  let durationMs = 1500;
  let healthCalls = 0;
  let clearCalls = 0;
  let events = [
    {
      seq: 1,
      trackerName: "Left Foot",
      key: { slot: 2, generation: 1 },
      reason: "frozen",
      unixMs: 1_700_000_000_000,
      elapsedMs: 500,
    },
  ];

  const backend = createNativeSettingsBackend({
    store,
    getPreferences: () => ({}),
    setPreference: (key, value) => ({ [key]: value }),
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
    diagnosticsActive: () => active(),
    getConnectionHealth: () => {
      healthCalls += 1;
      return {
        revision,
        sessionDurationMs: durationMs,
        trackerHealth: [{ key: { slot: 2, generation: 1 }, isFrozen: true, dropCount: 1 }],
        events,
      };
    },
    clearConnectionEvents: () => {
      clearCalls += 1;
      revision += 1;
      events = [];
    },
  });

  // Inactive on startup: zero eager fetches and null snapshot.
  expect(healthCalls).toBe(0);
  expect(backend.connectionHealth?.()).toBeNull();

  // Opening Connection Diagnostics starts 1 Hz polling.
  active.set(true);
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(healthCalls).toBe(1);
  expect(backend.connectionHealth?.()?.events).toHaveLength(1);
  expect(backend.connectionHealth?.()?.trackerHealth[0]?.isFrozen).toBe(true);

  durationMs = 2500;
  await new Promise((resolve) => setTimeout(resolve, 1080));
  expect(healthCalls).toBeGreaterThanOrEqual(2);
  expect(backend.connectionHealth?.()?.sessionDurationMs).toBe(2500);

  await backend.clearConnectionEvents?.();
  expect(clearCalls).toBe(1);
  expect(backend.connectionHealth?.()?.events).toHaveLength(0);

  // Leaving Connection Diagnostics releases the snapshot and stops polling.
  const callsBeforeLeave = healthCalls;
  active.set(false);
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(backend.connectionHealth?.()).toBeNull();

  await new Promise((resolve) => setTimeout(resolve, 1080));
  expect(healthCalls).toBe(callsBeforeLeave);

  store.dispose();
});

test("ConnectionDiagnosticsSettings renders via Settings sidebar without errors", async () => {
  const app = await open("../../test/fixtures/configuredApp.tsx", {
    width: 1100,
    height: 760,
    platform: "linux",
  });
  await app.waitFor("id:nav-/settings");
  await app.press("id:nav-/settings");
  const nav = "id:settings-nav--settings-diagnostics";
  await app.waitFor(nav);
  await app.press(nav);
  await app.waitFor("id:connection-diagnostics-page");

  expect(app.shows("id:diagnostics-uptime")).toBe(true);
  expect(app.shows("id:diagnostics-active-count")).toBe(true);
  expect(app.shows("id:diagnostics-fallback-count")).toBe(true);
  expect(app.shows("id:diagnostics-drop-count")).toBe(true);
  expect(app.shows("id:diagnostics-clear-events")).toBe(true);
});

test("AboutSettings shows compact licenses card, opens scrollable dialog separating project and upstream licenses, and hides Linux udev banner on Windows", async () => {
  const winApp = await open("../../test/fixtures/configuredApp.tsx", {
    width: 1100,
    height: 760,
    platform: "windows",
  });
  await winApp.waitFor("id:nav-/settings");
  expect(winApp.shows("id:linux-udev-banner")).toBe(false);

  await winApp.press("id:nav-/settings");
  await winApp.waitFor("id:settings-nav--settings-about");
  await winApp.press("id:settings-nav--settings-about");
  await winApp.waitFor("id:about-settings-page");

  expect(winApp.shows("id:about-licenses-card")).toBe(true);
  expect(winApp.shows("id:about-licenses-dialog")).toBe(false);

  await winApp.press("id:about-licenses-open");
  await winApp.waitFor("id:about-licenses-dialog");
  expect(winApp.shows("id:about-license-tab-project-mit")).toBe(true);
  expect(winApp.shows("id:about-license-tab-project-apache")).toBe(true);
  expect(winApp.shows("id:about-license-tab-upstream-slimevr")).toBe(true);
  expect(winApp.shows("id:about-license-scroll")).toBe(true);
  expect(winApp.shows("id:about-license-copy")).toBe(true);

  await winApp.press("id:about-license-tab-upstream-slimevr");
  await winApp.press("id:about-license-close");
  expect(winApp.shows("id:about-licenses-dialog")).toBe(false);
});

test("AboutSettings update card supports check, TopBar pill persistence across navigation, channel switch, download/cancel, blockers, and tracker confirm dialog", async () => {
  const app = await open("./fixtures/aboutUpdates.tsx", {
    platform: "windows",
    width: 1180,
    height: 920,
  });

  await app.waitFor("id:about-updates-card");
  await app.waitFor("id:about-updates-distribution");
  expect(app.shows("id:about-build-number-row")).toBe(true);
  expect(app.shows("id:about-build-number-row >> text:123")).toBe(true);
  expect(app.shows("id:topbar-update-pill")).toBe(false);

  // Previous error diagnostic banner expands and dismisses cleanly.
  expect(app.shows("id:about-updates-previous-error")).toBe(true);
  await app.press("id:about-updates-previous-error-toggle");
  await app.waitFor("id:about-updates-previous-error-log");
  expect(app.shows("text:/installer helper exit 1603/")).toBe(true);
  await app.press("id:about-updates-previous-error-dismiss");
  await app.waitUntil(() => !app.shows("id:about-updates-previous-error"));

  // Toggle auto-check switch.
  expect(app.shows("text:autoCheck:false")).toBe(true);
  await app.press("id:about-updates-auto-check");
  await app.waitFor("text:autoCheck:true");

  // Manual check reveals available release notes, download action, and subtle TopBar pill.
  await app.press("id:about-updates-check");
  await app.waitFor("text:phase:available");
  expect(app.shows("id:about-updates-notes")).toBe(true);
  expect(app.shows("text:/Release notes for stable update/")).toBe(true);
  expect(app.shows("id:about-updates-primary-action")).toBe(true);
  expect(app.shows("id:topbar-update-pill")).toBe(true);

  // State persists across navigating away from About and returning via the TopBar pill.
  await app.press("id:settings-nav--settings-tracking");
  await app.waitUntil(() => !app.shows("id:about-settings-page"));
  expect(app.shows("id:topbar-update-pill")).toBe(true);
  await app.press("id:topbar-update-pill");
  await app.waitFor("id:about-updates-card");
  expect(app.shows("text:phase:available")).toBe(true);
  expect(app.shows("text:/Release notes for stable update/")).toBe(true);

  // Switching channel via Select invalidates the stable offer and switches to nightly, then beta.
  const nightlyLabel = NativeI18n.format("en", "settings-about-updates-channel-nightly");
  await app.press("id:about-updates-channel");
  await app.waitFor(`text:${nightlyLabel}`);
  await app.press(`text:${nightlyLabel}`);
  await app.waitFor("text:channel:nightly");
  await app.waitFor("text:/Release notes for nightly update/");
  expect(app.shows("id:topbar-update-pill >> text:Switch to main#def67890")).toBe(true);
  expect(app.shows("text:/Switch to main#def67890/")).toBe(true);
  expect(app.shows("id:update-switch-notice")).toBe(true);
  expect(app.shows("id:update-switch-notice >> text:/channel-backups/")).toBe(true);
  await app.press("id:about-updates-keep");
  expect(app.shows("id:about-updates-primary-action")).toBe(false);
  expect(app.shows("text:channel:nightly")).toBe(true);
  expect(app.shows("text:handoff:0")).toBe(true);

  const betaLabel = NativeI18n.format("en", "settings-about-updates-channel-beta");
  await app.press("id:about-updates-channel");
  await app.waitFor(`text:${betaLabel}`);
  await app.press(`text:${betaLabel}`);
  await app.waitFor("text:channel:beta");
  await app.waitFor("text:/Release notes for beta update/");
  expect(app.shows("id:topbar-update-pill")).toBe(true);
  expect(app.shows("text:phase:available")).toBe(true);

  await app.press("id:about-updates-primary-action");
  await app.waitFor("id:about-updates-progress");
  expect(app.shows("id:about-updates-progress-text")).toBe(true);
  expect(app.shows("id:about-updates-cancel")).toBe(true);

  await app.press("id:about-updates-cancel");
  await app.waitFor("text:phase:available");
  expect(app.shows("id:about-updates-progress")).toBe(false);

  // Second download completes -> ready-to-install.
  await app.press("id:about-updates-primary-action");
  await app.waitFor("text:phase:ready-to-install");

  // Active BVH blocker prevents restart and renders warning banner.
  await app.press("id:about-updates-primary-action");
  await app.waitFor("id:about-updates-blocker-banner");
  expect(app.shows("id:about-updates-confirm-dialog")).toBe(false);
  expect(app.shows("text:quit:0")).toBe(true);

  // Clearing BVH blocker with connected trackers opens confirmation dialog; cancel keeps tracking; confirm restarts.
  await app.press("id:fixture-clear-bvh");
  await app.press("id:about-updates-primary-action");
  await app.waitFor("id:about-updates-confirm-dialog");
  await app.press("id:about-updates-confirm-cancel");
  await app.waitUntil(() => !app.shows("id:about-updates-confirm-dialog"));
  expect(app.shows("text:quit:0")).toBe(true);

  await app.press("id:about-updates-primary-action");
  await app.waitFor("id:about-updates-confirm-dialog");
  await app.press("id:about-updates-confirm-proceed");
  await app.waitFor("text:quit:1");
  expect(app.shows("text:handoff:1")).toBe(true);
});

test("About opens the two project and three firmware links without an updater and copies a refused address", async () => {
  const app = await open("./fixtures/aboutUpdates.tsx", {
    platform: "android", width: 390, height: 844, host: { params: { mode: "no-updater" } },
  });
  await app.waitFor("id:about-settings-page");
  expect(app.shows("id:about-updates-card")).toBe(false);
  expect(app.openedUrls()).toEqual([]);
  const tracker = "https://github.com/jitingcn/SlimeVR-Tracker-nRF";
  await app.failOpenUrls(`${tracker}-Receiver`);
  await app.press("id:about-source");
  await app.press("id:about-releases");
  await app.press("id:about-tracker_source");
  await app.press("id:about-receiver_source");
  await app.waitFor("id:about-firmware-error-copy");
  await app.press("id:about-firmware-error-copy");
  expect(app.clipboard()).toBe(`${tracker}-Receiver`);
  await app.press("id:about-firmware_releases");
  expect(app.openedUrls()).toEqual([
    "https://github.com/DangoVR/DangoFBT",
    "https://github.com/DangoVR/DangoFBT/releases",
    tracker,
    `${tracker}-Receiver`,
    `${tracker}/releases`,
  ]);
  expect(app.shows("id:about-firmware-error")).toBe(false);
  await app.press("id:about-licenses-open");
  await app.waitFor("id:about-license-tab-upstream-slimevr");
});

for (const locale of ["en", "zh-Hans"]) {
  test(`About identifies the installed main preview separately from the beta subscription (${locale})`, async () => {
    const app = await open("./fixtures/aboutUpdates.tsx", {
      platform: "android", width: 360, height: 900, host: { params: { mode: "preview", locale } },
    });
    await app.waitFor("id:about-updates-running");
    expect(app.shows("text:channel:beta")).toBe(true);
    expect(app.shows("text:main#abc12345")).toBe(true);
    expect(app.shows("id:about-build-number-row >> text:65535")).toBe(true);
    await app.press("id:about-commit");
    expect(app.openedUrls()).toEqual(["https://github.com/DangoVR/DangoFBT/commit/abc12345abc12345abc12345abc12345abc12345"]);
    expect(app.shows("text:/2026-12-2[01]/")).toBe(true);
    for (const id of ["about-version", "about-updates-running", "about-updates-channel"]) {
      const box = app.layout(`id:${id}`)!;
      expect(box.x + box.width).toBeLessThanOrEqual(360);
    }
  });
}

for (const mode of ["older", "android-switch"] as const) {
  test(`About keeps the beta subscription when waiting (${mode})`, async () => {
    const mobile = mode === "android-switch";
    const version = mobile ? "main#abc12345" : "26.12.0-beta.10";
    const app = await open("./fixtures/aboutUpdates.tsx", {
      platform: mobile ? "android" : "windows",
      width: mobile ? 390 : 1120, height: 900, host: { params: { mode } },
    });
    await app.waitFor("id:about-updates-running");
    expect(app.shows(`text:${NativeI18n.format("en", "settings-about-updates-running", { version })}`)).toBe(true);
    await app.press("id:about-updates-check");
    await app.waitFor("id:about-updates-wait");
    expect(app.shows("text:/26\\.12\\.0-beta\\.9/")).toBe(true);
    expect(app.shows("id:about-updates-primary-action")).toBe(true);
    expect(app.shows("id:topbar-update-pill")).toBe(mobile);
    expect(app.shows("text:/Back up settings/")).toBe(true);
    expect(app.shows(mobile ? "text:/Android may block/" : "text:/new folder/")).toBe(true);
    expect(app.shows("text:/channel-backups/")).toBe(false);
    await app.press("id:about-updates-wait");
    expect(app.shows("id:about-updates-primary-action")).toBe(false);
    expect(app.shows("text:channel:beta")).toBe(true);
    expect(app.shows(`text:${NativeI18n.format("en", "settings-about-updates-running", { version })}`)).toBe(true);
    expect(app.openedUrls()).toEqual([]);
    await app.press("id:about-updates-check");
    await app.waitFor("id:about-updates-wait");
  });
}

test("About confirms an unpublished subscription without presenting a target version or action", async () => {
  const app = await open("./fixtures/aboutUpdates.tsx", {
    platform: "windows", width: 1080, height: 800, host: { params: { mode: "unpublished" } },
  });
  await app.waitFor("id:about-updates-running");
  await app.press("id:about-updates-check");
  await app.waitFor("text:phase:unpublished");
  expect(app.shows("text:/has no releases/")).toBe(true);
  expect(app.shows("id:about-updates-notes")).toBe(false);
  expect(app.shows("id:about-updates-primary-action")).toBe(false);
});

test("AboutSettings localizes system managed format and keeps the release link available after a navigation failure", async () => {
  const app = await open("./fixtures/aboutUpdates.tsx", {
    platform: "linux",
    width: 1180,
    height: 920,
  });

  await app.waitFor("id:about-updates-distribution");
  const systemFormat = NativeI18n.format("en", "settings-about-updates-managed-system");
  const expectedDist = NativeI18n.format("en", "settings-about-updates-distribution-managed", { format: systemFormat });
  expect(app.shows(`text:${expectedDist}`)).toBe(true);

  await app.press("id:about-updates-check");
  await app.waitFor("id:about-updates-manual-notice");
  expect(app.shows("id:about-updates-primary-action")).toBe(true);

  await app.press("id:about-updates-primary-action");
  await app.waitFor("id:about-updates-open-error-copy");
  expect(app.shows("id:about-updates-direct")).toBe(false);
  expect(app.shows("id:about-updates-manual-notice")).toBe(true);
  expect(app.shows("id:about-updates-primary-action")).toBe(true);
  expect(app.shows("text:phase:available")).toBe(true);
});

test("AboutSettings shows Shell + Package status, Fast OTA badge/notice, staged extension notice, and restarts via package OTA", async () => {
  const app = await open("./fixtures/aboutUpdates.tsx", {
    platform: "linux",
    width: 1180,
    height: 920,
    host: { params: { mode: "package-ota" } },
  });

  await app.waitFor("id:about-updates-package-status");
  expect(app.shows("text:Shell 26.12.0 (build 20) · Package 26.12.1 (build 21)")).toBe(true);

  await app.press("id:about-updates-check");
  await app.waitFor("text:phase:available");
  expect(app.shows("id:about-updates-fast-ota-badge")).toBe(true);
  expect(app.shows("id:about-updates-fast-ota-notice")).toBe(true);
  await app.waitFor("id:about-updates-extensions-staged");

  await app.press("id:about-updates-primary-action");
  await app.waitFor("text:phase:ready-to-install");
  expect(app.shows("id:about-updates-package-ready-notice")).toBe(true);
  await app.press("id:about-updates-primary-action");
  await app.waitFor("text:pkgRestart:1");
});

test("[H1][L1] AboutSettings hides Cancel during package download and hides Keep current version after staging a package switch", async () => {
  const downloading = await open("./fixtures/aboutUpdates.tsx", {
    platform: "linux",
    width: 1180,
    height: 920,
    host: { params: { mode: "package-ota", deferPackageDownload: true } },
  });

  await downloading.waitFor("id:about-updates-package-status");
  await downloading.press("id:about-updates-check");
  await downloading.waitFor("text:phase:available");
  await downloading.press("id:about-updates-primary-action");
  await downloading.waitFor("text:phase:downloading");
  expect(downloading.shows("id:about-updates-progress")).toBe(true);
  expect(downloading.shows("id:about-updates-cancel")).toBe(false);

  await downloading.press("id:fixture-finish-package-download");
  await downloading.waitFor("text:phase:ready-to-install");
  expect(downloading.shows("id:about-updates-package-ready-notice")).toBe(true);

  const switchApp = await open("./fixtures/aboutUpdates.tsx", {
    platform: "linux",
    width: 1180,
    height: 920,
    host: { params: { mode: "package-switch-ota" } },
  });

  await switchApp.waitFor("id:about-updates-package-status");
  await switchApp.press("id:about-updates-check");
  await switchApp.waitFor("text:phase:available");
  expect(switchApp.shows("id:update-switch-notice")).toBe(true);
  expect(switchApp.shows("id:update-switch-notice >> text:/stay subscribed to Beta/")).toBe(true);
  expect(switchApp.shows("text:/channel-backups/")).toBe(false);
  expect(switchApp.shows("id:about-updates-keep")).toBe(true);

  await switchApp.press("id:about-updates-primary-action");
  await switchApp.waitFor("text:phase:ready-to-install");
  expect(switchApp.shows("id:about-updates-package-ready-notice")).toBe(true);
  expect(switchApp.shows("id:about-updates-staged-package-notice")).toBe(false);
  expect(switchApp.shows("id:about-updates-keep")).toBe(false);
  expect(switchApp.shows("text:Keep current version")).toBe(false);

  // Switching to Stable (up-to-date) must keep a persistent notice warning Beta 25 will still activate on next launch.
  const stableLabel = NativeI18n.format("en", "settings-about-updates-channel-stable");
  await switchApp.press("id:about-updates-channel");
  await switchApp.waitFor(`text:${stableLabel}`);
  await switchApp.press(`text:${stableLabel}`);
  await switchApp.waitFor("text:channel:stable");
  await switchApp.waitFor("text:phase:up-to-date");
  expect(switchApp.shows("id:about-updates-staged-package-notice")).toBe(true);
  expect(switchApp.shows("id:about-updates-staged-package-notice >> text:/26\\.12\\.2-beta\\.25/")).toBe(true);
  expect(switchApp.shows("id:about-updates-staged-package-notice >> text:/Beta/")).toBe(true);

  // Switching back to Beta restores the staged ready-to-install offer and hides the duplicate notice.
  const betaLabel = NativeI18n.format("en", "settings-about-updates-channel-beta");
  await switchApp.press("id:about-updates-channel");
  await switchApp.waitFor(`text:${betaLabel}`);
  await switchApp.press(`text:${betaLabel}`);
  await switchApp.waitFor("text:channel:beta");
  await switchApp.waitFor("text:phase:ready-to-install");
  expect(switchApp.shows("id:about-updates-staged-package-notice")).toBe(false);
});

test("Mobile Fast OTA hides restart button and displays next-launch status in AboutSettings and AppUpdateDialog", async () => {
  const app = await open("./fixtures/aboutUpdates.tsx", {
    platform: "android",
    width: 390,
    height: 844,
    host: { params: { mode: "mobile-package-ota" } },
  });

  await app.waitFor("id:about-updates-package-status");
  await app.press("id:about-updates-check");
  await app.waitFor("text:phase:available");
  expect(app.shows("id:about-updates-fast-ota-badge")).toBe(true);

  await app.press("id:about-updates-primary-action");
  await app.waitFor("text:phase:ready-to-install");
  expect(app.shows("id:about-updates-primary-action")).toBe(false);
  expect(app.shows("id:about-updates-status")).toBe(true);
  expect(app.shows("text:Ready — applies on next launch.")).toBe(true);

  await app.press("id:fixture-open-dialog");
  await app.waitFor("id:app-update-ready-view");
  expect(app.shows("id:app-update-fast-ota-badge")).toBe(true);
  expect(app.shows("id:app-update-restart-now")).toBe(false);
  expect(app.shows("id:app-update-deferred-close")).toBe(true);
  await app.press("id:app-update-deferred-close");
  await app.waitFor("id:app-update-dialog", { state: "gone" });
  expect(app.shows("text:pkgRestart:0")).toBe(true);
});

