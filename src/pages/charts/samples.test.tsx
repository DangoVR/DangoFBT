import { expect, test } from "nsh/test";
import { cloneTrackerTelemetry, createSharedCursor } from "./DiagnosticScopes";
import { minMaxBuckets, sampleAt, type ChartSample } from "./samples";

test("min-max buckets preserve peaks in time order and both visible endpoints", () => {
  const samples: readonly ChartSample[] = [
    [-1, 90], [0, 5], [1, 10], [2, -8], [3, 4], [5, 6], [6, -3], [7, 12], [8, 2], [10, 7], [11, -50],
  ];
  expect(minMaxBuckets(samples, 0, 10, 2)).toEqual([[0, 5], [1, 10], [2, -8], [6, -3], [7, 12], [10, 7]]);
});

test("packet or sample interruptions remain breaks inside a single bucket", () => {
  const samples: readonly ChartSample[] = [
    [0, 2], [1, 3], [2, null], [3, null], [6, 2], [7, 3], [9, 4],
  ];
  expect(minMaxBuckets(samples, 0, 10, 1)).toEqual([[0, 2], [1, 3], [2, null], [6, 2], [9, 4]]);
  expect(sampleAt(samples, 0, 10, 1.5)).toBe(3);
  expect(sampleAt(samples, 0, 10, 4)).toBe(null);
  expect(sampleAt(samples, 0, 10, 6)).toBe(2);
});

test("latest readout is bounded by the visible live edge", () => {
  const samples: readonly ChartSample[] = [[1, 8], [4.5, 0], [4.75, null], [5, 9]];
  expect(sampleAt(samples, 3, 4.75, null)).toBe(0);
  expect(sampleAt(samples, 4.6, 4.9, null)).toBe(null);
});

test("shared chart cursor ignores stale leave events after another chart takes ownership", () => {
  const shared = createSharedCursor();
  const chartA = shared.bind("rawAccel");
  const chartB = shared.bind("linearAccel");

  chartA(0.4);
  expect(shared.value()).toBe(0.4);

  chartB(0.75);
  expect(shared.value()).toBe(0.75);

  // Late leave from chartA must not clear chartB's active crosshair.
  chartA(null);
  expect(shared.value()).toBe(0.75);

  chartB(null);
  expect(shared.value()).toBe(null);
});

test("cloneTrackerTelemetry decouples paused snapshot from live in-place arrays", () => {
  const x: ChartSample[] = [[100, 1.0]];
  const y: ChartSample[] = [[100, 2.0]];
  const z: ChartSample[] = [[100, 3.0]];
  const live = { endMs: 100, rawAccelerationMps2: { x, y, z } };
  const frozen = cloneTrackerTelemetry(live)!;

  x.push([116, 9.0]);
  expect(frozen.rawAccelerationMps2?.x).toEqual([[100, 1.0]]);
});

test("minMaxBuckets keeps interior extrema phase-locked as the window scrolls", () => {
  const samples: ChartSample[] = [];
  for (let t = 0; t <= 1200; t += 16) {
    samples.push([t, Math.sin(t * 0.05) * 2 + Math.cos(t * 0.13)]);
  }
  const inner = (pts: readonly ChartSample[]) => pts.filter(([t]) => t >= 200 && t <= 900);
  const frame0 = inner(minMaxBuckets(samples, 0, 1000, 20));
  const frame1 = inner(minMaxBuckets(samples, 16, 1016, 20));
  const frame2 = inner(minMaxBuckets(samples, 32, 1032, 20));
  expect(frame1).toEqual(frame0);
  expect(frame2).toEqual(frame0);
});
