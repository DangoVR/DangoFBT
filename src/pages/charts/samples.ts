/** A pre-decimated, time-ordered sample. Null marks an interruption in a trace. */
export type ChartSample = readonly [timeMs: number, value: number | null];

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
    const bin = Math.min(buckets - 1, Math.floor((sample[0] - startMs) / step));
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
