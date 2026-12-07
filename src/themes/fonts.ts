import lexend from "../../assets/fonts/Lexend[HEXP,wght].woff2";
import notoSansScUi from "../../assets/fonts/NotoSansSC-UI[wght].woff2";
import openDyslexic from "../../assets/fonts/OpenDyslexic-Regular.woff";
import "../../assets/fonts/OpenDyslexic-Bold.woff";
import "../../assets/fonts/OpenDyslexic-Italic.woff";
import "../../assets/fonts/OpenDyslexic-Bold-Italic.woff";
import ubuntu from "../../assets/fonts/Ubuntu-R.woff2";

function quoteFamily(name: string): string {
  return /\s/.test(name) && !/^["'].*["']$/.test(name) ? `"${name}"` : name;
}

export const SLIMEVR_SANS_FALLBACK =
  `${quoteFamily(notoSansScUi)}, "Noto Sans CJK SC", "Segoe UI", "Microsoft YaHei UI", "PingFang SC", system-ui, sans-serif`;

export const WINDOWS_MONO_STACK = '"Cascadia Mono", "Consolas", "Noto Sans Mono CJK SC", monospace';

const withFallback = (primary: string): string => `${quoteFamily(primary)}, ${SLIMEVR_SANS_FALLBACK}`;

/** Importing this module registers the bundled faces before the first frame. */
export const SLIMEVR_FONTS = {
  poppins: SLIMEVR_SANS_FALLBACK,
  OpenDyslexic: withFallback(openDyslexic),
  Lexend: withFallback(lexend),
  Ubuntu: withFallback(ubuntu),
  "Noto Sans": SLIMEVR_SANS_FALLBACK,
  "ui-sans-serif": undefined,
} as const;

export type SlimeFontId = keyof typeof SLIMEVR_FONTS;

/** Parses a comma-separated user fallback font list into a CSS-safe family string. */
export function parseFallbackFonts(raw?: string): string {
  if (!raw) return "";
  return raw
    .split(",")
    .map((entry) => entry.trim().replace(/^["']+|["']+$/g, "").trim())
    .filter((entry) => entry.length > 0)
    .map(quoteFamily)
    .join(", ");
}

/** Resolves the effective `font-sans` stack with optional user fallback families. */
export function resolveSansFontStack(font: SlimeFontId, fallbackFont?: string): string | undefined {
  const custom = parseFallbackFonts(fallbackFont);
  if (!custom) return SLIMEVR_FONTS[font];
  switch (font) {
    case "ui-sans-serif":
      return `${custom}, system-ui, sans-serif`;
    case "OpenDyslexic":
      return `${quoteFamily(openDyslexic)}, ${custom}, ${SLIMEVR_SANS_FALLBACK}`;
    case "Lexend":
      return `${quoteFamily(lexend)}, ${custom}, ${SLIMEVR_SANS_FALLBACK}`;
    case "Ubuntu":
      return `${quoteFamily(ubuntu)}, ${custom}, ${SLIMEVR_SANS_FALLBACK}`;
    case "poppins":
    case "Noto Sans":
      return `${quoteFamily(notoSansScUi)}, ${custom}, "Noto Sans CJK SC", "Segoe UI", "Microsoft YaHei UI", "PingFang SC", system-ui, sans-serif`;
  }
}
