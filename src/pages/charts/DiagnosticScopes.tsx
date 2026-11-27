import { computed, signal, View } from "nsh";
import type { Translate } from "../../store";
import { CardTitle } from "../../ui";
import { GapEventsChart, type GapLane } from "./GapEventsChart";
import type { ChartSample } from "./samples";
import { ChartWindowPicker, TimeSeriesChart, type ChartSeries, type ChartWindow } from "./TimeSeriesChart";

/** Rust publishes bounded, pre-decimated plot slices, sorted by monotonic timestamp. */
export interface VectorTelemetry {
  readonly x: readonly ChartSample[];
  readonly y: readonly ChartSample[];
  readonly z: readonly ChartSample[];
}

export interface RadioTelemetry {
  readonly rssiDbm?: readonly ChartSample[];
  /** Values are percentages (0–100), not ratios. */
  readonly lossPct?: readonly ChartSample[];
}

export interface TrackerTelemetry extends RadioTelemetry {
  readonly endMs: number;
  readonly rotationDeg?: VectorTelemetry;
  readonly accelerationMps2?: VectorTelemetry;
  readonly gyroscopeDegPerSec?: VectorTelemetry;
  readonly magnetometerMicrotesla?: VectorTelemetry;
}

export interface DongleTelemetry extends RadioTelemetry {
  readonly endMs: number;
  readonly gapLanes: readonly GapLane[];
}

interface ScopeProps<T> {
  frame: T | null;
  windowSec: ChartWindow;
  onWindowChange: (seconds: ChartWindow) => void;
  available: boolean;
  t: Translate;
}

const AXES = ["x", "y", "z"] as const;
const COLORS = ["destructive", "success", "assign-left"] as const;
const DASHES = [[], [6, 3], [2, 3]] as const;
const MAG_DASHES = [[8, 3, 2, 3], [5, 3, 2, 3], [2, 3, 2, 6]] as const;
const RSSI_BOUNDS = [-120, 0] as const;
const LOSS_BOUNDS = [0, 100] as const;
const ROTATION_BOUNDS = [-180, 180] as const;
const NO_LANES: readonly GapLane[] = [];

function vectorSeries(data: VectorTelemetry | undefined, unit: string, label = "", decimals = 2, right = false): ChartSeries[] {
  if (!data) return [];
  return AXES.map((axis, i) => ({
    id: `${label}${axis}`,
    label: `${label}${axis.toUpperCase()}`,
    unit,
    samples: data[axis],
    color: COLORS[i],
    dash: (right ? MAG_DASHES : DASHES)[i],
    scale: right ? "right" : undefined,
    decimals,
  }));
}

function radioSeries(data: RadioTelemetry | null): ChartSeries[] {
  const series: ChartSeries[] = [];
  if (data?.rssiDbm) series.push({ id: "rssi", label: "RSSI", unit: "dBm", color: "assign-left", decimals: 0, samples: data.rssiDbm });
  if (data?.lossPct) series.push({ id: "loss", label: "Loss", unit: "%", color: "warning", scale: "right", dash: DASHES[1], samples: data.lossPct });
  return series;
}

/** The four tracker scopes share the native live edge, window and time cursor. */
export function TrackerDiagnosticScopes(props: ScopeProps<TrackerTelemetry>) {
  const cursor = signal<number | null>(null);
  const rotation = computed(() => vectorSeries(props.frame?.rotationDeg, "°", "", 1));
  const accel = computed(() => vectorSeries(props.frame?.accelerationMps2, "m/s²"));
  const imu = computed(() => {
    const gyro = vectorSeries(props.frame?.gyroscopeDegPerSec, "°/s", "Gyro ");
    return [...gyro, ...vectorSeries(props.frame?.magnetometerMicrotesla, "µT", "Mag ", 2, gyro.length > 0)];
  });
  const radio = computed(() => radioSeries(props.frame));
  const emptyLabel = () => !props.available ? "Live telemetry is unavailable"
    : props.frame === null ? "Waiting for tracker telemetry" : undefined;

  return (
    <View class="min-w-0 gap-3">
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <CardTitle>{props.t("tracker-settings-imu_graphs-title")}</CardTitle>
        <If when={props.available}>
          <ChartWindowPicker windowSec={props.windowSec} onChange={props.onWindowChange} />
        </If>
      </View>
      <View class="grid grid-cols-1 gap-3 lg:grid-cols-2">
        <TimeSeriesChart
          title={`${props.t("tracker-settings-imu_graphs-rotation")} (Euler)`}
          series={rotation()} bounds={ROTATION_BOUNDS}
          endMs={props.frame?.endMs ?? null} windowSec={props.windowSec}
          cursor={cursor()} onCursorChange={cursor.set} emptyLabel={emptyLabel()}
        />
        <TimeSeriesChart
          title={props.t("tracker-settings-imu_graphs-linear_accel")}
          series={accel()}
          endMs={props.frame?.endMs ?? null} windowSec={props.windowSec}
          cursor={cursor()} onCursorChange={cursor.set} emptyLabel={emptyLabel()}
        />
        <TimeSeriesChart
          title="Gyroscope / magnetometer"
          series={imu()}
          endMs={props.frame?.endMs ?? null} windowSec={props.windowSec}
          cursor={cursor()} onCursorChange={cursor.set} emptyLabel={emptyLabel()}
        />
        <TimeSeriesChart
          title="Radio RSSI / loss"
          series={radio()} bounds={RSSI_BOUNDS} rightBounds={LOSS_BOUNDS}
          endMs={props.frame?.endMs ?? null} windowSec={props.windowSec}
          cursor={cursor()} onCursorChange={cursor.set} emptyLabel={emptyLabel()}
        />
      </View>
    </View>
  );
}

/** Receiver-wide radio plots and per-link gap events on one time window. */
export function DongleDiagnosticScopes(props: ScopeProps<DongleTelemetry>) {
  const cursor = signal<number | null>(null);
  const radio = computed(() => radioSeries(props.frame));
  const emptyLabel = () => !props.available ? "Receiver telemetry is unavailable"
    : props.frame === null ? "Waiting for receiver telemetry" : undefined;
  return (
    <View class="min-w-0 gap-3">
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <CardTitle>{props.t("dongle-settings-telemetry-title")}</CardTitle>
        <If when={props.available}>
          <ChartWindowPicker windowSec={props.windowSec} onChange={props.onWindowChange} />
        </If>
      </View>
      <TimeSeriesChart
        title="Radio RSSI / loss"
        series={radio()} bounds={RSSI_BOUNDS} rightBounds={LOSS_BOUNDS}
        endMs={props.frame?.endMs ?? null} windowSec={props.windowSec}
        cursor={cursor()} onCursorChange={cursor.set} emptyLabel={emptyLabel()}
      />
      <GapEventsChart
        title={props.t("dongle-settings-telemetry-chart_gaps")}
        lanes={props.frame?.gapLanes ?? NO_LANES}
        endMs={props.frame?.endMs ?? null} windowSec={props.windowSec}
        cursor={cursor()} onCursorChange={cursor.set} emptyLabel={emptyLabel()}
      />
    </View>
  );
}
