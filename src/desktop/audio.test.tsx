import { expect, test } from "nsh/test";
import {
  createAudioController,
  CUSTOM_SOUND_SLOTS,
  perceptualVolume,
  resetSoundTypeOf,
  SOUND_CUE_KEYS,
  synthesizeSoundCue,
  synthesizeXylophoneWav,
  type CustomSoundSlot,
  type SoundCueKey,
  type SoundHandle,
} from "./audio";

function decodePcm16MonoWav(wav: Uint8Array) {
  const ascii = (offset: number, len: number) =>
    String.fromCharCode(...wav.slice(offset, offset + len));
  const view = new DataView(wav.buffer, wav.byteOffset, wav.byteLength);
  const sampleRate = view.getUint32(24, true);
  const dataSize = view.getUint32(40, true);
  const numSamples = dataSize / 2;
  const samples = new Float32Array(numSamples);
  for (let i = 0; i < numSamples; i++) {
    samples[i] = view.getInt16(44 + i * 2, true) / 32_767;
  }
  return {
    riff: ascii(0, 4),
    wave: ascii(8, 4),
    fmt: ascii(12, 4),
    data: ascii(36, 4),
    audioFormat: view.getUint16(20, true),
    channels: view.getUint16(22, true),
    sampleRate,
    byteRate: view.getUint32(28, true),
    blockAlign: view.getUint16(32, true),
    bitsPerSample: view.getUint16(34, true),
    dataSize,
    samples,
  };
}

function measureWavMetrics(wav: Uint8Array) {
  const parsed = decodePcm16MonoWav(wav);
  const { samples, sampleRate } = parsed;
  const n = samples.length;

  let leadingZeroSamples = 0;
  while (leadingZeroSamples < n && samples[leadingZeroSamples] === 0) {
    leadingZeroSamples += 1;
  }

  let trailingZeroSamples = 0;
  while (trailingZeroSamples < n && samples[n - 1 - trailingZeroSamples] === 0) {
    trailingZeroSamples += 1;
  }

  const activeStart = leadingZeroSamples;
  const activeEnd = Math.max(activeStart, n - trailingZeroSamples);
  let peak = 0;
  let sumSq = 0;
  let energyAfter50ms = 0;
  const threshold50ms = activeStart + Math.round(sampleRate * 0.05);
  let lastAudibleIdx = activeStart;

  for (let i = activeStart; i < activeEnd; i++) {
    const abs = Math.abs(samples[i]!);
    if (abs > peak) peak = abs;
    const sq = abs * abs;
    sumSq += sq;
    if (i >= threshold50ms) energyAfter50ms += sq;
    if (abs > 0.01) lastAudibleIdx = i; // > -40 dBFS
  }

  const activeLen = Math.max(1, activeEnd - activeStart);
  const activeRms = Math.sqrt(sumSq / activeLen);
  const activeRmsDb = 20 * Math.log10(Math.max(activeRms, 1e-9));
  const audibleSustainMs = ((lastAudibleIdx - activeStart) / sampleRate) * 1000;
  const energyRatioAfter50ms = sumSq > 0 ? energyAfter50ms / sumSq : 0;

  const padStart = Math.max(activeStart, n - Math.round(sampleRate * 0.05));
  const tailWindowStart = Math.max(activeStart, padStart - Math.round(sampleRate * 0.01));
  let tailEndMax = 0;
  for (let i = tailWindowStart; i < padStart; i++) {
    tailEndMax = Math.max(tailEndMax, Math.abs(samples[i]!));
  }
  const tailEndDb = 20 * Math.log10(Math.max(tailEndMax, 1e-9));

  return {
    ...parsed,
    leadingSilenceMs: (leadingZeroSamples / sampleRate) * 1000,
    trailingSilenceMs: (trailingZeroSamples / sampleRate) * 1000,
    peak,
    activeRms,
    activeRmsDb,
    audibleSustainMs,
    energyRatioAfter50ms,
    tailEndDb,
  };
}

test("audio helpers match perceptual volume curve, 48 kHz padded WAV header, and reset mapping", () => {
  expect(perceptualVolume(0)).toBe(0);
  expect(perceptualVolume(-10)).toBe(0);
  expect(perceptualVolume(100)).toBe(1);
  const mid = perceptualVolume(50);
  expect(mid).toBeGreaterThan(0.18);
  expect(mid).toBeLessThan(0.25);

  const wav = synthesizeXylophoneWav([220, 330, 440], 0.1);
  const metrics = measureWavMetrics(wav);
  expect(metrics.riff).toBe("RIFF");
  expect(metrics.wave).toBe("WAVE");
  expect(metrics.fmt).toBe("fmt ");
  expect(metrics.data).toBe("data");
  expect(metrics.audioFormat).toBe(1); // PCM
  expect(metrics.channels).toBe(1); // mono
  expect(metrics.sampleRate).toBe(48_000);
  expect(metrics.byteRate).toBe(48_000 * 2);
  expect(metrics.blockAlign).toBe(2);
  expect(metrics.bitsPerSample).toBe(16);
  expect(wav.byteLength).toBe(44 + metrics.dataSize);
  expect(metrics.leadingSilenceMs).toBeGreaterThanOrEqual(10);
  expect(metrics.trailingSilenceMs).toBeGreaterThanOrEqual(40);
  expect(metrics.peak).toBeGreaterThan(0.7);
  expect(metrics.peak).toBeLessThan(0.92);

  expect(resetSoundTypeOf({ kind: "Full" })).toBe("full");
  expect(resetSoundTypeOf({ kind: "Yaw" })).toBe("yaw");
  expect(resetSoundTypeOf({ kind: "MountingPose" })).toBe("mounting");
  expect(resetSoundTypeOf({ kind: "MountingStep" })).toBeNull();
  expect(resetSoundTypeOf({ kind: "ClearMounting" })).toBeNull();
});

test("built-in cues synthesize 48 kHz anti-clipped PCM WAVs with balanced audible countdown ticks", () => {
  expect(CUSTOM_SOUND_SLOTS).toContain("chime");
  expect((CUSTOM_SOUND_SLOTS as readonly string[])).not.toContain("mew");

  const byKey = new Map<SoundCueKey, ReturnType<typeof measureWavMetrics>>();
  for (const key of SOUND_CUE_KEYS) {
    const wav = synthesizeSoundCue(key);
    const m = measureWavMetrics(wav);
    byKey.set(key, m);

    expect(m.riff).toBe("RIFF");
    expect(m.wave).toBe("WAVE");
    expect(m.audioFormat).toBe(1);
    expect(m.channels).toBe(1);
    expect(m.sampleRate).toBe(48_000);
    expect(m.bitsPerSample).toBe(16);
    expect(wav.byteLength).toBe(44 + m.dataSize);
    expect(m.leadingSilenceMs).toBeGreaterThanOrEqual(10);
    expect(m.trailingSilenceMs).toBeGreaterThanOrEqual(40);
    expect(m.tailEndDb).toBeLessThan(-54);
    expect(m.peak).toBeGreaterThan(0.75);
    expect(m.peak).toBeLessThan(0.92);
    expect(synthesizeSoundCue(key)).toBe(wav);
  }

  const tickGroups: readonly {
    ticks: readonly SoundCueKey[];
    init: ReturnType<typeof measureWavMetrics>;
    end: ReturnType<typeof measureWavMetrics>;
  }[] = [
    { ticks: ["fullClick1", "fullClick2", "fullClick3"], init: byKey.get("fullInit")!, end: byKey.get("fullEnd")! },
    { ticks: ["yawClick1", "yawClick2", "yawClick3"], init: byKey.get("yawInit")!, end: byKey.get("yawEnd")! },
    { ticks: ["mountClick1", "mountClick2", "mountClick3"], init: byKey.get("mountInit")!, end: byKey.get("mountEnd")! },
  ];
  for (const group of tickGroups) {
    for (const tickKey of group.ticks) {
      const tick = byKey.get(tickKey)!;
      expect(tick.audibleSustainMs).toBeGreaterThanOrEqual(120);
      expect(tick.energyRatioAfter50ms).toBeGreaterThan(0.25);
      expect(Math.abs(tick.activeRmsDb - group.end.activeRmsDb)).toBeLessThan(6);
      expect(Math.abs(tick.activeRmsDb - group.init.activeRmsDb)).toBeLessThan(6);
    }
  }
});

test("playResetEnd avoids built-in chime collision while preserving custom chime and chime preview", async () => {
  const customChimeWav = synthesizeXylophoneWav([880, 1108.73], 0.12);
  let customChimeBytes: Uint8Array | null = null;
  const playedSources: (string | Uint8Array)[] = [];

  const controller = createAudioController({
    enabled: () => true,
    volumePercent: () => 50,
    readCustomSound: (slot) => (slot === "chime" ? customChimeBytes : null),
    soundApi: {
      available: async () => true,
      load: async (source) => ({
        play: () => {
          playedSources.push(source);
        },
        dispose: () => {},
      }),
    },
  });

  // Without a custom chime, full/mounting reset end plays only fullEnd/mountEnd (no built-in chime layer).
  controller.playResetEnd("full");
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(playedSources.length).toBe(1);
  expect(playedSources[0]).toBe(synthesizeSoundCue("fullEnd"));

  controller.playResetEnd("mounting");
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(playedSources.length).toBe(2);
  expect(playedSources[1]).toBe(synthesizeSoundCue("mountEnd"));

  // Previewing the chime slot still plays built-in chime when no custom override exists.
  controller.previewSlot("chime");
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(playedSources.length).toBe(3);
  expect(playedSources[2]).toBe(synthesizeSoundCue("chime"));

  // Configuring a custom chime and invalidating the slot layers custom chime on full/mounting reset end.
  customChimeBytes = customChimeWav;
  controller.invalidateSlot("chime");
  controller.playResetEnd("full");
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(playedSources.length).toBe(5);
  expect(playedSources[3]).toBe(synthesizeSoundCue("fullEnd"));
  expect(playedSources[4]).toBe(customChimeWav);

  // Removing custom chime and invalidating restores single-cue reset end without built-in chime.
  customChimeBytes = null;
  controller.invalidateSlot("chime");
  controller.playResetEnd("full");
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(playedSources.length).toBe(6);
  expect(playedSources[5]).toBe(synthesizeSoundCue("fullEnd"));

  controller.dispose();
});

test("preload warms audio once when enabled, caches cues for synchronous playback, and deduplicates slot reads", async () => {
  let enabled = false;
  let loadCount = 0;
  const readCounts = new Map<CustomSoundSlot, number>();
  const playEvents: { source: string | Uint8Array; volume: number }[] = [];

  const controller = createAudioController({
    enabled: () => enabled,
    volumePercent: () => 50,
    readCustomSound: async (slot) => {
      readCounts.set(slot, (readCounts.get(slot) ?? 0) + 1);
      await new Promise((resolve) => setTimeout(resolve, 2));
      return null;
    },
    soundApi: {
      available: async () => true,
      load: async (source) => {
        loadCount += 1;
        return {
          play: (opts) => {
            playEvents.push({ source, volume: opts?.volume ?? 1 });
          },
          dispose: () => {},
        };
      },
    },
  });

  // Disabled preload must not open audio output or read slots.
  controller.preload();
  await new Promise((resolve) => setTimeout(resolve, 15));
  expect(loadCount).toBe(0);
  expect(playEvents.length).toBe(0);
  expect(readCounts.size).toBe(0);

  // Enabling sounds and preloading warms up once at volume 0 and preloads all built-in cues.
  enabled = true;
  controller.preload();
  controller.preload(); // Idempotent across repeated calls.
  await new Promise((resolve) => setTimeout(resolve, 25));

  expect(playEvents.length).toBe(1);
  expect(playEvents[0]!.volume).toBe(0);
  expect(loadCount).toBe(1 + SOUND_CUE_KEYS.length); // warmup + all built-in cues
  // Concurrent ticks sharing the "countdown" slot must deduplicate to a single readCustomSound call.
  expect(readCounts.get("countdown")).toBe(1);

  const loadsAfterPreload = loadCount;
  const playsBeforeReset = playEvents.length;

  // Full reset sequence plays synchronously with zero additional soundApi.load calls.
  controller.playResetInit("full");
  controller.playResetTick("full", 1);
  controller.playResetTick("full", 2);
  controller.playResetEnd("full");

  expect(loadCount).toBe(loadsAfterPreload);
  expect(playEvents.length).toBe(playsBeforeReset + 4);
  expect(playEvents.slice(playsBeforeReset).map((e) => e.source)).toEqual([
    synthesizeSoundCue("fullInit"),
    synthesizeSoundCue("fullClick1"),
    synthesizeSoundCue("fullClick2"),
    synthesizeSoundCue("fullEnd"),
  ]);
  for (const event of playEvents.slice(playsBeforeReset)) {
    expect(event.volume).toBe(perceptualVolume(50));
  }

  controller.dispose();
});

test("playResetInit preloads countdown ticks and end cue in background when preload was not called", async () => {
  let loadCount = 0;
  const readCounts = new Map<CustomSoundSlot, number>();
  const playedSources: (string | Uint8Array)[] = [];

  const controller = createAudioController({
    enabled: () => true,
    volumePercent: () => 60,
    readCustomSound: async (slot) => {
      readCounts.set(slot, (readCounts.get(slot) ?? 0) + 1);
      return null;
    },
    soundApi: {
      available: async () => true,
      load: async (source) => {
        loadCount += 1;
        return {
          play: () => {
            playedSources.push(source);
          },
          dispose: () => {},
        };
      },
    },
  });

  controller.playResetInit("full");
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(playedSources).toEqual([synthesizeSoundCue("fullInit")]);
  expect(readCounts.get("countdown")).toBe(1);

  const loadsAfterInit = loadCount;
  // Ticks and end cue are already decoded in cache and fire synchronously without calling load again.
  controller.playResetTick("full", 1);
  controller.playResetTick("full", 2);
  controller.playResetEnd("full");
  expect(loadCount).toBe(loadsAfterInit);
  expect(playedSources).toEqual([
    synthesizeSoundCue("fullInit"),
    synthesizeSoundCue("fullClick1"),
    synthesizeSoundCue("fullClick2"),
    synthesizeSoundCue("fullEnd"),
  ]);

  controller.dispose();
});

test("playResetInit and playResetTick emit yaw cues, preload ticks and end cue, and honor custom countdown override", async () => {
  const customCountdownWav = synthesizeXylophoneWav([523.25], 0.14);
  let customCountdownBytes: Uint8Array | null = null;
  let loadCount = 0;
  const readCounts = new Map<CustomSoundSlot, number>();
  const playedSources: (string | Uint8Array)[] = [];

  const controller = createAudioController({
    enabled: () => true,
    volumePercent: () => 60,
    readCustomSound: async (slot) => {
      readCounts.set(slot, (readCounts.get(slot) ?? 0) + 1);
      return slot === "countdown" ? customCountdownBytes : null;
    },
    soundApi: {
      available: async () => true,
      load: async (source) => {
        loadCount += 1;
        return {
          play: () => {
            playedSources.push(source);
          },
          dispose: () => {},
        };
      },
    },
  });

  controller.playResetInit("yaw");
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(playedSources).toEqual([synthesizeSoundCue("yawInit")]);
  expect(readCounts.get("countdown")).toBe(1);

  const loadsAfterInit = loadCount;
  controller.playResetTick("yaw", 1);
  controller.playResetTick("yaw", 2);
  controller.playResetTick("yaw", 3);
  controller.playResetEnd("yaw");
  expect(loadCount).toBe(loadsAfterInit);
  expect(playedSources).toEqual([
    synthesizeSoundCue("yawInit"),
    synthesizeSoundCue("yawClick1"),
    synthesizeSoundCue("yawClick2"),
    synthesizeSoundCue("yawClick3"),
    synthesizeSoundCue("yawEnd"),
  ]);
  expect(new Set(playedSources.slice(1, 4)).size).toBe(3);

  // Configuring a custom countdown override replaces yaw ticks while preserving yawInit and yawEnd.
  customCountdownBytes = customCountdownWav;
  controller.invalidateSlot("countdown");
  playedSources.length = 0;
  controller.playResetInit("yaw");
  await new Promise((resolve) => setTimeout(resolve, 20));
  controller.playResetTick("yaw", 1);
  controller.playResetTick("yaw", 2);
  controller.playResetEnd("yaw");
  expect(playedSources).toEqual([
    synthesizeSoundCue("yawInit"),
    customCountdownWav,
    customCountdownWav,
    synthesizeSoundCue("yawEnd"),
  ]);

  controller.dispose();
});

test("audio invalidateSlot disposes stale load, readCustomSound errors fall back, and default countdown clicks stay distinct", async () => {
  function deferred<T>() {
    let resolve!: (value: T) => void;
    const promise = new Promise<T>((res) => {
      resolve = res;
    });
    return { promise, resolve };
  }

  const firstLoadDeferred = deferred<SoundHandle>();
  const firstLoadStarted = deferred<void>();
  let stalePlayed = 0;
  let staleDisposed = 0;
  let fallbackPlayed = 0;
  let throwRead = false;
  let nullRead = false;
  const loadedSources: (string | Uint8Array)[] = [];
  const defaultPlays: (string | Uint8Array)[] = [];

  const controller = createAudioController({
    enabled: () => true,
    volumePercent: () => 80,
    readCustomSound: () => {
      if (throwRead) throw new Error("disk read failure");
      if (nullRead) return null;
      return new Uint8Array([1, 2, 3, 4]);
    },
    soundApi: {
      available: async () => true,
      load: (source) => {
        loadedSources.push(source);
        if (loadedSources.length === 1) {
          firstLoadStarted.resolve();
          return firstLoadDeferred.promise;
        }
        if (source instanceof Uint8Array && source.length < 44) {
          return Promise.reject(new Error("corrupt custom wav"));
        }
        return Promise.resolve({
          play: () => {
            fallbackPlayed += 1;
            defaultPlays.push(source);
          },
          dispose: () => {},
        });
      },
    },
  });

  controller.previewSlot("full-reset");
  await firstLoadStarted.promise;

  // Invalidate while first Sound.load is still pending; stale handle must be disposed and never played.
  controller.invalidateSlot("full-reset");
  firstLoadDeferred.resolve({
    play: () => { stalePlayed += 1; },
    dispose: () => { staleDisposed += 1; },
  });
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(staleDisposed).toBe(1);
  expect(stalePlayed).toBe(0);

  // Subsequent preview sees custom bytes fail decode and falls back to built-in asset path.
  controller.previewSlot("full-reset");
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(fallbackPlayed).toBe(1);

  // readCustomSound throwing must also fall back to the built-in asset rather than staying silent.
  controller.invalidateSlot("yaw-reset");
  throwRead = true;
  controller.previewSlot("yaw-reset");
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(fallbackPlayed).toBe(2);

  // When countdown has no custom override, each click loads & plays its own asset rather than collapsing.
  throwRead = false;
  nullRead = true;
  controller.playResetTick("full", 1);
  await new Promise((resolve) => setTimeout(resolve, 10));
  controller.playResetTick("full", 2);
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(fallbackPlayed).toBe(4);
  expect(new Set(defaultPlays.slice(-2)).size).toBe(2);
  controller.dispose();
});
