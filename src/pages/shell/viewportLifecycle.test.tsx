import { expect, open, test } from "nsh/test";
import { isWindowForeground, isWindowSurfaceVisible } from "../../desktop";
import { createTrackerVelocityTracker } from "../../lib/trackerVelocity";
import { CHECKLIST_STEPS } from "../../store";
import { createTestStore } from "../../test/fixtures/engineStore";
import { roundBoneOffset } from "../tracker/TrackerDetailPage";

test("desktop Sidebar unmounts and remounts 3D preview cleanly when eye toggle is pressed", async () => {
  const app = await open("../../test/fixtures/configuredApp.tsx", { width: 1280, height: 800 });
  await app.waitFor("id:checklist-toggle");
  await app.waitFor("id:sidebar-skeleton-panel");
  const expandedHeight = app.layout("id:sidebar-skeleton-panel")!.height;
  expect(app.shows("id:sidebar-pause")).toBe(true);

  await app.press("id:checklist-toggle");
  await app.waitUntil(() => (app.layout("id:sidebar-skeleton-panel")?.height ?? 0) > expandedHeight + 20);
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

test("desktop Sidebar auto-collapses checklist while keeping 3D preview and mocap controls mounted", async () => {
  const app = await open("../../test/fixtures/sidebarAutoCollapse.tsx", {
    width: 1280,
    height: 800,
    platform: "linux",
    host: {},
  });
  // Starts with zero pending checklist items -> auto-collapsed with full-height 3D view visible.
  await app.waitFor("id:sidebar-skeleton-panel");
  expect(app.shows("id:mock-3d-view")).toBe(true);
  const collapsedHeight = app.layout("id:sidebar-skeleton-panel")!.height;

  // Required step appearing (FULL_RESET = 1 << 4) auto-expands checklist while keeping 3D view + Pause mounted below.
  await app.host.send("checklistBits", 1 << 4);
  await app.waitFor(`id:checklist-fix-${CHECKLIST_STEPS.FULL_RESET}`);
  expect(app.shows("id:sidebar-skeleton-panel")).toBe(true);
  expect(app.shows("id:mock-3d-view")).toBe(true);
  expect(app.shows("id:sidebar-pause")).toBe(true);
  const checklistRect = app.layout("id:checklist-sidebar")!;
  const skeletonRect = app.layout("id:sidebar-skeleton-panel")!;
  expect(skeletonRect.y).toBeGreaterThanOrEqual(checklistRect.y + checklistRect.height - 1);
  expect(skeletonRect.height).toBeLessThan(collapsedHeight);

  // Clearing the step auto-collapses checklist and restores full 3D view height without remounting.
  await app.host.send("checklistBits", 0);
  await app.waitUntil(() => (app.layout("id:sidebar-skeleton-panel")?.height ?? 0) >= collapsedHeight - 2);
  expect(app.shows("id:mock-3d-view")).toBe(true);
  expect(app.shows("text:skeleton-mounts=1")).toBe(true);

  const dual = 1 << 14;
  await app.host.send("checklistBits", dual);
  await app.waitFor("id:checklist-fix-steamvr-osc-trackers");
  await app.press("id:checklist-toggle");
  await app.waitUntil(() => !app.shows("id:checklist-fix-steamvr-osc-trackers"));
  expect(app.shows("id:sidebar-skeleton-panel")).toBe(true);
  await app.host.send("checklistBits", dual | (1 << 9));
  expect(app.shows("id:checklist-fix-steamvr-osc-trackers")).toBe(false);
  await app.host.send("checklistBits", 0);
  await app.host.send("checklistBits", dual);
  await app.waitFor("id:checklist-sidebar-ignore-steamvr-osc-trackers");
  await app.press("id:checklist-sidebar-ignore-steamvr-osc-trackers");
  await app.waitUntil(() => !app.shows("id:checklist-sidebar-ignore-steamvr-osc-trackers"));
  await app.host.send("checklistBits", 0);

  // User can manually expand while complete and keep that toggle across route navigation while 3D stays mounted.
  await app.press("id:checklist-toggle");
  await app.waitUntil(() => (app.layout("id:sidebar-skeleton-panel")?.height ?? 0) < collapsedHeight - 20);
  await app.host.send("navigate", "/settings");
  await app.waitUntil(() => !app.shows("id:sidebar"));
  await app.host.send("navigate", "/");
  await app.waitFor("id:sidebar");
  expect(app.layout("id:sidebar-skeleton-panel")!.height).toBeLessThan(collapsedHeight - 20);

  // Session-ignoring the last pending step (TRACKERS_REST_CALIBRATION = 1 << 3) auto-collapses checklist.
  await app.host.send("checklistBits", 1 << 3);
  await app.waitFor(`id:checklist-sidebar-ignore-${CHECKLIST_STEPS.TRACKERS_REST_CALIBRATION}`);
  await app.press(`id:checklist-sidebar-ignore-${CHECKLIST_STEPS.TRACKERS_REST_CALIBRATION}`);
  await app.waitUntil(() => !app.shows(`id:checklist-sidebar-ignore-${CHECKLIST_STEPS.TRACKERS_REST_CALIBRATION}`));
  expect(app.shows("id:sidebar-skeleton-panel")).toBe(true);
  expect(app.shows("id:mock-3d-view")).toBe(true);
});

test("desktop Sidebar does not mount 3D preview before initial host checklist probe completes", async () => {
  const app = await open("../../test/fixtures/sidebarAutoCollapse.tsx", {
    width: 1280,
    height: 800,
    platform: "linux",
    host: { params: { startChecking: true } },
  });
  await app.waitFor("id:checklist-sidebar");
  expect(app.shows("id:sidebar-skeleton-panel")).toBe(false);
  expect(app.shows("id:mock-3d-view")).toBe(false);
  expect(app.shows("text:skeleton-mounts=0")).toBe(true);

  // Host probe finishes with STEAMVR_DISCONNECTED -> checklist renders expanded and 3D preview mounts cleanly once below it.
  await app.host.send("checklistUpdate", { bits: 1 << 12, checking: false });
  await app.waitFor(`id:checklist-sidebar-ignore-${CHECKLIST_STEPS.STEAMVR_DISCONNECTED}`);
  await app.waitFor("id:sidebar-skeleton-panel");
  expect(app.shows("id:mock-3d-view")).toBe(true);
  await app.waitFor("text:skeleton-mounts=1");

  // Once all checklist steps clear, checklist collapses without remounting the 3D preview.
  await app.host.send("checklistUpdate", { bits: 0, checking: false });
  await app.waitUntil(() => !app.shows(`id:checklist-sidebar-ignore-${CHECKLIST_STEPS.STEAMVR_DISCONNECTED}`));
  expect(app.shows("id:sidebar-skeleton-panel")).toBe(true);
  expect(app.shows("id:mock-3d-view")).toBe(true);
  expect(app.shows("text:skeleton-mounts=1")).toBe(true);
});

test("scaled and manual body proportions viewports unmount on background and rebind Reset Camera on restore", async () => {
  const app = await open("../../test/fixtures/configuredApp.tsx", { width: 1280, height: 800 });
  await app.waitFor("id:nav-/onboarding/body-proportions/scaled");
  await app.press("id:nav-/onboarding/body-proportions/scaled");
  await app.waitFor("id:viewport-skeleton-scaled");

  await app.setLifecycle("background");
  expect(app.shows("id:viewport-skeleton-scaled")).toBe(false);
  await app.setLifecycle("active");
  await app.waitFor("id:viewport-skeleton-scaled");
  await app.press("id:scaled-reset-camera");
  expect(app.shows("id:viewport-skeleton-scaled")).toBe(true);

  await app.press("id:proportions-tab-manual");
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
