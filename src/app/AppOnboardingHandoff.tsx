import { Text, View, type JSX } from "nsh";
import { activeGameOutputs } from "../lib/gameOutputs";
import { supportsSteamVrOutputs } from "../lib/platformCapabilities";
import { BodyAssignmentPage } from "../pages/assignment";
import {
  AutoMountingPage,
  BodyProportionsAutoPage,
  BodyProportionsGameOffsetsPage,
  BodyProportionsManualPage,
  BodyProportionsScaledPage,
  ManualMountingPage,
  MountingChoosePage,
  StepMountingPage,
} from "../pages/calibration";
import { FirmwareToolPage } from "../pages/firmware";
import type { OnboardingHandoff } from "../pages/onboarding";
import { Button, Card, PROPORTIONS_PREVIEW_DEFAULT_WIDTH } from "../ui";
import type { AppRuntime } from "./AppControllers";

export type SkeletonPreset = "sidebar" | "vr-mode" | "manual" | "scaled" | "default";
export type RenderSkeletonFn = (preset: SkeletonPreset, reset?: () => number) => JSX.Element;

function mapArmsPose(mode: "back" | "forward" | "side" | undefined): "Back" | "Forward" | "Side" {
  if (mode === "forward") return "Forward";
  if (mode === "side") return "Side";
  return "Back";
}

export function renderOnboardingHandoff(
  runtime: AppRuntime,
  handoff: OnboardingHandoff,
  renderSkeleton: RenderSkeletonFn,
): JSX.Element {
  const {
    store,
    router,
    capabilities,
    settings,
    nativeHandle,
    activeBridge,
    audio,
    proportions,
    firmware,
    mountingAdapter,
    sharedBodyCheck,
    homeTrackerDetails,
    dongleNames,
    resetDelaysMs,
    selectMountingMethod,
    toggleSkeletonMesh,
    manualCameraReset,
    scaledCameraReset,
  } = runtime;

  const gameOffsetsActive = () => {
    const offsets = settings?.gameOffsets?.();
    return !!offsets?.enabled && (offsets.proportionsEnabled || offsets.pointsEnabled)
      && activeGameOutputs({ store, settings }).targets.length > 0;
  };
  const developerMode = () => settings?.values?.()?.developerMode === true;
  const hipsWidth = () => proportions?.measurements()?.find((row) => row.bone === "HIPS_WIDTH") ?? null;
  const upperArm = () => proportions?.measurements()?.find((row) => row.bone === "UPPER_ARM") ?? null;
  const lowerArm = () => proportions?.measurements()?.find((row) => row.bone === "LOWER_ARM") ?? null;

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
          bindNextEnabled={handoff.bindNextEnabled}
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
          bindNextEnabled={handoff.bindNextEnabled}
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
          bindNextEnabled={handoff.bindNextEnabled}
        />
      );
    case "/onboarding/body-proportions/auto":
      return (
        <BodyProportionsAutoPage
          showGameOffsets={handoff.alonePage || handoff.showGameOffsets}
          gameOffsetsActive={gameOffsetsActive()}
          developerMode={developerMode()}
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
          skeletonSlot={() => renderSkeleton("default", scaledCameraReset)}
          skeletonMesh={settings?.values?.()?.skeletonMesh !== false}
          onResetCamera={() => scaledCameraReset.set(scaledCameraReset() + 1)}
          onToggleSkeletonMesh={toggleSkeletonMesh}
          previewWidth={settings?.values?.()?.proportionsPreviewWidth ?? PROPORTIONS_PREVIEW_DEFAULT_WIDTH}
          onPreviewWidthChange={settings?.set
            ? (width) => { void settings.set!("proportionsPreviewWidth", width, store.profileEpoch()); }
            : undefined}
          onBack={handoff.back}
          onNext={handoff.next}
          bindNextEnabled={handoff.bindNextEnabled}
        />
      );
    case "/onboarding/body-proportions/manual":
      return (
        <BodyProportionsManualPage
          showGameOffsets={handoff.alonePage || handoff.showGameOffsets}
          gameOffsetsActive={gameOffsetsActive()}
          developerMode={developerMode()}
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
          bindNextEnabled={handoff.bindNextEnabled}
        />
      );
    case "/onboarding/body-proportions/game-offsets":
      return (
        <BodyProportionsGameOffsetsPage
          alonePage={handoff.alonePage}
          showGameOffsets={handoff.alonePage || handoff.showGameOffsets}
          gameOffsetsActive={gameOffsetsActive()}
          developerMode={developerMode()}
          skeletonMesh={settings?.values?.()?.skeletonMesh !== false}
          onToggleSkeletonMesh={toggleSkeletonMesh}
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
          gameOffsetsActive={gameOffsetsActive()}
          showGameOffsets={handoff.alonePage || handoff.showGameOffsets}
          developerMode={developerMode()}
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
          hipsWidth={hipsWidth()}
          upperArm={upperArm()}
          lowerArm={lowerArm()}
          onSaveHeight={proportions?.onSaveHeight}
          onSetMacroProportions={proportions?.onSetMacroProportions}
          onSampleControllerHeight={proportions?.onSampleControllerHeight}
          onPollControllerTilt={proportions?.onSampleControllerHeight}
          onEvaluateQuickLegMeasure={proportions?.onEvaluateQuickLegMeasure}
          onInspectArmLength={proportions?.onInspectArmLength}
          onEvaluateArmLength={proportions?.onEvaluateArmLength}
          vrGuidanceAvailable={Boolean(nativeHandle && supportsSteamVrOutputs(capabilities))}
          vrGuidanceDefault={settings?.values?.()?.steamVrCalibrationGuide !== false}
          onMeasurementAssistant={
            nativeHandle && supportsSteamVrOutputs(capabilities)
              ? (action, options) => nativeHandle.session.measurementAssistant(action, options)
              : undefined
          }
          onRefreshProportions={() => proportions?.refresh()}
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
          bindNextEnabled={handoff.bindNextEnabled}
        />
      );
  }
}

export function renderWizardVrmUpload(runtime: AppRuntime): JSX.Element {
  const { settings, store, wizardVrmBusy } = runtime;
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
}
