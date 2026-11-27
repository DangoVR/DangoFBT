import { Canvas, computed, signal, Text, token, View } from "nsh";
import type { Translate } from "../../store";
import { Card, CardTitle, Tabs } from "../../ui";
import { minMaxBuckets, sampleAt, type ChartSample } from "./samples";

export type ChartWindow = 10 | 30 | 60;
type WindowValue = "10" | "30" | "60";
type ChartColor = "destructive" | "success" | "assign-left" | "warning";
export type ChartBounds = readonly [min: number, max: number];

export interface ChartSeries {
  readonly id: string;
  readonly label: string;
  readonly unit: string;
  readonly color: ChartColor;
  readonly samples: readonly ChartSample[];
  readonly decimals?: number;
  readonly scale?: "right";
  readonly dash?: readonly number[];
}

export interface TimeSeriesChartProps {
  title: string;
  series: readonly ChartSeries[];
  /** Live edge in the same monotonic milliseconds as the samples. */
  endMs: number | null;
  /** When omitted, the chart owns its 30-second window and shows a picker. */
  windowSec?: ChartWindow;
  onWindowChange?: (window: ChartWindow) => void;
  /** Cursor as a fraction of the shared time window, from oldest (0) to newest (1). */
  cursor?: number | null;
  onCursorChange?: (fraction: number | null) => void;
  /** A missing bound uses a zero-centered scale fitted to the visible data. */
  bounds?: ChartBounds;
  rightBounds?: ChartBounds;
  emptyLabel?: string;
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
  const limit = Math.ceil(magnitude / step) * step;
  return [-limit, limit];
}

const WINDOW_OPTIONS: readonly { value: WindowValue; label: string }[] = [
  { value: "10", label: "10 s" }, { value: "30", label: "30 s" }, { value: "60", label: "60 s" },
];

/** One selector may control several synchronized time plots. */
export function ChartWindowPicker(props: { windowSec: ChartWindow; onChange: (window: ChartWindow) => void; t?: Translate }) {
  return (
    <Tabs<WindowValue>
      class="self-start"
      size="sm"
      accessibilityLabel={props.t ? props.t("charts-history_window") : "History window"}
      options={WINDOW_OPTIONS}
      value={`${props.windowSec}`}
      onChange={(event) => props.onChange(event.value === "10" ? 10 : event.value === "30" ? 30 : 60)}
    />
  );
}

function tick(value: number): string {
  return Math.abs(value) >= 1000 ? value.toPrecision(2) : String(Number(value.toFixed(1)));
}

/** Native vector drawing uses logical points and is replayed at the display's resolution. */
export function TimeSeriesChart(props: TimeSeriesChartProps) {
  const localWindow = signal<ChartWindow>(30);
  const localCursor = signal<number | null>(null);
  const widthPt = signal(0);
  const windowSec = () => props.windowSec ?? localWindow();
  const cursor = () => props.cursor === undefined ? localCursor() : props.cursor;
  const startMs = () => (props.endMs ?? 0) - windowSec() * 1000;
  const cursorTime = () => cursor() === null || props.endMs === null
    ? null : startMs() + cursor()! * windowSec() * 1000;
  const setCursor = (fraction: number | null) => {
    const next = fraction === null ? null : Math.max(0, Math.min(1, fraction));
    if (props.onCursorChange) props.onCursorChange(next);
    else localCursor.set(next);
  };
  const setFromX = (x: number) => {
    const width = widthPt();
    if (width > 0 && hasSamples()) setCursor(x / width);
  };
  const traces = computed(() => {
    const end = props.endMs;
    const start = startMs();
    const buckets = Math.max(1, Math.min(400, Math.floor(widthPt() / 2)));
    return props.series.map((series) => ({
      series,
      points: end === null ? [] : minMaxBuckets(series.samples, start, end, buckets),
    }));
  });
  const hasSamples = computed(() => traces().some((trace) => trace.points.length > 0));
  const bounds = computed(() => props.bounds ?? fitBounds(traces(), false));
  const rightBounds = computed(() => props.rightBounds ??
    (props.series.some((series) => series.scale === "right") ? fitBounds(traces(), true) : null));

  return (
    <Card class="min-w-0 gap-2">
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <CardTitle>{props.title}</CardTitle>
        <If when={props.windowSec === undefined || props.onWindowChange !== undefined}>
          <ChartWindowPicker windowSec={windowSec()} onChange={(next) => {
            if (props.onWindowChange) props.onWindowChange(next);
            else localWindow.set(next);
          }} />
        </If>
      </View>
      <View class="flex-row gap-1">
        <View class="h-32 w-12 items-end justify-between">
          <Text class="text-sm tabular-nums text-muted-foreground">{tick(bounds()[1])}</Text>
          <Text class="text-sm tabular-nums text-muted-foreground">{tick((bounds()[0] + bounds()[1]) / 2)}</Text>
          <Text class="text-sm tabular-nums text-muted-foreground">{tick(bounds()[0])}</Text>
        </View>
        <View class="min-w-0 flex-1 gap-1">
          <Canvas
            class="h-32 bg-muted focus-visible:ring-2 focus-visible:ring-ring"
            accessibilityLabel={`${props.title} history. Use the arrow keys to inspect values.`}
            focusable={hasSamples()}
            captureKeys={["left", "right", "home", "end", "escape"]}
            onLayout={(event) => widthPt.set(event.bounds.size.width)}
            onMouseMove={(event) => setFromX(event.position.x)}
            onMouseLeave={() => setCursor(null)}
            onTouchEnd={(event) => setFromX(event.locationX)}
            onKeyDown={(event) => {
              const step = 1 / windowSec();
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
              cx.strokeStyle = token("border");
              cx.lineWidth = 1;
              cx.beginPath();
              for (let i = 0; i <= 4; i++) {
                const col = i * size.width / 4;
                const row = i * size.height / 4;
                cx.moveTo(col, 0);
                cx.lineTo(col, size.height);
                cx.moveTo(0, row);
                cx.lineTo(size.width, row);
              }
              cx.stroke();
              if (end === null) return;
              cx.save();
              cx.beginPath();
              cx.rect(0, 0, size.width, size.height);
              cx.clip();
              for (const trace of traces()) {
                const range = (trace.series.scale === "right" ? rightBounds() : bounds()) ?? bounds();
                const paint = token(trace.series.color);
                cx.strokeStyle = paint;
                cx.lineWidth = 1.5;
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
                cx.strokeStyle = token("ring");
                cx.lineWidth = 1;
                cx.beginPath();
                cx.moveTo(position * size.width, 0);
                cx.lineTo(position * size.width, size.height);
                cx.stroke();
              }
              cx.restore();
            }}
          />
          <View class="flex-row justify-between">
            <Text class="text-sm tabular-nums text-muted-foreground">−{windowSec()} s</Text>
            <Text class="text-sm tabular-nums text-muted-foreground">−{windowSec() / 2} s</Text>
            <Text class="text-sm text-muted-foreground">{props.t ? props.t("charts-now") : "Now"}</Text>
          </View>
        </View>
        <View class="h-32 w-12 justify-between">
          <If when={rightBounds()}>
            {(range) => <>
              <Text class="text-sm tabular-nums text-muted-foreground">{tick(range()[1])}</Text>
              <Text class="text-sm tabular-nums text-muted-foreground">{tick((range()[0] + range()[1]) / 2)}</Text>
              <Text class="text-sm tabular-nums text-muted-foreground">{tick(range()[0])}</Text>
            </>}
          </If>
        </View>
      </View>
      <If when={hasSamples()} else={<Text class="text-muted-foreground">{props.emptyLabel ?? (props.t ? props.t("charts-no_samples") : "No samples in this window")}</Text>}>
        <Text class="text-sm tabular-nums text-muted-foreground">
          {cursor() === null
            ? (props.t ? props.t("charts-latest_samples") : "Latest samples")
            : (props.t
              ? props.t("charts-seconds_ago", { seconds: ((1 - cursor()!) * windowSec()).toFixed(1) })
              : `${((1 - cursor()!) * windowSec()).toFixed(1)} s ago`)}
        </Text>
        <View class="flex-row flex-wrap gap-x-4 gap-y-1">
          <Each of={props.series} key={(series) => series.id}>
            {(series) => (
              <View class="flex-row items-center gap-1">
                <Canvas class="h-3 w-5" draw={(cx, size) => {
                  const entry = series();
                  cx.strokeStyle = token(entry.color);
                  cx.lineWidth = 2;
                  cx.setLineDash(entry.dash ? [...entry.dash] : []);
                  cx.beginPath();
                  cx.moveTo(0, size.height / 2);
                  cx.lineTo(size.width, size.height / 2);
                  cx.stroke();
                }} />
                <Text class="text-sm tabular-nums text-card-foreground">
                  {series().label}: {(() => {
                    const value = sampleAt(series().samples, startMs(), props.endMs!, cursorTime());
                    return value === null ? "—" : `${value.toFixed(series().decimals ?? 1)} ${series().unit}`.trimEnd();
                  })()}
                </Text>
              </View>
            )}
          </Each>
        </View>
      </If>
    </Card>
  );
}
