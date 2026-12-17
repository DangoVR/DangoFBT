import { expect, test } from "nsh/test";
import {
  createAudioController,
  CUSTOM_SOUND_SLOTS,
  perceptualVolume,
  resetSoundTypeOf,
  SOUND_CUE_KEYS,
  synthesizeSoundCue,
  synthesizeXylophoneWav,
  type SoundHandle,
} from "./audio";

test("audio helpers match perceptual volume curve, WAV PCM header, and reset mapping", () => {
  expect(perceptualVolume(0)).toBe(0);
  expect(perceptualVolume(-10)).toBe(0);
  expect(perceptualVolume(100)).toBe(1);
  const mid = perceptualVolume(50);
  expect(mid).toBeGreaterThan(0.18);
  expect(mid).toBeLessThan(0.25);

  const wav = synthesizeXylophoneWav([220, 330, 440], 0.1);
  expect(wav.byteLength).toBe(44 + 2400 * 2);
  const ascii = (offset: number, len: number) =>
    String.fromCharCode(...wav.slice(offset, offset + len));
  expect(ascii(0, 4)).toBe("RIFF");
  expect(ascii(8, 4)).toBe("WAVE");
  expect(ascii(12, 4)).toBe("fmt ");
  expect(ascii(36, 4)).toBe("data");
  const view = new DataView(wav.buffer, wav.byteOffset, wav.byteLength);
  expect(view.getUint16(20, true)).toBe(1); // PCM
  expect(view.getUint16(22, true)).toBe(1); // mono
  expect(view.getUint32(24, true)).toBe(24_000);
  expect(view.getUint16(34, true)).toBe(16);

  expect(resetSoundTypeOf({ kind: "Full" })).toBe("full");
  expect(resetSoundTypeOf({ kind: "Yaw" })).toBe("yaw");
  expect(resetSoundTypeOf({ kind: "MountingPose" })).toBe("mounting");
  expect(resetSoundTypeOf({ kind: "MountingStep" })).toBeNull();
  expect(resetSoundTypeOf({ kind: "ClearMounting" })).toBeNull();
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

test("pure-code DangoFBT sound cues synthesize valid 24kHz PCM WAVs and expose chime custom slot", () => {
  expect(CUSTOM_SOUND_SLOTS).toContain("chime");
  expect((CUSTOM_SOUND_SLOTS as readonly string[])).not.toContain("mew");
  for (const key of SOUND_CUE_KEYS) {
    const wav = synthesizeSoundCue(key);
    expect(wav.byteLength).toBeGreaterThan(44);
    expect(String.fromCharCode(wav[0]!, wav[1]!, wav[2]!, wav[3]!)).toBe("RIFF");
    expect(String.fromCharCode(wav[8]!, wav[9]!, wav[10]!, wav[11]!)).toBe("WAVE");
    const view = new DataView(wav.buffer, wav.byteOffset, wav.byteLength);
    expect(view.getUint32(24, true)).toBe(24_000);
    expect(view.getUint16(34, true)).toBe(16);
    let peak = 0;
    for (let offset = 44; offset + 1 < wav.byteLength; offset += 2) {
      peak = Math.max(peak, Math.abs(view.getInt16(offset, true)));
    }
    expect(peak).toBeGreaterThan(1000);
    expect(synthesizeSoundCue(key)).toBe(wav);
  }
});
