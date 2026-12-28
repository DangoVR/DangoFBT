export const MAX_CONSOLE_COMMAND_HISTORY = 100;

export type WheelHistoryStep = "older" | "newer";
export type WheelDeltaMode = "points" | "lines";

const PIXEL_STEP_THRESHOLD = 24;
const LINE_STEP_THRESHOLD = 1;

/**
 * Per-port command recall state machine matching SlimeNRF-Helper's `CommandHistory`:
 * bounded oldest-to-newest list, consecutive-only deduplication, draft preservation,
 * and edit-aware Up/Down navigation.
 */
export class ConsoleCommandHistory {
  private readonly items: string[];
  private position: number | null = null;
  private draft = "";

  constructor(initialEntries?: readonly string[]) {
    const normalized: string[] = [];
    if (initialEntries) {
      for (const entry of initialEntries) {
        const trimmed = entry.trim();
        if (trimmed.length > 0) normalized.push(trimmed);
      }
    }
    this.items = normalized.slice(-MAX_CONSOLE_COMMAND_HISTORY);
  }

  entries(): readonly string[] {
    return [...this.items];
  }

  recordSubmission(command: string): boolean {
    const normalized = command.trim();
    if (normalized.length === 0) return false;
    this.position = null;
    this.draft = "";
    if (this.items.length > 0 && this.items[this.items.length - 1] === normalized) {
      return false;
    }
    this.items.push(normalized);
    if (this.items.length > MAX_CONSOLE_COMMAND_HISTORY) {
      this.items.splice(0, this.items.length - MAX_CONSOLE_COMMAND_HISTORY);
    }
    return true;
  }

  navigate(older: boolean, current: string): string | null {
    if (this.position !== null && this.items[this.position] !== current) {
      this.position = null;
      this.draft = "";
    }
    if (older) {
      if (this.position === 0) return null;
      if (this.position !== null) {
        this.position -= 1;
        return this.items[this.position]!;
      }
      if (this.items.length === 0) return null;
      this.draft = current;
      this.position = this.items.length - 1;
      return this.items[this.position]!;
    }
    if (this.position === null) return null;
    if (this.position + 1 < this.items.length) {
      this.position += 1;
      return this.items[this.position]!;
    }
    this.position = null;
    const restored = this.draft;
    this.draft = "";
    return restored;
  }

  resetNavigation(): void {
    this.position = null;
    this.draft = "";
  }
}

/** Returns unique commands ordered newest-first for a scannable history menu. */
export function recentUniqueCommands(entries: readonly string[]): readonly string[] {
  const seen = new Set<string>();
  const recent: string[] = [];
  for (let i = entries.length - 1; i >= 0; i -= 1) {
    const entry = entries[i]!;
    if (!seen.has(entry)) {
      seen.add(entry);
      recent.push(entry);
    }
  }
  return recent;
}

/**
 * Accumulates touchpad/mouse-wheel deltas into discrete history navigation steps,
 * matching SlimeNRF-Helper's `TerminalWheel`.
 *
 * NSH `WheelEvent` follows DOM sign conventions: negative `deltaY` scrolls up
 * (toward older commands) and positive `deltaY` scrolls down (toward newer commands).
 */
export class WheelStepAccumulator {
  private remainder = 0;

  push(deltaX: number, deltaY: number, deltaMode: WheelDeltaMode = "points"): WheelHistoryStep | null {
    if (!Number.isFinite(deltaX) || !Number.isFinite(deltaY) || deltaY === 0) {
      return null;
    }
    if (Math.abs(deltaX) > Math.abs(deltaY)) {
      return null;
    }
    const threshold = deltaMode === "lines" ? LINE_STEP_THRESHOLD : PIXEL_STEP_THRESHOLD;
    const step = Math.max(-1, Math.min(1, deltaY / threshold));
    if (this.remainder !== 0 && Math.sign(this.remainder) !== Math.sign(step)) {
      this.remainder = 0;
    }
    this.remainder += step;
    if (this.remainder <= -1) {
      this.remainder += 1;
      return "older";
    }
    if (this.remainder >= 1) {
      this.remainder -= 1;
      return "newer";
    }
    return null;
  }

  reset(): void {
    this.remainder = 0;
  }
}
