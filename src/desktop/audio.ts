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

const SAMPLE_RATE = 48_000;
const LEAD_IN_SEC = 0.015;
const TAIL_PAD_SEC = 0.050;
const WARMUP_SILENCE_SEC = 0.020;
const SOFT_SAT_DRIVE = 1.25;
const SOFT_SAT_NORM = Math.tanh(SOFT_SAT_DRIVE);

type CueTimbre = "pulse" | "marimba" | "bell" | "chime";

interface SoundCueSpec {
  readonly notesHz: readonly number[];
  readonly durationSec: number;
  readonly noteOffsetSec: number;
  readonly timbre: CueTimbre;
  readonly targetPeak?: number;
}

const SOUND_CUES = {
  fullInit: { notesHz: [392.0, 523.25], durationSec: 0.33, noteOffsetSec: 0.075, timbre: "marimba", targetPeak: 0.83 },
  fullClick1: { notesHz: [587.33], durationSec: 0.21, noteOffsetSec: 0, timbre: "pulse", targetPeak: 0.81 },
  fullClick2: { notesHz: [659.25], durationSec: 0.21, noteOffsetSec: 0, timbre: "pulse", targetPeak: 0.81 },
  fullClick3: { notesHz: [783.99], durationSec: 0.21, noteOffsetSec: 0, timbre: "pulse", targetPeak: 0.81 },
  fullEnd: { notesHz: [523.25, 659.25, 783.99, 1046.5], durationSec: 0.52, noteOffsetSec: 0.055, timbre: "bell", targetPeak: 0.85 },
  yawInit: { notesHz: [493.88, 659.25], durationSec: 0.27, noteOffsetSec: 0.06, timbre: "chime", targetPeak: 0.82 },
  yawClick1: { notesHz: [659.25], durationSec: 0.21, noteOffsetSec: 0, timbre: "pulse", targetPeak: 0.81 },
  yawClick2: { notesHz: [783.99], durationSec: 0.21, noteOffsetSec: 0, timbre: "pulse", targetPeak: 0.81 },
  yawClick3: { notesHz: [987.77], durationSec: 0.21, noteOffsetSec: 0, timbre: "pulse", targetPeak: 0.81 },
  yawEnd: { notesHz: [659.25, 987.77], durationSec: 0.31, noteOffsetSec: 0.06, timbre: "chime", targetPeak: 0.82 },
  mountInit: { notesHz: [440.0, 587.33], durationSec: 0.33, noteOffsetSec: 0.075, timbre: "marimba", targetPeak: 0.83 },
  mountClick1: { notesHz: [659.25], durationSec: 0.21, noteOffsetSec: 0, timbre: "pulse", targetPeak: 0.81 },
  mountClick2: { notesHz: [739.99], durationSec: 0.21, noteOffsetSec: 0, timbre: "pulse", targetPeak: 0.81 },
  mountClick3: { notesHz: [880.0], durationSec: 0.21, noteOffsetSec: 0, timbre: "pulse", targetPeak: 0.81 },
  mountEnd: { notesHz: [587.33, 739.99, 880.0, 1174.66], durationSec: 0.48, noteOffsetSec: 0.052, timbre: "bell", targetPeak: 0.85 },
  trackingPause: { notesHz: [659.25, 493.88], durationSec: 0.32, noteOffsetSec: 0.075, timbre: "marimba", targetPeak: 0.82 },
  trackingPlay: { notesHz: [493.88, 659.25], durationSec: 0.32, noteOffsetSec: 0.075, timbre: "chime", targetPeak: 0.82 },
  chime: { notesHz: [783.99, 987.77, 1174.66], durationSec: 0.39, noteOffsetSec: 0.055, timbre: "chime", targetPeak: 0.81 },
} as const satisfies Record<string, SoundCueSpec>;

export type SoundCueKey = keyof typeof SOUND_CUES;

export const SOUND_CUE_KEYS = Object.keys(SOUND_CUES) as readonly SoundCueKey[];

const FULL_TICKS: readonly SoundCueKey[] = ["fullClick1", "fullClick2", "fullClick3"];
const YAW_TICKS: readonly SoundCueKey[] = ["yawClick1", "yawClick2", "yawClick3"];
const MOUNT_TICKS: readonly SoundCueKey[] = ["mountClick1", "mountClick2", "mountClick3"];

interface ResetCueSequence {
  readonly init: SoundCueKey;
  readonly ticks: readonly SoundCueKey[];
  readonly end: SoundCueKey;
  readonly layerCustomChime: boolean;
}

const RESET_CUES: Record<ResetSoundType, ResetCueSequence> = {
  full: { init: "fullInit", ticks: FULL_TICKS, end: "fullEnd", layerCustomChime: true },
  yaw: { init: "yawInit", ticks: YAW_TICKS, end: "yawEnd", layerCustomChime: false },
  mounting: { init: "mountInit", ticks: MOUNT_TICKS, end: "mountEnd", layerCustomChime: true },
};

const synthesizedCueCache = new Map<SoundCueKey, Uint8Array>();
let warmupSilenceWavCache: Uint8Array | null = null;

/** Perceptual volume curve (`min(1, v^e + 0.05)` when > 0). */
export function perceptualVolume(volumePercent: number): number {
  const clamped = Math.max(0, Math.min(100, volumePercent)) / 100;
  if (clamped <= 0) return 0;
  return Math.min(1, Math.pow(clamped, Math.E) + 0.05);
}

function raisedCosineAttack(local: number, attackSec: number): number {
  if (local <= 0) return 0;
  if (local >= attackSec) return 1;
  return 0.5 - 0.5 * Math.cos((Math.PI * local) / attackSec);
}

function encodePcm16MonoWav(
  sampleRate: number,
  activeSamples: Float32Array,
  leadSamples: number,
  tailSamples: number,
): Uint8Array {
  const totalSamples = leadSamples + activeSamples.length + tailSamples;
  const dataSize = totalSamples * 2;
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

  // ArrayBuffer is zero-initialized, leaving leadSamples and tailSamples exact digital silence.
  const activeByteOffset = 44 + leadSamples * 2;
  for (let i = 0; i < activeSamples.length; i++) {
    const clamped = Math.max(-1, Math.min(1, activeSamples[i]!));
    view.setInt16(activeByteOffset + i * 2, Math.round(clamped * 32_767), true);
  }
  return new Uint8Array(buffer);
}

function getWarmupSilenceWav(): Uint8Array {
  if (!warmupSilenceWavCache) {
    const silenceSamples = Math.round(SAMPLE_RATE * WARMUP_SILENCE_SEC);
    warmupSilenceWavCache = encodePcm16MonoWav(SAMPLE_RATE, new Float32Array(0), silenceSamples, 0);
  }
  return warmupSilenceWavCache;
}

function renderVoiceSample(timbre: CueTimbre, local: number, freq: number): number {
  const phase = 2 * Math.PI * freq * local;
  const warmthTilt = 1 / (1 + Math.max(0, freq - 600) / 2800);
  switch (timbre) {
    case "pulse": {
      const attack = raisedCosineAttack(local, 0.005);
      const body = Math.exp(-local * 9.2)
        * (0.84 * Math.sin(phase) + 0.08 * Math.sin(phase * 1.0014) + 0.08 * Math.sin(phase * 0.9986));
      const h2 = 0.24 * Math.exp(-local * 14) * Math.sin(phase * 2);
      const h3 = 0.07 * Math.exp(-local * 24) * Math.sin(phase * 3);
      const mallet = 0.06 * Math.exp(-local * 75) * Math.sin(phase * 4);
      return attack * warmthTilt * (body + h2 + h3 + mallet);
    }
    case "marimba": {
      const attack = raisedCosineAttack(local, 0.006);
      const body = Math.exp(-local * 8.5)
        * (0.86 * Math.sin(phase) + 0.07 * Math.sin(phase * 1.0013) + 0.07 * Math.sin(phase * 0.9987));
      const h2 = 0.22 * Math.exp(-local * 15) * Math.sin(phase * 2);
      const h3 = 0.05 * Math.exp(-local * 26) * Math.sin(phase * 3);
      const mallet = 0.07 * Math.exp(-local * 75) * Math.sin(phase * 4);
      return attack * warmthTilt * (body + h2 + h3 + mallet);
    }
    case "bell": {
      const attack = raisedCosineAttack(local, 0.007);
      const body = Math.exp(-local * 6.5)
        * (0.82 * Math.sin(phase) + 0.09 * Math.sin(phase * 1.0016) + 0.09 * Math.sin(phase * 0.9984));
      const h2 = 0.26 * Math.exp(-local * 11) * Math.sin(phase * 2);
      const h3 = 0.08 * Math.exp(-local * 18) * Math.sin(phase * 3);
      const shimmer = 0.03 * Math.exp(-local * 32) * Math.sin(phase * 4);
      return attack * warmthTilt * (body + h2 + h3 + shimmer);
    }
    case "chime": {
      const attack = raisedCosineAttack(local, 0.006);
      const body = Math.exp(-local * 8.0)
        * (0.84 * Math.sin(phase) + 0.08 * Math.sin(phase * 1.0015) + 0.08 * Math.sin(phase * 0.9985));
      const h2 = 0.25 * Math.exp(-local * 13) * Math.sin(phase * 2);
      const h3 = 0.09 * Math.exp(-local * 21) * Math.sin(phase * 3);
      const shimmer = 0.035 * Math.exp(-local * 36) * Math.sin(phase * 4);
      return attack * warmthTilt * (body + h2 + h3 + shimmer);
    }
  }
}

function synthesizeCuePcm(spec: SoundCueSpec): Uint8Array {
  const leadSamples = Math.round(SAMPLE_RATE * LEAD_IN_SEC);
  const activeSamplesCount = Math.max(1, Math.round(SAMPLE_RATE * spec.durationSec));
  const tailSamples = Math.round(SAMPLE_RATE * TAIL_PAD_SEC);
  const noteCount = Math.max(1, spec.notesHz.length);
  const noteScale = 1 / Math.sqrt(noteCount);
  const targetPeak = spec.targetPeak ?? 0.83;

  const fadeOutSamples = Math.min(
    Math.round(SAMPLE_RATE * 0.14),
    Math.max(1, Math.round(activeSamplesCount * 0.38)),
  );

  const active = new Float32Array(activeSamplesCount);
  let peak = 0;

  for (let i = 0; i < activeSamplesCount; i++) {
    const t = i / SAMPLE_RATE;
    let mixed = 0;
    for (let n = 0; n < spec.notesHz.length; n++) {
      const local = t - n * spec.noteOffsetSec;
      if (local < 0) continue;
      mixed += renderVoiceSample(spec.timbre, local, spec.notesHz[n]!);
    }

    let sample = Math.tanh(mixed * noteScale * SOFT_SAT_DRIVE) / SOFT_SAT_NORM;
    const remaining = activeSamplesCount - 1 - i;
    if (remaining < fadeOutSamples) {
      const u = (fadeOutSamples - remaining) / fadeOutSamples;
      sample *= Math.pow(0.5 * (1 + Math.cos(Math.PI * u)), 1.5);
    }
    active[i] = sample;
    const abs = Math.abs(sample);
    if (abs > peak) peak = abs;
  }

  if (peak > 1e-6) {
    const scale = targetPeak / peak;
    for (let i = 0; i < activeSamplesCount; i++) {
      active[i] = active[i]! * scale;
    }
  }

  return encodePcm16MonoWav(SAMPLE_RATE, active, leadSamples, tailSamples);
}

/** Lazily synthesizes and caches a 48 kHz 16-bit mono PCM WAV for a DangoFBT sound cue. */
export function synthesizeSoundCue(key: SoundCueKey): Uint8Array {
  let wav = synthesizedCueCache.get(key);
  if (!wav) {
    wav = synthesizeCuePcm(SOUND_CUES[key]);
    synthesizedCueCache.set(key, wav);
  }
  return wav;
}

/** Synthesizes a short 48 kHz 16-bit mono PCM WAV xylophone triad without WebAudio. */
export function synthesizeXylophoneWav(frequenciesHz: readonly number[], durationSec = 0.32): Uint8Array {
  const activeSec = Math.max(0.05, durationSec);
  const noteOffsetSec = frequenciesHz.length > 1
    ? Math.min(0.055, activeSec / (frequenciesHz.length + 1))
    : 0;
  return synthesizeCuePcm({
    notesHz: frequenciesHz,
    durationSec: activeSec,
    noteOffsetSec,
    timbre: "marimba",
    targetPeak: 0.82,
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
  preload(): void;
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
    case "yawClick1":
    case "yawClick2":
    case "yawClick3":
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
    case "yawInit":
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

/** Native `Sound` cache honoring `resetSounds`, `resetVolumePercent`, custom slot overrides, and eager preloading. */
export function createAudioController(settings: AudioFeedbackSettings): DangoFbtAudioController {
  const soundApi = settings.soundApi ?? Sound;
  const loaded = new Map<string, SoundHandle>();
  const loading = new Map<string, Promise<SoundHandle | null>>();
  const slotGenerations = new Map<string, number>();
  const customAbsent = new Set<CustomSoundSlot>();
  const slotReads = new Map<CustomSoundSlot, Promise<Uint8Array | null>>();
  let availablePromise: Promise<boolean> | null = null;
  let warmedUp = false;
  let tapIndex = 0;
  let disposed = false;

  const generationOf = (id: string) => slotGenerations.get(id) ?? 0;

  async function isAvailable(): Promise<boolean> {
    if (disposed) return false;
    availablePromise ??= soundApi.available().catch(() => false);
    return availablePromise;
  }

  function readCustomSlot(slot: CustomSoundSlot): Promise<Uint8Array | null> {
    if (!settings.readCustomSound || customAbsent.has(slot)) {
      return Promise.resolve(null);
    }
    const cacheId = `slot:${slot}`;
    const slotGen = generationOf(cacheId);
    const inflight = slotReads.get(slot);
    if (inflight) return inflight;

    let task!: Promise<Uint8Array | null>;
    task = Promise.resolve()
      .then(() => settings.readCustomSound!(slot))
      .catch(() => null)
      .then((bytes) => {
        const normalized = bytes ?? null;
        if (!disposed && generationOf(cacheId) === slotGen) {
          if (normalized !== null) customAbsent.delete(slot);
          else customAbsent.add(slot);
        }
        return normalized;
      })
      .finally(() => {
        if (slotReads.get(slot) === task) slotReads.delete(slot);
      });
    slotReads.set(slot, task);
    return task;
  }

  async function loadCached(
    id: string,
    resolveSource: () => Promise<string | Uint8Array> | string | Uint8Array,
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
        const source = await resolveSource();
        if (disposed || generationOf(id) !== gen || !source) return null;
        const sound = await soundApi.load(source);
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
    void loadCached(id, resolveSource).then((sound) => {
      if (sound && !disposed && generationOf(id) === gen && (ignoreEnabled || settings.enabled())) {
        const currentVolume = perceptualVolume(settings.volumePercent());
        if (currentVolume > 0) {
          try { sound.play({ volume: currentVolume }); } catch { /* ignore */ }
        }
      }
    });
  }

  function playCue(key: SoundCueKey, ignoreEnabled = false) {
    if (disposed || (!ignoreEnabled && !settings.enabled())) return;
    const volume = perceptualVolume(settings.volumePercent());
    if (volume <= 0) return;

    const slot = slotForCue(key);
    const fallback = () => synthesizeSoundCue(key);
    if (!slot || !settings.readCustomSound || customAbsent.has(slot)) {
      playSource(key, fallback, ignoreEnabled);
      return;
    }

    const cacheId = `slot:${slot}`;
    const cachedCustom = loaded.get(cacheId);
    if (cachedCustom) {
      try { cachedCustom.play({ volume }); } catch { /* ignore */ }
      return;
    }

    const slotGen = generationOf(cacheId);
    void readCustomSlot(slot).then(async (customBytes) => {
      if (disposed || generationOf(cacheId) !== slotGen || (!ignoreEnabled && !settings.enabled())) return;
      if (customBytes !== null) {
        const sound = await loadCached(cacheId, () => customBytes);
        if (disposed || generationOf(cacheId) !== slotGen || (!ignoreEnabled && !settings.enabled())) return;
        if (sound) {
          const currentVolume = perceptualVolume(settings.volumePercent());
          if (currentVolume > 0) {
            try { sound.play({ volume: currentVolume }); } catch { /* ignore */ }
          }
          return;
        }
      }
      playSource(key, fallback, ignoreEnabled);
    });
  }

  function playCustomSlotIfConfigured(slot: CustomSoundSlot) {
    if (disposed || !settings.enabled() || !settings.readCustomSound || customAbsent.has(slot)) return;
    const volume = perceptualVolume(settings.volumePercent());
    if (volume <= 0) return;

    const cacheId = `slot:${slot}`;
    const cached = loaded.get(cacheId);
    if (cached) {
      try { cached.play({ volume }); } catch { /* ignore */ }
      return;
    }

    const slotGen = generationOf(cacheId);
    void readCustomSlot(slot).then((customBytes) => {
      if (disposed || !settings.enabled() || generationOf(cacheId) !== slotGen || customBytes === null) return;
      playSource(cacheId, () => customBytes, false);
    });
  }

  function preloadCue(key: SoundCueKey) {
    if (disposed) return;
    const slot = slotForCue(key);
    const fallback = () => synthesizeSoundCue(key);
    if (!slot || !settings.readCustomSound || customAbsent.has(slot)) {
      void loadCached(key, fallback);
      return;
    }

    const cacheId = `slot:${slot}`;
    if (loaded.has(cacheId)) return;

    const slotGen = generationOf(cacheId);
    void readCustomSlot(slot).then(async (customBytes) => {
      if (disposed || generationOf(cacheId) !== slotGen) return;
      if (customBytes !== null) {
        const sound = await loadCached(cacheId, () => customBytes);
        if (sound || disposed || generationOf(cacheId) !== slotGen) return;
      }
      void loadCached(key, fallback);
    });
  }

  function preloadCustomSlotIfConfigured(slot: CustomSoundSlot) {
    if (disposed || !settings.readCustomSound || customAbsent.has(slot)) return;
    const cacheId = `slot:${slot}`;
    if (loaded.has(cacheId)) return;
    const slotGen = generationOf(cacheId);
    void readCustomSlot(slot).then((customBytes) => {
      if (disposed || generationOf(cacheId) !== slotGen || customBytes === null) return;
      void loadCached(cacheId, () => customBytes);
    });
  }

  function warmupEngine() {
    if (disposed || warmedUp) return;
    warmedUp = true;
    void loadCached("__warmup__", getWarmupSilenceWav).then((sound) => {
      if (sound && !disposed && settings.enabled()) {
        try { sound.play({ volume: 0 }); } catch { /* ignore */ }
      }
    });
  }

  function preload() {
    if (disposed || !settings.enabled()) return;
    warmupEngine();
    for (const key of SOUND_CUE_KEYS) {
      preloadCue(key);
    }
  }

  function invalidateSlot(slot: CustomSoundSlot) {
    customAbsent.delete(slot);
    slotReads.delete(slot);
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
    preload,
    playResetInit(kind) {
      const seq = RESET_CUES[kind];
      playCue(seq.init);
      if (!disposed && settings.enabled() && perceptualVolume(settings.volumePercent()) > 0) {
        for (const tick of seq.ticks) preloadCue(tick);
        preloadCue(seq.end);
        if (seq.layerCustomChime) preloadCustomSlotIfConfigured("chime");
      }
    },
    playResetTick(kind, second) {
      if (second < 1) return;
      const ticks = RESET_CUES[kind].ticks;
      const cycle = ticks.length * 2 - 2;
      const pos = (second - 1) % cycle;
      const index = pos < ticks.length ? pos : cycle - pos;
      playCue(ticks[index]!);
    },
    playResetEnd(kind) {
      const seq = RESET_CUES[kind];
      playCue(seq.end);
      if (seq.layerCustomChime) playCustomSlotIfConfigured("chime");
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
      for (const id of new Set([...loaded.keys(), ...loading.keys(), ...slotGenerations.keys()])) {
        slotGenerations.set(id, generationOf(id) + 1);
      }
      for (const sound of loaded.values()) {
        try { sound.dispose(); } catch { /* ignore */ }
      }
      loaded.clear();
      loading.clear();
      slotReads.clear();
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
