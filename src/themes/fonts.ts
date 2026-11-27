import lexend from "../../assets/fonts/Lexend[HEXP,wght].woff2";
import notoSans from "../../assets/fonts/noto-sans-v42-latin-regular.woff2";
import openDyslexic from "../../assets/fonts/OpenDyslexic-Regular.woff";
import "../../assets/fonts/OpenDyslexic-Bold.woff";
import "../../assets/fonts/OpenDyslexic-Italic.woff";
import "../../assets/fonts/OpenDyslexic-Bold-Italic.woff";
import ubuntu from "../../assets/fonts/Ubuntu-R.woff2";
import defaultTheme from "../../theme.json";

/** Importing this module registers the bundled faces before the first frame. */
export const SLIMEVR_FONTS = {
  poppins: defaultTheme.cssVars.theme["font-sans"],
  OpenDyslexic: openDyslexic,
  Lexend: lexend,
  Ubuntu: ubuntu,
  "Noto Sans": notoSans,
  "ui-sans-serif": undefined,
} as const;

export type SlimeFontId = keyof typeof SLIMEVR_FONTS;
