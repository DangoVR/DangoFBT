import { cleanup, computed, LayoutAnimation, reduceMotion, Scroll, signal, Text, View, type JSX } from "nsh";
import { dongleRoute, trackerRoute, type AppRouter, type EngineStore, type TrackerKeyId } from "../../store";
import { Button, Dialog, Icon, IconButton, Tooltip, type IconName, type IconTone } from "../../ui";
import { TimeSeriesChart, type ChartSeries } from "../charts";
import { formatPacketLoss, formatTrackerVector, TrackerCard, TrackerIdentityCell, trackerBatteryPercent, trackerName, type TrackerCardProps, type TrackerDetailsLookup } from "./TrackerCard";

export type TrackerLayout = "cards" | "table";

export interface TrackerGroup {
  readonly id: string;
  readonly label: string;
  readonly icon: IconName;
  readonly trackerKeys: readonly TrackerKeyId[];
  readonly dongleId?: string;
  readonly connected?: boolean;
}

export interface TrackerTableProps {
  store: EngineStore;
  router: AppRouter;
  groups: readonly TrackerGroup[];
  layout: TrackerLayout;
  trackerDetails?: TrackerDetailsLookup;
}

const columns = {
  name: { label: "tracker-table-column-name", lane: "min-w-36 flex-1" },
  battery: { label: "tracker-table-column-battery", lane: "w-24 shrink-0" },
  signal: { label: "tracker-table-column-signal", lane: "w-28 shrink-0" },
  tps: { label: "tracker-table-column-tps", lane: "w-12 shrink-0" },
  rotation: { label: "tracker-table-column-rotation", lane: "w-36 shrink-0" },
  temperature: { label: "tracker-table-column-temperature", lane: "w-16 shrink-0" },
  acceleration: { label: "tracker-table-column-linear-acceleration", lane: "w-36 shrink-0" },
  stayAligned: { label: "tracker-table-column-stay_aligned", lane: "w-24 shrink-0" },
} as const;
const tableColumns = Object.values(columns);
const tableInset = "gap-2 px-3";
const groupInset = "ml-3.5 border-l pl-2";
const groupInsetWidth = 23; // 14pt margin + 1pt guide + 8pt padding.
const missing = "—";

function LinkMetric(props: { lane: string; icon: IconName; tone?: IconTone; accessibleIconLabel?: string; primary?: string | null; secondary?: string | null }) {
  return (
    <View class={`${props.lane} flex-row items-center gap-1.5`}>
      <Icon name={props.icon} size={14} tone={props.tone ?? "muted-foreground"} accessibilityLabel={props.accessibleIconLabel} />
      <View class="min-w-0">
        <Text class="text-xs tabular-nums text-foreground">{props.primary ?? props.secondary ?? missing}</Text>
        <If when={props.primary != null && props.secondary != null}>
          <Text class="text-xs tabular-nums text-muted-foreground">{props.secondary}</Text>
        </If>
      </View>
    </View>
  );
}

function TrackerTableRow(props: TrackerCardProps) {
  const details = computed(() => props.trackerDetails?.(props.trackerKey));
  const packetLoss = computed(() => formatPacketLoss(props.store.tracker(props.trackerKey)?.packetLossPct ?? details()?.packetLoss));
  return (
    <If when={props.store.tracker(props.trackerKey)}>
      {(row) => (
        <Button
          testID={`tracker-row-${props.trackerKey}`}
          role="link" variant="secondary" size="sm"
          class={`min-h-12 justify-start self-stretch rounded-lg ${tableInset}`}
          onPress={() => props.router.navigate(trackerRoute(row().key))}
        >
          <View class={columns.name.lane}>
            <TrackerIdentityCell tracker={row()} details={details()} t={props.store.t} />
          </View>
          <LinkMetric
            lane={columns.battery.lane} icon="battery" primary={trackerBatteryPercent(row())}
            secondary={row().batteryVolts == null ? null : `${row().batteryVolts?.toFixed(2)}V`}
          />
          <LinkMetric
            lane={columns.signal.lane} icon="wifi"
            primary={row().rssiDbm == null ? null : `${row().rssiDbm} dBm`}
            secondary={[
              packetLoss(),
              row().pingMs == null ? null : `${row().pingMs} ms`,
            ].filter(Boolean).join(" · ") || null}
          />
          <Text class={`${columns.tps.lane} text-xs tabular-nums`}>{row().tps}</Text>
          <Text class={`${columns.rotation.lane} text-xs tabular-nums`}>{formatTrackerVector(row().rotationDeg ?? details()?.rotationDeg, 1) ?? missing}</Text>
          <Text class={`${columns.temperature.lane} text-xs tabular-nums`}>{row().tempC?.toFixed(1) ?? missing}</Text>
          <Text class={`${columns.acceleration.lane} text-xs tabular-nums`}>{formatTrackerVector(row().accelMps2 ?? details()?.accelerationMps2, 2) ?? missing}</Text>
          <LinkMetric
            lane={columns.stayAligned.lane} icon="lock"
            tone={row().stayAlignedLocked ? "success" : "muted-foreground"}
            accessibleIconLabel={row().stayAlignedLocked ? props.store.t("tracker-stay_aligned-locked") : undefined}
            primary={row().stayAlignedYawDeg == null ? null : `${row().stayAlignedYawDeg?.toFixed(1)}°`}
          />
        </Button>
      )}
    </If>
  );
}

type GroupProps = Pick<TrackerTableProps, "store" | "router" | "trackerDetails"> & {
  group: TrackerGroup;
  table: boolean;
  viewportWidth?: number;
  collapsed: boolean;
  onToggle: () => void;
};

const plotColors = ["assign-left", "success", "destructive", "warning"] as const;
type RadioSeries = Omit<ChartSeries, "label"> & { trackerName: string; labelKey: string };

function GroupRadioChart(props: Pick<GroupProps, "store" | "group" | "trackerDetails">) {
  const history = signal<{ endMs: number; series: RadioSeries[] }>({ endMs: 0, series: [] });
  const localized = computed(() => history().series.map(({ trackerName, labelKey, ...series }) => ({
    ...series, label: props.store.t(labelKey, { tracker: trackerName }),
  })));

  function sample() {
    const endMs = performance.now();
    const previous = new Map(history().series.map((series) => [series.id, series.samples]));
    const series: RadioSeries[] = [];
    props.group.trackerKeys.forEach((key, index) => {
      const tracker = props.store.tracker(key);
      if (!tracker) return;
      const active = tracker.status.kind === "Active" && tracker.status.status === "Ok";
      const details = props.trackerDetails?.(key);
      const name = trackerName(tracker, details);
      const color = plotColors[index % plotColors.length]!;
      const rssiId = `${key}:rssi`;
      const lossId = `${key}:loss`;
      const rssi = active ? tracker.rssiDbm : null;
      if (rssi != null || previous.has(rssiId)) {
        const samples = [...(previous.get(rssiId) ?? []).slice(-60), [endMs, rssi ?? null] as const];
        series.push({ id: rssiId, trackerName: name, labelKey: "tracker-connection-rssi_series", color, unit: "dBm", samples, decimals: 0 });
      }
      const loss = active ? tracker.packetLossPct ?? details?.packetLoss : null;
      if (loss != null || previous.has(lossId)) {
        const samples = [...(previous.get(lossId) ?? []).slice(-60), [endMs, loss == null ? null : loss * 100] as const];
        series.push({ id: lossId, trackerName: name, labelKey: "tracker-connection-loss_series", color, unit: "%",
          samples, decimals: 1, scale: "right", dash: [6, 3] });
      }
    });
    history.set({ endMs, series });
  }

  sample();
  const interval = setInterval(sample, 1000);
  cleanup(() => clearInterval(interval));

  return (
    <TimeSeriesChart
      title={props.store.t("tracker-connection-metrics")}
      endMs={history().endMs} series={localized()}
      bounds={[-120, 0]} rightBounds={[0, 100]}
      emptyLabel={props.store.t("tracker-connection-metrics_empty")}
    />
  );
}

function TrackerRows(props: Pick<GroupProps, "store" | "router" | "trackerDetails" | "table"> & { keys: readonly TrackerKeyId[] }) {
  return (
    <View class={props.table ? "gap-1" : "flex-row flex-wrap gap-2"}>
      <Each of={props.keys}>
        {(key) => (
          <If when={props.table} else={(
            <View class="min-w-0 flex-1 basis-56">
              <TrackerCard store={props.store} router={props.router} trackerKey={key()} trackerDetails={props.trackerDetails} />
            </View>
          )}>
            <TrackerTableRow store={props.store} router={props.router} trackerKey={key()} trackerDetails={props.trackerDetails} />
          </If>
        )}
      </Each>
    </View>
  );
}

function TrackerGroupSection(props: GroupProps) {
  const chartOpen = signal(false);
  const sections = computed(() => {
    const assigned: TrackerKeyId[] = [];
    const unassigned: TrackerKeyId[] = [];
    for (const key of props.group.trackerKeys) {
      const tracker = props.store.tracker(key);
      if (tracker) (tracker.assignedBone == null ? unassigned : assigned).push(key);
    }
    return { assigned, unassigned };
  });
  const collapseLabel = () => props.store.t(props.collapsed ? "tracker-connection-expand" : "tracker-connection-collapse");

  return (
    <View class="gap-1">
      <View
        class="flex-row items-center gap-2 bg-card"
        style={props.table ? { position: "sticky", left: 0, width: props.viewportWidth } : undefined}
      >
        <View class="size-7 shrink-0 items-center justify-center rounded-full bg-secondary">
          <Icon name={props.group.icon} tone={props.group.connected === false ? "muted-foreground" : "primary"} />
        </View>
        <Text role="header" class="min-w-0 shrink truncate text-sm font-semibold text-foreground">{props.group.label}</Text>
        <View class="min-w-3 flex-1 border-t border-dashed border-border" />
        <View class="shrink-0 flex-row items-center gap-0.5">
          <If when={props.group.icon === "usb" || props.group.icon === "wifi"}>
            <IconButton
              size="sm" icon="activity" accessibilityLabel={props.store.t("tracker-connection-metrics")}
              tooltip={<Tooltip label={props.store.t("tracker-connection-metrics")} />}
              onPress={() => chartOpen.set(true)}
            />
          </If>
          <If when={props.group.dongleId}>
            {(id) => (
              <IconButton
                size="sm" icon="wrench" role="link" accessibilityLabel={props.store.t("tracker-connection-dongle_settings")}
                tooltip={<Tooltip label={props.store.t("tracker-connection-dongle_settings")} />}
                onPress={() => props.router.navigate(dongleRoute(id()))}
              />
            )}
          </If>
          <IconButton
            size="sm" icon={props.collapsed ? "chevron-down" : "chevron-up"} accessibilityLabel={collapseLabel()}
            tooltip={<Tooltip label={collapseLabel()} />}
            onPress={() => props.onToggle()}
          />
        </View>
      </View>
      <If when={!props.collapsed && props.group.trackerKeys.length > 0}>
        <View class={`${groupInset} gap-1 border-dashed border-border pb-1`}>
          <If when={sections().assigned.length > 0}>
            <TrackerRows store={props.store} router={props.router} trackerDetails={props.trackerDetails} table={props.table} keys={sections().assigned} />
          </If>
          <If when={sections().unassigned.length > 0}>
            <View
              class="flex-row items-center gap-2 bg-card py-1"
              style={props.table ? { position: "sticky", left: 0, width: props.viewportWidth == null ? undefined : Math.max(0, props.viewportWidth - groupInsetWidth) } : undefined}
            >
              <View class="h-px flex-1 bg-border" />
              <Text class="text-xs text-muted-foreground">{props.store.t("toolbar-unassigned_trackers", { count: sections().unassigned.length })}</Text>
              <View class="h-px flex-1 bg-border" />
            </View>
            <TrackerRows store={props.store} router={props.router} trackerDetails={props.trackerDetails} table={props.table} keys={sections().unassigned} />
          </If>
        </View>
      </If>
      <Dialog
        class="max-w-xl"
        open={chartOpen()} onOpenChange={({ open }) => chartOpen.set(open)}
        accessibilityLabel={`${props.group.label}: ${props.store.t("tracker-connection-metrics")}`}
      >
        <View class="flex-row items-center gap-2">
          <Text role="header" class="min-w-0 flex-1 font-semibold text-foreground">{props.group.label}</Text>
          <IconButton size="sm" icon="close" accessibilityLabel={props.store.t("home-settings-close")} onPress={() => chartOpen.set(false)} />
        </View>
        <If when={chartOpen()}>
          <GroupRadioChart store={props.store} group={props.group} trackerDetails={props.trackerDetails} />
        </If>
      </Dialog>
    </View>
  );
}

/** Tracker groups share their disclosure state across the table and card layouts. */
export function TrackerTable(props: TrackerTableProps) {
  const collapsed = signal<ReadonlySet<string>>(new Set());
  const width = signal<number | undefined>(undefined);
  function toggle(id: string) {
    if (!reduceMotion()) LayoutAnimation.configureNext(LayoutAnimation.create(120, "easeOut", "opacity"));
    collapsed.update((previous) => {
      const next = new Set(previous);
      if (!next.delete(id)) next.add(id);
      return next;
    });
  }

  function Groups(): JSX.Element {
    return (
      <Each of={props.groups} key={(group) => group.id}>
        {(group) => (
          <TrackerGroupSection
            group={group()} store={props.store} router={props.router} trackerDetails={props.trackerDetails}
            table={props.layout === "table"} viewportWidth={width()}
            collapsed={collapsed().has(group().id)} onToggle={() => toggle(group().id)}
          />
        )}
      </Each>
    );
  }

  return (
    <If when={props.layout === "table"} else={<View class="gap-2"><Groups /></View>}>
      <Scroll horizontal class="min-w-0" contentClass="min-w-full" onLayout={({ bounds }) => width.set(bounds.size.width)}>
        <View class="min-w-[960px] flex-1 gap-2">
          <View class={`${groupInset} border-transparent flex-row items-center py-1 ${tableInset}`}>
            <Each of={tableColumns} key={(column) => column.label}>
              {(column) => <Text class={`${column().lane} text-xs font-medium text-muted-foreground`}>{props.store.t(column().label)}</Text>}
            </Each>
          </View>
          <Groups />
        </View>
      </Scroll>
    </If>
  );
}
