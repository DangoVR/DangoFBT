import { batch, effect, signal, untracked } from "nsh";
import { isDesktopSelfUpdateSupported } from "../lib/platformCapabilities";
import type { UpdateChannel } from "./updates";

export const ANNOUNCEMENTS_REFRESH_INTERVAL_MS = 30 * 60_000;
export const ANNOUNCEMENTS_STARTUP_DELAY_MS = 3_000;

export type AnnouncementCategory = "event" | "notice" | "update" | "maintenance";
export type AnnouncementErrorKind = "refresh" | "action";

export interface AnnouncementItem {
  readonly id: string;
  readonly category: AnnouncementCategory;
  readonly publishedAt: string;
  readonly pinned: boolean;
  readonly read: boolean;
  readonly title: string;
  readonly body: string;
}

export interface AnnouncementsSnapshot {
  readonly supported: boolean;
  readonly fetchedAtMs: number;
  readonly unreadCount: number;
  readonly items: readonly AnnouncementItem[];
}

export interface AnnouncementsSessionAdapter {
  announcementsSnapshot(locale: string, channel: string): Promise<unknown>;
  announcementsRefresh(locale: string, channel: string): Promise<unknown>;
  announcementsMarkRead(id: string, locale: string, channel: string): Promise<unknown>;
  announcementsMarkAllRead(locale: string, channel: string): Promise<unknown>;
  announcementsClearReadState?(locale: string, channel: string): Promise<unknown>;
  reloadFromStorage?(locale: string, channel: string): Promise<unknown>;
}

/** Backwards-compatible alias for `AnnouncementsSessionAdapter`. */
export type NativeAnnouncementsSessionAdapter = AnnouncementsSessionAdapter;

export interface AnnouncementsControllerOptions {
  session: AnnouncementsSessionAdapter;
  locale: () => string;
  channel: () => UpdateChannel;
  desktopSupported?: boolean;
  now?: () => number;
  scheduleDelayed?: (fn: () => void, delayMs: number) => () => void;
}

export interface AnnouncementsController {
  readonly supported: () => boolean;
  readonly loaded: () => boolean;
  readonly loading: () => boolean;
  readonly mutating: () => boolean;
  readonly items: () => readonly AnnouncementItem[];
  readonly unreadCount: () => number;
  readonly fetchedAtMs: () => number;
  readonly error: () => string | null;
  readonly errorKind: () => AnnouncementErrorKind | null;
  loadCached(): Promise<void>;
  reloadFromStorage(): Promise<void>;
  refresh(options?: { background?: boolean }): Promise<boolean>;
  markRead(id: string): Promise<boolean>;
  markAllRead(): Promise<boolean>;
  clearReadState(): Promise<void>;
  retryError(): Promise<boolean>;
  maybeStartBackgroundRefresh(): void;
  dispose(): void;
}

function normalizeCategory(raw: unknown): AnnouncementCategory {
  if (raw === "event" || raw === "update" || raw === "maintenance" || raw === "notice") {
    return raw;
  }
  return "notice";
}

function parseAnnouncementItem(raw: unknown): AnnouncementItem | null {
  if (!raw || typeof raw !== "object") return null;
  const obj = raw as Record<string, unknown>;
  const id = typeof obj.id === "string" ? obj.id.trim() : "";
  const title = typeof obj.title === "string" ? obj.title : "";
  const body = typeof obj.body === "string" ? obj.body : "";
  const publishedAt = typeof obj.publishedAt === "string" ? obj.publishedAt : "";
  if (!id || !title) return null;
  return {
    id,
    category: normalizeCategory(obj.category),
    publishedAt,
    pinned: obj.pinned === true,
    read: obj.read === true,
    title,
    body,
  };
}

export function parseAnnouncementsSnapshot(raw: unknown): AnnouncementsSnapshot {
  if (!raw || typeof raw !== "object") {
    return { supported: false, fetchedAtMs: 0, unreadCount: 0, items: [] };
  }
  const obj = raw as Record<string, unknown>;
  const supported = obj.supported === true;
  const fetchedAtMs = typeof obj.fetchedAtMs === "number" && Number.isFinite(obj.fetchedAtMs) && obj.fetchedAtMs >= 0
    ? Math.trunc(obj.fetchedAtMs)
    : 0;
  const rawItems = Array.isArray(obj.items) ? obj.items : [];
  const items: AnnouncementItem[] = [];
  for (const entry of rawItems) {
    const parsed = parseAnnouncementItem(entry);
    if (parsed) items.push(parsed);
  }
  const derivedUnread = items.reduce((acc, item) => acc + (item.read ? 0 : 1), 0);
  const unreadCount = typeof obj.unreadCount === "number" && Number.isFinite(obj.unreadCount) && obj.unreadCount >= 0
    ? Math.trunc(obj.unreadCount)
    : derivedUnread;
  return {
    supported,
    fetchedAtMs,
    unreadCount,
    items,
  };
}

function formatError(cause: unknown): string {
  if (cause instanceof Error && cause.message.trim().length > 0) {
    return cause.message.trim();
  }
  const text = String(cause ?? "").trim();
  return text.length > 0 ? text : "Unknown error";
}

function defaultScheduleDelayed(fn: () => void, delayMs: number): () => void {
  const timer = setTimeout(fn, delayMs);
  return () => clearTimeout(timer);
}

export function createAnnouncementsController(
  options: AnnouncementsControllerOptions,
): AnnouncementsController {
  const desktopSupported = options.desktopSupported ?? isDesktopSelfUpdateSupported();
  const now = options.now ?? (() => Date.now());
  const scheduleDelayed = options.scheduleDelayed ?? defaultScheduleDelayed;

  const supported = signal<boolean>(desktopSupported);
  const loaded = signal<boolean>(!desktopSupported);
  const loading = signal<boolean>(false);
  const mutating = signal<boolean>(false);
  const items = signal<readonly AnnouncementItem[]>([]);
  const unreadCount = signal<number>(0);
  const fetchedAtMs = signal<number>(0);
  const error = signal<string | null>(null);
  const errorKind = signal<AnnouncementErrorKind | null>(null);

  let disposed = false;
  let activeRefresh: Promise<boolean> | null = null;
  let activeRefreshForeground = false;
  let retryAction: (() => Promise<boolean>) | null = null;
  let startupStarted = false;
  let cancelStartupTimer: (() => void) | null = null;
  // Separate generations:
  // - `loadGen` invalidates older cache reads when a newer loadCached, refresh commit, or mutation commit lands
  //   (without invalidating an in-flight loadCached just because a refresh started and might fail).
  // - `mutationGen` advances on markRead/markAllRead and refresh commits so a slower refresh cannot
  //   clobber a newer read-state mutation.
  let loadGen = 0;
  let mutationGen = 0;
  let mutatingCount = 0;

  function applySnapshot(snapshot: AnnouncementsSnapshot): void {
    batch(() => {
      supported.set(snapshot.supported);
      loaded.set(true);
      items.set(snapshot.items);
      unreadCount.set(snapshot.unreadCount);
      fetchedAtMs.set(snapshot.fetchedAtMs);
    });
  }

  function clearError(onlyKind?: AnnouncementErrorKind): void {
    if (onlyKind !== undefined && untracked(() => errorKind()) !== onlyKind) return;
    retryAction = null;
    batch(() => {
      error.set(null);
      errorKind.set(null);
    });
  }

  function setErrorState(
    kind: AnnouncementErrorKind,
    message: string,
    retry: () => Promise<boolean>,
  ): void {
    retryAction = retry;
    batch(() => {
      error.set(message);
      errorKind.set(kind);
    });
  }

  function contextMatches(requestedLocale: string, requestedChannel: UpdateChannel): boolean {
    return untracked(() => options.locale()) === requestedLocale
      && untracked(() => options.channel()) === requestedChannel;
  }

  async function loadCached(): Promise<void> {
    if (disposed || !desktopSupported) return;
    const gen = ++loadGen;
    const reqLocale = untracked(() => options.locale());
    const reqChannel = untracked(() => options.channel());
    try {
      const raw = await options.session.announcementsSnapshot(reqLocale, reqChannel);
      if (disposed || gen !== loadGen) return;
      if (!contextMatches(reqLocale, reqChannel)) {
        void loadCached();
        return;
      }
      applySnapshot(parseAnnouncementsSnapshot(raw));
    } catch {
      if (disposed || gen !== loadGen) return;
      loaded.set(true);
    }
  }

  async function reloadFromStorage(): Promise<void> {
    if (disposed || !desktopSupported) return;
    const gen = ++loadGen;
    mutationGen += 1;
    const reqLocale = untracked(() => options.locale());
    const reqChannel = untracked(() => options.channel());
    try {
      const raw = options.session.reloadFromStorage
        ? await options.session.reloadFromStorage(reqLocale, reqChannel)
        : await options.session.announcementsSnapshot(reqLocale, reqChannel);
      if (disposed || gen !== loadGen) return;
      if (!contextMatches(reqLocale, reqChannel)) {
        await reloadFromStorage();
        return;
      }
      applySnapshot(parseAnnouncementsSnapshot(raw));
    } catch {
      if (disposed || gen !== loadGen) return;
      loaded.set(true);
    }
  }

  async function refresh(refreshOptions?: { background?: boolean }): Promise<boolean> {
    if (disposed || !desktopSupported) return false;
    const background = refreshOptions?.background === true;
    if (activeRefresh) {
      if (!background) {
        activeRefreshForeground = true;
        clearError("refresh");
      }
      return activeRefresh;
    }

    activeRefreshForeground = !background;
    const requestedLocale = untracked(() => options.locale());
    const requestedChannel = untracked(() => options.channel());
    const startMutationGen = mutationGen;

    const run = (async (): Promise<boolean> => {
      loading.set(true);
      if (!background) {
        clearError("refresh");
      }
      try {
        const raw = await options.session.announcementsRefresh(requestedLocale, requestedChannel);
        if (disposed) return false;
        const parsed = parseAnnouncementsSnapshot(raw);
        clearError("refresh");
        // If a read mutation or locale/channel switch happened while refresh was in flight,
        // do not overwrite with a potentially stale projection — re-project from Rust's combined state.
        if (mutationGen !== startMutationGen || !contextMatches(requestedLocale, requestedChannel)) {
          batch(() => {
            supported.set(parsed.supported);
            fetchedAtMs.set(parsed.fetchedAtMs);
          });
          await loadCached();
          return true;
        }
        loadGen += 1;
        mutationGen += 1;
        applySnapshot(parsed);
        return true;
      } catch (cause) {
        if (disposed) return false;
        if (activeRefreshForeground) {
          setErrorState("refresh", formatError(cause), () => refresh({ background: false }));
        }
        return false;
      } finally {
        if (!disposed) {
          loading.set(false);
        }
        activeRefresh = null;
        activeRefreshForeground = false;
      }
    })();

    activeRefresh = run;
    return run;
  }

  async function runReadMutation(
    exec: (loc: string, ch: UpdateChannel) => Promise<unknown>,
    retry: () => Promise<boolean>,
  ): Promise<boolean> {
    if (disposed || !desktopSupported) return false;
    const reqLocale = untracked(() => options.locale());
    const reqChannel = untracked(() => options.channel());
    const startMutGen = ++mutationGen;
    mutatingCount += 1;
    mutating.set(true);
    try {
      const raw = await exec(reqLocale, reqChannel);
      if (disposed) return false;
      clearError("action");
      if (!contextMatches(reqLocale, reqChannel) || mutationGen !== startMutGen) {
        await loadCached();
        return true;
      }
      loadGen += 1;
      mutationGen += 1;
      applySnapshot(parseAnnouncementsSnapshot(raw));
      return true;
    } catch (cause) {
      if (!disposed && untracked(() => options.channel()) === reqChannel) {
        setErrorState("action", formatError(cause), retry);
      }
      return false;
    } finally {
      mutatingCount = Math.max(0, mutatingCount - 1);
      if (!disposed && mutatingCount === 0) {
        mutating.set(false);
      }
    }
  }

  function markRead(id: string): Promise<boolean> {
    const trimmed = id.trim();
    if (!trimmed) return Promise.resolve(false);
    return runReadMutation(
      (loc, ch) => options.session.announcementsMarkRead(trimmed, loc, ch),
      () => markRead(trimmed),
    );
  }

  function markAllRead(): Promise<boolean> {
    return runReadMutation(
      (loc, ch) => options.session.announcementsMarkAllRead(loc, ch),
      () => markAllRead(),
    );
  }

  async function clearReadState(): Promise<void> {
    if (disposed || !desktopSupported || !options.session.announcementsClearReadState) return;
    const reqLocale = untracked(() => options.locale());
    const reqChannel = untracked(() => options.channel());
    const startMutGen = ++mutationGen;
    mutatingCount += 1;
    mutating.set(true);
    try {
      const raw = await options.session.announcementsClearReadState(reqLocale, reqChannel);
      if (disposed) return;
      clearError("action");
      if (!contextMatches(reqLocale, reqChannel) || mutationGen !== startMutGen) {
        await loadCached();
        return;
      }
      loadGen += 1;
      mutationGen += 1;
      applySnapshot(parseAnnouncementsSnapshot(raw));
    } catch (cause) {
      if (!disposed) {
        setErrorState("action", formatError(cause), async () => {
          try {
            await clearReadState();
            return !disposed;
          } catch {
            return false;
          }
        });
      }
      throw cause;
    } finally {
      mutatingCount = Math.max(0, mutatingCount - 1);
      if (!disposed && mutatingCount === 0) {
        mutating.set(false);
      }
    }
  }

  async function retryError(): Promise<boolean> {
    if (disposed || !desktopSupported) return false;
    const action = retryAction;
    if (action) return action();
    return refresh({ background: false });
  }

  // Re-project cached announcements whenever locale or update channel changes,
  // including during initial startup load so a stale snapshot never sticks.
  let hasObservedContext = false;
  let lastObservedLocale = "";
  let lastObservedChannel: UpdateChannel = "stable";
  effect(() => {
    const loc = options.locale();
    const ch = options.channel();
    if (!desktopSupported || disposed) return;
    if (!hasObservedContext) {
      hasObservedContext = true;
      lastObservedLocale = loc;
      lastObservedChannel = ch;
      return;
    }
    if (loc === lastObservedLocale && ch === lastObservedChannel) return;
    const channelChanged = ch !== lastObservedChannel;
    lastObservedLocale = loc;
    lastObservedChannel = ch;
    if (channelChanged) {
      // Clear stale channel-scoped action errors/retries on the next microtask so we never write signals inside an effect.
      retryAction = null;
      queueMicrotask(() => {
        if (!disposed) clearError("action");
      });
    }
    if (startupStarted || untracked(() => loaded())) {
      void loadCached();
    }
  });

  function maybeStartBackgroundRefresh(): void {
    if (disposed || !desktopSupported || startupStarted) return;
    startupStarted = true;
    void loadCached();
    cancelStartupTimer = scheduleDelayed(() => {
      cancelStartupTimer = null;
      if (disposed || !untracked(() => supported())) return;
      const last = untracked(() => fetchedAtMs());
      if (last > 0 && now() - last < ANNOUNCEMENTS_REFRESH_INTERVAL_MS) return;
      void refresh({ background: true });
    }, ANNOUNCEMENTS_STARTUP_DELAY_MS);
  }

  function dispose(): void {
    disposed = true;
    retryAction = null;
    if (cancelStartupTimer) {
      cancelStartupTimer();
      cancelStartupTimer = null;
    }
  }

  return {
    supported: () => supported(),
    loaded: () => loaded(),
    loading: () => loading(),
    mutating: () => mutating(),
    items: () => items(),
    unreadCount: () => unreadCount(),
    fetchedAtMs: () => fetchedAtMs(),
    error: () => error(),
    errorKind: () => errorKind(),
    loadCached,
    reloadFromStorage,
    refresh,
    markRead,
    markAllRead,
    clearReadState,
    retryError,
    maybeStartBackgroundRefresh,
    dispose,
  };
}
