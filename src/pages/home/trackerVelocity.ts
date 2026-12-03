import { cleanup, effect, reduceMotion, signal, token, type Signal, type ViewStyle } from "nsh";
import type { EngineStore, TrackerKeyId } from "../../store";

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

interface VelocityTrack {
  readonly value: Signal<number>;
  lastValue: number;
  lastRevision: number;
  lastSample: MotionSample;
  lastMotionAt: number;
  window: number[];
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
  const entries = new Map<TrackerKeyId, VelocityTrack>();
  let decayTimer: ReturnType<typeof setInterval> | null = null;
  let disposed = false;
  let wasActive = true;

  const stopDecay = () => {
    if (decayTimer !== null) {
      clearInterval(decayTimer);
      decayTimer = null;
    }
  };

  const recompute = (track: VelocityTrack, maxLen: number) => {
    if (track.window.length > maxLen) {
      track.window = track.window.slice(track.window.length - maxLen);
    }
    let sum = 0;
    for (const item of track.window) sum += item;
    // Quantize to 20 discrete steps so stationary float jitter never dirties reactive signals.
    const raw = sum <= 0.02 ? 0 : Math.min(1, sum);
    const clamped = raw === 0 ? 0 : Math.round(raw * 20) / 20;
    if (track.lastValue !== clamped) {
      track.lastValue = clamped;
      track.value.set(clamped);
    }
    return clamped;
  };

  const ensureDecay = () => {
    if (disposed || decayTimer !== null) return;
    decayTimer = setInterval(() => {
      if (disposed || (active && !active())) {
        stopDecay();
        return;
      }
      const now = performance.now();
      const maxLen = store.fastMode() ? 45 : 5;
      let anyActive = false;
      for (const track of entries.values()) {
        if (track.lastValue <= 0 && !track.window.some((v) => v > 0)) continue;
        if (now - track.lastMotionAt >= DECAY_IDLE_MS) {
          // Decay roughly 20% of the window per 100 ms tick so the glow fades over ~0.5 s.
          const step = Math.max(1, Math.ceil(maxLen / 5));
          for (let i = 0; i < step; i++) track.window.push(0);
          const next = recompute(track, maxLen);
          const stillHasEnergy = next > 0 || track.window.some((v) => v > 0);
          if (!stillHasEnergy) track.window.length = 0;
          if (stillHasEnergy) anyActive = true;
        } else {
          anyActive = true;
        }
      }
      if (!anyActive) stopDecay();
    }, DECAY_TICK_MS);
  };

  effect(() => {
    const isActive = active ? active() : true;
    if (!isActive) {
      wasActive = false;
      stopDecay();
      for (const track of entries.values()) {
        if (track.lastValue !== 0) {
          track.window.length = 0;
          track.lastValue = 0;
          track.value.set(0);
        }
      }
      return;
    }
    const rebaseline = !wasActive;
    wasActive = true;
    const keys = store.trackerKeys();
    const maxLen = store.fastMode() ? 45 : 5;
    const activeSet = new Set(keys);
    for (const key of entries.keys()) {
      if (!activeSet.has(key)) entries.delete(key);
    }
    const now = performance.now();
    for (const key of keys) {
      const row = store.tracker(key);
      if (!row) continue;
      const sample: MotionSample = {
        rotationXyzw: row.rotationXyzw,
        rotationDeg: row.rotationDeg,
        accelMps2: row.accelMps2,
      };
      const existing = entries.get(key);
      if (!existing) {
        entries.set(key, {
          value: signal(0),
          lastValue: 0,
          lastRevision: row.rowRevision,
          lastSample: sample,
          lastMotionAt: now,
          window: [],
        });
        continue;
      }
      if (rebaseline) {
        existing.lastRevision = row.rowRevision;
        existing.lastSample = sample;
        existing.lastMotionAt = now;
        existing.window.length = 0;
        continue;
      }
      if (existing.lastRevision === row.rowRevision) continue;
      const delta = computeMotionDelta(existing.lastSample, sample);
      existing.lastRevision = row.rowRevision;
      existing.lastSample = sample;
      if (delta > MOTION_EPSILON) {
        existing.lastMotionAt = now;
        existing.window.push(delta);
        recompute(existing, maxLen);
        ensureDecay();
      }
    }
  });

  cleanup(() => {
    disposed = true;
    stopDecay();
    entries.clear();
  });

  return {
    velocity(key: TrackerKeyId) {
      let track = entries.get(key);
      if (!track) {
        track = {
          value: signal(0),
          lastValue: 0,
          lastRevision: -1,
          lastSample: {},
          lastMotionAt: 0,
          window: [],
        };
        entries.set(key, track);
      }
      return track.value();
    },
  };
}
