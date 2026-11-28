/**
 * Terminal ANSI / ECMA-48 escape sequence parser, SGR styler, and plain-text stripper.
 *
 * Supports standard 8 & bright 8 colors (30–37, 90–97, 40–47, 100–107), 256-color palette
 * (`38;5;n`, `48;5;n`, colon forms `38:5:n`), 24-bit RGB (`38;2;r;g;b`, `48;2;r;g;b`, colon forms),
 * bold (`1`), dim (`2`), italic (`3`), underline (`4`), inverse (`7`), selective resets
 * (`0`, `22`, `23`, `24`, `27`, `39`, `49`), and strips non-SGR CSI, OSC, and DCS/APC/PM/SOS sequences.
 */

export type AnsiColor =
  | { readonly kind: "default" }
  | { readonly kind: "indexed"; readonly index: number }
  | { readonly kind: "rgb"; readonly r: number; readonly g: number; readonly b: number };

export interface AnsiStyle {
  readonly fg: AnsiColor;
  readonly bg: AnsiColor;
  readonly bold: boolean;
  readonly dim: boolean;
  readonly italic: boolean;
  readonly underline: boolean;
  readonly inverse: boolean;
}

export interface AnsiSpan {
  readonly text: string;
  readonly style: AnsiStyle;
}

export interface AnsiPaletteOptions {
  readonly defaultFg: string;
  readonly defaultBg: string;
  readonly lightTheme?: boolean;
}

export interface ResolvedAnsiTextStyle {
  readonly color?: string;
  readonly backgroundColor?: string;
  readonly fontWeight?: "bold";
  readonly fontStyle?: "italic";
  readonly textDecorationLine?: "underline";
  readonly opacity?: number;
}

const DEFAULT_COLOR: AnsiColor = { kind: "default" };

export const DEFAULT_ANSI_STYLE: AnsiStyle = {
  fg: DEFAULT_COLOR,
  bg: DEFAULT_COLOR,
  bold: false,
  dim: false,
  italic: false,
  underline: false,
  inverse: false,
};

// Readable 16-color terminal palettes tuned for dark and light surfaces (Zephyr <err>, <wrn>, <inf>, prompts).
const ANSI_16_DARK: readonly string[] = [
  "#1e293b", // 0 black
  "#f87171", // 1 red
  "#4ade80", // 2 green
  "#facc15", // 3 yellow
  "#60a5fa", // 4 blue
  "#c084fc", // 5 magenta
  "#22d3ee", // 6 cyan
  "#e2e8f0", // 7 white
  "#94a3b8", // 8 bright black (gray)
  "#fca5a5", // 9 bright red
  "#86efac", // 10 bright green
  "#fde047", // 11 bright yellow
  "#93c5fd", // 12 bright blue
  "#d8b4fe", // 13 bright magenta
  "#67e8f9", // 14 bright cyan
  "#f8fafc", // 15 bright white
];

const ANSI_16_LIGHT: readonly string[] = [
  "#0f172a", // 0 black
  "#dc2626", // 1 red
  "#15803d", // 2 green
  "#a16207", // 3 yellow
  "#1d4ed8", // 4 blue
  "#7e22ce", // 5 magenta
  "#0e7490", // 6 cyan
  "#475569", // 7 white
  "#64748b", // 8 bright black
  "#ef4444", // 9 bright red
  "#16a34a", // 10 bright green
  "#ca8a04", // 11 bright yellow
  "#2563eb", // 12 bright blue
  "#9333ea", // 13 bright magenta
  "#0891b2", // 14 bright cyan
  "#020617", // 15 bright white
];

const CUBE_LEVELS = [0, 95, 135, 175, 215, 255] as const;

export function ansiIndexedToCss(index: number, lightTheme = false): string {
  const clamped = Math.max(0, Math.min(255, Math.trunc(index)));
  if (clamped < 16) {
    return (lightTheme ? ANSI_16_LIGHT : ANSI_16_DARK)[clamped]!;
  }
  if (clamped < 232) {
    const offset = clamped - 16;
    const r = CUBE_LEVELS[Math.trunc(offset / 36) % 6]!;
    const g = CUBE_LEVELS[Math.trunc(offset / 6) % 6]!;
    const b = CUBE_LEVELS[offset % 6]!;
    return `rgb(${r}, ${g}, ${b})`;
  }
  const gray = 8 + (clamped - 232) * 10;
  return `rgb(${gray}, ${gray}, ${gray})`;
}

export function ansiColorToCss(
  color: AnsiColor,
  fallback: string,
  lightTheme = false,
): string | undefined {
  switch (color.kind) {
    case "default":
      return undefined;
    case "indexed":
      return ansiIndexedToCss(color.index, lightTheme);
    case "rgb":
      return `rgb(${color.r}, ${color.g}, ${color.b})`;
  }
}

export function isDefaultAnsiStyle(style: AnsiStyle): boolean {
  return (
    style.fg.kind === "default" &&
    style.bg.kind === "default" &&
    !style.bold &&
    !style.dim &&
    !style.italic &&
    !style.underline &&
    !style.inverse
  );
}

/** Resolves an `AnsiStyle` into NSH `TextStyle` properties, handling `inverse` video cleanly. */
export function resolveAnsiSpanStyle(
  style: AnsiStyle,
  palette: AnsiPaletteOptions,
): ResolvedAnsiTextStyle {
  const light = palette.lightTheme === true;
  const rawFg = ansiColorToCss(style.fg, palette.defaultFg, light);
  const rawBg = ansiColorToCss(style.bg, palette.defaultBg, light);

  const fg = style.inverse ? (rawBg ?? palette.defaultBg) : rawFg;
  const bg = style.inverse ? (rawFg ?? palette.defaultFg) : rawBg;

  return {
    ...(fg !== undefined ? { color: fg } : {}),
    ...(bg !== undefined ? { backgroundColor: bg } : {}),
    ...(style.bold ? { fontWeight: "bold" as const } : {}),
    ...(style.italic ? { fontStyle: "italic" as const } : {}),
    ...(style.underline ? { textDecorationLine: "underline" as const } : {}),
    ...(style.dim ? { opacity: 0.65 } : {}),
  };
}

function sameColor(a: AnsiColor, b: AnsiColor): boolean {
  if (a.kind !== b.kind) return false;
  if (a.kind === "indexed" && b.kind === "indexed") return a.index === b.index;
  if (a.kind === "rgb" && b.kind === "rgb") return a.r === b.r && a.g === b.g && a.b === b.b;
  return true;
}

function sameStyle(a: AnsiStyle, b: AnsiStyle): boolean {
  return (
    sameColor(a.fg, b.fg) &&
    sameColor(a.bg, b.bg) &&
    a.bold === b.bold &&
    a.dim === b.dim &&
    a.italic === b.italic &&
    a.underline === b.underline &&
    a.inverse === b.inverse
  );
}

function parseSgrUint(token: string | undefined): number | null {
  if (token === undefined || token.length === 0) return null;
  for (let i = 0; i < token.length; i++) {
    const code = token.charCodeAt(i);
    if (code < 0x30 || code > 0x39) return null;
  }
  const value = Number(token);
  return Number.isSafeInteger(value) ? value : null;
}

function makeRgb(
  r: number | null,
  g: number | null,
  b: number | null,
): AnsiColor | null {
  if (
    r === null ||
    g === null ||
    b === null ||
    r < 0 ||
    r > 255 ||
    g < 0 ||
    g > 255 ||
    b < 0 ||
    b > 255
  ) {
    return null;
  }
  return { kind: "rgb", r, g, b };
}

function parseColonColorGroup(group: string): { target: 38 | 48; color: AnsiColor } | null {
  const parts = group.split(":");
  if (parts.length < 3) return null;
  const target = parseSgrUint(parts[0]);
  if (target !== 38 && target !== 48) return null;
  const mode = parseSgrUint(parts[1]);
  if (mode === 5 && parts.length === 3) {
    const idx = parseSgrUint(parts[2]);
    if (idx === null || idx < 0 || idx > 255) return null;
    return { target, color: { kind: "indexed", index: idx } };
  }
  if (mode === 2) {
    if (parts.length === 5 && parts[2]!.length > 0) {
      const color = makeRgb(
        parseSgrUint(parts[2]),
        parseSgrUint(parts[3]),
        parseSgrUint(parts[4]),
      );
      return color ? { target, color } : null;
    }
    if (parts.length === 6 && (parts[2] === "" || parts[2] === "0")) {
      const color = makeRgb(
        parseSgrUint(parts[3]),
        parseSgrUint(parts[4]),
        parseSgrUint(parts[5]),
      );
      return color ? { target, color } : null;
    }
  }
  return null;
}

function applySgrParameters(current: AnsiStyle, params: string): AnsiStyle {
  let fg = current.fg;
  let bg = current.bg;
  let bold = current.bold;
  let dim = current.dim;
  let italic = current.italic;
  let underline = current.underline;
  let inverse = current.inverse;

  const groups = params.split(";");
  for (let i = 0; i < groups.length; i++) {
    const group = groups[i]!;
    if (group.includes(":")) {
      const parsed = parseColonColorGroup(group);
      if (parsed) {
        if (parsed.target === 38) fg = parsed.color;
        else bg = parsed.color;
      }
      continue;
    }

    const code = group.length === 0 ? 0 : parseSgrUint(group);
    if (code === null) continue;

    if (code === 0) {
      fg = DEFAULT_COLOR;
      bg = DEFAULT_COLOR;
      bold = false;
      dim = false;
      italic = false;
      underline = false;
      inverse = false;
    } else if (code === 1) {
      bold = true;
    } else if (code === 2) {
      dim = true;
    } else if (code === 3) {
      italic = true;
    } else if (code === 4) {
      underline = true;
    } else if (code === 7) {
      inverse = true;
    } else if (code === 22) {
      bold = false;
      dim = false;
    } else if (code === 23) {
      italic = false;
    } else if (code === 24) {
      underline = false;
    } else if (code === 27) {
      inverse = false;
    } else if (code >= 30 && code <= 37) {
      fg = { kind: "indexed", index: code - 30 };
    } else if (code === 39) {
      fg = DEFAULT_COLOR;
    } else if (code >= 40 && code <= 47) {
      bg = { kind: "indexed", index: code - 40 };
    } else if (code === 49) {
      bg = DEFAULT_COLOR;
    } else if (code >= 90 && code <= 97) {
      fg = { kind: "indexed", index: code - 90 + 8 };
    } else if (code >= 100 && code <= 107) {
      bg = { kind: "indexed", index: code - 100 + 8 };
    } else if (code === 38 || code === 48) {
      const mode = parseSgrUint(groups[++i]);
      let nextColor: AnsiColor | null = null;
      if (mode === 5) {
        const idx = parseSgrUint(groups[++i]);
        if (idx !== null && idx >= 0 && idx <= 255) {
          nextColor = { kind: "indexed", index: idx };
        }
      } else if (mode === 2) {
        // Consume all three channel slots even when out of range so trailing numbers
        // never masquerade as standalone SGR attributes.
        const r = parseSgrUint(groups[++i]);
        const g = parseSgrUint(groups[++i]);
        const b = parseSgrUint(groups[++i]);
        nextColor = makeRgb(r, g, b);
      } else {
        break;
      }
      if (nextColor) {
        if (code === 38) fg = nextColor;
        else bg = nextColor;
      }
    }
  }

  return { fg, bg, bold, dim, italic, underline, inverse };
}

const enum ParserState {
  Ground = 0,
  Escape = 1,
  Intermediate = 2,
  Csi = 3,
  Osc = 4,
  OscEscape = 5,
  ControlString = 6,
  ControlStringEscape = 7,
}

/**
 * Parses a line of serial output into styled `AnsiSpan` runs while stripping non-SGR CSI,
 * OSC (`\x1b]...\x07` / `\x1b]...\\`), DCS/PM/APC/SOS control strings, and stray control bytes.
 */
export function parseAnsiSpans(input: string): readonly AnsiSpan[] {
  if (input.length === 0) return [];

  // Fast path for plain ASCII/Unicode lines with no ESC, C1 controls, or stray ASCII controls.
  let needsMachine = false;
  for (let i = 0; i < input.length; i++) {
    const ch = input.charCodeAt(i);
    if ((ch < 0x20 && ch !== 0x09 && ch !== 0x0a) || ch === 0x7f || (ch >= 0x90 && ch <= 0x9f)) {
      needsMachine = true;
      break;
    }
  }
  if (!needsMachine) {
    return [{ text: input, style: DEFAULT_ANSI_STYLE }];
  }

  const spans: AnsiSpan[] = [];
  let state: ParserState = ParserState.Ground;
  let style: AnsiStyle = DEFAULT_ANSI_STYLE;
  let csiParams = "";
  let csiPrivateOrInvalid = false;
  let chunk = "";

  const flushChunk = () => {
    if (chunk.length === 0) return;
    const prev = spans[spans.length - 1];
    if (prev && sameStyle(prev.style, style)) {
      spans[spans.length - 1] = { text: prev.text + chunk, style };
    } else {
      spans.push({ text: chunk, style });
    }
    chunk = "";
  };

  for (let i = 0; i < input.length; i++) {
    const code = input.charCodeAt(i);

    switch (state) {
      case ParserState.Ground: {
        if (code === 0x1b) {
          state = ParserState.Escape;
        } else if (code === 0x9b) {
          csiParams = "";
          csiPrivateOrInvalid = false;
          state = ParserState.Csi;
        } else if (code === 0x9d) {
          state = ParserState.Osc;
        } else if (code === 0x90 || code === 0x98 || code === 0x9e || code === 0x9f) {
          state = ParserState.ControlString;
        } else if (code === 0x09) {
          chunk += "    ";
        } else if (code === 0x0a || (code >= 0x20 && code !== 0x7f)) {
          chunk += input[i]!;
        }
        break;
      }

      case ParserState.Escape: {
        if (code === 0x5b) {
          // '[' -> CSI
          csiParams = "";
          csiPrivateOrInvalid = false;
          state = ParserState.Csi;
        } else if (code === 0x5d) {
          // ']' -> OSC
          state = ParserState.Osc;
        } else if (code === 0x50 || code === 0x58 || code === 0x5e || code === 0x5f) {
          // 'P' (DCS), 'X' (SOS), '^' (PM), '_' (APC)
          state = ParserState.ControlString;
        } else if (code >= 0x20 && code <= 0x2f) {
          state = ParserState.Intermediate;
        } else if (code === 0x1b) {
          state = ParserState.Escape;
        } else {
          state = ParserState.Ground;
        }
        break;
      }

      case ParserState.Intermediate: {
        if (code === 0x1b) {
          state = ParserState.Escape;
        } else if (code < 0x20 || code > 0x2f) {
          state = ParserState.Ground;
        }
        break;
      }

      case ParserState.Csi: {
        if (code === 0x1b) {
          state = ParserState.Escape;
        } else if (code === 0x18 || code === 0x1a) {
          state = ParserState.Ground;
        } else if (code >= 0x40 && code <= 0x7e) {
          if (code === 0x6d && !csiPrivateOrInvalid) {
            // 'm' -> SGR
            const nextStyle = applySgrParameters(style, csiParams);
            if (!sameStyle(nextStyle, style)) {
              flushChunk();
              style = nextStyle;
            }
          }
          state = ParserState.Ground;
        } else if (!csiPrivateOrInvalid) {
          if (
            (code >= 0x30 && code <= 0x39) ||
            code === 0x3b ||
            code === 0x3a
          ) {
            if (csiParams.length < 128) csiParams += input[i]!;
            else csiPrivateOrInvalid = true;
          } else {
            csiPrivateOrInvalid = true;
          }
        }
        break;
      }

      case ParserState.Osc: {
        if (code === 0x07 || code === 0x9c || code === 0x18 || code === 0x1a) {
          state = ParserState.Ground;
        } else if (code === 0x1b) {
          state = ParserState.OscEscape;
        }
        break;
      }

      case ParserState.OscEscape: {
        if (code === 0x5c || code === 0x07 || code === 0x9c) {
          state = ParserState.Ground;
        } else if (code === 0x1b) {
          state = ParserState.OscEscape;
        } else {
          state = ParserState.Osc;
        }
        break;
      }

      case ParserState.ControlString: {
        if (code === 0x9c || code === 0x18 || code === 0x1a) {
          state = ParserState.Ground;
        } else if (code === 0x1b) {
          state = ParserState.ControlStringEscape;
        }
        break;
      }

      case ParserState.ControlStringEscape: {
        if (code === 0x5c || code === 0x9c) {
          state = ParserState.Ground;
        } else if (code === 0x1b) {
          state = ParserState.ControlStringEscape;
        } else {
          state = ParserState.ControlString;
        }
        break;
      }
    }
  }

  flushChunk();
  return spans;
}

/** Strips all ANSI SGR, CSI, OSC, and DCS escape sequences, returning clean plain text for Copy/Search. */
export function stripAnsi(input: string): string {
  const spans = parseAnsiSpans(input);
  if (spans.length === 0) return "";
  if (spans.length === 1) return spans[0]!.text;
  let out = "";
  for (let i = 0; i < spans.length; i++) {
    out += spans[i]!.text;
  }
  return out;
}

/** Returns true when `input` contains any ESC (`\x1b`) or C1 ANSI control character. */
export function hasAnsi(input: string): boolean {
  for (let i = 0; i < input.length; i++) {
    const ch = input.charCodeAt(i);
    if (ch === 0x1b || (ch >= 0x90 && ch <= 0x9f)) {
      return true;
    }
  }
  return false;
}
