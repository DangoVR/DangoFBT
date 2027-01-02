import { effect, mount, View, windowSize } from "nsh";
import { Window } from "nsh/desktop";
import { createAppRuntime, type AppProps } from "./src/app/AppControllers";
import { AppDialogs, LinuxUdevBanner } from "./src/app/AppDialogs";
import { AppRoutes, renderSkeleton } from "./src/app/AppRoutes";
import { APP_NAME } from "./src/brand";
import { BodyCheckActiveBar } from "./src/pages/calibration";
import { ChecklistSidebarWidget } from "./src/pages/checklist";
import { MainLayout, SIDEBAR_DEFAULT_WIDTH } from "./src/pages/shell";
import { applyDangoFbtTheme } from "./src/themes/presets";
import { activeSansStyle } from "./src/ui/styles";
import "./src/themes/fonts";

export type { AppProps };

export function App(props: AppProps) {
  const runtime = createAppRuntime(props);
  const { store, router, settings, updates, proportions, sharedBodyCheck } = runtime;

  effect(() => {
    applyDangoFbtTheme(store.themeId(), {
      font: settings?.values?.()?.font,
      fallbackFont: settings?.values?.()?.fallbackFont,
      uiScalePercent: settings?.values?.()?.uiScalePercent,
      locale: store.locale(),
    });
  });

  return (
    <View class="min-h-0 flex-1 font-sans text-(length:--type-sm)" style={activeSansStyle()}>
      <MainLayout
        store={store}
        buildInfo={runtime.buildInfo}
        router={router}
        onWizardHome={runtime.markOnboardingHandled}
        onLocaleChange={runtime.changeLocale}
        localIp={runtime.localIp()}
        settingsProfiles={settings?.profiles?.()?.settings}
        userProfiles={settings?.profiles?.()?.user}
        availableUpdateVersion={updates ? () => updates.availableUpdateVersion() : undefined}
        updateIsSwitch={updates ? () => !!updates.offer()?.isSwitch : undefined}
        onOpenUpdatePrompt={updates ? () => updates.openPrompt() : undefined}
        announcements={runtime.announcements}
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
              onBeforeLayoutChange={runtime.animateBodyCheck}
            />
          </If>
        ) : undefined}
        updateBanner={<LinuxUdevBanner store={store} />}
        userHeightMeters={(proportions?.hasStandingHeight()
          ? proportions.standingHeightMetres()
          : proportions?.skeletonStandingHeightMetres() ?? proportions?.standingHeightMetres()) ?? null}
        hasStandingHeight={proportions?.hasStandingHeight()}
        sidebarVisible={settings?.values?.()?.homeSidebarVisible !== false}
        sidebarLayout={settings?.values?.()?.homeSidebarLayout ?? "split"}
        sidebarWidth={settings?.values?.()?.homeSidebarWidth ?? SIDEBAR_DEFAULT_WIDTH}
        onSidebarWidthChange={settings?.set
          ? (width) => { void settings.set!("homeSidebarWidth", width, store.profileEpoch()); }
          : undefined}
        skeletonMesh={settings?.values?.()?.skeletonMesh !== false}
        skeletonPreviewVisible={settings?.values?.()?.skeletonPreviewVisible !== false}
        skeletonPreviewHeightVisible={settings?.values?.()?.skeletonPreviewHeightVisible !== false}
        onResetCamera={() => runtime.sidebarCameraReset.set(runtime.sidebarCameraReset() + 1)}
        onToggleSkeletonMesh={runtime.toggleSkeletonMesh}
        onToggleSkeletonPreview={runtime.toggleSkeletonPreview}
        chooseBvhPath={runtime.chooseBvhPath}
        motion={runtime.motion}
        defaultBvhDirectory={() => settings?.values?.()?.bvhDirectory || undefined}
        skeletonSlot={() => renderSkeleton(runtime, "sidebar", runtime.sidebarCameraReset)}
        checklistCollapsed={runtime.checklistCollapse.collapsed}
        onChecklistCollapsedChange={runtime.checklistCollapse.setCollapsed}
        checklistSlot={({ collapsed, onCollapsedChange }) => (
          <ChecklistSidebarWidget
            store={store}
            router={router}
            settings={settings}
            collapsed={collapsed()}
            onCollapsedChange={onCollapsedChange}
            persistentMutedSteps={runtime.persistentMutedChecklist}
            onSetPersistentMute={settings?.setChecklistMuted}
            details={runtime.checklistDetails}
            onEnableSteamVrDriver={runtime.enableSteamVrDriver}
            onDisableSteamVrHands={runtime.disableSteamVrHands}
            androidNotificationPermission={runtime.androidNotificationPermission}
            onRequestAndroidNotificationPermission={runtime.onRequestAndroidNotificationPermission}
            onTriggerMountingCalibration={runtime.triggerHomeMountingCalibration}
          />
        )}
      >
        <AppRoutes runtime={runtime} />
      </MainLayout>
      <AppDialogs runtime={runtime} />
    </View>
  );
}

mount(() => (
  <Window id="main" title={APP_NAME} closeOnPress={false} restoreBounds>
    <App />
  </Window>
));
