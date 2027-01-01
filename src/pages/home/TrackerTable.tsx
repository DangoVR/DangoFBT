import { RemoteHidLink } from "../../components/RemoteHidLink";
import { remoteReceiver } from "../../store/hidForward";
import { cleanup, computed, effect, ErrorBoundary, LayoutAnimation, linkedSignal, PanResponder, reduceMotion, Scroll, signal, Text, View, type JSX, type ViewRef, type ViewStyle } from "nsh";
import { dongleRoute, persistentTrackerId, trackerRoute, type AppRouter, type Bone, type DeviceActionResult, type EngineStore, type ReceiverManagementSnapshot, type TrackerKeyId, type TrackerSummary, type Translate } from "../../store";
import type { ChartSample, DongleTelemetry, DongleTrackerSeries, GapEvent, GapLane } from "../../store/telemetry";
import { Button, Dialog, Icon, IconButton, isIconName, Tooltip, type IconName, type IconTone } from "../../ui";
import {
  receiverQuickPluginActions,
  summarizeReceiverCapabilities,
  type PluginDongleContext,
  type PluginReceiverCapabilitiesSummary,
  type PluginReceiverQuickAction,
} from "../../lib/plugins";
import { trackerGlowMotion } from "../../ui/styles";
import {
  collectReceiverWirelessTargets,
  confirmReceiverPowerAction,
  findManagedReceiver,
  formatDeviceActionError,
  sameWirelessTarget,
  type ReceiverPowerAction,
  type WirelessTarget,
} from "../../lib/receiverCommands";
import { DongleDiagnosticScopes, type ChartWindow } from "../charts";
import {
  batteryIcon,
  batteryTone,
  formatBatteryRuntime,
  formatPacketLossSummary,
  formatHeadingDegrees,
  formatTrackerVector,
  isTrackerCharging,
  signalIcon,
  signalTone,
  TrackerCard,
  TrackerIdentityCell,
  trackerBatteryPercent,
  trackerBoneLabel,
  trackerName,
  warmupBadgeInfo,
  type TrackerCardProps,
  type TrackerDetailsLookup,
} from "./TrackerCard";
import { boneSortRank } from "../../lib/trackerDisplay";
import { trackerGlowStyle } from "../../lib/trackerVelocity";

export { boneSortRank };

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
  readonly continuousCalibration: boolean;
  readonly url: boolean;
  readonly pairingId: boolean;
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
  continuousCalibration: true,
  url: false,
  pairingId: false,
};

export interface TrackerGroup {
  readonly id: string;
  readonly label: string;
  readonly icon: IconName;
  readonly trackerKeys: readonly TrackerKeyId[];
  readonly dongleId?: string;
  readonly connected?: boolean;
}

export type HomeTableDataColumnId = keyof HomeTableColumns;
export type HomeTableColumnId = "name" | HomeTableDataColumnId;
export type HomeTableColumnWidths = Partial<Record<HomeTableColumnId, number>>;

export const DEFAULT_HOME_COLUMN_ORDER: readonly HomeTableDataColumnId[] = [
  "type",
  "battery",
  "ping",
  "tps",
  "rotation",
  "temperature",
  "linearAcceleration",
  "position",
  "continuousCalibration",
  "url",
  "pairingId",
];

export interface TrackerTableProps {
  store: EngineStore;
  router: AppRouter;
  groups: readonly TrackerGroup[];
  layout: TrackerLayout;
  trackerDetails?: TrackerDetailsLookup;
  columns?: Partial<HomeTableColumns>;
  columnWidths?: HomeTableColumnWidths;
  onColumnWidthsChange?: (widths: HomeTableColumnWidths) => void;
  columnOrder?: readonly HomeTableDataColumnId[];
  onColumnOrderChange?: (order: readonly HomeTableDataColumnId[]) => void;
  sort?: SortState;
  onSortChange?: (sort: SortState) => void;
  showBatteryVoltage?: boolean;
  showNumericSignal?: boolean;
  showMountingAngle?: boolean;
  showTrackerStatusDetails?: boolean;
  highContrast?: boolean;
  preciseRotation?: boolean;
  rawSlimeRotation?: boolean;
  velocityFor?: (key: TrackerKeyId) => number;
  warningFor?: (key: TrackerKeyId) => import("../../store").TrackerChecklistWarning | undefined;
  active?: () => boolean;
}

export type SortKey = "bodyPart" | "name" | "type" | "pairingId" | "battery" | "ping" | "tps" | "temperature";
export type SortState = { readonly key: SortKey; readonly dir: "asc" | "desc" } | null;

const VALID_SORT_KEYS: ReadonlySet<string> = new Set([
  "bodyPart",
  "name",
  "type",
  "pairingId",
  "battery",
  "ping",
  "tps",
  "temperature",
]);

export function parseHomeTableSort(raw: string | null | undefined): SortState {
  if (!raw) return null;
  const parts = raw.split(":");
  if (parts.length !== 2) return null;
  const [key, dir] = parts;
  if (!VALID_SORT_KEYS.has(key!) || (dir !== "asc" && dir !== "desc")) return null;
  return { key: key as SortKey, dir };
}

export function serializeHomeTableSort(sort: SortState): string {
  return sort ? `${sort.key}:${sort.dir}` : "";
}



interface ColumnSpec {
  readonly id: HomeTableColumnId;
  readonly label: string;
  readonly sortKey?: SortKey;
  readonly widthPx: number;
  readonly minWidthPx: number;
  readonly maxWidthPx: number;
}

const ALL_COLUMNS: readonly ColumnSpec[] = [
  { id: "name", label: "tracker-table-column-name", sortKey: "name", widthPx: 184, minWidthPx: 120, maxWidthPx: 480 },
  { id: "type", label: "tracker-table-column-type", sortKey: "type", widthPx: 112, minWidthPx: 64, maxWidthPx: 360 },
  { id: "battery", label: "tracker-table-column-battery", sortKey: "battery", widthPx: 128, minWidthPx: 80, maxWidthPx: 320 },
  { id: "ping", label: "tracker-table-column-ping", sortKey: "ping", widthPx: 128, minWidthPx: 80, maxWidthPx: 320 },
  { id: "tps", label: "tracker-table-column-tps", sortKey: "tps", widthPx: 56, minWidthPx: 44, maxWidthPx: 160 },
  { id: "rotation", label: "tracker-table-column-rotation", widthPx: 176, minWidthPx: 96, maxWidthPx: 420 },
  { id: "temperature", label: "tracker-table-column-temperature", sortKey: "temperature", widthPx: 80, minWidthPx: 56, maxWidthPx: 200 },
  { id: "linearAcceleration", label: "tracker-table-column-linear-acceleration", widthPx: 160, minWidthPx: 96, maxWidthPx: 420 },
  { id: "position", label: "tracker-table-column-position", widthPx: 160, minWidthPx: 96, maxWidthPx: 420 },
  { id: "continuousCalibration", label: "tracker-table-column-continuous_calibration", widthPx: 96, minWidthPx: 64, maxWidthPx: 240 },
  { id: "url", label: "tracker-table-column-url", widthPx: 160, minWidthPx: 88, maxWidthPx: 420 },
  { id: "pairingId", label: "tracker-table-column-pairing_id", sortKey: "pairingId", widthPx: 72, minWidthPx: 56, maxWidthPx: 160 },
] as const;

const COL_BY_ID = Object.fromEntries(ALL_COLUMNS.map((c) => [c.id, c])) as Record<HomeTableColumnId, ColumnSpec>;

export function clampColumnWidth(id: HomeTableColumnId, width: number): number {
  const spec = COL_BY_ID[id];
  return Math.min(spec.maxWidthPx, Math.max(spec.minWidthPx, Math.round(width)));
}

export function parseHomeTableColumnWidths(raw: string | null | undefined): HomeTableColumnWidths {
  if (!raw) return {};
  try {
    const parsed = JSON.parse(raw);
    if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) return {};
    const result: Partial<Record<HomeTableColumnId, number>> = {};
    for (const [rawKey, value] of Object.entries(parsed as Record<string, unknown>)) {
      const key = rawKey === "stayAligned" ? "continuousCalibration" : rawKey;
      if (!Object.hasOwn(COL_BY_ID, key) || typeof value !== "number" || !Number.isFinite(value)) continue;
      if (rawKey === "stayAligned" && Object.hasOwn(parsed, "continuousCalibration")) continue;
      const id = key as HomeTableColumnId;
      const clamped = clampColumnWidth(id, value);
      if (clamped !== COL_BY_ID[id].widthPx) result[id] = clamped;
    }
    return result;
  } catch {
    return {};
  }
}

export function serializeHomeTableColumnWidths(widths: HomeTableColumnWidths): string {
  const clean: Partial<Record<HomeTableColumnId, number>> = {};
  for (const col of ALL_COLUMNS) {
    const value = widths[col.id];
    if (value == null || !Number.isFinite(value)) continue;
    const clamped = clampColumnWidth(col.id, value);
    if (clamped !== col.widthPx) clean[col.id] = clamped;
  }
  return Object.keys(clean).length === 0 ? "" : JSON.stringify(clean);
}

const DATA_COL_SET = new Set<string>(DEFAULT_HOME_COLUMN_ORDER);

export function normalizeHomeTableColumnOrder(
  order: readonly string[] | null | undefined,
): readonly HomeTableDataColumnId[] {
  const seen = new Set<HomeTableDataColumnId>();
  const out: HomeTableDataColumnId[] = [];
  if (order) {
    for (const rawId of order) {
      const id = rawId === "stayAligned" ? "continuousCalibration" : rawId;
      if (DATA_COL_SET.has(id) && !seen.has(id as HomeTableDataColumnId)) {
        const typed = id as HomeTableDataColumnId;
        seen.add(typed);
        out.push(typed);
      }
    }
  }
  for (const id of DEFAULT_HOME_COLUMN_ORDER) {
    if (!seen.has(id)) out.push(id);
  }
  return out;
}

export function parseHomeTableColumnOrder(raw: string | null | undefined): readonly HomeTableDataColumnId[] {
  if (!raw) return DEFAULT_HOME_COLUMN_ORDER;
  try {
    const parsed = JSON.parse(raw);
    if (!Array.isArray(parsed)) return DEFAULT_HOME_COLUMN_ORDER;
    return normalizeHomeTableColumnOrder(parsed.filter((item): item is string => typeof item === "string"));
  } catch {
    return DEFAULT_HOME_COLUMN_ORDER;
  }
}

export function serializeHomeTableColumnOrder(order: readonly HomeTableDataColumnId[]): string {
  const normalized = normalizeHomeTableColumnOrder(order);
  const isDefault = normalized.every((id, index) => id === DEFAULT_HOME_COLUMN_ORDER[index]);
  return isDefault ? "" : JSON.stringify(normalized);
}

export function reorderHomeTableColumns(
  order: readonly HomeTableDataColumnId[],
  fromId: HomeTableDataColumnId,
  toId: HomeTableDataColumnId,
): readonly HomeTableDataColumnId[] {
  const normalized = [...normalizeHomeTableColumnOrder(order)];
  const fromIdx = normalized.indexOf(fromId);
  const toIdx = normalized.indexOf(toId);
  if (fromIdx === -1 || toIdx === -1 || fromIdx === toIdx) return normalized;
  normalized.splice(fromIdx, 1);
  normalized.splice(toIdx, 0, fromId);
  return normalized;
}

function resolveColumnStyle(
  id: HomeTableColumnId,
  widths: HomeTableColumnWidths | undefined,
  compact?: boolean,
): ViewStyle {
  const custom = widths?.[id];
  const baseWidth = compact && id === "name"
    ? 148
    : compact && id === "battery"
      ? 116
      : COL_BY_ID[id].widthPx;
  if (id === "name" && custom == null) {
    return { minWidth: baseWidth, flexGrow: 1, flexShrink: 1 };
  }
  return { width: custom ?? baseWidth, flexShrink: 0 };
}

function resolveHeaderOuterStyle(
  id: HomeTableColumnId,
  widths: HomeTableColumnWidths | undefined,
  compact?: boolean,
): ViewStyle {
  const custom = widths?.[id];
  const baseWidth = compact && id === "name"
    ? 148
    : compact && id === "battery"
      ? 116
      : COL_BY_ID[id].widthPx;
  if (id === "name" && custom == null) {
    return { minWidth: baseWidth + 8, flexGrow: 1, flexShrink: 1 };
  }
  return { width: (custom ?? baseWidth) + 8, flexShrink: 0 };
}

const tableInset = "gap-2 px-2.5 sm:px-3";
const groupInset = "ms-3.5 border-s ps-2";
const compactGroupInset = "ms-2 border-s ps-2";
const groupInsetWidth = 23; // 14pt margin + 1pt guide + 8pt padding.
const compactGroupInsetWidth = 17; // 8pt margin + 1pt guide + 8pt padding.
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
    continuousCalibration: overrides.continuousCalibration ?? DEFAULT_HOME_COLUMNS.continuousCalibration,
    url: overrides.url ?? DEFAULT_HOME_COLUMNS.url,
    pairingId: overrides.pairingId ?? DEFAULT_HOME_COLUMNS.pairingId,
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
      case "bodyPart": {
        const ra = boneSortRank(a.assignedBone);
        const rb = boneSortRank(b.assignedBone);
        cmp = ra !== rb
          ? ra - rb
          : trackerName(a, details?.(ka), store.t).localeCompare(trackerName(b, details?.(kb), store.t));
        break;
      }
      case "name":
        cmp = trackerName(a, details?.(ka), store.t).localeCompare(trackerName(b, details?.(kb), store.t));
        break;
      case "type":
        cmp = (details?.(ka)?.manufacturer ?? "").localeCompare(details?.(kb)?.manufacturer ?? "");
        break;
      case "pairingId":
        cmp = compareNullableNum(details?.(ka)?.pairingId, details?.(kb)?.pairingId);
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

function LinkMetric(props: {
  style?: ViewStyle;
  icon: IconName;
  tone?: IconTone;
  accessibleIconLabel?: string;
  primary?: string | null;
  secondary?: string | null;
  highContrast?: boolean;
}) {
  return (
    <View style={props.style} class="flex-row items-center justify-center gap-2">
      <Icon name={props.icon} size={20} tone={props.tone ?? "muted-foreground"} accessibilityLabel={props.accessibleIconLabel} />
      <View class="min-w-0 shrink">
        <Text style={{ numberOfLines: 1 }} class="truncate text-(length:--type-xs) tabular-nums text-foreground">{props.primary ?? props.secondary ?? missing}</Text>
        <If when={props.primary != null && props.secondary != null}>
          <Text
            style={{ numberOfLines: 1 }}
            class={`truncate text-(length:--type-xs) tabular-nums ${props.highContrast ? "text-foreground" : "text-muted-foreground"}`}
          >
            {props.secondary}
          </Text>
        </If>
      </View>
    </View>
  );
}

type TableRowProps = TrackerCardProps & {
  orderedColumns: readonly HomeTableDataColumnId[];
  columnWidths?: HomeTableColumnWidths;
  compact?: boolean;
  highContrast?: boolean;
  preciseRotation?: boolean;
  rawSlimeRotation?: boolean;
};

function TrackerTableRow(props: TableRowProps) {
  const details = computed(() => props.trackerDetails?.(props.trackerKey));
  const rowSignal = () => props.store.tracker(props.trackerKey);
  const warning = () => props.warning?.();
  const colStyle = (id: HomeTableColumnId): ViewStyle => resolveColumnStyle(id, props.columnWidths, props.compact);
  const packetLoss = computed(() => {
    const row = rowSignal();
    return formatPacketLossSummary(row?.packetLossPct ?? details()?.packetLoss, row?.packetsLost, row?.packetsReceived);
  });
  const glow = computed(() => trackerGlowStyle(props.velocity?.() ?? 0));
  const warmup = computed(() => warmupBadgeInfo(rowSignal()?.warmupState, props.store.t));

  return (
    <If when={rowSignal()}>
      {(row) => {
        const hasBattery = () =>
          row().batteryPct != null || row().batteryVolts != null || formatBatteryRuntime(row().batteryRuntimeUs) !== null;
        const hasSignal = () =>
          row().rssiDbm != null || row().pingMs != null || packetLoss() !== null;
        const hasTemp = () => row().tempC != null && row().tempC !== 0;
        const continuousCalibrationDegrees = () => {
          if (row().continuousCalibrationYawDeg != null) return row().continuousCalibrationYawDeg!;
          if (row().continuousCalibrationLocked) return 0;
          if (row().status.kind === "Active") return 0;
          return null;
        };

        function renderDataCell(id: HomeTableDataColumnId): JSX.Element {
          switch (id) {
            case "type":
              return (
                <Text
                  style={{ ...colStyle("type"), numberOfLines: 1 }}
                  class={`truncate text-center text-(length:--type-xs) ${props.highContrast ? "text-foreground" : "text-muted-foreground"}`}
                >
                  {details()?.manufacturer ?? "--"}
                </Text>
              );
            case "battery":
              return (
                <If when={hasBattery()} else={<View style={colStyle("battery")} />}>
                  <LinkMetric
                    style={colStyle("battery")}
                    icon={batteryIcon(row())}
                    tone={batteryTone(row())}
                    highContrast={props.highContrast}
                    primary={(!isTrackerCharging(row()) && formatBatteryRuntime(row().batteryRuntimeUs))
                      || trackerBatteryPercent(row())
                      || (row().batteryVolts == null ? null : `${row().batteryVolts?.toFixed(2)}V`)}
                    secondary={(() => {
                      const parts: string[] = [];
                      const hasRuntime = !isTrackerCharging(row()) && formatBatteryRuntime(row().batteryRuntimeUs) !== null;
                      const pct = trackerBatteryPercent(row());
                      if (hasRuntime && pct) parts.push(pct);
                      if (props.showBatteryVoltage !== false && row().batteryVolts != null && (hasRuntime || pct != null)) {
                        parts.push(`${row().batteryVolts?.toFixed(2)}V`);
                      }
                      return parts.length > 0 ? parts.join(" · ") : null;
                    })()}
                  />
                </If>
              );
            case "ping":
              return (
                <If when={hasSignal()} else={<View style={colStyle("ping")} />}>
                  <LinkMetric
                    style={colStyle("ping")} icon={signalIcon(row())}
                    tone={signalTone(row())}
                    highContrast={props.highContrast}
                    primary={props.showNumericSignal !== false
                      ? ([
                          row().rssiDbm == null ? null : `${row().rssiDbm} dBm`,
                          row().pingMs == null ? null : `${row().pingMs} ms`,
                        ].filter(Boolean).join(" · ") || null)
                      : null}
                    secondary={packetLoss()}
                  />
                </If>
              );
            case "tps":
              return <Text style={{ ...colStyle("tps"), numberOfLines: 1 }} class="text-center text-(length:--type-xs) tabular-nums">{row().tps}</Text>;
            case "rotation":
              return (
                <Text style={{ ...colStyle("rotation"), numberOfLines: 1 }} class="truncate text-center text-(length:--type-xs) tabular-nums">
                  {formatTrackerVector(
                    props.rawSlimeRotation
                      ? (row().rawRotationDeg ?? row().rotationDeg ?? details()?.rotationDeg)
                      : (row().rotationDeg ?? details()?.rotationDeg),
                    props.preciseRotation ? 2 : 0,
                  ) ?? ""}
                </Text>
              );
            case "temperature":
              return (
                <If when={hasTemp() || warmup() !== null} else={<View style={colStyle("temperature")} />}>
                  <View style={colStyle("temperature")} class="flex-row items-center justify-center gap-1.5">
                    <If when={warmup()}>
                      {(info) => (
                        <View
                          testID={`tracker-warmup-${props.trackerKey}`}
                          accessibilityLabel={info().detail}
                          class={`size-2 shrink-0 rounded-full ${info().dot}`}
                        />
                      )}
                    </If>
                    <If when={hasTemp()} else={
                      <If when={warmup()}>
                        {(info) => (
                          <Text style={{ numberOfLines: 1 }} class="truncate text-center text-(length:--type-xs) text-muted-foreground">
                            {info().short}
                          </Text>
                        )}
                      </If>
                    }>
                      <Text style={{ numberOfLines: 1 }} class="text-center text-(length:--type-xs) tabular-nums">{row().tempC?.toFixed(1)}</Text>
                    </If>
                  </View>
                </If>
              );
            case "linearAcceleration":
              return (
                <Text style={{ ...colStyle("linearAcceleration"), numberOfLines: 1 }} class="truncate text-center text-(length:--type-xs) tabular-nums">
                  {formatTrackerVector(row().accelMps2 ?? details()?.accelerationMps2, 1) ?? ""}
                </Text>
              );
            case "position":
              return (
                <Text style={{ ...colStyle("position"), numberOfLines: 1 }} class="truncate text-center text-(length:--type-xs) tabular-nums">
                  {formatTrackerVector(row().positionM, 2) ?? ""}
                </Text>
              );
            case "continuousCalibration":
              return (
                <If when={continuousCalibrationDegrees() !== null} else={<View style={colStyle("continuousCalibration")} />}>
                  <View style={colStyle("continuousCalibration")} class="flex-row items-center justify-center gap-1.5">
                    <If when={props.store.continuousCalibrationBypassed?.() && row().continuousCalibrationYawDeg != null}>
                      <View
                        class="size-2 shrink-0 rounded-full bg-warning"
                        accessibilityLabel={props.store.t("tracker-continuous_calibration-bypassed")}
                      />
                    </If>
                    <If when={!props.store.continuousCalibrationBypassed?.() && row().continuousCalibrationLocked}>
                      <Icon
                        name="lock"
                        size={14}
                        tone="lock"
                        accessibilityLabel={props.store.t("tracker-continuous_calibration-locked")}
                      />
                    </If>
                    <Text
                      style={{ numberOfLines: 1 }}
                      class={`truncate text-(length:--type-xs) tabular-nums ${props.store.continuousCalibrationBypassed?.() && row().continuousCalibrationYawDeg != null ? "text-muted-foreground" : "text-foreground"}`}
                    >
                      {formatHeadingDegrees(continuousCalibrationDegrees() ?? 0, props.store.locale())}
                    </Text>
                  </View>
                </If>
              );
            case "url":
              return (
                <Text
                  style={{ ...colStyle("url"), numberOfLines: 1 }}
                  class={`truncate text-center text-(length:--type-xs) tabular-nums ${props.highContrast ? "text-foreground" : "text-muted-foreground"}`}
                >
                  {details()?.ipAddress ?? details()?.macAddress ?? ""}
                </Text>
              );
            case "pairingId":
              return (
                <Text
                  style={{ ...colStyle("pairingId"), numberOfLines: 1 }}
                  class={`truncate text-center text-(length:--type-xs) tabular-nums ${props.highContrast ? "text-foreground" : "text-muted-foreground"}`}
                >
                  {details()?.pairingId != null ? `#${details()!.pairingId}` : missing}
                </Text>
              );
          }
        }

        return (
          <Button
            testID={`tracker-row-${props.trackerKey}`}
            role="link" variant="card" size="sm"
            class={`min-h-12 justify-start self-stretch rounded-lg border ${
              warning() ? "border-warning/80" : "border-transparent"
            } ${tableInset} ${trackerGlowMotion}`}
            style={glow()}
            tooltip={warning()
              ? <Tooltip label={props.store.t(warning()!.labelKey)} />
              : warmup()
                ? <Tooltip label={warmup()!.detail} />
                : undefined}
            onPress={() => props.router.navigate(trackerRoute(row().key))}
          >
            <View style={colStyle("name")}>
              <TrackerIdentityCell
                tracker={row()} details={details()} warning={warning()} t={props.store.t} locale={props.store.locale()}
                showMountingAngle={props.showMountingAngle} showTrackerStatusDetails={props.showTrackerStatusDetails}
              />
            </View>
            <Each of={props.orderedColumns} key={(colId) => colId}>
              {(colId) => renderDataCell(colId())}
            </Each>
          </Button>
        );
      }}
    </If>
  );
}

type GroupProps = Pick<
  TrackerTableProps,
  | "store"
  | "router"
  | "trackerDetails"
  | "showBatteryVoltage"
  | "showNumericSignal"
  | "showMountingAngle"
  | "showTrackerStatusDetails"
  | "highContrast"
  | "preciseRotation"
  | "rawSlimeRotation"
  | "velocityFor"
  | "warningFor"
  | "active"
> & {
  group: TrackerGroup;
  table: boolean;
  compact: boolean;
  orderedColumns: readonly HomeTableDataColumnId[];
  showPairingId: boolean;
  columnWidths?: HomeTableColumnWidths;
  sort: SortState;
  viewportWidth?: number;
  collapsed: boolean;
  onToggle: () => void;
  firstUnassigned?: boolean;
  persistentSummaries?: () => ReadonlyMap<string, PersistentTrackerEntry>;
};

interface GroupLinkState {
  colorIndex: number;
  rssiWindow: { t: number; v: number }[];
  rssiAvg: ChartSample[];
  rssiMin: ChartSample[];
  rssiMax: ChartSample[];
  lossPct: ChartSample[];
  outageStart: number | null;
  lastLossChangeMs: number;
  lastLost: number;
  lastRecv: number;
  gapEvents: GapEvent[];
}

function appendTrimmed(arr: ChartSample[], sample: ChartSample, cutoffMs: number) {
  arr.push(sample);
  let drop = 0;
  while (drop < arr.length && arr[drop][0] < cutoffMs) drop++;
  if (drop > 0) arr.splice(0, drop);
}

function GroupRadioChart(props: Pick<GroupProps, "store" | "group" | "trackerDetails" | "active">) {
  const windowSec = signal<ChartWindow>(10);
  const frame = signal<DongleTelemetry | null>(null);
  const links = new Map<string, GroupLinkState>();
  let nextColor = 0;
  const maxSpanMs = 300_000;

  function sample() {
    if (props.active && !props.active()) return;
    const endMs = performance.now();
    const cutoff = endMs - maxSpanMs;
    const trackers: DongleTrackerSeries[] = [];
    const gapLanes: GapLane[] = [];
    for (const key of props.group.trackerKeys) {
      const tracker = props.store.tracker(key);
      if (!tracker) continue;
      let link = links.get(key);
      if (!link) {
        link = {
          colorIndex: nextColor++,
          rssiWindow: [],
          rssiAvg: [],
          rssiMin: [],
          rssiMax: [],
          lossPct: [],
          outageStart: null,
          lastLossChangeMs: endMs,
          lastLost: tracker.totalPacketsLost ?? tracker.packetsLost ?? 0,
          lastRecv: tracker.totalPacketsReceived ?? tracker.packetsReceived ?? 0,
          gapEvents: [],
        };
        links.set(key, link);
      }
      const details = props.trackerDetails?.(key);
      const label = details?.name
        || (tracker.assignedBone ? trackerBoneLabel(props.store.t, tracker.assignedBone) : trackerName(tracker, details, props.store.t));
      const active = tracker.status.kind === "Active" && tracker.status.status === "Ok";
      const curRssi = active ? (tracker.rssiDbm ?? null) : null;
      if (curRssi !== null) link.rssiWindow.push({ t: endMs, v: curRssi });
      while (link.rssiWindow.length && link.rssiWindow[0].t < endMs - 1000) link.rssiWindow.shift();
      let minRssi: number | null = null;
      let maxRssi: number | null = null;
      for (const pt of link.rssiWindow) {
        minRssi = minRssi === null ? pt.v : Math.min(minRssi, pt.v);
        maxRssi = maxRssi === null ? pt.v : Math.max(maxRssi, pt.v);
      }
      const lossRatio = active ? (tracker.packetLossPct ?? details?.packetLoss ?? null) : null;
      const curLoss = lossRatio === null ? null : lossRatio * 100;
      appendTrimmed(link.rssiAvg, [endMs, curRssi], cutoff);
      appendTrimmed(link.rssiMin, [endMs, curRssi === null ? null : minRssi], cutoff);
      appendTrimmed(link.rssiMax, [endMs, curRssi === null ? null : maxRssi], cutoff);
      appendTrimmed(link.lossPct, [endMs, curLoss], cutoff);

      const curLost = tracker.totalPacketsLost ?? tracker.packetsLost ?? link.lastLost;
      const curRecv = tracker.totalPacketsReceived ?? tracker.packetsReceived ?? link.lastRecv;
      const dLost = curLost >= link.lastLost ? curLost - link.lastLost : curLost;
      const dRecv = curRecv >= link.lastRecv ? curRecv - link.lastRecv : curRecv;
      link.lastLost = curLost;
      link.lastRecv = curRecv;
      const dTotal = dLost + dRecv;
      if (dTotal > 0 || dLost > 0) {
        if (dLost >= 3 && dTotal > 0 && dLost / dTotal >= 0.25) {
          link.gapEvents.push({
            endMs,
            durationMs: Math.max(100, Math.min(maxSpanMs, endMs - link.lastLossChangeMs)),
            packetsLost: dLost,
          });
        }
        link.lastLossChangeMs = endMs;
      }
      const down = tracker.status.kind === "Disconnected" || (tracker.status.kind === "Active" && tracker.status.status === "TimedOut");
      if (down) link.outageStart ??= endMs;
      else if (link.outageStart !== null) {
        link.gapEvents.push({ endMs, durationMs: endMs - link.outageStart, packetsLost: 0 });
        link.outageStart = null;
      }
      while (link.gapEvents.length && link.gapEvents[0].endMs < cutoff) link.gapEvents.shift();
      const events = link.outageStart !== null
        ? [...link.gapEvents, { endMs, durationMs: endMs - link.outageStart, packetsLost: 0 }]
        : link.gapEvents.slice();

      trackers.push({
        id: key,
        label,
        colorIndex: link.colorIndex,
        rssiAvg: link.rssiAvg.slice(),
        rssiMin: link.rssiMin.slice(),
        rssiMax: link.rssiMax.slice(),
        lossPct: link.lossPct.slice(),
        latestRssi: curRssi,
        latestLoss: curLoss,
      });
      gapLanes.push({ id: key, label, colorIndex: link.colorIndex, events });
    }
    frame.set({ endMs, gapLanes, trackers });
  }

  sample();
  const interval = setInterval(sample, 100);
  cleanup(() => clearInterval(interval));

  return (
    <DongleDiagnosticScopes
      frame={frame()}
      windowSec={windowSec()}
      onWindowChange={windowSec.set}
      available
      t={props.store.t}
    />
  );
}

function TrackerRows(
  props: Pick<
    GroupProps,
    | "store"
    | "router"
    | "trackerDetails"
    | "table"
    | "compact"
    | "orderedColumns"
    | "showPairingId"
    | "columnWidths"
    | "showBatteryVoltage"
    | "showNumericSignal"
    | "showMountingAngle"
    | "showTrackerStatusDetails"
    | "highContrast"
    | "preciseRotation"
    | "rawSlimeRotation"
    | "velocityFor"
    | "warningFor"
  > & {
    keys: readonly TrackerKeyId[];
  },
) {
  return (
    <View class={props.table ? "gap-1.5" : "flex-row flex-wrap gap-2"}>
      <Each of={props.keys}>
        {(key) => {
          const velocity = props.velocityFor ? () => props.velocityFor!(key()) : undefined;
          const warning = props.warningFor ? () => props.warningFor!(key()) : undefined;
          return (
            <If when={props.table} else={(
              <View class="min-w-0 flex-1 basis-56">
                <TrackerCard
                  store={props.store} router={props.router} trackerKey={key()} trackerDetails={props.trackerDetails}
                  velocity={velocity} warning={warning}
                  showBatteryVoltage={props.showBatteryVoltage} showNumericSignal={props.showNumericSignal}
                  showPairingId={props.showPairingId} showMountingAngle={props.showMountingAngle} showTrackerStatusDetails={props.showTrackerStatusDetails}
                />
              </View>
            )}>
              <TrackerTableRow
                store={props.store} router={props.router} trackerKey={key()} trackerDetails={props.trackerDetails}
                orderedColumns={props.orderedColumns} columnWidths={props.columnWidths} compact={props.compact} velocity={velocity} warning={warning}
                showMountingAngle={props.showMountingAngle} showTrackerStatusDetails={props.showTrackerStatusDetails}
                highContrast={props.highContrast}
                preciseRotation={props.preciseRotation}
                rawSlimeRotation={props.rawSlimeRotation}
                showBatteryVoltage={props.showBatteryVoltage} showNumericSignal={props.showNumericSignal}
              />
            </If>
          );
        }}
      </Each>
    </View>
  );
}

interface TrackerGroupHeaderProps {
  testID?: string;
  store: EngineStore;
  router: AppRouter;
  group: TrackerGroup;
  trackerDetails?: TrackerDetailsLookup;
  active?: () => boolean;
  persistentSummaries?: () => ReadonlyMap<string, PersistentTrackerEntry>;
  compact: boolean;
  sticky?: boolean;
  viewportWidth?: number;
  collapsed?: boolean;
  onToggle?: () => void;
  children?: JSX.Element;
}

type PowerFeedback = { readonly kind: "ok" | "error"; readonly text: string };
export type PersistentTrackerEntry = { readonly key: TrackerKeyId; readonly row: TrackerSummary };

const EMPTY_PERSISTENT_SUMMARIES: ReadonlyMap<string, PersistentTrackerEntry> = new Map();
const EMPTY_WIRELESS_TARGETS: readonly WirelessTarget[] = [];

function sameHardwareId(a: TrackerSummary["identity"], b: TrackerSummary["identity"]): boolean {
  if (a === b) return true;
  if (a.kind !== "Persistent" || b.kind !== "Persistent") return false;
  const left = a.hardwareId;
  const right = b.hardwareId;
  if (left === right) return true;
  if (left.kind !== right.kind) return false;
  switch (left.kind) {
    case "Udp":
      return right.kind === "Udp" && left.deviceMacOrHost === right.deviceMacOrHost && left.sensorIndex === right.sensorIndex;
    case "Driver":
      return right.kind === "Driver" && left.hardwareId === right.hardwareId;
    case "External":
      return right.kind === "External" && left.scheme === right.scheme && left.id === right.id;
    case "HidRadio":
      return right.kind === "HidRadio"
        && left.wirelessAddr.length === right.wirelessAddr.length
        && left.wirelessAddr.every((byte, i) => byte === right.wirelessAddr[i]);
    case "HidRadioV3":
      return right.kind === "HidRadioV3"
        && left.hardwareId.length === right.hardwareId.length
        && left.hardwareId.every((byte, i) => byte === right.hardwareId[i]);
  }
}

function samePersistentSummaryEntry(a: PersistentTrackerEntry, b: PersistentTrackerEntry): boolean {
  if (a.key !== b.key) return false;
  const left = a.row;
  const right = b.row;
  if (left === right) return true;
  if (left.status.kind !== right.status.kind) return false;
  if (left.status.kind === "Active" && right.status.kind === "Active" && left.status.status !== right.status.status) {
    return false;
  }
  return left.dongleId === right.dongleId
    && left.assignedBone === right.assignedBone
    && sameHardwareId(left.identity, right.identity);
}

function isSlimeNrfFamily(family: ReceiverManagementSnapshot["capabilities"]["family"]): boolean {
  return family === "slimeNrfCustom"
    || family === "slimeNrfV3"
    || family === "slimeNrfLegacy"
    || family === "slimeNrfUsbDirect";
}

function sameReceiverCaps(
  a: PluginReceiverCapabilitiesSummary | undefined,
  b: PluginReceiverCapabilitiesSummary | undefined,
): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.family === b.family
    && a.remoteForwarded === b.remoteForwarded
    && a.pairing === b.pairing
    && a.channelControl === b.channelControl
    && a.rssiScan === b.rssiScan
    && a.firmwareUpdate === b.firmwareUpdate;
}

function sameDonglePluginContext(a: PluginDongleContext | null, b: PluginDongleContext | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.id === b.id
    && a.connected === b.connected
    && a.manufacturer === b.manufacturer
    && a.model === b.model
    && a.board === b.board
    && sameReceiverCaps(a.capabilities, b.capabilities);
}

function hasCapablePowerReceiver(store: EngineStore): boolean {
  return Boolean(store.deviceMgmt?.snapshot()?.receivers.some((rx) =>
    rx.online
    && !isSlimeNrfFamily(rx.capabilities.family)
    && (rx.capabilities.remoteTrackerCommands.womSleep || rx.capabilities.remoteTrackerCommands.shutdown),
  ));
}

export function createStablePersistentSummaries(
  store: EngineStore,
  active?: () => boolean,
): () => ReadonlyMap<string, PersistentTrackerEntry> {
  return computed<ReadonlyMap<string, PersistentTrackerEntry>>((previous) => {
    if (active && !active()) return previous ?? EMPTY_PERSISTENT_SUMMARIES;
    const keys = store.trackerKeys();
    if (keys.length === 0) return EMPTY_PERSISTENT_SUMMARIES;
    const map = new Map<string, PersistentTrackerEntry>();
    for (const key of keys) {
      const row = store.tracker(key);
      if (!row) continue;
      const persistentId = persistentTrackerId(row);
      if (!persistentId) continue;
      const existing = map.get(persistentId);
      if (!existing || (row.status.kind === "Active" && row.status.status === "Ok")) {
        map.set(persistentId, { key, row });
      }
    }
    if (map.size === 0) return EMPTY_PERSISTENT_SUMMARIES;
    if (previous && previous.size === map.size) {
      let same = true;
      for (const [id, next] of map) {
        const old = previous.get(id);
        if (!old || !samePersistentSummaryEntry(old, next)) {
          same = false;
          break;
        }
      }
      if (same) return previous;
    }
    return map;
  });
}

function singleTrackerDisplayName(
  persistentId: string,
  entry: PersistentTrackerEntry | undefined,
  trackerDetails: TrackerDetailsLookup | undefined,
  t: Translate,
): string {
  if (!entry) return persistentId;
  const details = trackerDetails?.(entry.key);
  return details?.name
    || (entry.row.assignedBone
      ? trackerBoneLabel(t, entry.row.assignedBone)
      : trackerName(entry.row, details, t));
}

function summarizeBatchPowerResult(
  results: readonly DeviceActionResult[],
  total: number,
  actionLabel: string,
  t: Translate,
): PowerFeedback {
  let okCount = 0;
  let firstError: string | null = null;
  for (const result of results) {
    if ("Ok" in result) {
      okCount++;
    } else if (firstError === null) {
      firstError = formatDeviceActionError(result.Err, t);
    }
  }
  if (okCount === total && firstError === null) {
    return { kind: "ok", text: t("devices-batch-sent-count", { action: actionLabel, count: total }) };
  }
  if (okCount > 0) {
    const summary = t("devices-batch-partial-failure", { action: actionLabel, ok: okCount, total });
    return { kind: "error", text: firstError ? `${summary} ${firstError}` : summary };
  }
  return { kind: "error", text: firstError ?? formatDeviceActionError(new Error(""), t) };
}

function TrackerGroupHeader(props: TrackerGroupHeaderProps) {
  const chartOpen = signal(false);
  const pendingAction = signal<ReceiverPowerAction | null>(null);
  const pendingPluginAction = signal<string | null>(null);
  const feedback = signal<PowerFeedback | null>(null);
  let mounted = true;
  let confirming = false;
  let pluginActionRunning = false;
  cleanup(() => { mounted = false; });

  effect(() => {
    if (feedback()?.kind !== "ok") return;
    const timer = setTimeout(() => feedback.set(null), 4000);
    cleanup(() => clearTimeout(timer));
  });

  const collapseLabel = () => props.store.t(props.collapsed ? "tracker-connection-expand" : "tracker-connection-collapse");
  const stickyStyle = (): ViewStyle | undefined => (
    props.sticky ? { position: "sticky", start: 0, width: props.viewportWidth } : undefined
  );
  const receiverId = () => props.group.dongleId ?? props.group.id;
  const rx = computed(() => {
    const dongleId = props.group.dongleId;
    if (!dongleId) return undefined;
    return findManagedReceiver(props.store.deviceMgmt?.snapshot(), dongleId);
  });
  const isSlimeNrf = () => Boolean(rx() && isSlimeNrfFamily(rx()!.capabilities.family));
  const canSleep = () => Boolean(rx()?.online && !isSlimeNrf() && rx()!.capabilities.remoteTrackerCommands.womSleep);
  const canShutdown = () => Boolean(rx()?.online && !isSlimeNrf() && rx()!.capabilities.remoteTrackerCommands.shutdown);
  const hasPowerControls = () => canSleep() || canShutdown();
  const pluginContext = computed<PluginDongleContext | null>(() => {
    const dongleId = props.group.dongleId;
    if (!dongleId) return null;
    const currentRx = rx();
    const connected = currentRx ? currentRx.online : props.group.connected !== false;
    const capabilities = currentRx ? summarizeReceiverCapabilities(currentRx.capabilities) : undefined;
    return {
      id: dongleId,
      connected,
      ...(capabilities ? { capabilities } : {}),
    };
  }, { equals: sameDonglePluginContext });
  const matchedQuickActions = computed(() => {
    const ctx = pluginContext();
    if (!ctx) return [];
    return receiverQuickPluginActions().filter((action) => {
      if (!action.matches) return true;
      try {
        return action.matches(ctx);
      } catch {
        return false;
      }
    });
  });
  const fallbackSummaries = props.persistentSummaries
    ? undefined
    : createStablePersistentSummaries(props.store, () => hasPowerControls() && (!props.active || props.active()));
  const summariesByPersistentId = props.persistentSummaries ?? fallbackSummaries!;

  function collectTargets(action: ReceiverPowerAction): readonly WirelessTarget[] {
    const receiver = rx();
    const snapshot = props.group.dongleId ? props.store.deviceMgmt?.snapshot() : undefined;
    if (!receiver?.online || !snapshot) return EMPTY_WIRELESS_TARGETS;
    const byPersistentId = summariesByPersistentId();
    return collectReceiverWirelessTargets(
      receiver,
      snapshot.trackers,
      (persistentId) => byPersistentId.get(persistentId)?.row,
      action,
    );
  }

  const sleepTargets = computed(() => (canSleep() ? collectTargets("enterWomSleep") : EMPTY_WIRELESS_TARGETS));
  const shutdownTargets = computed(() => (canShutdown() ? collectTargets("shutdown") : EMPTY_WIRELESS_TARGETS));
  const busy = () => pendingAction() !== null || pendingPluginAction() !== null;
  const sleepTooltip = () => props.store.t("home-receiver-sleep-all-tooltip", { count: sleepTargets().length });
  const shutdownTooltip = () => props.store.t("home-receiver-shutdown-all-tooltip", { count: shutdownTargets().length });

  async function triggerPluginQuickAction(entry: PluginReceiverQuickAction) {
    if (confirming || pluginActionRunning || pendingAction() !== null) return;
    const ctx = pluginContext();
    if (!ctx) return;
    pluginActionRunning = true;
    const usesOwnBusy = typeof entry.busy === "function";
    if (!usesOwnBusy) pendingPluginAction.set(entry.id);
    feedback.set(null);
    try {
      const outcome: unknown = await entry.onRun(ctx, { isActive: () => mounted });
      if (!mounted) return;
      if (typeof outcome === "string" && outcome.trim()) {
        feedback.set({ kind: "ok", text: outcome });
      } else if (
        outcome !== null
        && typeof outcome === "object"
        && "kind" in outcome
        && "text" in outcome
        && ((outcome as { kind: unknown }).kind === "ok" || (outcome as { kind: unknown }).kind === "error")
        && typeof (outcome as { text: unknown }).text === "string"
        && (outcome as { text: string }).text.trim()
      ) {
        feedback.set({
          kind: (outcome as { kind: "ok" | "error" }).kind,
          text: (outcome as { text: string }).text,
        });
      }
    } catch (cause) {
      if (mounted) feedback.set({ kind: "error", text: formatDeviceActionError(cause, props.store.t) });
    } finally {
      pluginActionRunning = false;
      if (mounted && !usesOwnBusy) pendingPluginAction.set(null);
    }
  }

  async function triggerPower(action: ReceiverPowerAction) {
    if (confirming || pendingAction() !== null) return;
    const controller = props.store.deviceMgmt;
    if (!controller) return;
    const frozen = action === "enterWomSleep" ? sleepTargets() : shutdownTargets();
    if (frozen.length === 0) return;

    const singleName = frozen.length === 1
      ? singleTrackerDisplayName(
        frozen[0]!.wireless.persistentId,
        summariesByPersistentId().get(frozen[0]!.wireless.persistentId),
        props.trackerDetails,
        props.store.t,
      )
      : undefined;

    confirming = true;
    let confirmed = false;
    try {
      confirmed = await confirmReceiverPowerAction({
        t: props.store.t,
        action,
        count: frozen.length,
        singleName,
        receiverName: props.group.label,
      });
    } catch (cause) {
      if (mounted) feedback.set({ kind: "error", text: formatDeviceActionError(cause, props.store.t) });
      return;
    } finally {
      confirming = false;
    }
    if (!confirmed || !mounted) return;

    const liveTargets = action === "enterWomSleep" ? sleepTargets() : shutdownTargets();
    if (
      controller !== props.store.deviceMgmt
      || !frozen.every((target) => liveTargets.some((live) => sameWirelessTarget(target, live)))
    ) {
      feedback.set({ kind: "error", text: props.store.t("devices-error-changed") });
      return;
    }

    pendingAction.set(action);
    feedback.set(null);
    try {
      const results = await controller.executeBatchActions(frozen, action);
      if (!mounted) return;
      const actionLabel = props.store.t(action === "shutdown" ? "devices-shutdown" : "devices-sleep");
      feedback.set(summarizeBatchPowerResult(results, frozen.length, actionLabel, props.store.t));
    } catch (cause) {
      if (!mounted) return;
      feedback.set({ kind: "error", text: formatDeviceActionError(cause, props.store.t) });
    } finally {
      if (mounted) pendingAction.set(null);
    }
  }

  return (
    <View testID={props.testID} class="gap-1">
      <View class="flex-row items-center gap-2 bg-background" style={stickyStyle()}>
        <View class="size-7 shrink-0 items-center justify-center rounded-full bg-primary/25">
          <Icon name={props.group.icon} tone={props.group.connected === false ? "muted-foreground" : "primary"} />
        </View>
        <If when={props.group.dongleId} else={(
          <Text role="header" style={{ numberOfLines: 1 }} class="min-w-0 shrink truncate text-(length:--type-sm) font-semibold text-foreground">{props.group.label}</Text>
        )}>
          {(id) => (
            <Button
              testID={`home-receiver-pill-${id()}`}
              variant="ghost" size="sm" role="link"
              class="min-w-0 shrink flex-row items-center justify-start gap-1 overflow-hidden rounded-full border border-border/80 bg-secondary/40 px-2.5 py-1 hover:bg-secondary/70 pointer-coarse:min-h-12"
              accessibilityLabel={props.group.label}
              tooltip={<Tooltip label={props.store.t("tracker-connection-dongle_settings")} />}
              onPress={() => props.router.navigate(dongleRoute(id()))}
            >
              <Text role="header" style={{ numberOfLines: 1 }} class="min-w-0 shrink truncate text-(length:--type-sm) font-semibold text-foreground">{props.group.label}</Text>
              <Icon name="chevron-right" size={14} tone="muted-foreground" class="shrink-0" />
            </Button>
          )}
        </If>
        <View class={`min-w-3 flex-1 ${props.compact ? "" : "border-t border-dashed border-border"}`} />
        <If when={hasPowerControls() || matchedQuickActions().length > 0}>
          <View class="shrink-0 flex-row items-center gap-0.5 rounded-full bg-secondary/70 px-1 py-0.5">
            <If when={canSleep()}>
              <IconButton
                size="sm"
                class="pointer-coarse:min-h-12 pointer-coarse:min-w-12"
                icon="moon"
                iconTone="warning-text"
                testID={`home-receiver-sleep-${receiverId()}`}
                busy={pendingAction() === "enterWomSleep"}
                disabled={busy() || sleepTargets().length === 0}
                accessibilityLabel={sleepTooltip()}
                tooltip={<Tooltip label={sleepTooltip()} />}
                onPress={() => { void triggerPower("enterWomSleep"); }}
              />
            </If>
            <If when={canShutdown()}>
              <IconButton
                size="sm"
                class="pointer-coarse:min-h-12 pointer-coarse:min-w-12"
                icon="power"
                iconTone="destructive"
                testID={`home-receiver-shutdown-${receiverId()}`}
                busy={pendingAction() === "shutdown"}
                disabled={busy() || shutdownTargets().length === 0}
                accessibilityLabel={shutdownTooltip()}
                tooltip={<Tooltip label={shutdownTooltip()} />}
                onPress={() => { void triggerPower("shutdown"); }}
              />
            </If>
            <Each of={matchedQuickActions()} key={(item) => item.id}>
              {(item) => (
                <ErrorBoundary fallback={() => null}>
                  {() => {
                    try {
                      const entry = item();
                      const ctx = pluginContext();
                      if (!ctx) return null;
                      const tooltip = typeof entry.tooltip === "function" ? entry.tooltip(ctx) : entry.tooltip;
                      const testID = typeof entry.testID === "function"
                        ? entry.testID(ctx)
                        : (entry.testID ?? `home-receiver-plugin-${entry.id}-${receiverId()}`);
                      const icon = isIconName(entry.icon) ? entry.icon : "zap";
                      const isBusy = typeof entry.busy === "function"
                        ? Boolean(entry.busy(ctx))
                        : pendingPluginAction() === entry.id;
                      const isDisabled = pendingAction() !== null
                        || (typeof entry.busy !== "function" && pendingPluginAction() !== null)
                        || Boolean(entry.disabled?.(ctx));
                      return (
                        <IconButton
                          size="sm"
                          class="pointer-coarse:min-h-12 pointer-coarse:min-w-12"
                          icon={icon}
                          iconTone={entry.iconTone ?? "foreground"}
                          testID={testID}
                          busy={isBusy}
                          disabled={isDisabled}
                          accessibilityLabel={tooltip}
                          tooltip={<Tooltip label={tooltip} />}
                          onPress={() => { void triggerPluginQuickAction(entry); }}
                        />
                      );
                    } catch {
                      return null;
                    }
                  }}
                </ErrorBoundary>
              )}
            </Each>
          </View>
        </If>
        <If when={props.group.icon === "usb" || props.group.icon === "wifi" || Boolean(props.onToggle)}>
          <View class="shrink-0 flex-row items-center gap-0.5 rounded-full bg-secondary/70 px-1 py-0.5">
            <If when={props.group.icon === "usb" || props.group.icon === "wifi"}>
              <IconButton
                testID={`home-receiver-chart-${receiverId()}`}
                size="sm" icon="bar-chart" accessibilityLabel={props.store.t("tracker-connection-metrics")}
                tooltip={<Tooltip label={props.store.t("tracker-connection-metrics")} />}
                onPress={() => chartOpen.set(true)}
              />
            </If>
            <If when={Boolean(props.onToggle)}>
              <IconButton
                size="sm" icon={props.collapsed ? "chevron-down" : "chevron-up"} accessibilityLabel={collapseLabel()}
                tooltip={<Tooltip label={collapseLabel()} />}
                onPress={() => props.onToggle?.()}
              />
            </If>
          </View>
        </If>
      </View>
      <If when={feedback()}>
        {(notice) => (
          <View
            testID={`home-receiver-feedback-${receiverId()}`}
            class="flex-row items-center gap-1.5 rounded-md bg-secondary/50 px-2 py-1"
            style={stickyStyle()}
          >
            <Icon
              name={notice().kind === "error" ? "alert-circle" : "check"}
              size={14}
              tone={notice().kind === "error" ? "destructive" : "success"}
            />
            <Text
              role={notice().kind === "error" ? "alert" : undefined}
              class={`min-w-0 flex-1 text-(length:--type-xs) ${notice().kind === "error" ? "text-destructive" : "text-muted-foreground"}`}
            >
              {notice().text}
            </Text>
            <If when={notice().kind === "error"}>
              <IconButton
                size="sm"
                icon="close"
                testID={`home-receiver-feedback-dismiss-${receiverId()}`}
                accessibilityLabel={props.store.t("devices-dismiss")}
                tooltip={<Tooltip label={props.store.t("devices-dismiss")} />}
                onPress={() => feedback.set(null)}
              />
            </If>
          </View>
        )}
      </If>
      <If when={remoteReceiver(props.store.hidForward?.status(), props.group.dongleId)}>
        {(device) => (
          <View class="min-w-0 pl-1" style={stickyStyle()}>
            <RemoteHidLink device={device()} t={props.store.t} />
          </View>
        )}
      </If>
      {props.children}
      <Dialog
        testID="home-receiver-chart-dialog"
        class="h-[88%] max-h-[88%] w-[95%] max-w-7xl overflow-hidden"
        open={chartOpen()} onOpenChange={({ open }) => chartOpen.set(open)}
        accessibilityLabel={`${props.group.label}: ${props.store.t("tracker-connection-metrics")}`}
      >
        <View class="shrink-0 flex-row items-center gap-2">
          <View class="size-7 shrink-0 items-center justify-center rounded-full bg-primary/25">
            <Icon name={props.group.icon} tone="primary" />
          </View>
          <Text role="header" class="min-w-0 flex-1 text-(length:--type-base) font-semibold text-foreground">{props.group.label}</Text>
          <IconButton size="sm" icon="close" accessibilityLabel={props.store.t("home-settings-close")} onPress={() => chartOpen.set(false)} />
        </View>
        <If when={chartOpen()}>
          <Scroll testID="home-receiver-chart-scroll" class="min-h-0 flex-1">
            <GroupRadioChart store={props.store} group={props.group} trackerDetails={props.trackerDetails} active={props.active} />
          </Scroll>
        </If>
      </Dialog>
    </View>
  );
}

export interface ReceiverSummarySectionProps {
  store: EngineStore;
  router: AppRouter;
  receivers: readonly TrackerGroup[];
  trackerDetails?: TrackerDetailsLookup;
  active?: () => boolean;
}

export function ReceiverSummarySection(props: ReceiverSummarySectionProps) {
  const compact = () => props.router.breakpoints().compactShell;
  const persistentSummaries = createStablePersistentSummaries(
    props.store,
    () => (!props.active || props.active()) && hasCapablePowerReceiver(props.store),
  );
  return (
    <View testID="home-body-part-receivers" class="gap-2 pt-1">
      <View class="flex-row items-center gap-2">
        <Text role="header" class="shrink-0 text-(length:--type-xs) sm:text-(length:--type-sm) font-medium text-muted-foreground">
          {props.store.t("devices-receivers")}
        </Text>
        <View class="h-px flex-1 bg-border" />
      </View>
      <View class="gap-1.5">
        <Each of={props.receivers} key={(group) => group.id}>
          {(group) => (
            <TrackerGroupHeader
              testID={`home-receiver-row-${group().dongleId ?? group().id}`}
              store={props.store}
              router={props.router}
              group={group()}
              trackerDetails={props.trackerDetails}
              active={props.active}
              persistentSummaries={persistentSummaries}
              compact={compact()}
            />
          )}
        </Each>
      </View>
    </View>
  );
}

function TrackerGroupSection(props: GroupProps) {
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

  return (
    <TrackerGroupHeader
      store={props.store}
      router={props.router}
      group={props.group}
      trackerDetails={props.trackerDetails}
      active={props.active}
      persistentSummaries={props.persistentSummaries}
      compact={props.compact}
      sticky={props.table}
      viewportWidth={props.viewportWidth}
      collapsed={props.collapsed}
      onToggle={props.onToggle}
    >
      <If when={!props.collapsed && props.group.trackerKeys.length > 0}>
        <View class={`${props.compact ? compactGroupInset : groupInset} gap-1.5 border-dashed border-border py-1`}>
          <If when={sections().assigned.length > 0}>
            <TrackerRows
              store={props.store} router={props.router} trackerDetails={props.trackerDetails}
              table={props.table} compact={props.compact} orderedColumns={props.orderedColumns} showPairingId={props.showPairingId} columnWidths={props.columnWidths}
              showBatteryVoltage={props.showBatteryVoltage} showNumericSignal={props.showNumericSignal}
              showMountingAngle={props.showMountingAngle} showTrackerStatusDetails={props.showTrackerStatusDetails}
              highContrast={props.highContrast} preciseRotation={props.preciseRotation} rawSlimeRotation={props.rawSlimeRotation}
              velocityFor={props.velocityFor} warningFor={props.warningFor}
              keys={sections().assigned}
            />
          </If>
          <If when={sections().unassigned.length > 0}>
            <View
              class="flex-row items-center gap-2 bg-background py-1"
              style={props.table ? { position: "sticky", start: 0, width: props.viewportWidth == null ? undefined : Math.max(0, props.viewportWidth - (props.compact ? compactGroupInsetWidth : groupInsetWidth)) } : undefined}
            >
              <Text style={{ numberOfLines: 1 }} class="min-w-0 shrink truncate text-(length:--type-xs) text-muted-foreground">{props.store.t("toolbar-unassigned_trackers", { count: sections().unassigned.length })}</Text>
              <View class="h-px min-w-2 flex-1 bg-border" />
              <Button
                testID={props.firstUnassigned ? "home-assign-unassigned" : `home-assign-unassigned-${props.group.id}`}
                size="sm"
                variant="secondary"
                icon="arrow-right"
                class="shrink-0 rounded-full px-2.5 pointer-coarse:min-h-12"
                label={props.store.t("home-assign-unassigned-cta")}
                onPress={() => props.router.navigate("/onboarding/trackers-assign", { alonePage: true })}
              />
            </View>
            <TrackerRows
              store={props.store} router={props.router} trackerDetails={props.trackerDetails}
              table={props.table} compact={props.compact} orderedColumns={props.orderedColumns} showPairingId={props.showPairingId} columnWidths={props.columnWidths}
              showBatteryVoltage={props.showBatteryVoltage} showNumericSignal={props.showNumericSignal}
              showMountingAngle={props.showMountingAngle} showTrackerStatusDetails={props.showTrackerStatusDetails}
              highContrast={props.highContrast} preciseRotation={props.preciseRotation} rawSlimeRotation={props.rawSlimeRotation}
              velocityFor={props.velocityFor} warningFor={props.warningFor}
              keys={sections().unassigned}
            />
          </If>
        </View>
      </If>
    </TrackerGroupHeader>
  );
}

function ColumnResizeHandle(props: {
  columnId: HomeTableColumnId;
  accessibilityLabel: string;
  getStartWidth: () => number;
  inlineDelta: (dx: number) => number;
  onDrag: (width: number) => void;
  onCommit: (width: number) => void;
  onCancel: () => void;
  onReset: () => void;
}) {
  const hovered = signal(false);
  const dragging = signal(false);
  let handleRef: ViewRef | undefined;
  let startWidth = COL_BY_ID[props.columnId].widthPx;
  let lastWidth = startWidth;
  let moved = false;
  let lastTapMs = 0;

  const panResponder = PanResponder.create({
    onStartShouldSetPanResponder: () => true,
    onMoveShouldSetPanResponder: () => true,
    onShouldBlockNativeResponder: () => true,
    onPanResponderTerminationRequest: () => false,
    onPanResponderGrant: () => {
      startWidth = props.getStartWidth();
      lastWidth = startWidth;
      moved = false;
      dragging.set(true);
    },
    onPanResponderMove: (_e, g) => {
      if (!moved && Math.abs(g.dx) < 2) return;
      moved = true;
      lastWidth = clampColumnWidth(props.columnId, Math.round(startWidth + props.inlineDelta(g.dx)));
      props.onDrag(lastWidth);
    },
    onPanResponderRelease: () => {
      dragging.set(false);
      if (moved) {
        props.onCommit(lastWidth);
      } else {
        props.onCancel();
      }
    },
    onPanResponderTerminate: () => {
      dragging.set(false);
      if (moved) {
        props.onCommit(lastWidth);
      } else {
        props.onCancel();
      }
    },
  });

  return (
    <View
      ref={(node) => { handleRef = node; }}
      testID={`tracker-col-resize-${props.columnId}`}
      focusable
      role="adjustable"
      accessibilityLabel={props.accessibilityLabel}
      class="w-2 shrink-0 self-stretch items-center justify-center rounded-sm focus-visible:ring-2 focus-visible:ring-ring"
      hitSlop={{ left: 3, right: 3 }}
      style={{ cursor: "col-resize" }}
      onMouseEnter={() => hovered.set(true)}
      onMouseLeave={() => hovered.set(false)}
      onPress={(e) => {
        handleRef?.focus();
        if (moved) return;
        const now = Date.now();
        if (e.clickCount >= 2 || now - lastTapMs < 350) {
          lastTapMs = 0;
          props.onReset();
        } else {
          lastTapMs = now;
        }
      }}
      captureKeys={["left", "right", "home", "backspace", "delete", "enter"]}
      onKeyDown={(e) => {
        const step = props.inlineDelta(e.modifiers.shift ? 24 : 12);
        if (e.key === "ArrowLeft") {
          props.onCommit(clampColumnWidth(props.columnId, props.getStartWidth() - step));
        } else if (e.key === "ArrowRight") {
          props.onCommit(clampColumnWidth(props.columnId, props.getStartWidth() + step));
        } else if (e.key === "Home" || e.key === "Backspace" || e.key === "Delete" || e.key === "Enter") {
          props.onReset();
        }
      }}
      {...panResponder.panHandlers}
    >
      <View
        class={`w-0.5 rounded-full transition duration-120 ease-out ${
          dragging()
            ? "h-5 bg-primary"
            : hovered()
              ? "h-4 bg-muted-foreground/70"
              : "h-3.5 bg-border/60"
        }`}
      />
    </View>
  );
}

interface ReorderDragState {
  readonly id: HomeTableDataColumnId;
  readonly targetId: HomeTableDataColumnId;
  readonly edge: "start" | "end";
}

function ColumnHeaderCell(props: {
  column: ColumnSpec;
  label: string;
  sortState: SortState;
  dragState: ReorderDragState | null;
  onSort: (key: SortKey) => void;
  onMeasureName?: (width: number, x: number) => void;
  onDragMove?: (id: HomeTableDataColumnId, dx: number) => void;
  onDragEnd?: () => void;
  onDragCancel?: () => void;
}) {
  const isName = () => props.column.id === "name";
  const isDragging = () => props.dragState?.id === props.column.id;
  const dropEdge = () => {
    const drag = props.dragState;
    if (!drag || drag.targetId !== props.column.id || drag.id === props.column.id) return null;
    return drag.edge;
  };

  const panResponder = PanResponder.create({
    onStartShouldSetPanResponder: () => false,
    onMoveShouldSetPanResponder: (_e, g) =>
      !isName() && Math.abs(g.dx) >= 6 && Math.abs(g.dx) > Math.abs(g.dy),
    onMoveShouldSetPanResponderCapture: (_e, g) =>
      !isName() && Math.abs(g.dx) >= 6 && Math.abs(g.dx) > Math.abs(g.dy),
    onShouldBlockNativeResponder: () => true,
    onPanResponderTerminationRequest: () => false,
    onPanResponderGrant: () => {
      if (!isName()) props.onDragMove?.(props.column.id as HomeTableDataColumnId, 0);
    },
    onPanResponderMove: (_e, g) => {
      if (!isName()) props.onDragMove?.(props.column.id as HomeTableDataColumnId, g.dx);
    },
    onPanResponderRelease: () => {
      props.onDragEnd?.();
    },
    onPanResponderTerminate: () => {
      props.onDragCancel?.();
    },
  });

  return (
    <View
      testID={`tracker-col-header-${props.column.id}`}
      class={`min-w-0 flex-1 flex-row items-center overflow-hidden rounded-sm ${
        isDragging()
          ? "bg-accent/40 opacity-60"
          : dropEdge() === "start"
            ? "border-s-2 border-primary"
            : dropEdge() === "end"
              ? "border-e-2 border-primary"
              : ""
      }`}
      style={isDragging() ? { cursor: "grabbing" } : isName() ? undefined : { cursor: "grab" }}
      onLayout={props.onMeasureName ? ({ bounds }) => props.onMeasureName!(bounds.size.width, bounds.origin.x) : undefined}
      {...panResponder.panHandlers}
    >
      <If when={props.column.sortKey} else={(
        <Text class={`min-w-0 flex-1 truncate text-(length:--type-xs) font-medium text-muted-foreground ${isName() ? "" : "text-center"}`}>{props.label}</Text>
      )}>
        {(sortKey) => (
          <Button
            variant="ghost" size="sm"
            class={`min-w-0 flex-1 overflow-hidden h-7 px-1 text-(length:--type-xs) font-medium text-muted-foreground ${isName() ? "justify-start" : "justify-center"}`}
            accessibilityLabel={props.label}
            onPress={() => props.onSort(sortKey())}
          >
            <Text class="min-w-0 shrink truncate text-(length:--type-xs) font-medium text-muted-foreground">{props.label}</Text>
            <If when={props.sortState?.key === sortKey()}>
              <Icon name={props.sortState?.dir === "asc" ? "chevron-up" : "chevron-down"} size={12} tone="primary" />
            </If>
          </Button>
        )}
      </If>
    </View>
  );
}

/** Tracker groups share their disclosure state across the table and card layouts. */
export function TrackerTable(props: TrackerTableProps) {
  const collapsed = signal<ReadonlySet<string>>(new Set());
  const width = signal<number | undefined>(undefined);
  const localSort = signal<SortState>(null);
  const activeSort = () => (props.sort !== undefined ? props.sort : localSort());
  const localWidths = linkedSignal<HomeTableColumnWidths>(() => props.columnWidths ?? {});
  const localOrder = linkedSignal(() => normalizeHomeTableColumnOrder(props.columnOrder));
  const activeDrag = signal<{ readonly id: HomeTableColumnId; readonly width: number } | null>(null);
  const reorderDrag = signal<ReorderDragState | null>(null);
  let measuredNameWidth: number | undefined;
  let handleOnLeft = false;
  const inlineDelta = (dx: number) => handleOnLeft ? -dx : dx;

  const effectiveWidths = computed<HomeTableColumnWidths>(() => {
    const base = localWidths();
    const drag = activeDrag();
    return drag ? { ...base, [drag.id]: drag.width } : base;
  });

  const visibleColumns = computed(() => resolveColumns(props.columns));
  const activeDataColumns = computed<readonly HomeTableDataColumnId[]>(() => {
    const cols = visibleColumns();
    return localOrder().filter((id) => cols[id]);
  });
  const activeColumns = computed(() => [
    COL_BY_ID.name,
    ...activeDataColumns().map((id) => COL_BY_ID[id]),
  ]);

  const compact = () => props.router.breakpoints().compactShell;

  function columnWidth(id: HomeTableColumnId): number {
    const custom = effectiveWidths()[id];
    if (custom != null) return custom;
    if (compact() && id === "name") return 148;
    if (compact() && id === "battery") return 116;
    return COL_BY_ID[id].widthPx;
  }

  const minWidth = computed(() =>
    Math.max(540, activeColumns().reduce((total, col) => total + columnWidth(col.id) + 8, 60)),
  );

  function commitWidths(next: HomeTableColumnWidths) {
    const clean: Partial<Record<HomeTableColumnId, number>> = {};
    for (const col of ALL_COLUMNS) {
      const value = next[col.id];
      if (value == null || !Number.isFinite(value)) continue;
      const clamped = clampColumnWidth(col.id, value);
      if (clamped !== col.widthPx) clean[col.id] = clamped;
    }
    localWidths.set(clean);
    activeDrag.set(null);
    props.onColumnWidthsChange?.(clean);
  }

  function setColumnWidth(id: HomeTableColumnId, nextWidth: number) {
    const base = { ...effectiveWidths(), [id]: clampColumnWidth(id, nextWidth) };
    commitWidths(base);
  }

  function resetColumnWidth(id: HomeTableColumnId) {
    const base = { ...effectiveWidths() };
    delete base[id];
    commitWidths(base);
  }

  function commitOrder(next: readonly HomeTableDataColumnId[]) {
    const normalized = normalizeHomeTableColumnOrder(next);
    if (!reduceMotion()) LayoutAnimation.configureNext(LayoutAnimation.create(120, "easeOut", "opacity"));
    localOrder.set(normalized);
    props.onColumnOrderChange?.(normalized);
  }

  function updateReorderDrag(id: HomeTableDataColumnId, dx: number) {
    const cols = activeDataColumns();
    const fromIdx = cols.indexOf(id);
    if (fromIdx === -1) return;
    let cursor = 0;
    const centers: { id: HomeTableDataColumnId; center: number }[] = [];
    for (const colId of cols) {
      const span = columnWidth(colId) + 8;
      centers.push({ id: colId, center: cursor + span / 2 });
      cursor += span;
    }
    const dragCenter = centers[fromIdx].center + inlineDelta(dx);
    let targetIdx = fromIdx;
    let bestDist = Infinity;
    for (let i = 0; i < centers.length; i++) {
      const dist = Math.abs(dragCenter - centers[i].center);
      if (dist < bestDist) {
        bestDist = dist;
        targetIdx = i;
      }
    }
    const targetId = centers[targetIdx].id;
    const edge = targetIdx < fromIdx ? "start" : "end";
    reorderDrag.set({ id, targetId, edge });
  }

  function finishReorderDrag() {
    const drag = reorderDrag();
    reorderDrag.set(null);
    if (drag && drag.targetId !== drag.id) {
      commitOrder(reorderHomeTableColumns(localOrder(), drag.id, drag.targetId));
    }
  }

  function toggle(id: string) {
    if (!reduceMotion()) LayoutAnimation.configureNext(LayoutAnimation.create(120, "easeOut", "opacity"));
    collapsed.update((previous) => {
      const next = new Set(previous);
      if (!next.delete(id)) next.add(id);
      return next;
    });
  }

  function cycleSort(key: SortKey) {
    const current = activeSort();
    const next: SortState = !current || current.key !== key
      ? { key, dir: "asc" }
      : current.dir === "asc"
        ? { key, dir: "desc" }
        : null;
    if (props.onSortChange) {
      props.onSortChange(next);
    } else {
      localSort.set(next);
    }
  }

  const persistentSummaries = createStablePersistentSummaries(
    props.store,
    () => (!props.active || props.active()) && hasCapablePowerReceiver(props.store),
  );

  const firstUnassignedGroupId = computed(() => {
    for (const group of props.groups) {
      for (const key of group.trackerKeys) {
        const tracker = props.store.tracker(key);
        if (tracker && tracker.assignedBone == null) return group.id;
      }
    }
    return null;
  });

  function Groups(): JSX.Element {
    return (
      <Each of={props.groups} key={(group) => group.id}>
        {(group) => (
          <TrackerGroupSection
            group={group()} store={props.store} router={props.router} trackerDetails={props.trackerDetails}
            table={props.layout === "table"} compact={compact()} orderedColumns={activeDataColumns()} showPairingId={visibleColumns().pairingId} columnWidths={effectiveWidths()} sort={activeSort()}
            showBatteryVoltage={props.showBatteryVoltage} showNumericSignal={props.showNumericSignal}
            showMountingAngle={props.showMountingAngle} showTrackerStatusDetails={props.showTrackerStatusDetails}
            highContrast={props.highContrast} preciseRotation={props.preciseRotation} rawSlimeRotation={props.rawSlimeRotation}
            velocityFor={props.velocityFor} warningFor={props.warningFor}
            active={props.active}
            firstUnassigned={firstUnassignedGroupId() === group().id}
            persistentSummaries={persistentSummaries}
            viewportWidth={width()}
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
          <View class={`${compact() ? compactGroupInset : groupInset} flex-row items-center border border-transparent px-2.5 sm:px-3 py-1`}>
            <Each of={activeColumns()} key={(column) => column.id}>
              {(column) => (
                <View
                  style={resolveHeaderOuterStyle(column().id, effectiveWidths(), compact())}
                  class="flex-row items-center"
                >
                  <ColumnHeaderCell
                    column={column()}
                    label={props.store.t(column().label)}
                    sortState={activeSort()}
                    dragState={reorderDrag()}
                    onSort={cycleSort}
                    onMeasureName={column().id === "name" ? (w, x) => {
                      measuredNameWidth = w;
                      handleOnLeft = x > 0;
                    } : undefined}
                    onDragMove={updateReorderDrag}
                    onDragEnd={finishReorderDrag}
                    onDragCancel={() => reorderDrag.set(null)}
                  />
                  <ColumnResizeHandle
                    columnId={column().id}
                    accessibilityLabel={props.store.t(column().label)}
                    inlineDelta={inlineDelta}
                    getStartWidth={() => {
                      const custom = effectiveWidths()[column().id];
                      if (custom != null) return custom;
                      if (column().id === "name" && measuredNameWidth && measuredNameWidth > 0) {
                        return Math.round(measuredNameWidth);
                      }
                      return COL_BY_ID[column().id].widthPx;
                    }}
                    onDrag={(nextWidth) => activeDrag.set({ id: column().id, width: nextWidth })}
                    onCommit={(nextWidth) => setColumnWidth(column().id, nextWidth)}
                    onCancel={() => activeDrag.set(null)}
                    onReset={() => resetColumnWidth(column().id)}
                  />
                </View>
              )}
            </Each>
          </View>
          <Groups />
        </View>
      </Scroll>
    </If>
  );
}
