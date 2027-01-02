import { appInfo, cleanup, computed, effect, LayoutAnimation, lifecycle, linkedSignal, reduceMotion, signal, untracked, windowSize } from "nsh";
import { Application, currentWindow, FileDialog, isAvailable as isDesktopAvailable, type WindowRef } from "nsh/desktop";
import { BackHandler } from "nsh/mobile";
import { setLocale as setNshLocale } from "nsh/i18n";
import { DangoFbtEngineSession } from "dangofbt-native";
import { APP_NAME } from "../brand";
import { createNativeBridge, parseBuildInfo, parseStartupFailure, type StartupFailure } from "../bridge/createNativeBridge";
import { registerViewportWindowVisible } from "../components/Viewport3D";
import {
  createAnnouncementsController,
  createAnnouncementsFeedClient,
  createAppUpdateController,
  createAudioController,
  createExtensionRevocationsController,
  createResetFeedbackObserver,
  isWindowForeground,
  isWindowSurfaceVisible,
  parseActivityBlockers,
  parseAnnouncementsEndpoint,
  setupDesktopIntegrations,
  type AnnouncementsController,
  type AppUpdateController,
  type DangoFbtAudioController,
} from "../desktop";
import {
  checkAndroidNotificationPermission,
  formatAndroidTrackingNotification,
  openAndroidNotificationSettings,
  requestAndroidNotificationPermission,
  type AndroidNotificationPermission,
} from "../lib/androidNotifications";
import { dispatchGamepadAction, isGamepadAction } from "../lib/gamepadNav";
import { clearGameRecalibration } from "../lib/gameOutputs";
import { getPlatformCapabilities, supportsSteamVrOutputs } from "../lib/platformCapabilities";
import {
  OFFICIAL_EXTENSION_IDS,
  activateHostExtensions,
  beginUserExtensionLifecycleMutation,
  createExtensionUpdateEligibilityCheck,
  findVisibleDevicesWorkspaceTab,
  hostExtensionsReady,
  isConnectedTrackerStatus,
  navPluginPages,
  preinstallBundledExtensions,
  readUninstalledOfficialExtensionsResult,
  refreshLoadedNshExtensions,
  releaseHostExtensionsForStore,
  setRevokedInstalledExtensionIds,
  type BundledExtensionEntry,
  type PluginNavPage,
} from "../lib/plugins";
import { FULL_COUNTDOWN_MS, MOUNTING_COUNTDOWN_MS, YAW_COUNTDOWN_MS } from "../lib/resetCountdown";
import { defaultTrackerName, formatDongleDisplayName } from "../lib/trackerDisplay";
import { createPersistentTrackerVelocity } from "../lib/trackerVelocity";
import {
  createBodyCheckController,
  type LiveProportionsHandle,
  type MountingMethod,
  type StepAlgorithmChoice,
} from "../pages/calibration";
import { createChecklistCollapseState, readChecklist } from "../pages/checklist";
import {
  createDevicesWorkspaceState,
  type DevicesReturnContext,
  type DevicesWorkspaceTab,
} from "../pages/devices";
import {
  parseHomeTableColumnOrder,
  parseHomeTableColumnWidths,
  parseHomeTableSort,
  type PendingWifiDevice,
  type TrackerDetailsLookup,
  type WifiDeviceDecision,
} from "../pages/home";
import type { OnboardingOutcome } from "../pages/onboarding";
import type { SettingsBackend } from "../pages/settings";
import { createMotionSession, RECORDING_EXTENSION } from "../pages/shell/MotionSession";
import { forwardedCount } from "../store/hidForward";
import {
  createEngineStore,
  createRouter,
  parseDongleRoute,
  parsePluginRoute,
  persistentTrackerId,
  trackerKeyId,
  trackerRoute,
  type AppRouter,
  type ChecklistDetails,
  type DangoFbtNativeBridge,
  type DeviceMetadata,
  type EngineStore,
  type RouteId,
  type TrackerKey,
  type TrackerKeyId,
  type TrackerSummary,
} from "../store";
import { renderCalibrationPreview3D } from "./AppRoutes";
import { createAppDomainAdapters } from "./nativeDomainAdapters";
import { createAppSettingsBackend } from "./nativeSettingsAdapter";

export interface AppProps {
  bridge?: DangoFbtNativeBridge;
  audio?: DangoFbtAudioController;
  initialRoute?: RouteId;
  initialWidth?: number;
  windowVisible?: () => boolean;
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

interface BundledExtensionsSession {
  listBundledExtensions?: () => Promise<unknown>;
  readBundledExtensionBytes?: (id: string) => Promise<Uint8Array | ArrayLike<number>>;
}

function parseBundledExtensions(raw: unknown): readonly BundledExtensionEntry[] {
  if (!Array.isArray(raw)) return [];
  const parsed: BundledExtensionEntry[] = [];
  for (const item of raw) {
    if (!item || typeof item !== "object") continue;
    const row = item as Record<string, unknown>;
    if (
      typeof row.id !== "string"
      || !row.id
      || typeof row.build !== "number"
      || !Number.isInteger(row.build)
      || row.build < 1
    ) {
      continue;
    }
    parsed.push({
      id: row.id,
      name: typeof row.name === "string" && row.name ? row.name : row.id,
      version: typeof row.version === "string" ? row.version : "",
      build: row.build,
      api: typeof row.api === "string" ? row.api : null,
      signer: typeof row.signer === "string" ? row.signer : "",
    });
  }
  return parsed;
}

function parseDisabledExtensionIds(raw: unknown): readonly { readonly id: string }[] {
  if (!Array.isArray(raw)) return [];
  const parsed: { readonly id: string }[] = [];
  for (const item of raw) {
    if (!item || typeof item !== "object") continue;
    const id = (item as Record<string, unknown>).id;
    if (typeof id === "string" && id.length > 0) {
      parsed.push({ id });
    }
  }
  return parsed;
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

/** Initializes all app controllers, adapters, reactive state, and lifecycle cleanups under the calling owner. */
export function createAppRuntime(props: AppProps) {
  let audioDispatchGuard = 0;
  let audioRef: DangoFbtAudioController | null = null;
  let proportionsRef: LiveProportionsHandle | undefined;
  const observeResetFeedback = createResetFeedbackObserver({
    playResetEnd: (kind) => {
      if (kind === "full") clearGameRecalibration(store);
      audioRef?.playResetEnd(kind);
    },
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
  const slimeVrPid = linkedSignal<number | null | undefined>(() =>
    startupError()?.stage === "udp-tracker-bind" ? undefined : null,
  );
  const slimeVrClose = signal<"idle" | "closing" | "failed">("idle");
  effect(() => {
    const failure = startupError();
    if (!nativeHandle || failure?.stage !== "udp-tracker-bind") return;
    void nativeHandle.session.slimeVrServerPid().catch(() => null).then((pid) => {
      if (startupError() === failure) slimeVrPid.set(pid);
    });
  });
  const wizardVrmBusy = signal(false);
  const consentBusy = signal(false);
  const capabilities = getPlatformCapabilities();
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
  const baseRouter = createRouter(
    props.initialRoute
      ?? (startupError()
        ? "/connecting"
        : nativeHandle && !setupWizardHandled()
          ? "/onboarding/home"
          : "/"),
    resolvedInitialWidth,
  );
  const currentRoute = () => baseRouter.route();
  const pendingCalibrationTarget = signal<string | null>(null);
  const pendingFirmwareTarget = signal<string | null>(null);
  const homeMountingPending = signal(false);
  const devicesWorkspaceState = createDevicesWorkspaceState();
  const selectedPluginDevicesTab = linkedSignal<string | null>(() => {
    currentRoute();
    return null;
  });
  const router: AppRouter = {
    ...baseRouter,
    navigate(to, options) {
      homeMountingPending.set(false);
      if (to === "/devices" || to.startsWith("/devices/") || to === "/firmware-update") {
        pendingCalibrationTarget.set(null);
        pendingFirmwareTarget.set(null);
        selectedPluginDevicesTab.set(null);
        devicesWorkspaceState.returnContext.set(null);
      }
      baseRouter.navigate(to, options);
    },
  };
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

  const androidNotificationsEnabled = capabilities.isAndroid && !props.bridge;
  const androidNotificationPermission = signal<AndroidNotificationPermission>(
    androidNotificationsEnabled ? "unknown" : "unavailable",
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
    if (!androidNotificationsEnabled) return "unavailable";
    const status = await checkAndroidNotificationPermission(capabilities);
    androidNotificationPermission.set(status);
    if (status === "granted") {
      syncAndroidNotification();
    }
    return status;
  };

  const handleRequestAndroidNotificationPermission = async () => {
    if (!androidNotificationsEnabled) return;
    const status = await requestAndroidNotificationPermission(capabilities);
    androidNotificationPermission.set(status);
    if (status === "granted") {
      syncAndroidNotification();
    }
  };

  const handleOpenAndroidNotificationSettings = async () => {
    if (!androidNotificationsEnabled) return;
    await openAndroidNotificationSettings(capabilities);
    await refreshAndroidNotificationPermission();
  };

  if (androidNotificationsEnabled) {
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
    if (!nativeHandle || retryingStartup() || slimeVrClose() === "closing") return;
    slimeVrClose.set("idle");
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
  const closeSlimeVrAndRetry = async (failure: StartupFailure) => {
    const pid = slimeVrPid();
    if (!nativeHandle || pid == null || startupError() !== failure) return;
    if (retryingStartup() || slimeVrClose() === "closing") return;
    slimeVrClose.set("closing");
    try {
      await nativeHandle.session.closeSlimeVrServer(pid);
    } catch {
      slimeVrClose.set("failed");
      return;
    }
    slimeVrClose.set("idle");
    retryStartup();
  };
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
  cleanup(registerViewportWindowVisible(windowVisible));
  effect(() => {
    const visible = windowVisible();
    activeBridge.setWindowVisible?.(visible);
    store.deviceMgmt?.setPollingPaused?.(!visible);
  });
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
  if (extensionRevocations) {
    effect(() => {
      setRevokedInstalledExtensionIds(extensionRevocations.revokedInstalledIds());
    });
    cleanup(() => {
      setRevokedInstalledExtensionIds([]);
    });
  }
  let updatesRef: AppUpdateController | undefined;
  let announcementsRef: AnnouncementsController | undefined;
  const pendingDisableOrUninstallIds = new Map<string, number>();
  const enterPendingExtensionRemoval = (id: string): (() => void) => {
    pendingDisableOrUninstallIds.set(id, (pendingDisableOrUninstallIds.get(id) ?? 0) + 1);
    let released = false;
    return () => {
      if (released) return;
      released = true;
      const next = (pendingDisableOrUninstallIds.get(id) ?? 1) - 1;
      if (next <= 0) pendingDisableOrUninstallIds.delete(id);
      else pendingDisableOrUninstallIds.set(id, next);
    };
  };

  const baseSettings = nativeHandle
    ? createAppSettingsBackend({
        store,
        session: nativeHandle.session,
        desktopShell: nativeHandle.desktopShell,
        capabilities,
        canManageExtensionStore,
        currentRoute,
        windowVisible,
        onShortcutRecordingChange: (recording) => shortcutRecording.set(recording),
        onCustomSoundChanged: (slot) => {
          audioRef?.invalidateSlot(slot);
          if (!props.audio) audioRef?.preload();
        },
        onConfigBackupRestored: () => announcementsRef?.reloadFromStorage(),
        onResetGuiSettings: async () => {
          await announcementsRef?.clearReadState();
        },
        extensionRevocations,
      })
    : undefined;
  const settings: SettingsBackend | undefined = baseSettings
    ? {
        ...baseSettings,
        setExtensionDisabled: baseSettings.setExtensionDisabled
          ? async (id, disabled) => {
              if (!disabled) {
                await baseSettings.setExtensionDisabled!(id, false);
                return;
              }
              const endUserMutation = beginUserExtensionLifecycleMutation();
              const leavePendingRemoval = enterPendingExtensionRemoval(id);
              try {
                await updatesRef?.waitForExtensionDownload(id);
                await baseSettings.setExtensionDisabled!(id, true);
              } finally {
                leavePendingRemoval();
                endUserMutation();
              }
            }
          : undefined,
        uninstallExtension: baseSettings.uninstallExtension
          ? async (id) => {
              const endUserMutation = beginUserExtensionLifecycleMutation();
              const leavePendingRemoval = enterPendingExtensionRemoval(id);
              try {
                await updatesRef?.waitForExtensionDownload(id);
                await baseSettings.uninstallExtension!(id);
              } finally {
                leavePendingRemoval();
                endUserMutation();
              }
            }
          : undefined,
      }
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

  const mountingKind = (): "MountingStep" | "MountingPose" =>
    settings?.values?.()?.mountingMethod === "step" ? "MountingStep" : "MountingPose";
  let reconcileDeferredDriver: (() => Promise<void>) | null = null;
  const registerDeferredDriverReconcile = (fn: (() => Promise<void>) | null) => {
    reconcileDeferredDriver = fn;
  };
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
  const seenInstalledExtensionIds = new Set<string>();
  let hostActivationPromise: Promise<unknown> | null = null;
  const readLiveDisabledExtensionIds = async (): Promise<ReadonlySet<string> | null> => {
    const disabled = new Set(
      (settings?.disabledExtensions?.() ?? []).map((entry) => entry.id),
    );
    if (canManageExtensionStore && nativeHandle) {
      try {
        for (const entry of parseDisabledExtensionIds(
          await nativeHandle.session.listDisabledExtensions(),
        )) {
          disabled.add(entry.id);
        }
      } catch {
        return null;
      }
    }
    return disabled;
  };
  const readLiveInstalledExtensions = () => {
    const liveInstalled = refreshLoadedNshExtensions();
    for (const ext of liveInstalled) {
      seenInstalledExtensionIds.add(ext.id);
    }
    return liveInstalled;
  };
  const isExtensionUpdateEligible = createExtensionUpdateEligibilityCheck({
    waitForHostActivation: () => hostActivationPromise ?? undefined,
    isPendingRemoval: (id) => pendingDisableOrUninstallIds.has(id),
    readDisabledExtensionIds: readLiveDisabledExtensionIds,
    readLiveInstalledExtensions,
    seenInstalledExtensionIds,
  });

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
        candidateOfficialExtensionIds: async () => {
          if (hostActivationPromise) {
            await hostActivationPromise.catch(() => {});
          }
          const disabled = await readLiveDisabledExtensionIds();
          if (!disabled) return [];
          const uninstalled = await readUninstalledOfficialExtensionsResult();
          if (!uninstalled.ok) return [];
          const uninstalledSet = new Set(uninstalled.value);
          const liveIds = new Set(readLiveInstalledExtensions().map((ext) => ext.id));
          return OFFICIAL_EXTENSION_IDS.filter(
            (id) =>
              !pendingDisableOrUninstallIds.has(id)
              && !disabled.has(id)
              && !uninstalledSet.has(id)
              && (liveIds.has(id) || !seenInstalledExtensionIds.has(id)),
          );
        },
        isExtensionUpdateEligible,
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

  const domainAdapters = nativeHandle
    ? createAppDomainAdapters({
        store,
        session: nativeHandle.session,
        settings,
        audio,
        capabilities,
        currentRoute,
        windowVisible,
      })
    : undefined;
  const continuousCalibration = domainAdapters?.continuousCalibration;
  const proportions = domainAdapters?.proportions;
  proportionsRef = proportions;
  const firmware = domainAdapters?.firmware;
  const trackerDetailSource = domainAdapters?.trackerDetailSource;
  const dongleDetailSource = domainAdapters?.dongleDetailSource;
  const mountingAdapter = domainAdapters?.mountingAdapter;
  const provisionWifi = domainAdapters?.provisionWifi;

  const pendingWifi = signal<readonly PendingWifiDevice[]>([], { equals: samePendingWifi });
  if (nativeHandle) {
    const updatePendingWifi = () => pendingWifi.set(parsePendingWifi(nativeHandle.session.getPendingWifiDevices()));
    effect(() => {
      const route = currentRoute();
      if (!windowVisible() || (route !== "/" && route !== "/onboarding/quiz/slime-set" && route !== "/onboarding/connect-trackers")) return;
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
    ? () => nativeHandle.session.enableSteamvrDriver()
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
    settings,
    persistentMutedSteps: persistentMutedChecklist,
    details: checklistDetails,
    androidNotificationPermission: androidNotificationsEnabled ? androidNotificationPermission : undefined,
  }));
  const homeTrackerWarningFor = (key: TrackerKeyId) => liveChecklistReport().highlightedTrackers.get(key);
  const consumeHomeMountingPending = () => { homeMountingPending.set(false); };
  const triggerHomeMountingCalibration = () => {
    if (settings?.values?.()?.mountingMethod === "manual") {
      homeMountingPending.set(false);
      router.navigate("/onboarding/mounting/manual", { alonePage: true });
      return;
    }
    if (currentRoute() === "/") {
      homeMountingPending.set(true);
      return;
    }
    const unregister = baseRouter.registerBeforeNavigate?.((target) => {
      unregister?.();
      if (target === "/") homeMountingPending.set(true);
      return true;
    });
    if (!unregister) homeMountingPending.set(true);
    baseRouter.navigate("/");
    unregister?.();
  };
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
      nativeHandle.desktopShell?.syncDiscordPresence(enabled, message);
    });
  }

  const sidebarCameraReset = signal(0);
  const scaledCameraReset = signal(0);
  const manualCameraReset = signal(0);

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
    const GAMEPAD_ACTIVE_MS = 50;
    const GAMEPAD_IDLE_MS = 500;
    const GAMEPAD_ACTIVE_WINDOW_MS = 5_000;
    let gamepadBusy = false;
    let activeUntilMs = 0;
    effect(() => {
      const focused = mainWindow?.state()?.focused !== false;
      const enabled = settings?.values?.()?.gamepadNavigation !== false;
      if (!enabled || !windowVisible() || !focused || shortcutRecording()) return;
      let disposed = false;
      let timer: ReturnType<typeof setTimeout> | undefined;
      const schedule = () => {
        if (disposed) return;
        const delay = Date.now() < activeUntilMs ? GAMEPAD_ACTIVE_MS : GAMEPAD_IDLE_MS;
        timer = setTimeout(tick, delay);
      };
      const tick = () => {
        timer = undefined;
        if (disposed) return;
        if (gamepadBusy) {
          schedule();
          return;
        }
        const events = nativeHandle.desktopShell?.pollGamepadActions() ?? [];
        if (events.length === 0) {
          schedule();
          return;
        }
        activeUntilMs = Date.now() + GAMEPAD_ACTIVE_WINDOW_MS;
        gamepadBusy = true;
        void (async () => {
          try {
            for (const event of events) {
              const raw = event.action;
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
            schedule();
          }
        })();
      };
      schedule();
      return () => {
        disposed = true;
        if (timer !== undefined) clearTimeout(timer);
      };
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
  effect(() => {
    if (!isDevices() && untracked(() => devicesWorkspaceState.returnContext()) !== null) {
      devicesWorkspaceState.returnContext.set(null);
    }
  });
  const devicesVelocityFor = createPersistentTrackerVelocity(store, () => windowVisible() && isDevices());
  const allTrackers = computed<readonly TrackerSummary[]>(() =>
    store.trackerKeys()
      .map((key) => store.tracker(key))
      .filter((row): row is TrackerSummary => row !== undefined),
  );
  const resolveHostTrackerDisplayName = (persistentId: string): string => {
    const meta = cachedDeviceMeta();
    const info = meta?.trackers[persistentId];
    const customName = info?.customName?.trim();
    if (customName) return customName;
    const summary = allTrackers().find((row) => persistentTrackerId(row) === persistentId);
    if (summary) {
      return defaultTrackerName(summary, {
        model: info?.model ?? undefined,
        pairingId: info?.pairingId ?? undefined,
      });
    }
    return info?.model?.trim() || info?.customBoard?.trim() || info?.board?.trim() || persistentId;
  };
  const resolveHostTrackerKey = (persistentId: string): TrackerKeyId | null => {
    const summary = allTrackers().find(
      (row) => persistentTrackerId(row) === persistentId && isConnectedTrackerStatus(row.status),
    );
    return summary ? trackerKeyId(summary.key) : null;
  };
  const resolveHostReceiverDisplayName = (serial: string): string => {
    const rx = store.deviceMgmt?.snapshot()?.receivers.find(
      (entry) => entry.serial === serial || (Boolean(entry.dongleId) && entry.dongleId === serial),
    );
    const meta = cachedDeviceMeta();
    const info = (rx?.dongleId ? meta?.dongles[rx.dongleId] : undefined)
      ?? meta?.dongles[rx?.serial ?? serial]
      ?? meta?.dongles[serial];
    return info?.customName?.trim()
      || info?.model?.trim()
      || info?.board?.trim()
      || rx?.serial
      || serial;
  };
  const openTrackerByPersistentId = (persistentId: string) => {
    const match = allTrackers().find((row) => persistentTrackerId(row) === persistentId);
    if (match) router.navigate(trackerRoute(match.key));
  };
  const inferDetailReturnContext = (targetId?: string): DevicesReturnContext | null => {
    const route = currentRoute();
    if (route.startsWith("/tracker/") && targetId) {
      return { route, label: resolveHostTrackerDisplayName(targetId) };
    }
    const dongleId = parseDongleRoute(route);
    if (dongleId) {
      return { route, label: resolveHostReceiverDisplayName(dongleId) };
    }
    return null;
  };
  const openCalibrationFor = (persistentId: string, returnFrom?: DevicesReturnContext | null) => {
    if (!findVisibleDevicesWorkspaceTab("calibration")) {
      pendingCalibrationTarget.set(null);
      devicesWorkspaceState.returnContext.set(null);
      router.navigate("/devices");
      return;
    }
    const nextReturn = returnFrom === undefined ? inferDetailReturnContext(persistentId) : returnFrom;
    pendingCalibrationTarget.set(persistentId);
    baseRouter.navigate("/devices/calibration");
    devicesWorkspaceState.returnContext.set(nextReturn);
  };
  const openFirmwareFor = (targetId?: string, returnFrom?: DevicesReturnContext | null) => {
    const nextReturn = returnFrom === undefined ? inferDetailReturnContext(targetId) : returnFrom;
    pendingFirmwareTarget.set(targetId ?? null);
    baseRouter.navigate("/devices/firmware");
    devicesWorkspaceState.returnContext.set(nextReturn);
  };
  let hostDisposed = false;
  const hostActivation = activateHostExtensions(store, {
    renderCalibrationPreview3D: (previewProps) =>
      renderCalibrationPreview3D(previewProps, {
        t: store.t,
        windowVisible,
        windowForeground,
      }),
    developerMode: () => settings?.values?.()?.developerMode === true,
    pendingCalibrationTarget: () => pendingCalibrationTarget(),
    consumePendingCalibrationTarget: () => pendingCalibrationTarget.set(null),
    openCalibrationFor,
    openFirmwareFor,
    trackerDisplayName: resolveHostTrackerDisplayName,
    receiverDisplayName: resolveHostReceiverDisplayName,
    deviceMetadata: () => cachedDeviceMeta() ?? undefined,
    trackerKey: resolveHostTrackerKey,
    trackerVelocity: devicesVelocityFor,
    skipExternal: Boolean(props.bridge),
  }).then((results) => {
    if (!hostDisposed) {
      readLiveInstalledExtensions();
    }
    return results;
  });
  hostActivationPromise = hostActivation;
  if (nativeHandle && capabilities.desktopLifecycle && !props.bridge) {
    const bundledSession = nativeHandle.session as unknown as BundledExtensionsSession;
    if (
      typeof bundledSession.listBundledExtensions === "function"
      && typeof bundledSession.readBundledExtensionBytes === "function"
    ) {
      void (async () => {
        try {
          await hostActivation;
          if (hostDisposed) return;
          const revocationSync = extensionRevocations
            ? await extensionRevocations.waitForSettledSync().catch(() => null)
            : null;
          if (hostDisposed) return;
          if (revocationSync?.status === "deferred_trial") {
            console.warn(
              "Bundled extension startup preinstall deferred: extension revocation sync remained in deferred_trial.",
            );
            return;
          }
          const result = await preinstallBundledExtensions(store, {
            listBundledExtensions: async () =>
              parseBundledExtensions(await bundledSession.listBundledExtensions!()),
            readBundledExtensionBytes: async (id) => {
              const raw = await bundledSession.readBundledExtensionBytes!(id);
              return raw instanceof Uint8Array ? raw : new Uint8Array(raw);
            },
            listDisabledExtensions: async () =>
              parseDisabledExtensionIds(await nativeHandle.session.listDisabledExtensions()),
          });
          if (!hostDisposed && result.installedIds.length > 0) {
            for (const id of result.installedIds) {
              seenInstalledExtensionIds.add(id);
            }
            await settings?.refreshExtensions?.().catch(() => {});
          }
        } catch (error) {
          console.warn("Bundled extension startup preinstall failed:", error);
        }
      })();
    }
  }
  cleanup(() => {
    hostDisposed = true;
    releaseHostExtensionsForStore(store);
  });
  const showDevToolsTab = () =>
    settings?.values?.()?.developerMode === true && capabilities.developerRawTools;
  effect(() => {
    if (!hostExtensionsReady()) return;
    const selected = selectedPluginDevicesTab();
    if (!selected) return;
    const matched = findVisibleDevicesWorkspaceTab(selected, { showDevTools: showDevToolsTab() });
    if (matched) return;
    let cancelled = false;
    cleanup(() => { cancelled = true; });
    void Promise.resolve().then(() => {
      if (!cancelled && hostExtensionsReady() && selectedPluginDevicesTab() === selected) {
        selectedPluginDevicesTab.set(null);
      }
    });
  });
  const activeDevicesTab = (): DevicesWorkspaceTab => {
    const route = currentRoute();
    if (route === "/devices/calibration") return "calibration";
    if (route === "/devices/firmware" || route === "/firmware-update") return "firmware";
    if (route === "/devices/dev-tools") return "dev-tools";
    if (route === "/devices" && selectedPluginDevicesTab()) return selectedPluginDevicesTab()!;
    return "overview";
  };
  const navigateDevicesTab = (tab: DevicesWorkspaceTab) => {
    pendingCalibrationTarget.set(null);
    pendingFirmwareTarget.set(null);
    switch (tab) {
      case "overview":
        selectedPluginDevicesTab.set(null);
        baseRouter.navigate("/devices");
        break;
      case "calibration":
        selectedPluginDevicesTab.set(null);
        baseRouter.navigate("/devices/calibration");
        break;
      case "firmware":
        selectedPluginDevicesTab.set(null);
        baseRouter.navigate("/devices/firmware");
        break;
      case "dev-tools":
        selectedPluginDevicesTab.set(null);
        baseRouter.navigate("/devices/dev-tools");
        break;
      default:
        if (currentRoute() !== "/devices") {
          baseRouter.navigate("/devices");
        }
        selectedPluginDevicesTab.set(tab);
        break;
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

  const handleOnboardingComplete = async (outcome: OnboardingOutcome) => {
    if (outcome.kind !== "completed" || !settings?.set) {
      markOnboardingHandled();
      return;
    }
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
    markOnboardingHandled();
  };

  const changeLocale = (locale: string) =>
    settings?.set?.("locale", locale, null) ?? store.setLocale(locale);

  return {
    nativeHandle,
    activeBridge,
    store,
    router,
    capabilities,
    buildInfo,
    settings,
    audio,
    desktop,
    updates,
    announcements,
    continuousCalibration,
    proportions,
    firmware,
    trackerDetailSource,
    dongleDetailSource,
    mountingAdapter,
    provisionWifi,
    sharedBodyCheck,
    chooseBvhPath,
    motion,
    startupError,
    retryingStartup,
    slimeVrPid,
    slimeVrClose,
    closeSlimeVrAndRetry,
    wizardVrmBusy,
    consentBusy,
    currentRoute,
    windowVisible,
    windowForeground,
    localIp,
    pendingWifi,
    cachedDeviceMeta,
    dongleNames,
    homeTrackerDetails,
    homeColumns,
    homeColumnWidths,
    homeColumnOrder,
    homeSort,
    persistentMutedChecklist,
    checklistDetails,
    checklistCollapse,
    sidebarCameraReset,
    scaledCameraReset,
    manualCameraReset,
    isOnboarding,
    isWizardOnboarding,
    isDevices,
    isSettings,
    trackerTarget,
    dongleTarget,
    pluginPageTarget,
    activePluginPage,
    allTrackers,
    devicesVelocityFor,
    pendingCalibrationTarget,
    pendingFirmwareTarget,
    devicesWorkspaceState,
    androidNotificationPermission: androidNotificationsEnabled ? androidNotificationPermission : undefined,
    onRequestAndroidNotificationPermission: androidNotificationsEnabled
      ? handleRequestAndroidNotificationPermission
      : undefined,
    onOpenAndroidNotificationSettings: androidNotificationsEnabled
      ? handleOpenAndroidNotificationSettings
      : undefined,
    retryStartup,
    setupWizardHandled,
    markOnboardingHandled,
    changeLocale,
    resetDelaysMs,
    mountingKind,
    handleWifiDecision,
    enableSteamVrDriver,
    disableSteamVrHands,
    homeTrackerWarningFor,
    homeMountingPending,
    consumeHomeMountingPending,
    triggerHomeMountingCalibration,
    openTrackerByPersistentId,
    openCalibrationFor,
    openFirmwareFor,
    activeDevicesTab,
    navigateDevicesTab,
    toggleSkeletonMesh,
    toggleSkeletonPreview,
    selectMountingMethod,
    handleOnboardingComplete,
    animateBodyCheck,
    registerDeferredDriverReconcile,
  };
}

export type AppRuntime = ReturnType<typeof createAppRuntime>;
