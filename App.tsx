import { cleanup, computed, effect, mount, nativeComponent, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n, SlimeEngineSession } from "slimevr-native";
import {
  createEngineStore,
  createRouter,
  type CommandReceipt,
  type EngineStore,
  type OverviewDelta,
  type RouteId,
  type SlimeNativeBridge,
  type TrackerKey,
  type UiLocaleSpan,
  type UiState,
} from "./src/store";
import { MainLayout } from "./src/pages/shell";
import { HomePage } from "./src/pages/home";
import { VrModePage } from "./src/pages/vr-mode";
import { ChecklistPage, ChecklistSidebarWidget } from "./src/pages/checklist";
import { StayAlignedPage } from "./src/pages/stay-aligned";
import { createLiveWifiProvisioner, OnboardingRouter, type OnboardingHandoff } from "./src/pages/onboarding";
import { BodyAssignmentPage } from "./src/pages/assignment";
import {
  AutoMountingPage,
  BodyProportionsAutoPage,
  BodyProportionsManualPage,
  BodyProportionsScaledPage,
  createLiveMountingAdapter,
  ManualMountingPage,
  MountingChoosePage,
  StepMountingPage,
} from "./src/pages/calibration";
import { createLiveDongleDetailSource, createLiveTrackerDetailSource, DongleDetailPage, TrackerDetailPage } from "./src/pages/tracker";
import { DongleDiagnosticScopes, TrackerDiagnosticScopes } from "./src/pages/charts";
import { createNativeSettingsBackend, SettingsRouter } from "./src/pages/settings";
import { FirmwareToolPage, FirmwareUpdatePage } from "./src/pages/firmware";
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
  },
  {
    availability: { backend: "gpu" | "projected-fallback" };
  }
>("slimevr.viewport3d", {
  props: ["scene", "styleMode", "cameraPreset", "trackerKey"],
  events: ["availability"],
});

/** Live in-process bridge backed by the Rust `SlimeEngineSession` (`slimevr-host` runtime). */
function createNativeBridge(): {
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
    dispatchCommand(command) {
      return session.dispatchCommand(command) as Promise<CommandReceipt>;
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

export interface AppProps {
  bridge?: SlimeNativeBridge;
  initialRoute?: RouteId;
  initialWidth?: number;
}

export function App(props: AppProps) {
  const nativeHandle = props.bridge ? null : createNativeBridge();
  const store: EngineStore = createEngineStore(props.bridge ?? nativeHandle!.bridge);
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
        serialStart: (selection, baud) => nativeHandle.session.serialStart(selection, baud),
        serialPoll: () => nativeHandle.session.serialPoll(),
        serialSendCommand: (port, command) => nativeHandle.session.serialSendCommand(port, command),
        serialSetWifi: (port, ssid, password) => nativeHandle.session.serialSetWifi(port, ssid, password),
        serialStop: () => nativeHandle.session.serialStop(),
        openConfigDirectory: () => nativeHandle.session.openConfigDirectory(),
        readRawConfig: () => nativeHandle.session.readRawConfig(),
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
  const router = createRouter(props.initialRoute ?? "/", props.initialWidth);
  const manualMountingTracker = signal<TrackerKey | undefined>(undefined);

  effect(() => {
    applySlimeTheme(store.themeId(), { font: settings?.values?.()?.font });
  });
  cleanup(() => {
    store.dispose();
    nativeHandle?.dispose();
  });
  const currentRoute = () => router.route();
  const isOnboarding = computed(() => currentRoute().startsWith("/onboarding"));
  const isSettings = computed(() => currentRoute().startsWith("/settings"));
  const trackerTarget = computed(() => parseTrackerRoute(currentRoute()));
  const dongleTarget = computed(() => parseDongleRoute(currentRoute()));

  const renderSkeleton = (preset: "sidebar" | "vr-mode" | "manual" | "scaled" | "default") => (
    <Viewport3D
      class="min-h-0 flex-1 w-full"
      scene="skeleton"
      styleMode={settings?.values?.()?.skeletonMesh === false ? "lines" : "mesh"}
      cameraPreset={preset}
    />
  );

  const renderOnboardingHandoff = (handoff: OnboardingHandoff) => {
    switch (handoff.route) {
      case "/onboarding/trackers-assign":
        return <BodyAssignmentPage store={store} router={router} />;
      case "/onboarding/firmware-tool":
        return <FirmwareToolPage />;
      case "/onboarding/mounting/auto":
        return <AutoMountingPage store={store} router={router} onBack={handoff.back} onNext={handoff.next} />;
      case "/onboarding/mounting/step":
        return <StepMountingPage store={store} router={router} onBack={handoff.back} onNext={handoff.next} />;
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
        return <BodyProportionsManualPage store={store} router={router} onBack={handoff.back} onNext={handoff.next} />;
      case "/onboarding/body-proportions/scaled":
        return (
          <BodyProportionsScaledPage
            store={store}
            router={router}
            skeletonSlot={renderSkeleton("scaled")}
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
            onBack={() => router.goBack()}
            onNext={() => router.navigate("/onboarding/body-proportions/scaled")}
          />
        );
      }
      return (
        <OnboardingRouter
          store={store}
          router={router}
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
          stayAlignedSlot={() => <StayAlignedPage store={store} />}
          firmwareToolSlot={() => <FirmwareToolPage />}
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
            <Viewport3D class="min-h-0 flex-1 w-full" scene="imu" trackerKey={`${tracker.slot}:${tracker.generation}`} />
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
            trackerDisplay={settings?.values?.()?.trackerDisplay}
          />
        );
      case "/vr-mode":
        return <VrModePage store={store} router={router} skeletonSlot={renderSkeleton("vr-mode")} />;
      case "/checklist":
        return <ChecklistPage store={store} router={router} />;
      case "/firmware-update":
        return <FirmwareUpdatePage />;
      default:
        return (
          <View class="flex-1 items-center justify-center p-6">
            <Text class="text-muted-foreground">{route}</Text>
          </View>
        );
    }
  };

  return (
    <MainLayout
      store={store}
      router={router}
      skeletonSlot={renderSkeleton("sidebar")}
      checklistSlot={<ChecklistSidebarWidget store={store} router={router} />}
    >
      {renderActiveRoute()}
    </MainLayout>
  );
}

mount(() => (
  <Window id="main" title="SlimeVR">
    <App />
  </Window>
));
