import { expect, test } from "nsh/test";
import { type TrackerSummary } from "../../store";
import { createTestStore } from "../../test/fixtures/engineStore";
import { createNativeSettingsBackend } from "../settings/liveSettingsBackend";
import { hardwareIdentifier, trackerDisplayName } from "./detailState";
import { createLiveDongleDetailSource, createLiveTrackerDetailSource } from "./liveDetailSources";

test("home table honors column preferences and device details expose hardware and packet counts", async () => {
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
  expect((dongleSnap as Record<string, unknown>)?.displayName).toBe("BOARD_GENERIC_NRF #rx-1");
  expect((dongleSnap as Record<string, unknown>)?.board).toBe("BOARD_GENERIC_NRF");
  expect((dongleSnap as Record<string, unknown>)?.hardwareRevision).toBe("rev-c");
  expect((dongleSnap as Record<string, unknown>)?.packetsLost).toBe(3);
  expect((dongleSnap as Record<string, unknown>)?.packetsReceived).toBe(57);

  store.dispose();
});

test("createLiveDongleDetailSource formats displayName from model or board and falls back to bare id", () => {
  const { store, pushOverview } = createTestStore();
  pushOverview({
    initial: true,
    profileEpoch: 1,
    updatedTrackers: [],
    removedTrackers: [],
    dongles: [
      { id: "2EEA292D0E56F7D4", connected: true, pairedCount: 0 },
      { id: "RX-BOARD", connected: true, pairedCount: 0 },
      { id: "RX-BARE", connected: true, pairedCount: 0 },
    ],
  });

  const dongleSource = createLiveDongleDetailSource({
    store,
    getDeviceMetadata: () => ({
      trackers: {},
      dongles: {
        "2EEA292D0E56F7D4": {
          model: "SlimeNRF Receiver ProMicro",
          board: "PROMICRO",
        },
        "RX-BOARD": {
          board: "BOARD_GENERIC_NRF",
        },
        "RX-BARE": {},
      },
    }),
    renameDongle: () => {},
    setTrackerMagnetometer: () => {},
  });

  const readDisplayName = (id: string) => {
    let displayName: string | undefined;
    const stop = dongleSource.onDetails?.(id, (snap) => { displayName = snap.displayName; });
    stop?.();
    return displayName;
  };

  expect(readDisplayName("2EEA292D0E56F7D4")).toBe("SlimeNRF Receiver ProMicro #2EEA292D0E56F7D4");
  expect(readDisplayName("RX-BOARD")).toBe("BOARD_GENERIC_NRF #RX-BOARD");
  expect(readDisplayName("RX-BARE")).toBe("RX-BARE");
  store.dispose();
});

test("only visible device details request firmware for the selected HID v2 tracker or receiver", () => {
  const { store, pushOverview } = createTestStore();
  const identities = [
    { kind: "HidRadio", wirelessAddr: [1, 2, 3, 4, 5, 0xab] },
    { kind: "HidRadioV3", hardwareId: [1, 2, 3, 4, 5, 6, 7, 8] },
    { kind: "Udp", deviceMacOrHost: "wifi", sensorIndex: 0 },
    { kind: "External", scheme: "ble", id: "AA:BB:CC:DD:EE:FF" },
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

test("External hardware IDs format without HID byte fallthrough and stay mountable", () => {
  const { store, pushOverview } = createTestStore();
  const key = { slot: 5, generation: 1 };
  const row: TrackerSummary = {
    key,
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "External", scheme: "ble", id: "AA:BB:CC:DD:EE:FF" } },
    status: { kind: "Active", status: "Ok" },
    tps: 100,
  };
  pushOverview({ initial: true, profileEpoch: 1, updatedTrackers: [row], removedTrackers: [] });

  expect(hardwareIdentifier(row)).toBe("ext:ble:AA:BB:CC:DD:EE:FF");
  expect(trackerDisplayName(row, store.t)).toBe("ext:ble:AA:BB:CC:DD:EE:FF");
  expect(trackerDisplayName(row, store.t, "Acme BLE")).toBe("Acme BLE");

  const source = createLiveTrackerDetailSource({
    store,
    getDeviceMetadata: () => ({
      trackers: {
        "ext:ble:AA:BB:CC:DD:EE:FF": {
          customName: "Chest BLE",
          model: "Acme BLE",
          manufacturer: "Acme",
        },
      },
      dongles: {},
    }),
    renameDongle: () => {},
    setTrackerMagnetometer: () => {},
  });
  let snap: unknown = null;
  const stop = source.onDetails!(key, (s) => { snap = s; });
  stop();
  const detail = snap as Record<string, unknown> | null;
  expect(detail?.displayName).toBe("Acme BLE");
  expect(detail?.customName).toBe("Chest BLE");
  expect(detail?.manufacturer).toBe("Acme");
  expect(detail?.manualMountingAvailable).toBe(true);
  expect(detail?.offset).toBeUndefined();
  expect(detail?.magnetometer).toBeUndefined();

  store.dispose();
});

test("HID detail sources and trackerDisplayName format short hardware IDs with pairing indices", () => {
  const { store, pushOverview } = createTestStore();
  const hidV3: TrackerSummary = {
    key: { slot: 10, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadioV3", hardwareId: [0x3b, 0x61, 0x60, 0x3e, 0x43, 0x67, 0, 0] } },
    dongleId: "rx-hid",
    status: { kind: "Active", status: "Ok" },
    tps: 100,
    rssiDbm: -32,
  };
  const hidV2: TrackerSummary = {
    key: { slot: 11, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadio", wirelessAddr: [0x01, 0x02, 0x03, 0x04, 0x05, 0xab] } },
    dongleId: "rx-hid",
    status: { kind: "Active", status: "Ok" },
    tps: 100,
    rssiDbm: -40,
  };
  const assignedHid: TrackerSummary = {
    ...hidV3,
    key: { slot: 12, generation: 1 },
    assignedBone: "Hip",
  };
  pushOverview({
    initial: true,
    profileEpoch: 1,
    updatedTrackers: [hidV3, hidV2],
    removedTrackers: [],
    dongles: [{ id: "rx-hid", connected: true, pairedCount: 2 }],
  });

  expect(trackerDisplayName(hidV3, store.t)).toBe("Tracker E4367");
  expect(trackerDisplayName(hidV3, store.t, null, 3)).toBe("Tracker E4367 (#3)");
  expect(trackerDisplayName(hidV2, store.t, null, 0)).toBe("Tracker 405AB (#0)");
  expect(trackerDisplayName(assignedHid, store.t, null, 3)).toBe("body_part-HIP");

  const adapter = {
    store,
    getDeviceMetadata: () => ({
      trackers: {
        "hid:3B61603E43670000": { pairingId: 3 },
        "hid:0102030405AB": { pairingId: 0 },
      },
      dongles: {},
    }),
    renameDongle: () => {},
    setTrackerMagnetometer: () => {},
  };

  const trackerSource = createLiveTrackerDetailSource(adapter);
  const v3Snaps: { displayName?: string }[] = [];
  trackerSource.onDetails!(hidV3.key, (snap) => { v3Snaps.push(snap); })();
  expect(v3Snaps[0]?.displayName).toBe("Tracker E4367 (#3)");

  const v2Snaps: { displayName?: string }[] = [];
  trackerSource.onDetails!(hidV2.key, (snap) => { v2Snaps.push(snap); })();
  expect(v2Snaps[0]?.displayName).toBe("Tracker 405AB (#0)");

  const dongleSource = createLiveDongleDetailSource(adapter);
  const dongleSnaps: { pairedTrackers?: readonly { name?: string }[] }[] = [];
  dongleSource.onDetails!("rx-hid", (snap) => { dongleSnaps.push(snap); })();
  expect(dongleSnaps[0]?.pairedTrackers?.map((t) => t.name)).toEqual(["Tracker E4367 (#3)", "Tracker 405AB (#0)"]);

  const telemetrySnaps: {
    trackers?: readonly { label: string }[];
    gapLanes?: readonly { label: string }[];
  }[] = [];
  dongleSource.onTelemetry!("rx-hid", 10, (frame) => { telemetrySnaps.push(frame); })();
  expect(telemetrySnaps[0]?.trackers?.map((t) => t.label)).toEqual(["Tracker E4367 (#3)", "Tracker 405AB (#0)"]);
  expect(telemetrySnaps[0]?.gapLanes?.map((l) => l.label)).toEqual(["Tracker E4367 (#3)", "Tracker 405AB (#0)"]);

  store.dispose();
});
