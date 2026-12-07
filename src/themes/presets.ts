import { batch, platform, setColorScheme, setTheme } from "nsh";
import defaultTheme from "../../theme.json";
import { resolveSansFontStack, WINDOWS_MONO_STACK, type SlimeFontId } from "./fonts";

// index.scss owns the shipped RGB values, not the older Tailwind palette samples.
// Use its main page (70), card/modal (60), raised button (50), and inset (80)
// surfaces. Accent 30 is the primary action; 50 is the selection wash.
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
};

type SemanticColors = Readonly<typeof defaultTheme.cssVars.dark>;

function palette(colors: Palette, appearance: "light" | "dark" = "dark") {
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
    lock: appearance === "light" ? defaultTheme.cssVars.light.lock : defaultTheme.cssVars.dark.lock,
    "assign-left": defaultTheme.cssVars.dark["assign-left"],
    "assign-right": defaultTheme.cssVars.dark["assign-right"],
  };
  return { appearance, colors: tokens };
}

/** SlimeVR's user-selectable palettes, keyed by their upstream settings IDs. */
export const SLIMEVR_THEMES = {
  slime: palette({
    background: "#081e30", foreground: "#ffffff", surface: "#112d43",
    primary: "#65459a", primaryForeground: "#ffffff", secondary: "#1a3d59",
    muted: "#00101c", mutedForeground: "#78a4c6", accent: "#2e2145",
    destructive: "#df6d8c", input: "#608aab", ring: "#bb8ae5",
    success: "#50e897", warning: "#ffe135", special: "#a44fed", scrim: "#000509",
  }),
  space: palette({
    background: "#19181a", foreground: "#ffffff", surface: "#282729",
    primary: "#65459a", primaryForeground: "#ffffff", secondary: "#373538",
    muted: "#09090a", mutedForeground: "#9b969e", accent: "#2c2042",
    destructive: "#df6d8c", input: "#817e85", ring: "#bb8ae5",
    success: "#50e897", warning: "#ffe135", special: "#a44fed", scrim: "#040404",
  }),
  oled: palette({
    background: "#101011", foreground: "#ffffff", surface: "#242426",
    primary: "#48316e", primaryForeground: "#ffffff", secondary: "#29292b",
    muted: "#000000", mutedForeground: "#bcb8bf", accent: "#1b1329",
    destructive: "#df6d8c", input: "#979399", ring: "#aa7dd1",
    success: "#4de393", warning: "#ffe135", special: "#8c43cc", scrim: "#000000",
  }),
  light: palette({
    background: "#efefef", foreground: "#000000", surface: "#fafafa",
    primary: "#b075eb", primaryForeground: "#000000", secondary: "#d0d0d0",
    muted: "#e7e7e7", mutedForeground: "#474747", accent: "#d5a6ff",
    destructive: "#640421", input: "#525252", ring: "#432e4d",
    success: "#008037", warning: "#8c6e00", special: "#a44fed", scrim: "#fefefe",
  }, "light"),
  fire: palette({
    background: "#270d0d", foreground: "#ffffff", surface: "#3c1414",
    primary: "#8f4015", primaryForeground: "#ffffff", secondary: "#521b1b",
    muted: "#140707", mutedForeground: "#ce6b6b", accent: "#3d1906",
    destructive: "#f26188", input: "#c14444", ring: "#e37d46",
    success: "#3eb575", warning: "#ffde36", special: "#e07431", scrim: "#060202",
  }),
  citrus: palette({
    background: "#102b10", foreground: "#ffffff", surface: "#194d19",
    primary: "#8c842a", primaryForeground: "#020602", secondary: "#226623",
    muted: "#071407", mutedForeground: "#71d971", accent: "#403c13",
    destructive: "#df6d8c", input: "#47cc47", ring: "#ded468",
    success: "#50e897", warning: "#ffe135", special: "#dedd9b", scrim: "#020602",
  }),
  trans: palette({
    background: "#f0a5b4", foreground: "#1d1d1d", surface: "#fdf9fd",
    primary: "#ff94a9", primaryForeground: "#1d1d1d", secondary: "#eee9ee",
    muted: "#58c8f5", mutedForeground: "#095470", accent: "#f0a5b4",
    destructive: "#df6d8c", input: "#095470", ring: "#622e44",
    success: "#00ad48", warning: "#f0c432", special: "#a73dd9", scrim: "#000204",
    warningText: "#584000",
  }, "light"),
  asexual: palette({
    background: "#1e1e1e", foreground: "#ffffff", surface: "#3c3c3c",
    primary: "#961496", primaryForeground: "#ffffff", secondary: "#5a5a5a",
    muted: "#0f0f0f", mutedForeground: "#e6e6e6", accent: "#4b004b",
    destructive: "#dc286e", input: "#c8c8c8", ring: "#e673e6",
    success: "#64e60a", warning: "#dcc832", special: "#d921d9", scrim: "#000000",
  }),
  snep: palette({
    background: "#37282f", foreground: "#ffffff", surface: "#48363e",
    primary: "#b8467f", primaryForeground: "#ffffff", secondary: "#614d56",
    muted: "#261b20", mutedForeground: "#f0deec", accent: "#5b1b3a",
    destructive: "#df3654", input: "#d2c6cb", ring: "#ffcce5",
    success: "#8bdf23", warning: "#ffbb3e", special: "#ffcce5", scrim: "#000000",
  }),
  fox: palette({
    background: "#1b1a1a", foreground: "#ffffff", surface: "#2e2c2c",
    primary: "#a63f03", primaryForeground: "#ffffff", secondary: "#3d3b3b",
    muted: "#0c0b0b", mutedForeground: "#e6dcdc", accent: "#3b1906",
    destructive: "#dc286e", input: "#c7bfbf", ring: "#eb712a",
    success: "#64e60a", warning: "#f0c732", special: "#e35922", scrim: "#040404",
  }),
} as const;

export type SlimeThemeId = keyof typeof SLIMEVR_THEMES;

/** Split-diagonal circular swatch previews for the Appearance settings picker. */
export const THEME_SWATCH_GRADIENTS: Readonly<Record<SlimeThemeId, string>> = {
  slime: "linear-gradient(135deg, #a44fed 0% 50%, #112d43 50% 100%)",
  space: "linear-gradient(135deg, #a44fed 0% 50%, #19181a 50% 100%)",
  oled: "linear-gradient(135deg, #8c43cc 0% 50%, #000000 50% 100%)",
  light: "linear-gradient(135deg, #b075eb 0% 50%, #efefef 50% 100%)",
  fire: "linear-gradient(135deg, #e07431 0% 50%, #992c2c 50% 100%)",
  citrus: "linear-gradient(135deg, #ded468 0% 50%, #47cc47 50% 100%)",
  trans: "linear-gradient(135deg, #58c8f5 0% 34%, #f0a5b4 34% 67%, #fdf9fd 67% 100%)",
  asexual: "linear-gradient(135deg, #1e1e1e 0% 25%, #8a8a8a 25% 50%, #ffffff 50% 75%, #961496 75% 100%)",
  snep: "linear-gradient(135deg, #37282f 0% 34%, #78274d 34% 67%, #ffcce5 67% 100%)",
  fox: "linear-gradient(135deg, #ffffff 0% 34%, #d95a00 34% 67%, #1b1a1a 67% 100%)",
};

/** Upstream 10-color per-tracker telemetry palette (series-colors.ts). */
export const TELEMETRY_SERIES_COLORS: readonly string[] = [
  "#9085e9", "#c98500", "#00a3e0", "#199e70", "#3987e5",
  "#d95926", "#d55181", "#008300", "#e66767", "#e59400",
];

/** Upstream XYZ axis colors for IMU live graphs (TrackerImuGraphs.tsx). */
export const TELEMETRY_AXIS_COLORS = {
  x: "#e66767",
  y: "#199e70",
  z: "#3987e5",
} as const;

export const TELEMETRY_GRID_STROKE = "rgba(255, 255, 255, 0.08)";
export const TELEMETRY_CROSSHAIR_STROKE = "rgba(255, 255, 255, 0.45)";

/** Upstream duration ramp for loss gap event bars (yellow -> orange -> red -> magenta). */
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

export const CJK_TYPE_SCALE = {
  "type-xs": 14,
  "type-sm": 16,
  "type-base": 18,
  "type-lg": 20,
  "type-xl": 22,
  "type-2xl": 26,
} as const;

export function isCjkLocale(locale?: string): boolean {
  const normalized = locale?.trim().toLowerCase() ?? "";
  return normalized.startsWith("zh") || normalized.startsWith("ja") || normalized.startsWith("ko");
}

export function scaledTypeTokens(uiScalePercent?: number, locale?: string): Record<string, string> {
  const clamped = Number.isFinite(uiScalePercent) ? Math.min(150, Math.max(80, uiScalePercent!)) : 100;
  const factor = clamped / 100;
  const baseScale = isCjkLocale(locale) ? CJK_TYPE_SCALE : BASE_TYPE_SCALE;
  const out: Record<string, string> = {};
  for (const [token, basePx] of Object.entries(baseScale)) {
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
  const preset = SLIMEVR_THEMES[themeId];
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
