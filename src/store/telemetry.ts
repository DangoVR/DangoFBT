/** A time-ordered sample. Null marks an interruption in a trace. */
export type ChartSample = readonly [timeMs: number, value: number | null];

export interface GapEvent {
  /** End of the observed gap, on the same monotonic clock as the frame. */
  readonly endMs: number;
  readonly durationMs: number;
  /** Zero means delayed updates without a confirmed dropped packet. */
  readonly packetsLost: number;
}

export interface GapLane {
  readonly id: string;
  readonly label: string;
  readonly colorIndex?: number;
  readonly events: readonly GapEvent[];
}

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

export interface DongleTrackerSeries {
  readonly id: string;
  readonly label: string;
  readonly colorIndex: number;
  readonly rssiAvg: readonly ChartSample[];
  readonly rssiMin: readonly ChartSample[];
  readonly rssiMax: readonly ChartSample[];
  readonly lossPct: readonly ChartSample[];
  readonly latestRssi?: number | null;
  readonly latestLoss?: number | null;
}

export interface TrackerTelemetry extends RadioTelemetry {
  readonly endMs: number;
  readonly rawRotationDeg?: VectorTelemetry;
  readonly adjustedRotationDeg?: VectorTelemetry;
  readonly rawAccelerationMps2?: VectorTelemetry;
  readonly linearAccelerationMps2?: VectorTelemetry;
  readonly rotationDeg?: VectorTelemetry;
  readonly accelerationMps2?: VectorTelemetry;
  readonly gyroscopeDegPerSec?: VectorTelemetry;
  readonly magnetometerMicrotesla?: VectorTelemetry;
}

export interface DongleTelemetry extends RadioTelemetry {
  readonly endMs: number;
  readonly gapLanes: readonly GapLane[];
  readonly trackers?: readonly DongleTrackerSeries[];
}
