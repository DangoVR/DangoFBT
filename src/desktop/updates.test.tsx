import { signal } from "nsh";
import { RELEASES_URL } from "../brand";
import { expect, test } from "nsh/test";
import type {
  AppUpdate,
  ExtensionCheckOptions,
  ExtensionUpdate,
  InstalledExtension,
  PackageCheckOptions,
  PackageUpdate,
  RunningPackage,
  ShellInfo,
  UpdateCheckOptions,
} from "nsh/updater";
import { getPlatformCapabilities, isDesktopSelfUpdateSupported } from "../lib/platformCapabilities";
import {
  createExtensionUpdateEligibilityCheck,
  UNINSTALLED_OFFICIAL_EXTENSIONS_STORAGE_KEY,
  type StorageLike,
} from "../lib/plugins";
import {
  AUTO_UPDATE_COOLDOWN_MS,
  autoUpdateCooldownMsForChannel,
  canDeferSteamVrDriverForRoute,
  createAppUpdateController,
  formatByteCount,
  inferChannelFromVersion,
  type AppUpdateActivityBlockers,
  type AppUpdateControllerOptions,
  type AppUpdateEnvironment,
  type NativeUpdaterSessionAdapter,
  type NshUpdaterAdapter,
  type OpenUrlOutcome,
  type UpdateChannel,
  type WindowsSetupOffer,
} from "./updates";

interface Deferred<T> {
  promise: Promise<T>;
  resolve: (value: T) => void;
  reject: (reason?: unknown) => void;
}

function deferred<T>(): Deferred<T> {
  let resolve!: (value: T) => void;
  let reject!: (reason?: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

function makeEnv(overrides: Partial<AppUpdateEnvironment> = {}): AppUpdateEnvironment {
  return {
    distribution: "windows-installed",
    managedFormat: null,
    updaterConfigured: true,
    canInstallWindowsSetup: true,
    canInstallStandalone: false,
    appId: "dev.dangovr.dangofbt",
    runningVersion: "26.12.0",
    runningBuild: 42,
    defaultChannel: "stable",
    availableChannels: ["stable", "beta"],
    channelUrls: {},
    extensionsOrigin: null,
    extraUserEntries: [],
    failureLog: null,
    ...overrides,
  };
}

function makeBlockers(overrides: Partial<AppUpdateActivityBlockers> = {}): AppUpdateActivityBlockers {
  return {
    bvhRecording: false,
    motionRecording: false,
    calibrating: false,
    firmwareFlashing: false,
    steamvrRunning: false,
    connectedTrackers: 0,
    ...overrides,
  };
}

interface HarnessOptions {
  env?: Partial<AppUpdateEnvironment>;
  asyncEnv?: boolean;
  appUpdateEnvironmentAsync?: () => Promise<unknown>;
  appUpdateActivityBlockersFreshAsync?: () => Promise<unknown>;
  shell?: ShellInfo | null;
  runningPackage?: RunningPackage | null;
  desktopSelfUpdateSupported?: boolean;
  platformOs?: string;
  initialChannel?: UpdateChannel;
  initialAutoCheck?: boolean;
  initialLastCheckAt?: number;
  initialLocale?: string;
  nowMs?: number;
  blockers?: Partial<AppUpdateActivityBlockers>;
  appUpdateActivityBlockers?: NativeUpdaterSessionAdapter["appUpdateActivityBlockers"];
  checkAppUpdate?: NativeUpdaterSessionAdapter["checkAppUpdate"];
  saveChannel?: (channel: UpdateChannel) => Promise<void>;
  dismissals?: Partial<Record<UpdateChannel, string>>;
  downloadWindowsSetupUpdate?: NativeUpdaterSessionAdapter["downloadWindowsSetupUpdate"];
  downloadStandaloneUpdate?: NativeUpdaterSessionAdapter["downloadStandaloneUpdate"];
  installStandaloneUpdate?: NativeUpdaterSessionAdapter["installStandaloneUpdate"];
  prepareWindowsSetupHandoff?: NativeUpdaterSessionAdapter["prepareWindowsSetupHandoff"];
  setPreference?: NativeUpdaterSessionAdapter["setPreference"];
  nshCheckForUpdate?: NshUpdaterAdapter["checkForUpdate"];
  nshDownloadUpdate?: NshUpdaterAdapter["downloadUpdate"];
  nshInstallAndRestart?: NshUpdaterAdapter["installAndRestart"];
  nshCheckForPackage?: NshUpdaterAdapter["checkForPackage"];
  nshDownloadPackage?: NshUpdaterAdapter["downloadPackage"];
  nshRestartToPackage?: NshUpdaterAdapter["restartToPackage"];
  nshInstalledExtensions?: NshUpdaterAdapter["installedExtensions"];
  nshCheckForExtension?: NshUpdaterAdapter["checkForExtension"];
  nshDownloadExtension?: NshUpdaterAdapter["downloadExtension"];
  candidateOfficialExtensionIds?: AppUpdateControllerOptions["candidateOfficialExtensionIds"];
  isExtensionUpdateEligible?: AppUpdateControllerOptions["isExtensionUpdateEligible"];
  quitForCommittedUpdate?: () => Promise<void>;
  openDownloadUrl?: (url: string) => Promise<OpenUrlOutcome> | OpenUrlOutcome;
}

const mainPage = (version: string) => `https://updates.dangovr.dev/dangofbt/releases/v${version}/index.html`;

function setupResult(setup: Omit<WindowsSetupOffer, "channel"> & { channel: string }) {
  return {
    status: "newer",
    version: setup.version,
    channel: setup.channel,
    notes: setup.notes,
    releasePage: setup.channel === "nightly" ? mainPage(setup.version) : undefined,
    assetUrl: "https://updates.dangovr.dev/setup.exe",
    setup,
  };
}

const portable = { distribution: "standalone", canInstallStandalone: true, canInstallWindowsSetup: false } as const;
const archiveUrl = "https://updates.dangovr.dev/download";

function createHarness(opts: HarnessOptions = {}) {
  const channelSig = signal<UpdateChannel>(opts.initialChannel ?? "stable");
  const autoCheckSig = signal<boolean>(opts.initialAutoCheck ?? false);
  const lastCheckSig = signal<number>(opts.initialLastCheckAt ?? 0);
  const localeSig = signal<string>(opts.initialLocale ?? "en");
  let currentBlockers = makeBlockers(opts.blockers);
  let currentEnv = makeEnv(opts.env);
  let nowValue = opts.nowMs ?? 1_800_000_000_000;

  const calls = {
    syncEnvCalls: 0,
    asyncEnvCalls: 0,
    checks: [] as Array<{ channel: string; locale: string }>,
    windowsDownloads: [] as number[],
    standaloneDownloads: [] as number[],
    standaloneInstalls: [] as number[],
    restarts: 0,
    windowsCancels: 0,
    windowsInvalidations: 0,
    windowsHandoffs: [] as number[],
    clearFailureLog: 0,
    setPreferences: [] as Array<{ key: string; value: unknown }>,
    nshChecks: [] as Array<UpdateCheckOptions | null | undefined>,
    nshDownloads: 0,
    nshInstalls: 0,
    nshPackageChecks: [] as Array<PackageCheckOptions | null | undefined>,
    nshPackageDownloads: 0,
    nshPackageRestarts: 0,
    nshExtensionChecks: [] as Array<{ id: string; options: ExtensionCheckOptions | null | undefined }>,
    nshExtensionDownloads: [] as ExtensionUpdate[],
    committedQuits: 0,
    openedUrls: [] as string[],
    persistedChannels: [] as UpdateChannel[],
    persistedAutoCheck: [] as boolean[],
    persistedLastCheckAt: [] as number[],
  };

  let pendingBackgroundFn: (() => void) | null = null;
  let backgroundCancelled = false;

  const session: NativeUpdaterSessionAdapter = {
    appUpdateEnvironment: () => {
      calls.syncEnvCalls += 1;
      return currentEnv;
    },
    ...(opts.asyncEnv || opts.appUpdateEnvironmentAsync
      ? {
          appUpdateEnvironmentAsync: async () => {
            calls.asyncEnvCalls += 1;
            if (opts.appUpdateEnvironmentAsync) {
              return opts.appUpdateEnvironmentAsync();
            }
            return currentEnv;
          },
        }
      : {}),
    appUpdateActivityBlockers: () => (
      opts.appUpdateActivityBlockers ? opts.appUpdateActivityBlockers() : currentBlockers
    ),
    appUpdateActivityBlockersFreshAsync: opts.appUpdateActivityBlockersFreshAsync,
    checkAppUpdate: async (channel, locale) => {
      calls.checks.push({ channel, locale });
      if (opts.checkAppUpdate) return opts.checkAppUpdate(channel, locale);
      if (currentEnv.distribution === "standalone") {
        return { status: "newer", channel, version: "26.13.0", notes: null, assetUrl: archiveUrl };
      }
      return { status: "current", channel, version: currentEnv.runningVersion, notes: null };
    },
    downloadWindowsSetupUpdate: async (offerId, onProgress) => {
      calls.windowsDownloads.push(offerId);
      if (opts.downloadWindowsSetupUpdate) {
        return opts.downloadWindowsSetupUpdate(offerId, onProgress);
      }
      return { offerId, version: "26.13.0", stagedPath: "/tmp/setup.exe", size: 1000, sha256: "a".repeat(64) };
    },
    downloadStandaloneUpdate: async (offerId, onProgress) => {
      calls.standaloneDownloads.push(offerId);
      if (!opts.downloadStandaloneUpdate) throw new Error("Unexpected standalone download");
      return opts.downloadStandaloneUpdate(offerId, onProgress);
    },
    installStandaloneUpdate: async (offerId) => {
      calls.standaloneInstalls.push(offerId);
      if (!opts.installStandaloneUpdate) throw new Error("Unexpected standalone install");
      return opts.installStandaloneUpdate(offerId);
    },
    cancelWindowsSetupDownload: () => {
      calls.windowsCancels += 1;
    },
    invalidateWindowsSetupOffer: () => {
      calls.windowsInvalidations += 1;
    },
    prepareWindowsSetupHandoff: async (offerId) => {
      calls.windowsHandoffs.push(offerId);
      if (opts.prepareWindowsSetupHandoff) {
        return opts.prepareWindowsSetupHandoff(offerId);
      }
      return { stagedPath: "/tmp/setup.exe", targetVersion: "26.13.0" };
    },
    clearAppUpdateFailureLog: () => {
      calls.clearFailureLog += 1;
    },
    setPreference: (key, value) => {
      calls.setPreferences.push({ key, value });
      return opts.setPreference?.(key, value);
    },
  };

  const updater: NshUpdaterAdapter = {
    shellInfo: () => opts.shell ?? { version: currentEnv.runningVersion, build: currentEnv.runningBuild, nshVersion: "0.7.0", packages: false },
    runningPackage: () => opts.runningPackage ?? null,
    checkForUpdate: async (checkOpts) => {
      calls.nshChecks.push(checkOpts);
      if (opts.nshCheckForUpdate) return opts.nshCheckForUpdate(checkOpts);
      return { version: "26.13.0", url: archiveUrl, canInstall: true, shell: false };
    },
    downloadUpdate: async (onProgress, dlOpts) => {
      calls.nshDownloads += 1;
      if (opts.nshDownloadUpdate) {
        return opts.nshDownloadUpdate(onProgress, dlOpts);
      }
      onProgress?.({ received: 512, total: 1024 });
      onProgress?.({ received: 1024, total: 1024 });
    },
    installAndRestart: async () => {
      calls.nshInstalls += 1;
      if (opts.nshInstallAndRestart) {
        return opts.nshInstallAndRestart();
      }
    },
    checkForPackage: async (pkgOpts) => {
      calls.nshPackageChecks.push(pkgOpts);
      if (opts.nshCheckForPackage) return opts.nshCheckForPackage(pkgOpts);
      return null;
    },
    downloadPackage: async (onProgress) => {
      calls.nshPackageDownloads += 1;
      if (opts.nshDownloadPackage) return opts.nshDownloadPackage(onProgress);
      onProgress?.({ received: 512, total: 1024 });
      onProgress?.({ received: 1024, total: 1024 });
    },
    restartToPackage: async () => {
      calls.nshPackageRestarts += 1;
      if (opts.nshRestartToPackage) return opts.nshRestartToPackage();
    },
    installedExtensions: () => opts.nshInstalledExtensions?.() ?? [],
    checkForExtension: async (id, extOpts) => {
      calls.nshExtensionChecks.push({ id, options: extOpts });
      if (opts.nshCheckForExtension) return opts.nshCheckForExtension(id, extOpts);
      return null;
    },
    downloadExtension: async (available, onProgress) => {
      calls.nshExtensionDownloads.push(available);
      if (opts.nshDownloadExtension) return opts.nshDownloadExtension(available, onProgress);
    },
  };

  const controller = createAppUpdateController({
    session,
    updater,
    desktopSelfUpdateSupported: opts.desktopSelfUpdateSupported ?? true,
    platformOs: opts.platformOs ?? (currentEnv.distribution === "windows-installed" ? "windows" : "linux"),
    locale: () => localeSig(),
    channel: () => channelSig(),
    autoCheckUpdates: () => autoCheckSig(),
    lastUpdateCheckAt: () => lastCheckSig(),
    setChannel: async (ch) => {
      await opts.saveChannel?.(ch);
      calls.persistedChannels.push(ch);
      channelSig.set(ch);
    },
    dismissedUpdateVersions: () => opts.dismissals ?? {},
    setDismissedUpdateVersions: (versions) => {
      if (opts.dismissals) Object.assign(opts.dismissals, versions);
    },
    setAutoCheckUpdates: async (enabled) => {
      calls.persistedAutoCheck.push(enabled);
      autoCheckSig.set(enabled);
    },
    setLastUpdateCheckAt: async (ts) => {
      calls.persistedLastCheckAt.push(ts);
      lastCheckSig.set(ts);
    },
    candidateOfficialExtensionIds: opts.candidateOfficialExtensionIds,
    isExtensionUpdateEligible: opts.isExtensionUpdateEligible,
    restartForCommittedUpdate: () => { calls.restarts += 1; },
    quitForCommittedUpdate: async () => {
      calls.committedQuits += 1;
      if (opts.quitForCommittedUpdate) {
        await opts.quitForCommittedUpdate();
      }
    },
    openDownloadUrl: async (url) => {
      calls.openedUrls.push(url);
      if (opts.openDownloadUrl) {
        return opts.openDownloadUrl(url);
      }
      return { opened: true };
    },
    now: () => nowValue,
    scheduleBackground: (fn) => {
      pendingBackgroundFn = fn;
      backgroundCancelled = false;
      return () => {
        backgroundCancelled = true;
        pendingBackgroundFn = null;
      };
    },
  });

  return {
    controller,
    calls,
    setEnv: (next: Partial<AppUpdateEnvironment>) => {
      currentEnv = makeEnv(next);
    },
    setExternalChannel: (ch: UpdateChannel) => {
      channelSig.set(ch);
    },
    setBlockers: (next: Partial<AppUpdateActivityBlockers>) => {
      currentBlockers = makeBlockers(next);
    },
    setNow: (ms: number) => {
      nowValue = ms;
    },
    setLocale: (loc: string) => {
      localeSig.set(loc);
    },
    flushBackgroundTimer: async () => {
      const fn = pendingBackgroundFn;
      pendingBackgroundFn = null;
      if (fn && !backgroundCancelled) {
        fn();
        await new Promise((resolve) => setTimeout(resolve, 10));
      }
    },
    wasBackgroundCancelled: () => backgroundCancelled,
  };
}

test("platformCapabilities enables desktopSelfUpdate only on Windows, Linux, and macOS", () => {
  for (const os of ["windows", "linux", "macos"] as const) {
    const caps = getPlatformCapabilities(os, "desktop");
    expect(caps.desktopSelfUpdate).toBe(true);
    expect(isDesktopSelfUpdateSupported(caps)).toBe(true);
  }
  expect(getPlatformCapabilities("android", "phone").desktopSelfUpdate).toBe(false);
  expect(getPlatformCapabilities("ios", "pad").desktopSelfUpdate).toBe(false);
  expect(getPlatformCapabilities("web", "desktop").desktopSelfUpdate).toBe(false);
  expect(formatByteCount(512)).toBe("512 B");
  expect(formatByteCount(2048)).toBe("2.0 KiB");
  expect(formatByteCount(3 * 1024 * 1024)).toBe("3.0 MiB");
});

test("development, unconfigured, and invalid configurations send no requests", async () => {
  const cases: Partial<AppUpdateEnvironment>[] = [
    { distribution: "development" },
    { distribution: "mobile", updaterConfigured: false },
    { updaterConfigured: false },
    { availableChannels: [] },
  ];
  for (const env of cases) {
    const h = createHarness({ env, initialAutoCheck: true });
    expect(h.controller.isAvailable()).toBe(false);
    expect(h.controller.maybeStartBackgroundCheck()).toBe(false);
    expect(await h.controller.checkForUpdates()).toBeNull();
    expect(h.controller.phase()).toBe("unavailable");
    expect(h.calls.checks).toHaveLength(0);
    expect(h.calls.nshChecks).toHaveLength(0);
    h.controller.dispose();
  }
});

test("Android checks once at startup and opens the release page, never the APK", async () => {
  const page = `${RELEASES_URL}/tag/v26.13.0`;
  const h = createHarness({
    env: { distribution: "mobile" },
    asyncEnv: true,
    platformOs: "android",
    desktopSelfUpdateSupported: false,
    initialAutoCheck: true,
    initialLocale: "zh-Hans",
    checkAppUpdate: async (channel) => ({
      status: "newer", channel, version: "26.13.0", build: 43, notes: "Changes",
      assetUrl: "https://updates.dangovr.dev/universal.apk", releasePage: page,
    }),
  });
  expect(h.controller.maybeStartBackgroundCheck()).toBe(true);
  await h.flushBackgroundTimer();
  expect(h.calls.checks).toEqual([{ channel: "stable", locale: "zh-Hans" }]);
  expect(h.controller.promptOpen()).toBe(true);
  expect(h.controller.offer()?.route).toBe("manual");
  expect(h.controller.offer()?.build).toBe(43);
  expect(await h.controller.downloadUpdate()).toBe(false);
  expect(await h.controller.openDownloadPage()).toBe(true);
  expect(h.calls.openedUrls).toEqual([page]);
  expect(h.calls.nshChecks).toHaveLength(0);
  expect(h.calls.windowsDownloads).toHaveLength(0);
  expect(h.calls.setPreferences).toHaveLength(0);
  h.controller.dispose();
});

test("async environment probing avoids synchronous startup filesystem I/O and gates checks cleanly", async () => {
  const envDef = deferred<AppUpdateEnvironment>();
  const h = createHarness({
    initialAutoCheck: false,
    appUpdateEnvironmentAsync: () => envDef.promise,
  });

  // Zero synchronous environment probing on mount even with autoCheckUpdates disabled!
  expect(h.calls.syncEnvCalls).toBe(0);
  expect(h.controller.environmentLoaded()).toBe(false);
  expect(h.controller.isAvailable()).toBe(false);
  expect(h.controller.phase()).toBe("idle");

  // Manual check before async probe completes awaits the async probe first.
  const pendingCheck = h.controller.checkForUpdates();
  expect(h.calls.asyncEnvCalls).toBe(1);
  expect(h.calls.syncEnvCalls).toBe(0);

  envDef.resolve(makeEnv({ failureLog: "async log entry" }));
  await pendingCheck;

  expect(h.controller.environmentLoaded()).toBe(true);
  expect(h.controller.isAvailable()).toBe(true);
  expect(h.controller.failureLog()).toBe("async log entry");
  expect(h.controller.phase()).toBe("up-to-date");
  expect(h.calls.checks).toHaveLength(1);
  h.controller.dispose();
});

test("offline and signature failures surface on manual check, stay quiet on background check, and persist background attempt timestamp", async () => {
  let failWith = "network unreachable: offline";
  const baseNow = 1_800_000_000_000;
  const h = createHarness({
    nowMs: baseNow,
    initialAutoCheck: true,
    checkAppUpdate: async () => {
      throw new Error(failWith);
    },
  });

  // Quiet background check persists timestamp at attempt start to prevent retry spam within the
  // 15-minute cooldown, while keeping failure presentation quiet and NEVER reporting up-to-date.
  expect(await h.controller.checkForUpdates({ background: true })).toBeNull();
  expect(h.controller.phase()).toBe("idle");
  expect(h.controller.error()).toBeNull();
  expect(h.calls.persistedLastCheckAt).toEqual([baseNow]);

  // A subsequent launch 5 minutes later is throttled by the persisted attempt timestamp.
  h.setNow(baseNow + 5 * 60_000);
  expect(h.controller.maybeStartBackgroundCheck()).toBe(false);

  // Manual check reports offline error explicitly.
  expect(await h.controller.checkForUpdates()).toBeNull();
  expect(h.controller.phase()).toBe("failed");
  expect(h.controller.error()).toContain("offline");
  expect(h.controller.availableUpdateVersion()).toBeNull();

  // Bad / missing signature error propagates explicitly.
  failWith = "update manifest signature verification failed: invalid Ed25519 signature";
  await h.controller.retry();
  expect(h.controller.phase()).toBe("failed");
  expect(h.controller.error()).toContain("signature verification failed");
  expect(h.controller.offer()).toBeNull();
  h.controller.dispose();
});

test("clicking manual Check during an in-flight background check promotes it and surfaces errors visibly", async () => {
  const checkDef = deferred<unknown>();
  const h = createHarness({
    initialAutoCheck: true,
    checkAppUpdate: () => checkDef.promise,
  });

  const bgPromise = h.controller.checkForUpdates({ background: true });
  expect(h.controller.phase()).toBe("idle");
  expect(h.calls.checks).toHaveLength(1);

  // User clicks Check for updates while background check is still in flight -> promotes shared promise!
  const manualPromise = h.controller.checkForUpdates();
  expect(h.controller.phase()).toBe("checking");
  expect(h.calls.checks).toHaveLength(1);

  checkDef.reject(new Error("TLS handshake timeout"));
  await Promise.all([bgPromise, manualPromise]);

  expect(h.controller.phase()).toBe("failed");
  expect(h.controller.error()).toContain("TLS handshake timeout");
  h.controller.dispose();
});

test("current and newer without a matching package remain distinct", async () => {
  const upToDate = createHarness();
  expect(await upToDate.controller.checkForUpdates()).toBeNull();
  expect(upToDate.controller.phase()).toBe("up-to-date");
  expect(upToDate.controller.checkedChannel()).toBe("stable");
  expect(upToDate.controller.availableUpdateVersion()).toBeNull();
  expect(upToDate.calls.persistedLastCheckAt).toEqual([1_800_000_000_000]);

  const noPlatform = createHarness({
    env: { distribution: "mobile" },
    platformOs: "ios",
    desktopSelfUpdateSupported: false,
    checkAppUpdate: async (channel) => ({ status: "newer", channel, version: "27.0.0", notes: "Changes" }),
  });
  await noPlatform.controller.checkForUpdates({ background: true });
  expect(noPlatform.controller.phase()).toBe("no-platform-asset");
  expect(noPlatform.controller.availableUpdateVersion()).toBe("27.0.0");
  expect(noPlatform.controller.promptOpen()).toBe(true);
  expect(noPlatform.controller.offer()?.notes).toBe("Changes");
  expect(await noPlatform.controller.downloadUpdate()).toBe(false);
  expect(await noPlatform.controller.openDownloadPage()).toBe(true);
  expect(noPlatform.calls.openedUrls).toEqual([RELEASES_URL]);
  expect(noPlatform.calls.nshChecks).toHaveLength(0);
  noPlatform.controller.dispose();
  upToDate.controller.dispose();
});

test("Windows installed route supports check, progress, cancel, retry, blockers, tracker confirmation, and irreversible committed handoff", async () => {
  let downloadAttempt = 0;
  let cancelDownloadDeferred: Deferred<unknown> | null = null;
  let handoffShouldFail = false;

  const h = createHarness({
    env: {
      distribution: "windows-installed",
      canInstallWindowsSetup: true,
      canInstallStandalone: false,
      failureLog: "2026-12-20 helper exit 1603",
    },
    checkAppUpdate: async (channel) => setupResult({
      offerId: 7,
      channel,
      version: "26.13.0",
      notes: "Bug fixes and tracking improvements.",
      size: 4_000_000,
      sha256: "b".repeat(64),
      alreadyStaged: false,
    }),
    downloadWindowsSetupUpdate: async (offerId, onProgress) => {
      downloadAttempt += 1;
      onProgress({ received: 1_000_000, total: 4_000_000 });
      if (downloadAttempt === 1) {
        cancelDownloadDeferred = deferred();
        return cancelDownloadDeferred.promise;
      }
      if (downloadAttempt === 2) {
        throw new Error("connection reset by peer");
      }
      onProgress({ received: 4_000_000, total: 4_000_000 });
      return { offerId, version: "26.13.0", stagedPath: "C:\\staging\\setup.exe", size: 4_000_000, sha256: "b".repeat(64) };
    },
    prepareWindowsSetupHandoff: async (offerId) => {
      if (handoffShouldFail) {
        throw new Error("helper staging failed");
      }
      return { stagedPath: `C:\\staging\\setup-${offerId}.exe`, targetVersion: "26.13.0" };
    },
    // Even if shutdown fails after handoff commit, controller must never revert to Retry!
    quitForCommittedUpdate: async () => {
      throw new Error("shutdown timed out after quit");
    },
  });

  // Previous failure log is surfaced and can be dismissed.
  expect(h.controller.failureLog()).toBe("2026-12-20 helper exit 1603");
  h.controller.dismissFailureLog();
  expect(h.controller.failureLog()).toBeNull();
  expect(h.calls.clearFailureLog).toBe(1);

  // Check finds offer.
  const offer = await h.controller.checkForUpdates();
  expect(offer?.version).toBe("26.13.0");
  expect(offer?.route).toBe("windows-setup");
  expect(h.controller.phase()).toBe("available");
  expect(h.controller.availableUpdateVersion()).toBe("26.13.0");
  expect(h.calls.nshChecks).toHaveLength(0);

  // Start download -> observe progress -> cancel cleanly returns to available.
  const firstDl = h.controller.downloadUpdate();
  expect(h.controller.phase()).toBe("downloading");
  expect(h.controller.progress()).toEqual({ received: 1_000_000, total: 4_000_000, percent: 25 });
  h.controller.cancelDownload();
  expect(h.calls.windowsCancels).toBe(1);
  cancelDownloadDeferred!.reject(new Error("download cancelled"));
  expect(await firstDl).toBe(false);
  expect(h.controller.phase()).toBe("available");
  expect(h.controller.error()).toBeNull();

  // Second download fails -> retry succeeds to ready-to-install.
  expect(await h.controller.downloadUpdate()).toBe(false);
  expect(h.controller.phase()).toBe("failed");
  expect(h.controller.error()).toContain("connection reset");

  await h.controller.retry();
  expect(h.controller.phase()).toBe("ready-to-install");
  expect(h.controller.progress()?.percent).toBe(100);

  // Active recording blockers prevent restart; running SteamVR is deferred on Windows Setup.
  h.setBlockers({ bvhRecording: true, steamvrRunning: true, connectedTrackers: 2 });
  expect(await h.controller.requestInstallAndRestart()).toBe(false);
  expect(h.controller.blockers()).toEqual(["bvh"]);
  expect(h.controller.steamvrRunning()).toBe(true);
  expect(h.controller.canDeferSteamVrDriver()).toBe(true);
  expect(h.controller.phase()).toBe("ready-to-install");
  expect(h.calls.windowsHandoffs).toHaveLength(0);
  expect(h.calls.committedQuits).toBe(0);

  // Clearing recording blockers while SteamVR is still running prompts tracker confirmation only.
  h.setBlockers({ steamvrRunning: true, connectedTrackers: 3 });
  expect(await h.controller.requestInstallAndRestart()).toBe(false);
  expect(h.controller.blockers()).toEqual([]);
  expect(h.controller.steamvrRunning()).toBe(true);
  expect(h.controller.confirmTrackersCount()).toBe(3);
  expect(h.calls.windowsHandoffs).toHaveLength(0);

  // Pre-commit handoff error keeps app usable and does not quit.
  handoffShouldFail = true;
  expect(await h.controller.confirmInstallAndRestart()).toBe(false);
  expect(h.controller.phase()).toBe("failed");
  expect(h.controller.error()).toContain("helper staging failed");
  expect(h.calls.committedQuits).toBe(0);

  // Retrying after pre-commit handoff failure succeeds -> commits irreversibly!
  handoffShouldFail = false;
  await h.controller.retry();
  expect(h.controller.confirmTrackersCount()).toBe(3);
  expect(await h.controller.confirmInstallAndRestart()).toBe(true);
  expect(h.calls.windowsHandoffs).toEqual([7, 7]);
  expect(h.calls.committedQuits).toBe(1);
  // Once committed, stays in installing and never arms Retry or runs another handoff!
  expect(h.controller.phase()).toBe("installing");
  expect(h.controller.error()).toBeNull();
  await h.controller.retry();
  expect(await h.controller.requestInstallAndRestart({ confirmedConnectedTrackers: true })).toBe(false);
  expect(h.calls.windowsHandoffs).toEqual([7, 7]);
  h.controller.dispose();
});

test("Windows installed check transitions directly to ready-to-install when alreadyStaged is true", async () => {
  const h = createHarness({
    checkAppUpdate: async () => setupResult({
      offerId: 11,
      channel: "stable",
      version: "26.13.1",
      notes: null,
      size: 2_000_000,
      sha256: "c".repeat(64),
      alreadyStaged: true,
    }),
  });
  await h.controller.checkForUpdates();
  expect(h.controller.phase()).toBe("ready-to-install");
  expect(h.controller.progress()).toEqual({ received: 2_000_000, total: 2_000_000, percent: 100 });
  h.controller.dispose();
});

test("standalone route omits channel for stable, passes beta, keeps server live if installAndRestart fails, and re-checks ownership before install", async () => {
  let receivedSignal: AbortSignal | null | undefined;
  const started = deferred<void>();
  let cancelDlDeferred: Deferred<void> | null = null;
  let attempt = 0;
  let installShouldFail = true;

  const h = createHarness({
    asyncEnv: true,
    env: {
      distribution: "standalone",
      canInstallWindowsSetup: false,
      canInstallStandalone: true,
    },
    checkAppUpdate: async (channel) => ({
      status: "newer", channel, version: channel === "beta" ? "26.14.0-beta.1" : "26.13.0",
      notes: "Standalone release", assetUrl: archiveUrl,
    }),
    nshCheckForUpdate: async (opts) => ({
      version: opts?.channel === "beta" ? "26.14.0-beta.1" : "26.13.0",
      notes: "Standalone release",
      url: "https://updates.dangovr.dev/download",
      canInstall: true,
      shell: false,
    }),
    nshDownloadUpdate: async (onProgress, dlOpts) => {
      attempt += 1;
      receivedSignal = dlOpts?.signal;
      onProgress?.({ received: 256, total: null });
      started.resolve();
      if (attempt === 1) {
        cancelDlDeferred = deferred<void>();
        dlOpts?.signal?.addEventListener("abort", () => {
          const err = new Error("Aborted");
          err.name = "AbortError";
          cancelDlDeferred?.reject(err);
        });
        return cancelDlDeferred.promise;
      }
      onProgress?.({ received: 1024, total: 1024 });
    },
    nshInstallAndRestart: async () => {
      if (installShouldFail) {
        throw new Error("corrupt archive or locked file");
      }
    },
  });

  await h.controller.ready();

  await h.controller.checkForUpdates();
  expect(h.calls.nshChecks).toHaveLength(0);
  expect(h.controller.offer()?.route).toBe("standalone");
  const dl1 = h.controller.downloadUpdate();
  await started.promise;
  expect(h.calls.nshChecks[0]).toEqual({ locale: "en" });
  expect(h.controller.progress()).toEqual({ received: 256, total: null, percent: null });
  h.controller.cancelDownload();
  expect(receivedSignal?.aborted).toBe(true);
  expect(await dl1).toBe(false);
  expect(h.controller.phase()).toBe("available");

  await h.controller.selectChannel("beta");
  expect(h.calls.checks.map((check) => check.channel)).toEqual(["stable", "beta"]);
  expect(h.calls.nshChecks).toHaveLength(1);
  expect(h.controller.offer()?.version).toBe("26.14.0-beta.1");
  expect(await h.controller.downloadUpdate()).toBe(true);
  expect(h.calls.nshChecks[1]).toEqual({ channel: "beta", locale: "en" });
  expect(h.controller.phase()).toBe("ready-to-install");
  expect(await h.controller.requestInstallAndRestart()).toBe(false);
  expect(h.calls.nshInstalls).toBe(1);
  expect(h.calls.committedQuits).toBe(0);
  expect(h.controller.phase()).toBe("failed");
  expect(h.controller.error()).toContain("corrupt archive");

  // Retry succeeds when installAndRestart succeeds (still letting Application.on("quit") handle shutdown).
  installShouldFail = false;
  await h.controller.retry();
  expect(h.calls.nshInstalls).toBe(2);
  expect(h.calls.committedQuits).toBe(0);
  h.controller.dispose();
});

test("standalone requires NSH to confirm the selected version, URL and install permission", async () => {
  const matching = { version: "26.13.0", url: archiveUrl, canInstall: true, shell: false };
  for (const candidate of [
    null,
    { ...matching, version: "26.14.0" },
    { ...matching, url: `${archiveUrl}/other` },
    { ...matching, canInstall: false },
  ]) {
    let first = true;
    const h = createHarness({
      env: portable,
      checkAppUpdate: async (channel) => {
        const assetUrl = first ? archiveUrl : candidate?.url;
        const version = first ? matching.version : candidate?.version ?? matching.version;
        first = false;
        return { status: "newer", channel, version, assetUrl, notes: null };
      },
      nshCheckForUpdate: async () => candidate,
    });
    await h.controller.checkForUpdates();
    expect(await h.controller.downloadUpdate()).toBe(false);
    expect(h.calls.nshDownloads).toBe(0);
    expect(h.controller.phase()).toBe(candidate ? "available" : "no-platform-asset");
    expect(h.controller.offer()?.url).toBe(candidate?.url ?? null);
    expect(h.controller.offer()?.version).toBe(candidate?.version ?? "26.13.0");
    expect(h.controller.offer()?.canAutoInstall).toBe(candidate?.canInstall ?? false);
    expect(await h.controller.requestInstallAndRestart()).toBe(false);
    h.controller.dispose();
  }
});

test("cancel while NSH is checking cannot start an archive transfer", async () => {
  const probe = deferred<AppUpdate | null>();
  const h = createHarness({ env: portable, nshCheckForUpdate: () => probe.promise });
  await h.controller.checkForUpdates();
  const download = h.controller.downloadUpdate();
  h.controller.cancelDownload();
  probe.resolve({ version: "26.13.0", url: archiveUrl, canInstall: true, shell: false });
  expect(await download).toBe(false);
  expect(h.calls.nshDownloads).toBe(0);
  expect(h.controller.phase()).toBe("available");
  h.controller.dispose();
});

test("standalone pre-install ownership recheck downgrades to manual guidance if portable folder becomes mixed", async () => {
  const h = createHarness({
    asyncEnv: true,
    env: {
      distribution: "standalone",
      canInstallWindowsSetup: false,
      canInstallStandalone: true,
    },
  });

  await h.controller.ready();
  await h.controller.checkForUpdates();
  expect(await h.controller.downloadUpdate()).toBe(true);
  expect(h.controller.phase()).toBe("ready-to-install");

  // User drops a file into the portable folder before clicking Update and restart.
  h.setEnv({
    distribution: "standalone-mixed",
    canInstallWindowsSetup: false,
    canInstallStandalone: false,
    extraUserEntries: ["my-calibration-notes.txt"],
  });

  expect(await h.controller.requestInstallAndRestart()).toBe(false);
  expect(h.calls.nshInstalls).toBe(0);
  expect(h.calls.committedQuits).toBe(0);
  expect(h.controller.environment().distribution).toBe("standalone-mixed");
  expect(h.controller.environment().extraUserEntries).toEqual(["my-calibration-notes.txt"]);
  expect(h.controller.offer()?.route).toBe("manual");
  expect(h.controller.offer()?.canAutoInstall).toBe(false);
  expect(h.controller.phase()).toBe("available");
  h.controller.dispose();
});

test("mixed, readonly, managed, and unknown layouts enforce manual-only and surface openUrl failures inline", async () => {
  let openMode: "ok" | "false" | "throw" = "ok";
  const cases: Array<Partial<AppUpdateEnvironment>> = [
    { distribution: "standalone-mixed", extraUserEntries: ["notes.txt"], canInstallStandalone: false, canInstallWindowsSetup: false },
    { distribution: "standalone-readonly", canInstallStandalone: false, canInstallWindowsSetup: false },
    { distribution: "managed", managedFormat: "flatpak", canInstallStandalone: false, canInstallWindowsSetup: false },
    { distribution: "unknown", canInstallStandalone: false, canInstallWindowsSetup: false },
  ];

  for (const envCase of cases) {
    openMode = "ok";
    const assetUrl = envCase.distribution === "managed" ? null : "https://updates.dangovr.dev/releases/26.15.0";
    const h = createHarness({
      env: envCase,
      checkAppUpdate: async (channel) => ({
        status: "newer", channel, version: "26.15.0", notes: "Manual release",
        assetUrl,
        releasePage: `${RELEASES_URL}/tag/v26.15.0`,
      }),
      openDownloadUrl: async () => {
        if (openMode === "false") return { opened: false };
        if (openMode === "throw") throw new Error("ERR_ACCESS_DENIED");
        return { opened: true };
      },
    });

    const offer = await h.controller.checkForUpdates();
    expect(offer?.route).toBe("manual");
    expect(offer?.canAutoInstall).toBe(false);
    expect(h.controller.phase()).toBe("available");

    expect(await h.controller.downloadUpdate()).toBe(false);
    expect(await h.controller.requestInstallAndRestart()).toBe(false);
    expect(h.calls.nshDownloads).toBe(0);
    expect(h.calls.nshInstalls).toBe(0);
    expect(h.calls.windowsDownloads).toHaveLength(0);

    // { opened: false } reports inline error while preserving offer & available phase!
    openMode = "false";
    expect(await h.controller.openDownloadPage()).toBe(false);
    expect(h.controller.phase()).toBe("available");
    expect(h.controller.offer()?.url).toBe(assetUrl);
    expect(h.controller.error()).toContain(`${RELEASES_URL}/tag/v26.15.0`);
    expect(h.calls.nshChecks).toHaveLength(0);

    // Rejected openUrl reports inline error while preserving offer!
    openMode = "throw";
    expect(await h.controller.openDownloadPage()).toBe(false);
    expect(h.controller.phase()).toBe("available");
    expect(h.controller.error()).toContain("ERR_ACCESS_DENIED");

    // Subsequent successful open clears the inline error.
    openMode = "ok";
    expect(await h.controller.openDownloadPage()).toBe(true);
    expect(h.controller.error()).toBeNull();
    h.controller.dispose();
  }
});

test("ordinary main upgrades recheck and install through NSH using the signed version", async () => {
  const version = "27.1.0-main.46";
  const h = createHarness({
    initialChannel: "nightly",
    env: { ...portable, runningVersion: "27.1.0-main.45", availableChannels: ["nightly"] },
    checkAppUpdate: async (channel) => ({
      status: "newer", channel, version, commitSha: "a".repeat(40), build: 46, assetUrl: archiveUrl,
      releasePage: mainPage(version),
    }),
    nshCheckForUpdate: async () => ({ version, url: archiveUrl, canInstall: true, shell: false }),
  });
  await h.controller.checkForUpdates();
  expect(h.controller.availableUpdateVersion()).toBe("main#aaaaaaaa");
  expect(h.controller.offer()?.isSwitch).toBe(false);
  expect(await h.controller.downloadUpdate()).toBe(true);
  expect(h.calls.nshChecks).toEqual([{ channel: "nightly", locale: "en" }]);
  expect(await h.controller.requestInstallAndRestart()).toBe(true);
  expect(h.calls.nshInstalls).toBe(1);
  expect(h.calls.setPreferences).toEqual([{ key: "pendingAppUpdate", value: { version, channel: "nightly" } }]);
  h.controller.dispose();
});

test("portable switches in either direction use the confirmed full package", async () => {
  for (const [runningVersion, version, channel] of [
    ["27.1.0-main.45", "26.12.0-beta.9", "beta"],
    ["26.12.0-beta.9", "27.1.0-main.46", "nightly"],
  ] as const) {
    const standalone = {
      offerId: 71, channel, version, size: 1000, sha256: "c".repeat(64), alreadyStaged: false,
    };
    const h = createHarness({
      initialChannel: channel,
      env: { ...portable, runningVersion, availableChannels: ["beta", "nightly"] },
      checkAppUpdate: async () => ({
        status: "switch", channel, version, assetUrl: archiveUrl, standalone,
        releasePage: channel === "nightly" ? mainPage(version) : `${RELEASES_URL}/tag/v${version}`,
      }),
      downloadStandaloneUpdate: async (offerId, onProgress) => {
        onProgress({ received: 400 });
        return { ...standalone, offerId, stagedPath: "/tmp/archive" };
      },
      installStandaloneUpdate: async () => ({ targetVersion: version, stagedPath: "/tmp/archive" }),
    });
    await h.controller.checkForUpdates({ background: true });
    expect(h.controller.promptOpen()).toBe(true);
    expect(h.controller.offer()?.isSwitch).toBe(true);
    expect(h.calls.standaloneDownloads).toEqual([]);
    expect(await h.controller.requestInstallAndRestart()).toBe(false);
    expect(await h.controller.downloadUpdate()).toBe(true);
    expect(h.calls.standaloneDownloads).toEqual([71]);
    expect(h.controller.phase()).toBe("ready-to-install");
    expect(h.calls.standaloneInstalls).toEqual([]);
    h.setBlockers({ connectedTrackers: 2 });
    expect(await h.controller.requestInstallAndRestart()).toBe(false);
    expect(h.calls.restarts).toBe(0);
    expect(await h.controller.confirmInstallAndRestart()).toBe(true);
    expect(h.calls.standaloneInstalls).toEqual([71]);
    expect(h.calls.restarts).toBe(1);
    expect(h.calls.setPreferences).toEqual([]);
    expect(h.calls.nshChecks).toEqual([]);
    expect(h.calls.nshInstalls).toBe(0);
    h.controller.dispose();
  }
});

test("a switch with no verified portable offer cannot fall back to the ordinary updater", async () => {
  const h = createHarness({
    env: portable,
    checkAppUpdate: async (channel) => ({
      status: "switch", channel, version: "26.11.0", assetUrl: archiveUrl,
    }),
  });
  await h.controller.checkForUpdates();
  expect(h.controller.offer()?.isSwitch).toBe(true);
  expect(h.controller.offer()?.route).toBe("manual");
  expect(await h.controller.downloadUpdate()).toBe(false);
  expect(h.calls.nshChecks).toEqual([]);
  h.controller.dispose();
});

test("a download for another native offer never becomes installable", async () => {
  const h = createHarness({
    checkAppUpdate: async (channel) => setupResult({
      offerId: 72, channel, version: "27.1.0", notes: null,
      size: 1000, sha256: "a".repeat(64), alreadyStaged: false,
    }),
    downloadWindowsSetupUpdate: async () => ({ offerId: 71, version: "27.1.0", size: 1000 }),
  });
  await h.controller.checkForUpdates();
  expect(await h.controller.downloadUpdate()).toBe(false);
  expect(h.controller.phase()).toBe("failed");
  expect(await h.controller.requestInstallAndRestart()).toBe(false);
  expect(h.calls.windowsHandoffs).toEqual([]);
  h.controller.dispose();
});

test("a staged Windows switch waits for explicit installation even when the target is older", async () => {
  const h = createHarness({
    env: { runningVersion: "27.1.0-main.44" },
    checkAppUpdate: async (channel) => ({
      ...setupResult({
        offerId: 93, channel, version: "26.12.0", size: 100, sha256: "a".repeat(64),
        notes: null, alreadyStaged: true,
      }),
      status: "switch",
    }),
  });
  await h.controller.checkForUpdates({ background: true });
  expect(h.controller.phase()).toBe("ready-to-install");
  expect(h.controller.offer()?.isSwitch).toBe(true);
  expect(h.calls.windowsHandoffs).toEqual([]);
  expect(await h.controller.requestInstallAndRestart()).toBe(true);
  expect(h.calls.windowsHandoffs).toEqual([93]);
  expect(h.calls.committedQuits).toBe(1);
  h.controller.dispose();
});

test("cancelled portable progress cannot overwrite a retry, and failed replacement does not restart", async () => {
  const standalone = {
    offerId: 19, channel: "stable", version: "26.12.0", size: 100, sha256: "a".repeat(64),
  };
  const attempts = [deferred<unknown>(), deferred<unknown>()];
  const reporters: ((progress: unknown) => void)[] = [];
  const h = createHarness({
    env: { ...portable, runningVersion: "27.1.0-main.42" },
    checkAppUpdate: async () => ({ ...standalone, status: "switch", assetUrl: archiveUrl, standalone }),
    downloadStandaloneUpdate: async (_id, progress) => {
      reporters.push(progress);
      return attempts[reporters.length - 1].promise;
    },
    installStandaloneUpdate: async () => { throw new Error("replacement failed"); },
  });
  await h.controller.checkForUpdates();
  const initial = h.controller.downloadUpdate();
  h.controller.cancelDownload();
  expect(h.calls.windowsCancels).toBe(1);
  attempts[0].reject(new Error("download cancelled"));
  expect(await initial).toBe(false);
  const retry = h.controller.downloadUpdate();
  reporters[1]({ received: 30 });
  reporters[0]({ received: 90 });
  expect(h.controller.progress()?.percent).toBe(30);
  attempts[1].resolve({ ...standalone, stagedPath: "/tmp/archive" });
  expect(await retry).toBe(true);
  expect(await h.controller.requestInstallAndRestart()).toBe(false);
  expect(h.controller.error()).toContain("replacement failed");
  expect(h.calls.restarts).toBe(0);
  h.controller.dispose();
});

test("switching checks the new subscription once even in cooldown, without changing the installed version", async () => {
  for (const status of ["older", "unpublished", "current"] as const) {
    const runningVersion = "26.12.1";
    const version = status === "current" ? runningVersion : "26.12.0";
    const h = createHarness({
      initialChannel: "nightly",
      initialLastCheckAt: 1_800_000_000_000,
      env: { ...portable, runningVersion, availableChannels: ["nightly", "beta"] },
      checkAppUpdate: async (channel) => channel === "nightly" || status === "unpublished" ? { status: "unpublished" } : {
        status, channel, version, notes: "Comparison", assetUrl: archiveUrl,
        releasePage: `${RELEASES_URL}/tag/v${version}`,
      },
    });
    await h.controller.checkForUpdates({ background: true });
    expect(h.controller.promptOpen()).toBe(false);
    expect(h.controller.offer()).toBeNull();
    await h.controller.selectChannel("beta");
    await h.controller.selectChannel("beta");
    expect(h.calls.persistedChannels).toEqual(["beta"]);
    expect(h.calls.checks.map((check) => check.channel)).toEqual(["nightly", "beta"]);
    expect(h.controller.phase()).toBe(status === "current" ? "up-to-date" : status);
    expect(h.controller.availableUpdateVersion()).toBeNull();
    if (status === "older") {
      expect(h.controller.offer()?.version).toBe(version);
      expect(h.controller.offer()?.route).toBe("manual");
      expect(await h.controller.openDownloadPage()).toBe(true);
      expect(h.calls.openedUrls).toEqual([`${RELEASES_URL}/tag/v${version}`]);
    } else {
      expect(h.controller.offer()).toBeNull();
      expect(await h.controller.openDownloadPage()).toBe(false);
    }
    expect(await h.controller.downloadUpdate()).toBe(false);
    expect(h.calls.nshChecks).toHaveLength(0);
    expect(h.calls.setPreferences).toHaveLength(0);
    expect(h.controller.channel()).toBe("beta");
    expect(h.controller.environment().runningVersion).toBe(runningVersion);
    h.controller.dispose();
  }
});

test("retry after a failed subscription save persists and checks the requested channel", async () => {
  let writable = false;
  const h = createHarness({
    env: portable,
    saveChannel: async () => {
      if (!writable) throw new Error("preferences read only");
    },
  });
  await h.controller.checkForUpdates();
  expect(await h.controller.downloadUpdate()).toBe(true);
  await h.controller.selectChannel("beta");
  expect(h.controller.phase()).toBe("failed");
  expect(h.controller.error()).toContain("preferences read only");
  expect(h.controller.channel()).toBe("stable");
  expect(h.controller.offer()).toBeNull();
  expect(h.calls.checks.map((check) => check.channel)).toEqual(["stable"]);
  expect(await h.controller.requestInstallAndRestart()).toBe(false);
  expect(h.calls.nshInstalls).toBe(0);
  writable = true;
  await h.controller.retry();
  expect(h.calls.persistedChannels).toEqual(["beta"]);
  expect(h.calls.checks.map((check) => check.channel)).toEqual(["stable", "beta"]);
  expect(h.controller.offer()?.channel).toBe("beta");
  h.controller.dispose();
});

test("selecting the original channel during an asynchronous save checks the final subscription", async () => {
  const save = deferred<void>();
  const h = createHarness({ env: portable, saveChannel: () => save.promise });
  const initial = h.controller.selectChannel("beta");
  await h.controller.selectChannel("stable");
  save.resolve();
  await initial;
  expect(h.controller.channel()).toBe("stable");
  expect(h.calls.checks.map((check) => check.channel)).toEqual(["stable"]);
  expect(h.controller.offer()?.channel).toBe("stable");
  h.controller.dispose();
});

test("a staged archive cannot be installed after switching channels", async () => {
  const h = createHarness({ env: portable });
  await h.controller.checkForUpdates();
  expect(await h.controller.downloadUpdate()).toBe(true);
  await h.controller.selectChannel("beta");
  expect(h.controller.phase()).toBe("available");
  expect(h.controller.offer()?.channel).toBe("beta");
  expect(h.controller.offer()?.alreadyStaged).toBe(false);
  expect(await h.controller.requestInstallAndRestart()).toBe(false);
  expect(h.calls.nshInstalls).toBe(0);
  expect(h.calls.nshDownloads).toBe(1);
  h.controller.dispose();
});

test("channel changes supersede a check immediately but preserve download progress until completion", async () => {
  const checkDeferred = deferred<unknown>();
  const dlDeferred = deferred<unknown>();
  let checkCount = 0;

  const h = createHarness({
    initialChannel: "beta",
    checkAppUpdate: async (channel) => {
      checkCount += 1;
      if (checkCount === 1) return checkDeferred.promise;
      if (channel === "stable") return { status: "unpublished" };
      return setupResult({
        offerId: 22,
        channel: "beta",
        version: "26.14.0-beta.2",
        notes: "Beta build",
        size: 1_000_000,
        sha256: "d".repeat(64),
        alreadyStaged: false,
      });
    },
    downloadWindowsSetupUpdate: async (_offerId, progress) => {
      await Promise.resolve();
      progress({ received: 250_000 });
      return dlDeferred.promise;
    },
  });
  const pendingCheck = h.controller.checkForUpdates();
  expect(h.controller.phase()).toBe("checking");
  await h.controller.selectChannel("stable");
  expect(h.controller.pendingChannel()).toBeNull();
  expect(h.calls.persistedChannels).toEqual(["stable"]);
  expect(h.controller.phase()).toBe("unpublished");

  checkDeferred.resolve(setupResult({
    offerId: 21,
    channel: "beta",
    version: "26.14.0-beta.1",
    notes: "Stale beta",
    size: 1_000_000,
    sha256: "e".repeat(64),
    alreadyStaged: true,
  }));
  expect(await pendingCheck).toBeNull();
  expect(h.controller.pendingChannel()).toBeNull();
  expect(h.controller.channel()).toBe("stable");
  expect(h.controller.offer()).toBeNull();
  expect(h.controller.phase()).toBe("unpublished");
  expect(h.calls.checks.map((check) => check.channel)).toEqual(["beta", "stable"]);
  expect(h.calls.windowsInvalidations).toBe(1);
  expect(await h.controller.requestInstallAndRestart()).toBe(false);

  await h.controller.selectChannel("beta");
  expect(h.controller.offer()?.version).toBe("26.14.0-beta.2");

  const pendingDl = h.controller.downloadUpdate();
  await h.controller.selectChannel("stable");
  expect(h.controller.pendingChannel()).toBe("stable");
  expect(h.controller.progress()?.percent).toBe(25);
  dlDeferred.resolve({ offerId: 22, version: "26.14.0-beta.2", stagedPath: "/tmp/beta.exe", size: 1_000_000, sha256: "d".repeat(64) });
  expect(await pendingDl).toBe(false);
  expect(h.controller.channel()).toBe("stable");
  expect(h.controller.offer()).toBeNull();
  expect(h.controller.phase()).toBe("unpublished");
  expect(h.calls.checks.map((check) => check.channel)).toEqual(["beta", "stable", "beta", "stable"]);
  expect(await h.controller.requestInstallAndRestart()).toBe(false);
  h.controller.dispose();
});

test("returning to a channel ignores a late check even while the replacement check is pending", async () => {
  const first = deferred<unknown>();
  const last = deferred<unknown>();
  const started = deferred<void>();
  let stableChecks = 0;
  const h = createHarness({
    env: portable,
    checkAppUpdate: async (channel) => {
      if (channel === "beta") return { status: "unpublished" };
      if (++stableChecks === 1) return first.promise;
      started.resolve();
      return last.promise;
    },
  });
  const old = h.controller.checkForUpdates({ background: true });
  await h.controller.selectChannel("beta");
  const replacement = h.controller.selectChannel("stable");
  await started.promise;
  first.reject(new Error("stale failure"));
  expect(await old).toBeNull();
  expect(h.controller.phase()).toBe("checking");
  expect(h.controller.error()).toBeNull();
  expect(await h.controller.checkForUpdates()).toBeNull();
  expect(h.calls.checks.map((check) => check.channel)).toEqual(["stable", "beta", "stable"]);
  expect(h.calls.windowsInvalidations).toBe(2);
  last.resolve({ status: "current", channel: "stable", version: "26.12.0" });
  await replacement;
  expect(h.controller.phase()).toBe("up-to-date");
  h.controller.dispose();
});

test("an open dialog keeps the result when a recheck no longer offers a download", async () => {
  for (const status of ["current", "unpublished"]) {
    let first = true;
    const h = createHarness({
      env: portable,
      checkAppUpdate: async (channel) => {
        if (!first) return { status, channel, version: "26.12.0" };
        first = false;
        return { status: "newer", channel, version: "26.13.0", assetUrl: archiveUrl };
      },
      nshCheckForUpdate: async () => null,
    });
    await h.controller.checkForUpdates({ background: true });
    expect(await h.controller.downloadUpdate()).toBe(false);
    expect(h.controller.offer()).toBeNull();
    expect(h.controller.promptOpen()).toBe(true);
    expect(h.controller.phase()).toBe(status === "current" ? "up-to-date" : "unpublished");
    h.controller.dispose();
  }
});

test("external GUI settings reset invalidates beta offers during checking, downloading, and ready-to-install states", async () => {
  const checkDef = deferred<unknown>();
  const dlDef = deferred<unknown>();
  let checkSeq = 0;

  const h = createHarness({
    initialChannel: "beta",
    checkAppUpdate: async (channel) => {
      checkSeq += 1;
      if (checkSeq === 1) return checkDef.promise;
      return setupResult({
        offerId: 40 + checkSeq,
        channel,
        version: `26.14.0-beta.${checkSeq}`,
        notes: "Beta offer",
        size: 1_000_000,
        sha256: "a".repeat(64),
        alreadyStaged: checkSeq === 3,
      });
    },
    downloadWindowsSetupUpdate: () => dlDef.promise,
  });

  // 1. External reset during checking discards stale beta check result and calls invalidateWindowsSetupOffer.
  const c1 = h.controller.checkForUpdates();
  h.setExternalChannel("stable");
  checkDef.resolve(setupResult({
    offerId: 41,
    channel: "beta",
    version: "26.14.0-beta.1",
    notes: "Beta 1",
    size: 1_000_000,
    sha256: "a".repeat(64),
    alreadyStaged: true,
  }));
  expect(await c1).toBeNull();
  expect(h.controller.offer()).toBeNull();
  expect(h.controller.phase()).toBe("idle");
  expect(h.calls.windowsInvalidations).toBeGreaterThanOrEqual(1);

  // 2. External reset during downloading discards downloaded beta artifact and never marks ready-to-install.
  h.setExternalChannel("beta");
  await h.controller.checkForUpdates();
  expect(h.controller.offer()?.channel).toBe("beta");
  const dl = h.controller.downloadUpdate();
  h.setExternalChannel("stable");
  dlDef.resolve({ offerId: 42, version: "26.14.0-beta.2", stagedPath: "/tmp/b2.exe", size: 1_000_000, sha256: "a".repeat(64) });
  expect(await dl).toBe(false);
  expect(h.controller.offer()).toBeNull();
  expect(h.controller.phase()).toBe("idle");
  expect(await h.controller.requestInstallAndRestart()).toBe(false);

  // 3. External reset while ready-to-install invalidates the staged beta offer immediately!
  h.setExternalChannel("beta");
  await h.controller.checkForUpdates();
  expect(h.controller.phase()).toBe("ready-to-install");
  expect(h.controller.offer()?.channel).toBe("beta");
  const prevInv = h.calls.windowsInvalidations;
  h.setExternalChannel("stable");
  await new Promise((resolve) => setTimeout(resolve, 0));
  expect(h.calls.windowsInvalidations).toBeGreaterThan(prevInv);
  expect(h.controller.offer()).toBeNull();
  expect(h.controller.phase()).toBe("idle");
  expect(h.controller.availableUpdateVersion()).toBeNull();
  expect(await h.controller.requestInstallAndRestart()).toBe(false);
  h.controller.dispose();
});

test("re-entrant check, download, and install calls are strictly serialized", async () => {
  const checkDef = deferred<unknown>();
  const dlDef = deferred<unknown>();
  const handoffDef = deferred<unknown>();

  const h = createHarness({
    checkAppUpdate: () => checkDef.promise,
    downloadWindowsSetupUpdate: () => dlDef.promise,
    prepareWindowsSetupHandoff: () => handoffDef.promise,
  });

  const c1 = h.controller.checkForUpdates();
  const c2 = h.controller.checkForUpdates();
  expect(h.calls.checks).toHaveLength(1);
  checkDef.resolve(setupResult({
    offerId: 33,
    channel: "stable",
    version: "26.13.5",
    notes: null,
    size: 500,
    sha256: "f".repeat(64),
    alreadyStaged: false,
  }));
  await Promise.all([c1, c2]);

  const d1 = h.controller.downloadUpdate();
  const d2 = h.controller.downloadUpdate();
  const cDuringDl = h.controller.checkForUpdates();
  expect(h.calls.windowsDownloads).toEqual([33]);
  expect(h.calls.checks).toHaveLength(1);
  dlDef.resolve({ offerId: 33, version: "26.13.5", stagedPath: "/tmp/s.exe", size: 500, sha256: "f".repeat(64) });
  expect(await d1).toBe(true);
  expect(await d2).toBe(false);
  expect(await cDuringDl).toBeNull();

  const i1 = h.controller.requestInstallAndRestart();
  const i2 = h.controller.requestInstallAndRestart();
  expect(h.calls.windowsHandoffs).toEqual([33]);
  handoffDef.resolve({ stagedPath: "/tmp/s.exe", targetVersion: "26.13.5" });
  expect(await i1).toBe(true);
  expect(await i2).toBe(false);
  expect(h.calls.committedQuits).toBe(1);
  h.controller.dispose();
});

test("dismissal survives relaunch per channel without hiding the pill or manual check", async () => {
  const dismissals = { beta: "26.12.0-beta.9" };
  let version = "26.13.0";
  const options: HarnessOptions = {
    env: portable,
    dismissals,
    checkAppUpdate: async (channel) => ({ status: "newer", channel, version, assetUrl: archiveUrl, notes: null }),
  };
  const first = createHarness(options);
  await first.controller.checkForUpdates({ background: true });
  expect(first.controller.promptOpen()).toBe(true);
  first.controller.dismissPrompt();
  expect(dismissals).toEqual({ beta: "26.12.0-beta.9", stable: "26.13.0" });
  first.controller.dispose();

  const restart = createHarness(options);
  await restart.controller.checkForUpdates({ background: true });
  expect(restart.controller.promptOpen()).toBe(false);
  expect(restart.controller.availableUpdateVersion()).toBe("26.13.0");
  restart.controller.openPrompt();
  expect(restart.controller.promptOpen()).toBe(true);
  restart.controller.dismissPrompt();
  expect((await restart.controller.checkForUpdates())?.version).toBe("26.13.0");
  restart.controller.dispose();

  const beta = createHarness({ ...options, initialChannel: "beta" });
  await beta.controller.checkForUpdates({ background: true });
  expect(beta.controller.promptOpen()).toBe(true);
  beta.controller.dispose();

  version = "26.14.0";
  const later = createHarness(options);
  await later.controller.checkForUpdates({ background: true });
  expect(later.controller.promptOpen()).toBe(true);
  later.controller.dispose();
});

test("keeping the installed version in About dismisses the switch across launches without unsubscribing", async () => {
  const dismissals = {};
  const options: HarnessOptions = {
    env: { ...portable, runningVersion: "27.1.0-main.45" },
    dismissals,
    checkAppUpdate: async (channel) => ({
      status: "switch", channel, version: "26.12.0-beta.9", assetUrl: archiveUrl,
    }),
  };
  const first = createHarness(options);
  await first.controller.selectChannel("beta");
  expect(first.controller.promptOpen()).toBe(false);
  first.controller.dismissPrompt();
  expect(first.controller.channel()).toBe("beta");
  expect(dismissals).toEqual({ beta: "26.12.0-beta.9" });
  first.controller.dispose();

  const restart = createHarness({ ...options, initialChannel: "beta" });
  await restart.controller.checkForUpdates({ background: true });
  expect(restart.controller.promptOpen()).toBe(false);
  expect(restart.controller.offer()?.isSwitch).toBe(true);
  restart.controller.dispose();
});

test("dismissing a main preview only mutes that build on the nightly subscription", async () => {
  const dismissed = "27.1.0-main.43";
  const commitSha = "ABCDEF0123456789".repeat(2) + "12345678";
  for (const version of [dismissed, "27.1.0-main.44"]) {
    const h = createHarness({
      env: { ...portable, availableChannels: ["beta", "nightly"] },
      initialChannel: "nightly",
      dismissals: { nightly: dismissed },
      checkAppUpdate: async (channel) => ({
        status: "newer", channel, version, commitSha, assetUrl: archiveUrl, notes: null,
        releasePage: mainPage(version),
      }),
    });
    await h.controller.checkForUpdates({ background: true });
    expect(h.controller.promptOpen()).toBe(version !== dismissed);
    expect(h.controller.availableUpdateVersion()).toBe("main#abcdef01");
    expect(h.controller.offer()?.version).toBe(version);
    h.controller.dispose();
  }
});

test("Main manual updates open only the supplied page, never the archive, APK or GitHub", async () => {
  const version = "27.1.0-main.43";
  const releasePage = `https://mirror.example.org/updates/releases/v${version}/index.html`;
  for (const [platformOs, distribution, assetUrl] of [
    ["android", "mobile", "https://mirror.example.org/app.apk"],
    ["linux", "managed", null],
    ["windows", "standalone-readonly", archiveUrl],
  ] as const) {
    const h = createHarness({
      platformOs,
      env: { distribution, availableChannels: ["nightly"] },
      initialChannel: "nightly",
      checkAppUpdate: async (channel) => ({
        status: "switch", channel, version, releasePage, assetUrl, notes: null,
      }),
    });
    await h.controller.checkForUpdates();
    expect(h.controller.offer()?.route).toBe("manual");
    expect(await h.controller.openDownloadPage()).toBe(true);
    expect(h.calls.openedUrls).toEqual([releasePage]);
    h.controller.dispose();
  }
});

test("a missing Main page cannot fall back to GitHub", async () => {
  const h = createHarness({
    env: { distribution: "standalone-readonly", availableChannels: ["nightly"] },
    initialChannel: "nightly",
    checkAppUpdate: async (channel) => ({
      status: "newer", channel, version: "27.1.0-main.43", assetUrl: archiveUrl,
    }),
  });
  await h.controller.checkForUpdates();
  expect(h.controller.phase()).toBe("failed");
  expect(await h.controller.openDownloadPage()).toBe(false);
  expect(h.calls.openedUrls).toEqual([]);
  h.controller.dispose();
});

test("startup background check honors opt-in, 15m stable/beta cooldown, zero nightly cooldown, auto-prompt, and dispose cancellation", async () => {
  const baseNow = 1_800_000_000_000;
  expect(autoUpdateCooldownMsForChannel("stable")).toBe(AUTO_UPDATE_COOLDOWN_MS);
  expect(autoUpdateCooldownMsForChannel("beta")).toBe(AUTO_UPDATE_COOLDOWN_MS);
  expect(autoUpdateCooldownMsForChannel("nightly")).toBe(0);

  // Opted out -> sends zero requests.
  const optedOut = createHarness({ initialAutoCheck: false, nowMs: baseNow });
  expect(optedOut.controller.maybeStartBackgroundCheck()).toBe(false);
  await optedOut.flushBackgroundTimer();
  expect(optedOut.calls.checks).toHaveLength(0);

  // Checked < 15m ago on stable -> skips.
  const recent = createHarness({
    initialAutoCheck: true,
    initialChannel: "stable",
    initialLastCheckAt: baseNow - AUTO_UPDATE_COOLDOWN_MS + 60_000,
    nowMs: baseNow,
  });
  expect(recent.controller.maybeStartBackgroundCheck()).toBe(false);
  await recent.flushBackgroundTimer();
  expect(recent.calls.checks).toHaveLength(0);

  // Nightly has 0 cooldown -> checks on every launch even when last check was seconds ago.
  const nightly = createHarness({
    env: { defaultChannel: "nightly", availableChannels: ["stable", "beta", "nightly"] },
    initialAutoCheck: true,
    initialChannel: "nightly",
    initialLastCheckAt: baseNow - 5_000,
    nowMs: baseNow,
    checkAppUpdate: async () => setupResult({
      offerId: 54,
      channel: "nightly",
      version: "27.1.0-main.43",
      notes: "Main changes",
      size: 2048,
      sha256: "2".repeat(64),
      alreadyStaged: false,
    }),
  });
  expect(nightly.controller.maybeStartBackgroundCheck()).toBe(true);
  await nightly.flushBackgroundTimer();
  expect(nightly.calls.checks).toHaveLength(1);
  expect(nightly.controller.promptOpen()).toBe(true);
  nightly.controller.dispose();

  // Checked >= 15m ago -> schedules asynchronously, runs once, and auto-opens prompt once per version.
  const due = createHarness({
    asyncEnv: true,
    initialAutoCheck: true,
    initialLastCheckAt: baseNow - AUTO_UPDATE_COOLDOWN_MS,
    nowMs: baseNow,
    checkAppUpdate: async () => setupResult({
      offerId: 55,
      channel: "stable",
      version: "26.16.0",
      notes: "New release",
      size: 1000,
      sha256: "1".repeat(64),
      alreadyStaged: false,
    }),
  });
  expect(due.controller.maybeStartBackgroundCheck()).toBe(true);
  // Not run synchronously!
  expect(due.calls.checks).toHaveLength(0);
  // Second call does not double-schedule.
  expect(due.controller.maybeStartBackgroundCheck()).toBe(false);
  await due.flushBackgroundTimer();
  expect(due.calls.checks).toHaveLength(1);
  expect(due.controller.availableUpdateVersion()).toBe("26.16.0");
  expect(due.controller.promptOpen()).toBe(true);
  expect(due.calls.persistedLastCheckAt).toEqual([baseNow]);
  due.controller.dismissPrompt();
  expect(due.controller.promptOpen()).toBe(false);
  due.controller.dispose();

  // Clock skew (stored timestamp in future) does not permanently suppress auto-checks.
  const skewed = createHarness({
    initialAutoCheck: true,
    initialLastCheckAt: baseNow + 60_000,
    nowMs: baseNow,
  });
  expect(skewed.controller.maybeStartBackgroundCheck()).toBe(true);
  skewed.controller.dispose();

  // Dispose cancels a pending scheduled background check before it fires.
  const disposed = createHarness({ initialAutoCheck: true, initialLastCheckAt: 0, nowMs: baseNow });
  expect(disposed.controller.maybeStartBackgroundCheck()).toBe(true);
  disposed.controller.dispose();
  expect(disposed.wasBackgroundCancelled()).toBe(true);
  await disposed.flushBackgroundTimer();
  expect(disposed.calls.checks).toHaveLength(0);
});

test("standalone install requires confirmation if a tracker connects during the async ownership probe", async () => {
  let probeResolve: ((value: unknown) => void) | null = null;
  let envCalls = 0;
  const standaloneEnv = makeEnv({
    distribution: "standalone",
    canInstallWindowsSetup: false,
    canInstallStandalone: true,
  });
  let connected = 0;
  const h = createHarness({
    env: standaloneEnv,
    appUpdateEnvironmentAsync: () => {
      envCalls += 1;
      if (envCalls === 1) return Promise.resolve(standaloneEnv);
      return new Promise((resolve) => {
        probeResolve = resolve;
      });
    },
  });
  h.setBlockers({ connectedTrackers: 0 });

  await h.controller.checkForUpdates();
  expect(await h.controller.downloadUpdate()).toBe(true);
  expect(h.controller.phase()).toBe("ready-to-install");

  // Start install with 0 connected trackers; a tracker connects while the async ownership probe is running.
  const installPromise = h.controller.requestInstallAndRestart();
  await Promise.resolve();
  connected = 2;
  h.setBlockers({ connectedTrackers: connected });
  expect(probeResolve).not.toBeNull();
  probeResolve!(standaloneEnv);

  expect(await installPromise).toBe(false);
  expect(h.calls.nshInstalls).toBe(0);
  expect(h.controller.confirmTrackersCount()).toBe(2);
  expect(h.controller.phase()).toBe("ready-to-install");

  // Once the user confirms, the next probe completes and proceeds to installAndRestart.
  const confirmPromise = h.controller.confirmInstallAndRestart();
  await Promise.resolve();
  probeResolve!(standaloneEnv);
  expect(await confirmPromise).toBe(true);
  expect(h.calls.nshInstalls).toBe(1);
  h.controller.dispose();
});

test("SteamVR remains a hard blocker on Windows Portable standalone but defers on Linux standalone", async () => {
  expect(canDeferSteamVrDriverForRoute("windows-setup", "windows")).toBe(true);
  expect(canDeferSteamVrDriverForRoute("standalone", "windows")).toBe(false);
  expect(canDeferSteamVrDriverForRoute("standalone", "linux")).toBe(true);
  expect(canDeferSteamVrDriverForRoute("standalone", "macos")).toBe(true);
  expect(canDeferSteamVrDriverForRoute("manual", "linux")).toBe(false);

  const standaloneEnv = makeEnv({
    distribution: "standalone",
    canInstallWindowsSetup: false,
    canInstallStandalone: true,
  });

  // Windows Portable standalone MUST block while SteamVR is running.
  const winPortable = createHarness({
    env: standaloneEnv,
    platformOs: "windows",
  });
  winPortable.setBlockers({ steamvrRunning: true });
  await winPortable.controller.checkForUpdates();
  expect(await winPortable.controller.downloadUpdate()).toBe(true);
  expect(winPortable.controller.canDeferSteamVrDriver()).toBe(false);
  expect(await winPortable.controller.requestInstallAndRestart()).toBe(false);
  expect(winPortable.controller.blockers()).toEqual(["steamvr"]);
  expect(winPortable.calls.nshInstalls).toBe(0);
  winPortable.controller.dispose();

  // Linux standalone allows restarting while SteamVR is running (driver update defers safely).
  const linuxStandalone = createHarness({
    env: standaloneEnv,
    platformOs: "linux",
  });
  linuxStandalone.setBlockers({ steamvrRunning: true });
  await linuxStandalone.controller.checkForUpdates();
  expect(await linuxStandalone.controller.downloadUpdate()).toBe(true);
  expect(linuxStandalone.controller.canDeferSteamVrDriver()).toBe(true);
  expect(linuxStandalone.controller.steamvrRunning()).toBe(true);
  expect(await linuxStandalone.controller.requestInstallAndRestart()).toBe(true);
  expect(linuxStandalone.controller.blockers()).toEqual([]);
  expect(linuxStandalone.calls.nshInstalls).toBe(1);
  linuxStandalone.controller.dispose();
});

test("minimizing a prompt-initiated download to background re-opens the prompt when ready", async () => {
  const dlDeferred = deferred<unknown>();
  const h = createHarness({
    initialAutoCheck: true,
    checkAppUpdate: async () => setupResult({
      offerId: 88,
      channel: "stable",
      version: "26.20.0",
      notes: "## Highlights\n- Faster updates",
      size: 4_000_000,
      sha256: "f".repeat(64),
      alreadyStaged: false,
    }),
    downloadWindowsSetupUpdate: async (_offerId, onProgress) => {
      onProgress({ received: 2_000_000, total: 4_000_000 });
      return dlDeferred.promise;
    },
  });

  expect(h.controller.maybeStartBackgroundCheck()).toBe(true);
  await h.flushBackgroundTimer();
  expect(h.controller.promptOpen()).toBe(true);

  const dlPromise = h.controller.downloadUpdate();
  expect(h.controller.phase()).toBe("downloading");
  // User sends download to background -> prompt closes while download keeps running.
  h.controller.dismissPrompt();
  expect(h.controller.promptOpen()).toBe(false);

  dlDeferred.resolve({
    offerId: 88,
    version: "26.20.0",
    stagedPath: "C:\\staging\\setup.exe",
    size: 4_000_000,
    sha256: "f".repeat(64),
  });
  expect(await dlPromise).toBe(true);
  expect(h.controller.phase()).toBe("ready-to-install");
  expect(h.controller.promptOpen()).toBe(true);
  h.controller.dispose();
});

test("Windows Portable runs fresh SteamVR blocker probe before standalone replacement even when cached status was false", async () => {
  const standaloneEnv = makeEnv({
    distribution: "standalone",
    canInstallWindowsSetup: false,
    canInstallStandalone: true,
  });
  let freshCalls = 0;
  const h = createHarness({
    env: standaloneEnv,
    platformOs: "windows",
    blockers: { steamvrRunning: false, connectedTrackers: 0 },
    appUpdateActivityBlockersFreshAsync: async () => {
      freshCalls += 1;
      return makeBlockers({ steamvrRunning: true, connectedTrackers: 0 });
    },
  });

  await h.controller.checkForUpdates();
  expect(await h.controller.downloadUpdate()).toBe(true);
  // Cached status says steamvrRunning=false, but fresh probe detects SteamVR just started -> blocks replacement!
  expect(await h.controller.requestInstallAndRestart()).toBe(false);
  expect(freshCalls).toBe(1);
  expect(h.controller.blockers()).toEqual(["steamvr"]);
  expect(h.controller.steamvrRunning()).toBe(true);
  expect(h.controller.phase()).toBe("ready-to-install");
  expect(h.calls.nshInstalls).toBe(0);
  h.controller.dispose();
});

test("standalone install persists pendingAppUpdate before installAndRestart and clears it on failure", async () => {
  const events: string[] = [];
  let shouldFail = true;
  const h = createHarness({
    initialChannel: "beta",
    env: {
      distribution: "standalone",
      canInstallWindowsSetup: false,
      canInstallStandalone: true,
      runningVersion: "26.12.0-beta.5",
      defaultChannel: "beta",
      availableChannels: ["stable", "beta", "nightly"],
    },
    setPreference: (key, value) => {
      events.push(`pref:${key}=${JSON.stringify(value)}`);
    },
    checkAppUpdate: async (channel) => ({
      status: "newer", channel, version: "26.12.0", notes: "Cascaded stable release",
      assetUrl: "https://updates.dangovr.dev/dangofbt/releases/v26.12.0/DangoFBT-26.12.0-linux-x86_64.tar.gz",
    }),
    nshCheckForUpdate: async () => ({
      version: "26.12.0",
      notes: "Cascaded stable release",
      url: "https://updates.dangovr.dev/dangofbt/releases/v26.12.0/DangoFBT-26.12.0-linux-x86_64.tar.gz",
      canInstall: true,
      shell: false,
    }),
    nshDownloadUpdate: async () => {},
    nshInstallAndRestart: async () => {
      events.push("installAndRestart");
      if (shouldFail) {
        throw new Error("replacement failed");
      }
    },
  });

  await h.controller.checkForUpdates();
  expect(await h.controller.downloadUpdate()).toBe(true);
  expect(await h.controller.requestInstallAndRestart()).toBe(false);
  expect(h.controller.phase()).toBe("failed");
  expect(events).toEqual([
    'pref:pendingAppUpdate={"version":"26.12.0","channel":"beta"}',
    "installAndRestart",
    "pref:pendingAppUpdate=null",
  ]);
  expect(h.calls.setPreferences).toEqual([
    { key: "pendingAppUpdate", value: { version: "26.12.0", channel: "beta" } },
    { key: "pendingAppUpdate", value: null },
  ]);

  shouldFail = false;
  await h.controller.retry();
  expect(events).toEqual([
    'pref:pendingAppUpdate={"version":"26.12.0","channel":"beta"}',
    "installAndRestart",
    "pref:pendingAppUpdate=null",
    'pref:pendingAppUpdate={"version":"26.12.0","channel":"beta"}',
    "installAndRestart",
  ]);
  h.controller.dispose();
});

test("Tier 2 Package OTA wins when shell.packages is true across windows-installed, managed, and standalone-readonly", async () => {
  const distributions: Array<Partial<AppUpdateEnvironment>> = [
    { distribution: "windows-installed", canInstallWindowsSetup: true, canInstallStandalone: false },
    { distribution: "managed", managedFormat: "flatpak", canInstallWindowsSetup: false, canInstallStandalone: false },
    { distribution: "standalone-readonly", canInstallWindowsSetup: false, canInstallStandalone: false },
  ];

  for (const distEnv of distributions) {
    const h = createHarness({
      env: {
        ...distEnv,
        runningVersion: "26.12.0",
        runningBuild: 20,
        availableChannels: ["stable", "beta", "nightly"],
        channelUrls: {
          stable: "https://updates.dangovr.dev/dangofbt/stable/latest.json",
          beta: "https://updates.dangovr.dev/dangofbt/beta/latest.json",
          nightly: "https://updates.dangovr.dev/dangofbt/nightly/latest.json",
        },
      },
      shell: { version: "26.12.0", build: 20, nshVersion: "0.11.1", packages: true },
      checkAppUpdate: async (channel) => ({
        status: "newer",
        channel,
        version: channel === "beta" ? "26.12.1-beta.1" : "26.12.1",
        build: 21,
        notes: "Shell release notes",
        assetUrl: distEnv.distribution === "managed" ? null : "https://updates.dangovr.dev/setup.exe",
        setup: distEnv.distribution === "windows-installed"
          ? {
              offerId: 5,
              channel,
              version: channel === "beta" ? "26.12.1-beta.1" : "26.12.1",
              notes: "Shell release notes",
              size: 40_000_000,
              sha256: "a".repeat(64),
              alreadyStaged: false,
            }
          : null,
      }),
      nshCheckForPackage: async (pkgOpts) => ({
        version: pkgOpts?.url?.includes("/beta/") ? "26.12.1-beta.1" : "26.12.1",
        build: 21,
        notes: "Fast TSX hotfix",
        size: 380_000,
      }),
    });

    expect(h.controller.packagesSupported()).toBe(true);
    const offer = await h.controller.checkForUpdates();
    expect(h.calls.nshPackageChecks).toEqual([{ locale: "en" }]);
    expect(offer?.route).toBe("package");
    expect(offer?.version).toBe("26.12.1");
    expect(offer?.build).toBe(21);
    expect(offer?.size).toBe(380_000);
    expect(offer?.notes).toBe("Fast TSX hotfix");
    expect(offer?.canAutoInstall).toBe(true);
    expect(h.controller.phase()).toBe("available");

    expect(await h.controller.downloadUpdate()).toBe(true);
    expect(h.calls.nshPackageDownloads).toBe(1);
    expect(h.calls.windowsDownloads).toEqual([]);
    expect(h.controller.phase()).toBe("ready-to-install");
    expect(h.controller.packageRestartDeferred()).toBe(false);

    expect(await h.controller.requestInstallAndRestart()).toBe(true);
    expect(h.calls.nshPackageRestarts).toBe(1);
    expect(h.calls.windowsHandoffs).toEqual([]);
    expect(h.calls.setPreferences).toEqual([
      { key: "pendingAppUpdate", value: { version: "26.12.1", channel: "stable" } },
    ]);
    h.controller.dispose();
  }

  // Non-stable channels pass channelUrl to checkForPackage; package check errors fall back cleanly to Shell update.
  let throwPkgCheck = false;
  const betaHarness = createHarness({
    initialChannel: "beta",
    env: {
      distribution: "windows-installed",
      canInstallWindowsSetup: true,
      canInstallStandalone: false,
      runningVersion: "26.12.0-beta.9",
      runningBuild: 20,
      defaultChannel: "beta",
      availableChannels: ["stable", "beta", "nightly"],
      channelUrls: {
        stable: "https://updates.dangovr.dev/dangofbt/stable/latest.json",
        beta: "https://updates.dangovr.dev/dangofbt/beta/latest.json",
      },
    },
    shell: { version: "26.12.0-beta.9", build: 20, nshVersion: "0.11.1", packages: true },
    checkAppUpdate: async (channel) => setupResult({
      offerId: 9,
      channel,
      version: "26.12.0-beta.10",
      notes: "Beta update",
      size: 12_000_000,
      sha256: "b".repeat(64),
      alreadyStaged: false,
    }),
    nshCheckForPackage: async () => {
      if (throwPkgCheck) throw new Error("packages.source must be runtime");
      return { version: "26.12.0-beta.10", build: 21, notes: "Beta OTA", size: 220_000 };
    },
  });
  await betaHarness.controller.checkForUpdates();
  expect(betaHarness.calls.nshPackageChecks).toEqual([
    { url: "https://updates.dangovr.dev/dangofbt/beta/latest.json", locale: "en" },
  ]);
  expect(betaHarness.controller.offer()?.route).toBe("package");

  throwPkgCheck = true;
  await betaHarness.controller.checkForUpdates();
  expect(betaHarness.controller.offer()?.route).toBe("windows-setup");
  expect(betaHarness.controller.phase()).toBe("available");
  betaHarness.controller.dispose();
});

test("Tier 2 Package OTA skips SteamVR blocker while blocking on active work and confirming connected trackers", async () => {
  let failRestart = true;
  const h = createHarness({
    platformOs: "windows",
    env: {
      distribution: "standalone",
      canInstallWindowsSetup: false,
      canInstallStandalone: true,
      runningVersion: "26.12.0",
      runningBuild: 20,
    },
    shell: { version: "26.12.0", build: 20, nshVersion: "0.11.1", packages: true },
    checkAppUpdate: async (channel) => ({
      status: "current",
      channel,
      version: "26.12.0",
    }),
    nshCheckForPackage: async () => ({
      version: "26.12.1",
      build: 21,
      notes: "Hotfix",
      size: 200_000,
    }),
    nshRestartToPackage: async () => {
      if (failRestart) throw new Error("temporary restart failure");
    },
  });

  await h.controller.checkForUpdates();
  expect(h.controller.offer()?.route).toBe("package");
  expect(await h.controller.downloadUpdate()).toBe(true);

  // Active calibration/firmware/recording blockers MUST block restart even for Package OTA.
  for (const [override, expectedBlocker] of [
    [{ bvhRecording: true, steamvrRunning: true }, "bvh"],
    [{ motionRecording: true, steamvrRunning: true }, "motion"],
    [{ calibrating: true, steamvrRunning: true }, "calibration"],
    [{ firmwareFlashing: true, steamvrRunning: true }, "firmware"],
  ] as const) {
    h.setBlockers(override);
    expect(await h.controller.requestInstallAndRestart()).toBe(false);
    expect(h.controller.blockers()).toEqual([expectedBlocker]);
    expect(h.calls.nshPackageRestarts).toBe(0);
  }

  // SteamVR alone does NOT block Package OTA, but connected trackers still require confirmation!
  h.setBlockers({ steamvrRunning: true, connectedTrackers: 3 });
  expect(await h.controller.requestInstallAndRestart()).toBe(false);
  expect(h.controller.blockers()).toEqual([]);
  expect(h.controller.confirmTrackersCount()).toBe(3);
  expect(h.calls.nshPackageRestarts).toBe(0);

  // First confirmed restart fails -> clears pendingAppUpdate and allows retry!
  expect(await h.controller.confirmInstallAndRestart()).toBe(false);
  expect(h.controller.phase()).toBe("failed");
  expect(h.calls.setPreferences).toEqual([
    { key: "pendingAppUpdate", value: { version: "26.12.1", channel: "stable" } },
    { key: "pendingAppUpdate", value: null },
  ]);

  failRestart = false;
  await h.controller.retry();
  expect(h.controller.confirmTrackersCount()).toBe(3);
  expect(await h.controller.confirmInstallAndRestart()).toBe(true);
  expect(h.calls.nshPackageRestarts).toBe(2);
  expect(h.controller.phase()).toBe("installing");
  h.controller.dispose();
});

test("Tier 2 Package OTA on mobile stages via downloadPackage and sets packageRestartDeferred without calling restartToPackage", async () => {
  const h = createHarness({
    platformOs: "android",
    desktopSelfUpdateSupported: false,
    env: {
      distribution: "mobile",
      canInstallWindowsSetup: false,
      canInstallStandalone: false,
      runningVersion: "26.12.0",
      runningBuild: 20,
    },
    shell: { version: "26.12.0", build: 20, nshVersion: "0.11.1", packages: true },
    checkAppUpdate: async (channel) => ({
      status: "newer",
      channel,
      version: "26.12.1",
      build: 21,
      assetUrl: "https://updates.dangovr.dev/app.apk",
      releasePage: `${RELEASES_URL}/tag/v26.12.1`,
    }),
    nshCheckForPackage: async () => ({
      version: "26.12.1",
      build: 21,
      notes: "Mobile TSX update",
      size: 350_000,
    }),
  });

  expect(h.controller.isAndroid).toBe(true);
  await h.controller.checkForUpdates();
  expect(h.controller.offer()?.route).toBe("package");
  expect(h.controller.offer()?.canAutoInstall).toBe(true);

  expect(await h.controller.downloadUpdate()).toBe(true);
  expect(h.calls.nshPackageDownloads).toBe(1);
  expect(h.controller.phase()).toBe("ready-to-install");
  expect(h.controller.packageRestartDeferred()).toBe(true);

  // Calling requestInstallAndRestart on mobile must return false cleanly without crashing or calling restartToPackage.
  expect(await h.controller.requestInstallAndRestart()).toBe(false);
  expect(h.calls.nshPackageRestarts).toBe(0);
  expect(h.controller.phase()).toBe("ready-to-install");
  expect(h.controller.packageRestartDeferred()).toBe(true);
  expect(h.controller.error()).toBeNull();
  h.controller.dispose();
});

test("runningPackage ahead of shell suppresses older or same-build Shell offers while allowing newer Shell or Package updates", async () => {
  let shellOfferBuild = 25;
  let shellOfferVersion = "26.12.1";
  let pkgOffer: PackageUpdate | null = null;

  const h = createHarness({
    env: {
      distribution: "windows-installed",
      canInstallWindowsSetup: true,
      canInstallStandalone: false,
      runningVersion: "26.12.0",
      runningBuild: 24,
    },
    shell: { version: "26.12.0", build: 24, nshVersion: "0.11.1", packages: true },
    runningPackage: { version: "26.12.2", build: 26 },
    checkAppUpdate: async (channel) => ({
      status: "newer",
      channel,
      version: shellOfferVersion,
      build: shellOfferBuild,
      notes: `Shell build ${shellOfferBuild}`,
      assetUrl: "https://updates.dangovr.dev/setup.exe",
      setup: {
        offerId: 50 + shellOfferBuild,
        channel,
        version: shellOfferVersion,
        notes: `Shell build ${shellOfferBuild}`,
        size: 30_000_000,
        sha256: "d".repeat(64),
        alreadyStaged: false,
      },
    }),
    nshCheckForPackage: async () => pkgOffer,
  });

  // Exposes both Shell info and effective running Package version/build.
  expect(h.controller.runningPackage()).toEqual({ version: "26.12.2", build: 26 });
  expect(h.controller.shellVersion()).toBe("26.12.0");
  expect(h.controller.shellBuild()).toBe(24);
  expect(h.controller.environment().runningVersion).toBe("26.12.2");
  expect(h.controller.environment().runningBuild).toBe(26);

  // Shell build 25 <= running package build 26 -> must report up-to-date, NOT offer build 25!
  expect(await h.controller.checkForUpdates()).toBeNull();
  expect(h.controller.phase()).toBe("up-to-date");
  expect(h.controller.offer()).toBeNull();

  // Shell build 26 == running package build 26 -> also up-to-date!
  shellOfferBuild = 26;
  shellOfferVersion = "26.12.2";
  expect(await h.controller.checkForUpdates()).toBeNull();
  expect(h.controller.phase()).toBe("up-to-date");

  // Newer Package build 27 while Shell stays at 26 -> offers Tier 2 Package OTA!
  pkgOffer = { version: "26.12.3", build: 27, notes: "Package 27", size: 250_000 };
  const pkgResult = await h.controller.checkForUpdates();
  expect(pkgResult?.route).toBe("package");
  expect(pkgResult?.build).toBe(27);

  // Strictly newer Shell build 27 with ABI bump (checkForPackage returns null) -> falls through to Tier 3 Shell update!
  pkgOffer = null;
  shellOfferBuild = 27;
  shellOfferVersion = "26.12.3";
  const shellResult = await h.controller.checkForUpdates();
  expect(shellResult?.route).toBe("windows-setup");
  expect(shellResult?.version).toBe("26.12.3");
  expect(shellResult?.build).toBe(27);
  expect(h.controller.phase()).toBe("available");
  h.controller.dispose();
});

test("Tier 1 Extension OTA discovers updates, skips staging during active work, stages when idle, and isolates feed errors", async () => {
  const installed: InstalledExtension[] = [
    { id: "dev.dangovr.dangofbt.slimenrf", version: "1.0.0", build: 1, api: "2.0", state: "running" },
    { id: "dev.dangovr.dangofbt.slimenrf.devtools", version: "1.0.0", build: 1, api: "2.0", state: "running" },
    { id: "../malicious", version: "1.0.0", build: 1, api: "2.0", state: "running" },
  ];
  let failSecondExt = true;

  const h = createHarness({
    initialLocale: "zh-Hans",
    env: {
      distribution: "windows-installed",
      runningVersion: "26.12.0",
      runningBuild: 20,
      extensionsOrigin: "https://updates.dangovr.dev/dangofbt/extensions",
    },
    blockers: { calibrating: true },
    nshInstalledExtensions: () => installed,
    nshCheckForExtension: async (id) => {
      if (id === "dev.dangovr.dangofbt.slimenrf.devtools" && failSecondExt) {
        throw new Error("503 extension feed unavailable");
      }
      return { id, version: "1.1.0", build: 2, notes: `Update for ${id}`, size: 42_000 };
    },
  });

  // 1. Calibration active + second extension feed fails -> app check still succeeds ("up-to-date"),
  // unsafe ID is ignored, first extension update is discovered, and staging is skipped while calibrating!
  await h.controller.checkForUpdates();
  expect(h.controller.phase()).toBe("up-to-date");
  expect(h.controller.error()).toBeNull();
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(h.calls.nshExtensionChecks).toEqual([
    {
      id: "dev.dangovr.dangofbt.slimenrf",
      options: { url: "https://updates.dangovr.dev/dangofbt/extensions/dev.dangovr.dangofbt.slimenrf/latest.json", locale: "zh-Hans" },
    },
    {
      id: "dev.dangovr.dangofbt.slimenrf.devtools",
      options: { url: "https://updates.dangovr.dev/dangofbt/extensions/dev.dangovr.dangofbt.slimenrf.devtools/latest.json", locale: "zh-Hans" },
    },
  ]);
  expect(h.controller.extensionUpdates().map((u) => u.id)).toEqual(["dev.dangovr.dangofbt.slimenrf"]);
  expect(h.calls.nshExtensionDownloads).toEqual([]);
  expect(h.controller.stagedExtensionIds()).toEqual([]);

  // 2. Firmware flashing also skips staging.
  h.setBlockers({ calibrating: false, firmwareFlashing: true });
  await h.controller.checkForUpdates();
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(h.calls.nshExtensionDownloads).toEqual([]);
  expect(h.controller.stagedExtensionIds()).toEqual([]);

  // 3. Idle + both feeds healthy -> stages both extensions and records stagedExtensionIds!
  failSecondExt = false;
  h.setBlockers({ calibrating: false, firmwareFlashing: false, steamvrRunning: true });
  await h.controller.checkForUpdates();
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(h.controller.extensionUpdates().map((u) => u.id)).toEqual([
    "dev.dangovr.dangofbt.slimenrf",
    "dev.dangovr.dangofbt.slimenrf.devtools",
  ]);
  expect(h.calls.nshExtensionDownloads.map((u) => u.id)).toEqual([
    "dev.dangovr.dangofbt.slimenrf",
    "dev.dangovr.dangofbt.slimenrf.devtools",
  ]);
  expect(h.controller.stagedExtensionIds()).toEqual([
    "dev.dangovr.dangofbt.slimenrf",
    "dev.dangovr.dangofbt.slimenrf.devtools",
  ]);

  // 4. Subsequent check for the same already-staged builds does not re-download them.
  await h.controller.checkForUpdates();
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(h.calls.nshExtensionDownloads).toHaveLength(2);
  h.controller.dispose();
});

test("[H1] package downloads ignore cancelDownload and preserve committed stagedPackage across an in-flight channel switch", async () => {
  const pkgDl = deferred<void>();
  const dlStarted = deferred<void>();
  const progressCallbacks: Array<(p: { received: number; total?: number | null }) => void> = [];

  const h = createHarness({
    initialChannel: "stable",
    env: {
      distribution: "standalone",
      canInstallWindowsSetup: false,
      canInstallStandalone: true,
      runningVersion: "26.12.0",
      runningBuild: 20,
      availableChannels: ["stable", "beta"],
      channelUrls: {
        stable: "https://updates.dangovr.dev/dangofbt/stable/latest.json",
        beta: "https://updates.dangovr.dev/dangofbt/beta/latest.json",
      },
    },
    shell: { version: "26.12.0", build: 20, nshVersion: "0.11.1", packages: true },
    checkAppUpdate: async (channel) => ({
      status: "current",
      channel,
      version: "26.12.0",
      build: 20,
    }),
    nshCheckForPackage: async (pkgOpts) => {
      if (pkgOpts?.url?.includes("/beta/")) {
        return { version: "26.13.0-beta.1", build: 25, notes: "Beta pkg", size: 400_000 };
      }
      return { version: "26.12.2", build: 22, notes: "Stable pkg", size: 300_000 };
    },
    nshDownloadPackage: async (onProgress) => {
      if (onProgress) progressCallbacks.push(onProgress);
      onProgress?.({ received: 100_000, total: 300_000 });
      dlStarted.resolve();
      return pkgDl.promise;
    },
  });

  await h.controller.checkForUpdates();
  expect(h.controller.offer()?.route).toBe("package");
  expect(h.controller.offer()?.version).toBe("26.12.2");

  const dlPromise = h.controller.downloadUpdate();
  await dlStarted.promise;
  expect(h.controller.phase()).toBe("downloading");

  // cancelDownload() is a no-op for non-cancellable package downloads.
  h.controller.cancelDownload();
  expect(h.calls.windowsCancels).toBe(0);
  progressCallbacks[0]?.({ received: 200_000, total: 300_000 });
  expect(h.controller.progress()?.received).toBe(200_000);

  // Requesting a channel switch mid-download defers the switch and lets downloadPackage finish cleanly.
  await h.controller.selectChannel("beta");
  expect(h.controller.pendingChannel()).toBe("beta");
  expect(h.controller.phase()).toBe("downloading");

  pkgDl.resolve();
  expect(await dlPromise).toBe(true);
  expect(h.controller.stagedPackage()).toEqual({ version: "26.12.2", build: 22, channel: "stable" });
  expect(h.controller.channel()).toBe("beta");
  expect(h.controller.offer()?.version).toBe("26.13.0-beta.1");
  expect(h.controller.phase()).toBe("available");

  // Switching back to stable immediately recognizes the committed staged package without re-downloading.
  await h.controller.selectChannel("stable");
  expect(h.controller.phase()).toBe("ready-to-install");
  expect(h.controller.offer()?.version).toBe("26.12.2");
  expect(h.controller.offer()?.alreadyStaged).toBe(true);
  h.controller.dispose();
});

test("[H2] package checks and downloads serialize on packageOpQueue and recheck before downloading", async () => {
  const events: string[] = [];
  const firstCheckStarted = deferred<void>();
  const firstCheck = deferred<PackageUpdate | null>();
  let checkIdx = 0;

  const h = createHarness({
    initialChannel: "stable",
    env: {
      distribution: "standalone",
      canInstallWindowsSetup: false,
      canInstallStandalone: true,
      runningVersion: "26.12.0",
      runningBuild: 20,
      availableChannels: ["stable", "beta"],
      channelUrls: {
        stable: "https://updates.dangovr.dev/dangofbt/stable/latest.json",
        beta: "https://updates.dangovr.dev/dangofbt/beta/latest.json",
      },
    },
    shell: { version: "26.12.0", build: 20, nshVersion: "0.11.1", packages: true },
    checkAppUpdate: async (channel) => ({
      status: "current",
      channel,
      version: "26.12.0",
      build: 20,
    }),
    nshCheckForPackage: async (pkgOpts) => {
      const idx = ++checkIdx;
      const tag = pkgOpts?.url?.includes("/beta/") ? "beta" : "stable";
      events.push(`check:start:${idx}:${tag}`);
      if (idx === 1) {
        firstCheckStarted.resolve();
        const res = await firstCheck.promise;
        events.push(`check:end:${idx}:${tag}`);
        return res;
      }
      events.push(`check:end:${idx}:${tag}`);
      if (idx === 2) return { version: "26.12.1-beta.1", build: 21, notes: "Beta 21", size: 200_000 };
      if (idx === 3) return { version: "26.12.1-beta.2", build: 22, notes: "Beta 22", size: 210_000 };
      if (idx === 4) return { version: "26.12.1-beta.2", build: 22, notes: "Beta 22", size: 210_000 };
      return null;
    },
    nshDownloadPackage: async () => {
      events.push("download:start");
      events.push("download:end");
    },
  });

  // 1. In-flight superseded stable check holds packageOpQueue so beta check starts only after check #1 settles.
  const staleStable = h.controller.checkForUpdates();
  await firstCheckStarted.promise;
  const switchToBeta = h.controller.selectChannel("beta");
  await new Promise((resolve) => setTimeout(resolve, 0));
  expect(events).toEqual(["check:start:1:stable"]);

  firstCheck.resolve({ version: "26.12.1", build: 21, notes: "Stale stable", size: 180_000 });
  await Promise.all([staleStable, switchToBeta]);
  expect(events).toEqual([
    "check:start:1:stable",
    "check:end:1:stable",
    "check:start:2:beta",
    "check:end:2:beta",
  ]);
  expect(h.controller.offer()?.version).toBe("26.12.1-beta.1");
  expect(h.controller.offer()?.build).toBe(21);

  // 2. Feed rolls forward before downloadUpdate() -> mismatch refreshes offer to build 22 without downloading!
  expect(await h.controller.downloadUpdate()).toBe(false);
  expect(h.calls.nshPackageDownloads).toBe(0);
  expect(h.controller.offer()?.version).toBe("26.12.1-beta.2");
  expect(h.controller.offer()?.build).toBe(22);
  expect(h.controller.phase()).toBe("available");

  // 3. Matching recheck proceeds immediately to downloadPackage inside the same serialized critical section!
  expect(await h.controller.downloadUpdate()).toBe(true);
  expect(h.calls.nshPackageDownloads).toBe(1);
  expect(events.slice(-4)).toEqual([
    "check:start:4:beta",
    "check:end:4:beta",
    "download:start",
    "download:end",
  ]);

  // 4. Separate controller: feed withdraws package (null) before downloadUpdate() -> refreshes without downloading!
  let withdrawn = false;
  const h2 = createHarness({
    env: {
      distribution: "standalone",
      canInstallWindowsSetup: false,
      canInstallStandalone: true,
      runningVersion: "26.12.0",
      runningBuild: 20,
    },
    shell: { version: "26.12.0", build: 20, nshVersion: "0.11.1", packages: true },
    checkAppUpdate: async (channel) => ({ status: "current", channel, version: "26.12.0", build: 20 }),
    nshCheckForPackage: async () => (
      withdrawn ? null : { version: "26.12.1", build: 21, notes: "Hotfix", size: 150_000 }
    ),
  });
  await h2.controller.checkForUpdates();
  expect(h2.controller.offer()?.route).toBe("package");
  withdrawn = true;
  expect(await h2.controller.downloadUpdate()).toBe(false);
  expect(h2.calls.nshPackageDownloads).toBe(0);
  expect(h2.controller.offer()).toBeNull();
  expect(h2.controller.phase()).toBe("up-to-date");
  h2.controller.dispose();
  h.controller.dispose();
});

test("[H3] effective running channel follows runningPackage, preserves package isSwitch, and normalizes Shell results both ways", async () => {
  expect(inferChannelFromVersion("26.12.0")).toBe("stable");
  expect(inferChannelFromVersion("26.12.0-beta.5")).toBe("beta");
  expect(inferChannelFromVersion("27.1.0-main.22")).toBe("nightly");
  expect(inferChannelFromVersion("26.12.0-nightly.1")).toBe("nightly");

  // 1. Stable Shell 20 switching to Beta when pkgUpdate.version !== shellOffer.version preserves isSwitch: true.
  const stableToBeta = createHarness({
    initialChannel: "beta",
    env: {
      distribution: "windows-installed",
      canInstallWindowsSetup: true,
      canInstallStandalone: false,
      runningVersion: "26.12.0",
      runningBuild: 20,
      availableChannels: ["stable", "beta", "nightly"],
      channelUrls: {
        stable: "https://updates.dangovr.dev/dangofbt/stable/latest.json",
        beta: "https://updates.dangovr.dev/dangofbt/beta/latest.json",
      },
    },
    shell: { version: "26.12.0", build: 20, nshVersion: "0.11.1", packages: true },
    checkAppUpdate: async (channel) => ({
      status: "switch",
      channel,
      version: "26.12.1-beta.1",
      build: 21,
      assetUrl: "https://updates.dangovr.dev/setup.exe",
      setup: {
        offerId: 10,
        channel,
        version: "26.12.1-beta.1",
        notes: "Beta shell",
        size: 10_000_000,
        sha256: "a".repeat(64),
        alreadyStaged: false,
      },
    }),
    nshCheckForPackage: async () => ({
      version: "26.12.1-beta.2",
      build: 22,
      notes: "Newer beta package",
      size: 250_000,
    }),
  });
  const betaPkg = await stableToBeta.controller.checkForUpdates();
  expect(betaPkg?.route).toBe("package");
  expect(betaPkg?.version).toBe("26.12.1-beta.2");
  expect(betaPkg?.isSwitch).toBe(true);
  stableToBeta.controller.dispose();

  // 2. Stable Shell 20 running Beta Package 22 checking Beta feed carrying Shell 21:
  // redundant Shell switch (build 21 <= runningPackage 22) is suppressed to up-to-date,
  // and newer Beta Package 23 has isSwitch: false!
  let betaPkgUpdate: PackageUpdate | null = null;
  const betaOnStableShell = createHarness({
    initialChannel: "beta",
    env: {
      distribution: "windows-installed",
      canInstallWindowsSetup: true,
      canInstallStandalone: false,
      runningVersion: "26.12.0",
      runningBuild: 20,
      availableChannels: ["stable", "beta"],
      channelUrls: {
        stable: "https://updates.dangovr.dev/dangofbt/stable/latest.json",
        beta: "https://updates.dangovr.dev/dangofbt/beta/latest.json",
      },
    },
    shell: { version: "26.12.0", build: 20, nshVersion: "0.11.1", packages: true },
    runningPackage: { version: "26.12.1-beta.2", build: 22 },
    checkAppUpdate: async (channel) => {
      if (channel === "beta") {
        return {
          status: "switch",
          channel,
          version: "26.12.1-beta.1",
          build: 21,
          assetUrl: "https://updates.dangovr.dev/setup.exe",
          setup: {
            offerId: 11,
            channel,
            version: "26.12.1-beta.1",
            notes: "Older beta shell",
            size: 10_000_000,
            sha256: "a".repeat(64),
            alreadyStaged: false,
          },
        };
      }
      // Stable feed carries Shell 20 (same as underlying Stable Shell 20 -> Rust reports status: "current").
      return {
        status: "current",
        channel,
        version: "26.12.0",
        build: 20,
        assetUrl: "https://updates.dangovr.dev/setup-stable.exe",
        releasePage: `${RELEASES_URL}/tag/v26.12.0`,
      };
    },
    nshCheckForPackage: async () => betaPkgUpdate,
  });

  expect(await betaOnStableShell.controller.checkForUpdates()).toBeNull();
  expect(betaOnStableShell.controller.phase()).toBe("up-to-date");
  expect(betaOnStableShell.controller.offer()).toBeNull();

  betaPkgUpdate = { version: "26.12.1-beta.3", build: 23, notes: "Beta 23", size: 220_000 };
  const betaSameCh = await betaOnStableShell.controller.checkForUpdates();
  expect(betaSameCh?.route).toBe("package");
  expect(betaSameCh?.isSwitch).toBe(false);

  // 3. Switching BACK to Stable feed (whose Shell is 20 -> Rust returns "current") MUST NOT report up-to-date!
  betaPkgUpdate = null;
  await betaOnStableShell.controller.selectChannel("stable");
  expect(betaOnStableShell.controller.phase()).toBe("available");
  expect(betaOnStableShell.controller.offer()?.version).toBe("26.12.0");
  expect(betaOnStableShell.controller.offer()?.isSwitch).toBe(true);
  expect(betaOnStableShell.controller.offer()?.route).toBe("manual");
  expect(betaOnStableShell.controller.offer()?.canAutoInstall).toBe(false);
  betaOnStableShell.controller.dispose();
});

test("[H4][M1] Tier 1 extension staging runs decoupled from activeOp so manual check, download, and restart are never blocked", async () => {
  const slowExtCheck = deferred<ExtensionUpdate | null>();
  let extCheckCalls = 0;

  const h = createHarness({
    initialAutoCheck: true,
    env: {
      distribution: "standalone",
      canInstallWindowsSetup: false,
      canInstallStandalone: true,
      runningVersion: "26.12.0",
      runningBuild: 20,
      extensionsOrigin: "https://updates.dangovr.dev/dangofbt/extensions",
    },
    shell: { version: "26.12.0", build: 20, nshVersion: "0.11.1", packages: true },
    checkAppUpdate: async (channel) => ({
      status: "current",
      channel,
      version: "26.12.0",
      build: 20,
    }),
    nshCheckForPackage: async () => ({
      version: "26.12.1",
      build: 21,
      notes: "Quick hotfix",
      size: 200_000,
    }),
    nshInstalledExtensions: () => [
      { id: "dev.dangovr.dangofbt.slimenrf", version: "1.0.0", build: 1, api: "2.0", state: "running" },
    ],
    nshCheckForExtension: async () => {
      extCheckCalls += 1;
      return slowExtCheck.promise;
    },
  });

  // 1. Background check resolves immediately even while extension check is hung!
  const bgOffer = await h.controller.checkForUpdates({ background: true });
  expect(bgOffer?.route).toBe("package");
  expect(h.controller.phase()).toBe("available");
  await new Promise((resolve) => setTimeout(resolve, 0));
  expect(extCheckCalls).toBe(1);

  // 2. Manual check during pending extension staging completes immediately (never stuck in "checking").
  const manualOffer = await h.controller.checkForUpdates();
  expect(manualOffer?.route).toBe("package");
  expect(h.controller.phase()).toBe("available");

  // 3. Download and Restart are immediately actionable while slowExtCheck is STILL unresolved!
  expect(await h.controller.downloadUpdate()).toBe(true);
  expect(h.controller.phase()).toBe("ready-to-install");
  expect(await h.controller.requestInstallAndRestart()).toBe(true);
  expect(h.calls.nshPackageRestarts).toBe(1);

  slowExtCheck.resolve(null);
  h.controller.dispose();
});

test("[M2] extension staging rechecks blockers before each individual download and fails closed on blocker read errors", async () => {
  const firstDl = deferred<void>();
  const firstDlStarted = deferred<void>();
  let throwOnBlockerRead = false;

  const h = createHarness({
    env: {
      distribution: "windows-installed",
      runningVersion: "26.12.0",
      runningBuild: 20,
      extensionsOrigin: "https://updates.dangovr.dev/dangofbt/extensions",
    },
    appUpdateActivityBlockers: () => {
      if (throwOnBlockerRead) throw new Error("engine lock unavailable");
      return currentBlockersOverride;
    },
    nshInstalledExtensions: () => [
      { id: "dev.dangovr.dangofbt.ext1", version: "1.0.0", build: 1, api: "2.0", state: "running" },
      { id: "dev.dangovr.dangofbt.ext2", version: "1.0.0", build: 1, api: "2.0", state: "running" },
    ],
    nshCheckForExtension: async (id) => ({ id, version: "1.1.0", build: 2, notes: null, size: 10_000 }),
    nshDownloadExtension: async (ext) => {
      if (ext.id === "dev.dangovr.dangofbt.ext1") {
        firstDlStarted.resolve();
        await firstDl.promise;
      }
    },
  });
  let currentBlockersOverride = makeBlockers();

  // 1. Throwing while reading activity blockers must NOT be treated as idle.
  throwOnBlockerRead = true;
  await h.controller.checkForUpdates();
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(h.calls.nshExtensionDownloads).toEqual([]);

  // 2. Idle for ext1, then BVH recording starts during ext1 download -> ext2 must NOT start downloading!
  throwOnBlockerRead = false;
  await h.controller.checkForUpdates();
  await firstDlStarted.promise;
  expect(h.calls.nshExtensionDownloads.map((e) => e.id)).toEqual(["dev.dangovr.dangofbt.ext1"]);

  currentBlockersOverride = makeBlockers({ bvhRecording: true });
  firstDl.resolve();
  await new Promise((resolve) => setTimeout(resolve, 10));

  expect(h.calls.nshExtensionDownloads.map((e) => e.id)).toEqual(["dev.dangovr.dangofbt.ext1"]);
  expect(h.controller.stagedExtensionIds()).toEqual(["dev.dangovr.dangofbt.ext1"]);
  h.controller.dispose();
});

test("[M3] extension staging serializes operations, drops stale completions on channel/dispose invalidation, and keeps builds monotonic", async () => {
  const firstDl = deferred<void>();
  const firstDlStarted = deferred<void>();
  let extBuild = 3;
  let extDownloadAttempts = 0;

  const h = createHarness({
    initialChannel: "stable",
    env: {
      distribution: "windows-installed",
      runningVersion: "26.12.0",
      runningBuild: 20,
      availableChannels: ["stable", "beta"],
      extensionsOrigin: "https://updates.dangovr.dev/dangofbt/extensions",
    },
    nshInstalledExtensions: () => [
      { id: "dev.dangovr.dangofbt.ext1", version: "1.0.0", build: 1, api: "2.0", state: "running" },
      { id: "dev.dangovr.dangofbt.ext2", version: "1.0.0", build: 1, api: "2.0", state: "running" },
    ],
    nshCheckForExtension: async (id) => ({ id, version: `1.0.${extBuild}`, build: extBuild, notes: null, size: 10_000 }),
    nshDownloadExtension: async (ext) => {
      extDownloadAttempts += 1;
      if (extDownloadAttempts === 1 && ext.id === "dev.dangovr.dangofbt.ext1") {
        firstDlStarted.resolve();
        await firstDl.promise;
      }
    },
  });

  // 1. Start Check 1; while ext1 download is in flight, switch channel to beta ->
  // stale run still records completed ext1 and stops before ext2, so beta's queued run only downloads ext2!
  await h.controller.checkForUpdates();
  await firstDlStarted.promise;
  expect(h.controller.stagedExtensionIds()).toEqual([]);

  const switchPromise = h.controller.selectChannel("beta");
  await switchPromise;
  // Stale download is still in flight; beta's extension run is queued behind it on extensionOpQueue.
  expect(h.calls.nshExtensionDownloads).toHaveLength(1);

  firstDl.resolve();
  await new Promise((resolve) => setTimeout(resolve, 15));

  // ext1 was recorded once on completion and beta's queued run staged ext2 without re-downloading ext1.
  expect(h.controller.stagedExtensionIds()).toEqual(["dev.dangovr.dangofbt.ext1", "dev.dangovr.dangofbt.ext2"]);
  expect(h.calls.nshExtensionDownloads.map((u) => u.id)).toEqual(["dev.dangovr.dangofbt.ext1", "dev.dangovr.dangofbt.ext2"]);
  const countAfterBuild3 = h.calls.nshExtensionDownloads.length;

  // 2. Monotonic builds: older build 2 returned by feed must NEVER re-download or downgrade staged build 3!
  extBuild = 2;
  await h.controller.checkForUpdates();
  await new Promise((resolve) => setTimeout(resolve, 15));
  expect(h.calls.nshExtensionDownloads).toHaveLength(countAfterBuild3);

  // 3. Disposal during an in-flight download of build 4 prevents post-dispose signal mutation.
  const disposeDl = deferred<void>();
  const disposeStarted = deferred<void>();
  const h2 = createHarness({
    env: {
      distribution: "windows-installed",
      runningVersion: "26.12.0",
      runningBuild: 20,
      extensionsOrigin: "https://updates.dangovr.dev/dangofbt/extensions",
    },
    nshInstalledExtensions: () => [
      { id: "dev.dangovr.dangofbt.ext3", version: "1.0.0", build: 1, api: "2.0", state: "running" },
    ],
    nshCheckForExtension: async (id) => ({ id, version: "1.0.4", build: 4, notes: null, size: 10_000 }),
    nshDownloadExtension: async () => {
      disposeStarted.resolve();
      await disposeDl.promise;
    },
  });
  await h2.controller.checkForUpdates();
  await disposeStarted.promise;
  h2.controller.dispose();
  disposeDl.resolve();
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(h2.controller.stagedExtensionIds()).toEqual([]);

  h.controller.dispose();
});

test("[M4] staged package identity survives rediscovery and failed rechecks on both mobile and desktop", async () => {
  for (const platformOs of ["android", "linux"] as const) {
    const isMobile = platformOs === "android";
    let failAll = false;
    let failPkgOnly = false;

    const h = createHarness({
      platformOs,
      desktopSelfUpdateSupported: !isMobile,
      env: {
        distribution: isMobile ? "mobile" : "standalone",
        canInstallWindowsSetup: false,
        canInstallStandalone: !isMobile,
        runningVersion: "26.12.0",
        runningBuild: 20,
      },
      shell: { version: "26.12.0", build: 20, nshVersion: "0.11.1", packages: true },
      checkAppUpdate: async (channel) => {
        if (failAll) throw new Error("network offline");
        return { status: "current", channel, version: "26.12.0", build: 20 };
      },
      nshCheckForPackage: async () => {
        if (failAll || failPkgOnly) throw new Error("package feed unreachable");
        return { version: "26.12.2", build: 22, notes: "Hotfix 22", size: 320_000 };
      },
    });

    await h.controller.checkForUpdates();
    expect(await h.controller.downloadUpdate()).toBe(true);
    expect(h.controller.phase()).toBe("ready-to-install");
    expect(h.controller.stagedPackage()).toEqual({ version: "26.12.2", build: 22, channel: "stable" });
    expect(h.controller.packageRestartDeferred()).toBe(isMobile);

    // 1. Subsequent recheck rediscovering the same (version, build) retains ready-to-install & mobile deferred flag.
    await h.controller.checkForUpdates();
    expect(h.controller.phase()).toBe("ready-to-install");
    expect(h.controller.offer()?.alreadyStaged).toBe(true);
    expect(h.controller.packageRestartDeferred()).toBe(isMobile);

    // 2. Subsequent recheck where both Shell and Package checks fail retains staged state instead of wiping it!
    failAll = true;
    await h.controller.checkForUpdates();
    expect(h.controller.phase()).toBe("ready-to-install");
    expect(h.controller.offer()?.version).toBe("26.12.2");
    expect(h.controller.offer()?.alreadyStaged).toBe(true);
    expect(h.controller.packageRestartDeferred()).toBe(isMobile);

    // 3. Subsequent recheck where Shell says up-to-date and Package feed fails transiently also retains staged state!
    failAll = false;
    failPkgOnly = true;
    await h.controller.checkForUpdates();
    expect(h.controller.phase()).toBe("ready-to-install");
    expect(h.controller.offer()?.alreadyStaged).toBe(true);
    expect(h.controller.packageRestartDeferred()).toBe(isMobile);

    h.controller.dispose();
  }
});

test("[M5] discovery errors are isolated across Shell, Package, and Extension tiers", async () => {
  let pkgResult: PackageUpdate | null = { version: "26.12.2", build: 22, notes: "Verified package", size: 280_000 };
  let failPkg = false;

  const h = createHarness({
    env: {
      distribution: "windows-installed",
      canInstallWindowsSetup: true,
      canInstallStandalone: false,
      runningVersion: "26.12.0",
      runningBuild: 20,
      extensionsOrigin: "https://updates.dangovr.dev/dangofbt/extensions",
    },
    shell: { version: "26.12.0", build: 20, nshVersion: "0.11.1", packages: true },
    checkAppUpdate: async () => {
      throw new Error("Shell feed 502 Bad Gateway");
    },
    nshCheckForPackage: async () => {
      if (failPkg) throw new Error("Package feed timeout");
      return pkgResult;
    },
    nshInstalledExtensions: () => [
      { id: "dev.dangovr.dangofbt.slimenrf", version: "1.0.0", build: 1, api: "2.0", state: "running" },
    ],
    nshCheckForExtension: async (id) => ({ id, version: "1.1.0", build: 2, notes: null, size: 12_000 }),
  });

  // 1. Shell discovery fails while Package discovery succeeds -> presents Tier 2 package cleanly!
  const offer = await h.controller.checkForUpdates();
  expect(offer?.route).toBe("package");
  expect(offer?.version).toBe("26.12.2");
  expect(offer?.build).toBe(22);
  expect(h.controller.phase()).toBe("available");
  expect(h.controller.error()).toBeNull();
  await new Promise((resolve) => setTimeout(resolve, 10));
  expect(h.controller.stagedExtensionIds()).toEqual(["dev.dangovr.dangofbt.slimenrf"]);

  // 2. Shell discovery fails and Package discovery returns null -> reports Shell error cleanly!
  pkgResult = null;
  expect(await h.controller.checkForUpdates()).toBeNull();
  expect(h.controller.phase()).toBe("failed");
  expect(h.controller.error()).toContain("Shell feed 502 Bad Gateway");

  // 3. Shell discovery fails and Package discovery also fails -> reports Shell error cleanly!
  failPkg = true;
  expect(await h.controller.checkForUpdates()).toBeNull();
  expect(h.controller.phase()).toBe("failed");
  expect(h.controller.error()).toContain("Shell feed 502 Bad Gateway");

  h.controller.dispose();
});

test("switching to an up-to-date channel preserves stagedPackage metadata and allows opening the prompt", async () => {
  const h = createHarness({
    initialChannel: "beta",
    env: {
      distribution: "standalone",
      canInstallWindowsSetup: false,
      canInstallStandalone: true,
      runningVersion: "26.12.0",
      runningBuild: 20,
      availableChannels: ["stable", "beta"],
      channelUrls: {
        stable: "https://updates.dangovr.dev/dangofbt/stable/latest.json",
        beta: "https://updates.dangovr.dev/dangofbt/beta/latest.json",
      },
    },
    shell: { version: "26.12.0", build: 20, nshVersion: "0.11.1", packages: true },
    checkAppUpdate: async (channel) => ({
      status: "current",
      channel,
      version: "26.12.0",
      build: 20,
    }),
    nshCheckForPackage: async (pkgOpts) => (
      pkgOpts?.url?.includes("/beta/")
        ? { version: "26.12.2-beta.25", build: 25, notes: "Beta 25", size: 300_000 }
        : null
    ),
  });

  await h.controller.checkForUpdates();
  expect(await h.controller.downloadUpdate()).toBe(true);
  expect(h.controller.phase()).toBe("ready-to-install");
  expect(h.controller.stagedPackage()).toEqual({ version: "26.12.2-beta.25", build: 25, channel: "beta" });

  await h.controller.selectChannel("stable");
  expect(h.controller.channel()).toBe("stable");
  expect(h.controller.phase()).toBe("up-to-date");
  expect(h.controller.offer()).toBeNull();
  expect(h.controller.stagedPackage()).toEqual({ version: "26.12.2-beta.25", build: 25, channel: "beta" });

  h.controller.openPrompt();
  expect(h.controller.promptOpen()).toBe(true);
  h.controller.dispose();
});

test("superseded extension download still commits staging record and avoids re-downloading the same build", async () => {
  const dlA = deferred<void>();
  const dlAStarted = deferred<void>();
  const downloadEvents: string[] = [];
  let extADownloads = 0;

  const h = createHarness({
    env: {
      distribution: "windows-installed",
      runningVersion: "26.12.0",
      runningBuild: 20,
      extensionsOrigin: "https://updates.dangovr.dev/dangofbt/extensions",
    },
    nshInstalledExtensions: () => [
      { id: "dev.dangovr.dangofbt.extA", version: "1.0.0", build: 1, api: "2.0", state: "running" },
      { id: "dev.dangovr.dangofbt.extB", version: "1.0.0", build: 1, api: "2.0", state: "running" },
    ],
    nshCheckForExtension: async (id) => ({ id, version: "1.2.0", build: 5, notes: null, size: 12_000 }),
    nshDownloadExtension: async (ext) => {
      downloadEvents.push(`start:${ext.id}`);
      if (ext.id === "dev.dangovr.dangofbt.extA") {
        extADownloads += 1;
        if (extADownloads === 1) {
          dlAStarted.resolve();
          await dlA.promise;
        }
      }
      downloadEvents.push(`end:${ext.id}`);
    },
  });

  // Start check #1 -> extA begins downloading.
  await h.controller.checkForUpdates();
  await dlAStarted.promise;
  expect(h.controller.stagedExtensionIds()).toEqual([]);

  // Supersede with a newer manual check while extA's download is still in flight.
  await h.controller.checkForUpdates();
  expect(downloadEvents).toEqual(["start:dev.dangovr.dangofbt.extA"]);

  // Resolving extA must record it in stagedExtensionIds before stopping the stale run,
  // and the superseding check must NOT re-download extA build 5.
  dlA.resolve();
  await new Promise((resolve) => setTimeout(resolve, 20));

  expect(h.controller.stagedExtensionIds()).toEqual(["dev.dangovr.dangofbt.extA", "dev.dangovr.dangofbt.extB"]);
  expect(extADownloads).toBe(1);
  expect(h.calls.nshExtensionDownloads.map((u) => u.id)).toEqual([
    "dev.dangovr.dangofbt.extA",
    "dev.dangovr.dangofbt.extB",
  ]);

  // Another check for the same builds downloads nothing.
  await h.controller.checkForUpdates();
  await new Promise((resolve) => setTimeout(resolve, 15));
  expect(h.calls.nshExtensionDownloads).toHaveLength(2);
  h.controller.dispose();
});

test("package restart fails closed when activity-blocker discovery fails and succeeds on retry once recovered", async () => {
  let blockerMode: "throw" | "null" | "idle" = "idle";
  const h = createHarness({
    platformOs: "linux",
    env: {
      distribution: "standalone",
      canInstallWindowsSetup: false,
      canInstallStandalone: true,
      runningVersion: "26.12.0",
      runningBuild: 20,
    },
    shell: { version: "26.12.0", build: 20, nshVersion: "0.11.1", packages: true },
    appUpdateActivityBlockers: () => {
      if (blockerMode === "throw") throw new Error("activity blocker probe failed");
      if (blockerMode === "null") return null;
      return makeBlockers();
    },
    checkAppUpdate: async (channel) => ({ status: "current", channel, version: "26.12.0", build: 20 }),
    nshCheckForPackage: async () => ({ version: "26.12.2", build: 22, notes: "Hotfix", size: 200_000 }),
  });

  await h.controller.checkForUpdates();
  expect(await h.controller.downloadUpdate()).toBe(true);
  expect(h.controller.phase()).toBe("ready-to-install");
  expect(h.controller.stagedPackage()).toEqual({ version: "26.12.2", build: 22, channel: "stable" });

  // Throwing from appUpdateActivityBlockers() must block package restart, surface the error, and keep stagedPackage intact.
  blockerMode = "throw";
  expect(await h.controller.requestInstallAndRestart()).toBe(false);
  expect(h.calls.nshPackageRestarts).toBe(0);
  expect(h.calls.setPreferences).toEqual([]);
  expect(h.controller.phase()).toBe("failed");
  expect(h.controller.error()).toContain("activity blocker probe failed");
  expect(h.controller.stagedPackage()).toEqual({ version: "26.12.2", build: 22, channel: "stable" });

  // Non-object / null blocker snapshot also fails closed on retry.
  blockerMode = "null";
  await h.controller.retry();
  expect(h.calls.nshPackageRestarts).toBe(0);
  expect(h.controller.phase()).toBe("failed");
  expect(h.controller.error()).toContain("Unable to check active tracking tasks");
  expect(h.controller.stagedPackage()).toEqual({ version: "26.12.2", build: 22, channel: "stable" });

  // Once blockers recover, retry restarts cleanly into the staged package!
  blockerMode = "idle";
  await h.controller.retry();
  expect(h.calls.nshPackageRestarts).toBe(1);
  expect(h.controller.phase()).toBe("installing");
  expect(h.controller.error()).toBeNull();
  expect(h.calls.setPreferences).toEqual([
    { key: "pendingAppUpdate", value: { version: "26.12.2", channel: "stable" } },
  ]);
  h.controller.dispose();
});

test("promoting an in-flight background check to manual still stages extensions when app discovery fails", async () => {
  let activeCheckDef = deferred<unknown>();
  const h = createHarness({
    initialAutoCheck: false,
    env: {
      distribution: "windows-installed",
      runningVersion: "26.12.0",
      runningBuild: 20,
      extensionsOrigin: "https://updates.dangovr.dev/dangofbt/extensions",
    },
    checkAppUpdate: () => activeCheckDef.promise,
    nshInstalledExtensions: () => [
      { id: "dev.dangovr.dangofbt.slimenrf", version: "1.0.0", build: 1, api: "2.0", state: "running" },
    ],
    nshCheckForExtension: async (id) => ({ id, version: "1.1.0", build: 2, notes: null, size: 24_000 }),
  });

  // Unpromoted background check with autoCheckUpdates: false skips staging when app discovery fails.
  const quietBg = h.controller.checkForUpdates({ background: true });
  activeCheckDef.reject(new Error("shell feed offline"));
  await quietBg;
  await new Promise((resolve) => setTimeout(resolve, 15));
  expect(h.calls.nshExtensionChecks).toHaveLength(1);
  expect(h.calls.nshExtensionDownloads).toEqual([]);
  expect(h.controller.stagedExtensionIds()).toEqual([]);

  // Promoted background -> manual check MUST stage extensions even when app discovery fails!
  activeCheckDef = deferred<unknown>();
  const bgCheck = h.controller.checkForUpdates({ background: true });
  const manualCheck = h.controller.checkForUpdates();
  expect(h.controller.phase()).toBe("checking");

  activeCheckDef.reject(new Error("shell feed 503"));
  await Promise.all([bgCheck, manualCheck]);
  expect(h.controller.phase()).toBe("failed");

  await new Promise((resolve) => setTimeout(resolve, 15));
  expect(h.calls.nshExtensionDownloads.map((u) => u.id)).toEqual(["dev.dangovr.dangofbt.slimenrf"]);
  expect(h.controller.stagedExtensionIds()).toEqual(["dev.dangovr.dangofbt.slimenrf"]);
  h.controller.dispose();
});

test("Tier 1 Extension OTA discovers and stages not-yet-installed official extensions via candidateOfficialExtensionIds, deduplicates installed IDs, and skips excluded IDs", async () => {
  // 1. Empty installedExtensions() + candidateOfficialExtensionIds discovers & stages both official extensions.
  const h1 = createHarness({
    initialLocale: "ja",
    env: {
      distribution: "windows-installed",
      runningVersion: "26.12.0",
      runningBuild: 20,
      extensionsOrigin: "https://updates.dangovr.dev/dangofbt/extensions",
    },
    nshInstalledExtensions: () => [],
    candidateOfficialExtensionIds: () => [
      "dev.dangovr.dangofbt.slimenrf",
      "dev.dangovr.dangofbt.slimenrf.devtools",
    ],
    nshCheckForExtension: async (id) => ({
      id,
      version: "1.0.0",
      build: 1,
      notes: `Initial ${id}`,
      size: 28_000,
    }),
  });

  await h1.controller.checkForUpdates();
  await new Promise((resolve) => setTimeout(resolve, 15));
  expect(h1.calls.nshExtensionChecks).toEqual([
    {
      id: "dev.dangovr.dangofbt.slimenrf",
      options: {
        url: "https://updates.dangovr.dev/dangofbt/extensions/dev.dangovr.dangofbt.slimenrf/latest.json",
        locale: "ja",
      },
    },
    {
      id: "dev.dangovr.dangofbt.slimenrf.devtools",
      options: {
        url: "https://updates.dangovr.dev/dangofbt/extensions/dev.dangovr.dangofbt.slimenrf.devtools/latest.json",
        locale: "ja",
      },
    },
  ]);
  expect(h1.controller.extensionUpdates().map((u) => u.id)).toEqual([
    "dev.dangovr.dangofbt.slimenrf",
    "dev.dangovr.dangofbt.slimenrf.devtools",
  ]);
  expect(h1.calls.nshExtensionDownloads.map((u) => u.id)).toEqual([
    "dev.dangovr.dangofbt.slimenrf",
    "dev.dangovr.dangofbt.slimenrf.devtools",
  ]);
  expect(h1.controller.stagedExtensionIds()).toEqual([
    "dev.dangovr.dangofbt.slimenrf",
    "dev.dangovr.dangofbt.slimenrf.devtools",
  ]);
  h1.controller.dispose();

  // 2. Deduplicates when an official ID is already in installedExtensions() and preserves order.
  const h2 = createHarness({
    env: {
      distribution: "windows-installed",
      runningVersion: "26.12.0",
      runningBuild: 20,
      extensionsOrigin: "https://updates.dangovr.dev/dangofbt/extensions",
    },
    nshInstalledExtensions: () => [
      { id: "dev.dangovr.dangofbt.slimenrf", version: "1.0.0", build: 1, api: "2.0", state: "running" },
      { id: "com.thirdparty.extra", version: "1.0.0", build: 1, api: "2.0", state: "running" },
    ],
    candidateOfficialExtensionIds: async () => [
      "dev.dangovr.dangofbt.slimenrf",
      "dev.dangovr.dangofbt.slimenrf.devtools",
      "../malicious",
    ],
    nshCheckForExtension: async (id) => ({
      id,
      version: "1.1.0",
      build: 2,
      notes: null,
      size: 16_000,
    }),
  });

  await h2.controller.checkForUpdates();
  await new Promise((resolve) => setTimeout(resolve, 15));
  expect(h2.calls.nshExtensionChecks.map((entry) => entry.id)).toEqual([
    "dev.dangovr.dangofbt.slimenrf",
    "com.thirdparty.extra",
    "dev.dangovr.dangofbt.slimenrf.devtools",
  ]);
  expect(h2.controller.stagedExtensionIds()).toEqual([
    "dev.dangovr.dangofbt.slimenrf",
    "com.thirdparty.extra",
    "dev.dangovr.dangofbt.slimenrf.devtools",
  ]);
  h2.controller.dispose();

  // 3. Skips IDs excluded by candidateOfficialExtensionIds (e.g. disabled or user-uninstalled).
  const h3 = createHarness({
    env: {
      distribution: "windows-installed",
      runningVersion: "26.12.0",
      runningBuild: 20,
      extensionsOrigin: "https://updates.dangovr.dev/dangofbt/extensions",
    },
    nshInstalledExtensions: () => [],
    candidateOfficialExtensionIds: async () => ["dev.dangovr.dangofbt.slimenrf"],
    nshCheckForExtension: async (id) => ({
      id,
      version: "1.0.0",
      build: 1,
      notes: null,
      size: 16_000,
    }),
  });

  await h3.controller.checkForUpdates();
  await new Promise((resolve) => setTimeout(resolve, 15));
  expect(h3.calls.nshExtensionChecks.map((entry) => entry.id)).toEqual(["dev.dangovr.dangofbt.slimenrf"]);
  expect(h3.controller.stagedExtensionIds()).toEqual(["dev.dangovr.dangofbt.slimenrf"]);
  h3.controller.dispose();
});

test("isExtensionUpdateEligible blocks mid-session disabled/uninstalled extensions before check, before downloadExtension, and fails closed on errors", async () => {
  // 1. Mid-session disable/uninstall BEFORE check: IDs remain in launch-time installedExtensions()
  // snapshot, yet authoritative eligibility filter excludes both official and third-party IDs.
  const eligibleBefore = new Set(["dev.dangovr.dangofbt.slimenrf.devtools", "com.thirdparty.active"]);
  const h1 = createHarness({
    env: {
      distribution: "windows-installed",
      runningVersion: "26.12.0",
      runningBuild: 20,
      extensionsOrigin: "https://updates.dangovr.dev/dangofbt/extensions",
    },
    nshInstalledExtensions: () => [
      { id: "dev.dangovr.dangofbt.slimenrf", version: "1.0.0", build: 1, api: "2.0", state: "running" },
      { id: "com.thirdparty.removed", version: "1.0.0", build: 1, api: "2.0", state: "running" },
      { id: "com.thirdparty.active", version: "1.0.0", build: 1, api: "2.0", state: "running" },
    ],
    candidateOfficialExtensionIds: () => [
      "dev.dangovr.dangofbt.slimenrf",
      "dev.dangovr.dangofbt.slimenrf.devtools",
    ],
    isExtensionUpdateEligible: async (id) => eligibleBefore.has(id),
    nshCheckForExtension: async (id) => ({
      id,
      version: "1.1.0",
      build: 2,
      notes: null,
      size: 16_000,
    }),
  });

  await h1.controller.checkForUpdates();
  await new Promise((resolve) => setTimeout(resolve, 15));
  expect(h1.calls.nshExtensionChecks.map((entry) => entry.id)).toEqual([
    "com.thirdparty.active",
    "dev.dangovr.dangofbt.slimenrf.devtools",
  ]);
  expect(h1.calls.nshExtensionDownloads.map((entry) => entry.id)).toEqual([
    "com.thirdparty.active",
    "dev.dangovr.dangofbt.slimenrf.devtools",
  ]);
  expect(h1.controller.stagedExtensionIds()).toEqual([
    "com.thirdparty.active",
    "dev.dangovr.dangofbt.slimenrf.devtools",
  ]);
  h1.controller.dispose();

  // 2. Mid-session disable/uninstall DURING network check (before downloadExtension):
  // pre-download recheck cancels staging and removes the cancelled entry from extensionUpdates().
  const eligibleMidFlight = new Set(["dev.dangovr.dangofbt.slimenrf", "com.thirdparty.keep"]);
  const h2 = createHarness({
    env: {
      distribution: "windows-installed",
      runningVersion: "26.12.0",
      runningBuild: 20,
      extensionsOrigin: "https://updates.dangovr.dev/dangofbt/extensions",
    },
    nshInstalledExtensions: () => [
      { id: "dev.dangovr.dangofbt.slimenrf", version: "1.0.0", build: 1, api: "2.0", state: "running" },
      { id: "com.thirdparty.keep", version: "1.0.0", build: 1, api: "2.0", state: "running" },
    ],
    isExtensionUpdateEligible: async (id) => eligibleMidFlight.has(id),
    nshCheckForExtension: async (id) => {
      if (id === "dev.dangovr.dangofbt.slimenrf") {
        // Simulate user disabling/uninstalling while latest.json fetch was in flight.
        eligibleMidFlight.delete("dev.dangovr.dangofbt.slimenrf");
      }
      return {
        id,
        version: "1.1.0",
        build: 2,
        notes: null,
        size: 16_000,
      };
    },
  });

  await h2.controller.checkForUpdates();
  await new Promise((resolve) => setTimeout(resolve, 15));
  expect(h2.calls.nshExtensionChecks.map((entry) => entry.id)).toEqual([
    "dev.dangovr.dangofbt.slimenrf",
    "com.thirdparty.keep",
  ]);
  expect(h2.calls.nshExtensionDownloads.map((entry) => entry.id)).toEqual(["com.thirdparty.keep"]);
  expect(h2.controller.stagedExtensionIds()).toEqual(["com.thirdparty.keep"]);
  expect(h2.controller.extensionUpdates().map((entry) => entry.id)).toEqual(["com.thirdparty.keep"]);
  h2.controller.dispose();

  // 3. Rejecting eligibility predicate (e.g. listDisabledExtensions failed) fails closed even
  // for extensions already present in installedExtensions().
  const h3 = createHarness({
    env: {
      distribution: "windows-installed",
      runningVersion: "26.12.0",
      runningBuild: 20,
      extensionsOrigin: "https://updates.dangovr.dev/dangofbt/extensions",
    },
    nshInstalledExtensions: () => [
      { id: "dev.dangovr.dangofbt.slimenrf", version: "1.0.0", build: 1, api: "2.0", state: "running" },
      { id: "com.thirdparty.extra", version: "1.0.0", build: 1, api: "2.0", state: "running" },
    ],
    isExtensionUpdateEligible: async () => {
      throw new Error("listDisabledExtensions permission denied");
    },
    nshCheckForExtension: async (id) => ({
      id,
      version: "1.1.0",
      build: 2,
      notes: null,
      size: 16_000,
    }),
  });

  await h3.controller.checkForUpdates();
  await new Promise((resolve) => setTimeout(resolve, 15));
  expect(h3.calls.nshExtensionChecks).toEqual([]);
  expect(h3.calls.nshExtensionDownloads).toEqual([]);
  expect(h3.controller.stagedExtensionIds()).toEqual([]);
  h3.controller.dispose();
});

test("in-flight extension download coordinates via waitForExtensionDownload and skips staging if eligibility flips mid-download", async () => {
  const eligible = new Set(["dev.dangovr.dangofbt.slimenrf", "com.thirdparty.keep"]);
  const slimenrfDlStarted = deferred<void>();
  const slimenrfDlDone = deferred<void>();
  const keepDlDone = deferred<void>();
  const keepDlStarted = deferred<void>();

  const h = createHarness({
    env: {
      distribution: "windows-installed",
      runningVersion: "26.12.0",
      runningBuild: 20,
      extensionsOrigin: "https://updates.dangovr.dev/dangofbt/extensions",
    },
    nshInstalledExtensions: () => [
      { id: "dev.dangovr.dangofbt.slimenrf", version: "1.0.0", build: 1, api: "2.0", state: "running" },
      { id: "com.thirdparty.keep", version: "1.0.0", build: 1, api: "2.0", state: "running" },
    ],
    isExtensionUpdateEligible: async (id) => eligible.has(id),
    nshCheckForExtension: async (id) => ({
      id,
      version: "1.1.0",
      build: 2,
      notes: null,
      size: 16_000,
    }),
    nshDownloadExtension: async (extUpdate) => {
      if (extUpdate.id === "dev.dangovr.dangofbt.slimenrf") {
        slimenrfDlStarted.resolve();
        await slimenrfDlDone.promise;
        return;
      }
      keepDlStarted.resolve();
      await keepDlDone.promise;
    },
  });

  // Non-in-flight ID resolves immediately.
  await h.controller.waitForExtensionDownload("dev.dangovr.dangofbt.slimenrf");

  await h.controller.checkForUpdates();
  await slimenrfDlStarted.promise;

  // User starts disabling/uninstalling while downloadExtension is in flight.
  let waitSettled = false;
  const waitP = h.controller.waitForExtensionDownload("dev.dangovr.dangofbt.slimenrf").then(() => {
    waitSettled = true;
  });
  await Promise.resolve();
  expect(waitSettled).toBe(false);

  // Flip eligibility to false before the in-flight download finishes.
  eligible.delete("dev.dangovr.dangofbt.slimenrf");
  slimenrfDlDone.resolve();
  await waitP;
  expect(waitSettled).toBe(true);

  // Post-download recheck MUST NOT record the now-ineligible extension as staged
  // and MUST remove it from extensionUpdates().
  expect(h.controller.stagedExtensionIds()).toEqual([]);
  expect(h.controller.extensionUpdates().map((u) => u.id)).toEqual(["com.thirdparty.keep"]);

  // The second eligible extension proceeds cleanly and rejects without failing waitForExtensionDownload.
  await keepDlStarted.promise;
  const waitKeep = h.controller.waitForExtensionDownload("com.thirdparty.keep");
  keepDlDone.reject(new Error("network drop"));
  await waitKeep;
  expect(h.controller.stagedExtensionIds()).toEqual([]);
  h.controller.dispose();
});

test("per-candidate eligibility check runs right before each checkForExtension so mid-loop ineligibility skips candidate B", async () => {
  const eligible = new Set(["dev.dangovr.dangofbt.slimenrf", "com.thirdparty.b"]);
  const checkAStarted = deferred<void>();
  const checkADone = deferred<ExtensionUpdate | null>();

  const h = createHarness({
    env: {
      distribution: "windows-installed",
      runningVersion: "26.12.0",
      runningBuild: 20,
      extensionsOrigin: "https://updates.dangovr.dev/dangofbt/extensions",
    },
    nshInstalledExtensions: () => [
      { id: "dev.dangovr.dangofbt.slimenrf", version: "1.0.0", build: 1, api: "2.0", state: "running" },
      { id: "com.thirdparty.b", version: "1.0.0", build: 1, api: "2.0", state: "running" },
    ],
    isExtensionUpdateEligible: async (id) => eligible.has(id),
    nshCheckForExtension: async (id) => {
      if (id === "dev.dangovr.dangofbt.slimenrf") {
        checkAStarted.resolve();
        return await checkADone.promise;
      }
      return { id, version: "1.1.0", build: 2, notes: null, size: 12_000 };
    },
  });

  await h.controller.checkForUpdates();
  await checkAStarted.promise;

  // Candidate B becomes ineligible while candidate A's checkForExtension is still pending.
  eligible.delete("com.thirdparty.b");
  checkADone.resolve({
    id: "dev.dangovr.dangofbt.slimenrf",
    version: "1.1.0",
    build: 2,
    notes: null,
    size: 16_000,
  });

  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(h.calls.nshExtensionChecks.map((entry) => entry.id)).toEqual(["dev.dangovr.dangofbt.slimenrf"]);
  expect(h.calls.nshExtensionDownloads.map((entry) => entry.id)).toEqual(["dev.dangovr.dangofbt.slimenrf"]);
  expect(h.controller.stagedExtensionIds()).toEqual(["dev.dangovr.dangofbt.slimenrf"]);
  h.controller.dispose();
});

test("createExtensionUpdateEligibilityCheck fails closed on corrupt or throwing Storage for both official and third-party extensions", async () => {
  const installed = [
    { id: "dev.dangovr.dangofbt.slimenrf" },
    { id: "com.thirdparty.extra" },
  ];

  // 1. Corrupt JSON in Storage fails closed for BOTH official and third-party extensions.
  const corruptStorage: StorageLike = {
    getItem: async (key) => (key === UNINSTALLED_OFFICIAL_EXTENSIONS_STORAGE_KEY ? "{corrupt-json" : null),
    setItem: async () => {},
  };
  const corruptCheck = createExtensionUpdateEligibilityCheck({
    readDisabledExtensionIds: async () => new Set(),
    readLiveInstalledExtensions: () => installed,
    storage: corruptStorage,
  });
  expect(await corruptCheck("dev.dangovr.dangofbt.slimenrf")).toBe(false);
  expect(await corruptCheck("dev.dangovr.dangofbt.slimenrf.devtools")).toBe(false);
  expect(await corruptCheck("com.thirdparty.extra")).toBe(false);

  // 2. Throwing Storage.getItem fails closed for BOTH official and third-party extensions,
  // including when wired into createAppUpdateController.
  const failingStorage: StorageLike = {
    getItem: async () => { throw new Error("storage IO error"); },
    setItem: async () => {},
  };
  const failingCheck = createExtensionUpdateEligibilityCheck({
    readDisabledExtensionIds: async () => new Set(),
    readLiveInstalledExtensions: () => installed,
    storage: failingStorage,
  });
  expect(await failingCheck("dev.dangovr.dangofbt.slimenrf")).toBe(false);
  expect(await failingCheck("com.thirdparty.extra")).toBe(false);

  const h = createHarness({
    env: {
      distribution: "windows-installed",
      runningVersion: "26.12.0",
      runningBuild: 20,
      extensionsOrigin: "https://updates.dangovr.dev/dangofbt/extensions",
    },
    nshInstalledExtensions: () => [
      { id: "dev.dangovr.dangofbt.slimenrf", version: "1.0.0", build: 1, api: "2.0", state: "running" },
      { id: "com.thirdparty.extra", version: "1.0.0", build: 1, api: "2.0", state: "running" },
    ],
    isExtensionUpdateEligible: failingCheck,
    nshCheckForExtension: async (id) => ({
      id,
      version: "1.1.0",
      build: 2,
      notes: null,
      size: 16_000,
    }),
  });
  await h.controller.checkForUpdates();
  await new Promise((resolve) => setTimeout(resolve, 15));
  expect(h.calls.nshExtensionChecks).toEqual([]);
  expect(h.calls.nshExtensionDownloads).toEqual([]);
  h.controller.dispose();

  // 3. Valid Storage applies explicit-uninstall membership check only to official dev.dangovr.* IDs
  // while keeping installed third-party extensions and non-uninstalled official extensions eligible.
  const validStorage: StorageLike = {
    getItem: async (key) => (
      key === UNINSTALLED_OFFICIAL_EXTENSIONS_STORAGE_KEY
        ? JSON.stringify(["dev.dangovr.dangofbt.slimenrf"])
        : null
    ),
    setItem: async () => {},
  };
  const pendingRemovals = new Set<string>();
  const validCheck = createExtensionUpdateEligibilityCheck({
    isPendingRemoval: (id) => pendingRemovals.has(id),
    readDisabledExtensionIds: async () => new Set(),
    readLiveInstalledExtensions: () => installed,
    storage: validStorage,
  });
  expect(await validCheck("dev.dangovr.dangofbt.slimenrf")).toBe(false);
  expect(await validCheck("dev.dangovr.dangofbt.slimenrf.devtools")).toBe(true);
  expect(await validCheck("com.thirdparty.extra")).toBe(true);
  expect(await validCheck("com.thirdparty.notinstalled")).toBe(false);

  // Pending disable/uninstall immediately marks the extension ineligible.
  pendingRemovals.add("com.thirdparty.extra");
  expect(await validCheck("com.thirdparty.extra")).toBe(false);
});

test("legacy beta/stable manifests without build or commitSha respect SemVer precedence against running and staged packages", async () => {
  // 1. Running newer stable package (26.12.2) over Shell 26.12.0 suppresses older legacy shell offer (26.12.1, build: null).
  const runningNewerStable = createHarness({
    initialChannel: "stable",
    env: {
      distribution: "windows-installed",
      canInstallWindowsSetup: true,
      canInstallStandalone: false,
      runningVersion: "26.12.0",
      runningBuild: 24,
      availableChannels: ["stable", "beta"],
    },
    shell: { version: "26.12.0", build: 24, nshVersion: "0.11.1", packages: true },
    runningPackage: { version: "26.12.2", build: 26 },
    checkAppUpdate: async (channel) => ({
      status: "newer",
      channel,
      version: "26.12.1",
      build: null,
      commitSha: null,
      assetUrl: "https://updates.dangovr.dev/setup-26.12.1.exe",
      setup: {
        offerId: 31,
        channel,
        version: "26.12.1",
        notes: "Legacy 26.12.1",
        size: 10_000_000,
        sha256: "b".repeat(64),
        alreadyStaged: false,
      },
    }),
    nshCheckForPackage: async () => null,
  });
  expect(await runningNewerStable.controller.checkForUpdates()).toBeNull();
  expect(runningNewerStable.controller.phase()).toBe("up-to-date");
  expect(runningNewerStable.controller.offer()).toBeNull();
  runningNewerStable.controller.dispose();

  // 2. Stable Shell running Beta Package 26.12.1-beta.2 suppresses older legacy Beta shell switch (26.12.1-beta.1, build: null).
  const runningNewerBeta = createHarness({
    initialChannel: "beta",
    env: {
      distribution: "windows-installed",
      canInstallWindowsSetup: true,
      canInstallStandalone: false,
      runningVersion: "26.12.0",
      runningBuild: 24,
      availableChannels: ["stable", "beta"],
    },
    shell: { version: "26.12.0", build: 24, nshVersion: "0.11.1", packages: true },
    runningPackage: { version: "26.12.1-beta.2", build: 26 },
    checkAppUpdate: async (channel) => ({
      status: "switch",
      channel,
      version: "26.12.1-beta.1",
      build: null,
      commitSha: null,
      assetUrl: "https://updates.dangovr.dev/setup-beta1.exe",
      setup: {
        offerId: 32,
        channel,
        version: "26.12.1-beta.1",
        notes: "Older legacy beta",
        size: 10_000_000,
        sha256: "c".repeat(64),
        alreadyStaged: false,
      },
    }),
    nshCheckForPackage: async () => null,
  });
  expect(await runningNewerBeta.controller.checkForUpdates()).toBeNull();
  expect(runningNewerBeta.controller.phase()).toBe("up-to-date");
  runningNewerBeta.controller.dispose();

  // 3. Older legacy Shell (26.12.1, build: null) must NOT preempt a newer available Package (26.12.2)
  //    nor overwrite an already-staged Package (26.12.2) when package feed transiently fails.
  let pkgCheckMode: "available" | "fail" = "available";
  let shellVersion = "26.12.1";
  const pkgPriority = createHarness({
    initialChannel: "stable",
    env: {
      distribution: "windows-installed",
      canInstallWindowsSetup: true,
      canInstallStandalone: false,
      runningVersion: "26.12.0",
      runningBuild: 24,
      availableChannels: ["stable", "beta"],
    },
    shell: { version: "26.12.0", build: 24, nshVersion: "0.11.1", packages: true },
    checkAppUpdate: async (channel) => ({
      status: "newer",
      channel,
      version: shellVersion,
      build: null,
      commitSha: null,
      assetUrl: `https://updates.dangovr.dev/setup-${shellVersion}.exe`,
      setup: {
        offerId: 33,
        channel,
        version: shellVersion,
        notes: `Legacy ${shellVersion}`,
        size: 10_000_000,
        sha256: "d".repeat(64),
        alreadyStaged: false,
      },
    }),
    nshCheckForPackage: async () => {
      if (pkgCheckMode === "fail") {
        throw new Error("transient package feed error");
      }
      return {
        version: "26.12.2",
        build: 26,
        notes: "Newer package 26.12.2",
        size: 250_000,
      };
    },
  });

  const pkgOffer = await pkgPriority.controller.checkForUpdates();
  expect(pkgOffer?.route).toBe("package");
  expect(pkgOffer?.version).toBe("26.12.2");

  // Stage the 26.12.2 package, then recheck while package feed fails: staged 26.12.2 must remain ready-to-install.
  expect(await pkgPriority.controller.downloadUpdate()).toBe(true);
  expect(pkgPriority.controller.phase()).toBe("ready-to-install");
  pkgCheckMode = "fail";
  const rechecked = await pkgPriority.controller.checkForUpdates();
  expect(pkgPriority.controller.phase()).toBe("ready-to-install");
  expect(rechecked?.route).toBe("package");
  expect(rechecked?.version).toBe("26.12.2");

  // A strictly newer legacy Shell (26.12.3, build: null) DOES preempt the older staged 26.12.2 package.
  shellVersion = "26.12.3";
  const newerShell = await pkgPriority.controller.checkForUpdates();
  expect(pkgPriority.controller.phase()).toBe("available");
  expect(newerShell?.route).toBe("windows-setup");
  expect(newerShell?.version).toBe("26.12.3");
  expect(newerShell?.build).toBeNull();
  expect(newerShell?.commitSha).toBeNull();
  pkgPriority.controller.dispose();

  // 4. Beta channel mirroring Stable (both "newer" 26.12.1 and "current" 26.12.0) while running newer Stable Package 26.12.2
  //    must treat mirrored Stable as same-channel (not a switch) and suppress to up-to-date.
  let mirroredShellResponse: Record<string, unknown> = {
    status: "newer",
    channel: "beta",
    version: "26.12.1",
    build: null,
    commitSha: null,
    assetUrl: "https://updates.dangovr.dev/setup-26.12.1.exe",
    setup: {
      offerId: 34,
      channel: "beta",
      version: "26.12.1",
      notes: "Mirrored legacy 26.12.1",
      size: 10_000_000,
      sha256: "e".repeat(64),
      alreadyStaged: false,
    },
  };
  const mirroredStable = createHarness({
    initialChannel: "beta",
    env: {
      distribution: "windows-installed",
      canInstallWindowsSetup: true,
      canInstallStandalone: false,
      runningVersion: "26.12.0",
      runningBuild: 24,
      availableChannels: ["stable", "beta"],
    },
    shell: { version: "26.12.0", build: 24, nshVersion: "0.11.1", packages: true },
    runningPackage: { version: "26.12.2", build: 26 },
    checkAppUpdate: async () => mirroredShellResponse,
    nshCheckForPackage: async () => null,
  });
  expect(await mirroredStable.controller.checkForUpdates()).toBeNull();
  expect(mirroredStable.controller.phase()).toBe("up-to-date");

  mirroredShellResponse = {
    status: "current",
    channel: "beta",
    version: "26.12.0",
    build: null,
    commitSha: null,
    assetUrl: "https://updates.dangovr.dev/setup-26.12.0.exe",
  };
  expect(await mirroredStable.controller.checkForUpdates()).toBeNull();
  expect(mirroredStable.controller.phase()).toBe("up-to-date");
  mirroredStable.controller.dispose();
});

test("serializes nsh/updater Kind::Update operations across package and extension OTA without blocking restart", async () => {
  // Mirrors nsh-core's Found state machine: any check or update call while Kind::Update is active rejects.
  let activeUpdateKind: "update" | null = null;
  const events: string[] = [];

  const ext1DownloadStarted = deferred<void>();
  const ext1DownloadGate = deferred<void>();
  const ext2DownloadStarted = deferred<void>();
  const ext2DownloadGate = deferred<void>();
  const pkgDownloadGate = deferred<void>();

  const enterCheck = (label: string) => {
    if (activeUpdateKind === "update") {
      throw new Error("an update operation is already in progress");
    }
    events.push(`start:${label}`);
  };
  const leaveCheck = (label: string) => {
    events.push(`end:${label}`);
  };
  const enterUpdate = (label: string) => {
    if (activeUpdateKind === "update") {
      throw new Error("an update operation is already in progress");
    }
    activeUpdateKind = "update";
    events.push(`start:${label}`);
  };
  const leaveUpdate = (label: string) => {
    activeUpdateKind = null;
    events.push(`end:${label}`);
  };

  const h = createHarness({
    initialChannel: "stable",
    env: {
      distribution: "windows-installed",
      canInstallWindowsSetup: true,
      canInstallStandalone: false,
      runningVersion: "27.1.0",
      runningBuild: 26,
      availableChannels: ["stable", "beta", "nightly"],
      extensionsOrigin: "https://updates.dangovr.dev/dangofbt/extensions",
    },
    shell: { version: "27.1.0", build: 26, nshVersion: "0.12.0", packages: true },
    checkAppUpdate: async () => ({
      status: "newer",
      channel: "stable",
      version: "27.1.1",
      build: 28,
      commitSha: "a".repeat(40),
      assetUrl: "https://updates.dangovr.dev/setup-27.1.1.exe",
      setup: {
        offerId: 77,
        channel: "stable",
        version: "27.1.1",
        notes: "27.1.1",
        size: 10_000_000,
        sha256: "f".repeat(64),
        alreadyStaged: false,
      },
    }),
    nshInstalledExtensions: () => [
      { id: "dev.dangovr.dangofbt.slimenrf", version: "27.1.0", build: 26, api: "2.0", state: "running" },
      { id: "dev.dangovr.dangofbt.slimenrf.devtools", version: "27.1.0", build: 26, api: "2.0", state: "running" },
    ],
    nshCheckForPackage: async () => {
      enterCheck("checkPkg");
      try {
        await Promise.resolve();
        return { version: "27.1.1", build: 28, notes: "Fast OTA 27.1.1", size: 120_000 };
      } finally {
        leaveCheck("checkPkg");
      }
    },
    nshDownloadPackage: async (onProgress) => {
      enterUpdate("downloadPkg");
      try {
        onProgress?.({ received: 60_000, total: 120_000 });
        await pkgDownloadGate.promise;
        onProgress?.({ received: 120_000, total: 120_000 });
      } finally {
        leaveUpdate("downloadPkg");
      }
    },
    nshCheckForExtension: async (id) => {
      enterCheck(`checkExt:${id}`);
      try {
        await Promise.resolve();
        return { id, version: "27.1.1", build: 28, notes: null, size: 80_000 };
      } finally {
        leaveCheck(`checkExt:${id}`);
      }
    },
    nshDownloadExtension: async (ext) => {
      enterUpdate(`downloadExt:${ext.id}`);
      if (ext.id === "dev.dangovr.dangofbt.slimenrf") {
        ext1DownloadStarted.resolve();
        try {
          await ext1DownloadGate.promise;
        } finally {
          leaveUpdate(`downloadExt:${ext.id}`);
        }
      } else {
        ext2DownloadStarted.resolve();
        try {
          await ext2DownloadGate.promise;
        } finally {
          leaveUpdate(`downloadExt:${ext.id}`);
        }
      }
    },
    nshRestartToPackage: async () => {
      enterUpdate("restartToPackage");
      try {
        await Promise.resolve();
      } finally {
        leaveUpdate("restartToPackage");
      }
    },
  });

  const offer = await h.controller.checkForUpdates();
  expect(offer?.route).toBe("package");

  // 1. While ext1 download holds Kind::Update, downloadUpdate() queues cleanly behind it.
  await ext1DownloadStarted.promise;
  const downloadPromise = h.controller.downloadUpdate();
  await Promise.resolve();

  ext1DownloadGate.resolve();
  pkgDownloadGate.resolve();
  expect(await downloadPromise).toBe(true);
  expect(h.controller.phase()).toBe("ready-to-install");
  expect(h.controller.error()).toBeNull();

  // 2. While ext2 download holds Kind::Update, requestInstallAndRestart() waits for ext2
  //    to finish instead of colliding with nsh-core's Found lock.
  await ext2DownloadStarted.promise;
  const restartPromise = h.controller.requestInstallAndRestart();
  await Promise.resolve();
  expect(h.calls.nshPackageRestarts).toBe(0);

  ext2DownloadGate.resolve();
  expect(await restartPromise).toBe(true);
  expect(h.calls.nshPackageRestarts).toBe(1);
  expect(h.controller.stagedExtensionIds()).toEqual([
    "dev.dangovr.dangofbt.slimenrf",
    "dev.dangovr.dangofbt.slimenrf.devtools",
  ]);
  expect(events.indexOf("end:downloadExt:dev.dangovr.dangofbt.slimenrf")).toBeLessThan(
    events.indexOf("start:checkPkg", 1),
  );
  expect(events.indexOf("end:downloadExt:dev.dangovr.dangofbt.slimenrf.devtools")).toBeLessThan(
    events.indexOf("start:restartToPackage"),
  );
  h.controller.dispose();
});
