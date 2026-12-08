import { computed, effect, signal, Text, untracked, View } from "nsh";
import type { Translate } from "../../store";
import type { DongleTelemetry, GapLane, RadioTelemetry, TrackerTelemetry, VectorTelemetry } from "../../store/telemetry";
import { TELEMETRY_AXIS_COLORS, TELEMETRY_SERIES_COLORS } from "../../themes/presets";
import { Button, Card, CardTitle, Icon, IconButton, Slider, Switch } from "../../ui";
import { GapEventsChart } from "./GapEventsChart";
import { sampleAt, windowAverage, windowPacketLossAverage, type RadioPacketCounterSample } from "./samples";
import {
  ChartWindowPicker,
  formatDurationCompact,
  TimeSeriesChart,
  type ChartAverageItem,
  type ChartBand,
  type ChartSeries,
  type ChartWindow,
} from "./TimeSeriesChart";

export type { DongleTelemetry, RadioTelemetry, TrackerTelemetry, VectorTelemetry } from "../../store/telemetry";

interface ScopeProps<T> {
  frame: T | null;
  windowSec: ChartWindow;
  onWindowChange: (seconds: ChartWindow) => void;
  available: boolean;
  t: Translate;
}

export interface TrackerScopeProps extends ScopeProps<TrackerTelemetry> {
  radioWindowSec?: number;
  onRadioWindowChange?: (seconds: number) => void;
  onRadioWindowCommit?: (seconds: number) => void;
}

const RADIO_WINDOW_MIN_SEC = 5;
const RADIO_WINDOW_MAX_SEC = 300;
const RADIO_WINDOW_STEP_SEC = 5;
const RADIO_REFRESH_THROTTLE_MS = 250;

function clampRadioWindowSec(value: number): number {
  const snapped = Math.round(value / RADIO_WINDOW_STEP_SEC) * RADIO_WINDOW_STEP_SEC;
  return Math.max(RADIO_WINDOW_MIN_SEC, Math.min(RADIO_WINDOW_MAX_SEC, snapped));
}

interface TelemetryWithPacketCounters {
  readonly radioPacketCounters?: readonly RadioPacketCounterSample[];
}

function getRadioPacketCounters(frame: TrackerTelemetry | null): readonly RadioPacketCounterSample[] | undefined {
  if (!frame || !("radioPacketCounters" in frame)) return undefined;
  const counters = (frame as TrackerTelemetry & TelemetryWithPacketCounters).radioPacketCounters;
  return Array.isArray(counters) ? counters : undefined;
}

const AXES = ["x", "y", "z"] as const;
const AXIS_TOKEN_COLORS = ["destructive", "success", "assign-left"] as const;
const AXIS_HEX_COLORS = [TELEMETRY_AXIS_COLORS.x, TELEMETRY_AXIS_COLORS.y, TELEMETRY_AXIS_COLORS.z] as const;
const RSSI_BOUNDS = [-80, -20] as const;
const LOSS_BOUNDS = [0, 100] as const;
const ROTATION_BOUNDS = [-180, 180] as const;
const NO_LANES: readonly GapLane[] = [];

function vectorSeries(data: VectorTelemetry | undefined, unit: string, decimals = 2): ChartSeries[] {
  if (!data) return [];
  return AXES.map((axis, i) => ({
    id: axis,
    label: axis.toUpperCase(),
    unit,
    samples: data[axis],
    color: AXIS_TOKEN_COLORS[i],
    strokeColor: AXIS_HEX_COLORS[i],
    decimals,
    lineWidth: 1.5,
  }));
}

function radioSeries(data: RadioTelemetry | null, lossLabel: string): ChartSeries[] {
  const series: ChartSeries[] = [];
  if (data?.rssiDbm) series.push({ id: "rssi", label: "RSSI", unit: "dBm", color: "assign-left", strokeColor: TELEMETRY_SERIES_COLORS[0], decimals: 0, samples: data.rssiDbm, lineWidth: 2 });
  if (data?.lossPct) series.push({ id: "loss", label: lossLabel, unit: "%", color: "warning", strokeColor: TELEMETRY_SERIES_COLORS[1], scale: "right", dash: [5, 4], samples: data.lossPct, lineWidth: 1.5 });
  return series;
}

function cloneVector(data: VectorTelemetry | undefined): VectorTelemetry | undefined {
  if (!data) return undefined;
  return { x: data.x.slice(), y: data.y.slice(), z: data.z.slice() };
}

/** Captures an immutable snapshot of live telemetry arrays when pausing the scope. */
export function cloneTrackerTelemetry(frame: TrackerTelemetry | null): TrackerTelemetry | null {
  if (!frame) return null;
  const counters = getRadioPacketCounters(frame);
  const cloned: TrackerTelemetry & TelemetryWithPacketCounters = {
    ...frame,
    rssiDbm: frame.rssiDbm?.slice(),
    lossPct: frame.lossPct?.slice(),
    ...(counters ? { radioPacketCounters: counters.slice() } : {}),
    rotationDeg: cloneVector(frame.rotationDeg),
    rawRotationDeg: cloneVector(frame.rawRotationDeg),
    adjustedRotationDeg: cloneVector(frame.adjustedRotationDeg),
    accelerationMps2: cloneVector(frame.accelerationMps2),
    rawAccelerationMps2: cloneVector(frame.rawAccelerationMps2),
    linearAccelerationMps2: cloneVector(frame.linearAccelerationMps2),
  };
  return cloned;
}

function cloneDongleTelemetry(frame: DongleTelemetry | null): DongleTelemetry | null {
  if (!frame) return null;
  return {
    ...frame,
    rssiDbm: frame.rssiDbm?.slice(),
    lossPct: frame.lossPct?.slice(),
    gapLanes: frame.gapLanes.map((lane) => ({ ...lane, events: lane.events.slice() })),
    trackers: frame.trackers?.map((trk) => ({
      ...trk,
      rssiAvg: trk.rssiAvg.slice(),
      rssiMin: trk.rssiMin.slice(),
      rssiMax: trk.rssiMax.slice(),
      lossPct: trk.lossPct.slice(),
    })),
  };
}

function memoVectorSeries(unit: string, decimals = 2) {
  let prev: VectorTelemetry | undefined;
  let cached: ChartSeries[] = [];
  return (data: VectorTelemetry | undefined): ChartSeries[] => {
    if (data === prev) return cached;
    prev = data;
    cached = vectorSeries(data, unit, decimals);
    return cached;
  };
}

function memoRadioSeries() {
  let prevRssi: RadioTelemetry["rssiDbm"];
  let prevLoss: RadioTelemetry["lossPct"];
  let prevLabel = "";
  let cached: ChartSeries[] = [];
  return (data: RadioTelemetry | null, lossLabel: string): ChartSeries[] => {
    const rssi = data?.rssiDbm;
    const loss = data?.lossPct;
    if (rssi === prevRssi && loss === prevLoss && lossLabel === prevLabel) return cached;
    prevRssi = rssi;
    prevLoss = loss;
    prevLabel = lossLabel;
    cached = radioSeries(data, lossLabel);
    return cached;
  };
}

/** Coordinates a shared crosshair across stacked charts without stale leave races. */
export function createSharedCursor() {
  const cursor = signal<number | null>(null);
  let owner: string | null = null;
  return {
    value: () => cursor(),
    bind: (id: string) => (fraction: number | null) => {
      if (fraction !== null) {
        owner = id;
        cursor.set(fraction);
      } else if (owner === id) {
        owner = null;
        cursor.set(null);
      }
    },
  };
}

interface RadioSnapshot extends RadioTelemetry {
  readonly endMs: number | null;
  readonly packetCounters?: readonly RadioPacketCounterSample[];
}

function captureRadioSnapshot(frame: TrackerTelemetry | null): RadioSnapshot | null {
  if (!frame) return null;
  return {
    endMs: frame.endMs,
    rssiDbm: frame.rssiDbm,
    lossPct: frame.lossPct,
    packetCounters: getRadioPacketCounters(frame),
  };
}

function cloneRadioSnapshot(snapshot: RadioSnapshot | null): RadioSnapshot | null {
  if (!snapshot) return null;
  return {
    endMs: snapshot.endMs,
    rssiDbm: snapshot.rssiDbm?.slice(),
    lossPct: snapshot.lossPct?.slice(),
    packetCounters: snapshot.packetCounters?.slice(),
  };
}

/** Stacked real-time oscilloscope charts matching upstream TrackerImuGraphs. */
export function TrackerDiagnosticScopes(props: TrackerScopeProps) {
  const sharedCursor = createSharedCursor();
  const paused = signal(false);
  const frozen = signal<TrackerTelemetry | null>(null);
  const frozenRadio = signal<RadioSnapshot | null>(null);
  const liveRadio = signal<RadioSnapshot | null>(null);
  const localRadioWindow = signal(60);
  const activeFrame = () => (paused() ? frozen() : props.frame);
  const effectiveRadioWindow = () => clampRadioWindowSec(props.radioWindowSec ?? localRadioWindow());

  effect(() => {
    const frame = props.frame;
    if (paused()) return;
    const prev = untracked(liveRadio);
    if (!frame) {
      if (prev !== null) liveRadio.set(null);
      return;
    }
    const prevEnd = prev?.endMs ?? null;
    const hadRadioData = Boolean(prev?.rssiDbm?.length || prev?.lossPct?.length);
    const hasRadioData = Boolean(frame.rssiDbm?.length || frame.lossPct?.length);
    if (
      prev === null
      || prevEnd === null
      || frame.endMs < prevEnd
      || frame.endMs - prevEnd >= RADIO_REFRESH_THROTTLE_MS
      || (!hadRadioData && hasRadioData)
    ) {
      liveRadio.set(captureRadioSnapshot(frame));
    }
  });
  const activeRadio = () => (paused() ? frozenRadio() : liveRadio());

  const handleRadioWindowChange = (rawValue: number | readonly [number, number]) => {
    const numeric = Array.isArray(rawValue) ? rawValue[0] : rawValue;
    if (typeof numeric !== "number" || !Number.isFinite(numeric)) return;
    const next = clampRadioWindowSec(numeric);
    if (props.onRadioWindowChange) props.onRadioWindowChange(next);
    else localRadioWindow.set(next);
  };
  const handleRadioWindowCommit = (rawValue: number | readonly [number, number]) => {
    const numeric = Array.isArray(rawValue) ? rawValue[0] : rawValue;
    if (typeof numeric !== "number" || !Number.isFinite(numeric)) return;
    const next = clampRadioWindowSec(numeric);
    if (props.onRadioWindowCommit) props.onRadioWindowCommit(next);
    else if (props.onRadioWindowChange) props.onRadioWindowChange(next);
    else localRadioWindow.set(next);
  };

  const togglePause = () => {
    if (paused()) {
      paused.set(false);
      frozen.set(null);
      frozenRadio.set(null);
    } else {
      frozen.set(cloneTrackerTelemetry(props.frame));
      frozenRadio.set(cloneRadioSnapshot(liveRadio() ?? captureRadioSnapshot(props.frame)));
      paused.set(true);
    }
  };

  const rawAccelCache = memoVectorSeries("m/s²", 2);
  const linearAccelCache = memoVectorSeries("m/s²", 2);
  const rawRotationCache = memoVectorSeries("°", 1);
  const adjustedRotationCache = memoVectorSeries("°", 1);
  const radioCache = memoRadioSeries();

  const rawAccel = computed(() =>
    rawAccelCache(activeFrame()?.rawAccelerationMps2 ?? activeFrame()?.accelerationMps2),
  );
  const linearAccel = computed(() => linearAccelCache(activeFrame()?.linearAccelerationMps2));
  const rawRotation = computed(() => rawRotationCache(activeFrame()?.rawRotationDeg));
  const adjustedRotation = computed(() =>
    adjustedRotationCache(activeFrame()?.adjustedRotationDeg ?? activeFrame()?.rotationDeg),
  );
  const radio = computed(() => radioCache(activeRadio(), props.t("charts-series_loss")));
  const radioAverages = computed<readonly ChartAverageItem[]>(() => {
    const snap = activeRadio();
    const end = snap?.endMs ?? null;
    if (end === null || !snap) return [];
    const start = end - effectiveRadioWindow() * 1000;
    const out: ChartAverageItem[] = [];
    if (snap.rssiDbm) {
      out.push({
        id: "rssi",
        label: "RSSI",
        unit: "dBm",
        color: "assign-left",
        strokeColor: TELEMETRY_SERIES_COLORS[0],
        value: windowAverage(snap.rssiDbm, start, end),
        decimals: 1,
      });
    }
    if (snap.lossPct) {
      out.push({
        id: "loss",
        label: props.t("charts-series_loss"),
        unit: "%",
        color: "warning",
        strokeColor: TELEMETRY_SERIES_COLORS[1],
        value: windowPacketLossAverage(snap.lossPct, snap.packetCounters, start, end),
        decimals: 2,
      });
    }
    return out;
  });
  const emptyLabel = () => !props.available ? props.t("charts-telemetry_unavailable")
    : activeFrame() === null ? props.t("charts-telemetry_waiting") : undefined;

  return (
    <View class="min-w-0 gap-3">
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <CardTitle>{props.t("tracker-settings-imu_graphs-title")}</CardTitle>
        <If when={props.available}>
          <View class="flex-row items-center gap-2">
            <ChartWindowPicker windowSec={props.windowSec} onChange={props.onWindowChange} t={props.t} />
            <IconButton
              size="sm"
              class="rounded-full"
              icon={paused() ? "play" : "pause"}
              accessibilityLabel={props.t(paused() ? "widget-skeleton_visualizer-resume" : "widget-skeleton_visualizer-pause")}
              onPress={togglePause}
            />
          </View>
        </If>
      </View>
      <View class="gap-3">
        <TimeSeriesChart
          title={props.t("tracker-settings-imu_graphs-raw_accel")}
          series={rawAccel()}
          leftUnit=" m/s²"
          headerLegend
          heightClass="h-44"
          endMs={activeFrame()?.endMs ?? null}
          windowSec={props.windowSec}
          cursor={sharedCursor.value()}
          onCursorChange={sharedCursor.bind("rawAccel")}
          emptyLabel={emptyLabel()}
          t={props.t}
        />
        <TimeSeriesChart
          title={props.t("tracker-settings-imu_graphs-linear_accel")}
          series={linearAccel()}
          leftUnit=" m/s²"
          headerLegend
          heightClass="h-44"
          endMs={activeFrame()?.endMs ?? null}
          windowSec={props.windowSec}
          cursor={sharedCursor.value()}
          onCursorChange={sharedCursor.bind("linearAccel")}
          emptyLabel={emptyLabel()}
          t={props.t}
        />
        <TimeSeriesChart
          title={props.t("tracker-settings-imu_graphs-raw_rotation")}
          series={rawRotation()}
          bounds={ROTATION_BOUNDS}
          leftUnit="°"
          headerLegend
          heightClass="h-44"
          endMs={activeFrame()?.endMs ?? null}
          windowSec={props.windowSec}
          cursor={sharedCursor.value()}
          onCursorChange={sharedCursor.bind("rawRotation")}
          emptyLabel={emptyLabel()}
          t={props.t}
        />
        <TimeSeriesChart
          title={props.t("tracker-settings-imu_graphs-rotation")}
          series={adjustedRotation()}
          bounds={ROTATION_BOUNDS}
          leftUnit="°"
          headerLegend
          heightClass="h-44"
          endMs={activeFrame()?.endMs ?? null}
          windowSec={props.windowSec}
          cursor={sharedCursor.value()}
          onCursorChange={sharedCursor.bind("adjustedRotation")}
          emptyLabel={emptyLabel()}
          t={props.t}
        />
        <If when={radio().length > 0}>
          <TimeSeriesChart
            title={props.t("charts-radio_rssi_loss")}
            series={radio()}
            bounds={RSSI_BOUNDS}
            rightBounds={LOSS_BOUNDS}
            leftUnit="dBm"
            rightUnit="%"
            headerLegend
            breakOnGap
            subHeader={(
              <View class="flex-col gap-1 sm:flex-row sm:items-center sm:gap-3">
                <View class="flex-row items-center justify-between gap-2 sm:shrink-0">
                  <Text class="text-(length:--type-xs) text-muted-foreground">
                    {props.t("charts-radio_window")}
                  </Text>
                  <Text
                    testID="tracker-radio-window-label"
                    class="w-12 shrink-0 text-right text-(length:--type-xs) font-medium tabular-nums text-foreground"
                  >
                    {formatDurationCompact(effectiveRadioWindow())}
                  </Text>
                </View>
                <Slider
                  testID="tracker-radio-window-slider"
                  class="min-w-0 w-full sm:flex-1"
                  min={RADIO_WINDOW_MIN_SEC}
                  max={RADIO_WINDOW_MAX_SEC}
                  step={RADIO_WINDOW_STEP_SEC}
                  value={effectiveRadioWindow()}
                  accessibilityLabel={props.t("charts-radio_window")}
                  onChange={(event) => handleRadioWindowChange(event.value)}
                  onChangeEnd={(event) => handleRadioWindowCommit(event.value)}
                />
              </View>
            )}
            averages={radioAverages()}
            averageLabel={`${props.t("charts-avg")} (${formatDurationCompact(effectiveRadioWindow())})`}
            heightClass="h-36"
            endMs={activeRadio()?.endMs ?? null}
            windowSec={effectiveRadioWindow()}
            emptyLabel={emptyLabel()}
            t={props.t}
          />
        </If>
      </View>
    </View>
  );
}

/** Multi-tracker dongle radio plots (RSSI + Min/Max + Packet Loss) and per-link gap events. */
export function DongleDiagnosticScopes(props: ScopeProps<DongleTelemetry>) {
  const sharedCursor = createSharedCursor();
  const paused = signal(false);
  const frozen = signal<DongleTelemetry | null>(null);
  const showMinMax = signal(true);
  const pickerOpen = signal(false);
  const hiddenIds = signal<ReadonlySet<string>>(new Set());

  const activeFrame = () => (paused() ? frozen() : props.frame);
  const togglePause = () => {
    if (paused()) {
      paused.set(false);
      frozen.set(null);
    } else {
      frozen.set(cloneDongleTelemetry(props.frame));
      paused.set(true);
    }
  };
  const toggleTracker = (id: string) => {
    hiddenIds.update((prev) => {
      const next = new Set(prev);
      if (!next.delete(id)) next.add(id);
      return next;
    });
  };

  const allTrackers = computed(() => activeFrame()?.trackers ?? []);
  const visibleTrackers = computed(() => allTrackers().filter((item) => !hiddenIds().has(item.id)));

  const rssiBounds = computed<readonly [number, number]>(() => {
    let minVal = -80;
    for (const trk of visibleTrackers()) {
      if (trk.latestRssi != null && trk.latestRssi < minVal) minVal = Math.floor(trk.latestRssi / 20) * 20;
    }
    return [Math.max(-120, minVal), -20];
  });

  const multiSeries = computed<ChartSeries[]>(() => {
    const list = visibleTrackers();
    if (list.length === 0) return radioSeries(activeFrame(), props.t("charts-series_loss"));
    const out: ChartSeries[] = [];
    for (const trk of list) {
      const strokeColor = TELEMETRY_SERIES_COLORS[trk.colorIndex % TELEMETRY_SERIES_COLORS.length];
      out.push({
        id: `${trk.id}:rssi`,
        label: trk.label,
        unit: "dBm",
        color: "assign-left",
        strokeColor,
        samples: trk.rssiAvg,
        decimals: 0,
        lineWidth: 2,
      });
      out.push({
        id: `${trk.id}:loss`,
        label: trk.label,
        unit: "%",
        color: "warning",
        strokeColor,
        scale: "right",
        dash: [5, 4],
        samples: trk.lossPct,
        decimals: 1,
        lineWidth: 1.5,
      });
    }
    return out;
  });

  const multiBands = computed<ChartBand[]>(() => {
    if (!showMinMax()) return [];
    return visibleTrackers().map((trk) => ({
      id: `${trk.id}:band`,
      strokeColor: TELEMETRY_SERIES_COLORS[trk.colorIndex % TELEMETRY_SERIES_COLORS.length],
      min: trk.rssiMin,
      max: trk.rssiMax,
    }));
  });

  const visibleLanes = computed(() =>
    (activeFrame()?.gapLanes ?? NO_LANES).filter((lane) => !hiddenIds().has(lane.id)),
  );

  const cursorTime = computed(() => {
    const end = activeFrame()?.endMs ?? null;
    if (end === null) return null;
    const pos = sharedCursor.value();
    return pos === null ? end : end - (1 - pos) * props.windowSec * 1000;
  });

  const emptyLabel = () => !props.available ? props.t("charts-receiver_unavailable")
    : activeFrame() === null ? props.t("charts-receiver_waiting") : undefined;

  return (
    <View class="min-w-0 gap-2.5">
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <CardTitle>{props.t("dongle-settings-telemetry-title")}</CardTitle>
        <If when={props.available}>
          <View class="flex-row flex-wrap items-center gap-2">
            <If when={allTrackers().length > 0}>
              <Button
                size="sm"
                variant="secondary"
                class="gap-1.5 px-2.5"
                onPress={() => pickerOpen.set(!pickerOpen())}
              >
                <View class="flex-row items-center gap-0.5">
                  <Each of={allTrackers()} key={(item) => item.id}>
                    {(item) => (
                      <View
                        class="size-2 rounded-full"
                        style={{
                          backgroundColor: TELEMETRY_SERIES_COLORS[item().colorIndex % TELEMETRY_SERIES_COLORS.length],
                          opacity: hiddenIds().has(item().id) ? 0.25 : 1,
                        }}
                      />
                    )}
                  </Each>
                </View>
                <Text class="text-(length:--type-xs) font-medium text-foreground">
                  {visibleTrackers().length} / {allTrackers().length}
                </Text>
                <Icon name={pickerOpen() ? "chevron-up" : "chevron-down"} size={12} tone="muted-foreground" />
              </Button>
            </If>
            <Switch
              checked={showMinMax()}
              onChange={(event) => showMinMax.set(event.checked)}
              label={props.t("charts-min_max")}
            />
            <ChartWindowPicker windowSec={props.windowSec} onChange={props.onWindowChange} extended t={props.t} />
            <IconButton
              size="sm"
              class="rounded-full"
              icon={paused() ? "play" : "pause"}
              accessibilityLabel={props.t(paused() ? "widget-skeleton_visualizer-resume" : "widget-skeleton_visualizer-pause")}
              onPress={togglePause}
            />
          </View>
        </If>
      </View>

      <If when={pickerOpen() && allTrackers().length > 0}>
        <Card class="gap-1.5 p-2.5">
          <View class="flex-row flex-wrap gap-1.5">
            <Each of={allTrackers()} key={(item) => item.id}>
              {(item) => {
                const visible = () => !hiddenIds().has(item().id);
                return (
                  <Button
                    size="sm"
                    variant={visible() ? "secondary" : "ghost"}
                    class="gap-1.5 px-2"
                    onPress={() => toggleTracker(item().id)}
                  >
                    <View
                      class="size-2.5 rounded-full"
                      style={{
                        backgroundColor: TELEMETRY_SERIES_COLORS[item().colorIndex % TELEMETRY_SERIES_COLORS.length],
                        opacity: visible() ? 1 : 0.25,
                      }}
                    />
                    <Text class="text-(length:--type-xs) text-foreground">{item().label}</Text>
                    <If when={item().latestRssi != null}>
                      <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">{item().latestRssi} dBm</Text>
                    </If>
                  </Button>
                );
              }}
            </Each>
          </View>
        </Card>
      </If>

      <View class="gap-1">
        <View class="flex-row items-center justify-between px-1">
          <Text class="text-(length:--type-xs) font-medium text-muted-foreground">— RSSI · dBm</Text>
          <Text class="text-(length:--type-xs) font-medium text-muted-foreground">··· {props.t("charts-series_loss")} · %</Text>
        </View>
        <TimeSeriesChart
          title={props.t("charts-radio_rssi_loss")}
          series={multiSeries()}
          bands={multiBands()}
          bounds={rssiBounds()}
          rightBounds={LOSS_BOUNDS}
          leftUnit="dBm"
          rightUnit="%"
          heightClass="h-48"
          hideFooterLegend={visibleTrackers().length > 0}
          endMs={activeFrame()?.endMs ?? null}
          windowSec={props.windowSec}
          cursor={sharedCursor.value()}
          onCursorChange={sharedCursor.bind("radio")}
          emptyLabel={emptyLabel()}
          t={props.t}
        />
      </View>

      <If when={visibleTrackers().length > 0 && cursorTime() !== null}>
        <Card class="gap-1.5 p-3">
          <View class="flex-row items-center border-b border-border pb-1">
            <Text class="min-w-0 flex-1 text-(length:--type-xs) font-medium text-muted-foreground">{props.t("tracker-table-column-name")}</Text>
            <Text class="w-36 text-right text-(length:--type-xs) font-medium text-muted-foreground">RSSI</Text>
            <Text class="w-16 text-right text-(length:--type-xs) font-medium text-muted-foreground">{props.t("charts-series_loss")}</Text>
            <Text class="w-16 text-right text-(length:--type-xs) font-medium text-muted-foreground">{props.t("charts-column_gap")}</Text>
          </View>
          <Each of={visibleTrackers()} key={(item) => item.id}>
            {(item) => {
              const readout = computed(() => {
                const at = cursorTime();
                const endMs = activeFrame()?.endMs ?? null;
                if (at === null || endMs === null) return { rssi: "—", loss: "—", gap: "—" };
                const startMs = endMs - props.windowSec * 1000;
                const avg = sampleAt(item().rssiAvg, startMs, endMs, at);
                const min = sampleAt(item().rssiMin, startMs, endMs, at);
                const max = sampleAt(item().rssiMax, startMs, endMs, at);
                const loss = sampleAt(item().lossPct, startMs, endMs, at);
                const lane = visibleLanes().find((l) => l.id === item().id);
                const gapEvent = lane?.events.find((e) => Math.abs(e.endMs - at) <= 300 || (at >= e.endMs - e.durationMs && at <= e.endMs));
                const rssiText = avg === null ? "—"
                  : (showMinMax() && min !== null && max !== null)
                    ? `${Math.round(avg)}dBm (${Math.round(min)}/${Math.round(max)})`
                    : `${Math.round(avg)}dBm`;
                return {
                  rssi: rssiText,
                  loss: loss === null ? "—" : `${loss.toFixed(1)}%`,
                  gap: gapEvent ? `${Math.round(gapEvent.durationMs)}ms` : "—",
                };
              });
              return (
                <View class="flex-row items-center py-0.5">
                  <View class="min-w-0 flex-1 flex-row items-center gap-1.5">
                    <View
                      class="size-2 shrink-0 rounded-full"
                      style={{ backgroundColor: TELEMETRY_SERIES_COLORS[item().colorIndex % TELEMETRY_SERIES_COLORS.length] }}
                    />
                    <Text class="min-w-0 flex-1 truncate text-(length:--type-xs) text-foreground">{item().label}</Text>
                  </View>
                  <Text class="w-36 text-right text-(length:--type-xs) tabular-nums text-foreground">{readout().rssi}</Text>
                  <Text class="w-16 text-right text-(length:--type-xs) tabular-nums text-warning">{readout().loss}</Text>
                  <Text class="w-16 text-right text-(length:--type-xs) tabular-nums text-muted-foreground">{readout().gap}</Text>
                </View>
              );
            }}
          </Each>
        </Card>
      </If>

      <GapEventsChart
        title={props.t("dongle-settings-telemetry-chart_gaps")}
        lanes={visibleLanes()}
        endMs={activeFrame()?.endMs ?? null}
        windowSec={props.windowSec}
        cursor={sharedCursor.value()}
        onCursorChange={sharedCursor.bind("gaps")}
        emptyLabel={emptyLabel()}
        t={props.t}
      />
    </View>
  );
}
