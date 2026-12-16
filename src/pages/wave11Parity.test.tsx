import { expect, open, test } from "nsh/test";
import {
  CHECKLIST_STEPS,
  createEngineStore,
  createRouter,
  type ChecklistDetails,
  type OverviewDelta,
  type DangoFbtNativeBridge,
} from "../store";
import { isWindowForeground, isWindowSurfaceVisible } from "../desktop";
import { roundBoneOffset } from "./tracker/TrackerDetailPage";
import { createChecklistCollapseState, readChecklist, setSessionMute, type ChecklistCompletion } from "./checklist/checklist";
import { signal } from "nsh";
import { getPlatformCapabilities } from "../lib/platformCapabilities";
import { formatTrackerVector } from "../lib/trackerDisplay";
import { createTrackerVelocityTracker, trackerGlowStyle } from "../lib/trackerVelocity";
import { createNativeSettingsBackend } from "./settings/liveSettingsBackend";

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

test("checklist visibility, SteamVR driver remedies, public adapters, and Home tracker warnings match upstream", () => {
  const { store, pushOverview } = createTestStore();
  const router = createRouter("/");

  // Bit 1 = STEAMVR_HANDS_ENABLED, Bit 3 = TRACKERS_REST_CALIBRATION, Bit 4 = FULL_RESET, Bit 12 = STEAMVR_DISCONNECTED, Bit 0 = NETWORK_PROFILE_PUBLIC
  const pendingBits = (1 << 0) | (1 << 1) | (1 << 3) | (1 << 4) | (1 << 12);
  const enabledBits = pendingBits | (1 << 6) | (1 << 9); // + MOUNTING_CALIBRATION (valid), CONTINUOUS_CALIBRATION_CONFIGURED (valid)
  pushOverview({
    initial: true,
    revisions: { accepted: 1, applied: 1, durable: 1 },
    checklistBits: pendingBits,
    updatedTrackers: [],
    removedTrackers: [],
  });

  let details: ChecklistDetails = {
    enabledBits,
    pendingBits,
    publicAdapters: ["Ethernet 2", "Cafe Wi-Fi"],
    affectedTrackers: {
      [String(CHECKLIST_STEPS.TRACKERS_REST_CALIBRATION)]: [{ slot: 1, generation: 1 }],
      [String(CHECKLIST_STEPS.FULL_RESET)]: [{ slot: 2, generation: 1 }],
    },
    steamVr: {
      driverConnected: false,
      driverInstalled: true,
      driverBlockedBySafeMode: true,
      driverEnabled: false,
    },
    standableInstalled: false,
  };

  const report1 = readChecklist({ store, router, details: () => details });
  // Disabled or clear WHEN_INVALID steps (STANDABLE_INSTALLED, TRACKER_ERROR, UNASSIGNED_HMD, CONTINUOUS_CALIBRATION_CONFIGURED) are hidden.
  expect(report1.active.some((r) => r.step.id === CHECKLIST_STEPS.STANDABLE_INSTALLED)).toBe(false);
  expect(report1.active.some((r) => r.step.id === CHECKLIST_STEPS.CONTINUOUS_CALIBRATION_CONFIGURED)).toBe(false);
  // Valid ALWAYS step (MOUNTING_CALIBRATION) stays visible as clear.
  expect(report1.active.find((r) => r.step.id === CHECKLIST_STEPS.MOUNTING_CALIBRATION)?.status).toBe("clear");

  // Public network step carries adapter count & joined names.
  const netRow = report1.active.find((r) => r.step.id === CHECKLIST_STEPS.NETWORK_PROFILE_PUBLIC);
  expect(netRow?.step.description).toBe("tracking_checklist-NETWORK_PROFILE_PUBLIC-desc");
  expect(netRow?.step.descriptionArgs).toEqual({ count: 2, adapters: "Ethernet 2, Cafe Wi-Fi" });

  // Blocked SteamVR driver resolves to enable-steamvr-driver remedy.
  const steamRow = report1.active.find((r) => r.step.id === CHECKLIST_STEPS.STEAMVR_DISCONNECTED);
  expect(steamRow?.step.description).toBe("tracking_checklist-STEAMVR_DISCONNECTED-driver_blocked-desc");
  expect(steamRow?.step.fix?.kind).toBe("enable-steamvr-driver");

  // Missing SteamVR driver omits fix button.
  details = {
    ...details,
    steamVr: { driverConnected: false, driverInstalled: false, driverBlockedBySafeMode: false, driverEnabled: true },
  };
  const missingDrv = readChecklist({ store, router, details: () => details })
    .active.find((r) => r.step.id === CHECKLIST_STEPS.STEAMVR_DISCONNECTED);
  expect(missingDrv?.step.description).toBe("tracking_checklist-STEAMVR_DISCONNECTED-driver_not_installed-desc");
  expect(missingDrv?.step.fix).toBeUndefined();

  // STEAMVR_HANDS_ENABLED uses upstream's one-click disable-steamvr-hands remedy & label.
  const handsRow = report1.active.find((r) => r.step.id === CHECKLIST_STEPS.STEAMVR_HANDS_ENABLED);
  expect(handsRow?.step.fix).toEqual({
    kind: "disable-steamvr-hands",
    label: "tracking_checklist-STEAMVR_HANDS_ENABLED-go",
  });

  // Mute NETWORK_PROFILE_PUBLIC, STEAMVR_DISCONNECTED, and STEAMVR_HANDS_ENABLED so TRACKERS_REST_CALIBRATION becomes first required.
  setSessionMute(store, netRow!.step, true);
  setSessionMute(store, steamRow!.step, true);
  setSessionMute(store, handsRow!.step, true);
  const report2 = readChecklist({ store, router, details: () => details });
  expect(report2.next?.step.id).toBe(CHECKLIST_STEPS.TRACKERS_REST_CALIBRATION);
  expect(report2.highlightedTrackers.get("1:1")?.stepId).toBe(CHECKLIST_STEPS.TRACKERS_REST_CALIBRATION);
  expect(report2.highlightedTrackers.has("2:1")).toBe(false);

  // Session-muting TRACKERS_REST_CALIBRATION advances Home tracker highlight to FULL_RESET!
  const restRow = report2.active.find((r) => r.step.id === CHECKLIST_STEPS.TRACKERS_REST_CALIBRATION)!;
  setSessionMute(store, restRow.step, true);
  const report3 = readChecklist({ store, router, details: () => details });
  expect(report3.next?.step.id).toBe(CHECKLIST_STEPS.FULL_RESET);
  expect(report3.highlightedTrackers.get("2:1")?.stepId).toBe(CHECKLIST_STEPS.FULL_RESET);

  store.dispose();
});

test("dual tracker outputs warn only on SteamVR hosts without blocking calibration or saving a mute", () => {
  const { store, pushOverview } = createTestStore();
  const router = createRouter("/");
  const dual = 1 << 14;
  pushOverview({
    initial: true,
    revisions: { accepted: 1, applied: 1, durable: 1 },
    checklistBits: dual,
    updatedTrackers: [],
    removedTrackers: [],
  });
  for (const os of ["android", "ios", "macos", "web"] as const) {
    const report = readChecklist({ store, router, capabilities: getPlatformCapabilities(os) });
    expect(report.remaining).toBe(0);
  }
  const props = { store, router, capabilities: getPlatformCapabilities("windows") };
  const report = readChecklist(props);
  expect(report.required).toBe(false);
  expect(report.next?.status).toBe("warning");
  const step = report.next!.step;
  expect(step.title).toBe("tracking_checklist-STEAMVR_OSC_TRACKERS");
  expect(step.persistentId).toBe(undefined);
  expect(step.fix).toEqual({
    kind: "route", label: "tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open", route: "/settings/osc/vrchat",
  });

  pushOverview({
    initial: false,
    revisions: { accepted: 2, applied: 2, durable: 2 },
    checklistBits: dual | (1 << 4),
    updatedTrackers: [],
    removedTrackers: [],
  });
  expect(readChecklist(props).next?.step.id).toBe(CHECKLIST_STEPS.FULL_RESET);
  setSessionMute(store, step, true);
  expect(readChecklist(props).remaining).toBe(1);
  expect(readChecklist(props).muted[0]?.mute).toBe("session");
  setSessionMute(store, step, false);
  expect(readChecklist(props).remaining).toBe(2);
});

test("checklist collapse controller auto-collapses when complete and preserves manual overrides", () => {
  const completion = signal<ChecklistCompletion>("checking");
  const autoChanges: boolean[] = [];
  const ctrl = createChecklistCollapseState(() => completion(), (next) => autoChanges.push(next));

  // Stays expanded during initial checking so 3D viewport does not mount prematurely.
  expect(ctrl.collapsed()).toBe(false);
  expect(autoChanges).toEqual([]);

  // Initial transition from checking -> complete collapses without a startup animation.
  completion.set("complete");
  expect(ctrl.collapsed()).toBe(true);
  expect(autoChanges).toEqual([]);

  // Manual expand while complete stays expanded.
  ctrl.setCollapsed(false);
  expect(ctrl.collapsed()).toBe(false);

  // Complete -> partial does not disrupt current state; partial -> complete auto-collapses.
  completion.set("partial");
  expect(ctrl.collapsed()).toBe(false);
  completion.set("complete");
  expect(ctrl.collapsed()).toBe(true);
  expect(autoChanges).toEqual([true]);

  // Complete -> partial keeps 3D view open (upstream parity).
  completion.set("partial");
  expect(ctrl.collapsed()).toBe(true);

  // New required step auto-expands checklist.
  completion.set("incomplete");
  expect(ctrl.collapsed()).toBe(false);
  expect(autoChanges).toEqual([true, false]);

  // Manual collapse while incomplete stays collapsed when completion remains incomplete.
  ctrl.setCollapsed(true);
  expect(ctrl.collapsed()).toBe(true);
  completion.set("incomplete");
  expect(ctrl.collapsed()).toBe(true);

  // Clearing to complete updates state without firing a redundant animation (already collapsed).
  completion.set("complete");
  expect(ctrl.collapsed()).toBe(true);
  expect(autoChanges).toEqual([true, false]);
});

test("vector formatting clamps negative zero and glow styles reuse quantized cached objects", () => {
  expect(formatTrackerVector([-0.001, 0.4, -1.6], 0)).toBe("0 / 0 / -2");
  expect(formatTrackerVector([-0.001, 1.25, -2.5], 2)).toBe("0.00 / 1.25 / -2.50");

  const glowA = trackerGlowStyle(0.15);
  const glowB = trackerGlowStyle(0.24);
  expect(glowA).toBeDefined();
  // Both map to bucket 2 of 8 and reuse the exact same style object without CSS shadow transitions.
  expect(glowA).toBe(glowB);
  expect(glowA?.transitionDuration).toBeUndefined();
});

test("liveSettingsBackend exposes VRC OSC status, multi-source log origins, log files, and clearLogs", async () => {
  const { store, pushOverview } = createTestStore();
  pushOverview({ initial: true, profileEpoch: 1, updatedTrackers: [], removedTrackers: [] });

  let logs = [
    { id: "1", timestamp: "2026-11-28T00:00:00.000Z", source: "runtime", origin: "dangofbt_server", level: "info", message: "boot" },
    { id: "ext:openvr_driver:1", timestamp: "2026-11-28T00:00:01.000Z", source: "openvr_driver", origin: "openvr_driver", level: "warn", message: "pipe retry" },
  ];
  const backend = createNativeSettingsBackend({
    store,
    getPreferences: () => ({}),
    setPreference: () => ({}),
    getEngineSettings: () => ({
      values: { vrcEnabled: true, vrcOscQuery: true, vrcPortIn: 9001 },
      profiles: { settings: ["default"], user: ["default"] },
      mutedChecklist: [],
      vrcOscStatus: {
        enabled: true,
        avatarId: null,
        avatarEyeHeightM: null,
        headsetHeightM: null,
        wristDistanceM: null,
        inputState: "listening",
        inputPort: 51782,
        inputError: null,
        lastInputElapsedMs: 250,
        trackingDataState: "not-sent",
        lastTrackingElapsedMs: null,
        outputState: "ready",
        outputAddress: "127.0.0.1",
        outputPort: 9000,
        targetSource: "auto",
        lastFrameSentElapsedMs: 16,
        oscqueryState: "found",
        oscqueryPort: 45123,
      },
    }),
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
    getLogs: () => logs,
    clearLogs: () => { logs = []; },
    listLogFiles: () => [{ id: "openvr_driver:dangofbt-openvr-driver.log", name: "dangofbt-openvr-driver.log", source: "openvr_driver", sizeBytes: 4096 }],
    readLogFile: () => [{ id: "f1", timestamp: "2026-11-28T00:00:02.000Z", source: "openvr_driver", level: "error", message: "crash" }],
  });

  expect(backend.vrcOscStatus?.()?.inputPort).toBe(51782);
  expect(backend.values?.()?.vrcPortIn).toBe(9001);
  expect(backend.vrcOscStatus?.()?.trackingDataState).toBe("not-sent");
  expect(backend.vrcOscStatus?.()?.oscqueryState).toBe("found");
  expect(backend.logs?.().length).toBe(2);
  expect(backend.logs?.()[1].origin).toBe("openvr_driver");
  expect(backend.logFiles?.().length).toBe(1);

  const fileLines = await backend.readLogFile!("openvr_driver:dangofbt-openvr-driver.log");
  expect(fileLines[0].origin).toBe("openvr_driver");
  expect(fileLines[0].level).toBe("error");

  await backend.clearLogs!();
  expect(backend.logs?.().length).toBe(0);
  store.dispose();
});

test("desktop Sidebar unmounts and remounts 3D preview cleanly when eye toggle is pressed", async () => {
  const app = await open("../test/fixtures/configuredApp.tsx", { width: 1280, height: 800 });
  await app.waitFor("id:checklist-toggle");
  expect(app.shows("id:sidebar-skeleton-panel")).toBe(false);

  await app.press("id:checklist-toggle");
  await app.waitFor("id:sidebar-skeleton-panel");
  expect(app.shows("id:sidebar-preview-reenable")).toBe(false);

  await app.press("id:sidebar-toggle-preview");
  await app.waitFor("id:sidebar-preview-reenable");
  expect(app.shows("id:sidebar-reset-camera")).toBe(false);
  expect(app.shows("id:viewport-skeleton-sidebar")).toBe(false);

  await app.press("id:sidebar-preview-reenable");
  await app.waitFor("id:sidebar-reset-camera");
  expect(app.shows("id:sidebar-preview-reenable")).toBe(false);
  expect(app.shows("id:viewport-skeleton-sidebar")).toBe(true);

  // Minimizing or hiding to tray transitions app lifecycle to background,
  // unmounting the 3D viewport to release wgpu VRAM and remounting on restore.
  await app.setLifecycle("background");
  expect(app.shows("id:viewport-skeleton-sidebar")).toBe(false);

  await app.setLifecycle("active");
  await app.waitFor("id:viewport-skeleton-sidebar");
  expect(app.shows("id:viewport-skeleton-sidebar")).toBe(true);
  await app.press("id:sidebar-reset-camera");
  expect(app.shows("id:viewport-skeleton-sidebar")).toBe(true);
});

test("desktop Sidebar auto-collapses checklist to show 3D view when no checklist items remain", async () => {
  const app = await open("../test/fixtures/sidebarAutoCollapse.tsx", {
    width: 1280,
    height: 800,
    platform: "linux",
    host: {},
  });
  // Starts with zero pending checklist items -> auto-collapsed with 3D view visible.
  await app.waitFor("id:sidebar-skeleton-panel");
  expect(app.shows("id:mock-3d-view")).toBe(true);

  // Required step appearing (FULL_RESET = 1 << 4) auto-expands checklist and hides 3D view.
  await app.host.send("checklistBits", 1 << 4);
  await app.waitUntil(() => !app.shows("id:sidebar-skeleton-panel"));
  expect(app.shows("id:mock-3d-view")).toBe(false);

  // Clearing the step auto-collapses checklist and restores 3D view.
  await app.host.send("checklistBits", 0);
  await app.waitFor("id:sidebar-skeleton-panel");
  expect(app.shows("id:mock-3d-view")).toBe(true);

  const dual = 1 << 14;
  await app.host.send("checklistBits", dual);
  await app.waitFor("id:checklist-fix-steamvr-osc-trackers");
  await app.press("id:checklist-toggle");
  await app.waitFor("id:sidebar-skeleton-panel");
  await app.host.send("checklistBits", dual | (1 << 9));
  expect(app.shows("id:sidebar-skeleton-panel")).toBe(true);
  await app.host.send("checklistBits", 0);
  await app.host.send("checklistBits", dual);
  await app.waitFor("id:checklist-sidebar-ignore-steamvr-osc-trackers");
  await app.press("id:checklist-sidebar-ignore-steamvr-osc-trackers");
  await app.waitFor("id:sidebar-skeleton-panel");
  await app.host.send("checklistBits", 0);

  // User can manually expand while complete and keep that toggle across route navigation.
  await app.press("id:checklist-toggle");
  await app.waitUntil(() => !app.shows("id:sidebar-skeleton-panel"));
  await app.host.send("navigate", "/settings");
  await app.waitUntil(() => !app.shows("id:sidebar"));
  await app.host.send("navigate", "/");
  await app.waitFor("id:sidebar");
  expect(app.shows("id:sidebar-skeleton-panel")).toBe(false);

  // Session-ignoring the last pending step (TRACKERS_REST_CALIBRATION = 1 << 3) auto-collapses to 3D view.
  await app.host.send("checklistBits", 1 << 3);
  await app.waitFor(`id:checklist-sidebar-ignore-${CHECKLIST_STEPS.TRACKERS_REST_CALIBRATION}`);
  await app.press(`id:checklist-sidebar-ignore-${CHECKLIST_STEPS.TRACKERS_REST_CALIBRATION}`);
  await app.waitFor("id:sidebar-skeleton-panel");
  expect(app.shows("id:mock-3d-view")).toBe(true);
});

test("scaled and manual body proportions viewports unmount on background and rebind Reset Camera on restore", async () => {
  const app = await open("../test/fixtures/configuredApp.tsx", { width: 1280, height: 800 });
  await app.waitFor("id:nav-/onboarding/body-proportions/scaled");
  await app.press("id:nav-/onboarding/body-proportions/scaled");
  await app.waitFor("id:viewport-skeleton-scaled");

  await app.setLifecycle("background");
  expect(app.shows("id:viewport-skeleton-scaled")).toBe(false);
  await app.setLifecycle("active");
  await app.waitFor("id:viewport-skeleton-scaled");
  await app.press("id:scaled-reset-camera");
  expect(app.shows("id:viewport-skeleton-scaled")).toBe(true);

  await app.press("id:scaled-manual-proportions");
  await app.waitFor("id:viewport-skeleton-manual");
  await app.setLifecycle("background");
  expect(app.shows("id:viewport-skeleton-manual")).toBe(false);
  await app.setLifecycle("active");
  await app.waitFor("id:viewport-skeleton-manual");
  await app.press("id:manual-reset-camera");
  expect(app.shows("id:viewport-skeleton-manual")).toBe(true);
});

test("window surface visibility and motion glow tracker suspend cleanly when unfocused, minimized, or hidden to tray", () => {
  expect(isWindowSurfaceVisible(null, "active")).toBe(true);
  expect(isWindowSurfaceVisible({ visible: true, minimized: false }, "active")).toBe(true);
  expect(isWindowSurfaceVisible({ visible: true, minimized: false, focused: true }, "active")).toBe(true);
  // Unfocused / inactive window stays mounted (visible) while foreground throttling engages.
  expect(isWindowSurfaceVisible({ visible: true, minimized: false, focused: false }, "active")).toBe(true);
  expect(isWindowSurfaceVisible({ visible: true, minimized: false }, "inactive", true)).toBe(true);
  expect(isWindowForeground({ visible: true, minimized: false, focused: true }, "active")).toBe(true);
  expect(isWindowForeground({ visible: true, minimized: false, focused: false }, "active")).toBe(false);
  expect(isWindowForeground({ visible: true, minimized: false }, "inactive", true)).toBe(false);
  // Linux GTK4 <Window> v2 keeps host lifecycle at "background" while WindowRef.state() tracks real visibility/focus.
  expect(isWindowSurfaceVisible(null, "background", false)).toBe(true);
  expect(isWindowSurfaceVisible({ visible: true, minimized: false }, "background", false)).toBe(true);
  expect(isWindowSurfaceVisible({ visible: true, minimized: false, focused: true }, "background", false)).toBe(true);
  expect(isWindowSurfaceVisible({ visible: true, minimized: false, focused: false }, "background", false)).toBe(true);
  expect(isWindowForeground({ visible: true, minimized: false, focused: false }, "background", false)).toBe(false);
  expect(isWindowSurfaceVisible({ visible: false, minimized: true }, "background", false)).toBe(false);
  expect(isWindowSurfaceVisible({ visible: false, minimized: false }, "background", false)).toBe(false);
  // Minimized to taskbar or hidden to tray unmounts viewport & throttles background polling.
  expect(isWindowSurfaceVisible({ visible: false, minimized: true }, "active")).toBe(false);
  expect(isWindowSurfaceVisible({ visible: true, minimized: true }, "active")).toBe(false);
  expect(isWindowSurfaceVisible({ visible: false, minimized: false }, "active")).toBe(false);
  expect(isWindowSurfaceVisible({ visible: true, minimized: false }, "background", true)).toBe(false);

  expect(roundBoneOffset(0.10000000149011612)).toBe(0.1);
  expect(roundBoneOffset(0.1 + 0.002)).toBe(0.102);
  expect(roundBoneOffset(-0.00001)).toBe(0);

  const { store, pushOverview } = createTestStore();
  let visible = true;
  const velocity = createTrackerVelocityTracker(store, () => visible);
  pushOverview({
    initial: true,
    updatedTrackers: [{
      key: { slot: 0, generation: 1 },
      rowRevision: 1,
      identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "AA:BB", sensorIndex: 0 } },
      status: { kind: "Active", status: "Ok" },
      tps: 100,
      rotationDeg: [0, 0, 0],
      continuousCalibrationLocked: false,
    }],
    removedTrackers: [],
  });
  expect(velocity.velocity("0:1")).toBe(0);

  // Motion while visible lights up the glow.
  pushOverview({
    initial: false,
    updatedTrackers: [{
      key: { slot: 0, generation: 1 },
      rowRevision: 2,
      identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "AA:BB", sensorIndex: 0 } },
      status: { kind: "Active", status: "Ok" },
      tps: 100,
      rotationDeg: [45, 90, 0],
      continuousCalibrationLocked: false,
    }],
    removedTrackers: [],
  });
  expect(velocity.velocity("0:1")).toBeGreaterThan(0);

  // Minimizing clears glow and ignores background pose jumps; restoring rebaselines cleanly.
  visible = false;
  pushOverview({
    initial: false,
    updatedTrackers: [{
      key: { slot: 0, generation: 1 },
      rowRevision: 3,
      identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "AA:BB", sensorIndex: 0 } },
      status: { kind: "Active", status: "Ok" },
      tps: 100,
      rotationDeg: [0, 180, 0],
      continuousCalibrationLocked: false,
    }],
    removedTrackers: [],
  });
  expect(velocity.velocity("0:1")).toBe(0);

  visible = true;
  pushOverview({
    initial: false,
    updatedTrackers: [{
      key: { slot: 0, generation: 1 },
      rowRevision: 4,
      identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "AA:BB", sensorIndex: 0 } },
      status: { kind: "Active", status: "Ok" },
      tps: 100,
      rotationDeg: [0, 180, 0],
      continuousCalibrationLocked: false,
    }],
    removedTrackers: [],
  });
  expect(velocity.velocity("0:1")).toBe(0);
  store.dispose();
});
