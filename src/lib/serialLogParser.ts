import { TELEMETRY_SERIES_COLORS } from "../themes/presets";
import { stripAnsi } from "./ansi";

export type SerialLogLevel = "trace" | "debug" | "info" | "warn" | "error" | "fatal";

export interface ParsedSerialLogLine {
  readonly level: SerialLogLevel | null;
  readonly module: string | null;
  readonly message: string;
  readonly plain: string;
}

const LEVEL_RANK: Record<SerialLogLevel, number> = {
  trace: 0,
  debug: 1,
  info: 2,
  warn: 3,
  error: 4,
  fatal: 5,
};

const ESP_LEVELS: Record<string, SerialLogLevel> = {
  TRACE: "trace",
  DEBUG: "debug",
  INFO: "info",
  NOTICE: "info",
  WARN: "warn",
  ERROR: "error",
  FATAL: "fatal",
};

const ZEPHYR_LEVELS: Record<string, SerialLogLevel> = {
  dbg: "debug",
  inf: "info",
  wrn: "warn",
  err: "error",
};

const ESP_PREFIX = /^\.*\[(TRACE|DEBUG|INFO|NOTICE|WARN|ERROR|FATAL)\s*\]\s*(?:\[([^\]]+)\]\s*)?/;
const ZEPHYR_PREFIX = /^(?:\[([\d:.,]+)\]\s*)?<(dbg|inf|wrn|err)>\s*(?:([\w.-]+):\s)?/;

/** Slices a raw ANSI string so that `plainPrefixLen` visible characters are removed. */
function sliceAfterPlainPrefix(raw: string, plainPrefixLen: number): string {
  if (plainPrefixLen <= 0) return raw;
  let visible = 0;
  let i = 0;
  while (i < raw.length && visible < plainPrefixLen) {
    if (raw.charCodeAt(i) === 0x1b && raw.charCodeAt(i + 1) === 0x5b) {
      i += 2;
      while (i < raw.length) {
        const c = raw.charCodeAt(i++);
        if (c >= 0x40 && c <= 0x7e) break;
      }
      continue;
    }
    visible++;
    i++;
  }
  return raw.slice(i);
}

/** Parses Zephyr (`<inf> mod: msg`) and ESP (`[INFO] [Mod] msg`) serial log lines. */
export function parseSerialLogLine(raw: string): ParsedSerialLogLine {
  const plain = stripAnsi(raw);
  const zephyr = ZEPHYR_PREFIX.exec(plain);
  if (zephyr) {
    return {
      level: ZEPHYR_LEVELS[zephyr[2]] ?? null,
      module: zephyr[3] ?? null,
      message: sliceAfterPlainPrefix(raw, zephyr[0].length),
      plain,
    };
  }
  const esp = ESP_PREFIX.exec(plain);
  if (esp) {
    return {
      level: ESP_LEVELS[esp[1]] ?? null,
      module: esp[2] ?? null,
      message: sliceAfterPlainPrefix(raw, esp[0].length),
      plain,
    };
  }
  return {
    level: null,
    module: null,
    message: raw,
    plain,
  };
}

/** Returns true when `level` meets `minLevel`; unparsed raw lines always pass. */
export function passesSerialLevel(
  level: SerialLogLevel | null,
  minLevel: SerialLogLevel | "all",
): boolean {
  if (minLevel === "all" || level === null) return true;
  return LEVEL_RANK[level] >= LEVEL_RANK[minLevel];
}

/** Deterministic palette color for a firmware log module name, matching upstream `nameColor`. */
export function serialModuleColor(name: string): string {
  let hash = 0;
  for (let i = 0; i < name.length; i++) {
    hash = (hash * 31 + name.charCodeAt(i)) | 0;
  }
  return TELEMETRY_SERIES_COLORS[Math.abs(hash) % TELEMETRY_SERIES_COLORS.length];
}

/** Formats an epoch-millisecond timestamp as local `HH:MM:SS.mmm`. */
export function formatSerialTimestamp(timeMs?: number): string {
  if (timeMs === undefined || !Number.isFinite(timeMs) || timeMs <= 0) return "--:--:--.---";
  const d = new Date(timeMs);
  const hh = String(d.getHours()).padStart(2, "0");
  const mm = String(d.getMinutes()).padStart(2, "0");
  const ss = String(d.getSeconds()).padStart(2, "0");
  const ms = String(d.getMilliseconds()).padStart(3, "0");
  return `${hh}:${mm}:${ss}.${ms}`;
}
