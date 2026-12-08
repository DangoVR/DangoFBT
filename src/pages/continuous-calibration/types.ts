export interface ContinuousCalibrationTrackerEntry {
  readonly id?: { readonly slot: number; readonly generation: number };
  readonly name: string;
  readonly bone: string | null;
  readonly status: string;
  readonly locked: boolean;
  readonly yawCorrectionDeg: number | null;
  readonly sigmaDeg: number | null;
  readonly mountingMismatchDeg?: number | null;
  readonly magEnabled: boolean;
  readonly reliableReference: boolean;
}

export interface ContinuousCalibrationUiState {
  readonly enabled: boolean;
  readonly bypassed: boolean;
  readonly trackers?: readonly ContinuousCalibrationTrackerEntry[];
}

export type ContinuousCalibrationUpdate =
  | { kind: "enabled"; enabled: boolean }
  | { kind: "bypass"; bypassed: boolean };
