import { batch, computed, signal } from "nsh";
import {
  ONBOARDING_STEPS, SETTINGS_SECTIONS,
  type DongleRoute, type PluginRoute, type RouteId, type TrackerKey, type TrackerRoute,
} from "./types";

const STATIC_ROUTES = new Set<string>([
  "/", "/vr-mode", "/checklist", "/recordings", "/firmware-update", "/connecting", "/error-reporting-consent",
  "/settings", "/onboarding",
  ...SETTINGS_SECTIONS.map((section) => `/settings/${section}`),
  ...ONBOARDING_STEPS.map((step) => `/onboarding/${step}`),
]);

function decodePathSegment(segment: string): string | null {
  try {
    return decodeURIComponent(segment);
  } catch {
    return null;
  }
}

/** Decode a receiver detail route (`/dongle/<id>`) back into its receiver id. */
export function parseDongleRoute(route: string): string | null {
  const match = /^\/dongle\/([^/?#]+)$/.exec(route);
  return match ? decodePathSegment(match[1]) : null;
}

/** Decode a plugin navigation route (`/plugin/<id>`) back into its registered page id. */
export function parsePluginRoute(route: string): string | null {
  const match = /^\/plugin\/([^/?#]+)$/.exec(route);
  return match ? decodePathSegment(match[1]) : null;
}

/** Resolve an internal link before passing it to the typed router. */
export function parseRoute(path: string): RouteId | null {
  if (
    STATIC_ROUTES.has(path)
    || /^\/tracker\/-?\d+\/(?:-?\d+|null)$/.test(path)
    || parseDongleRoute(path) !== null
    || parsePluginRoute(path) !== null
  ) {
    return path as RouteId;
  }
  return null;
}

/** The two upstream tracker path segments carry the native slot and generation. */
export function trackerRoute(key: TrackerKey): TrackerRoute {
  return `/tracker/${key.slot}/${key.generation}`;
}

/** Encode the receiver's serial or fallback path key as one path segment. */
export function dongleRoute(id: string): DongleRoute {
  return `/dongle/${encodeURIComponent(id)}`;
}

/** Encode a plugin-registered navigation page id as one path segment. */
export function pluginRoute(id: string): PluginRoute {
  return `/plugin/${encodeURIComponent(id)}`;
}

export const BREAKPOINTS = { desktopShell: 800, settingsTwoColumn: 900, dragDropAssignment: 1100 } as const;

export interface ResponsiveBreakpoints {
  readonly compactShell: boolean;
  readonly settingsTwoColumn: boolean;
  readonly dragDropAssignment: boolean;
}

/** Keep width changes within the same layout range from invalidating downstream bindings. */
const NARROW: ResponsiveBreakpoints = { compactShell: true, settingsTwoColumn: false, dragDropAssignment: false };
const DESKTOP: ResponsiveBreakpoints = { compactShell: false, settingsTwoColumn: false, dragDropAssignment: false };
const TWO_COLUMN: ResponsiveBreakpoints = { compactShell: false, settingsTwoColumn: true, dragDropAssignment: false };
const WIDE: ResponsiveBreakpoints = { compactShell: false, settingsTwoColumn: true, dragDropAssignment: true };

export function getBreakpoints(width: number): ResponsiveBreakpoints {
  if (width < BREAKPOINTS.desktopShell) return NARROW;
  if (width < BREAKPOINTS.settingsTwoColumn) return DESKTOP;
  if (width < BREAKPOINTS.dragDropAssignment) return TWO_COLUMN;
  return WIDE;
}

function resolveRoute(route: RouteId, layout: ResponsiveBreakpoints | undefined): RouteId {
  if (route === "/settings") return "/settings/tracking";
  if (route === "/onboarding") return "/onboarding/home";
  if (route === "/vr-mode" && layout?.compactShell === false) return "/";
  return route;
}

interface HistoryEntry {
  readonly route: RouteId;
  readonly alonePage: boolean;
}

export interface SettingHighlight {
  readonly route: RouteId;
  readonly label: string;
}

const activeHighlight = signal<SettingHighlight | null>(null);
let highlightTimer: ReturnType<typeof setTimeout> | null = null;

/** Reads the currently highlighted setting label (set by Quick Search), if any. */
export function activeSettingHighlight(): SettingHighlight | null {
  return activeHighlight();
}

function setActiveHighlight(next: SettingHighlight | null) {
  if (highlightTimer !== null) {
    clearTimeout(highlightTimer);
    highlightTimer = null;
  }
  activeHighlight.set(next);
  if (next !== null) {
    highlightTimer = setTimeout(() => {
      highlightTimer = null;
      if (activeHighlight() === next) activeHighlight.set(null);
    }, 3000);
  }
}

function replaceRoute(history: readonly HistoryEntry[], next: HistoryEntry): readonly HistoryEntry[] {
  const previous = history.slice(0, -1);
  if (previous.at(-1)?.route !== next.route || previous.at(-1)?.alonePage !== next.alonePage) {
    previous.push(next);
  }
  return previous;
}

export interface AppRouter {
  route: () => RouteId;
  alonePage: () => boolean;
  canGoBack: () => boolean;
  breakpoints: () => ResponsiveBreakpoints;
  highlightedSetting?: () => SettingHighlight | null;
  clearHighlight?: () => void;
  navigate: (route: RouteId, options?: { replace?: boolean; alonePage?: boolean; highlight?: string }) => void;
  goBack: () => boolean;
  setWidth: (width: number) => void;
}

/** One navigation history per NSH surface. Pass its measured width from onLayout. */
export function createRouter(initialRoute: RouteId = "/", initialWidth?: number): AppRouter {
  const layout = signal(initialWidth === undefined ? undefined : getBreakpoints(initialWidth));
  const resolvedInitial = resolveRoute(initialRoute, layout());
  const stack = signal<readonly HistoryEntry[]>([
    { route: resolvedInitial, alonePage: resolvedInitial !== "/onboarding/home" },
  ]);
  const route = computed(() => stack().at(-1)!.route);
  const alonePage = computed(() => stack().at(-1)!.alonePage);

  return {
    route,
    alonePage,
    canGoBack: computed(() => stack().length > 1),
    breakpoints: () => layout() ?? DESKTOP,
    highlightedSetting: activeSettingHighlight,
    clearHighlight: () => setActiveHighlight(null),
    navigate(to, options) {
      const prev = route();
      const next = resolveRoute(to, layout());
      const nextIsOnboarding = next.startsWith("/onboarding/");
      const prevIsOnboarding = prev.startsWith("/onboarding/");
      const nextAlone = options?.alonePage !== undefined
        ? options.alonePage
        : next === "/onboarding/home"
          ? false
          : nextIsOnboarding && prevIsOnboarding
            ? alonePage()
            : true;
      const nextHighlight = options?.highlight?.trim()
        ? { route: next, label: options.highlight.trim() }
        : null;
      if (next === prev && nextAlone === alonePage() && !nextHighlight) {
        setActiveHighlight(null);
        return;
      }
      batch(() => {
        setActiveHighlight(nextHighlight);
        if (next !== prev || nextAlone !== alonePage()) {
          const entry: HistoryEntry = { route: next, alonePage: nextAlone };
          stack.update((history) => (options?.replace || next === prev) ? replaceRoute(history, entry) : [...history, entry]);
        }
      });
    },
    goBack() {
      const history = stack();
      if (history.length === 1) return false;
      const previous = history.slice(0, -1);
      const sizes = layout();
      const current = route();
      while (previous.length > 1 && resolveRoute(previous.at(-1)!.route, sizes) === current) previous.pop();
      const top = previous[previous.length - 1]!;
      previous[previous.length - 1] = { route: resolveRoute(top.route, sizes), alonePage: top.alonePage };
      batch(() => {
        setActiveHighlight(null);
        stack.set(previous);
      });
      return true;
    },
    setWidth(width) {
      const sizes = getBreakpoints(width);
      const current = stack().at(-1)!;
      const next = resolveRoute(current.route, sizes);
      batch(() => {
        layout.set(sizes);
        if (next !== current.route) {
          stack.update((history) => replaceRoute(history, { route: next, alonePage: current.alonePage }));
        }
      });
    },
  };
}
