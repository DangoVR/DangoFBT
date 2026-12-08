export const TOUCH_TRIGGER_PX = 150;
export const TOUCH_CAPTURE_PX = 16;
export const TOUCH_DEADZONE_PX = 14;

export const WHEEL_TRIGGER_PX = 340;
export const WHEEL_EVENT_CAP_PX = 60;
export const WHEEL_DEADZONE_PX = 40;
export const WHEEL_BURST_WINDOW_MS = 50;
export const WHEEL_BURST_CAP_PX = 95;
export const WHEEL_IDLE_RESET_MS = 380;
export const WHEEL_ENGAGED_HOLD_PX = 125;
export const WHEEL_ENGAGED_IDLE_RESET_MS = 780;
export const WHEEL_SWITCH_REARM_GAP_MS = 280;
export const MOUNT_WHEEL_COOLDOWN_MS = 550;
export const EDGE_REACH_WHEEL_COOLDOWN_MS = 380;
export const WHEEL_LINE_PX = 28;

export const PULL_MAX_OFFSET_PX = 40;

export type OverscrollDirection = "prev" | "next";

/** Returns the idle reset timeout for the current accumulated wheel pull.
 *  Small stray nudges snap back quickly, while an engaged half-wheel pull holds long enough
 *  to bridge the natural finger-reposition pause before the second wheel swipe. */
export function wheelIdleResetDelayMs(rawPx: number): number {
  return rawPx >= WHEEL_ENGAGED_HOLD_PX ? WHEEL_ENGAGED_IDLE_RESET_MS : WHEEL_IDLE_RESET_MS;
}

export function pullProgressRatio(rawPx: number, triggerPx: number, deadzonePx = 0): number {
  const effective = rawPx - deadzonePx;
  if (effective <= 0) return 0;
  const span = Math.max(1, triggerPx - deadzonePx);
  return Math.min(1, effective / span);
}

export function dampedPullOffset(rawPx: number, triggerPx: number, deadzonePx = 0): number {
  const effective = rawPx - deadzonePx;
  if (effective <= 0) return 0;
  const span = Math.max(1, triggerPx - deadzonePx);
  const normalized = effective / span;
  return Math.min(PULL_MAX_OFFSET_PX, (PULL_MAX_OFFSET_PX * normalized) / (1.2 + normalized));
}

export interface WheelOverscrollState {
  mountedAt: number;
  topReachedAt: number;
  bottomReachedAt: number;
  dir: OverscrollDirection | null;
  raw: number;
  burstWindowStartMs: number;
  burstUsedPx: number;
  awaitingIdleAfterSwitch: boolean;
  lastWheelEventAt: number;
}

export interface WheelOverscrollInput {
  readonly deltaX: number;
  readonly deltaY: number;
  readonly deltaMode: "pixels" | "points" | "lines" | "pages";
  readonly nowMs: number;
  readonly atTop: boolean;
  readonly atBottom: boolean;
  readonly hasPrev: boolean;
  readonly hasNext: boolean;
}

export type WheelOverscrollResult =
  | { readonly action: "noop"; readonly scheduleIdleReset: boolean }
  | { readonly action: "reset" }
  | { readonly action: "update"; readonly dir: OverscrollDirection; readonly raw: number; readonly offset: number; readonly scheduleIdleReset: true }
  | { readonly action: "navigate"; readonly dir: OverscrollDirection };

export function createWheelOverscrollState(
  mountedAt: number,
  awaitingIdleAfterSwitch = false,
): WheelOverscrollState {
  return {
    mountedAt,
    topReachedAt: 0,
    bottomReachedAt: 0,
    dir: null,
    raw: 0,
    burstWindowStartMs: -Infinity,
    burstUsedPx: 0,
    awaitingIdleAfterSwitch,
    lastWheelEventAt: awaitingIdleAfterSwitch ? mountedAt : 0,
  };
}

export function resetWheelOverscrollState(state: WheelOverscrollState): void {
  state.dir = null;
  state.raw = 0;
  state.burstWindowStartMs = -Infinity;
  state.burstUsedPx = 0;
}

export function stepWheelOverscroll(
  state: WheelOverscrollState,
  input: WheelOverscrollInput,
): WheelOverscrollResult {
  const rawDy = input.deltaMode === "lines" ? input.deltaY * WHEEL_LINE_PX : input.deltaY;
  if (Math.abs(rawDy) < 0.5) return { action: "noop", scheduleIdleReset: false };
  if (Math.abs(input.deltaX) > Math.abs(input.deltaY) * 1.4) {
    return { action: "noop", scheduleIdleReset: false };
  }

  if (state.awaitingIdleAfterSwitch) {
    const gap = state.lastWheelEventAt > 0
      ? input.nowMs - state.lastWheelEventAt
      : input.nowMs - state.mountedAt;
    state.lastWheelEventAt = input.nowMs;
    if (gap < WHEEL_SWITCH_REARM_GAP_MS || input.nowMs - state.mountedAt < MOUNT_WHEEL_COOLDOWN_MS) {
      return { action: "noop", scheduleIdleReset: false };
    }
    state.awaitingIdleAfterSwitch = false;
  } else {
    state.lastWheelEventAt = input.nowMs;
    if (input.nowMs - state.mountedAt < MOUNT_WHEEL_COOLDOWN_MS) {
      return { action: "noop", scheduleIdleReset: false };
    }
  }

  const dir: OverscrollDirection = rawDy < 0 ? "prev" : "next";
  const eventStep = Math.min(WHEEL_EVENT_CAP_PX, Math.abs(rawDy));

  // Scrolling opposite to an active overscroll pull smoothly unwinds it.
  if (state.dir !== null && state.dir !== dir) {
    const remaining = Math.max(0, state.raw - eventStep * 1.5);
    if (remaining <= 1) {
      resetWheelOverscrollState(state);
      return { action: "reset" };
    }
    state.raw = remaining;
    return {
      action: "update",
      dir: state.dir,
      raw: remaining,
      offset: dampedPullOffset(remaining, WHEEL_TRIGGER_PX, WHEEL_DEADZONE_PX),
      scheduleIdleReset: true,
    };
  }

  if (dir === "prev") {
    if (!input.atTop || !input.hasPrev) return { action: "noop", scheduleIdleReset: false };
    if (input.nowMs - state.topReachedAt < EDGE_REACH_WHEEL_COOLDOWN_MS) {
      return { action: "noop", scheduleIdleReset: false };
    }
  } else {
    if (!input.atBottom || !input.hasNext) return { action: "noop", scheduleIdleReset: false };
    if (input.nowMs - state.bottomReachedAt < EDGE_REACH_WHEEL_COOLDOWN_MS) {
      return { action: "noop", scheduleIdleReset: false };
    }
  }

  if (input.nowMs - state.burstWindowStartMs >= WHEEL_BURST_WINDOW_MS) {
    state.burstWindowStartMs = input.nowMs;
    state.burstUsedPx = 0;
  }
  const remainingBudget = Math.max(0, WHEEL_BURST_CAP_PX - state.burstUsedPx);
  const step = Math.min(eventStep, remainingBudget);
  if (step <= 0) {
    return { action: "noop", scheduleIdleReset: state.raw > 0 };
  }
  state.burstUsedPx += step;

  const nextRaw = state.raw + step;
  state.dir = dir;
  state.raw = nextRaw;

  if (nextRaw >= WHEEL_TRIGGER_PX) {
    resetWheelOverscrollState(state);
    state.awaitingIdleAfterSwitch = true;
    state.lastWheelEventAt = input.nowMs;
    return { action: "navigate", dir };
  }

  return {
    action: "update",
    dir,
    raw: nextRaw,
    offset: dampedPullOffset(nextRaw, WHEEL_TRIGGER_PX, WHEEL_DEADZONE_PX),
    scheduleIdleReset: true,
  };
}
