import { nativeModule, platform } from "nsh";
import { NativeI18n, DangoFbtEngineSession } from "dangofbt-native";
import { DeviceHubSession } from "dangofbt-devices-nshm";
import type { DevToolsSession } from "dangofbt-devtools-nshm";
import type {
  DesktopPathsInfo,
  DesktopShellSession,
  GamepadNavEvent,
} from "dangofbt-desktop-nshm";
import { APP_NAME, APP_VERSION } from "../brand";
import { readShellInfo } from "../desktop";
import { getPlatformCapabilities } from "../lib/platformCapabilities";
import type { AppBuildInfo } from "../pages/settings";
import type { HidForwardStatus } from "../store/hidForward";
import {
  markDeepFrozen,
  type CalibrationSessionSnapshot,
  type CommandReceipt,
  type DangoFbtNativeBridge,
  type DeviceActionOutcome,
  type DeviceActionResult,
  type DeviceManagementSnapshot,
  type DownloadedFirmwareFile,
  type EngineCommand,
  type FirmwareCandidateSnapshot,
  type FirmwareJobState,
  type HidLogSnapshot,
  type HidLogStats,
  type LocalMatchResult,
  type OverviewDelta,
  type RawCapturePreview,
  type RawCaptureSource,
  type RawCaptureSummary,
  type RemoteFirmwareArtifact,
  type RemoteFirmwareVersion,
  type ThermalDumpAnalysisSnapshot,
  type Uf2BatchState,
  type UiLocaleSpan,
  type UiState,
  type UnifiedFirmwareJob,
  type VqfChartPoint,
  type VqfDrift,
  type VqfReplaySnapshot,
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

export interface DevToolsSessionHandle {
  readonly load: () => Promise<DevToolsSession>;
  readonly current: () => DevToolsSession | null;
  readonly dispose: () => void;
}

export interface DesktopShellHandle {
  readonly load: () => Promise<DesktopShellSession>;
  readonly current: () => DesktopShellSession | null;
  readonly syncDiscordPresence: (enabled: boolean, activity: string | null) => void;
  readonly pollGamepadActions: () => readonly GamepadNavEvent[];
  readonly desktopPaths: () => Promise<DesktopPathsInfo>;
  readonly openAppDirectory: () => Promise<void>;
  readonly openMaintenanceTools: () => Promise<void>;
  readonly openConfigDirectory: () => Promise<void>;
  readonly openLogsDirectory: () => Promise<void>;
  readonly openDirectory: (path: string) => Promise<void>;
  readonly openFile: (path: string) => Promise<void>;
  readonly revealRecordingDirectory: (path: string) => Promise<void>;
  readonly dispose: () => void;
}

export interface NativeBridgeHandle {
  readonly bridge: DangoFbtNativeBridge;
  readonly session: DangoFbtEngineSession;
  readonly devices: DeviceHubSession;
  readonly devTools: DevToolsSessionHandle | null;
  readonly desktopShell: DesktopShellHandle | null;
  readonly dispose: () => void;
}

type DevToolsModule = { readonly DevToolsSession: new () => DevToolsSession };
type DesktopShellModule = { readonly DesktopShellSession: new () => DesktopShellSession };

function createDevToolsHandle(): DevToolsSessionHandle {
  let instance: DevToolsSession | null = null;
  let disposed = false;

  const load = (): Promise<DevToolsSession> => {
    if (disposed) return Promise.reject(new Error("DevToolsSession is disposed"));
    if (instance) return Promise.resolve(instance);
    try {
      const mod = nativeModule<DevToolsModule>("dangofbt-devtools-nshm");
      instance = new mod.DevToolsSession();
      return Promise.resolve(instance);
    } catch (error) {
      return Promise.reject(error);
    }
  };

  return {
    load,
    current: () => instance,
    dispose: () => {
      disposed = true;
      if (instance) {
        instance.dispose();
        instance = null;
      }
    },
  };
}

function createDesktopShellHandle(): DesktopShellHandle {
  let instance: DesktopShellSession | null = null;
  let disposed = false;

  const ensure = (): DesktopShellSession => {
    if (disposed) throw new Error("DesktopShellSession is disposed");
    if (!instance) {
      const mod = nativeModule<DesktopShellModule>("dangofbt-desktop-nshm");
      instance = new mod.DesktopShellSession();
    }
    return instance;
  };

  const load = (): Promise<DesktopShellSession> => {
    try {
      return Promise.resolve(ensure());
    } catch (error) {
      return Promise.reject(error);
    }
  };

  try {
    ensure();
  } catch {
    // Desktop shell module is only linked on desktop targets.
  }

  return {
    load,
    current: () => instance,
    syncDiscordPresence: (enabled, activity) => {
      if (disposed) return;
      try {
        ensure().syncDiscordPresence(enabled, activity);
      } catch {
        // Desktop shell module unavailable.
      }
    },
    pollGamepadActions: () => (disposed || !instance ? [] : instance.pollGamepadActions()),
    desktopPaths: () => load().then((shell) => shell.desktopPaths()),
    openAppDirectory: () => load().then((shell) => shell.openAppDirectory()),
    openMaintenanceTools: () => load().then((shell) => shell.openMaintenanceTools()),
    openConfigDirectory: () => load().then((shell) => shell.openConfigDirectory()),
    openLogsDirectory: () => load().then((shell) => shell.openLogsDirectory()),
    openDirectory: (path) => load().then((shell) => shell.openDirectory(path)),
    openFile: (path) => load().then((shell) => shell.openFile(path)),
    revealRecordingDirectory: (path) => load().then((shell) => shell.revealRecordingDirectory(path)),
    dispose: () => {
      disposed = true;
      if (instance) {
        instance.dispose();
        instance = null;
      }
    },
  };
}

/** Live in-process bridge backed by `dangofbt-native` and its domain sibling `nshm` crates. */
export function createNativeBridge(
  onCommandCompleted?: (command: EngineCommand, receipt: CommandReceipt) => void,
): NativeBridgeHandle {
  const session = new DangoFbtEngineSession();
  const devices = new DeviceHubSession();
  const caps = getPlatformCapabilities();
  const devTools = caps.developerRawTools ? createDevToolsHandle() : null;
  const desktopShell = caps.desktopLifecycle || caps.desktopFileDialogs
    ? createDesktopShellHandle()
    : null;
  const bridge: DangoFbtNativeBridge = {
    hidForward: platform.os === "ios" ? undefined : {
      subscribe: (listener) => devices.onHidForwardSnapshot((value) => listener(value as HidForwardStatus)),
      run: (action) => devices.hidForwardAction(action),
    },
    deviceMgmt: {
      inspect: () => devices.inspect().then((value) => markDeepFrozen(value as DeviceManagementSnapshot)),
      onSnapshot: (listener) => devices.onSnapshot((value) => listener(markDeepFrozen(value as DeviceManagementSnapshot))),
      executeAction: (action) => devices.executeAction(action) as Promise<DeviceActionOutcome>,
      executeBatchActions: (targets, action) =>
        devices.executeBatchActions(targets, action) as Promise<readonly DeviceActionResult[]>,
      startCalibration: (target, kind) =>
        devices.startCalibration(target, kind) as Promise<CalibrationSessionSnapshot>,
      pollCalibration: (sessionId) =>
        devices.pollCalibration(sessionId) as Promise<CalibrationSessionSnapshot>,
      stopCalibrationObservation: (sessionId) =>
        devices.stopCalibrationObservation(sessionId) as Promise<CalibrationSessionSnapshot>,
      readDirectTcalDump: (target) => devices.readDirectTcalDump(target),
      analyzeTcalDump: (text) => devices.analyzeTcalDump(text) as Promise<ThermalDumpAnalysisSnapshot>,
      exportTcalSvg: (text, path) => devices.exportTcalSvg(text, path),
      discoverFirmware: () => devices.discoverFirmware() as Promise<readonly FirmwareCandidateSnapshot[]>,
      refreshFirmware: (receiverSerial) =>
        devices.refreshFirmware(receiverSerial ?? null) as Promise<readonly FirmwareCandidateSnapshot[]>,
      listRemoteVersions: (channel) =>
        devices.listRemoteVersions(channel) as Promise<readonly RemoteFirmwareVersion[]>,
      listRemoteArtifacts: (version) =>
        devices.listRemoteArtifacts(version) as Promise<readonly RemoteFirmwareArtifact[]>,
      downloadRemoteFirmware: (artifact) =>
        devices.downloadRemoteFirmware(artifact) as Promise<readonly DownloadedFirmwareFile[]>,
      stageLocalFirmware: (candidate, path) => devices.stageLocalFirmware(candidate, path),
      discardFirmwareImage: (imageRef) => devices.discardFirmwareImage(imageRef),
      matchLocalFirmwareBatch: (paths, kind) =>
        devices.matchLocalFirmwareBatch(paths, kind) as Promise<readonly LocalMatchResult[]>,
      enqueueFirmware: (selections) => devices.enqueueFirmware(selections) as Promise<readonly number[]>,
      firmwareJobs: () => devices.firmwareJobs() as Promise<readonly UnifiedFirmwareJob[]>,
      cancelFirmwareJob: (jobId) => devices.cancelFirmwareJob(jobId),
      reconcileFirmwareActivation: (jobId) =>
        devices.reconcileFirmwareActivation(jobId) as Promise<FirmwareJobState>,
      enterDfu: (target) => devices.enterDfu(target) as Promise<DeviceActionOutcome>,
      exitUf2Dfu: (volumeIdentity) => devices.exitUf2Dfu(volumeIdentity) as Promise<FirmwareJobState>,
      startUf2Batch: (selection) => devices.startUf2Batch(selection) as Promise<Uf2BatchState>,
      stopUf2Batch: () => devices.stopUf2Batch(),
      uf2BatchStatus: () => devices.uf2BatchStatus() as Promise<Uf2BatchState | null>,
      hasActiveFirmwareJobs: () => Promise.resolve(devices.hasActiveFirmwareJobs()),
    },
    devTools: devTools
      ? {
          queryHidLog: (filter) => devTools.load().then((dt) => dt.queryHidLog(filter)) as Promise<HidLogSnapshot>,
          exportHidLogRecent: (path) => devTools.load().then((dt) => dt.exportHidLogRecent(path)) as Promise<HidLogStats>,
          startHidLogRecording: (path) => devTools.load().then((dt) => dt.startHidLogRecording(path)),
          stopHidLogRecording: () => devTools.load().then((dt) => dt.stopHidLogRecording()) as Promise<HidLogStats>,
          listRawCaptureSources: () => devTools.load().then((dt) => dt.listRawCaptureSources()) as Promise<readonly RawCaptureSource[]>,
          startRawCapture: (source, target, path) =>
            devTools.load().then((dt) => dt.startRawCapture(source, target, path)) as Promise<RawCapturePreview>,
          pollRawCapture: () => devTools.load().then((dt) => dt.pollRawCapture()) as Promise<RawCapturePreview>,
          stopRawCapture: () => devTools.load().then((dt) => dt.stopRawCapture()) as Promise<RawCaptureSummary>,
          loadVqfRecording: (path) => devTools.load().then((dt) => dt.loadVqfRecording(path)) as Promise<VqfReplaySnapshot>,
          pollVqfReplay: () => devTools.load().then((dt) => dt.pollVqfReplay()) as Promise<VqfReplaySnapshot>,
          selectVqfTrack: (index) => devTools.load().then((dt) => dt.selectVqfTrack(index)) as Promise<VqfReplaySnapshot>,
          updateVqfSettings: (settings) => devTools.load().then((dt) => dt.updateVqfSettings(settings)) as Promise<VqfReplaySnapshot>,
          vqfChartPoints: (maxPoints) => devTools.load().then((dt) => dt.vqfChartPoints(maxPoints)) as Promise<readonly VqfChartPoint[]>,
          vqfDrift: (a?: number, b?: number) => devTools.load().then((dt) => dt.vqfDrift(a ?? null, b ?? null)) as Promise<VqfDrift>,
          importVqfPreset: (path) => devTools.load().then((dt) => dt.importVqfPreset(path)) as Promise<VqfReplaySnapshot>,
          exportVqfPreset: (path) => devTools.load().then((dt) => dt.exportVqfPreset(path)),
          exportVqfZip: (path) => devTools.load().then((dt) => dt.exportVqfZip(path)),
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
    devices,
    devTools,
    desktopShell,
    dispose: () => {
      desktopShell?.dispose();
      devTools?.dispose();
      devices.dispose();
      session.dispose();
    },
  };
}
