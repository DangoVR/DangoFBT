import { Scroll, Text, View } from "nsh";
import { TrackerStatusBadge } from "../../components";
import { trackerRoute, type AppRouter, type EngineStore, type TrackerKeyId, type TrackerSummary } from "../../store";
import { Button } from "../../ui";
import { trackerBoneLabel, trackerName, type TrackerCardProps, type TrackerDetailsLookup } from "./TrackerCard";

export interface TrackerTableProps {
  store: EngineStore;
  router: AppRouter;
  trackerKeys: readonly TrackerKeyId[];
  trackerDetails?: TrackerDetailsLookup;
}

const nameColumn = "min-w-0 flex-1";
const boneColumn = "w-28 shrink-0";
const statusColumn = "w-24 shrink-0";
const valueColumn = "w-16 shrink-0 text-right tabular-nums";
const columns = [
  { label: "tracker-table-column-name", class: nameColumn },
  { label: "tracker-table-column-type", class: boneColumn },
  { label: "Status", class: statusColumn },
  { label: "tracker-table-column-battery", class: valueColumn },
  { label: "RSSI", class: valueColumn },
  { label: "tracker-table-column-temperature", class: valueColumn },
] as const;
const missing = "—";

function battery(tracker: TrackerSummary) {
  if (tracker.batteryPct != null) return `${Math.round(100 * Math.min(1, Math.max(0, tracker.batteryPct)))}%`;
  return tracker.batteryVolts != null ? `${tracker.batteryVolts.toFixed(2)} V` : missing;
}

function TrackerTableRow(props: TrackerCardProps) {
  return (
    <If when={props.store.tracker(props.trackerKey)}>
      {(row) => (
        <Button
          testID={`tracker-row-${props.trackerKey}`}
          role="link"
          variant="ghost"
          class="justify-start gap-2 self-stretch"
          onPress={() => props.router.navigate(trackerRoute(row().key))}
        >
          <Text class={`${nameColumn} truncate font-medium`}>{trackerName(row(), props.trackerDetails?.(props.trackerKey))}</Text>
          <Text class={`${boneColumn} truncate text-muted-foreground`}>{trackerBoneLabel(props.store.t, row().assignedBone)}</Text>
          <View class={statusColumn}>
            <TrackerStatusBadge tracker={row()} t={props.store.t} showTelemetry={false} />
          </View>
          <Text class={valueColumn}>{battery(row())}</Text>
          <Text class={valueColumn}>{row().rssiDbm == null ? missing : `${row().rssiDbm} dBm`}</Text>
          <Text class={valueColumn}>{row().tempC == null ? missing : `${row().tempC?.toFixed(1)} °C`}</Text>
        </Button>
      )}
    </If>
  );
}

/** An independently horizontal-scrolling table whose rows subscribe by tracker key. */
export function TrackerTable(props: TrackerTableProps) {
  return (
    <Scroll horizontal class="min-w-0" contentClass="min-w-full">
      <View class="min-w-[576px] flex-1">
        <View class="flex-row items-center gap-2 border-b border-border px-3 py-2">
          <Each of={columns} key={(column) => column.label}>
            {(column) => (
              <Text class={`${column().class} text-xs font-semibold text-muted-foreground`}>
                {column().label.startsWith("tracker-") ? props.store.t(column().label) : column().label}
              </Text>
            )}
          </Each>
        </View>
        <Each of={props.trackerKeys}>
          {(key) => <TrackerTableRow store={props.store} router={props.router} trackerKey={key()} trackerDetails={props.trackerDetails} />}
        </Each>
      </View>
    </Scroll>
  );
}
