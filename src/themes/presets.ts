import { batch, platform, setColorScheme, setTheme, signal, untracked } from "nsh";
import defaultTheme from "../../theme.json";
import { activeSansStyle } from "../ui/styles";
import { resolveSansFontStack, WINDOWS_MONO_STACK, type DangoFbtFontId } from "./fonts";

// Semantic surface hierarchy: main page (background), card/modal (surface),
// raised controls & borders (secondary), inset wells (muted), and active wash (accent).
type Palette = {
  background: string;
  foreground: string;
  surface: string;
  primary: string;
  primaryForeground: string;
  secondary: string;
  border?: string;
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
  viewport: string;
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
    border: colors.border ?? colors.secondary,
    input: colors.input,
    ring: colors.ring,
    success: colors.success,
    warning: colors.warning,
    "warning-text": colors.warningText ?? colors.warning,
    special: colors.special,
    scrim: colors.scrim,
    viewport: colors.viewport,
    "game-chain": defaults["game-chain"],
    lock: colors.lock ?? defaults.lock,
    "assign-left": colors.assignLeft ?? defaults["assign-left"],
    "assign-right": colors.assignRight ?? defaults["assign-right"],
  };
  return { appearance, colors: tokens };
}

/** DangoFBT's ten user-selectable palettes (5 dark + 5 light, all WCAG AA verified). */
export const DANGOFBT_THEMES = {
  "dango-dark": palette({
    background: "#21252B", foreground: "#FFF9F2", surface: "#2A3038",
    primary: "#36D9D9", primaryForeground: "#11181C", secondary: "#363E49",
    muted: "#181B20", mutedForeground: "#A8B3C2", accent: "#234147",
    destructive: "#FF6B8B", input: "#6F7D91", ring: "#36D9D9",
    success: "#7ED99A", warning: "#FFE07D", special: "#FFB7C5", scrim: "#0C0E12",
    viewport: "#181C23", lock: "#F5B749", assignLeft: "#5AC8FA", assignRight: "#FF6B8B",
  }),
  "chocolat-dark": palette({
    background: "#1A151B", foreground: "#F2EAF0", surface: "#231C24",
    primary: "#E89CB8", primaryForeground: "#1E1019", secondary: "#3D2E3F",
    muted: "#141015", mutedForeground: "#B29EB0", accent: "#3E293B",
    destructive: "#FF7597", input: "#7A627C", ring: "#E89CB8",
    success: "#86D99E", warning: "#F7D47A", special: "#D8A6E8", scrim: "#0C090D",
    viewport: "#130F15", lock: "#F2B65A", assignLeft: "#7CC4FA", assignRight: "#F28BB2",
  }),
  "sakura-dark": palette({
    background: "#22191E", foreground: "#FFF4F7", surface: "#2C2127",
    primary: "#FF8FB1", primaryForeground: "#240D15", secondary: "#45323C",
    muted: "#191216", mutedForeground: "#C2A3B0", accent: "#4A2736",
    destructive: "#FF6E8E", input: "#826473", ring: "#FF8FB1",
    success: "#85D99F", warning: "#FFE082", special: "#FFD1E0", scrim: "#100B0E",
    viewport: "#181116", lock: "#F5B756", assignLeft: "#72C8FA", assignRight: "#FF8FB1",
  }),
  "matcha-dark": palette({
    background: "#181F1A", foreground: "#F4F9F2", surface: "#212B24",
    primary: "#95C76A", primaryForeground: "#101B0D", secondary: "#334237",
    muted: "#121814", mutedForeground: "#A3B8A6", accent: "#2B3F2D",
    destructive: "#FF7893", input: "#677F6C", ring: "#95C76A",
    success: "#7CE09B", warning: "#F7DB7C", special: "#FFB7C5", scrim: "#0A0E0B",
    viewport: "#111713", lock: "#F0B956", assignLeft: "#68C7F0", assignRight: "#FF85A1",
  }),
  oled: palette({
    background: "#000000", foreground: "#F5F2EC", surface: "#14171C",
    primary: "#28B8B8", primaryForeground: "#071112", secondary: "#242A33",
    muted: "#0A0C0F", mutedForeground: "#9DA7B5", accent: "#172B2E",
    destructive: "#F26483", input: "#6E7B8F", ring: "#FFB7C5",
    success: "#6ED08C", warning: "#F5D36C", special: "#FFB7C5", scrim: "#000000",
    viewport: "#07090C", lock: "#F0AE3E", assignLeft: "#5AC8FA", assignRight: "#FF6B8B",
  }),
  hanami: palette({
    background: "#F3ECE3", foreground: "#1F242B", surface: "#FFFDF9",
    primary: "#0F7676", primaryForeground: "#FFFDF9", secondary: "#E2D4C5",
    border: "#C5B29E", muted: "#E8DDD0", mutedForeground: "#4D5561", accent: "#F7D2DC",
    destructive: "#BA2548", input: "#5F6773", ring: "#0F7676",
    success: "#336E2C", warning: "#845A00", special: "#BE3159", scrim: "#FFFDF9",
    viewport: "#3D4550", lock: "#9E5B08", assignLeft: "#1268AA", assignRight: "#BE3159",
  }, "light"),
  "sakura-light": palette({
    background: "#F5E9EE", foreground: "#26171E", surface: "#FFFFFF",
    primary: "#B82C5B", primaryForeground: "#FFFFFF", secondary: "#E8CFD9",
    border: "#C9A8B6", muted: "#EBDAE1", mutedForeground: "#5E434E", accent: "#FAD4E2",
    destructive: "#B52246", input: "#735562", ring: "#B82C5B",
    success: "#2B6E3F", warning: "#825600", special: "#9D336A", scrim: "#FFFFFF",
    viewport: "#453944", lock: "#965506", assignLeft: "#1664A8", assignRight: "#B82C5B",
  }, "light"),
  "matcha-light": palette({
    background: "#EAF1E6", foreground: "#192419", surface: "#FFFFFF",
    primary: "#396924", primaryForeground: "#FFFFFF", secondary: "#D4E2CD",
    border: "#ACBF9F", muted: "#DDE8D7", mutedForeground: "#425743", accent: "#D6E8CB",
    destructive: "#B52448", input: "#586E59", ring: "#396924",
    success: "#296D3B", warning: "#805700", special: "#B33360", scrim: "#FFFFFF",
    viewport: "#37443B", lock: "#965608", assignLeft: "#1465A3", assignRight: "#B33360",
  }, "light"),
  "chocolat-light": palette({
    background: "#EFE7F0", foreground: "#241925", surface: "#FFFFFF",
    primary: "#853763", primaryForeground: "#FFFFFF", secondary: "#DECDE0",
    border: "#BDA7C1", muted: "#E4D7E6", mutedForeground: "#554257", accent: "#EBD4E8",
    destructive: "#B52348", input: "#6B566D", ring: "#853763",
    success: "#286F47", warning: "#805600", special: "#6D3E8A", scrim: "#FFFFFF",
    viewport: "#3E3644", lock: "#965608", assignLeft: "#1963A6", assignRight: "#943464",
  }, "light"),
  daikazoku: palette({
    background: "#ECE7F5", foreground: "#1F1E2C", surface: "#FFFFFF",
    primary: "#B33260", primaryForeground: "#FFFFFF", secondary: "#D9CFF0",
    border: "#B5A7D1", muted: "#E1D9EE", mutedForeground: "#4D4B61", accent: "#D3E5FA",
    destructive: "#B42144", input: "#5D5A75", ring: "#2462A6",
    success: "#256E4D", warning: "#7F5C00", special: "#6B4D9B", scrim: "#FAF8FD",
    viewport: "#3D3C50", lock: "#9A5908", assignLeft: "#2368AA", assignRight: "#B33260",
  }, "light"),
} as const;

export type DangoFbtThemeId = keyof typeof DANGOFBT_THEMES;

export const DEFAULT_THEME_ID: DangoFbtThemeId = "dango-dark";

/** Reactive sRGB hex accent used by 3D skeleton viewports for themed joint lacquer. */
export const activeViewportAccent = signal<string>(DANGOFBT_THEMES[DEFAULT_THEME_ID].colors.primary);

/** Normalizes current and legacy persisted theme IDs into a valid DangoFBT theme ID. */
export function normalizeThemeId(raw: unknown): DangoFbtThemeId {
  if (typeof raw === "string" && Object.hasOwn(DANGOFBT_THEMES, raw)) {
    return raw as DangoFbtThemeId;
  }
  if (raw === "light" || raw === "trans") {
    return "hanami";
  }
  return DEFAULT_THEME_ID;
}

/** Multi-band circular swatch previews for the Appearance settings picker. */
export const THEME_SWATCH_GRADIENTS: Readonly<Record<DangoFbtThemeId, string>> = {
  "dango-dark": "linear-gradient(135deg, #21252B 0% 45%, #36D9D9 45% 75%, #FFB7C5 75% 100%)",
  "chocolat-dark": "linear-gradient(135deg, #1A151B 0% 44%, #3E293B 44% 72%, #E89CB8 72% 100%)",
  "sakura-dark": "linear-gradient(135deg, #22191E 0% 45%, #FF8FB1 45% 78%, #FFE0EA 78% 100%)",
  "matcha-dark": "linear-gradient(135deg, #181F1A 0% 45%, #95C76A 45% 78%, #E4F2D8 78% 100%)",
  oled: "linear-gradient(135deg, #000000 0% 55%, #28B8B8 55% 82%, #FFB7C5 82% 100%)",
  hanami: "linear-gradient(135deg, #FFB7C5 0% 34%, #FFFDF6 34% 67%, #8FAF62 67% 100%)",
  "sakura-light": "linear-gradient(135deg, #FFF5F8 0% 42%, #FCDCE7 42% 72%, #C43464 72% 100%)",
  "matcha-light": "linear-gradient(135deg, #F6FAF3 0% 42%, #DFEDD6 42% 72%, #42732B 72% 100%)",
  "chocolat-light": "linear-gradient(135deg, #F9F4F8 0% 42%, #EEDCEB 42% 72%, #8F3F6B 72% 100%)",
  daikazoku: "linear-gradient(135deg, #F7C1CC 0% 20%, #A5CBEB 20% 40%, #FFF2B2 40% 60%, #C2E5D0 60% 80%, #D7C8E8 80% 100%)",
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
export function applyDangoFbtTheme(
  themeId: DangoFbtThemeId,
  options?: { font?: DangoFbtFontId; fallbackFont?: string; uiScalePercent?: number; locale?: string },
) {
  const preset = DANGOFBT_THEMES[normalizeThemeId(themeId)];
  const theme: Record<string, string | number> = {
    ...defaultTheme.cssVars.theme,
    ...scaledTypeTokens(options?.uiScalePercent, options?.locale),
  };
  // Outside Windows, keep the native monospace generic first.
  if (platform.os === "windows") theme["font-mono"] = WINDOWS_MONO_STACK;

  const family = resolveSansFontStack(options?.font ?? "poppins", options?.fallbackFont, options?.locale);
  if (family === undefined) delete theme["font-sans"];
  else theme["font-sans"] = family;

  // NSH publishes token, appearance and accent signals while applying the native theme.
  untracked(() => batch(() => {
    setTheme({ cssVars: { theme, light: preset.colors, dark: preset.colors } });
    setColorScheme(preset.appearance);
    if (activeViewportAccent() !== preset.colors.primary) {
      activeViewportAccent.set(preset.colors.primary);
    }
    const fontFamily = platform.desktop ? family : undefined;
    if (activeSansStyle()?.fontFamily !== fontFamily) {
      activeSansStyle.set(fontFamily ? { fontFamily } : undefined);
    }
  }));
}
