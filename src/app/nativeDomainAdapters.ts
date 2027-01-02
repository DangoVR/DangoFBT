import { FileDialog } from "nsh/desktop";
import type { DangoFbtEngineSession } from "dangofbt-native";
import type { DangoFbtAudioController } from "../desktop";
import type { PlatformCapabilities } from "../lib/platformCapabilities";
import {
  createLiveMountingAdapter,
  createLiveProportionsAdapter,
  type LiveProportionsHandle,
} from "../pages/calibration";
import {
  createLiveContinuousCalibrationAdapter,
  type LiveContinuousCalibrationHandle,
} from "../pages/continuous-calibration";
import { createLiveFirmwareBackend, type LiveFirmwareHandle } from "../pages/firmware";
import { createLiveWifiProvisioner, type WifiProvisioner } from "../pages/onboarding";
import type { SettingsBackend } from "../pages/settings";
import {
  createLiveDongleDetailSource,
  createLiveTrackerDetailSource,
  type LiveDetailAdapter,
} from "../pages/tracker";
import type { Bone, EngineStore, ProfileEpoch, RouteId, TrackerKey } from "../store";

export interface CreateAppDomainAdaptersOptions {
  readonly store: EngineStore;
  readonly session: DangoFbtEngineSession;
  readonly settings: SettingsBackend | undefined;
  readonly audio: DangoFbtAudioController;
  readonly capabilities: PlatformCapabilities;
  readonly currentRoute: () => RouteId;
  readonly windowVisible: () => boolean;
}

export interface AppDomainAdapters {
  readonly continuousCalibration: LiveContinuousCalibrationHandle;
  readonly proportions: LiveProportionsHandle;
  readonly firmware: LiveFirmwareHandle;
  readonly trackerDetailSource: ReturnType<typeof createLiveTrackerDetailSource>;
  readonly dongleDetailSource: ReturnType<typeof createLiveDongleDetailSource>;
  readonly mountingAdapter: ReturnType<typeof createLiveMountingAdapter>;
  readonly provisionWifi: WifiProvisioner;
}

export function createAppDomainAdapters(options: CreateAppDomainAdaptersOptions): AppDomainAdapters {
  const { store, session, settings, audio, capabilities, currentRoute, windowVisible } = options;

  const continuousCalibration = createLiveContinuousCalibrationAdapter({
    store,
    active: () => windowVisible() && currentRoute() === "/settings/continuous-calibration",
    getContinuousCalibrationState: () => session.getContinuousCalibrationState(),
    setContinuousCalibrationEnabled: (enabled) => session.setContinuousCalibrationEnabled(enabled),
    setContinuousCalibrationBypass: (bypassed) => session.setContinuousCalibrationBypass(bypassed),
  });

  const proportions = createLiveProportionsAdapter({
    store,
    active: () =>
      windowVisible()
      && ((currentRoute().startsWith("/onboarding/body-proportions")
          && currentRoute() !== "/onboarding/body-proportions/game-offsets")
        || currentRoute() === "/onboarding/mounting/step"
        || currentRoute() === "/onboarding/mounting/auto"),
    getUserProportions: () => session.getUserProportions(),
    onQuickStepCue: (cue) => {
      if (cue === "ready") audio.playResetInit("mounting");
      else audio.playStepFailure();
    },
    setUserHeight: (standingHeightMetres, epoch) =>
      session.setUserHeight(standingHeightMetres, epoch),
    setBoneProportions: (updates, resetToDefaults, epoch) =>
      session.setBoneProportions(updates, resetToDefaults, epoch),
    saveHeight: (kind, metres, epoch) => session.saveHeight(kind, metres, epoch),
    setMacroProportions: (hipHeightMetres, kneeHeightMetres, epoch) =>
      session.setMacroProportions(hipHeightMetres, kneeHeightMetres, epoch),
    sampleControllerHeight: (preferredSide, referenceGravity) =>
      session.sampleControllerHeight(preferredSide, referenceGravity),
    evaluateQuickLegMeasure: (floor, knee, hip) =>
      session.evaluateQuickLegMeasure(floor, knee, hip),
    inspectArmLength: () => session.inspectArmLength(),
    evaluateArmLengthMeasure: (samples) => session.evaluateArmLengthMeasure(samples),
    importProportions: (json, epoch) => session.importProportions(json, epoch),
    cancelHeightCalibration: () => session.cancelHeightCalibration(),
    cancelStepMounting: () => session.cancelStepMounting(),
    startAutoBoneRecording: (preserveUserHeight, epoch) =>
      session.startAutoboneRecording(preserveUserHeight, epoch),
    finishAutoBoneRecording: (jobId) => session.finishAutoboneRecording(jobId),
    cancelAutoBone: (jobId) => session.cancelAutobone(jobId),
    applyAutoBone: (jobId, epoch) => session.applyAutobone(jobId, epoch),
    pickExportFile: capabilities.desktopFileDialogs
      ? ({ suggestedName }) => FileDialog.saveFile({
          title: store.t("calibration-proportions-export_title"),
          fileName: suggestedName,
          filters: [{ name: "JSON", extensions: ["json"] }],
        })
      : undefined,
    exportProportions: (json, path, format) => session.exportProportions(json, path, format),
  });

  const firmware = createLiveFirmwareBackend({
    active: () =>
      windowVisible()
      && (currentRoute() === "/firmware-update"
        || currentRoute() === "/devices/firmware"
        || currentRoute() === "/settings/firmware-tool"
        || currentRoute() === "/onboarding/firmware-tool"),
    firmwareTargets: () => session.firmwareTargets(),
    firmwareJobs: () => session.firmwareJobs(),
    firmwareStageLocalImage: (name, bytes) => session.firmwareStageLocalImage(name, bytes),
    firmwareEnqueueOta: (targets, artifactId, version) =>
      session.firmwareEnqueueOta(targets, artifactId, version),
    firmwareRetry: (jobId) => session.firmwareRetry(jobId),
  });

  const detailAdapter = {
    store,
    active: () => windowVisible(),
    getDeviceMetadata: () => session.getDeviceMetadata(),
    requestDeviceFirmware: (kind: "tracker" | "dongle", id: string, force: boolean) =>
      session.requestDeviceFirmware(kind, id, force),
    readTrackerImu: (key: TrackerKey, cursor: number, minIntervalMs: number) =>
      session.readTrackerImu(key.slot, key.generation, cursor, minIntervalMs) as ReturnType<
        NonNullable<LiveDetailAdapter["readTrackerImu"]>
      >,
    readTrackerRadio: (key: TrackerKey, cursor: number) =>
      session.readTrackerRadio(key.slot, key.generation, cursor) as ReturnType<
        NonNullable<LiveDetailAdapter["readTrackerRadio"]>
      >,
    renameDongle: (dongleId: string, name: string | null) => session.renameDongle(dongleId, name),
    renameTracker: (persistentId: string, name: string | null) =>
      session.renameTracker(persistentId, name),
    setTrackerMagnetometer: (persistentId: string, enabled: boolean) =>
      session.setTrackerMagnetometer(persistentId, enabled),
    setTrackerBoneOffset: (
      key: TrackerKey,
      epoch: ProfileEpoch,
      bone: Bone,
      offset: { x: number; y: number; z: number },
    ) =>
      session.setTrackerBoneOffset(key.slot, key.generation, epoch, bone, offset.x, offset.y, offset.z),
    magnetometerAllowed: () => settings?.values?.()?.magnetometer === true,
    forgetWifiDevice: (macOrHost: string) => session.forgetWifiDevice(macOrHost),
  };

  const trackerDetailSource = createLiveTrackerDetailSource(detailAdapter);
  const dongleDetailSource = createLiveDongleDetailSource(detailAdapter);
  const mountingAdapter = createLiveMountingAdapter({
    store,
    getDeviceMetadata: () => session.getDeviceMetadata(),
    dispatchCommand: (command) => session.dispatchCommand(command),
  });
  const provisionWifi = createLiveWifiProvisioner({
    store,
    serialPoll: () => session.serialPoll(),
    serialStart: (port, baud) => session.serialStart(port, baud),
    serialSetWifi: (port, ssid, password) => session.serialSetWifi(port, ssid, password),
    serialSendCommand: (port, command) => session.serialSendCommand(port, command),
    serialClear: () => session.serialClear(null),
    serialStop: () => session.serialStop(),
    onSerialToolSuspend: () => settings?.suspendSerialForTool?.(),
    onSerialToolResume: () => settings?.resumeSerialAfterTool?.(),
    allowWifiDiscovery: (macOrAny, durationSecs) =>
      session.allowWifiDiscovery(macOrAny, durationSecs),
  });

  return {
    continuousCalibration,
    proportions,
    firmware,
    trackerDetailSource,
    dongleDetailSource,
    mountingAdapter,
    provisionWifi,
  };
}
