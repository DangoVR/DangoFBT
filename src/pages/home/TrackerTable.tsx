import { cleanup, computed, LayoutAnimation, reduceMotion, Scroll, signal, Text, View, type JSX } from "nsh";
import { dongleRoute, trackerRoute, type AppRouter, type EngineStore, type TrackerKeyId, type TrackerSummary } from "../../store";
import { Button, Dialog, Icon, IconButton, Tooltip, type IconName, type IconTone } from "../../ui";
import { TimeSeriesChart, type ChartSeries } from "../charts";
import {
  batteryTone,
  formatPacketLossSummary,
  formatTrackerVector,
  isTrackerCharging,
  TrackerCard,
  TrackerIdentityCell,
  trackerBatteryPercent,
  trackerName,
  type TrackerCardProps,
  type TrackerDetailsLookup,
} from "./TrackerCard";
import { trackerGlowStyle } from "./trackerVelocity";

export type TrackerLayout = "cards" | "table";

export interface HomeTableColumns {
  readonly type: boolean;
  readonly battery: boolean;
  readonly ping: boolean;
  readonly tps: boolean;
  readonly rotation: boolean;
  readonly temperature: boolean;
  readonly linearAcceleration: boolean;
  readonly position: boolean;
  readonly stayAligned: boolean;
  readonly url: boolean;
}

export const DEFAULT_HOME_COLUMNS: HomeTableColumns = {
  type: false,
  battery: true,
  ping: true,
  tps: true,
  rotation: true,
  temperature: true,
  linearAcceleration: true,
  position: false,
  stayAligned: true,
  url: false,
};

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
  columns?: Partial<HomeTableColumns>;
  showBatteryVoltage?: boolean;
  showNumericSignal?: boolean;
  velocityFor?: (key: TrackerKeyId) => number;
}

type SortKey = "name" | "type" | "battery" | "ping" | "tps" | "temperature";
type SortState = { readonly key: SortKey; readonly dir: "asc" | "desc" } | null;

interface ColumnSpec {
  readonly id: "name" | keyof HomeTableColumns;
  readonly label: string;
  readonly lane: string;
  readonly sortKey?: SortKey;
  readonly widthPx: number;
}

const ALL_COLUMNS: readonly ColumnSpec[] = [
  { id: "name", label: "tracker-table-column-name", lane: "min-w-44 flex-1", sortKey: "name", widthPx: 184 },
  { id: "type", label: "tracker-table-column-type", lane: "w-28 shrink-0", sortKey: "type", widthPx: 112 },
  { id: "battery", label: "tracker-table-column-battery", lane: "w-24 shrink-0", sortKey: "battery", widthPx: 96 },
  { id: "ping", label: "tracker-table-column-ping", lane: "w-32 shrink-0", sortKey: "ping", widthPx: 128 },
  { id: "tps", label: "tracker-table-column-tps", lane: "w-14 shrink-0", sortKey: "tps", widthPx: 56 },
  { id: "rotation", label: "tracker-table-column-rotation", lane: "w-40 shrink-0", widthPx: 160 },
  { id: "temperature", label: "tracker-table-column-temperature", lane: "w-20 shrink-0", sortKey: "temperature", widthPx: 80 },
  { id: "linearAcceleration", label: "tracker-table-column-linear-acceleration", lane: "w-36 shrink-0", widthPx: 144 },
  { id: "position", label: "tracker-table-column-position", lane: "w-36 shrink-0", widthPx: 144 },
  { id: "stayAligned", label: "tracker-table-column-stay_aligned", lane: "w-24 shrink-0", widthPx: 96 },
  { id: "url", label: "tracker-table-column-url", lane: "w-40 shrink-0", widthPx: 160 },
] as const;

const COL_BY_ID = Object.fromEntries(ALL_COLUMNS.map((c) => [c.id, c])) as Record<ColumnSpec["id"], ColumnSpec>;

const tableInset = "gap-2 px-3";
const groupInset = "ml-3.5 border-l pl-2";
const groupInsetWidth = 23; // 14pt margin + 1pt guide + 8pt padding.
const missing = "—";

function resolveColumns(overrides?: Partial<HomeTableColumns>): HomeTableColumns {
  if (!overrides) return DEFAULT_HOME_COLUMNS;
  return {
    type: overrides.type ?? DEFAULT_HOME_COLUMNS.type,
    battery: overrides.battery ?? DEFAULT_HOME_COLUMNS.battery,
    ping: overrides.ping ?? DEFAULT_HOME_COLUMNS.ping,
    tps: overrides.tps ?? DEFAULT_HOME_COLUMNS.tps,
    rotation: overrides.rotation ?? DEFAULT_HOME_COLUMNS.rotation,
    temperature: overrides.temperature ?? DEFAULT_HOME_COLUMNS.temperature,
    linearAcceleration: overrides.linearAcceleration ?? DEFAULT_HOME_COLUMNS.linearAcceleration,
    position: overrides.position ?? DEFAULT_HOME_COLUMNS.position,
    stayAligned: overrides.stayAligned ?? DEFAULT_HOME_COLUMNS.stayAligned,
    url: overrides.url ?? DEFAULT_HOME_COLUMNS.url,
  };
}

function compareNullableNum(a: number | null | undefined, b: number | null | undefined): number {
  const aValid = a != null && Number.isFinite(a);
  const bValid = b != null && Number.isFinite(b);
  if (aValid && bValid) return a - b;
  if (aValid) return -1;
  if (bValid) return 1;
  return 0;
}

function sortKeys(
  keys: readonly TrackerKeyId[],
  sort: SortState,
  store: EngineStore,
  details?: TrackerDetailsLookup,
): readonly TrackerKeyId[] {
  if (!sort || keys.length < 2) return keys;
  const dir = sort.dir === "asc" ? 1 : -1;
  const rows = new Map<TrackerKeyId, TrackerSummary>();
  for (const key of keys) {
    const row = store.tracker(key);
    if (row) rows.set(key, row);
  }
  return [...keys].sort((ka, kb) => {
    const a = rows.get(ka);
    const b = rows.get(kb);
    if (!a || !b) return 0;
    let cmp = 0;
    switch (sort.key) {
      case "name":
        cmp = trackerName(a, details?.(ka)).localeCompare(trackerName(b, details?.(kb)));
        break;
      case "type":
        cmp = (details?.(ka)?.manufacturer ?? "").localeCompare(details?.(kb)?.manufacturer ?? "");
        break;
      case "battery":
        if (a.batteryPct != null || b.batteryPct != null) {
          cmp = compareNullableNum(a.batteryPct, b.batteryPct);
        } else {
          cmp = compareNullableNum(a.batteryVolts, b.batteryVolts);
        }
        break;
      case "ping":
        cmp = compareNullableNum(a.pingMs ?? (a.rssiDbm != null ? -a.rssiDbm : null), b.pingMs ?? (b.rssiDbm != null ? -b.rssiDbm : null));
        break;
      case "tps":
        cmp = a.tps - b.tps;
        break;
      case "temperature":
        cmp = compareNullableNum(a.tempC, b.tempC);
        break;
    }
    return cmp * dir;
  });
}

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

type TableRowProps = TrackerCardProps & {
  visibleColumns: HomeTableColumns;
};

function TrackerTableRow(props: TableRowProps) {
  const details = computed(() => props.trackerDetails?.(props.trackerKey));
  const rowSignal = () => props.store.tracker(props.trackerKey);
  const packetLoss = computed(() => {
    const row = rowSignal();
    return formatPacketLossSummary(row?.packetLossPct ?? details()?.packetLoss, row?.packetsLost, row?.packetsReceived);
  });
  const glow = computed(() => trackerGlowStyle(props.velocity?.() ?? 0));

  return (
    <If when={rowSignal()}>
      {(row) => (
        <Button
          testID={`tracker-row-${props.trackerKey}`}
          role="link" variant="secondary" size="sm"
          class={`min-h-12 justify-start self-stretch rounded-lg border border-transparent ${tableInset}`}
          style={glow()}
          onPress={() => props.router.navigate(trackerRoute(row().key))}
        >
          <View class={COL_BY_ID.name.lane}>
            <TrackerIdentityCell tracker={row()} details={details()} t={props.store.t} />
          </View>
          <If when={props.visibleColumns.type}>
            <Text class={`${COL_BY_ID.type.lane} truncate text-xs text-muted-foreground`}>
              {details()?.manufacturer ?? missing}
            </Text>
          </If>
          <If when={props.visibleColumns.battery}>
            <LinkMetric
              lane={COL_BY_ID.battery.lane}
              icon={isTrackerCharging(row()) ? "zap" : "battery"}
              tone={batteryTone(row())}
              primary={trackerBatteryPercent(row()) ?? (row().batteryVolts == null ? null : `${row().batteryVolts?.toFixed(2)}V`)}
              secondary={props.showBatteryVoltage !== false && trackerBatteryPercent(row()) != null && row().batteryVolts != null
                ? `${row().batteryVolts?.toFixed(2)}V`
                : null}
            />
          </If>
          <If when={props.visibleColumns.ping}>
            <LinkMetric
              lane={COL_BY_ID.ping.lane} icon="wifi"
              tone={row().rssiDbm != null || row().pingMs != null ? "success" : "muted-foreground"}
              primary={props.showNumericSignal !== false
                ? ([
                    row().rssiDbm == null ? null : `${row().rssiDbm} dBm`,
                    row().pingMs == null ? null : `${row().pingMs} ms`,
                  ].filter(Boolean).join(" · ") || null)
                : null}
              secondary={packetLoss()}
            />
          </If>
          <If when={props.visibleColumns.tps}>
            <Text class={`${COL_BY_ID.tps.lane} text-xs tabular-nums`}>{row().tps}</Text>
          </If>
          <If when={props.visibleColumns.rotation}>
            <Text class={`${COL_BY_ID.rotation.lane} text-xs tabular-nums`}>{formatTrackerVector(row().rotationDeg ?? details()?.rotationDeg, 2) ?? missing}</Text>
          </If>
          <If when={props.visibleColumns.temperature}>
            <Text class={`${COL_BY_ID.temperature.lane} text-xs tabular-nums`}>{row().tempC?.toFixed(2) ?? missing}</Text>
          </If>
          <If when={props.visibleColumns.linearAcceleration}>
            <Text class={`${COL_BY_ID.linearAcceleration.lane} text-xs tabular-nums`}>{formatTrackerVector(row().accelMps2 ?? details()?.accelerationMps2, 1) ?? missing}</Text>
          </If>
          <If when={props.visibleColumns.position}>
            <Text class={`${COL_BY_ID.position.lane} text-xs tabular-nums`}>{formatTrackerVector(row().positionM, 2) ?? missing}</Text>
          </If>
          <If when={props.visibleColumns.stayAligned}>
            <LinkMetric
              lane={COL_BY_ID.stayAligned.lane} icon="lock"
              tone={row().stayAlignedLocked ? "success" : row().stayAlignedYawDeg != null ? "warning" : "muted-foreground"}
              accessibleIconLabel={row().stayAlignedLocked ? props.store.t("tracker-stay_aligned-locked") : undefined}
              primary={row().stayAlignedYawDeg == null ? null : `${row().stayAlignedYawDeg?.toFixed(1)}°`}
            />
          </If>
          <If when={props.visibleColumns.url}>
            <Text class={`${COL_BY_ID.url.lane} truncate text-xs tabular-nums text-muted-foreground`}>
              {details()?.ipAddress ?? details()?.macAddress ?? missing}
            </Text>
          </If>
        </Button>
      )}
    </If>
  );
}

type GroupProps = Pick<TrackerTableProps, "store" | "router" | "trackerDetails" | "showBatteryVoltage" | "showNumericSignal" | "velocityFor"> & {
  group: TrackerGroup;
  table: boolean;
  visibleColumns: HomeTableColumns;
  sort: SortState;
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

function TrackerRows(
  props: Pick<GroupProps, "store" | "router" | "trackerDetails" | "table" | "visibleColumns" | "showBatteryVoltage" | "showNumericSignal" | "velocityFor"> & {
    keys: readonly TrackerKeyId[];
  },
) {
  return (
    <View class={props.table ? "gap-1.5" : "flex-row flex-wrap gap-2"}>
      <Each of={props.keys}>
        {(key) => {
          const velocity = props.velocityFor ? () => props.velocityFor!(key()) : undefined;
          return (
            <If when={props.table} else={(
              <View class="min-w-0 flex-1 basis-56">
                <TrackerCard
                  store={props.store} router={props.router} trackerKey={key()} trackerDetails={props.trackerDetails}
                  velocity={velocity} showBatteryVoltage={props.showBatteryVoltage} showNumericSignal={props.showNumericSignal}
                />
              </View>
            )}>
              <TrackerTableRow
                store={props.store} router={props.router} trackerKey={key()} trackerDetails={props.trackerDetails}
                visibleColumns={props.visibleColumns} velocity={velocity}
                showBatteryVoltage={props.showBatteryVoltage} showNumericSignal={props.showNumericSignal}
              />
            </If>
          );
        }}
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
    return {
      assigned: sortKeys(assigned, props.sort, props.store, props.trackerDetails),
      unassigned: sortKeys(unassigned, props.sort, props.store, props.trackerDetails),
    };
  });
  const collapseLabel = () => props.store.t(props.collapsed ? "tracker-connection-expand" : "tracker-connection-collapse");

  return (
    <View class="gap-1">
      <View
        class="flex-row items-center gap-2 bg-card"
        style={props.table ? { position: "sticky", left: 0, width: props.viewportWidth } : undefined}
      >
        <View class="size-7 shrink-0 items-center justify-center rounded-full bg-primary/25">
          <Icon name={props.group.icon} tone={props.group.connected === false ? "muted-foreground" : "primary"} />
        </View>
        <If when={props.group.dongleId} else={(
          <Text role="header" class="min-w-0 shrink truncate text-sm font-semibold text-foreground">{props.group.label}</Text>
        )}>
          {(id) => (
            <Button
              variant="ghost" size="sm" role="link" class="min-w-0 shrink px-1.5"
              accessibilityLabel={props.group.label}
              onPress={() => props.router.navigate(dongleRoute(id()))}
            >
              <Text role="header" class="truncate text-sm font-semibold text-foreground">{props.group.label}</Text>
            </Button>
          )}
        </If>
        <View class="min-w-3 flex-1 border-t border-dashed border-border" />
        <View class="shrink-0 flex-row items-center gap-0.5 rounded-full bg-secondary/70 px-1 py-0.5">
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
        <View class={`${groupInset} gap-1.5 border-dashed border-border py-1`}>
          <If when={sections().assigned.length > 0}>
            <TrackerRows
              store={props.store} router={props.router} trackerDetails={props.trackerDetails}
              table={props.table} visibleColumns={props.visibleColumns}
              showBatteryVoltage={props.showBatteryVoltage} showNumericSignal={props.showNumericSignal}
              velocityFor={props.velocityFor} keys={sections().assigned}
            />
          </If>
          <If when={sections().unassigned.length > 0}>
            <If when={sections().assigned.length > 0}>
              <View
                class="flex-row items-center gap-2 bg-card py-1"
                style={props.table ? { position: "sticky", left: 0, width: props.viewportWidth == null ? undefined : Math.max(0, props.viewportWidth - groupInsetWidth) } : undefined}
              >
                <View class="h-px flex-1 bg-border" />
                <Text class="text-xs text-muted-foreground">{props.store.t("toolbar-unassigned_trackers", { count: sections().unassigned.length })}</Text>
                <View class="h-px flex-1 bg-border" />
              </View>
            </If>
            <TrackerRows
              store={props.store} router={props.router} trackerDetails={props.trackerDetails}
              table={props.table} visibleColumns={props.visibleColumns}
              showBatteryVoltage={props.showBatteryVoltage} showNumericSignal={props.showNumericSignal}
              velocityFor={props.velocityFor} keys={sections().unassigned}
            />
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
  const sort = signal<SortState>(null);
  const visibleColumns = computed(() => resolveColumns(props.columns));
  const activeColumns = computed(() => {
    const cols = visibleColumns();
    return ALL_COLUMNS.filter((col) => col.id === "name" || cols[col.id]);
  });
  const minWidth = computed(() =>
    Math.max(540, activeColumns().reduce((total, col) => total + col.widthPx + 8, 60)),
  );

  function toggle(id: string) {
    if (!reduceMotion()) LayoutAnimation.configureNext(LayoutAnimation.create(120, "easeOut", "opacity"));
    collapsed.update((previous) => {
      const next = new Set(previous);
      if (!next.delete(id)) next.add(id);
      return next;
    });
  }

  function cycleSort(key: SortKey) {
    sort.update((current) => {
      if (!current || current.key !== key) return { key, dir: "asc" };
      if (current.dir === "asc") return { key, dir: "desc" };
      return null;
    });
  }

  function Groups(): JSX.Element {
    return (
      <Each of={props.groups} key={(group) => group.id}>
        {(group) => (
          <TrackerGroupSection
            group={group()} store={props.store} router={props.router} trackerDetails={props.trackerDetails}
            table={props.layout === "table"} visibleColumns={visibleColumns()} sort={sort()}
            showBatteryVoltage={props.showBatteryVoltage} showNumericSignal={props.showNumericSignal}
            velocityFor={props.velocityFor} viewportWidth={width()}
            collapsed={collapsed().has(group().id)} onToggle={() => toggle(group().id)}
          />
        )}
      </Each>
    );
  }

  return (
    <If when={props.layout === "table"} else={<View class="gap-2"><Groups /></View>}>
      <Scroll horizontal class="min-w-0" contentClass="min-w-full" onLayout={({ bounds }) => width.set(bounds.size.width)}>
        <View class="flex-1 gap-2" style={{ minWidth: minWidth() }}>
          <View class={`${groupInset} border-transparent flex-row items-center py-1 ${tableInset}`}>
            <Each of={activeColumns()} key={(column) => column.id}>
              {(column) => (
                <If when={column().sortKey} else={(
                  <Text class={`${column().lane} text-xs font-medium text-muted-foreground`}>{props.store.t(column().label)}</Text>
                )}>
                  {(sortKey) => (
                    <Button
                      variant="ghost" size="sm"
                      class={`${column().lane} h-7 justify-start px-1 text-xs font-medium text-muted-foreground`}
                      accessibilityLabel={props.store.t(column().label)}
                      onPress={() => cycleSort(sortKey())}
                    >
                      <Text class="truncate text-xs font-medium text-muted-foreground">{props.store.t(column().label)}</Text>
                      <If when={sort()?.key === sortKey()}>
                        <Icon name={sort()?.dir === "asc" ? "chevron-up" : "chevron-down"} size={12} tone="primary" />
                      </If>
                    </Button>
                  )}
                </If>
              )}
            </Each>
          </View>
          <Groups />
        </View>
      </Scroll>
    </If>
  );
}
