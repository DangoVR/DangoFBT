import { expect, test } from "nsh/test";
import { mockStore } from "../../test/fixtures/engineStore";
import { createLiveContinuousCalibrationAdapter } from "./liveContinuousCalibration";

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

test("liveContinuousCalibration starts enabled by default, clears bypass on disable, and restores enabled true", async () => {
  let enabled = true;
  let bypassed = false;
  const calls: string[] = [];
  const snapshot = () => ({
    enabled,
    bypassed: enabled && bypassed,
    trackers: [],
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

  expect(handle.state()?.enabled).toBe(true);
  expect(handle.state()?.bypassed).toBe(false);
  await handle.onUpdateContinuousCalibration({ kind: "bypass", bypassed: true });
  expect(handle.state()?.bypassed).toBe(true);
  await handle.onUpdateContinuousCalibration({ kind: "enabled", enabled: false });
  expect(handle.state()?.enabled).toBe(false);
  expect(handle.state()?.bypassed).toBe(false);
  await handle.onUpdateContinuousCalibration({ kind: "enabled", enabled: true });
  expect(handle.state()?.enabled).toBe(true);
  expect(calls).toEqual(["bypass:true", "enabled:false", "enabled:true"]);
  handle.dispose();
});
