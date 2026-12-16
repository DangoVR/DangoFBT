import { computed, effect, reduceMotion, signal, token, type ViewStyle } from "nsh";
import type { EngineStore, TrackerKeyId, TrackerSummary } from "../store";

export type QuatXyzw = readonly [number, number, number, number];
export type Vec3 = readonly [number, number, number];

export interface MotionSample {
  readonly rotationXyzw?: QuatXyzw | null;
  readonly rotationDeg?: Vec3 | null;
  readonly accelMps2?: Vec3 | null;
}

const DECAY_TICK_MS = 100;
const DECAY_IDLE_MS = 120;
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

/**
 * Maps a `[0, 1]` movement velocity to a quantized purple outer halo style.
 * Quantizing into 8 cached buckets without CSS box-shadow transitions avoids
 * triggering 60 fps full-window Direct2D Gaussian shadow blur animations.
 */
export function trackerGlowStyle(velocity: number): ViewStyle | undefined {
  if (!Number.isFinite(velocity) || velocity <= 0.01 || reduceMotion()) {
    return undefined;
  }
  const primary = token("primary");
  const ring = token("ring");
  const themeKey = `${String(primary)}|${String(ring)}`;
  if (themeKey !== cachedGlowThemeKey) {
    cachedGlowThemeKey = themeKey;
    cachedGlowBuckets = Array.from({ length: GLOW_BUCKETS + 1 }, (_, idx) => {
      if (idx === 0) return undefined;
      const v = idx / GLOW_BUCKETS;
      const spread = Math.floor(v * 7);
      const blur = Math.round(v * 12);
      return {
        boxShadow: [{ x: 0, y: 0, blur, spread, color: primary }],
        borderColor: idx >= 2 ? ring : undefined,
      };
    });
  }
  const v = Math.min(1, Math.max(0, velocity));
  const bucket = Math.min(GLOW_BUCKETS, Math.max(1, Math.ceil(v * GLOW_BUCKETS)));
  return cachedGlowBuckets[bucket];
}

interface MotionHistory {
  sample?: TrackerSummary;
  lastMotionAt: number;
  lastDecayAt: number;
  window: number[];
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
 * Tracks per-tracker rotational and linear acceleration velocity over a ~0.5 s
 * sliding window, decaying smoothly back to zero when a tracker comes to rest.
 */
export function createTrackerVelocityTracker(
  store: EngineStore,
  active?: () => boolean,
): TrackerVelocityTracker {
  const decayAt = signal(0);

  function sample(key: TrackerKeyId, history: MotionHistory): number | null {
    const row = !active || active() ? store.tracker(key) : undefined;
    const { window: deltas, sample: previous } = history;
    history.sample = row;
    if (!previous || !row) {
      deltas.length = 0;
      return null;
    }

    const delta = previous.rowRevision === row.rowRevision ? 0 : computeMotionDelta(previous, row);
    if (delta > MOTION_EPSILON) {
      history.lastMotionAt = performance.now();
      deltas.push(delta);
    }
    if (!deltas.length) return null;

    const tick = decayAt();
    const decay = tick !== history.lastDecayAt && tick - history.lastMotionAt >= DECAY_IDLE_MS;
    if (delta > MOTION_EPSILON || decay) {
      const maxLen = store.fastMode() ? 45 : 5;
      if (decay) {
        history.lastDecayAt = tick;
        for (let i = 0; i < maxLen / 5; i++) deltas.push(0);
      }
      if (deltas.length > maxLen) {
        deltas.copyWithin(0, deltas.length - maxLen);
        deltas.length = maxLen;
      }
    }
    let sum = 0;
    for (let i = 0; i < deltas.length; i++) sum += deltas[i];
    if (sum === 0) {
      deltas.length = 0;
      return null;
    }
    // Sub-threshold samples still contribute to the window until they decay.
    return sum <= 0.02 ? 0 : Math.round(Math.min(1, sum) * 20) / 20;
  }

  type Tracks = Map<TrackerKeyId, VelocityTrack>;
  const tracks = computed<Tracks>((previous: Tracks | undefined) => {
    const next: Tracks = new Map();
    for (const key of store.trackerKeys()) {
      const history: MotionHistory = previous?.get(key)?.history ?? { lastMotionAt: 0, lastDecayAt: 0, window: [] };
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
