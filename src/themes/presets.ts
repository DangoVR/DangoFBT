import { batch, platform, setColorScheme, setTheme } from "nsh";
import defaultTheme from "../../theme.json";
import { resolveSansFontStack, WINDOWS_MONO_STACK, type SlimeFontId } from "./fonts";

// Semantic surface hierarchy: main page (background), card/modal (surface),
// raised controls & borders (secondary), inset wells (muted), and active wash (accent).
type Palette = {
  background: string;
  foreground: string;
  surface: string;
  primary: string;
  primaryForeground: string;
  secondary: string;
  muted: string;
  mutedForeground: string;
  accent: string;
  destructive: string;
  input: string;
  ring: string;
  success: string;
  warning: string;
  warningText?: string;
  special: string;
  scrim: string;
  lock?: string;
  assignLeft?: string;
  assignRight?: string;
};

type SemanticColors = Readonly<typeof defaultTheme.cssVars.dark>;

function palette(colors: Palette, appearance: "light" | "dark" = "dark") {
  const defaults = appearance === "light" ? defaultTheme.cssVars.light : defaultTheme.cssVars.dark;
  const tokens: SemanticColors = {
    background: colors.background,
    foreground: colors.foreground,
    card: colors.surface,
    "card-foreground": colors.foreground,
    popover: colors.surface,
    "popover-foreground": colors.foreground,
    primary: colors.primary,
    "primary-foreground": colors.primaryForeground,
    secondary: colors.secondary,
    "secondary-foreground": colors.foreground,
    muted: colors.muted,
    "muted-foreground": colors.mutedForeground,
    accent: colors.accent,
    "accent-foreground": colors.foreground,
    destructive: colors.destructive,
    border: colors.secondary,
    input: colors.input,
    ring: colors.ring,
    success: colors.success,
    warning: colors.warning,
    "warning-text": colors.warningText ?? colors.warning,
    special: colors.special,
    scrim: colors.scrim,
    lock: colors.lock ?? defaults.lock,
    "assign-left": colors.assignLeft ?? defaults["assign-left"],
    "assign-right": colors.assignRight ?? defaults["assign-right"],
  };
  return { appearance, colors: tokens };
}

/** DangoFBT's four original user-selectable palettes. */
export const SLIMEVR_THEMES = {
  "dango-dark": palette({
    background: "#21252B", foreground: "#FFF9F2", surface: "#2A3038",
    primary: "#36D9D9", primaryForeground: "#11181C", secondary: "#363E49",
    muted: "#181B20", mutedForeground: "#A8B3C2", accent: "#234147",
    destructive: "#FF6B8B", input: "#6F7D91", ring: "#36D9D9",
    success: "#7ED99A", warning: "#FFE07D", special: "#FFB7C5", scrim: "#0C0E12",
    lock: "#F5B749", assignLeft: "#5AC8FA", assignRight: "#FF6B8B",
  }),
  hanami: palette({
    background: "#FFF9F2", foreground: "#21252B", surface: "#FFFDF6",
    primary: "#128080", primaryForeground: "#FFFDF6", secondary: "#E8DDD2",
    muted: "#F4EAE0", mutedForeground: "#555D69", accent: "#FADCE3",
    destructive: "#C42B4F", input: "#6C7480", ring: "#128080",
    success: "#3B7A33", warning: "#8F6200", special: "#C73860", scrim: "#FFFDF6",
    lock: "#B4690E", assignLeft: "#1472B8", assignRight: "#C93B6B",
  }, "light"),
  daikazoku: palette({
    background: "#F6F3FA", foreground: "#232230", surface: "#FFFDF9",
    primary: "#C2416E", primaryForeground: "#FFFDF9", secondary: "#E0D8EE",
    muted: "#ECE6F5", mutedForeground: "#57556B", accent: "#DCEBFA",
    destructive: "#BE254A", input: "#6A6782", ring: "#2B6CB0",
    success: "#2B7A56", warning: "#8A6500", special: "#7557A6", scrim: "#FAF8FD",
    lock: "#B4690E", assignLeft: "#2B74B8", assignRight: "#C2416E",
  }, "light"),
  oled: palette({
    background: "#000000", foreground: "#F5F2EC", surface: "#14171C",
    primary: "#28B8B8", primaryForeground: "#071112", secondary: "#242A33",
    muted: "#0A0C0F", mutedForeground: "#9DA7B5", accent: "#172B2E",
    destructive: "#F26483", input: "#6E7B8F", ring: "#FFB7C5",
    success: "#6ED08C", warning: "#F5D36C", special: "#FFB7C5", scrim: "#000000",
    lock: "#F0AE3E", assignLeft: "#5AC8FA", assignRight: "#FF6B8B",
  }),
} as const;

export type SlimeThemeId = keyof typeof SLIMEVR_THEMES;

export const DEFAULT_THEME_ID: SlimeThemeId = "dango-dark";

/** Normalizes current and legacy persisted theme IDs into a valid DangoFBT theme ID. */
export function normalizeThemeId(raw: unknown): SlimeThemeId {
  if (raw === "dango-dark" || raw === "hanami" || raw === "daikazoku" || raw === "oled") {
    return raw;
  }
  if (raw === "light" || raw === "trans") {
    return "hanami";
  }
  return DEFAULT_THEME_ID;
}

/** Multi-band circular swatch previews for the Appearance settings picker. */
export const THEME_SWATCH_GRADIENTS: Readonly<Record<SlimeThemeId, string>> = {
  "dango-dark": "linear-gradient(135deg, #21252B 0% 45%, #36D9D9 45% 75%, #FFB7C5 75% 100%)",
  hanami: "linear-gradient(135deg, #FFB7C5 0% 34%, #FFFDF6 34% 67%, #8FAF62 67% 100%)",
  daikazoku: "linear-gradient(135deg, #F7C1CC 0% 20%, #A5CBEB 20% 40%, #FFF2B2 40% 60%, #C2E5D0 60% 80%, #D7C8E8 80% 100%)",
  oled: "linear-gradient(135deg, #000000 0% 55%, #28B8B8 55% 82%, #FFB7C5 82% 100%)",
};

/** 10-color colorblind-safe DangoFBT telemetry series palette. */
export const TELEMETRY_SERIES_COLORS: readonly string[] = [
  "#36D9D9", "#FF6B8B", "#8FAF62", "#5AA9E6", "#F4B942",
  "#B392DC", "#E87D4B", "#2EA88A", "#E685B5", "#7A8FC9",
];

/** XYZ axis colors for IMU live graphs. */
export const TELEMETRY_AXIS_COLORS = {
  x: "#FF6B8B",
  y: "#7ED99A",
  z: "#5AA9E6",
} as const;

const LIGHT_TELEMETRY_STROKES = {
  grid: "rgba(33, 37, 43, 0.12)",
  crosshair: "rgba(33, 37, 43, 0.50)",
} as const;

const DARK_TELEMETRY_STROKES = {
  grid: "rgba(255, 249, 242, 0.10)",
  crosshair: "rgba(255, 249, 242, 0.45)",
} as const;

/** Returns canvas grid and crosshair stroke colors with crisp contrast for light and dark themes. */
export function telemetryStrokes(appearance: "light" | "dark"): { readonly grid: string; readonly crosshair: string } {
  return appearance === "light" ? LIGHT_TELEMETRY_STROKES : DARK_TELEMETRY_STROKES;
}

export const TELEMETRY_GRID_STROKE = DARK_TELEMETRY_STROKES.grid;
export const TELEMETRY_CROSSHAIR_STROKE = DARK_TELEMETRY_STROKES.crosshair;

/** Duration ramp for loss gap event bars (yellow -> orange -> red -> magenta). */
export function gapDurationColor(durationMs: number): string {
  if (durationMs <= 30) return "hsl(48, 95%, 52%)";
  if (durationMs <= 200) {
    const t = (durationMs - 30) / 170;
    return `hsl(${Math.round(48 * (1 - t))}, 92%, 50%)`;
  }
  const t = Math.min(1, (durationMs - 200) / 800);
  return `hsl(${Math.round(360 - 50 * t)}, 85%, 48%)`;
}

export const BASE_TYPE_SCALE = {
  "type-xs": 12,
  "type-sm": 14,
  "type-base": 16,
  "type-lg": 18,
  "type-xl": 20,
  "type-2xl": 24,
} as const;

export function scaledTypeTokens(uiScalePercent?: number, _locale?: string): Record<string, string> {
  const clamped = Number.isFinite(uiScalePercent) ? Math.min(150, Math.max(80, uiScalePercent!)) : 100;
  const factor = clamped / 100;
  const out: Record<string, string> = {};
  for (const [token, basePx] of Object.entries(BASE_TYPE_SCALE)) {
    const px = Math.round(basePx * factor);
    out[token] = `${px}px`;
  }
  return out;
}

/** Applies the selected palette, font, and text scale to app tokens and native chrome. */
export function applySlimeTheme(
  themeId: SlimeThemeId,
  options?: { font?: SlimeFontId; fallbackFont?: string; uiScalePercent?: number; locale?: string },
) {
  const preset = SLIMEVR_THEMES[normalizeThemeId(themeId)];
  const theme: Record<string, string | number> = {
    ...defaultTheme.cssVars.theme,
    ...scaledTypeTokens(options?.uiScalePercent, options?.locale),
  };
  // NSH 0.7.2 keeps only the first family in theme tokens. Use the native
  // monospace generic outside Windows rather than falling back to system sans.
  if (platform.os === "windows") theme["font-mono"] = WINDOWS_MONO_STACK;

  const family = resolveSansFontStack(options?.font ?? "poppins", options?.fallbackFont);
  if (family === undefined) delete theme["font-sans"];
  else theme["font-sans"] = family;

  batch(() => {
    setTheme({ cssVars: { theme, light: preset.colors, dark: preset.colors } });
    setColorScheme(preset.appearance);
  });
}
