import { computed, effect, reduceMotion, signal, token, untracked, type ViewStyle } from "nsh";
import { persistentTrackerId, type EngineStore, type TrackerKeyId, type TrackerSummary } from "../store";

export type QuatXyzw = readonly [number, number, number, number];
export type Vec3 = readonly [number, number, number];

export interface MotionSample {
  readonly rotationXyzw?: QuatXyzw | null;
  readonly rotationDeg?: Vec3 | null;
  readonly accelMps2?: Vec3 | null;
}

const LOOKBACK_MS = 100;
const LOOKBACK_MIN_MS = 70;
const LOOKBACK_MAX_MS = 150;
const WINDOW_MS = 500;
const DECAY_TICK_MS = 100;
const MOTION_EPSILON = 1e-4;

/** Converts YXZ Euler angles (degrees) into a unit quaternion `[x, y, z, w]`. */
export function quatFromEulerDeg([xDeg, yDeg, zDeg]: Vec3): QuatXyzw {
  const rad = Math.PI / 180;
  const hx = xDeg * rad * 0.5;
  const hy = yDeg * rad * 0.5;
  const hz = zDeg * rad * 0.5;
  const sx = Math.sin(hx), cx = Math.cos(hx);
  const sy = Math.sin(hy), cy = Math.cos(hy);
  const sz = Math.sin(hz), cz = Math.cos(hz);
  return [
    cy * sx * cz + sy * cx * sz,
    sy * cx * cz - cy * sx * sz,
    cy * cx * sz - sy * sx * cz,
    cy * cx * cz + sy * sx * sz,
  ];
}

function sampleQuaternion(sample: MotionSample): QuatXyzw | null {
  if (sample.rotationXyzw) return sample.rotationXyzw;
  if (sample.rotationDeg) return quatFromEulerDeg(sample.rotationDeg);
  return null;
}

/**
 * Matches upstream `useTrackerVelocity`: computes the instantaneous rotation +
 * linear acceleration delta in `[0, 1]`.
 */
export function computeMotionDelta(previous: MotionSample, current: MotionSample): number {
  let rotSq = 0;
  const prevQ = sampleQuaternion(previous);
  const currQ = sampleQuaternion(current);
  if (prevQ && currQ) {
    // rot = currQ * inv(prevQ) where inv([x, y, z, w]) = [-x, -y, -z, w]
    const [ax, ay, az, aw] = currQ;
    const bx = -prevQ[0], by = -prevQ[1], bz = -prevQ[2], bw = prevQ[3];
    const rx = aw * bx + ax * bw + ay * bz - az * by;
    const ry = aw * by - ax * bz + ay * bw + az * bx;
    const rz = aw * bz + ax * by - ay * bx + az * bw;
    rotSq = rx * rx + ry * ry + rz * rz;
  }

  let accSq = 0;
  if (previous.accelMps2 && current.accelMps2) {
    const dx = current.accelMps2[0] - previous.accelMps2[0];
    const dy = current.accelMps2[1] - previous.accelMps2[1];
    const dz = current.accelMps2[2] - previous.accelMps2[2];
    accSq = dx * dx + dy * dy + dz * dz;
  }

  const delta = rotSq * 50 + accSq / 1000;
  return Number.isFinite(delta) ? Math.min(1, Math.max(0, delta)) : 0;
}

const GLOW_BUCKETS = 8;
let cachedGlowThemeKey = "";
let cachedGlowBuckets: (ViewStyle | undefined)[] = [];
let cachedReducedMotionStyle: ViewStyle | undefined;

/**
 * Maps a `[0, 1]` movement velocity to a quantized highlight outline and outer halo.
 * Under OS reduced-motion settings (including Windows "Animation effects: Off" /
 * performance mode), preserves a crisp unblurred outline so moving or shaking a
 * tracker remains identifiable. Quantizing into 8 cached buckets without shadow
 * transitions avoids triggering 60 fps full-window Direct2D Gaussian blur redraws.
 */
export function trackerGlowStyle(velocity: number): ViewStyle | undefined {
  if (!Number.isFinite(velocity) || velocity <= 0.01) {
    return undefined;
  }
  const primary = token("primary");
  const ring = token("ring");
  const themeKey = `${String(primary)}|${String(ring)}`;
  if (themeKey !== cachedGlowThemeKey) {
    cachedGlowThemeKey = themeKey;
    cachedReducedMotionStyle = {
      boxShadow: [{ x: 0, y: 0, blur: 0, spread: 2, color: ring }],
      borderColor: ring,
    };
    cachedGlowBuckets = Array.from({ length: GLOW_BUCKETS + 1 }, (_, idx) => {
      if (idx === 0) return undefined;
      const v = idx / GLOW_BUCKETS;
      const spread = Math.max(1, Math.floor(v * 7));
      const blur = Math.round(v * 12);
      return {
        boxShadow: [{ x: 0, y: 0, blur, spread, color: primary }],
        borderColor: ring,
      };
    });
  }
  if (reduceMotion()) {
    return cachedReducedMotionStyle;
  }
  const v = Math.min(1, Math.max(0, velocity));
  const bucket = Math.min(GLOW_BUCKETS, Math.max(1, Math.ceil(v * GLOW_BUCKETS)));
  return cachedGlowBuckets[bucket];
}

function vecChanged(
  a: readonly number[] | null | undefined,
  b: readonly number[] | null | undefined,
): boolean {
  if (a === b) return false;
  if (!a || !b || a.length !== b.length) return true;
  for (let i = 0; i < a.length; i++) {
    if (a[i] !== b[i]) return true;
  }
  return false;
}

function motionSampleChanged(a: MotionSample, b: MotionSample): boolean {
  return vecChanged(a.rotationXyzw, b.rotationXyzw)
    || vecChanged(a.rotationDeg, b.rotationDeg)
    || vecChanged(a.accelMps2, b.accelMps2);
}

interface TimestampedSample {
  readonly t: number;
  readonly sample: TrackerSummary;
}

interface EnergyEntry {
  readonly t: number;
  readonly energy: number;
}

interface MotionHistory {
  sample?: TrackerSummary;
  lastSampleAt: number;
  samples: TimestampedSample[];
  entries: EnergyEntry[];
}

interface VelocityTrack {
  history: MotionHistory;
  value: () => number | null;
}

export interface TrackerVelocityTracker {
  /** Reactive movement velocity in `[0, 1]` for the given tracker key. */
  velocity: (key: TrackerKeyId) => number;
}

/**
 * Selects the lookback baseline closest to `now - LOOKBACK_MS` using zero-order
 * hold: takes the latest sample at or before `target`, unless the next sample
 * falls in `[LOOKBACK_MIN_MS, LOOKBACK_MS)` and is closer to `LOOKBACK_MS`.
 */
function findLookbackSample(
  samples: readonly TimestampedSample[],
  now: number,
): TimestampedSample | undefined {
  if (!samples.length) return undefined;
  const target = now - LOOKBACK_MS;
  let before: TimestampedSample | undefined;
  let after: TimestampedSample | undefined;
  for (let i = samples.length - 1; i >= 0; i--) {
    const entry = samples[i];
    if (entry.t <= target) {
      before = entry;
      break;
    }
    after = entry;
  }
  if (after) {
    const afterDt = now - after.t;
    if (afterDt >= LOOKBACK_MIN_MS && afterDt < LOOKBACK_MS) {
      if (!before || Math.abs(afterDt - LOOKBACK_MS) < Math.abs(now - before.t - LOOKBACK_MS)) {
        return after;
      }
    }
  }
  return before ?? after;
}

/**
 * Tracks per-tracker rotational and linear acceleration velocity over a strict
 * 500 ms sliding window. Combines time-normalized 100 ms lookback deltas (for
 * rate-independent smooth motion across 10/30/90 Hz) with instantaneous step
 * deltas (for rapid intra-100ms back-and-forth shakes), expiring entries strictly
 * by elapsed time.
 */
export function createTrackerVelocityTracker(
  store: EngineStore,
  active?: () => boolean,
): TrackerVelocityTracker {
  const decayAt = signal(0);

  function sample(key: TrackerKeyId, history: MotionHistory): number | null {
    const row = !active || active() ? store.tracker(key) : undefined;
    const previous = history.sample;
    history.sample = row;
    if (!previous || !row) {
      history.lastSampleAt = row ? performance.now() : 0;
      history.samples.length = 0;
      if (row) history.samples.push({ t: history.lastSampleAt, sample: row });
      history.entries.length = 0;
      return null;
    }

    const now = performance.now();
    const { entries, samples } = history;

    if (previous.rowRevision !== row.rowRevision && motionSampleChanged(previous, row)) {
      const stepDt = Math.max(0, now - history.lastSampleAt);
      const stepDelta = computeMotionDelta(previous, row);
      let lookbackContrib = 0;

      if (stepDt <= LOOKBACK_MAX_MS) {
        const anchor = findLookbackSample(samples, now);
        if (anchor) {
          const rawLookback = anchor.sample === previous ? stepDelta : computeMotionDelta(anchor.sample, row);
          if (rawLookback > MOTION_EPSILON) {
            const lookbackDt = now - anchor.t;
            let lookbackEnergy = rawLookback;
            if (lookbackDt >= LOOKBACK_MIN_MS && lookbackDt <= LOOKBACK_MAX_MS) {
              const ratio = LOOKBACK_MS / lookbackDt;
              lookbackEnergy = Math.min(1, rawLookback * ratio * ratio);
            }
            lookbackContrib = lookbackEnergy * (stepDt / LOOKBACK_MS);
          }
        }
        samples.push({ t: now, sample: row });
        let keepFrom = 0;
        while (keepFrom + 1 < samples.length && samples[keepFrom + 1].t <= now - LOOKBACK_MAX_MS) {
          keepFrom += 1;
        }
        if (keepFrom > 0) samples.splice(0, keepFrom);
      } else {
        // Waking from an idle gap: the step delta already captures the jump, so
        // restart the lookback ring here to avoid double-counting across the gap.
        samples.length = 0;
        samples.push({ t: now, sample: row });
      }

      history.lastSampleAt = now;
      const stepContrib = stepDelta > MOTION_EPSILON ? stepDelta : 0;
      const contrib = Math.min(1, Math.max(lookbackContrib, stepContrib));
      if (contrib > 0) {
        entries.push({ t: now, energy: contrib });
      }
    }

    if (!entries.length) return null;

    // Subscribe to the shared decay clock while any active window entries remain.
    decayAt();

    let drop = 0;
    while (drop < entries.length && now - entries[drop].t >= WINDOW_MS) {
      drop += 1;
    }
    if (drop > 0) entries.splice(0, drop);
    if (!entries.length) return null;

    let sum = 0;
    for (let i = 0; i < entries.length; i++) sum += entries[i].energy;
    // Sub-threshold entries stay tracked until they expire from the 500 ms window.
    return sum < 0.025 ? 0 : Math.round(Math.min(1, sum) * 20) / 20;
  }

  type Tracks = Map<TrackerKeyId, VelocityTrack>;
  const tracks = computed<Tracks>((previous: Tracks | undefined) => {
    const next: Tracks = new Map();
    for (const key of store.trackerKeys()) {
      const history: MotionHistory = previous?.get(key)?.history ?? {
        lastSampleAt: 0,
        samples: [],
        entries: [],
      };
      next.set(key, { history, value: computed(() => sample(key, history)) });
    }
    return next;
  });

  const needsDecay = computed(() => {
    let pending = false;
    // Read every row even when its glow is offscreen, so no intermediate pose is lost.
    for (const track of tracks().values()) {
      if (track.value() !== null) pending = true;
    }
    return pending;
  });
  effect(() => {
    if (!needsDecay()) return;
    const timer = setInterval(() => decayAt.set(performance.now()), DECAY_TICK_MS);
    return () => clearInterval(timer);
  });

  return { velocity: (key) => tracks().get(key)?.value() ?? 0 };
}

/**
 * Tracks per-tracker movement velocity keyed by canonical persistent tracker ID
 * (e.g. `hid:...`, `udp:...`) rather than ephemeral `slot:generation` keys.
 */
export function createPersistentTrackerVelocity(
  store: EngineStore,
  active?: () => boolean,
): (persistentId: string) => number {
  const tracker = createTrackerVelocityTracker(store, active);
  const keysByPersistentId = computed<ReadonlyMap<string, readonly TrackerKeyId[]>>(() => {
    const map = new Map<string, TrackerKeyId[]>();
    const add = (id: string, key: TrackerKeyId) => {
      const existing = map.get(id);
      if (existing) existing.push(key);
      else map.set(id, [key]);
    };
    for (const key of store.trackerKeys()) {
      const row = untracked(() => store.tracker(key));
      if (!row) continue;
      const id = persistentTrackerId(row);
      if (id) add(id, key);
      if (row.identity.kind === "Persistent" && row.identity.hardwareId.kind === "Udp") {
        add(`udp:${row.identity.hardwareId.deviceMacOrHost}`, key);
      }
    }
    return map;
  });
  return (persistentId: string) => {
    const keys = keysByPersistentId().get(persistentId);
    if (!keys || keys.length === 0) return 0;
    if (keys.length === 1) return tracker.velocity(keys[0]);
    let max = 0;
    for (let i = 0; i < keys.length; i++) {
      const value = tracker.velocity(keys[i]);
      if (value > max) max = value;
    }
    return max;
  };
}
