import { Sound } from "nsh";
import type { ResetKind } from "../store";

export type ResetSoundType = "full" | "yaw" | "mounting";

export const CUSTOM_SOUND_SLOTS = [
  "full-reset",
  "yaw-reset",
  "mounting-reset",
  "countdown",
  "tracking-pause",
  "tracking-play",
  "chime",
] as const;

export type CustomSoundSlot = (typeof CUSTOM_SOUND_SLOTS)[number];

export type SoundHandle = Pick<Sound, "play" | "dispose">;

export interface SoundApi {
  available(): Promise<boolean>;
  load(source: string | Uint8Array): Promise<SoundHandle>;
}

export interface AudioFeedbackSettings {
  enabled: () => boolean;
  volumePercent: () => number;
  readCustomSound?: (slot: CustomSoundSlot) => Promise<Uint8Array | null> | Uint8Array | null;
  soundApi?: SoundApi;
}

type CueTimbre = "marimba" | "woodblock" | "bell" | "chime";

interface SoundCueSpec {
  readonly notesHz: readonly number[];
  readonly durationSec: number;
  readonly noteOffsetSec: number;
  readonly timbre: CueTimbre;
}

const SOUND_CUES = {
  fullInit: { notesHz: [392.0, 523.25], durationSec: 0.24, noteOffsetSec: 0.06, timbre: "marimba" },
  fullClick1: { notesHz: [523.25], durationSec: 0.08, noteOffsetSec: 0, timbre: "woodblock" },
  fullClick2: { notesHz: [587.33], durationSec: 0.08, noteOffsetSec: 0, timbre: "woodblock" },
  fullClick3: { notesHz: [659.25], durationSec: 0.08, noteOffsetSec: 0, timbre: "woodblock" },
  fullEnd: { notesHz: [523.25, 659.25, 783.99, 1174.66], durationSec: 0.42, noteOffsetSec: 0.045, timbre: "bell" },
  yawEnd: { notesHz: [659.25, 987.77], durationSec: 0.26, noteOffsetSec: 0.055, timbre: "chime" },
  mountInit: { notesHz: [440.0, 659.25], durationSec: 0.22, noteOffsetSec: 0.06, timbre: "marimba" },
  mountClick1: { notesHz: [587.33], durationSec: 0.08, noteOffsetSec: 0, timbre: "woodblock" },
  mountClick2: { notesHz: [659.25], durationSec: 0.08, noteOffsetSec: 0, timbre: "woodblock" },
  mountClick3: { notesHz: [739.99], durationSec: 0.08, noteOffsetSec: 0, timbre: "woodblock" },
  mountEnd: { notesHz: [587.33, 739.99, 880.0], durationSec: 0.34, noteOffsetSec: 0.05, timbre: "bell" },
  trackingPause: { notesHz: [659.25, 493.88], durationSec: 0.24, noteOffsetSec: 0.065, timbre: "marimba" },
  trackingPlay: { notesHz: [493.88, 659.25], durationSec: 0.24, noteOffsetSec: 0.065, timbre: "chime" },
  chime: { notesHz: [783.99, 987.77, 1174.66], durationSec: 0.30, noteOffsetSec: 0.05, timbre: "chime" },
} as const satisfies Record<string, SoundCueSpec>;

export type SoundCueKey = keyof typeof SOUND_CUES;

export const SOUND_CUE_KEYS = Object.keys(SOUND_CUES) as readonly SoundCueKey[];

const FULL_TICKS: readonly SoundCueKey[] = ["fullClick1", "fullClick2", "fullClick3"];
const MOUNT_TICKS: readonly SoundCueKey[] = ["mountClick1", "mountClick2", "mountClick3"];

const synthesizedCueCache = new Map<SoundCueKey, Uint8Array>();

/** Perceptual volume curve (`min(1, v^e + 0.05)` when > 0). */
export function perceptualVolume(volumePercent: number): number {
  const clamped = Math.max(0, Math.min(100, volumePercent)) / 100;
  if (clamped <= 0) return 0;
  return Math.min(1, Math.pow(clamped, Math.E) + 0.05);
}

function encodePcm16MonoWav(
  sampleRate: number,
  numSamples: number,
  renderSample: (t: number) => number,
): Uint8Array {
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

  const fadeOutSamples = Math.min(Math.floor(sampleRate * 0.008), Math.floor(numSamples / 4));
  for (let i = 0; i < numSamples; i++) {
    const t = i / sampleRate;
    let sample = renderSample(t);
    const remaining = numSamples - 1 - i;
    if (fadeOutSamples > 0 && remaining < fadeOutSamples) {
      sample *= remaining / fadeOutSamples;
    }
    const clamped = Math.max(-1, Math.min(1, sample));
    view.setInt16(44 + i * 2, Math.round(clamped * 32_767), true);
  }
  return new Uint8Array(buffer);
}

function synthesizeCuePcm(spec: SoundCueSpec): Uint8Array {
  const sampleRate = 24_000;
  const numSamples = Math.max(1, Math.floor(sampleRate * spec.durationSec));
  const noteCount = Math.max(1, spec.notesHz.length);
  const gain = spec.timbre === "woodblock" ? 0.62 : 0.68;

  return encodePcm16MonoWav(sampleRate, numSamples, (t) => {
    let mixed = 0;
    for (let n = 0; n < spec.notesHz.length; n++) {
      const local = t - n * spec.noteOffsetSec;
      if (local < 0) continue;
      const freq = spec.notesHz[n]!;
      const phase = 2 * Math.PI * freq * local;
      switch (spec.timbre) {
        case "marimba": {
          const attack = Math.min(1, local / 0.003);
          const env = Math.exp(-local * 13) * attack;
          const mallet = Math.exp(-local * 55) * 0.14 * Math.sin(phase * 4);
          mixed += env * (Math.sin(phase) + 0.18 * Math.sin(phase * 2)) + mallet;
          break;
        }
        case "woodblock": {
          const attack = Math.min(1, local / 0.0015);
          const env = Math.exp(-local * 42) * attack;
          mixed += env * (Math.sin(phase) + 0.22 * Math.sin(phase * 2.756));
          break;
        }
        case "bell": {
          const attack = Math.min(1, local / 0.0035);
          const env = Math.exp(-local * 9.5) * attack;
          const shimmer = Math.exp(-local * 18) * 0.10 * Math.sin(phase * 3);
          mixed += env * (Math.sin(phase) + 0.28 * Math.sin(phase * 2)) + shimmer;
          break;
        }
        case "chime": {
          const attack = Math.min(1, local / 0.003);
          const env = Math.exp(-local * 12) * attack;
          const sparkle = Math.exp(-local * 22) * 0.08 * Math.sin(phase * 3);
          mixed += env * (Math.sin(phase) + 0.25 * Math.sin(phase * 2)) + sparkle;
          break;
        }
      }
    }
    return (mixed / Math.sqrt(noteCount)) * gain;
  });
}

/** Lazily synthesizes and caches a 24 kHz 16-bit mono PCM WAV for a DangoFBT sound cue. */
export function synthesizeSoundCue(key: SoundCueKey): Uint8Array {
  let wav = synthesizedCueCache.get(key);
  if (!wav) {
    wav = synthesizeCuePcm(SOUND_CUES[key]);
    synthesizedCueCache.set(key, wav);
  }
  return wav;
}

/** Synthesizes a short 16-bit mono PCM WAV xylophone triad without WebAudio. */
export function synthesizeXylophoneWav(frequenciesHz: readonly number[], durationSec = 0.28): Uint8Array {
  return synthesizeCuePcm({
    notesHz: frequenciesHz,
    durationSec,
    noteOffsetSec: 0.055,
    timbre: "marimba",
  });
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

export interface DangoFbtAudioController {
  playResetInit(kind: ResetSoundType): void;
  playResetTick(kind: ResetSoundType, second: number): void;
  playResetEnd(kind: ResetSoundType): void;
  playStepFailure(): void;
  playTrackingPause(paused: boolean): void;
  playTapSetupCue(): void;
  previewSlot(slot: CustomSoundSlot): void;
  invalidateSlot(slot: CustomSoundSlot): void;
  dispose(): void;
}

function slotForCue(key: SoundCueKey): CustomSoundSlot | null {
  switch (key) {
    case "fullEnd":
      return "full-reset";
    case "yawEnd":
      return "yaw-reset";
    case "mountEnd":
      return "mounting-reset";
    case "fullClick1":
    case "fullClick2":
    case "fullClick3":
    case "mountClick1":
    case "mountClick2":
    case "mountClick3":
      return "countdown";
    case "trackingPause":
      return "tracking-pause";
    case "trackingPlay":
      return "tracking-play";
    case "chime":
      return "chime";
    case "fullInit":
    case "mountInit":
      return null;
  }
}

function defaultCueForSlot(slot: CustomSoundSlot): SoundCueKey {
  switch (slot) {
    case "full-reset":
      return "fullEnd";
    case "yaw-reset":
      return "yawEnd";
    case "mounting-reset":
      return "mountEnd";
    case "countdown":
      return "fullClick1";
    case "tracking-pause":
      return "trackingPause";
    case "tracking-play":
      return "trackingPlay";
    case "chime":
      return "chime";
  }
}

/** Lazy native `Sound` cache honoring `resetSounds`, `resetVolumePercent`, and custom slot overrides. */
export function createAudioController(settings: AudioFeedbackSettings): DangoFbtAudioController {
  const soundApi = settings.soundApi ?? Sound;
  const loaded = new Map<string, SoundHandle>();
  const loading = new Map<string, Promise<SoundHandle | null>>();
  const slotGenerations = new Map<string, number>();
  const customAbsent = new Set<CustomSoundSlot>();
  let availablePromise: Promise<boolean> | null = null;
  let tapIndex = 0;
  let disposed = false;

  const generationOf = (id: string) => slotGenerations.get(id) ?? 0;

  async function isAvailable(): Promise<boolean> {
    if (disposed) return false;
    availablePromise ??= soundApi.available().catch(() => false);
    return availablePromise;
  }

  async function loadCached(
    id: string,
    resolveSource: () => Promise<string | Uint8Array> | string | Uint8Array,
    fallbackSource?: () => string | Uint8Array,
  ): Promise<SoundHandle | null> {
    if (disposed) return null;
    const gen = generationOf(id);
    const existing = loaded.get(id);
    if (existing) return existing;
    const inflight = loading.get(id);
    if (inflight) return inflight;
    let task!: Promise<SoundHandle | null>;
    task = (async () => {
      if (!(await isAvailable()) || disposed || generationOf(id) !== gen) return null;
      try {
        let source: string | Uint8Array | null = null;
        try {
          source = await resolveSource();
        } catch {
          source = null;
        }
        if (disposed || generationOf(id) !== gen) return null;
        const resolvedFallback = source === null && fallbackSource ? fallbackSource() : undefined;
        const target = source ?? resolvedFallback;
        if (!target) return null;
        let sound: SoundHandle;
        try {
          sound = await soundApi.load(target);
        } catch {
          if (!fallbackSource) return null;
          const retryTarget = resolvedFallback ?? fallbackSource();
          if (target === retryTarget) return null;
          if (disposed || generationOf(id) !== gen) return null;
          sound = await soundApi.load(retryTarget);
        }
        if (disposed || generationOf(id) !== gen) {
          try { sound.dispose(); } catch { /* ignore */ }
          return null;
        }
        loaded.set(id, sound);
        return sound;
      } catch {
        return null;
      } finally {
        if (loading.get(id) === task) loading.delete(id);
      }
    })();
    loading.set(id, task);
    return task;
  }

  function playSource(
    id: string,
    resolveSource: () => Promise<string | Uint8Array> | string | Uint8Array,
    fallbackSource?: () => string | Uint8Array,
    ignoreEnabled = false,
  ) {
    if (disposed || (!ignoreEnabled && !settings.enabled())) return;
    const volume = perceptualVolume(settings.volumePercent());
    if (volume <= 0) return;
    const gen = generationOf(id);
    const cached = loaded.get(id);
    if (cached) {
      try { cached.play({ volume }); } catch { /* ignore muted/unavailable audio device */ }
      return;
    }
    void loadCached(id, resolveSource, fallbackSource).then((sound) => {
      if (sound && !disposed && generationOf(id) === gen && (ignoreEnabled || settings.enabled())) {
        try { sound.play({ volume: perceptualVolume(settings.volumePercent()) }); } catch { /* ignore */ }
      }
    });
  }

  function playCue(key: SoundCueKey, ignoreEnabled = false) {
    const slot = slotForCue(key);
    const fallback = () => synthesizeSoundCue(key);
    if (!slot || !settings.readCustomSound || customAbsent.has(slot)) {
      playSource(key, fallback, fallback, ignoreEnabled);
      return;
    }
    const cacheId = `slot:${slot}`;
    if (loaded.has(cacheId)) {
      playSource(cacheId, fallback, fallback, ignoreEnabled);
      return;
    }
    if (disposed || (!ignoreEnabled && !settings.enabled())) return;
    if (perceptualVolume(settings.volumePercent()) <= 0) return;
    const slotGen = generationOf(cacheId);
    void Promise.resolve()
      .then(() => settings.readCustomSound!(slot))
      .catch(() => null)
      .then((customBytes) => {
        if (disposed || generationOf(cacheId) !== slotGen) return;
        if (customBytes !== null && customBytes !== undefined) {
          customAbsent.delete(slot);
          playSource(cacheId, () => customBytes, fallback, ignoreEnabled);
        } else {
          customAbsent.add(slot);
          playSource(key, fallback, fallback, ignoreEnabled);
        }
      });
  }

  function invalidateSlot(slot: CustomSoundSlot) {
    customAbsent.delete(slot);
    const cacheId = `slot:${slot}`;
    slotGenerations.set(cacheId, generationOf(cacheId) + 1);
    loading.delete(cacheId);
    const existing = loaded.get(cacheId);
    if (existing) {
      loaded.delete(cacheId);
      try { existing.dispose(); } catch { /* ignore */ }
    }
  }

  return {
    playResetInit(kind) {
      if (kind === "full") playCue("fullInit");
      else if (kind === "mounting") playCue("mountInit");
    },
    playResetTick(kind, second) {
      const ticks = kind === "full" ? FULL_TICKS : kind === "mounting" ? MOUNT_TICKS : null;
      if (!ticks || second < 1) return;
      const cycle = ticks.length * 2 - 2;
      const pos = (second - 1) % cycle;
      const index = pos < ticks.length ? pos : cycle - pos;
      playCue(ticks[index]!);
    },
    playResetEnd(kind) {
      if (kind === "full") {
        playCue("fullEnd");
        playCue("chime");
      } else if (kind === "yaw") {
        playCue("yawEnd");
      } else {
        playCue("mountEnd");
        playCue("chime");
      }
    },
    playStepFailure() {
      playSource("step-failed", () => synthesizeXylophoneWav([440, 330, 220], 0.45));
    },
    playTrackingPause(paused) {
      playCue(paused ? "trackingPause" : "trackingPlay");
    },
    playTapSetupCue() {
      const idx = tapIndex;
      tapIndex = (tapIndex + 1) % TAP_CHORDS_HZ.length;
      const wav = synthesizeXylophoneWav(TAP_CHORDS_HZ[idx]!);
      playSource(`tap:${idx}`, () => wav);
    },
    previewSlot(slot) {
      playCue(defaultCueForSlot(slot), true);
    },
    invalidateSlot,
    dispose() {
      disposed = true;
      for (const id of new Set([...loaded.keys(), ...loading.keys()])) {
        slotGenerations.set(id, generationOf(id) + 1);
      }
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
export function createResetFeedbackObserver(audio: Pick<DangoFbtAudioController, "playResetEnd">) {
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
