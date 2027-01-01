import { computed, Text, View } from "nsh";
import type { ActiveTrackerStatus, TrackerSummary, Translate } from "../store/types";
import { Badge, type Status } from "../ui/Badge";
import { batteryLevelIcon, batteryLevelTone, Icon, signalLevelIcon, signalLevelTone } from "../ui/Icon";

type StatusPresentation = { label: string; status: Status };
const active = {
  Ok: { label: "tracker-status-ok", status: "ok" },
  Sleeping: { label: "tracker-status-sleeping", status: "sleeping" },
  TimedOut: { label: "tracker-status-timed_out", status: "timed-out" },
} as const satisfies Record<ActiveTrackerStatus, StatusPresentation>;
const inactive = {
  Occluded: { label: "tracker-status-occluded", status: "occluded" },
  Disconnected: { label: "tracker-status-disconnected", status: "disconnected" },
  Busy: { label: "tracker-status-busy", status: "info" },
  Error: { label: "tracker-status-error", status: "error" },
} as const satisfies Record<Exclude<TrackerSummary["status"]["kind"], "Active">, StatusPresentation>;

export interface TrackerStatusBadgeProps {
  tracker: Pick<TrackerSummary, "status" | "batteryPct" | "batteryVolts" | "rssiDbm">;
  t: Translate;
  showTelemetry?: boolean;
}

/** Status stays legible without color; absent measurements are not displayed as zero. */
export function TrackerStatusBadge(props: TrackerStatusBadgeProps) {
  const presentation = computed(() => {
    const status = props.tracker.status;
    return status.kind === "Active" ? active[status.status] : inactive[status.kind];
  });
  const charging = () => props.tracker.batteryVolts != null && props.tracker.batteryVolts > 4.3;
  const battery = computed(() => {
    const pct = props.tracker.batteryPct;
    if (pct != null) return `${Math.round(100 * Math.min(1, Math.max(0, pct)))}%`;
    const volts = props.tracker.batteryVolts;
    return volts == null ? null : `${volts.toFixed(2)} V`;
  });

  return (
    <View class="flex-row flex-wrap items-center gap-2">
      <Badge class="self-center" label={props.t(presentation().label)} status={presentation().status} />
      <If when={props.showTelemetry !== false}>
        <If when={battery()}>
          {(value) => (
            <View class="flex-row items-center gap-1">
              <Icon
                name={batteryLevelIcon(props.tracker.batteryPct, charging())}
                tone={batteryLevelTone(props.tracker.batteryPct, charging())}
                accessibilityLabel={charging() ? props.t("tracker-detail-charging") : undefined}
              />
              <Text
                class="tabular-nums text-muted-foreground"
                accessibilityLabel={`${props.t("tracker-table-column-battery")}: ${value()}`}
              >
                {value()}
              </Text>
            </View>
          )}
        </If>
        <If when={props.tracker.rssiDbm != null}>
          <View class="flex-row items-center gap-1">
            <Icon name={signalLevelIcon(props.tracker.rssiDbm)} tone={signalLevelTone(props.tracker.rssiDbm)} />
            <Text
              class="tabular-nums text-muted-foreground"
              accessibilityLabel={`${props.t("settings-home-tracker_display-numeric_signal")}: ${props.tracker.rssiDbm} dBm`}
            >
              {props.tracker.rssiDbm} dBm
            </Text>
          </View>
        </If>
      </If>
    </View>
  );
}
