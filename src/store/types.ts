import type { DangoFbtThemeId } from "../themes/presets";
import type { UiLocaleSpan } from "../ui/RichLocalizedText";
import type { DeviceManagementBridge } from "./deviceManagement";
import type { DevToolsBridge } from "./devTools";
import type { HidForwardBridge } from "./hidForward";

export type { UiLocaleSpan };
export type ThemeId = DangoFbtThemeId;
export type Revision = number;
export type ProfileEpoch = number;
export type OverviewRate = "normal" | "fast";

/** An ephemeral registry slot, including its generation so a reused slot is a different tracker. */
export interface TrackerKey {
  readonly slot: number;
  readonly generation: number;
}

export type TrackerKeyId = `${number}:${number}`;

/** Stable key for a tracker lookup or retained row, not a persistent hardware ID. */
export function trackerKeyId(key: TrackerKey): TrackerKeyId {
  return `${key.slot}:${key.generation}`;
}

type Side = "Left" | "Right";
type Finger = "Index" | "Middle" | "Ring" | "Little";

export type Bone = "Head" | "Neck" | "UpperChest" | "LowerChest" | "UpperWaist" | "LowerWaist" | "Hip"
  | `${Side}${"UpperLeg" | "LowerLeg" | "Foot" | "Shoulder" | "UpperArm" | "LowerArm" | "Hand"}`
  | `${Side}Thumb${"Metacarpal" | "Proximal" | "Distal"}`
  | `${Side}${Finger}${"Proximal" | "Intermediate" | "Distal"}`
  | `${Side}${"Big" | Finger}Toe`;

export type HardwareTrackerId =
  | { readonly kind: "Udp"; readonly deviceMacOrHost: string; readonly sensorIndex: number }
  | { readonly kind: "HidRadio"; readonly wirelessAddr: readonly [number, number, number, number, number, number] }
  | { readonly kind: "HidRadioV3"; readonly hardwareId: readonly [number, number, number, number, number, number, number, number] }
  | { readonly kind: "Driver"; readonly hardwareId: string }
  | { readonly kind: "External"; readonly scheme: string; readonly id: string };
export type TrackerIdentity =
  | { readonly kind: "Persistent"; readonly hardwareId: HardwareTrackerId }
  | { readonly kind: "Ephemeral"; readonly origin: "VrChatOsc" | "Vmc" | "SessionOnlyHardware"; readonly name: string };

/** Canonical devices.json key, shared by tracker settings and mounting calibration. */
export function persistentTrackerId(row: TrackerSummary): string | undefined {
  if (row.identity.kind !== "Persistent") return undefined;
  const id = row.identity.hardwareId;
  switch (id.kind) {
    case "Udp": return `udp:${id.deviceMacOrHost}:${id.sensorIndex}`;
    case "Driver": return `driver:${id.hardwareId}`;
    case "External": return `ext:${id.scheme}:${id.id}`;
    case "HidRadio":
    case "HidRadioV3": {
      const bytes = id.kind === "HidRadio" ? id.wirelessAddr : id.hardwareId;
      return `hid:${bytes.map((byte) => byte.toString(16).padStart(2, "0")).join("").toUpperCase()}`;
    }
  }
}

type QuaternionXyzw = readonly [number, number, number, number];

export interface DeviceFirmware {
  readonly firmwareVersion?: string | null;
  readonly firmwareDate?: string | null;
  readonly buildTime?: string | null;
  readonly boardTarget?: string | null;
  readonly bootloaderType?: string | null;
  readonly bootloaderVersion?: string | null;
  readonly firmwareSize?: number | null;
  readonly otaProtocolVersion?: number | null;
  readonly flashBase?: string | null;
  readonly firmwareQueryState?: "idle" | "pending" | "success" | "failed" | null;
  readonly protocolVersion?: number | null;
}

interface DeviceInfo extends DeviceFirmware {
  readonly customName?: string | null;
  readonly board?: string | null;
  readonly manufacturer?: string | null;
  readonly model?: string | null;
}

/** The native session's live device descriptions and persisted overrides, keyed by hardware ID. */
export interface DeviceMetadata {
  readonly trackers: Readonly<Record<string, DeviceInfo & {
    readonly allowMag?: boolean | null;
    readonly hasMag?: boolean | null;
    readonly magEnabled?: boolean | null;
    readonly customBoard?: string | null;
    readonly mountingOrientation?: QuaternionXyzw | null;
    readonly boneOffsets?: Readonly<Record<string, { readonly x: number; readonly y: number; readonly z: number }>>;
    readonly imu?: string | null;
    readonly mcu?: string | null;
    readonly pairingId?: number | null;
    readonly ipAddress?: string | null;
    readonly macAddress?: string | null;
  }>>;
  readonly dongles: Readonly<Record<string, DeviceInfo & {
    readonly hardwareRevision?: string | null;
  }>>;
}

export type ActiveTrackerStatus = "Ok" | "Sleeping" | "TimedOut";
export type TrackerStatus =
  | { readonly kind: "Active"; readonly status: ActiveTrackerStatus }
  | { readonly kind: "Occluded" | "Disconnected" | "Busy" | "Error" };

export type TrackerWarmupState =
  | { readonly kind: "Unknown" }
  | { readonly kind: "StartupHold"; readonly remainingSecs: number }
  | { readonly kind: "ColdStart" }
  | { readonly kind: "WarmingUp"; readonly elapsedMins: number }
  | { readonly kind: "Stable" };

export type TrackerRestState = "not_rest" | "rest" | "unknown";
export type TrackerRestDetail = "observed" | "reset" | "suspended" | "no_fresh_frame" | "initializing";
export type FusionRestState = "not_rest_detected" | "rest_detected" | "unknown" | "unavailable";
export type FusionBackend = "unknown" | "vqf" | "eqf";
export type TrackerPowerPhase =
  | "will_wom"
  | "will_wom_forced"
  | "will_shutdown"
  | "boot"
  | "wake"
  | "will_reboot"
  | "wom_cancelled"
  | "watchdog_reset";
export type TrackerCalibrationKind =
  | "imu_zro"
  | "accel_poses"
  | "mag_manual"
  | "mag_online"
  | "gyro_sens"
  | "tcal_boot"
  | "tcal_runtime";
export type TrackerCalibrationEvent = "accepted" | "begin" | "step" | "end" | "rejected";
export type TrackerCalibrationOutcome = "none" | "success" | "failed" | "cancelled" | "skipped" | "unknown";

export interface TrackerFirmwareState {
  readonly trackerRest?: {
    readonly state: TrackerRestState;
    readonly detail: TrackerRestDetail;
  } | null;
  readonly fusionRest?: {
    readonly state: FusionRestState;
    readonly backend: FusionBackend;
  } | null;
  readonly powerPhase?: TrackerPowerPhase | null;
  readonly calibration?: {
    readonly kind: TrackerCalibrationKind;
    readonly autoOrigin: boolean;
    readonly event: TrackerCalibrationEvent;
    readonly outcome: TrackerCalibrationOutcome;
    readonly operationId: number;
    readonly phase: number;
    readonly detail: number;
    readonly active: boolean;
  } | null;
}

export interface TrackerSummary {
  readonly key: TrackerKey;
  readonly rowRevision: Revision;
  readonly identity: TrackerIdentity;
  readonly assignedBone?: Bone | null;
  readonly status: TrackerStatus;
  readonly tps: number;
  /** Fraction of charge remaining, between zero and one. */
  readonly batteryPct?: number | null;
  readonly batteryVolts?: number | null;
  readonly batteryRuntimeUs?: number | null;
  readonly tempC?: number | null;
  readonly rssiDbm?: number | null;
  readonly pingMs?: number | null;
  readonly continuousCalibrationYawDeg?: number | null;
  readonly continuousCalibrationSigmaDeg?: number | null;
  readonly mountingYawDeg?: number | null;
  readonly mountingYawOffsetDeg?: number;
  readonly mountingFixed?: boolean;
  readonly mountingMismatchDeg?: number | null;
  readonly accelCalibrationAnomalyMps2?: number | null;
  readonly dongleId?: string | null;
  readonly rotationDeg?: readonly [number, number, number] | null;
  readonly rawRotationDeg?: readonly [number, number, number] | null;
  readonly rotationXyzw?: QuaternionXyzw | null;
  readonly accelMps2?: readonly [number, number, number] | null;
  readonly positionM?: readonly [number, number, number] | null;
  readonly magUt?: readonly [number, number, number] | null;
  /** Fraction of packets lost, between zero and one. */
  readonly packetLossPct?: number | null;
  readonly packetsReceived?: number | null;
  readonly packetsLost?: number | null;
  readonly totalPacketsReceived?: number | null;
  readonly totalPacketsLost?: number | null;
  readonly continuousCalibrationLocked?: boolean;
  readonly warmupState?: TrackerWarmupState;
  readonly firmwareState?: TrackerFirmwareState | null;
  readonly driftRateDegPerMin?: number | null;
  readonly driftStabilityDegPerMin?: number | null;
  readonly fallbackActive?: boolean;
}

export interface DongleSummary {
  readonly id: string;
  readonly connected: boolean;
  readonly pairedCount: number;
}

export interface OverviewRevisions {
  readonly accepted: Revision;
  readonly applied: Revision;
  readonly durable: Revision;
}

export interface ResetFeedbackEvent {
  readonly seq: number;
  readonly kind: "full" | "yaw" | "mounting";
}

/** A subscriber-relative engine update. On an initial update, replace the previous mirror. */
export interface OverviewDelta {
  readonly initial: boolean;
  readonly revisions?: OverviewRevisions | null;
  readonly profileEpoch?: ProfileEpoch | null;
  readonly activeSettingsProfile?: string | null;
  readonly activeUserProfile?: string | null;
  readonly updatedTrackers: readonly TrackerSummary[];
  readonly removedTrackers: readonly TrackerKey[];
  readonly dongles?: readonly DongleSummary[] | null;
  readonly checklistBits?: number | null;
  readonly checklistChecking?: boolean | null;
  readonly trackingPaused?: boolean | null;
  readonly continuousCalibrationBypassed?: boolean | null;
  readonly lastReset?: ResetFeedbackEvent | null;
}

/** Session and presentation state delivered separately from engine overview deltas. */
export interface UiState {
  readonly bvhRecording: boolean;
  readonly bvhError?: string | null;
  readonly steamvrRunning?: boolean;
  readonly steamvrExitSeq?: number;
  readonly nativeHandMissing?: number;
  readonly stepAttemptId?: number;
  readonly linuxUdevRulesMissing?: boolean;
  readonly themeId: ThemeId;
  readonly locale: string;
  readonly fastMode: boolean;
}

/** Native IDs 1..15 follow SolarXR; higher IDs are local to DangoFBT. */
export const CHECKLIST_STEPS = {
  UNKNOWN: 0,
  TRACKERS_REST_CALIBRATION: 1,
  FULL_RESET: 2,
  VRCHAT_SETTINGS: 3,
  STEAMVR_DISCONNECTED: 4,
  UNASSIGNED_HMD: 5,
  TRACKER_ERROR: 6,
  NETWORK_PROFILE_PUBLIC: 7,
  MOUNTING_CALIBRATION: 8,
  FEET_MOUNTING_CALIBRATION: 9,
  CONTINUOUS_CALIBRATION_CONFIGURED: 10,
  STEAMVR_HANDS_ENABLED: 11,
  STANDABLE_INSTALLED: 12,
  VRCHAT_OSC_TRACKING_DISABLED: 13,
  MOUNTING_METHOD: 14,
  FIRMWARE_UPDATE: 15,
  BODY_PROPORTIONS_UNCONFIGURED: 16,
} as const;

type ChecklistSteps = typeof CHECKLIST_STEPS;
export type ChecklistStepId = ChecklistSteps[keyof ChecklistSteps];

export interface SteamVrChecklistInfo {
  readonly driverConnected: boolean;
  readonly driverInstalled: boolean;
  readonly driverBlockedBySafeMode: boolean;
  readonly driverEnabled: boolean;
}

/** Rich host and world evaluation details backing the Tracking Checklist and Home tracker warnings. */
export interface ChecklistDetails {
  readonly enabledBits: number;
  readonly pendingBits: number;
  readonly publicAdapters: readonly string[];
  readonly affectedTrackers: Readonly<Record<string, readonly TrackerKey[]>>;
  readonly steamVr: SteamVrChecklistInfo;
  readonly standableInstalled: boolean;
}

export interface TrackerChecklistWarning {
  readonly stepId: ChecklistStepId;
  readonly labelKey: string;
}

export type ResetKind =
  | { readonly kind: "Full" }
  | { readonly kind: "Yaw" }
  | { readonly kind: "MountingPose"; readonly parts?: readonly Bone[] | null }
  | { readonly kind: "MountingStep" }
  | { readonly kind: "ClearMounting" };

export interface AssignmentSwap {
  readonly tracker: TrackerKey;
  readonly bone: Bone;
  readonly other: TrackerKey;
  readonly otherBone: Bone;
  readonly epoch: ProfileEpoch;
}

export type GlovePhase = "open" | "fist" | "clear";

export type EngineCommand =
  | { readonly kind: "CalibrateGlove"; readonly phase: GlovePhase; readonly epoch: ProfileEpoch }
  | { readonly kind: "Reset"; readonly reset: ResetKind }
  | { readonly kind: "AssignTracker"; readonly tracker: TrackerKey; readonly epoch: ProfileEpoch; readonly bone: Bone | null }
  | ({ readonly kind: "SwapTrackerAssignments" } & AssignmentSwap)
  | { readonly kind: "SetStepSwap"; readonly attemptId: number; readonly enabled: boolean }
  | { readonly kind: "UndoStepSwap"; readonly attemptId: number }
  | { readonly kind: "ResetTrackerAssignments"; readonly epoch: ProfileEpoch }
  | { readonly kind: "SetManualMounting"; readonly tracker: TrackerKey; readonly epoch: ProfileEpoch; readonly rotationXyzw: QuaternionXyzw; readonly fixed: boolean }
  | { readonly kind: "SetPauseTracking"; readonly paused: boolean }
  | { readonly kind: "SwitchSettingsProfile"; readonly profile: string }
  | { readonly kind: "SwitchUserProfile"; readonly profile: string }
  | { readonly kind: "StartBvhRecording"; readonly path: string }
  | { readonly kind: "StopBvhRecording" }
  | { readonly kind: "StartHeightCalibration" }
  | { readonly kind: "RecenterMocap" }
  | { readonly kind: "SetTapSetupMode"; readonly enabled: boolean };

export type CommandReceipt =
  | { readonly kind: "Applied"; readonly acceptedRev: Revision }
  | { readonly kind: "Unchanged"; readonly currentRev: Revision }
  | { readonly kind: "JobStarted"; readonly job: number; readonly acceptedRev: Revision };

export type Stop = () => void;
export type FluentArgs = Readonly<Record<string, string | number>>;
export type Translate = (key: string, args?: FluentArgs) => string;

/** One native session, or a headless test implementation of that same boundary. */
export interface DangoFbtNativeBridge {
  readonly hidForward?: HidForwardBridge;
  readonly deviceMgmt?: DeviceManagementBridge;
  readonly devTools?: DevToolsBridge;
  /** First delivery is a full overview; subsequent ones are relative to this subscriber. */
  onOverview(listener: (delta: OverviewDelta) => void): Stop;
  /** Deliver the current session state first, then each replacement as it changes. */
  onUiState(listener: (state: UiState) => void): Stop;
  /** Resolve with the engine receipt, or reject on admission or application failure. */
  dispatchCommand(command: EngineCommand): Promise<CommandReceipt>;
  /** Format a Fluent message or attribute; Rust owns catalog lookup and fallback. */
  format(locale: string, key: string, args?: FluentArgs): string;
  /** Format a message without flattening its emphasis or named link spans. */
  formatRich(locale: string, key: string, args?: FluentArgs): readonly UiLocaleSpan[];
  /** Optional native session UI preference mutators. */
  setFastMode?(enabled: boolean): void;
  setWindowVisible?(visible: boolean): void;
  setWindowFocused?(focused: boolean): void;
  setThemeId?(themeId: ThemeId): void;
  setLocale?(locale: string): void;
  availableLocales?(): readonly string[];
}

export const SETTINGS_SECTIONS = [
  "tracking", "trackers", "remote-receivers", "resets", "continuous-calibration", "profiles", "appearance", "behavior", "home",
  "checklist", "keybinds", "routing", "driver", "osc/vrchat", "osc/vmc", "serial", "logs", "diagnostics", "firmware-tool",
  "vrc-warnings", "maintenance", "plugins", "advanced", "about",
] as const;
export type SettingsRoute = `/settings/${typeof SETTINGS_SECTIONS[number]}`;

export const ONBOARDING_STEPS = [
  "home", "quiz/slime-set", "quiz/usage", "quiz/runtime", "quiz/mocap-pos", "dongle", "firmware-tool",
  "add-trackers", "connect-trackers", "trackers-assign", "mounting/choose", "mounting/auto", "mounting/step",
  "mounting/manual", "body-proportions/auto", "body-proportions/manual", "body-proportions/scaled",
  "body-proportions/game-offsets", "done",
] as const;
export type OnboardingRoute = `/onboarding/${typeof ONBOARDING_STEPS[number]}`;

export type TrackerRoute = `/tracker/${number}/${number | "null"}`;
export type DongleRoute = `/dongle/${string}`;
export type PluginRoute = `/plugin/${string}`;
export type DevicesRoute = "/devices" | "/devices/calibration" | "/devices/firmware" | "/devices/dev-tools";
export type RouteId = "/" | "/vr-mode" | "/checklist" | "/recordings" | "/firmware-update" | "/connecting"
  | "/error-reporting-consent" | "/settings" | "/onboarding"
  | TrackerRoute | DongleRoute | PluginRoute | DevicesRoute | SettingsRoute | OnboardingRoute;
