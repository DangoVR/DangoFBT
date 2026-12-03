import { expect, test } from "nsh/test";
import { perceptualVolume, resetSoundTypeOf, synthesizeXylophoneWav } from "../desktop/audio";
import { countConnectedTrackers, formatNshShortcut } from "../desktop/trayAndLifecycle";
import type { EngineStore, TrackerKeyId, TrackerSummary } from "../store";
import { createLiveProportionsAdapter, parseImportedProportions, resolveProportionUpdate } from "./calibration/liveProportions";
import type { ProportionMeasurement } from "./calibration/BodyProportionsManualPage";
import { createLiveFirmwareBackend } from "./firmware/liveFirmwareBackend";
import { createNativeSettingsBackend } from "./settings/liveSettingsBackend";
import { createLiveStayAlignedAdapter } from "./stay-aligned/liveStayAligned";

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
    themeId: () => "slime",
    locale: () => "en",
    fastMode: () => false,
    availableLocales: () => ["en", "zh-Hans"],
    setThemeId: () => {},
    setLocale: () => {},
    setFastMode: () => {},
    t: (key) => key,
    tRich: (key) => [{ kind: "Text", text: key }],
    requestReset: async () => ({ kind: "Applied", acceptedRev: 1 }),
    assignTracker: async () => ({ kind: "Applied", acceptedRev: 1 }),
    setPauseTracking: async () => ({ kind: "Applied", acceptedRev: 1 }),
    switchSettingsProfile: async () => { epoch += 1; return { kind: "Applied", acceptedRev: 1 }; },
    switchUserProfile: async () => { epoch += 1; return { kind: "Applied", acceptedRev: 1 }; },
    toggleBvhRecording: async () => ({ kind: "Applied", acceptedRev: 1 }),
    startHeightCalibration: async () => ({ kind: "Applied", acceptedRev: 1 }),
    recenterMocap: async () => ({ kind: "Applied", acceptedRev: 1 }),
    recordStayAlignedPose: async () => ({ kind: "Applied", acceptedRev: 1 }),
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
  await backend.setVrcWarningMuted!("legacyModeOk", true);
  expect(backend.vrcWarnings?.()?.[0]?.muted).toBe(true);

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
  expect(imported).toEqual({ UPPER_LEG: 0.48 });

  let savedHeight = 1.7;
  const calls: string[] = [];
  const handle = createLiveProportionsAdapter({
    store: mockStore(),
    getUserProportions: () => ({
      eyeHeightMetres: savedHeight * 0.936,
      standingHeightMetres: savedHeight,
      customProportions: false,
      measurements: sample,
      heightCalibration: { status: "None" },
      stepMounting: { status: "None" },
    }),
    setUserHeight: (h, epoch) => {
      calls.push(`height:${h}:${epoch}`);
      savedHeight = h;
      return { eyeHeightMetres: h * 0.936, standingHeightMetres: h, customProportions: false, measurements: sample };
    },
    setBoneProportions: (updates, reset, epoch) => {
      calls.push(`props:${Object.keys(updates).join(",")}:${reset}:${epoch}`);
      return { eyeHeightMetres: savedHeight * 0.936, standingHeightMetres: savedHeight, customProportions: !reset, measurements: sample };
    },
    cancelHeightCalibration: () => ({ standingHeightMetres: savedHeight, customProportions: false, measurements: sample }),
    cancelStepMounting: () => ({ standingHeightMetres: savedHeight, customProportions: false, measurements: sample }),
  });

  expect(handle.standingHeightMetres()).toBe(1.7);
  await handle.onApplyHeight({ heightMetres: 1.8, epoch: 3 });
  expect(handle.standingHeightMetres()).toBe(1.8);
  await expect(handle.onApplyHeight({ heightMetres: 1.9, epoch: 2 })).rejects.toThrow("The active profile changed.");
  await handle.onResetDefaults({ epoch: 3 });
  expect(calls).toEqual(["height:1.8:3", "props::true:3"]);
  handle.dispose();
});

test("liveStayAligned forwards toggle, pose enable, reset, and cancel", async () => {
  let enabled = false;
  let standingEnabled = false;
  const calls: string[] = [];
  const snapshot = () => ({
    enabled,
    poses: {
      Standing: { source: "recorded", enabled: standingEnabled, angles: { upperLeg: 1, lowerLeg: 2, foot: 3 } },
      SittingChair: { source: "unrecorded", enabled: false },
      FlatGround: { source: "unrecorded", enabled: false },
    },
    recording: null,
  });
  const handle = createLiveStayAlignedAdapter({
    store: mockStore(),
    getStayAlignedState: snapshot,
    setStayAlignedEnabled: (next) => { calls.push(`enabled:${next}`); enabled = next; return snapshot(); },
    setStayAlignedPoseEnabled: (pose, next) => { calls.push(`pose:${pose}:${next}`); standingEnabled = next; return snapshot(); },
    resetStayAlignedPose: (pose) => { calls.push(`reset:${pose}`); standingEnabled = false; return snapshot(); },
    cancelStayAlignedPoseRecording: () => { calls.push("cancel"); return snapshot(); },
  });

  expect(handle.state()?.enabled).toBe(false);
  await handle.onUpdateStayAligned({ kind: "enabled", enabled: true });
  expect(handle.state()?.enabled).toBe(true);
  await handle.onUpdateStayAligned({ kind: "poseEnabled", pose: "Standing", enabled: true });
  expect(handle.state()?.poses.Standing?.enabled).toBe(true);
  await handle.onUpdateStayAligned({ kind: "resetPose", pose: "Standing" });
  await handle.onCancelPoseRecording("Standing");
  expect(calls).toEqual(["enabled:true", "pose:Standing:true", "reset:Standing", "cancel"]);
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

  // Resetting GUI preferences also disables SteamVR autolaunch.
  await backend.resetSettings!("gui");
  expect(calls).toContain("reset:gui");
  expect(calls).toContain("syncSteamVr:false");
  expect(backend.values?.()?.startWithSteamVr).toBe(false);
  expect(backend.values?.()?.closeWithSteamVr).toBe(false);
});
