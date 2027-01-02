import type { CustomSoundSlot } from "../../desktop/audio";
import type { UpdateChannel } from "../../desktop/updates";
import type { DateFormatPreference } from "../../lib/dateFormat";
import type { SerialDeviceKind } from "../../lib/serialDisplay";
import type { Bone, ChecklistStepId, ProfileEpoch, TrackerKey } from "../../store";
import type { DangoFbtFontId } from "../../themes/fonts";
import type { DangoFbtThemeId } from "../../themes/presets";

export interface SettingValues {
  smoothingStrength: number;
  adaptiveSmoothing: boolean;
  predictionStrength: number;
  skatingCorrection: boolean;
  skatingCorrectionStrength: number;
  floorClip: boolean;
  footPlant: boolean;
  toeSnap: boolean;
  useTrackerPositions: boolean;
  mocapMode: boolean;
  enforceConstraints: boolean;
  constraintMode: "anatomical" | "classic";
  imputeSpineFromUpperToLower: number;
  spineCurvature: number;
  interpolateUpperLegsTwistWithLowerLegs: number;
  kneeSeparationDeg: number;
  kneeValgusStandingLeftDeg: number;
  kneeValgusStandingRightDeg: number;
  kneeValgusBentLeftDeg: number;
  kneeValgusBentRightDeg: number;
  continuousCalibrationEnabled: boolean;
  magnetometer: boolean;
  disconnectDelaySeconds: number;
  trackersOverUsb: boolean;
  fullResetDelaySeconds: number;
  yawResetDelaySeconds: number;
  mountingResetDelaySeconds: number;
  yawResetSmoothSeconds: number;
  mountingMethod: "unknown" | "manual" | "pose" | "step";
  stepMountingAlgorithm: "enhanced" | "quick" | "classic";
  armsMountingResetMode: "back" | "forward" | "side";
  resetMountingFeet: boolean;
  mountingFootYawDeg: number;
  resetHmdAttitude: boolean;
  saveMountingReset: boolean;
  autoLyingYawReset: boolean;
  tapYawReset: boolean;
  tapYawResetBodyPart: string;
  tapYawResetMethod: "BOTH" | "TAP" | "BUTTON";
  tapYawResetTaps: number;
  tapFullReset: boolean;
  tapFullResetBodyPart: string;
  tapFullResetMethod: "BOTH" | "TAP" | "BUTTON";
  tapFullResetTaps: number;
  tapMountingReset: boolean;
  tapMountingResetBodyPart: string;
  tapMountingResetMethod: "BOTH" | "TAP" | "BUTTON";
  tapMountingResetTaps: number;
  tapTrackerThreshold: number;
  themeId: DangoFbtThemeId;
  locale: string;
  dateFormat: DateFormatPreference;
  font: DangoFbtFontId;
  fallbackFont: string;
  uiScalePercent: number;
  minimizeToTray: boolean;
  trayBehaviorConfigured: boolean;
  closeBehavior: CloseBehavior;
  gamepadNavigation: boolean;
  startOnBoot: boolean;
  startWithSteamVr: boolean;
  closeWithSteamVr: boolean;
  steamVrOverlay: boolean;
  steamVrTrackerAlerts: boolean;
  steamVrHidTrackerAlerts: boolean;
  steamVrLowBatteryAlerts: boolean;
  steamVrCalibrationGuide: boolean;
  fastMode: boolean;
  resetSounds: boolean;
  resetVolumePercent: number;
  connectedTrackersWarning: boolean;
  discordPresence: boolean;
  bvhDirectory: string;
  errorReportingConsent: boolean;
  homeLayout: "cards" | "table";
  homeSidebarVisible: boolean;
  homeSidebarLayout: "split" | "full";
  homeSidebarWidth: number;
  settingsSidebarWidth: number;
  proportionsPreviewWidth: number;
  skeletonMesh: boolean;
  skeletonPreviewVisible: boolean;
  skeletonPreviewHeightVisible: boolean;
  trackerDisplay: "assigned" | "all";
  colType: boolean;
  colBattery: boolean;
  colPing: boolean;
  colTps: boolean;
  colRotation: boolean;
  colTemperature: boolean;
  colLinearAcceleration: boolean;
  colPosition: boolean;
  colContinuousCalibration: boolean;
  colUrl: boolean;
  colPairingId: boolean;
  homeTableColumnWidths: string;
  homeTableColumnOrder: string;
  homeTableSort: string;
  logSortOrder: LogSortOrder;
  serialKeepOpen: boolean;
  radioChartWindowSec: number;
  showBatteryVoltage: boolean;
  showNumericSignal: boolean;
  showMountingAngle: boolean;
  showTrackerStatusDetails: boolean;
  automaticRouting: boolean;
  fallbackTracking: boolean;
  driverEnabled: boolean;
  driverTrackerOutput: boolean;
  driverSendVelocity: boolean;
  driverKeepOutputOnExit: boolean;
  driverControllerTrackingFallback: boolean;
  driverControllerTrackingFallbackPoseDeadzone: number;
  driverControllerTrackingFallbackInterpolation: boolean;
  driverControllerTrackingFallbackInterpolationRange: number;
  bindingsProviderAutoStart: boolean;
  vrcAvatarInfo: boolean;
  vrcEnabled: boolean;
  vrcOscQuery: boolean;
  vrcHost: string;
  vrcPortIn: number;
  vrcPortOut: number;
  vrcSendToes: boolean;
  vrcSendHead: boolean;
  vmcEnabled: boolean;
  vmcHost: string;
  vmcPortIn: number;
  vmcPortOut: number;
  vmcAnchorHip: boolean;
  vmcMirrorTracking: boolean;
  developerMode: boolean;
  gameOffsetsDevMigrationNotice: boolean;
  highContrast: boolean;
  preciseRotation: boolean;
  rawSlimeRotation: boolean;
  updateChannel: UpdateChannel;
  autoCheckUpdates: boolean;
  lastUpdateCheckAt: number;
  dismissedUpdateVersions: Partial<Record<UpdateChannel, string>>;
}

export type SettingKey<T> = { [K in keyof SettingValues]: SettingValues[K] extends T ? K : never }[keyof SettingValues];
export type ProfileKind = "settings" | "user";
export type RoutingOutput = "driver" | "vrchat" | "vmc";
export type FootOutputAnchor = "instep" | "ankle" | "classic";
export interface GameProportions {
  armPercent: number;
  elbowShiftCm: number;
  legPercent: number;
  kneeShiftCm: number;
  ankleMode: "skeleton" | "tracker";
  ankleHeightCm: number;
  ankleShiftCm: number;
  torsoPercent: number;
  chestShiftCm: number;
  chestAnchor: "upper" | "center" | "lower";
  chestRotationPercent: number;
  shoulderPercent: number;
  hipPercent: number;
  hipAnchor: "legs" | "pelvis" | "waist" | number;
}
export interface GameOffsets extends GameProportions {
  enabled: boolean;
  proportionsEnabled: boolean;
  pointsEnabled: boolean;
  footAnchor: FootOutputAnchor;
  points: readonly { up: number; forward: number }[];
}
export interface GameAvatar extends GameProportions {
  points?: GameOffsets["points"];
}
export interface GameOffsetEdit extends GameOffsets {
  currentAvatarId?: string | null;
  avatarId?: string;
  avatarPoints?: boolean;
  removeAvatar?: boolean;
}
export interface GameOffsetLimits {
  cm: number;
  shiftCm: number;
  armMin: number;
  armMax: number;
  legMin: number;
  legMax: number;
  torsoMin?: number;
  torsoMax?: number;
}
export type RoutingCell = "unsupported" | "off" | "on" | "required";
export type RoutingMatrix = Readonly<Partial<Record<Bone, Readonly<Partial<Record<RoutingOutput, RoutingCell>>>>>>;

export interface VrcWarning {
  id: string;
  label: string;
  current: string;
  recommended: string;
  valid: boolean;
  muted: boolean;
}

export type SerialCommand = "reboot" | "factory-reset" | "clear-pairing" | "calibrate" | "6-side" | "pair" | "exit" | "dfu" | "get-info" | "wifi-scan" | "meow";
export type { SerialDeviceKind };
export type SerialLineKind = "device" | "command" | "system";
export interface SerialSystemEvent {
  readonly code:
    | "connected"
    | "reconnected"
    | "disconnected"
    | "connection_lost"
    | "reconnect_failed"
    | "open_failed"
    | "scan_failed"
    | "paused_for_tool"
    | "resumed_after_tool";
  readonly portId?: string;
  readonly baud?: number;
  readonly reason?: string;
}
export interface SerialPort {
  id: string;
  label: string;
  rawLabel?: string | null;
  product?: string | null;
  commands: readonly SerialCommand[];
  transport?: "cdc" | "hidConsole";
  kind?: SerialDeviceKind;
  serialNumber?: string | null;
  matchedDongleId?: string | null;
  matchedName?: string | null;
  online?: boolean;
  logCount?: number;
}
export interface SerialLine {
  id: string;
  text: string;
  timeMs?: number;
  kind?: SerialLineKind;
  systemEvent?: SerialSystemEvent | null;
}
export interface SerialState {
  ports: readonly SerialPort[];
  offlineLoggedPorts?: readonly SerialPort[];
  /** Selection is null for Auto; openedPort identifies the actual device. */
  selection: string | null;
  /** Port whose retained logs are currently surfaced in `lines`, even when disconnected or offline. */
  viewedPort?: string | null;
  openedPort: SerialPort | null;
  reconnecting: boolean;
  linesRevision?: number;
  lineCount?: number;
  lines: readonly SerialLine[];
}
export interface SerialBackgroundStatus {
  readonly active: boolean;
  readonly reconnecting: boolean;
  readonly portId: string | null;
  readonly label: string | null;
}
export interface SerialUiSessionState {
  commandHistory: readonly string[];
  commandHistoryByPort?: Record<string, readonly string[]>;
  minLevel: "all" | "trace" | "debug" | "info" | "warn" | "error" | "fatal";
  autoScroll: boolean;
  searchQuery: string;
  moduleByPort: Record<string, string>;
  lastSelection: { value: string; title: string } | null;
}

export const LOG_LEVELS = ["trace", "debug", "info", "warn", "error"] as const;
export type LogLevel = (typeof LOG_LEVELS)[number];
export type LogOrigin = "dangofbt_server" | "openvr_driver" | "bindings_provider";
export type LogSortOrder = "asc" | "desc";
export type LogsViewState = "inactive" | "live" | "live-paused" | "files-list" | "files-view";
export type CloseBehavior = "ask" | "minimize" | "quit";
export interface LogEntry {
  id: string;
  timestamp: string;
  source: string;
  origin?: LogOrigin;
  level: LogLevel;
  message: string;
}

export interface LogFileItem {
  readonly id: string;
  readonly name: string;
  readonly source: LogOrigin;
  readonly sizeBytes: number;
}

export type ConnectionEventReason =
  | "disconnected"
  | "timed_out"
  | "error"
  | "occluded"
  | "frozen"
  | "reconnected";

export interface TrackerConnectionHealth {
  readonly key: TrackerKey;
  readonly isFrozen: boolean;
  readonly dropCount: number;
}

export interface ConnectionEventItem {
  readonly seq: number;
  readonly trackerName: string;
  readonly key: TrackerKey;
  readonly reason: ConnectionEventReason;
  readonly unixMs: number;
  readonly elapsedMs: number;
}

export interface ConnectionHealthSnapshot {
  readonly revision: number;
  readonly sessionDurationMs: number;
  readonly trackerHealth: readonly TrackerConnectionHealth[];
  readonly events: readonly ConnectionEventItem[];
}

export interface VrcOscDiscoveredTarget {
  readonly id: string;
  readonly name: string;
  readonly address: string;
  readonly port: number;
  readonly selected: boolean;
}

export interface VrcOscStatus {
  readonly enabled: boolean;
  readonly avatarId: string | null;
  readonly avatarEyeHeightM: number | null;
  readonly headsetHeightM: number | null;
  readonly wristDistanceM: number | null;
  readonly inputState: "idle" | "ready" | "listening" | "error";
  readonly inputPort: number | null;
  readonly inputError: string | null;
  readonly lastInputElapsedMs: number | null;
  readonly trackingDataState: "unknown" | "not-sent" | "received";
  readonly lastTrackingElapsedMs: number | null;
  readonly outputState: "idle" | "ready" | "error";
  readonly outputAddress: string | null;
  readonly outputPort: number | null;
  readonly targetSource: "manual" | "auto" | "none";
  readonly lastFrameSentElapsedMs: number | null;
  readonly oscqueryState: "disabled" | "searching" | "found" | "error";
  readonly oscqueryPort: number | null;
  readonly discoveredTargets?: readonly VrcOscDiscoveredTarget[];
}

export interface VmcAvatarOption {
  readonly id: string;
  readonly name: string;
  readonly active: boolean;
}

export interface VmcStatus {
  readonly enabled: boolean;
  readonly inputState: "idle" | "ready" | "listening" | "error";
  readonly inputPort: number | null;
  readonly inputError: string | null;
  readonly lastInputElapsedMs: number | null;
  readonly outputState: "idle" | "ready" | "error";
  readonly outputAddress: string | null;
  readonly outputPort: number | null;
  readonly outputError: string | null;
  readonly lastFrameSentElapsedMs: number | null;
  readonly vrmState: "none" | "loaded" | "error";
  readonly vrmError: string | null;
}

export type DriverFallbackHookStatus =
  | "disabled"
  | "waiting_for_peer"
  | "peer_unsupported"
  | "runtime_unsupported"
  | "install_failed"
  | "active";

export type DriverFallbackAvailability =
  | "unknown"
  | "ready"
  | "missing_hand_imu"
  | "missing_arm_imu"
  | "needs_imu_calibration"
  | "source_unavailable"
  | "no_positional_head"
  | "depends_on_controller"
  | "paused"
  | "reset_in_progress";

export type DriverFallbackHandState =
  | "unavailable"
  | "checking"
  | "needs_full_reset"
  | "pairing"
  | "armed"
  | "overriding"
  | "recovering"
  | "suspended";

export type DriverFallbackHandReason =
  | "none"
  | "tracking_lost"
  | "stalled"
  | "diverged"
  | "awaiting_native_motion"
  | "native_model_disagreement"
  | "transform_mismatch"
  | "no_controller"
  | "space_unknown"
  | "source_stale"
  | "budget_exhausted";

export type DriverFallbackActiveMode = "none" | "full_three_imu" | "two_imu_anchored" | "one_imu_hinge";
export type DriverFallbackChainTier = "none" | "full_three_imu" | "two_imu_arm" | "one_imu_upper_arm";

export interface DriverFallbackHandStatus {
  readonly activeMode?: DriverFallbackActiveMode;
  readonly reducedChainTier?: DriverFallbackChainTier;
  readonly reducedAvailability?: DriverFallbackAvailability;
  readonly availability: DriverFallbackAvailability;
  readonly state: DriverFallbackHandState;
  readonly reason: DriverFallbackHandReason;
  readonly controllerHardwareId: string | null;
  readonly virtualHandSuppressed: boolean;
  readonly skeletalHandActive?: boolean;
  readonly divergenceM: number | null;
}

export interface DriverFallbackStatus {
  readonly negotiated: boolean;
  readonly hookStatus: DriverFallbackHookStatus;
  readonly left: DriverFallbackHandStatus;
  readonly right: DriverFallbackHandStatus;
}

export interface DriverFallbackPatch {
  readonly enabled?: boolean;
  readonly poseDeadzone?: number;
  readonly interpolation?: boolean;
  readonly interpolationRange?: number;
}

export interface Shortcut {
  id: string;
  label: string;
  keys: readonly string[];
  delayMs: number;
}

/** All accessors read reactive mirrors. Commands resolve only when the owner accepts them. */
export interface SettingsBackend {
  /** Omit a setting that the current host or platform cannot read or change. */
  values?: () => Readonly<Partial<SettingValues>> | null;
  set?: <K extends keyof SettingValues>(key: K, value: SettingValues[K], epoch: ProfileEpoch | null) => Promise<void>;
  profiles?: () => Readonly<Record<ProfileKind, readonly string[]>>;
  createProfile?: (kind: ProfileKind, name: string) => Promise<void>;
  renameProfile?: (kind: ProfileKind, oldName: string, newName: string) => Promise<void>;
  duplicateProfile?: (kind: ProfileKind, sourceName: string, newName: string) => Promise<void>;
  deleteProfile?: (kind: ProfileKind, name: string) => Promise<void>;
  mutedChecklist?: () => readonly ChecklistStepId[];
  setChecklistMuted?: (step: ChecklistStepId, muted: boolean) => Promise<void>;
  shortcuts?: () => readonly Shortcut[];
  setShortcut?: (shortcut: Shortcut) => Promise<void>;
  /** Suspends the host's global bindings while true. */
  setShortcutRecording?: (recording: boolean) => void;
  routing?: () => RoutingMatrix | null;
  gameOffsets?: () => GameOffsets | null;
  gameAvatars?: () => Record<string, GameAvatar> | undefined;
  gameAvatarNames?: () => Record<string, string> | undefined;
  listGameAvatars?: (epoch: ProfileEpoch) => Record<string, GameAvatar>;
  clearGameAvatar?: (epoch: ProfileEpoch) => Promise<void>;
  setGameAvatarName?: (avatarId: string, name: string | null, epoch: ProfileEpoch | null) => Promise<void>;
  gameOffsetLimits?: () => GameOffsetLimits | undefined;
  gameOffsetsActive?: () => boolean;
  previewGameOffsets?: (offsets: GameOffsetEdit | null, epoch: ProfileEpoch) => void;
  setGameOffsets?: (offsets: GameOffsetEdit, epoch: ProfileEpoch | null) => Promise<void>;
  manualTrackerOverlap?: () => boolean;
  selectTrackerOutput?: (output: "driver" | "vrchat", epoch: ProfileEpoch | null) => Promise<void>;
  setRouting?: (bones: readonly Bone[], output: RoutingOutput, enabled: boolean, epoch: ProfileEpoch | null) => Promise<void>;
  driverBindings?: () => "connected" | "waiting" | "disabled" | "unavailable";
  driverFallbackStatus?: () => DriverFallbackStatus | null;
  setDriverFallbackSettings?: (patch: DriverFallbackPatch, epoch: ProfileEpoch | null) => Promise<void>;
  vrcOscStatus?: () => VrcOscStatus | null;
  selectVrcOscTarget?: (targetId: string) => Promise<void>;
  vmcStatus?: () => VmcStatus | null;
  vmcAvatar?: () => string | null;
  vmcAvatars?: () => readonly VmcAvatarOption[];
  errorReportingConfigured?: () => boolean;
  pickVmcAvatar?: (extensions: readonly [".vrm", ".glb"]) => Promise<string | null>;
  setVmcAvatar?: (path: string | null, epoch: ProfileEpoch | null) => Promise<void>;
  addVmcAvatar?: (extensions: readonly [".vrm", ".glb"], epoch: ProfileEpoch | null) => Promise<boolean>;
  selectVmcAvatar?: (id: string, epoch: ProfileEpoch | null) => Promise<void>;
  removeVmcAvatar?: (id: string, epoch: ProfileEpoch | null) => Promise<void>;
  customSounds?: () => Readonly<Partial<Record<CustomSoundSlot, string>>>;
  pickAndSetCustomSound?: (slot: CustomSoundSlot) => Promise<boolean>;
  clearCustomSound?: (slot: CustomSoundSlot) => Promise<void>;
  pickBvhDirectory?: () => Promise<string | null>;
  vrcWarnings?: () => readonly VrcWarning[] | null;
  refreshVrcWarnings?: () => void;
  setVrcWarningMuted?: (id: string, muted: boolean) => Promise<void>;
  /** Opens or resumes a 115200 baud session; stopping closes or keeps it in background per `serialKeepOpen`. */
  observeSerial?: (listener: (state: SerialState) => void, baud: 115200) => () => void;
  selectSerialPort?: (port: string | null) => Promise<void>;
  inspectSerialPort?: (port: string | null) => Promise<void>;
  disconnectSerial?: () => Promise<void>;
  clearSerialLogs?: (port?: string | null) => Promise<void>;
  sendSerialCommand?: (port: string, command: SerialCommand) => Promise<void>;
  sendSerialRawCommand?: (port: string, command: string) => Promise<void>;
  sendSerialWifi?: (port: string, ssid: string, password: string) => Promise<void>;
  exportSerialLogs?: (content: string) => Promise<string>;
  serialBackgroundStatus?: () => SerialBackgroundStatus;
  requestSerialPort?: (portId: string) => void;
  findSerialPortForDongle?: (dongleId: string) => SerialPort | null;
  serialUiState?: SerialUiSessionState;
  suspendSerialForTool?: () => void;
  resumeSerialAfterTool?: () => void;
  logs?: () => readonly LogEntry[];
  setLogsViewState?: (state: LogsViewState) => void;
  clearLogs?: () => Promise<void> | void;
  connectionHealth?: () => ConnectionHealthSnapshot | null;
  clearConnectionEvents?: () => Promise<void> | void;
  logFiles?: () => readonly LogFileItem[];
  readLogFile?: (fileId: string) => Promise<readonly LogEntry[]>;
  openLogsDirectory?: () => Promise<void>;
  exportLogs?: (minimumLevel: LogLevel | null, options?: { source?: "all" | LogOrigin; fileId?: string | null }) => Promise<string | void>;
  openConfigDirectory?: () => Promise<void>;
  readRawConfig?: () => Promise<string>;
  resetSettings?: (scope: "gui" | "server" | "all") => Promise<void>;
  maintenanceStatus?: () => Promise<MaintenanceStatus>;
  steamvrLifecycleSupported?: () => boolean;
  steamvrDriverAction?: (action: SteamVrDriverAction) => Promise<string>;
  bindingsProviderAction?: (action: BindingsProviderAction) => Promise<void>;
  openAppDirectory?: () => Promise<void>;
  openMaintenanceTools?: () => Promise<void>;
  exportConfigBackup?: (options: { readonly includeMedia: boolean }) => Promise<ConfigBackupExportResult | null>;
  pickConfigBackup?: () => Promise<PickedConfigBackup | null>;
  inspectConfigBackup?: (source: PickedConfigBackup) => Promise<ConfigBackupPreview>;
  importConfigBackup?: (source: PickedConfigBackup) => Promise<ConfigBackupImportResult>;
  unregisterAllIntegrations?: () => Promise<UnregisterAllIntegrationsResult>;
  disabledExtensions?: () => readonly DisabledExtensionEntry[];
  disabledExtensionsError?: () => string | null;
  revokedExtensions?: () => readonly string[];
  loadedExtensions?: () => readonly import("nsh/extensions").ExtensionInfo[];
  refreshExtensions?: () => Promise<void>;
  setExtensionDisabled?: (id: string, disabled: boolean) => Promise<void>;
  uninstallExtension?: (id: string) => Promise<void>;
  /** Reads a dropped extension package file once so verification and install share the exact bytes. */
  readExtensionFile?: (path: string) => Promise<Uint8Array>;
  /** The bytes of the extension package the user chose, or `null` when they cancelled. */
  pickExtensionPackage?: () => Promise<Uint8Array | null>;
  inspectExtensionBytes?: (bytes: Uint8Array) => Promise<ExtensionPackageInfo>;
  installExtensionBytes?: (bytes: Uint8Array) => Promise<void>;
}

/** An extension package NSH verified, as the install dialog shows it. */
export interface ExtensionPackageInfo {
  readonly id: string;
  readonly name: string;
  readonly version: string;
  readonly build: number;
  /** The highest known active or disabled build (0 when none exists). */
  readonly installedBuild: number;
  readonly host: string | null;
  readonly api: string | null;
  readonly capabilities: unknown;
  /** Id of the root key whose certified key signed the package. */
  readonly signer: string;
}

/** One disabled extension backup stored in `updates/extensions-disabled/<id>.nshpkg`. */
export interface DisabledExtensionEntry {
  readonly id: string;
  readonly name: string;
  readonly version: string;
  readonly build: number;
  readonly api: string | null;
  readonly signer: string;
}

export type SteamVrDriverAction = "register" | "unregister" | "unregister_all" | "switch_rust" | "switch_official";
export type BindingsProviderAction = "start" | "stop" | "restart" | "disable";
export type BindingsProviderLifecycleState =
  | "disabled"
  | "stopped"
  | "waiting_for_steamvr"
  | "running"
  | "failed";

export interface ConfigBackupPreview {
  readonly schemaVersion: number;
  readonly appId: string;
  readonly appVersion: string;
  readonly createdAtMs: number;
  readonly fileCount: number;
  readonly mediaFileCount: number;
  readonly hasNshStorage: boolean;
  readonly totalBytes: number;
}

export interface ConfigBackupExportResult {
  readonly path: string | null;
  readonly fileCount: number;
  readonly mediaFileCount: number;
  readonly hasNshStorage: boolean;
  readonly totalBytes: number;
}

export interface ConfigBackupImportResult extends ConfigBackupPreview {
  readonly restoredNshStorageKeys: number;
  readonly storageWarning?: string | null;
}

export type PickedConfigBackup =
  | { readonly kind: "path"; readonly path: string; readonly name: string }
  | { readonly kind: "bytes"; readonly bytes: Uint8Array; readonly name: string };

export type IntegrationCleanupStepStatus = "ok" | "skipped" | "failed";

export interface IntegrationCleanupStepResult {
  readonly status: IntegrationCleanupStepStatus;
  readonly detail?: string | null;
}

export interface UnregisterAllIntegrationsResult {
  readonly steamvrDriver: IntegrationCleanupStepResult;
  readonly steamvrAutolaunch: IntegrationCleanupStepResult;
  readonly launchAtLogin: IntegrationCleanupStepResult;
  readonly allSucceeded: boolean;
}

export interface MaintenanceStatus {
  readonly platform: "windows" | "linux" | "macos";
  readonly steamvr: {
    readonly running: boolean;
    readonly openvrFound: boolean;
    readonly bundledDirFound: boolean;
    readonly bundledRegistered: boolean;
    readonly bundledPaths: readonly string[];
    readonly bundledVersion?: string | null;
    readonly registeredVersion?: string | null;
    readonly bundledEnabled: boolean | null;
    readonly bundledBlocked: boolean;
    readonly officialDetected: boolean;
    readonly officialPaths: readonly string[];
    readonly officialVersion?: string | null;
    readonly officialEnabled: boolean | null;
    readonly officialBlocked: boolean;
    readonly driverConnected: boolean;
    readonly conflictBothEnabled: boolean;
    readonly flatpak?: {
      readonly possibleConflict: boolean;
      readonly error: string | null;
    } | null;
  };
  readonly bindingsProvider: {
    readonly state: BindingsProviderLifecycleState;
    readonly lastError: string | null;
    readonly retry: "backoff" | "paused" | "blocked" | null;
    readonly autoLaunchError: string | null;
    readonly autoStart: boolean;
  };
  readonly tools: {
    readonly appDir: string | null;
    readonly toolsLauncherFound: boolean;
    readonly toolsLauncherPath: string | null;
  };
}
