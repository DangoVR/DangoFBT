import { expect, test } from "nsh/test";
import { type TrackerSummary } from "../store";
import { createTestStore } from "../test/fixtures/engineStore";
import { computeMotionDelta, createTrackerVelocityTracker, quatFromEulerDeg, trackerGlowStyle } from "./trackerVelocity";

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
