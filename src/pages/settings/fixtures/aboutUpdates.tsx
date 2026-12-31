import { cleanup, host, mount, platform, signal, Text, View, windowSize } from "nsh";
import { NativeI18n } from "dangofbt-native";
import { APP_NAME, RELEASES_URL } from "../../../brand";
import { AppUpdateDialog } from "../../../components/AppUpdateDialog";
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
  const { mode, locale = "en", deferPackageDownload = false } = (host.params ?? {}) as {
    mode?: "older" | "unpublished" | "android-switch" | "no-updater" | "preview" | "package-ota" | "mobile-package-ota" | "package-switch-ota";
    locale?: string;
    deferPackageDownload?: boolean;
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
  const isPackageSwitch = mode === "package-switch-ota";
  const isPackageOta = mode === "package-ota" || mode === "mobile-package-ota" || isPackageSwitch;
  const comparison = mode !== undefined && mode !== "no-updater" && !isPackageOta;
  const runningVersion = mode === "older" ? "26.12.0-beta.10" : comparison ? "27.12.10-main.65535" : "26.12.0";
  const runningBuild = comparison && mode !== "older" ? 65535 : isPackageOta ? 20 : 123;
  const buildInfo = {
    name: APP_NAME,
    version: runningVersion,
    build: runningBuild,
    gitSha: "abc12345".repeat(5),
    buildTime: "2026-12-20T12:00:00Z",
  };
  const channel = signal<UpdateChannel>(comparison || isPackageSwitch ? "beta" : "stable");
  const autoCheck = signal(false);
  const lastCheckAt = signal(0);
  const quitCount = signal(0);
  const handoffCount = signal(0);
  const packageRestartCount = signal(0);
  const blockers = signal<AppUpdateActivityBlockers>({
    bvhRecording: !isPackageOta,
    motionRecording: false,
    calibrating: false,
    firmwareFlashing: false,
    steamvrRunning: isPackageOta,
    connectedTrackers: isPackageOta ? 0 : 2,
  });

  let downloadAttempt = 0;
  let cancelDownloadReject: ((err: Error) => void) | null = null;
  let finishPackageDownload: (() => void) | null = null;

  const isManagedSystem = !comparison && !isPackageOta && platform.os === "linux";
  const mobile = mode === "android-switch" || mode === "mobile-package-ota" || (mode === "preview" && platform.os === "android");
  const isSetup = (!comparison || mode === "preview") && !isManagedSystem && !mobile && !isPackageOta;
  const releaseVersion = (ch: string) => ch === "nightly" ? "27.1.0-main.124"
    : ch === "beta" ? (isPackageSwitch ? "26.12.2-beta.25" : comparison ? "26.12.0-beta.9" : "27.1.0-beta.1") : isPackageOta ? "26.12.2" : "26.12.1";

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
        channelUrls: {
          stable: "https://updates.dangovr.dev/dangofbt/stable/latest.json",
          beta: "https://updates.dangovr.dev/dangofbt/beta/latest.json",
          nightly: "https://updates.dangovr.dev/dangofbt/nightly/latest.json",
        },
        extensionsOrigin: isPackageOta ? "https://updates.dangovr.dev/dangofbt/extensions" : null,
        extraUserEntries: [],
        failureLog: isSetup ? "2026-12-19 installer helper exit 1603" : null,
      }),
      appUpdateActivityBlockers: () => blockers(),
      checkAppUpdate: async (ch) => {
        if (mode === "unpublished") return { status: "unpublished" };
        if (isPackageSwitch && ch === "stable") {
          return { status: "current", channel: ch, version: "26.12.1", build: 21, notes: null };
        }
        const version = releaseVersion(ch);
        const notes = isManagedSystem ? "Managed release notes." : `Release notes for ${ch} update.`;
        return {
          status: mode === "older" ? "older" : ch === "stable" ? "newer" : "switch",
          channel: ch,
          version,
          build: isPackageSwitch ? 25 : isPackageOta ? 22 : comparison && ch === "beta" ? 120 : 124,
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
    updater: isPackageOta ? {
      shellInfo: () => ({ version: "26.12.0", build: 20, nshVersion: "0.11.1", packages: true }),
      runningPackage: () => ({ version: "26.12.1", build: 21 }),
      checkForUpdate: async () => null,
      downloadUpdate: async () => {},
      installAndRestart: async () => {},
      checkForPackage: async (pkgOpts) => {
        if (isPackageSwitch) {
          if (!pkgOpts?.url?.includes("/beta/")) return null;
          return {
            version: "26.12.2-beta.25",
            build: 25,
            notes: "Beta Fast OTA switch notes.",
            size: 320_000,
          };
        }
        return {
          version: "26.12.2",
          build: 22,
          notes: "Fast OTA hotfix notes.",
          size: 320_000,
        };
      },
      downloadPackage: async (onProgress) => {
        onProgress?.({ received: 160_000, total: 320_000 });
        if (deferPackageDownload) {
          await new Promise<void>((resolve) => {
            finishPackageDownload = () => {
              onProgress?.({ received: 320_000, total: 320_000 });
              resolve();
            };
          });
          return;
        }
        onProgress?.({ received: 320_000, total: 320_000 });
      },
      restartToPackage: async () => {
        packageRestartCount.set(packageRestartCount() + 1);
      },
      installedExtensions: () => [
        { id: "dev.dangovr.dangofbt.slimenrf", version: "1.0.0", build: 1, api: "2.0", state: "running" },
      ],
      checkForExtension: async (id) => ({ id, version: "1.1.0", build: 2, notes: "Extension fix", size: 48_000 }),
      downloadExtension: async () => {},
    } : undefined,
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
  host.on("finishPackageDownload", () => {
    const done = finishPackageDownload;
    finishPackageDownload = null;
    done?.();
  });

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
        <Text testID="fixture-pkg-restart" class="text-(length:--type-xs) text-muted-foreground">
          {`pkgRestart:${packageRestartCount()}`}
        </Text>
        <If when={isPackageOta}>
          <Button
            testID="fixture-open-dialog"
            size="sm"
            variant="ghost"
            label="open-dialog"
            onPress={() => updates.openPrompt()}
          />
          <Button
            testID="fixture-finish-package-download"
            size="sm"
            variant="ghost"
            label="finish-pkg-dl"
            onPress={() => {
              const done = finishPackageDownload;
              finishPackageDownload = null;
              done?.();
            }}
          />
        </If>
      </View>
      <If when={isPackageOta}>
        <AppUpdateDialog updates={updates} buildInfo={buildInfo} t={store.t} />
      </If>
    </View>
  );
}

mount(() => <AboutUpdatesFixture />);
