import { signal, View } from "nsh";
import { expect, open, test } from "nsh/test";
import { getPlatformCapabilities } from "../../lib/platformCapabilities";
import { registerDevicesWorkspaceTab, unregisterPluginByOwner } from "../../lib/plugins";
import { CHECKLIST_STEPS, createRouter, type ChecklistDetails, type ChecklistStepId } from "../../store";
import { createTestStore } from "../../test/fixtures/engineStore";
import type { GameOffsets, SettingsBackend } from "../settings";
import { createChecklistCollapseState, readChecklist, setSessionMute, type ChecklistCompletion } from "./checklist";

test("an unregistered SteamVR restart protocol leaves the driver enabled and explains the manual step", async () => {
  const notices: string[] = [];
  const app = await open("../../test/fixtures/sidebarAutoCollapse.tsx", {
    width: 1280, height: 900, platform: "windows", reducedMotion: true,
    host: { params: { locale: "en", driverDisabled: true } },
    modules: {
      "nsh/base": {
        "AlertDialog.show": async ({ description }: { description: string }) => {
          notices.push(description);
          return { action: "close", value: null };
        },
      },
    },
  });
  await app.failOpenUrls("vrmonitor://restartsystem");
  await app.host.send("checklistBits", 1 << 12);
  await app.press("role:button[Enable driver]");
  await app.waitFor("role:button[Launch SteamVR]");
  expect(app.openedUrls()).toEqual(["vrmonitor://restartsystem"]);
  expect(notices).toEqual(["Driver enabled. Start SteamVR manually, or restart it if it’s already running."]);
  await app.failOpenUrls("steam://run/250820");
  await app.press("role:button[Launch SteamVR]");
  await app.waitFor("text:Couldn't run this action.");
});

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
  // Valid ALWAYS step (MOUNTING_CALIBRATION) stays visible as clear and uses mounting-calibration fix kind.
  const mountRow = report1.active.find((r) => r.step.id === CHECKLIST_STEPS.MOUNTING_CALIBRATION);
  expect(mountRow?.status).toBe("clear");
  expect(mountRow?.step.fix).toEqual({ kind: "mounting-calibration", label: "reset-mounting" });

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

const offsets: GameOffsets = {
  enabled: true, proportionsEnabled: true, pointsEnabled: true, footAnchor: "ankle",
  armPercent: 100, elbowShiftCm: 0, kneeShiftCm: 0, legPercent: 100,
  ankleHeightCm: 0, ankleShiftCm: 0, ankleMode: "skeleton",
  torsoPercent: 100, chestShiftCm: 0, shoulderPercent: 100, hipPercent: 100,
  hipAnchor: "legs", chestAnchor: "upper", chestRotationPercent: 0,
  points: Array.from({ length: 8 }, () => ({ up: 0, forward: 0 })),
};

test("body estimates stay optional, can be muted independently of desktop checks and clear after setup", () => {
  const { store, pushOverview } = createTestStore();
  const router = createRouter("/");
  pushOverview({
    initial: true, revisions: { accepted: 1, applied: 1, durable: 1 },
    checklistBits: (1 << 15) | (1 << 4), updatedTrackers: [], removedTrackers: [],
  });
  const props = { store, router };
  const report = readChecklist(props);
  const id = CHECKLIST_STEPS.BODY_PROPORTIONS_UNCONFIGURED;
  const body = report.active.find((row) => row.step.id === id)!;
  expect(body.status).toBe("warning");
  expect(report.next?.step.id).toBe(CHECKLIST_STEPS.FULL_RESET);
  expect(report.remaining).toBe(2);
  const muted = readChecklist({ ...props, persistentMutedSteps: () => new Set([id]) });
  expect(muted.remaining).toBe(1);
  expect(muted.muted[0]?.mute).toBe("persistent");
  setSessionMute(store, body.step, true);
  pushOverview({ initial: false, checklistBits: (1 << 14) | (1 << 15), updatedTrackers: [], removedTrackers: [] });
  const desktop = readChecklist({ ...props, capabilities: getPlatformCapabilities("windows") });
  expect(desktop.next?.step.id).toBe("steamvr-osc-trackers");
  expect(desktop.remaining).toBe(1);
  setSessionMute(store, body.step, false);
  pushOverview({ initial: false, checklistBits: 0, updatedTrackers: [], removedTrackers: [] });
  expect(readChecklist(props).active.some((row) => row.step.id === id)).toBe(false);
  store.dispose();
});

const layersOff = { ...offsets, proportionsEnabled: false, pointsEnabled: false };

test("no game output is optional even after adjusting offsets, but disabling both layers still warns", () => {
  const { store, pushOverview } = createTestStore();
  pushOverview({
    initial: true, revisions: { accepted: 1, applied: 1, durable: 1 },
    checklistBits: 0, updatedTrackers: [], removedTrackers: [],
  });
  const props = { store, router: createRouter("/"), capabilities: getPlatformCapabilities("windows") };
  const settings: SettingsBackend = { gameOffsets: () => offsets, routing: () => ({}) };
  const report = () => readChecklist({ ...props, settings });
  expect(report().remaining).toBe(0);
  settings.gameOffsets = () => ({ ...offsets, legPercent: 105 });
  settings.routing = () => ({ Hip: { vmc: "required" } });
  expect(report().remaining).toBe(0);
  settings.gameOffsets = () => layersOff;
  const warning = report().next!;
  expect(warning.status).toBe("warning");
  expect(warning.step.id).toBe("game-offsets-misconfigured");
  expect(warning.step.persistentId).toBeUndefined();
  expect(report().required).toBe(false);
  setSessionMute(store, warning.step, true);
  expect(report().remaining).toBe(0);
  expect(report().muted[0]?.mute).toBe("session");
  setSessionMute(store, warning.step, false);
  settings.gameOffsets = () => ({ ...layersOff, enabled: false });
  expect(report().remaining).toBe(0);
  store.dispose();
});

const proportionsFixture = "./fixtures/proportions.tsx";
const checklistWindow = { width: 1100, height: 980, platform: "windows" as const, reducedMotion: true };

test("sidebar fixes leave wizard mode and acknowledging a game change allows the next reminder", async () => {
  const app = await open(proportionsFixture, { ...checklistWindow, host: { params: { surface: "sidebar" } } });
  await app.press("id:checklist-fix-16");
  expect(app.texts()).toContain("/onboarding/body-proportions/scaled alone=true muted=");
  await app.host.send("changed", true);
  const dismiss = "id:checklist-sidebar-ignore-game-offsets-recalibrate-needed";
  await app.press(dismiss);
  expect(app.shows(dismiss)).toBe(false);
  await app.host.send("changed", true);
  await app.waitFor(dismiss);
  await app.press("id:checklist-fix-game-offsets-recalibrate-needed");
  expect(app.texts()).toContain("/onboarding/body-proportions/game-offsets alone=true muted=");
});

test("checklist page persists only the height mute and opens game offsets standalone", async () => {
  const app = await open(proportionsFixture, { ...checklistWindow, host: { params: { surface: "page" } } });
  await app.press("id:checklist-persistent-mute-16");
  expect(app.texts()).toContain("/onboarding/home alone=false muted=16");
  expect(app.shows("id:checklist-fix-16")).toBe(false);
  await app.host.send("offsets", layersOff);
  await app.press("id:checklist-fix-game-offsets-misconfigured");
  expect(app.texts()).toContain("/onboarding/body-proportions/game-offsets alone=true muted=16");
  await app.press("id:checklist-session-mute-game-offsets-misconfigured");
  expect(app.shows("id:checklist-fix-game-offsets-misconfigured")).toBe(false);
  expect(app.texts()).toContain("/onboarding/body-proportions/game-offsets alone=true muted=16");
});

test("VR Mode counts active game warnings without counting a muted height estimate", async () => {
  const app = await open(proportionsFixture, { ...checklistWindow, host: { params: { surface: "vr" } } });
  const badge = "id:vr-mode-checklist-warning";
  await app.waitFor(badge);
  await app.host.send("mute", CHECKLIST_STEPS.BODY_PROPORTIONS_UNCONFIGURED);
  expect(app.shows(badge)).toBe(false);
  await app.host.send("offsets", layersOff);
  await app.waitFor(`${badge} >> text:1`);
  await app.host.send("changed", true);
  await app.waitFor(`${badge} >> text:2`);
});

test("checklist settings links directly to the affected proportions workspace", async () => {
  const app = await open(proportionsFixture, { ...checklistWindow, host: { params: { surface: "settings" } } });
  await app.waitFor("id:checklist-fix-16");
  await app.host.send("offsets", layersOff);
  await app.press("id:checklist-fix-game-offsets-misconfigured");
  expect(app.texts()).toContain("/onboarding/body-proportions/game-offsets alone=true muted=");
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

test("readChecklist stays in checking while host checklist probe is pending even after acceptedRevision arrives", () => {
  const { store, pushOverview } = createTestStore();
  const router = createRouter("/");
  const autoChanges: boolean[] = [];
  const ctrl = createChecklistCollapseState(
    () => readChecklist({ store, router }).completion,
    (next) => autoChanges.push(next),
  );

  // Initial engine snapshot arrives before host checklist observer completes: bits=0, checking=true.
  pushOverview({
    initial: true,
    revisions: { accepted: 0, applied: 0, durable: 0 },
    checklistBits: 0,
    checklistChecking: true,
    updatedTrackers: [],
    removedTrackers: [],
  });
  expect(readChecklist({ store, router }).checking).toBe(true);
  expect(readChecklist({ store, router }).completion).toBe("checking");
  expect(ctrl.collapsed()).toBe(false);

  // Host probe resolves with STEAMVR_DISCONNECTED -> goes straight to incomplete without ever collapsing.
  pushOverview({
    initial: false,
    checklistBits: 1 << 12,
    checklistChecking: false,
    updatedTrackers: [],
    removedTrackers: [],
  });
  expect(readChecklist({ store, router }).checking).toBe(false);
  expect(readChecklist({ store, router }).completion).toBe("incomplete");
  expect(ctrl.collapsed()).toBe(false);
  expect(autoChanges).toEqual([]);

  // Clearing all steps afterward collapses once.
  pushOverview({
    initial: false,
    checklistBits: 0,
    updatedTrackers: [],
    removedTrackers: [],
  });
  expect(readChecklist({ store, router }).completion).toBe("complete");
  expect(ctrl.collapsed()).toBe(true);
  expect(autoChanges).toEqual([true]);

  store.dispose();
});

test("readChecklist omits CONTINUOUS_CALIBRATION_CONFIGURED even if bit 1 << 9 is set or muted", () => {
  const { store, pushOverview } = createTestStore();
  const router = createRouter("/");
  const ccBit = 1 << 9;
  pushOverview({
    initial: true,
    revisions: { accepted: 1, applied: 1, durable: 1 },
    checklistBits: ccBit,
    updatedTrackers: [],
    removedTrackers: [],
  });
  const details: ChecklistDetails = {
    enabledBits: ccBit,
    pendingBits: ccBit,
    publicAdapters: [],
    affectedTrackers: {},
    steamVr: {
      driverConnected: true,
      driverInstalled: true,
      driverBlockedBySafeMode: false,
      driverEnabled: true,
    },
    standableInstalled: false,
  };

  for (const persistentMuted of [
    new Set<ChecklistStepId>(),
    new Set<ChecklistStepId>([CHECKLIST_STEPS.CONTINUOUS_CALIBRATION_CONFIGURED]),
  ]) {
    const report = readChecklist({
      store,
      router,
      details: () => details,
      persistentMutedSteps: () => persistentMuted,
    });
    expect(report.active.some((r) => r.step.id === CHECKLIST_STEPS.CONTINUOUS_CALIBRATION_CONFIGURED)).toBe(false);
    expect(report.muted.some((r) => r.step.id === CHECKLIST_STEPS.CONTINUOUS_CALIBRATION_CONFIGURED)).toBe(false);
    expect(report.remaining).toBe(0);
    expect(report.next).toBeUndefined();
    expect(report.completion).toBe("complete");
  }

  store.dispose();
});

test("TRACKERS_REST_CALIBRATION gates its /devices/calibration fix route on visible calibration tab availability", () => {
  const { store, pushOverview } = createTestStore();
  const router = createRouter("/");
  pushOverview({
    initial: true,
    revisions: { accepted: 1, applied: 1, durable: 1 },
    checklistBits: 1 << 3,
    updatedTrackers: [],
    removedTrackers: [],
  });

  const owner = "test.checklist.cal";
  const tabVisible = signal(true);
  try {
    // Without a registered calibration workspace tab, the dead /devices/calibration fix is omitted.
    const withoutTab = readChecklist({ store, router }).active.find(
      (r) => r.step.id === CHECKLIST_STEPS.TRACKERS_REST_CALIBRATION,
    );
    expect(withoutTab?.step.fix).toBeUndefined();

    // Registering a visible calibration tab exposes the /devices/calibration route fix reactively.
    registerDevicesWorkspaceTab({
      id: `${owner}.calibration`,
      pluginId: owner,
      value: "calibration",
      label: "Calibration",
      visible: () => tabVisible(),
      render: () => <View />,
    });
    const withTab = readChecklist({ store, router }).active.find(
      (r) => r.step.id === CHECKLIST_STEPS.TRACKERS_REST_CALIBRATION,
    );
    expect(withTab?.step.fix).toEqual({
      kind: "route",
      label: "devices-tab-calibration",
      route: "/devices/calibration",
    });

    // Hiding the calibration tab removes the fix again.
    tabVisible.set(false);
    const hiddenTab = readChecklist({ store, router }).active.find(
      (r) => r.step.id === CHECKLIST_STEPS.TRACKERS_REST_CALIBRATION,
    );
    expect(hiddenTab?.step.fix).toBeUndefined();
  } finally {
    unregisterPluginByOwner(owner);
    store.dispose();
  }
});
