import { NativeI18n } from "dangofbt-native";
import { expect, test } from "nsh/test";
import { persistentTrackerId, type TrackerSummary } from "../store";
import { createTestStore } from "../test/fixtures/engineStore";
import { createLiveTrackerDetailSource } from "../pages/tracker/liveDetailSources";
import { gapDurationColor } from "../themes/presets";
import {
  conflictsOnBone,
  defaultTrackerName,
  formatBatteryRuntime,
  formatDongleDefaultName,
  formatDongleDisplayName,
  formatPacketLossSummary,
  formatTrackerVector,
  handSlotClass,
  hidTrackerShortId,
  isTrackerCharging,
  trackerBatteryPercent,
  trackerName,
} from "./trackerDisplay";
import { trackerGlowStyle } from "./trackerVelocity";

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

test("HID naming, address omission, battery runtime, and gap severity colors", () => {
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

  expect(hidTrackerShortId({ kind: "HidRadioV3", hardwareId: [0x3b, 0x61, 0x60, 0x3e, 0x43, 0x67, 0, 0] })).toBe("E4367");
  expect(hidTrackerShortId({ kind: "HidRadioV3", hardwareId: [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08] })).toBe("60708");
  expect(hidTrackerShortId({ kind: "HidRadioV3", hardwareId: [0, 0, 0, 0, 0, 0, 0, 0] })).toBe("00000");
  expect(hidTrackerShortId({ kind: "HidRadio", wirelessAddr: [0x01, 0x02, 0x03, 0x04, 0x05, 0xab] })).toBe("405AB");

  expect(defaultTrackerName(hidTracker)).toBe("Tracker E4367");
  expect(defaultTrackerName(hidTracker, { pairingId: 3 })).toBe("Tracker E4367 (#3)");
  expect(defaultTrackerName(hidTracker, { pairingId: 0 })).toBe("Tracker E4367 (#0)");
  expect(trackerName(hidTracker)).toBe("Tracker E4367");
  expect(trackerName(hidTracker, { pairingId: 3 })).toBe("Tracker E4367 (#3)");
  expect(trackerName(hidTracker, { pairingId: 0 })).toBe("Tracker E4367 (#0)");
  expect(trackerName(hidTracker, { name: "Left Foot", pairingId: 3 })).toBe("Left Foot");

  const zhT = (key: string) => NativeI18n.format("zh-Hans", key);
  const jaT = (key: string) => NativeI18n.format("ja", key);
  const enT = (key: string) => NativeI18n.format("en", key);
  expect(trackerName(hidTracker, { pairingId: 10 }, zhT)).toBe("追踪器 E4367 (#10)");
  expect(trackerName(hidTracker, undefined, zhT)).toBe("追踪器 E4367");
  expect(trackerName(hidTracker, { pairingId: 3 }, jaT)).toBe("トラッカー E4367 (#3)");
  expect(trackerName(hidTracker, { pairingId: 3 }, enT)).toBe("Tracker E4367 (#3)");

  const hidV2Tracker: TrackerSummary = {
    ...hidTracker,
    key: { slot: 2, generation: 1 },
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadio", wirelessAddr: [0x01, 0x02, 0x03, 0x04, 0x05, 0xab] } },
  };
  expect(trackerName(hidV2Tracker)).toBe("Tracker 405AB");
  expect(trackerName(hidV2Tracker, { pairingId: 0 })).toBe("Tracker 405AB (#0)");

  const hidV3FullTracker: TrackerSummary = {
    ...hidTracker,
    key: { slot: 5, generation: 1 },
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadioV3", hardwareId: [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08] } },
  };
  expect(trackerName(hidV3FullTracker)).toBe("Tracker 60708");
  expect(trackerName(hidV3FullTracker, { pairingId: 4 })).toBe("Tracker 60708 (#4)");

  const udpTracker: TrackerSummary = {
    ...hidTracker,
    key: { slot: 4, generation: 1 },
    identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "AA:BB:CC:DD:EE:01", sensorIndex: 0 } },
  };
  expect(defaultTrackerName(udpTracker)).toBe("Tracker #5");
  expect(trackerName(udpTracker)).toBe("Tracker #5");
  expect(trackerName(udpTracker, undefined, zhT)).toBe("追踪器 #5");
  expect(trackerName(udpTracker, { name: "Wi-Fi Waist" })).toBe("Wi-Fi Waist");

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
  expect(detail?.displayName).toBe("Tracker E4367 (#3)");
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
  const externalImu: TrackerSummary = {
    key: { slot: 7, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "External", scheme: "ble", id: "AA:BB:CC:DD:EE:FF" } },
    status: { kind: "Active", status: "Ok" },
    tps: 100,
  };
  expect(handSlotClass(controller)).toBe("external");
  expect(handSlotClass(handImu)).toBe("physical");
  expect(handSlotClass(externalImu)).toBe("physical");
  expect(conflictsOnBone(handImu, controller, "LeftHand")).toBe(false);
  expect(conflictsOnBone(externalImu, controller, "LeftHand")).toBe(false);
  expect(conflictsOnBone(controller, handImu, "RightHand")).toBe(false);
  expect(conflictsOnBone(secondImu, handImu, "LeftHand")).toBe(true);
  expect(conflictsOnBone(externalImu, handImu, "LeftHand")).toBe(true);
  expect(conflictsOnBone(handImu, controller, "Hip")).toBe(true);
  expect(persistentTrackerId(externalImu)).toBe("ext:ble:AA:BB:CC:DD:EE:FF");
  expect(trackerName(externalImu)).toBe("ext:ble:AA:BB:CC:DD:EE:FF");
  expect(trackerName(externalImu, { model: "Acme BLE IMU" })).toBe("Acme BLE IMU");
  expect(trackerName(externalImu, { name: "Left Ankle", model: "Acme BLE IMU" })).toBe("Left Ankle");
});

test("vector formatting clamps negative zero and glow styles reuse quantized cached objects", () => {
  expect(formatTrackerVector([-0.001, 0.4, -1.6], 0)).toBe("0 / 0 / -2");
  expect(formatTrackerVector([-0.001, 1.25, -2.5], 2)).toBe("0.00 / 1.25 / -2.50");

  const glowA = trackerGlowStyle(0.15);
  const glowB = trackerGlowStyle(0.24);
  expect(glowA).toBeDefined();
  // Both map to bucket 2 of 8 and reuse the exact same style object without CSS shadow transitions.
  expect(glowA).toBe(glowB);
  expect(glowA?.transitionDuration).toBeUndefined();
});

test("dongle name formatters honor custom names, hardware fallbacks, deduplication, and empty metadata", () => {
  const id = "2EEA292D0E56F7D4";
  expect(formatDongleDefaultName(id, {
    model: "SlimeNRF Receiver ProMicro",
    board: "BOARD_PROMICRO",
    boardTarget: "promicro_uf2",
  })).toBe("SlimeNRF Receiver ProMicro #2EEA292D0E56F7D4");

  expect(formatDongleDefaultName(` ${id} `, {
    model: "   ",
    board: "  ProMicro nRF52840  ",
    boardTarget: "promicro_uf2",
  })).toBe("ProMicro nRF52840 #2EEA292D0E56F7D4");

  expect(formatDongleDefaultName(id, {
    model: null,
    board: "",
    boardTarget: "promicro_uf2",
  })).toBe("promicro_uf2 #2EEA292D0E56F7D4");

  // Deduplicates when hardware label already includes the receiver ID (case-insensitive) or ID is blank.
  expect(formatDongleDefaultName(id, {
    model: "SlimeNRF Receiver 2eea292d0e56f7d4",
  })).toBe("SlimeNRF Receiver 2eea292d0e56f7d4");
  expect(formatDongleDefaultName("   ", {
    model: "SlimeNRF Receiver ProMicro",
  })).toBe("SlimeNRF Receiver ProMicro");

  expect(formatDongleDefaultName(id, {})).toBeUndefined();
  expect(formatDongleDefaultName(id, null)).toBeUndefined();
  expect(formatDongleDefaultName(id, undefined)).toBeUndefined();

  // Custom name takes precedence over hardware metadata; blank custom name falls back.
  expect(formatDongleDisplayName(id, {
    customName: "  Desk Receiver  ",
    model: "SlimeNRF Receiver ProMicro",
  })).toBe("Desk Receiver");
  expect(formatDongleDisplayName(id, {
    customName: "   ",
    model: "SlimeNRF Receiver ProMicro",
  })).toBe("SlimeNRF Receiver ProMicro #2EEA292D0E56F7D4");
  expect(formatDongleDisplayName(id, {})).toBeUndefined();
  expect(formatDongleDisplayName(id, null)).toBeUndefined();
});
