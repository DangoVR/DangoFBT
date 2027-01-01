import { ErrorBoundary, Scroll, Text, View, type JSX } from "nsh";
import type { StartupFailure } from "../bridge/createNativeBridge";
import { Viewport3D } from "../components/Viewport3D";
import { defaultHomeLayout } from "../lib/platformCapabilities";
import { findVisibleDevicesWorkspaceTab } from "../lib/plugins";
import type { CalibrationPreview3DProps } from "../lib/pluginUi";
import type { EngineStore } from "../store";
import { DongleDiagnosticScopes, TrackerDiagnosticScopes } from "../pages/charts";
import { ChecklistPage } from "../pages/checklist";
import { ContinuousCalibrationPage } from "../pages/continuous-calibration";
import {
  DevicesWorkspacePage,
  FirmwareTab,
} from "../pages/devices";
import { FirmwareToolPage, FirmwareUpdatePage } from "../pages/firmware";
import {
  HomePage,
  PendingWifiCard,
  serializeHomeTableColumnOrder,
  serializeHomeTableColumnWidths,
  serializeHomeTableSort,
} from "../pages/home";
import { OnboardingRouter } from "../pages/onboarding";
import { HomeSettings, SettingsRouter } from "../pages/settings";
import { RecordingsPage } from "../pages/shell/MotionSession";
import { DongleDetailPage, TrackerDetailPage } from "../pages/tracker";
import { VrModePage } from "../pages/vr-mode";
import { dongleRoute } from "../store";
import { Badge, Button, Card, CardDescription, CardHeader, CardTitle, Icon } from "../ui";
import type { AppRuntime } from "./AppControllers";
import { renderOnboardingHandoff, renderWizardVrmUpload, type SkeletonPreset } from "./AppOnboardingHandoff";

export function renderCalibrationPreview3D(
  previewProps: CalibrationPreview3DProps,
  deps: {
    readonly t: EngineStore["t"];
    readonly windowVisible: () => boolean;
    readonly windowForeground: () => boolean;
  },
): JSX.Element {
  return (
    <If when={deps.windowVisible()}>
      {() => (
        <Viewport3D
          testID={previewProps.testID}
          t={(key, args) =>
            key === "preview-tracking" && previewProps.accessibilityLabel
              ? previewProps.accessibilityLabel
              : deps.t(key, args)
          }
          scene="imu"
          trackerKey={previewProps.trackerKey}
          calibrationGuide={{
            mode: previewProps.mode,
            sessionKey: previewProps.sessionKey,
            axis: previewProps.axis,
            targetTurns: previewProps.targetTurns,
            firmwareCompletedCount: previewProps.firmwareCompletedCount,
            active: previewProps.active,
            resetToken: previewProps.resetToken,
          }}
          resetCamera={previewProps.resetCamera ?? 0}
          onCalibrationCoverage={previewProps.onCalibrationCoverage}
          throttled={!deps.windowForeground()}
          class={previewProps.class
            ? `h-64 w-full overflow-hidden rounded-lg border border-border bg-muted/40 ${previewProps.class}`
            : "h-64 w-full overflow-hidden rounded-lg border border-border bg-muted/40"}
          style={previewProps.height !== undefined
            ? (previewProps.style ? [{ height: previewProps.height }, previewProps.style] : { height: previewProps.height })
            : previewProps.style}
        />
      )}
    </If>
  );
}

export function renderSkeleton(
  runtime: AppRuntime,
  preset: SkeletonPreset,
  reset?: () => number,
): JSX.Element {
  return (
    <If when={runtime.windowVisible()}>
      {() => (
        <Viewport3D
          testID={`viewport-skeleton-${preset}`}
          t={runtime.store.t}
          resetCamera={reset?.()}
          class="min-h-0 flex-1 w-full"
          scene="skeleton"
          styleMode={runtime.settings?.values?.()?.skeletonMesh === false ? "lines" : "mesh"}
          cameraPreset={preset}
          throttled={!runtime.windowForeground()}
        />
      )}
    </If>
  );
}

function renderStartupFailure(runtime: AppRuntime, failure: StartupFailure): JSX.Element {
  const { store, router, nativeHandle, retryingStartup, retryStartup } = runtime;
  const checking = () => runtime.slimeVrPid() === undefined;
  const hasServer = () => runtime.slimeVrPid() != null;
  const portBusy = () => (failure.stage === "udp-tracker-bind" && failure.addrInUse) || hasServer();
  const closing = () => runtime.slimeVrClose() === "closing";
  return (
    <View class="flex-1 items-center justify-center p-6">
      <Card testID="startup-failure-card" class="w-full max-w-xl gap-4 p-6">
        <CardHeader>
          <View class="flex-row items-center gap-3">
            <Icon name="alert-triangle" size={24} tone="destructive" />
            <CardTitle class="min-w-0 shrink">
              {store.t(portBusy() ? "startup-port-in-use" : checking() ? "websocket-connecting" : "websocket-timedout")}
            </CardTitle>
          </View>
          <If when={portBusy() || !checking()}>
            <CardDescription accessibilityLiveRegion="polite">
              {store.t(hasServer() ? "startup-slimevr-running" : portBusy() ? "startup-port-busy" : "websocket-timedout-desc")}
            </CardDescription>
          </If>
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
        <If when={runtime.slimeVrClose() === "failed"}>
          <Text role="alert" class="text-(length:--type-sm) text-destructive">{store.t("startup-close-slimevr-failed")}</Text>
        </If>
        <View class="flex-row flex-wrap gap-2">
          <Button
            testID="startup-retry"
            variant={hasServer() ? "secondary" : "primary"}
            label={store.t(portBusy() || checking() ? "firmware_update-retry" : "crash_screen-reload")}
            disabled={retryingStartup() || closing() || !nativeHandle}
            onPress={retryStartup}
          />
          <Button
            testID="startup-open-logs"
            variant="secondary"
            label={store.t("websocket-error-logs")}
            disabled={closing()}
            onPress={() => {
              if (nativeHandle?.desktopShell) {
                void nativeHandle.desktopShell.openLogsDirectory();
              } else {
                router.navigate("/settings/logs");
              }
            }}
          />
          <Button
            testID="startup-diagnostics"
            variant="ghost"
            label={store.t("settings-sidebar-logs")}
            disabled={closing()}
            onPress={() => router.navigate("/settings/logs")}
          />
        </View>
        <If when={checking() || hasServer()}>
          <View class="min-h-8 pointer-coarse:min-h-10">
            <If when={hasServer()}>
              <Button
                testID="startup-close-slimevr"
                variant="primary"
                label={store.t(closing() ? "startup-closing-slimevr" : "startup-close-slimevr")}
                busy={closing()}
                disabled={retryingStartup()}
                onPress={() => void runtime.closeSlimeVrAndRetry(failure)}
              />
            </If>
          </View>
        </If>
      </Card>
    </View>
  );
}

function renderConnectingScreen(runtime: AppRuntime): JSX.Element {
  const failure = runtime.startupError();
  if (failure) return renderStartupFailure(runtime, failure);
  const { store, router } = runtime;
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
}

function renderConsentScreen(runtime: AppRuntime): JSX.Element {
  const { store, router, settings, consentBusy } = runtime;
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
}

function renderActiveRoute(runtime: AppRuntime): JSX.Element {
  const {
    store,
    router,
    settings,
    capabilities,
    buildInfo,
    updates,
    audio,
    continuousCalibration,
    firmware,
    trackerDetailSource,
    dongleDetailSource,
    mountingAdapter,
    provisionWifi,
    chooseBvhPath,
    motion,
    startupError,
    currentRoute,
    windowVisible,
    windowForeground,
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
    isOnboarding,
    isDevices,
    isSettings,
    trackerTarget,
    dongleTarget,
    pluginPageTarget,
    activePluginPage,
    allTrackers,
    devicesVelocityFor,
    pendingFirmwareTarget,
    devicesWorkspaceState,
    androidNotificationPermission,
    onRequestAndroidNotificationPermission,
    onOpenAndroidNotificationSettings,
    changeLocale,
    resetDelaysMs,
    mountingKind,
    handleWifiDecision,
    enableSteamVrDriver,
    disableSteamVrHands,
    homeTrackerWarningFor,
    openTrackerByPersistentId,
    openCalibrationFor,
    openFirmwareFor,
    activeDevicesTab,
    navigateDevicesTab,
    selectMountingMethod,
    handleOnboardingComplete,
  } = runtime;

  const skeleton = (preset: SkeletonPreset, reset?: () => number) =>
    renderSkeleton(runtime, preset, reset);

  if (isOnboarding()) {
    return (
      <OnboardingRouter
        store={store}
        router={router}
        alonePage={router.alonePage()}
        setupWizardHandled={runtime.setupWizardHandled()}
        mountingMethod={settings?.values?.()?.mountingMethod}
        mocapMode={settings?.values?.()?.mocapMode}
        proportionsReady={runtime.proportions?.hasStandingHeight()
          || runtime.proportions?.eyeHeightSource() === "measured"
          || runtime.proportions?.customProportions()}
        deviceMgmt={store.deviceMgmt}
        provisionWifi={provisionWifi}
        pendingWifiCount={pendingWifi().length}
        renderPendingWifi={() => <PendingWifiCard store={store} devices={pendingWifi()} onWifiDeviceDecision={handleWifiDecision} />}
        renderHandoff={(handoff) => renderOnboardingHandoff(runtime, handoff, skeleton)}
        renderVrmUpload={settings?.pickVmcAvatar && settings.setVmcAvatar
          ? () => renderWizardVrmUpload(runtime)
          : undefined}
        onLocaleChange={changeLocale}
        onComplete={handleOnboardingComplete}
      />
    );
  }
  if (isDevices() && store.deviceMgmt) {
    const controller = store.deviceMgmt;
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
        returnContext={devicesWorkspaceState.returnContext()}
        onReturnToDetail={(ctx) => {
          devicesWorkspaceState.returnContext.set(null);
          router.navigate(ctx.route);
        }}
        onDismissReturnContext={() => devicesWorkspaceState.returnContext.set(null)}
        t={store.t}
        onOpenDongle={(id) => router.navigate(dongleRoute(id))}
        onOpenTracker={openTrackerByPersistentId}
        onOpenWifiConnect={() => router.navigate("/onboarding/connect-trackers", { alonePage: true })}
        onOpenRemoteReceivers={() => router.navigate("/settings/remote-receivers")}
        onOpenConsole={capabilities.desktopSerialAndFlash ? () => router.navigate("/settings/serial") : undefined}
        onStartCalibrationFor={findVisibleDevicesWorkspaceTab("calibration") ? openCalibrationFor : undefined}
        onOpenFirmwareFor={openFirmwareFor}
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
        androidNotificationPermission={androidNotificationPermission}
        onRequestAndroidNotificationPermission={onRequestAndroidNotificationPermission}
        onOpenAndroidNotificationSettings={onOpenAndroidNotificationSettings}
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
        onOpenCalibration={store.deviceMgmt && findVisibleDevicesWorkspaceTab("calibration") ? openCalibrationFor : undefined}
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
        metadata={cachedDeviceMeta() ?? undefined}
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
      return renderConnectingScreen(runtime);
    case "/error-reporting-consent":
      return renderConsentScreen(runtime);
    case "/": {
      const failure = startupError();
      if (failure) return renderStartupFailure(runtime, failure);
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
          mountingTriggerPending={() => runtime.homeMountingPending()}
          onConsumeMountingTrigger={runtime.consumeHomeMountingPending}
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
          settings={settings}
          persistentMutedSteps={persistentMutedChecklist}
          details={checklistDetails}
          androidNotificationPermission={androidNotificationPermission}
          mountingKind={mountingKind()}
          router={router}
          chooseBvhPath={chooseBvhPath}
          defaultBvhDirectory={() => settings?.values?.()?.bvhDirectory || undefined}
          resetDelaysMs={resetDelaysMs}
          audio={audio}
          skeletonSlot={() => skeleton("vr-mode")}
        />
      );
    case "/recordings":
      return motion
        ? <RecordingsPage session={motion} router={router} locale={store.locale}
            settings={settings} profileEpoch={store.profileEpoch}
            dateFormat={() => settings?.values?.()?.dateFormat}
            openDirectory={(path) => runtime.nativeHandle?.desktopShell
              ? runtime.nativeHandle.desktopShell.revealRecordingDirectory(path)
              : Promise.resolve()} />
        : <Text class="p-4 text-muted-foreground">{store.t("settings-routing-legend-unsupported")}</Text>;
    case "/checklist":
      return (
        <ChecklistPage
          store={store}
          router={router}
          settings={settings}
          persistentMutedSteps={persistentMutedChecklist}
          onSetPersistentMute={settings?.setChecklistMuted}
          details={checklistDetails}
          onEnableSteamVrDriver={enableSteamVrDriver}
          onDisableSteamVrHands={disableSteamVrHands}
          androidNotificationPermission={androidNotificationPermission}
          onRequestAndroidNotificationPermission={onRequestAndroidNotificationPermission}
          onTriggerMountingCalibration={runtime.triggerHomeMountingCalibration}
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
}

export interface AppRoutesProps {
  runtime: AppRuntime;
}

export function AppRoutes(props: AppRoutesProps) {
  return <>{renderActiveRoute(props.runtime)}</>;
}
