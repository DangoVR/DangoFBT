import { Image, token } from "nsh";

// A 24-point line grid with round caps and 2-point strokes throughout.
const paths = {
  "activity": "M3 12h4l3-7 4 14 3-7h4",
  "alert-circle": "M12 8v4m0 4h.01M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0Z",
  "alert-triangle": "M10.3 4.1 2.5 17.6A2 2 0 0 0 4.2 21h15.6a2 2 0 0 0 1.7-3.4L13.7 4.1a2 2 0 0 0-3.4 0ZM12 9v4m0 4h.01",
  "arrow-down": "M12 5v14m-7-7 7 7 7-7",
  "arrow-left": "M19 12H5m7-7-7 7 7 7",
  "arrow-right": "M5 12h14m-7-7 7 7-7 7",
  "arrow-up": "M12 19V5m-7 7 7-7 7 7",
  "battery": "M5 7h13a2 2 0 0 1 2 2v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2Zm18 3v4M7 10v4m4-4v4m4-4v4",
  "bone": "M8.5 10.5 13.5 5.5a3 3 0 1 1 5-3 3 3 0 1 1 3 5l-5 5a3 3 0 1 1-5 3 3 3 0 1 1-3-5Z",
  "check": "m5 12 4 4L19 6",
  "checklist": "m3 6 2 2 3-3m-5 9 2 2 3-3m4-6h9m-9 8h9m-9 5h9",
  "chevron-down": "m6 9 6 6 6-6",
  "chevron-left": "m15 6-6 6 6 6",
  "chevron-right": "m9 6 6 6-6 6",
  "chevron-up": "m6 15 6-6 6 6",
  "circle": "M20 12a8 8 0 1 1-16 0 8 8 0 0 1 16 0Z",
  "clock": "M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0Zm-10-5v5l3 2",
  "close": "m6 6 12 12M18 6 6 18",
  "download": "M12 3v12m-5-5 5 5 5-5M5 15v4a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-4",
  "external-link": "M13 5h6v6m0-6-8 8m6 1v5H5V7h5",
  "eye-off": "M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49M14.084 14.158a3 3 0 0 1-4.242-4.242M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143M2 2l20 20",
  "home": "m3 10 9-7 9 7v10h-6v-6H9v6H3Z",
  "info": "M12 11v5m0-8h.01M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0Z",
  "loader": "M21 12a9 9 0 1 1-9-9",
  "menu": "M4 6h16M4 12h16M4 18h16",
  "minus": "M5 12h14",
  "moon": "M20.9 13.3A9 9 0 0 1 10.7 3.1a9 9 0 1 0 10.2 10.2Z",
  "more": "M13 12a1 1 0 1 1-2 0 1 1 0 0 1 2 0ZM20 12a1 1 0 1 1-2 0 1 1 0 0 1 2 0ZM6 12a1 1 0 1 1-2 0 1 1 0 0 1 2 0Z",
  "pause": "M9 5H6v14h3Zm9 0h-3v14h3Z",
  "play": "m8 5 12 7-12 7Z",
  "plus": "M12 5v14M5 12h14",
  "radio": "M12 12h.01M8.5 8.5a5 5 0 0 0 0 7m7-7a5 5 0 0 1 0 7M5.6 5.6a9 9 0 0 0 0 12.8m12.8-12.8a9 9 0 0 1 0 12.8",
  "record": "M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0Zm-5 0a4 4 0 1 1-8 0 4 4 0 0 1 8 0Z",
  "reset": "M3 12a9 9 0 1 1 3 6.7M3 5v7h7",
  "search": "M17 11A6 6 0 1 1 5 11a6 6 0 0 1 12 0Zm-1.7 4.3L21 21",
  "settings": "M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2ZM15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0Z",
  "sliders": "M4 7h6m4 0h6M4 17h10m4 0h2M10 4v6m4 4v6m0-16v6m4 4v6",
  "tracker": "M9 5h6a3 3 0 0 1 3 3v8a3 3 0 0 1-3 3H9a3 3 0 0 1-3-3V8a3 3 0 0 1 3-3ZM6 9H3a1 1 0 0 0-1 1v4a1 1 0 0 0 1 1h3M18 9h3a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1h-3M12 10h.01M10 15h4",
  "wifi": "M3.14 10.92a11.1 11.1 0 0 1 17.73 0M6.09 13.15a7.4 7.4 0 0 1 11.82 0M9.05 15.37a3.7 3.7 0 0 1 5.91 0M12 16.45a1.25 1.25 0 1 1 0 2.5 1.25 1.25 0 0 1 0-2.5Z",
  "wifi-off": "M3.14 10.92A11.1 11.1 0 0 1 5.48 8.62M10.84 6.56A11.1 11.1 0 0 1 20.86 10.92M6.09 13.15A7.4 7.4 0 0 1 10.21 10.42M15.01 10.84A7.4 7.4 0 0 1 17.91 13.15M9.05 15.37A3.7 3.7 0 0 1 13.14 14.08M3 5l18 15M12 16.45a1.25 1.25 0 1 1 0 2.5 1.25 1.25 0 0 1 0-2.5Z",
} as const;

export type IconName = keyof typeof paths;
export type IconTone = "foreground" | "muted-foreground" | "primary" | "primary-foreground" |
  "secondary-foreground" | "accent-foreground" | "ring" | "success" | "warning" | "warning-text" | "destructive" | "special";

function svgSource(path: string) {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="${path}"/></svg>`;
  return `data:image/svg+xml,${encodeURIComponent(svg)}`;
}

const sources = new Map(Object.entries(paths).map(([name, path]) => [name, svgSource(path)]));

/** Renders a token-tinted SVG. Omit the label for a decorative glyph. */
export function Icon(props: { name: IconName; size?: number; tone?: IconTone; accessibilityLabel?: string; class?: string }) {
  return (
    <Image
      src={sources.get(props.name)!}
      class={`shrink-0 ${props.class ?? ""}`}
      style={{ width: props.size ?? 16, height: props.size ?? 16, tintColor: token(props.tone ?? "foreground") }}
      accessible={props.accessibilityLabel !== undefined}
      accessibilityLabel={props.accessibilityLabel}
      role="image"
    />
  );
}
