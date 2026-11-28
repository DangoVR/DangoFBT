import { cleanup, computed, effect, mount, nativeComponent, signal, Text, View, type NativeComponentRef } from "nsh";
import { currentWindow, isAvailable as isDesktopAvailable, Window, type WindowRef } from "nsh/desktop";
import { NativeI18n, SlimeEngineSession } from "slimevr-native";
import {
  createEngineStore,
  createRouter,
  persistentTrackerId,
  type CommandReceipt,
  type DeviceMetadata,
  type EngineCommand,
  type EngineStore,
  type OverviewDelta,
  type RouteId,
  type SlimeNativeBridge,
  type TrackerKey,
  type TrackerKeyId,
  type UiLocaleSpan,
  type UiState,
} from "./src/store";
import { createAudioController, readStartOnBoot, resetSoundTypeOf, setupDesktopIntegrations, syncStartOnBoot } from "./src/desktop";
import { MainLayout } from "./src/pages/shell";
import { HomePage, type PendingWifiDevice, type TrackerDetailsLookup, type WifiDeviceDecision } from "./src/pages/home";
import { VrModePage } from "./src/pages/vr-mode";
import { ChecklistPage, ChecklistSidebarWidget } from "./src/pages/checklist";
import { createLiveStayAlignedAdapter, StayAlignedPage } from "./src/pages/stay-aligned";
import { createLiveWifiProvisioner, OnboardingRouter, type OnboardingHandoff } from "./src/pages/onboarding";
import { BodyAssignmentPage } from "./src/pages/assignment";
import {
  AutoMountingPage,
  BodyProportionsAutoPage,
  BodyProportionsManualPage,
  BodyProportionsScaledPage,
  createLiveMountingAdapter,
  createLiveProportionsAdapter,
  ManualMountingPage,
  MountingChoosePage,
  StepMountingPage,
  StepMountingProgressModal,
  type MountingMethod,
} from "./src/pages/calibration";
import { createLiveDongleDetailSource, createLiveTrackerDetailSource, DongleDetailPage, TrackerDetailPage } from "./src/pages/tracker";
import { DongleDiagnosticScopes, TrackerDiagnosticScopes } from "./src/pages/charts";
import { createNativeSettingsBackend, HomeSettings, SettingsRouter } from "./src/pages/settings";
import { createLiveFirmwareBackend, FirmwareToolPage, FirmwareUpdatePage } from "./src/pages/firmware";
import { applySlimeTheme } from "./src/themes/presets";
import "./src/themes/fonts";

/**
 * Native 3D viewport backed directly in Rust (`ext/slimevr-native` + `crates/slimevr-viewport`).
 * High-rate 61-bone poses flow directly from `slimevr-host` to `wgpu` in Rust without crossing JS.
 */
export const Viewport3D = nativeComponent<
  {
    scene: "skeleton" | "imu";
    styleMode?: "mesh" | "lines";
    cameraPreset?: "sidebar" | "vr-mode" | "manual" | "scaled" | "default";
    trackerKey?: string;
    imuModel?: "OfficialTracker" | "Extension" | "Butterfly" | "auto";
    paused?: boolean;
  },
  {
    availability: { backend: "gpu" | "projected-fallback" };
  }
>("slimevr.viewport3d", {
  props: ["scene", "styleMode", "cameraPreset", "trackerKey", "imuModel", "paused"],
  events: ["availability"],
});

/** Live in-process bridge backed by the Rust `SlimeEngineSession` (`slimevr-host` runtime). */
function createNativeBridge(onCommandCompleted?: (command: EngineCommand) => void): {
  bridge: SlimeNativeBridge;
  session: SlimeEngineSession;
  dispose: () => void;
} {
  const session = new SlimeEngineSession();
  const bridge: SlimeNativeBridge = {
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
      onCommandCompleted?.(command);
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

function parseDongleRoute(route: RouteId): string | null {
  const match = /^\/dongle\/([^/?#]+)$/.exec(route);
  return match ? decodeURIComponent(match[1]) : null;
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

function mapArmsPose(mode: "back" | "forward" | "side" | undefined): "Back" | "Forward" | "Side" {
  if (mode === "forward") return "Forward";
  if (mode === "side") return "Side";
  return "Back";
}

export interface AppProps {
  bridge?: SlimeNativeBridge;
  initialRoute?: RouteId;
  initialWidth?: number;
}

export function App(props: AppProps) {
  let audioDispatchGuard = 0;
  let audioRef: ReturnType<typeof createAudioController> | null = null;
  let stayAlignedRef: ReturnType<typeof createLiveStayAlignedAdapter> | undefined;
  let proportionsRef: ReturnType<typeof createLiveProportionsAdapter> | undefined;

  const nativeHandle = props.bridge
    ? null
    : createNativeBridge((command) => {
        if (command.kind === "StartHeightCalibration") {
          proportionsRef?.refresh();
        } else if (command.kind === "Reset" && command.reset.kind === "MountingStep") {
          proportionsRef?.refresh();
        } else if (command.kind === "StayAlignedRecordPose") {
          stayAlignedRef?.refresh();
        }
        if (audioDispatchGuard > 0 || !audioRef) return;
        if (command.kind === "Reset") {
          const sound = resetSoundTypeOf(command.reset);
          if (sound) audioRef.playResetEnd(sound);
        } else if (command.kind === "SetPauseTracking") {
          audioRef.playTrackingPause(command.paused);
        }
      });

  const store: EngineStore = createEngineStore(props.bridge ?? nativeHandle!.bridge);
  const router = createRouter(props.initialRoute ?? "/", props.initialWidth);
  const currentRoute = () => router.route();
  const shortcutRecording = signal(false);

  const settings = nativeHandle
    ? createNativeSettingsBackend({
        store,
        getPreferences: () => nativeHandle.session.getPreferences(),
        setPreference: (key, value) => nativeHandle.session.setPreference(key, value),
        getEngineSettings: () => nativeHandle.session.getEngineSettings(),
        setEngineSetting: (key, value) => nativeHandle.session.setEngineSetting(key, value),
        createProfile: (kind, name) => nativeHandle.session.createProfile(kind, name),
        deleteProfile: (kind, name) => nativeHandle.session.deleteProfile(kind, name),
        setChecklistMuted: (step, muted) => nativeHandle.session.setChecklistMuted(step, muted),
        setKeybind: (id, keys, delayMs) => nativeHandle.session.setKeybind(id, [...keys], delayMs),
        onShortcutRecordingChange: (recording) => shortcutRecording.set(recording),
        setBoneRouting: (bones, output, enabled, epoch) =>
          nativeHandle.session.setBoneRouting([...bones], output, enabled, epoch),
        setVmcAvatarGlb: (name, bytes, epoch) => nativeHandle.session.setVmcAvatarGlb(name, bytes, epoch),
        clearVmcAvatar: (epoch) => nativeHandle.session.clearVmcAvatar(epoch),
        getVrcWarnings: () => nativeHandle.session.getVrcWarnings(),
        setVrcWarningMuted: (id, muted) => nativeHandle.session.setVrcWarningMuted(id, muted),
        getLogs: () => nativeHandle.session.getLogs(),
        exportLogs: async (minimumLevel) => { nativeHandle.session.exportLogs(minimumLevel); },
        logsActive: () => currentRoute() === "/settings/logs",
        warningsActive: () => currentRoute() === "/settings/vrc-warnings",
        routingOrDriverActive: () =>
          currentRoute() === "/settings/driver" || currentRoute() === "/settings/routing",
        syncStartOnBoot,
        readStartOnBoot,
        serialStart: (selection, baud) => nativeHandle.session.serialStart(selection, baud),
        serialPoll: () => nativeHandle.session.serialPoll(),
        serialSendCommand: (port, command) => nativeHandle.session.serialSendCommand(port, command),
        serialSetWifi: (port, ssid, password) => nativeHandle.session.serialSetWifi(port, ssid, password),
        serialStop: () => nativeHandle.session.serialStop(),
        openConfigDirectory: () => nativeHandle.session.openConfigDirectory(),
        readRawConfig: () => nativeHandle.session.readRawConfig(),
      })
    : undefined;

  const audio = createAudioController({
    enabled: () => settings?.values?.()?.resetSounds === true,
    volumePercent: () => settings?.values?.()?.resetVolumePercent ?? 100,
  });
  audioRef = audio;

  let mainWindow: WindowRef | null = null;
  if (isDesktopAvailable && !props.bridge) {
    try {
      mainWindow = currentWindow();
    } catch {
      mainWindow = null;
    }
  }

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

  const desktop = !props.bridge
    ? setupDesktopIntegrations({
        store: desktopStore,
        audio,
        getWindow: () => mainWindow,
        minimizeToTray: () => settings?.values?.()?.minimizeToTray === true,
        connectedTrackersWarning: () => settings?.values?.()?.connectedTrackersWarning !== false,
        shortcuts: () => settings?.shortcuts?.() ?? [],
        shortcutRecording,
        resetDelaysMs: () => {
          const vals = settings?.values?.();
          return {
            full: (vals?.fullResetDelaySeconds ?? 0) * 1000,
            yaw: (vals?.yawResetDelaySeconds ?? 0) * 1000,
            mounting: (vals?.mountingResetDelaySeconds ?? 0) * 1000,
          };
        },
      })
    : null;

  if (mainWindow && desktop) {
    mainWindow.on("closePress", () => desktop.handleWindowCloseRequest());
  }

  const stayAligned = nativeHandle
    ? createLiveStayAlignedAdapter({
        store,
        active: () => currentRoute() === "/settings/stay-aligned",
        getStayAlignedState: () => nativeHandle.session.getStayAlignedState(),
        setStayAlignedEnabled: (enabled) => nativeHandle.session.setStayAlignedEnabled(enabled),
        setStayAlignedPoseEnabled: (pose, enabled) => nativeHandle.session.setStayAlignedPoseEnabled(pose, enabled),
        resetStayAlignedPose: (pose) => nativeHandle.session.resetStayAlignedPose(pose),
        cancelStayAlignedPoseRecording: () => nativeHandle.session.cancelStayAlignedPoseRecording(),
      })
    : undefined;
  stayAlignedRef = stayAligned;

  const proportions = nativeHandle
    ? createLiveProportionsAdapter({
        store,
        active: () =>
          currentRoute().startsWith("/onboarding/body-proportions")
          || currentRoute() === "/onboarding/mounting/step",
        getUserProportions: () => nativeHandle.session.getUserProportions(),
        setUserHeight: (standingHeightMetres, epoch) =>
          nativeHandle.session.setUserHeight(standingHeightMetres, epoch),
        setBoneProportions: (updates, resetToDefaults, epoch) =>
          nativeHandle.session.setBoneProportions(updates, resetToDefaults, epoch),
        cancelHeightCalibration: () => nativeHandle.session.cancelHeightCalibration(),
        cancelStepMounting: () => nativeHandle.session.cancelStepMounting(),
        exportProportions: (json) => nativeHandle.session.exportProportions(json),
      })
    : undefined;
  proportionsRef = proportions;

  const firmware = nativeHandle
    ? createLiveFirmwareBackend({
        active: () =>
          currentRoute() === "/firmware-update"
          || currentRoute() === "/settings/firmware-tool"
          || currentRoute() === "/onboarding/firmware-tool",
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
        getDeviceMetadata: () => nativeHandle.session.getDeviceMetadata(),
        renameDongle: (dongleId: string, name: string | null) => nativeHandle.session.renameDongle(dongleId, name),
        renameTracker: (persistentId: string, name: string | null) =>
          nativeHandle.session.renameTracker(persistentId, name),
        setTrackerMagnetometer: (persistentId: string, enabled: boolean) =>
          nativeHandle.session.setTrackerMagnetometer(persistentId, enabled),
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
        serialStop: () => nativeHandle.session.serialStop(),
        allowWifiDiscovery: (macOrAny, durationSecs) =>
          nativeHandle.session.allowWifiDiscovery(macOrAny, durationSecs),
      })
    : undefined;

  const pendingWifi = signal<readonly PendingWifiDevice[]>([]);
  if (nativeHandle) {
    let wifiTimer: ReturnType<typeof setInterval> | null = null;
    const stopWifiPoll = () => {
      if (wifiTimer !== null) {
        clearInterval(wifiTimer);
        wifiTimer = null;
      }
    };
    effect(() => {
      const onHome = currentRoute() === "/";
      stopWifiPoll();
      if (!onHome) return;
      pendingWifi.set(parsePendingWifi(nativeHandle.session.getPendingWifiDevices()));
      wifiTimer = setInterval(() => {
        pendingWifi.set(parsePendingWifi(nativeHandle.session.getPendingWifiDevices()));
      }, 1000);
    });
    cleanup(stopWifiPoll);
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
    // Re-read metadata when revisions or tracker roster change.
    store.acceptedRevision();
    store.trackerKeys();
    return nativeHandle.session.getDeviceMetadata() as DeviceMetadata;
  });

  const dongleNames = computed<Readonly<Record<string, string | null | undefined>>>(() => {
    const meta = cachedDeviceMeta();
    if (!meta) return {};
    const names: Record<string, string | null | undefined> = {};
    for (const [id, info] of Object.entries(meta.dongles)) {
      if (info.customName) names[id] = info.customName;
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
          manufacturer: info.manufacturer ?? undefined,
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
      stayAligned: vals.colStayAligned,
      url: vals.colUrl,
    };
  });

  const persistentMutedChecklist = computed(() => new Set(settings?.mutedChecklist?.() ?? []));
  const manualMountingTracker = signal<TrackerKey | undefined>(undefined);
  let sidebarViewportRef: NativeComponentRef | undefined;
  let scaledViewportRef: NativeComponentRef | undefined;
  let manualViewportRef: NativeComponentRef | undefined;

  effect(() => {
    applySlimeTheme(store.themeId(), { font: settings?.values?.()?.font });
  });
  cleanup(() => {
    audio.dispose();
    store.dispose();
    nativeHandle?.dispose();
  });

  const isOnboarding = computed(() => currentRoute().startsWith("/onboarding"));
  const isSettings = computed(() => currentRoute().startsWith("/settings"));
  const trackerTarget = computed(() => parseTrackerRoute(currentRoute()));
  const dongleTarget = computed(() => parseDongleRoute(currentRoute()));

  const renderSkeleton = (
    preset: "sidebar" | "vr-mode" | "manual" | "scaled" | "default",
    onRef?: (ref: NativeComponentRef) => void,
  ) => (
    <Viewport3D
      ref={onRef}
      class="min-h-0 flex-1 w-full"
      scene="skeleton"
      styleMode={settings?.values?.()?.skeletonMesh === false ? "lines" : "mesh"}
      cameraPreset={preset}
    />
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
    ? async (method: MountingMethod) => {
        const value = method === "Step" ? "step" : method === "Pose" ? "pose" : "manual";
        await settings.set!("mountingMethod", value, store.profileEpoch());
      }
    : undefined;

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
      case "/onboarding/mounting/auto":
        return (
          <AutoMountingPage
            store={store}
            router={router}
            armsPose={mapArmsPose(settings?.values?.()?.armsMountingResetMode)}
            mountingFeet={settings?.values?.()?.resetMountingFeet === true}
            countdownMs={(settings?.values?.()?.mountingResetDelaySeconds ?? 3) * 1000}
            skeletonSlot={renderSkeleton("default")}
            onBack={handoff.back}
            onNext={handoff.next}
          />
        );
      case "/onboarding/mounting/step":
        return (
          <StepMountingPage
            store={store}
            router={router}
            stepMounting={proportions?.stepMounting() ?? null}
            onCancelStepMounting={proportions?.onCancelStepMounting}
            skeletonSlot={renderSkeleton("default")}
            onBack={handoff.back}
            onNext={handoff.next}
          />
        );
      case "/onboarding/mounting/manual":
        return (
          <ManualMountingPage
            store={store}
            router={router}
            initialTracker={manualMountingTracker()}
            mountingYawDeg={mountingAdapter?.mountingYawDeg}
            onSetMountingYaw={mountingAdapter?.onSetMountingYaw}
            onBack={handoff.back}
            onNext={handoff.next}
          />
        );
      case "/onboarding/body-proportions/auto":
        return <BodyProportionsAutoPage store={store} router={router} onBack={handoff.back} onNext={handoff.next} />;
      case "/onboarding/body-proportions/manual":
        return (
          <BodyProportionsManualPage
            store={store}
            router={router}
            proportions={proportions?.measurements() ?? null}
            heightMetres={proportions?.standingHeightMetres() ?? null}
            skeletonSlot={renderSkeleton("manual", (ref) => { manualViewportRef = ref; })}
            skeletonMesh={settings?.values?.()?.skeletonMesh !== false}
            onResetCamera={() => manualViewportRef?.command("resetCamera")}
            onToggleSkeletonMesh={toggleSkeletonMesh}
            onChangeProportions={proportions?.onChangeProportions}
            onResetDefaults={proportions?.onResetDefaults}
            onImport={proportions?.onImport}
            onExport={proportions?.onExport}
            onBack={handoff.back}
            onNext={handoff.next}
          />
        );
      case "/onboarding/body-proportions/scaled":
        return (
          <BodyProportionsScaledPage
            store={store}
            router={router}
            heightMetres={proportions?.standingHeightMetres() ?? null}
            heightCalibration={proportions?.heightCalibration() ?? null}
            customProportions={proportions?.customProportions() ?? false}
            onApplyHeight={proportions?.onApplyHeight}
            onCancelHeightCalibration={proportions?.onCancelHeightCalibration}
            skeletonSlot={renderSkeleton("scaled", (ref) => { scaledViewportRef = ref; })}
            skeletonMesh={settings?.values?.()?.skeletonMesh !== false}
            onResetCamera={() => scaledViewportRef?.command("resetCamera")}
            onToggleSkeletonMesh={toggleSkeletonMesh}
            onBack={handoff.back}
            onNext={handoff.next}
          />
        );
    }
  };

  const renderActiveRoute = () => {
    const route = currentRoute();
    if (isOnboarding()) {
      if (route === "/onboarding/mounting/choose") {
        return (
          <MountingChoosePage
            store={store}
            router={router}
            onSelectMethod={selectMountingMethod}
            onBack={() => router.goBack()}
            onNext={() => router.navigate("/onboarding/body-proportions/scaled")}
          />
        );
      }
      return (
        <OnboardingRouter
          store={store}
          router={router}
          alonePage={router.alonePage()}
          provisionWifi={provisionWifi}
          renderHandoff={renderOnboardingHandoff}
          onComplete={() => router.navigate("/", { replace: true })}
        />
      );
    }
    if (isSettings()) {
      return (
        <SettingsRouter
          store={store}
          router={router}
          settings={settings}
          stayAlignedSlot={() => (
            <StayAlignedPage
              store={store}
              stayAlignedState={stayAligned?.state}
              onUpdateStayAligned={stayAligned?.onUpdateStayAligned}
              onCancelPoseRecording={stayAligned?.onCancelPoseRecording}
            />
          )}
          firmwareToolSlot={() => <FirmwareToolPage backend={firmware?.toolBackend} t={store.t} />}
        />
      );
    }
    const tracker = trackerTarget();
    if (tracker) {
      return (
        <TrackerDetailPage
          trackerKey={tracker}
          store={store}
          router={router}
          source={trackerDetailSource}
          charts={TrackerDiagnosticScopes}
          imuViewportSlot={
            <Viewport3D class="h-52 w-full" scene="imu" trackerKey={`${tracker.slot}:${tracker.generation}`} />
          }
          onManualMounting={(key) => {
            manualMountingTracker.set(key);
            router.navigate("/onboarding/mounting/manual");
          }}
        />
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
          charts={DongleDiagnosticScopes}
        />
      );
    }
    switch (route) {
      case "/":
        return (
          <HomePage
            store={store}
            router={router}
            defaultLayout={settings?.values?.()?.homeLayout}
            onLayoutChange={settings?.set
              ? (layout) => { void settings.set!("homeLayout", layout, store.profileEpoch()); }
              : undefined}
            trackerDisplay={settings?.values?.()?.trackerDisplay}
            columns={homeColumns()}
            showBatteryVoltage={settings?.values?.()?.showBatteryVoltage !== false}
            showNumericSignal={settings?.values?.()?.showNumericSignal !== false}
            resetMountingFeet={settings?.values?.()?.resetMountingFeet === true}
            mountingMethod={settings?.values?.()?.mountingMethod ?? "unknown"}
            onSelectMountingMethod={settings?.set
              ? (method) => settings.set!("mountingMethod", method, store.profileEpoch())
              : undefined}
            homeSettingsSlot={settings
              ? () => <HomeSettings store={store} settings={settings} />
              : undefined}
            dongleNames={dongleNames()}
            pendingWifiDevices={pendingWifi()}
            onWifiDeviceDecision={handleWifiDecision}
            trackerDetails={homeTrackerDetails}
          />
        );
      case "/vr-mode":
        return <VrModePage store={store} router={router} skeletonSlot={renderSkeleton("vr-mode")} />;
      case "/checklist":
        return (
          <ChecklistPage
            store={store}
            router={router}
            persistentMutedSteps={persistentMutedChecklist}
            onSetPersistentMute={settings?.setChecklistMuted}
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
    <View class="min-h-0 flex-1">
      <MainLayout
        store={store}
        router={router}
        localIp={localIp()}
        settingsProfiles={settings?.profiles?.()?.settings}
        userProfiles={settings?.profiles?.()?.user}
        userHeightMeters={proportions?.standingHeightMetres() ?? null}
        skeletonMesh={settings?.values?.()?.skeletonMesh !== false}
        skeletonPreviewVisible={settings?.values?.()?.skeletonPreviewVisible !== false}
        onResetCamera={() => sidebarViewportRef?.command("resetCamera")}
        onToggleSkeletonMesh={toggleSkeletonMesh}
        onToggleSkeletonPreview={toggleSkeletonPreview}
        skeletonSlot={() => renderSkeleton("sidebar", (ref) => { sidebarViewportRef = ref; })}
        checklistSlot={({ collapsed, onCollapsedChange }) => (
          <ChecklistSidebarWidget
            store={store}
            router={router}
            collapsed={collapsed()}
            onCollapsedChange={onCollapsedChange}
            persistentMutedSteps={persistentMutedChecklist}
            onSetPersistentMute={settings?.setChecklistMuted}
          />
        )}
      >
        {renderActiveRoute()}
      </MainLayout>
      <StepMountingProgressModal
        t={store.t}
        state={currentRoute() === "/onboarding/mounting/step" ? null : (proportions?.stepMounting() ?? null)}
        onCancel={proportions?.onCancelStepMounting}
        onRetry={async () => {
          await store.requestReset({ kind: "MountingStep" });
          proportions?.refresh();
        }}
      />
    </View>
  );
}

mount(() => (
  <Window id="main" title="SlimeVR" closeOnPress={false}>
    <App />
  </Window>
));
