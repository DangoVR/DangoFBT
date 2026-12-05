export interface StayAlignedTrackerEntry {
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

export interface StayAlignedUiState {
  readonly enabled: boolean;
  readonly trackers?: readonly StayAlignedTrackerEntry[];
}

export type StayAlignedUpdate = { kind: "enabled"; enabled: boolean };
