import { expect, test } from "nsh/test";
import { createEngineStore, createRouter, type Bone, type OverviewDelta, type DangoFbtNativeBridge, type TrackerSummary } from "../store";
import { buildSearchDestinationsIndex, SETTINGS_SEARCH_DESTINATIONS } from "../components/QuickSearchDialog";
import { formatCalendarDate, formatLocalTimestamp } from "../lib/dateFormat";
import { computeAssignmentWarnings, getOfferedBodyParts } from "./assignment/bodyPartPrerequisites";
import { formatBatteryRuntime, formatPacketLossSummary, isTrackerCharging, trackerBatteryPercent, trackerName } from "../lib/trackerDisplay";
import { computeMotionDelta, createTrackerVelocityTracker, quatFromEulerDeg, trackerGlowStyle } from "../lib/trackerVelocity";
import { createNativeSettingsBackend } from "./settings/liveSettingsBackend";
import { createLiveDongleDetailSource, createLiveTrackerDetailSource } from "./tracker/liveDetailSources";
import { gapDurationColor } from "../themes/presets";

function createTestStore() {
  let deliverOverview: ((delta: OverviewDelta) => void) | null = null;
  let deliverUi: ((state: { bvhRecording: boolean; themeId: "dango-dark"; locale: string; fastMode: boolean }) => void) | null = null;
  const dispatched: unknown[] = [];
  const bridge: DangoFbtNativeBridge = {
    onOverview(listener) {
      deliverOverview = listener;
      return () => { deliverOverview = null; };
    },
    onUiState(listener) {
      deliverUi = listener;
      listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
      return () => { deliverUi = null; };
    },
    async dispatchCommand(command) {
      dispatched.push(command);
      return { kind: "Applied", acceptedRev: dispatched.length };
    },
    format: (_locale, key) => key,
    formatRich: (_locale, key) => [{ kind: "Text", text: key }],
  };
  const store = createEngineStore(bridge);
  return {
    store,
    dispatched,
    pushOverview: (delta: OverviewDelta) => deliverOverview?.(delta),
    setFastMode: (fastMode: boolean) => deliverUi?.({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode }),
  };
}

test("tracker motion delta matches upstream quaternion + acceleration formula", () => {
  const identity = { rotationXyzw: [0, 0, 0, 1] as const, accelMps2: [0, 0, 0] as const };
  expect(computeMotionDelta(identity, identity)).toBe(0);

  // Small 10-degree yaw rotation: sin(5 deg)^2 * 50 ~= 0.38
  const rad = (10 * Math.PI) / 180;
  const yaw10 = { rotationXyzw: [0, Math.sin(rad / 2), 0, Math.cos(rad / 2)] as const, accelMps2: [0, 0, 0] as const };
  const delta = computeMotionDelta(identity, yaw10);
  expect(delta).toBeGreaterThan(0.3);
  expect(delta).toBeLessThan(0.45);

  // Linear acceleration spike only: (10 m/s^2)^2 / 1000 = 0.1
  const accelSpike = { rotationXyzw: [0, 0, 0, 1] as const, accelMps2: [10, 0, 0] as const };
  expect(Math.abs(computeMotionDelta(identity, accelSpike) - 0.1)).toBeLessThan(1e-6);

  // Euler fallback works when quaternion is omitted.
  const eulerDelta = computeMotionDelta(
    { rotationDeg: [0, 0, 0] },
    { rotationDeg: [0, 20, 0] },
  );
  expect(eulerDelta).toBeGreaterThan(0.5);
  expect(eulerDelta).toBeLessThanOrEqual(1);
  expect(Math.abs(quatFromEulerDeg([0, 0, 0])[3] - 1)).toBeLessThan(1e-5);

  // Glow style returns undefined at rest and a shadow when moving.
  expect(trackerGlowStyle(0)).toBeUndefined();
  const activeGlow = trackerGlowStyle(0.8);
  expect(activeGlow?.boxShadow).toBeDefined();
});

test("tracker velocity tracker accumulates movement and decays back to rest", async () => {
  const { store, pushOverview } = createTestStore();
  const base: TrackerSummary = {
    key: { slot: 0, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadioV3", hardwareId: [1, 2, 3, 4, 5, 6, 7, 8] } },
    status: { kind: "Active", status: "Ok" },
    tps: 100,
    rotationXyzw: [0, 0, 0, 1],
    accelMps2: [0, 0, 0],
  };
  pushOverview({ initial: true, updatedTrackers: [base], removedTrackers: [] });

  const tracker = createTrackerVelocityTracker(store);
  expect(tracker.velocity("0:1")).toBe(0);

  // Rotate tracker significantly.
  pushOverview({
    initial: false,
    updatedTrackers: [{
      ...base,
      rowRevision: 2,
      rotationXyzw: [0, Math.sin(0.35), 0, Math.cos(0.35)],
    }],
    removedTrackers: [],
  });
  expect(tracker.velocity("0:1")).toBeGreaterThan(0.5);

  // Wait > 650 ms with no further updates so the decay timer fades it back to 0.
  await new Promise((resolve) => setTimeout(resolve, 750));
  expect(tracker.velocity("0:1")).toBe(0);
  store.dispose();
});

test("battery normalization, charging threshold, and packet count formatting", () => {
  expect(trackerBatteryPercent({ batteryPct: 0.85 })).toBe("85%");
  expect(trackerBatteryPercent({ batteryPct: 0 })).toBe("0%");
  expect(trackerBatteryPercent({ batteryPct: 1.2 })).toBe("100%");
  expect(trackerBatteryPercent({ batteryPct: null })).toBeNull();

  expect(isTrackerCharging({ batteryVolts: 4.35 })).toBe(true);
  expect(isTrackerCharging({ batteryVolts: 4.2 })).toBe(false);
  expect(isTrackerCharging({ batteryVolts: null })).toBe(false);

  expect(formatPacketLossSummary(0, 0, 60)).toBe("0% (0 / 60)");
  expect(formatPacketLossSummary(0.1, 6, 54)).toBe("10% (6 / 54)");
  expect(formatPacketLossSummary(0.025, null, null)).toBe("2.5%");
});

test("home table columns, display preferences, and device detail sources propagate Wave 9 fields", async () => {
  const { store, dispatched, pushOverview } = createTestStore();
  await store.recenterMocap();
  expect(dispatched).toEqual([{ kind: "RecenterMocap" }]);

  const row: TrackerSummary = {
    key: { slot: 2, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "AA:BB:CC:DD:EE:FF", sensorIndex: 0 } },
    dongleId: "rx-1",
    status: { kind: "Active", status: "Ok" },
    tps: 90,
    batteryPct: 0.72,
    batteryVolts: 4.35,
    rssiDbm: -24,
    pingMs: 6,
    packetLossPct: 0.05,
    packetsLost: 3,
    packetsReceived: 57,
  };
  pushOverview({
    initial: true,
    profileEpoch: 1,
    updatedTrackers: [row],
    removedTrackers: [],
    dongles: [{ id: "rx-1", connected: true, pairedCount: 1 }],
  });

  const savedPrefs: Record<string, unknown> = {};
  const backend = createNativeSettingsBackend({
    store,
    getPreferences: () => savedPrefs,
    setPreference: (key, value) => { savedPrefs[key] = value; return { ...savedPrefs }; },
    getEngineSettings: () => ({ values: {}, profiles: { settings: ["default"], user: ["default"] }, mutedChecklist: [] }),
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
  });

  expect(backend.values?.()?.colBattery).toBe(true);
  expect(backend.values?.()?.colType).toBe(false);
  expect(backend.values?.()?.colPairingId).toBe(false);
  expect(backend.values?.()?.colPosition).toBe(false);
  expect(backend.values?.()?.showBatteryVoltage).toBe(true);
  expect(backend.values?.()?.showNumericSignal).toBe(true);
  expect(backend.values?.()?.skeletonPreviewVisible).toBe(true);
  await backend.set?.("colPosition", true, 1);
  await backend.set?.("colPairingId", true, 1);
  expect(backend.values?.()?.colPosition).toBe(true);
  expect(backend.values?.()?.colPairingId).toBe(true);

  const meta = {
    trackers: {
      "udp:AA:BB:CC:DD:EE:FF:0": {
        customName: "Chest",
        customBoard: "CustomSlimV2",
        board: "BOARD_CUSTOM",
        manufacturer: "SlimeVR",
        model: "SlimeVR Tracker",
        hasMag: false,
        allowMag: false,
        ipAddress: "udp://192.168.1.42",
        macAddress: "AA:BB:CC:DD:EE:FF",
      },
    },
    dongles: {
      "rx-1": {
        customName: "Desk RX",
        board: "BOARD_GENERIC_NRF",
        hardwareRevision: "rev-c",
      },
    },
  };
  const adapter = {
    store,
    getDeviceMetadata: () => meta,
    renameDongle: () => {},
    setTrackerMagnetometer: () => {},
    magnetometerAllowed: () => true,
  };
  const trackerSource = createLiveTrackerDetailSource(adapter);
  let trackerSnap: unknown = null;
  const stopT = trackerSource.onDetails?.({ slot: 2, generation: 1 }, (snap) => { trackerSnap = snap; });
  stopT?.();
  expect((trackerSnap as Record<string, unknown>)?.board).toBe("CustomSlimV2");
  expect((trackerSnap as Record<string, unknown>)?.address).toBe("udp://192.168.1.42");
  expect((trackerSnap as Record<string, unknown>)?.macAddress).toBe("AA:BB:CC:DD:EE:FF");
  expect((trackerSnap as Record<string, unknown>)?.packetsLost).toBe(3);
  expect((trackerSnap as Record<string, unknown>)?.packetsReceived).toBe(57);
  expect(((trackerSnap as Record<string, unknown>)?.magnetometer as Record<string, unknown>)?.supported).toBe(false);

  const dongleSource = createLiveDongleDetailSource(adapter);
  let dongleSnap: unknown = null;
  const stopD = dongleSource.onDetails?.("rx-1", (snap) => { dongleSnap = snap; });
  stopD?.();
  expect((dongleSnap as Record<string, unknown>)?.board).toBe("BOARD_GENERIC_NRF");
  expect((dongleSnap as Record<string, unknown>)?.hardwareRevision).toBe("rev-c");
  expect((dongleSnap as Record<string, unknown>)?.packetsLost).toBe(3);
  expect((dongleSnap as Record<string, unknown>)?.packetsReceived).toBe(57);

  store.dispose();
});

test("only visible device details request firmware for the selected HID v2 tracker or receiver", () => {
  const { store, pushOverview } = createTestStore();
  const identities = [
    { kind: "HidRadio", wirelessAddr: [1, 2, 3, 4, 5, 0xab] },
    { kind: "HidRadioV3", hardwareId: [1, 2, 3, 4, 5, 6, 7, 8] },
    { kind: "Udp", deviceMacOrHost: "wifi", sensorIndex: 0 },
  ] as const;
  const rows = identities.map((hardwareId, slot): TrackerSummary => ({
    key: { slot, generation: 1 }, rowRevision: 1, identity: { kind: "Persistent", hardwareId },
    status: { kind: "Active", status: "Ok" }, tps: 100, dongleId: "rx-1",
  }));
  pushOverview({ initial: true, profileEpoch: 1, updatedTrackers: rows, removedTrackers: [],
    dongles: [{ id: "rx-1", connected: true, pairedCount: 3 }] });
  const requests: unknown[] = [];
  let visible = false;
  const adapter = {
    store, active: () => visible,
    requestDeviceFirmware: (kind: string, id: string, force: boolean) => { requests.push([kind, id, force]); },
    getDeviceMetadata: () => ({ trackers: {}, dongles: {} }),
    renameDongle() {},
    setTrackerMagnetometer() {},
  };
  const tracker = createLiveTrackerDetailSource(adapter);
  const receiver = createLiveDongleDetailSource(adapter);
  const key = rows[0]!.key;
  tracker.onDetails!(key, () => {})();
  receiver.onDetails!("rx-1", () => {})();
  visible = true;
  tracker.onTelemetry!(key, 30, () => {})();
  receiver.onTelemetry!("rx-1", 30, () => {})();
  for (const row of rows.slice(1)) tracker.onDetails!(row.key, () => {})();
  expect(requests).toEqual([]);
  const stop = tracker.onDetails!(key, () => {});
  tracker.refreshFirmware!(key);
  stop();
  const close = receiver.onDetails!("rx-1", () => {});
  receiver.refreshFirmware!("rx-1");
  close();
  expect(requests).toEqual([
    ["tracker", "hid:0102030405AB", false], ["tracker", "hid:0102030405AB", true],
    ["dongle", "rx-1", false], ["dongle", "rx-1", true],
  ]);
  store.dispose();
});

test("HID magnetometer follows the device report even when server preferences disagree", () => {
  const { store, pushOverview } = createTestStore();
  const key = { slot: 3, generation: 1 };
  const ids = [
    { kind: "HidRadio", wirelessAddr: [1, 2, 3, 4, 5, 6] },
    { kind: "HidRadioV3", hardwareId: [1, 2, 3, 4, 5, 6, 7, 8] },
  ] as const;
  for (const hardwareId of ids) {
    const row: TrackerSummary = {
      key, rowRevision: 1, identity: { kind: "Persistent", hardwareId },
      status: { kind: "Active", status: "Ok" }, tps: 100,
    };
    pushOverview({ initial: true, profileEpoch: 1, updatedTrackers: [row], removedTrackers: [] });
    const id = hardwareId.kind === "HidRadio" ? "hid:010203040506" : "hid:0102030405060708";
    for (const enabled of [true, false]) {
      const source = createLiveTrackerDetailSource({
        store,
        getDeviceMetadata: () => ({
          trackers: { [id]: { hasMag: true, magEnabled: enabled, allowMag: !enabled } },
          dongles: {},
        }),
        magnetometerAllowed: () => !enabled,
        renameDongle: () => {},
        setTrackerMagnetometer: () => {},
      });
      let state: unknown;
      const stop = source.onDetails!(key, (snap) => { state = snap.magnetometer; });
      stop();
      expect(state).toEqual({ supported: true, enabled, control: "firmware" });
    }
  }
  store.dispose();
});

test("Wave 10 HID naming, address omission, battery runtime, and gap severity colors", () => {
  const { store, pushOverview } = createTestStore();
  const hidTracker: TrackerSummary = {
    key: { slot: 20, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadioV3", hardwareId: [0x3b, 0x61, 0x60, 0x3e, 0x43, 0x67, 0, 0] } },
    dongleId: "2EEA292D0E56F7D4",
    status: { kind: "Active", status: "Ok" },
    tps: 195,
    batteryPct: 0.9,
    batteryVolts: 4.18,
    batteryRuntimeUs: (25 * 3600 + 26 * 60) * 1_000_000,
    rssiDbm: -22,
  };
  pushOverview({ initial: true, profileEpoch: 1, updatedTrackers: [hidTracker], removedTrackers: [] });

  expect(trackerName(hidTracker)).toBe("Tracker #21");
  expect(formatBatteryRuntime(hidTracker.batteryRuntimeUs)).toBe("25h 26m");
  expect(formatBatteryRuntime(42 * 60 * 1_000_000)).toBe("42m");
  expect(formatBatteryRuntime(0)).toBeNull();
  expect(formatBatteryRuntime(null)).toBeNull();

  const trackerSource = createLiveTrackerDetailSource({
    store,
    getDeviceMetadata: () => ({
      trackers: {
        "hid:3B61603E43670000": {
          board: "GENERIC_NRF",
          imu: "ICM45686",
          mcu: "NRF52",
          manufacturer: "SlimeVR",
          bootloaderVersion: "0.11.0",
          protocolVersion: 2,
          pairingId: 3,
          hasMag: false,
          allowMag: false,
        },
      },
      dongles: {},
    }),
    renameDongle: () => {},
    setTrackerMagnetometer: () => {},
    magnetometerAllowed: () => true,
  });
  let snap: unknown = null;
  const stop = trackerSource.onDetails?.({ slot: 20, generation: 1 }, (s) => { snap = s; });
  stop?.();
  const detail = snap as Record<string, unknown> | null;
  expect(detail?.address).toBeUndefined();
  expect(detail?.macAddress).toBeUndefined();
  expect(detail?.protocolVersion).toBe(2);
  expect(detail?.pairingId).toBe(3);
  expect(detail?.board).toBe("GENERIC_NRF");
  expect(detail?.imu).toBe("ICM45686");
  expect(detail?.mcu).toBe("NRF52");
  expect(detail?.bootloaderVersion).toBe("0.11.0");

  expect(gapDurationColor(50)).not.toBe(gapDurationColor(300));
  expect(gapDurationColor(300)).not.toBe(gapDurationColor(800));
  store.dispose();
});

test("router alonePage distinguishes standalone sidebar routes from onboarding wizard", () => {
  const router = createRouter("/");
  expect(router.alonePage()).toBe(true);

  // Direct navigation from sidebar enters standalone mode (no wizard chrome / double title).
  router.navigate("/onboarding/trackers-assign", { alonePage: true });
  expect(router.route()).toBe("/onboarding/trackers-assign");
  expect(router.alonePage()).toBe(true);

  // Entering /onboarding/home switches into wizard mode and stays false across wizard steps.
  router.navigate("/onboarding/home");
  expect(router.alonePage()).toBe(false);
  router.navigate("/onboarding/trackers-assign");
  expect(router.alonePage()).toBe(false);

  // Returning to Home resets standalone state for future direct opens.
  router.navigate("/");
  expect(router.alonePage()).toBe(true);
  router.navigate("/onboarding/trackers-assign");
  expect(router.alonePage()).toBe(true);
});

test("OverviewDelta trackingPaused updates store.trackingPaused() without any UiState event", () => {
  const overviewRef: { current: ((delta: OverviewDelta) => void) | null } = { current: null };
  const store = createEngineStore({
    onOverview(listener) {
      overviewRef.current = listener;
      return () => { overviewRef.current = null; };
    },
    onUiState() {
      return () => {};
    },
    async dispatchCommand() {
      return { kind: "Applied", acceptedRev: 1 };
    },
    format: (_locale, key) => key,
    formatRich: (_locale, key) => [{ kind: "Text", text: key }],
  });

  expect(store.trackingPaused()).toBe(false);
  overviewRef.current?.({ initial: false, updatedTrackers: [], removedTrackers: [], trackingPaused: true });
  expect(store.trackingPaused()).toBe(true);
  overviewRef.current?.({ initial: false, updatedTrackers: [], removedTrackers: [] });
  expect(store.trackingPaused()).toBe(true);
  overviewRef.current?.({ initial: false, updatedTrackers: [], removedTrackers: [], trackingPaused: false });
  expect(store.trackingPaused()).toBe(false);
  overviewRef.current?.({ initial: true, updatedTrackers: [], removedTrackers: [], trackingPaused: true });
  expect(store.trackingPaused()).toBe(true);
  overviewRef.current?.({ initial: true, updatedTrackers: [], removedTrackers: [] });
  expect(store.trackingPaused()).toBe(false);
  store.dispose();
});

test("createLiveDongleDetailSource detects loss spikes over monotonic counters and measures elapsed interval", async () => {
  const { store, pushOverview } = createTestStore();
  const base: TrackerSummary = {
    key: { slot: 3, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadioV3", hardwareId: [9, 8, 7, 6, 5, 4, 3, 2] } },
    dongleId: "rx-gap",
    status: { kind: "Active", status: "Ok" },
    tps: 100,
    rssiDbm: -35,
    packetLossPct: 0,
    packetsReceived: 100,
    packetsLost: 0,
    totalPacketsReceived: 100,
    totalPacketsLost: 0,
  };
  pushOverview({
    initial: true,
    profileEpoch: 1,
    updatedTrackers: [base],
    removedTrackers: [],
    dongles: [{ id: "rx-gap", connected: true, pairedCount: 1 }],
  });

  const dongleSource = createLiveDongleDetailSource({
    store,
    getDeviceMetadata: () => ({ trackers: {}, dongles: {} }),
    renameDongle: () => {},
    setTrackerMagnetometer: () => {},
  });

  const latestRef: {
    current: { gapLanes: readonly { id: string; events: readonly { endMs: number; durationMs: number; packetsLost: number }[] }[] } | null;
  } = { current: null };
  const stop = dongleSource.onTelemetry!("rx-gap", 10, (frame) => {
    latestRef.current = frame;
  });

  // Allow at least one idle poll, then push a steady non-spike update (deltaLost=2 < 3, ratio < 0.25).
  await new Promise((resolve) => setTimeout(resolve, 140));
  pushOverview({
    initial: false,
    updatedTrackers: [{ ...base, rowRevision: 2, packetLossPct: 0.02, packetsReceived: 100, packetsLost: 2, totalPacketsReceived: 200, totalPacketsLost: 2 }],
    removedTrackers: [],
  });
  await new Promise((resolve) => setTimeout(resolve, 140));
  expect(latestRef.current?.gapLanes[0]?.events).toEqual([]);

  // Wait > 200 ms with unchanged cumulative counters so lastLossChangeMs stays at the steady update.
  await new Promise((resolve) => setTimeout(resolve, 260));
  pushOverview({
    initial: false,
    updatedTrackers: [{ ...base, rowRevision: 3, packetLossPct: 0.5, packetsReceived: 100, packetsLost: 7, totalPacketsReceived: 205, totalPacketsLost: 7 }],
    removedTrackers: [],
  });
  await new Promise((resolve) => setTimeout(resolve, 140));

  // Subsequent idle poll must not duplicate the spike event.
  await new Promise((resolve) => setTimeout(resolve, 140));

  const events = latestRef.current?.gapLanes[0]?.events ?? [];
  expect(events).toHaveLength(1);
  expect(events[0]!.packetsLost).toBe(5);
  expect(events[0]!.durationMs).toBeGreaterThanOrEqual(200);

  stop();
  store.dispose();
});

test("assign trackers progressive offered parts and prerequisite warnings match upstream", () => {
  const empty = new Set<Bone>();
  const initialOffered = getOfferedBodyParts(empty);
  expect(initialOffered.has("Head")).toBe(true);
  expect(initialOffered.has("UpperChest")).toBe(true);
  expect(initialOffered.has("LeftUpperLeg")).toBe(true);
  expect(initialOffered.has("LeftLowerLeg")).toBe(true);
  // Hip unlocks only after UpperChest is assigned.
  expect(initialOffered.has("Hip")).toBe(false);

  const withChest = new Set<Bone>(["UpperChest"]);
  expect(getOfferedBodyParts(withChest).has("Hip")).toBe(true);

  // Assigning LeftFoot without leg/spine reports missing LowerLeg, UpperLeg, and UpperChest.
  const footOnly = new Set<Bone>(["LeftFoot"]);
  const warnings = computeAssignmentWarnings(footOnly, (key) => key);
  expect(warnings.warningsByPart.LeftFoot).toBe("onboarding-assign_trackers-warning");
  expect(warnings.requiredRoles.has("LeftLowerLeg")).toBe(true);
  expect(warnings.requiredRoles.has("LeftUpperLeg")).toBe(true);
  expect(warnings.requiredRoles.has("UpperChest")).toBe(true);
  expect(warnings.summary).toBe("onboarding-assign_trackers-warning-required");

  // Once prerequisites are satisfied, warnings clear.
  const satisfied = new Set<Bone>(["UpperChest", "LeftUpperLeg", "LeftLowerLeg", "LeftFoot"]);
  const clean = computeAssignmentWarnings(satisfied, (key) => key);
  expect(clean.summary).toBeNull();
  expect(clean.requiredRoles.size).toBe(0);
});

test("router goBack restores wizard alonePage context and Quick Search indexes individual settings and non-Settings routes", () => {
  const router = createRouter("/onboarding/home", 1200);
  expect(router.alonePage()).toBe(false);
  router.navigate("/onboarding/mounting/choose");
  expect(router.alonePage()).toBe(false);
  router.navigate("/settings/tracking", { highlight: "Skating correction" });
  expect(router.alonePage()).toBe(true);
  expect(router.highlightedSetting?.()?.label).toBe("Skating correction");

  expect(router.goBack()).toBe(true);
  expect(router.route()).toBe("/onboarding/mounting/choose");
  expect(router.alonePage()).toBe(false);
  expect(router.highlightedSetting?.()).toBeNull();

  const indexed = buildSearchDestinationsIndex(SETTINGS_SEARCH_DESTINATIONS, (key) => key);
  expect(indexed.some((item) => item.route === "/")).toBe(true);
  expect(indexed.some((item) => item.route === "/checklist")).toBe(true);
  expect(indexed.some((item) => item.route === "/onboarding/mounting/choose")).toBe(true);
  const skating = indexed.find((item) => item.id === "/settings/tracking#settings-general-fk_settings-leg_tweak-skating_correction");
  expect(skating?.route).toBe("/settings/tracking");
  expect(skating?.highlightLabel).toBe("settings-general-fk_settings-leg_tweak-skating_correction");
});

test("tracker velocity tracker ignores sub-threshold jitter and non-motion updates and decays cleanly under fastMode", async () => {
  const { store, pushOverview, setFastMode } = createTestStore();
  const base: TrackerSummary = {
    key: { slot: 0, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadioV3", hardwareId: [1, 2, 3, 4, 5, 6, 7, 8] } },
    status: { kind: "Active", status: "Ok" },
    tps: 100,
    tempC: 30.0,
    rotationXyzw: [0, 0, 0, 1],
    accelMps2: [0, 0, 0],
  };
  pushOverview({ initial: true, updatedTrackers: [base], removedTrackers: [] });

  const tracker = createTrackerVelocityTracker(store);
  expect(tracker.velocity("0:1")).toBe(0);

  // Tiny sensor noise within MOTION_EPSILON (<= 1e-4) keeps velocity at zero.
  pushOverview({
    initial: false,
    updatedTrackers: [{
      ...base,
      rowRevision: 2,
      rotationXyzw: [0, 0.0001, 0, Math.sqrt(1 - 0.0001 * 0.0001)],
      accelMps2: [0.01, 0, 0],
    }],
    removedTrackers: [],
  });
  expect(tracker.velocity("0:1")).toBe(0);

  // Non-motion metadata bumps (tps / tempC) must not trigger glow.
  pushOverview({
    initial: false,
    updatedTrackers: [{ ...base, rowRevision: 3, tps: 120, tempC: 31.2 }],
    removedTrackers: [],
  });
  expect(tracker.velocity("0:1")).toBe(0);

  // Real motion under fastMode decays cleanly back to zero.
  setFastMode(true);
  pushOverview({
    initial: false,
    updatedTrackers: [{
      ...base,
      rowRevision: 4,
      rotationXyzw: [0, Math.sin(0.35), 0, Math.cos(0.35)],
    }],
    removedTrackers: [],
  });
  expect(tracker.velocity("0:1")).toBeGreaterThan(0.5);
  await new Promise((resolve) => setTimeout(resolve, 750));
  expect(tracker.velocity("0:1")).toBe(0);
  store.dispose();
});

test("dateFormat helper formats timestamps and calendar dates across all 8 presets without UTC day shift", () => {
  expect(formatCalendarDate("2024-02-29", "YYYY-MM-DD", "en")).toBe("2024-02-29");
  expect(formatCalendarDate("2024-02-29", "DD.MM.YYYY", "en")).toBe("29.02.2024");
  expect(formatCalendarDate("2024-02-29", "DD.MM.YY", "en")).toBe("29.02.24");
  expect(formatCalendarDate("2024-02-29", "MM/DD/YYYY", "en")).toBe("02/29/2024");
  expect(formatCalendarDate("2024-02-29", "MM/DD/YY", "en")).toBe("02/29/24");
  expect(formatCalendarDate("2024-02-29", "MM.DD.YYYY", "en")).toBe("02.29.2024");
  expect(formatCalendarDate("2024-02-29", "MM.DD.YY", "en")).toBe("02.29.24");
  expect(formatCalendarDate("2024-02-29", "auto", "de-DE")).toBe("29.02.2024");
  expect(formatCalendarDate("2024-02-29", "auto", "zh-Hans")).toBe("2024-02-29");
  expect(formatCalendarDate("2024-02-29", "auto", "en-US")).toBe("02/29/2024");

  // Timezone-less strings stay verbatim; explicit-TZ timestamps format to local date + time.
  expect(formatLocalTimestamp("2026-11-28 10:00:00", "DD.MM.YYYY", "en")).toBe("2026-11-28 10:00:00");
  expect(formatLocalTimestamp("2026-11-28T12:00:00.123Z", "DD.MM.YYYY", "en"))
    .toMatch(/^\d{2}\.\d{2}\.\d{4} \d{2}:\d{2}:\d{2}\.123$/);
});
