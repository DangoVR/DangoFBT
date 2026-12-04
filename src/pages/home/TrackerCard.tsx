import { computed, Text, View } from "nsh";
import {
  trackerRoute,
  type AppRouter,
  type Bone,
  type EngineStore,
  type TrackerChecklistWarning,
  type TrackerKeyId,
  type TrackerSummary,
  type TrackerWarmupState,
  type Translate,
} from "../../store";
import {
  Badge,
  batteryLevelIcon,
  batteryLevelTone,
  Button,
  Icon,
  signalLevelIcon,
  signalLevelTone,
  Tooltip,
  type IconName,
  type IconTone,
} from "../../ui";
import { trackerGlowStyle } from "./trackerVelocity";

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

export interface TrackerCardProps {
  store: EngineStore;
  router: AppRouter;
  trackerKey: TrackerKeyId;
  trackerDetails?: TrackerDetailsLookup;
  velocity?: () => number;
  warning?: () => TrackerChecklistWarning | undefined;
  showBatteryVoltage?: boolean;
  showNumericSignal?: boolean;
  showPairingId?: boolean;
}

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

/** The shared name and live connection state rendered by both tracker layouts. */
export function TrackerIdentityCell(props: {
  tracker: TrackerSummary;
  details?: TrackerDetails;
  warning?: TrackerChecklistWarning;
  t: Translate;
}) {
  const name = computed(() => props.details?.name || (props.tracker.assignedBone
    ? trackerBoneLabel(props.t, props.tracker.assignedBone) : trackerName(props.tracker, props.details)));
  const status = computed(() => {
    const status = props.tracker.status;
    switch (status.kind) {
      case "Active":
        if (status.status === "Ok") return { label: "tracker-status-ok", dot: "bg-success" };
        if (status.status === "Sleeping") return { label: "tracker-status-sleeping", dot: "bg-warning" };
        return { label: "tracker-status-timed_out", dot: "bg-warning" };
      case "Disconnected": return { label: "tracker-status-disconnected", dot: "bg-warning" };
      case "Occluded": return { label: "tracker-status-occluded", dot: "bg-warning" };
      case "Busy": return { label: "tracker-status-busy", dot: "bg-special" };
      case "Error": return { label: "tracker-status-error", dot: "bg-destructive" };
    }
  });

  return (
    <View class="min-w-0 flex-1 flex-row items-center gap-2">
      <View class={`relative size-9 shrink-0 items-center justify-center rounded-md bg-primary/20 ${
        props.warning ? "border-2 border-warning" : ""
      }`}>
        <Icon name={trackerGlyphIcon(props.tracker)} size={20} tone="primary" />
        <If when={props.warning}>
          {(warn) => (
            <View class="absolute -right-1.5 -bottom-1 rounded-full bg-card p-0.5">
              <Icon
                name="alert-triangle"
                size={12}
                tone="warning"
                accessibilityLabel={props.t(warn().labelKey)}
              />
            </View>
          )}
        </If>
      </View>
      <View class="min-w-0 flex-1 gap-0.5">
        <Text style={{ numberOfLines: 1 }} class="truncate text-(length:--type-sm) font-semibold text-foreground">{name()}</Text>
        <View class="flex-row items-center gap-1.5">
          <View class={`size-1.5 shrink-0 rounded-full ${status().dot}`} />
          <Text style={{ numberOfLines: 1 }} class="min-w-0 shrink truncate text-(length:--type-xs) text-muted-foreground">{props.t(status().label)}</Text>
          <If when={props.tracker.fallbackActive}>
            <Badge status="warning" label={props.t("tracker-status-fallback")} class="min-h-5 shrink-0 px-1.5 py-0" />
          </If>
        </View>
      </View>
    </View>
  );
}

/**
 * Compact Home card matching upstream `TrackerCard` (`TrackerSmol`): displays only
 * low-rate status/battery/signal/Stay Aligned indicators so stationary IMU float noise
 * never triggers full-window text layout & Direct2D redraws.
 */
export function TrackerCard(props: TrackerCardProps) {
  const tracker = () => props.store.tracker(props.trackerKey);
  const details = computed(() => props.trackerDetails?.(props.trackerKey));
  const warning = () => props.warning?.();
  const glow = computed(() => trackerGlowStyle(props.velocity?.() ?? 0));
  const warmup = computed(() => warmupBadgeInfo(tracker()?.warmupState, props.store.t));

  return (
    <If when={tracker()}>
      {(row) => (
        <Button
          testID={`tracker-card-${props.trackerKey}`}
          role="link"
          variant="card"
          class={`min-h-20 flex-1 flex-col items-stretch gap-2 rounded-lg border ${
            warning() ? "border-warning/80" : "border-transparent"
          }`}
          style={glow()}
          tooltip={warning()
            ? <Tooltip label={props.store.t(warning()!.labelKey)} />
            : warmup()
              ? <Tooltip label={warmup()!.detail} />
              : undefined}
          onPress={() => props.router.navigate(trackerRoute(row().key))}
        >
          <View class="flex-row items-center gap-2">
            <TrackerIdentityCell tracker={row()} details={details()} warning={warning()} t={props.store.t} />
            <Icon name="chevron-right" tone="muted-foreground" />
          </View>
          <If when={row().batteryPct != null || row().batteryVolts != null || row().rssiDbm != null || row().pingMs != null || row().stayAlignedYawDeg != null || row().stayAlignedLocked || warmup() !== null || (props.showPairingId && details()?.pairingId != null)}>
            <View class="flex-row flex-wrap items-center gap-x-3 gap-y-1">
              <If when={props.showPairingId && details()?.pairingId != null}>
                <Text style={{ numberOfLines: 1 }} class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                  {`#${details()!.pairingId}`}
                </Text>
              </If>
              <If when={row().batteryPct != null || row().batteryVolts != null}>
                <View class="flex-row items-center gap-1">
                  <Icon name={batteryIcon(row())} tone={batteryTone(row())} />
                  <Text style={{ numberOfLines: 1 }} class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                    {[
                      (!isTrackerCharging(row()) && formatBatteryRuntime(row().batteryRuntimeUs)) || trackerBatteryPercent(row()),
                      !isTrackerCharging(row()) && formatBatteryRuntime(row().batteryRuntimeUs) ? trackerBatteryPercent(row()) : null,
                      props.showBatteryVoltage !== false && row().batteryVolts != null ? `${row().batteryVolts?.toFixed(2)}V` : null,
                    ].filter(Boolean).join(" · ") || `${row().batteryVolts?.toFixed(2)}V`}
                  </Text>
                </View>
              </If>
              <If when={row().rssiDbm != null || row().pingMs != null}>
                <View class="flex-row items-center gap-1">
                  <Icon name={signalIcon(row())} tone={signalTone(row())} />
                  <If when={props.showNumericSignal !== false}>
                    <Text style={{ numberOfLines: 1 }} class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                      {[
                        row().rssiDbm == null ? null : `${row().rssiDbm} dBm`,
                        row().pingMs == null ? null : `${row().pingMs} ms`,
                      ].filter(Boolean).join(" · ")}
                    </Text>
                  </If>
                </View>
              </If>
              <If when={row().stayAlignedYawDeg != null || row().stayAlignedLocked}>
                <View class="flex-row items-center gap-1">
                  <If when={row().stayAlignedLocked}>
                    <Icon
                      name="lock"
                      size={13}
                      tone="lock"
                      accessibilityLabel={props.store.t("tracker-stay_aligned-locked")}
                    />
                  </If>
                  <Text style={{ numberOfLines: 1 }} class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                    {formatStayAlignedDegrees(row().stayAlignedYawDeg ?? 0, props.store.locale())}
                  </Text>
                </View>
              </If>
              <If when={warmup()}>
                {(info) => (
                  <View testID={`tracker-card-warmup-${props.trackerKey}`} class="flex-row items-center gap-1">
                    <View class={`size-1.5 shrink-0 rounded-full ${info().dot}`} />
                    <Text style={{ numberOfLines: 1 }} class="text-(length:--type-xs) text-muted-foreground">
                      {info().short}
                    </Text>
                  </View>
                )}
              </If>
            </View>
          </If>
        </Button>
      )}
    </If>
  );
}
