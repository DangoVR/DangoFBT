import { cleanup, host, mount, platform, signal, Text, View, windowSize } from "nsh";
import { NativeI18n } from "dangofbt-native";
import { APP_NAME, RELEASES_URL } from "../../../brand";
import {
  createAppUpdateController,
  type AppUpdateActivityBlockers,
  type UpdateChannel,
} from "../../../desktop/updates";
import { createEngineStore, createRouter, type UiLocaleSpan } from "../../../store";
import { Button } from "../../../ui";
import { MainLayout } from "../../shell";
import { SettingsRouter } from "../SettingsRouter";
import type { SettingsBackend } from "../settingsBackend";

function AboutUpdatesFixture() {
  const { mode, locale = "en" } = (host.params ?? {}) as {
    mode?: "older" | "unpublished" | "android-switch" | "no-updater" | "preview";
    locale?: string;
  };
  const store = createEngineStore({
    onOverview: () => () => {},
    onUiState: () => () => {},
    dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
    format: (_locale, key, args) => NativeI18n.format(locale, key, args ?? null),
    formatRich(_locale, key, args) {
      const spans = NativeI18n.formatRich(locale, key, args ?? null);
      return Array.isArray(spans) ? (spans as readonly UiLocaleSpan[]) : [{ kind: "Text", text: key }];
    },
  });
  cleanup(() => store.dispose());

  const router = createRouter("/settings/about", windowSize().width);
  const comparison = mode !== undefined && mode !== "no-updater";
  const runningVersion = mode === "older" ? "26.12.0-beta.10" : comparison ? "27.12.10-main.65535" : "26.12.0";
  const runningBuild = comparison && mode !== "older" ? 65535 : 123;
  const buildInfo = {
    name: APP_NAME,
    version: runningVersion,
    build: runningBuild,
    gitSha: "abc12345".repeat(5),
    buildTime: "2026-12-20T12:00:00Z",
  };
  const channel = signal<UpdateChannel>(comparison ? "beta" : "stable");
  const autoCheck = signal(false);
  const lastCheckAt = signal(0);
  const quitCount = signal(0);
  const handoffCount = signal(0);
  const blockers = signal<AppUpdateActivityBlockers>({
    bvhRecording: true,
    motionRecording: false,
    calibrating: false,
    firmwareFlashing: false,
    steamvrRunning: false,
    connectedTrackers: 2,
  });

  let downloadAttempt = 0;
  let cancelDownloadReject: ((err: Error) => void) | null = null;

  const isManagedSystem = !comparison && platform.os === "linux";
  const mobile = mode === "android-switch" || (mode === "preview" && platform.os === "android");
  const isSetup = (!comparison || mode === "preview") && !isManagedSystem && !mobile;
  const releaseVersion = (ch: string) => ch === "nightly" ? "27.1.0-main.124"
    : ch === "beta" ? (comparison ? "26.12.0-beta.9" : "27.1.0-beta.1") : "26.12.1";

  const updates = createAppUpdateController({
    session: {
      appUpdateEnvironmentAsync: async () => ({
        distribution: isManagedSystem ? "managed" : mobile ? "mobile" : isSetup ? "windows-installed" : "standalone",
        managedFormat: isManagedSystem ? "system" : null,
        updaterConfigured: true,
        canInstallWindowsSetup: isSetup,
        canInstallStandalone: comparison && !mobile && !isSetup,
        appId: "dev.dangovr.dangofbt",
        runningVersion,
        runningBuild,
        defaultChannel: mode === "older" ? "beta" : comparison ? "nightly" : "stable",
        availableChannels: ["stable", "beta", "nightly"],
        extraUserEntries: [],
        failureLog: isSetup ? "2026-12-19 installer helper exit 1603" : null,
      }),
      appUpdateActivityBlockers: () => blockers(),
      checkAppUpdate: async (ch) => {
        if (mode === "unpublished") return { status: "unpublished" };
        const version = releaseVersion(ch);
        const notes = isManagedSystem ? "Managed release notes." : `Release notes for ${ch} update.`;
        return {
          status: mode === "older" ? "older" : ch === "stable" ? "newer" : "switch",
          channel: ch,
          version,
          build: comparison && ch === "beta" ? 120 : 124,
          commitSha: "def67890".repeat(5),
          notes,
          releasePage: ch === "nightly"
            ? `https://updates.dangovr.dev/dangofbt/releases/v${version}/index.html`
            : `${RELEASES_URL}/tag/v${version}`,
          assetUrl: isManagedSystem ? null : `https://updates.dangovr.dev/releases/${version}`,
          setup: isSetup ? {
            offerId: ch === "nightly" ? 103 : ch === "beta" ? 102 : 101,
            channel: ch,
            version,
            notes,
            size: 2_048_000,
            sha256: "a".repeat(64),
            alreadyStaged: false,
          } : null,
        };
      },
      downloadStandaloneUpdate: async () => { throw new Error("Unexpected portable download"); },
      installStandaloneUpdate: async () => { throw new Error("Unexpected portable install"); },
      downloadWindowsSetupUpdate: async (offerId, onProgress) => {
        downloadAttempt += 1;
        onProgress({ received: 1_024_000, total: 2_048_000 });
        if (downloadAttempt === 1) {
          return await new Promise((_resolve, reject) => {
            cancelDownloadReject = reject;
          });
        }
        onProgress({ received: 2_048_000, total: 2_048_000 });
        return {
          offerId,
          version: releaseVersion(channel()),
          stagedPath: "C:\\staging\\setup.exe",
          size: 2_048_000,
          sha256: "a".repeat(64),
        };
      },
      cancelWindowsSetupDownload: () => {
        const rej = cancelDownloadReject;
        cancelDownloadReject = null;
        rej?.(new Error("download cancelled"));
      },
      invalidateWindowsSetupOffer: () => {},
      prepareWindowsSetupHandoff: async () => {
        handoffCount.set(handoffCount() + 1);
        return { stagedPath: "C:\\staging\\setup.exe", targetVersion: releaseVersion(channel()) };
      },
      clearAppUpdateFailureLog: () => {},
    },
    platformOs: mobile ? "android" : isSetup ? "windows" : platform.os,
    desktopSelfUpdateSupported: !mobile,
    locale: () => store.locale(),
    channel: () => channel(),
    autoCheckUpdates: () => autoCheck(),
    lastUpdateCheckAt: () => lastCheckAt(),
    setChannel: (next) => { channel.set(next); },
    setAutoCheckUpdates: (enabled) => { autoCheck.set(enabled); },
    setLastUpdateCheckAt: (ts) => { lastCheckAt.set(ts); },
    restartForCommittedUpdate: () => { throw new Error("Unexpected portable restart"); },
    quitForCommittedUpdate: async () => {
      quitCount.set(quitCount() + 1);
    },
    openDownloadUrl: async () => ({ opened: !isManagedSystem }),
  });
  cleanup(() => updates.dispose());

  const settings: SettingsBackend = {
    values: () => ({
      dateFormat: "YYYY-MM-DD",
      updateChannel: channel(),
      autoCheckUpdates: autoCheck(),
      lastUpdateCheckAt: lastCheckAt(),
    }),
  };

  return (
    <View class="min-h-0 flex-1">
      <MainLayout
        store={store}
        router={router}
        buildInfo={buildInfo}
        updateIsSwitch={() => !!updates.offer()?.isSwitch}
        availableUpdateVersion={() => updates.availableUpdateVersion()}
      >
        <SettingsRouter
          store={store}
          router={router}
          settings={settings}
          buildInfo={buildInfo}
          updates={mode === "no-updater" ? undefined : updates}
        />
      </MainLayout>
      <View class="flex-row flex-wrap items-center gap-3 border-t border-border bg-card px-3 py-1.5">
        <Button
          testID="fixture-clear-bvh"
          size="sm"
          variant="ghost"
          label="clear-bvh"
          onPress={() => blockers.update((prev) => ({ ...prev, bvhRecording: false }))}
        />
        <Text testID="fixture-channel" class="text-(length:--type-xs) text-muted-foreground">
          {`channel:${channel()}`}
        </Text>
        <Text testID="fixture-auto-check" class="text-(length:--type-xs) text-muted-foreground">
          {`autoCheck:${String(autoCheck())}`}
        </Text>
        <Text testID="fixture-phase" class="text-(length:--type-xs) text-muted-foreground">
          {`phase:${updates.phase()}`}
        </Text>
        <Text testID="fixture-handoff" class="text-(length:--type-xs) text-muted-foreground">
          {`handoff:${handoffCount()}`}
        </Text>
        <Text testID="fixture-quit" class="text-(length:--type-xs) text-muted-foreground">
          {`quit:${quitCount()}`}
        </Text>
      </View>
    </View>
  );
}

mount(() => <AboutUpdatesFixture />);
