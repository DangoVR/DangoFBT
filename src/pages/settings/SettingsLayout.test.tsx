import { NativeI18n } from "dangofbt-native";
import { expect, open, test, type AccessibilityNode } from "nsh/test";
import { getPlatformCapabilities } from "../../lib/platformCapabilities";
import {
  PROPORTIONS_PREVIEW_DEFAULT_WIDTH,
  SETTINGS_SIDEBAR_DEFAULT_WIDTH,
} from "../../ui";
import { getOrderedSettingsSections } from "./SettingsLayout";
import {
  createWheelOverscrollState,
  dampedPullOffset,
  EDGE_REACH_WHEEL_COOLDOWN_MS,
  MOUNT_WHEEL_COOLDOWN_MS,
  PULL_MAX_OFFSET_PX,
  pullProgressRatio,
  stepWheelOverscroll,
  TOUCH_DEADZONE_PX,
  TOUCH_TRIGGER_PX,
  WHEEL_BURST_CAP_PX,
  WHEEL_BURST_WINDOW_MS,
  WHEEL_DEADZONE_PX,
  WHEEL_ENGAGED_HOLD_PX,
  WHEEL_ENGAGED_IDLE_RESET_MS,
  WHEEL_EVENT_CAP_PX,
  WHEEL_IDLE_RESET_MS,
  WHEEL_SWITCH_REARM_GAP_MS,
  WHEEL_TRIGGER_PX,
  wheelIdleResetDelayMs,
} from "./settingsOverscroll";

function selectedLinks(node: AccessibilityNode): string[] {
  if (node.role === "link") return node.selected ? [node.name] : [];
  return node.children.flatMap(selectedLinks);
}

test("a settings refresh preserves unfinished text until the user submits it", async () => {
  const app = await open("./fixtures/mocap.tsx", { width: 1280, height: 1800, platform: "linux", host: {} });
  const address = `label:${NativeI18n.format("en", "settings-osc-vmc-network-address")}`;
  await app.clear(address);
  await app.type(address, "192.0.2.");
  await app.host.send("settings", { vmcHost: "127.0.0.2" });
  expect(app.value(address)).toBe("192.0.2.");
  await app.type(address, "43");
  await app.submit(address);
  await app.waitFor("text:events:1:vmcHost=192.0.2.43");

  await app.host.send("navigate", "/settings/appearance");
  const font = "id:appearance-fallback-font-input";
  await app.waitFor(font);
  await app.type(font, "Noto Sans");
  await app.host.send("settings", { fallbackFont: "Arial" });
  expect(app.value(font)).toBe("Noto Sans");
  await app.type(font, " CJK");
  await app.submit(font);
  await app.waitFor("text:events:1:vmcHost=192.0.2.43|1:fallbackFont=Noto Sans CJK");
});

test("reset discards a rejected VMC address without rewriting an already default host", async () => {
  const app = await open("./fixtures/mocap.tsx", { width: 1280, height: 1800, platform: "linux", host: {} });
  const address = "label:Network address";
  const reset = "label:Network address: Reset to default";
  await app.clear(address);
  await app.type(address, "192.0. 2.1");
  await app.submit(address);
  await app.waitFor("text:Invalid address");
  expect(app.value(address)).toBe("192.0. 2.1");
  await app.press(reset);
  expect(app.value(address)).toBe("127.0.0.1");
  expect(app.enabled(reset)).toBe(false);
  expect(app.shows("text:Invalid address")).toBe(false);
  await app.submit(address);
  expect(app.texts().find((text) => text.startsWith("events:"))).toBe("events:1:vmcHost=192.0. 2.1");
});

test("reset replaces a rejected VRChat address and persists the default", async () => {
  const app = await open("./fixtures/mocap.tsx", { width: 1280, height: 1800, platform: "linux", host: {} });
  await app.host.send("navigate", "/settings/osc/vrchat");
  const address = "label:Network address";
  await app.waitUntil(() => app.value(address) === "192.0.2.10");
  await app.clear(address);
  await app.type(address, "192.0. 2.1");
  await app.submit(address);
  await app.waitFor("text:Invalid address");
  await app.press("label:Network address: Reset to default");
  await app.waitFor("text:events:1:vrcHost=192.0. 2.1|1:vrcHost=127.0.0.1");
  expect(app.value(address)).toBe("127.0.0.1");
  expect(app.shows("text:Invalid address")).toBe(false);
});

test("a profile switch drops the rejected OSC draft before another submission", async () => {
  const app = await open("./fixtures/mocap.tsx", { width: 1280, height: 1800, platform: "linux", host: {} });
  const address = "label:Network address";
  await app.clear(address);
  await app.type(address, "192.0. 2.1");
  await app.submit(address);
  await app.waitFor("text:Invalid address");
  await app.host.send("vrchat");
  expect(app.value(address)).toBe("192.0.2.21");
  expect(app.shows("text:Invalid address")).toBe(false);
  await app.type(address, "1");
  await app.submit(address);
  await app.waitFor("text:events:1:vmcHost=192.0. 2.1|2:vmcHost=192.0.2.211");
});

test("a late OSC save rejection belongs to the previous profile", async () => {
  const app = await open("./fixtures/mocap.tsx", {
    width: 1280, height: 1800, platform: "linux", host: { params: { holdAddress: true } },
  });
  const address = "label:Network address";
  await app.clear(address);
  await app.type(address, "192.0.2.43");
  await app.submit(address);
  await app.waitFor("text:events:1:vmcHost=192.0.2.43");
  await app.host.send("vrchat");
  await app.host.send("release");
  await app.waitUntil(() => app.enabled(address));
  expect(app.value(address)).toBe("192.0.2.21");
  expect(app.shows("text:The active profile changed.")).toBe(false);
});

test("Bone Routing opens Game offsets in Body Proportions workspace and Settings omits standalone Game offsets", async () => {
  const app = await open("../../test/fixtures/configuredApp.tsx", { width: 1200, height: 1060, platform: "linux" });
  await app.press("id:nav-/settings");
  expect(app.accessibility("id:settings-nav--settings-game-offsets")).toBeNull();
  await app.press("id:settings-nav--settings-driver");
  await app.waitFor("id:controller-fallback-beta-badge");
  expect(app.shows("id:controller-fallback-beta-notice")).toBe(true);
  await app.press("id:settings-nav--settings-routing");
  await app.press("id:routing-game-offsets");
  await app.waitFor("id:body-proportions-game-offsets");
  expect(app.accessibility("id:proportions-tab-game-offsets")!.selected).toBe(true);
});

test("switching Settings pages keeps the scrolled link under the pointer", async () => {
  const app = await open("../../test/fixtures/configuredApp.tsx", {
    width: 1200,
    height: 760,
    platform: "macos",
  });
  const vmc = "id:settings-nav--settings-osc-vmc";
  const logs = "id:settings-nav--settings-logs";
  const background = (row: string) => app.viewStyle(row)!.backgroundColor;

  await app.waitFor("id:nav-/settings");
  await app.press("id:nav-/settings");
  await app.waitFor(vmc);
  const idle = background(vmc);
  await app.press(vmc);
  await app.waitFor("id:vmc-status-card");
  expect(app.accessibility(vmc)!.selected).toBe(true);

  // Put Logs where VMC was. If navigation remounts the Scroll at its top,
  // the stationary pointer will end up back over VMC after the click.
  const separation = app.layout(logs)!.y - app.layout(vmc)!.y;
  expect(separation).toBeGreaterThan(0);
  await app.scroll(vmc, separation);
  await app.hover(logs);
  const logsY = app.layout(logs)!.y;
  const highlight = background(logs);
  expect(highlight).not.toBe(idle);

  await app.press(logs);
  await app.wait(250); // Let the native hit test and any control transition settle without moving the mouse.
  expect(selectedLinks(app.accessibility("id:settings-layout")!)).toEqual([app.accessibility(logs)!.name]);
  expect(app.layout(logs)!.y).toBe(logsY); // Headless reports the scrolled position.
  expect(background(vmc)).toBe(idle);
  expect(background(logs)).toBe(highlight);

  await app.hover(vmc);
  expect(background(vmc)).toBe(highlight);
  expect(background(logs)).toBe(highlight); // Selected, no longer hovered.
  await app.hover("id:settings-sidebar-search");
  expect(background(vmc)).toBe(idle);
  expect(background(logs)).toBe(highlight);
});

test("compact Settings navigation uses dropdown below 800px and sidebar at 800px+", async () => {
  const compact = await open("../../test/fixtures/configuredApp.tsx", {
    width: 720,
    height: 760,
    platform: "linux",
  });
  await compact.waitFor("id:nav-/settings");
  await compact.press("id:nav-/settings");
  await compact.waitFor("id:settings-section-select");
  expect(compact.accessibility("id:settings-sidebar-search")).toBeNull();
  // Compact settings hides the duplicate heading because the top selector displays the section.
  expect(compact.accessibility("id:settings-section-heading")).toBeNull();
  // Overscroll hints stay hidden until actively pulling or scrolling past an edge.
  expect(compact.accessibility("id:settings-pull-prev-indicator")).toBeNull();
  expect(compact.accessibility("id:settings-pull-next-indicator")).toBeNull();
  expect(compact.accessibility("id:settings-overscroll-container")).not.toBeNull();

  // Navigating to Stay Aligned and Logs keeps both sections wrapped in the overscroll container.
  await compact.press("id:settings-section-next");
  await compact.press("id:settings-section-next");
  await compact.waitFor("id:settings-overscroll-container");
  expect(compact.accessibility("id:settings-pull-next-indicator")).toBeNull();

  const medium = await open("../../test/fixtures/configuredApp.tsx", {
    width: 840,
    height: 760,
    platform: "linux",
  });
  await medium.waitFor("id:nav-/settings");
  await medium.press("id:nav-/settings");
  await medium.waitFor("id:settings-sidebar-search");
  expect(medium.accessibility("id:settings-section-select")).toBeNull();
  expect(medium.accessibility("id:settings-section-heading")).not.toBeNull();
  expect(medium.accessibility("id:settings-pull-prev-indicator")).toBeNull();
  expect(medium.accessibility("id:settings-pull-next-indicator")).toBeNull();
});

test("settings wheel overscroll absorbs deadzone, resists 3 notches, and triggers on deliberate sustained pull", () => {
  const mountedAt = 1_000;
  const state = createWheelOverscrollState(mountedAt);
  const base = {
    deltaX: 0,
    deltaMode: "pixels" as const,
    atTop: true,
    atBottom: true,
    hasPrev: true,
    hasNext: true,
  };

  // Mount cooldown blocks leftover inertia right after switching sections.
  const tooEarly = stepWheelOverscroll(state, { ...base, deltaY: 120, nowMs: mountedAt + MOUNT_WHEEL_COOLDOWN_MS - 1 });
  expect(tooEarly.action).toBe("noop");
  expect(state.raw).toBe(0);

  // Small overscroll within deadzone accumulates without visual shift or progress.
  const t0 = mountedAt + MOUNT_WHEEL_COOLDOWN_MS + 10;
  const deadzoneStep = stepWheelOverscroll(state, { ...base, deltaY: WHEEL_DEADZONE_PX, nowMs: t0 });
  expect(deadzoneStep.action).toBe("update");
  if (deadzoneStep.action === "update") {
    expect(deadzoneStep.offset).toBe(0);
  }
  expect(pullProgressRatio(state.raw, WHEEL_TRIGGER_PX, WHEEL_DEADZONE_PX)).toBe(0);

  // Three standard 3-line wheel notches (~1 half-wheel swipe) must NOT trigger a section switch,
  // and engages the longer finger-reposition hold delay so a second swipe can complete it.
  const fresh = createWheelOverscrollState(mountedAt);
  for (let i = 0; i < 3; i++) {
    const res = stepWheelOverscroll(fresh, {
      ...base,
      deltaMode: "lines",
      deltaY: 3,
      nowMs: t0 + i * (WHEEL_BURST_WINDOW_MS + 20),
    });
    expect(res.action).toBe("update");
  }
  expect(fresh.raw).toBe(3 * WHEEL_EVENT_CAP_PX);
  expect(fresh.raw).toBeLessThan(WHEEL_TRIGGER_PX);
  expect(fresh.raw).toBeGreaterThanOrEqual(WHEEL_ENGAGED_HOLD_PX);
  expect(wheelIdleResetDelayMs(WHEEL_EVENT_CAP_PX)).toBe(WHEEL_IDLE_RESET_MS);
  expect(wheelIdleResetDelayMs(fresh.raw)).toBe(WHEEL_ENGAGED_IDLE_RESET_MS);

  // A second 3-notch half-wheel swipe after a natural 500ms finger-reposition pause finishes the switch.
  const secondSwipeStart = t0 + 3 * (WHEEL_BURST_WINDOW_MS + 20) + 500;
  expect(500).toBeLessThan(wheelIdleResetDelayMs(fresh.raw));
  let navigated = false;
  for (let i = 0; i < 3; i++) {
    const res = stepWheelOverscroll(fresh, {
      ...base,
      deltaMode: "lines",
      deltaY: 3,
      nowMs: secondSwipeStart + i * (WHEEL_BURST_WINDOW_MS + 20),
    });
    if (res.action === "navigate") {
      expect(res.dir).toBe("next");
      navigated = true;
      break;
    }
  }
  expect(navigated).toBe(true);
});

test("settings wheel overscroll enforces 50ms burst cap, edge cooldown, unwind, and stiffer touch damping", () => {
  const mountedAt = 0;
  const state = createWheelOverscrollState(mountedAt);
  state.bottomReachedAt = 1_000;
  const base = {
    deltaX: 0,
    deltaMode: "pixels" as const,
    atTop: false,
    atBottom: true,
    hasPrev: true,
    hasNext: true,
  };

  // Edge-reach cooldown absorbs momentum arriving at the bottom edge.
  const duringEdgeCooldown = stepWheelOverscroll(state, {
    ...base,
    deltaY: 80,
    nowMs: 1_000 + EDGE_REACH_WHEEL_COOLDOWN_MS - 10,
  });
  expect(duringEdgeCooldown.action).toBe("noop");
  expect(state.raw).toBe(0);

  // A 120Hz trackpad momentum burst inside one 50ms window is capped at WHEEL_BURST_CAP_PX.
  const burstStart = 1_000 + EDGE_REACH_WHEEL_COOLDOWN_MS + 10;
  for (let i = 0; i < 10; i++) {
    const res = stepWheelOverscroll(state, {
      ...base,
      deltaY: 50,
      nowMs: burstStart + i * 4,
    });
    expect(res.action).not.toBe("navigate");
  }
  expect(state.raw).toBe(WHEEL_BURST_CAP_PX);

  // Opposite-direction scroll unwinds active pull back to zero.
  const unwind1 = stepWheelOverscroll(state, { ...base, deltaY: -40, nowMs: burstStart + 60 });
  expect(unwind1.action).toBe("update");
  const unwind2 = stepWheelOverscroll(state, { ...base, deltaY: -40, nowMs: burstStart + 70 });
  expect(unwind2.action).toBe("reset");
  expect(state.raw).toBe(0);

  // Touch deadzone and stiffer damping curve stay below PULL_MAX_OFFSET_PX.
  expect(dampedPullOffset(TOUCH_DEADZONE_PX, TOUCH_TRIGGER_PX, TOUCH_DEADZONE_PX)).toBe(0);
  const atTrigger = dampedPullOffset(TOUCH_TRIGGER_PX, TOUCH_TRIGGER_PX, TOUCH_DEADZONE_PX);
  expect(atTrigger).toBeGreaterThan(0);
  expect(atTrigger).toBeLessThan(PULL_MAX_OFFSET_PX);
});

test("settings wheel overscroll isolates gestures after a switch until an idle gap occurs", () => {
  const mountedAt = 5_000;
  const base = {
    deltaX: 0,
    deltaMode: "pixels" as const,
    atTop: true,
    atBottom: true,
    hasPrev: true,
    hasNext: true,
  };

  // Multi-bucket (>300ms) inertial flick on a newly mounted section after a switch stays suppressed
  // even past MOUNT_WHEEL_COOLDOWN_MS as long as events arrive continuously (< WHEEL_IDLE_RESET_MS).
  const switchedState = createWheelOverscrollState(mountedAt, true);
  let t = mountedAt + 20;
  while (t <= mountedAt + MOUNT_WHEEL_COOLDOWN_MS + 400) {
    const res = stepWheelOverscroll(switchedState, { ...base, deltaY: 50, nowMs: t });
    expect(res.action).toBe("noop");
    expect(switchedState.raw).toBe(0);
    t += 40;
  }
  expect(switchedState.awaitingIdleAfterSwitch).toBe(true);

  // Once the user pauses for >= WHEEL_SWITCH_REARM_GAP_MS, a fresh gesture accumulates normally.
  const freshStart = t + WHEEL_SWITCH_REARM_GAP_MS;
  const firstFresh = stepWheelOverscroll(switchedState, { ...base, deltaY: 50, nowMs: freshStart });
  expect(switchedState.awaitingIdleAfterSwitch).toBe(false);
  expect(firstFresh.action).toBe("update");
  expect(switchedState.raw).toBe(50);

  // A 150ms multi-bucket burst is bounded by WHEEL_BURST_CAP_PX per 50ms window and requires >= 4 windows.
  const burstState = createWheelOverscrollState(0);
  const startMs = MOUNT_WHEEL_COOLDOWN_MS + 100;
  for (let windowIdx = 0; windowIdx < 3; windowIdx++) {
    const winT = startMs + windowIdx * (WHEEL_BURST_WINDOW_MS + 10);
    for (let j = 0; j < 6; j++) {
      const res = stepWheelOverscroll(burstState, { ...base, deltaY: 50, nowMs: winT + j * 5 });
      expect(res.action).not.toBe("navigate");
    }
  }
  expect(burstState.raw).toBe(3 * WHEEL_BURST_CAP_PX);
  expect(burstState.raw).toBeLessThan(WHEEL_TRIGGER_PX);
});

test("Settings navigation exposes updates on mobile and desktop but hides Remote receivers on iOS", () => {
  const desktopSections = getOrderedSettingsSections(getPlatformCapabilities("windows", "desktop"));
  const androidSections = getOrderedSettingsSections(getPlatformCapabilities("android", "phone"));
  const iosSections = getOrderedSettingsSections(getPlatformCapabilities("ios", "pad"));

  const trackersIdx = desktopSections.findIndex((item) => item.route === "/settings/trackers");
  expect(trackersIdx).toBeGreaterThanOrEqual(0);
  expect(desktopSections[trackersIdx + 1]?.route).toBe("/settings/remote-receivers");
  expect(androidSections.some((item) => item.route === "/settings/remote-receivers")).toBe(true);
  expect(iosSections.some((item) => item.route === "/settings/remote-receivers")).toBe(false);

  expect(desktopSections.find((item) => item.route === "/settings/about")?.titleKey).toBe("settings-sidebar-about_updates");
  expect(androidSections.find((item) => item.route === "/settings/about")?.titleKey).toBe("settings-sidebar-about_updates");
  expect(iosSections.find((item) => item.route === "/settings/about")?.titleKey).toBe("settings-sidebar-about_updates");

  expect(desktopSections.find((item) => item.route === "/settings/maintenance")?.titleKey).toBe("settings-sidebar-maintenance");
  expect(androidSections.find((item) => item.route === "/settings/maintenance")?.titleKey).toBe("settings-maintenance-backup-mobile_title");
  expect(iosSections.find((item) => item.route === "/settings/maintenance")?.titleKey).toBe("settings-maintenance-backup-mobile_title");
});

test("Settings sidebar opens Remote receivers as a standalone section and omits Continuous Calibration from ChecklistSettings", async () => {
  const app = await open("../../test/fixtures/configuredApp.tsx", {
    width: 1200,
    height: 900,
    platform: "linux",
  });
  await app.waitFor("id:nav-/settings");
  await app.press("id:nav-/settings");
  await app.waitFor("id:settings-nav--settings-remote-receivers");
  await app.press("id:settings-nav--settings-remote-receivers");
  await app.waitFor("id:remote-receivers-settings-page");
  expect(app.accessibility("id:settings-nav--settings-remote-receivers")?.selected).toBe(true);

  await app.press("id:settings-nav--settings-checklist");
  const fullResetStep = NativeI18n.format("en", "tracking_checklist-FULL_RESET");
  await app.waitFor(`id:settings-overscroll-container >> text:${fullResetStep}`);
  const ccStep = NativeI18n.format("en", "tracking_checklist-CONTINUOUS_CALIBRATION_CONFIGURED");
  expect(app.shows(`id:settings-overscroll-container >> text:${ccStep}`)).toBe(false);
});

test("Settings left sidebar and Body Proportions 3D preview resize by drag, keyboard, and reset, persisting across tabs", async () => {
  const app = await open("../../test/fixtures/configuredApp.tsx", {
    width: 1280,
    height: 860,
    platform: "linux",
    reducedMotion: true,
  });
  await app.waitFor("id:nav-/settings");
  await app.press("id:nav-/settings");
  await app.waitFor("id:settings-sidebar");
  await app.waitFor("id:settings-sidebar-resize-handle");

  expect(app.layout("id:settings-sidebar")!.width).toBe(SETTINGS_SIDEBAR_DEFAULT_WIDTH);
  expect(app.layout("id:settings-sidebar-resize-handle")!.width).toBe(8);

  await app.press("id:settings-sidebar-resize-handle");
  await app.drag("id:settings-sidebar-resize-handle", { x: 80, y: 0 });
  const widenedSettings = app.layout("id:settings-sidebar")!.width;
  expect(widenedSettings).toBeGreaterThan(SETTINGS_SIDEBAR_DEFAULT_WIDTH + 60);
  await app.press("id:settings-sidebar-resize-handle");
  expect(app.layout("id:settings-sidebar")!.width).toBe(widenedSettings);

  await app.drag("id:settings-sidebar-resize-handle", { x: -30, y: 0 });
  const narrowedSettings = app.layout("id:settings-sidebar")!.width;
  expect(narrowedSettings).toBeLessThan(widenedSettings - 15);

  await app.press("id:settings-sidebar-resize-handle");
  await app.keyboard.press("right");
  expect(app.layout("id:settings-sidebar")!.width).toBe(narrowedSettings + 16);
  await app.keyboard.press("left");
  expect(app.layout("id:settings-sidebar")!.width).toBe(narrowedSettings);
  await app.keyboard.press("home");
  expect(app.layout("id:settings-sidebar")!.width).toBe(SETTINGS_SIDEBAR_DEFAULT_WIDTH);

  await app.press("id:nav-/onboarding/body-proportions/scaled");
  await app.waitFor("id:scaled-preview-pane");
  await app.waitFor("id:proportions-preview-resize-handle");
  expect(app.layout("id:scaled-preview-pane")!.width).toBe(PROPORTIONS_PREVIEW_DEFAULT_WIDTH);

  await app.drag("id:proportions-preview-resize-handle", { x: -90, y: 0 });
  const widenedPreview = app.layout("id:scaled-preview-pane")!.width;
  expect(widenedPreview).toBeGreaterThan(PROPORTIONS_PREVIEW_DEFAULT_WIDTH + 70);

  await app.press("id:proportions-tab-manual");
  await app.waitFor("id:manual-preview-pane");
  expect(app.layout("id:manual-preview-pane")!.width).toBe(widenedPreview);

  await app.press("id:proportions-tab-scaled");
  await app.waitFor("id:proportions-tab-auto");
  await app.press("id:proportions-tab-auto");
  await app.waitFor("id:auto-preview-pane");
  expect(app.layout("id:auto-preview-pane")!.width).toBe(widenedPreview);
  expect(app.shows("id:autobone-full-reset")).toBe(true);
  expect(app.shows("id:auto-reset-camera")).toBe(true);

  await app.press("id:proportions-tab-game-offsets");
  await app.waitFor("id:game-offsets-preview-pane");
  expect(app.layout("id:game-offsets-preview-pane")!.width).toBe(widenedPreview);

  await app.press("id:proportions-preview-resize-handle");
  await app.press("id:proportions-preview-resize-handle");
  expect(app.layout("id:game-offsets-preview-pane")!.width).toBe(PROPORTIONS_PREVIEW_DEFAULT_WIDTH);
});

test("RTL Settings sidebar and Body Proportions 3D preview invert drag directions cleanly", async () => {
  const app = await open("../../test/fixtures/configuredApp.tsx", {
    width: 1280,
    height: 860,
    platform: "linux",
    reducedMotion: true,
    host: { params: { uiLocale: "ar" } },
  });
  await app.waitFor("id:nav-/settings");
  await app.press("id:nav-/settings");
  await app.waitFor("id:settings-sidebar");
  await app.waitFor("id:settings-sidebar-resize-handle");

  const startSettings = app.layout("id:settings-sidebar")!.width;
  await app.drag("id:settings-sidebar-resize-handle", { x: -60, y: 0 });
  expect(app.layout("id:settings-sidebar")!.width).toBeGreaterThan(startSettings + 40);

  await app.press("id:nav-/onboarding/body-proportions/scaled");
  await app.waitFor("id:scaled-preview-pane");
  await app.waitFor("id:proportions-preview-resize-handle");
  const startPreview = app.layout("id:scaled-preview-pane")!.width;
  await app.drag("id:proportions-preview-resize-handle", { x: 60, y: 0 });
  expect(app.layout("id:scaled-preview-pane")!.width).toBeGreaterThan(startPreview + 40);
});
