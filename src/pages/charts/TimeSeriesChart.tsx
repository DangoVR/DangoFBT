import { Canvas, colorScheme, computed, effect, signal, Text, token, View, type JSX } from "nsh";
import type { Translate } from "../../store";
import { telemetryStrokes } from "../../themes/presets";
import { Card, CardTitle, Tabs } from "../../ui";
import { latestSampleValue, minMaxBuckets, sampleAt, type ChartSample } from "./samples";

export type ChartWindow = 10 | 30 | 60 | 120 | 300;
type WindowValue = "10" | "30" | "60" | "120" | "300";
type ChartColor = "destructive" | "success" | "assign-left" | "warning";
export type ChartBounds = readonly [min: number, max: number];

export interface ChartBand {
  readonly id: string;
  readonly strokeColor: string;
  readonly min: readonly ChartSample[];
  readonly max: readonly ChartSample[];
}

export interface ChartSeries {
  readonly id: string;
  readonly label: string;
  readonly unit: string;
  readonly color: ChartColor;
  /** Optional explicit palette stroke color from `themes/presets.ts`. */
  readonly strokeColor?: string;
  readonly samples: readonly ChartSample[];
  readonly decimals?: number;
  readonly scale?: "right";
  readonly dash?: readonly number[];
  readonly lineWidth?: number;
}

export interface ChartAverageItem {
  readonly id: string;
  readonly label: string;
  readonly unit: string;
  readonly color: ChartColor;
  readonly strokeColor?: string;
  readonly value: number | null;
  readonly decimals?: number;
}

export interface TimeSeriesChartProps {
  title: string;
  series: readonly ChartSeries[];
  bands?: readonly ChartBand[];
  /** Live edge in the same monotonic milliseconds as the samples. */
  endMs: number | null;
  /** When omitted, the chart owns its 30-second window and shows a picker. */
  windowSec?: number;
  onWindowChange?: (window: ChartWindow) => void;
  /** Optional custom controls rendered in the chart header (e.g. a custom window slider). */
  headerControls?: JSX.Element;
  /** Optional dedicated sub-header row rendered below the title/legend and above the plot. */
  subHeader?: JSX.Element;
  /** Optional window averages rendered as a compact second footer row under the live readout. */
  averages?: readonly ChartAverageItem[];
  averageLabel?: string;
  /** When true, a trailing `null` gap marker shows `—` for live "Now" instead of scanning backward. */
  breakOnGap?: boolean;
  /** Cursor as a fraction of the shared time window, from oldest (0) to newest (1). */
  cursor?: number | null;
  onCursorChange?: (fraction: number | null) => void;
  /** A missing bound uses a zero-centered scale fitted to the visible data. */
  bounds?: ChartBounds;
  rightBounds?: ChartBounds;
  leftUnit?: string;
  rightUnit?: string;
  heightClass?: string;
  /** Show compact dot legend in top-right header (matching upstream IMU graphs). */
  headerLegend?: boolean;
  /** Hide default bottom legend when parent renders a custom table tooltip. */
  hideFooterLegend?: boolean;
  emptyLabel?: string;
  appearance?: "light" | "dark";
  t?: Translate;
}

type Trace = { series: ChartSeries; points: readonly ChartSample[] };

function fitBounds(traces: readonly Trace[], right: boolean): ChartBounds {
  let magnitude = 1;
  for (const trace of traces) {
    if ((trace.series.scale === "right") !== right) continue;
    for (const point of trace.points) {
      const value = point[1];
      if (value !== null && Number.isFinite(value)) magnitude = Math.max(magnitude, Math.abs(value));
    }
  }
  const step = 10 ** Math.floor(Math.log10(magnitude));
  const limit = Math.max(2, Math.ceil(magnitude / step) * step);
  return [-limit, limit];
}

const TRACKER_WINDOW_OPTIONS: readonly { value: WindowValue; label: string }[] = [
  { value: "10", label: "10s" },
  { value: "30", label: "30s" },
  { value: "60", label: "1m" },
];

const DONGLE_WINDOW_OPTIONS: readonly { value: WindowValue; label: string }[] = [
  { value: "10", label: "10s" },
  { value: "30", label: "30s" },
  { value: "60", label: "1m" },
  { value: "120", label: "2m" },
  { value: "300", label: "5m" },
];

function parseWindowValue(value: WindowValue): ChartWindow {
  switch (value) {
    case "10": return 10;
    case "30": return 30;
    case "60": return 60;
    case "120": return 120;
    case "300": return 300;
  }
}

/** One selector may control several synchronized time plots. */
export function ChartWindowPicker(props: {
  windowSec: ChartWindow;
  onChange: (window: ChartWindow) => void;
  extended?: boolean;
  t?: Translate;
}) {
  return (
    <Tabs<WindowValue>
      class="self-start"
      size="sm"
      accessibilityLabel={props.t ? props.t("charts-history_window") : "History window"}
      options={props.extended ? DONGLE_WINDOW_OPTIONS : TRACKER_WINDOW_OPTIONS}
      value={`${props.windowSec}` as WindowValue}
      onChange={(event) => props.onChange(parseWindowValue(event.value))}
    />
  );
}

function tick(value: number, unit?: string): string {
  const num = Math.abs(value) >= 1000 ? value.toPrecision(2) : String(Number(value.toFixed(1)));
  return unit ? `${num}${unit}` : num;
}

export function formatDurationCompact(seconds: number): string {
  const total = Math.max(0, Math.round(seconds));
  if (total < 60) return `${total}s`;
  const mins = Math.floor(total / 60);
  const secs = total % 60;
  return secs === 0 ? `${mins}m` : `${mins}m ${secs}s`;
}

export function formatTimeTick(secondsAgo: number): string {
  if (secondsAgo <= 0) return "Now";
  const total = Math.round(secondsAgo);
  if (total >= 60) {
    const mins = Math.floor(total / 60);
    const secs = total % 60;
    return secs === 0 ? `-${mins}m` : `-${mins}m${secs}s`;
  }
  return `-${total}s`;
}

/** Native vector drawing uses logical points and is replayed at the display's resolution. */
export function TimeSeriesChart(props: TimeSeriesChartProps) {
  const localWindow = signal<ChartWindow>(30);
  const localCursor = signal<number | null>(null);
  const widthPt = signal(0);
  const liveReadoutEndMs = signal<number | null>(null);
  effect(() => {
    const end = props.endMs;
    const prev = liveReadoutEndMs();
    if (end === null || prev === null || end < prev || end - prev >= 100) {
      liveReadoutEndMs.set(end);
    }
  });
  const windowSec = () => props.windowSec ?? localWindow();
  const cursor = () => props.cursor === undefined ? localCursor() : props.cursor;
  const startMs = () => (props.endMs ?? 0) - windowSec() * 1000;
  const cursorTime = () => cursor() === null || props.endMs === null
    ? null : startMs() + cursor()! * windowSec() * 1000;
  let pointerInside = false;
  const setCursor = (fraction: number | null) => {
    const next = fraction === null ? null : Math.max(0, Math.min(1, fraction));
    if (props.onCursorChange) props.onCursorChange(next);
    else localCursor.set(next);
  };
  const setFromX = (x: number) => {
    const width = widthPt();
    if (width > 0 && hasSamples()) {
      pointerInside = true;
      setCursor(x / width);
    }
  };
  const traces = computed(() => {
    const end = props.endMs;
    const start = startMs();
    const buckets = Math.max(1, Math.min(200, Math.floor(widthPt() / 3)));
    return props.series.map((series) => ({
      series,
      points: end === null ? [] : minMaxBuckets(series.samples, start, end, buckets),
    }));
  });
  const bands = computed(() => {
    const end = props.endMs;
    const start = startMs();
    const buckets = Math.max(1, Math.min(250, Math.floor(widthPt() / 2)));
    return (props.bands ?? []).map((band) => ({
      band,
      minPts: end === null ? [] : minMaxBuckets(band.min, start, end, buckets),
      maxPts: end === null ? [] : minMaxBuckets(band.max, start, end, buckets),
    }));
  });
  const hasSamples = computed(() => traces().some((trace) => trace.points.length > 0));
  const bounds = computed(() => props.bounds ?? fitBounds(traces(), false));
  const rightBounds = computed(() => props.rightBounds ??
    (props.series.some((series) => series.scale === "right") ? fitBounds(traces(), true) : null));
  const plotHeight = () => props.heightClass ?? "h-40";

  return (
    <Card class="min-w-0 gap-2">
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <CardTitle class="text-(length:--type-sm) font-semibold">{props.title}</CardTitle>
        <View class="flex-row items-center gap-3">
          <If when={props.headerLegend}>
            <View class="flex-row items-center gap-2.5">
              <Each of={props.series} key={(series) => series.id}>
                {(series) => (
                  <View class="flex-row items-center gap-1">
                    <View
                      class="size-2 rounded-full"
                      style={{ backgroundColor: series().strokeColor ?? token(series().color) }}
                    />
                    <Text class="text-(length:--type-xs) font-medium text-muted-foreground">{series().label}</Text>
                  </View>
                )}
              </Each>
            </View>
          </If>
          {props.headerControls}
          <If when={!props.headerControls && !props.subHeader && (props.windowSec === undefined || props.onWindowChange !== undefined)}>
            <ChartWindowPicker windowSec={(props.windowSec ?? localWindow()) as ChartWindow} onChange={(next) => {
              if (props.onWindowChange) props.onWindowChange(next);
              else localWindow.set(next);
            }} t={props.t} />
          </If>
        </View>
      </View>
      {props.subHeader}
      <View class="flex-row gap-1.5">
        <View class={`${plotHeight()} w-14 items-end justify-between`}>
          <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">{tick(bounds()[1], props.leftUnit)}</Text>
          <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">{tick((bounds()[0] + bounds()[1]) / 2, props.leftUnit)}</Text>
          <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">{tick(bounds()[0], props.leftUnit)}</Text>
        </View>
        <View class="min-w-0 flex-1 gap-1">
          <Canvas
            class={`${plotHeight()} rounded-md bg-muted focus-visible:ring-2 focus-visible:ring-ring`}
            accessibilityLabel={`${props.title} history. Use the arrow keys to inspect values.`}
            focusable={hasSamples()}
            captureKeys={["left", "right", "home", "end", "escape"]}
            onLayout={(event) => {
              const next = event.bounds.size.width;
              if (next !== widthPt()) widthPt.set(next);
            }}
            onMouseMove={(event) => setFromX(event.position.x)}
            onMouseLeave={() => {
              if (!pointerInside) return;
              pointerInside = false;
              setCursor(null);
            }}
            onTouchEnd={(event) => setFromX(event.locationX)}
            onKeyDown={(event) => {
              const step = 1 / Math.max(1, windowSec());
              switch (event.key) {
                case "ArrowLeft": setCursor((cursor() ?? 1) - step); break;
                case "ArrowRight": setCursor((cursor() ?? 1) + step); break;
                case "Home": setCursor(0); break;
                case "End": setCursor(1); break;
                case "Escape": setCursor(null); break;
              }
            }}
            draw={(cx, size) => {
              const end = props.endMs;
              const start = startMs();
              const pixelsPerMs = size.width / (windowSec() * 1000);
              const strokes = telemetryStrokes(props.appearance ?? colorScheme());
              cx.strokeStyle = strokes.grid;
              cx.lineWidth = 1;
              cx.beginPath();
              for (let i = 1; i < 4; i++) {
                const row = i * size.height / 4;
                cx.moveTo(0, row);
                cx.lineTo(size.width, row);
              }
              cx.stroke();
              if (end === null) return;
              cx.save();
              cx.beginPath();
              cx.rect(0, 0, size.width, size.height);
              cx.clip();
              const leftRange = bounds();
              for (const entry of bands()) {
                const count = Math.min(entry.minPts.length, entry.maxPts.length);
                if (count < 2) continue;
                cx.strokeStyle = entry.band.strokeColor;
                cx.globalAlpha = 0.3;
                cx.lineWidth = 1;
                cx.setLineDash([]);
                for (const pts of [entry.minPts, entry.maxPts]) {
                  cx.beginPath();
                  let started = false;
                  for (const point of pts) {
                    const value = point[1];
                    if (value === null || !Number.isFinite(value)) { started = false; continue; }
                    const px = (point[0] - start) * pixelsPerMs;
                    const py = (leftRange[1] - value) / (leftRange[1] - leftRange[0]) * size.height;
                    if (!started) { cx.moveTo(px, py); started = true; }
                    else cx.lineTo(px, py);
                  }
                  cx.stroke();
                }
                cx.globalAlpha = 1;
              }
              for (const trace of traces()) {
                const range = (trace.series.scale === "right" ? rightBounds() : leftRange) ?? leftRange;
                const paint = trace.series.strokeColor ?? token(trace.series.color);
                cx.strokeStyle = paint;
                cx.lineWidth = trace.series.lineWidth ?? 1.5;
                cx.setLineDash(trace.series.dash ? [...trace.series.dash] : []);
                cx.beginPath();
                let runLength = 0;
                let px = 0;
                let py = 0;
                const finishRun = () => {
                  if (runLength === 1) {
                    cx.moveTo(px + 1, py);
                    cx.arc(px, py, 1, 0, 2 * Math.PI);
                  }
                  runLength = 0;
                };
                for (const point of trace.points) {
                  const value = point[1];
                  if (value === null || !Number.isFinite(value)) {
                    finishRun();
                    continue;
                  }
                  px = (point[0] - start) * pixelsPerMs;
                  py = (range[1] - value) / (range[1] - range[0]) * size.height;
                  if (runLength++ === 0) cx.moveTo(px, py);
                  else cx.lineTo(px, py);
                }
                finishRun();
                cx.stroke();
              }
              const position = cursor();
              if (position !== null && hasSamples()) {
                cx.setLineDash([]);
                cx.strokeStyle = strokes.crosshair;
                cx.lineWidth = 1.5;
                cx.beginPath();
                cx.moveTo(position * size.width, 0);
                cx.lineTo(position * size.width, size.height);
                cx.stroke();
              }
              cx.restore();
            }}
          />
          <View class="flex-row justify-between px-1">
            <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">{formatTimeTick(windowSec() * 0.7)}</Text>
            <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">{formatTimeTick(windowSec() * 0.2)}</Text>
          </View>
        </View>
        <If when={rightBounds()}>
          {(range) => (
            <View class={`${plotHeight()} w-12 justify-between`}>
              <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">{tick(range()[1], props.rightUnit)}</Text>
              <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">{tick((range()[0] + range()[1]) / 2, props.rightUnit)}</Text>
              <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">{tick(range()[0], props.rightUnit)}</Text>
            </View>
          )}
        </If>
      </View>
      <If when={!props.hideFooterLegend}>
        <If when={hasSamples()} else={<Text class="py-1.5 text-(length:--type-xs) text-muted-foreground">{props.emptyLabel ?? (props.t ? props.t("charts-no_samples") : "No samples in this window")}</Text>}>
          <View class="gap-1 rounded-md bg-muted/50 px-2.5 py-1.5">
            <View class="flex-row items-center gap-3">
              <Text class="w-20 shrink-0 text-(length:--type-xs) tabular-nums text-muted-foreground">
                {cursor() === null
                  ? (props.t ? props.t("charts-now") : "Now")
                  : (props.t
                      ? props.t("charts-seconds_ago", { seconds: ((1 - cursor()!) * windowSec()).toFixed(1) })
                      : `${((1 - cursor()!) * windowSec()).toFixed(1)} s ago`)}
              </Text>
              <View class="min-w-0 flex-1 flex-row items-center gap-3">
                <Each of={props.series} key={(series) => series.id}>
                  {(series) => {
                    const value = computed(() => {
                      const entry = series();
                      const activeCursor = cursor();
                      if (activeCursor !== null) {
                        const end = props.endMs;
                        const found = end === null ? null : sampleAt(entry.samples, startMs(), end, cursorTime());
                        return found === null ? "—" : `${found.toFixed(entry.decimals ?? 2)}${entry.unit ? ` ${entry.unit}` : ""}`;
                      }
                      const end = liveReadoutEndMs();
                      const start = (end ?? 0) - windowSec() * 1000;
                      const found = end === null
                        ? null
                        : (props.breakOnGap
                            ? latestSampleValue(entry.samples, start, end)
                            : sampleAt(entry.samples, start, end, null));
                      return found === null ? "—" : `${found.toFixed(entry.decimals ?? 2)}${entry.unit ? ` ${entry.unit}` : ""}`;
                    });
                    return (
                      <View class="min-w-0 flex-1 flex-row items-center gap-1">
                        <View class="size-2 shrink-0 rounded-full" style={{ backgroundColor: series().strokeColor ?? token(series().color) }} />
                        <Text class="min-w-0 truncate text-(length:--type-xs) tabular-nums text-card-foreground">{series().label}: {value()}</Text>
                      </View>
                    );
                  }}
                </Each>
              </View>
            </View>
            <If when={(props.averages?.length ?? 0) > 0}>
              <View testID="chart-window-averages" class="flex-row items-center gap-3 border-t border-border/50 pt-1">
                <Text class="w-20 shrink-0 truncate text-(length:--type-xs) tabular-nums text-muted-foreground">
                  {props.averageLabel ?? (props.t ? props.t("charts-avg") : "Avg")}
                </Text>
                <View class="min-w-0 flex-1 flex-row items-center gap-3">
                  <Each of={props.averages ?? []} key={(item) => item.id}>
                    {(item) => {
                      const formatted = computed(() => {
                        const entry = item();
                        if (entry.value === null || !Number.isFinite(entry.value)) return "—";
                        return `${entry.value.toFixed(entry.decimals ?? 2)}${entry.unit ? ` ${entry.unit}` : ""}`;
                      });
                      return (
                        <View class="min-w-0 flex-1 flex-row items-center gap-1">
                          <View class="size-2 shrink-0 rounded-full opacity-75" style={{ backgroundColor: item().strokeColor ?? token(item().color) }} />
                          <Text class="min-w-0 truncate text-(length:--type-xs) tabular-nums text-muted-foreground">{item().label}: {formatted()}</Text>
                        </View>
                      );
                    }}
                  </Each>
                </View>
              </View>
            </If>
          </View>
        </If>
      </If>
    </Card>
  );
}
