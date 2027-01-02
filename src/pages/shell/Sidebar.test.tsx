import { expect, open, test } from "nsh/test";
import { createTestStore } from "../../test/fixtures/engineStore";
import {
  PROPORTIONS_PREVIEW_MAX_WIDTH,
  PROPORTIONS_PREVIEW_MIN_WIDTH,
  SETTINGS_SIDEBAR_MAX_WIDTH,
  SETTINGS_SIDEBAR_MIN_WIDTH,
} from "../../ui";
import { createNativeSettingsBackend } from "../settings/liveSettingsBackend";
import {
  clampSidebarWidth,
  SIDEBAR_DEFAULT_WIDTH,
  SIDEBAR_MAX_WIDTH,
  SIDEBAR_MIN_WIDTH,
} from "./Sidebar";

test("clampSidebarWidth enforces min, max, and narrow-window main pane reserve", () => {
  expect(clampSidebarWidth(SIDEBAR_DEFAULT_WIDTH, 1280)).toBe(320);
  expect(clampSidebarWidth(400.6, 1280)).toBe(401);
  expect(clampSidebarWidth(120, 1280)).toBe(SIDEBAR_MIN_WIDTH);
  expect(clampSidebarWidth(960, 1400)).toBe(SIDEBAR_MAX_WIDTH);
  // 840px window reserves 480px for desktop nav + Home main pane -> max 360px sidebar.
  expect(clampSidebarWidth(600, 840)).toBe(360);
  // Below 760px total width, floor stays at SIDEBAR_MIN_WIDTH.
  expect(clampSidebarWidth(500, 700)).toBe(SIDEBAR_MIN_WIDTH);
  // Missing or non-finite window width falls back to SIDEBAR_MAX_WIDTH; non-finite request uses default.
  expect(clampSidebarWidth(500, 0)).toBe(500);
  expect(clampSidebarWidth(900, Number.NaN)).toBe(SIDEBAR_MAX_WIDTH);
  expect(clampSidebarWidth(Number.NaN, 1280)).toBe(SIDEBAR_DEFAULT_WIDTH);
});

test("desktop Home sidebar resizes by drag, keyboard, and double-click reset, and hides/shows cleanly", async () => {
  const app = await open("../../test/fixtures/configuredApp.tsx", {
    width: 1280,
    height: 800,
    platform: "linux",
    reducedMotion: true,
  });
  await app.waitFor("id:sidebar");
  await app.waitFor("id:sidebar-resize-handle");
  await app.waitFor("id:home-sidebar-toggle");

  const initialSidebar = app.layout("id:sidebar")!;
  const initialHandle = app.layout("id:sidebar-resize-handle")!;
  const initialHome = app.layout("id:home-page")!;
  expect(initialSidebar.width).toBe(SIDEBAR_DEFAULT_WIDTH);
  expect(initialHandle.width).toBe(8);
  expect(initialHandle.x).toBeGreaterThan(initialHome.x + initialHome.width - 1);
  expect(initialSidebar.x).toBe(initialHandle.x + initialHandle.width);

  // Dragging left widens the right sidebar in LTR.
  await app.drag("id:sidebar-resize-handle", { x: -80, y: 0 });
  const widenedWidth = app.layout("id:sidebar")!.width;
  expect(widenedWidth).toBeGreaterThan(SIDEBAR_DEFAULT_WIDTH + 60);

  // Dragging right narrows it back.
  await app.drag("id:sidebar-resize-handle", { x: 40, y: 0 });
  const narrowedWidth = app.layout("id:sidebar")!.width;
  expect(narrowedWidth).toBeLessThan(widenedWidth - 20);

  // Focus handle and adjust with ArrowLeft (+16px), ArrowRight (-16px), and Home (reset to 320px).
  await app.press("id:sidebar-resize-handle");
  await app.keyboard.press("left");
  expect(app.layout("id:sidebar")!.width).toBe(narrowedWidth + 16);
  await app.keyboard.press("right");
  expect(app.layout("id:sidebar")!.width).toBe(narrowedWidth);
  await app.keyboard.press("home");
  expect(app.layout("id:sidebar")!.width).toBe(SIDEBAR_DEFAULT_WIDTH);

  // Double-click resets after keyboard widening.
  await app.keyboard.press("left");
  expect(app.layout("id:sidebar")!.width).toBe(SIDEBAR_DEFAULT_WIDTH + 16);
  await app.press("id:sidebar-resize-handle");
  await app.press("id:sidebar-resize-handle");
  expect(app.layout("id:sidebar")!.width).toBe(SIDEBAR_DEFAULT_WIDTH);

  // Hide sidebar: both sidebar and handle unmount, and Home expands to fill the space.
  await app.press("id:home-sidebar-toggle");
  await app.waitUntil(() => !app.shows("id:sidebar"));
  expect(app.shows("id:sidebar-resize-handle")).toBe(false);
  expect(app.layout("id:home-page")!.width).toBeGreaterThan(initialHome.width + 280);

  // Show sidebar again: sidebar and handle remount cleanly.
  await app.press("id:home-sidebar-toggle");
  await app.waitFor("id:sidebar");
  expect(app.shows("id:sidebar-resize-handle")).toBe(true);
  expect(app.layout("id:sidebar")!.width).toBe(SIDEBAR_DEFAULT_WIDTH);
});

test("RTL desktop Home sidebar sits on the left and widens when dragged right", async () => {
  const app = await open("../../test/fixtures/configuredApp.tsx", {
    width: 1280,
    height: 800,
    platform: "linux",
    reducedMotion: true,
    host: { params: { uiLocale: "ar" } },
  });
  await app.waitFor("id:sidebar");
  await app.waitFor("id:sidebar-resize-handle");
  await app.waitUntil(() => app.layout("id:sidebar")!.x < app.layout("id:home-page")!.x);

  const initialWidth = app.layout("id:sidebar")!.width;
  await app.drag("id:sidebar-resize-handle", { x: 60, y: 0 });
  const widenedWidth = app.layout("id:sidebar")!.width;
  expect(widenedWidth).toBeGreaterThan(initialWidth + 40);

  await app.press("id:sidebar-resize-handle");
  await app.keyboard.press("right");
  expect(app.layout("id:sidebar")!.width).toBe(widenedWidth + 16);
  await app.keyboard.press("left");
  expect(app.layout("id:sidebar")!.width).toBe(widenedWidth);
});

test("liveSettingsBackend persists homeSidebarVisible and clamps pane widths", async () => {
  const { store } = createTestStore();
  let storedPrefs: Record<string, unknown> = {
    homeSidebarWidth: 120,
    settingsSidebarWidth: 80,
    proportionsPreviewWidth: 100,
  };
  const backend = createNativeSettingsBackend({
    store,
    getPreferences: () => storedPrefs,
    setPreference: (key, value) => {
      storedPrefs = { ...storedPrefs, [key]: value };
      return storedPrefs;
    },
    getEngineSettings: () => ({ values: {}, profiles: { settings: ["default"], user: ["default"] }, mutedChecklist: [] }),
    setEngineSetting: () => ({ values: {}, profiles: { settings: ["default"], user: ["default"] }, mutedChecklist: [] }),
    createProfile: () => ({}),
    deleteProfile: () => ({}),
    setChecklistMuted: () => ({}),
    readRawConfig: () => "{}",
  });

  expect(backend.values?.()?.homeSidebarVisible).toBe(true);
  expect(backend.values?.()?.homeSidebarLayout).toBe("split");
  expect(backend.values?.()?.skeletonPreviewHeightVisible).toBe(true);
  expect(backend.values?.()?.homeSidebarWidth).toBe(SIDEBAR_MIN_WIDTH);
  expect(backend.values?.()?.settingsSidebarWidth).toBe(SETTINGS_SIDEBAR_MIN_WIDTH);
  expect(backend.values?.()?.proportionsPreviewWidth).toBe(PROPORTIONS_PREVIEW_MIN_WIDTH);

  await backend.set!("homeSidebarVisible", false, 1);
  await backend.set!("homeSidebarLayout", "full", 1);
  await backend.set!("skeletonPreviewHeightVisible", false, 1);
  await backend.set!("homeSidebarWidth", 460, 1);
  await backend.set!("settingsSidebarWidth", 300, 1);
  await backend.set!("proportionsPreviewWidth", 510, 1);
  expect(backend.values?.()?.homeSidebarVisible).toBe(false);
  expect(backend.values?.()?.homeSidebarLayout).toBe("full");
  expect(backend.values?.()?.skeletonPreviewHeightVisible).toBe(false);
  expect(backend.values?.()?.homeSidebarWidth).toBe(460);
  expect(backend.values?.()?.settingsSidebarWidth).toBe(300);
  expect(backend.values?.()?.proportionsPreviewWidth).toBe(510);
  expect(storedPrefs.homeSidebarVisible).toBe(false);
  expect(storedPrefs.homeSidebarLayout).toBe("full");
  expect(storedPrefs.skeletonPreviewHeightVisible).toBe(false);
  expect(storedPrefs.homeSidebarWidth).toBe(460);
  expect(storedPrefs.settingsSidebarWidth).toBe(300);
  expect(storedPrefs.proportionsPreviewWidth).toBe(510);

  await backend.set!("homeSidebarWidth", 950, 1);
  await backend.set!("settingsSidebarWidth", 950, 1);
  await backend.set!("proportionsPreviewWidth", 950, 1);
  expect(backend.values?.()?.homeSidebarWidth).toBe(SIDEBAR_MAX_WIDTH);
  expect(backend.values?.()?.settingsSidebarWidth).toBe(SETTINGS_SIDEBAR_MAX_WIDTH);
  expect(backend.values?.()?.proportionsPreviewWidth).toBe(PROPORTIONS_PREVIEW_MAX_WIDTH);
  expect(storedPrefs.homeSidebarWidth).toBe(SIDEBAR_MAX_WIDTH);
  expect(storedPrefs.settingsSidebarWidth).toBe(SETTINGS_SIDEBAR_MAX_WIDTH);
  expect(storedPrefs.proportionsPreviewWidth).toBe(PROPORTIONS_PREVIEW_MAX_WIDTH);
  store.dispose();
});

test("Home sidebar layout switches between 50/50 split and full-panel mode, and preview height badge toggles cleanly", async () => {
  const app = await open("../../test/fixtures/configuredApp.tsx", {
    width: 1280,
    height: 800,
    platform: "linux",
    reducedMotion: true,
    host: { params: { uiLocale: "en" } },
  });
  await app.waitFor("id:sidebar");
  await app.waitFor("id:checklist-sidebar");
  await app.waitFor("id:sidebar-skeleton-panel");
  await app.waitFor("id:sidebar-height-pill");

  // Default 50/50 split shows both expanded checklist and 3D preview side-by-side vertically.
  const splitSidebar = app.layout("id:sidebar")!;
  const splitChecklist = app.layout("id:checklist-sidebar")!;
  const splitPreview = app.layout("id:sidebar-skeleton-panel")!;
  expect(splitChecklist.height).toBeLessThanOrEqual(splitSidebar.height * 0.55);
  expect(splitPreview.height).toBeGreaterThan(200);

  // Open Home Display Settings, switch to full-panel mode and hide the 3D preview height badge.
  await app.press("id:home-display-settings");
  await app.waitFor("label:Right panel layout");
  await app.press("label:Right panel layout");
  await app.press("Full panel (expand active)");
  await app.press("label:Show height in 3D preview");
  await app.press("id:home-settings-close");

  // In full-panel mode with expanded checklist, checklist takes full height and 3D preview unmounts.
  await app.waitUntil(() => !app.shows("id:sidebar-skeleton-panel"));
  const fullChecklist = app.layout("id:checklist-sidebar")!;
  expect(fullChecklist.height).toBeGreaterThan(splitSidebar.height * 0.8);

  // Collapsing the checklist reveals the full-height 3D preview without the height pill, keeping top-right controls aligned right.
  await app.press("id:checklist-toggle");
  await app.waitFor("id:sidebar-skeleton-panel");
  const fullPreview = app.layout("id:sidebar-skeleton-panel")!;
  expect(fullPreview.height).toBeGreaterThan(splitPreview.height + 150);
  expect(app.shows("id:sidebar-height-pill")).toBe(false);
  const togglePreviewBtn = app.layout("id:sidebar-toggle-preview")!;
  expect(togglePreviewBtn.x + togglePreviewBtn.width).toBeGreaterThan(fullPreview.x + fullPreview.width - 32);

  // Switch back to 50/50 split and re-enable preview height badge.
  await app.press("id:home-display-settings");
  await app.waitFor("label:Right panel layout");
  await app.press("label:Right panel layout");
  await app.press("Split (50/50)");
  await app.press("label:Show height in 3D preview");
  await app.press("id:home-settings-close");
  await app.press("id:checklist-toggle");
  await app.waitFor("id:sidebar-skeleton-panel");
  await app.waitFor("id:sidebar-height-pill");
});
