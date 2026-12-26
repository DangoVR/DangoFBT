import { batch, computed, effect, openUrl, platform, signal, untracked } from "nsh";
import {
  checkForUpdate as nshCheckForUpdate,
  downloadUpdate as nshDownloadUpdate,
  installAndRestart as nshInstallAndRestart,
  shellInfo as nshShellInfo,
  type AppUpdate,
  type DownloadUpdateOptions,
  type ShellInfo,
  type UpdateCheckOptions,
  type UpdateProgress,
} from "nsh/updater";
import { isDesktopSelfUpdateSupported } from "../lib/platformCapabilities";

/** Cooldown for automatic startup checks on stable and beta channels (15 minutes). */
export const AUTO_UPDATE_COOLDOWN_MS = 15 * 60_000;
/** Delay before firing startup background checks so short headless runs exit quietly. */
export const STARTUP_UPDATE_CHECK_DELAY_MS = 2_500;

export function autoUpdateCooldownMsForChannel(channel: UpdateChannel): number {
  return channel === "nightly" ? 0 : AUTO_UPDATE_COOLDOWN_MS;
}

export function canDeferSteamVrDriverForRoute(
  route: UpdateRouteKind,
  platformOs: string = platform.os,
): boolean {
  return route === "windows-setup" || (route === "standalone" && platformOs !== "windows");
}

export type UpdateChannel = "stable" | "beta" | "nightly";

export type UpdateDistribution =
  | "windows-installed"
  | "standalone"
  | "standalone-mixed"
  | "standalone-readonly"
  | "managed"
  | "mobile"
  | "development"
  | "unknown";

export type ManagedPackageFormat = "flatpak" | "appimage" | "system";

export type ActivityBlockerKind = "bvh" | "motion" | "calibration" | "firmware" | "steamvr";

export type UpdateRouteKind = "windows-setup" | "standalone" | "manual";

export type AppUpdatePhase =
  | "unavailable"
  | "idle"
  | "checking"
  | "up-to-date"
  | "no-platform-asset"
  | "available"
  | "downloading"
  | "ready-to-install"
  | "installing"
  | "failed";

export interface AppUpdateEnvironment {
  readonly distribution: UpdateDistribution;
  readonly managedFormat: ManagedPackageFormat | null;
  readonly updaterConfigured: boolean;
  readonly canInstallWindowsSetup: boolean;
  readonly canInstallStandalone: boolean;
  readonly appId: string;
  readonly runningVersion: string;
  readonly runningBuild: number;
  readonly defaultChannel: UpdateChannel;
  readonly availableChannels: readonly UpdateChannel[];
  readonly extraUserEntries: readonly string[];
  readonly failureLog: string | null;
}

export interface AppUpdateActivityBlockers {
  readonly bvhRecording: boolean;
  readonly motionRecording: boolean;
  readonly calibrating: boolean;
  readonly firmwareFlashing: boolean;
  readonly steamvrRunning: boolean;
  readonly connectedTrackers: number;
}

export interface WindowsSetupOffer {
  readonly offerId: number;
  readonly channel: UpdateChannel;
  readonly version: string;
  readonly notes: string | null;
  readonly size: number;
  readonly sha256: string;
  readonly alreadyStaged: boolean;
}

export interface WindowsSetupDownloadResult {
  readonly offerId: number;
  readonly version: string;
  readonly stagedPath: string;
  readonly size: number;
  readonly sha256: string;
}

export interface UpdateOffer {
  readonly route: UpdateRouteKind;
  readonly version: string;
  readonly channel: UpdateChannel;
  readonly notes: string | null;
  readonly url: string | null;
  readonly offerId: number | null;
  readonly size: number | null;
  readonly alreadyStaged: boolean;
  readonly canAutoInstall: boolean;
}

export interface UpdateDownloadProgress {
  readonly received: number;
  readonly total: number | null;
  readonly percent: number | null;
}

export interface NshUpdaterAdapter {
  shellInfo(): ShellInfo | null;
  checkForUpdate(options?: UpdateCheckOptions | null): Promise<AppUpdate | null>;
  downloadUpdate(
    onProgress?: ((progress: UpdateProgress) => void) | null,
    options?: DownloadUpdateOptions | null,
  ): Promise<void>;
  installAndRestart(): Promise<void>;
}

export interface NativeUpdaterSessionAdapter {
  appUpdateEnvironment?(): unknown;
  appUpdateEnvironmentAsync?(): Promise<unknown>;
  appUpdateActivityBlockers(): unknown;
  appUpdateActivityBlockersFreshAsync?(): Promise<unknown>;
  checkWindowsSetupUpdate(channel: string, locale: string): Promise<unknown>;
  downloadWindowsSetupUpdate(
    offerId: number,
    onProgress: (progress: unknown) => void,
  ): Promise<unknown>;
  cancelWindowsSetupDownload(): void;
  invalidateWindowsSetupOffer(): void;
  prepareWindowsSetupHandoff(offerId: number): Promise<unknown>;
  clearAppUpdateFailureLog(): void;
  setPreference?(key: string, value: unknown): unknown;
}

export type OpenUrlOutcome = { readonly opened?: boolean } | void;

export interface AppUpdateControllerOptions {
  session: NativeUpdaterSessionAdapter;
  updater?: NshUpdaterAdapter;
  desktopSelfUpdateSupported?: boolean;
  platformOs?: string;
  locale: () => string;
  channel: () => UpdateChannel;
  autoCheckUpdates: () => boolean;
  lastUpdateCheckAt: () => number;
  setChannel: (channel: UpdateChannel) => Promise<void> | void;
  setAutoCheckUpdates: (enabled: boolean) => Promise<void> | void;
  setLastUpdateCheckAt: (timestampMs: number) => Promise<void> | void;
  /** Runs single server shutdown and guarantees `Application.quit()` after a committed Windows Setup handoff. */
  quitForCommittedUpdate: () => Promise<void>;
  openDownloadUrl?: (url: string) => Promise<OpenUrlOutcome> | OpenUrlOutcome;
  now?: () => number;
  scheduleBackground?: (fn: () => void) => () => void;
}

export interface AppUpdateController {
  readonly environment: () => AppUpdateEnvironment;
  readonly environmentLoaded: () => boolean;
  readonly shellBuild: () => number | null;
  readonly isAvailable: () => boolean;
  readonly phase: () => AppUpdatePhase;
  readonly channel: () => UpdateChannel;
  readonly availableChannels: () => readonly UpdateChannel[];
  readonly pendingChannel: () => UpdateChannel | null;
  readonly autoCheckUpdates: () => boolean;
  readonly checkedChannel: () => UpdateChannel | null;
  readonly offer: () => UpdateOffer | null;
  readonly noPlatformVersion: () => string | null;
  readonly progress: () => UpdateDownloadProgress | null;
  readonly error: () => string | null;
  readonly blockers: () => readonly ActivityBlockerKind[];
  readonly steamvrRunning: () => boolean;
  readonly canDeferSteamVrDriver: () => boolean;
  readonly connectedTrackersCount: () => number;
  readonly confirmTrackersCount: () => number | null;
  readonly promptOpen: () => boolean;
  readonly failureLog: () => string | null;
  readonly availableUpdateVersion: () => string | null;
  ready(): Promise<void>;
  checkForUpdates(options?: { background?: boolean }): Promise<UpdateOffer | null>;
  downloadUpdate(): Promise<boolean>;
  cancelDownload(): void;
  requestInstallAndRestart(options?: { confirmedConnectedTrackers?: boolean }): Promise<boolean>;
  confirmInstallAndRestart(): Promise<boolean>;
  dismissTrackerConfirm(): void;
  openPrompt(): void;
  dismissPrompt(): void;
  retry(): Promise<void>;
  openDownloadPage(): Promise<boolean>;
  selectChannel(channel: UpdateChannel): Promise<void>;
  setAutoCheckUpdates(enabled: boolean): Promise<void>;
  dismissFailureLog(): void;
  maybeStartBackgroundCheck(): boolean;
  dispose(): void;
}

const KNOWN_DISTRIBUTIONS: ReadonlySet<UpdateDistribution> = new Set([
  "windows-installed",
  "standalone",
  "standalone-mixed",
  "standalone-readonly",
  "managed",
  "mobile",
  "development",
  "unknown",
]);

function isUpdateChannel(value: unknown): value is UpdateChannel {
  return value === "stable" || value === "beta" || value === "nightly";
}

function isManagedFormat(value: unknown): value is ManagedPackageFormat {
  return value === "flatpak" || value === "appimage" || value === "system";
}

export function readShellInfo(): ShellInfo | null {
  try {
    return nshShellInfo();
  } catch {
    return null;
  }
}

export function createDefaultNshUpdaterAdapter(): NshUpdaterAdapter {
  return {
    shellInfo: readShellInfo,
    checkForUpdate: (options) => nshCheckForUpdate(options),
    downloadUpdate: (onProgress, options) => nshDownloadUpdate(onProgress, options),
    installAndRestart: () => nshInstallAndRestart(),
  };
}

export function parseAppUpdateEnvironment(
  raw: unknown,
  shell: ShellInfo | null = null,
): AppUpdateEnvironment {
  const obj = raw && typeof raw === "object" ? (raw as Record<string, unknown>) : {};
  const distribution: UpdateDistribution =
    typeof obj.distribution === "string" && KNOWN_DISTRIBUTIONS.has(obj.distribution as UpdateDistribution)
      ? (obj.distribution as UpdateDistribution)
      : "unknown";
  const managedFormat: ManagedPackageFormat | null = isManagedFormat(obj.managedFormat)
    ? obj.managedFormat
    : null;
  const updaterConfigured = obj.updaterConfigured === true;
  const canInstallWindowsSetup = distribution === "windows-installed" && obj.canInstallWindowsSetup === true;
  const canInstallStandalone = distribution === "standalone" && obj.canInstallStandalone === true;
  const appId = typeof obj.appId === "string" ? obj.appId : "";
  const runningVersion = typeof obj.runningVersion === "string" ? obj.runningVersion : (shell?.version ?? "");
  const rawBuild = typeof obj.runningBuild === "number" && Number.isFinite(obj.runningBuild) && obj.runningBuild >= 0
    ? Math.trunc(obj.runningBuild)
    : 0;
  const shellBuild = typeof shell?.build === "number" && Number.isFinite(shell.build) && shell.build > 0
    ? Math.trunc(shell.build)
    : 0;
  const defaultChannel: UpdateChannel = isUpdateChannel(obj.defaultChannel) ? obj.defaultChannel : "stable";
  const parsedChannels: UpdateChannel[] = [];
  if (Array.isArray(obj.availableChannels)) {
    for (const entry of obj.availableChannels) {
      if (isUpdateChannel(entry) && !parsedChannels.includes(entry)) {
        parsedChannels.push(entry);
      }
    }
  }
  if (parsedChannels.length === 0 && updaterConfigured) {
    parsedChannels.push("stable");
  }
  const extraUserEntries = Array.isArray(obj.extraUserEntries)
    ? obj.extraUserEntries.filter((entry): entry is string => typeof entry === "string" && entry.length > 0)
    : [];
  const failureLog = typeof obj.failureLog === "string" && obj.failureLog.trim().length > 0
    ? obj.failureLog
    : null;

  return {
    distribution,
    managedFormat,
    updaterConfigured,
    canInstallWindowsSetup,
    canInstallStandalone,
    appId,
    runningVersion,
    runningBuild: rawBuild > 0 ? rawBuild : shellBuild,
    defaultChannel,
    availableChannels: parsedChannels,
    extraUserEntries,
    failureLog,
  };
}

export function parseActivityBlockers(raw: unknown): AppUpdateActivityBlockers {
  const obj = raw && typeof raw === "object" ? (raw as Record<string, unknown>) : {};
  const connected = typeof obj.connectedTrackers === "number" && Number.isFinite(obj.connectedTrackers) && obj.connectedTrackers > 0
    ? Math.trunc(obj.connectedTrackers)
    : 0;
  return {
    bvhRecording: obj.bvhRecording === true,
    motionRecording: obj.motionRecording === true,
    calibrating: obj.calibrating === true,
    firmwareFlashing: obj.firmwareFlashing === true,
    steamvrRunning: obj.steamvrRunning === true,
    connectedTrackers: connected,
  };
}

export function extractBlockingReasons(
  blockers: AppUpdateActivityBlockers,
  options?: { allowDeferredSteamVr?: boolean },
): readonly ActivityBlockerKind[] {
  const reasons: ActivityBlockerKind[] = [];
  if (blockers.firmwareFlashing) reasons.push("firmware");
  if (blockers.bvhRecording) reasons.push("bvh");
  if (blockers.motionRecording) reasons.push("motion");
  if (blockers.calibrating) reasons.push("calibration");
  if (blockers.steamvrRunning && options?.allowDeferredSteamVr !== true) reasons.push("steamvr");
  return reasons;
}

export function activityBlockerLabel(
  t: (key: string, args?: Readonly<Record<string, string | number>>) => string,
  kind: ActivityBlockerKind,
): string {
  switch (kind) {
    case "bvh": return t("settings-about-updates-blocker-bvh");
    case "motion": return t("settings-about-updates-blocker-motion");
    case "calibration": return t("settings-about-updates-blocker-calibration");
    case "firmware": return t("settings-about-updates-blocker-firmware");
    case "steamvr": return t("settings-about-updates-blocker-steamvr");
  }
}

export function formatByteCount(bytes: number): string {
  const safe = Number.isFinite(bytes) && bytes > 0 ? bytes : 0;
  if (safe < 1024) return `${Math.trunc(safe)} B`;
  if (safe < 1024 * 1024) return `${(safe / 1024).toFixed(1)} KiB`;
  if (safe < 1024 * 1024 * 1024) return `${(safe / (1024 * 1024)).toFixed(1)} MiB`;
  return `${(safe / (1024 * 1024 * 1024)).toFixed(2)} GiB`;
}

function parseWindowsSetupOffer(raw: unknown, fallbackChannel: UpdateChannel): WindowsSetupOffer | null {
  if (raw === null || raw === undefined) return null;
  if (typeof raw !== "object") {
    throw new Error("Invalid Windows Setup update response");
  }
  const obj = raw as Record<string, unknown>;
  const offerId = typeof obj.offerId === "number" && Number.isFinite(obj.offerId) && obj.offerId > 0
    ? Math.trunc(obj.offerId)
    : 0;
  const version = typeof obj.version === "string" ? obj.version.trim() : "";
  const size = typeof obj.size === "number" && Number.isFinite(obj.size) && obj.size > 0
    ? Math.trunc(obj.size)
    : 0;
  const sha256 = typeof obj.sha256 === "string" ? obj.sha256.trim() : "";
  if (offerId <= 0 || !version || size <= 0 || !sha256) {
    throw new Error("Incomplete Windows Setup update offer");
  }
  return {
    offerId,
    channel: isUpdateChannel(obj.channel) ? obj.channel : fallbackChannel,
    version,
    notes: typeof obj.notes === "string" && obj.notes.trim().length > 0 ? obj.notes : null,
    size,
    sha256,
    alreadyStaged: obj.alreadyStaged === true,
  };
}

function parseWindowsSetupDownloadResult(
  raw: unknown,
  offer: UpdateOffer,
): WindowsSetupDownloadResult {
  const obj = raw && typeof raw === "object" ? (raw as Record<string, unknown>) : {};
  const size = typeof obj.size === "number" && Number.isFinite(obj.size) && obj.size > 0
    ? Math.trunc(obj.size)
    : (offer.size ?? 0);
  return {
    offerId: typeof obj.offerId === "number" ? Math.trunc(obj.offerId) : (offer.offerId ?? 0),
    version: typeof obj.version === "string" && obj.version.trim() ? obj.version : offer.version,
    stagedPath: typeof obj.stagedPath === "string" ? obj.stagedPath : "",
    size,
    sha256: typeof obj.sha256 === "string" ? obj.sha256 : "",
  };
}

function normalizeProgress(raw: unknown, fallbackTotal: number | null): UpdateDownloadProgress {
  const obj = raw && typeof raw === "object" ? (raw as Record<string, unknown>) : {};
  const received = typeof obj.received === "number" && Number.isFinite(obj.received) && obj.received >= 0
    ? Math.trunc(obj.received)
    : 0;
  const rawTotal = typeof obj.total === "number" && Number.isFinite(obj.total) && obj.total > 0
    ? Math.trunc(obj.total)
    : null;
  const total = rawTotal ?? (fallbackTotal && fallbackTotal > 0 ? fallbackTotal : null);
  const percent = total !== null && total > 0
    ? Math.max(0, Math.min(100, Math.round((received / total) * 100)))
    : null;
  return { received, total, percent };
}

function errorMessage(cause: unknown): string {
  if (cause instanceof Error && cause.message.trim().length > 0) {
    return cause.message.trim();
  }
  const text = String(cause ?? "").trim();
  return text.length > 0 ? text : "Unknown error";
}

function isAbortError(cause: unknown): boolean {
  if (cause && typeof cause === "object") {
    const obj = cause as { name?: unknown; code?: unknown; message?: unknown };
    if (obj.name === "AbortError" || obj.code === "ABORT_ERR") return true;
    if (typeof obj.message === "string" && obj.message.toLowerCase().includes("download cancelled")) {
      return true;
    }
  }
  if (typeof cause === "string" && cause.toLowerCase().includes("download cancelled")) {
    return true;
  }
  return false;
}

function extractNoPlatformVersion(cause: unknown): string | null {
  if (!cause || typeof cause !== "object") return null;
  const obj = cause as { code?: unknown; version?: unknown };
  if (obj.code === "ERR_NO_PLATFORM_ASSET" && typeof obj.version === "string" && obj.version.trim().length > 0) {
    return obj.version.trim();
  }
  return null;
}

function defaultScheduleBackground(fn: () => void): () => void {
  const timer = setTimeout(fn, STARTUP_UPDATE_CHECK_DELAY_MS);
  return () => clearTimeout(timer);
}

function isEnvironmentAvailable(desktopSupported: boolean, environment: AppUpdateEnvironment): boolean {
  return desktopSupported
    && environment.updaterConfigured
    && environment.distribution !== "development"
    && environment.distribution !== "mobile";
}

type ActiveOperation = "checking" | "downloading" | "installing" | "switching";
type FailedOperation = "check" | "download" | "install";

export function createAppUpdateController(options: AppUpdateControllerOptions): AppUpdateController {
  const updater = options.updater ?? createDefaultNshUpdaterAdapter();
  const desktopSupported = options.desktopSelfUpdateSupported ?? isDesktopSelfUpdateSupported();
  const targetOs = options.platformOs ?? platform.os;
  const openDownloadUrl = options.openDownloadUrl ?? ((url: string) => openUrl(url));
  const now = options.now ?? (() => Date.now());
  const scheduleBackground = options.scheduleBackground ?? defaultScheduleBackground;

  const shell = updater.shellInfo();
  const shellBuildValue = typeof shell?.build === "number" && Number.isFinite(shell.build) && shell.build > 0
    ? Math.trunc(shell.build)
    : null;

  const useAsyncEnvInit = desktopSupported && typeof options.session.appUpdateEnvironmentAsync === "function";

  let initialEnv: AppUpdateEnvironment;
  if (!desktopSupported) {
    initialEnv = parseAppUpdateEnvironment({ distribution: "mobile", updaterConfigured: false }, shell);
  } else if (useAsyncEnvInit) {
    initialEnv = parseAppUpdateEnvironment({ distribution: "unknown", updaterConfigured: false }, shell);
  } else {
    let rawSync: unknown = null;
    try {
      rawSync = options.session.appUpdateEnvironment?.() ?? null;
    } catch {
      rawSync = null;
    }
    initialEnv = parseAppUpdateEnvironment(rawSync, shell);
  }

  const env = signal<AppUpdateEnvironment>(initialEnv);
  const envLoaded = signal<boolean>(!useAsyncEnvInit);
  const isAvailable = computed(() => envLoaded() && isEnvironmentAvailable(desktopSupported, env()));

  const initialPhase: AppUpdatePhase = !envLoaded()
    ? "idle"
    : isEnvironmentAvailable(desktopSupported, initialEnv)
      ? "idle"
      : "unavailable";

  const phase = signal<AppUpdatePhase>(initialPhase);
  const pendingChannel = signal<UpdateChannel | null>(null);
  const checkedChannel = signal<UpdateChannel | null>(null);
  const offer = signal<UpdateOffer | null>(null);
  const noPlatformVersion = signal<string | null>(null);
  const progress = signal<UpdateDownloadProgress | null>(null);
  const error = signal<string | null>(null);
  const blockers = signal<readonly ActivityBlockerKind[]>([]);
  const steamvrRunning = signal<boolean>(false);
  const connectedTrackersCount = signal<number>(0);
  const confirmTrackersCount = signal<number | null>(null);
  const promptOpen = signal<boolean>(false);
  const failureLog = signal<string | null>(initialEnv.failureLog);
  const lastFailedOperation = signal<FailedOperation | null>(null);

  let activeOp: ActiveOperation | null = null;
  let activeCheckPromise: Promise<UpdateOffer | null> | null = null;
  let activeCheckIsBackground = false;
  let activeAbortController: AbortController | null = null;
  let downloadCancelled = false;
  let reopenPromptOnDownloadDone = false;
  let lastAutoPromptedKey: string | null = null;
  let handoffCommitted = false;
  let failureLogDismissed = false;
  let backgroundScheduled = false;
  let cancelBackgroundTimer: (() => void) | null = null;
  let cancelEnvProbeTimer: (() => void) | null = null;
  let envLoadPromise: Promise<void> | null = null;
  let pendingExternalInvalidation = false;
  let lastObservedChannel: UpdateChannel | null = null;
  let disposed = false;

  const availableChannels = (): readonly UpdateChannel[] => {
    const channels = env().availableChannels;
    return channels.length > 0 ? channels : ["stable"];
  };

  const currentChannel = (): UpdateChannel => {
    const selected = options.channel();
    if (!envLoaded()) return selected;
    const allowed = availableChannels();
    if (allowed.includes(selected)) return selected;
    if (allowed.includes(env().defaultChannel)) return env().defaultChannel;
    return allowed[0] ?? "stable";
  };

  const visibleOffer = computed<UpdateOffer | null>(() => {
    const current = offer();
    if (!current) return null;
    if (activeOp === null && current.channel !== currentChannel()) return null;
    return current;
  });

  const canDeferSteamVrDriver = computed<boolean>(() => {
    const current = visibleOffer();
    return current ? canDeferSteamVrDriverForRoute(current.route, targetOs) : false;
  });

  const availableUpdateVersion = computed<string | null>(() => {
    const currentPhase = phase();
    const currentOffer = visibleOffer();
    if (
      currentOffer
      && (currentPhase === "available"
        || currentPhase === "downloading"
        || currentPhase === "ready-to-install")
    ) {
      return currentOffer.version;
    }
    return null;
  });

  function applyLoadedEnvironment(parsed: AppUpdateEnvironment): void {
    batch(() => {
      env.set(parsed);
      envLoaded.set(true);
      if (!failureLogDismissed) {
        failureLog.set(parsed.failureLog);
      }
      const nextAvailable = isEnvironmentAvailable(desktopSupported, parsed);
      if (!nextAvailable && untracked(() => phase()) === "idle" && activeOp === null) {
        phase.set("unavailable");
      } else if (nextAvailable && untracked(() => phase()) === "unavailable" && activeOp === null) {
        phase.set("idle");
      }
    });
  }

  async function probeEnvironmentFromSession(): Promise<AppUpdateEnvironment> {
    if (typeof options.session.appUpdateEnvironmentAsync === "function") {
      return parseAppUpdateEnvironment(await options.session.appUpdateEnvironmentAsync(), shell);
    }
    if (typeof options.session.appUpdateEnvironment === "function") {
      return parseAppUpdateEnvironment(options.session.appUpdateEnvironment(), shell);
    }
    return parseAppUpdateEnvironment({ distribution: "unknown", updaterConfigured: false }, shell);
  }

  async function ensureEnvironmentLoaded(): Promise<void> {
    if (untracked(() => envLoaded()) || disposed) return;
    if (!envLoadPromise) {
      if (cancelEnvProbeTimer) {
        cancelEnvProbeTimer();
        cancelEnvProbeTimer = null;
      }
      envLoadPromise = probeEnvironmentFromSession()
        .then((parsed) => {
          if (!disposed) {
            applyLoadedEnvironment(parsed);
          }
        })
        .catch(() => {
          if (!disposed) {
            applyLoadedEnvironment(
              parseAppUpdateEnvironment({ distribution: "unknown", updaterConfigured: false }, shell),
            );
          }
        })
        .finally(() => {
          envLoadPromise = null;
        });
    }
    await envLoadPromise;
  }

  if (useAsyncEnvInit) {
    const timer = setTimeout(() => {
      cancelEnvProbeTimer = null;
      if (!disposed) {
        void ensureEnvironmentLoaded();
      }
    }, 0);
    cancelEnvProbeTimer = () => clearTimeout(timer);
  }

  function refreshActivitySnapshot(): AppUpdateActivityBlockers {
    let parsed: AppUpdateActivityBlockers;
    try {
      parsed = parseActivityBlockers(options.session.appUpdateActivityBlockers());
    } catch {
      parsed = parseActivityBlockers(null);
    }
    batch(() => {
      steamvrRunning.set(parsed.steamvrRunning);
      connectedTrackersCount.set(parsed.connectedTrackers);
    });
    return parsed;
  }

  async function refreshActivitySnapshotFresh(): Promise<AppUpdateActivityBlockers> {
    if (typeof options.session.appUpdateActivityBlockersFreshAsync === "function") {
      const parsed = parseActivityBlockers(await options.session.appUpdateActivityBlockersFreshAsync());
      if (!disposed) {
        batch(() => {
          steamvrRunning.set(parsed.steamvrRunning);
          connectedTrackersCount.set(parsed.connectedTrackers);
        });
      }
      return parsed;
    }
    return refreshActivitySnapshot();
  }

  function invalidateOfferState(invalidateNative = true): void {
    if (handoffCommitted) return;
    reopenPromptOnDownloadDone = false;
    lastAutoPromptedKey = null;
    if (invalidateNative) {
      try {
        options.session.invalidateWindowsSetupOffer();
      } catch {
        // Ignore native invalidation failures during cleanup or mobile stubs.
      }
    }
    batch(() => {
      offer.set(null);
      progress.set(null);
      error.set(null);
      blockers.set([]);
      steamvrRunning.set(false);
      connectedTrackersCount.set(0);
      confirmTrackersCount.set(null);
      promptOpen.set(false);
      noPlatformVersion.set(null);
      checkedChannel.set(null);
      lastFailedOperation.set(null);
      phase.set(untracked(() => isAvailable()) ? "idle" : (untracked(() => envLoaded()) ? "unavailable" : "idle"));
    });
  }

  // Observe external channel mutations (e.g. `resetSettings("gui" | "all")`) so stale offers never stay installable.
  effect(() => {
    const observed = currentChannel();
    if (disposed || handoffCommitted) return;
    if (lastObservedChannel === null) {
      lastObservedChannel = observed;
      return;
    }
    if (observed === lastObservedChannel) return;
    lastObservedChannel = observed;

    if (activeOp === "switching") return;

    if (activeOp !== null) {
      if (untracked(() => pendingChannel()) === observed) {
        void Promise.resolve().then(() => {
          if (!disposed && untracked(() => pendingChannel()) === observed) {
            pendingChannel.set(null);
          }
        });
      }
      pendingExternalInvalidation = true;
      return;
    }

    const currentOffer = untracked(() => offer());
    const lastChecked = untracked(() => checkedChannel());
    const currentPhase = untracked(() => phase());
    if (
      (currentOffer !== null && currentOffer.channel !== observed)
      || (lastChecked !== null && lastChecked !== observed)
      || currentPhase === "up-to-date"
      || currentPhase === "no-platform-asset"
      || currentPhase === "failed"
    ) {
      try {
        options.session.invalidateWindowsSetupOffer();
      } catch {
        // Ignore native invalidation failures during cleanup or mobile stubs.
      }
      void Promise.resolve().then(() => {
        if (!disposed && !handoffCommitted && activeOp === null) {
          invalidateOfferState(false);
        }
      });
    }
  });

  async function applyChannelNow(next: UpdateChannel): Promise<void> {
    if (handoffCommitted) return;
    activeOp = "switching";
    invalidateOfferState();
    try {
      await options.setChannel(next);
      lastObservedChannel = untracked(() => currentChannel());
    } catch (cause) {
      if (!disposed) {
        error.set(errorMessage(cause));
        lastFailedOperation.set("check");
        phase.set("failed");
      }
    } finally {
      activeOp = null;
    }
  }

  async function flushPendingChannelAndInvalidation(): Promise<void> {
    if (handoffCommitted) return;
    if (pendingExternalInvalidation && !disposed && activeOp === null) {
      pendingExternalInvalidation = false;
      invalidateOfferState();
    }
    while (!disposed && !handoffCommitted && activeOp === null) {
      const target = untracked(() => pendingChannel());
      if (target === null) break;
      pendingChannel.set(null);
      await applyChannelNow(target);
      if (pendingExternalInvalidation && !disposed && activeOp === null) {
        pendingExternalInvalidation = false;
        invalidateOfferState();
      }
    }
  }

  async function safeRecordCheckTimestamp(): Promise<void> {
    try {
      await options.setLastUpdateCheckAt(Math.trunc(now()));
    } catch {
      // Best-effort timestamp persistence; do not fail an update check.
    }
  }

  function persistPendingAppUpdate(
    pending: { readonly version: string; readonly channel: UpdateChannel } | null,
  ): void {
    try {
      options.session.setPreference?.("pendingAppUpdate", pending);
    } catch {
      // Best-effort marker persistence; do not block standalone installation.
    }
  }

  function hasPendingChannelInvalidation(expectedChannel: UpdateChannel): boolean {
    return disposed
      || handoffCommitted
      || untracked(() => pendingChannel()) !== null
      || pendingExternalInvalidation
      || untracked(() => currentChannel()) !== expectedChannel;
  }

  async function checkForUpdates(checkOpts?: { background?: boolean }): Promise<UpdateOffer | null> {
    const requestedBackground = checkOpts?.background === true;
    if (disposed || handoffCommitted) {
      return null;
    }

    // If a quiet background check is already in flight and the user clicks Check manually,
    // promote it to a visible manual check sharing the same promise.
    if (activeOp === "checking" && activeCheckPromise !== null) {
      if (!requestedBackground && activeCheckIsBackground) {
        activeCheckIsBackground = false;
        batch(() => {
          error.set(null);
          blockers.set([]);
          confirmTrackersCount.set(null);
          noPlatformVersion.set(null);
          progress.set(null);
          lastFailedOperation.set(null);
          phase.set("checking");
        });
        return activeCheckPromise;
      }
      return null;
    }

    if (activeOp !== null) {
      return null;
    }
    if (requestedBackground && untracked(() => offer()) !== null) {
      return null;
    }

    const prevPhase = untracked(() => phase());
    const prevOffer = untracked(() => offer());
    const prevCheckedChannel = untracked(() => checkedChannel());

    activeOp = "checking";
    activeCheckIsBackground = requestedBackground;

    if (!requestedBackground) {
      batch(() => {
        error.set(null);
        blockers.set([]);
        confirmTrackersCount.set(null);
        noPlatformVersion.set(null);
        progress.set(null);
        lastFailedOperation.set(null);
        phase.set("checking");
      });
    }

    const runCheck = (async (): Promise<UpdateOffer | null> => {
      let timestampPromise: Promise<void> | null = null;
      let targetChannel = untracked(() => currentChannel());
      try {
        if (!untracked(() => envLoaded())) {
          await ensureEnvironmentLoaded();
        }
        if (disposed || handoffCommitted) return null;

        const currentEnv = untracked(() => env());
        if (!isEnvironmentAvailable(desktopSupported, currentEnv)) {
          if (!activeCheckIsBackground) {
            phase.set("unavailable");
          }
          return null;
        }

        targetChannel = untracked(() => currentChannel());
        const targetLocale = untracked(() => options.locale());

        // Persist background attempt timestamp at start so repeated offline/signature failures
        // stay throttled by the channel cooldown while remaining quiet in the UI.
        if (requestedBackground) {
          timestampPromise = safeRecordCheckTimestamp();
        }

        let nextOffer: UpdateOffer | null = null;
        let missingPlatformVersion: string | null = null;

        if (currentEnv.distribution === "windows-installed" && currentEnv.canInstallWindowsSetup) {
          const rawOffer = await options.session.checkWindowsSetupUpdate(targetChannel, targetLocale);
          const parsed = parseWindowsSetupOffer(rawOffer, targetChannel);
          if (parsed) {
            nextOffer = {
              route: "windows-setup",
              version: parsed.version,
              channel: parsed.channel,
              notes: parsed.notes,
              url: null,
              offerId: parsed.offerId,
              size: parsed.size,
              alreadyStaged: parsed.alreadyStaged,
              canAutoInstall: true,
            };
          }
        } else {
          const nshOpts: UpdateCheckOptions = targetChannel === "stable"
            ? { locale: targetLocale }
            : { channel: targetChannel, locale: targetLocale };
          const update = await updater.checkForUpdate(nshOpts);
          if (update) {
            const cleanUrl = typeof update.url === "string" && update.url.trim().length > 0
              ? update.url.trim()
              : null;
            if (!update.canInstall && cleanUrl === null) {
              missingPlatformVersion = update.version;
            } else {
              // Treat nsh/updater `canInstall` as a permission gate ONLY after Rust ownership confirmed `"standalone"`.
              const canAutoInstall = currentEnv.distribution === "standalone"
                && currentEnv.canInstallStandalone
                && update.canInstall === true;
              nextOffer = {
                route: canAutoInstall ? "standalone" : "manual",
                version: update.version,
                channel: targetChannel,
                notes: typeof update.notes === "string" && update.notes.trim().length > 0 ? update.notes : null,
                url: cleanUrl,
                offerId: null,
                size: null,
                alreadyStaged: false,
                canAutoInstall,
              };
            }
          }
        }

        if (timestampPromise) {
          await timestampPromise;
        }

        if (hasPendingChannelInvalidation(targetChannel)) {
          return null;
        }

        if (!timestampPromise) {
          await safeRecordCheckTimestamp();
          if (hasPendingChannelInvalidation(targetChannel)) {
            return null;
          }
        }

        const shouldAutoPrompt = activeCheckIsBackground && nextOffer !== null;
        const promptKey = nextOffer ? `${nextOffer.channel}:${nextOffer.version}` : null;
        const openPromptForOffer = shouldAutoPrompt && promptKey !== null && promptKey !== lastAutoPromptedKey;
        if (openPromptForOffer) {
          lastAutoPromptedKey = promptKey;
        }
        if (nextOffer?.alreadyStaged || openPromptForOffer) {
          refreshActivitySnapshot();
        }

        batch(() => {
          checkedChannel.set(targetChannel);
          lastFailedOperation.set(null);
          error.set(null);
          if (missingPlatformVersion !== null) {
            offer.set(null);
            noPlatformVersion.set(missingPlatformVersion);
            progress.set(null);
            promptOpen.set(false);
            phase.set("no-platform-asset");
          } else if (nextOffer) {
            offer.set(nextOffer);
            noPlatformVersion.set(null);
            if (nextOffer.alreadyStaged) {
              progress.set(
                nextOffer.size !== null
                  ? { received: nextOffer.size, total: nextOffer.size, percent: 100 }
                  : null,
              );
              phase.set("ready-to-install");
            } else {
              progress.set(null);
              phase.set("available");
            }
            if (openPromptForOffer) {
              promptOpen.set(true);
            }
          } else {
            offer.set(null);
            noPlatformVersion.set(null);
            progress.set(null);
            promptOpen.set(false);
            phase.set("up-to-date");
          }
        });
        return nextOffer;
      } catch (cause) {
        if (timestampPromise) {
          await timestampPromise;
        }
        if (hasPendingChannelInvalidation(targetChannel)) {
          return null;
        }
        const noPlatformVer = extractNoPlatformVersion(cause);
        if (noPlatformVer !== null) {
          if (!timestampPromise) {
            await safeRecordCheckTimestamp();
          }
          if (!hasPendingChannelInvalidation(targetChannel)) {
            batch(() => {
              offer.set(null);
              checkedChannel.set(targetChannel);
              noPlatformVersion.set(noPlatformVer);
              progress.set(null);
              error.set(null);
              lastFailedOperation.set(null);
              phase.set("no-platform-asset");
            });
          }
          return null;
        }

        if (activeCheckIsBackground) {
          // Quiet background checks never flip UI to failed and NEVER report failure as up-to-date.
          batch(() => {
            offer.set(prevOffer);
            checkedChannel.set(prevCheckedChannel);
            phase.set(prevPhase);
          });
        } else {
          batch(() => {
            offer.set(null);
            progress.set(null);
            error.set(errorMessage(cause));
            lastFailedOperation.set("check");
            phase.set("failed");
          });
        }
        return null;
      } finally {
        activeOp = null;
        activeCheckPromise = null;
        activeCheckIsBackground = false;
        await flushPendingChannelAndInvalidation();
      }
    })();

    activeCheckPromise = runCheck;
    return runCheck;
  }

  async function downloadUpdate(): Promise<boolean> {
    if (disposed || handoffCommitted || !untracked(() => isAvailable()) || activeOp !== null) {
      return false;
    }
    if (untracked(() => pendingChannel()) !== null || pendingExternalInvalidation) {
      await flushPendingChannelAndInvalidation();
      return false;
    }

    const current = untracked(() => offer());
    if (!current || !current.canAutoInstall) {
      return false;
    }
    if (current.channel !== untracked(() => currentChannel())) {
      invalidateOfferState();
      return false;
    }
    if (untracked(() => phase()) === "ready-to-install") {
      return true;
    }

    activeOp = "downloading";
    downloadCancelled = false;
    reopenPromptOnDownloadDone = untracked(() => promptOpen());
    batch(() => {
      error.set(null);
      blockers.set([]);
      confirmTrackersCount.set(null);
      lastFailedOperation.set(null);
      progress.set({
        received: 0,
        total: current.size,
        percent: current.size !== null && current.size > 0 ? 0 : null,
      });
      phase.set("downloading");
    });

    try {
      if (current.route === "windows-setup") {
        if (current.offerId === null) {
          throw new Error("Missing Windows Setup offer identifier");
        }
        const rawResult = await options.session.downloadWindowsSetupUpdate(current.offerId, (rawProgress) => {
          if (disposed || downloadCancelled) return;
          progress.set(normalizeProgress(rawProgress, current.size));
        });
        if (hasPendingChannelInvalidation(current.channel)) {
          return false;
        }
        if (downloadCancelled) {
          reopenPromptOnDownloadDone = false;
          batch(() => {
            progress.set(null);
            error.set(null);
            lastFailedOperation.set(null);
            phase.set("available");
          });
          return false;
        }
        const parsed = parseWindowsSetupDownloadResult(rawResult, current);
        refreshActivitySnapshot();
        const shouldReopen = reopenPromptOnDownloadDone;
        reopenPromptOnDownloadDone = false;
        batch(() => {
          offer.set({ ...current, alreadyStaged: true, size: parsed.size > 0 ? parsed.size : current.size });
          progress.set(
            parsed.size > 0
              ? { received: parsed.size, total: parsed.size, percent: 100 }
              : progress(),
          );
          phase.set("ready-to-install");
          if (shouldReopen) {
            promptOpen.set(true);
          }
        });
        return true;
      }

      if (current.route === "standalone") {
        const abortController = new AbortController();
        activeAbortController = abortController;
        await updater.downloadUpdate(
          (rawProgress) => {
            if (disposed || downloadCancelled) return;
            progress.set(normalizeProgress(rawProgress, current.size));
          },
          { signal: abortController.signal },
        );
        if (hasPendingChannelInvalidation(current.channel)) {
          return false;
        }
        if (downloadCancelled) {
          reopenPromptOnDownloadDone = false;
          batch(() => {
            progress.set(null);
            error.set(null);
            lastFailedOperation.set(null);
            phase.set("available");
          });
          return false;
        }
        refreshActivitySnapshot();
        const shouldReopen = reopenPromptOnDownloadDone;
        reopenPromptOnDownloadDone = false;
        batch(() => {
          offer.set({ ...current, alreadyStaged: true });
          const last = progress();
          if (last && last.total !== null && last.total > 0) {
            progress.set({ received: last.total, total: last.total, percent: 100 });
          }
          phase.set("ready-to-install");
          if (shouldReopen) {
            promptOpen.set(true);
          }
        });
        return true;
      }

      return false;
    } catch (cause) {
      if (hasPendingChannelInvalidation(current.channel)) {
        reopenPromptOnDownloadDone = false;
        return false;
      }
      if (downloadCancelled || isAbortError(cause)) {
        reopenPromptOnDownloadDone = false;
        batch(() => {
          progress.set(null);
          error.set(null);
          lastFailedOperation.set(null);
          phase.set("available");
        });
        return false;
      }
      const shouldReopen = reopenPromptOnDownloadDone;
      reopenPromptOnDownloadDone = false;
      batch(() => {
        error.set(errorMessage(cause));
        lastFailedOperation.set("download");
        phase.set("failed");
        if (shouldReopen) {
          promptOpen.set(true);
        }
      });
      return false;
    } finally {
      activeAbortController = null;
      downloadCancelled = false;
      activeOp = null;
      await flushPendingChannelAndInvalidation();
    }
  }

  function cancelDownload(): void {
    if (activeOp !== "downloading") return;
    downloadCancelled = true;
    reopenPromptOnDownloadDone = false;
    if (untracked(() => offer())?.route === "windows-setup") {
      try {
        options.session.cancelWindowsSetupDownload();
      } catch {
        // Ignore cancellation errors if worker already stopped.
      }
    }
    if (activeAbortController) {
      activeAbortController.abort();
    }
  }

  async function requestInstallAndRestart(
    installOpts?: { confirmedConnectedTrackers?: boolean },
  ): Promise<boolean> {
    if (disposed || handoffCommitted || !untracked(() => isAvailable()) || activeOp !== null) {
      return false;
    }
    if (untracked(() => pendingChannel()) !== null || pendingExternalInvalidation) {
      await flushPendingChannelAndInvalidation();
      return false;
    }

    const current = untracked(() => offer());
    const currentPhase = untracked(() => phase());
    if (!current || !current.canAutoInstall || currentPhase !== "ready-to-install") {
      return false;
    }
    if (current.channel !== untracked(() => currentChannel())) {
      invalidateOfferState();
      return false;
    }

    const allowDeferredSteamVr = canDeferSteamVrDriverForRoute(current.route, targetOs);
    const liveBlockers = refreshActivitySnapshot();
    const blocking = extractBlockingReasons(liveBlockers, { allowDeferredSteamVr });
    if (blocking.length > 0) {
      batch(() => {
        blockers.set(blocking);
        confirmTrackersCount.set(null);
        error.set(null);
      });
      return false;
    }
    blockers.set([]);

    if (liveBlockers.connectedTrackers > 0 && installOpts?.confirmedConnectedTrackers !== true) {
      confirmTrackersCount.set(liveBlockers.connectedTrackers);
      return false;
    }

    activeOp = "installing";
    batch(() => {
      confirmTrackersCount.set(null);
      blockers.set([]);
      error.set(null);
      lastFailedOperation.set(null);
      phase.set("installing");
    });

    try {
      if (current.route === "windows-setup") {
        if (current.offerId === null) {
          throw new Error("Missing Windows Setup offer identifier");
        }
        await options.session.prepareWindowsSetupHandoff(current.offerId);
        // Helper is now spawned and Rust handoff is irreversibly committed.
        handoffCommitted = true;
        try {
          await options.quitForCommittedUpdate();
        } catch {
          // Never transition back to failed/retry once the Windows Setup helper is armed.
        }
        return true;
      }

      if (current.route === "standalone") {
        // Re-check standalone directory ownership right before replacement so newly added user files
        // or read-only changes downgrade safely to manual instructions without replacing the directory.
        const freshEnv = await probeEnvironmentFromSession();
        if (disposed) return false;
        applyLoadedEnvironment(freshEnv);
        if (hasPendingChannelInvalidation(current.channel)) {
          return false;
        }
        if (
          !freshEnv.updaterConfigured
          || freshEnv.distribution !== "standalone"
          || !freshEnv.canInstallStandalone
        ) {
          batch(() => {
            offer.set({
              ...current,
              route: "manual",
              canAutoInstall: false,
              alreadyStaged: false,
            });
            progress.set(null);
            blockers.set([]);
            confirmTrackersCount.set(null);
            error.set(null);
            lastFailedOperation.set(null);
            phase.set(isEnvironmentAvailable(desktopSupported, freshEnv) ? "available" : "unavailable");
          });
          return false;
        }

        // Re-verify blockers and connected trackers right before standalone replacement.
        // On Windows Portable (`!allowDeferredSteamVr`), run a fresh OS process probe for SteamVR
        // so launches between 3-second observer ticks never race with directory replacement.
        const postProbeActivity = !allowDeferredSteamVr
          ? await refreshActivitySnapshotFresh()
          : refreshActivitySnapshot();
        if (disposed || hasPendingChannelInvalidation(current.channel)) {
          return false;
        }
        const postProbeBlockers = extractBlockingReasons(postProbeActivity, { allowDeferredSteamVr });
        if (postProbeBlockers.length > 0) {
          batch(() => {
            blockers.set(postProbeBlockers);
            confirmTrackersCount.set(null);
            phase.set("ready-to-install");
          });
          return false;
        }
        if (postProbeActivity.connectedTrackers > 0 && installOpts?.confirmedConnectedTrackers !== true) {
          batch(() => {
            confirmTrackersCount.set(postProbeActivity.connectedTrackers);
            phase.set("ready-to-install");
          });
          return false;
        }

        // `nsh/updater` `installAndRestart()` unpacks, verifies, and swaps the app on disk FIRST,
        // then triggers `desktop::restart()` (which fires `Application.on("quit")` to run
        // `shutdownServer()` once). Leave the tracking server live until replacement succeeds so
        // failures leave tracking running without disruption.
        persistPendingAppUpdate({ version: current.version, channel: current.channel });
        try {
          await updater.installAndRestart();
        } catch (cause) {
          persistPendingAppUpdate(null);
          throw cause;
        }
        return true;
      }

      return false;
    } catch (cause) {
      if (!disposed && !handoffCommitted) {
        batch(() => {
          error.set(errorMessage(cause));
          lastFailedOperation.set("install");
          phase.set("failed");
        });
      }
      return false;
    } finally {
      activeOp = null;
      await flushPendingChannelAndInvalidation();
    }
  }

  async function confirmInstallAndRestart(): Promise<boolean> {
    return requestInstallAndRestart({ confirmedConnectedTrackers: true });
  }

  function dismissTrackerConfirm(): void {
    confirmTrackersCount.set(null);
  }

  function openPrompt(): void {
    if (disposed || handoffCommitted) return;
    const currentPhase = untracked(() => phase());
    const currentOffer = untracked(() => visibleOffer());
    if (!currentOffer && currentPhase !== "downloading" && currentPhase !== "failed") {
      return;
    }
    if (activeOp === "downloading") {
      reopenPromptOnDownloadDone = true;
    }
    refreshActivitySnapshot();
    promptOpen.set(true);
  }

  function dismissPrompt(): void {
    if (handoffCommitted || untracked(() => phase()) === "installing") return;
    batch(() => {
      confirmTrackersCount.set(null);
      promptOpen.set(false);
    });
  }

  async function retry(): Promise<void> {
    if (disposed || handoffCommitted || !untracked(() => isAvailable()) || activeOp !== null) return;
    const failedOp = untracked(() => lastFailedOperation());
    const currentOffer = untracked(() => offer());
    if (currentOffer && currentOffer.channel !== untracked(() => currentChannel())) {
      invalidateOfferState();
      await checkForUpdates({ background: false });
      return;
    }
    if (failedOp === "download" && currentOffer?.canAutoInstall) {
      await downloadUpdate();
      return;
    }
    if (failedOp === "install" && currentOffer?.canAutoInstall && currentOffer.alreadyStaged) {
      phase.set("ready-to-install");
      await requestInstallAndRestart();
      return;
    }
    await checkForUpdates({ background: false });
  }

  async function openDownloadPage(): Promise<boolean> {
    if (disposed || handoffCommitted) return false;
    const url = untracked(() => offer())?.url;
    if (!url) return false;
    error.set(null);
    try {
      const result = await openDownloadUrl(url);
      if (result && typeof result === "object" && "opened" in result && result.opened === false) {
        if (!disposed) {
          error.set(`Could not open ${url}`);
        }
        return false;
      }
      return true;
    } catch (cause) {
      if (!disposed) {
        error.set(errorMessage(cause));
      }
      return false;
    }
  }

  async function selectChannel(next: UpdateChannel): Promise<void> {
    if (disposed || handoffCommitted || !untracked(() => isAvailable())) return;
    if (!availableChannels().includes(next)) return;
    const current = untracked(() => currentChannel());
    if (next === current) {
      pendingChannel.set(null);
      return;
    }
    if (activeOp !== null) {
      pendingChannel.set(next);
      return;
    }
    pendingChannel.set(null);
    await applyChannelNow(next);
    await flushPendingChannelAndInvalidation();
  }

  async function setAutoCheckUpdates(enabled: boolean): Promise<void> {
    if (disposed || handoffCommitted) return;
    await options.setAutoCheckUpdates(enabled);
  }

  function dismissFailureLog(): void {
    failureLogDismissed = true;
    try {
      options.session.clearAppUpdateFailureLog();
    } catch {
      // Clear banner even if log file was already removed.
    }
    failureLog.set(null);
  }

  function isWithinAutoCheckCooldown(): boolean {
    const cooldownMs = autoUpdateCooldownMsForChannel(untracked(() => currentChannel()));
    if (cooldownMs <= 0) return false;
    const lastAt = untracked(() => options.lastUpdateCheckAt());
    if (lastAt <= 0) return false;
    const elapsed = now() - lastAt;
    return elapsed >= 0 && elapsed < cooldownMs;
  }

  function maybeStartBackgroundCheck(): boolean {
    if (disposed || handoffCommitted || !desktopSupported || backgroundScheduled) return false;
    if (untracked(() => envLoaded()) && !untracked(() => isAvailable())) return false;
    if (!untracked(() => options.autoCheckUpdates())) return false;
    if (activeOp !== null || untracked(() => phase()) !== "idle") return false;
    if (isWithinAutoCheckCooldown()) {
      return false;
    }
    backgroundScheduled = true;
    cancelBackgroundTimer = scheduleBackground(() => {
      cancelBackgroundTimer = null;
      void (async () => {
        await ensureEnvironmentLoaded();
        if (disposed || handoffCommitted || !untracked(() => isAvailable()) || activeOp !== null) return;
        if (!untracked(() => options.autoCheckUpdates())) return;
        if (untracked(() => phase()) !== "idle") return;
        if (isWithinAutoCheckCooldown()) return;
        await checkForUpdates({ background: true });
      })();
    });
    return true;
  }

  function dispose(): void {
    disposed = true;
    if (cancelEnvProbeTimer) {
      cancelEnvProbeTimer();
      cancelEnvProbeTimer = null;
    }
    if (cancelBackgroundTimer) {
      cancelBackgroundTimer();
      cancelBackgroundTimer = null;
    }
    if (activeOp === "downloading") {
      cancelDownload();
    }
  }

  return {
    environment: () => env(),
    environmentLoaded: () => envLoaded(),
    shellBuild: () => shellBuildValue,
    isAvailable: () => isAvailable(),
    phase: () => phase(),
    channel: currentChannel,
    availableChannels,
    pendingChannel: () => pendingChannel(),
    autoCheckUpdates: () => options.autoCheckUpdates(),
    checkedChannel: () => checkedChannel(),
    offer: () => visibleOffer(),
    noPlatformVersion: () => noPlatformVersion(),
    progress: () => progress(),
    error: () => error(),
    blockers: () => blockers(),
    steamvrRunning: () => steamvrRunning(),
    canDeferSteamVrDriver: () => canDeferSteamVrDriver(),
    connectedTrackersCount: () => connectedTrackersCount(),
    confirmTrackersCount: () => confirmTrackersCount(),
    promptOpen: () => promptOpen(),
    failureLog: () => failureLog(),
    availableUpdateVersion: () => availableUpdateVersion(),
    ready: ensureEnvironmentLoaded,
    checkForUpdates,
    downloadUpdate,
    cancelDownload,
    requestInstallAndRestart,
    confirmInstallAndRestart,
    dismissTrackerConfirm,
    openPrompt,
    dismissPrompt,
    retry,
    openDownloadPage,
    selectChannel,
    setAutoCheckUpdates,
    dismissFailureLog,
    maybeStartBackgroundCheck,
    dispose,
  };
}
