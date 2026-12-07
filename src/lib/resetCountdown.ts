import { cleanup, signal } from "nsh";
import type { ResetSoundType } from "../desktop/audio";

export interface ResetCountdownAudio {
  playResetInit(kind: ResetSoundType): void;
  playResetTick(kind: ResetSoundType, second: number): void;
}

export type ResetDelaysMs = Partial<Record<"full" | "yaw" | "mounting", number>>;

export interface ActiveCountdown<K extends string> {
  readonly kind: K;
  readonly secondsLeft: number;
  readonly durationMs: number;
}

/**
 * Shared 1-second countdown controller for reset and mounting buttons.
 * Pressing the same kind again cancels the active countdown; unmounting cleans up the timer.
 */
export function createResetCountdown<K extends string>() {
  const counting = signal<ActiveCountdown<K> | null>(null);
  let timer: ReturnType<typeof setInterval> | null = null;
  let disposed = false;

  function cancel() {
    if (timer !== null) {
      clearInterval(timer);
      timer = null;
    }
    counting.set(null);
  }

  cleanup(() => {
    disposed = true;
    cancel();
  });

  function start(
    kind: K,
    delayMs: number,
    onComplete: () => void,
    options?: { audio?: ResetCountdownAudio; soundType?: ResetSoundType | null },
  ): boolean {
    if (counting()?.kind === kind) {
      cancel();
      return false;
    }
    cancel();
    const ms = Math.max(0, delayMs);
    if (ms <= 0) {
      onComplete();
      return true;
    }
    const totalSeconds = Math.max(1, Math.ceil(ms / 1000));
    const durationMs = totalSeconds * 1000;
    counting.set({ kind, secondsLeft: totalSeconds, durationMs });
    if (options?.soundType) options.audio?.playResetInit(options.soundType);
    let elapsedSec = 0;
    timer = setInterval(() => {
      if (disposed) {
        cancel();
        return;
      }
      elapsedSec += 1;
      const remainingSec = totalSeconds - elapsedSec;
      if (remainingSec > 0) {
        if (options?.soundType) options.audio?.playResetTick(options.soundType, elapsedSec);
        counting.set({ kind, secondsLeft: remainingSec, durationMs });
      } else {
        cancel();
        onComplete();
      }
    }, 1000);
    return true;
  }

  return { counting, start, cancel };
}
