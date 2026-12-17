import { expect, test } from "nsh/test";
import {
  createAudioController,
  CUSTOM_SOUND_SLOTS,
  perceptualVolume,
  resetSoundTypeOf,
  SOUND_CUE_KEYS,
  synthesizeSoundCue,
  synthesizeXylophoneWav,
  type SoundHandle,
} from "../desktop/audio";
import { countConnectedTrackers, formatNshShortcut } from "../desktop/trayAndLifecycle";
import { conflictsOnBone, handSlotClass } from "../lib/trackerDisplay";
import type { EngineStore, TrackerKeyId, TrackerSummary } from "../store";
import { createLiveProportionsAdapter, parseImportedProportions, resolveProportionUpdate } from "./calibration/liveProportions";
import type { ProportionMeasurement } from "./calibration/BodyProportionsManualPage";
import { createLiveFirmwareBackend } from "./firmware/liveFirmwareBackend";
import { createNativeSettingsBackend } from "./settings/liveSettingsBackend";
import { createLiveContinuousCalibrationAdapter } from "./continuous-calibration/liveContinuousCalibration";

function mockStore(overrides: Partial<EngineStore> = {}): EngineStore {
  let epoch = 3;
  const trackers = new Map<TrackerKeyId, TrackerSummary>([
    ["0:1", {
      key: { slot: 0, generation: 1 }, rowRevision: 1, tps: 100,
      identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "AA:BB:CC:DD:EE:FF", sensorIndex: 0 } },
      status: { kind: "Active", status: "Ok" },
    }],
    ["1:1", {
      key: { slot: 1, generation: 1 }, rowRevision: 1, tps: 0,
      identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "11:22:33:44:55:66", sensorIndex: 0 } },
      status: { kind: "Disconnected" },
    }],
  ]);
  return {
    applyDelta: () => {},
    tracker: (key) => trackers.get(typeof key === "string" ? key : `${key.slot}:${key.generation}`),
    trackerKeys: () => [...trackers.keys()],
    trackersByKey: () => trackers,
    dongles: () => [],
    activeSettingsProfile: () => "default",
    activeUserProfile: () => "default",
    profileEpoch: () => epoch,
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
    switchSettingsProfile: async () => { epoch += 1; return { kind: "Applied", acceptedRev: 1 }; },
    switchUserProfile: async () => { epoch += 1; return { kind: "Applied", acceptedRev: 1 }; },
    toggleBvhRecording: async () => ({ kind: "Applied", acceptedRev: 1 }),
    startHeightCalibration: async () => ({ kind: "Applied", acceptedRev: 1 }),
    recenterMocap: async () => ({ kind: "Applied", acceptedRev: 1 }),
    dispose: () => {},
    ...overrides,
  };
}

test("audio helpers match perceptual volume curve, WAV PCM header, and reset mapping", () => {
  expect(perceptualVolume(0)).toBe(0);
  expect(perceptualVolume(-10)).toBe(0);
  expect(perceptualVolume(100)).toBe(1);
  const mid = perceptualVolume(50);
  expect(mid).toBeGreaterThan(0.18);
  expect(mid).toBeLessThan(0.25);

  const wav = synthesizeXylophoneWav([220, 330, 440], 0.1);
  expect(wav.byteLength).toBe(44 + 2400 * 2);
  const ascii = (offset: number, len: number) =>
    String.fromCharCode(...wav.slice(offset, offset + len));
  expect(ascii(0, 4)).toBe("RIFF");
  expect(ascii(8, 4)).toBe("WAVE");
  expect(ascii(12, 4)).toBe("fmt ");
  expect(ascii(36, 4)).toBe("data");
  const view = new DataView(wav.buffer, wav.byteOffset, wav.byteLength);
  expect(view.getUint16(20, true)).toBe(1); // PCM
  expect(view.getUint16(22, true)).toBe(1); // mono
  expect(view.getUint32(24, true)).toBe(24_000);
  expect(view.getUint16(34, true)).toBe(16);

  expect(resetSoundTypeOf({ kind: "Full" })).toBe("full");
  expect(resetSoundTypeOf({ kind: "Yaw" })).toBe("yaw");
  expect(resetSoundTypeOf({ kind: "MountingPose" })).toBe("mounting");
  expect(resetSoundTypeOf({ kind: "MountingStep" })).toBeNull();
  expect(resetSoundTypeOf({ kind: "ClearMounting" })).toBeNull();
});

test("desktop shortcut formatter and connected tracker counter", () => {
  expect(formatNshShortcut([])).toBeNull();
  expect(formatNshShortcut(["CTRL", "ALT", "SHIFT", "Y"])).toBe("ctrl+alt+shift+y");
  expect(formatNshShortcut(["SUPER", "1"])).toBe("meta+1");
  expect(countConnectedTrackers(mockStore())).toBe(1);
});

test("liveSettingsBackend wires keybinds, routing, VMC avatar, VRC warnings, logs, and startOnBoot", async () => {
  const store = mockStore();
  let engineState = {
    values: { automaticRouting: false, vmcEnabled: true },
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

  await backend.setRouting!(["Hip"], "vrchat", true, 3);
  expect(backend.routing?.()?.Hip?.vrchat).toBe("on");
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

test("liveProportions resolves length, groupLength, groupRatio, and validated imports", async () => {
  const sample: ProportionMeasurement[] = [
    { bone: "UPPER_LEG", metres: 0.42, minMetres: 0.1, maxMetres: 1.0 },
    { bone: "LOWER_LEG", metres: 0.42, minMetres: 0.1, maxMetres: 1.0 },
  ];
  expect(resolveProportionUpdate(sample, { kind: "length", bone: "UPPER_LEG", metres: 0.45 })).toEqual({ UPPER_LEG: 0.45 });

  const scaled = resolveProportionUpdate(sample, { kind: "groupLength", group: "legs", metres: 1.0 });
  expect(Math.abs(scaled.UPPER_LEG! - 0.5)).toBeLessThan(1e-6);
  expect(Math.abs(scaled.LOWER_LEG! - 0.5)).toBeLessThan(1e-6);

  const rebalanced = resolveProportionUpdate(sample, { kind: "groupRatio", group: "legs", bone: "UPPER_LEG", ratio: 0.6 });
  expect(Math.abs(rebalanced.UPPER_LEG! + rebalanced.LOWER_LEG! - 0.84)).toBeLessThan(1e-6);
  expect(Math.abs(rebalanced.UPPER_LEG! / 0.84 - 0.6)).toBeLessThan(1e-6);

  const imported = parseImportedProportions(JSON.stringify({ version: 1, bones: { UPPER_LEG: 0.48, UNKNOWN: 1.0 } }), sample);
  expect(Math.abs(imported.UPPER_LEG! - 0.48)).toBeLessThan(1e-6);
  expect(resolveProportionUpdate(sample, { kind: "armFromControllers" })).toEqual({ __FROM_CONTROLLERS__: 1 });

  let savedHeight = 1.7;
  let armReady = true;
  const calls: string[] = [];
  const handle = createLiveProportionsAdapter({
    store: mockStore(),
    getUserProportions: () => ({
      eyeHeightMetres: savedHeight * 0.936,
      standingHeightMetres: savedHeight,
      customProportions: false,
      armFromControllersAvailable: armReady,
      measurements: sample,
      heightCalibration: { status: "None" },
      stepMounting: { status: "None" },
    }),
    setUserHeight: (h, epoch) => {
      calls.push(`height:${h}:${epoch}`);
      savedHeight = h;
      return { eyeHeightMetres: h * 0.936, standingHeightMetres: h, customProportions: false, armFromControllersAvailable: armReady, measurements: sample };
    },
    setBoneProportions: (updates, reset, epoch) => {
      calls.push(`props:${Object.keys(updates).join(",")}:${reset}:${epoch}`);
      return { eyeHeightMetres: savedHeight * 0.936, standingHeightMetres: savedHeight, customProportions: !reset, armFromControllersAvailable: armReady, measurements: sample };
    },
    cancelHeightCalibration: () => ({ standingHeightMetres: savedHeight, customProportions: false, armFromControllersAvailable: armReady, measurements: sample }),
    cancelStepMounting: () => ({ standingHeightMetres: savedHeight, customProportions: false, armFromControllersAvailable: armReady, measurements: sample }),
  });

  expect(handle.standingHeightMetres()).toBe(1.7);
  expect(handle.armFromControllersAvailable()).toBe(true);
  await handle.onApplyHeight({ heightMetres: 1.8, epoch: 3 });
  expect(handle.standingHeightMetres()).toBe(1.8);
  await expect(handle.onApplyHeight({ heightMetres: 1.9, epoch: 2 })).rejects.toThrow("The active profile changed.");
  await handle.onChangeProportions({ update: { kind: "armFromControllers" }, epoch: 3 });
  await handle.onResetDefaults({ epoch: 3 });
  expect(calls).toEqual(["height:1.8:3", "props:__FROM_CONTROLLERS__:false:3", "props::true:3"]);
  armReady = false;
  handle.refresh();
  expect(handle.armFromControllersAvailable()).toBe(false);
  handle.dispose();
});

test("liveContinuousCalibration forwards enable/bypass toggles and parses tracker uncertainty state", async () => {
  let enabled = false;
  let bypassed = false;
  const calls: string[] = [];
  const snapshot = () => ({
    enabled,
    bypassed: enabled && bypassed,
    trackers: [
      {
        id: { slot: 0, generation: 1 },
        name: "Hip IMU",
        bone: "Hip",
        status: "Ok",
        locked: !bypassed,
        yawCorrectionDeg: -2.4,
        sigmaDeg: 0.4,
        mountingMismatchDeg: 11.2,
        magEnabled: false,
        reliableReference: false,
      },
    ],
  });
  const handle = createLiveContinuousCalibrationAdapter({
    store: mockStore(),
    getContinuousCalibrationState: snapshot,
    setContinuousCalibrationEnabled: (next) => {
      calls.push(`enabled:${next}`);
      enabled = next;
      if (!enabled) bypassed = false;
      return snapshot();
    },
    setContinuousCalibrationBypass: (next) => {
      calls.push(`bypass:${next}`);
      bypassed = enabled && next;
      return snapshot();
    },
  });

  expect(handle.state()?.enabled).toBe(false);
  expect(handle.state()?.bypassed).toBe(false);
  expect(handle.state()?.trackers?.[0]?.sigmaDeg).toBe(0.4);
  expect(handle.state()?.trackers?.[0]?.mountingMismatchDeg).toBe(11.2);
  await handle.onUpdateContinuousCalibration({ kind: "enabled", enabled: true });
  expect(handle.state()?.enabled).toBe(true);
  await handle.onUpdateContinuousCalibration({ kind: "bypass", bypassed: true });
  expect(handle.state()?.bypassed).toBe(true);
  await handle.onUpdateContinuousCalibration({ kind: "bypass", bypassed: false });
  expect(handle.state()?.bypassed).toBe(false);
  expect(calls).toEqual(["enabled:true", "bypass:true", "bypass:false"]);
  handle.dispose();
});

test("liveFirmwareBackend stages local bin, lists OTA candidates, enqueues, and retries", async () => {
  const targets = [
    { id: "AA:BB:CC:DD:EE:FF", label: "SlimeVR AA:BB", boardId: "BOARD_SLIMEVR", currentVersion: "0.4.0", method: "ota", host: "192.168.1.50", port: 8266 },
  ];
  let jobs: unknown[] = [];
  const calls: string[] = [];
  const fw = createLiveFirmwareBackend({
    firmwareTargets: () => targets,
    firmwareJobs: () => jobs,
    firmwareStageLocalImage: (name, bytes) => {
      calls.push(`stage:${name}:${bytes.length}`);
      return { artifactId: "art-1", label: name };
    },
    firmwareEnqueueOta: (selected, artifactId, version) => {
      calls.push(`enqueue:${selected.map((s) => s.id).join(",")}:${artifactId}:${version}`);
      jobs = [{
        id: "job-1",
        target: targets[0],
        version,
        stage: "failed",
        error: "timeout",
      }];
      return jobs;
    },
    firmwareRetry: (jobId) => {
      calls.push(`retry:${jobId}`);
      jobs = [{
        id: "job-2",
        target: targets[0],
        version: "tracker.bin",
        stage: "complete",
      }];
      return jobs;
    },
    pickLocalBinFile: async () => ({ name: "tracker.bin", bytes: new Uint8Array([0xe9, 0x01, 0x02, 0x03]) }),
  });

  expect(fw.updateBackend.candidates()).toEqual([]);
  await fw.updateBackend.pickLocalImage!();
  expect(fw.updateBackend.selectedLocalImage?.()).toBe("tracker.bin");
  const candidates = fw.updateBackend.candidates()!;
  expect(candidates).toHaveLength(1);
  expect(candidates[0]!.availableVersion).toBe("tracker.bin");

  await fw.updateBackend.enqueue(candidates);
  expect(fw.updateBackend.jobs()[0]!.progress).toEqual({ stage: "failed", error: "timeout", percent: undefined });

  await fw.updateBackend.retry("job-1");
  expect(fw.updateBackend.jobs()[0]!.progress).toEqual({ stage: "complete" });
  expect(calls).toEqual([
    "stage:tracker.bin:4",
    "enqueue:AA:BB:CC:DD:EE:FF:art-1:tracker.bin",
    "retry:job-1",
  ]);
  expect(fw.toolBackend.targets("BOARD_SLIMEVR")).toHaveLength(1);
  expect(fw.toolBackend.targets("BOARD_NODEMCU")).toHaveLength(0);
  fw.dispose();
});

test("liveFirmwareBackend tool flash settles cleanly when job disappears or fails", async () => {
  const otaTarget = {
    id: "AA:BB:CC:DD:EE:FF",
    label: "SlimeVR AA:BB",
    boardId: null as string | null,
    currentVersion: "0.4.0",
    method: "ota" as const,
    host: "192.168.1.50",
    port: 8266 as const,
  };
  let jobs: unknown[] = [];
  let pollCalls = 0;
  const fw = createLiveFirmwareBackend({
    firmwareTargets: () => [
      otaTarget,
      { id: "serial:/dev/ttyUSB0", label: "USB", boardId: null, method: "serial", port: "/dev/ttyUSB0" },
    ],
    firmwareJobs: () => {
      pollCalls += 1;
      return pollCalls >= 2 ? [] : jobs;
    },
    firmwareStageLocalImage: (name) => ({ artifactId: "art-2", label: name }),
    firmwareEnqueueOta: (_selected, _artifactId, version) => {
      jobs = [{ id: "job-transient", target: otaTarget, version, stage: "uploading", percent: 25 }];
      return jobs;
    },
    firmwareRetry: () => jobs,
  });

  // Only OTA targets with matching or null boardId are exposed by toolBackend.targets.
  expect(fw.toolBackend.targets("BOARD_SLIMEVR").map((t) => t.id)).toEqual(["AA:BB:CC:DD:EE:FF"]);

  await expect(
    fw.toolBackend.flash({ artifactId: "art-2", target: otaTarget }, () => {}),
  ).rejects.toThrow("Firmware transfer job is no longer tracked.");
  fw.dispose();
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

  expect(backend.values?.()?.steamVrOverlay).toBe(true);
  expect(backend.values?.()?.steamVrCalibrationGuide).toBe(true);
  await backend.set!("steamVrCalibrationGuide", false, 3);
  await backend.set!("steamVrOverlay", false, 3);
  expect(storedPrefs.steamVrOverlay).toBe(false);
  expect(storedPrefs.steamVrCalibrationGuide).toBe(false);
  expect(backend.values?.()?.steamVrOverlay).toBe(false);
  expect(backend.values?.()?.steamVrCalibrationGuide).toBe(false);

  // Resetting GUI preferences also disables SteamVR autolaunch.
  await backend.resetSettings!("gui");
  expect(calls).toContain("reset:gui");
  expect(calls).toContain("syncSteamVr:false");
  expect(backend.values?.()?.startWithSteamVr).toBe(false);
  expect(backend.values?.()?.closeWithSteamVr).toBe(false);
  expect(backend.values?.()?.steamVrOverlay).toBe(true);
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

test("audio invalidateSlot disposes stale load, readCustomSound errors fall back, and default countdown clicks stay distinct", async () => {
  function deferred<T>() {
    let resolve!: (value: T) => void;
    const promise = new Promise<T>((res) => {
      resolve = res;
    });
    return { promise, resolve };
  }

  const firstLoadDeferred = deferred<SoundHandle>();
  const firstLoadStarted = deferred<void>();
  let stalePlayed = 0;
  let staleDisposed = 0;
  let fallbackPlayed = 0;
  let throwRead = false;
  let nullRead = false;
  const loadedSources: (string | Uint8Array)[] = [];
  const defaultPlays: (string | Uint8Array)[] = [];

  const controller = createAudioController({
    enabled: () => true,
    volumePercent: () => 80,
    readCustomSound: () => {
      if (throwRead) throw new Error("disk read failure");
      if (nullRead) return null;
      return new Uint8Array([1, 2, 3, 4]);
    },
    soundApi: {
      available: async () => true,
      load: (source) => {
        loadedSources.push(source);
        if (loadedSources.length === 1) {
          firstLoadStarted.resolve();
          return firstLoadDeferred.promise;
        }
        if (source instanceof Uint8Array && source.length < 44) {
          return Promise.reject(new Error("corrupt custom wav"));
        }
        return Promise.resolve({
          play: () => {
            fallbackPlayed += 1;
            defaultPlays.push(source);
          },
          dispose: () => {},
        });
      },
    },
  });

  controller.previewSlot("full-reset");
  await firstLoadStarted.promise;

  // Invalidate while first Sound.load is still pending; stale handle must be disposed and never played.
  controller.invalidateSlot("full-reset");
  firstLoadDeferred.resolve({
    play: () => { stalePlayed += 1; },
    dispose: () => { staleDisposed += 1; },
  });
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(staleDisposed).toBe(1);
  expect(stalePlayed).toBe(0);

  // Subsequent preview sees custom bytes fail decode and falls back to built-in asset path.
  controller.previewSlot("full-reset");
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(fallbackPlayed).toBe(1);

  // readCustomSound throwing must also fall back to the built-in asset rather than staying silent.
  controller.invalidateSlot("yaw-reset");
  throwRead = true;
  controller.previewSlot("yaw-reset");
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(fallbackPlayed).toBe(2);

  // When countdown has no custom override, each click loads & plays its own asset rather than collapsing.
  throwRead = false;
  nullRead = true;
  controller.playResetTick("full", 1);
  await new Promise((resolve) => setTimeout(resolve, 10));
  controller.playResetTick("full", 2);
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(fallbackPlayed).toBe(4);
  expect(new Set(defaultPlays.slice(-2)).size).toBe(2);
  controller.dispose();
});

test("pure-code DangoFBT sound cues synthesize valid 24kHz PCM WAVs and expose chime custom slot", () => {
  expect(CUSTOM_SOUND_SLOTS).toContain("chime");
  expect((CUSTOM_SOUND_SLOTS as readonly string[])).not.toContain("mew");
  for (const key of SOUND_CUE_KEYS) {
    const wav = synthesizeSoundCue(key);
    expect(wav.byteLength).toBeGreaterThan(44);
    expect(String.fromCharCode(wav[0]!, wav[1]!, wav[2]!, wav[3]!)).toBe("RIFF");
    expect(String.fromCharCode(wav[8]!, wav[9]!, wav[10]!, wav[11]!)).toBe("WAVE");
    const view = new DataView(wav.buffer, wav.byteOffset, wav.byteLength);
    expect(view.getUint32(24, true)).toBe(24_000);
    expect(view.getUint16(34, true)).toBe(16);
    let peak = 0;
    for (let offset = 44; offset + 1 < wav.byteLength; offset += 2) {
      peak = Math.max(peak, Math.abs(view.getInt16(offset, true)));
    }
    expect(peak).toBeGreaterThan(1000);
    expect(synthesizeSoundCue(key)).toBe(wav);
  }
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

test("wrist coexistence rules allow controller and physical IMU on hands without conflict", () => {
  const controller = {
    identity: { kind: "Persistent" as const, hardwareId: { kind: "Driver" as const, hardwareId: "LHR-CTRL-L" } },
  };
  const handImu = {
    identity: { kind: "Persistent" as const, hardwareId: { kind: "HidRadioV3" as const, hardwareId: [1, 2, 3, 4, 5, 6, 7, 8] as const } },
  };
  const secondImu = {
    identity: { kind: "Persistent" as const, hardwareId: { kind: "Udp" as const, deviceMacOrHost: "AA:BB:CC:DD:EE:01", sensorIndex: 0 } },
  };
  expect(handSlotClass(controller)).toBe("external");
  expect(handSlotClass(handImu)).toBe("physical");
  expect(conflictsOnBone(handImu, controller, "LeftHand")).toBe(false);
  expect(conflictsOnBone(controller, handImu, "RightHand")).toBe(false);
  expect(conflictsOnBone(secondImu, handImu, "LeftHand")).toBe(true);
  expect(conflictsOnBone(handImu, controller, "Hip")).toBe(true);
});
