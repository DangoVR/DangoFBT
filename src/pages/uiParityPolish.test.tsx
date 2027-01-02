import { expect, open, test } from "nsh/test";
import { platform, token } from "nsh";
import { NativeI18n } from "dangofbt-native";
import { APP_NAME } from "../brand";
import { applyDangoFbtTheme, DEFAULT_THEME_ID, normalizeThemeId, scaledTypeTokens, DANGOFBT_THEMES, telemetryStrokes } from "../themes/presets";
import { resolveSansFontStack, DANGOFBT_FONTS, WINDOWS_MONO_STACK } from "../themes/fonts";
import defaultTheme from "../../theme.json";
import { createResetFeedbackObserver, type ResetSoundType } from "../desktop";
import { createEngineStore, type OverviewDelta, type DangoFbtNativeBridge, type TrackerSummary } from "../store";
import { resolveTrackerLabel } from "./assignment/BodyAssignmentPage";
import { createLiveProportionsAdapter } from "./calibration/liveProportions";
import { formatHeadingDegrees, trackerGlyphIcon, trackerName } from "./home/TrackerCard";
import { assignmentDeviceIcon, formatDeveloperFirmwareSummary } from "../lib/trackerDisplay";
import { trackerDisplayName } from "./tracker/detailState";
import { createLiveTrackerDetailSource } from "./tracker/liveDetailSources";
import { createNativeSettingsBackend } from "./settings/liveSettingsBackend";

function createMockStore() {
  const overviewRef: { current: ((delta: OverviewDelta) => void) | null } = { current: null };
  let activeSettings = "default";
  let activeUser = "default";
  let epoch = 1;
  const bridge: DangoFbtNativeBridge = {
    onOverview(listener) {
      overviewRef.current = listener;
      return () => { overviewRef.current = null; };
    },
    onUiState(listener) {
      listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
      return () => {};
    },
    async dispatchCommand(command) {
      if (command.kind === "SwitchSettingsProfile") {
        activeSettings = command.profile;
        epoch += 1;
        overviewRef.current?.({
          initial: false,
          profileEpoch: epoch,
          activeSettingsProfile: activeSettings,
          activeUserProfile: activeUser,
          updatedTrackers: [],
          removedTrackers: [],
        });
      } else if (command.kind === "SwitchUserProfile") {
        activeUser = command.profile;
        epoch += 1;
        overviewRef.current?.({
          initial: false,
          profileEpoch: epoch,
          activeSettingsProfile: activeSettings,
          activeUserProfile: activeUser,
          updatedTrackers: [],
          removedTrackers: [],
        });
      }
      return { kind: "Applied", acceptedRev: epoch };
    },
    format: (_locale, key) => key,
    formatRich: (_locale, key) => [{ kind: "Text", text: key }],
  };
  const store = createEngineStore(bridge);
  overviewRef.current?.({
    initial: true,
    profileEpoch: epoch,
    activeSettingsProfile: activeSettings,
    activeUserProfile: activeUser,
    updatedTrackers: [],
    removedTrackers: [],
  });
  return store;
}

test("trackerGlyphIcon selects body-part glyphs for assigned trackers, headset/controller for VR devices, and tracker when unassigned", () => {
  const base: TrackerSummary = {
    key: { slot: 0, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadioV3", hardwareId: [1, 2, 3, 4, 5, 6, 7, 8] } },
    status: { kind: "Active", status: "Ok" },
    tps: 100,
  };

  expect(trackerGlyphIcon({ ...base, assignedBone: null })).toBe("tracker");
  expect(trackerGlyphIcon({ ...base, assignedBone: "Head" })).toBe("headset");
  expect(trackerGlyphIcon({ ...base, assignedBone: "Neck" })).toBe("body-neck");
  expect(trackerGlyphIcon({ ...base, assignedBone: "UpperChest" })).toBe("body-upper-chest");
  expect(trackerGlyphIcon({ ...base, assignedBone: "LowerChest" })).toBe("body-lower-chest");
  expect(trackerGlyphIcon({ ...base, assignedBone: "UpperWaist" })).toBe("body-upper-waist");
  expect(trackerGlyphIcon({ ...base, assignedBone: "LowerWaist" })).toBe("body-lower-waist");
  expect(trackerGlyphIcon({ ...base, assignedBone: "Hip" })).toBe("body-hip");
  expect(trackerGlyphIcon({ ...base, assignedBone: "LeftUpperLeg" })).toBe("body-upper-leg-left");
  expect(trackerGlyphIcon({ ...base, assignedBone: "RightUpperLeg" })).toBe("body-upper-leg-right");
  expect(trackerGlyphIcon({ ...base, assignedBone: "LeftLowerLeg" })).toBe("body-lower-leg-left");
  expect(trackerGlyphIcon({ ...base, assignedBone: "RightLowerLeg" })).toBe("body-lower-leg-right");
  expect(trackerGlyphIcon({ ...base, assignedBone: "LeftFoot" })).toBe("body-foot-left");
  expect(trackerGlyphIcon({ ...base, assignedBone: "RightFoot" })).toBe("body-foot-right");
  expect(trackerGlyphIcon({ ...base, assignedBone: "LeftBigToe" })).toBe("body-toe-left");
  expect(trackerGlyphIcon({ ...base, assignedBone: "RightLittleToe" })).toBe("body-toe-right");
  expect(trackerGlyphIcon({ ...base, assignedBone: "LeftShoulder" })).toBe("body-shoulder-left");
  expect(trackerGlyphIcon({ ...base, assignedBone: "RightShoulder" })).toBe("body-shoulder-right");
  expect(trackerGlyphIcon({ ...base, assignedBone: "LeftUpperArm" })).toBe("body-upper-arm-left");
  expect(trackerGlyphIcon({ ...base, assignedBone: "RightUpperArm" })).toBe("body-upper-arm-right");
  expect(trackerGlyphIcon({ ...base, assignedBone: "LeftLowerArm" })).toBe("body-lower-arm-left");
  expect(trackerGlyphIcon({ ...base, assignedBone: "RightLowerArm" })).toBe("body-lower-arm-right");
  expect(trackerGlyphIcon({ ...base, assignedBone: "LeftThumbDistal" })).toBe("body-fingers-left");
  expect(trackerGlyphIcon({ ...base, assignedBone: "RightIndexProximal" })).toBe("body-fingers-right");
  // Physical wrist fallback IMUs use left/right hand-wrist glyphs rather than VR controller icons.
  expect(trackerGlyphIcon({ ...base, assignedBone: "LeftHand" })).toBe("body-hand-left");
  expect(trackerGlyphIcon({ ...base, assignedBone: "RightHand" })).toBe("body-hand-right");

  const unassignedHmd: TrackerSummary = {
    ...base,
    identity: { kind: "Persistent", hardwareId: { kind: "Driver", hardwareId: "OpenVR HMD" } },
  };
  const unassignedCtrl: TrackerSummary = {
    ...base,
    identity: { kind: "Persistent", hardwareId: { kind: "Driver", hardwareId: "Left Controller" } },
  };
  const viveBodyTracker: TrackerSummary = {
    ...base,
    identity: { kind: "Persistent", hardwareId: { kind: "Driver", hardwareId: "LHR-12345678" } },
  };
  expect(trackerGlyphIcon(unassignedHmd)).toBe("headset");
  expect(trackerGlyphIcon(unassignedCtrl)).toBe("controller");
  expect(trackerGlyphIcon({ ...unassignedCtrl, assignedBone: "LeftHand" })).toBe("controller");
  expect(trackerGlyphIcon({ ...viveBodyTracker, assignedBone: "Hip" })).toBe("body-hip");
  expect(trackerGlyphIcon({ ...viveBodyTracker, assignedBone: null })).toBe("tracker");

  // Assignment device icon distinguishes physical wrist fallback IMUs, external VR controllers, and generic Vive/OSC body trackers.
  expect(assignmentDeviceIcon({ ...base, assignedBone: "LeftHand" })).toBe("tracker");
  expect(assignmentDeviceIcon({ ...base, assignedBone: "RightHand" })).toBe("tracker");
  expect(assignmentDeviceIcon({ ...unassignedCtrl, assignedBone: "LeftHand" })).toBe("controller");
  expect(assignmentDeviceIcon({ ...unassignedHmd, assignedBone: "Head" })).toBe("headset");
  expect(assignmentDeviceIcon({ ...viveBodyTracker, assignedBone: "Hip" })).toBe("tracker");
  expect(assignmentDeviceIcon({ ...viveBodyTracker, assignedBone: null })).toBe("tracker");
});

test("formatHeadingDegrees matches upstream locale degree units and clamps negative zero", () => {
  expect(formatHeadingDegrees(0, "en")).toBe("0.0 deg");
  expect(formatHeadingDegrees(-0.02, "en")).toBe("0.0 deg");
  expect(formatHeadingDegrees(12.34, "en")).toBe("12.3 deg");
  expect(formatHeadingDegrees(0, "zh-Hans")).toBe("0.0°");
  expect(formatHeadingDegrees(-3.46, "zh-Hant")).toBe("-3.5°");
  expect(formatHeadingDegrees(1.2, "ja")).toBe("1.2°");
});

test("formatDeveloperFirmwareSummary hides unknown/sleeping noise and redundant WOM text", () => {
  const dict: Record<string, string> = {
    "tracker-firmware-rest-rest": "Resting",
    "tracker-firmware-rest-not_rest": "Moving",
    "tracker-firmware-rest-unknown": "Unknown",
    "tracker-firmware-fusion_rest-rest_detected": "Rest",
    "tracker-firmware-fusion_rest-not_rest_detected": "Moving",
    "tracker-firmware-fusion_rest-unknown": "Unknown",
    "tracker-firmware-power-will_wom": "Entering WOM",
    "tracker-firmware-power-will_wom_forced": "Entering WOM (Forced)",
  };
  const t = (key: string) => dict[key] ?? key;

  // Sleeping tracker hides unknown rest/fusion and already-entered WOM notice.
  expect(
    formatDeveloperFirmwareSummary(
      {
        trackerRest: { state: "unknown", detail: "observed" },
        fusionRest: { state: "unknown", backend: "vqf" },
        powerPhase: "will_wom_forced",
      },
      t,
      { kind: "Active", status: "Sleeping" },
    ),
  ).toBeNull();

  // Active resting tracker omits duplicate tracker-rest and unknown fusion, keeps VQF Rest.
  expect(
    formatDeveloperFirmwareSummary(
      {
        trackerRest: { state: "rest", detail: "observed" },
        fusionRest: { state: "rest_detected", backend: "vqf" },
        powerPhase: "will_wom",
      },
      t,
      { kind: "Active", status: "Ok" },
    ),
  ).toBe("VQF Rest");

  // Active tracker pending forced WOM keeps forced WOM indicator until it actually sleeps.
  expect(
    formatDeveloperFirmwareSummary(
      {
        trackerRest: { state: "not_rest", detail: "observed" },
        fusionRest: { state: "not_rest_detected", backend: "vqf" },
        powerPhase: "will_wom_forced",
      },
      t,
      { kind: "Active", status: "Ok" },
    ),
  ).toBe("Moving · VQF Moving · Entering WOM (Forced)");
});

test("liveSettingsBackend supports duplicating and renaming settings and user profiles", async () => {
  const store = createMockStore();
  const settingsProfiles = new Map<string, { smoothingStrength: number }>([
    ["default", { smoothingStrength: 0.4 }],
  ]);
  const userProfiles = new Map<string, number>([
    ["default", 1.78],
  ]);

  const snap = () => ({
    values: { ...(settingsProfiles.get(store.activeSettingsProfile() ?? "default") ?? { smoothingStrength: 0.15 }) },
    profiles: {
      settings: [...settingsProfiles.keys()],
      user: [...userProfiles.keys()],
    },
    mutedChecklist: [] as number[],
  });

  const backend = createNativeSettingsBackend({
    store,
    getPreferences: () => ({}),
    setPreference: () => ({}),
    getEngineSettings: () => snap(),
    setEngineSetting: (key, val) => {
      const cur = store.activeSettingsProfile() ?? "default";
      if (key === "smoothingStrength" && typeof val === "number") {
        settingsProfiles.set(cur, { smoothingStrength: val });
      }
      return snap();
    },
    createProfile: (kind, name) => {
      if (kind === "settings") settingsProfiles.set(name, { smoothingStrength: 0.15 });
      else userProfiles.set(name, 1.69);
      return snap();
    },
    duplicateProfile: (kind, source, name) => {
      if (kind === "settings") {
        const src = settingsProfiles.get(source);
        settingsProfiles.set(name, src ? { ...src } : { smoothingStrength: 0.15 });
      } else {
        userProfiles.set(name, userProfiles.get(source) ?? 1.69);
      }
      return snap();
    },
    renameProfile: (kind, oldName, newName) => {
      if (kind === "settings") {
        const prev = settingsProfiles.get(oldName);
        if (prev !== undefined) {
          settingsProfiles.delete(oldName);
          settingsProfiles.set(newName, prev);
        }
      } else {
        const prev = userProfiles.get(oldName);
        if (prev !== undefined) {
          userProfiles.delete(oldName);
          userProfiles.set(newName, prev);
        }
      }
      return snap();
    },
    deleteProfile: (kind, name) => {
      if (kind === "settings") settingsProfiles.delete(name);
      else userProfiles.delete(name);
      return snap();
    },
    getUserProportions: () => ({
      standingHeightMetres: userProfiles.get(store.activeUserProfile() ?? "default") ?? 1.69,
      customProportions: false,
      measurements: [],
    }),
    setUserHeight: (h) => {
      userProfiles.set(store.activeUserProfile() ?? "default", h);
      return {};
    },
    setChecklistMuted: () => snap(),
    serialStart: () => ({ ports: [], selection: null, openedPort: null, lines: [] }),
    serialPoll: () => ({ ports: [], selection: null, openedPort: null, lines: [] }),
    serialSendCommand: () => {},
    serialStop: () => {},
    openConfigDirectory: () => {},
    readRawConfig: () => "{}",
  });

  await backend.duplicateProfile!("settings", "default", "seated");
  expect(backend.profiles?.().settings).toEqual(["default", "seated"]);
  expect(settingsProfiles.get("seated")?.smoothingStrength).toBe(0.4);
  expect(store.activeSettingsProfile()).toBe("default");

  await backend.renameProfile!("settings", "seated", "vrchat-seated");
  expect(backend.profiles?.().settings).toEqual(["default", "vrchat-seated"]);
  expect(settingsProfiles.get("vrchat-seated")?.smoothingStrength).toBe(0.4);

  await backend.duplicateProfile!("user", "default", "guest");
  expect(userProfiles.get("guest")).toBe(1.78);
  store.dispose();
});

test("TopBar pills, Profile switcher, Keybinds, Profiles, and Bone Routing render cleanly in headless shell", async () => {
  const app = await open("../test/fixtures/configuredApp.tsx", { width: 1280, height: 800, platform: "linux" });
  await app.waitFor("id:topbar-version-pill");
  expect(app.shows("id:topbar-profile-switch")).toBe(true);

  await app.press("id:nav-/settings");
  await app.waitFor("id:settings-layout");

  await app.press("id:settings-nav--settings-profiles");
  await app.waitFor("id:profile-new-settings");
  expect(app.shows("id:profile-new-user")).toBe(true);

  await app.press("id:settings-nav--settings-keybinds");
  await app.waitFor("id:keybinds-reset-all");
  expect(app.shows("id:keybind-row-YAW_RESET")).toBe(true);

  await app.press("id:settings-nav--settings-routing");
  await app.waitFor("id:routing-group-spine");
  expect(app.shows("id:routing-group-legs")).toBe(true);
});

test("automatic routing confirms a SteamVR hand independently of controller fallback", async () => {
  const app = await open("../test/fixtures/configuredApp.tsx", { width: 1280, height: 2048, platform: "linux" });
  const fallback = "label:Enable controller tracking fallback";
  const left = "label:Left hand, SteamVR / Monado";
  const right = "label:Right hand, SteamVR / Monado";
  const confirm = "role:button[Route hands]";
  const explanation = NativeI18n.format("en", "settings-routing-virtual_hand_suppressed-note");

  await app.press("id:nav-/settings");
  await app.press("id:settings-nav--settings-driver");
  await app.waitFor(fallback);
  const wasEnabled = app.accessibility(fallback)?.checked === "true";
  if (!wasEnabled) await app.press(fallback);
  await app.waitUntil(() => app.accessibility(fallback)?.checked === "true");

  await app.press("id:settings-nav--settings-routing");
  await app.waitFor(`text:${explanation}`);
  expect(app.accessibility("label:Automatic routing")?.checked).toBe("true");
  expect(app.accessibility(left)?.checked).toBe("false");
  await app.press(left);
  await app.waitFor(confirm);
  expect(app.shows(`text:${explanation}`)).toBe(true);
  expect(app.shows("text:Route this hand to SteamVR?")).toBe(true);
  await app.press(confirm);
  await app.waitUntil(() => app.accessibility(left)?.checked === "true");
  expect(app.accessibility(right)?.checked).toBe("false");

  await app.press(left);
  await app.waitUntil(() => app.accessibility(left)?.checked === "false");
  await app.press("id:settings-nav--settings-driver");
  await app.waitFor(fallback);
  expect(app.accessibility(fallback)?.checked).toBe("true");
  if (!wasEnabled) {
    await app.press(fallback);
    await app.waitUntil(() => app.accessibility(fallback)?.checked === "false");
  }
});

test("createLiveProportionsAdapter preserves identical stepMounting references across polls and opens mounting modal stably", async () => {
  const store = createMockStore();
  let status: "WaitingForMovement" | "Recording" | "Done" = "WaitingForMovement";
  const proportions = createLiveProportionsAdapter({
    store,
    getUserProportions: () => ({
      eyeHeightMetres: 1.56,
      standingHeightMetres: 1.69,
      customProportions: false,
      measurements: [{ bone: "HIP", metres: 0.1, minMetres: 0.05, maxMetres: 0.25 }],
      heightCalibration: null,
      stepMounting: { status, attemptId: 1 },
    }),
    setUserHeight: async () => ({}),
    cancelHeightCalibration: async () => ({}),
    cancelStepMounting: async () => ({}),
    setBoneProportions: async () => ({}),
  });

  proportions.refresh();
  const first = proportions.stepMounting();
  proportions.refresh();
  expect(proportions.stepMounting()).toBe(first);

  status = "Recording";
  proportions.refresh();
  expect(proportions.stepMounting()?.status).toBe("Recording");
  expect(proportions.stepMounting()?.attemptId).toBe(1);

  proportions.dispose();
  store.dispose();

  const app = await open("../test/fixtures/configuredApp.tsx", { width: 1280, height: 800, platform: "linux" });
  await app.waitFor("id:home-reset-strip");
  expect(app.shows("id:reset-full")).toBe(true);
  expect(app.shows("id:reset-yaw")).toBe(true);
  expect(app.shows("id:reset-mounting")).toBe(true);

  await app.press("id:mounting-method-gear");
  await app.waitFor("id:mounting-modal-select-step");
  expect(app.shows("id:mounting-modal-select-pose")).toBe(true);
  expect(app.shows("id:mounting-modal-select-manual")).toBe(true);
});

test("createLiveTrackerDetailSource exposes HMD/positional boneOffsets and dispatches setTrackerBoneOffset", async () => {
  const overviewRef: { current: ((delta: OverviewDelta) => void) | null } = { current: null };
  const store = createEngineStore({
    onOverview(listener) {
      overviewRef.current = listener;
      return () => { overviewRef.current = null; };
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
  });
  const key = { slot: 0, generation: 1 };
  overviewRef.current?.({
    initial: true,
    profileEpoch: 2,
    activeSettingsProfile: "default",
    activeUserProfile: "default",
    updatedTrackers: [{
      key,
      rowRevision: 1,
      identity: { kind: "Persistent", hardwareId: { kind: "Driver", hardwareId: "hmd-0" } },
      assignedBone: "Head",
      status: { kind: "Active", status: "Ok" },
      tps: 90,
      positionM: [0, 1.65, 0.1],
    }],
    removedTrackers: [],
  });
  let savedCall: unknown = null;
  const source = createLiveTrackerDetailSource({
    store,
    getDeviceMetadata: () => ({
      dongles: {},
      trackers: {
        "driver:hmd-0": { boneOffsets: { Head: { x: 0, y: 0, z: 0.1 } } },
      },
    }),
    renameDongle: () => {},
    setTrackerMagnetometer: () => {},
    setTrackerBoneOffset: (trackerKey, epoch, bone, offset) => {
      savedCall = { trackerKey, epoch, bone, offset };
    },
  });

  const latestRef: { current: { offset?: { x: number; y: number; z: number } } | null } = { current: null };
  const stop = source.onDetails!(key, (snap) => { latestRef.current = snap; });
  expect(latestRef.current?.offset).toEqual({ x: 0, y: 0, z: 0.1 });
  await source.setOffset!(key, 2, "Head", { x: 0.01, y: 0.02, z: 0.15 });
  expect(savedCall).toEqual({ trackerKey: key, epoch: 2, bone: "Head", offset: { x: 0.01, y: 0.02, z: 0.15 } });
  stop();
  store.dispose();
});

test("createResetFeedbackObserver plays end sounds only for new incremental resets across yaw and mounting", () => {
  const played: ResetSoundType[] = [];
  const observe = createResetFeedbackObserver({
    playResetEnd(kind) {
      played.push(kind);
    },
  });

  observe({ initial: true, lastReset: { seq: 1, kind: "full" } });
  observe({ initial: false, lastReset: null });
  observe({ initial: false, lastReset: { seq: 1, kind: "full" } });
  expect(played).toEqual([]);

  observe({ initial: false, lastReset: { seq: 2, kind: "yaw" } });
  observe({ initial: false, lastReset: { seq: 2, kind: "yaw" } });
  observe({ initial: false, lastReset: { seq: 3, kind: "mounting" } });
  expect(played).toEqual(["yaw", "mounting"]);
});

test("driver HMD and controllers prefer model name over serial number while preserving custom names", () => {
  const overviewRef: { current: ((delta: OverviewDelta) => void) | null } = { current: null };
  const store = createEngineStore({
    onOverview(listener) {
      overviewRef.current = listener;
      return () => { overviewRef.current = null; };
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
  });

  const hmd: TrackerSummary = {
    key: { slot: 0, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "Driver", hardwareId: "1PASH5D1P17365" } },
    assignedBone: "Head",
    status: { kind: "Active", status: "Ok" },
    tps: 90,
  };
  const leftCtrl: TrackerSummary = {
    key: { slot: 1, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "Driver", hardwareId: "1PASH5D1P17365 Controller Left" } },
    assignedBone: "LeftHand",
    status: { kind: "Active", status: "Ok" },
    tps: 90,
  };
  const unassignedCtrl: TrackerSummary = {
    ...leftCtrl,
    key: { slot: 2, generation: 1 },
    identity: { kind: "Persistent", hardwareId: { kind: "Driver", hardwareId: "1PASH5D1P17365 Controller Right" } },
    assignedBone: null,
  };
  overviewRef.current?.({
    initial: true,
    profileEpoch: 1,
    activeSettingsProfile: "default",
    activeUserProfile: "default",
    updatedTrackers: [hmd, leftCtrl, unassignedCtrl],
    removedTrackers: [],
  });

  expect(trackerName(hmd, { model: "Meta Quest 3" })).toBe("Meta Quest 3");
  expect(trackerName(leftCtrl, { model: "Meta Quest 3 (Left Controller)", name: "Left Touch" })).toBe("Left Touch");
  expect(trackerName(hmd, {})).toBe("1PASH5D1P17365");

  expect(resolveTrackerLabel(hmd, () => ({ model: "Meta Quest 3" }))).toEqual({ primary: "Meta Quest 3" });
  expect(resolveTrackerLabel(leftCtrl, () => ({ model: "Meta Quest 3 (Left Controller)", name: "Left Touch" }))).toEqual({
    primary: "Left Touch",
    secondary: "Meta Quest 3 (Left Controller)",
  });

  expect(trackerDisplayName(unassignedCtrl, (k) => k, "Meta Quest 3 (Right Controller)")).toBe("Meta Quest 3 (Right Controller)");
  expect(trackerDisplayName(unassignedCtrl, (k) => k, null)).toBe("1PASH5D1P17365 Controller Right");

  const source = createLiveTrackerDetailSource({
    store,
    getDeviceMetadata: () => ({
      dongles: {},
      trackers: {
        "driver:1PASH5D1P17365 Controller Right": { model: "Meta Quest 3 (Right Controller)" },
      },
    }),
    renameDongle: () => {},
    setTrackerMagnetometer: () => {},
  });
  let snap: unknown = null;
  const stop = source.onDetails?.(unassignedCtrl.key, (next) => { snap = next; });
  stop?.();
  expect((snap as { displayName?: string } | null)?.displayName).toBe("Meta Quest 3 (Right Controller)");
  store.dispose();
});

function fontFamilies(stack: string | null | undefined) {
  return stack?.split(",").map((name) => name.trim().replace(/^["']|["']$/g, "")) ?? [];
}

test("resolveSansFontStack prefers regional desktop faces for CJK language tags", () => {
  for (const [locale, os, primary] of [
    ["zh-Hant", "windows", "Microsoft JhengHei UI"],
    ["zh-TW", "macos", "PingFang TC"],
    ["zh-Hant-TW", "linux", "Noto Sans CJK TC"],
    ["zh-HK", "macos", "PingFang HK"],
    ["zh-MO", "linux", "Noto Sans CJK HK"],
    ["ja-JP", "windows", "Yu Gothic UI"],
    ["ja", "macos", "Hiragino Sans"],
    ["ko-KR", "windows", "Malgun Gothic"],
    ["ko", "macos", "Apple SD Gothic Neo"],
  ] as const) {
    const families = fontFamilies(resolveSansFontStack("poppins", undefined, locale, os));
    expect(families[0]).toBe(primary);
    expect(families.slice(1)).toContain("Noto Sans SC UI");
  }
  expect(fontFamilies(resolveSansFontStack("poppins", undefined, "ja", "android"))[0]).toBe("Noto Sans SC UI");
});

test("resolveSansFontStack preserves custom fallback order and system font mode", () => {
  const families = fontFamilies(resolveSansFontStack("Lexend", "My Custom Font, Inter", "ja-JP", "windows"));
  expect(families.slice(0, 4)).toEqual(["Lexend", "My Custom Font", "Inter", "Yu Gothic UI"]);
  expect(resolveSansFontStack("ui-sans-serif", undefined, "ko", "linux")).toBeUndefined();
  expect(fontFamilies(resolveSansFontStack("ui-sans-serif", "My Custom Font", "ko", "linux")).slice(0, 2))
    .toEqual(["My Custom Font", "system-ui"]);
});

test("scaledTypeTokens and applyDangoFbtTheme round scaled font tokens and apply CJK font stacks", () => {
  expect(scaledTypeTokens(80)).toEqual({
    "type-xs": "10px",
    "type-sm": "11px",
    "type-base": "13px",
    "type-lg": "14px",
    "type-xl": "16px",
    "type-2xl": "19px",
  });
  expect(scaledTypeTokens(100)).toEqual({
    "type-xs": "12px",
    "type-sm": "14px",
    "type-base": "16px",
    "type-lg": "18px",
    "type-xl": "20px",
    "type-2xl": "24px",
  });
  expect(scaledTypeTokens(150)).toEqual({
    "type-xs": "18px",
    "type-sm": "21px",
    "type-base": "24px",
    "type-lg": "27px",
    "type-xl": "30px",
    "type-2xl": "36px",
  });
  expect(scaledTypeTokens(250)["type-base"]).toBe("24px");
  expect(scaledTypeTokens(20)["type-base"]).toBe("13px");

  applyDangoFbtTheme("dango-dark", { uiScalePercent: 125 });
  expect(token("type-sm")).toBe(18);
  expect(token("type-base")).toBe(20);
  expect(token("font-sans")).toBe(DANGOFBT_FONTS.poppins);
  expect(DANGOFBT_FONTS.poppins).toContain("Noto Sans CJK SC");
  expect(DANGOFBT_FONTS.poppins).toContain("Noto Sans SC UI");
  expect(DANGOFBT_FONTS.poppins).toContain("Segoe UI");
  expect(DANGOFBT_FONTS.poppins).toContain("Microsoft YaHei UI");
  expect(defaultTheme.cssVars.theme["font-mono"]).toBe("monospace");
  expect(WINDOWS_MONO_STACK).toContain("Cascadia Mono");
  expect(WINDOWS_MONO_STACK).toContain("Consolas");
  const mono = platform.os === "windows" ? WINDOWS_MONO_STACK : "monospace";
  expect(token("font-mono")).toBe(mono);

  applyDangoFbtTheme("dango-dark", { font: "Lexend" });
  expect(token("font-sans")).toBe(DANGOFBT_FONTS.Lexend);
  expect(token("font-mono")).toBe(mono);
  expect(DANGOFBT_FONTS.Lexend).toContain("Lexend");
  expect(DANGOFBT_FONTS.Lexend).toContain("Noto Sans CJK SC");

  applyDangoFbtTheme("dango-dark", { uiScalePercent: 100, locale: "zh-Hans" });
  expect(token("type-xs")).toBe(12);
  expect(token("type-sm")).toBe(14);

  expect(scaledTypeTokens(100, "zh-Hans")).toEqual({
    "type-xs": "12px",
    "type-sm": "14px",
    "type-base": "16px",
    "type-lg": "18px",
    "type-xl": "20px",
    "type-2xl": "24px",
  });
  expect(scaledTypeTokens(100, "ja")["type-sm"]).toBe("14px");
  expect(scaledTypeTokens(100, "ko")["type-sm"]).toBe("14px");
  expect(scaledTypeTokens(100, "en")["type-sm"]).toBe("14px");

  applyDangoFbtTheme("dango-dark", { uiScalePercent: 100, locale: "en" });
  expect(token("type-sm")).toBe(14);

  expect(DEFAULT_THEME_ID).toBe("dango-dark");
  const expectedThemes = [
    "dango-dark", "chocolat-dark", "sakura-dark", "matcha-dark", "oled",
    "hanami", "sakura-light", "matcha-light", "chocolat-light", "daikazoku",
  ];
  expect(Object.keys(DANGOFBT_THEMES)).toEqual(expectedThemes);
  for (const id of expectedThemes) {
    expect(normalizeThemeId(id)).toBe(id);
    const preset = DANGOFBT_THEMES[id as keyof typeof DANGOFBT_THEMES];
    expect(preset.colors.viewport).toMatch(/^#[0-9A-Fa-f]{6}$/);
    if (preset.appearance === "light") {
      expect(preset.colors.border).not.toBe(preset.colors.secondary);
      expect(preset.colors.card).not.toBe(preset.colors.background);
      expect(preset.colors.viewport).not.toBe(preset.colors.background);
    }
  }
  expect(normalizeThemeId("light")).toBe("hanami");
  expect(normalizeThemeId("trans")).toBe("hanami");
  expect(normalizeThemeId("slime")).toBe("dango-dark");
  expect(normalizeThemeId("fox")).toBe("dango-dark");
  expect(normalizeThemeId("")).toBe("dango-dark");
  expect(normalizeThemeId(null)).toBe("dango-dark");
  expect(normalizeThemeId(undefined)).toBe("dango-dark");

  const lightStrokes = telemetryStrokes("light");
  const darkStrokes = telemetryStrokes("dark");
  expect(lightStrokes.grid).not.toBe(darkStrokes.grid);
  expect(lightStrokes.crosshair).not.toBe(darkStrokes.crosshair);
  expect(lightStrokes.grid).toContain("33, 37, 43");
  expect(darkStrokes.grid).toContain("255, 249, 242");

  expect(resolveSansFontStack("Lexend", "Sarasa Gothic SC, Inter")).toContain('"Sarasa Gothic SC", Inter');
  expect(resolveSansFontStack("poppins", "  ")).toBe(DANGOFBT_FONTS.poppins);
  expect(resolveSansFontStack("ui-sans-serif", "My Custom Font")).toBe('"My Custom Font", system-ui, sans-serif');
});

test("liveSettingsBackend resetSettings refreshes preferences and engine snapshot for gui, server, and all", async () => {
  const store = createMockStore();
  let prefs = { resetSounds: false, resetVolumePercent: 90, uiScalePercent: 120 };
  let mag = true;
  const scopes: string[] = [];

  const backend = createNativeSettingsBackend({
    store,
    getPreferences: () => prefs,
    setPreference: (k, v) => {
      prefs = { ...prefs, [k]: v };
      return prefs;
    },
    getEngineSettings: () => ({
      values: { magnetometer: mag },
      profiles: { settings: ["default"], user: ["default"] },
      mutedChecklist: [],
    }),
    setEngineSetting: () => ({}),
    createProfile: () => ({}),
    deleteProfile: () => ({}),
    setChecklistMuted: () => ({}),
    serialStart: () => ({}),
    serialPoll: () => ({}),
    serialSendCommand: () => {},
    serialStop: () => {},
    openConfigDirectory: () => {},
    readRawConfig: () => "",
    resetSettings: (scope) => {
      scopes.push(scope);
      if (scope === "gui" || scope === "all") {
        prefs = { resetSounds: true, resetVolumePercent: 50, uiScalePercent: 100 };
      }
      if (scope === "server" || scope === "all") {
        mag = false;
      }
      return {
        preferences: prefs,
        engine: {
          values: { magnetometer: mag },
          profiles: { settings: ["default"], user: ["default"] },
          mutedChecklist: [],
        },
      };
    },
  });

  expect(backend.values?.()?.resetSounds).toBe(false);
  expect(backend.values?.()?.resetVolumePercent).toBe(90);
  expect(backend.values?.()?.magnetometer).toBe(true);

  await backend.resetSettings?.("gui");
  expect(backend.values?.()?.resetSounds).toBe(true);
  expect(backend.values?.()?.resetVolumePercent).toBe(50);
  expect(backend.values?.()?.magnetometer).toBe(true);

  await backend.resetSettings?.("all");
  expect(backend.values?.()?.magnetometer).toBe(false);
  expect(scopes).toEqual(["gui", "all"]);
  store.dispose();
});

test("settings UI renders Trackers without dead controls and opens Danger Zone confirmation", async () => {
  const app = await open("../test/fixtures/configuredApp.tsx", { width: 1280, height: 800, platform: "linux" });
  await app.waitFor("id:nav-/settings");
  await app.press("id:nav-/settings");
  await app.waitFor("id:settings-layout");

  await app.press("id:settings-nav--settings-trackers");
  await app.waitFor("id:settings-nav--settings-advanced");
  expect(app.shows("Drift compensation")).toBe(false);
  expect(app.shows("Calibration mode")).toBe(false);

  await app.press("id:settings-nav--settings-advanced");
  await app.waitFor("id:danger-reset-all");
  await app.press("id:danger-reset-all");
  await app.waitFor("id:danger-reset-confirm");
  await app.press("id:danger-reset-cancel");
});

test("Home Settings modal displays title and body controls, and Serial Console uses monospace on macOS", async () => {
  const app = await open("../test/fixtures/configuredApp.tsx", { width: 1280, height: 800, platform: "macos" });
  await app.waitFor("id:home-layout-toggle");
  await app.waitFor("id:home-display-settings");

  // Layout toggle switches layout directly in 1 click without opening the Home Settings modal.
  await app.press("id:home-layout-toggle");
  expect(app.shows("id:home-layout-cards")).toBe(false);
  await app.press("id:home-layout-toggle");
  expect(app.shows("id:home-layout-cards")).toBe(false);

  // Adjacent Display Settings button opens the Home Settings modal.
  await app.press("id:home-display-settings");
  await app.waitFor("id:home-layout-cards");
  expect(app.shows("home-settings-title")).toBe(false);
  expect(["en", "zh-Hans", ...NativeI18n.locales()].some((loc) => app.shows(NativeI18n.format(loc, "home-settings")))).toBe(true);
  await app.press("id:home-settings-close");

  await app.press("id:nav-/settings");
  await app.waitFor("id:settings-nav--settings-serial");
  await app.press("id:settings-nav--settings-serial");
  await app.waitFor("id:serial-console-page");
  expect(app.spanStyle("id:serial-console-toolbar >> text:115200").fontFamily).toBe("monospace");
});

test("MainLayout and App propagate active font-sans CJK font stack and align desktop shell margins", async () => {
  const app = await open("../test/fixtures/configuredApp.tsx", { width: 1280, height: 800, platform: "linux" });
  await app.waitFor("id:nav-/settings");
  const titleStyle = app.spanStyle(`id:top-bar >> text:${APP_NAME}`);
  const families = fontFamilies(titleStyle.fontFamily);
  expect(families[0]).toBe("Noto Sans SC UI");
  expect(families.slice(1)).toContain("Noto Sans CJK SC");

  const navbar = app.layout("id:desktop-navbar");
  const settingsBtn = app.layout("id:nav-/settings");
  const home = app.layout("id:home-page");
  const sidebar = app.layout("id:sidebar");
  expect(navbar).not.toBeNull();
  expect(settingsBtn).not.toBeNull();
  expect(home).not.toBeNull();
  expect(sidebar).not.toBeNull();

  expect(navbar!.x).toBe(8);
  // Desktop main pane carries an 8px shell gap plus its 1px border on each side.
  expect(home!.x - (navbar!.x + navbar!.width)).toBe(9);
  expect(sidebar!.x - (home!.x + home!.width)).toBe(9);
  expect(Math.abs((settingsBtn!.y + settingsBtn!.height) - (home!.y + home!.height))).toBeLessThanOrEqual(2);
});

test("BodyFigureSelector scales and centers within assignment viewport across window sizes", async () => {
  const small = await open("../test/fixtures/configuredApp.tsx", { width: 1280, height: 800, platform: "linux" });
  await small.waitFor("id:nav-/onboarding/trackers-assign");
  await small.press("id:nav-/onboarding/trackers-assign");
  await small.waitFor("id:body-figure-stage");
  expect(small.layout("id:desktop-navbar")).not.toBeNull();

  const smallViewport = small.layout("id:body-figure-stage-viewport");
  const smallStage = small.layout("id:body-figure-stage");
  expect(smallViewport).not.toBeNull();
  expect(smallStage).not.toBeNull();
  expect(smallStage!.width).toBeLessThanOrEqual(smallViewport!.width + 1);
  expect(smallStage!.height).toBeLessThanOrEqual(smallViewport!.height + 1);
  expect(Math.abs((smallStage!.x + smallStage!.width / 2) - (smallViewport!.x + smallViewport!.width / 2))).toBeLessThanOrEqual(2);
  expect(Math.abs((smallStage!.y + smallStage!.height / 2) - (smallViewport!.y + smallViewport!.height / 2))).toBeLessThanOrEqual(2);

  const large = await open("../test/fixtures/configuredApp.tsx", { width: 1600, height: 1000, platform: "linux" });
  await large.waitFor("id:nav-/onboarding/trackers-assign");
  await large.press("id:nav-/onboarding/trackers-assign");
  await large.waitFor("id:body-figure-stage");

  const largeViewport = large.layout("id:body-figure-stage-viewport");
  const largeStage = large.layout("id:body-figure-stage");
  expect(largeViewport).not.toBeNull();
  expect(largeStage).not.toBeNull();
  expect(largeStage!.width).toBeGreaterThan(smallStage!.width);
  expect(largeStage!.height).toBeGreaterThan(smallStage!.height);
  expect(Math.abs((largeStage!.x + largeStage!.width / 2) - (largeViewport!.x + largeViewport!.width / 2))).toBeLessThanOrEqual(2);
  expect(Math.abs((largeStage!.y + largeStage!.height / 2) - (largeViewport!.y + largeViewport!.height / 2))).toBeLessThanOrEqual(2);
});

test("Setup Wizard switches the welcome title font live with the selected language", async () => {
  const app = await open("../test/fixtures/configuredApp.tsx", { width: 1280, height: 800, platform: "linux" });
  await app.waitFor("id:nav-/settings");
  await app.press("id:nav-/settings");
  await app.press("id:settings-nav--settings-advanced");
  await app.press("id:settings-advanced-open-wizard");
  await app.waitFor("id:onboarding-language");

  for (const [locale, label, primary] of [
    ["ja", "日本語", "Noto Sans CJK JP"],
    ["ko", "한국어", "Noto Sans CJK KR"],
    ["zh-Hant", "繁體中文", "Noto Sans CJK TC"],
    ["zh-Hans", "简体中文", "Noto Sans SC UI"],
  ] as const) {
    await app.press("id:onboarding-language");
    await app.type("id:onboarding-language-search", label.slice(0, 2));
    await app.waitFor(`text:${label}`);
    await app.press(`text:${label}`);
    const title = `text:${NativeI18n.format(locale, "onboarding-home")}`;
    await app.waitFor(title);
    expect(fontFamilies(app.spanStyle(title).fontFamily)[0]).toBe(primary);
  }
});

test("Setup Wizard hides shell chrome and occupies the full window width", async () => {
  const app = await open("../test/fixtures/configuredApp.tsx", { width: 1280, height: 800, platform: "linux" });
  await app.waitFor("id:nav-/settings");
  await app.press("id:nav-/settings");
  await app.press("id:settings-nav--settings-advanced");
  await app.press("id:settings-advanced-open-wizard");
  await app.waitFor("id:onboarding-stepper");

  expect(app.layout("id:desktop-navbar")).toBeNull();
  expect(app.layout("id:topbar-profile-switch")).toBeNull();
  const stepper = app.layout("id:onboarding-stepper");
  expect(stepper).not.toBeNull();
  expect(stepper!.x).toBe(0);
  expect(stepper!.width).toBe(1280);
});

test("StepMountingProgressModal keeps applied results visible and suppresses stale outcomes from the step page", async () => {
  const app = await open("../test/fixtures/stepMountingModal.tsx", {
    width: 960,
    height: 640,
    platform: "linux",
    host: {},
  });
  await app.waitFor("id:step-mounting-fixture");
  expect(app.shows("step_mounting-title")).toBe(false);

  await app.host.send("state", { status: "WaitingForMovement", motion: "Step" });
  await app.waitFor("step_mounting-motion-Step-title");
  await app.host.send("state", { status: "Recording" });
  await app.waitFor("step_mounting-instructions-RECORDING");
  await app.host.send("state", { status: "NeedMoreMovement", motion: "Bend" });
  await app.waitFor("step_mounting-motion-Bend-title");
  await app.host.send("state", { status: "Processing" });
  await app.waitFor("step_mounting-instructions-PROCESSING");

  await app.host.send("state", { algorithm: "Enhanced", status: "Done", bones: [{ bone: "LeftUpperLeg", issue: "Applied" }] });
  await app.waitFor("step_mounting-result-applied");
  expect(app.shows("step_mounting-verify-title")).toBe(true);
  await app.press("step_mounting-close");

  await app.host.send("state", { status: "WaitingForMovement", motion: "Stand" });
  await app.waitFor("step_mounting-motion-Stand-title");
  await app.host.send("state", { status: "ErrorTimeout" });
  await app.waitFor("step_mounting-status-ERROR_TIMEOUT");
  expect(app.shows("step_mounting-retry")).toBe(true);
  await app.press("step_mounting-close");
  expect(app.shows("step_mounting-title")).toBe(false);

  await app.host.send("state", { status: "WaitingForMovement", motion: "Stand" });
  await app.waitFor("step_mounting-motion-Stand-title");
  await app.press("step_mounting-cancel");
  expect(app.shows("step_mounting-title")).toBe(false);

  // Errors encountered while suppressed (on /onboarding/mounting/step) do not pop up on leave.
  await app.host.send("suppressed", true);
  await app.host.send("state", { status: "ErrorTimeout" });
  expect(app.shows("step_mounting-title")).toBe(false);
  await app.host.send("suppressed", false);
  expect(app.shows("step_mounting-title")).toBe(false);

  await app.host.send("state", { status: "WaitingForMovement", motion: "Stand" });
  await app.waitFor("step_mounting-motion-Stand-title");
});

test("BodyAssignmentPage renders separate Controller and Fallback wrist occupants and BodyProportionsManualPage calibrates arms from controllers", async () => {
  const app = await open("../test/fixtures/assignmentAndArms.tsx", {
    width: 1280,
    height: 800,
    platform: "linux",
    host: {},
  });
  await app.waitFor("id:assignment-arms-fixture");

  // Both wrist lanes render separately on LeftHand and RightHand with distinct icons and role badges.
  await app.waitFor("id:slot-occupant-LeftHand-controller");
  await app.waitFor("id:slot-occupant-LeftHand-tracker");
  await app.waitFor("id:slot-occupant-RightHand-controller");
  await app.waitFor("id:slot-occupant-RightHand-tracker");
  expect(app.shows("onboarding-assign_trackers-role-controller")).toBe(true);
  expect(app.shows("onboarding-assign_trackers-role-fallback")).toBe(true);
  expect(app.shows("Left Controller")).toBe(true);
  expect(app.shows("Tracker 60701")).toBe(true);

  // Toggling `showAll` in wide mode (11 cards in right column including dual-occupant RightHand)
  // keeps every slot card strictly non-overlapping vertically.
  await app.press("onboarding-assign_trackers-show_all");
  await app.waitFor("id:body-slot-LowerChest");
  await app.waitFor("id:body-slot-LowerWaist");
  const rightColumnBones = [
    "UpperChest",
    "LowerChest",
    "RightShoulder",
    "RightUpperArm",
    "RightLowerArm",
    "RightHand",
    "UpperWaist",
    "LowerWaist",
    "RightUpperLeg",
    "RightLowerLeg",
    "RightFoot",
  ] as const;
  let prevBottom = -Infinity;
  for (const bone of rightColumnBones) {
    const rect = app.layout(`id:body-slot-${bone}`);
    expect(rect).not.toBeNull();
    expect(rect!.y).toBeGreaterThanOrEqual(prevBottom - 0.5);
    prevBottom = rect!.y + rect!.height;
  }

  // Active fallback switches the physical wrist IMU role badge to live Fallback status.
  await app.host.send("fallbackActive", true);
  await app.waitFor("tracker-status-fallback");
  await app.host.send("fallbackActive", false);
  await app.waitFor("onboarding-assign_trackers-role-fallback");

  // A tap-setup event fired before a body part is armed must NOT auto-assign when opening the modal;
  // only a fresh tap after arming assigns the tracker.
  await app.host.send("tapSetup", { seq: 1, key: { slot: 3, generation: 1 } });

  // Pressing LeftHand opens the tap modal with separate Controller and Fallback occupant rows;
  // unassigning Fallback keeps Controller assigned.
  await app.press("id:body-slot-LeftHand");
  await app.waitFor("id:part-occupant-LeftHand-external");
  await app.waitFor("id:part-occupant-LeftHand-physical");
  await app.press("onboarding-assign_trackers-mobile-unassign:onboarding-assign_trackers-role-fallback");
  expect(app.shows("id:slot-occupant-LeftHand-controller")).toBe(true);
  expect(app.shows("id:slot-occupant-LeftHand-tracker")).toBe(false);

  // Arming UpperChest with a stale seq=1 tap must stay unassigned until a fresh seq=2 tap arrives.
  await app.press("id:body-slot-UpperChest");
  await app.waitFor("onboarding-assign_trackers-tap_modal-title");
  await new Promise<void>((resolve) => setTimeout(resolve, 140));
  expect(app.shows("id:slot-occupant-UpperChest-tracker")).toBe(false);
  await app.host.send("tapSetup", { seq: 2, key: { slot: 1, generation: 1 } });
  await app.waitFor("id:slot-occupant-UpperChest-tracker");
  await app.press("id:tab-manual-props");
  await app.press("id:proportions-transfer-tools");
  await app.waitFor("id:manual-arms-from-controllers");
  await app.press("id:manual-arms-from-controllers");
  await app.waitFor("2s");
  expect(app.shows("text:armUpdates:0")).toBe(true);
  await app.press("id:manual-arms-from-controllers");
  await app.waitFor("onboarding-manual_proportions-arms_from_controllers");
  expect(app.shows("text:armUpdates:0")).toBe(true);

  await app.host.send("delayMs", 0);
  await app.press("id:manual-arms-from-controllers");
  await app.waitFor("text:armUpdates:1");

  // Main Body Proportions landing page (`BodyProportionsScaledPage`) opens the guided Arm Length panel:
  // Step 1 alone yields an applicable preview, and optional Steps 2 & 3 refine shoulder width and upper/lower split.
  await app.press("id:tab-scaled-props");
  await app.waitFor("id:scaled-arms-from-controllers");
  await app.press("id:scaled-arms-from-controllers");
  await app.waitFor("id:arm-measure-panel");
  await app.waitFor("id:arm-measure-guide");
  await app.waitFor("id:arm-measure-live-status");
  await app.press("id:arm-measure-start");
  await app.waitFor("id:arm-measure-preview");
  expect(app.shows("id:arm-measure-preview-shoulders")).toBe(false);
  await app.press("id:arm-measure-apply");
  await app.waitFor("id:arm-measure-applied");
  await app.waitFor("text:armUpdates:2");
  expect(app.shows("text:shouldersCm:none")).toBe(true);

  // Re-open and run all 3 poses (T-Pose -> Forward Reach -> 90-degree Bent Elbows) to verify shoulder width + split apply.
  await app.press("id:scaled-arms-from-controllers");
  await app.waitFor("id:arm-measure-panel");
  await app.press("id:arm-measure-start");
  await app.waitFor("id:arm-measure-preview");
  await app.press("id:arm-measure-forward");
  await app.waitFor("id:arm-measure-preview-shoulders");
  await app.press("id:arm-measure-bent");
  await app.waitFor("id:arm-measure-bent-clear");
  await app.press("id:arm-measure-apply");
  await app.waitFor("text:armUpdates:3");
  await app.waitFor("text:shouldersCm:42.0");
});

test("height measurement requires live devices and keeps manual height after cancellation", async () => {
  const app = await open("../test/fixtures/assignmentAndArms.tsx", { width: 1380, height: 960, platform: "linux" });
  await app.host.send("armAvailable", false);
  await app.press("id:tab-scaled-props");
  await app.waitFor("calibration-height-devices_required");
  await app.press("id:height-step-plus-small");
  await app.waitFor("text:1.73 m");
  expect(app.shows("id:macro-hip-slider")).toBe(true);
  expect(app.shows("id:macro-knee-slider")).toBe(true);
  await app.press("label:calibration-height-eye_details · 1.61 m");
  await app.waitFor("id:height-eye-readout");
  await app.press("id:height-eye-step-plus-small");
  await app.waitFor("text:1.62 m");
  await app.waitFor("text:1.73 m");
  await app.host.send("armAvailable", true);
  await app.press("id:start-height-calibration");
  await app.waitFor("onboarding-user_height-calibration-RECORDING_FLOOR");
  expect(app.layout("id:height-calibration-pose")!.height).toBeGreaterThan(400);
  expect(app.shows("calibration-height-tip")).toBe(false);
  expect(app.shows("id:scaled-full-reset")).toBe(false);
  expect(app.shows("id:height-step-plus-small")).toBe(false);
  await app.host.send("armAvailable", false);
  await app.waitFor("calibration-height-devices_required");
  await app.host.send("armAvailable", true);
  await app.waitFor("onboarding-user_height-calibration-RECORDING_FLOOR");
  await app.press("id:cancel-height-calibration");
  await app.waitFor("text:1.73 m");
  expect(app.shows("calibration-height-no_progress")).toBe(false);
  expect(app.shows("id:scaled-full-reset")).toBe(true);
  expect(app.shows("calibration-height-tip")).toBe(false);
  expect(app.shows("id:height-calibration-pose")).toBe(false);
});

test("height guidance fits the pose above Cancel in a short window", async () => {
  const app = await open("../test/fixtures/assignmentAndArms.tsx", { width: 720, height: 440, platform: "linux" });
  await app.host.send("armAvailable", true);
  await app.press("id:tab-scaled-props");
  await app.press("id:start-height-calibration");
  await app.waitFor("id:height-calibration-pose");
  const pose = app.layout("id:height-calibration-pose")!;
  const cancel = app.layout("id:cancel-height-calibration")!;
  expect(pose.height).toBeGreaterThan(140);
  expect(pose.y + pose.height).toBeLessThanOrEqual(cancel.y);
  expect(cancel.y + cancel.height).toBeLessThanOrEqual(440);
  await app.press("id:cancel-height-calibration");
  await app.waitFor("id:start-height-calibration");
});

test("controller 3-point quick measure enforces order, rejects tilted grips, resets on profile switch, and applies measured heights", async () => {
  const app = await open("../test/fixtures/assignmentAndArms.tsx", { width: 1380, height: 960, platform: "linux" });
  await app.host.send("delayMs", 0);
  await app.host.send("armAvailable", true);
  await app.host.send("quickSamples", [
    { ok: true, side: "right", yMetres: 0.06, gravityLocal: [0, 1, 0] },
    { ok: true, side: "right", yMetres: 0.56, gravityLocal: [0.3, 0.95, 0], tiltDeg: 17.5, tiltOk: false },
    { ok: true, side: "right", yMetres: 0.57, gravityLocal: [0, 1, 0], tiltDeg: 1.1, tiltOk: true },
    { ok: true, side: "right", yMetres: 0.98, gravityLocal: [0, 1, 0], tiltDeg: 1.2, tiltOk: true },
  ]);
  await app.press("id:tab-scaled-props");
  expect(app.shows("id:proportions-tab-game-offsets")).toBe(true);
  await app.press("id:scaled-quick-measure");
  await app.waitFor("id:quick-measure-panel");
  await app.waitFor("id:quick-measure-guide");
  // Floor -> Knee -> Hip order is enforced, and the 3D demonstration tracks each active step.
  await app.waitFor("id:motion-guide-playback-MeasureLegFloor");
  expect(app.enabled("id:quick-measure-knee")).toBe(false);
  expect(app.enabled("id:quick-measure-hip")).toBe(false);
  await app.press("id:quick-measure-floor");
  await app.waitFor("id:motion-guide-playback-MeasureLegKnee");
  expect(app.enabled("id:quick-measure-knee")).toBe(true);
  expect(app.enabled("id:quick-measure-hip")).toBe(false);
  await app.press("id:quick-measure-knee");
  await app.waitFor("id:quick-measure-error");
  expect(app.enabled("id:quick-measure-hip")).toBe(false);
  await app.press("id:quick-measure-knee");
  await app.waitFor("id:motion-guide-playback-MeasureLegHip");
  expect(app.enabled("id:quick-measure-hip")).toBe(true);
  await app.press("id:quick-measure-hip");
  await app.waitFor("id:quick-measure-preview");

  // Switching profile mid-wizard resets captured preview so profile A cannot apply to profile B.
  await app.host.send("profileEpoch", 2);
  await app.waitFor("id:quick-measure-preview", { state: "gone" });
  expect(app.enabled("id:quick-measure-knee")).toBe(false);

  // Fresh capture on profile B applies cleanly.
  await app.host.send("quickSamples", [
    { ok: true, side: "right", yMetres: 0.06, gravityLocal: [0, 1, 0] },
    { ok: true, side: "right", yMetres: 0.57, gravityLocal: [0, 1, 0], tiltDeg: 1.1, tiltOk: true },
    { ok: true, side: "right", yMetres: 0.98, gravityLocal: [0, 1, 0], tiltDeg: 1.2, tiltOk: true },
  ]);
  await app.press("id:quick-measure-floor");
  await app.press("id:quick-measure-knee");
  await app.press("id:quick-measure-hip");
  await app.waitFor("id:quick-measure-preview");
  await app.press("id:quick-measure-apply");
  await app.waitFor("id:quick-measure-applied");
  await app.waitFor("text:92.0 cm");
  await app.waitFor("text:51.0 cm");
});

test("scaled proportions keeps 3D preview unobstructed beside controls, and quick measure accepts moderate tilts and room-floor mode", async () => {
  const app = await open("../test/fixtures/assignmentAndArms.tsx", { width: 1380, height: 960, platform: "linux" });
  await app.host.send("delayMs", 0);
  await app.host.send("armAvailable", true);
  await app.host.send("showScaledSkeleton", true);
  await app.press("id:tab-scaled-props");
  await app.waitFor("id:scaled-preview-pane");
  const controls = app.layout("id:macro-proportions-section")!;
  const preview = app.layout("id:scaled-preview-pane")!;
  // Desktop split layout places controls and 3D preview side-by-side without overlapping.
  expect(controls.x + controls.width).toBeLessThanOrEqual(preview.x + 1);
  expect(preview.width).toBeGreaterThanOrEqual(360);

  // Room-floor mode skips floor touch and accepts a 25° tilted grip with a soft warning.
  await app.host.send("quickSamples", [
    { ok: true, side: "right", yMetres: 0.49, gravityLocal: [0, 1, 0], tiltDeg: 0, tiltOk: true },
    { ok: true, side: "right", yMetres: 0.91, gravityLocal: [0.42, 0.91, 0], tiltDeg: 25.0, tiltOk: true, tiltWarn: true },
  ]);
  await app.press("id:scaled-quick-measure");
  await app.waitFor("id:quick-measure-panel");
  await app.press("id:quick-measure-room-floor");
  await app.waitFor("id:quick-measure-room-floor-badge");
  expect(app.enabled("id:quick-measure-knee")).toBe(true);
  await app.press("id:quick-measure-knee");
  expect(app.enabled("id:quick-measure-hip")).toBe(true);
  await app.press("id:quick-measure-hip");
  await app.waitFor("id:quick-measure-preview");
  expect(app.shows("id:quick-measure-tilt-warning")).toBe(true);
  await app.press("id:quick-measure-apply");
  await app.waitFor("id:quick-measure-applied");
  await app.waitFor("text:91.0 cm");
  await app.waitFor("text:49.0 cm");
});

test("scaled height card reflects VR measurements and manual skeleton edits and can adopt skeleton eye height", async () => {
  const app = await open("../test/fixtures/assignmentAndArms.tsx", { width: 1380, height: 960, platform: "linux" });
  await app.press("id:tab-scaled-props");

  await app.host.send("heightState", {
    height: 1.66 / 0.936,
    eye: 1.66,
    skeletonEye: 1.66,
    eyeSource: "measured",
    hasStanding: false,
  });
  await app.waitFor("text:1.77 m");
  expect(app.shows("text:calibration-height-measured_source")).toBe(true);
  expect(app.shows("calibration-height-eye_locked")).toBe(false);

  await app.host.send("heightState", {
    skeletonEye: 1.72,
    hasStanding: false,
  });
  await app.waitFor("text:1.84 m");
  expect(app.shows("text:calibration-height-from_skeleton")).toBe(true);
  await app.waitFor("id:height-eye-mismatch");
  await app.press("id:height-adopt-skeleton-eye");
  await app.waitFor("id:height-eye-mismatch", { state: "gone" });
  await app.waitFor("text:1.84 m");
  expect(app.shows("text:calibration-height-estimated")).toBe(true);
});
