import { batch, computed, effect, openUrl, platform, signal, untracked } from "nsh";
import {
  checkForExtension as nshCheckForExtension,
  checkForPackage as nshCheckForPackage,
  checkForUpdate as nshCheckForUpdate,
  downloadExtension as nshDownloadExtension,
  downloadPackage as nshDownloadPackage,
  downloadUpdate as nshDownloadUpdate,
  installAndRestart as nshInstallAndRestart,
  installedExtensions as nshInstalledExtensions,
  restartToPackage as nshRestartToPackage,
  runningPackage as nshRunningPackage,
  shellInfo as nshShellInfo,
  type AppUpdate,
  type DownloadUpdateOptions,
  type ExtensionCheckOptions,
  type ExtensionUpdate,
  type InstalledExtension,
  type PackageCheckOptions,
  type PackageUpdate,
  type RunningPackage,
  type ShellInfo,
  type UpdateCheckOptions,
  type UpdateProgress,
} from "nsh/updater";
import { displayVersion, RELEASES_URL } from "../brand";
import { compareSemVer, parseSemVer } from "./announcementsFeed";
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

export type UpdateRouteKind = "windows-setup" | "standalone" | "package" | "manual";

export type AppUpdatePhase =
  | "unavailable"
  | "idle"
  | "checking"
  | "up-to-date"
  | "unpublished"
  | "older"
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
  readonly channelUrls: Readonly<Partial<Record<UpdateChannel, string>>>;
  readonly extensionsOrigin: string | null;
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

export interface UpdateOffer {
  readonly route: UpdateRouteKind;
  readonly version: string;
  readonly channel: UpdateChannel;
  readonly notes: string | null;
  readonly url: string | null;
  readonly releasePage: string;
  readonly build?: number | null;
  readonly commitSha?: string | null;
  readonly isSwitch?: boolean;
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

export interface StagedPackage {
  readonly version: string;
  readonly build: number;
  readonly channel: UpdateChannel;
}

export interface NshUpdaterAdapter {
  shellInfo(): ShellInfo | null;
  runningPackage?(): RunningPackage | null;
  checkForUpdate(options?: UpdateCheckOptions | null): Promise<AppUpdate | null>;
  downloadUpdate(
    onProgress?: ((progress: UpdateProgress) => void) | null,
    options?: DownloadUpdateOptions | null,
  ): Promise<void>;
  installAndRestart(): Promise<void>;
  checkForPackage?(options?: PackageCheckOptions | null): Promise<PackageUpdate | null>;
  downloadPackage?(onProgress?: ((progress: UpdateProgress) => void) | null): Promise<void>;
  restartToPackage?(): Promise<void>;
  checkForExtension?(id: string, options?: ExtensionCheckOptions | null): Promise<ExtensionUpdate | null>;
  downloadExtension?(
    available: ExtensionUpdate,
    onProgress?: ((progress: UpdateProgress) => void) | null,
  ): Promise<void>;
  installedExtensions?(): readonly InstalledExtension[];
}

export interface NativeUpdaterSessionAdapter {
  appUpdateEnvironment?(): unknown;
  appUpdateEnvironmentAsync?(): Promise<unknown>;
  appUpdateActivityBlockers(): unknown;
  appUpdateActivityBlockersFreshAsync?(): Promise<unknown>;
  checkAppUpdate(channel: string, locale: string): Promise<unknown>;
  downloadWindowsSetupUpdate(
    offerId: number,
    onProgress: (progress: unknown) => void,
  ): Promise<unknown>;
  downloadStandaloneUpdate(
    offerId: number,
    onProgress: (progress: unknown) => void,
  ): Promise<unknown>;
  installStandaloneUpdate(offerId: number): Promise<unknown>;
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
  dismissedUpdateVersions?: () => Partial<Record<UpdateChannel, string>>;
  setDismissedUpdateVersions?: (versions: Partial<Record<UpdateChannel, string>>) => Promise<void> | void;
  setChannel: (channel: UpdateChannel) => Promise<void> | void;
  setAutoCheckUpdates: (enabled: boolean) => Promise<void> | void;
  setLastUpdateCheckAt: (timestampMs: number) => Promise<void> | void;
  /** Additional official extension IDs eligible for Tier 1 OTA discovery even before install. */
  candidateOfficialExtensionIds?: () => readonly string[] | Promise<readonly string[]>;
  /** Authoritative eligibility predicate applied to merged extension candidates before checking and again before staging. */
  isExtensionUpdateEligible?: (id: string) => boolean | Promise<boolean>;
  /** Runs single server shutdown and guarantees `Application.quit()` after a committed Windows Setup handoff. */
  quitForCommittedUpdate: () => Promise<void>;
  restartForCommittedUpdate: () => void;
  openDownloadUrl?: (url: string) => Promise<OpenUrlOutcome> | OpenUrlOutcome;
  now?: () => number;
  scheduleBackground?: (fn: () => void) => () => void;
}

export interface AppUpdateController {
  readonly isAndroid: boolean;
  readonly environment: () => AppUpdateEnvironment;
  readonly environmentLoaded: () => boolean;
  readonly runningPackage: () => RunningPackage | null;
  readonly stagedPackage: () => StagedPackage | null;
  readonly shellVersion: () => string | null;
  readonly shellBuild: () => number | null;
  readonly packagesSupported: () => boolean;
  readonly packageRestartDeferred: () => boolean;
  readonly extensionUpdates: () => readonly ExtensionUpdate[];
  readonly stagedExtensionIds: () => readonly string[];
  readonly isAvailable: () => boolean;
  readonly phase: () => AppUpdatePhase;
  readonly channel: () => UpdateChannel;
  readonly availableChannels: () => readonly UpdateChannel[];
  readonly pendingChannel: () => UpdateChannel | null;
  readonly autoCheckUpdates: () => boolean;
  readonly checkedChannel: () => UpdateChannel | null;
  readonly offer: () => UpdateOffer | null;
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
  waitForExtensionDownload(id: string): Promise<void>;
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

export function inferChannelFromVersion(version: string): UpdateChannel {
  const dashIdx = version.indexOf("-");
  if (dashIdx === -1) return "stable";
  const pre = version.slice(dashIdx + 1).trim();
  if (pre.startsWith("main.") || pre.startsWith("nightly.")) return "nightly";
  if (pre.startsWith("beta.")) return "beta";
  return "stable";
}

function resolveEffectiveRunningChannel(
  env: AppUpdateEnvironment,
  runningPkg: RunningPackage | null,
): UpdateChannel {
  if (runningPkg) {
    return inferChannelFromVersion(runningPkg.version);
  }
  if (env.runningVersion) {
    return inferChannelFromVersion(env.runningVersion);
  }
  return env.defaultChannel;
}

function defaultPackageReleasePage(
  channel: UpdateChannel,
  version: string,
  env: AppUpdateEnvironment,
): string {
  if (channel === "nightly") {
    const nightlyUrl = env.channelUrls.nightly;
    if (nightlyUrl && nightlyUrl.endsWith("/nightly/latest.json")) {
      const origin = nightlyUrl.slice(0, -"/nightly/latest.json".length);
      return `${origin}/releases/v${version}/index.html`;
    }
  }
  return `${RELEASES_URL}/tag/v${version}`;
}

function isManagedFormat(value: unknown): value is ManagedPackageFormat {
  return value === "flatpak" || value === "appimage" || value === "system";
}

const SAFE_EXTENSION_ID_RE = /^[a-zA-Z0-9._-]+$/;

function isSafeExtensionId(id: unknown): id is string {
  return typeof id === "string" && SAFE_EXTENSION_ID_RE.test(id) && id !== "." && !id.includes("..");
}

function isSafeFeedUrl(raw: string): boolean {
  const trimmed = raw.trim();
  const schemeSep = trimmed.indexOf("://");
  if (schemeSep <= 0) return false;
  const scheme = trimmed.slice(0, schemeSep).toLowerCase();
  const rest = trimmed.slice(schemeSep + 3);
  const authEnd = rest.search(/[/?#]/);
  const authority = (authEnd === -1 ? rest : rest.slice(0, authEnd)).toLowerCase();
  if (!authority || authority.includes("@") || authority.includes("\\")) return false;
  if (scheme === "https") return true;
  if (scheme !== "http") return false;
  if (authority.startsWith("[::1]")) {
    const tail = authority.slice(5);
    return tail === "" || /^:\d+$/.test(tail);
  }
  const host = authority.split(":", 1)[0];
  return host === "127.0.0.1" || host === "localhost";
}

function normalizeRunningPackage(pkg: RunningPackage | null | undefined): RunningPackage | null {
  if (!pkg || typeof pkg.version !== "string") return null;
  const version = pkg.version.trim();
  const build = typeof pkg.build === "number" && Number.isFinite(pkg.build) && pkg.build > 0
    ? Math.trunc(pkg.build)
    : 0;
  if (!version || build <= 0) return null;
  return { version, build };
}

function extractNativeShellInfo(raw: unknown): { version: string | null; build: number | null } {
  const obj = raw && typeof raw === "object" ? (raw as Record<string, unknown>) : {};
  const version = typeof obj.runningVersion === "string" && obj.runningVersion.trim().length > 0
    ? obj.runningVersion.trim()
    : null;
  const build = typeof obj.runningBuild === "number" && Number.isFinite(obj.runningBuild) && obj.runningBuild > 0
    ? Math.trunc(obj.runningBuild)
    : null;
  return { version, build };
}

export function readShellInfo(): ShellInfo | null {
  try {
    return nshShellInfo();
  } catch {
    return null;
  }
}

export function readRunningPackage(): RunningPackage | null {
  try {
    return normalizeRunningPackage(nshRunningPackage());
  } catch {
    return null;
  }
}

function readInstalledExtensions(): readonly InstalledExtension[] {
  try {
    const items = nshInstalledExtensions();
    return Array.isArray(items) ? items : [];
  } catch {
    return [];
  }
}

export function createDefaultNshUpdaterAdapter(): NshUpdaterAdapter {
  return {
    shellInfo: readShellInfo,
    runningPackage: readRunningPackage,
    checkForUpdate: (options) => nshCheckForUpdate(options),
    downloadUpdate: (onProgress, options) => nshDownloadUpdate(onProgress, options),
    installAndRestart: () => nshInstallAndRestart(),
    checkForPackage: (options) => nshCheckForPackage(options),
    downloadPackage: (onProgress) => nshDownloadPackage(onProgress),
    restartToPackage: () => nshRestartToPackage(),
    checkForExtension: (id, options) => nshCheckForExtension(id, options),
    downloadExtension: (available, onProgress) => nshDownloadExtension(available, onProgress),
    installedExtensions: readInstalledExtensions,
  };
}

export function parseAppUpdateEnvironment(
  raw: unknown,
  shell: ShellInfo | null = null,
  runningPkg: RunningPackage | null = null,
): AppUpdateEnvironment {
  const obj = raw && typeof raw === "object" ? (raw as Record<string, unknown>) : {};
  const distribution: UpdateDistribution =
    typeof obj.distribution === "string" && KNOWN_DISTRIBUTIONS.has(obj.distribution as UpdateDistribution)
      ? (obj.distribution as UpdateDistribution)
      : "unknown";
  const managedFormat: ManagedPackageFormat | null = isManagedFormat(obj.managedFormat)
    ? obj.managedFormat
    : null;
  const canInstallWindowsSetup = distribution === "windows-installed" && obj.canInstallWindowsSetup === true;
  const canInstallStandalone = distribution === "standalone" && obj.canInstallStandalone === true;
  const appId = typeof obj.appId === "string" ? obj.appId : "";
  const activePkg = normalizeRunningPackage(runningPkg);
  const shellVersion = typeof obj.runningVersion === "string" && obj.runningVersion.trim().length > 0
    ? obj.runningVersion.trim()
    : (typeof shell?.version === "string" ? shell.version.trim() : "");
  const rawBuild = typeof obj.runningBuild === "number" && Number.isFinite(obj.runningBuild) && obj.runningBuild >= 0
    ? Math.trunc(obj.runningBuild)
    : 0;
  const shellBuild = typeof shell?.build === "number" && Number.isFinite(shell.build) && shell.build > 0
    ? Math.trunc(shell.build)
    : 0;
  const runningVersion = activePkg ? activePkg.version : shellVersion;
  const runningBuild = activePkg ? activePkg.build : (rawBuild > 0 ? rawBuild : shellBuild);
  const defaultChannel: UpdateChannel = isUpdateChannel(obj.defaultChannel) ? obj.defaultChannel : "stable";
  const parsedChannels: UpdateChannel[] = [];
  if (Array.isArray(obj.availableChannels)) {
    for (const entry of obj.availableChannels) {
      if (isUpdateChannel(entry) && !parsedChannels.includes(entry)) {
        parsedChannels.push(entry);
      }
    }
  }
  const channelUrls: Partial<Record<UpdateChannel, string>> = {};
  if (obj.channelUrls && typeof obj.channelUrls === "object" && !Array.isArray(obj.channelUrls)) {
    for (const [key, value] of Object.entries(obj.channelUrls as Record<string, unknown>)) {
      if (isUpdateChannel(key) && typeof value === "string" && isSafeFeedUrl(value)) {
        channelUrls[key] = value.trim();
      }
    }
  }
  const rawExtensionsOrigin = typeof obj.extensionsOrigin === "string" ? obj.extensionsOrigin.trim() : "";
  const extensionsOrigin = rawExtensionsOrigin && isSafeFeedUrl(rawExtensionsOrigin)
    ? rawExtensionsOrigin.replace(/\/+$/, "")
    : null;
  const updaterConfigured = obj.updaterConfigured === true && parsedChannels.length > 0;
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
    runningBuild,
    defaultChannel,
    availableChannels: parsedChannels,
    channelUrls,
    extensionsOrigin,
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

function parseNativeOffer(raw: unknown, channel: UpdateChannel, version: string): WindowsSetupOffer | null {
  if (raw === null || raw === undefined) return null;
  if (typeof raw !== "object") {
    throw new Error("Invalid native update response");
  }
  const obj = raw as Record<string, unknown>;
  const offerId = typeof obj.offerId === "number" && Number.isFinite(obj.offerId) && obj.offerId > 0
    ? Math.trunc(obj.offerId)
    : 0;
  const size = typeof obj.size === "number" && Number.isFinite(obj.size) && obj.size > 0
    ? Math.trunc(obj.size)
    : 0;
  const sha256 = typeof obj.sha256 === "string" ? obj.sha256.trim() : "";
  if (offerId <= 0 || obj.channel !== channel || obj.version !== version || size <= 0 || !sha256) {
    throw new Error("Incomplete native update offer");
  }
  return {
    offerId,
    channel,
    version,
    notes: typeof obj.notes === "string" && obj.notes.trim().length > 0 ? obj.notes : null,
    size,
    sha256,
    alreadyStaged: obj.alreadyStaged === true,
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

type CheckResult =
  | { phase: "unpublished" | "up-to-date"; offer: null }
  | { phase: "older" | "available" | "no-platform-asset" | "ready-to-install"; offer: UpdateOffer };

function parseCheckResult(
  raw: unknown,
  channel: UpdateChannel,
  env: AppUpdateEnvironment,
  desktopSupported: boolean,
  targetOs: string,
  runningPkg: RunningPackage | null = null,
): CheckResult {
  const obj = raw as Record<string, unknown> | null;
  if (obj?.status === "unpublished") return { phase: "unpublished", offer: null };
  if (!obj || obj.channel !== channel || typeof obj.version !== "string" || !obj.version.trim()) {
    throw new Error("Invalid app update response");
  }
  const { status, version } = obj;
  if (status === "current") {
    const runningChannel = runningPkg ? inferChannelFromVersion(runningPkg.version) : null;
    if (
      !runningPkg
      || runningChannel === channel
      || inferChannelFromVersion(version) === runningChannel
    ) {
      return { phase: "up-to-date", offer: null };
    }
    const releasePage = typeof obj.releasePage === "string" ? obj.releasePage : "";
    if (channel === "nightly" && !releasePage) throw new Error("Missing Main update page");
    const url = typeof obj.assetUrl === "string" && obj.assetUrl.trim() ? obj.assetUrl.trim() : null;
    const feedBuild = typeof obj.build === "number" && Number.isFinite(obj.build)
      ? Math.trunc(obj.build)
      : null;
    const offer: UpdateOffer = {
      version,
      channel,
      url,
      build: feedBuild,
      commitSha: typeof obj.commitSha === "string" ? obj.commitSha : null,
      isSwitch: true,
      notes: typeof obj.notes === "string" && obj.notes.trim() ? obj.notes : null,
      releasePage: releasePage || RELEASES_URL,
      route: "manual",
      offerId: null,
      size: null,
      alreadyStaged: false,
      canAutoInstall: false,
    };
    if (targetOs === "android" && feedBuild !== null && feedBuild < runningPkg.build) {
      return { phase: "older", offer };
    }
    if (!url && env.distribution !== "managed") return { phase: "no-platform-asset", offer };
    return { phase: "available", offer };
  }
  const isSwitch = status === "switch";
  if (status !== "newer" && !isSwitch && status !== "older") {
    throw new Error("Invalid app update status");
  }
  const releasePage = typeof obj.releasePage === "string" ? obj.releasePage : "";
  if (channel === "nightly" && !releasePage) throw new Error("Missing Main update page");
  const url = typeof obj.assetUrl === "string" && obj.assetUrl.trim() ? obj.assetUrl.trim() : null;
  const installable = desktopSupported && (status === "newer" || isSwitch) && url !== null;
  const setup = installable && env.canInstallWindowsSetup
    ? parseNativeOffer(obj.setup, channel, version)
    : null;
  const portable = installable && env.canInstallStandalone && (targetOs === "windows" || targetOs === "linux");
  const archive = portable && isSwitch ? parseNativeOffer(obj.standalone, channel, version) : null;
  const standalone = portable && (!isSwitch || archive !== null);
  const native = setup ?? archive;
  const offer: UpdateOffer = {
    version,
    channel,
    url,
    build: typeof obj.build === "number" ? obj.build : null,
    commitSha: typeof obj.commitSha === "string" ? obj.commitSha : null,
    isSwitch,
    notes: typeof obj.notes === "string" && obj.notes.trim() ? obj.notes : null,
    releasePage: releasePage || RELEASES_URL,
    route: setup ? "windows-setup" : standalone ? "standalone" : "manual",
    offerId: native?.offerId ?? null,
    size: native?.size ?? null,
    alreadyStaged: native?.alreadyStaged ?? false,
    canAutoInstall: !!setup || standalone,
  };
  if (status === "older") return { phase: status, offer };
  if (!url && env.distribution !== "managed") return { phase: "no-platform-asset", offer };
  return { phase: offer.alreadyStaged ? "ready-to-install" : "available", offer };
}

function compareSemVerVersions(a: string, b: string): number | null {
  try {
    return compareSemVer(parseSemVer(a), parseSemVer(b));
  } catch {
    return null;
  }
}

function isLegacyShellNewerThanVersion(shellVersion: string, targetVersion: string): boolean {
  const cmp = compareSemVerVersions(shellVersion, targetVersion);
  return cmp !== null && cmp > 0;
}

function normalizeShellResultForRunningPackage(
  result: CheckResult,
  runningPkg: RunningPackage | null,
  targetChannel: UpdateChannel,
  targetOs: string,
): CheckResult {
  if (!runningPkg || !result.offer) {
    return result;
  }
  const effectiveRunningChannel = inferChannelFromVersion(runningPkg.version);
  const isEffectiveSwitch =
    targetChannel !== effectiveRunningChannel
    && inferChannelFromVersion(result.offer.version) !== effectiveRunningChannel;
  const offerBuild = result.offer.build;
  const hasValidBuild = typeof offerBuild === "number" && Number.isFinite(offerBuild) && offerBuild > 0;

  if (!isEffectiveSwitch) {
    if (
      result.phase !== "available"
      && result.phase !== "ready-to-install"
      && result.phase !== "no-platform-asset"
    ) {
      return result;
    }
    if (hasValidBuild) {
      if (offerBuild <= runningPkg.build) {
        return { phase: "up-to-date", offer: null };
      }
    } else {
      const cmp = compareSemVerVersions(result.offer.version, runningPkg.version);
      if (cmp !== null ? cmp <= 0 : result.offer.version === runningPkg.version) {
        return { phase: "up-to-date", offer: null };
      }
    }
    if (result.offer.isSwitch) {
      return { phase: result.phase, offer: { ...result.offer, isSwitch: false } };
    }
    return result;
  }

  let nextOffer: UpdateOffer = result.offer.isSwitch
    ? result.offer
    : { ...result.offer, isSwitch: true };
  let nextPhase = result.phase;
  if (nextOffer.route === "standalone" && nextOffer.offerId === null) {
    nextOffer = {
      ...nextOffer,
      route: "manual",
      canAutoInstall: false,
      alreadyStaged: false,
    };
    if (nextPhase === "ready-to-install") {
      nextPhase = "available";
    }
  }
  if (targetOs === "android" && hasValidBuild && offerBuild < runningPkg.build) {
    return { phase: "older", offer: nextOffer };
  }
  return { phase: nextPhase, offer: nextOffer };
}

function packageCheckOptionsForChannel(
  channel: UpdateChannel,
  locale: string,
  env: AppUpdateEnvironment,
): PackageCheckOptions | null {
  if (channel === "stable") {
    return { locale };
  }
  const channelUrl = env.channelUrls[channel];
  if (!channelUrl) {
    return null;
  }
  return { url: channelUrl, locale };
}

function defaultScheduleBackground(fn: () => void): () => void {
  const timer = setTimeout(fn, STARTUP_UPDATE_CHECK_DELAY_MS);
  return () => clearTimeout(timer);
}

function isEnvironmentAvailable(environment: AppUpdateEnvironment): boolean {
  return environment.updaterConfigured && environment.distribution !== "development";
}

type ActiveOperation = "checking" | "downloading" | "installing" | "switching";
type FailedOperation = "check" | "download" | "install" | { channel: UpdateChannel };

export function createAppUpdateController(options: AppUpdateControllerOptions): AppUpdateController {
  const updater = options.updater ?? createDefaultNshUpdaterAdapter();
  const desktopSupported = options.desktopSelfUpdateSupported ?? isDesktopSelfUpdateSupported();
  const targetOs = options.platformOs ?? platform.os;
  const openDownloadUrl = options.openDownloadUrl ?? ((url: string) => openUrl(url));
  const now = options.now ?? (() => Date.now());
  const scheduleBackground = options.scheduleBackground ?? defaultScheduleBackground;

  const shell = updater.shellInfo();
  const activeRunningPackage = (() => {
    try {
      return normalizeRunningPackage(updater.runningPackage?.() ?? null);
    } catch {
      return null;
    }
  })();
  const packagesSupportedValue = shell?.packages === true;
  const isMobilePlatform = targetOs === "android" || targetOs === "ios";
  const shellVersionFromShell = typeof shell?.version === "string" && shell.version.trim().length > 0
    ? shell.version.trim()
    : null;
  const shellBuildFromShell = typeof shell?.build === "number" && Number.isFinite(shell.build) && shell.build > 0
    ? Math.trunc(shell.build)
    : null;

  const useAsyncEnvInit = typeof options.session.appUpdateEnvironmentAsync === "function";

  let initialEnv: AppUpdateEnvironment;
  let initialNativeShell = { version: null as string | null, build: null as number | null };
  if (useAsyncEnvInit) {
    initialEnv = parseAppUpdateEnvironment({ distribution: "unknown", updaterConfigured: false }, shell, activeRunningPackage);
  } else {
    let rawSync: unknown = null;
    try {
      rawSync = options.session.appUpdateEnvironment?.() ?? null;
    } catch {
      rawSync = null;
    }
    initialNativeShell = extractNativeShellInfo(rawSync);
    initialEnv = parseAppUpdateEnvironment(rawSync, shell, activeRunningPackage);
  }

  const env = signal<AppUpdateEnvironment>(initialEnv);
  const envLoaded = signal<boolean>(!useAsyncEnvInit);
  const shellVersionSig = signal<string | null>(shellVersionFromShell ?? initialNativeShell.version);
  const shellBuildSig = signal<number | null>(shellBuildFromShell ?? initialNativeShell.build);
  const stagedPackageSig = signal<StagedPackage | null>(null);
  const packageRestartDeferred = signal<boolean>(false);
  const extensionUpdates = signal<readonly ExtensionUpdate[]>([]);
  const stagedExtensionIds = signal<readonly string[]>([]);
  const isAvailable = computed(() => envLoaded() && isEnvironmentAvailable(env()));

  const initialPhase: AppUpdatePhase = !envLoaded()
    ? "idle"
    : isEnvironmentAvailable(initialEnv)
      ? "idle"
      : "unavailable";

  const phase = signal<AppUpdatePhase>(initialPhase);
  const pendingChannel = signal<UpdateChannel | null>(null);
  const checkedChannel = signal<UpdateChannel | null>(null);
  const offer = signal<UpdateOffer | null>(null);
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
  let checkGeneration = 0;
  let activeCheckPromise: Promise<UpdateOffer | null> | null = null;
  let activeCheckIsBackground = false;
  let activeAbortController: AbortController | null = null;
  let downloadGeneration = 0;
  let downloadCancelled = false;
  let reopenPromptOnDownloadDone = false;
  let dismissedVersions: Partial<Record<UpdateChannel, string>> = {};
  let handoffCommitted = false;
  let failureLogDismissed = false;
  let backgroundScheduled = false;
  let cancelBackgroundTimer: (() => void) | null = null;
  let cancelEnvProbeTimer: (() => void) | null = null;
  let envLoadPromise: Promise<void> | null = null;
  let pendingExternalInvalidation = false;
  let lastObservedChannel: UpdateChannel | null = null;
  let disposed = false;
  let stagedPackageOffer: UpdateOffer | null = null;
  let packageOpQueue: Promise<void> = Promise.resolve();
  let extensionOpQueue: Promise<void> = Promise.resolve();
  // Serializes only nsh/updater Kind::Update operations (download/install/restart) so they
  // never collide on nsh-core's Found mutex while keeping Kind::Check decoupled.
  let nshUpdateOpQueue: Promise<void> = Promise.resolve();
  let latestExtGeneration = 0;
  const stagedExtensionBuilds = new Map<string, number>();
  const inFlightExtensionPromises = new Map<string, Promise<void>>();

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
        || currentPhase === "no-platform-asset"
        || currentPhase === "downloading"
        || currentPhase === "ready-to-install")
    ) {
      return displayVersion(currentOffer.version, currentOffer.commitSha);
    }
    return null;
  });

  function applyLoadedEnvironment(
    parsed: AppUpdateEnvironment,
    nativeShell?: { version: string | null; build: number | null },
  ): void {
    batch(() => {
      const firstLoad = !envLoaded();
      env.set(parsed);
      envLoaded.set(true);
      if (nativeShell) {
        if (shellVersionFromShell === null && nativeShell.version !== null) {
          shellVersionSig.set(nativeShell.version);
        }
        if (shellBuildFromShell === null && nativeShell.build !== null) {
          shellBuildSig.set(nativeShell.build);
        }
      }
      if (firstLoad) lastObservedChannel = untracked(() => currentChannel());
      if (!failureLogDismissed) {
        failureLog.set(parsed.failureLog);
      }
      const nextAvailable = isEnvironmentAvailable(parsed);
      if (!nextAvailable && untracked(() => phase()) === "idle" && activeOp === null) {
        phase.set("unavailable");
      } else if (nextAvailable && untracked(() => phase()) === "unavailable" && activeOp === null) {
        phase.set("idle");
      }
    });
  }

  async function probeEnvironmentFromSession(): Promise<{
    parsed: AppUpdateEnvironment;
    nativeShell: { version: string | null; build: number | null };
  }> {
    let raw: unknown = { distribution: "unknown", updaterConfigured: false };
    if (typeof options.session.appUpdateEnvironmentAsync === "function") {
      raw = await options.session.appUpdateEnvironmentAsync();
    } else if (typeof options.session.appUpdateEnvironment === "function") {
      raw = options.session.appUpdateEnvironment();
    }
    return {
      parsed: parseAppUpdateEnvironment(raw, shell, activeRunningPackage),
      nativeShell: extractNativeShellInfo(raw),
    };
  }

  async function ensureEnvironmentLoaded(): Promise<void> {
    if (untracked(() => envLoaded()) || disposed) return;
    if (!envLoadPromise) {
      if (cancelEnvProbeTimer) {
        cancelEnvProbeTimer();
        cancelEnvProbeTimer = null;
      }
      envLoadPromise = probeEnvironmentFromSession()
        .then(({ parsed, nativeShell }) => {
          if (!disposed) {
            applyLoadedEnvironment(parsed, nativeShell);
          }
        })
        .catch(() => {
          if (!disposed) {
            applyLoadedEnvironment(
              parseAppUpdateEnvironment({ distribution: "unknown", updaterConfigured: false }, shell, activeRunningPackage),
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

  function refreshActivitySnapshotStrict(): AppUpdateActivityBlockers {
    const raw = options.session.appUpdateActivityBlockers();
    if (!raw || typeof raw !== "object") {
      throw new Error("Unable to check active tracking tasks");
    }
    const parsed = parseActivityBlockers(raw);
    if (!disposed) {
      batch(() => {
        steamvrRunning.set(parsed.steamvrRunning);
        connectedTrackersCount.set(parsed.connectedTrackers);
      });
    }
    return parsed;
  }

  function enqueuePackageOp<T>(fn: () => Promise<T>): Promise<T> {
    const run = packageOpQueue.then(fn, fn);
    packageOpQueue = run.then(() => undefined, () => undefined);
    return run;
  }

  function enqueueNshUpdateOp<T>(fn: () => Promise<T>): Promise<T> {
    const run = nshUpdateOpQueue.then(fn, fn);
    nshUpdateOpQueue = run.then(() => undefined, () => undefined);
    return run;
  }

  function enqueueExtensionOp(fn: () => Promise<void>): Promise<void> {
    const run = extensionOpQueue.then(fn, fn);
    extensionOpQueue = run.then(() => undefined, () => undefined);
    return run;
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

  function invalidateOfferState(): void {
    if (handoffCommitted) return;
    latestExtGeneration++;
    reopenPromptOnDownloadDone = false;
    if (desktopSupported) {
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
      packageRestartDeferred.set(false);
      promptOpen.set(false);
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
    latestExtGeneration++;

    if (activeOp === "switching" || !untracked(() => envLoaded())) return;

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
      void Promise.resolve().then(() => {
        if (!disposed && !handoffCommitted && activeOp === null) {
          invalidateOfferState();
        }
      });
    }
  });

  async function applyChannelNow(next: UpdateChannel): Promise<boolean> {
    activeOp = "switching";
    invalidateOfferState();
    try {
      await options.setChannel(next);
      lastObservedChannel = untracked(() => currentChannel());
      if (lastObservedChannel !== next) throw new Error("Update channel was not saved");
      return true;
    } catch (cause) {
      if (!disposed) {
        error.set(errorMessage(cause));
        lastFailedOperation.set({ channel: next });
        phase.set("failed");
      }
      return false;
    } finally {
      activeOp = null;
    }
  }

  async function flushPendingChannelAndInvalidation(): Promise<void> {
    let changed = false;
    if (handoffCommitted) return;
    if (pendingExternalInvalidation && !disposed && activeOp === null) {
      pendingExternalInvalidation = false;
      invalidateOfferState();
    }
    while (!disposed && !handoffCommitted && activeOp === null) {
      const target = untracked(() => pendingChannel());
      if (target === null) break;
      pendingChannel.set(null);
      const failed = untracked(() => lastFailedOperation());
      if (target === untracked(() => currentChannel())
        && !(failed && typeof failed === "object" && failed.channel === target)) continue;
      changed = await applyChannelNow(target);
      if (pendingExternalInvalidation && !disposed && activeOp === null) {
        pendingExternalInvalidation = false;
        invalidateOfferState();
        changed = false;
      }
    }
    if (changed) await checkForUpdates();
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

  function isExtensionRunStale(extGeneration: number, expectedChannel: UpdateChannel): boolean {
    return disposed
      || handoffCommitted
      || extGeneration !== latestExtGeneration
      || hasPendingChannelInvalidation(expectedChannel);
  }

  function presentResult(result: CheckResult, channel: UpdateChannel, background: boolean): void {
    const next = result.offer;
    const dismissed = dismissedVersions[channel] ?? options.dismissedUpdateVersions?.()[channel];
    const showPrompt = background && next !== null && dismissed !== next.version;
    const deferredPackageRestart = next?.route === "package" && next.alreadyStaged && isMobilePlatform;
    if (next?.alreadyStaged || (showPrompt && next?.canAutoInstall)) refreshActivitySnapshot();
    batch(() => {
      checkedChannel.set(channel);
      lastFailedOperation.set(null);
      error.set(null);
      packageRestartDeferred.set(deferredPackageRestart);
      offer.set(next);
      progress.set(next?.alreadyStaged && next.size !== null
        ? { received: next.size, total: next.size, percent: 100 }
        : null);
      if (showPrompt) promptOpen.set(true);
      phase.set(result.phase);
    });
  }

  type ShellDiscoveryOutcome =
    | { readonly ok: true; readonly result: CheckResult }
    | { readonly ok: false; readonly error: unknown };

  function evaluateShellRaw(
    raw: unknown,
    targetChannel: UpdateChannel,
    currentEnv: AppUpdateEnvironment,
  ): ShellDiscoveryOutcome {
    try {
      const parsed = parseCheckResult(
        raw,
        targetChannel,
        currentEnv,
        desktopSupported,
        targetOs,
        activeRunningPackage,
      );
      return {
        ok: true,
        result: normalizeShellResultForRunningPackage(
          parsed,
          activeRunningPackage,
          targetChannel,
          targetOs,
        ),
      };
    } catch (cause) {
      return { ok: false, error: cause };
    }
  }

  function restoreStagedPackageForChannel(
    targetChannel: UpdateChannel,
    currentEnv: AppUpdateEnvironment,
  ): UpdateOffer | null {
    const staged = untracked(() => stagedPackageSig());
    if (
      staged === null
      || stagedPackageOffer === null
      || staged.channel !== targetChannel
      || staged.build <= currentEnv.runningBuild
    ) {
      return null;
    }
    return {
      ...stagedPackageOffer,
      channel: targetChannel,
      alreadyStaged: true,
    };
  }

  function combineDiscoveryResults(
    shellOutcome: ShellDiscoveryOutcome,
    pkgUpdate: PackageUpdate | null,
    targetChannel: UpdateChannel,
    currentEnv: AppUpdateEnvironment,
  ): CheckResult {
    const effectiveRunningChannel = resolveEffectiveRunningChannel(currentEnv, activeRunningPackage);
    const pkgVersion = typeof pkgUpdate?.version === "string" ? pkgUpdate.version.trim() : "";
    const pkgBuild = typeof pkgUpdate?.build === "number" && Number.isFinite(pkgUpdate.build)
      ? Math.trunc(pkgUpdate.build)
      : 0;

    if (pkgUpdate !== null && pkgVersion.length > 0 && pkgBuild > currentEnv.runningBuild) {
      const shellResult = shellOutcome.ok ? shellOutcome.result : null;
      const shellOffer = shellResult?.offer ?? null;
      const shellNeedsNewerNative =
        shellResult !== null
        && shellOffer !== null
        && (shellResult.phase === "available" || shellResult.phase === "ready-to-install")
        && (
          (typeof shellOffer.build === "number" && Number.isFinite(shellOffer.build) && shellOffer.build > pkgBuild)
          || (shellOffer.build == null && isLegacyShellNewerThanVersion(shellOffer.version, pkgVersion))
        );
      if (!shellNeedsNewerNative) {
        const sameReleaseShell = shellOffer !== null && shellOffer.version === pkgVersion
          ? shellOffer
          : null;
        const pkgNotes = typeof pkgUpdate.notes === "string" && pkgUpdate.notes.trim().length > 0
          ? pkgUpdate.notes
          : (sameReleaseShell?.notes ?? null);
        const pkgSize = typeof pkgUpdate.size === "number" && Number.isFinite(pkgUpdate.size) && pkgUpdate.size > 0
          ? Math.trunc(pkgUpdate.size)
          : null;
        const staged = untracked(() => stagedPackageSig());
        const isAlreadyStaged = staged !== null
          && staged.version === pkgVersion
          && staged.build === pkgBuild;
        const pkgOffer: UpdateOffer = {
          route: "package",
          version: pkgVersion,
          build: pkgBuild,
          channel: targetChannel,
          commitSha: sameReleaseShell?.commitSha ?? null,
          isSwitch: targetChannel !== effectiveRunningChannel
            && inferChannelFromVersion(pkgVersion) !== effectiveRunningChannel,
          notes: pkgNotes,
          size: pkgSize,
          url: null,
          releasePage: sameReleaseShell?.releasePage
            ?? shellOffer?.releasePage
            ?? defaultPackageReleasePage(targetChannel, pkgVersion, currentEnv),
          offerId: null,
          alreadyStaged: isAlreadyStaged,
          canAutoInstall: true,
        };
        if (isAlreadyStaged) {
          stagedPackageOffer = pkgOffer;
        }
        return {
          phase: isAlreadyStaged ? "ready-to-install" : "available",
          offer: pkgOffer,
        };
      }
      return shellResult!;
    }

    if (!shellOutcome.ok) {
      throw shellOutcome.error;
    }

    const restored = restoreStagedPackageForChannel(targetChannel, currentEnv);
    if (restored !== null) {
      const shellOffer = shellOutcome.result.offer;
      const shellBuild = shellOffer?.build;
      const shellStrictlyNewerThanStaged =
        shellOffer !== null
        && (shellOutcome.result.phase === "available" || shellOutcome.result.phase === "ready-to-install")
        && (
          (typeof shellBuild === "number" && Number.isFinite(shellBuild) && shellBuild > (restored.build ?? 0))
          || (shellBuild == null && isLegacyShellNewerThanVersion(shellOffer.version, restored.version))
        );
      if (!shellStrictlyNewerThanStaged) {
        return { phase: "ready-to-install", offer: restored };
      }
    }

    return shellOutcome.result;
  }

  function scheduleExtensionCheckAndStage(
    currentEnv: AppUpdateEnvironment,
    targetLocale: string,
    expectedChannel: UpdateChannel,
    isBackground: boolean,
  ): void {
    const origin = currentEnv.extensionsOrigin;
    if (
      !origin
      || typeof updater.checkForExtension !== "function"
    ) {
      return;
    }
    const extGeneration = ++latestExtGeneration;
    void enqueueExtensionOp(async () => {
      if (isExtensionRunStale(extGeneration, expectedChannel)) return;

      let installed: readonly InstalledExtension[] = [];
      if (typeof updater.installedExtensions === "function") {
        try {
          const rawInstalled = updater.installedExtensions();
          if (Array.isArray(rawInstalled)) {
            installed = rawInstalled;
          }
        } catch {
          return;
        }
      }

      const checkExtensionEligible = async (id: string): Promise<boolean> => {
        if (typeof options.isExtensionUpdateEligible !== "function") return true;
        try {
          return Boolean(await options.isExtensionUpdateEligible(id));
        } catch {
          return false;
        }
      };

      const rawCandidateIds: string[] = [];
      const seenIds = new Set<string>();
      const pushCandidate = (id: unknown) => {
        if (!isSafeExtensionId(id) || seenIds.has(id)) return;
        seenIds.add(id);
        rawCandidateIds.push(id);
      };
      for (const ext of installed) {
        pushCandidate(ext?.id);
      }
      if (typeof options.candidateOfficialExtensionIds === "function") {
        try {
          const extra = await options.candidateOfficialExtensionIds();
          if (isExtensionRunStale(extGeneration, expectedChannel)) return;
          if (Array.isArray(extra)) {
            for (const id of extra) {
              pushCandidate(id);
            }
          }
        } catch {
          if (isExtensionRunStale(extGeneration, expectedChannel)) return;
        }
      }

      if (rawCandidateIds.length === 0) {
        if (!isExtensionRunStale(extGeneration, expectedChannel)) {
          extensionUpdates.set([]);
        }
        return;
      }

      const found: ExtensionUpdate[] = [];
      for (const id of rawCandidateIds) {
        if (isExtensionRunStale(extGeneration, expectedChannel)) return;
        const eligible = await checkExtensionEligible(id);
        if (isExtensionRunStale(extGeneration, expectedChannel)) return;
        if (!eligible) continue;

        const url = `${origin}/${encodeURIComponent(id)}/latest.json`;
        try {
          await nshUpdateOpQueue;
          if (isExtensionRunStale(extGeneration, expectedChannel)) return;
          const available = await updater.checkForExtension!(id, { url, locale: targetLocale });
          if (isExtensionRunStale(extGeneration, expectedChannel)) return;
          if (
            available
            && typeof available.id === "string"
            && available.id === id
            && typeof available.build === "number"
            && Number.isFinite(available.build)
            && available.build > 0
          ) {
            found.push({ ...available, build: Math.trunc(available.build) });
          }
        } catch {
          // Best-effort extension checks never fail app update checks.
          if (isExtensionRunStale(extGeneration, expectedChannel)) return;
        }
      }

      if (isExtensionRunStale(extGeneration, expectedChannel)) return;
      extensionUpdates.set(found);

      if (found.length === 0 || typeof updater.downloadExtension !== "function") {
        return;
      }
      const shouldStage = !isBackground || untracked(() => options.autoCheckUpdates());
      if (!shouldStage) {
        return;
      }

      for (const extUpdate of found) {
        if (isExtensionRunStale(extGeneration, expectedChannel)) return;

        const prevStagedBuild = stagedExtensionBuilds.get(extUpdate.id) ?? 0;
        if (extUpdate.build <= prevStagedBuild) {
          continue;
        }
        if (inFlightExtensionPromises.has(extUpdate.id)) {
          continue;
        }

        const stillEligible = await checkExtensionEligible(extUpdate.id);
        if (isExtensionRunStale(extGeneration, expectedChannel)) return;
        if (!stillEligible) {
          extensionUpdates.update((prev) => prev.filter((item) => item.id !== extUpdate.id));
          stagedExtensionBuilds.delete(extUpdate.id);
          stagedExtensionIds.update((prev) => prev.filter((item) => item !== extUpdate.id));
          continue;
        }

        let liveBlockers: AppUpdateActivityBlockers;
        try {
          liveBlockers = refreshActivitySnapshotStrict();
        } catch {
          break;
        }
        const workBlockers = extractBlockingReasons(liveBlockers, { allowDeferredSteamVr: true });
        if (workBlockers.length > 0) {
          break;
        }

        let settleInFlight!: () => void;
        const inFlight = new Promise<void>((resolve) => {
          settleInFlight = resolve;
        });
        inFlightExtensionPromises.set(extUpdate.id, inFlight);
        try {
          let downloaded = false;
          try {
            downloaded = await enqueueNshUpdateOp(async () => {
              if (isExtensionRunStale(extGeneration, expectedChannel)) return false;
              await updater.downloadExtension!(extUpdate);
              return true;
            });
          } catch {
            // Best-effort extension staging never fails app update checks.
          }

          if (downloaded && !disposed) {
            const stillEligibleAfter = await checkExtensionEligible(extUpdate.id);
            if (!disposed) {
              if (!stillEligibleAfter) {
                extensionUpdates.update((prev) => prev.filter((item) => item.id !== extUpdate.id));
                stagedExtensionBuilds.delete(extUpdate.id);
                stagedExtensionIds.update((prev) => prev.filter((item) => item !== extUpdate.id));
              } else {
                const recorded = stagedExtensionBuilds.get(extUpdate.id) ?? 0;
                if (extUpdate.build > recorded) {
                  stagedExtensionBuilds.set(extUpdate.id, extUpdate.build);
                  stagedExtensionIds.update((prev) => (
                    prev.includes(extUpdate.id) ? prev : [...prev, extUpdate.id]
                  ));
                }
              }
            }
          }
        } finally {
          if (inFlightExtensionPromises.get(extUpdate.id) === inFlight) {
            inFlightExtensionPromises.delete(extUpdate.id);
          }
          settleInFlight();
        }

        if (isExtensionRunStale(extGeneration, expectedChannel)) return;
      }
    });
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

    activeOp = "checking";
    activeCheckIsBackground = requestedBackground;
    const generation = ++checkGeneration;

    if (!requestedBackground) {
      batch(() => {
        error.set(null);
        blockers.set([]);
        confirmTrackersCount.set(null);
        progress.set(null);
        lastFailedOperation.set(null);
        phase.set("checking");
      });
    }

    const runCheck = (async (): Promise<UpdateOffer | null> => {
      let timestampPromise: Promise<void> | null = null;
      let targetChannel = untracked(() => currentChannel());
      let extensionTask: {
        env: AppUpdateEnvironment;
        locale: string;
        channel: UpdateChannel;
      } | null = null;
      try {
        if (!untracked(() => envLoaded())) {
          await ensureEnvironmentLoaded();
        }
        if (generation !== checkGeneration || disposed || handoffCommitted) return null;

        const currentEnv = untracked(() => env());
        if (!isEnvironmentAvailable(currentEnv)) {
          if (!activeCheckIsBackground) {
            phase.set("unavailable");
          }
          return null;
        }

        targetChannel = untracked(() => currentChannel());
        const targetLocale = untracked(() => options.locale());
        extensionTask = {
          env: currentEnv,
          locale: targetLocale,
          channel: targetChannel,
        };

        // Persist background attempt timestamp at start so repeated offline/signature failures
        // stay throttled by the channel cooldown while remaining quiet in the UI.
        if (requestedBackground) {
          timestampPromise = safeRecordCheckTimestamp();
        }

        const pkgOpts = packagesSupportedValue && typeof updater.checkForPackage === "function"
          ? packageCheckOptionsForChannel(targetChannel, targetLocale, currentEnv)
          : null;

        const shellPromise = options.session.checkAppUpdate(targetChannel, targetLocale);
        const pkgPromise: Promise<PackageUpdate | null> = pkgOpts !== null && updater.checkForPackage
          ? enqueuePackageOp(async () => {
              await nshUpdateOpQueue;
              if (generation !== checkGeneration || hasPendingChannelInvalidation(targetChannel)) {
                return null;
              }
              return updater.checkForPackage!(pkgOpts);
            })
          : Promise.resolve(null);

        const [shellSettled, pkgSettled] = await Promise.allSettled([shellPromise, pkgPromise]);
        if (generation !== checkGeneration || hasPendingChannelInvalidation(targetChannel)) return null;

        const shellOutcome: ShellDiscoveryOutcome = shellSettled.status === "fulfilled"
          ? evaluateShellRaw(shellSettled.value, targetChannel, currentEnv)
          : { ok: false, error: shellSettled.reason };
        const pkgUpdate = pkgSettled.status === "fulfilled" ? pkgSettled.value : null;

        const finalResult = combineDiscoveryResults(shellOutcome, pkgUpdate, targetChannel, currentEnv);

        await (timestampPromise ?? safeRecordCheckTimestamp());
        if (generation !== checkGeneration || hasPendingChannelInvalidation(targetChannel)) return null;
        const shouldPresent = !activeCheckIsBackground
          || finalResult.phase === "available"
          || finalResult.phase === "ready-to-install"
          || finalResult.phase === "no-platform-asset";
        if (shouldPresent) {
          presentResult(finalResult, targetChannel, activeCheckIsBackground);
        }
        return shouldPresent ? finalResult.offer : null;
      } catch (cause) {
        if (timestampPromise) await timestampPromise;
        if (generation !== checkGeneration || hasPendingChannelInvalidation(targetChannel)) return null;
        const restored = restoreStagedPackageForChannel(targetChannel, untracked(() => env()));
        if (restored !== null) {
          if (!activeCheckIsBackground) {
            presentResult({ phase: "ready-to-install", offer: restored }, targetChannel, false);
          }
          return activeCheckIsBackground ? null : restored;
        }
        if (!activeCheckIsBackground) {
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
        if (generation === checkGeneration) {
          const finalIsBackground = activeCheckIsBackground;
          activeOp = null;
          activeCheckPromise = null;
          activeCheckIsBackground = false;
          if (pendingExternalInvalidation || untracked(() => pendingChannel()) !== null) {
            await flushPendingChannelAndInvalidation();
          }
          if (
            extensionTask !== null
            && generation === checkGeneration
            && !hasPendingChannelInvalidation(extensionTask.channel)
          ) {
            scheduleExtensionCheckAndStage(
              extensionTask.env,
              extensionTask.locale,
              extensionTask.channel,
              finalIsBackground,
            );
          }
        }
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
      packageRestartDeferred.set(false);
      lastFailedOperation.set(null);
      progress.set({
        received: 0,
        total: current.size,
        percent: current.size !== null && current.size > 0 ? 0 : null,
      });
      phase.set("downloading");
    });

    const generation = ++downloadGeneration;
    const onProgress = (rawProgress: unknown) => {
      if (generation !== downloadGeneration || activeOp !== "downloading" || downloadCancelled || disposed) return;
      progress.set(normalizeProgress(rawProgress, current.size));
    };
    try {
      if (current.route === "package") {
        if (typeof updater.downloadPackage !== "function" || typeof updater.checkForPackage !== "function") {
          throw new Error("Package updates are not supported in this build");
        }
        const currentEnv = untracked(() => env());
        const locale = untracked(() => options.locale());
        const pkgOpts = packageCheckOptionsForChannel(current.channel, locale, currentEnv);
        if (pkgOpts === null) {
          throw new Error("Package update feed is not configured for this channel");
        }
        const expectedBuild = typeof current.build === "number" && Number.isFinite(current.build)
          ? Math.trunc(current.build)
          : 0;

        const pkgOutcome = await enqueuePackageOp<
          | { readonly kind: "downloaded"; readonly version: string; readonly build: number }
          | { readonly kind: "mismatched"; readonly rechecked: PackageUpdate | null }
          | { readonly kind: "invalidated" }
        >(() => enqueueNshUpdateOp(async () => {
          if (hasPendingChannelInvalidation(current.channel)) {
            return { kind: "invalidated" };
          }
          const rechecked = await updater.checkForPackage!(pkgOpts);
          if (hasPendingChannelInvalidation(current.channel)) {
            return { kind: "invalidated" };
          }
          const recheckedVersion = typeof rechecked?.version === "string" ? rechecked.version.trim() : "";
          const recheckedBuild = typeof rechecked?.build === "number" && Number.isFinite(rechecked.build)
            ? Math.trunc(rechecked.build)
            : 0;
          if (
            !rechecked
            || recheckedVersion.length === 0
            || recheckedBuild <= 0
            || recheckedVersion !== current.version
            || recheckedBuild !== expectedBuild
          ) {
            return { kind: "mismatched", rechecked };
          }
          await updater.downloadPackage!(onProgress);
          return { kind: "downloaded", version: recheckedVersion, build: recheckedBuild };
        }));

        if (pkgOutcome.kind === "invalidated") {
          return false;
        }
        if (pkgOutcome.kind === "mismatched") {
          if (hasPendingChannelInvalidation(current.channel)) return false;
          let shellOutcome: ShellDiscoveryOutcome;
          try {
            const raw = await options.session.checkAppUpdate(current.channel, locale);
            if (hasPendingChannelInvalidation(current.channel)) return false;
            shellOutcome = evaluateShellRaw(raw, current.channel, untracked(() => env()));
          } catch (cause) {
            if (hasPendingChannelInvalidation(current.channel)) return false;
            shellOutcome = { ok: false, error: cause };
          }
          const refreshed = combineDiscoveryResults(
            shellOutcome,
            pkgOutcome.rechecked,
            current.channel,
            untracked(() => env()),
          );
          presentResult(refreshed, current.channel, false);
          return false;
        }

        const committedOffer: UpdateOffer = {
          ...current,
          version: pkgOutcome.version,
          build: pkgOutcome.build,
          alreadyStaged: true,
        };
        stagedPackageOffer = committedOffer;
        stagedPackageSig.set({
          version: pkgOutcome.version,
          build: pkgOutcome.build,
          channel: current.channel,
        });

        if (disposed || handoffCommitted) return true;
        refreshActivitySnapshot();
        batch(() => {
          offer.set(committedOffer);
          if (isMobilePlatform) {
            packageRestartDeferred.set(true);
          }
          const total = current.size ?? progress()?.total;
          if (total) progress.set({ received: total, total, percent: 100 });
          phase.set("ready-to-install");
          if (reopenPromptOnDownloadDone && !hasPendingChannelInvalidation(current.channel)) {
            promptOpen.set(true);
          }
        });
        return true;
      } else if (current.offerId !== null) {
        const result = (current.route === "windows-setup"
          ? await options.session.downloadWindowsSetupUpdate(current.offerId, onProgress)
          : await options.session.downloadStandaloneUpdate(current.offerId, onProgress)) as Record<string, unknown> | null;
        if (result?.offerId !== current.offerId || result.version !== current.version) {
          throw new Error("Downloaded package does not match the selected update");
        }
      } else {
        const abortController = new AbortController();
        activeAbortController = abortController;
        const locale = untracked(() => options.locale());
        await nshUpdateOpQueue;
        if (hasPendingChannelInvalidation(current.channel)) return false;
        if (downloadCancelled || abortController.signal.aborted) {
          progress.set(null);
          phase.set("available");
          return false;
        }
        const candidate = await updater.checkForUpdate(current.channel === "stable"
          ? { locale }
          : { channel: current.channel, locale }).catch((cause: unknown) => {
            if ((cause as { code?: string } | null)?.code === "ERR_NO_PLATFORM_ASSET") return null;
            throw cause;
          });
        if (hasPendingChannelInvalidation(current.channel)) return false;
        const matches = candidate?.canInstall && candidate.version === current.version && candidate.url === current.url;
        if (!downloadCancelled && !matches) {
          const raw = await options.session.checkAppUpdate(current.channel, locale);
          if (hasPendingChannelInvalidation(current.channel)) return false;
          if (downloadCancelled) {
            progress.set(null);
            phase.set("available");
            return false;
          }
          const fresh = normalizeShellResultForRunningPackage(
            parseCheckResult(raw, current.channel, env(), desktopSupported, targetOs, activeRunningPackage),
            activeRunningPackage,
            current.channel,
            targetOs,
          );
          if (fresh.phase === "available" && fresh.offer.offerId === null
            && fresh.offer.version === current.version && fresh.offer.url === current.url) {
            fresh.offer = { ...fresh.offer, route: "manual", canAutoInstall: false };
          }
          presentResult(fresh, current.channel, false);
          return false;
        }
        if (downloadCancelled) {
          progress.set(null);
          phase.set("available");
          return false;
        }
        await enqueueNshUpdateOp(async () => {
          if (downloadCancelled || abortController.signal.aborted) {
            const abortErr = new Error("download cancelled") as Error & { code?: string };
            abortErr.name = "AbortError";
            abortErr.code = "ABORT_ERR";
            throw abortErr;
          }
          await updater.downloadUpdate(onProgress, { signal: abortController.signal });
        });
      }
      if (hasPendingChannelInvalidation(current.channel)) return false;
      if (downloadCancelled) {
        batch(() => {
          progress.set(null);
          phase.set("available");
        });
        return false;
      }
      refreshActivitySnapshot();
      batch(() => {
        offer.set({ ...current, alreadyStaged: true });
        const total = current.size ?? progress()?.total;
        if (total) progress.set({ received: total, total, percent: 100 });
        phase.set("ready-to-install");
        if (reopenPromptOnDownloadDone) promptOpen.set(true);
      });
      return true;
    } catch (cause) {
      if (hasPendingChannelInvalidation(current.channel)) return false;
      if (current.route !== "package" && (downloadCancelled || isAbortError(cause))) {
        batch(() => {
          progress.set(null);
          error.set(null);
          lastFailedOperation.set(null);
          phase.set("available");
        });
        return false;
      }
      batch(() => {
        error.set(errorMessage(cause));
        lastFailedOperation.set("download");
        phase.set("failed");
        if (reopenPromptOnDownloadDone) promptOpen.set(true);
      });
      return false;
    } finally {
      reopenPromptOnDownloadDone = false;
      activeAbortController = null;
      downloadCancelled = false;
      activeOp = null;
      await flushPendingChannelAndInvalidation();
    }
  }

  function cancelDownload(): void {
    if (activeOp !== "downloading") return;
    if (untracked(() => offer())?.route === "package") return;
    downloadCancelled = true;
    reopenPromptOnDownloadDone = false;
    if (untracked(() => offer())?.offerId != null) {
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

    if (current.route === "package" && isMobilePlatform) {
      packageRestartDeferred.set(true);
      return false;
    }

    const allowDeferredSteamVr = canDeferSteamVrDriverForRoute(current.route, targetOs);
    let liveBlockers: AppUpdateActivityBlockers;
    if (current.route === "package") {
      try {
        liveBlockers = refreshActivitySnapshotStrict();
      } catch (cause) {
        if (!disposed && !handoffCommitted) {
          batch(() => {
            blockers.set([]);
            confirmTrackersCount.set(null);
            error.set(errorMessage(cause));
            lastFailedOperation.set("install");
            phase.set("failed");
          });
        }
        return false;
      }
    } else {
      liveBlockers = refreshActivitySnapshot();
    }
    const blocking = extractBlockingReasons(liveBlockers, {
      allowDeferredSteamVr: current.route === "package" || allowDeferredSteamVr,
    });
    if (blocking.length > 0) {
      batch(() => {
        blockers.set(blocking);
        confirmTrackersCount.set(null);
        error.set(null);
        lastFailedOperation.set(null);
      });
      return false;
    }
    blockers.set([]);

    if (liveBlockers.connectedTrackers > 0 && installOpts?.confirmedConnectedTrackers !== true) {
      batch(() => {
        confirmTrackersCount.set(liveBlockers.connectedTrackers);
        error.set(null);
        lastFailedOperation.set(null);
      });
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
      if (current.route === "package") {
        if (typeof updater.restartToPackage !== "function") {
          throw new Error("Package restart is not supported in this build");
        }
        persistPendingAppUpdate({ version: current.version, channel: current.channel });
        try {
          await enqueueNshUpdateOp(() => updater.restartToPackage!());
          handoffCommitted = true;
        } catch (cause) {
          persistPendingAppUpdate(null);
          throw cause;
        }
        return true;
      }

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
        const { parsed: freshEnv, nativeShell } = await probeEnvironmentFromSession();
        if (disposed) return false;
        applyLoadedEnvironment(freshEnv, nativeShell);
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
            phase.set(isEnvironmentAvailable(freshEnv) ? "available" : "unavailable");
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

        if (current.offerId !== null) {
          await options.session.installStandaloneUpdate(current.offerId);
          handoffCommitted = true;
          options.restartForCommittedUpdate();
          return true;
        }

        // `nsh/updater` `installAndRestart()` unpacks, verifies, and swaps the app on disk FIRST,
        // then triggers `desktop::restart()` (which fires `Application.on("quit")` to run
        // `shutdownServer()` once). Leave the tracking server live until replacement succeeds so
        // failures leave tracking running without disruption.
        persistPendingAppUpdate({ version: current.version, channel: current.channel });
        try {
          await enqueueNshUpdateOp(() => updater.installAndRestart());
          handoffCommitted = true;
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
    if (
      !currentOffer
      && currentPhase !== "downloading"
      && currentPhase !== "failed"
      && untracked(() => stagedPackageSig()) === null
    ) {
      return;
    }
    if (activeOp === "downloading") {
      reopenPromptOnDownloadDone = true;
    }
    if (currentOffer?.canAutoInstall) refreshActivitySnapshot();
    promptOpen.set(true);
  }

  function dismissPrompt(): void {
    if (handoffCommitted || untracked(() => phase()) === "installing") return;
    const current = untracked(() => visibleOffer());
    if (current && (promptOpen() || current.isSwitch) && phase() !== "downloading") {
      dismissedVersions = { ...options.dismissedUpdateVersions?.(), ...dismissedVersions, [current.channel]: current.version };
      void saveDismissal(dismissedVersions);
    }
    batch(() => {
      confirmTrackersCount.set(null);
      promptOpen.set(false);
    });
  }

  async function saveDismissal(versions: Partial<Record<UpdateChannel, string>>): Promise<void> {
    try {
      await options.setDismissedUpdateVersions?.(versions);
    } catch {
    }
  }

  async function retry(): Promise<void> {
    if (disposed || handoffCommitted || !untracked(() => isAvailable()) || activeOp !== null) return;
    const failedOp = untracked(() => lastFailedOperation());
    if (failedOp && typeof failedOp === "object") {
      pendingChannel.set(failedOp.channel);
      await flushPendingChannelAndInvalidation();
      return;
    }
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
    const current = untracked(() => visibleOffer());
    if (!current || hasPendingChannelInvalidation(current.channel)) return false;
    const url = current.releasePage;
    error.set(null);
    try {
      const result = await openDownloadUrl(url);
      if (result && typeof result === "object" && "opened" in result && result.opened === false) {
        if (offer() === current && !hasPendingChannelInvalidation(current.channel)) {
          error.set(url);
        }
        return false;
      }
      return true;
    } catch (cause) {
      if (offer() === current && !hasPendingChannelInvalidation(current.channel)) {
        error.set(errorMessage(cause));
      }
      return false;
    }
  }

  async function selectChannel(next: UpdateChannel): Promise<void> {
    if (disposed || handoffCommitted || !untracked(() => isAvailable())) return;
    if (!availableChannels().includes(next)) return;
    const current = untracked(() => currentChannel());
    if (next === current && activeOp !== "switching") {
      pendingChannel.set(null);
      return;
    }
    if (activeOp === "checking") {
      checkGeneration++;
      activeOp = null;
      activeCheckPromise = null;
      activeCheckIsBackground = false;
    }
    latestExtGeneration++;
    pendingChannel.set(next);
    if (activeOp === null) await flushPendingChannelAndInvalidation();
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
    if (disposed || handoffCommitted || backgroundScheduled) return false;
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

  async function waitForExtensionDownload(id: string): Promise<void> {
    while (true) {
      const pending = inFlightExtensionPromises.get(id);
      if (!pending) return;
      await pending;
    }
  }

  function dispose(): void {
    disposed = true;
    latestExtGeneration++;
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
    isAndroid: targetOs === "android",
    environment: () => env(),
    environmentLoaded: () => envLoaded(),
    runningPackage: () => activeRunningPackage,
    stagedPackage: () => stagedPackageSig(),
    shellVersion: () => shellVersionSig(),
    shellBuild: () => shellBuildSig(),
    packagesSupported: () => packagesSupportedValue,
    packageRestartDeferred: () => packageRestartDeferred(),
    extensionUpdates: () => extensionUpdates(),
    stagedExtensionIds: () => stagedExtensionIds(),
    isAvailable: () => isAvailable(),
    phase: () => phase(),
    channel: currentChannel,
    availableChannels,
    pendingChannel: () => pendingChannel(),
    autoCheckUpdates: () => options.autoCheckUpdates(),
    checkedChannel: () => checkedChannel(),
    offer: () => visibleOffer(),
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
    waitForExtensionDownload,
    dispose,
  };
}
