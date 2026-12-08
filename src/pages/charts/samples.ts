import type { ChartSample } from "../../store/telemetry";
export type { ChartSample } from "../../store/telemetry";

function lowerBound(samples: readonly ChartSample[], timeMs: number, inclusive = false): number {
  let first = 0;
  let last = samples.length;
  while (first < last) {
    const mid = (first + last) >>> 1;
    const time = samples[mid][0];
    if (time < timeMs || (inclusive && time === timeMs)) first = mid + 1;
    else last = mid;
  }
  return first;
}

/** Retain the extrema in time order, and the ends of each uninterrupted run. */
export function minMaxBuckets(
  samples: readonly ChartSample[], startMs: number, endMs: number, buckets: number,
): readonly ChartSample[] {
  if (endMs <= startMs || buckets < 1) return [];
  const drawn: ChartSample[] = [];
  const step = (endMs - startMs) / buckets;
  let bucket = -1;
  let min = -1;
  let max = -1;
  let last = -1;
  let emitted = -1;
  const keep = (index: number) => {
    if (index > emitted) {
      drawn.push(samples[index]);
      emitted = index;
    }
  };
  const flush = () => {
    if (min >= 0) {
      keep(Math.min(min, max));
      keep(Math.max(min, max));
    }
    min = max = -1;
  };
  for (let i = lowerBound(samples, startMs); i < samples.length; i++) {
    const sample = samples[i];
    if (sample[0] > endMs) break;
    const value = sample[1];
    if (value === null || !Number.isFinite(value)) {
      if (last >= 0) {
        flush();
        keep(last);
        keep(i);
        last = -1;
      }
      continue;
    }
    const bin = Math.floor(sample[0] / step);
    if (bin !== bucket) {
      flush();
      bucket = bin;
    }
    if (last < 0) keep(i);
    if (min < 0 || value < samples[min][1]!) min = i;
    if (max < 0 || value > samples[max][1]!) max = i;
    last = i;
  }
  flush();
  keep(last);
  return drawn;
}

/** Read from the supplied slice, not from the reduced screen trace. */
export function sampleAt(
  samples: readonly ChartSample[], startMs: number, endMs: number, timeMs: number | null,
): number | null {
  if (timeMs === null) {
    for (let i = lowerBound(samples, endMs, true) - 1; i >= 0 && samples[i][0] >= startMs; i--) {
      const value = samples[i][1];
      if (value !== null && Number.isFinite(value)) return value;
    }
    return null;
  }
  const i = lowerBound(samples, timeMs);
  const after = samples[i];
  const before = samples[i - 1];
  const finite = (sample: ChartSample) => sample[1] !== null && Number.isFinite(sample[1]);
  if (after?.[0] === timeMs) return finite(after) ? after[1] : null;
  if (!before || !after || before[0] < startMs || after[0] > endMs || !finite(before)) return null;
  return !finite(after) || timeMs - before[0] <= after[0] - timeMs ? before[1] : after[1];
}

export interface RadioPacketCounterSample {
  readonly timeMs: number;
  readonly totalReceived: number | null;
  readonly totalLost: number | null;
}

/**
 * Returns the newest sample inside `[startMs, endMs]` without scanning back across a trailing
 * `null` gap marker. Disconnected/sleeping trackers show `null` ("—") for live "Now".
 */
export function latestSampleValue(
  samples: readonly ChartSample[],
  startMs: number,
  endMs: number,
): number | null {
  if (endMs < startMs || samples.length === 0) return null;
  const idx = lowerBound(samples, endMs, true) - 1;
  if (idx < 0 || samples[idx][0] < startMs) return null;
  const value = samples[idx][1];
  return value !== null && Number.isFinite(value) ? value : null;
}

/** Arithmetic mean of finite, non-null samples inside `[startMs, endMs]`. */
export function windowAverage(
  samples: readonly ChartSample[],
  startMs: number,
  endMs: number,
): number | null {
  if (endMs <= startMs || samples.length === 0) return null;
  let sum = 0;
  let count = 0;
  for (let i = lowerBound(samples, startMs); i < samples.length; i++) {
    const sample = samples[i];
    if (sample[0] > endMs) break;
    const value = sample[1];
    if (value !== null && Number.isFinite(value)) {
      sum += value;
      count++;
    }
  }
  return count > 0 ? sum / count : null;
}

function lowerBoundCounters(samples: readonly RadioPacketCounterSample[], timeMs: number): number {
  let first = 0;
  let last = samples.length;
  while (first < last) {
    const mid = (first + last) >>> 1;
    if (samples[mid].timeMs < timeMs) first = mid + 1;
    else last = mid;
  }
  return first;
}

/**
 * Packet-weighted loss percentage over `[startMs, endMs]` from monotonic cumulative counters.
 * When native `counterSamples` are supplied (`!== undefined`), strictly uses counter deltas across
 * adjacent non-gap points (returning `null` if no packets elapsed) and never falls back to averaging
 * rolling percentages. Falls back to `windowAverage(lossSamples, startMs, endMs)` only when
 * `counterSamples === undefined`.
 */
export function windowPacketLossAverage(
  lossSamples: readonly ChartSample[],
  counterSamples: readonly RadioPacketCounterSample[] | undefined,
  startMs: number,
  endMs: number,
): number | null {
  if (endMs <= startMs) return null;
  if (counterSamples !== undefined) {
    if (counterSamples.length < 2) return null;
    const first = lowerBoundCounters(counterSamples, startMs);
    let deltaRecv = 0;
    let deltaLost = 0;
    let prev: { readonly totalReceived: number; readonly totalLost: number } | null = null;
    for (let i = first; i < counterSamples.length; i++) {
      const cur = counterSamples[i];
      if (cur.timeMs > endMs) break;
      if (
        cur.totalReceived === null
        || cur.totalLost === null
        || !Number.isFinite(cur.totalReceived)
        || !Number.isFinite(cur.totalLost)
      ) {
        prev = null;
        continue;
      }
      if (
        prev !== null
        && cur.totalReceived >= prev.totalReceived
        && cur.totalLost >= prev.totalLost
      ) {
        deltaRecv += cur.totalReceived - prev.totalReceived;
        deltaLost += cur.totalLost - prev.totalLost;
      }
      prev = { totalReceived: cur.totalReceived, totalLost: cur.totalLost };
    }
    const deltaTotal = deltaRecv + deltaLost;
    return deltaTotal > 0 ? (deltaLost / deltaTotal) * 100 : null;
  }
  return windowAverage(lossSamples, startMs, endMs);
}
