import { expect, test } from "nsh/test";
import { createTestStore, mockStore } from "../../test/fixtures/engineStore";
import {
  createNativeSettingsBackend,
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
  expect(backend.listGameAvatars!(3).avtr_other?.armPercent).toBe(98);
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
    ["dev.example.enabled", { id: "dev.example.enabled", version: "1.0.0", build: 2, api: "1.2", state: "running" }],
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
          api: "1.2",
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
      loaded.set(id, { id, version: "1.0.0", build: 2, api: "1.2", state: "trial" });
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
    [id, { id, version: "2.0.0", build: 2, api: "1.2", state: "running" }],
  ]);
  const prevBackup = {
    meta: { id, name: "Prior Backup", version: "1.0.0", build: 1, api: "1.2", signer: "root" },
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
      loaded.set(id, { id, version: "2.0.0", build: 2, api: "1.2", state: "trial" });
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
    [idB, { id: idB, version: "1.0.0", build: 1, api: "1.2", state: "running" }],
  ]);
  const backups = new Map<string, { meta: Record<string, unknown>; bytes: Uint8Array }>([
    [
      idA,
      {
        meta: { id: idA, name: "Alpha", version: "1.0.0", build: 1, api: "1.2", signer: "root" },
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
      loaded.set(id, { id, version: "1.0.0", build: 1, api: "1.2", state: "trial" });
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
      { id: "dev.example.off", name: "Off Tools", version: "0.2.0", build: 3, api: "1.2", signer: "abc" },
      { id: "dev.example.minimal" },
      { id: "", name: "Empty" },
      { name: "No ID" },
      null,
    ],
  });

  expect(backend.disabledExtensions!()).toEqual([
    { id: "dev.example.off", name: "Off Tools", version: "0.2.0", build: 3, api: "1.2", signer: "abc" },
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
    host: "dev.dangovr.dangofbt", api: "1.2", capabilities: null, signer: "1a2b3c4d5e6f7a8b",
  };
  const backend = createNativeSettingsBackend({
    ...baseAdapter(store),
    listDisabledExtensions: () =>
      Array.from(backups).map((id) => ({ id, name: id, version: "0.1.0", build: 1, api: "1.2", signer: "abc" })),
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
        : [{ id: "dev.example.tools", name: "Tools", version: "1.0.0", build: 2, api: "1.2", signer: "abc" }];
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
    label: "COM4 — Living Room Dongle (SlimeNRF Receiver)",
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

  // 1. Dongle HWID lookup works before opening the console.
  expect(backend.findSerialPortForDongle!("aabb1122")?.id).toBe("COM4");
  expect(backend.findSerialPortForDongle!("unknown")).toBeNull();

  // 2. Normal mode (serialKeepOpen=false): open COM4, leave page -> closes handle but retains viewedPort & logs.
  let latest: import("./settingsBackend").SerialState | null = null;
  let stop = backend.observeSerial!((s) => { latest = s; }, 115200);
  await backend.selectSerialPort!("COM4");
  expect(latest!.openedPort?.id).toBe("COM4");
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

test("liveSettingsBackend parses footAnchor with ankle default and forwards updates on preview and save", async () => {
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
    previewGameOffsets: (offsets) => { previews.push(offsets); },
    setGameOffsets: (offsets) => {
      saves.push(offsets);
      engineState = {
        ...engineState,
        gameOffsets: { ...baseOffsets, enabled: offsets.enabled, footAnchor: offsets.footAnchor },
      };
      return engineState;
    },
  });

  // Omitted footAnchor from native JSON defaults cleanly to "ankle".
  expect(backend.gameOffsets?.()?.footAnchor).toBe("ankle");

  // Preview forwards normalized footAnchor.
  backend.previewGameOffsets!({ ...baseOffsets, enabled: true, footAnchor: "instep" }, 3);
  expect(previews).toHaveLength(1);
  expect((previews[0] as { footAnchor?: string }).footAnchor).toBe("instep");

  // Saving updates persisted footAnchor even when enabled is false.
  await backend.setGameOffsets!({ ...baseOffsets, enabled: false, footAnchor: "classic" }, 3);
  expect((saves[0] as { footAnchor?: string }).footAnchor).toBe("classic");
  expect(backend.gameOffsets?.()?.footAnchor).toBe("classic");

  await backend.setGameOffsets!({ ...baseOffsets, enabled: false, footAnchor: "instep" }, 3);
  expect(backend.gameOffsets?.()?.footAnchor).toBe("instep");

  // Unexpected value from native JSON falls back to "ankle".
  engineState = { ...engineState, gameOffsets: { ...baseOffsets, footAnchor: "unexpected" } };
  await backend.createProfile!("settings", "p2");
  expect(backend.gameOffsets?.()?.footAnchor).toBe("ankle");
});
