import { computed, Text, View } from "nsh";
import { trackerRoute, type AppRouter, type Bone, type EngineStore, type TrackerKeyId, type TrackerSummary, type Translate } from "../../store";
import { Button, Icon, type IconTone } from "../../ui";
import { trackerGlowStyle } from "./trackerVelocity";

export interface TrackerDetails {
  readonly name?: string;
  readonly dongleId?: string;
  readonly manufacturer?: string;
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
  showBatteryVoltage?: boolean;
  showNumericSignal?: boolean;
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
      return identity.hardwareId.hardwareId;
  }
}

export function trackerBoneLabel(t: Translate, bone: Bone | null | undefined) {
  const name = bone?.replace(/([a-z])([A-Z])/g, "$1_$2").toUpperCase() ?? "NONE";
  return t(`body_part-${name}`);
}

export function isTrackerCharging(tracker: Pick<TrackerSummary, "batteryVolts">): boolean {
  return tracker.batteryVolts != null && tracker.batteryVolts > 4.3;
}

export function batteryTone(tracker: Pick<TrackerSummary, "batteryPct" | "batteryVolts">): IconTone {
  if (isTrackerCharging(tracker)) return "success";
  const pct = tracker.batteryPct;
  if (pct == null) return "muted-foreground";
  if (pct <= 0.15) return "destructive";
  if (pct <= 0.35) return "warning";
  return "success";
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
  return vector?.map((value) => value.toFixed(digits)).join(" / ");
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

/** The shared name and live connection state rendered by both tracker layouts. */
export function TrackerIdentityCell(props: { tracker: TrackerSummary; details?: TrackerDetails; t: Translate }) {
  const name = computed(() => props.details?.name || (props.tracker.assignedBone
    ? trackerBoneLabel(props.t, props.tracker.assignedBone) : trackerName(props.tracker)));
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
      <View class="size-9 shrink-0 items-center justify-center rounded-md bg-primary/20">
        <Icon name={props.tracker.assignedBone ? "bone" : "tracker"} size={20} tone="primary" />
      </View>
      <View class="min-w-0 flex-1 gap-0.5">
        <Text class="truncate text-sm font-semibold text-foreground">{name()}</Text>
        <View class="flex-row items-center gap-1.5">
          <View class={`size-1.5 shrink-0 rounded-full ${status().dot}`} />
          <Text class="min-w-0 truncate text-xs text-muted-foreground">{props.t(status().label)}</Text>
        </View>
      </View>
    </View>
  );
}

/** The card subscribes to its generation-scoped tracker row, not the full overview. */
export function TrackerCard(props: TrackerCardProps) {
  const tracker = () => props.store.tracker(props.trackerKey);
  const details = computed(() => props.trackerDetails?.(props.trackerKey));
  const rotation = () => formatTrackerVector(tracker()?.rotationDeg ?? details()?.rotationDeg, 1);
  const acceleration = () => formatTrackerVector(tracker()?.accelMps2 ?? details()?.accelerationMps2, 2);
  const packetLoss = () => {
    const row = tracker();
    return formatPacketLossSummary(row?.packetLossPct ?? details()?.packetLoss, row?.packetsLost, row?.packetsReceived);
  };
  const glow = computed(() => trackerGlowStyle(props.velocity?.() ?? 0));

  return (
    <If when={tracker()}>
      {(row) => (
        <Button
          testID={`tracker-card-${props.trackerKey}`}
          role="link"
          variant="secondary"
          class="min-h-24 flex-1 flex-col items-stretch gap-2 rounded-lg border border-transparent"
          style={glow()}
          onPress={() => props.router.navigate(trackerRoute(row().key))}
        >
          <View class="flex-row items-center gap-2">
            <TrackerIdentityCell tracker={row()} details={details()} t={props.store.t} />
            <Icon name="chevron-right" tone="muted-foreground" />
          </View>
          <View class="flex-row flex-wrap items-center gap-x-3 gap-y-1">
            <If when={row().batteryPct != null || row().batteryVolts != null}>
              <View class="flex-row items-center gap-1">
                <Icon name={isTrackerCharging(row()) ? "zap" : "battery"} tone={batteryTone(row())} />
                <Text class="text-xs tabular-nums text-muted-foreground">
                  {[
                    trackerBatteryPercent(row()),
                    props.showBatteryVoltage !== false && row().batteryVolts != null ? `${row().batteryVolts?.toFixed(2)}V` : null,
                  ].filter(Boolean).join(" · ") || `${row().batteryVolts?.toFixed(2)}V`}
                </Text>
              </View>
            </If>
            <If when={row().rssiDbm != null || row().pingMs != null || packetLoss() != null}>
              <View class="flex-row items-center gap-1">
                <Icon name="wifi" tone="success" />
                <View>
                  <If when={props.showNumericSignal !== false && (row().rssiDbm != null || row().pingMs != null)}>
                    <Text class="text-xs tabular-nums text-muted-foreground">
                      {[
                        row().rssiDbm == null ? null : `${row().rssiDbm} dBm`,
                        row().pingMs == null ? null : `${row().pingMs} ms`,
                      ].filter(Boolean).join(" · ")}
                    </Text>
                  </If>
                  <If when={packetLoss()}>
                    {(loss) => <Text class="text-xs tabular-nums text-muted-foreground">{loss()}</Text>}
                  </If>
                </View>
              </View>
            </If>
            <If when={row().tempC != null}>
              <Text class="text-xs tabular-nums text-muted-foreground">{row().tempC?.toFixed(1)} °C</Text>
            </If>
            <If when={row().stayAlignedYawDeg != null || row().stayAlignedLocked}>
              <View class="flex-row items-center gap-1">
                <Icon name="lock" tone={row().stayAlignedLocked ? "success" : "warning"}
                  accessibilityLabel={props.store.t(row().stayAlignedLocked ? "tracker-stay_aligned-locked" : "tracker-table-column-stay_aligned")} />
                <Text class="text-xs tabular-nums text-muted-foreground">{row().stayAlignedYawDeg?.toFixed(1) ?? "—"}{row().stayAlignedYawDeg == null ? "" : "°"}</Text>
              </View>
            </If>
            <If when={rotation()}>
              {(value) => <Text class="text-xs tabular-nums text-muted-foreground">{props.store.t("tracker-table-column-rotation")}: {value()}</Text>}
            </If>
            <If when={acceleration()}>
              {(value) => <Text class="text-xs tabular-nums text-muted-foreground">{props.store.t("tracker-table-column-linear-acceleration")}: {value()}</Text>}
            </If>
          </View>
        </Button>
      )}
    </If>
  );
}
