import { signal, type Signal } from "nsh";
import { runningStep } from "../helpers";
import type {
  CalibrationPreviewCoverageEvent,
  CalibrationPreviewMode,
  CalibrationSessionSnapshot,
  FrozenTrackerTarget,
  SensorAxis,
  TrackerCapabilities,
} from "../host";

export type CalibrationGuideSection = "zro" | "accel" | "gyro" | "mag" | "tcal" | "reset";

export interface CalibrationBatchDevice {
  readonly id: string;
  readonly name: string;
  readonly assignedPart?: string | null;
  readonly online: boolean;
  readonly magEnabled?: boolean | null;
  readonly capabilities: TrackerCapabilities;
  readonly target: FrozenTrackerTarget;
}

export type CalibrationBatchResult = CalibrationSessionSnapshot | "failed" | "skipped";
export type CalibrationBatchRow = {
  readonly device: CalibrationBatchDevice;
  readonly result?: CalibrationBatchResult;
};

export type SessionCoverage = {
  readonly sessionId: number;
  readonly event: CalibrationPreviewCoverageEvent;
};

export type ConfirmedPoses = {
  readonly sessionId: number;
  readonly count: number;
  readonly baseline: number;
};

export type GuideReset = {
  readonly token: number;
  readonly sessionId?: number;
};

export type GuideResets = Partial<Record<CalibrationPreviewMode, GuideReset>>;

export interface CalibrationWorkspaceState {
  readonly selectedId: Signal<string | null>;
  readonly openSection: Signal<CalibrationGuideSection | null>;
  readonly gyroAxis: Signal<SensorAxis>;
  readonly gyroTurns: Signal<number | null>;
  readonly coverage: Signal<SessionCoverage | null>;
  readonly guideResets: Signal<ReadonlyMap<string, GuideResets>>;
  readonly confirmedPoses: Signal<ConfirmedPoses | null>;
  readonly batchAdvancing: Signal<boolean>;
  readonly batchSkipRemaining: Signal<boolean>;
  readonly batchIncluded: Signal<ReadonlySet<string> | null>;
  readonly batchRows: Signal<readonly CalibrationBatchRow[]>;
  readonly dismissedSessionId: Signal<number | null>;
  readonly pollInFlight: Signal<boolean>;
  readonly stopInFlight: Signal<boolean>;
  readonly guideInFlightOwner: Signal<string | null>;
}

export { runningStep };

export function completedPoses(session: CalibrationSessionSnapshot): number | undefined {
  if (session.kind !== "accel18Pose") return undefined;
  const step = runningStep(session.stage);
  if (!step) return undefined;
  const { phase, detail } = step;
  if (phase === 5 || phase === 6) return Math.max(0, Math.min(18, detail - 1));
  if (phase === 7) return Math.min(18, detail);
  return undefined;
}

export function rememberCalibrationPoses(
  workspace: CalibrationWorkspaceState,
  session: CalibrationSessionSnapshot,
): void {
  const count = completedPoses(session);
  if (count === undefined) return;
  const previous = workspace.confirmedPoses();
  const sameRun = previous?.sessionId === session.sessionId;
  if (sameRun && previous.count === count) return;
  const baseline = sameRun && previous.baseline <= count ? previous.baseline : 0;
  workspace.confirmedPoses.set({ sessionId: session.sessionId, count, baseline });
}

export function createCalibrationWorkspaceState(): CalibrationWorkspaceState {
  return {
    selectedId: signal<string | null>(null),
    openSection: signal<CalibrationGuideSection | null>("zro"),
    gyroAxis: signal<SensorAxis>("x"),
    gyroTurns: signal<number | null>(10),
    coverage: signal<SessionCoverage | null>(null),
    guideResets: signal<ReadonlyMap<string, GuideResets>>(new Map()),
    confirmedPoses: signal<ConfirmedPoses | null>(null),
    batchAdvancing: signal(false),
    batchSkipRemaining: signal(false),
    batchIncluded: signal<ReadonlySet<string> | null>(null),
    batchRows: signal<readonly CalibrationBatchRow[]>([]),
    dismissedSessionId: signal<number | null>(null),
    pollInFlight: signal(false),
    stopInFlight: signal(false),
    guideInFlightOwner: signal<string | null>(null),
  };
}
