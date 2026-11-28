import { batch, computed, signal } from "nsh";
import {
  ONBOARDING_STEPS, SETTINGS_SECTIONS,
  type DongleRoute, type RouteId, type TrackerKey, type TrackerRoute,
} from "./types";

const STATIC_ROUTES = new Set<string>([
  "/", "/vr-mode", "/checklist", "/firmware-update", "/connecting", "/error-reporting-consent",
  "/settings", "/onboarding",
  ...SETTINGS_SECTIONS.map((section) => `/settings/${section}`),
  ...ONBOARDING_STEPS.map((step) => `/onboarding/${step}`),
]);

/** Resolve an internal link before passing it to the typed router. */
export function parseRoute(path: string): RouteId | null {
  if (STATIC_ROUTES.has(path) || /^\/tracker\/-?\d+\/(?:-?\d+|null)$/.test(path) || /^\/dongle\/[^/?#]+$/.test(path)) {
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

function replaceRoute(history: readonly RouteId[], next: RouteId): readonly RouteId[] {
  const previous = history.slice(0, -1);
  if (previous.at(-1) !== next) previous.push(next);
  return previous;
}

export interface AppRouter {
  route: () => RouteId;
  alonePage: () => boolean;
  canGoBack: () => boolean;
  breakpoints: () => ResponsiveBreakpoints;
  navigate: (route: RouteId, options?: { replace?: boolean; alonePage?: boolean }) => void;
  goBack: () => boolean;
  setWidth: (width: number) => void;
}

/** One navigation history per NSH surface. Pass its measured width from onLayout. */
export function createRouter(initialRoute: RouteId = "/", initialWidth?: number): AppRouter {
  const layout = signal(initialWidth === undefined ? undefined : getBreakpoints(initialWidth));
  const resolvedInitial = resolveRoute(initialRoute, layout());
  const stack = signal<readonly RouteId[]>([resolvedInitial]);
  const alone = signal(resolvedInitial !== "/onboarding/home");
  const route = computed(() => stack().at(-1)!);

  return {
    route,
    alonePage: alone,
    canGoBack: computed(() => stack().length > 1),
    breakpoints: () => layout() ?? DESKTOP,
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
            ? alone()
            : true;
      if (next === prev && nextAlone === alone()) return;
      batch(() => {
        alone.set(nextAlone);
        if (next !== prev) {
          stack.update((history) => options?.replace ? replaceRoute(history, next) : [...history, next]);
        }
      });
    },
    goBack() {
      const history = stack();
      if (history.length === 1) return false;
      const previous = history.slice(0, -1);
      const sizes = layout();
      const current = route();
      while (previous.length > 1 && resolveRoute(previous.at(-1)!, sizes) === current) previous.pop();
      previous[previous.length - 1] = resolveRoute(previous.at(-1)!, sizes);
      stack.set(previous);
      return true;
    },
    setWidth(width) {
      const sizes = getBreakpoints(width);
      const current = route();
      const next = resolveRoute(current, sizes);
      batch(() => {
        layout.set(sizes);
        if (next !== current) stack.update((history) => replaceRoute(history, next));
      });
    },
  };
}
