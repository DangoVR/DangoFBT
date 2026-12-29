import { expect, open, test, type App } from "nsh/test";
import { type TrackerSummary } from "../store";
import { createTestStore } from "../test/fixtures/engineStore";
import {
  computeMotionDelta, createPersistentTrackerVelocity, createTrackerVelocityTracker,
  quatFromEulerDeg, trackerGlowStyle,
} from "./trackerVelocity";

function readVelocity(app: App, slot: 0 | 1 = 0): number {
  const prefix = `v${slot}:`;
  const text = app.texts().find((entry) => entry.startsWith(prefix));
  if (!text) throw new Error(`missing velocity readout ${prefix}`);
  return Number(text.slice(prefix.length));
}

async function runConstantYaw(
  app: App,
  degPerSec: number,
  intervalsMs: readonly number[],
  totalMs: number,
): Promise<number> {
  let elapsed = 0;
  let step = 0;
  while (elapsed < totalMs) {
    const dt = intervalsMs[step % intervalsMs.length];
    await app.clock!.runFor(dt);
    elapsed += dt;
    step += 1;
    await app.host.send("sample", { slot: 0, yawDeg: (elapsed / 1000) * degPerSec });
  }
  return readVelocity(app, 0);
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

  // Glow style returns undefined at rest and a visible outline + shadow even on bucket 1.
  expect(trackerGlowStyle(0)).toBeUndefined();
  const subtleGlow = trackerGlowStyle(0.05);
  expect(subtleGlow?.borderColor).toBeDefined();
  expect(Array.isArray(subtleGlow?.boxShadow)).toBe(true);
  if (Array.isArray(subtleGlow?.boxShadow)) {
    expect(subtleGlow.boxShadow[0]?.spread).toBeGreaterThanOrEqual(1);
  }
  const activeGlow = trackerGlowStyle(0.8);
  expect(activeGlow?.boxShadow).toBeDefined();
  expect(activeGlow?.borderColor).toBeDefined();
});

test("tracker velocity tracker accumulates movement, ignores jitter/metadata, and decays cleanly", async () => {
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
  await new Promise((resolve) => setTimeout(resolve, 650));
  expect(tracker.velocity("0:1")).toBe(0);
  store.dispose();
});

test("persistent tracker velocity resolves canonical hardware IDs across generations", () => {
  const { store, pushOverview } = createTestStore();
  const base: TrackerSummary = {
    key: { slot: 0, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadio", wirelessAddr: [1, 2, 3, 4, 5, 6] } },
    status: { kind: "Active", status: "Ok" },
    tps: 100,
    rotationXyzw: [0, 0, 0, 1],
    accelMps2: [0, 0, 0],
  };
  pushOverview({ initial: true, updatedTrackers: [base], removedTrackers: [] });

  let enabled = true;
  const velocity = createPersistentTrackerVelocity(store, () => enabled);
  expect(velocity("hid:010203040506")).toBe(0);
  expect(velocity("hid:FFFFFFFFFFFF")).toBe(0);

  pushOverview({
    initial: false,
    updatedTrackers: [{
      ...base,
      rowRevision: 2,
      rotationXyzw: [0, Math.sin(0.35), 0, Math.cos(0.35)],
    }],
    removedTrackers: [],
  });
  expect(velocity("hid:010203040506")).toBeGreaterThan(0.5);

  enabled = false;
  pushOverview({
    initial: false,
    updatedTrackers: [{ ...base, rowRevision: 3, rotationXyzw: [0, 0, 0, 1] }],
    removedTrackers: [],
  });
  expect(velocity("hid:010203040506")).toBe(0);

  // Re-registering the same hardware ID on a new key generation still resolves cleanly.
  enabled = true;
  const nextGen: TrackerSummary = {
    ...base,
    key: { slot: 0, generation: 2 },
    rowRevision: 1,
    rotationXyzw: [0, 0, 0, 1],
  };
  pushOverview({ initial: false, updatedTrackers: [nextGen], removedTrackers: [base.key] });
  expect(velocity("hid:010203040506")).toBe(0);
  pushOverview({
    initial: false,
    updatedTrackers: [{ ...nextGen, rowRevision: 2, rotationXyzw: [0, Math.sin(0.35), 0, Math.cos(0.35)] }],
    removedTrackers: [],
  });
  expect(velocity("hid:010203040506")).toBeGreaterThan(0.5);
  store.dispose();
});

test("persistent tracker velocity groups multi-sensor UDP hosts under udp:<deviceMacOrHost>", () => {
  const { store, pushOverview } = createTestStore();
  const sensor0: TrackerSummary = {
    key: { slot: 0, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "ESP1", sensorIndex: 0 } },
    status: { kind: "Active", status: "Ok" },
    tps: 100,
    rotationXyzw: [0, 0, 0, 1],
    accelMps2: [0, 0, 0],
  };
  const sensor1: TrackerSummary = {
    key: { slot: 1, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "ESP1", sensorIndex: 1 } },
    status: { kind: "Active", status: "Ok" },
    tps: 100,
    rotationXyzw: [0, 0, 0, 1],
    accelMps2: [0, 0, 0],
  };
  pushOverview({ initial: true, updatedTrackers: [sensor0, sensor1], removedTrackers: [] });

  const velocity = createPersistentTrackerVelocity(store);
  expect(velocity("udp:ESP1")).toBe(0);
  expect(velocity("udp:ESP1:0")).toBe(0);
  expect(velocity("udp:ESP1:1")).toBe(0);

  // Move only secondary sensor (sensorIndex: 1); host group key udp:ESP1 must report its velocity.
  pushOverview({
    initial: false,
    updatedTrackers: [{
      ...sensor1,
      rowRevision: 2,
      rotationXyzw: [0, Math.sin(0.35), 0, Math.cos(0.35)],
    }],
    removedTrackers: [],
  });
  expect(velocity("udp:ESP1:0")).toBe(0);
  expect(velocity("udp:ESP1:1")).toBeGreaterThan(0.5);
  expect(velocity("udp:ESP1")).toBe(velocity("udp:ESP1:1"));
  store.dispose();
});

test("continuous rotation matches across 10/30/90 Hz and jittered intervals at threshold speed", async () => {
  const openClocked = () => open("./trackerVelocity.harness.tsx", {
    width: 1024, height: 600, platform: "windows", clock: {},
  });

  // Same 60 deg/s trajectory over 700 ms at 10 Hz, 30 Hz, and 90 Hz (~0.685 expected -> 0.70).
  const app10 = await openClocked();
  const v10 = await runConstantYaw(app10, 60, [100], 700);
  const app30 = await openClocked();
  const v30 = await runConstantYaw(app30, 60, [33, 33, 34], 700);
  const app90 = await openClocked();
  const v90 = await runConstantYaw(app90, 60, [11, 11, 11, 11, 11, 11, 11, 11, 12], 700);

  expect(v10).toBeGreaterThanOrEqual(0.6);
  expect(v10).toBeLessThanOrEqual(0.8);
  expect(Math.abs(v30 - v10)).toBeLessThanOrEqual(0.05);
  expect(Math.abs(v90 - v10)).toBeLessThanOrEqual(0.05);

  // Critical threshold speed (12 deg/s): must stay visible across exact and jittered intervals.
  for (const intervals of [[100], [99, 101], [11.2], [11.5]] as const) {
    const app = await openClocked();
    const v = await runConstantYaw(app, 12, intervals, 700);
    expect(v).toBeGreaterThanOrEqual(0.05);
    expect(v).toBeLessThanOrEqual(0.1);
  }
});

test("intra-window back-and-forth shakes and high-frequency periodic acceleration trigger highlight", async () => {
  // Short back-and-forth within one 100 ms span: 0 -> 2 deg (30 ms) -> 0 deg (60 ms).
  const backAndForth = await open("./trackerVelocity.harness.tsx", {
    width: 1024, height: 600, platform: "windows", clock: {},
  });
  await backAndForth.clock!.runFor(30);
  await backAndForth.host.send("sample", { slot: 0, yawDeg: 2 });
  await backAndForth.clock!.runFor(30);
  await backAndForth.host.send("sample", { slot: 0, yawDeg: 0 });
  expect(readVelocity(backAndForth, 0)).toBeGreaterThanOrEqual(0.05);

  // Continuous 10 Hz acceleration vibration a(t) = 2 * sin(2*pi*10*t) at 90 Hz and 30 Hz.
  for (const intervals of [[11, 11, 11, 11, 11, 11, 11, 11, 12], [33, 33, 34]] as const) {
    const app = await open("./trackerVelocity.harness.tsx", {
      width: 1024, height: 600, platform: "windows", clock: {},
    });
    let elapsed = 0;
    let step = 0;
    while (elapsed < 600) {
      const dt = intervals[step % intervals.length];
      await app.clock!.runFor(dt);
      elapsed += dt;
      step += 1;
      const accelX = 2 * Math.sin(2 * Math.PI * 10 * (elapsed / 1000));
      await app.host.send("sample", { slot: 0, accelX });
    }
    expect(readVelocity(app, 0)).toBeGreaterThanOrEqual(0.05);
  }
});

test("expired motion clears strictly by elapsed time, under fastForward, and independently across trackers", async () => {
  const app = await open("./trackerVelocity.harness.tsx", {
    width: 1024, height: 600, platform: "windows", clock: {},
  });

  // Large movement at t = 0 followed by alternating metadata churn and tiny 0.2 deg twitches.
  await app.host.send("sample", { slot: 0, yawDeg: 40 });
  expect(readVelocity(app, 0)).toBeGreaterThan(0.5);

  await app.clock!.runFor(95);
  await app.host.send("sample", { slot: 0, tps: 98 });
  await app.clock!.runFor(100);
  await app.host.send("sample", { slot: 0, yawDeg: 40.2 });
  await app.clock!.runFor(100);
  await app.host.send("sample", { slot: 0, tps: 99 });
  await app.clock!.runFor(100);
  await app.host.send("sample", { slot: 0, yawDeg: 40.4 });
  expect(readVelocity(app, 0)).toBeGreaterThan(0.5);

  // Passing the 500 ms window boundary must expire the initial burst even with recent tiny twitches.
  await app.clock!.runFor(105);
  expect(readVelocity(app, 0)).toBe(0);

  // Single fastForward after a pause expires stale highlight immediately.
  await app.host.send("sample", { slot: 0, yawDeg: 80 });
  expect(readVelocity(app, 0)).toBeGreaterThan(0.5);
  await app.clock!.fastForward(1000);
  expect(readVelocity(app, 0)).toBe(0);

  // Two trackers alternating motion: slot 0 expires at 500 ms while slot 1 keeps moving.
  await app.host.send("sample", { slot: 0, yawDeg: 120 });
  expect(readVelocity(app, 0)).toBeGreaterThan(0.5);
  for (let i = 1; i <= 5; i++) {
    await app.clock!.runFor(100);
    await app.host.send("sample", { slot: 1, yawDeg: i * 30 });
  }
  expect(readVelocity(app, 0)).toBe(0);
  expect(readVelocity(app, 1)).toBeGreaterThan(0.5);
});

test("highlight outline renders and clears under reducedMotion and normal mode across table, cards, and assignment finger/toe slots", async () => {
  // 1. Table layout under reducedMotion: crisp border + unblurred 2px ring, clearing after 500 ms.
  const reducedTable = await open("./trackerVelocity.harness.tsx", {
    width: 1024, height: 600, platform: "windows", reducedMotion: true, clock: {},
    host: { params: { layout: "table" } },
  });
  await reducedTable.waitFor("id:tracker-row-0:1");
  expect(reducedTable.viewStyle("id:tracker-row-0:1")?.boxShadow).toBeFalsy();

  await reducedTable.host.send("sample", { slot: 0, yawDeg: 40 });
  const activeReducedRow = reducedTable.viewStyle("id:tracker-row-0:1");
  expect(activeReducedRow?.borderWidths?.[0]).toBeGreaterThanOrEqual(1);
  expect(activeReducedRow?.borderColors?.[0]?.endsWith("00")).toBe(false);
  expect(activeReducedRow?.boxShadow?.length).toBe(1);
  expect(activeReducedRow?.boxShadow?.[0]?.blur).toBe(0);
  expect(activeReducedRow?.boxShadow?.[0]?.spread).toBe(2);

  await reducedTable.clock!.runFor(500);
  expect(reducedTable.viewStyle("id:tracker-row-0:1")?.boxShadow).toBeFalsy();

  // 2. Card layout mounted independently at rest, then freshly moved under reducedMotion.
  const reducedCards = await open("./trackerVelocity.harness.tsx", {
    width: 1024, height: 600, platform: "windows", reducedMotion: true, clock: {},
    host: { params: { layout: "cards" } },
  });
  await reducedCards.waitFor("id:tracker-card-0:1");
  expect(reducedCards.viewStyle("id:tracker-card-0:1")?.boxShadow).toBeFalsy();
  expect(reducedCards.viewStyle("id:tracker-card-0:1")?.borderColors?.[0]?.endsWith("00")).toBe(true);

  await reducedCards.host.send("sample", { slot: 0, yawDeg: 40 });
  const activeReducedCard = reducedCards.viewStyle("id:tracker-card-0:1");
  expect(activeReducedCard?.borderWidths?.[0]).toBeGreaterThanOrEqual(1);
  expect(activeReducedCard?.borderColors?.[0]?.endsWith("00")).toBe(false);
  expect(activeReducedCard?.boxShadow?.[0]?.blur).toBe(0);
  expect(activeReducedCard?.boxShadow?.[0]?.spread).toBe(2);

  await reducedCards.clock!.runFor(500);
  expect(reducedCards.viewStyle("id:tracker-card-0:1")?.boxShadow).toBeFalsy();

  // 3. Normal mode table layout gets blurred halo + visible borderColor.
  const normalTable = await open("./trackerVelocity.harness.tsx", {
    width: 1024, height: 600, platform: "windows", reducedMotion: false, clock: {},
    host: { params: { layout: "table" } },
  });
  await normalTable.waitFor("id:tracker-row-0:1");
  await normalTable.host.send("sample", { slot: 0, yawDeg: 40 });
  const activeNormalRow = normalTable.viewStyle("id:tracker-row-0:1");
  expect(activeNormalRow?.borderColors?.[0]?.endsWith("00")).toBe(false);
  expect(activeNormalRow?.boxShadow?.[0]?.blur).toBeGreaterThan(0);
  expect(activeNormalRow?.boxShadow?.[0]?.spread).toBeGreaterThan(0);

  // 4. Assignment finger (DigitGroupCard) and toe (ToesDiagram) slots render border + highlight and clear at rest.
  const assignment = await open("./trackerVelocity.harness.tsx", {
    width: 1280, height: 800, platform: "windows", reducedMotion: true, clock: {},
    host: { params: { layout: "assignment" } },
  });
  await assignment.press("text:onboarding-assign_trackers-tab-fingers");
  await assignment.waitFor("id:body-slot-RightIndexProximal");
  const idleFinger = assignment.viewStyle("id:body-slot-RightIndexProximal");
  expect(idleFinger?.borderWidths?.[0]).toBeGreaterThanOrEqual(1);
  expect(idleFinger?.borderColors?.[0]?.endsWith("00")).toBe(true);
  expect(idleFinger?.boxShadow).toBeFalsy();

  await assignment.host.send("sample", { slot: 0, yawDeg: 40 });
  const activeFinger = assignment.viewStyle("id:body-slot-RightIndexProximal");
  expect(activeFinger?.borderColors?.[0]?.endsWith("00")).toBe(false);
  expect(activeFinger?.boxShadow?.[0]?.blur).toBe(0);
  expect(activeFinger?.boxShadow?.[0]?.spread).toBe(2);

  await assignment.clock!.runFor(500);
  expect(assignment.viewStyle("id:body-slot-RightIndexProximal")?.borderColors?.[0]?.endsWith("00")).toBe(true);
  expect(assignment.viewStyle("id:body-slot-RightIndexProximal")?.boxShadow).toBeFalsy();

  await assignment.press("text:onboarding-assign_trackers-tab-toes");
  await assignment.waitFor("id:body-slot-RightIndexToe");
  const idleToe = assignment.viewStyle("id:body-slot-RightIndexToe");
  expect(idleToe?.borderWidths?.[0]).toBeGreaterThanOrEqual(1);
  expect(idleToe?.borderColors?.[0]?.endsWith("00")).toBe(true);
  expect(idleToe?.boxShadow).toBeFalsy();

  await assignment.host.send("sample", { slot: 1, yawDeg: 40 });
  const activeToe = assignment.viewStyle("id:body-slot-RightIndexToe");
  expect(activeToe?.borderColors?.[0]?.endsWith("00")).toBe(false);
  expect(activeToe?.boxShadow?.[0]?.blur).toBe(0);
  expect(activeToe?.boxShadow?.[0]?.spread).toBe(2);

  await assignment.clock!.runFor(500);
  expect(assignment.viewStyle("id:body-slot-RightIndexToe")?.borderColors?.[0]?.endsWith("00")).toBe(true);
  expect(assignment.viewStyle("id:body-slot-RightIndexToe")?.boxShadow).toBeFalsy();
});
