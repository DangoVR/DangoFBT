import { Sound } from "nsh";
import fullInit from "../../assets/sounds-wav/full-reset/init-full-reset-with-tail.wav";
import fullClick1 from "../../assets/sounds-wav/full-reset/full-click-1.wav";
import fullClick2 from "../../assets/sounds-wav/full-reset/full-click-2.wav";
import fullClick3 from "../../assets/sounds-wav/full-reset/full-click-3.wav";
import fullEnd from "../../assets/sounds-wav/full-reset/end-full-reset-with-tail.wav";
import yawEnd from "../../assets/sounds-wav/yaw-reset/yaw-reset.wav";
import mountInit from "../../assets/sounds-wav/mounting-reset/init-mounting-reset-with-tail.wav";
import mountClick1 from "../../assets/sounds-wav/mounting-reset/mount-click-1.wav";
import mountClick2 from "../../assets/sounds-wav/mounting-reset/mount-click-2.wav";
import mountClick3 from "../../assets/sounds-wav/mounting-reset/mount-click-3.wav";
import mountEnd from "../../assets/sounds-wav/mounting-reset/end-mounting-reset-with-tail.wav";
import mew from "../../assets/sounds-wav/mew.wav";
import trackingPause from "../../assets/sounds-wav/tracking/pause.wav";
import trackingPlay from "../../assets/sounds-wav/tracking/play.wav";
import type { ResetKind } from "../store";

export type ResetSoundType = "full" | "yaw" | "mounting";

export interface AudioFeedbackSettings {
  enabled: () => boolean;
  volumePercent: () => number;
}

const SOUND_ASSETS = {
  fullInit,
  fullClick1,
  fullClick2,
  fullClick3,
  fullEnd,
  yawEnd,
  mountInit,
  mountClick1,
  mountClick2,
  mountClick3,
  mountEnd,
  mew,
  trackingPause,
  trackingPlay,
} as const;

type SoundAssetKey = keyof typeof SOUND_ASSETS;

const FULL_TICKS: readonly SoundAssetKey[] = ["fullClick1", "fullClick2", "fullClick3"];
const MOUNT_TICKS: readonly SoundAssetKey[] = ["mountClick1", "mountClick2", "mountClick3"];

/** Matches upstream SlimeVR perceptual volume curve (`min(1, v^e + 0.05)` when > 0). */
export function perceptualVolume(volumePercent: number): number {
  const clamped = Math.max(0, Math.min(100, volumePercent)) / 100;
  if (clamped <= 0) return 0;
  return Math.min(1, Math.pow(clamped, Math.E) + 0.05);
}

/** Synthesizes a short 16-bit mono PCM WAV xylophone triad without WebAudio. */
export function synthesizeXylophoneWav(frequenciesHz: readonly number[], durationSec = 0.28): Uint8Array {
  const sampleRate = 24_000;
  const numSamples = Math.max(1, Math.floor(sampleRate * durationSec));
  const dataSize = numSamples * 2;
  const buffer = new ArrayBuffer(44 + dataSize);
  const view = new DataView(buffer);
  const writeStr = (offset: number, value: string) => {
    for (let i = 0; i < value.length; i++) view.setUint8(offset + i, value.charCodeAt(i));
  };
  writeStr(0, "RIFF");
  view.setUint32(4, 36 + dataSize, true);
  writeStr(8, "WAVE");
  writeStr(12, "fmt ");
  view.setUint32(16, 16, true);
  view.setUint16(20, 1, true);
  view.setUint16(22, 1, true);
  view.setUint32(24, sampleRate, true);
  view.setUint32(28, sampleRate * 2, true);
  view.setUint16(32, 2, true);
  view.setUint16(34, 16, true);
  writeStr(36, "data");
  view.setUint32(40, dataSize, true);

  const noteCount = Math.max(1, frequenciesHz.length);
  const noteOffsetSec = 0.055;
  for (let i = 0; i < numSamples; i++) {
    const t = i / sampleRate;
    let mixed = 0;
    for (let n = 0; n < frequenciesHz.length; n++) {
      const local = t - n * noteOffsetSec;
      if (local < 0) continue;
      const env = Math.exp(-local * 14) * Math.min(1, local / 0.004);
      const freq = frequenciesHz[n]!;
      mixed += env * (Math.sin(2 * Math.PI * freq * local) + 0.25 * Math.sin(2 * Math.PI * freq * 2 * local));
    }
    const clamped = Math.max(-1, Math.min(1, mixed / noteCount * 0.65));
    view.setInt16(44 + i * 2, Math.round(clamped * 32_767), true);
  }
  return new Uint8Array(buffer);
}

const TAP_CHORDS_HZ: readonly (readonly number[])[] = [
  [164.81, 196.0, 246.94], // E3 G3 B3
  [196.0, 246.94, 293.66], // G3 B3 D4
  [246.94, 293.66, 369.99], // B3 D4 F#4
  [293.66, 369.99, 440.0], // D4 F#4 A4
  [369.99, 440.0, 554.37], // F#4 A4 C#5
];

export function resetSoundTypeOf(reset: ResetKind): ResetSoundType | null {
  switch (reset.kind) {
    case "Full": return "full";
    case "Yaw": return "yaw";
    case "MountingPose": return "mounting";
    case "MountingStep":
    case "ClearMounting": return null;
  }
}

export interface SlimeAudioController {
  playResetInit(kind: ResetSoundType): void;
  playResetTick(kind: ResetSoundType, second: number): void;
  playResetEnd(kind: ResetSoundType): void;
  playTrackingPause(paused: boolean): void;
  playTapSetupCue(): void;
  dispose(): void;
}

/** Lazy native `Sound` cache honoring `resetSounds` and `resetVolumePercent`. */
export function createAudioController(settings: AudioFeedbackSettings): SlimeAudioController {
  const loaded = new Map<string, Sound>();
  const loading = new Map<string, Promise<Sound | null>>();
  let availablePromise: Promise<boolean> | null = null;
  let tapIndex = 0;
  let disposed = false;

  async function isAvailable(): Promise<boolean> {
    if (disposed) return false;
    availablePromise ??= Sound.available().catch(() => false);
    return availablePromise;
  }

  async function loadCached(id: string, source: string | Uint8Array): Promise<Sound | null> {
    if (disposed) return null;
    const existing = loaded.get(id);
    if (existing) return existing;
    const inflight = loading.get(id);
    if (inflight) return inflight;
    const task = (async () => {
      if (!(await isAvailable()) || disposed) return null;
      try {
        const sound = await Sound.load(source);
        if (disposed) {
          sound.dispose();
          return null;
        }
        loaded.set(id, sound);
        return sound;
      } catch {
        return null;
      } finally {
        loading.delete(id);
      }
    })();
    loading.set(id, task);
    return task;
  }

  function playSource(id: string, source: string | Uint8Array) {
    if (disposed || !settings.enabled()) return;
    const volume = perceptualVolume(settings.volumePercent());
    if (volume <= 0) return;
    const cached = loaded.get(id);
    if (cached) {
      try { cached.play({ volume }); } catch { /* ignore muted/unavailable audio device */ }
      return;
    }
    void loadCached(id, source).then((sound) => {
      if (sound && !disposed && settings.enabled()) {
        try { sound.play({ volume: perceptualVolume(settings.volumePercent()) }); } catch { /* ignore */ }
      }
    });
  }

  function playAsset(key: SoundAssetKey) {
    playSource(key, SOUND_ASSETS[key]);
  }

  return {
    playResetInit(kind) {
      if (kind === "full") playAsset("fullInit");
      else if (kind === "mounting") playAsset("mountInit");
    },
    playResetTick(kind, second) {
      const ticks = kind === "full" ? FULL_TICKS : kind === "mounting" ? MOUNT_TICKS : null;
      if (!ticks || second < 1) return;
      const cycle = ticks.length * 2 - 2;
      const pos = (second - 1) % cycle;
      const index = pos < ticks.length ? pos : cycle - pos;
      playAsset(ticks[index]!);
    },
    playResetEnd(kind) {
      if (kind === "full") {
        playAsset("fullEnd");
        playAsset("mew");
      } else if (kind === "yaw") {
        playAsset("yawEnd");
      } else {
        playAsset("mountEnd");
        playAsset("mew");
      }
    },
    playTrackingPause(paused) {
      playAsset(paused ? "trackingPause" : "trackingPlay");
    },
    playTapSetupCue() {
      const idx = tapIndex;
      tapIndex = (tapIndex + 1) % TAP_CHORDS_HZ.length;
      playSource(`tap:${idx}`, synthesizeXylophoneWav(TAP_CHORDS_HZ[idx]!));
    },
    dispose() {
      disposed = true;
      for (const sound of loaded.values()) {
        try { sound.dispose(); } catch { /* ignore */ }
      }
      loaded.clear();
      loading.clear();
    },
  };
}

/**
 * Emits completion sounds only for incremental authoritative engine resets,
 * ignoring initial baseline hydration and duplicate sequence deliveries.
 */
export function createResetFeedbackObserver(audio: Pick<SlimeAudioController, "playResetEnd">) {
  let lastSeq = 0;
  return (delta: {
    readonly initial: boolean;
    readonly lastReset?: { readonly seq: number; readonly kind: ResetSoundType } | null;
  }) => {
    const event = delta.lastReset;
    if (!event) return;
    if (delta.initial) {
      lastSeq = Math.max(lastSeq, event.seq);
      return;
    }
    if (event.seq > lastSeq) {
      lastSeq = event.seq;
      audio.playResetEnd(event.kind);
    }
  };
}
