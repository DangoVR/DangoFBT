import { appInfo, Clipboard, cleanup, computed, effect, ErrorBoundary, LayoutAnimation, lifecycle, mount, openUrl, platform, reduceMotion, Scroll, signal, Text, untracked, View, windowSize } from "nsh";
import { forwardedCount, type HidForwardStatus } from "./src/store/hidForward";
import { Viewport3D } from "./src/components/Viewport3D";
import { AppUpdateDialog } from "./src/components";
import { Application, currentWindow, FileDialog, isAvailable as isDesktopAvailable, Window, type WindowRef } from "nsh/desktop";
import { BackHandler } from "nsh/mobile";
import { setLocale as setNshLocale } from "nsh/i18n";
import { NativeI18n, DangoFbtEngineSession } from "dangofbt-native";
import {
  createEngineStore,
  createRouter,
  dongleRoute,
  parseDongleRoute,
  parsePluginRoute,
  persistentTrackerId,
  trackerRoute,
  type Bone,
  type CalibrationSessionSnapshot,
  type ChecklistDetails,
  type CommandReceipt,
  type DangoFbtNativeBridge,
  type DeviceActionOutcome,
  type DeviceActionResult,
  type DeviceManagementSnapshot,
  type DeviceMetadata,
  type DownloadedFirmwareFile,
  type EngineCommand,
  type EngineStore,
  type FirmwareCandidateSnapshot,
  type FirmwareJobState,
  type HidLogSnapshot,
  type HidLogStats,
  type LocalMatchResult,
  type OverviewDelta,
  type ProfileEpoch,
  type RawCapturePreview,
  type RawCaptureSource,
  type RawCaptureSummary,
  type RemoteFirmwareArtifact,
  type RemoteFirmwareVersion,
  type RouteId,
  type ThermalDumpAnalysisSnapshot,
  type TrackerKey,
  type TrackerKeyId,
  type TrackerSummary,
  type Uf2BatchState,
  type UiLocaleSpan,
  type UiState,
  type UnifiedFirmwareJob,
  type VqfChartPoint,
  type VqfDrift,
  type VqfReplaySnapshot,
} from "./src/store";
import { CloseConfirmDialog, createAnnouncementsController, createAnnouncementsFeedClient, createAppUpdateController, createAudioController, createExtensionRevocationsController, createResetFeedbackObserver, isWindowForeground, isWindowSurfaceVisible, parseActivityBlockers, parseAnnouncementsEndpoint, readShellInfo, readStartOnBoot, setupDesktopIntegrations, syncStartOnBoot, type AnnouncementsController, type AppUpdateController, type DangoFbtAudioController, type DesktopIntegrationHandle } from "./src/desktop";
import { DriverUpdateDialog } from "./src/desktop/DriverUpdateDialog";
import { MainLayout, SIDEBAR_DEFAULT_WIDTH } from "./src/pages/shell";
import { createMotionSession, RECORDING_EXTENSION, RecordingsPage } from "./src/pages/shell/MotionSession";
import { HomePage, parseHomeTableColumnOrder, parseHomeTableColumnWidths, parseHomeTableSort, serializeHomeTableColumnOrder, serializeHomeTableColumnWidths, serializeHomeTableSort, type PendingWifiDevice, type TrackerDetailsLookup, type WifiDeviceDecision } from "./src/pages/home";
import { VrModePage } from "./src/pages/vr-mode";
import { ChecklistPage, ChecklistSidebarWidget, createChecklistCollapseState, readChecklist } from "./src/pages/checklist";
import { createLiveContinuousCalibrationAdapter, ContinuousCalibrationPage } from "./src/pages/continuous-calibration";
import { createLiveWifiProvisioner, OnboardingRouter, type OnboardingHandoff, type OnboardingOutcome } from "./src/pages/onboarding";
import { BodyAssignmentPage } from "./src/pages/assignment";
import {
  AutoMountingPage,
  BodyCheckActiveBar,
  BodyCheckDialog,
  BodyProportionsAutoPage,
  BodyProportionsGameOffsetsPage,
  BodyProportionsManualPage,
  BodyProportionsScaledPage,
  createBodyCheckController,
  createLiveMountingAdapter,
  createLiveProportionsAdapter,
  ManualMountingPage,
  MountingChoosePage,
  StepMountingPage,
  StepMountingProgressModal,
  type MountingMethod,
  type StepAlgorithmChoice,
} from "./src/pages/calibration";
import { createLiveDongleDetailSource, createLiveTrackerDetailSource, DongleDetailPage, TrackerDetailPage } from "./src/pages/tracker";
import { DongleDiagnosticScopes, TrackerDiagnosticScopes } from "./src/pages/charts";
import { createNativeSettingsBackend, HomeSettings, SettingsRouter, type AppBuildInfo } from "./src/pages/settings";
import { createLiveFirmwareBackend, FirmwareToolPage, FirmwareUpdatePage } from "./src/pages/firmware";
import {
  CalibrationTab,
  createDevicesWorkspaceState,
  DevicesWorkspacePage,
  DevToolsTab,
  FirmwareTab,
  trackerDisplayName as deviceTrackerDisplayName,
  type DevicesWorkspaceTab,
} from "./src/pages/devices";
import { applyDangoFbtTheme } from "./src/themes/presets";
import { activeSansStyle } from "./src/ui/styles";
import { Badge, Button, Card, CardDescription, CardHeader, CardTitle, Icon, PROPORTIONS_PREVIEW_DEFAULT_WIDTH } from "./src/ui";
import { dispatchGamepadAction, isGamepadAction } from "./src/lib/gamepadNav";
import { FULL_COUNTDOWN_MS, MOUNTING_COUNTDOWN_MS, YAW_COUNTDOWN_MS } from "./src/lib/resetCountdown";
import {
  checkAndroidNotificationPermission,
  formatAndroidTrackingNotification,
  openAndroidNotificationSettings,
  requestAndroidNotificationPermission,
  type AndroidNotificationPermission,
} from "./src/lib/androidNotifications";
import { defaultHomeLayout, getPlatformCapabilities, supportsSteamVrOutputs } from "./src/lib/platformCapabilities";
import { formatDongleDisplayName } from "./src/lib/trackerDisplay";
import { createPersistentTrackerVelocity } from "./src/lib/trackerVelocity";
import { activateHostExtensions, navPluginPages, type PluginNavPage } from "./src/lib/plugins";
import { APP_NAME, APP_VERSION } from "./src/brand";
import "./src/themes/fonts";

function parseBuildInfo(raw: unknown): AppBuildInfo {
  const obj = raw !== null && typeof raw === "object" ? raw as Record<string, unknown> : {};
  const nativeBuild = typeof obj.build === "number" && Number.isFinite(obj.build) && obj.build > 0
    ? Math.trunc(obj.build)
    : 0;
  const shellBuild = readShellInfo()?.build ?? 0;
  const build = nativeBuild > 0
    ? nativeBuild
    : (typeof shellBuild === "number" && Number.isFinite(shellBuild) && shellBuild > 0
      ? Math.trunc(shellBuild)
      : undefined);
  return {
    name: typeof obj.name === "string" && obj.name.trim() ? obj.name : APP_NAME,
    version: typeof obj.version === "string" && obj.version.trim() ? obj.version : APP_VERSION,
    ...(build !== undefined ? { build } : {}),
    gitSha: typeof obj.gitSha === "string" && obj.gitSha.trim() ? obj.gitSha : "unknown",
    buildTime: typeof obj.buildTime === "string" ? obj.buildTime : "",
  };
}

/** Live in-process bridge backed by the Rust `DangoFbtEngineSession` (`dangofbt-host` runtime). */
function createNativeBridge(onCommandCompleted?: (command: EngineCommand, receipt: CommandReceipt) => void): {
  bridge: DangoFbtNativeBridge;
  session: DangoFbtEngineSession;
  dispose: () => void;
} {
  const session = new DangoFbtEngineSession();
  const caps = getPlatformCapabilities();
  const bridge: DangoFbtNativeBridge = {
    hidForward: platform.os === "ios" ? undefined : {
      subscribe: (listener) => session.onHidForward((value) => listener(value as HidForwardStatus)),
      run: (action) => session.hidForward(action),
    },
    deviceMgmt: {
      inspect: () => session.deviceMgmtInspect() as Promise<DeviceManagementSnapshot>,
      onSnapshot: (listener) => session.onDeviceManagement((value) => listener(value as DeviceManagementSnapshot)),
      executeAction: (action) => session.deviceMgmtExecuteAction(action) as Promise<DeviceActionOutcome>,
      executeBatchActions: (targets, action) =>
        session.deviceMgmtExecuteBatchActions(targets, action) as Promise<readonly DeviceActionResult[]>,
      startCalibration: (target, kind) =>
        session.deviceMgmtStartCalibration(target, kind) as Promise<CalibrationSessionSnapshot>,
      pollCalibration: (sessionId) =>
        session.deviceMgmtPollCalibration(sessionId) as Promise<CalibrationSessionSnapshot>,
      stopCalibrationObservation: (sessionId) =>
        session.deviceMgmtStopCalibrationObservation(sessionId) as Promise<CalibrationSessionSnapshot>,
      readDirectTcalDump: (target) => session.deviceMgmtReadDirectTcalDump(target),
      analyzeTcalDump: (text) => session.deviceMgmtAnalyzeTcalDump(text) as Promise<ThermalDumpAnalysisSnapshot>,
      exportTcalSvg: (text, path) => session.deviceMgmtExportTcalSvg(text, path),
      discoverFirmware: () => session.deviceMgmtDiscoverFirmware() as Promise<readonly FirmwareCandidateSnapshot[]>,
      refreshFirmware: (receiverSerial) => session.deviceMgmtRefreshFirmware(receiverSerial ?? null) as Promise<readonly FirmwareCandidateSnapshot[]>,
      listRemoteVersions: (channel) =>
        session.deviceMgmtListRemoteVersions(channel) as Promise<readonly RemoteFirmwareVersion[]>,
      listRemoteArtifacts: (version) =>
        session.deviceMgmtListRemoteArtifacts(version) as Promise<readonly RemoteFirmwareArtifact[]>,
      downloadRemoteFirmware: (artifact) =>
        session.deviceMgmtDownloadRemoteFirmware(artifact) as Promise<readonly DownloadedFirmwareFile[]>,
      stageLocalFirmware: (candidate, path) => session.deviceMgmtStageLocalFirmware(candidate, path),
      discardFirmwareImage: (imageRef) => session.deviceMgmtDiscardFirmwareImage(imageRef),
      matchLocalFirmwareBatch: (paths, kind) =>
        session.deviceMgmtMatchLocalFirmwareBatch(paths, kind) as Promise<readonly LocalMatchResult[]>,
      enqueueFirmware: (selections) => session.deviceMgmtEnqueueFirmware(selections) as Promise<readonly number[]>,
      firmwareJobs: () => session.deviceMgmtFirmwareJobs() as Promise<readonly UnifiedFirmwareJob[]>,
      cancelFirmwareJob: (jobId) => session.deviceMgmtCancelFirmwareJob(jobId),
      reconcileFirmwareActivation: (jobId) =>
        session.deviceMgmtReconcileFirmwareActivation(jobId) as Promise<FirmwareJobState>,
      enterDfu: (target) => session.deviceMgmtEnterDfu(target) as Promise<DeviceActionOutcome>,
      exitUf2Dfu: (volumeIdentity) => session.deviceMgmtExitUf2Dfu(volumeIdentity) as Promise<FirmwareJobState>,
      startUf2Batch: (selection) => session.deviceMgmtStartUf2Batch(selection) as Promise<Uf2BatchState>,
      stopUf2Batch: () => session.deviceMgmtStopUf2Batch(),
      uf2BatchStatus: () => session.deviceMgmtUf2BatchStatus() as Promise<Uf2BatchState | null>,
      hasActiveFirmwareJobs: () => Promise.resolve(session.deviceMgmtHasActiveFirmwareJobs()),
    },
    devTools: caps.developerRawTools
      ? {
          queryHidLog: (filter) => session.devToolsQueryHidLog(filter) as Promise<HidLogSnapshot>,
          exportHidLogRecent: (path) => session.devToolsExportHidLogRecent(path) as Promise<HidLogStats>,
          startHidLogRecording: (path) => session.devToolsStartHidLogRecording(path),
          stopHidLogRecording: () => session.devToolsStopHidLogRecording() as Promise<HidLogStats>,
          listRawCaptureSources: () => session.devToolsListRawCaptureSources() as Promise<readonly RawCaptureSource[]>,
          startRawCapture: (source, target, path) =>
            session.devToolsStartRawCapture(source, target, path) as Promise<RawCapturePreview>,
          pollRawCapture: () => session.devToolsPollRawCapture() as Promise<RawCapturePreview>,
          stopRawCapture: () => session.devToolsStopRawCapture() as Promise<RawCaptureSummary>,
          loadVqfRecording: (path) => session.devToolsLoadVqfRecording(path) as Promise<VqfReplaySnapshot>,
          pollVqfReplay: () => session.devToolsPollVqfReplay() as Promise<VqfReplaySnapshot>,
          selectVqfTrack: (index) => session.devToolsSelectVqfTrack(index) as Promise<VqfReplaySnapshot>,
          updateVqfSettings: (settings) => session.devToolsUpdateVqfSettings(settings) as Promise<VqfReplaySnapshot>,
          vqfChartPoints: (maxPoints) => session.devToolsVqfChartPoints(maxPoints) as Promise<readonly VqfChartPoint[]>,
          vqfDrift: (a?: number, b?: number) => session.devToolsVqfDrift(a ?? null, b ?? null) as Promise<VqfDrift>,
          importVqfPreset: (path) => session.devToolsImportVqfPreset(path) as Promise<VqfReplaySnapshot>,
          exportVqfPreset: (path) => session.devToolsExportVqfPreset(path),
          exportVqfZip: (path) => session.devToolsExportVqfZip(path),
        }
      : undefined,
    onOverview(listener) {
      return session.onOverview((delta) => {
        listener(delta as OverviewDelta);
      });
    },
    onUiState(listener) {
      return session.onUiState((state) => {
        listener(state as UiState);
      });
    },
    async dispatchCommand(command) {
      const receipt = (await session.dispatchCommand(command)) as CommandReceipt;
      onCommandCompleted?.(command, receipt);
      return receipt;
    },
    format(locale, key, args) {
      return NativeI18n.format(locale, key, args ?? null);
    },
    formatRich(locale, key, args) {
      const spans = NativeI18n.formatRich(locale, key, args ?? null);
      return Array.isArray(spans) ? (spans as readonly UiLocaleSpan[]) : [{ kind: "Text", text: key }];
    },
    availableLocales() {
      return NativeI18n.locales();
    },
    setFastMode(enabled) {
      session.setFastMode(enabled);
    },
    setWindowVisible(visible) {
      session.setWindowVisible(visible);
    },
    setWindowFocused(focused) {
      session.setWindowFocused(focused);
    },
    setThemeId(themeId) {
      session.setThemeId(themeId);
    },
    setLocale(locale) {
      session.setLocale(locale);
    },
  };
  return {
    bridge,
    session,
    dispose: () => session.dispose(),
  };
}

function parseTrackerRoute(route: RouteId): TrackerKey | null {
  const match = /^\/tracker\/(-?\d+)\/(-?\d+|null)$/.exec(route);
  if (!match || match[2] === "null") return null;
  const slot = Number(match[1]);
  const generation = Number(match[2]);
  if (!Number.isFinite(slot) || !Number.isFinite(generation)) return null;
  return { slot, generation };
}

function parsePendingWifi(raw: unknown): readonly PendingWifiDevice[] {
  if (!Array.isArray(raw)) return [];
  const list: PendingWifiDevice[] = [];
  for (const item of raw) {
    if (!item || typeof item !== "object") continue;
    const obj = item as Record<string, unknown>;
    if (typeof obj.id !== "string" || typeof obj.name !== "string") continue;
    list.push({
      id: obj.id,
      name: obj.name,
      address: typeof obj.address === "string" ? obj.address : undefined,
    });
  }
  return list;
}

function samePendingWifi(a: readonly PendingWifiDevice[], b: readonly PendingWifiDevice[]): boolean {
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i++) {
    if (a[i].id !== b[i].id || a[i].name !== b[i].name || a[i].address !== b[i].address) {
      return false;
    }
  }
  return true;
}

function mapArmsPose(mode: "back" | "forward" | "side" | undefined): "Back" | "Forward" | "Side" {
  if (mode === "forward") return "Forward";
  if (mode === "side") return "Side";
  return "Back";
}

interface StartupFailure {
  readonly stage: string;
  readonly endpoint: string;
  readonly addrInUse: boolean;
  readonly message: string;
}

function parseStartupFailure(raw: unknown): StartupFailure | null {
  if (!raw || typeof raw !== "object") return null;
  const obj = raw as Record<string, unknown>;
  if (typeof obj.message !== "string") return null;
  return {
    stage: typeof obj.stage === "string" ? obj.stage : "unknown",
    endpoint: typeof obj.endpoint === "string" ? obj.endpoint : "",
    addrInUse: obj.addrInUse === true,
    message: obj.message,
  };
}

export interface AppProps {
  bridge?: DangoFbtNativeBridge;
  audio?: DangoFbtAudioController;
  initialRoute?: RouteId;
  initialWidth?: number;
  windowVisible?: () => boolean;
}

export function App(props: AppProps) {
  let audioDispatchGuard = 0;
  let audioRef: DangoFbtAudioController | null = null;
  let proportionsRef: ReturnType<typeof createLiveProportionsAdapter> | undefined;
  const observeResetFeedback = createResetFeedbackObserver({
    playResetEnd: (kind) => audioRef?.playResetEnd(kind),
  });

  const nativeHandle = props.bridge
    ? null
    : createNativeBridge((command, receipt) => {
        if (command.kind === "StartHeightCalibration" || command.kind === "SetStepSwap" || command.kind === "UndoStepSwap") {
          proportionsRef?.refresh();
        } else if (command.kind === "Reset" && (command.reset.kind === "Full" || command.reset.kind === "MountingStep")) {
          proportionsRef?.refresh();
        }
        if (audioDispatchGuard > 0 || !audioRef || receipt.kind !== "Applied") return;
        if (command.kind === "SetPauseTracking") {
          audioRef.playTrackingPause(command.paused);
        }
      });

  const baseBridge = props.bridge ?? nativeHandle!.bridge;
  const activeBridge: DangoFbtNativeBridge = {
    ...baseBridge,
    onUiState(listener) {
      let lastAttempt = 0;
      let lastLocale: string | undefined;
      return baseBridge.onUiState((state) => {
        if (state.locale !== lastLocale) {
          lastLocale = state.locale;
          setNshLocale(state.locale);
        }
        listener(state);
        if (state.stepAttemptId && state.stepAttemptId !== lastAttempt) {
          lastAttempt = state.stepAttemptId;
          proportionsRef?.refresh();
        }
      });
    },
    onOverview(listener) {
      return baseBridge.onOverview((delta) => {
        observeResetFeedback(delta);
        listener(delta);
      });
    },
  };
  const store: EngineStore = createEngineStore(activeBridge);
  const startupError = signal<StartupFailure | null>(
    parseStartupFailure(nativeHandle?.session.startupError()),
  );
  const retryingStartup = signal(false);
  const wizardVrmBusy = signal(false);
  const consentBusy = signal(false);
  const capabilities = getPlatformCapabilities();
  if (capabilities.desktopLifecycle && !props.bridge) {
    void activateHostExtensions(store);
  }
  const chooseBvhPath = nativeHandle && capabilities.desktopFileDialogs
    ? () => FileDialog.saveFile({
        title: store.t("bvh-save_title"),
        fileName: "dangofbt-recording.bvh",
        filters: [{ name: "BVH", extensions: ["bvh"] }],
      })
    : undefined;
  const motion = nativeHandle && capabilities.desktopFileDialogs
    ? createMotionSession(
        store.t,
        (action, path, value, end) => nativeHandle.session.motionSession(action, path, value, end),
        (title) => FileDialog.openFile({
          title,
          filters: [{ name: "DangoFBT", extensions: [RECORDING_EXTENSION] }],
        }),
      )
    : undefined;
  const setupWizardHandled = () =>
    (nativeHandle?.session.getPreferences() as { setupWizardHandled?: boolean } | undefined)?.setupWizardHandled === true;
  const resolvedInitialWidth = props.initialWidth
    ?? (capabilities.isAndroid ? Math.min(windowSize().width || 390, 799) : undefined);
  const router = createRouter(
    props.initialRoute
      ?? (startupError()
        ? "/connecting"
        : nativeHandle && !setupWizardHandled()
          ? "/onboarding/home"
          : "/"),
    resolvedInitialWidth,
  );
  if (!props.bridge && capabilities.isAndroid) {
    cleanup(BackHandler.on("press", () => {
      if (router.goBack()) return true;
      if (router.route() !== "/") {
        router.navigate("/", { replace: true });
        return true;
      }
      return false;
    }));
  }
  const androidNotificationPermission = signal<AndroidNotificationPermission>(
    capabilities.isAndroid && !props.bridge ? "unknown" : "unavailable",
  );
  let promptedAndroidNotification = false;

  const connectedTrackerCount = computed(() => {
    let count = 0;
    for (const key of store.trackerKeys()) {
      const tracker = store.tracker(key);
      if (tracker && tracker.status.kind !== "Disconnected") count += 1;
    }
    return count;
  });

  const forwardedReceivers = computed(() => forwardedCount(store.hidForward?.status()));
  const hidModeActive = computed(() => {
    const mode = store.hidForward?.status()?.mode;
    return mode === "relay" || mode === "host";
  });
  const syncAndroidNotification = () => {
    if (!capabilities.isAndroid || !nativeHandle) return;
    const forwarded = forwardedReceivers();
    const keepAlive = hidModeActive() || forwarded > 0;
    const count = connectedTrackerCount() + forwarded;
    const { body, exitLabel } = formatAndroidTrackingNotification(store.t, count);
    const message = forwarded ? store.t("hid-forward-active", { count }) : body;
    nativeHandle.session.updateAndroidNotification(count, APP_NAME, message, exitLabel, keepAlive);
  };

  const refreshAndroidNotificationPermission = async (): Promise<AndroidNotificationPermission> => {
    if (!capabilities.isAndroid || props.bridge) return "unavailable";
    const status = await checkAndroidNotificationPermission(capabilities);
    androidNotificationPermission.set(status);
    if (status === "granted") {
      syncAndroidNotification();
    }
    return status;
  };

  const handleRequestAndroidNotificationPermission = async () => {
    if (!capabilities.isAndroid || props.bridge) return;
    const status = await requestAndroidNotificationPermission(capabilities);
    androidNotificationPermission.set(status);
    if (status === "granted") {
      syncAndroidNotification();
    }
  };

  const handleOpenAndroidNotificationSettings = async () => {
    if (!capabilities.isAndroid || props.bridge) return;
    await openAndroidNotificationSettings(capabilities);
    await refreshAndroidNotificationPermission();
  };

  if (capabilities.isAndroid && !props.bridge) {
    const keepAwake = computed(() => {
      const status = store.hidForward?.status();
      return status?.mode === "relay" && status.keepAwake;
    });
    effect(() => {
      if (lifecycle() !== "active") return;
      void store.hidForward?.run({ kind: "window", enabled: keepAwake() })
        .catch(() => console.warn("Android could not update the receiver screen setting"));
    });
    effect(() => {
      // Re-check permission on launch and whenever returning from Android App Settings.
      const lc = lifecycle();
      if (lc === "active" || androidNotificationPermission() === "unknown") {
        void refreshAndroidNotificationPermission();
      }
    });
    effect(() => {
      // Request runtime POST_NOTIFICATIONS once after onboarding completes (or on first launch to Home).
      const route = currentRoute();
      const perm = androidNotificationPermission();
      if (!promptedAndroidNotification && perm === "default" && !route.startsWith("/onboarding")) {
        promptedAndroidNotification = true;
        void handleRequestAndroidNotificationPermission();
      }
    });
    effect(() => {
      // Keep the Android foreground-service notification synced with live tracker count,
      // active remote HID role, locale, and foreground resume.
      void store.locale();
      void connectedTrackerCount();
      void forwardedReceivers();
      void hidModeActive();
      void androidNotificationPermission();
      void lifecycle();
      syncAndroidNotification();
    });
  }

  const markOnboardingHandled = () => {
    if (nativeHandle && !setupWizardHandled()) nativeHandle.session.setPreference("setupWizardHandled", true);
  };
  const retryStartup = () => {
    if (!nativeHandle || retryingStartup()) return;
    retryingStartup.set(true);
    try {
      const nextError = parseStartupFailure(nativeHandle.session.retryStartup());
      startupError.set(nextError);
      if (!nextError) {
        router.navigate(setupWizardHandled() ? "/" : "/onboarding/home", { replace: true });
      }
    } finally {
      retryingStartup.set(false);
    }
  };
  const currentRoute = () => router.route();
  const shortcutRecording = signal(false);

  let mainWindow: WindowRef | null = null;
  if (isDesktopAvailable && !props.bridge) {
    try {
      mainWindow = currentWindow();
    } catch {
      mainWindow = null;
    }
  }

  let sawForegroundLifecycle = false;
  const windowVisible = computed(() => {
    if (props.windowVisible) return props.windowVisible();
    const lc = lifecycle();
    if (lc !== "background") sawForegroundLifecycle = true;
    return isWindowSurfaceVisible(mainWindow?.state(), lc, sawForegroundLifecycle);
  });
  const windowForeground = computed(() => {
    if (props.windowVisible) return props.windowVisible();
    const lc = lifecycle();
    if (lc !== "background") sawForegroundLifecycle = true;
    return isWindowForeground(mainWindow?.state(), lc, sawForegroundLifecycle);
  });
  if (activeBridge.setWindowVisible) {
    effect(() => {
      activeBridge.setWindowVisible!(windowVisible());
    });
  }
  if (activeBridge.setWindowFocused) {
    effect(() => {
      activeBridge.setWindowFocused!(windowForeground());
    });
  }

  const isDevBuild = appInfo().development;
  const canManageExtensionStore = capabilities.desktopLifecycle && !isDevBuild;
  const extensionRevocations = nativeHandle && canManageExtensionStore
    ? createExtensionRevocationsController({
        session: nativeHandle.session,
        enabled: true,
      })
    : undefined;
  let desktopRef: DesktopIntegrationHandle | null = null;
  let updatesRef: AppUpdateController | undefined;
  let announcementsRef: AnnouncementsController | undefined;
  const settings = nativeHandle
    ? createNativeSettingsBackend({
        store,
        getPreferences: () => nativeHandle.session.getPreferences(),
        setPreference: (key, value) => nativeHandle.session.setPreference(key, value),
        getEngineSettings: () => nativeHandle.session.getEngineSettings(),
        setEngineSetting: (key, value) => nativeHandle.session.setEngineSetting(key, value),
        createProfile: (kind, name) => nativeHandle.session.createProfile(kind, name),
        duplicateProfile: (kind, source, name) => nativeHandle.session.duplicateProfile(kind, source, name),
        renameProfile: (kind, oldName, newName) => nativeHandle.session.renameProfile(kind, oldName, newName),
        deleteProfile: (kind, name) => nativeHandle.session.deleteProfile(kind, name),
        setChecklistMuted: (step, muted) => nativeHandle.session.setChecklistMuted(step, muted),
        setKeybind: (id, keys, delayMs) => nativeHandle.session.setKeybind(id, [...keys], delayMs),
        onShortcutRecordingChange: (recording) => shortcutRecording.set(recording),
        setBoneRouting: (bones, output, enabled, epoch) =>
          nativeHandle.session.setBoneRouting([...bones], output, enabled, epoch),
        gameOffsetsActive: () => currentRoute() === "/onboarding/body-proportions/game-offsets",
        previewGameOffsets: (offsets, epoch) => nativeHandle.session.previewGameOffsets(offsets, epoch),
        setGameOffsets: (offsets, epoch) => nativeHandle.session.setGameOffsets(offsets, epoch),
        listGameAvatars: (epoch) => nativeHandle.session.listGameAvatars(epoch),
        clearGameAvatar: (epoch) => nativeHandle.session.clearGameAvatar(epoch),
        setGameAvatarName: (avatarId, name, epoch) => nativeHandle.session.setGameAvatarName(avatarId, name, epoch),
        setDriverFallbackSettings: (patch, epoch) =>
          nativeHandle.session.setDriverFallbackSettings(patch, epoch),
        setVmcAvatarGlb: (name, bytes, epoch) => nativeHandle.session.setVmcAvatarGlb(name, bytes, epoch),
        addVmcAvatarGlb: (name, bytes, epoch) => nativeHandle.session.addVmcAvatarGlb(name, bytes, epoch),
        selectVmcAvatar: (id, epoch) => nativeHandle.session.selectVmcAvatar(id, epoch),
        removeVmcAvatar: (id, epoch) => nativeHandle.session.removeVmcAvatar(id, epoch),
        clearVmcAvatar: (epoch) => nativeHandle.session.clearVmcAvatar(epoch),
        setCustomSound: (slot, fileName, bytes) => nativeHandle.session.setCustomSound(slot, fileName, bytes),
        clearCustomSound: (slot) => nativeHandle.session.clearCustomSound(slot),
        onCustomSoundChanged: (slot) => {
          audioRef?.invalidateSlot(slot);
          if (!props.audio) audioRef?.preload();
        },
        pickDirectory: capabilities.desktopFileDialogs
          ? (title) => FileDialog.openFolder({ title })
          : undefined,
        selectVrcOscTarget: (targetId) => nativeHandle.session.selectVrcOscTarget(targetId),
        getVrcWarnings: () => nativeHandle.session.getVrcWarnings(),
        setVrcWarningMuted: (id, muted) => nativeHandle.session.setVrcWarningMuted(id, muted),
        getLogs: () => nativeHandle.session.getLogs(),
        getLogsRevision: () => nativeHandle.session.getLogsRevision(),
        clearLogs: () => nativeHandle.session.clearLogs(),
        listLogFiles: () => nativeHandle.session.listLogFiles(),
        readLogFile: (fileId) => nativeHandle.session.readLogFile(fileId),
        openLogsDirectory: capabilities.desktopFileDialogs
          ? () => nativeHandle.session.openLogsDirectory()
          : undefined,
        exportLogs: async (minimumLevel, options) =>
          typeof nativeHandle.session.exportLogsFiltered === "function"
            ? nativeHandle.session.exportLogsFiltered(minimumLevel, options?.source ?? null, options?.fileId ?? null)
            : nativeHandle.session.exportLogs(minimumLevel),
        logsActive: () => windowVisible() && currentRoute() === "/settings/logs",
        getConnectionHealth: () => nativeHandle.session.getConnectionHealth(),
        clearConnectionEvents: () => nativeHandle.session.clearConnectionEvents(),
        diagnosticsActive: () => windowVisible() && currentRoute() === "/settings/diagnostics",
        warningsActive: () => windowVisible() && currentRoute() === "/settings/vrc-warnings",
        routingOrDriverActive: () =>
          windowVisible()
          && (currentRoute() === "/settings/driver"
            || currentRoute() === "/settings/routing"
            || currentRoute() === "/onboarding/body-proportions/game-offsets"
            || currentRoute() === "/settings/osc/vrchat"
            || currentRoute() === "/settings/osc/vmc"),
        syncStartOnBoot: capabilities.desktopLifecycle ? syncStartOnBoot : undefined,
        readStartOnBoot: capabilities.desktopLifecycle ? readStartOnBoot : undefined,
        steamvrLifecycleSupported: () => capabilities.steamvr && nativeHandle.session.steamvrLifecycleSupported(),
        syncStartWithSteamVr: capabilities.steamvr
          ? (enabled) => nativeHandle.session.syncStartWithSteamvr(enabled)
          : undefined,
        readStartWithSteamVr: capabilities.steamvr
          ? () => nativeHandle.session.readStartWithSteamvr()
          : undefined,
        serialStart: capabilities.desktopSerialAndFlash
          ? (selection, baud) => nativeHandle.session.serialStart(selection, baud)
          : undefined,
        serialResumeAfterTool: capabilities.desktopSerialAndFlash
          ? (selection, baud) => nativeHandle.session.serialResumeAfterTool(selection, baud)
          : undefined,
        serialPoll: capabilities.desktopSerialAndFlash
          ? () => nativeHandle.session.serialPoll()
          : undefined,
        serialPollStatus: capabilities.desktopSerialAndFlash
          ? () => nativeHandle.session.serialPollStatus()
          : undefined,
        serialInspect: capabilities.desktopSerialAndFlash
          ? (port) => nativeHandle.session.serialInspect(port)
          : undefined,
        serialDisconnect: capabilities.desktopSerialAndFlash
          ? () => nativeHandle.session.serialDisconnect()
          : undefined,
        serialCloseSession: capabilities.desktopSerialAndFlash
          ? () => nativeHandle.session.serialCloseSession()
          : undefined,
        serialPauseForTool: capabilities.desktopSerialAndFlash
          ? () => nativeHandle.session.serialPauseForTool()
          : undefined,
        serialClear: capabilities.desktopSerialAndFlash
          ? (port) => nativeHandle.session.serialClear(port)
          : undefined,
        serialSendCommand: capabilities.desktopSerialAndFlash
          ? (port, command) => nativeHandle.session.serialSendCommand(port, command)
          : undefined,
        serialSendRawCommand: capabilities.desktopSerialAndFlash
          ? (port, command) => nativeHandle.session.serialSendRawCommand(port, command)
          : undefined,
        serialSetWifi: capabilities.desktopSerialAndFlash
          ? (port, ssid, password) => nativeHandle.session.serialSetWifi(port, ssid, password)
          : undefined,
        serialExportLogs: capabilities.desktopSerialAndFlash
          ? (content) => nativeHandle.session.serialExportLogs(content)
          : undefined,
        serialStop: capabilities.desktopSerialAndFlash
          ? () => nativeHandle.session.serialStop()
          : undefined,
        openConfigDirectory: capabilities.desktopFileDialogs
          ? () => nativeHandle.session.openConfigDirectory()
          : undefined,
        maintenanceStatus: capabilities.steamvr
          ? () => nativeHandle.session.maintenanceStatus()
          : undefined,
        steamvrDriverAction: capabilities.steamvr
          ? (action) => nativeHandle.session.steamvrDriverAction(action)
          : undefined,
        setBindingsProviderAutoStart: supportsSteamVrOutputs(capabilities)
          ? (enabled) => nativeHandle.session.setBindingsProviderAutoStart(enabled)
          : undefined,
        bindingsProviderAction: supportsSteamVrOutputs(capabilities)
          ? (action) => nativeHandle.session.bindingsProviderAction(action)
          : undefined,
        openAppDirectory: capabilities.desktopFileDialogs
          ? () => nativeHandle.session.openAppDirectory()
          : undefined,
        openMaintenanceTools: capabilities.desktopFileDialogs && capabilities.steamvr
          ? () => nativeHandle.session.openMaintenanceTools()
          : undefined,
        exportConfigBackupToPath: capabilities.configBackupExport
          ? (path, includeMedia, nshStorageJson) =>
              nativeHandle.session.exportConfigBackupToPath(path, includeMedia, nshStorageJson)
          : undefined,
        exportConfigBackupBytes: capabilities.configBackupExport
          ? (includeMedia, nshStorageJson) =>
              nativeHandle.session.exportConfigBackupBytes(includeMedia, nshStorageJson)
          : undefined,
        inspectConfigBackupFile: (path) => nativeHandle.session.inspectConfigBackupFile(path),
        inspectConfigBackupBytes: (bytes) => nativeHandle.session.inspectConfigBackupBytes(bytes),
        importConfigBackupFile: (path) => nativeHandle.session.importConfigBackupFile(path),
        importConfigBackupBytes: (bytes) => nativeHandle.session.importConfigBackupBytes(bytes),
        pickSaveConfigBackupPath: capabilities.desktopFileDialogs
          ? (suggestedName) => FileDialog.saveFile({
              title: store.t("settings-maintenance-backup-save_title"),
              fileName: suggestedName,
              filters: [{ name: store.t("settings-maintenance-backup-filter"), extensions: ["zip"] }],
            })
          : undefined,
        pickOpenConfigBackupPath: capabilities.desktopFileDialogs
          ? () => FileDialog.openFile({
              title: store.t("settings-maintenance-backup-open_title"),
              filters: [{ name: store.t("settings-maintenance-backup-filter"), extensions: ["zip"] }],
            })
          : undefined,
        onConfigBackupRestored: () => announcementsRef?.reloadFromStorage(),
        readRawConfig: () => nativeHandle.session.readRawConfig(),
        resetSettings: async (scope) => {
          const result = nativeHandle.session.resetSettings(scope);
          if (scope === "gui" || scope === "all") {
            await announcementsRef?.clearReadState();
          }
          return result;
        },
        getUserProportions: () => nativeHandle.session.getUserProportions(),
        setUserHeight: (standingHeightMetres, epoch) =>
          nativeHandle.session.setUserHeight(standingHeightMetres, epoch),
        setBoneProportions: (updates, resetToDefaults, epoch) =>
          nativeHandle.session.setBoneProportions(updates, resetToDefaults, epoch),
        listDisabledExtensions: canManageExtensionStore
          ? () => nativeHandle.session.listDisabledExtensions()
          : undefined,
        backupExtensionForDisable: canManageExtensionStore
          ? (id) => nativeHandle.session.backupExtensionForDisable(id)
          : undefined,
        finishDisableBackup: canManageExtensionStore
          ? (id, commit) => nativeHandle.session.finishDisableBackup(id, commit)
          : undefined,
        readDisabledExtensionBytes: canManageExtensionStore
          ? (id) => nativeHandle.session.readDisabledExtensionBytes(id)
          : undefined,
        removeDisabledExtension: canManageExtensionStore
          ? (id) => nativeHandle.session.removeDisabledExtension(id)
          : undefined,
        readExtensionFile: canManageExtensionStore
          ? (path) => nativeHandle.session.readExtensionFile(path)
          : undefined,
        inspectExtensionBytes: canManageExtensionStore
          ? (bytes) => nativeHandle.session.inspectExtensionBytes(bytes)
          : undefined,
        syncExtensionRevocations: extensionRevocations
          ? async () => { await extensionRevocations.syncNow(); }
          : undefined,
        ensureExtensionRevocationsFresh: extensionRevocations
          ? () => extensionRevocations.ensureFreshForInstall()
          : undefined,
        revokedExtensions: extensionRevocations
          ? () => extensionRevocations.revokedInstalledIds()
          : undefined,
      })
    : undefined;

  const ownedAudio = !props.audio;
  const audio = props.audio ?? createAudioController({
    enabled: () => settings?.values?.()?.resetSounds === true,
    volumePercent: () => settings?.values?.()?.resetVolumePercent ?? 100,
    readCustomSound: nativeHandle
      ? async (slot) => {
          const raw = nativeHandle.session.readCustomSound(slot);
          if (!raw) return null;
          return raw instanceof Uint8Array ? raw : new Uint8Array(raw as ArrayLike<number>);
        }
      : undefined,
  });
  audioRef = audio;
  if (ownedAudio) {
    const resetSoundsEnabled = computed(() => settings?.values?.()?.resetSounds === true);
    effect(() => {
      if (resetSoundsEnabled()) {
        untracked(() => audio.preload());
      }
    });
  }

  const resetDelaysMs = () => ({
    full: FULL_COUNTDOWN_MS,
    yaw: YAW_COUNTDOWN_MS,
    mounting: MOUNTING_COUNTDOWN_MS,
  });

  const desktopStore: EngineStore = {
    ...store,
    async requestReset(reset) {
      audioDispatchGuard += 1;
      try {
        return await store.requestReset(reset);
      } finally {
        audioDispatchGuard -= 1;
      }
    },
    async setPauseTracking(paused) {
      audioDispatchGuard += 1;
      try {
        return await store.setPauseTracking(paused);
      } finally {
        audioDispatchGuard -= 1;
      }
    },
  };

  const mountingKind = () => settings?.values?.()?.mountingMethod === "step" ? "MountingStep" : "MountingPose";
  let reconcileDeferredDriver: (() => Promise<void>) | null = null;
  const desktop = !props.bridge
    ? setupDesktopIntegrations({
        store: desktopStore,
        audio,
        getWindow: () => mainWindow,
        minimizeToTray: () => (settings?.values?.()?.closeBehavior ?? "ask") === "minimize",
        closeBehavior: () => settings?.values?.()?.closeBehavior ?? "ask",
        closeWithSteamVr: () => settings?.values?.()?.closeWithSteamVr === true,
        beforeSteamVrClose: async () => {
          await reconcileDeferredDriver?.();
        },
        trayBehaviorConfigured: () => settings?.values?.()?.trayBehaviorConfigured === true,
        onChooseMinimizeToTray: async (minimize) => {
          try {
            await settings?.set?.("closeBehavior", minimize ? "minimize" : "quit", store.profileEpoch());
          } catch (error) {
            // Best-effort persistence: never block closing/hiding if settings save fails.
            console.warn("Failed to persist closeBehavior preference", error);
          }
        },
        onDisableConnectedTrackersWarning: async () => {
          try {
            await settings?.set?.("connectedTrackersWarning", false, store.profileEpoch());
          } catch (error) {
            // Best-effort persistence: never block quitting if settings save fails.
            console.warn("Failed to persist connectedTrackersWarning preference", error);
          }
        },
        connectedTrackersWarning: () => settings?.values?.()?.connectedTrackersWarning !== false,
        shortcuts: () => settings?.shortcuts?.() ?? [],
        shortcutRecording,
        mountingKind,
        resetDelaysMs,
        beforeQuit: nativeHandle ? () => DangoFbtEngineSession.shutdownServer() : undefined,
        canRestart: () => capabilities.desktopLifecycle && !isDevBuild,
        isAppUpdateBusy: () => updatesRef?.phase() === "installing",
        readActivityBlockers: nativeHandle
          ? async () => {
              const raw = typeof nativeHandle.session.appUpdateActivityBlockersFreshAsync === "function"
                ? await nativeHandle.session.appUpdateActivityBlockersFreshAsync()
                : nativeHandle.session.appUpdateActivityBlockers();
              return parseActivityBlockers(raw);
            }
          : undefined,
      })
    : null;
  desktopRef = desktop;

  if (mainWindow && desktop) {
    mainWindow.on("closePress", () => desktop.handleWindowCloseRequest());
  }

  const rawBuildInfo = DangoFbtEngineSession.buildInfo();
  const buildInfo = parseBuildInfo(rawBuildInfo);
  const announcementsAppId = rawBuildInfo !== null
    && typeof rawBuildInfo === "object"
    && typeof (rawBuildInfo as Record<string, unknown>).appId === "string"
    && ((rawBuildInfo as Record<string, unknown>).appId as string).trim().length > 0
    ? ((rawBuildInfo as Record<string, unknown>).appId as string).trim()
    : (appInfo().id ?? "dev.dangovr.dangofbt");
  const updates = nativeHandle && capabilities.appUpdateCheck
    ? createAppUpdateController({
        session: nativeHandle.session,
        desktopSelfUpdateSupported: capabilities.desktopSelfUpdate,
        locale: () => store.locale(),
        channel: () => settings?.values?.()?.updateChannel ?? "stable",
        autoCheckUpdates: () => settings?.values?.()?.autoCheckUpdates !== false,
        lastUpdateCheckAt: () => settings?.values?.()?.lastUpdateCheckAt ?? 0,
        dismissedUpdateVersions: () => settings?.values?.()?.dismissedUpdateVersions ?? {},
        setDismissedUpdateVersions: async (versions) => {
          await settings?.set?.("dismissedUpdateVersions", versions, null);
        },
        setChannel: async (channel) => {
          await settings?.set?.("updateChannel", channel, null);
        },
        setAutoCheckUpdates: async (enabled) => {
          await settings?.set?.("autoCheckUpdates", enabled, null);
        },
        setLastUpdateCheckAt: async (timestampMs) => {
          await settings?.set?.("lastUpdateCheckAt", timestampMs, null);
        },
        restartForCommittedUpdate: () => Application.restart(),
        quitForCommittedUpdate: async () => {
          if (desktop) {
            await desktop.quitForCommittedUpdate();
            return;
          }
          try {
            await DangoFbtEngineSession.shutdownServer();
          } catch {
            // Committed updater handoff is already armed.
          } finally {
            Application.quit();
          }
        },
      })
    : undefined;
  updatesRef = updates;
  updates?.maybeStartBackgroundCheck();

  const announcements = nativeHandle
    ? createAnnouncementsController({
        session: createAnnouncementsFeedClient({
          endpoint: parseAnnouncementsEndpoint(rawBuildInfo),
          expectedAppId: announcementsAppId,
          appVersion: buildInfo.version,
          legacyStore: {
            read: async () => nativeHandle.session.readLegacyAnnouncements(),
            retire: async ({ state, cache }) => {
              nativeHandle.session.retireLegacyAnnouncements(state, cache);
            },
          },
        }),
        desktopSupported: capabilities.desktopSelfUpdate,
        locale: () => store.locale(),
        channel: () => settings?.values?.()?.updateChannel ?? "stable",
      })
    : undefined;
  announcementsRef = announcements;
  announcements?.maybeStartBackgroundRefresh();
  extensionRevocations?.maybeStartBackgroundSync();

  const continuousCalibration = nativeHandle
    ? createLiveContinuousCalibrationAdapter({
        store,
        active: () => windowVisible() && currentRoute() === "/settings/continuous-calibration",
        getContinuousCalibrationState: () => nativeHandle.session.getContinuousCalibrationState(),
        setContinuousCalibrationEnabled: (enabled) => nativeHandle.session.setContinuousCalibrationEnabled(enabled),
        setContinuousCalibrationBypass: (bypassed) => nativeHandle.session.setContinuousCalibrationBypass(bypassed),
      })
    : undefined;

  const proportions = nativeHandle
    ? createLiveProportionsAdapter({
        store,
        active: () =>
          windowVisible()
          && ((currentRoute().startsWith("/onboarding/body-proportions")
              && currentRoute() !== "/onboarding/body-proportions/game-offsets")
            || currentRoute() === "/onboarding/mounting/step"
            || currentRoute() === "/onboarding/mounting/auto"),
        getUserProportions: () => nativeHandle.session.getUserProportions(),
        onQuickStepCue: (cue) => {
          if (cue === "ready") audio.playResetInit("mounting");
          else audio.playStepFailure();
        },
        setUserHeight: (standingHeightMetres, epoch) =>
          nativeHandle.session.setUserHeight(standingHeightMetres, epoch),
        setBoneProportions: (updates, resetToDefaults, epoch) =>
          nativeHandle.session.setBoneProportions(updates, resetToDefaults, epoch),
        saveHeight: (kind, metres, epoch) => nativeHandle.session.saveHeight(kind, metres, epoch),
        setMacroProportions: (hipHeightMetres, kneeHeightMetres, epoch) =>
          nativeHandle.session.setMacroProportions(hipHeightMetres, kneeHeightMetres, epoch),
        sampleControllerHeight: (preferredSide, referenceGravity) =>
          nativeHandle.session.sampleControllerHeight(preferredSide, referenceGravity),
        evaluateQuickLegMeasure: (floor, knee, hip) =>
          nativeHandle.session.evaluateQuickLegMeasure(floor, knee, hip),
        importProportions: (json, epoch) => nativeHandle.session.importProportions(json, epoch),
        cancelHeightCalibration: () => nativeHandle.session.cancelHeightCalibration(),
        cancelStepMounting: () => nativeHandle.session.cancelStepMounting(),
        startAutoBoneRecording: (preserveUserHeight, epoch) =>
          nativeHandle.session.startAutoboneRecording(preserveUserHeight, epoch),
        finishAutoBoneRecording: (jobId) => nativeHandle.session.finishAutoboneRecording(jobId),
        cancelAutoBone: (jobId) => nativeHandle.session.cancelAutobone(jobId),
        applyAutoBone: (jobId, epoch) => nativeHandle.session.applyAutobone(jobId, epoch),
        pickExportFile: capabilities.desktopFileDialogs
          ? ({ suggestedName }) => FileDialog.saveFile({
              title: store.t("calibration-proportions-export_title"),
              fileName: suggestedName,
              filters: [{ name: "JSON", extensions: ["json"] }],
            })
          : undefined,
        exportProportions: (json, path, format) => nativeHandle.session.exportProportions(json, path, format),
      })
    : undefined;
  proportionsRef = proportions;

  const firmware = nativeHandle
    ? createLiveFirmwareBackend({
        active: () =>
          windowVisible()
          && (currentRoute() === "/firmware-update"
            || currentRoute() === "/devices/firmware"
            || currentRoute() === "/settings/firmware-tool"
            || currentRoute() === "/onboarding/firmware-tool"),
        firmwareTargets: () => nativeHandle.session.firmwareTargets(),
        firmwareJobs: () => nativeHandle.session.firmwareJobs(),
        firmwareStageLocalImage: (name, bytes) => nativeHandle.session.firmwareStageLocalImage(name, bytes),
        firmwareEnqueueOta: (targets, artifactId, version) =>
          nativeHandle.session.firmwareEnqueueOta(targets, artifactId, version),
        firmwareRetry: (jobId) => nativeHandle.session.firmwareRetry(jobId),
      })
    : undefined;

  const detailAdapter = nativeHandle
    ? {
        store,
        active: () => windowVisible(),
        getDeviceMetadata: () => nativeHandle.session.getDeviceMetadata(),
        requestDeviceFirmware: (kind: "tracker" | "dongle", id: string, force: boolean) =>
          nativeHandle.session.requestDeviceFirmware(kind, id, force),
        readTrackerImu: (key: TrackerKey, cursor: number, minIntervalMs: number) =>
          nativeHandle.session.readTrackerImu(key.slot, key.generation, cursor, minIntervalMs) as ReturnType<
            NonNullable<import("./src/pages/tracker").LiveDetailAdapter["readTrackerImu"]>
          >,
        readTrackerRadio: (key: TrackerKey, cursor: number) =>
          nativeHandle.session.readTrackerRadio(key.slot, key.generation, cursor) as ReturnType<
            NonNullable<import("./src/pages/tracker").LiveDetailAdapter["readTrackerRadio"]>
          >,
        renameDongle: (dongleId: string, name: string | null) => nativeHandle.session.renameDongle(dongleId, name),
        renameTracker: (persistentId: string, name: string | null) =>
          nativeHandle.session.renameTracker(persistentId, name),
        setTrackerMagnetometer: (persistentId: string, enabled: boolean) =>
          nativeHandle.session.setTrackerMagnetometer(persistentId, enabled),
        setTrackerBoneOffset: (
          key: TrackerKey,
          epoch: ProfileEpoch,
          bone: Bone,
          offset: { x: number; y: number; z: number },
        ) =>
          nativeHandle.session.setTrackerBoneOffset(key.slot, key.generation, epoch, bone, offset.x, offset.y, offset.z),
        magnetometerAllowed: () => settings?.values?.()?.magnetometer === true,
        forgetWifiDevice: (macOrHost: string) => nativeHandle.session.forgetWifiDevice(macOrHost),
      }
    : undefined;
  const trackerDetailSource = detailAdapter ? createLiveTrackerDetailSource(detailAdapter) : undefined;
  const dongleDetailSource = detailAdapter ? createLiveDongleDetailSource(detailAdapter) : undefined;
  const mountingAdapter = nativeHandle
    ? createLiveMountingAdapter({
        store,
        getDeviceMetadata: () => nativeHandle.session.getDeviceMetadata(),
        dispatchCommand: (command) => nativeHandle.session.dispatchCommand(command),
      })
    : undefined;
  const provisionWifi = nativeHandle
    ? createLiveWifiProvisioner({
        store,
        serialPoll: () => nativeHandle.session.serialPoll(),
        serialStart: (port, baud) => nativeHandle.session.serialStart(port, baud),
        serialSetWifi: (port, ssid, password) => nativeHandle.session.serialSetWifi(port, ssid, password),
        serialSendCommand: (port, command) => nativeHandle.session.serialSendCommand(port, command),
        serialClear: () => nativeHandle.session.serialClear(null),
        serialStop: () => nativeHandle.session.serialStop(),
        onSerialToolSuspend: () => settings?.suspendSerialForTool?.(),
        onSerialToolResume: () => settings?.resumeSerialAfterTool?.(),
        allowWifiDiscovery: (macOrAny, durationSecs) =>
          nativeHandle.session.allowWifiDiscovery(macOrAny, durationSecs),
      })
    : undefined;

  const pendingWifi = signal<readonly PendingWifiDevice[]>([], { equals: samePendingWifi });
  if (nativeHandle) {
    const updatePendingWifi = () => pendingWifi.set(parsePendingWifi(nativeHandle.session.getPendingWifiDevices()));
    effect(() => {
      if (!windowVisible() || currentRoute() !== "/") return;
      untracked(updatePendingWifi);
      const timer = setInterval(updatePendingWifi, 1000);
      return () => clearInterval(timer);
    });
  }

  const handleWifiDecision = nativeHandle
    ? async ({ id, decision }: WifiDeviceDecision) => {
        const next = nativeHandle.session.decideWifiDevice(id, decision);
        pendingWifi.set(parsePendingWifi(next));
      }
    : undefined;

  const localIp = signal<string | null>(nativeHandle ? (nativeHandle.session.getLocalIp() ?? null) : null);

  const cachedDeviceMeta = computed<DeviceMetadata | null>(() => {
    if (!nativeHandle) return null;
    // Re-read metadata when revisions, tracker roster, or dongles change.
    store.acceptedRevision();
    store.trackerKeys();
    store.dongles();
    return nativeHandle.session.getDeviceMetadata() as DeviceMetadata;
  });

  const dongleNames = computed<Readonly<Record<string, string | null | undefined>>>(() => {
    const meta = cachedDeviceMeta();
    if (!meta) return {};
    const names: Record<string, string | null | undefined> = {};
    for (const [id, info] of Object.entries(meta.dongles)) {
      const displayName = formatDongleDisplayName(id, info);
      if (displayName) names[id] = displayName;
    }
    return names;
  });

  const homeTrackerDetails: TrackerDetailsLookup | undefined = nativeHandle
    ? (key: TrackerKeyId) => {
        const row = store.tracker(key);
        const persistent = row && persistentTrackerId(row);
        const info = persistent ? cachedDeviceMeta()?.trackers[persistent] : undefined;
        if (!info) return undefined;
        return {
          name: info.customName ?? undefined,
          model: info.model?.trim() || undefined,
          manufacturer: info.manufacturer ?? undefined,
          pairingId: info.pairingId ?? undefined,
          ipAddress: info.ipAddress ?? undefined,
          macAddress: info.macAddress ?? undefined,
        };
      }
    : undefined;

  const homeColumns = computed(() => {
    const vals = settings?.values?.();
    if (!vals) return undefined;
    return {
      type: vals.colType,
      battery: vals.colBattery,
      ping: vals.colPing,
      tps: vals.colTps,
      rotation: vals.colRotation,
      temperature: vals.colTemperature,
      linearAcceleration: vals.colLinearAcceleration,
      position: vals.colPosition,
      continuousCalibration: vals.colContinuousCalibration,
      url: vals.colUrl,
      pairingId: vals.colPairingId,
    };
  });

  const homeColumnWidths = computed(() =>
    parseHomeTableColumnWidths(settings?.values?.()?.homeTableColumnWidths),
  );
  const homeColumnOrder = computed(() =>
    parseHomeTableColumnOrder(settings?.values?.()?.homeTableColumnOrder),
  );
  const homeSort = computed(() =>
    parseHomeTableSort(settings?.values?.()?.homeTableSort),
  );
  const persistentMutedChecklist = computed(() => new Set(settings?.mutedChecklist?.() ?? []));
  const checklistDetails = computed<ChecklistDetails | null>(() => {
    if (!nativeHandle) return null;
    store.checklistBits();
    store.checklistChecking?.();
    store.acceptedRevision();
    store.trackerKeys();
    const raw = nativeHandle.session.getChecklistDetails();
    return raw && typeof raw === "object" ? (raw as ChecklistDetails) : null;
  });
  const enableSteamVrDriver = nativeHandle && capabilities.steamvr
    ? async () => {
        await nativeHandle.session.enableSteamvrDriver();
        await openUrl("vrmonitor://restartsystem");
      }
    : undefined;
  const disableSteamVrHands = settings?.setRouting
    ? async () => {
        const epoch = store.profileEpoch();
        if (epoch !== null) {
          await settings.setRouting!(["LeftHand", "RightHand"], "driver", false, epoch);
        }
      }
    : undefined;
  const liveChecklistReport = computed(() => readChecklist({
    store,
    router,
    persistentMutedSteps: persistentMutedChecklist,
    details: checklistDetails,
    androidNotificationPermission: capabilities.isAndroid && !props.bridge ? androidNotificationPermission : undefined,
  }));
  const homeTrackerWarningFor = (key: TrackerKeyId) => liveChecklistReport().highlightedTrackers.get(key);
  const checklistCollapse = createChecklistCollapseState(
    () => liveChecklistReport().completion,
    () => {
      if (router.route() === "/" && !router.breakpoints().compactShell && !reduceMotion()) {
        LayoutAnimation.configureNext(LayoutAnimation.create(160, "easeInEaseOut", "opacity"));
      }
    },
  );

  const connectedImuCount = computed(() => {
    let count = 0;
    for (const key of store.trackerKeys()) {
      const row = store.tracker(key);
      if (!row || row.status.kind !== "Active") continue;
      if (row.identity.kind === "Persistent" && row.identity.hardwareId.kind !== "Driver") {
        count += 1;
      }
    }
    return count;
  });
  if (nativeHandle && capabilities.desktopLifecycle) {
    effect(() => {
      const enabled = settings?.values?.()?.discordPresence === true;
      const amount = connectedImuCount();
      const message = enabled
        ? store.t("settings-general-interface-discord_presence-message", { amount })
        : null;
      nativeHandle.session.syncDiscordPresence(enabled, message);
    });
  }

  const sidebarCameraReset = signal(0);
  const scaledCameraReset = signal(0);
  const manualCameraReset = signal(0);

  const udevBannerDismissed = signal(false);
  const udevDetailsExpanded = signal(false);
  const udevCommandCopied = signal(false);
  let udevCopyTimer: ReturnType<typeof setTimeout> | null = null;
  cleanup(() => {
    if (udevCopyTimer !== null) clearTimeout(udevCopyTimer);
  });
  const UDEV_INSTALL_COMMAND =
    `echo 'KERNEL=="hidraw*", ATTRS{idVendor}=="1209", ATTRS{idProduct}=="769[0-3]", MODE="0666"' | sudo tee /etc/udev/rules.d/99-dangofbt.rules && sudo udevadm control --reload-rules && sudo udevadm trigger`;

  async function copyUdevInstallCommand() {
    await Clipboard.writeText(UDEV_INSTALL_COMMAND);
    udevCommandCopied.set(true);
    if (udevCopyTimer !== null) clearTimeout(udevCopyTimer);
    udevCopyTimer = setTimeout(() => {
      udevCommandCopied.set(false);
      udevCopyTimer = null;
    }, 1500);
  }

  effect(() => {
    applyDangoFbtTheme(store.themeId(), {
      font: settings?.values?.()?.font,
      fallbackFont: settings?.values?.()?.fallbackFont,
      uiScalePercent: settings?.values?.()?.uiScalePercent,
      locale: store.locale(),
    });
  });

  if (nativeHandle && capabilities.desktopLifecycle) {
    const primaryRoutes: readonly RouteId[] = [
      "/",
      "/onboarding/trackers-assign",
      "/onboarding/mounting/choose",
      "/onboarding/body-proportions/scaled",
      "/devices",
      ...(motion ? ["/recordings" as const] : []),
      "/settings",
    ];
    let gamepadBusy = false;
    effect(() => {
      const focused = mainWindow?.state()?.focused !== false;
      if (!windowVisible() || !focused || shortcutRecording()) return;
      const timer = setInterval(() => {
        if (gamepadBusy) return;
        if (settings?.values?.()?.gamepadNavigation === false) return;
        const actions = nativeHandle.session.pollGamepadActions();
        if (actions.length === 0) return;
        gamepadBusy = true;
        void (async () => {
          try {
            for (const raw of actions) {
              if (!isGamepadAction(raw)) continue;
              await dispatchGamepadAction(raw, {
                onBack: () => {
                  if (!router.goBack() && router.route() !== "/") router.navigate("/");
                },
                onCycleSection: (delta) => {
                  const cur = router.route();
                  const curIdx = primaryRoutes.findIndex((route) =>
                    route === "/" ? cur === "/" : cur.startsWith(route.replace(/\/choose$|\/scaled$/, "/")),
                  );
                  const base = curIdx >= 0 ? curIdx : 0;
                  const next = (base + delta + primaryRoutes.length) % primaryRoutes.length;
                  const target = primaryRoutes[next];
                  router.navigate(target, target.startsWith("/onboarding/") ? { alonePage: true } : undefined);
                },
              });
            }
          } finally {
            gamepadBusy = false;
          }
        })();
      }, 50);
      return () => clearInterval(timer);
    });
  }
  cleanup(() => {
    extensionRevocations?.dispose();
    announcements?.dispose();
    updates?.dispose();
    if (ownedAudio) audio.dispose();
    store.dispose();
    nativeHandle?.dispose();
  });

  const isOnboarding = computed(() => currentRoute().startsWith("/onboarding"));
  const isDevices = computed(() =>
    currentRoute() === "/devices"
    || currentRoute() === "/devices/calibration"
    || currentRoute() === "/devices/firmware"
    || currentRoute() === "/devices/dev-tools"
    || (currentRoute() === "/firmware-update" && store.deviceMgmt !== undefined),
  );
  const devicesVelocityFor = createPersistentTrackerVelocity(store, () => windowVisible() && isDevices());
  const pendingCalibrationTarget = signal<string | null>(null);
  const pendingFirmwareTarget = signal<string | null>(null);
  const devicesWorkspaceState = createDevicesWorkspaceState();
  const allTrackers = computed<readonly TrackerSummary[]>(() =>
    store.trackerKeys()
      .map((key) => store.tracker(key))
      .filter((row): row is TrackerSummary => row !== undefined),
  );
  const openTrackerByPersistentId = (persistentId: string) => {
    const match = allTrackers().find((row) => persistentTrackerId(row) === persistentId);
    if (match) router.navigate(trackerRoute(match.key));
  };
  const openCalibrationFor = (persistentId: string) => {
    pendingCalibrationTarget.set(persistentId);
    router.navigate("/devices/calibration");
  };
  const openFirmwareFor = (targetId?: string) => {
    pendingFirmwareTarget.set(targetId ?? null);
    router.navigate("/devices/firmware");
  };
  const activeDevicesTab = (): DevicesWorkspaceTab => {
    const route = currentRoute();
    if (route === "/devices/calibration") return "calibration";
    if (route === "/devices/firmware" || route === "/firmware-update") return "firmware";
    if (route === "/devices/dev-tools") return "dev-tools";
    return "overview";
  };
  const navigateDevicesTab = (tab: DevicesWorkspaceTab) => {
    pendingCalibrationTarget.set(null);
    pendingFirmwareTarget.set(null);
    switch (tab) {
      case "overview": router.navigate("/devices"); break;
      case "calibration": router.navigate("/devices/calibration"); break;
      case "firmware": router.navigate("/devices/firmware"); break;
      case "dev-tools": router.navigate("/devices/dev-tools"); break;
    }
  };
  const isWizardOnboarding = computed(() => isOnboarding() && !router.alonePage());
  const isSettings = computed(() => currentRoute().startsWith("/settings"));
  const trackerTarget = computed(() => parseTrackerRoute(currentRoute()));
  const dongleTarget = computed(() => parseDongleRoute(currentRoute()));
  const pluginPageTarget = computed(() => parsePluginRoute(currentRoute()));
  const activePluginPage = computed<PluginNavPage | null>(() => {
    const id = pluginPageTarget();
    if (!id) return null;
    return navPluginPages().find((entry) => entry.id === id) ?? null;
  });

  const renderSkeleton = (
    preset: "sidebar" | "vr-mode" | "manual" | "scaled" | "default",
    reset?: () => number,
  ) => (
    <If when={windowVisible()}>
      {() => (
        <Viewport3D
          testID={`viewport-skeleton-${preset}`}
          t={store.t}
          resetCamera={reset?.()}
          class="min-h-0 flex-1 w-full"
          scene="skeleton"
          styleMode={settings?.values?.()?.skeletonMesh === false ? "lines" : "mesh"}
          cameraPreset={preset}
          throttled={!windowForeground()}
        />
      )}
    </If>
  );

  const toggleSkeletonMesh = settings?.set
    ? () => {
        const next = settings.values?.()?.skeletonMesh === false;
        void settings.set!("skeletonMesh", next, store.profileEpoch());
      }
    : undefined;

  const toggleSkeletonPreview = settings?.set
    ? () => {
        const next = settings.values?.()?.skeletonPreviewVisible === false;
        void settings.set!("skeletonPreviewVisible", next, store.profileEpoch());
      }
    : undefined;

  const selectMountingMethod = settings?.set
    ? async (method: Lowercase<MountingMethod>, algorithm?: StepAlgorithmChoice) => {
        const epoch = store.profileEpoch();
        const current = settings.values?.();
        if (algorithm && current?.stepMountingAlgorithm !== algorithm) {
          await settings.set!("stepMountingAlgorithm", algorithm, epoch);
        }
        if (current?.mountingMethod !== method) {
          await settings.set!("mountingMethod", method, epoch);
        }
      }
    : undefined;

  const sharedBodyCheck = nativeHandle && supportsSteamVrOutputs(capabilities)
    ? createBodyCheckController({
        request: () => (action, options) => nativeHandle.session.bodyCheck(action, options),
        epoch: () => store.profileEpoch(),
        onApplied: () => proportions?.refresh(),
        globalHost: true,
        t: store.t,
      })
    : undefined;

  const animateBodyCheck = () => {
    if (!reduceMotion()) {
      LayoutAnimation.configureNext(LayoutAnimation.create(160, "easeInEaseOut", "opacity"));
    }
  };

  const renderOnboardingHandoff = (handoff: OnboardingHandoff) => {
    switch (handoff.route) {
      case "/onboarding/trackers-assign":
        return (
          <BodyAssignmentPage
            store={store}
            router={router}
            alonePage={handoff.alonePage}
            trackerDetails={homeTrackerDetails}
            dongleNames={dongleNames()}
            setTapSetupMode={nativeHandle ? (enabled) => { void nativeHandle.session.setTapSetupMode(enabled); } : undefined}
            pollTapSetup={nativeHandle ? () => {
              const raw = nativeHandle.session.pollTapSetup() as { seq?: number; key?: { slot?: number; generation?: number } } | null;
              if (raw && typeof raw.seq === "number" && raw.key && typeof raw.key.slot === "number" && typeof raw.key.generation === "number") {
                return { seq: raw.seq, key: { slot: raw.key.slot, generation: raw.key.generation } };
              }
              return null;
            } : undefined}
            onAssigned={() => audio.playTapSetupCue()}
          />
        );
      case "/onboarding/firmware-tool":
        return <FirmwareToolPage backend={firmware?.toolBackend} t={store.t} />;
      case "/onboarding/mounting/choose":
        return (
          <MountingChoosePage
            store={store}
            router={router}
            alonePage={handoff.alonePage}
            armsPose={mapArmsPose(settings?.values?.()?.armsMountingResetMode)}
            mountingFeet={settings?.values?.()?.resetMountingFeet === true}
            onSelectMethod={selectMountingMethod}
            onBack={handoff.back}
          />
        );
      case "/onboarding/mounting/auto":
        return (
          <AutoMountingPage
            store={store}
            router={router}
            alonePage={handoff.alonePage}
            mountingAvailability={proportions?.poseAvailability()}
            armsPose={mapArmsPose(settings?.values?.()?.armsMountingResetMode)}
            mountingFeet={settings?.values?.()?.resetMountingFeet === true}
            fullResetDelayMs={() => resetDelaysMs().full}
            audio={audio}
            skeletonSlot={() => renderSkeleton("default")}
            onBack={handoff.back}
            onNext={handoff.next}
          />
        );
      case "/onboarding/mounting/step":
        return (
          <StepMountingPage
            store={store}
            router={router}
            alonePage={handoff.alonePage}
            quick={settings?.values?.()?.stepMountingAlgorithm === "quick"}
            stepMounting={proportions?.stepMounting() ?? null}
            onCancelStepMounting={proportions?.onCancelStepMounting}
            onStepSwap={activeBridge.dispatchCommand}
            openLogsDirectory={settings?.openLogsDirectory}
            fullResetDelayMs={() => resetDelaysMs().full}
            audio={audio}
            skeletonSlot={() => renderSkeleton("default")}
            onBack={handoff.back}
            onNext={handoff.next}
          />
        );
      case "/onboarding/mounting/manual":
        return (
          <ManualMountingPage
            store={store}
            router={router}
            alonePage={handoff.alonePage}
            mountingYawDeg={mountingAdapter?.mountingYawDeg}
            onSetMountingYaw={mountingAdapter?.onSetMountingYaw}
            onBack={handoff.back}
            onNext={handoff.next}
          />
        );
      case "/onboarding/body-proportions/auto":
        return (
          <BodyProportionsAutoPage
            store={store}
            router={router}
            alonePage={handoff.alonePage}
            heightMetres={proportions?.skeletonStandingHeightMetres() ?? null}
            footDistanceMetres={proportions?.measurements()?.find((row) => row.bone === "FOOT_DISTANCE")?.metres ?? null}
            autobone={proportions?.autobone() ?? null}
            onStartAutoBone={proportions?.onStartAutoBone}
            onFinishAutoBone={proportions?.onFinishAutoBone}
            onCancelAutoBone={proportions?.onCancelAutoBone}
            onApplyAutoBone={proportions?.onApplyAutoBone}
            fullResetDelayMs={() => resetDelaysMs().full}
            audio={audio}
            bodyCheckController={sharedBodyCheck}
            skeletonSlot={() => renderSkeleton("default")}
            previewWidth={settings?.values?.()?.proportionsPreviewWidth ?? PROPORTIONS_PREVIEW_DEFAULT_WIDTH}
            onPreviewWidthChange={settings?.set
              ? (width) => { void settings.set!("proportionsPreviewWidth", width, store.profileEpoch()); }
              : undefined}
            onBack={handoff.back}
            onNext={handoff.next}
          />
        );
      case "/onboarding/body-proportions/manual":
        return (
          <BodyProportionsManualPage
            store={store}
            router={router}
            alonePage={handoff.alonePage}
            proportions={proportions?.measurements() ?? null}
            heightMetres={proportions?.skeletonStandingHeightMetres() ?? null}
            armFromControllersAvailable={proportions?.armFromControllersAvailable() ?? false}
            onBodyLengthsApplied={proportions?.refresh}
            bodyCheckController={sharedBodyCheck}
            skeletonSlot={() => renderSkeleton("manual", manualCameraReset)}
            skeletonMesh={settings?.values?.()?.skeletonMesh !== false}
            onResetCamera={() => manualCameraReset.set(manualCameraReset() + 1)}
            onToggleSkeletonMesh={toggleSkeletonMesh}
            previewWidth={settings?.values?.()?.proportionsPreviewWidth ?? PROPORTIONS_PREVIEW_DEFAULT_WIDTH}
            onPreviewWidthChange={settings?.set
              ? (width) => { void settings.set!("proportionsPreviewWidth", width, store.profileEpoch()); }
              : undefined}
            onChangeProportions={proportions?.onChangeProportions}
            onSaveHeight={proportions?.onSaveHeight}
            onResetDefaults={proportions?.onResetDefaults}
            onImport={proportions?.onImport}
            onExport={proportions?.onExport}
            fullResetDelayMs={() => resetDelaysMs().full}
            audio={audio}
            onBack={handoff.back}
            onNext={handoff.next}
          />
        );
      case "/onboarding/body-proportions/game-offsets":
        return (
          <BodyProportionsGameOffsetsPage
            store={store}
            router={router}
            settings={settings}
            audio={audio}
            resetDelaysMs={resetDelaysMs}
            onSelectMountingMethod={selectMountingMethod}
            bodyCheckController={sharedBodyCheck}
            previewWidth={settings?.values?.()?.proportionsPreviewWidth ?? PROPORTIONS_PREVIEW_DEFAULT_WIDTH}
            onPreviewWidthChange={settings?.set
              ? (width) => { void settings.set!("proportionsPreviewWidth", width, store.profileEpoch()); }
              : undefined}
          />
        );
      case "/onboarding/body-proportions/scaled":
        return (
          <BodyProportionsScaledPage
            store={store}
            router={router}
            alonePage={handoff.alonePage}
            heightMetres={proportions?.standingHeightMetres() ?? null}
            heightCalibration={proportions?.heightCalibration() ?? null}
            eyeHeightMetres={proportions?.eyeHeightMetres()}
            skeletonEyeHeightMetres={proportions?.skeletonEyeHeightMetres()}
            eyeHeightSource={proportions?.eyeHeightSource()}
            hasStandingHeight={proportions?.hasStandingHeight()}
            macroProportions={proportions?.macroProportions() ?? null}
            onSaveHeight={proportions?.onSaveHeight}
            onSetMacroProportions={proportions?.onSetMacroProportions}
            onSampleControllerHeight={proportions?.onSampleControllerHeight}
            onPollControllerTilt={proportions?.onSampleControllerHeight}
            onEvaluateQuickLegMeasure={proportions?.onEvaluateQuickLegMeasure}
            onResetDefaults={proportions?.onResetDefaults}
            customProportions={proportions?.customProportions() ?? false}
            armFromControllersAvailable={proportions?.armFromControllersAvailable() ?? false}
            quickMeasureAvailable={proportions?.quickMeasureAvailable() ?? false}
            onApplyHeight={proportions?.onApplyHeight}
            onCancelHeightCalibration={proportions?.onCancelHeightCalibration}
            onChangeProportions={proportions?.onChangeProportions}
            skeletonSlot={() => renderSkeleton("scaled", scaledCameraReset)}
            skeletonMesh={settings?.values?.()?.skeletonMesh !== false}
            onResetCamera={() => scaledCameraReset.set(scaledCameraReset() + 1)}
            onToggleSkeletonMesh={toggleSkeletonMesh}
            fullResetDelayMs={() => resetDelaysMs().full}
            audio={audio}
            bodyCheckController={sharedBodyCheck}
            previewWidth={settings?.values?.()?.proportionsPreviewWidth ?? PROPORTIONS_PREVIEW_DEFAULT_WIDTH}
            onPreviewWidthChange={settings?.set
              ? (width) => { void settings.set!("proportionsPreviewWidth", width, store.profileEpoch()); }
              : undefined}
            onBack={handoff.back}
            onNext={handoff.next}
          />
        );
    }
  };

  const handleOnboardingComplete = async (outcome: OnboardingOutcome) => {
    markOnboardingHandled();
    if (outcome.kind !== "completed" || !settings?.set) return;
    const epoch = store.profileEpoch();
    if (outcome.usage === "mocap") {
      await settings.set("mocapMode", true, epoch);
      await settings.set("vmcEnabled", true, epoch);
      await settings.set("vrcEnabled", false, epoch);
      if (outcome.headTracker !== undefined) {
        await settings.set("resetHmdAttitude", outcome.headTracker !== "none", epoch);
      }
      if (outcome.playspace !== undefined) {
        await settings.set("armsMountingResetMode", outcome.playspace === "sitting" ? "forward" : "back", epoch);
      }
    } else if (outcome.usage === "vr-gaming") {
      await settings.set("mocapMode", false, epoch);
      await settings.set("resetHmdAttitude", true, epoch);
      if (outcome.runtime === "standalone") {
        await settings.set("vrcEnabled", true, epoch);
        await settings.set("vrcOscQuery", true, epoch);
      } else if (outcome.runtime === "steamvr") {
        await settings.set("driverEnabled", true, epoch);
      }
    }
  };

  const renderWizardVrmUpload = () => {
    if (!settings?.pickVmcAvatar || !settings.setVmcAvatar) return null;
    const loadedAvatar = () => settings.vmcAvatar?.() ?? null;
    const changeAvatar = async (pick: boolean) => {
      if (wizardVrmBusy()) return;
      wizardVrmBusy.set(true);
      const epoch = store.profileEpoch();
      try {
        const path = pick ? await settings.pickVmcAvatar!([".vrm", ".glb"]) : null;
        if (!pick || path !== null) {
          await settings.setVmcAvatar!(path, epoch);
        }
      } finally {
        wizardVrmBusy.set(false);
      }
    };
    return (
      <Card class="p-4">
        <View class="flex-row flex-wrap items-center justify-between gap-3">
          <Text class="min-w-0 flex-1 text-(length:--type-sm) text-foreground">
            {loadedAvatar() ?? store.t("settings-osc-vmc-avatar-none")}
          </Text>
          <View class="flex-row items-center gap-2">
            <Button
              size="sm"
              variant="secondary"
              label={store.t("settings-osc-vmc-avatar-pick")}
              disabled={wizardVrmBusy()}
              onPress={() => { void changeAvatar(true); }}
            />
            <If when={loadedAvatar() !== null}>
              <Button
                size="sm"
                variant="ghost"
                label={store.t("settings-osc-vmc-avatar-clear")}
                disabled={wizardVrmBusy()}
                onPress={() => { void changeAvatar(false); }}
              />
            </If>
          </View>
        </View>
      </Card>
    );
  };

  const renderStartupFailure = (failure: StartupFailure) => (
    <View class="flex-1 items-center justify-center p-6">
      <Card testID="startup-failure-card" class="w-full max-w-xl gap-4 p-6">
        <CardHeader>
          <View class="flex-row items-center gap-3">
            <Icon name="alert-triangle" size={24} tone="destructive" />
            <CardTitle>{store.t("websocket-timedout")}</CardTitle>
          </View>
          <CardDescription>{store.t("websocket-timedout-desc")}</CardDescription>
        </CardHeader>
        <View class="gap-2 rounded-lg bg-muted p-3">
          <View class="flex-row flex-wrap items-center gap-2">
            <Badge label={failure.stage} status="error" />
            <If when={failure.endpoint.length > 0}>
              <Text class="font-mono text-(length:--type-xs) text-foreground">{failure.endpoint}</Text>
            </If>
          </View>
          <Text class="text-(length:--type-xs) text-muted-foreground">{failure.message}</Text>
        </View>
        <View class="flex-row flex-wrap gap-2">
          <Button
            testID="startup-retry"
            variant="primary"
            label={store.t("crash_screen-reload")}
            disabled={retryingStartup() || !nativeHandle}
            onPress={retryStartup}
          />
          <Button
            testID="startup-open-logs"
            variant="secondary"
            label={store.t("websocket-error-logs")}
            onPress={() => {
              if (nativeHandle) {
                void nativeHandle.session.openLogsDirectory();
              } else {
                router.navigate("/settings/logs");
              }
            }}
          />
          <Button
            testID="startup-diagnostics"
            variant="ghost"
            label={store.t("settings-sidebar-logs")}
            onPress={() => router.navigate("/settings/logs")}
          />
        </View>
      </Card>
    </View>
  );

  const renderConnectingScreen = () => {
    const failure = startupError();
    if (failure) return renderStartupFailure(failure);
    return (
      <View class="flex-1 items-center justify-center p-6">
        <Card testID="connecting-card" class="w-full max-w-md items-center gap-4 p-6">
          <Icon name="activity" size={28} tone="primary" />
          <CardHeader>
            <CardTitle>{store.t("websocket-connecting")}</CardTitle>
          </CardHeader>
          <Button
            variant="secondary"
            label={store.t("onboarding-automatic_mounting-return-home")}
            onPress={() => router.navigate("/", { replace: true })}
          />
        </Card>
      </View>
    );
  };

  const renderConsentScreen = () => {
    const choose = async (consent: boolean) => {
      if (consentBusy()) return;
      consentBusy.set(true);
      try {
        if (settings?.set) {
          await settings.set("errorReportingConsent", consent, store.profileEpoch());
        }
        if (!router.goBack()) {
          router.navigate("/", { replace: true });
        }
      } finally {
        consentBusy.set(false);
      }
    };
    return (
      <View class="flex-1 items-center justify-center p-6">
        <Card testID="error-reporting-consent-card" class="w-full max-w-lg gap-4 p-6">
          <CardHeader>
            <CardTitle>{store.t("error_collection_modal-title")}</CardTitle>
            <CardDescription>{store.t("error_collection_modal-subtitle")}</CardDescription>
          </CardHeader>
          <Text class="text-(length:--type-sm) text-muted-foreground">
            {store.t("error_collection_modal-change_later")}
          </Text>
          <View class="flex-row flex-wrap justify-end gap-2">
            <Button
              testID="consent-decline"
              variant="secondary"
              label={store.t("error_collection_modal-cancel")}
              disabled={consentBusy()}
              onPress={() => { void choose(false); }}
            />
            <Button
              testID="consent-confirm"
              variant="primary"
              label={store.t("error_collection_modal-confirm")}
              disabled={consentBusy()}
              onPress={() => { void choose(true); }}
            />
          </View>
        </Card>
      </View>
    );
  };

  const changeLocale = (locale: string) =>
    settings?.set?.("locale", locale, null) ?? store.setLocale(locale);

  const renderActiveRoute = () => {
    if (isOnboarding()) {
      return (
        <OnboardingRouter
          store={store}
          router={router}
          alonePage={router.alonePage()}
          deviceMgmt={store.deviceMgmt}
          provisionWifi={provisionWifi}
          renderHandoff={renderOnboardingHandoff}
          renderVrmUpload={settings?.pickVmcAvatar && settings.setVmcAvatar ? renderWizardVrmUpload : undefined}
          onLocaleChange={changeLocale}
          onComplete={handleOnboardingComplete}
        />
      );
    }
    if (isDevices() && store.deviceMgmt) {
      const controller = store.deviceMgmt;
      const devTools = store.devTools;
      return (
        <DevicesWorkspacePage
          activeTab={activeDevicesTab()}
          onTabChange={navigateDevicesTab}
          developerMode={settings?.values?.()?.developerMode === true}
          controller={controller}
          trackers={allTrackers()}
          dongles={store.dongles()}
          metadata={cachedDeviceMeta() ?? undefined}
          velocityFor={devicesVelocityFor}
          t={store.t}
          onOpenDongle={(id) => router.navigate(dongleRoute(id))}
          onOpenTracker={openTrackerByPersistentId}
          onOpenWifiConnect={() => router.navigate("/onboarding/connect-trackers", { alonePage: true })}
          onOpenRemoteReceivers={() => router.navigate("/settings/remote-receivers")}
          onOpenConsole={capabilities.desktopSerialAndFlash ? () => router.navigate("/settings/serial") : undefined}
          onStartCalibrationFor={openCalibrationFor}
          onOpenFirmwareFor={openFirmwareFor}
          calibrationState={devicesWorkspaceState.calibration}
          renderCalibration={() => (
            <CalibrationTab
              controller={controller}
              trackers={allTrackers()}
              metadata={cachedDeviceMeta() ?? undefined}
              velocityFor={devicesVelocityFor}
              workspaceState={devicesWorkspaceState.calibration}
              initialTargetId={pendingCalibrationTarget()}
              onInitialTargetConsumed={() => pendingCalibrationTarget.set(null)}
              t={store.t}
            />
          )}
          renderFirmware={() => (
            <FirmwareTab
              controller={controller}
              trackers={allTrackers()}
              metadata={cachedDeviceMeta() ?? undefined}
              velocityFor={devicesVelocityFor}
              workspaceState={devicesWorkspaceState.firmware}
              initialTargetId={pendingFirmwareTarget()}
              onInitialTargetConsumed={() => pendingFirmwareTarget.set(null)}
              t={store.t}
              onOpenLegacySerialTool={capabilities.desktopSerialAndFlash
                ? () => router.navigate("/settings/firmware-tool")
                : undefined}
            />
          )}
          renderDevTools={devTools
            ? () => (
              <DevToolsTab
                controller={devTools}
                workspaceState={devicesWorkspaceState.devTools}
                connectedReceivers={controller.snapshot()?.receivers}
                connectedTrackers={(controller.snapshot()?.trackers ?? []).flatMap((row) => {
                  const link = row.capabilities.link;
                  if (link === "external" || !("wirelessViaReceiver" in link)) return [];
                  return [{
                    persistentId: row.persistentId,
                    name: deviceTrackerDisplayName(row, allTrackers(), cachedDeviceMeta() ?? undefined),
                    receiverSerial: link.wirelessViaReceiver.receiverSerial,
                    slot: link.wirelessViaReceiver.slot,
                    online: row.online,
                  }];
                })}
                t={store.t}
              />
            )
            : undefined}
        />
      );
    }
    // SettingsRouter switches sections in place. Reading the exact route here
    // would remount its sidebar and reset the native scroll position.
    if (isSettings()) {
      return (
        <SettingsRouter
          store={store}
          router={router}
          settings={settings}
          chooseBvhPath={chooseBvhPath}
          buildInfo={buildInfo}
          updates={updates}
          onPreviewResetSound={() => audio.playResetEnd("full")}
          onPreviewSoundSlot={(slot) => audio.previewSlot(slot)}
          androidNotificationPermission={capabilities.isAndroid && !props.bridge ? androidNotificationPermission : undefined}
          onRequestAndroidNotificationPermission={capabilities.isAndroid && !props.bridge ? handleRequestAndroidNotificationPermission : undefined}
          onOpenAndroidNotificationSettings={capabilities.isAndroid && !props.bridge ? handleOpenAndroidNotificationSettings : undefined}
          continuousCalibrationSlot={() => (
            <ContinuousCalibrationPage
              embedded
              store={store}
              continuousCalibrationState={continuousCalibration?.state}
              onUpdateContinuousCalibration={continuousCalibration?.onUpdateContinuousCalibration}
            />
          )}
          firmwareToolSlot={() => <FirmwareToolPage embedded backend={firmware?.toolBackend} t={store.t} />}
        />
      );
    }
    const route = currentRoute();
    const tracker = trackerTarget();
    if (tracker) {
      return (
        <TrackerDetailPage
          trackerKey={tracker}
          store={store}
          router={router}
          source={trackerDetailSource}
          deviceMgmt={store.deviceMgmt}
          onOpenCalibration={store.deviceMgmt ? openCalibrationFor : undefined}
          onOpenFirmware={store.deviceMgmt ? openFirmwareFor : undefined}
          charts={TrackerDiagnosticScopes}
          dateFormat={() => settings?.values?.()?.dateFormat}
          developerMode={() => settings?.values?.()?.developerMode === true}
          radioWindowSec={() => settings?.values?.()?.radioChartWindowSec}
          onRadioWindowChange={(sec) => {
            void settings?.set?.("radioChartWindowSec", sec, store.profileEpoch());
          }}
          imuViewportSlot={() => (
            <If when={windowVisible()}>
              <Viewport3D
                testID="viewport-imu"
                t={store.t}
                class="h-52 w-full overflow-hidden rounded-lg border border-border"
                scene="imu"
                trackerKey={`${tracker.slot}:${tracker.generation}`}
                throttled={!windowForeground()}
              />
            </If>
          )}
          mounting={mountingAdapter}
        />
      );
    }
    const pluginPageId = pluginPageTarget();
    if (pluginPageId) {
      const page = activePluginPage();
      if (page) {
        return (
          <Scroll class="min-h-0 flex-1" contentClass="gap-4 p-4">
            <Card class="gap-3">
              <CardTitle>{page.title}</CardTitle>
              <ErrorBoundary
                fallback={(error, reset) => (
                  <View class="gap-2">
                    <Text class="text-(length:--type-xs) text-destructive">
                      {store.t("settings-plugins-panel_error", { error: String(error) })}
                    </Text>
                    <Button
                      size="sm"
                      variant="secondary"
                      class="self-start"
                      label={store.t("settings-plugins-panel_retry")}
                      onPress={reset}
                    />
                  </View>
                )}
              >
                {() => page.render()}
              </ErrorBoundary>
            </Card>
          </Scroll>
        );
      }
      return (
        <View class="min-h-0 flex-1 items-center justify-center p-6">
          <Card class="max-w-md items-center gap-3 p-6">
            <Text class="text-center text-muted-foreground">
              {store.t("settings-plugins-page_unavailable")}
            </Text>
            <Button
              size="sm"
              variant="secondary"
              label={store.t("settings-plugins-page_back")}
              onPress={() => router.navigate("/")}
            />
          </Card>
        </View>
      );
    }
    const dongleId = dongleTarget();
    if (dongleId) {
      return (
        <DongleDetailPage
          id={dongleId}
          store={store}
          router={router}
          source={dongleDetailSource}
          deviceMgmt={store.deviceMgmt}
          onOpenFirmware={store.deviceMgmt ? openFirmwareFor : undefined}
          charts={DongleDiagnosticScopes}
          dateFormat={() => settings?.values?.()?.dateFormat}
          findSerialPort={settings?.findSerialPortForDongle}
          onOpenSerialConsole={settings?.requestSerialPort
            ? (portId) => {
                settings.requestSerialPort!(portId);
                router.navigate("/settings/serial");
              }
            : undefined}
        />
      );
    }
    switch (route) {
      case "/connecting":
        return renderConnectingScreen();
      case "/error-reporting-consent":
        return renderConsentScreen();
      case "/": {
        const failure = startupError();
        if (failure) return renderStartupFailure(failure);
        return (
          <HomePage
            store={store}
            router={router}
            motionActive={() => windowVisible()}
            defaultLayout={() => settings?.values?.()?.homeLayout ?? defaultHomeLayout(capabilities)}
            onLayoutChange={settings?.set
              ? (layout) => { void settings.set!("homeLayout", layout, store.profileEpoch()); }
              : undefined}
            trackerDisplay={() => settings?.values?.()?.trackerDisplay}
            columns={homeColumns}
            columnWidths={homeColumnWidths}
            onColumnWidthsChange={settings?.set
              ? (widths) => {
                  void settings.set!(
                    "homeTableColumnWidths",
                    serializeHomeTableColumnWidths(widths),
                    store.profileEpoch(),
                  );
                }
              : undefined}
            columnOrder={homeColumnOrder}
            onColumnOrderChange={settings?.set
              ? (order) => {
                  void settings.set!(
                    "homeTableColumnOrder",
                    serializeHomeTableColumnOrder(order),
                    store.profileEpoch(),
                  );
                }
              : undefined}
            sort={settings?.set ? homeSort : undefined}
            onSortChange={settings?.set
              ? (nextSort) => {
                  void settings.set!(
                    "homeTableSort",
                    serializeHomeTableSort(nextSort),
                    store.profileEpoch(),
                  );
                }
              : undefined}
            showBatteryVoltage={() => settings?.values?.()?.showBatteryVoltage !== false}
            showNumericSignal={() => settings?.values?.()?.showNumericSignal !== false}
            showMountingAngle={() => settings?.values?.()?.showMountingAngle !== false}
            showTrackerStatusDetails={() => settings?.values?.()?.showTrackerStatusDetails === true}
            highContrast={() => settings?.values?.()?.developerMode === true && settings?.values?.()?.highContrast === true}
            preciseRotation={() => settings?.values?.()?.developerMode === true && settings?.values?.()?.preciseRotation === true}
            rawSlimeRotation={() => settings?.values?.()?.developerMode === true && settings?.values?.()?.rawSlimeRotation === true}
            trackerWarningFor={homeTrackerWarningFor}
            resetMountingFeet={() => settings?.values?.()?.resetMountingFeet === true}
            mountingMethod={() => settings?.values?.()?.mountingMethod ?? "unknown"}
            onSelectMountingMethod={selectMountingMethod}
            homeSettingsSlot={settings
              ? () => <HomeSettings store={store} settings={settings} />
              : undefined}
            sidebarVisible={() => settings?.values?.()?.homeSidebarVisible !== false}
            onToggleSidebar={settings?.set
              ? () => {
                  const visible = settings.values?.()?.homeSidebarVisible !== false;
                  void settings.set!("homeSidebarVisible", !visible, store.profileEpoch());
                }
              : undefined}
            dongleNames={dongleNames}
            pendingWifiDevices={pendingWifi}
            onWifiDeviceDecision={handleWifiDecision}
            trackerDetails={homeTrackerDetails}
            audio={audio}
            resetDelaysMs={resetDelaysMs}
          />
        );
      }
      case "/vr-mode":
        return (
          <VrModePage
            store={store}
            mountingKind={mountingKind()}
            router={router}
            chooseBvhPath={chooseBvhPath}
            defaultBvhDirectory={() => settings?.values?.()?.bvhDirectory || undefined}
            resetDelaysMs={resetDelaysMs}
            audio={audio}
            skeletonSlot={() => renderSkeleton("vr-mode")}
          />
        );
      case "/recordings":
        return motion
          ? <RecordingsPage session={motion} router={router} locale={store.locale}
              settings={settings} profileEpoch={store.profileEpoch}
              dateFormat={() => settings?.values?.()?.dateFormat}
              openDirectory={(path) => DangoFbtEngineSession.openRecordingDirectory(path)} />
          : <Text class="p-4 text-muted-foreground">{store.t("settings-routing-legend-unsupported")}</Text>;
      case "/checklist":
        return (
          <ChecklistPage
            store={store}
            router={router}
            persistentMutedSteps={persistentMutedChecklist}
            onSetPersistentMute={settings?.setChecklistMuted}
            details={checklistDetails}
            onEnableSteamVrDriver={enableSteamVrDriver}
            onDisableSteamVrHands={disableSteamVrHands}
            androidNotificationPermission={capabilities.isAndroid && !props.bridge ? androidNotificationPermission : undefined}
            onRequestAndroidNotificationPermission={capabilities.isAndroid && !props.bridge ? handleRequestAndroidNotificationPermission : undefined}
          />
        );
      case "/firmware-update":
        return <FirmwareUpdatePage backend={firmware?.updateBackend} t={store.t} />;
      default:
        return (
          <View class="flex-1 items-center justify-center p-6">
            <Text class="text-muted-foreground">{route}</Text>
          </View>
        );
    }
  };

  return (
    <View class="min-h-0 flex-1 font-sans text-(length:--type-sm)" style={activeSansStyle()}>
      <MainLayout
        store={store}
        buildInfo={buildInfo}
        router={router}
        onWizardHome={markOnboardingHandled}
        onLocaleChange={changeLocale}
        localIp={localIp()}
        settingsProfiles={settings?.profiles?.()?.settings}
        userProfiles={settings?.profiles?.()?.user}
        availableUpdateVersion={updates ? () => updates.availableUpdateVersion() : undefined}
        updateIsSwitch={updates ? () => !!updates.offer()?.isSwitch : undefined}
        onOpenUpdatePrompt={updates ? () => updates.openPrompt() : undefined}
        announcements={announcements}
        dateFormat={() => settings?.values?.()?.dateFormat}
        serialBackground={settings?.serialBackgroundStatus}
        onDisconnectSerial={settings?.disconnectSerial}
        developerMode={() => settings?.values?.()?.developerMode === true}
        bodyCheckBar={sharedBodyCheck ? (
          <If when={sharedBodyCheck.available() && sharedBodyCheck.active() && !sharedBodyCheck.panelOpen()}>
            <BodyCheckActiveBar
              controller={sharedBodyCheck}
              flush
              showQuickLayers={windowSize().width >= 1024}
              onBeforeLayoutChange={animateBodyCheck}
            />
          </If>
        ) : undefined}
        updateBanner={(
          <If when={platform.os === "linux" && store.linuxUdevRulesMissing?.() === true && !udevBannerDismissed()}>
            <View testID="linux-udev-banner" class="gap-2 border-t border-warning/40 bg-warning/10 px-3 py-2">
              <View class="flex-row flex-wrap items-center justify-between gap-2">
                <View class="min-w-0 flex-1 gap-0.5">
                  <Text class="text-(length:--type-xs) font-semibold text-warning-text">{store.t("linux_udev-banner-title")}</Text>
                  <Text class="text-(length:--type-xs) text-muted-foreground">{store.t("linux_udev-banner-description")}</Text>
                </View>
                <View class="flex-row items-center gap-1.5">
                  <Button
                    testID="linux-udev-banner-details"
                    variant="secondary"
                    size="sm"
                    label={store.t(udevDetailsExpanded() ? "linux_udev-banner-hide_steps" : "linux_udev-banner-show_steps")}
                    onPress={() => udevDetailsExpanded.set(!udevDetailsExpanded())}
                  />
                  <Button
                    testID="linux-udev-banner-dismiss"
                    variant="ghost"
                    size="sm"
                    label={store.t("linux_udev-banner-dismiss")}
                    onPress={() => udevBannerDismissed.set(true)}
                  />
                </View>
              </View>
              <If when={udevDetailsExpanded()}>
                <View testID="linux-udev-banner-command" class="gap-2 rounded bg-background/85 px-2.5 py-2">
                  <View selectable>
                    <Text class="font-mono text-(length:--type-xs) text-foreground">
                      {UDEV_INSTALL_COMMAND}
                    </Text>
                  </View>
                  <View class="flex-row justify-end">
                    <Button
                      testID="linux-udev-banner-copy"
                      variant="secondary"
                      size="sm"
                      label={store.t(udevCommandCopied() ? "settings-about-licenses-copied" : "settings-about-licenses-copy")}
                      onPress={() => { void copyUdevInstallCommand(); }}
                    />
                  </View>
                </View>
              </If>
            </View>
          </If>
        )}
        userHeightMeters={(proportions?.hasStandingHeight()
          ? proportions.standingHeightMetres()
          : proportions?.skeletonStandingHeightMetres() ?? proportions?.standingHeightMetres()) ?? null}
        hasStandingHeight={proportions?.hasStandingHeight()}
        sidebarVisible={settings?.values?.()?.homeSidebarVisible !== false}
        sidebarWidth={settings?.values?.()?.homeSidebarWidth ?? SIDEBAR_DEFAULT_WIDTH}
        onSidebarWidthChange={settings?.set
          ? (width) => { void settings.set!("homeSidebarWidth", width, store.profileEpoch()); }
          : undefined}
        skeletonMesh={settings?.values?.()?.skeletonMesh !== false}
        skeletonPreviewVisible={settings?.values?.()?.skeletonPreviewVisible !== false}
        onResetCamera={() => sidebarCameraReset.set(sidebarCameraReset() + 1)}
        onToggleSkeletonMesh={toggleSkeletonMesh}
        onToggleSkeletonPreview={toggleSkeletonPreview}
        chooseBvhPath={chooseBvhPath}
        motion={motion}
        defaultBvhDirectory={() => settings?.values?.()?.bvhDirectory || undefined}
        skeletonSlot={() => renderSkeleton("sidebar", sidebarCameraReset)}
        checklistCollapsed={checklistCollapse.collapsed}
        onChecklistCollapsedChange={checklistCollapse.setCollapsed}
        checklistSlot={({ collapsed, onCollapsedChange }) => (
          <ChecklistSidebarWidget
            store={store}
            router={router}
            collapsed={collapsed()}
            onCollapsedChange={onCollapsedChange}
            persistentMutedSteps={persistentMutedChecklist}
            onSetPersistentMute={settings?.setChecklistMuted}
            details={checklistDetails}
            onEnableSteamVrDriver={enableSteamVrDriver}
            onDisableSteamVrHands={disableSteamVrHands}
            androidNotificationPermission={capabilities.isAndroid && !props.bridge ? androidNotificationPermission : undefined}
            onRequestAndroidNotificationPermission={capabilities.isAndroid && !props.bridge ? handleRequestAndroidNotificationPermission : undefined}
          />
        )}
      >
        {renderActiveRoute()}
      </MainLayout>
      <StepMountingProgressModal
        t={store.t}
        locale={store.locale()}
        state={proportions?.stepMounting() ?? null}
        suppressed={currentRoute() === "/onboarding/mounting/step"}
        onCancel={proportions?.onCancelStepMounting}
        onStepSwap={activeBridge.dispatchCommand}
        openLogsDirectory={settings?.openLogsDirectory}
        onRetry={async () => {
          await store.requestReset({ kind: "MountingStep" });
          proportions?.refresh();
        }}
      />
      <If when={sharedBodyCheck && sharedBodyCheck.available() && !sharedBodyCheck.hasDockedHost() ? sharedBodyCheck : null}>
        {(ctrl) => <BodyCheckDialog controller={ctrl()} onBeforeLayoutChange={animateBodyCheck} />}
      </If>
      <If when={nativeHandle !== null && supportsSteamVrOutputs(capabilities) && !startupError()}>
        <DriverUpdateDialog
          t={store.t}
          check={() => nativeHandle!.session.steamvrDriverAction("startup")}
          ignore={() => nativeHandle!.session.steamvrDriverAction("ignore")}
          steamvrExitSeq={store.steamvrExitSeq}
          onRegisterExitReconcile={(fn) => { reconcileDeferredDriver = fn; }}
        />
      </If>
      <If when={updates !== undefined}>
        <AppUpdateDialog
          updates={updates!}
          buildInfo={buildInfo}
          t={store.t}
          suppressed={isWizardOnboarding() || !windowVisible()}
        />
      </If>
      <If when={desktop !== null}>
        <CloseConfirmDialog
          t={store.t}
          prompt={() => desktop?.closePrompt() ?? null}
          remember={() => desktop?.closePromptRemember() ?? false}
          onRememberChange={(remember) => desktop?.setClosePromptRemember(remember)}
          disableWarning={() => desktop?.closePromptDisableWarning() ?? false}
          onDisableWarningChange={(disable) => desktop?.setClosePromptDisableWarning(disable)}
          onResolve={(action) => desktop?.resolveClosePrompt(action)}
        />
      </If>
    </View>
  );
}

mount(() => (
  <Window id="main" title={APP_NAME} closeOnPress={false} restoreBounds>
    <App />
  </Window>
));
