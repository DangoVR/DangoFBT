import type { Bounds, ViewRef } from "nsh";

export type NavDirection = "up" | "down" | "left" | "right";
export type GamepadAction = NavDirection | "confirm" | "back" | "prevSection" | "nextSection";

export interface FocusableEntry {
  getRef: () => ViewRef | undefined;
  activate?: () => void;
  isDisabled?: () => boolean;
}

interface RegisteredFocusable extends FocusableEntry {
  id: number;
}

let nextId = 1;
const registry = new Map<number, RegisteredFocusable>();
let focusedId: number | null = null;

/** Forwards an optional callback/object ref without dropping wrapper-owned refs. */
export function forwardRef(
  target: ViewRef | ((node: ViewRef) => void) | undefined,
  node: ViewRef,
): void {
  if (typeof target === "function") target(node);
}

/** Registers a focusable UI control for spatial gamepad navigation and returns its disposer. */
export function registerFocusable(entry: FocusableEntry): () => void {
  const id = nextId++;
  registry.set(id, { id, ...entry });
  return () => {
    registry.delete(id);
    if (focusedId === id) focusedId = null;
  };
}

export function notifyFocusedRef(ref: ViewRef | undefined): void {
  if (!ref) return;
  for (const entry of registry.values()) {
    if (entry.getRef() === ref) {
      focusedId = entry.id;
      return;
    }
  }
}

export function notifyBlurredRef(ref: ViewRef | undefined): void {
  if (!ref || focusedId === null) return;
  const active = registry.get(focusedId);
  if (active?.getRef() === ref) focusedId = null;
}

export function clearFocusedForTest(): void {
  focusedId = null;
}

/** Picks the best spatial candidate in `dir` matching upstream `focus-nav.ts` scoring. */
export function pickBestCandidate(
  origin: Bounds,
  candidates: readonly { id: number; bounds: Bounds }[],
  dir: NavDirection,
  currentId: number | null,
): number | null {
  const oLeft = origin.origin.x;
  const oTop = origin.origin.y;
  const oRight = oLeft + origin.size.width;
  const oBottom = oTop + origin.size.height;
  const oCx = oLeft + origin.size.width / 2;
  const oCy = oTop + origin.size.height / 2;
  const horizontal = dir === "left" || dir === "right";

  let bestId: number | null = null;
  let bestScore = Infinity;

  for (const candidate of candidates) {
    if (candidate.id === currentId) continue;
    const c = candidate.bounds;
    if (c.size.width <= 0 || c.size.height <= 0) continue;

    const cLeft = c.origin.x;
    const cTop = c.origin.y;
    const cRight = cLeft + c.size.width;
    const cBottom = cTop + c.size.height;
    const cCx = cLeft + c.size.width / 2;
    const cCy = cTop + c.size.height / 2;

    let primaryGap: number;
    if (dir === "right") {
      if (cLeft < oRight - 2 || cCx <= oCx) continue;
      primaryGap = cLeft - oRight;
    } else if (dir === "left") {
      if (cRight > oLeft + 2 || cCx >= oCx) continue;
      primaryGap = oLeft - cRight;
    } else if (dir === "down") {
      if (cTop < oBottom - 2 || cCy <= oCy) continue;
      primaryGap = cTop - oBottom;
    } else {
      if (cBottom > oTop + 2 || cCy >= oCy) continue;
      primaryGap = oTop - cBottom;
    }
    primaryGap = Math.max(0, primaryGap);

    const [oStart, oEnd, cStart, cEnd] = horizontal
      ? [oTop, oBottom, cTop, cBottom]
      : [oLeft, oRight, cLeft, cRight];
    const overlapLen = Math.max(0, Math.min(oEnd, cEnd) - Math.max(oStart, cStart));
    const crossGap = overlapLen > 0 ? 0 : Math.max(oStart, cStart) - Math.min(oEnd, cEnd);
    const overlapRatio = overlapLen / Math.max(1, Math.min(oEnd - oStart, cEnd - cStart));

    if (primaryGap <= 2 && overlapRatio === 0) continue;

    const euclid = Math.hypot(cCx - oCx, cCy - oCy);
    const score = primaryGap + crossGap * 2 + euclid * 0.25 + (1 - overlapRatio) * 100;
    if (score < bestScore) {
      bestScore = score;
      bestId = candidate.id;
    }
  }

  return bestId;
}

export function pickFirstCandidate(
  candidates: readonly { id: number; bounds: Bounds }[],
): number | null {
  let highest: { id: number; bounds: Bounds } | null = null;
  for (const candidate of candidates) {
    if (candidate.bounds.size.width <= 0 || candidate.bounds.size.height <= 0) continue;
    if (!highest || candidate.bounds.origin.y < highest.bounds.origin.y) {
      highest = candidate;
    }
  }
  if (!highest) return null;
  const rowTop = highest.bounds.origin.y;
  const rowBottom = rowTop + highest.bounds.size.height;
  let winner = highest;
  for (const candidate of candidates) {
    if (candidate.bounds.size.width <= 0 || candidate.bounds.size.height <= 0) continue;
    const cTop = candidate.bounds.origin.y;
    const cBottom = cTop + candidate.bounds.size.height;
    if (cTop < rowBottom && cBottom > rowTop && candidate.bounds.origin.x < winner.bounds.origin.x) {
      winner = candidate;
    }
  }
  return winner.id;
}

async function measureCandidates(): Promise<{ id: number; entry: RegisteredFocusable; ref: ViewRef; bounds: Bounds }[]> {
  const active: { id: number; entry: RegisteredFocusable; ref: ViewRef }[] = [];
  for (const entry of registry.values()) {
    if (entry.isDisabled?.()) continue;
    const ref = entry.getRef();
    if (!ref) continue;
    active.push({ id: entry.id, entry, ref });
  }
  const measured = await Promise.all(
    active.map(async (item) => {
      try {
        const result = await item.ref.measure();
        if (!result || result.bounds.size.width <= 0 || result.bounds.size.height <= 0) return null;
        return {
          ...item,
          bounds: {
            origin: result.pagePosition,
            size: result.bounds.size,
          },
        };
      } catch {
        return null;
      }
    }),
  );
  return measured.filter((item): item is NonNullable<typeof item> => item !== null);
}

export function isGamepadAction(value: string): value is GamepadAction {
  return value === "up"
    || value === "down"
    || value === "left"
    || value === "right"
    || value === "confirm"
    || value === "back"
    || value === "prevSection"
    || value === "nextSection";
}

export async function dispatchGamepadAction(
  action: GamepadAction,
  handlers: { onBack: () => void; onCycleSection: (delta: -1 | 1) => void },
): Promise<void> {
  if (action === "back") {
    handlers.onBack();
    return;
  }
  if (action === "prevSection") {
    handlers.onCycleSection(-1);
    return;
  }
  if (action === "nextSection") {
    handlers.onCycleSection(1);
    return;
  }
  if (action === "confirm") {
    if (focusedId === null) return;
    const current = registry.get(focusedId);
    if (!current || current.isDisabled?.()) return;
    current.activate?.();
    return;
  }

  const measured = await measureCandidates();
  if (measured.length === 0) return;

  const current = focusedId !== null ? measured.find((item) => item.id === focusedId) : undefined;
  const targetId = current
    ? pickBestCandidate(current.bounds, measured, action, current.id)
    : pickFirstCandidate(measured);
  if (targetId === null) return;

  const target = measured.find((item) => item.id === targetId);
  if (!target) return;
  focusedId = target.id;
  target.ref.focus();
}
