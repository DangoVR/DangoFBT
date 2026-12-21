import { cleanup, host, mount, signal, Text, View, windowSize } from "nsh";
import { NativeI18n } from "dangofbt-native";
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
  mode?: "windows-setup" | "windows-portable";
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
  const channel = signal<UpdateChannel>("nightly");
  const autoCheck = signal(true);
  const lastCheckAt = signal(0);
  const handoffCount = signal(0);
  const quitCount = signal(0);
  const nshInstallCount = signal(0);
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

  const isPortable = mode === "windows-portable";
  const updates = createAppUpdateController({
    platformOs: "windows",
    session: {
      appUpdateEnvironmentAsync: async () => ({
        distribution: isPortable ? "standalone" : "windows-installed",
        managedFormat: null,
        updaterConfigured: true,
        canInstallWindowsSetup: !isPortable,
        canInstallStandalone: isPortable,
        appId: "dev.dangovr.dangofbt",
        runningVersion: "26.12.0-nightly.1",
        runningBuild: 3,
        defaultChannel: "nightly",
        availableChannels: ["stable", "beta", "nightly"],
        extraUserEntries: [],
        failureLog: null,
      }),
      appUpdateActivityBlockers: () => blockers(),
      checkWindowsSetupUpdate: async () => ({
        offerId: 42,
        channel: "nightly",
        version: "26.12.0-nightly.2",
        notes: "## What's new\n- Added **Announcement Center**\n- Faster in-app update flow",
        size: 29_500_000,
        sha256: "a".repeat(64),
        alreadyStaged: false,
      }),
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
          version: "26.12.0-nightly.2",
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
        return { stagedPath: "C:\\staging\\setup.exe", targetVersion: "26.12.0-nightly.2" };
      },
      clearAppUpdateFailureLog: () => {},
    },
    updater: isPortable
      ? {
          shellInfo: () => ({ version: "26.12.0-nightly.1", build: 3, nshVersion: "0.7.0", packages: false }),
          checkForUpdate: async () => ({
            version: "26.12.0-nightly.2",
            notes: "## Portable release\n- Updated tracking runtime",
            url: "https://updates.dangovr.dev/dangofbt/releases/v26.12.0-nightly.2/DangoFBT-26.12.0-nightly.2-windows-x86_64.zip",
            canInstall: true,
            shell: false,
          }),
          downloadUpdate: async (onProgress) => {
            onProgress?.({ received: 10_000_000, total: 20_000_000 });
            onProgress?.({ received: 20_000_000, total: 20_000_000 });
          },
          installAndRestart: async () => {
            nshInstallCount.set(nshInstallCount() + 1);
          },
        }
      : undefined,
    desktopSelfUpdateSupported: true,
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
          <Text testID="fixture-handoff">{`handoff:${handoffCount()}`}</Text>
          <Text testID="fixture-quit">{`quit:${quitCount()}`}</Text>
          <Text testID="fixture-nsh-install">{`nshInstall:${nshInstallCount()}`}</Text>
        </View>
      </MainLayout>
      <AppUpdateDialog updates={updates} t={store.t} suppressed={suppressed() || isWizardOnboarding()} />
    </View>
  );
}

mount(() => <AppUpdateDialogFixture />);
