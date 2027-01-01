import { signal } from "nsh";
import { expect, test } from "nsh/test";
import { createAnnouncementsController } from "../../desktop/announcements";
import {
  ANNOUNCEMENTS_CACHE_STORAGE_KEY,
  ANNOUNCEMENTS_READ_IDS_STORAGE_KEY,
  createAnnouncementsFeedClient,
  type AnnouncementsStorageAdapter,
} from "../../desktop/announcementsFeed";
import { createTestStore, mockStore } from "../../test/fixtures/engineStore";
import { UNINSTALLED_OFFICIAL_EXTENSIONS_STORAGE_KEY, type StorageLike } from "../../lib/plugins";
import {
  collectNshStorageSnapshot,
  createNativeSettingsBackend,
  MAX_CONFIG_BACKUP_BYTES,
  restoreNshStorageSnapshot,
  type BackupStorageAdapter,
  type NativeSettingsAdapter,
} from "./liveSettingsBackend";

test("liveSettingsBackend wires keybinds, routing, VMC avatar, VRC warnings, logs, and startOnBoot", async () => {
  const store = mockStore();
  let engineState = {
    values: { automaticRouting: false, vmcEnabled: true },
    vrcOscStatus: { avatarId: "avtr_a" },
    profiles: { settings: ["default"], user: ["default"] },
    mutedChecklist: [] as number[],
    shortcuts: [{ id: "YAW_RESET", keys: ["CTRL", "ALT", "Y"], delayMs: 0 }],
    routing: { Hip: { driver: "on", vrchat: "off", vmc: "required" } },
    driverBindings: "waiting" as const,
    vmcAvatar: null as string | null,
  };
  let warnings = [
    { id: "legacyModeOk", kind: "bool", current: true, recommended: false, valid: false, muted: false },
    {
      id: "spineModeOk", kind: "spineMode", current: "LOCK_BOTH",
      recommended: ["LOCK_HIP", "LOCK_HEAD"], valid: false, muted: false,
    },
  ];
  const calls: string[] = [];
  const backend = createNativeSettingsBackend({
    store,
    getPreferences: () => ({ startOnBoot: false }),
    setPreference: (key, value) => { calls.push(`pref:${key}=${String(value)}`); return { [key]: value }; },
    getEngineSettings: () => engineState,
    setEngineSetting: () => engineState,
    createProfile: () => engineState,
    deleteProfile: () => engineState,
    setChecklistMuted: () => engineState,
    serialStart: () => ({ ports: [], selection: null, openedPort: null, lines: [] }),
    serialPoll: () => ({ ports: [], selection: null, openedPort: null, lines: [] }),
    serialSendCommand: () => {},
    serialStop: () => {},
    openConfigDirectory: () => {},
    readRawConfig: () => "{}",
    setKeybind: (id, keys, delayMs) => {
      calls.push(`keybind:${id}:${keys.join("+")}:${delayMs}`);
      engineState = { ...engineState, shortcuts: [{ id, keys: [...keys], delayMs }] };
      return engineState;
    },
    listGameAvatars: () => ({ avtr_other: { armPercent: 98 } }),
    clearGameAvatar: () => ({ ...engineState, vrcOscStatus: { avatarId: null } }),
    previewGameOffsets: (offsets, epoch) => { calls.push(`preview:${epoch}:${offsets?.armPercent ?? "clear"}`); },
    async setGameOffsets() {
      const receipt = engineState;
      await Promise.resolve();
      return receipt;
    },
    setBoneRouting: (bones, output, enabled, epoch) => {
      calls.push(`route:${bones.join(",")}:${output}:${enabled}:${epoch}`);
      engineState = { ...engineState, routing: { Hip: { driver: "on", vrchat: enabled ? "on" : "off", vmc: "required" } } };
      return engineState;
    },
    pickVmcAvatarFile: async () => ({ name: "model.vrm", bytes: new Uint8Array([1, 2, 3, 4]) }),
    setVmcAvatarGlb: (name, bytes, epoch) => {
      calls.push(`vmc:${name}:${bytes.length}:${epoch}`);
      engineState = { ...engineState, vmcAvatar: name };
      return engineState;
    },
    clearVmcAvatar: (epoch) => {
      calls.push(`vmc-clear:${epoch}`);
      engineState = { ...engineState, vmcAvatar: null };
      return engineState;
    },
    getVrcWarnings: () => warnings,
    setVrcWarningMuted: (id, muted) => {
      calls.push(`vrc-mute:${id}:${muted}`);
      warnings = warnings.map((w) => w.id === id ? { ...w, muted } : w);
      return warnings;
    },
    getLogs: () => [{ id: "1", timestamp: "2026-11-28T00:00:00.000Z", source: "runtime", level: "info", message: "started" }],
    exportLogs: (level) => { calls.push(`export-logs:${level ?? "all"}`); },
    syncStartOnBoot: async (enabled) => { calls.push(`boot:${enabled}`); },
  });

  expect(backend.shortcuts?.()[0]?.label).toBe("settings-keybinds_yaw-reset");
  await backend.setShortcut!({ id: "YAW_RESET", label: "Yaw", keys: ["CTRL", "SHIFT", "R"], delayMs: 500 });
  expect(backend.shortcuts?.()[0]?.keys).toEqual(["CTRL", "SHIFT", "R"]);

  const draft = {
    enabled: true, armPercent: 95, elbowShiftCm: 1.5, kneeShiftCm: -2,
    ankleHeightCm: 3.5, ankleShiftCm: -1.5,
    hipAnchor: "pelvis" as const, ankleMode: "tracker" as const,
    chestAnchor: "upper" as const, chestRotationPercent: 0,
    currentAvatarId: "avtr_a", legPercent: 102, torsoPercent: 88, chestShiftCm: 1, shoulderPercent: 98, hipPercent: 103,
    proportionsEnabled: true, pointsEnabled: false, footAnchor: "instep" as const,
    points: Array.from({ length: 8 }, () => ({ up: 0, forward: 0 })),
  };
  backend.previewGameOffsets!(draft, 3);
  expect(() => backend.previewGameOffsets!(null, 999)).toThrow("The active profile changed.");
  backend.previewGameOffsets!(null, 3);
  expect(calls.filter((call) => call.startsWith("preview:"))).toEqual(["preview:3:95", "preview:3:clear"]);

  const saving = backend.setGameOffsets!({ ...draft, avatarId: "avtr_a" }, 3);
  engineState = { ...engineState, vrcOscStatus: { avatarId: "avtr_b" } };
  await backend.setRouting!(["Hip"], "vrchat", true, 3);
  await saving;
  expect(backend.vrcOscStatus?.()?.avatarId).toBe("avtr_b");
  expect(backend.routing?.()?.Hip?.vrchat).toBe("on");
  expect(() => backend.listGameAvatars!(999)).toThrow("The active profile changed.");
  await expect(backend.clearGameAvatar!(999)).rejects.toThrow("The active profile changed.");
  expect(backend.vrcOscStatus?.()?.avatarId).toBe("avtr_b");
  await backend.clearGameAvatar!(3);
  expect(backend.vrcOscStatus?.()?.avatarId).toBeNull();
  expect(backend.listGameAvatars!(3).avtr_other).toMatchObject({
    armPercent: 98, hipAnchor: "legs", ankleMode: "skeleton", chestAnchor: "center", chestRotationPercent: 50,
  });
  await expect(backend.setRouting!(["Hip"], "vrchat", false, 999)).rejects.toThrow("The active profile changed.");

  const picked = await backend.pickVmcAvatar!([".vrm", ".glb"]);
  expect(picked).toBe("model.vrm");
  await backend.setVmcAvatar!(picked, 3);
  expect(backend.vmcAvatar?.()).toBe("model.vrm");
  await backend.setVmcAvatar!(null, 3);
  expect(backend.vmcAvatar?.()).toBeNull();

  expect(backend.vrcWarnings?.()?.[0]).toMatchObject({
    id: "legacyModeOk",
    label: "vrc_config-legacy_mode",
    current: "vrc_config-on",
    recommended: "vrc_config-off",
    valid: false,
    muted: false,
  });
  expect(backend.vrcWarnings?.()?.[1]).toMatchObject({
    id: "spineModeOk",
    label: "vrc_config-spine_mode",
    current: "vrc_config-spine_mode-LOCK_BOTH",
    recommended: "vrc_config-spine_mode-LOCK_HIP\nvrc_config-spine_mode-LOCK_HEAD",
    valid: false,
    muted: false,
  });
  await backend.setVrcWarningMuted!("spineModeOk", true);
  expect(backend.vrcWarnings?.()?.[1]?.muted).toBe(true);
  expect(backend.vrcWarnings?.()?.[0]?.muted).toBe(false);

  expect(backend.logs?.()).toHaveLength(1);
  await backend.exportLogs!("warn");

  await backend.set!("startOnBoot", true, 3);
  expect(calls).toContain("boot:true");
  expect(calls).toContain("pref:startOnBoot=true");
  expect(calls).toContain("export-logs:warn");
});

test("liveSettingsBackend hydrates startWithSteamVr, guards errors on sync, persists closeWithSteamVr, and clears on GUI reset", async () => {
  const store = mockStore();
  let engineState = {
    values: { automaticRouting: false },
    profiles: { settings: ["default"], user: ["default"] },
    mutedChecklist: [] as number[],
  };
  let storedPrefs: Record<string, unknown> = { startWithSteamVr: false, closeWithSteamVr: false };
  let failSync = true;
  const calls: string[] = [];

  const backend = createNativeSettingsBackend({
    store,
    getPreferences: () => storedPrefs,
    setPreference: (key, value) => {
      calls.push(`pref:${key}=${String(value)}`);
      storedPrefs = { ...storedPrefs, [key]: value };
      return storedPrefs;
    },
    getEngineSettings: () => engineState,
    setEngineSetting: () => engineState,
    createProfile: () => engineState,
    deleteProfile: () => engineState,
    setChecklistMuted: () => engineState,
    serialStart: () => ({ ports: [], selection: null, openedPort: null, lines: [] }),
    serialPoll: () => ({ ports: [], selection: null, openedPort: null, lines: [] }),
    serialSendCommand: () => {},
    serialStop: () => {},
    openConfigDirectory: () => {},
    readRawConfig: () => "{}",
    steamvrLifecycleSupported: () => true,
    readStartWithSteamVr: async () => true,
    syncStartWithSteamVr: async (enabled) => {
      calls.push(`syncSteamVr:${enabled}`);
      if (failSync) throw new Error("SteamVR installation not found");
    },
    resetSettings: () => {
      calls.push("reset:gui");
      storedPrefs = { startWithSteamVr: false, closeWithSteamVr: false };
      return { preferences: storedPrefs, engine: engineState };
    },
  });

  // Initial readStartWithSteamVr hydration sets startWithSteamVr to true.
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(backend.steamvrLifecycleSupported?.()).toBe(true);
  expect(backend.values?.()?.startWithSteamVr).toBe(true);

  // Failed sync rejects without calling setPreference or flipping persisted state.
  await expect(backend.set!("startWithSteamVr", false, 3)).rejects.toThrow("SteamVR installation not found");
  expect(calls).not.toContain("pref:startWithSteamVr=false");
  expect(backend.values?.()?.startWithSteamVr).toBe(true);

  // Successful sync updates preference cleanly.
  failSync = false;
  await backend.set!("startWithSteamVr", true, 3);
  expect(calls).toContain("syncSteamVr:true");
  expect(calls).toContain("pref:startWithSteamVr=true");

  await backend.set!("closeWithSteamVr", true, 3);
  expect(calls).toContain("pref:closeWithSteamVr=true");
  expect(backend.values?.()?.closeWithSteamVr).toBe(true);

  expect(backend.values?.()?.steamVrOverlay).toBe(false);
  expect(backend.values?.()?.steamVrTrackerAlerts).toBe(true);
  expect(backend.values?.()?.steamVrHidTrackerAlerts).toBe(false);
  expect(backend.values?.()?.steamVrLowBatteryAlerts).toBe(true);
  expect(backend.values?.()?.steamVrCalibrationGuide).toBe(true);
  await backend.set!("steamVrOverlay", true, 3);
  await backend.set!("steamVrHidTrackerAlerts", true, 3);
  await backend.set!("steamVrTrackerAlerts", false, 3);
  await backend.set!("steamVrLowBatteryAlerts", false, 3);
  await backend.set!("steamVrCalibrationGuide", false, 3);
  expect(storedPrefs.steamVrOverlay).toBe(true);
  expect(storedPrefs.steamVrTrackerAlerts).toBe(false);
  expect(storedPrefs.steamVrHidTrackerAlerts).toBe(true);
  expect(storedPrefs.steamVrLowBatteryAlerts).toBe(false);
  expect(storedPrefs.steamVrCalibrationGuide).toBe(false);
  expect(backend.values?.()?.steamVrOverlay).toBe(true);
  expect(backend.values?.()?.steamVrTrackerAlerts).toBe(false);
  expect(backend.values?.()?.steamVrHidTrackerAlerts).toBe(true);
  expect(backend.values?.()?.steamVrLowBatteryAlerts).toBe(false);
  expect(backend.values?.()?.steamVrCalibrationGuide).toBe(false);

  // Resetting GUI preferences also disables SteamVR autolaunch.
  await backend.resetSettings!("gui");
  expect(calls).toContain("reset:gui");
  expect(calls).toContain("syncSteamVr:false");
  expect(backend.values?.()?.startWithSteamVr).toBe(false);
  expect(backend.values?.()?.closeWithSteamVr).toBe(false);
  expect(backend.values?.()?.steamVrOverlay).toBe(false);
  expect(backend.values?.()?.steamVrTrackerAlerts).toBe(true);
  expect(backend.values?.()?.steamVrHidTrackerAlerts).toBe(false);
  expect(backend.values?.()?.steamVrLowBatteryAlerts).toBe(true);
  expect(backend.values?.()?.steamVrCalibrationGuide).toBe(true);
});

test("liveSettingsBackend manages multi-VRM avatar library and custom feedback sound overrides", async () => {
  const store = mockStore();
  let avatars = [{ id: "vrm-1", name: "Existing.vrm", active: true }];
  let customSounds: Record<string, { fileName: string }> = {};
  let engineState: Record<string, unknown> = {
    values: { vmcEnabled: true },
    profiles: { settings: ["default"], user: ["default"] },
    mutedChecklist: [],
    vmcAvatar: "Existing.vrm",
    vmcAvatars: avatars,
  };
  const calls: string[] = [];

  const backend = createNativeSettingsBackend({
    store,
    getPreferences: () => ({ customSounds }),
    setPreference: (key, value) => ({ [key]: value, customSounds }),
    getEngineSettings: () => engineState,
    setEngineSetting: () => engineState,
    createProfile: () => engineState,
    deleteProfile: () => engineState,
    setChecklistMuted: () => engineState,
    serialStart: () => ({ ports: [], selection: null, openedPort: null, lines: [] }),
    serialPoll: () => ({ ports: [], selection: null, openedPort: null, lines: [] }),
    serialSendCommand: () => {},
    serialStop: () => {},
    openConfigDirectory: () => {},
    readRawConfig: () => "{}",
    pickVmcAvatarFile: async () => ({ name: "Second.vrm", bytes: new Uint8Array([9, 8, 7]) }),
    addVmcAvatarGlb: (name, bytes, epoch) => {
      calls.push(`add-vrm:${name}:${bytes.length}:${epoch}`);
      avatars = [...avatars.map((a) => ({ ...a, active: false })), { id: "vrm-2", name, active: true }];
      engineState = { ...engineState, vmcAvatar: name, vmcAvatars: avatars };
      return engineState;
    },
    selectVmcAvatar: (id, epoch) => {
      calls.push(`sel-vrm:${id}:${epoch}`);
      avatars = avatars.map((a) => ({ ...a, active: a.id === id }));
      const selected = avatars.find((a) => a.active);
      engineState = { ...engineState, vmcAvatar: selected?.name ?? null, vmcAvatars: avatars };
      return engineState;
    },
    removeVmcAvatar: (id, epoch) => {
      calls.push(`rm-vrm:${id}:${epoch}`);
      avatars = avatars.filter((a) => a.id !== id);
      engineState = { ...engineState, vmcAvatar: avatars.find((a) => a.active)?.name ?? null, vmcAvatars: avatars };
      return engineState;
    },
    pickSoundFile: async () => ({ name: "chime.wav", bytes: new Uint8Array([0x52, 0x49, 0x46, 0x46]) }),
    setCustomSound: (slot, name, bytes) => {
      calls.push(`set-snd:${slot}:${name}:${bytes.length}`);
      customSounds = { ...customSounds, [slot]: { fileName: name } };
      return { customSounds };
    },
    clearCustomSound: (slot) => {
      calls.push(`clr-snd:${slot}`);
      const next = { ...customSounds };
      delete next[slot];
      customSounds = next;
      return { customSounds };
    },
    onCustomSoundChanged: (slot) => {
      calls.push(`changed-snd:${slot}`);
    },
    resetSettings: () => {
      customSounds = {};
      return { preferences: { customSounds }, engine: engineState };
    },
  });

  expect(backend.vmcAvatars?.()).toHaveLength(1);
  expect(await backend.addVmcAvatar!([".vrm", ".glb"], 3)).toBe(true);
  expect(backend.vmcAvatar?.()).toBe("Second.vrm");
  expect(backend.vmcAvatars?.()).toHaveLength(2);

  await backend.selectVmcAvatar!("vrm-1", 3);
  expect(backend.vmcAvatar?.()).toBe("Existing.vrm");
  await expect(backend.selectVmcAvatar!("vrm-2", 999)).rejects.toThrow("The active profile changed.");

  await backend.removeVmcAvatar!("vrm-2", 3);
  expect(backend.vmcAvatars?.()).toHaveLength(1);

  expect(await backend.pickAndSetCustomSound!("full-reset")).toBe(true);
  expect(backend.customSounds?.()?.["full-reset"]).toBe("chime.wav");
  expect(calls).toContain("changed-snd:full-reset");

  await backend.resetSettings!("gui");
  expect(backend.customSounds?.()?.["full-reset"]).toBeUndefined();
  expect(calls.filter((c) => c === "changed-snd:full-reset")).toHaveLength(2);

  expect(await backend.pickAndSetCustomSound!("full-reset")).toBe(true);
  await backend.clearCustomSound!("full-reset");
  expect(backend.customSounds?.()?.["full-reset"]).toBeUndefined();
  expect(calls.filter((c) => c === "changed-snd:full-reset")).toHaveLength(4);
});

test("liveSettingsBackend exposes driverFallbackStatus and checks epoch on atomic fallback patch", async () => {
  const store = mockStore();
  let engineState = {
    values: {
      driverEnabled: true,
      driverControllerTrackingFallback: false,
      driverControllerTrackingFallbackPoseDeadzone: 0.2,
      driverControllerTrackingFallbackInterpolation: true,
      driverControllerTrackingFallbackInterpolationRange: 0.5,
    },
    profiles: { settings: ["default"], user: ["default"] },
    mutedChecklist: [] as number[],
    driverBindings: "connected" as const,
    driverFallbackStatus: {
      negotiated: true,
      hookStatus: "active" as const,
      left: {
        availability: "missing_hand_imu" as const,
        activeMode: "two_imu_anchored" as const,
        reducedChainTier: "two_imu_arm" as const,
        reducedAvailability: "ready" as const,
        state: "armed" as const,
        reason: "none" as const,
        controllerHardwareId: "LHR-CTRL-L",
        virtualHandSuppressed: true,
        divergenceM: 0.02,
      },
      right: {
        availability: "missing_hand_imu" as const,
        state: "suspended" as const,
        reason: "budget_exhausted" as const,
        controllerHardwareId: null,
        virtualHandSuppressed: false,
        divergenceM: null,
      },
    },
  };
  const patches: unknown[] = [];
  const backend = createNativeSettingsBackend({
    store,
    getPreferences: () => ({}),
    setPreference: () => ({}),
    getEngineSettings: () => engineState,
    setEngineSetting: () => engineState,
    createProfile: () => engineState,
    deleteProfile: () => engineState,
    setChecklistMuted: () => engineState,
    readRawConfig: () => "{}",
    setDriverFallbackSettings: (patch, epoch) => {
      patches.push({ patch, epoch });
      engineState = {
        ...engineState,
        values: {
          ...engineState.values,
          driverControllerTrackingFallback: patch.enabled ?? engineState.values.driverControllerTrackingFallback,
          driverControllerTrackingFallbackPoseDeadzone:
            patch.poseDeadzone ?? engineState.values.driverControllerTrackingFallbackPoseDeadzone,
          driverControllerTrackingFallbackInterpolation:
            patch.interpolation ?? engineState.values.driverControllerTrackingFallbackInterpolation,
          driverControllerTrackingFallbackInterpolationRange:
            patch.interpolationRange ?? engineState.values.driverControllerTrackingFallbackInterpolationRange,
        },
      };
      return engineState;
    },
  });

  expect(backend.driverFallbackStatus?.()?.left.state).toBe("armed");
  expect(backend.driverFallbackStatus?.()?.left.activeMode).toBe("two_imu_anchored");
  expect(backend.driverFallbackStatus?.()?.left.reducedChainTier).toBe("two_imu_arm");
  expect(backend.driverFallbackStatus?.()?.left.reducedAvailability).toBe("ready");
  expect(backend.driverFallbackStatus?.()?.right.reason).toBe("budget_exhausted");
  expect(backend.driverFallbackStatus?.()?.left.virtualHandSuppressed).toBe(true);
  await backend.setDriverFallbackSettings?.({ enabled: true, poseDeadzone: 0.3, interpolationRange: 0.6 }, 3);
  expect(patches.length).toBe(1);
  expect(backend.values?.()?.driverControllerTrackingFallback).toBe(true);
  expect(backend.values?.()?.driverControllerTrackingFallbackPoseDeadzone).toBe(0.3);
  expect(backend.values?.()?.driverControllerTrackingFallbackInterpolationRange).toBe(0.6);

  let staleRejected = false;
  try {
    await backend.setDriverFallbackSettings?.({ enabled: false }, 99);
  } catch {
    staleRejected = true;
  }
  expect(staleRejected).toBe(true);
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

test("liveSettingsBackend preserves dismissed releases when changing subscriptions", async () => {
  const store = mockStore();
  let storedPrefs: Record<string, unknown> = {
    updateChannel: "beta",
    autoCheckUpdates: true,
    lastUpdateCheckAt: 1_750_000_000_123,
    dismissedUpdateVersions: { beta: "26.12.0-beta.9" },
  };
  const calls: string[] = [];

  const backend = createNativeSettingsBackend({
    store,
    getPreferences: () => storedPrefs,
    setPreference: (key, value) => {
      calls.push(`${key}=${String(value)}`);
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

  expect(backend.values?.()?.updateChannel).toBe("beta");
  expect(backend.values?.()?.autoCheckUpdates).toBe(true);
  expect(backend.values?.()?.lastUpdateCheckAt).toBe(1_750_000_000_123);

  await backend.set!("updateChannel", "stable", null);
  await backend.set!("autoCheckUpdates", false, null);
  await backend.set!("lastUpdateCheckAt", 1_760_000_000_999.7, null);

  expect(calls).toEqual([
    "updateChannel=stable",
    "autoCheckUpdates=false",
    "lastUpdateCheckAt=1760000000999",
  ]);
  expect(backend.values?.()?.updateChannel).toBe("stable");
  expect(backend.values?.()?.autoCheckUpdates).toBe(false);
  expect(backend.values?.()?.lastUpdateCheckAt).toBe(1_760_000_000_999);
  expect(backend.values?.()?.dismissedUpdateVersions).toEqual({ beta: "26.12.0-beta.9" });
  const dismissed = { beta: "26.12.0-beta.9", stable: "26.12.0" };
  await backend.set!("dismissedUpdateVersions", dismissed, null);
  expect(storedPrefs.dismissedUpdateVersions).toEqual(dismissed);
  expect(backend.values?.()?.dismissedUpdateVersions).toEqual(dismissed);
  store.dispose();

  const freshStore = mockStore();
  const freshBackend = createNativeSettingsBackend({
    store: freshStore,
    getPreferences: () => ({}),
    setPreference: () => ({}),
    getEngineSettings: () => ({ values: {}, profiles: { settings: ["default"], user: ["default"] }, mutedChecklist: [] }),
    setEngineSetting: () => ({ values: {}, profiles: { settings: ["default"], user: ["default"] }, mutedChecklist: [] }),
    createProfile: () => ({}),
    deleteProfile: () => ({}),
    setChecklistMuted: () => ({}),
    readRawConfig: () => "{}",
  });
  expect(freshBackend.values?.()?.autoCheckUpdates).toBe(true);
  expect(freshBackend.values?.()?.dismissedUpdateVersions).toEqual({});
  freshStore.dispose();
});

/** What the backend reads as it is created, for tests that change one thing. */
function baseAdapter(store: ReturnType<typeof mockStore>): NativeSettingsAdapter {
  const engineState = {
    values: { automaticRouting: false, vmcEnabled: true },
    profiles: { settings: ["default"], user: ["default"] },
    mutedChecklist: [] as number[],
    shortcuts: [],
    routing: {},
    driverBindings: "waiting" as const,
    vmcAvatar: null as string | null,
  };
  return {
    store,
    getPreferences: () => ({ startOnBoot: false }),
    setPreference: (key, value) => ({ [key]: value }),
    getEngineSettings: () => engineState,
    setEngineSetting: () => engineState,
    createProfile: () => engineState,
    deleteProfile: () => engineState,
    setChecklistMuted: () => engineState,
    readRawConfig: () => "{}",
  };
}

test("liveSettingsBackend hot-disables, hot-enables, rolls back failures, and hot-uninstalls extensions", async () => {
  const loaded = new Map<string, import("nsh/extensions").ExtensionInfo>([
    ["dev.example.enabled", { id: "dev.example.enabled", version: "1.0.0", build: 2, api: "2.0", state: "running" }],
  ]);
  const backups = new Map<string, { meta: Record<string, unknown>; bytes: Uint8Array }>([
    [
      "dev.example.disabled",
      {
        meta: {
          id: "dev.example.disabled",
          name: "Disabled Tools",
          version: "0.5.0",
          build: 1,
          api: "2.0",
          signer: "1a2b3c4d5e6f7a8b",
        },
        bytes: new Uint8Array([9, 9, 9]),
      },
    ],
  ]);
  const calls: string[] = [];
  let failUninstall = false;
  let failInstall = false;
  const store = mockStore();

  const backend = createNativeSettingsBackend({
    ...baseAdapter(store),
    listDisabledExtensions: () => Array.from(backups.values()).map((b) => b.meta),
    listLoadedExtensions: () => Array.from(loaded.values()),
    backupExtensionForDisable: (id) => {
      calls.push(`backup:${id}`);
      const ext = loaded.get(id);
      if (!ext) throw new Error(`extension is not installed: ${id}`);
      backups.set(id, {
        meta: { id, name: id, version: ext.version, build: ext.build, api: ext.api, signer: "root" },
        bytes: new Uint8Array([1, 2, 3]),
      });
    },
    readDisabledExtensionBytes: (id) => {
      calls.push(`read-disabled:${id}`);
      const entry = backups.get(id);
      if (!entry) throw new Error(`extension is not disabled: ${id}`);
      return entry.bytes;
    },
    removeDisabledExtension: (id) => {
      calls.push(`remove-disabled:${id}`);
      backups.delete(id);
    },
    installHostExtension: async (bytes) => {
      calls.push(`host-install:${bytes.length}`);
      if (failInstall) throw new Error("activation boom");
      const id = bytes[0] === 9 ? "dev.example.disabled" : "dev.example.enabled";
      loaded.set(id, { id, version: "1.0.0", build: 2, api: "2.0", state: "trial" });
      return { id, ok: true };
    },
    uninstallHostExtension: async (id) => {
      calls.push(`host-uninstall:${id}`);
      if (failUninstall) throw new Error("disk locked");
      loaded.delete(id);
    },
  });

  expect(backend.disabledExtensions!().map((e) => e.id)).toEqual(["dev.example.disabled"]);
  expect(backend.disabledExtensionsError!()).toBeNull();

  // 1. Failed hot-disable rolls back the newly created backup so state stays consistent.
  failUninstall = true;
  await expect(backend.setExtensionDisabled!("dev.example.enabled", true)).rejects.toThrow("disk locked");
  expect(backups.has("dev.example.enabled")).toBe(false);
  expect(loaded.has("dev.example.enabled")).toBe(true);
  failUninstall = false;

  // 2. Successful hot-disable backs up active package, uninstalls from runtime, and updates disabled list.
  await backend.setExtensionDisabled!("dev.example.enabled", true);
  expect(loaded.has("dev.example.enabled")).toBe(false);
  expect(backend.disabledExtensions!().map((e) => e.id)).toEqual([
    "dev.example.disabled",
    "dev.example.enabled",
  ]);

  // 3. Failed hot-enable keeps the disabled backup intact so the user never loses the extension.
  failInstall = true;
  await expect(backend.setExtensionDisabled!("dev.example.disabled", false)).rejects.toThrow("activation boom");
  expect(backups.has("dev.example.disabled")).toBe(true);
  expect(loaded.has("dev.example.disabled")).toBe(false);
  failInstall = false;

  // 4. Successful hot-enable installs bytes via host runtime and removes the disabled backup.
  await backend.setExtensionDisabled!("dev.example.disabled", false);
  expect(loaded.has("dev.example.disabled")).toBe(true);
  expect(backups.has("dev.example.disabled")).toBe(false);
  expect(backend.disabledExtensions!().map((e) => e.id)).toEqual(["dev.example.enabled"]);

  // 5. Uninstall of a disabled extension skips host runtime uninstall and removes its backup.
  const callsBeforeDisabledUninstall = calls.length;
  await backend.uninstallExtension!("dev.example.enabled");
  expect(calls.slice(callsBeforeDisabledUninstall)).toEqual(["remove-disabled:dev.example.enabled"]);
  expect(backend.disabledExtensions!()).toEqual([]);

  // 6. Uninstall of an active extension invokes host runtime uninstall AND cleans any backup.
  const callsBeforeActiveUninstall = calls.length;
  await backend.uninstallExtension!("dev.example.disabled");
  expect(calls.slice(callsBeforeActiveUninstall)).toEqual([
    "host-uninstall:dev.example.disabled",
    "remove-disabled:dev.example.disabled",
  ]);
  expect(loaded.size).toBe(0);
  store.dispose();
});

test("liveSettingsBackend preserves pre-existing disabled backup on failed disable rollback and treats post-enable backup cleanup failure as non-fatal warning", async () => {
  const id = "dev.example.transactional";
  const loaded = new Map<string, import("nsh/extensions").ExtensionInfo>([
    [id, { id, version: "2.0.0", build: 2, api: "2.0", state: "running" }],
  ]);
  const prevBackup = {
    meta: { id, name: "Prior Backup", version: "1.0.0", build: 1, api: "2.0", signer: "root" },
    bytes: new Uint8Array([1, 1]),
  };
  const backups = new Map<string, { meta: Record<string, unknown>; bytes: Uint8Array }>([
    [id, prevBackup],
  ]);
  const stagedPrev = new Map<string, { meta: Record<string, unknown>; bytes: Uint8Array }>();
  const calls: string[] = [];
  let failUninstall = true;
  let failRemove = false;
  let listCount = 0;
  const store = mockStore();

  const backend = createNativeSettingsBackend({
    ...baseAdapter(store),
    listDisabledExtensions: () => {
      listCount += 1;
      return Array.from(backups.values()).map((entry) => entry.meta);
    },
    listLoadedExtensions: () => Array.from(loaded.values()),
    backupExtensionForDisable: (targetId) => {
      calls.push(`backup:${targetId}`);
      const existing = backups.get(targetId);
      if (existing) stagedPrev.set(targetId, existing);
      const ext = loaded.get(targetId)!;
      backups.set(targetId, {
        meta: { id: targetId, name: "Active Build", version: ext.version, build: ext.build, api: ext.api, signer: "root" },
        bytes: new Uint8Array([2, 2]),
      });
    },
    finishDisableBackup: (targetId, commit) => {
      calls.push(`finish-backup:${targetId}:${commit}`);
      if (commit) {
        stagedPrev.delete(targetId);
      } else {
        const prev = stagedPrev.get(targetId);
        stagedPrev.delete(targetId);
        if (prev) backups.set(targetId, prev);
        else backups.delete(targetId);
      }
    },
    readDisabledExtensionBytes: (targetId) => backups.get(targetId)!.bytes,
    removeDisabledExtension: (targetId) => {
      calls.push(`remove-disabled:${targetId}`);
      if (failRemove) throw new Error("permission denied deleting backup");
      backups.delete(targetId);
    },
    installHostExtension: async (bytes) => {
      calls.push(`host-install:${bytes.length}`);
      loaded.set(id, { id, version: "2.0.0", build: 2, api: "2.0", state: "trial" });
      return { id, ok: true };
    },
    uninstallHostExtension: async (targetId) => {
      calls.push(`host-uninstall:${targetId}`);
      if (failUninstall) throw new Error("uninstall locked");
      loaded.delete(targetId);
    },
  });

  // 1. Failed uninstall rolls back staged `.prev` snapshot, restoring build 1 backup intact!
  const listsBeforeRollback = listCount;
  await expect(backend.setExtensionDisabled!(id, true)).rejects.toThrow("uninstall locked");
  expect(calls).toContain(`finish-backup:${id}:false`);
  expect(backups.get(id)?.meta.build).toBe(1);
  expect(backend.disabledExtensions!()[0]?.build).toBe(1);
  expect(listCount).toBeGreaterThan(listsBeforeRollback);

  // 2. Successful disable commits and replaces backup with build 2.
  failUninstall = false;
  await backend.setExtensionDisabled!(id, true);
  expect(calls).toContain(`finish-backup:${id}:true`);
  expect(backups.get(id)?.meta.build).toBe(2);
  expect(loaded.has(id)).toBe(false);

  // 3. Re-enabling succeeds in NSH, then removeDisabledExtension fails:
  // enable MUST NOT reject falsely, plugin is active, disabled list refreshed, and warning surfaces!
  failRemove = true;
  const listsBeforeEnable = listCount;
  await backend.setExtensionDisabled!(id, false);
  expect(loaded.has(id)).toBe(true);
  expect(listCount).toBeGreaterThan(listsBeforeEnable);
  expect(backend.disabledExtensionsError!()).toContain("permission denied deleting backup");

  // 4. Explicit install where removeDisabledExtension fails also resolves honestly with warning!
  await backend.installExtensionBytes!(new Uint8Array([3, 3, 3]));
  expect(backend.disabledExtensionsError!()).toContain("permission denied deleting backup");
  store.dispose();
});

test("liveSettingsBackend keys backup cleanup warnings by extension ID so unrelated operations on another plugin never erase them", async () => {
  const idA = "dev.example.alpha";
  const idB = "dev.example.beta";
  const loaded = new Map<string, import("nsh/extensions").ExtensionInfo>([
    [idB, { id: idB, version: "1.0.0", build: 1, api: "2.0", state: "running" }],
  ]);
  const backups = new Map<string, { meta: Record<string, unknown>; bytes: Uint8Array }>([
    [
      idA,
      {
        meta: { id: idA, name: "Alpha", version: "1.0.0", build: 1, api: "2.0", signer: "root" },
        bytes: new Uint8Array([1]),
      },
    ],
  ]);
  let failRemoveA = true;
  let failCommitB = false;
  const store = mockStore();

  const backend = createNativeSettingsBackend({
    ...baseAdapter(store),
    listDisabledExtensions: () => Array.from(backups.values()).map((entry) => entry.meta),
    listLoadedExtensions: () => Array.from(loaded.values()),
    backupExtensionForDisable: (targetId) => {
      const ext = loaded.get(targetId)!;
      backups.set(targetId, {
        meta: { id: targetId, name: targetId, version: ext.version, build: ext.build, api: ext.api, signer: "root" },
        bytes: new Uint8Array([2]),
      });
    },
    finishDisableBackup: (targetId, commit) => {
      if (commit && targetId === idB && failCommitB) {
        throw new Error("beta prev locked");
      }
    },
    readDisabledExtensionBytes: (targetId) => backups.get(targetId)!.bytes,
    removeDisabledExtension: (targetId) => {
      if (targetId === idA && failRemoveA) {
        throw new Error("alpha backup locked");
      }
      backups.delete(targetId);
    },
    installHostExtension: async (bytes) => {
      const id = bytes[0] === 1 ? idA : idB;
      loaded.set(id, { id, version: "1.0.0", build: 1, api: "2.0", state: "trial" });
      return { id, ok: true };
    },
    uninstallHostExtension: async (targetId) => {
      loaded.delete(targetId);
    },
  });

  // 1. Re-enabling plugin A leaves an unresolved backup cleanup warning for A.
  await backend.setExtensionDisabled!(idA, false);
  expect(backend.disabledExtensionsError!()).toContain(idA);
  expect(backend.disabledExtensionsError!()).toContain("alpha backup locked");

  // 2. Disabling plugin B (and refreshing the disabled list) must NOT clear plugin A's warning!
  await backend.setExtensionDisabled!(idB, true);
  expect(backend.disabledExtensionsError!()).toContain(idA);
  expect(backend.disabledExtensionsError!()).toContain("alpha backup locked");

  // 3. A finishDisableBackup commit warning on plugin B coexists alongside plugin A's warning.
  await backend.setExtensionDisabled!(idB, false);
  failCommitB = true;
  await backend.setExtensionDisabled!(idB, true);
  const combined = backend.disabledExtensionsError!();
  expect(combined).toContain("alpha backup locked");
  expect(combined).toContain("beta prev locked");

  // 4. Clearing plugin A (via uninstall) clears ONLY plugin A's warning; plugin B's remains.
  failRemoveA = false;
  await backend.uninstallExtension!(idA);
  expect(backend.disabledExtensionsError!()).not.toContain("alpha backup locked");
  expect(backend.disabledExtensionsError!()).toContain("beta prev locked");

  // 5. Re-enabling plugin B cleanly removes its backup and clears plugin B's warning.
  await backend.setExtensionDisabled!(idB, false);
  expect(backend.disabledExtensionsError!()).toBeNull();
  store.dispose();
});

test("disabled extension entries are filtered for valid ids and normalized cleanly", () => {
  const store = mockStore();
  const backend = createNativeSettingsBackend({
    ...baseAdapter(store),
    listDisabledExtensions: () => [
      { id: "dev.example.off", name: "Off Tools", version: "0.2.0", build: 3, api: "2.0", signer: "abc" },
      { id: "dev.example.minimal" },
      { id: "", name: "Empty" },
      { name: "No ID" },
      null,
    ],
  });

  expect(backend.disabledExtensions!()).toEqual([
    { id: "dev.example.off", name: "Off Tools", version: "0.2.0", build: 3, api: "2.0", signer: "abc" },
    { id: "dev.example.minimal", name: "dev.example.minimal", version: "", build: 0, api: null, signer: "" },
  ]);
  store.dispose();
});

test("a disabled extension directory the native module cannot list is reported, not shown as empty", () => {
  const store = mockStore();
  const reason = "failed to read updates\\extensions-disabled: Access is denied. (os error 5)";
  const backend = createNativeSettingsBackend({
    ...baseAdapter(store),
    listDisabledExtensions: () => {
      throw new Error(reason);
    },
  });

  expect(backend.disabledExtensions!()).toEqual([]);
  expect(backend.disabledExtensionsError!()).toBe(reason);
  store.dispose();
});

test("liveSettingsBackend reads an extension file once, inspects bytes, hot-installs, and removes stale disabled backup", async () => {
  const backups = new Set<string>(["dev.example.new"]);
  const calls: string[] = [];
  const store = mockStore();
  const info = {
    id: "dev.example.new", name: "New Tools", version: "0.2.0", build: 3, installedBuild: 0,
    host: "dev.dangovr.dangofbt", api: "2.0", capabilities: null, signer: "1a2b3c4d5e6f7a8b",
  };
  const backend = createNativeSettingsBackend({
    ...baseAdapter(store),
    listDisabledExtensions: () =>
      Array.from(backups).map((id) => ({ id, name: id, version: "0.1.0", build: 1, api: "2.0", signer: "abc" })),
    removeDisabledExtension: (id) => {
      calls.push(`remove-disabled:${id}`);
      backups.delete(id);
    },
    readExtensionFile: (path) => {
      calls.push(`read:${path}`);
      return new Uint8Array([4, 5, 6, 7]);
    },
    inspectExtensionBytes: (bytes) => { calls.push(`inspect-bytes:${bytes.length}`); return info; },
    installHostExtension: async (bytes) => {
      calls.push(`host-install:${bytes.length}`);
      return { id: "dev.example.new", ok: true };
    },
  });

  expect(backend.disabledExtensions!().map((e) => e.id)).toEqual(["dev.example.new"]);
  const fileBytes = await backend.readExtensionFile!("C:/me/tools.nshpkg");
  expect(fileBytes.length).toBe(4);
  expect(await backend.inspectExtensionBytes!(fileBytes)).toEqual(info);
  await backend.installExtensionBytes!(fileBytes);
  expect(backend.disabledExtensions!()).toEqual([]);
  expect(calls).toEqual([
    "read:C:/me/tools.nshpkg",
    "inspect-bytes:4",
    "host-install:4",
    "remove-disabled:dev.example.new",
  ]);
  store.dispose();
});

test("async listDisabledExtensions does not overwrite newer mutations when it resolves late", async () => {
  const store = mockStore();
  let resolveInitial!: (value: unknown) => void;
  const initialPromise = new Promise((resolve) => {
    resolveInitial = resolve;
  });
  let callCount = 0;

  const backend = createNativeSettingsBackend({
    ...baseAdapter(store),
    listDisabledExtensions: () => {
      callCount += 1;
      return callCount === 1
        ? initialPromise
        : [{ id: "dev.example.tools", name: "Tools", version: "1.0.0", build: 2, api: "2.0", signer: "abc" }];
    },
    backupExtensionForDisable: () => {},
    readDisabledExtensionBytes: () => new Uint8Array([1]),
    removeDisabledExtension: () => {},
    uninstallHostExtension: async () => {},
  });

  expect(backend.disabledExtensions!()).toEqual([]);

  // Mutation finishes before the slow initial list resolves.
  await backend.setExtensionDisabled!("dev.example.tools", true);
  expect(backend.disabledExtensions!().map((e) => e.id)).toEqual(["dev.example.tools"]);

  // Late initial load carries stale empty data and must be ignored.
  resolveInitial([]);
  await initialPromise;
  await Promise.resolve();
  expect(backend.disabledExtensions!().map((e) => e.id)).toEqual(["dev.example.tools"]);
  store.dispose();
});

test("pickExtensionPackage passes the 64 MiB maxSize limit and surfaces tooLarge as an error", async () => {
  const store = mockStore();
  let seenMaxSize: number | null | undefined;
  const backend = createNativeSettingsBackend({
    ...baseAdapter(store),
    inspectExtensionBytes: async () => ({}),
    pickExtensionFiles: async (options) => {
      seenMaxSize = options?.maxSize;
      return [{ name: "huge.nshpkg", size: 70 * 1024 * 1024, status: "tooLarge", file: null }] as unknown as Awaited<ReturnType<typeof import("nsh").Picker.pickFiles>>;
    },
  });

  await expect(backend.pickExtensionPackage!()).rejects.toThrow("settings-plugins-install-too_large");
  expect(seenMaxSize).toBe(64 * 1024 * 1024);
  store.dispose();
});

test("liveSettingsBackend serial session keeps per-port logs on leave and supports persistent background mode", async () => {
  const store = mockStore();
  const calls: string[] = [];
  let storedPrefs: Record<string, unknown> = { serialKeepOpen: false };
  const com4 = {
    id: "COM4",
    label: "COM4 — SlimeNRF Receiver (VID:1209 PID:7690)",
    product: "Receiver SK",
    kind: "slimenrf-receiver" as const,
    commands: ["get-info", "reboot"] as const,
    serialNumber: "AABB1122",
    matchedDongleId: "AABB1122",
    matchedName: "Living Room Dongle",
    online: true,
    logCount: 1,
  };
  let opened: typeof com4 | null = null;
  let selection: string | null = null;
  let viewedPort: string | null = null;
  let rev = 1;
  const lines = [{ id: "1", text: "boot ok", timeMs: 1000, kind: "device" as const }];

  const snap = (includeLines = true) => ({
    ports: [com4],
    offlineLoggedPorts: [],
    selection,
    viewedPort,
    openedPort: opened,
    reconnecting: false,
    linesRevision: rev,
    lineCount: lines.length,
    lines: includeLines ? [...lines] : [],
  });

  const backend = createNativeSettingsBackend({
    ...baseAdapter(store),
    getPreferences: () => storedPrefs,
    setPreference: (key, value) => {
      storedPrefs = { ...storedPrefs, [key]: value };
      return storedPrefs;
    },
    serialStart: (port, baud) => {
      calls.push(`start:${port ?? "auto"}:${baud}`);
      selection = port;
      if (port === "COM4" || port === null) {
        opened = com4;
        viewedPort = "COM4";
      }
      rev++;
      return snap(true);
    },
    serialResumeAfterTool: (port, baud) => {
      calls.push(`resume:${port ?? "auto"}:${baud}`);
      selection = port;
      opened = com4;
      viewedPort = "COM4";
      rev++;
      return snap(true);
    },
    serialPoll: () => {
      calls.push("poll");
      return snap(true);
    },
    serialPollStatus: () => {
      calls.push("poll-status");
      return snap(false);
    },
    serialCloseSession: () => {
      calls.push("close-session");
      opened = null;
      rev++;
      return snap(false);
    },
    serialDisconnect: () => {
      calls.push("disconnect");
      opened = null;
      selection = null;
      rev++;
      return snap(true);
    },
    serialPauseForTool: () => {
      calls.push("pause-tool");
      opened = null;
      rev++;
      return snap(false);
    },
    serialClear: (port) => {
      calls.push(`clear:${port ?? "null"}`);
      lines.length = 0;
      rev++;
    },
    serialStop: () => {
      calls.push("stop");
      opened = null;
    },
  });

  // 1. Dongle HWID lookup works before opening the console and formats the port label from DTO metadata.
  const matchedPort = backend.findSerialPortForDongle!("aabb1122");
  expect(matchedPort?.id).toBe("COM4");
  expect(matchedPort?.label).toBe("COM4 — Living Room Dongle (SlimeNRF Receiver)");
  expect(backend.findSerialPortForDongle!("unknown")).toBeNull();

  // 2. Normal mode (serialKeepOpen=false): open COM4, leave page -> closes handle but retains viewedPort & logs.
  let latest: import("./settingsBackend").SerialState | null = null;
  let stop = backend.observeSerial!((s) => { latest = s; }, 115200);
  await backend.selectSerialPort!("COM4");
  expect(latest!.openedPort?.id).toBe("COM4");
  expect(latest!.openedPort?.label).toBe("COM4 — Living Room Dongle (SlimeNRF Receiver)");
  expect(backend.serialBackgroundStatus!()).toEqual({
    active: true,
    reconnecting: false,
    portId: "COM4",
    label: "Living Room Dongle",
  });
  stop();
  expect(calls).toContain("close-session");
  expect(backend.serialBackgroundStatus!().active).toBe(false);

  // Returning to the page shows COM4's previous logs without silently reopening the manual port.
  const callsBeforeReturn = calls.length;
  stop = backend.observeSerial!((s) => { latest = s; }, 115200);
  expect(latest!.openedPort).toBeNull();
  expect(latest!.viewedPort).toBe("COM4");
  expect(latest!.lines.map((l) => l.text)).toEqual(["boot ok"]);
  expect(calls.slice(callsBeforeReturn)).toEqual(["poll"]);

  // 3. Persistent mode (serialKeepOpen=true): stays open after leaving page, supports tool suspend/resume and TopBar disconnect.
  await backend.set!("serialKeepOpen", true, null);
  await backend.selectSerialPort!("COM4");
  stop();
  expect(backend.serialBackgroundStatus!()).toEqual({
    active: true,
    reconnecting: false,
    portId: "COM4",
    label: "Living Room Dongle",
  });

  backend.suspendSerialForTool!();
  expect(calls).toContain("pause-tool");
  expect(backend.serialBackgroundStatus!().active).toBe(false);
  backend.resumeSerialAfterTool!();
  expect(calls).toContain("resume:COM4:115200");
  expect(backend.serialBackgroundStatus!().active).toBe(true);

  // Disconnect from another page (e.g. TopBar button) works while console page is unmounted.
  await backend.disconnectSerial!();
  expect(backend.serialBackgroundStatus!().active).toBe(false);

  // 4. requestSerialPort pre-selects the port on next mount.
  backend.requestSerialPort!("COM4");
  stop = backend.observeSerial!((s) => { latest = s; }, 115200);
  expect(latest!.openedPort?.id).toBe("COM4");
  await backend.clearSerialLogs!("COM4");
  expect(latest!.lines).toEqual([]);
  stop();
  store.dispose();
});

test("liveSettingsBackend formats serial DTO port labels and updates them on locale change", async () => {
  const baseStore = mockStore();
  const locale = signal("en");
  const zhKinds: Record<string, string> = {
    "settings-serial-kind-slimenrf_receiver": "SlimeNRF 接收器",
    "settings-serial-kind-slimenrf_tracker": "SlimeNRF 追踪器",
  };
  const store = {
    ...baseStore,
    locale: () => locale(),
    t: (key: string) => (locale() === "zh-Hans" ? (zhKinds[key] ?? key) : key),
  };
  const rawNamed = {
    id: "COM5",
    label: "COM5 — SlimeNRF Receiver (VID:1209 PID:7690)",
    product: "Receiver SK",
    kind: "slimenrf-receiver" as const,
    commands: ["get-info"] as const,
    serialNumber: "aabbcc112233",
    matchedDongleId: "AABBCC112233",
    matchedName: "Living Room Dongle",
    online: true,
    logCount: 1,
  };
  const rawUnnamed = {
    id: "/dev/ttyACM0",
    label: "Receiver SK — /dev/ttyACM0 (VID:1209 PID:7690)",
    product: "Receiver SK",
    kind: "slimenrf-receiver" as const,
    commands: ["get-info"] as const,
    serialNumber: "DD44EE55FF66",
    matchedDongleId: "DD44EE55FF66",
    matchedName: null,
    online: true,
    logCount: 0,
  };
  const rawOffline = {
    id: "COM9",
    label: "COM9 — SlimeNRF Tracker (VID:1209 PID:7692)",
    product: null,
    kind: "slimenrf-tracker" as const,
    commands: ["get-info"] as const,
    serialNumber: null,
    matchedDongleId: null,
    matchedName: null,
    online: false,
    logCount: 4,
  };
  const rawSnap = () => ({
    ports: [rawNamed, rawUnnamed],
    offlineLoggedPorts: [rawOffline],
    selection: "COM5",
    viewedPort: "COM5",
    openedPort: rawNamed,
    reconnecting: false,
    linesRevision: 1,
    lineCount: 0,
    lines: [],
  });
  const backend = createNativeSettingsBackend({
    ...baseAdapter(store),
    serialStart: () => rawSnap(),
    serialPoll: () => rawSnap(),
    serialStop: () => {},
  });

  let latest: import("./settingsBackend").SerialState | null = null;
  const stop = backend.observeSerial!((s) => { latest = s; }, 115200);
  expect(latest!.ports[0]?.label).toBe("COM5 — Living Room Dongle (SlimeNRF Receiver)");
  expect(latest!.ports[1]?.label).toBe("Receiver SK — /dev/ttyACM0 (S/N EE55FF66)");
  expect(latest!.offlineLoggedPorts?.[0]?.label).toBe("COM9 — SlimeNRF Tracker (VID:1209 PID:7692)");
  expect(latest!.openedPort?.label).toBe("COM5 — Living Room Dongle (SlimeNRF Receiver)");

  locale.set("zh-Hans");
  expect(latest!.ports[0]?.label).toBe("COM5 — Living Room Dongle (SlimeNRF 接收器)");
  expect(latest!.openedPort?.label).toBe("COM5 — Living Room Dongle (SlimeNRF 接收器)");
  expect(latest!.ports[1]?.label).toBe("Receiver SK — /dev/ttyACM0 (S/N EE55FF66)");
  expect(latest!.offlineLoggedPorts?.[0]?.label).toBe("COM9 — SlimeNRF Tracker (VID:1209 PID:7692)");

  stop();
  baseStore.dispose();
});

test("game output modes default for legacy profiles and round-trip on preview and save", async () => {
  const store = mockStore();
  const baseOffsets = {
    enabled: false,
    armPercent: 100,
    elbowShiftCm: 0,
    legPercent: 100,
    kneeShiftCm: 0,
    ankleHeightCm: 0,
    ankleShiftCm: 0,
    torsoPercent: 100,
    chestShiftCm: 0,
    shoulderPercent: 100,
    hipPercent: 100,
    proportionsEnabled: true,
    pointsEnabled: true,
    points: Array.from({ length: 8 }, () => ({ up: 0, forward: 0 })),
  };
  let engineState: Record<string, unknown> = {
    values: {},
    profiles: { settings: ["default"], user: ["default"] },
    mutedChecklist: [],
    gameOffsets: { ...baseOffsets },
    gameAvatars: {
      avtr_legacy: { armPercent: 96 },
      avtr_invalid: { hipAnchor: 32.5, chestAnchor: "unknown", chestRotationPercent: 101 },
    },
  };
  const previews: unknown[] = [];
  const saves: unknown[] = [];

  const backend = createNativeSettingsBackend({
    store,
    getPreferences: () => ({}),
    setPreference: () => ({}),
    getEngineSettings: () => engineState,
    setEngineSetting: () => engineState,
    createProfile: () => engineState,
    deleteProfile: () => engineState,
    setChecklistMuted: () => engineState,
    readRawConfig: () => "{}",
    listGameAvatars: () => engineState.gameAvatars,
    previewGameOffsets: (offsets) => { previews.push(offsets); },
    setGameOffsets: (offsets) => {
      saves.push(offsets);
      engineState = {
        ...engineState,
        gameOffsets: offsets,
      };
      return engineState;
    },
  });

  const profileDefaults = { hipAnchor: "legs", ankleMode: "skeleton", chestAnchor: "center", chestRotationPercent: 50 };
  const defaults = { ...profileDefaults, footAnchor: "ankle" };
  expect(backend.gameOffsets?.()).toMatchObject(defaults);
  expect(backend.gameAvatars?.()?.avtr_invalid).toMatchObject(profileDefaults);
  const modes = { hipAnchor: "waist", ankleMode: "tracker", chestAnchor: "lower", chestRotationPercent: 62 } as const;
  backend.previewGameOffsets!({ ...baseOffsets, ...modes, enabled: true, footAnchor: "instep" }, 3);
  expect(previews).toHaveLength(1);
  expect(previews[0]).toMatchObject({ ...modes, footAnchor: "instep" });

  await backend.setGameOffsets!({ ...baseOffsets, ...modes, enabled: false, footAnchor: "classic" }, 3);
  expect(saves[0]).toMatchObject({ ...modes, footAnchor: "classic" });
  expect(backend.gameOffsets?.()).toMatchObject({ ...modes, footAnchor: "classic" });
  expect(backend.gameAvatars?.()?.avtr_legacy).toMatchObject(profileDefaults);
  expect(backend.gameAvatars?.()?.avtr_legacy?.points).toBeUndefined();

  await backend.setGameOffsets!({ ...baseOffsets, ...modes, enabled: false, footAnchor: "instep" }, 3);
  expect(backend.gameOffsets?.()?.footAnchor).toBe("instep");

  const override = {
    ...baseOffsets, ...modes, hipAnchor: 73, footAnchor: "ankle" as const, avatarPoints: true,
    points: baseOffsets.points.map((point, i) => i === 0 ? { up: -2, forward: 3 } : point),
  };
  backend.previewGameOffsets!(override, 3);
  expect(previews[1]).toMatchObject({ hipAnchor: 73, points: override.points, avatarPoints: true });
  await backend.setGameOffsets!({ ...override, avatarId: "avtr_local" }, 3);
  expect(saves[2]).toMatchObject({ hipAnchor: 73, avatarId: "avtr_local", avatarPoints: true, points: override.points });

  engineState = {
    ...engineState,
    gameOffsets: { ...baseOffsets, footAnchor: "unexpected", hipAnchor: "unknown", ankleMode: "foot" },
    gameAvatars: { avtr_local: { hipAnchor: 73, points: override.points } },
  };
  await backend.createProfile!("settings", "p2");
  expect(backend.gameOffsets?.()).toMatchObject(defaults);
  expect(backend.listGameAvatars!(3).avtr_local).toMatchObject({
    hipAnchor: 73, chestAnchor: "center", chestRotationPercent: 50, points: override.points,
  });
});

const TEST_ANNOUNCEMENTS_URL = "https://updates.dangovr.dev/dangofbt/announcements/latest.json";
const TEST_ANNOUNCEMENTS_PUBLIC_KEY = "iojj3XQJ8ZX9UtstPLpdcspnCb8dlBIb83SIAbQPb1w=";
const TEST_ANNOUNCEMENTS_FEED_JSON =
  '{"schemaVersion":1,"id":"dev.dangovr.dangofbt","items":[{"id":"golden-1","category":"notice","publishedAt":"2026-12-21T16:00:00Z","title":{"en":"Golden"},"body":{"en":"Verified"}}]}';
const TEST_ANNOUNCEMENTS_FEED_SIG =
  "5Ch+db1Yla88Rsq/s3Dk+fA+bTuU49U+SRAEeIK3oTxLOEEZeHUlP9Nx+BOkoivFevbGhrkriFKqOdHx+9/dCw==";

function createMemoryStorage(
  initial: Record<string, string> = {},
): BackupStorageAdapter & AnnouncementsStorageAdapter & { data: Map<string, string> } {
  const data = new Map<string, string>(Object.entries(initial));
  return {
    data,
    keys: async () => Array.from(data.keys()),
    getItem: async (key) => data.get(key) ?? null,
    setItem: async (key, value) => {
      data.set(key, value);
    },
    removeItem: async (key) => {
      data.delete(key);
    },
  };
}

function createLoadedAnnouncements(storage: AnnouncementsStorageAdapter) {
  const client = createAnnouncementsFeedClient({
    endpoint: {
      feedUrl: TEST_ANNOUNCEMENTS_URL,
      publicKey: TEST_ANNOUNCEMENTS_PUBLIC_KEY,
    },
    expectedAppId: "dev.dangovr.dangofbt",
    appVersion: "26.12.0",
    storage,
    fetch: async () => {
      throw new Error("unexpected network fetch");
    },
  });
  return createAnnouncementsController({
    session: client,
    locale: () => "en",
    channel: () => "stable",
    desktopSupported: true,
    scheduleDelayed: () => () => {},
  });
}

test("collectNshStorageSnapshot and restoreNshStorageSnapshot exclude transient caches and round-trip string entries", async () => {
  const src = createMemoryStorage({
    [ANNOUNCEMENTS_READ_IDS_STORAGE_KEY]: JSON.stringify({ schemaVersion: 1, readIds: ["golden-1"] }),
    [ANNOUNCEMENTS_CACHE_STORAGE_KEY]: '{"cached":true}',
    "custom.temp.cache": "skip-me",
    "dangofbt.ui.pinned": "1",
  });

  const raw = await collectNshStorageSnapshot(src);
  expect(raw).not.toBeNull();
  const parsed = JSON.parse(raw!) as Record<string, string>;
  expect(Object.keys(parsed)).toEqual([ANNOUNCEMENTS_READ_IDS_STORAGE_KEY, "dangofbt.ui.pinned"]);

  const dst = createMemoryStorage();
  const restored = await restoreNshStorageSnapshot(
    JSON.stringify({
      ...parsed,
      [ANNOUNCEMENTS_CACHE_STORAGE_KEY]: "ignored",
      "other.cache": "ignored",
      "bad.value": 123,
    }),
    dst,
  );
  expect(restored).toBe(2);
  expect(dst.data.get(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY)).toBe(
    JSON.stringify({ schemaVersion: 1, readIds: ["golden-1"] }),
  );
  expect(dst.data.get("dangofbt.ui.pinned")).toBe("1");
  expect(dst.data.has(ANNOUNCEMENTS_CACHE_STORAGE_KEY)).toBe(false);
  expect(dst.data.has("other.cache")).toBe(false);

  const empty = createMemoryStorage({ [ANNOUNCEMENTS_CACHE_STORAGE_KEY]: "{}" });
  const emptySnapshot = await collectNshStorageSnapshot(empty);
  expect(JSON.parse(emptySnapshot)).toEqual({
    [ANNOUNCEMENTS_READ_IDS_STORAGE_KEY]: JSON.stringify({ schemaVersion: 1, readIds: [] }),
  });

  // Restoring a legacy backup with no nsh-storage.json or an omitted readIds key resets stale readIds.
  expect(await restoreNshStorageSnapshot(null, dst)).toBe(0);
  expect(dst.data.get(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY)).toBe(
    JSON.stringify({ schemaVersion: 1, readIds: [] }),
  );

  const dstWithReadIds = createMemoryStorage({
    [ANNOUNCEMENTS_READ_IDS_STORAGE_KEY]: JSON.stringify({ schemaVersion: 1, readIds: ["golden-1"] }),
  });
  expect(await restoreNshStorageSnapshot(JSON.stringify({ "dangofbt.ui.pinned": "2" }), dstWithReadIds)).toBe(1);
  expect(dstWithReadIds.data.get("dangofbt.ui.pinned")).toBe("2");
  expect(dstWithReadIds.data.get(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY)).toBe(
    JSON.stringify({ schemaVersion: 1, readIds: [] }),
  );
});

test("liveSettingsBackend exports and imports config backups over path and bytes flows with NSH Storage, live OS registrations, bindings autoStart, and announcements reload", async () => {
  const store = mockStore();
  const storage = createMemoryStorage({
    [ANNOUNCEMENTS_CACHE_STORAGE_KEY]: JSON.stringify({
      schemaVersion: 1,
      fetchedAtMs: 5000,
      feedUrl: TEST_ANNOUNCEMENTS_URL,
      feedJson: TEST_ANNOUNCEMENTS_FEED_JSON,
      signature: TEST_ANNOUNCEMENTS_FEED_SIG,
    }),
    [ANNOUNCEMENTS_READ_IDS_STORAGE_KEY]: JSON.stringify({
      schemaVersion: 1,
      readIds: ["golden-1"],
    }),
  });
  const announcements = createLoadedAnnouncements(storage);
  await announcements.loadCached();
  expect(announcements.items().length).toBe(1);
  expect(announcements.items()[0]?.read).toBe(true);
  expect(announcements.unreadCount()).toBe(0);

  const calls: string[] = [];
  let savePath: string | null = "/tmp/my-backup.zip";
  let openPath: string | null = "/tmp/restore.zip";

  const backend = createNativeSettingsBackend({
    ...baseAdapter(store),
    backupStorage: storage,
    readStartOnBoot: async () => false,
    readStartWithSteamVr: async () => false,
    setBindingsProviderAutoStart: async (enabled) => {
      calls.push(`bp-autostart:${enabled}`);
    },
    pickSaveConfigBackupPath: async (suggestedName) => {
      calls.push(`pick-save:${suggestedName.startsWith("dangofbt-backup-") && suggestedName.endsWith(".zip")}`);
      return savePath;
    },
    exportConfigBackupToPath: async (path, includeMedia, nshStorageJson) => {
      calls.push(`export:${path ?? "default"}:media=${includeMedia}:hasStorage=${nshStorageJson !== null}`);
      if (nshStorageJson) {
        expect(nshStorageJson).toContain(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY);
        expect(nshStorageJson).not.toContain(ANNOUNCEMENTS_CACHE_STORAGE_KEY);
      }
      return {
        path: path ?? "/config/backups/auto.zip",
        fileCount: includeMedia ? 11 : 8,
        mediaFileCount: includeMedia ? 3 : 0,
        hasNshStorage: nshStorageJson !== null,
        totalBytes: 4096,
      };
    },
    pickOpenConfigBackupPath: async () => openPath,
    inspectConfigBackupFile: async (path) => {
      calls.push(`inspect-file:${path}`);
      return {
        schemaVersion: 1,
        appId: "dev.dangovr.dangofbt",
        appVersion: "26.12.0-beta.9",
        createdAtMs: 1_760_000_000_000,
        fileCount: 8,
        mediaFileCount: 1,
        hasNshStorage: true,
        totalBytes: 4096,
      };
    },
    importConfigBackupFile: async (path) => {
      calls.push(`import-file:${path}`);
      return {
        schemaVersion: 1,
        appId: "dev.dangovr.dangofbt",
        appVersion: "26.12.0-beta.9",
        createdAtMs: 1_760_000_000_000,
        fileCount: 8,
        mediaFileCount: 1,
        hasNshStorage: true,
        totalBytes: 4096,
        nshStorageJson: JSON.stringify({
          [ANNOUNCEMENTS_READ_IDS_STORAGE_KEY]: JSON.stringify({ schemaVersion: 1, readIds: [] }),
        }),
        preferences: {
          dateFormat: "YYYY-MM-DD",
          homeLayout: "table",
          startOnBoot: true,
          startWithSteamVr: true,
          bindingsProviderAutoStart: false,
          customSounds: { "full-reset": { fileName: "bell.wav" } },
        },
        engine: {
          values: { automaticRouting: true, vmcEnabled: false },
          profiles: { settings: ["default", "VR"], user: ["default", "Guest"] },
          mutedChecklist: [],
        },
      };
    },
    onCustomSoundChanged: (slot) => {
      calls.push(`sound-changed:${slot}`);
    },
    onConfigBackupRestored: async () => {
      calls.push("restored-hook");
      await announcements.reloadFromStorage();
    },
  });

  // Export without media, then with media, then cancelled.
  const withoutMedia = await backend.exportConfigBackup!({ includeMedia: false });
  expect(withoutMedia).toMatchObject({ path: "/tmp/my-backup.zip", fileCount: 8, mediaFileCount: 0, hasNshStorage: true });
  const withMedia = await backend.exportConfigBackup!({ includeMedia: true });
  expect(withMedia).toMatchObject({ path: "/tmp/my-backup.zip", fileCount: 11, mediaFileCount: 3, hasNshStorage: true });
  savePath = null;
  expect(await backend.exportConfigBackup!({ includeMedia: false })).toBeNull();

  // Desktop path pick -> inspect -> import reloads preferences, customSounds, engine, NSH Storage,
  // live OS launch registrations, bindingsProviderAutoStart, and already-loaded announcements controller.
  const picked = await backend.pickConfigBackup!();
  expect(picked).toEqual({ kind: "path", path: "/tmp/restore.zip", name: "restore.zip" });
  const preview = await backend.inspectConfigBackup!(picked!);
  expect(preview.appVersion).toBe("26.12.0-beta.9");
  expect(preview.mediaFileCount).toBe(1);

  const imported = await backend.importConfigBackup!(picked!);
  expect(imported.restoredNshStorageKeys).toBe(1);
  expect(imported.storageWarning).toBeUndefined();
  expect(storage.data.get(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY)).toBe(
    JSON.stringify({ schemaVersion: 1, readIds: [] }),
  );
  // Already-loaded announcements controller replaced stale readIds instead of merging them.
  expect(announcements.unreadCount()).toBe(1);
  expect(announcements.items()[0]?.read).toBe(false);
  // Machine-local OS registrations override imported booleans; restored bindingsProviderAutoStart is applied.
  expect(backend.values?.()?.startOnBoot).toBe(false);
  expect(backend.values?.()?.startWithSteamVr).toBe(false);
  expect(backend.values?.()?.bindingsProviderAutoStart).toBe(false);
  expect(calls).toContain("bp-autostart:false");
  expect(backend.values?.()?.dateFormat).toBe("YYYY-MM-DD");
  expect(backend.values?.()?.homeLayout).toBe("table");
  expect(backend.values?.()?.automaticRouting).toBe(true);
  expect(backend.profiles?.().settings).toEqual(["default", "VR"]);
  expect(backend.customSounds?.()?.["full-reset"]).toBe("bell.wav");
  expect(calls).toContain("sound-changed:full-reset");
  expect(calls).toContain("restored-hook");

  openPath = null;
  expect(await backend.pickConfigBackup!()).toBeNull();
  announcements.dispose();
  store.dispose();

  // Mobile / bytes-based picker passes MAX_CONFIG_BACKUP_BYTES and surfaces tooLarge cleanly.
  const mobileStore = mockStore();
  let seenMaxSize: number | null | undefined;
  let pickerMode: "tooLarge" | "ok" = "tooLarge";
  const mobileCalls: string[] = [];
  const mobileBackend = createNativeSettingsBackend({
    ...baseAdapter(mobileStore),
    backupStorage: createMemoryStorage(),
    pickConfigBackupFiles: async (options) => {
      seenMaxSize = options?.maxSize;
      if (pickerMode === "tooLarge") {
        return [{ name: "huge.zip", size: MAX_CONFIG_BACKUP_BYTES + 1, status: "tooLarge", file: null }] as unknown as Awaited<ReturnType<typeof import("nsh").Picker.pickFiles>>;
      }
      return [{
        name: "mobile.zip",
        size: 4,
        status: "read",
        file: { name: "mobile.zip", arrayBuffer: async () => new Uint8Array([0x50, 0x4b, 0x03, 0x04]).buffer },
      }] as unknown as Awaited<ReturnType<typeof import("nsh").Picker.pickFiles>>;
    },
    inspectConfigBackupBytes: async (bytes) => {
      mobileCalls.push(`inspect-bytes:${bytes.length}`);
      return { schemaVersion: 1, appId: "dev.dangovr.dangofbt", appVersion: "26.12.0", createdAtMs: 1, fileCount: 3, mediaFileCount: 0, hasNshStorage: false, totalBytes: 100 };
    },
    importConfigBackupBytes: async (bytes) => {
      mobileCalls.push(`import-bytes:${bytes.length}`);
      return { schemaVersion: 1, appId: "dev.dangovr.dangofbt", appVersion: "26.12.0", createdAtMs: 1, fileCount: 3, mediaFileCount: 0, hasNshStorage: false, totalBytes: 100 };
    },
  });

  await expect(mobileBackend.pickConfigBackup!()).rejects.toThrow("settings-maintenance-backup-too_large");
  expect(seenMaxSize).toBe(MAX_CONFIG_BACKUP_BYTES);

  pickerMode = "ok";
  const mobilePicked = await mobileBackend.pickConfigBackup!();
  expect(mobilePicked?.kind).toBe("bytes");
  await mobileBackend.inspectConfigBackup!(mobilePicked!);
  const mobileImported = await mobileBackend.importConfigBackup!(mobilePicked!);
  expect(mobileImported.fileCount).toBe(3);
  expect(mobileCalls).toEqual(["inspect-bytes:4", "import-bytes:4"]);
  mobileStore.dispose();
});

test("liveSettingsBackend reconciles native UI state on multi-key Storage rejection during backup import and returns a partial warning", async () => {
  const store = mockStore();
  const baseStorage = createMemoryStorage({
    [ANNOUNCEMENTS_CACHE_STORAGE_KEY]: JSON.stringify({
      schemaVersion: 1,
      fetchedAtMs: 5000,
      feedUrl: TEST_ANNOUNCEMENTS_URL,
      feedJson: TEST_ANNOUNCEMENTS_FEED_JSON,
      signature: TEST_ANNOUNCEMENTS_FEED_SIG,
    }),
    [ANNOUNCEMENTS_READ_IDS_STORAGE_KEY]: JSON.stringify({
      schemaVersion: 1,
      readIds: ["golden-1"],
    }),
  });
  const failingStorage: BackupStorageAdapter & AnnouncementsStorageAdapter = {
    keys: () => baseStorage.keys(),
    getItem: (key) => baseStorage.getItem(key),
    removeItem: (key) => baseStorage.removeItem(key),
    setItem: async (key, value) => {
      if (key === "dangofbt.large.blob") {
        throw new Error("ERR_NSH_QUOTA_EXCEEDED");
      }
      await baseStorage.setItem(key, value);
    },
  };
  const announcements = createLoadedAnnouncements(failingStorage);
  await announcements.loadCached();
  expect(announcements.unreadCount()).toBe(0);

  const calls: string[] = [];
  let payloadToImport: string = JSON.stringify({
    [ANNOUNCEMENTS_READ_IDS_STORAGE_KEY]: JSON.stringify({ schemaVersion: 1, readIds: [] }),
    "dangofbt.large.blob": "oversized",
    "dangofbt.ui.extra": "kept",
  });

  const backend = createNativeSettingsBackend({
    ...baseAdapter(store),
    backupStorage: failingStorage,
    readStartOnBoot: async () => false,
    readStartWithSteamVr: async () => false,
    setBindingsProviderAutoStart: async (enabled) => {
      calls.push(`bp-autostart:${enabled}`);
    },
    importConfigBackupFile: async () => ({
      schemaVersion: 1,
      appId: "dev.dangovr.dangofbt",
      appVersion: "26.12.0-beta.9",
      createdAtMs: 1_760_000_000_000,
      fileCount: 7,
      mediaFileCount: 1,
      hasNshStorage: true,
      totalBytes: 4096,
      nshStorageJson: payloadToImport,
      preferences: {
        dateFormat: "YYYY-MM-DD",
        startOnBoot: true,
        startWithSteamVr: true,
        bindingsProviderAutoStart: false,
        customSounds: { "full-reset": { fileName: "chime.wav" } },
      },
      engine: {
        values: { automaticRouting: true },
        profiles: { settings: ["default", "Restored"], user: ["default"] },
        mutedChecklist: [],
      },
    }),
    onCustomSoundChanged: (slot) => {
      calls.push(`sound:${slot}`);
    },
    onConfigBackupRestored: async () => {
      calls.push("announcements-reload");
      await announcements.reloadFromStorage();
    },
  });

  // 1. Multi-key Storage quota failure restores unaffected keys, reconciles all native UI state, and returns storageWarning.
  const partial = await backend.importConfigBackup!({ kind: "path", path: "/tmp/b.zip", name: "b.zip" });
  expect(partial.restoredNshStorageKeys).toBe(2);
  expect(partial.storageWarning).toContain("dangofbt.large.blob");
  expect(partial.storageWarning).toContain("ERR_NSH_QUOTA_EXCEEDED");
  expect(baseStorage.data.get("dangofbt.ui.extra")).toBe("kept");
  expect(backend.values?.()?.dateFormat).toBe("YYYY-MM-DD");
  expect(backend.values?.()?.startOnBoot).toBe(false);
  expect(backend.values?.()?.startWithSteamVr).toBe(false);
  expect(backend.values?.()?.bindingsProviderAutoStart).toBe(false);
  expect(backend.values?.()?.automaticRouting).toBe(true);
  expect(backend.profiles?.().settings).toEqual(["default", "Restored"]);
  expect(backend.customSounds?.()?.["full-reset"]).toBe("chime.wav");
  expect(calls).toContain("bp-autostart:false");
  expect(calls).toContain("sound:full-reset");
  expect(calls).toContain("announcements-reload");
  expect(announcements.unreadCount()).toBe(1);
  expect(announcements.items()[0]?.read).toBe(false);

  // 2. Corrupt JSON payload also reconciles native UI state without aborting refresh.
  payloadToImport = "{not-valid-json";
  const malformed = await backend.importConfigBackup!({ kind: "path", path: "/tmp/c.zip", name: "c.zip" });
  expect(malformed.restoredNshStorageKeys).toBe(0);
  expect(malformed.storageWarning).toBeTruthy();
  expect(backend.profiles?.().settings).toEqual(["default", "Restored"]);

  announcements.dispose();
  store.dispose();
});

test("liveSettingsBackend exportConfigBackup propagates Storage read failures instead of omitting user state", async () => {
  const store = mockStore();
  let exportCalled = false;
  let failMode: "keys" | "getItem" = "keys";
  const brokenStorage: BackupStorageAdapter = {
    keys: async () => {
      if (failMode === "keys") throw new Error("storage keys denied");
      return [ANNOUNCEMENTS_READ_IDS_STORAGE_KEY];
    },
    getItem: async () => {
      if (failMode === "getItem") throw new Error("storage read io error");
      return null;
    },
    setItem: async () => {},
  };

  const backend = createNativeSettingsBackend({
    ...baseAdapter(store),
    backupStorage: brokenStorage,
    pickSaveConfigBackupPath: async () => "/tmp/out.zip",
    exportConfigBackupToPath: async () => {
      exportCalled = true;
      return { path: "/tmp/out.zip", fileCount: 1, mediaFileCount: 0, hasNshStorage: false, totalBytes: 100 };
    },
  });

  await expect(backend.exportConfigBackup!({ includeMedia: false })).rejects.toThrow("storage keys denied");
  expect(exportCalled).toBe(false);

  failMode = "getItem";
  await expect(backend.exportConfigBackup!({ includeMedia: false })).rejects.toThrow("storage read io error");
  expect(exportCalled).toBe(false);
  store.dispose();
});

test("liveSettingsBackend unregisterAllIntegrations handles full success, partial SteamVR failure, and non-SteamVR platforms", async () => {
  const store = mockStore();
  let prefs: Record<string, unknown> = { startWithSteamVr: true, startOnBoot: true };
  let driverError: string | null = null;
  let steamvrSupported = true;
  const calls: string[] = [];

  const backend = createNativeSettingsBackend({
    ...baseAdapter(store),
    getPreferences: () => prefs,
    setPreference: (key, value) => {
      calls.push(`pref:${key}=${String(value)}`);
      prefs = { ...prefs, [key]: value };
      return prefs;
    },
    steamvrLifecycleSupported: () => steamvrSupported,
    steamvrDriverAction: async (action) => {
      calls.push(`driver:${action}`);
      if (driverError) throw new Error(driverError);
      return "Unregistered 1 entry(ies)";
    },
    syncStartWithSteamVr: async (enabled) => {
      calls.push(`steamvr-auto:${enabled}`);
    },
    syncStartOnBoot: async (enabled) => {
      calls.push(`boot:${enabled}`);
    },
  });

  // 1. Full success on SteamVR-capable desktop.
  const full = await backend.unregisterAllIntegrations!();
  expect(full).toEqual({
    steamvrDriver: { status: "ok", detail: "Unregistered 1 entry(ies)" },
    steamvrAutolaunch: { status: "ok" },
    launchAtLogin: { status: "ok" },
    allSucceeded: true,
  });
  expect(backend.values?.()?.startWithSteamVr).toBe(false);
  expect(backend.values?.()?.startOnBoot).toBe(false);
  expect(calls).toEqual([
    "driver:unregister_all",
    "steamvr-auto:false",
    "pref:startWithSteamVr=false",
    "boot:false",
    "pref:startOnBoot=false",
  ]);

  // 2. Partial failure (SteamVR running) still disables autolaunch and launch-at-login cleanly.
  calls.length = 0;
  driverError = "SteamVR is currently running. Close SteamVR and try again.";
  const partial = await backend.unregisterAllIntegrations!();
  expect(partial.allSucceeded).toBe(false);
  expect(partial.steamvrDriver.status).toBe("failed");
  expect(partial.steamvrDriver.detail).toContain("SteamVR is currently running");
  expect(partial.steamvrAutolaunch).toEqual({ status: "ok" });
  expect(partial.launchAtLogin).toEqual({ status: "ok" });
  expect(calls).toEqual([
    "driver:unregister_all",
    "steamvr-auto:false",
    "pref:startWithSteamVr=false",
    "boot:false",
    "pref:startOnBoot=false",
  ]);

  // 3. Non-SteamVR platform (e.g. macOS) skips SteamVR steps and still disables launch-at-login.
  calls.length = 0;
  steamvrSupported = false;
  const macResult = await backend.unregisterAllIntegrations!();
  expect(macResult).toEqual({
    steamvrDriver: { status: "skipped" },
    steamvrAutolaunch: { status: "skipped" },
    launchAtLogin: { status: "ok" },
    allSucceeded: true,
  });
  expect(calls).toEqual(["boot:false", "pref:startOnBoot=false"]);
  store.dispose();
});

test("liveSettingsBackend unregisterAllIntegrations preserves live mismatched toggle states when individual steps fail", async () => {
  const flush = () => new Promise<void>((resolve) => setTimeout(resolve, 10));

  async function runScenario(opts: {
    failDriver?: boolean;
    failSteamVrAuto?: boolean;
    failBoot?: boolean;
  }) {
    const store = mockStore();
    // Persisted ui.json has false/false, while live OS registrations are true/true.
    let prefs: Record<string, unknown> = { startWithSteamVr: false, startOnBoot: false };
    let liveSteamVrAuto = true;
    let liveBoot = true;

    const backend = createNativeSettingsBackend({
      ...baseAdapter(store),
      getPreferences: () => prefs,
      setPreference: (key, value) => {
        prefs = { ...prefs, [key]: value };
        return prefs;
      },
      steamvrLifecycleSupported: () => true,
      readStartWithSteamVr: async () => liveSteamVrAuto,
      readStartOnBoot: async () => liveBoot,
      steamvrDriverAction: async () => {
        if (opts.failDriver) throw new Error("SteamVR running");
        return "ok";
      },
      syncStartWithSteamVr: async (enabled) => {
        if (opts.failSteamVrAuto) throw new Error("SteamVR autolaunch failed");
        liveSteamVrAuto = enabled;
      },
      syncStartOnBoot: async (enabled) => {
        if (opts.failBoot) throw new Error("Launch at Login failed");
        liveBoot = enabled;
      },
    });

    await flush();
    expect(backend.values?.()?.startWithSteamVr).toBe(true);
    expect(backend.values?.()?.startOnBoot).toBe(true);

    const result = await backend.unregisterAllIntegrations!();
    const finalValues = {
      startWithSteamVr: backend.values?.()?.startWithSteamVr,
      startOnBoot: backend.values?.()?.startOnBoot,
    };
    store.dispose();
    return { result, finalValues };
  }

  // Case A: SteamVR autolaunch fails while Launch at Login succeeds -> startWithSteamVr MUST stay true!
  const caseA = await runScenario({ failSteamVrAuto: true });
  expect(caseA.result.allSucceeded).toBe(false);
  expect(caseA.result.steamvrAutolaunch.status).toBe("failed");
  expect(caseA.result.launchAtLogin.status).toBe("ok");
  expect(caseA.finalValues).toEqual({ startWithSteamVr: true, startOnBoot: false });

  // Case B: Launch at Login fails while SteamVR autolaunch succeeds -> startOnBoot MUST stay true!
  const caseB = await runScenario({ failBoot: true });
  expect(caseB.result.allSucceeded).toBe(false);
  expect(caseB.result.steamvrAutolaunch.status).toBe("ok");
  expect(caseB.result.launchAtLogin.status).toBe("failed");
  expect(caseB.finalValues).toEqual({ startWithSteamVr: false, startOnBoot: true });

  // Case C: All steps fail -> both live toggles MUST stay true!
  const caseC = await runScenario({ failDriver: true, failSteamVrAuto: true, failBoot: true });
  expect(caseC.result.allSucceeded).toBe(false);
  expect(caseC.result.steamvrDriver.status).toBe("failed");
  expect(caseC.result.steamvrAutolaunch.status).toBe("failed");
  expect(caseC.result.launchAtLogin.status).toBe("failed");
  expect(caseC.finalValues).toEqual({ startWithSteamVr: true, startOnBoot: true });
});

test("liveSettingsBackend importConfigBackup keeps live launch toggle states when OS queries return null or reject", async () => {
  const flush = () => new Promise<void>((resolve) => setTimeout(resolve, 10));
  const store = mockStore();
  let bootQueryMode: "bool" | "null" | "reject" = "bool";
  let steamvrQueryMode: "bool" | "null" | "reject" = "bool";
  let importedDateFormat = "YYYY-MM-DD";

  const backend = createNativeSettingsBackend({
    ...baseAdapter(store),
    backupStorage: createMemoryStorage(),
    getPreferences: () => ({ startOnBoot: true, startWithSteamVr: false, dateFormat: "auto" }),
    readStartOnBoot: async () => {
      if (bootQueryMode === "null") return null;
      if (bootQueryMode === "reject") throw new Error("launch-at-login query failed");
      return false;
    },
    readStartWithSteamVr: async () => {
      if (steamvrQueryMode === "null") return null;
      if (steamvrQueryMode === "reject") throw new Error("steamvr autolaunch query failed");
      return true;
    },
    importConfigBackupFile: async () => ({
      schemaVersion: 1,
      appId: "dev.dangovr.dangofbt",
      appVersion: "26.12.0",
      createdAtMs: 1_760_000_000_000,
      fileCount: 4,
      mediaFileCount: 0,
      hasNshStorage: false,
      totalBytes: 512,
      preferences: {
        dateFormat: importedDateFormat,
        startOnBoot: true,
        startWithSteamVr: false,
      },
    }),
  });

  // Initial OS hydration establishes live machine states: startOnBoot=false, startWithSteamVr=true.
  await flush();
  expect(backend.values?.()?.startOnBoot).toBe(false);
  expect(backend.values?.()?.startWithSteamVr).toBe(true);

  // When OS queries return null after backup import, keep live machine launch toggles instead of imported values.
  bootQueryMode = "null";
  steamvrQueryMode = "null";
  importedDateFormat = "YYYY-MM-DD";
  await backend.importConfigBackup!({ kind: "path", path: "/tmp/null-os.zip", name: "null-os.zip" });
  expect(backend.values?.()?.dateFormat).toBe("YYYY-MM-DD");
  expect(backend.values?.()?.startOnBoot).toBe(false);
  expect(backend.values?.()?.startWithSteamVr).toBe(true);

  // When OS queries reject after backup import, still keep live machine launch toggles instead of imported values.
  bootQueryMode = "reject";
  steamvrQueryMode = "reject";
  importedDateFormat = "DD.MM.YYYY";
  await backend.importConfigBackup!({ kind: "path", path: "/tmp/err-os.zip", name: "err-os.zip" });
  expect(backend.values?.()?.dateFormat).toBe("DD.MM.YYYY");
  expect(backend.values?.()?.startOnBoot).toBe(false);
  expect(backend.values?.()?.startWithSteamVr).toBe(true);

  store.dispose();
});

test("liveSettingsBackend preserves empty announcement read history across export -> import round-trip and suppresses legacy re-import", async () => {
  const srcStore = mockStore();
  const srcStorage = createMemoryStorage({
    [ANNOUNCEMENTS_CACHE_STORAGE_KEY]: JSON.stringify({
      schemaVersion: 1,
      fetchedAtMs: 5000,
      feedUrl: TEST_ANNOUNCEMENTS_URL,
      feedJson: TEST_ANNOUNCEMENTS_FEED_JSON,
      signature: TEST_ANNOUNCEMENTS_FEED_SIG,
    }),
  });
  let capturedNshStorageJson: string | null = null;
  const srcBackend = createNativeSettingsBackend({
    ...baseAdapter(srcStore),
    backupStorage: srcStorage,
    pickSaveConfigBackupPath: async () => "/tmp/empty-history.zip",
    exportConfigBackupToPath: async (path, _includeMedia, nshStorageJson) => {
      capturedNshStorageJson = nshStorageJson;
      return {
        path,
        fileCount: 4,
        mediaFileCount: 0,
        hasNshStorage: nshStorageJson !== null,
        totalBytes: 1024,
      };
    },
  });

  const exported = await srcBackend.exportConfigBackup!({ includeMedia: false });
  expect(exported?.hasNshStorage).toBe(true);
  expect(capturedNshStorageJson).not.toBeNull();
  const exportedMap = JSON.parse(capturedNshStorageJson!) as Record<string, string>;
  expect(exportedMap[ANNOUNCEMENTS_READ_IDS_STORAGE_KEY]).toBe(
    JSON.stringify({ schemaVersion: 1, readIds: [] }),
  );
  expect(exportedMap[ANNOUNCEMENTS_CACHE_STORAGE_KEY]).toBeUndefined();
  srcStore.dispose();

  // Destination machine has existing read history + an unretired legacy state file.
  const dstStore = mockStore();
  const dstStorage = createMemoryStorage({
    [ANNOUNCEMENTS_CACHE_STORAGE_KEY]: JSON.stringify({
      schemaVersion: 1,
      fetchedAtMs: 5000,
      feedUrl: TEST_ANNOUNCEMENTS_URL,
      feedJson: TEST_ANNOUNCEMENTS_FEED_JSON,
      signature: TEST_ANNOUNCEMENTS_FEED_SIG,
    }),
    [ANNOUNCEMENTS_READ_IDS_STORAGE_KEY]: JSON.stringify({
      schemaVersion: 1,
      readIds: ["golden-1"],
    }),
  });
  let legacyReadCalls = 0;
  const dstClient = createAnnouncementsFeedClient({
    endpoint: {
      feedUrl: TEST_ANNOUNCEMENTS_URL,
      publicKey: TEST_ANNOUNCEMENTS_PUBLIC_KEY,
    },
    expectedAppId: "dev.dangovr.dangofbt",
    appVersion: "26.12.0",
    storage: dstStorage,
    legacyStore: {
      read: async () => {
        legacyReadCalls += 1;
        return {
          stateJson: JSON.stringify({ schemaVersion: 1, readIds: ["golden-1"] }),
          cacheJson: null,
        };
      },
      retire: async () => {},
    },
    fetch: async () => {
      throw new Error("unexpected network fetch");
    },
  });
  const dstAnnouncements = createAnnouncementsController({
    session: dstClient,
    locale: () => "en",
    channel: () => "stable",
    desktopSupported: true,
    scheduleDelayed: () => () => {},
  });
  await dstAnnouncements.loadCached();
  expect(dstAnnouncements.unreadCount()).toBe(0);
  expect(dstAnnouncements.items()[0]?.read).toBe(true);

  let payloadForImport: string | undefined = capturedNshStorageJson!;
  const dstBackend = createNativeSettingsBackend({
    ...baseAdapter(dstStore),
    backupStorage: dstStorage,
    importConfigBackupFile: async () => ({
      schemaVersion: 1,
      appId: "dev.dangovr.dangofbt",
      appVersion: "26.12.0",
      createdAtMs: 1_760_000_000_000,
      fileCount: 4,
      mediaFileCount: 0,
      hasNshStorage: payloadForImport !== undefined,
      totalBytes: 1024,
      ...(payloadForImport !== undefined ? { nshStorageJson: payloadForImport } : {}),
    }),
    onConfigBackupRestored: async () => {
      await dstAnnouncements.reloadFromStorage();
    },
  });

  // 1. Importing the exported empty-history backup clears destination read IDs cleanly.
  const imported = await dstBackend.importConfigBackup!({
    kind: "path",
    path: "/tmp/empty-history.zip",
    name: "empty-history.zip",
  });
  expect(imported.restoredNshStorageKeys).toBe(1);
  expect(dstStorage.data.get(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY)).toBe(
    JSON.stringify({ schemaVersion: 1, readIds: [] }),
  );
  expect(dstAnnouncements.unreadCount()).toBe(1);
  expect(dstAnnouncements.items()[0]?.read).toBe(false);
  expect(legacyReadCalls).toBe(0);

  // 2. Marking read again, then importing an older backup without nshStorageJson also clears destination read IDs.
  await dstAnnouncements.markRead("golden-1");
  expect(dstAnnouncements.unreadCount()).toBe(0);
  payloadForImport = undefined;
  const importedLegacyBackup = await dstBackend.importConfigBackup!({
    kind: "path",
    path: "/tmp/legacy-no-storage.zip",
    name: "legacy-no-storage.zip",
  });
  expect(importedLegacyBackup.restoredNshStorageKeys).toBe(0);
  expect(dstStorage.data.get(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY)).toBe(
    JSON.stringify({ schemaVersion: 1, readIds: [] }),
  );
  expect(dstAnnouncements.unreadCount()).toBe(1);
  expect(dstAnnouncements.items()[0]?.read).toBe(false);
  expect(legacyReadCalls).toBe(0);

  dstAnnouncements.dispose();
  dstStore.dispose();
});

test("liveSettingsBackend surfaces official uninstall-state storage failures via disabledExtensionsError without clobbering corrupt storage", async () => {
  const store = mockStore();
  const data = new Map<string, string>([
    [UNINSTALLED_OFFICIAL_EXTENSIONS_STORAGE_KEY, "{corrupt-json"],
  ]);
  let setCalls = 0;
  const corruptStorage: StorageLike = {
    getItem: async (key) => data.get(key) ?? null,
    setItem: async (key, value) => {
      setCalls += 1;
      data.set(key, value);
    },
  };

  let loaded = [{ id: "dev.dangovr.dangofbt.slimenrf", version: "1.0.0", build: 1, api: "2.0", state: "running" as const }];
  const backend = createNativeSettingsBackend({
    ...baseAdapter(store),
    extensionStorage: corruptStorage,
    listDisabledExtensions: () => [],
    listLoadedExtensions: () => loaded,
    backupExtensionForDisable: () => {},
    readDisabledExtensionBytes: () => new Uint8Array([1, 2, 3]),
    removeDisabledExtension: () => {},
    installHostExtension: async () => ({ id: "dev.dangovr.dangofbt.slimenrf", ok: true }),
    uninstallHostExtension: async () => { loaded = []; },
  });

  // Uninstalling official extension against corrupt storage reports warning and refuses to overwrite.
  await backend.uninstallExtension!("dev.dangovr.dangofbt.slimenrf");
  expect(setCalls).toBe(0);
  expect(data.get(UNINSTALLED_OFFICIAL_EXTENSIONS_STORAGE_KEY)).toBe("{corrupt-json");
  expect(backend.disabledExtensionsError!()).toContain("dev.dangovr.dangofbt.slimenrf");

  // Re-enabling against corrupt storage also surfaces the warning instead of clearing it.
  await backend.setExtensionDisabled!("dev.dangovr.dangofbt.slimenrf", false);
  expect(setCalls).toBe(0);
  expect(backend.disabledExtensionsError!()).toContain("dev.dangovr.dangofbt.slimenrf");

  // Manual install against write-failing storage reports the write error.
  let failWrite = true;
  const writeFailBackend = createNativeSettingsBackend({
    ...baseAdapter(store),
    extensionStorage: {
      getItem: async () => JSON.stringify(["dev.dangovr.dangofbt.slimenrf"]),
      setItem: async () => {
        if (failWrite) throw new Error("storage disk full");
      },
    },
    listDisabledExtensions: () => [],
    removeDisabledExtension: () => {},
    installHostExtension: async () => ({ id: "dev.dangovr.dangofbt.slimenrf", ok: true }),
  });
  await writeFailBackend.installExtensionBytes!(new Uint8Array([9, 9]));
  expect(writeFailBackend.disabledExtensionsError!()).toContain("storage disk full");

  // Once storage recovers, warning clears cleanly.
  failWrite = false;
  await writeFailBackend.installExtensionBytes!(new Uint8Array([9, 9]));
  expect(writeFailBackend.disabledExtensionsError!()).toBeNull();
  store.dispose();
});

test("liveSettingsBackend awaits waitForExtensionDownload before backup/uninstall on disable and before uninstall on removal", async () => {
  const store = mockStore();
  const id = "dev.dangovr.dangofbt.slimenrf";
  const loaded = new Map<string, import("nsh/extensions").ExtensionInfo>([
    [id, { id, version: "1.0.0", build: 1, api: "2.0", state: "running" }],
  ]);
  const backups = new Map<string, { meta: Record<string, unknown>; bytes: Uint8Array }>();
  const events: string[] = [];

  let resolveWait: (() => void) | null = null;
  let waitGate: Promise<void> | null = null;

  const backend = createNativeSettingsBackend({
    ...baseAdapter(store),
    listDisabledExtensions: () => Array.from(backups.values()).map((entry) => entry.meta),
    listLoadedExtensions: () => Array.from(loaded.values()),
    waitForExtensionDownload: async (targetId) => {
      events.push(`wait-start:${targetId}`);
      if (waitGate) {
        await waitGate;
      }
      events.push(`wait-done:${targetId}`);
    },
    backupExtensionForDisable: (targetId) => {
      events.push(`backup:${targetId}`);
      backups.set(targetId, {
        meta: { id: targetId, name: targetId, version: "1.0.0", build: 1, api: "2.0", signer: "root" },
        bytes: new Uint8Array([1, 2, 3]),
      });
    },
    readDisabledExtensionBytes: (targetId) => backups.get(targetId)!.bytes,
    removeDisabledExtension: (targetId) => {
      events.push(`remove-disabled:${targetId}`);
      backups.delete(targetId);
    },
    installHostExtension: async () => {
      events.push(`host-install:${id}`);
      loaded.set(id, { id, version: "1.0.0", build: 1, api: "2.0", state: "running" });
      return { id, ok: true };
    },
    uninstallHostExtension: async (targetId) => {
      events.push(`host-uninstall:${targetId}`);
      loaded.delete(targetId);
    },
  });

  // 1. Disabling waits for waitForExtensionDownload(id) BEFORE backupExtensionForDisable and uninstallHostExtension.
  waitGate = new Promise<void>((resolve) => { resolveWait = resolve; });
  const disablePromise = backend.setExtensionDisabled!(id, true);
  await Promise.resolve();
  await Promise.resolve();
  expect(events).toEqual([`wait-start:${id}`]);
  expect(backups.has(id)).toBe(false);
  expect(loaded.has(id)).toBe(true);

  resolveWait!();
  await disablePromise;
  expect(events).toEqual([
    `wait-start:${id}`,
    `wait-done:${id}`,
    `backup:${id}`,
    `host-uninstall:${id}`,
  ]);

  // 2. Re-enabling does NOT call waitForExtensionDownload.
  events.length = 0;
  waitGate = null;
  await backend.setExtensionDisabled!(id, false);
  expect(events).toEqual([`host-install:${id}`, `remove-disabled:${id}`]);

  // 3. Uninstalling waits for waitForExtensionDownload(id) BEFORE uninstallHostExtension and removeDisabledExtension.
  events.length = 0;
  waitGate = new Promise<void>((resolve) => { resolveWait = resolve; });
  const uninstallPromise = backend.uninstallExtension!(id);
  await Promise.resolve();
  await Promise.resolve();
  expect(events).toEqual([`wait-start:${id}`]);
  expect(loaded.has(id)).toBe(true);

  resolveWait!();
  await uninstallPromise;
  expect(events).toEqual([
    `wait-start:${id}`,
    `wait-done:${id}`,
    `host-uninstall:${id}`,
    `remove-disabled:${id}`,
  ]);
  store.dispose();
});
