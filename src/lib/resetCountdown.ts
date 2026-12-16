import { cleanup, effect, signal, untracked } from "nsh";
import type { ResetSoundType } from "../desktop/audio";
import type { Translate } from "../store/types";

export function formatResetError(t: Translate, kind: string, cause: unknown): string {
  const raw = cause instanceof Error ? cause.message : String(cause);
  if (raw.includes("full reset required")) {
    return t(kind === "Yaw" ? "reset-error-yaw-need_full_reset" : "reset-error-mounting-need_full_reset");
  }
  if (raw.includes("no active trackers")) return t("reset-error-no_trackers");
  if (raw.includes("positional head tracker required")) return t("reset-error-need_positional_head");
  return raw;
}

export interface ResetCountdownAudio {
  playResetInit(kind: ResetSoundType): void;
  playResetTick(kind: ResetSoundType, second: number): void;
}

export type ResetDelaysMs = Partial<Record<"full" | "yaw" | "mounting", number>>;

// The tracker tap/button delay belongs to the device action, not the on-screen pose timer.
export const MOUNTING_COUNTDOWN_MS = 3_000;

export interface ActiveCountdown<K extends string> {
  readonly kind: K;
  readonly secondsLeft: number;
  readonly durationMs: number;
}

/**
 * Shared 1-second countdown controller for reset and mounting buttons.
 * Pressing the same kind again cancels the active countdown; unmounting cleans up the timer.
 */
export function createResetCountdown<K extends string>(available?: (kind: K) => boolean) {
  const counting = signal<ActiveCountdown<K> | null>(null);
  let timer: number | undefined;
  let disposed = false;

  function cancel() {
    if (timer === undefined) return;
    clearTimeout(timer);
    timer = undefined;
    counting.set(null);
  }

  if (available) {
    effect(() => {
      const active = counting();
      if (active && !available(active.kind)) untracked(cancel);
    });
  }

  cleanup(() => {
    disposed = true;
    clearTimeout(timer);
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
    const durationMs = Math.max(0, delayMs);
    if (durationMs <= 0) {
      onComplete();
      return true;
    }
    const totalSeconds = Math.ceil(durationMs / 1000);
    const deadline = performance.now() + durationMs;
    if (options?.soundType) options.audio?.playResetInit(options.soundType);
    function tick() {
      if (disposed) return;
      const remaining = deadline - performance.now();
      if (remaining <= 0) {
        cancel();
        onComplete();
        return;
      }
      const secondsLeft = Math.ceil(remaining / 1000);
      timer = setTimeout(tick, remaining - (secondsLeft - 1) * 1000);
      if (counting()?.secondsLeft === secondsLeft) return;
      if (secondsLeft < totalSeconds && options?.soundType) {
        options.audio?.playResetTick(options.soundType, totalSeconds - secondsLeft);
      }
      counting.set({ kind, secondsLeft, durationMs });
    }
    tick();
    return true;
  }

  return { counting, start, cancel };
}
