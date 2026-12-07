import type {
  Bone,
  TrackerKeyId,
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

export function trackerName(tracker: TrackerSummary, details?: TrackerDetails) {
  if (details?.name) return details.name;
  const identity = tracker.identity;
  if (identity.kind === "Ephemeral") return identity.name;
  switch (identity.hardwareId.kind) {
    case "Udp":
    case "HidRadio":
    case "HidRadioV3":
      return `Tracker #${tracker.key.slot + 1}`;
    case "Driver":
      return details?.model?.trim() || identity.hardwareId.hardwareId;
  }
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

/** Matches upstream `BodyPartIcon` / device role icon: HMD -> headset, VR controllers -> controller, physical trackers -> tracker. */
export function trackerGlyphIcon(tracker: TrackerSummary): IconName {
  if (tracker.assignedBone === "Head") return "headset";
  if (tracker.assignedBone === "LeftHand" || tracker.assignedBone === "RightHand") return "controller";
  if (tracker.identity.kind === "Persistent" && tracker.identity.hardwareId.kind === "Driver") {
    const id = tracker.identity.hardwareId.hardwareId.toLowerCase();
    if (id.includes("hmd") || id.includes("head")) return "headset";
    if (id.includes("hand") || id.includes("controller") || id.includes("left") || id.includes("right")) {
      return "controller";
    }
  }
  return "tracker";
}

/** Formats Stay Aligned yaw correction matching upstream `Intl.NumberFormat` (`0.0 deg` in en, `0.0°` in CJK). */
export function formatStayAlignedDegrees(yawDeg: number, locale = "en"): string {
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
