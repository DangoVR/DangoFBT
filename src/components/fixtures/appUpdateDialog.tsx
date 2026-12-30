import { cleanup, host, mount, signal, Text, View, windowSize } from "nsh";
import { NativeI18n } from "dangofbt-native";
import { RELEASES_URL } from "../../brand";
import { AppUpdateDialog } from "../AppUpdateDialog";
import {
  createAppUpdateController,
  type AppUpdateActivityBlockers,
  type UpdateChannel,
} from "../../desktop/updates";
import { createEngineStore, createRouter, type UiLocaleSpan } from "../../store";
import { MainLayout } from "../../pages/shell";
import { Button } from "../../ui";

interface FixtureParams {
  locale?: string;
  mode?: "windows-setup" | "windows-portable" | "managed" | "no-package" | "switch" | "portable-switch";
  suppressed?: boolean;
  initialRoute?: "/onboarding/trackers-assign" | "/onboarding/home" | "/";
  alonePage?: boolean;
  bvhRecording?: boolean;
  steamvrRunning?: boolean;
  connectedTrackers?: number;
  failFirstDownload?: boolean;
}

function AppUpdateDialogFixture() {
  const params = (host.params ?? {}) as FixtureParams;
  const locale = params.locale ?? "zh-Hans";
  const mode = params.mode ?? "windows-setup";
  const suppressed = signal(params.suppressed === true);
  const switching = mode === "switch" || mode === "portable-switch";
  const channel = signal<UpdateChannel>(switching ? "beta" : "nightly");
  const autoCheck = signal(true);
  const lastCheckAt = signal(0);
  const handoffCount = signal(0);
  const quitCount = signal(0);
  const restartCount = signal(0);
  const blockers = signal<AppUpdateActivityBlockers>({
    bvhRecording: params.bvhRecording === true,
    motionRecording: false,
    calibrating: false,
    firmwareFlashing: false,
    steamvrRunning: params.steamvrRunning === true,
    connectedTrackers: params.connectedTrackers ?? 0,
  });

  let finishDownload: (() => void) | null = null;
  let cancelDownloadReject: ((err: Error) => void) | null = null;
  let downloadAttempts = 0;

  const store = createEngineStore({
    onOverview: () => () => {},
    onUiState: () => () => {},
    dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
    format: (_loc, key, args) => NativeI18n.format(locale, key, args ?? null),
    formatRich(_loc, key, args) {
      const spans = NativeI18n.formatRich(locale, key, args ?? null);
      return Array.isArray(spans) ? (spans as readonly UiLocaleSpan[]) : [{ kind: "Text", text: key }];
    },
  });
  cleanup(() => store.dispose());

  const router = createRouter(params.initialRoute ?? "/", windowSize().width);
  if (params.initialRoute && params.alonePage) {
    router.navigate(params.initialRoute, { alonePage: true, replace: true });
  }
  const isWizardOnboarding = () => router.route().startsWith("/onboarding") && !router.alonePage();

  const isPortable = mode === "windows-portable" || mode === "portable-switch";
  const isSetup = mode === "windows-setup" || mode === "switch";
  const isMobile = mode === "no-package";
  const openedUrl = signal("");
  const buildInfo = { version: "27.1.0-main.20", gitSha: "abc12345".repeat(5) };
  const version = switching ? "26.12.0-beta.3" : "27.1.0-main.21";
  const file = { offerId: 42, channel: channel(), version, size: 29_500_000, sha256: "a".repeat(64), alreadyStaged: false };
  const releaseDir = `https://updates.dangovr.dev/dangofbt/releases/v${version}`;
  const portableUrl = `${releaseDir}/DangoFBT-${version}-windows-x86_64.zip`;
  const updates = createAppUpdateController({
    platformOs: mode === "managed" ? "linux" : isMobile ? "ios" : "windows",
    session: {
      appUpdateEnvironmentAsync: async () => ({
        distribution: isMobile ? "mobile" : mode === "managed" ? "managed"
          : isPortable ? "standalone" : "windows-installed",
        managedFormat: mode === "managed" ? "flatpak" : null,
        updaterConfigured: true,
        canInstallWindowsSetup: isSetup,
        canInstallStandalone: isPortable,
        appId: "dev.dangovr.dangofbt",
        runningVersion: buildInfo.version,
        runningBuild: 20,
        defaultChannel: "nightly",
        availableChannels: ["stable", "beta", "nightly"],
        extraUserEntries: [],
        failureLog: null,
      }),
      appUpdateActivityBlockers: () => blockers(),
      checkAppUpdate: async () => ({
        status: switching ? "switch" : "newer",
        channel: channel(),
        version,
        build: switching ? 16 : 21,
        commitSha: "def67890".repeat(5),
        notes: isPortable ? "## Portable release\n- Updated tracking runtime"
          : "## What's new\n- Added **Announcement Center**\n- Faster in-app update flow",
        releasePage: switching ? `${RELEASES_URL}/tag/v${version}` : `${releaseDir}/index.html`,
        assetUrl: isMobile || mode === "managed" ? null : isPortable ? portableUrl : `https://updates.dangovr.dev/releases/${version}`,
        setup: isSetup ? file : null,
        standalone: isPortable && switching ? file : null,
      }),
      downloadStandaloneUpdate: async (offerId, onProgress) => {
        onProgress({ received: file.size, total: file.size });
        return { ...file, offerId, stagedPath: "C:\\staging\\app.zip" };
      },
      installStandaloneUpdate: async () => {
        handoffCount.set(handoffCount() + 1);
        return { stagedPath: "C:\\staging\\app.zip", targetVersion: version };
      },
      downloadWindowsSetupUpdate: async (offerId, onProgress) => {
        downloadAttempts += 1;
        if (params.failFirstDownload && downloadAttempts === 1) {
          throw new Error("connection interrupted");
        }
        onProgress({ received: 14_750_000, total: 29_500_000 });
        await new Promise<void>((resolve, reject) => {
          finishDownload = () => {
            onProgress({ received: 29_500_000, total: 29_500_000 });
            resolve();
          };
          cancelDownloadReject = reject;
        });
        return {
          offerId,
          version,
          stagedPath: "C:\\staging\\setup.exe",
          size: 29_500_000,
          sha256: "a".repeat(64),
        };
      },
      cancelWindowsSetupDownload: () => {
        const rej = cancelDownloadReject;
        cancelDownloadReject = null;
        finishDownload = null;
        rej?.(new Error("download cancelled"));
      },
      invalidateWindowsSetupOffer: () => {},
      prepareWindowsSetupHandoff: async () => {
        handoffCount.set(handoffCount() + 1);
        return { stagedPath: "C:\\staging\\setup.exe", targetVersion: version };
      },
      clearAppUpdateFailureLog: () => {},
    },
    updater: isPortable ? {
      shellInfo: () => ({ version: buildInfo.version, build: 20, nshVersion: "0.11.1", packages: false }),
      checkForUpdate: async () => ({ version, notes: null, url: portableUrl, canInstall: true, shell: false }),
      downloadUpdate: async (onProgress) => {
        onProgress?.({ received: file.size, total: file.size });
      },
      installAndRestart: async () => { restartCount.set(restartCount() + 1); },
    } : undefined,
    restartForCommittedUpdate: () => restartCount.set(restartCount() + 1),
    desktopSelfUpdateSupported: !isMobile,
    openDownloadUrl: (url) => {
      openedUrl.set(url);
      return { opened: mode !== "managed" };
    },
    locale: () => locale,
    channel: () => channel(),
    autoCheckUpdates: () => autoCheck(),
    lastUpdateCheckAt: () => lastCheckAt(),
    setChannel: (next) => { channel.set(next); },
    setAutoCheckUpdates: (enabled) => { autoCheck.set(enabled); },
    setLastUpdateCheckAt: (ts) => { lastCheckAt.set(ts); },
    quitForCommittedUpdate: async () => {
      quitCount.set(quitCount() + 1);
    },
    scheduleBackground: (fn) => {
      const timer = setTimeout(fn, 10);
      return () => clearTimeout(timer);
    },
  });
  cleanup(() => updates.dispose());
  updates.maybeStartBackgroundCheck();

  host.on("setBlockers", (next: Partial<AppUpdateActivityBlockers>) => {
    blockers.update((prev) => ({ ...prev, ...next }));
  });
  host.on("finishDownload", () => {
    const done = finishDownload;
    finishDownload = null;
    done?.();
  });

  return (
    <View class="min-h-0 flex-1 bg-background">
      <MainLayout
        store={store}
        router={router}
        buildInfo={buildInfo}
        updateIsSwitch={() => !!updates.offer()?.isSwitch}
        availableUpdateVersion={() => updates.availableUpdateVersion()}
        onOpenUpdatePrompt={() => updates.openPrompt()}
      >
        <View class="flex-1 gap-3 p-4">
          <View class="flex-row flex-wrap items-center gap-2">
            <Button
              testID="fixture-finish-download"
              size="sm"
              variant="secondary"
              label="finish-download"
              onPress={() => {
                const done = finishDownload;
                finishDownload = null;
                done?.();
              }}
            />
            <Button
              testID="fixture-toggle-suppressed"
              size="sm"
              variant="secondary"
              label="toggle-suppressed"
              onPress={() => suppressed.set(!suppressed())}
            />
          </View>
          <Text testID="fixture-phase">{`phase:${updates.phase()}`}</Text>
          <Text testID="fixture-open-url">{openedUrl()}</Text>
          <Text testID="fixture-handoff">{`handoff:${handoffCount()}`}</Text>
          <Text testID="fixture-quit">{`quit:${quitCount()}`}</Text>
          <Text testID="fixture-restart">{`restart:${restartCount()}`}</Text>
          <Text testID="fixture-channel">{`channel:${channel()}`}</Text>
        </View>
      </MainLayout>
      <AppUpdateDialog updates={updates} buildInfo={buildInfo} t={store.t} suppressed={suppressed() || isWizardOnboarding()} />
    </View>
  );
}

mount(() => <AppUpdateDialogFixture />);
