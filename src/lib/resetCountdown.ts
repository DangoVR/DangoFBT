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

// Tracker tap/button delays belong to device actions, not on-screen reset timers.
export const FULL_COUNTDOWN_MS = 3_000;
export const YAW_COUNTDOWN_MS = 2_000;
export const MOUNTING_COUNTDOWN_MS = 3_000;
export const MIN_COUNTDOWN_TICK_TO_END_MS = 500;
const TIMER_EPSILON_MS = 1e-6;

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
  let audioTimer: number | undefined;
  let runId = 0;
  let disposed = false;

  function clearTimers() {
    runId += 1;
    if (timer !== undefined) {
      clearTimeout(timer);
      timer = undefined;
    }
    if (audioTimer !== undefined) {
      clearTimeout(audioTimer);
      audioTimer = undefined;
    }
  }

  function cancel() {
    clearTimers();
    if (untracked(counting) !== null) {
      counting.set(null);
    }
  }

  if (available) {
    effect(() => {
      const active = counting();
      if (active && !available(active.kind)) untracked(cancel);
    });
  }

  cleanup(() => {
    disposed = true;
    clearTimers();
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
    const startTime = performance.now();
    const deadline = startTime + durationMs;
    const run = ++runId;
    if (options?.audio && options?.soundType) {
      const audio = options.audio;
      const soundType = options.soundType;
      audio.playResetInit(soundType);
      const scheduleAudioTick = (sec: number) => {
        if (durationMs - sec * 1000 < MIN_COUNTDOWN_TICK_TO_END_MS) {
          audioTimer = undefined;
          return;
        }
        const delay = Math.max(1, Math.ceil(startTime + sec * 1000 - performance.now() - TIMER_EPSILON_MS));
        audioTimer = setTimeout(() => {
          audioTimer = undefined;
          if (disposed || run !== runId || deadline - performance.now() <= TIMER_EPSILON_MS) return;
          audio.playResetTick(soundType, sec);
          if (disposed || run !== runId) return;
          scheduleAudioTick(sec + 1);
        }, delay);
      };
      scheduleAudioTick(1);
    }
    function tick() {
      if (disposed || run !== runId) return;
      const remaining = deadline - performance.now();
      if (remaining <= TIMER_EPSILON_MS) {
        cancel();
        onComplete();
        return;
      }
      const secondsLeft = Math.ceil((remaining - TIMER_EPSILON_MS) / 1000);
      timer = setTimeout(tick, Math.max(1, Math.ceil(remaining - (secondsLeft - 1) * 1000 - TIMER_EPSILON_MS)));
      if (counting()?.secondsLeft === secondsLeft) return;
      counting.set({ kind, secondsLeft, durationMs });
    }
    tick();
    return true;
  }

  return { counting, start, cancel };
}
