import { cleanup, mount, platform, signal, Text, View, windowSize } from "nsh";
import { NativeI18n } from "dangofbt-native";
import { APP_NAME } from "../../../brand";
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
  const store = createEngineStore({
    onOverview: () => () => {},
    onUiState: () => () => {},
    dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
    format: (_locale, key, args) => NativeI18n.format("en", key, args ?? null),
    formatRich(_locale, key, args) {
      const spans = NativeI18n.formatRich("en", key, args ?? null);
      return Array.isArray(spans) ? (spans as readonly UiLocaleSpan[]) : [{ kind: "Text", text: key }];
    },
  });
  cleanup(() => store.dispose());

  const router = createRouter("/settings/about", windowSize().width);
  const channel = signal<UpdateChannel>("stable");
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

  const isManagedSystem = platform.os === "linux";

  const updates = createAppUpdateController({
    session: {
      appUpdateEnvironmentAsync: async () => ({
        distribution: isManagedSystem ? "managed" : "windows-installed",
        managedFormat: isManagedSystem ? "system" : null,
        updaterConfigured: true,
        canInstallWindowsSetup: !isManagedSystem,
        canInstallStandalone: false,
        appId: "dev.dangovr.dangofbt",
        runningVersion: "26.12.0",
        runningBuild: 123,
        defaultChannel: "stable",
        availableChannels: ["stable", "beta", "nightly"],
        extraUserEntries: [],
        failureLog: isManagedSystem ? null : "2026-12-19 installer helper exit 1603",
      }),
      appUpdateActivityBlockers: () => blockers(),
      checkWindowsSetupUpdate: async (ch) => ({
        offerId: ch === "nightly" ? 103 : ch === "beta" ? 102 : 101,
        channel: ch,
        version: ch === "nightly" ? "26.14.0-nightly.1" : ch === "beta" ? "26.14.0-beta.1" : "26.13.0",
        notes: `Release notes for ${ch} update.`,
        size: 2_048_000,
        sha256: "a".repeat(64),
        alreadyStaged: false,
      }),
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
          version: channel() === "nightly" ? "26.14.0-nightly.1" : channel() === "beta" ? "26.14.0-beta.1" : "26.13.0",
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
        return { stagedPath: "C:\\staging\\setup.exe", targetVersion: "26.14.0-beta.1" };
      },
      clearAppUpdateFailureLog: () => {},
    },
    updater: isManagedSystem
      ? {
          shellInfo: () => ({ version: "26.12.0", build: 123, nshVersion: "0.7.0", packages: false }),
          checkForUpdate: async () => ({
            version: "26.13.0",
            notes: "Managed release notes.",
            url: "https://updates.dangovr.dev/releases/26.13.0",
            canInstall: false,
            shell: false,
          }),
          downloadUpdate: async () => {},
          installAndRestart: async () => {},
        }
      : undefined,
    desktopSelfUpdateSupported: true,
    locale: () => store.locale(),
    channel: () => channel(),
    autoCheckUpdates: () => autoCheck(),
    lastUpdateCheckAt: () => lastCheckAt(),
    setChannel: (next) => { channel.set(next); },
    setAutoCheckUpdates: (enabled) => { autoCheck.set(enabled); },
    setLastUpdateCheckAt: (ts) => { lastCheckAt.set(ts); },
    quitForCommittedUpdate: async () => {
      quitCount.set(quitCount() + 1);
    },
    openDownloadUrl: isManagedSystem
      ? async () => ({ opened: false })
      : undefined,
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
        availableUpdateVersion={() => updates.availableUpdateVersion()}
      >
        <SettingsRouter
          store={store}
          router={router}
          settings={settings}
          buildInfo={{
            name: APP_NAME,
            version: "26.12.0",
            build: 123,
            gitSha: "abc1234",
            buildTime: "2026-12-20T12:00:00Z",
          }}
          updates={updates}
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
