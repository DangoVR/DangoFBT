import { signal } from "nsh";
import { expect, test } from "nsh/test";
import type { ShellInfo, UpdateCheckOptions } from "nsh/updater";
import { getPlatformCapabilities, isDesktopSelfUpdateSupported } from "../lib/platformCapabilities";
import {
  AUTO_UPDATE_COOLDOWN_MS,
  autoUpdateCooldownMsForChannel,
  canDeferSteamVrDriverForRoute,
  createAppUpdateController,
  formatByteCount,
  type AppUpdateActivityBlockers,
  type AppUpdateEnvironment,
  type NativeUpdaterSessionAdapter,
  type NshUpdaterAdapter,
  type OpenUrlOutcome,
  type UpdateChannel,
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
  desktopSelfUpdateSupported?: boolean;
  platformOs?: string;
  initialChannel?: UpdateChannel;
  initialAutoCheck?: boolean;
  initialLastCheckAt?: number;
  initialLocale?: string;
  nowMs?: number;
  blockers?: Partial<AppUpdateActivityBlockers>;
  checkWindowsSetupUpdate?: NativeUpdaterSessionAdapter["checkWindowsSetupUpdate"];
  downloadWindowsSetupUpdate?: NativeUpdaterSessionAdapter["downloadWindowsSetupUpdate"];
  prepareWindowsSetupHandoff?: NativeUpdaterSessionAdapter["prepareWindowsSetupHandoff"];
  setPreference?: NativeUpdaterSessionAdapter["setPreference"];
  nshCheckForUpdate?: NshUpdaterAdapter["checkForUpdate"];
  nshDownloadUpdate?: NshUpdaterAdapter["downloadUpdate"];
  nshInstallAndRestart?: NshUpdaterAdapter["installAndRestart"];
  quitForCommittedUpdate?: () => Promise<void>;
  openDownloadUrl?: (url: string) => Promise<OpenUrlOutcome> | OpenUrlOutcome;
}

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
    windowsChecks: [] as Array<{ channel: string; locale: string }>,
    windowsDownloads: [] as number[],
    windowsCancels: 0,
    windowsInvalidations: 0,
    windowsHandoffs: [] as number[],
    clearFailureLog: 0,
    setPreferences: [] as Array<{ key: string; value: unknown }>,
    nshChecks: [] as Array<UpdateCheckOptions | null | undefined>,
    nshDownloads: 0,
    nshInstalls: 0,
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
    appUpdateActivityBlockers: () => currentBlockers,
    appUpdateActivityBlockersFreshAsync: opts.appUpdateActivityBlockersFreshAsync,
    checkWindowsSetupUpdate: async (channel, locale) => {
      calls.windowsChecks.push({ channel, locale });
      if (opts.checkWindowsSetupUpdate) {
        return opts.checkWindowsSetupUpdate(channel, locale);
      }
      return null;
    },
    downloadWindowsSetupUpdate: async (offerId, onProgress) => {
      calls.windowsDownloads.push(offerId);
      if (opts.downloadWindowsSetupUpdate) {
        return opts.downloadWindowsSetupUpdate(offerId, onProgress);
      }
      return { offerId, version: "26.13.0", stagedPath: "/tmp/setup.exe", size: 1000, sha256: "a".repeat(64) };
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
    checkForUpdate: async (checkOpts) => {
      calls.nshChecks.push(checkOpts);
      if (opts.nshCheckForUpdate) {
        return opts.nshCheckForUpdate(checkOpts);
      }
      return null;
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
  };

  const controller = createAppUpdateController({
    session,
    updater,
    desktopSelfUpdateSupported: opts.desktopSelfUpdateSupported ?? true,
    platformOs: opts.platformOs,
    locale: () => localeSig(),
    channel: () => channelSig(),
    autoCheckUpdates: () => autoCheckSig(),
    lastUpdateCheckAt: () => lastCheckSig(),
    setChannel: async (ch) => {
      calls.persistedChannels.push(ch);
      channelSig.set(ch);
    },
    setAutoCheckUpdates: async (enabled) => {
      calls.persistedAutoCheck.push(enabled);
      autoCheckSig.set(enabled);
    },
    setLastUpdateCheckAt: async (ts) => {
      calls.persistedLastCheckAt.push(ts);
      lastCheckSig.set(ts);
    },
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

test("development, mobile, and unconfigured builds stay unavailable and send zero requests", async () => {
  const dev = createHarness({ env: { distribution: "development", updaterConfigured: false, canInstallWindowsSetup: false } });
  expect(dev.controller.isAvailable()).toBe(false);
  expect(dev.controller.phase()).toBe("unavailable");
  expect(await dev.controller.checkForUpdates()).toBeNull();
  expect(dev.controller.maybeStartBackgroundCheck()).toBe(false);
  expect(dev.calls.windowsChecks).toHaveLength(0);
  expect(dev.calls.nshChecks).toHaveLength(0);

  const mobile = createHarness({
    desktopSelfUpdateSupported: false,
    env: { distribution: "mobile", updaterConfigured: false, canInstallWindowsSetup: false },
  });
  expect(mobile.controller.isAvailable()).toBe(false);
  expect(mobile.controller.phase()).toBe("unavailable");
  expect(await mobile.controller.checkForUpdates()).toBeNull();
  expect(mobile.calls.syncEnvCalls).toBe(0);
  expect(mobile.calls.asyncEnvCalls).toBe(0);
});

test("async environment probing avoids synchronous startup filesystem I/O and gates checks cleanly", async () => {
  const envDef = deferred<AppUpdateEnvironment>();
  const h = createHarness({
    initialAutoCheck: false,
    appUpdateEnvironmentAsync: () => envDef.promise,
    checkWindowsSetupUpdate: async () => null,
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
  expect(h.calls.windowsChecks).toHaveLength(1);
  h.controller.dispose();
});

test("offline and signature failures surface on manual check, stay quiet on background check, and persist background attempt timestamp", async () => {
  let failWith = "network unreachable: offline";
  const baseNow = 1_800_000_000_000;
  const h = createHarness({
    nowMs: baseNow,
    initialAutoCheck: true,
    checkWindowsSetupUpdate: async () => {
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
    checkWindowsSetupUpdate: () => checkDef.promise,
  });

  const bgPromise = h.controller.checkForUpdates({ background: true });
  expect(h.controller.phase()).toBe("idle");
  expect(h.calls.windowsChecks).toHaveLength(1);

  // User clicks Check for updates while background check is still in flight -> promotes shared promise!
  const manualPromise = h.controller.checkForUpdates();
  expect(h.controller.phase()).toBe("checking");
  expect(h.calls.windowsChecks).toHaveLength(1);

  checkDef.reject(new Error("TLS handshake timeout"));
  await Promise.all([bgPromise, manualPromise]);

  expect(h.controller.phase()).toBe("failed");
  expect(h.controller.error()).toContain("TLS handshake timeout");
  h.controller.dispose();
});

test("equal/older version reports up-to-date and missing platform asset reports no-platform-asset", async () => {
  const upToDate = createHarness({
    checkWindowsSetupUpdate: async () => null,
  });
  expect(await upToDate.controller.checkForUpdates()).toBeNull();
  expect(upToDate.controller.phase()).toBe("up-to-date");
  expect(upToDate.controller.checkedChannel()).toBe("stable");
  expect(upToDate.controller.availableUpdateVersion()).toBeNull();
  expect(upToDate.calls.persistedLastCheckAt).toEqual([1_800_000_000_000]);

  const noPlatform = createHarness({
    env: { distribution: "standalone", canInstallWindowsSetup: false, canInstallStandalone: true },
    nshCheckForUpdate: async () => ({
      version: "27.0.0",
      notes: null,
      url: "",
      canInstall: false,
      shell: false,
    }),
  });
  expect(await noPlatform.controller.checkForUpdates()).toBeNull();
  expect(noPlatform.controller.phase()).toBe("no-platform-asset");
  expect(noPlatform.controller.noPlatformVersion()).toBe("27.0.0");
  expect(noPlatform.controller.availableUpdateVersion()).toBeNull();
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
    checkWindowsSetupUpdate: async (channel) => ({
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
    checkWindowsSetupUpdate: async () => ({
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

  // Stable check omits channel.
  await h.controller.checkForUpdates();
  expect(h.calls.nshChecks[0]).toEqual({ locale: "en" });
  expect(h.controller.offer()?.route).toBe("standalone");
  expect(h.controller.offer()?.canAutoInstall).toBe(true);

  // Switch to beta -> passes channel: "beta".
  await h.controller.selectChannel("beta");
  expect(h.controller.offer()).toBeNull();
  expect(h.controller.phase()).toBe("idle");
  await h.controller.checkForUpdates();
  expect(h.calls.nshChecks[1]).toEqual({ channel: "beta", locale: "en" });
  expect(h.controller.offer()?.version).toBe("26.14.0-beta.1");

  // Unknown total progress + AbortSignal cancellation returns cleanly to available.
  const dl1 = h.controller.downloadUpdate();
  expect(h.controller.progress()).toEqual({ received: 256, total: null, percent: null });
  h.controller.cancelDownload();
  expect(receivedSignal?.aborted).toBe(true);
  expect(await dl1).toBe(false);
  expect(h.controller.phase()).toBe("available");

  // Download completes -> failing installAndRestart NEVER calls quitForCommittedUpdate / shutdownServer!
  expect(await h.controller.downloadUpdate()).toBe(true);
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

test("standalone pre-install ownership recheck downgrades to manual guidance if portable folder becomes mixed", async () => {
  const h = createHarness({
    asyncEnv: true,
    env: {
      distribution: "standalone",
      canInstallWindowsSetup: false,
      canInstallStandalone: true,
    },
    nshCheckForUpdate: async () => ({
      version: "26.15.0",
      notes: "Portable update",
      url: "https://updates.dangovr.dev/releases/26.15.0",
      canInstall: true,
      shell: false,
    }),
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
    const h = createHarness({
      env: envCase,
      nshCheckForUpdate: async () => ({
        version: "26.15.0",
        notes: "Manual release",
        url: "https://updates.dangovr.dev/releases/26.15.0",
        canInstall: true,
        shell: false,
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
    expect(h.controller.offer()?.url).toBe("https://updates.dangovr.dev/releases/26.15.0");
    expect(h.controller.error()).toContain("https://updates.dangovr.dev/releases/26.15.0");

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

test("switching beta to stable invalidates ready offers immediately and defers channel switches during active operations", async () => {
  const checkDeferred = deferred<unknown>();
  const dlDeferred = deferred<unknown>();
  let checkCount = 0;

  const h = createHarness({
    initialChannel: "beta",
    checkWindowsSetupUpdate: async () => {
      checkCount += 1;
      if (checkCount === 1) return checkDeferred.promise;
      return {
        offerId: 22,
        channel: "beta",
        version: "26.14.0-beta.2",
        notes: "Beta build",
        size: 1_000_000,
        sha256: "d".repeat(64),
        alreadyStaged: false,
      };
    },
    downloadWindowsSetupUpdate: async () => dlDeferred.promise,
  });

  // 1. Switch channel while check is active -> deferred until check completes, then stale beta offer is discarded!
  const pendingCheck = h.controller.checkForUpdates();
  expect(h.controller.phase()).toBe("checking");
  await h.controller.selectChannel("stable");
  expect(h.controller.pendingChannel()).toBe("stable");
  expect(h.calls.persistedChannels).toEqual([]);

  checkDeferred.resolve({
    offerId: 21,
    channel: "beta",
    version: "26.14.0-beta.1",
    notes: "Stale beta",
    size: 1_000_000,
    sha256: "e".repeat(64),
    alreadyStaged: true,
  });
  expect(await pendingCheck).toBeNull();
  expect(h.controller.pendingChannel()).toBeNull();
  expect(h.controller.channel()).toBe("stable");
  expect(h.controller.offer()).toBeNull();
  expect(h.controller.phase()).toBe("idle");
  expect(h.calls.windowsInvalidations).toBe(1);
  expect(await h.controller.requestInstallAndRestart()).toBe(false);

  // 2. Switch back to beta, check + start download -> switch to stable mid-download -> beta artifact is never installable.
  await h.controller.selectChannel("beta");
  await h.controller.checkForUpdates();
  expect(h.controller.offer()?.version).toBe("26.14.0-beta.2");

  const pendingDl = h.controller.downloadUpdate();
  await h.controller.selectChannel("stable");
  expect(h.controller.pendingChannel()).toBe("stable");
  dlDeferred.resolve({ offerId: 22, version: "26.14.0-beta.2", stagedPath: "/tmp/beta.exe", size: 1_000_000, sha256: "d".repeat(64) });
  expect(await pendingDl).toBe(false);
  expect(h.controller.channel()).toBe("stable");
  expect(h.controller.offer()).toBeNull();
  expect(h.controller.phase()).toBe("idle");
  expect(await h.controller.requestInstallAndRestart()).toBe(false);
  h.controller.dispose();
});

test("external GUI settings reset invalidates beta offers during checking, downloading, and ready-to-install states", async () => {
  const checkDef = deferred<unknown>();
  const dlDef = deferred<unknown>();
  let checkSeq = 0;

  const h = createHarness({
    initialChannel: "beta",
    checkWindowsSetupUpdate: async (channel) => {
      checkSeq += 1;
      if (checkSeq === 1) return checkDef.promise;
      return {
        offerId: 40 + checkSeq,
        channel,
        version: `26.14.0-beta.${checkSeq}`,
        notes: "Beta offer",
        size: 1_000_000,
        sha256: "a".repeat(64),
        alreadyStaged: checkSeq === 3,
      };
    },
    downloadWindowsSetupUpdate: () => dlDef.promise,
  });

  // 1. External reset during checking discards stale beta check result and calls invalidateWindowsSetupOffer.
  const c1 = h.controller.checkForUpdates();
  h.setExternalChannel("stable");
  checkDef.resolve({
    offerId: 41,
    channel: "beta",
    version: "26.14.0-beta.1",
    notes: "Beta 1",
    size: 1_000_000,
    sha256: "a".repeat(64),
    alreadyStaged: true,
  });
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
    checkWindowsSetupUpdate: () => checkDef.promise,
    downloadWindowsSetupUpdate: () => dlDef.promise,
    prepareWindowsSetupHandoff: () => handoffDef.promise,
  });

  const c1 = h.controller.checkForUpdates();
  const c2 = h.controller.checkForUpdates();
  expect(h.calls.windowsChecks).toHaveLength(1);
  checkDef.resolve({
    offerId: 33,
    channel: "stable",
    version: "26.13.5",
    notes: null,
    size: 500,
    sha256: "f".repeat(64),
    alreadyStaged: false,
  });
  await Promise.all([c1, c2]);

  const d1 = h.controller.downloadUpdate();
  const d2 = h.controller.downloadUpdate();
  const cDuringDl = h.controller.checkForUpdates();
  expect(h.calls.windowsDownloads).toEqual([33]);
  expect(h.calls.windowsChecks).toHaveLength(1);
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

test("startup background check honors opt-in, 15m stable/beta cooldown, zero nightly cooldown, auto-prompt, and dispose cancellation", async () => {
  const baseNow = 1_800_000_000_000;
  expect(autoUpdateCooldownMsForChannel("stable")).toBe(AUTO_UPDATE_COOLDOWN_MS);
  expect(autoUpdateCooldownMsForChannel("beta")).toBe(AUTO_UPDATE_COOLDOWN_MS);
  expect(autoUpdateCooldownMsForChannel("nightly")).toBe(0);

  // Opted out -> sends zero requests.
  const optedOut = createHarness({ initialAutoCheck: false, nowMs: baseNow });
  expect(optedOut.controller.maybeStartBackgroundCheck()).toBe(false);
  await optedOut.flushBackgroundTimer();
  expect(optedOut.calls.windowsChecks).toHaveLength(0);

  // Checked < 15m ago on stable -> skips.
  const recent = createHarness({
    initialAutoCheck: true,
    initialChannel: "stable",
    initialLastCheckAt: baseNow - AUTO_UPDATE_COOLDOWN_MS + 60_000,
    nowMs: baseNow,
  });
  expect(recent.controller.maybeStartBackgroundCheck()).toBe(false);
  await recent.flushBackgroundTimer();
  expect(recent.calls.windowsChecks).toHaveLength(0);

  // Nightly has 0 cooldown -> checks on every launch even when last check was seconds ago.
  const nightly = createHarness({
    env: { defaultChannel: "nightly", availableChannels: ["stable", "beta", "nightly"] },
    initialAutoCheck: true,
    initialChannel: "nightly",
    initialLastCheckAt: baseNow - 5_000,
    nowMs: baseNow,
    checkWindowsSetupUpdate: async () => ({
      offerId: 54,
      channel: "nightly",
      version: "26.16.0-nightly.2",
      notes: "Nightly changelog",
      size: 2048,
      sha256: "2".repeat(64),
      alreadyStaged: false,
    }),
  });
  expect(nightly.controller.maybeStartBackgroundCheck()).toBe(true);
  await nightly.flushBackgroundTimer();
  expect(nightly.calls.windowsChecks).toHaveLength(1);
  expect(nightly.controller.promptOpen()).toBe(true);
  nightly.controller.dispose();

  // Checked >= 15m ago -> schedules asynchronously, runs once, and auto-opens prompt once per version.
  const due = createHarness({
    asyncEnv: true,
    initialAutoCheck: true,
    initialLastCheckAt: baseNow - AUTO_UPDATE_COOLDOWN_MS,
    nowMs: baseNow,
    checkWindowsSetupUpdate: async () => ({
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
  expect(due.calls.windowsChecks).toHaveLength(0);
  // Second call does not double-schedule.
  expect(due.controller.maybeStartBackgroundCheck()).toBe(false);
  await due.flushBackgroundTimer();
  expect(due.calls.windowsChecks).toHaveLength(1);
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
  expect(disposed.calls.windowsChecks).toHaveLength(0);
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
    nshCheckForUpdate: async () => ({
      version: "26.18.0",
      notes: "Standalone release",
      url: "https://updates.dangovr.dev/dangofbt/releases/v26.18.0/DangoFBT-26.18.0-linux-x86_64.tar.gz",
      canInstall: true,
      shell: false,
    }),
    nshDownloadUpdate: async () => {},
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
    nshCheckForUpdate: async () => ({
      version: "26.19.0",
      notes: "Portable update",
      url: "https://updates.dangovr.dev/dangofbt/releases/v26.19.0/DangoFBT-26.19.0-windows-x86_64.zip",
      canInstall: true,
      shell: false,
    }),
    nshDownloadUpdate: async () => {},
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
    nshCheckForUpdate: async () => ({
      version: "26.19.0",
      notes: "Linux update",
      url: "https://updates.dangovr.dev/dangofbt/releases/v26.19.0/DangoFBT-26.19.0-linux-x86_64.tar.gz",
      canInstall: true,
      shell: false,
    }),
    nshDownloadUpdate: async () => {},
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
    checkWindowsSetupUpdate: async () => ({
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
    nshCheckForUpdate: async () => ({
      version: "26.21.0",
      notes: "Portable update",
      url: "https://updates.dangovr.dev/dangofbt/releases/v26.21.0/DangoFBT-26.21.0-windows-x86_64.zip",
      canInstall: true,
      shell: false,
    }),
    nshDownloadUpdate: async () => {},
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
