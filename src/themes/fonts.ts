import { platform, type OS } from "nsh";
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

const scAlternatives = '"Noto Sans CJK SC", "Segoe UI", "Microsoft YaHei UI", "PingFang SC", system-ui, sans-serif';
export const DANGOFBT_SANS_FALLBACK = `${quoteFamily(notoSansScUi)}, ${scAlternatives}`;

export const WINDOWS_MONO_STACK = '"Cascadia Mono", "Consolas", "Noto Sans Mono CJK SC", monospace';

const customPrimaries = { OpenDyslexic: openDyslexic, Lexend: lexend, Ubuntu: ubuntu };
const withFallback = (primary: string): string => `${quoteFamily(primary)}, ${DANGOFBT_SANS_FALLBACK}`;

/** Importing this module registers the bundled faces before the first frame. */
export const DANGOFBT_FONTS = {
  poppins: DANGOFBT_SANS_FALLBACK,
  OpenDyslexic: withFallback(customPrimaries.OpenDyslexic),
  Lexend: withFallback(customPrimaries.Lexend),
  Ubuntu: withFallback(customPrimaries.Ubuntu),
  "Noto Sans": DANGOFBT_SANS_FALLBACK,
  "ui-sans-serif": undefined,
} as const;

export type DangoFbtFontId = keyof typeof DANGOFBT_FONTS;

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

const traditional = {
  windows: "Microsoft JhengHei UI",
  macos: "PingFang TC",
  linux: "Noto Sans CJK TC",
  alternatives: ["Noto Sans TC", "Microsoft JhengHei"],
};

const regionalFonts = {
  tc: traditional,
  hk: {
    windows: "Noto Sans HK",
    macos: "PingFang HK",
    linux: "Noto Sans CJK HK",
    alternatives: [traditional.windows, traditional.macos, traditional.linux, ...traditional.alternatives],
  },
  ja: {
    windows: "Yu Gothic UI",
    macos: "Hiragino Sans",
    linux: "Noto Sans CJK JP",
    alternatives: ["Noto Sans JP", "Yu Gothic", "Meiryo UI", "Meiryo"],
  },
  ko: {
    windows: "Malgun Gothic",
    macos: "Apple SD Gothic Neo",
    linux: "Noto Sans CJK KR",
    alternatives: ["Noto Sans KR"],
  },
};

function regionalFont(locale: string) {
  const [language, scriptOrRegion, region] = locale.toLowerCase().split(/[-_]/);
  if (language === "ja" || language === "ko") return regionalFonts[language];
  if (language !== "zh" || scriptOrRegion === "hans") return;
  const territory = scriptOrRegion === "hant" ? region : scriptOrRegion;
  if (territory === "hk" || territory === "mo") return regionalFonts.hk;
  if (scriptOrRegion === "hant" || territory === "tw") return regionalFonts.tc;
}

/** Resolves the effective `font-sans` stack with optional user fallback families. */
export function resolveSansFontStack(
  font: DangoFbtFontId,
  fallbackFont?: string,
  locale?: string,
  os: OS = platform.os,
): string | undefined {
  const custom = parseFallbackFonts(fallbackFont);
  if (font === "ui-sans-serif") return custom ? `${custom}, system-ui, sans-serif` : undefined;

  const desktop = os === "windows" || os === "macos" || os === "linux";
  const regional = desktop && locale && regionalFont(locale);
  if (!custom && !regional) return DANGOFBT_FONTS[font];

  let primary = quoteFamily(notoSansScUi);
  let tail = scAlternatives;
  if (desktop && regional) {
    const preferred = regional[os];
    primary = quoteFamily(preferred);
    const alternatives = [regional.windows, regional.macos, regional.linux, ...regional.alternatives]
      .filter((name) => name !== preferred)
      .map(quoteFamily);
    tail = `${alternatives.join(", ")}, ${DANGOFBT_SANS_FALLBACK}`;
  }

  const userFallback = custom ? `, ${custom}` : "";
  if (font === "poppins" || font === "Noto Sans") return `${primary}${userFallback}, ${tail}`;
  return `${quoteFamily(customPrimaries[font])}${userFallback}, ${primary}, ${tail}`;
}
