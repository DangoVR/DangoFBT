import type {
  Bone,
  EngineStore,
  HardwareTrackerId,
  TrackerFirmwareState,
  TrackerKeyId,
  TrackerStatus,
  TrackerSummary,
  TrackerWarmupState,
  Translate,
} from "../store";
import {
  batteryLevelIcon,
  batteryLevelTone,
  signalLevelIcon,
  signalLevelTone,
  type IconName,
  type IconTone,
} from "../ui";

export interface TrackerDetails {
  readonly name?: string;
  readonly model?: string;
  readonly dongleId?: string;
  readonly manufacturer?: string;
  readonly pairingId?: number;
  readonly ipAddress?: string;
  readonly macAddress?: string;
  /** Euler angles in degrees and measured acceleration in m/s², both XYZ. */
  readonly rotationDeg?: readonly [number, number, number];
  readonly accelerationMps2?: readonly [number, number, number];
  /** Radio packet loss ratio, from 0 to 1. */
  readonly packetLoss?: number;
}

export type TrackerDetailsLookup = (key: TrackerKeyId) => TrackerDetails | undefined;

export type HandSlotClass = "external" | "physical";

/** Immutable wrist coexistence class matching Rust `HandSlotClass::for_identity`. */
export function handSlotClass(tracker: Pick<TrackerSummary, "identity">): HandSlotClass {
  const id = tracker.identity;
  if (id.kind === "Persistent") {
    switch (id.hardwareId.kind) {
      case "Driver":
        return "external";
      case "Udp":
      case "HidRadio":
      case "HidRadioV3":
      case "External":
        return "physical";
    }
  }
  return id.origin === "VrChatOsc" || id.origin === "Vmc" ? "external" : "physical";
}

const sides = ["Left", "Right"] as const;
const digits = ["Index", "Middle", "Ring", "Little"] as const;

export const mountingParts: Record<"feet" | "fingers" | "toes", readonly Bone[]> = {
  feet: ["LeftFoot", "RightFoot"],
  fingers: sides.flatMap<Bone>((side) => [
    `${side}ThumbMetacarpal`, `${side}ThumbProximal`, `${side}ThumbDistal`,
    ...digits.flatMap<Bone>((finger) => [
      `${side}${finger}Proximal`, `${side}${finger}Intermediate`, `${side}${finger}Distal`,
    ]),
  ]),
  toes: sides.flatMap<Bone>((side) => [
    `${side}BigToe`, ...digits.map<Bone>((digit) => `${side}${digit}Toe`),
  ]),
};
export type MountingGroup = keyof typeof mountingParts;

export function hasMountingGroup(store: EngineStore, group: MountingGroup) {
  return store.trackerKeys().some((key) => {
    const bone = store.tracker(key)?.assignedBone;
    return bone != null && mountingParts[group].includes(bone);
  });
}

export function isWristBone(bone: Bone | null | undefined): boolean {
  return bone === "LeftHand" || bone === "RightHand";
}

export function isArm(bone: Bone) {
  return bone.endsWith("Shoulder") || bone.endsWith("UpperArm") || bone.endsWith("LowerArm") || isWristBone(bone);
}

const BONE_SORT_RANK: Readonly<Record<Bone, number>> = {
  Head: 0,
  Neck: 1,
  UpperChest: 2,
  LowerChest: 3,
  UpperWaist: 4,
  LowerWaist: 5,
  Hip: 6,
  LeftUpperLeg: 10,
  RightUpperLeg: 11,
  LeftLowerLeg: 12,
  RightLowerLeg: 13,
  LeftFoot: 14,
  RightFoot: 15,
  LeftBigToe: 16,
  LeftIndexToe: 17,
  LeftMiddleToe: 18,
  LeftRingToe: 19,
  LeftLittleToe: 20,
  RightBigToe: 21,
  RightIndexToe: 22,
  RightMiddleToe: 23,
  RightRingToe: 24,
  RightLittleToe: 25,
  LeftShoulder: 30,
  RightShoulder: 31,
  LeftUpperArm: 32,
  RightUpperArm: 33,
  LeftLowerArm: 34,
  RightLowerArm: 35,
  LeftHand: 36,
  RightHand: 37,
  LeftThumbMetacarpal: 38,
  LeftThumbProximal: 39,
  LeftThumbDistal: 40,
  LeftIndexProximal: 41,
  LeftIndexIntermediate: 42,
  LeftIndexDistal: 43,
  LeftMiddleProximal: 44,
  LeftMiddleIntermediate: 45,
  LeftMiddleDistal: 46,
  LeftRingProximal: 47,
  LeftRingIntermediate: 48,
  LeftRingDistal: 49,
  LeftLittleProximal: 50,
  LeftLittleIntermediate: 51,
  LeftLittleDistal: 52,
  RightThumbMetacarpal: 53,
  RightThumbProximal: 54,
  RightThumbDistal: 55,
  RightIndexProximal: 56,
  RightIndexIntermediate: 57,
  RightIndexDistal: 58,
  RightMiddleProximal: 59,
  RightMiddleIntermediate: 60,
  RightMiddleDistal: 61,
  RightRingProximal: 62,
  RightRingIntermediate: 63,
  RightRingDistal: 64,
  RightLittleProximal: 65,
  RightLittleIntermediate: 66,
  RightLittleDistal: 67,
};

export function boneSortRank(bone: Bone | null | undefined): number {
  return bone ? BONE_SORT_RANK[bone] : 999;
}

export function hasMountingArm(store: EngineStore) {
  return store.trackerKeys().some((key) => {
    const row = store.tracker(key);
    return row?.assignedBone != null && isArm(row.assignedBone)
      && row.status.kind === "Active" && row.status.status === "Ok"
      && !row.mountingFixed && !row.fallbackActive
      && row.positionM == null && handSlotClass(row) === "physical";
  });
}

/** True when at least one active worn arm tracker is assigned (excluding external VR hand controllers). */
export function hasWornArmTracker(store: EngineStore): boolean {
  return store.trackerKeys().some((key) => {
    const row = store.tracker(key);
    if (!row?.assignedBone || !isArm(row.assignedBone)) return false;
    if (row.status.kind !== "Active" || row.status.status !== "Ok") return false;
    return !isWristBone(row.assignedBone) || handSlotClass(row) === "physical";
  });
}

/** Returns `true` when assigning `candidate` to `bone` will displace `occupant`. */
export function conflictsOnBone(
  candidate: Pick<TrackerSummary, "identity">,
  occupant: Pick<TrackerSummary, "identity">,
  bone: Bone,
): boolean {
  return !isWristBone(bone) || handSlotClass(candidate) === handSlotClass(occupant);
}

export function hidTrackerShortId(
  hardwareId: Extract<HardwareTrackerId, { kind: "HidRadio" | "HidRadioV3" }>,
): string {
  const bytes = hardwareId.kind === "HidRadio"
    ? hardwareId.wirelessAddr
    : (
      hardwareId.hardwareId[6] === 0
      && hardwareId.hardwareId[7] === 0
      && hardwareId.hardwareId.slice(0, 6).some((byte) => byte !== 0)
        ? hardwareId.hardwareId.slice(0, 6)
        : hardwareId.hardwareId
    );
  return bytes
    .map((byte) => byte.toString(16).padStart(2, "0"))
    .join("")
    .toUpperCase()
    .slice(-5);
}

const TRACKER_PREFIX_KEY = "settings-general-gesture_control-column-tracker";

function trackerPrefix(t?: Translate): string {
  if (!t) return "Tracker";
  const translated = t(TRACKER_PREFIX_KEY).trim();
  return translated && translated !== TRACKER_PREFIX_KEY ? translated : "Tracker";
}

export function defaultTrackerName(
  tracker: Pick<TrackerSummary, "key" | "identity">,
  details?: Pick<TrackerDetails, "model" | "pairingId">,
  t?: Translate,
): string {
  const identity = tracker.identity;
  if (identity.kind === "Ephemeral") return identity.name;
  switch (identity.hardwareId.kind) {
    case "HidRadio":
    case "HidRadioV3": {
      const prefix = trackerPrefix(t);
      const shortId = hidTrackerShortId(identity.hardwareId);
      return details?.pairingId != null && Number.isFinite(details.pairingId)
        ? `${prefix} ${shortId} (#${details.pairingId})`
        : `${prefix} ${shortId}`;
    }
    case "Udp":
      return `${trackerPrefix(t)} #${tracker.key.slot + 1}`;
    case "External":
      return details?.model?.trim() || `ext:${identity.hardwareId.scheme}:${identity.hardwareId.id}`;
    case "Driver":
      return details?.model?.trim() || identity.hardwareId.hardwareId;
  }
}

export function trackerName(
  tracker: TrackerSummary,
  details?: TrackerDetails,
  t?: Translate,
): string {
  return details?.name || defaultTrackerName(tracker, details, t);
}

export interface DongleLabelMeta {
  readonly customName?: string | null;
  readonly model?: string | null;
  readonly board?: string | null;
  readonly boardTarget?: string | null;
}

export function formatDongleDefaultName(
  id: string,
  meta?: DongleLabelMeta | null,
): string | undefined {
  const hardware = [meta?.model, meta?.board, meta?.boardTarget]
    .map((value) => value?.trim())
    .find((value): value is string => Boolean(value));
  if (!hardware) return undefined;
  const trimmedId = id.trim();
  if (!trimmedId || hardware.toLowerCase().includes(trimmedId.toLowerCase())) {
    return hardware;
  }
  return `${hardware} #${trimmedId}`;
}

export function formatDongleDisplayName(
  id: string,
  meta?: DongleLabelMeta | null,
): string | undefined {
  const custom = meta?.customName?.trim();
  if (custom) return custom;
  return formatDongleDefaultName(id, meta);
}

export function trackerBoneLabel(t: Translate, bone: Bone | null | undefined) {
  const name = bone?.replace(/([a-z])([A-Z])/g, "$1_$2").toUpperCase() ?? "NONE";
  return t(`body_part-${name}`);
}

export function isTrackerCharging(tracker: Pick<TrackerSummary, "batteryVolts">): boolean {
  return tracker.batteryVolts != null && tracker.batteryVolts > 4.3;
}

export function batteryIcon(tracker: Pick<TrackerSummary, "batteryPct" | "batteryVolts">): IconName {
  return batteryLevelIcon(tracker.batteryPct, isTrackerCharging(tracker));
}

export function batteryTone(tracker: Pick<TrackerSummary, "batteryPct" | "batteryVolts">): IconTone {
  return batteryLevelTone(tracker.batteryPct, isTrackerCharging(tracker));
}

export function signalIcon(tracker: Pick<TrackerSummary, "rssiDbm" | "pingMs">): IconName {
  return signalLevelIcon(tracker.rssiDbm, tracker.pingMs != null);
}

export function signalTone(tracker: Pick<TrackerSummary, "rssiDbm" | "pingMs">): IconTone {
  return signalLevelTone(tracker.rssiDbm, tracker.pingMs != null);
}

export function trackerBatteryPercent(tracker: Pick<TrackerSummary, "batteryPct">): string | null {
  if (tracker.batteryPct == null || !Number.isFinite(tracker.batteryPct)) return null;
  const clamped = Math.min(1, Math.max(0, tracker.batteryPct));
  return `${Math.round(clamped * 100)}%`;
}

export function formatBatteryRuntime(runtimeUs: number | null | undefined): string | null {
  if (runtimeUs == null || !Number.isFinite(runtimeUs) || runtimeUs <= 0) return null;
  const totalMin = Math.floor(runtimeUs / 60_000_000);
  if (totalMin <= 0) return null;
  const hours = Math.floor(totalMin / 60);
  const mins = totalMin % 60;
  return hours > 0 ? `${hours}h ${mins}m` : `${mins}m`;
}

export function formatTrackerVector(vector: readonly [number, number, number] | null | undefined, digits: number) {
  const zeroCutoff = 0.5 * 10 ** -digits;
  return vector
    ?.map((value) => (Math.abs(value) < zeroCutoff ? 0 : value).toFixed(digits))
    .join(" / ");
}

export function formatPacketLoss(loss: number | null | undefined) {
  return loss == null || !Number.isFinite(loss) ? null : `${(loss * 100).toFixed(1)}%`;
}

export function formatPacketLossSummary(
  loss: number | null | undefined,
  packetsLost?: number | null,
  packetsReceived?: number | null,
): string | null {
  if (packetsLost != null && packetsReceived != null) {
    const pct = loss != null && Number.isFinite(loss)
      ? Math.round(loss * 100)
      : (packetsLost + packetsReceived > 0 ? Math.round((packetsLost / (packetsLost + packetsReceived)) * 100) : 0);
    return `${pct}% (${packetsLost} / ${packetsReceived})`;
  }
  return formatPacketLoss(loss);
}

function isExternalControllerId(tracker: Pick<TrackerSummary, "identity">): boolean {
  if (tracker.identity.kind === "Persistent" && tracker.identity.hardwareId.kind === "Driver") {
    const id = tracker.identity.hardwareId.hardwareId.toLowerCase();
    return id.includes("hand") || id.includes("controller") || id.includes("left") || id.includes("right");
  }
  return false;
}

function isExternalHeadsetId(tracker: Pick<TrackerSummary, "identity">): boolean {
  if (tracker.identity.kind === "Persistent" && tracker.identity.hardwareId.kind === "Driver") {
    const id = tracker.identity.hardwareId.hardwareId.toLowerCase();
    return id.includes("hmd") || id.includes("head");
  }
  return false;
}

/** Abstract body-part icon highlighting the assigned anatomical region. */
export function bodyPartIcon(bone: Bone): IconName {
  switch (bone) {
    case "Head": return "headset";
    case "Neck": return "body-neck";
    case "UpperChest": return "body-upper-chest";
    case "LowerChest": return "body-lower-chest";
    case "UpperWaist": return "body-upper-waist";
    case "LowerWaist": return "body-lower-waist";
    case "Hip": return "body-hip";
    case "LeftUpperLeg": return "body-upper-leg-left";
    case "RightUpperLeg": return "body-upper-leg-right";
    case "LeftLowerLeg": return "body-lower-leg-left";
    case "RightLowerLeg": return "body-lower-leg-right";
    case "LeftFoot": return "body-foot-left";
    case "RightFoot": return "body-foot-right";
    case "LeftShoulder": return "body-shoulder-left";
    case "RightShoulder": return "body-shoulder-right";
    case "LeftUpperArm": return "body-upper-arm-left";
    case "RightUpperArm": return "body-upper-arm-right";
    case "LeftLowerArm": return "body-lower-arm-left";
    case "RightLowerArm": return "body-lower-arm-right";
    case "LeftHand": return "body-hand-left";
    case "RightHand": return "body-hand-right";
    default:
      if (bone.endsWith("Toe")) {
        return bone.startsWith("Left") ? "body-toe-left" : "body-toe-right";
      }
      return bone.startsWith("Left") ? "body-fingers-left" : "body-fingers-right";
  }
}

/** Matches assigned body-part icon (keeping VR controllers distinct on wrists) and falls back to hardware role for unassigned trackers. */
export function trackerGlyphIcon(tracker: TrackerSummary): IconName {
  if (tracker.assignedBone) {
    if (isWristBone(tracker.assignedBone) && handSlotClass(tracker) === "external") return "controller";
    return bodyPartIcon(tracker.assignedBone);
  }
  if (isExternalHeadsetId(tracker)) return "headset";
  if (isExternalControllerId(tracker)) return "controller";
  return "tracker";
}

/** Hardware-faithful icon for assignment lists and dual-lane wrist slots: physical IMU & generic body trackers -> tracker, external HMD -> headset, external wrist/controller -> controller. */
export function assignmentDeviceIcon(
  tracker: Pick<TrackerSummary, "identity" | "assignedBone">,
): IconName {
  if (handSlotClass(tracker) === "physical") return "tracker";
  if (tracker.assignedBone === "Head" || isExternalHeadsetId(tracker)) return "headset";
  if (isWristBone(tracker.assignedBone) || isExternalControllerId(tracker)) return "controller";
  return "tracker";
}

/** Formats Continuous Calibration yaw correction matching upstream `Intl.NumberFormat` (`0.0 deg` in en, `0.0°` in CJK). */
export function formatHeadingDegrees(yawDeg: number, locale = "en"): string {
  const normalized = Math.abs(yawDeg) < 0.05 ? 0 : yawDeg;
  const compactSymbol = locale.startsWith("zh") || locale === "ja" || locale === "ko";
  return compactSymbol ? `${normalized.toFixed(1)}°` : `${normalized.toFixed(1)} deg`;
}

export interface WarmupBadgeInfo {
  readonly dot: string;
  readonly tone: "primary" | "destructive" | "warning" | "success";
  readonly short: string;
  readonly detail: string;
}

export function warmupBadgeInfo(
  state: TrackerWarmupState | undefined,
  t: Translate,
): WarmupBadgeInfo | null {
  if (!state) return null;
  switch (state.kind) {
    case "Unknown":
      return null;
    case "StartupHold":
      return {
        dot: "bg-primary",
        tone: "primary",
        short: t("tracker-warmup-startup_hold-short", { secs: state.remainingSecs }),
        detail: t("tracker-warmup-startup_hold-detail", { secs: state.remainingSecs }),
      };
    case "ColdStart":
      return {
        dot: "bg-destructive",
        tone: "destructive",
        short: t("tracker-warmup-cold_start-short"),
        detail: t("tracker-warmup-cold_start-detail"),
      };
    case "WarmingUp":
      return {
        dot: "bg-warning",
        tone: "warning",
        short: t("tracker-warmup-warming_up-short", { mins: state.elapsedMins }),
        detail: t("tracker-warmup-warming_up-detail", { mins: state.elapsedMins }),
      };
    case "Stable":
      return {
        dot: "bg-success",
        tone: "success",
        short: t("tracker-warmup-stable-short"),
        detail: t("tracker-warmup-stable-detail"),
      };
  }
}

const CALIBRATION_PHASE_NAMES: readonly string[] = [
  "none",
  "identify",
  "wait_still",
  "sensor_retrim",
  "collect",
  "wait_pose",
  "capture_pose",
  "pose_done",
  "retry",
  "wait_rotation",
  "record_rotation",
  "fit",
  "freeze",
  "validate",
  "probation",
  "apply_pending",
  "applied",
  "confirm",
  "storage",
  "coverage",
];

export function calibrationPhaseName(phase: number): string {
  return CALIBRATION_PHASE_NAMES[phase] ?? `#${phase}`;
}

export interface TrackerStatusSummaryInfo {
  readonly labelKey: string;
  readonly dot: string;
}

/**
 * Primary user-facing status label for Home cards/rows: keeps normal users focused on
 * simple states (Connected, Connected (Resting), Connected (Entering Sleep),
 * Connected (Calibrating), Sleeping) without exposing raw firmware protocol fields.
 */
export function trackerPrimaryStatusInfo(tracker: TrackerSummary): TrackerStatusSummaryInfo {
  const status = tracker.status;
  switch (status.kind) {
    case "Active":
      if (status.status === "Sleeping") {
        return { labelKey: "tracker-status-sleeping", dot: "bg-muted-foreground" };
      }
      if (status.status === "TimedOut") {
        return { labelKey: "tracker-status-timed_out", dot: "bg-warning" };
      }
      if (tracker.firmwareState?.calibration?.active) {
        return { labelKey: "tracker-status-ok-calibrating", dot: "bg-special" };
      }
      if (
        tracker.firmwareState?.powerPhase === "will_wom"
        || tracker.firmwareState?.powerPhase === "will_wom_forced"
      ) {
        return { labelKey: "tracker-status-ok-entering_sleep", dot: "bg-success" };
      }
      if (
        tracker.firmwareState?.trackerRest?.state === "rest"
        || (tracker.continuousCalibrationLocked && tracker.firmwareState?.trackerRest?.state !== "not_rest")
      ) {
        return { labelKey: "tracker-status-ok-resting", dot: "bg-success" };
      }
      return { labelKey: "tracker-status-ok", dot: "bg-success" };
    case "Disconnected":
      return { labelKey: "tracker-status-disconnected", dot: "bg-muted-foreground" };
    case "Occluded":
      return { labelKey: "tracker-status-occluded", dot: "bg-warning" };
    case "Busy":
      return { labelKey: "tracker-status-busy", dot: "bg-special" };
    case "Error":
      return { labelKey: "tracker-status-error", dot: "bg-destructive" };
  }
}

export function formatFirmwareTrackerRest(
  rest: NonNullable<TrackerFirmwareState["trackerRest"]>,
  t: Translate,
): string {
  const stateLabel = t(`tracker-firmware-rest-${rest.state}`);
  return rest.detail === "observed" ? stateLabel : `${stateLabel} (${rest.detail})`;
}

export function formatFirmwareFusionRest(
  fusion: NonNullable<TrackerFirmwareState["fusionRest"]>,
  t: Translate,
  compact = false,
): string {
  const stateLabel = t(`tracker-firmware-fusion_rest-${fusion.state}`);
  const sep = compact ? " " : ": ";
  if (fusion.backend === "vqf") return `VQF${sep}${stateLabel}`;
  if (fusion.backend === "eqf") return `EQF${sep}${stateLabel}`;
  return `${t("tracker-firmware-fusion_backend-unknown")}${sep}${stateLabel}`;
}

export function formatFirmwareCalibration(
  cal: NonNullable<TrackerFirmwareState["calibration"]>,
  t: Translate,
): string {
  const kindLabel = t(`tracker-firmware-cal-kind-${cal.kind}`);
  const stageLabel = cal.outcome !== "none"
    ? t(`tracker-firmware-cal-outcome-${cal.outcome}`)
    : t(`tracker-firmware-cal-event-${cal.event}`);
  const phaseLabel = cal.phase > 0 ? ` · ${calibrationPhaseName(cal.phase)}` : "";
  return `${kindLabel}: ${stageLabel}${phaseLabel}`;
}

/** Compact one-line firmware telemetry summary shown only when Developer Mode is enabled. */
export function formatDeveloperFirmwareSummary(
  fw: TrackerFirmwareState | null | undefined,
  t: Translate,
  status?: TrackerStatus,
): string | null {
  if (!fw) return null;
  const isSleeping = status?.kind === "Active" && status.status === "Sleeping";
  const isOffline = status?.kind === "Disconnected" || (status?.kind === "Active" && status.status === "TimedOut");
  const parts: string[] = [];
  if (
    !isSleeping
    && !isOffline
    && fw.trackerRest
    && fw.trackerRest.state !== "unknown"
    && !(fw.trackerRest.state === "rest" && fw.trackerRest.detail === "observed")
  ) {
    parts.push(formatFirmwareTrackerRest(fw.trackerRest, t));
  }
  if (
    !isSleeping
    && !isOffline
    && fw.fusionRest
    && fw.fusionRest.state !== "unknown"
    && fw.fusionRest.state !== "unavailable"
  ) {
    parts.push(formatFirmwareFusionRest(fw.fusionRest, t, true));
  }
  if (fw.calibration && (!isSleeping || fw.calibration.active)) {
    parts.push(formatFirmwareCalibration(fw.calibration, t));
  }
  if (
    fw.powerPhase
    && fw.powerPhase !== "will_wom"
    && !(isSleeping && fw.powerPhase === "will_wom_forced")
  ) {
    parts.push(t(`tracker-firmware-power-${fw.powerPhase}`));
  }
  return parts.length > 0 ? parts.join(" · ") : null;
}
