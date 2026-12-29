import { signal, type Signal } from "nsh";
import type { CalibrationCoverageEvent, CalibrationGuideConfig } from "../../components/Viewport3D";
import type {
  CalibrationSessionSnapshot,
  CalibrationStage,
  FirmwareUpdateKind,
  FrozenTrackerTarget,
  RemoteFirmwareArtifact,
  RemoteFirmwareChannel,
  RemoteFirmwareVersion,
  SensorAxis,
  TrackerCapabilities,
} from "../../store/deviceManagement";
import type { HidLogCategory, HidLogEntry, RawCaptureSource, VqfParams, VqfSettings } from "../../store/devTools";
import type { FirmwareReviewItem } from "./FirmwareReviewDialog";

export type CalibrationGuideSection = "zro" | "accel" | "gyro" | "mag" | "tcal" | "reset";
export type DevToolsSubTab = "hidlog" | "capture" | "vqf";

export type FirmwareStagedItem = FirmwareReviewItem & { artifactUrl?: string };
export type FirmwareSelectionMap = ReadonlyMap<string, FirmwareStagedItem | null>;

export interface CalibrationBatchDevice {
  readonly id: string;
  readonly name: string;
  readonly online: boolean;
  readonly magEnabled?: boolean | null;
  readonly capabilities: TrackerCapabilities;
  readonly target: FrozenTrackerTarget;
}

export type CalibrationBatchResult = CalibrationSessionSnapshot | "failed" | "skipped";
export type CalibrationBatchRow = { readonly device: CalibrationBatchDevice; readonly result?: CalibrationBatchResult };

export interface FirmwareWorkspaceState {
  readonly kind: Signal<FirmwareUpdateKind>;
  readonly selection: Signal<FirmwareSelectionMap>;
  readonly submitting: Signal<readonly FirmwareReviewItem[] | null>;
  readonly enqueueBatches: Signal<readonly (readonly number[])[]>;
  readonly initialEsbJobIds: Signal<ReadonlySet<number> | null>;
  readonly channel: Signal<RemoteFirmwareChannel>;
  readonly versions: Signal<readonly RemoteFirmwareVersion[] | null>;
  readonly version: Signal<RemoteFirmwareVersion | null>;
  readonly artifacts: Signal<readonly RemoteFirmwareArtifact[] | null>;
  readonly query: Signal<string>;
  readonly matching: Signal<boolean>;
  readonly dismissedJobIds: Signal<ReadonlySet<number>>;
}

type SessionCoverage = { readonly sessionId: number; readonly event: CalibrationCoverageEvent };
type ConfirmedPoses = { readonly sessionId: number; readonly count: number; readonly baseline: number };
type GuideReset = { readonly token: number; readonly sessionId?: number };
type GuideResets = Partial<Record<CalibrationGuideConfig["mode"], GuideReset>>;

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
}

export function runningStep(stage: CalibrationStage) {
  return typeof stage === "object" && "running" in stage ? stage.running : undefined;
}

export function completedPoses(session: CalibrationSessionSnapshot) {
  if (session.kind !== "accel18Pose") return;
  const step = runningStep(session.stage);
  if (!step) return;
  const { phase, detail } = step;
  // WAIT_POSE and CAPTURE_POSE name the next pose, while POSE_DONE reports the count.
  if (phase === 5 || phase === 6) return Math.max(0, Math.min(18, detail - 1));
  if (phase === 7) return Math.min(18, detail);
}

export function rememberCalibrationPoses(workspace: CalibrationWorkspaceState, session: CalibrationSessionSnapshot): void {
  const count = completedPoses(session);
  if (count === undefined) return;
  const previous = workspace.confirmedPoses();
  const sameRun = previous?.sessionId === session.sessionId;
  if (sameRun && previous.count === count) return;
  const baseline = sameRun && previous.baseline <= count ? previous.baseline : 0;
  workspace.confirmedPoses.set({ sessionId: session.sessionId, count, baseline });
}

export interface DevToolsWorkspaceState {
  readonly subTab: Signal<DevToolsSubTab>;
  readonly hidSerial: Signal<string>;
  readonly hidSlot: Signal<string>;
  readonly hidCategory: Signal<HidLogCategory | null>;
  readonly hidDirection: Signal<HidLogEntry["direction"] | null>;
  readonly hidPaused: Signal<boolean>;
  readonly hidShowHex: Signal<boolean>;
  readonly hidClearedSeq: Signal<number>;
  readonly hidRows: Signal<readonly HidLogEntry[]>;
  readonly hidAfterSeq: Signal<number>;
  readonly rawSource: Signal<RawCaptureSource | null>;
  readonly vqfDraft: Signal<VqfSettings | null>;
  readonly vqfEmptyParam: Signal<keyof VqfParams | null>;
}

export interface DevicesWorkspaceState {
  readonly firmware: FirmwareWorkspaceState;
  readonly calibration: CalibrationWorkspaceState;
  readonly devTools: DevToolsWorkspaceState;
}

/** Keeps non-destructive UI selections and filters across Devices tab switches. */
export function createDevicesWorkspaceState(): DevicesWorkspaceState {
  return {
    firmware: {
      kind: signal<FirmwareUpdateKind>("application"),
      selection: signal<FirmwareSelectionMap>(new Map()),
      submitting: signal<readonly FirmwareReviewItem[] | null>(null),
      enqueueBatches: signal<readonly (readonly number[])[]>([]),
      initialEsbJobIds: signal<ReadonlySet<number> | null>(null),
      channel: signal<RemoteFirmwareChannel>("release"),
      versions: signal<readonly RemoteFirmwareVersion[] | null>(null),
      version: signal<RemoteFirmwareVersion | null>(null),
      artifacts: signal<readonly RemoteFirmwareArtifact[] | null>(null),
      query: signal(""),
      matching: signal(true),
      dismissedJobIds: signal<ReadonlySet<number>>(new Set()),
    },
    calibration: {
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
    },
    devTools: {
      subTab: signal<DevToolsSubTab>("hidlog"),
      hidSerial: signal(""),
      hidSlot: signal(""),
      hidCategory: signal<HidLogCategory | null>(null),
      hidDirection: signal<HidLogEntry["direction"] | null>(null),
      hidPaused: signal(false),
      hidShowHex: signal(false),
      hidClearedSeq: signal(0),
      hidRows: signal<readonly HidLogEntry[]>([]),
      hidAfterSeq: signal(0),
      rawSource: signal<RawCaptureSource | null>(null),
      vqfDraft: signal<VqfSettings | null>(null),
      vqfEmptyParam: signal<keyof VqfParams | null>(null),
    },
  };
}
