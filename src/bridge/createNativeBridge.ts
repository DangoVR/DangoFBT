import { platform } from "nsh";
import { NativeI18n, DangoFbtEngineSession } from "dangofbt-native";
import { APP_NAME, APP_VERSION } from "../brand";
import { readShellInfo } from "../desktop";
import { getPlatformCapabilities } from "../lib/platformCapabilities";
import type { AppBuildInfo } from "../pages/settings";
import type { HidForwardStatus } from "../store/hidForward";
import type {
  CalibrationSessionSnapshot,
  CommandReceipt,
  DangoFbtNativeBridge,
  DeviceActionOutcome,
  DeviceActionResult,
  DeviceManagementSnapshot,
  DownloadedFirmwareFile,
  EngineCommand,
  FirmwareCandidateSnapshot,
  FirmwareJobState,
  HidLogSnapshot,
  HidLogStats,
  LocalMatchResult,
  OverviewDelta,
  RawCapturePreview,
  RawCaptureSource,
  RawCaptureSummary,
  RemoteFirmwareArtifact,
  RemoteFirmwareVersion,
  ThermalDumpAnalysisSnapshot,
  Uf2BatchState,
  UiLocaleSpan,
  UiState,
  UnifiedFirmwareJob,
  VqfChartPoint,
  VqfDrift,
  VqfReplaySnapshot,
} from "../store";

export interface StartupFailure {
  readonly stage: string;
  readonly endpoint: string;
  readonly addrInUse: boolean;
  readonly message: string;
}

export function parseStartupFailure(raw: unknown): StartupFailure | null {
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

export function parseBuildInfo(raw: unknown): AppBuildInfo {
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

export interface NativeBridgeHandle {
  readonly bridge: DangoFbtNativeBridge;
  readonly session: DangoFbtEngineSession;
  readonly dispose: () => void;
}

/** Live in-process bridge backed by the Rust `DangoFbtEngineSession` (`dangofbt-host` runtime). */
export function createNativeBridge(
  onCommandCompleted?: (command: EngineCommand, receipt: CommandReceipt) => void,
): NativeBridgeHandle {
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
