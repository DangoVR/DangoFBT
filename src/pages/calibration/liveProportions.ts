import { cleanup, computed, effect, Picker, signal } from "nsh";
import { DangoFbtEngineSession } from "dangofbt-native";
import type { Bone, EngineStore, ProfileEpoch } from "../../store";
import type {
  ProportionBone,
  ProportionGroup,
  ProportionMeasurement,
  ProportionsFileOptions,
  ProportionsFormat,
  ProportionsImportResult,
  ProportionsUpdate,
} from "./BodyProportionsManualPage";
import type { EyeHeightSource, HeightCalibrationState, MacroProportions, SaveHeightEvent, SetMacroProportionsEvent } from "./BodyProportionsScaledPage";
import type { QuickMeasureEvaluation, QuickMeasureSample, QuickMeasureSampleResponse } from "./QuickLegMeasurePanel";
import type { ArmMeasureEvaluation, ArmMeasureEvaluationInput, ArmMeasureInspection } from "./ArmLengthMeasurePanel";
import { isStepApplied, type StepIssue, type StepMotion, type StepMountingState } from "./StepMountingPage";
import type { MountingAvailability } from "./CalibrationLayout";

export type AutoBoneAvailability = "available" | "unavailable";
export type AutoBonePhase = "idle" | "recording" | "processing" | "ready" | "failed";
export type AutoBoneRecordingSubPhase = "startNeutral" | "moving" | "endNeutral";
export type AutoBoneBoneSupport = "dataDriven" | "bandCoupled" | "priorGuided" | "clamped";
export type AutoBoneFailure =
  | "WorkerUnavailable"
  | "MissingTrackers"
  | "InterruptedByReset"
  | "InterruptedByPause"
  | "InterruptedByConfigChange"
  | "SourceChanged"
  | "HmdTrackingUnstable"
  | "InsufficientData"
  | "InsufficientMovement"
  | "HighResidual"
  | "FkRegression"
  | "InfeasibleBounds"
  | "NumericalFailure"
  | "Cancelled"
  | "WorkerFailed";

export interface AutoBoneReadiness {
  readonly workerAvailable: boolean;
  readonly hasHeadPosition: boolean;
  readonly hasHeadRotation: boolean;
  readonly hasTorso: boolean;
  readonly hasLegs: boolean;
  readonly busyOtherCalibration: boolean;
  readonly paused: boolean;
  readonly isReady: boolean;
}

const AUTOBONE_CUES = ["startNeutral", "knees", "left", "right", "lower", "repeat", "return", "endNeutral"] as const;

export interface AutoBoneRecordingProgress {
  readonly subPhase: AutoBoneRecordingSubPhase;
  readonly cue: typeof AUTOBONE_CUES[number];
  readonly cueSeconds: number;
  readonly elapsedSecs: number;
  readonly totalSecs: number;
  readonly progressRatio: number;
  readonly usableFrames: number;
  readonly hmdExcursionMetres: number;
  readonly kneeExcursionDeg: number;
  readonly torsoPitchExcursionDeg?: number;
  readonly canFinishEarly: boolean;
  readonly preserveUserHeight: boolean;
}

export interface AutoBoneProcessingProgress {
  readonly step: number;
  readonly totalSteps: number;
  readonly slideRmsMetres: number;
}

export interface AutoBoneBoneEstimate {
  readonly bone: ProportionBone;
  readonly previousMetres: number;
  readonly estimatedMetres: number;
  readonly deltaMetres: number;
  readonly support: AutoBoneBoneSupport;
}

export interface AutoBoneResult {
  readonly updatedEyeHeightMetres: number | null;
  readonly heightEstimationFallback: boolean;
  readonly contactUncertain: boolean;
  readonly ankleSlideRmsBeforeMetres: number;
  readonly ankleSlideRmsAfterMetres: number;
  readonly ankleSlideP90AfterMetres: number;
  readonly fkSlideRmsBeforeMetres: number;
  readonly fkSlideRmsAfterMetres: number;
  readonly inlierRatioLeft: number;
  readonly inlierRatioRight: number;
  readonly usableFrames: number;
  readonly totalFrames: number;
  readonly spineBandCount: number;
  readonly estimates: readonly AutoBoneBoneEstimate[];
}

export interface AutoBoneState {
  readonly availability: AutoBoneAvailability;
  readonly phase: AutoBonePhase;
  readonly jobId: number | null;
  readonly epoch: number | null;
  readonly readiness: AutoBoneReadiness;
  readonly recording: AutoBoneRecordingProgress | null;
  readonly processing: AutoBoneProcessingProgress | null;
  readonly result: AutoBoneResult | null;
  readonly failure: AutoBoneFailure | null;
}

export interface UserProportionsSnapshot {
  readonly eyeHeightMetres: number | null;
  readonly standingHeightMetres: number | null;
  readonly hasStandingHeight: boolean;
  readonly eyeHeightSource: EyeHeightSource;
  readonly skeletonEyeHeightMetres: number | null;
  readonly skeletonStandingHeightMetres: number | null;
  readonly customProportions: boolean;
  readonly macroProportions: MacroProportions | null;
  readonly armFromControllersAvailable?: boolean;
  readonly quickMeasureAvailable?: boolean;
  readonly measurements: readonly ProportionMeasurement[];
  readonly heightCalibration: HeightCalibrationState | null;
  readonly poseAvailability?: MountingAvailability;
  readonly stepMounting: StepMountingState | null;
  readonly autobone: AutoBoneState | null;
}

export interface NativeProportionsAdapter {
  store: Pick<EngineStore, "profileEpoch">;
  /** Reactive predicate; when true (or while a calibration job runs), polls status. */
  active?: () => boolean;
  getUserProportions(): unknown;
  onQuickStepCue?: (cue: "ready" | "failed") => void;
  setUserHeight(standingHeightMetres: number, epoch: number): unknown;
  saveHeight?(kind: SaveHeightEvent["kind"], metres: number, epoch: number): unknown;
  setMacroProportions?(hipHeightMetres: number | null, kneeHeightMetres: number | null, epoch: number): unknown;
  sampleControllerHeight?(
    preferredSide: "left" | "right" | null,
    referenceGravity: readonly [number, number, number] | null,
  ): unknown;
  evaluateQuickLegMeasure?(
    floor: QuickMeasureSample,
    knee: readonly QuickMeasureSample[],
    hip: readonly QuickMeasureSample[],
  ): unknown;
  inspectArmLength?(): unknown;
  evaluateArmLengthMeasure?(samples: ArmMeasureEvaluationInput): unknown;
  importProportions?(json: string, epoch: number): unknown;
  setBoneProportions(updates: Readonly<Record<string, number>>, resetToDefaults: boolean, epoch: number): unknown;
  cancelHeightCalibration(): unknown;
  cancelStepMounting(): unknown;
  startAutoBoneRecording?(preserveUserHeight: boolean, epoch: number): unknown;
  finishAutoBoneRecording?(jobId: number): unknown;
  cancelAutoBone?(jobId: number): unknown;
  applyAutoBone?(jobId: number, epoch: number): unknown;
  exportProportions?(json: string, path: string, format: ProportionsFormat): string | Promise<string>;
  pickExportFile?(options: ProportionsFileOptions): Promise<string | null>;
  pickImportFile?(): Promise<string | null>;
}

export interface LiveProportionsHandle {
  standingHeightMetres: () => number | null;
  hasStandingHeight: () => boolean;
  eyeHeightMetres: () => number | null;
  eyeHeightSource: () => EyeHeightSource;
  skeletonEyeHeightMetres: () => number | null;
  macroProportions: () => MacroProportions | null;
  onSaveHeight: (event: SaveHeightEvent) => Promise<void>;
  onSetMacroProportions: (event: SetMacroProportionsEvent) => Promise<void>;
  onSampleControllerHeight?: (
    preferredSide: "left" | "right" | null,
    referenceGravity: readonly [number, number, number] | null,
  ) => Promise<QuickMeasureSampleResponse>;
  onEvaluateQuickLegMeasure?: (
    floor: QuickMeasureSample,
    knee: readonly QuickMeasureSample[],
    hip: readonly QuickMeasureSample[],
  ) => Promise<QuickMeasureEvaluation>;
  onInspectArmLength?: () => Promise<ArmMeasureInspection>;
  onEvaluateArmLength?: (samples: ArmMeasureEvaluationInput) => Promise<ArmMeasureEvaluation>;
  skeletonStandingHeightMetres: () => number | null;
  customProportions: () => boolean;
  armFromControllersAvailable: () => boolean;
  quickMeasureAvailable: () => boolean;
  measurements: () => readonly ProportionMeasurement[] | null;
  heightCalibration: () => HeightCalibrationState | null;
  poseAvailability: () => MountingAvailability | undefined;
  stepMounting: () => StepMountingState | null;
  autobone: () => AutoBoneState | null;
  onApplyHeight: (event: { heightMetres: number; epoch?: ProfileEpoch | null }) => Promise<void>;
  onCancelHeightCalibration: () => Promise<void>;
  onCancelStepMounting: () => Promise<void>;
  onStartAutoBone: (event: { preserveUserHeight: boolean; epoch: ProfileEpoch | null }) => Promise<void>;
  onFinishAutoBone: (jobId: number) => Promise<void>;
  onCancelAutoBone: (jobId: number) => Promise<void>;
  onApplyAutoBone: (event: { jobId: number; epoch: ProfileEpoch | null }) => Promise<void>;
  onChangeProportions: (event: { update: ProportionsUpdate; epoch: ProfileEpoch | null }) => Promise<void>;
  onResetDefaults: (event: { epoch: ProfileEpoch | null }) => Promise<void>;
  onExport: (options: ProportionsFileOptions) => Promise<string | null>;
  onImport: (options: ProportionsFileOptions) => Promise<ProportionsImportResult | null>;
  refresh: () => void;
  dispose: () => void;
}

const GROUP_BONES: Readonly<Record<ProportionGroup, readonly ProportionBone[]>> = {
  torso: ["UPPER_CHEST", "LOWER_CHEST", "UPPER_WAIST", "LOWER_WAIST", "HIP"],
  legs: ["UPPER_LEG", "LOWER_LEG"],
  arms: ["UPPER_ARM", "LOWER_ARM"],
};

const VALID_HEIGHT_STATUSES = new Set<HeightCalibrationState["status"]>([
  "None", "RecordingFloor", "WaitingForControllerPitch", "WaitingForRise",
  "WaitingForForwardLook", "RecordingHeight", "Done", "ErrorTimeout", "ErrorTooSmall", "ErrorTooHigh",
]);

const VALID_STEP_STATUSES = new Set<StepMountingState["status"]>([
  "None", "WaitingForMovement", "Recording", "NeedMoreMovement", "Processing", "Done", "Partial", "Canceled",
  "ErrorNoData", "ErrorThresholdExceeded", "ErrorTimeout", "ErrorHeadTracking",
]);
const VALID_STEP_MOTIONS = new Set<StepMotion>(["Stand", "Step", "Bend", "Heels", "Arms", "Lean"]);
const VALID_STEP_ISSUES = new Set<StepIssue>(["Pending", "Missing", "Gap", "Moving", "Weak", "Inconsistent", "Ready", "Applied", "AppliedEstimate", "Unavailable"]);
const VALID_MOUNTING_AVAILABILITY = new Set<MountingAvailability>(["Available", "NeedsFullReset", "NoTrackers", "NeedsPositionalHead"]);

const VALID_AUTOBONE_PHASES = new Set<AutoBonePhase>(["idle", "recording", "processing", "ready", "failed"]);
const VALID_AUTOBONE_SUBPHASES = new Set<AutoBoneRecordingSubPhase>(["startNeutral", "moving", "endNeutral"]);
const VALID_AUTOBONE_SUPPORTS = new Set<AutoBoneBoneSupport>(["dataDriven", "bandCoupled", "priorGuided", "clamped"]);
const VALID_AUTOBONE_FAILURES = new Set<AutoBoneFailure>([
  "WorkerUnavailable",
  "MissingTrackers",
  "InterruptedByReset",
  "InterruptedByPause",
  "InterruptedByConfigChange",
  "SourceChanged",
  "HmdTrackingUnstable",
  "InsufficientData",
  "InsufficientMovement",
  "HighResidual",
  "FkRegression",
  "InfeasibleBounds",
  "NumericalFailure",
  "Cancelled",
  "WorkerFailed",
]);

function isAutoBoneRunning(state: AutoBoneState | null): boolean {
  if (!state) return false;
  return state.phase === "recording" || state.phase === "processing";
}

function asFiniteNumber(val: unknown): number | null {
  return typeof val === "number" && Number.isFinite(val) ? val : null;
}

function parseAutoBoneState(raw: unknown): AutoBoneState | null {
  if (!raw || typeof raw !== "object") return null;
  const obj = raw as Record<string, unknown>;
  const phase = typeof obj.phase === "string" && VALID_AUTOBONE_PHASES.has(obj.phase as AutoBonePhase)
    ? obj.phase as AutoBonePhase
    : null;
  if (!phase) return null;
  const availability: AutoBoneAvailability = obj.availability === "available" ? "available" : "unavailable";
  const rObj = obj.readiness && typeof obj.readiness === "object"
    ? obj.readiness as Record<string, unknown>
    : {};
  const readiness: AutoBoneReadiness = {
    workerAvailable: rObj.workerAvailable === true,
    hasHeadPosition: rObj.hasHeadPosition === true,
    hasHeadRotation: rObj.hasHeadRotation === true,
    hasTorso: rObj.hasTorso === true,
    hasLegs: rObj.hasLegs === true,
    busyOtherCalibration: rObj.busyOtherCalibration === true,
    paused: rObj.paused === true,
    isReady: rObj.isReady === true,
  };

  let recording: AutoBoneRecordingProgress | null = null;
  if (obj.recording && typeof obj.recording === "object") {
    const rec = obj.recording as Record<string, unknown>;
    const cue = AUTOBONE_CUES.find((value) => value === rec.cue);
    const cueSeconds = asFiniteNumber(rec.cueSeconds);
    if (!cue || cueSeconds === null || !Number.isInteger(cueSeconds) || cueSeconds < 0) return null;
    const subPhase = typeof rec.subPhase === "string" && VALID_AUTOBONE_SUBPHASES.has(rec.subPhase as AutoBoneRecordingSubPhase)
      ? rec.subPhase as AutoBoneRecordingSubPhase
      : "startNeutral";
    recording = {
      subPhase,
      cue,
      cueSeconds,
      elapsedSecs: asFiniteNumber(rec.elapsedSecs) ?? 0,
      totalSecs: asFiniteNumber(rec.totalSecs) ?? 40,
      progressRatio: asFiniteNumber(rec.progressRatio) ?? 0,
      usableFrames: asFiniteNumber(rec.usableFrames) ?? 0,
      hmdExcursionMetres: asFiniteNumber(rec.hmdExcursionMetres) ?? 0,
      kneeExcursionDeg: asFiniteNumber(rec.kneeExcursionDeg) ?? 0,
      torsoPitchExcursionDeg: asFiniteNumber(rec.torsoPitchExcursionDeg) ?? undefined,
      canFinishEarly: rec.canFinishEarly === true,
      preserveUserHeight: rec.preserveUserHeight !== false,
    };
  }

  let processing: AutoBoneProcessingProgress | null = null;
  if (obj.processing && typeof obj.processing === "object") {
    const proc = obj.processing as Record<string, unknown>;
    processing = {
      step: asFiniteNumber(proc.step) ?? 0,
      totalSteps: asFiniteNumber(proc.totalSteps) ?? 25,
      slideRmsMetres: asFiniteNumber(proc.slideRmsMetres) ?? 0,
    };
  }

  let result: AutoBoneResult | null = null;
  if (obj.result && typeof obj.result === "object") {
    const res = obj.result as Record<string, unknown>;
    const estimates: AutoBoneBoneEstimate[] = [];
    if (Array.isArray(res.estimates)) {
      for (const item of res.estimates) {
        if (!item || typeof item !== "object") continue;
        const est = item as Record<string, unknown>;
        const previousMetres = asFiniteNumber(est.previousMetres);
        const estimatedMetres = asFiniteNumber(est.estimatedMetres);
        const deltaMetres = asFiniteNumber(est.deltaMetres);
        const support = typeof est.support === "string" && VALID_AUTOBONE_SUPPORTS.has(est.support as AutoBoneBoneSupport)
          ? est.support as AutoBoneBoneSupport
          : "priorGuided";
        if (typeof est.bone === "string" && previousMetres !== null && estimatedMetres !== null && deltaMetres !== null) {
          estimates.push({
            bone: est.bone as ProportionBone,
            previousMetres,
            estimatedMetres,
            deltaMetres,
            support,
          });
        }
      }
    }
    result = {
      updatedEyeHeightMetres: asFiniteNumber(res.updatedEyeHeightMetres),
      heightEstimationFallback: res.heightEstimationFallback === true,
      contactUncertain: res.contactUncertain === true,
      ankleSlideRmsBeforeMetres: asFiniteNumber(res.ankleSlideRmsBeforeMetres) ?? 0,
      ankleSlideRmsAfterMetres: asFiniteNumber(res.ankleSlideRmsAfterMetres) ?? 0,
      ankleSlideP90AfterMetres: asFiniteNumber(res.ankleSlideP90AfterMetres) ?? 0,
      fkSlideRmsBeforeMetres: asFiniteNumber(res.fkSlideRmsBeforeMetres) ?? 0,
      fkSlideRmsAfterMetres: asFiniteNumber(res.fkSlideRmsAfterMetres) ?? 0,
      inlierRatioLeft: asFiniteNumber(res.inlierRatioLeft) ?? 0,
      inlierRatioRight: asFiniteNumber(res.inlierRatioRight) ?? 0,
      usableFrames: asFiniteNumber(res.usableFrames) ?? 0,
      totalFrames: asFiniteNumber(res.totalFrames) ?? 0,
      spineBandCount: asFiniteNumber(res.spineBandCount) ?? 0,
      estimates,
    };
  }

  const failure = typeof obj.failure === "string" && VALID_AUTOBONE_FAILURES.has(obj.failure as AutoBoneFailure)
    ? obj.failure as AutoBoneFailure
    : null;

  return {
    availability,
    phase,
    jobId: asFiniteNumber(obj.jobId),
    epoch: asFiniteNumber(obj.epoch),
    readiness,
    recording,
    processing,
    result,
    failure,
  };
}

function isHeightRunning(state: HeightCalibrationState | null): boolean {
  if (!state) return false;
  return state.status === "RecordingFloor"
    || state.status === "WaitingForControllerPitch"
    || state.status === "WaitingForRise"
    || state.status === "WaitingForForwardLook"
    || state.status === "RecordingHeight";
}

function isStepRunning(state: StepMountingState | null): boolean {
  if (!state) return false;
  return state.status === "WaitingForMovement"
    || state.status === "Recording"
    || state.status === "NeedMoreMovement"
    || state.status === "Processing";
}

export function parseUserProportionsSnapshot(raw: unknown): UserProportionsSnapshot | null {
  if (!raw || typeof raw !== "object") return null;
  const obj = raw as Record<string, unknown>;
  const customProportions = obj.customProportions === true;

  const measurements: ProportionMeasurement[] = [];
  if (Array.isArray(obj.measurements)) {
    for (const item of obj.measurements) {
      if (!item || typeof item !== "object") continue;
      const m = item as Record<string, unknown>;
      if (
        typeof m.bone === "string"
        && typeof m.metres === "number"
        && typeof m.minMetres === "number"
        && typeof m.maxMetres === "number"
      ) {
        measurements.push({
          bone: m.bone as ProportionBone,
          metres: m.metres,
          minMetres: m.minMetres,
          maxMetres: m.maxMetres,
        });
      }
    }
  }

  let heightCalibration: HeightCalibrationState | null = null;
  if (obj.heightCalibration && typeof obj.heightCalibration === "object") {
    const hc = obj.heightCalibration as Record<string, unknown>;
    if (typeof hc.status === "string" && VALID_HEIGHT_STATUSES.has(hc.status as HeightCalibrationState["status"])) {
      heightCalibration = {
        status: hc.status as HeightCalibrationState["status"],
        eyeHeightMetres: typeof hc.eyeHeightMetres === "number" ? hc.eyeHeightMetres : undefined,
      };
    }
  }

  let stepMounting: StepMountingState | null = null;
  if (obj.stepMounting && typeof obj.stepMounting === "object") {
    const sm = obj.stepMounting as Record<string, unknown>;
    if (typeof sm.status === "string" && VALID_STEP_STATUSES.has(sm.status as StepMountingState["status"])) {
      const bones: NonNullable<StepMountingState["bones"]>[number][] = [];
      if (Array.isArray(sm.bones)) {
        for (const entry of sm.bones) {
          if (!entry || typeof entry !== "object") continue;
          const row = entry as Record<string, unknown>;
          if (typeof row.bone === "string" && typeof row.issue === "string" && VALID_STEP_ISSUES.has(row.issue as StepIssue)) {
            const entry = { bone: row.bone as Bone, issue: row.issue as StepIssue };
            bones.push(isStepApplied(entry.issue) && typeof row.mountingYawDeg === "number" && Number.isFinite(row.mountingYawDeg)
              ? { ...entry, mountingYawDeg: row.mountingYawDeg } : entry);
          }
        }
      }
      const reversed = sm.reversed;
      stepMounting = {
        status: sm.status as StepMountingState["status"],
        algorithm: sm.algorithm === "Quick" || sm.algorithm === "Classic" ? sm.algorithm : "Enhanced",
        attemptId: typeof sm.attemptId === "number" && Number.isSafeInteger(sm.attemptId) ? sm.attemptId : undefined,
        swap: sm.swap === "Suggested" || sm.swap === "Armed" || sm.swap === "Swapped" ? sm.swap : undefined,
        reversed: Array.isArray(reversed) ? bones.filter(({ bone }) => reversed.includes(bone)).map(({ bone }) => bone) : undefined,
        motion: typeof sm.motion === "string" && VALID_STEP_MOTIONS.has(sm.motion as StepMotion) ? sm.motion as StepMotion : undefined,
        retry: sm.retry === 1 ? 1 : 0,
        prepareSeconds: sm.prepareSeconds === 2 || sm.prepareSeconds === 1 ? sm.prepareSeconds : 0,
        needsFullReset: typeof sm.needsFullReset === "boolean" ? sm.needsFullReset : undefined,
        availability: typeof sm.availability === "string" && VALID_MOUNTING_AVAILABILITY.has(sm.availability as MountingAvailability) ? sm.availability as MountingAvailability : undefined,
        bones,
      };
    }
  }

  const autobone = parseAutoBoneState(obj.autobone);
  const armFromControllersAvailable = obj.armFromControllersAvailable === true;
  const quickMeasureAvailable = obj.quickMeasureAvailable === true;
  let macroProportions: MacroProportions | null = null;
  if (obj.macroProportions && typeof obj.macroProportions === "object") {
    const mp = obj.macroProportions as Record<string, unknown>;
    const hipHeightMetres = asFiniteNumber(mp.hipHeightMetres);
    const hipMinMetres = asFiniteNumber(mp.hipMinMetres);
    const hipMaxMetres = asFiniteNumber(mp.hipMaxMetres);
    const kneeHeightMetres = asFiniteNumber(mp.kneeHeightMetres);
    const kneeMinMetres = asFiniteNumber(mp.kneeMinMetres);
    const kneeMaxMetres = asFiniteNumber(mp.kneeMaxMetres);
    const legRatio = asFiniteNumber(mp.legRatio);
    const kneeRatio = asFiniteNumber(mp.kneeRatio);
    if (
      hipHeightMetres !== null
      && hipMinMetres !== null
      && hipMaxMetres !== null
      && kneeHeightMetres !== null
      && kneeMinMetres !== null
      && kneeMaxMetres !== null
      && legRatio !== null
      && kneeRatio !== null
    ) {
      macroProportions = {
        hipHeightMetres,
        hipMinMetres,
        hipMaxMetres,
        kneeHeightMetres,
        kneeMinMetres,
        kneeMaxMetres,
        legRatio,
        kneeRatio,
      };
    }
  }

  return {
    eyeHeightMetres: asFiniteNumber(obj.eyeHeightMetres),
    standingHeightMetres: asFiniteNumber(obj.standingHeightMetres),
    hasStandingHeight: obj.hasStandingHeight === true,
    eyeHeightSource: obj.eyeHeightSource === "manual" || obj.eyeHeightSource === "measured" || obj.eyeHeightSource === "estimated"
      ? obj.eyeHeightSource : "unknown",
    skeletonEyeHeightMetres: asFiniteNumber(obj.skeletonEyeHeightMetres),
    skeletonStandingHeightMetres: asFiniteNumber(obj.skeletonStandingHeightMetres),
    customProportions,
    macroProportions,
    armFromControllersAvailable,
    quickMeasureAvailable,
    measurements,
    heightCalibration,
    poseAvailability: stepMounting?.availability === "NoTrackers" ? "NoTrackers"
      : obj.mountingAvailable === true ? "Available" : "NeedsFullReset",
    stepMounting,
    autobone,
  };
}

/** Resolves a length, group-total, or group-ratio edit into per-bone metre updates. */
export function resolveProportionUpdate(
  measurements: readonly ProportionMeasurement[],
  update: ProportionsUpdate,
): Record<string, number> {
  if (update.kind === "armFromControllers") {
    return { __FROM_CONTROLLERS__: 1 };
  }
  if (update.kind === "armLengths") {
    return {
      ...resolveProportionUpdate(measurements, { kind: "length", bone: "UPPER_ARM", metres: update.upperArmMetres }),
      ...resolveProportionUpdate(measurements, { kind: "length", bone: "LOWER_ARM", metres: update.lowerArmMetres }),
      ...(typeof update.shouldersWidthMetres === "number"
        ? resolveProportionUpdate(measurements, { kind: "length", bone: "SHOULDERS_WIDTH", metres: update.shouldersWidthMetres })
        : {}),
    };
  }
  if (update.kind === "measuredHeights") {
    return {
      ...resolveProportionUpdate(measurements, { kind: "length", bone: "LOWER_LEG", metres: update.lowerLegMetres }),
      ...resolveProportionUpdate(measurements, { kind: "length", bone: "UPPER_LEG", metres: update.upperLegMetres }),
      ...resolveProportionUpdate(measurements, { kind: "groupLength", group: "torso", metres: update.torsoMetres }),
    };
  }
  const byBone = new Map(measurements.map((row) => [row.bone, row] as const));
  const clamp = (row: ProportionMeasurement, value: number) =>
    Math.max(row.minMetres, Math.min(row.maxMetres, value));

  if (update.kind === "length") {
    const row = byBone.get(update.bone);
    return { [update.bone]: row ? clamp(row, update.metres) : update.metres };
  }

  const groupBones = GROUP_BONES[update.group];
  const rows = groupBones.flatMap((bone) => {
    const row = byBone.get(bone);
    return row ? [row] : [];
  });
  if (rows.length === 0) return {};

  const currentTotal = rows.reduce((sum, row) => sum + row.metres, 0);
  const updates: Record<string, number> = {};

  if (update.kind === "groupLength") {
    const targetTotal = Math.max(0, update.metres);
    for (const row of rows) {
      const share = currentTotal > 0 ? row.metres / currentTotal : 1 / rows.length;
      updates[row.bone] = clamp(row, targetTotal * share);
    }
    return updates;
  }

  // groupRatio: adjust the selected bone to ratio * currentTotal and rebalance siblings.
  const clampedRatio = Math.max(0, Math.min(1, update.ratio));
  const targetRow = byBone.get(update.bone);
  if (!targetRow || currentTotal <= 0) return {};
  const nextTarget = clamp(targetRow, currentTotal * clampedRatio);
  updates[targetRow.bone] = nextTarget;
  const remainder = Math.max(0, currentTotal - nextTarget);
  const others = rows.filter((row) => row.bone !== targetRow.bone);
  const otherSum = others.reduce((sum, row) => sum + row.metres, 0);
  for (const row of others) {
    const share = otherSum > 0 ? row.metres / otherSum : 1 / Math.max(1, others.length);
    updates[row.bone] = clamp(row, remainder * share);
  }
  return updates;
}

/** Parses a proportions file with the native codec and clamps it to the editor's ranges. */
export function parseImportedProportions(
  rawJson: string,
  measurements: readonly ProportionMeasurement[],
  eyeHeight = 0,
): Record<string, number> {
  return importedProportions(rawJson, measurements, eyeHeight).bones;
}

function importedProportions(
  rawJson: string,
  measurements: readonly ProportionMeasurement[],
  eyeHeight: number,
): { bones: Record<string, number>; legacy: boolean } {
  const parsed = DangoFbtEngineSession.parseProportions(rawJson, eyeHeight) as { bones: Record<string, number>; legacy: boolean };
  const byBone = new Map(measurements.map((row) => [row.bone, row] as const));
  const bones: Record<string, number> = {};
  for (const [bone, value] of Object.entries(parsed.bones)) {
    const row = byBone.get(bone as ProportionBone);
    if (row) bones[bone] = Math.max(row.minMetres, Math.min(row.maxMetres, value));
  }
  if (Object.keys(bones).length === 0) {
    throw new Error("The selected file does not contain any recognized body proportions.");
  }
  return { bones, legacy: parsed.legacy };
}

async function defaultPickImportFile(): Promise<string | null> {
  const picked = await Picker.pickFiles({
    filters: [{ name: "JSON", extensions: [".json"] }],
    multiple: false,
  });
  const first = picked[0];
  if (!first || first.status !== "read" || !first.file) return null;
  return first.file.text();
}

function sameStepMounting(a: StepMountingState | null, b: StepMountingState | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  if (a.status !== b.status || a.attemptId !== b.attemptId || a.motion !== b.motion || a.algorithm !== b.algorithm
    || a.retry !== b.retry || a.prepareSeconds !== b.prepareSeconds
    || a.swap !== b.swap || a.reversed?.length !== b.reversed?.length || a.reversed?.some((bone, i) => bone !== b.reversed?.[i])
    || a.needsFullReset !== b.needsFullReset || a.availability !== b.availability) return false;
  const left = a.bones ?? [];
  const right = b.bones ?? [];
  return left.length === right.length && left.every((row, index) => row.bone === right[index].bone
    && row.issue === right[index].issue && row.mountingYawDeg === right[index].mountingYawDeg);
}

function sameHeightCalibration(a: HeightCalibrationState | null, b: HeightCalibrationState | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.status === b.status && a.eyeHeightMetres === b.eyeHeightMetres;
}

function sameMeasurements(a: readonly ProportionMeasurement[], b: readonly ProportionMeasurement[]): boolean {
  if (a === b) return true;
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i++) {
    if (
      a[i].bone !== b[i].bone
      || a[i].metres !== b[i].metres
      || a[i].minMetres !== b[i].minMetres
      || a[i].maxMetres !== b[i].maxMetres
    ) {
      return false;
    }
  }
  return true;
}

function sameAutoBoneResult(a: AutoBoneResult | null, b: AutoBoneResult | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  if (
    a.updatedEyeHeightMetres !== b.updatedEyeHeightMetres
    || a.heightEstimationFallback !== b.heightEstimationFallback
    || a.contactUncertain !== b.contactUncertain
    || a.ankleSlideRmsBeforeMetres !== b.ankleSlideRmsBeforeMetres
    || a.ankleSlideRmsAfterMetres !== b.ankleSlideRmsAfterMetres
    || a.ankleSlideP90AfterMetres !== b.ankleSlideP90AfterMetres
    || a.fkSlideRmsBeforeMetres !== b.fkSlideRmsBeforeMetres
    || a.fkSlideRmsAfterMetres !== b.fkSlideRmsAfterMetres
    || a.inlierRatioLeft !== b.inlierRatioLeft
    || a.inlierRatioRight !== b.inlierRatioRight
    || a.usableFrames !== b.usableFrames
    || a.totalFrames !== b.totalFrames
    || a.spineBandCount !== b.spineBandCount
    || a.estimates.length !== b.estimates.length
  ) {
    return false;
  }
  for (let i = 0; i < a.estimates.length; i++) {
    const ae = a.estimates[i];
    const be = b.estimates[i];
    if (
      ae.bone !== be.bone
      || ae.previousMetres !== be.previousMetres
      || ae.estimatedMetres !== be.estimatedMetres
      || ae.deltaMetres !== be.deltaMetres
      || ae.support !== be.support
    ) {
      return false;
    }
  }
  return true;
}

function sameAutoBone(a: AutoBoneState | null, b: AutoBoneState | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  if (
    a.availability !== b.availability
    || a.phase !== b.phase
    || a.jobId !== b.jobId
    || a.epoch !== b.epoch
    || a.failure !== b.failure
    || a.readiness.workerAvailable !== b.readiness.workerAvailable
    || a.readiness.hasHeadPosition !== b.readiness.hasHeadPosition
    || a.readiness.hasHeadRotation !== b.readiness.hasHeadRotation
    || a.readiness.hasTorso !== b.readiness.hasTorso
    || a.readiness.hasLegs !== b.readiness.hasLegs
    || a.readiness.busyOtherCalibration !== b.readiness.busyOtherCalibration
    || a.readiness.paused !== b.readiness.paused
    || a.readiness.isReady !== b.readiness.isReady
  ) {
    return false;
  }
  if ((a.recording === null) !== (b.recording === null)) return false;
  if (a.recording && b.recording) {
    if (
      a.recording.subPhase !== b.recording.subPhase
      || a.recording.cue !== b.recording.cue
      || a.recording.cueSeconds !== b.recording.cueSeconds
      || a.recording.elapsedSecs !== b.recording.elapsedSecs
      || a.recording.totalSecs !== b.recording.totalSecs
      || a.recording.progressRatio !== b.recording.progressRatio
      || a.recording.usableFrames !== b.recording.usableFrames
      || a.recording.hmdExcursionMetres !== b.recording.hmdExcursionMetres
      || a.recording.kneeExcursionDeg !== b.recording.kneeExcursionDeg
      || a.recording.torsoPitchExcursionDeg !== b.recording.torsoPitchExcursionDeg
      || a.recording.canFinishEarly !== b.recording.canFinishEarly
      || a.recording.preserveUserHeight !== b.recording.preserveUserHeight
    ) {
      return false;
    }
  }
  if ((a.processing === null) !== (b.processing === null)) return false;
  if (a.processing && b.processing) {
    if (
      a.processing.step !== b.processing.step
      || a.processing.totalSteps !== b.processing.totalSteps
      || a.processing.slideRmsMetres !== b.processing.slideRmsMetres
    ) {
      return false;
    }
  }
  return sameAutoBoneResult(a.result, b.result);
}

function sameMacroProportions(a: MacroProportions | null, b: MacroProportions | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.hipHeightMetres === b.hipHeightMetres
    && a.hipMinMetres === b.hipMinMetres
    && a.hipMaxMetres === b.hipMaxMetres
    && a.kneeHeightMetres === b.kneeHeightMetres
    && a.kneeMinMetres === b.kneeMinMetres
    && a.kneeMaxMetres === b.kneeMaxMetres
    && a.legRatio === b.legRatio
    && a.kneeRatio === b.kneeRatio;
}

function sameSnapshot(a: UserProportionsSnapshot | null, b: UserProportionsSnapshot | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.eyeHeightMetres === b.eyeHeightMetres
    && a.standingHeightMetres === b.standingHeightMetres
    && a.hasStandingHeight === b.hasStandingHeight
    && a.eyeHeightSource === b.eyeHeightSource
    && a.skeletonEyeHeightMetres === b.skeletonEyeHeightMetres
    && a.skeletonStandingHeightMetres === b.skeletonStandingHeightMetres
    && a.customProportions === b.customProportions
    && sameMacroProportions(a.macroProportions, b.macroProportions)
    && Boolean(a.armFromControllersAvailable) === Boolean(b.armFromControllersAvailable)
    && Boolean(a.quickMeasureAvailable) === Boolean(b.quickMeasureAvailable)
    && sameHeightCalibration(a.heightCalibration, b.heightCalibration)
    && a.poseAvailability === b.poseAvailability
    && sameStepMounting(a.stepMounting, b.stepMounting)
    && sameAutoBone(a.autobone, b.autobone)
    && sameMeasurements(a.measurements, b.measurements);
}

/** Reactive height, body proportions, and calibration progress backed by the native session. */
export function createLiveProportionsAdapter(adapter: NativeProportionsAdapter): LiveProportionsHandle {
  const cached = signal<{ epoch: ProfileEpoch | null; snapshot: UserProportionsSnapshot | null } | null>(null);
  let disposed = false;

  const commitSnapshot = (epoch: ProfileEpoch | null, next: UserProportionsSnapshot | null) => {
    if (disposed) return;
    const current = cached();
    if (current && current.epoch === epoch && sameSnapshot(current.snapshot, next)) return;
    cached.set({ epoch, snapshot: next });
    const step = next?.stepMounting;
    if (step?.algorithm !== "Quick") return;
    const prev = current?.epoch === epoch ? current.snapshot?.stepMounting : null;
    const sameAttempt = prev && prev.attemptId === step.attemptId;
    if (step.status === "WaitingForMovement" && step.motion === "Step"
      && (!sameAttempt || prev.motion !== "Step")) {
      adapter.onQuickStepCue?.("ready");
    } else if (sameAttempt && isStepRunning(prev) && step.status.startsWith("Error")) {
      adapter.onQuickStepCue?.("failed");
    }
  };

  const refresh = () => {
    if (disposed) return;
    const epoch = adapter.store.profileEpoch();
    commitSnapshot(epoch, parseUserProportionsSnapshot(adapter.getUserProportions()));
  };

  const snapshot = computed(() => {
    const epoch = adapter.store.profileEpoch();
    const current = cached();
    return current && current.epoch === epoch
      ? current.snapshot
      : parseUserProportionsSnapshot(adapter.getUserProportions());
  });

  let timer: ReturnType<typeof setInterval> | null = null;
  const stopTimer = () => {
    if (timer !== null) {
      clearInterval(timer);
      timer = null;
    }
  };

  const dispose = () => {
    disposed = true;
    stopTimer();
  };

  if (adapter.active) {
    effect(() => {
      const current = snapshot();
      const shouldPoll = !disposed && (
        adapter.active!()
        || isHeightRunning(current?.heightCalibration ?? null)
        || isStepRunning(current?.stepMounting ?? null)
        || isAutoBoneRunning(current?.autobone ?? null)
      );
      stopTimer();
      if (!shouldPoll) return;
      timer = setInterval(refresh, 200);
    });
    cleanup(dispose);
  }

  const requireEpoch = (epoch: ProfileEpoch | null): number => {
    if (epoch === null) throw new Error("No active profile loaded.");
    if (epoch !== adapter.store.profileEpoch()) throw new Error("The active profile changed.");
    return epoch;
  };

  return {
    standingHeightMetres: () => snapshot()?.standingHeightMetres ?? null,
    eyeHeightMetres: () => snapshot()?.eyeHeightMetres ?? null,
    eyeHeightSource: () => snapshot()?.eyeHeightSource ?? "unknown",
    hasStandingHeight: () => snapshot()?.hasStandingHeight === true,
    skeletonEyeHeightMetres: () => snapshot()?.skeletonEyeHeightMetres ?? null,
    macroProportions: () => snapshot()?.macroProportions ?? null,
    skeletonStandingHeightMetres: () => snapshot()?.skeletonStandingHeightMetres ?? null,
    customProportions: () => snapshot()?.customProportions ?? false,
    armFromControllersAvailable: () => snapshot()?.armFromControllersAvailable === true,
    quickMeasureAvailable: () => snapshot()?.quickMeasureAvailable === true,
    measurements: () => snapshot()?.measurements ?? null,
    heightCalibration: () => snapshot()?.heightCalibration ?? null,
    poseAvailability: () => snapshot()?.poseAvailability,
    stepMounting: () => snapshot()?.stepMounting ?? null,
    autobone: () => snapshot()?.autobone ?? null,

    async onSaveHeight({ kind, metres, epoch }) {
      const activeEpoch = requireEpoch(epoch);
      if (!adapter.saveHeight) throw new Error("Height editing is unavailable in this session.");
      const result = await adapter.saveHeight(kind, metres, activeEpoch);
      commitSnapshot(activeEpoch, parseUserProportionsSnapshot(result));
    },

    async onSetMacroProportions({ hipHeightMetres, kneeHeightMetres, epoch }) {
      const activeEpoch = requireEpoch(epoch);
      if (!adapter.setMacroProportions) throw new Error("Body proportions editing is unavailable in this session.");
      const result = await adapter.setMacroProportions(
        hipHeightMetres ?? null,
        kneeHeightMetres ?? null,
        activeEpoch,
      );
      commitSnapshot(activeEpoch, parseUserProportionsSnapshot(result));
    },

    onSampleControllerHeight: adapter.sampleControllerHeight
      ? async (preferredSide, referenceGravity) => {
          const raw = await adapter.sampleControllerHeight!(preferredSide, referenceGravity);
          return raw as QuickMeasureSampleResponse;
        }
      : undefined,

    onEvaluateQuickLegMeasure: adapter.evaluateQuickLegMeasure
      ? async (floor, knee, hip) => {
          const raw = await adapter.evaluateQuickLegMeasure!(floor, knee, hip);
          return raw as QuickMeasureEvaluation;
        }
      : undefined,

    onInspectArmLength: adapter.inspectArmLength
      ? async () => {
          const raw = await adapter.inspectArmLength!();
          return raw as ArmMeasureInspection;
        }
      : undefined,

    onEvaluateArmLength: adapter.evaluateArmLengthMeasure
      ? async (samples) => {
          const raw = await adapter.evaluateArmLengthMeasure!(samples);
          return raw as ArmMeasureEvaluation;
        }
      : undefined,

    async onApplyHeight({ heightMetres, epoch }) {
      const activeEpoch = requireEpoch(epoch !== undefined ? epoch : adapter.store.profileEpoch());
      const result = await adapter.setUserHeight(heightMetres, activeEpoch);
      commitSnapshot(activeEpoch, parseUserProportionsSnapshot(result));
    },

    async onCancelHeightCalibration() {
      const epoch = adapter.store.profileEpoch();
      const result = await adapter.cancelHeightCalibration();
      commitSnapshot(epoch, parseUserProportionsSnapshot(result));
    },

    async onCancelStepMounting() {
      const epoch = adapter.store.profileEpoch();
      const result = await adapter.cancelStepMounting();
      commitSnapshot(epoch, parseUserProportionsSnapshot(result));
    },

    async onStartAutoBone({ preserveUserHeight, epoch }) {
      if (!adapter.startAutoBoneRecording) throw new Error("AutoBone is unavailable in this session.");
      const activeEpoch = requireEpoch(epoch);
      const result = await adapter.startAutoBoneRecording(preserveUserHeight, activeEpoch);
      commitSnapshot(activeEpoch, parseUserProportionsSnapshot(result));
    },

    async onFinishAutoBone(jobId) {
      if (!adapter.finishAutoBoneRecording) throw new Error("AutoBone is unavailable in this session.");
      const epoch = adapter.store.profileEpoch();
      const result = await adapter.finishAutoBoneRecording(jobId);
      commitSnapshot(epoch, parseUserProportionsSnapshot(result));
    },

    async onCancelAutoBone(jobId) {
      if (!adapter.cancelAutoBone) throw new Error("AutoBone is unavailable in this session.");
      const epoch = adapter.store.profileEpoch();
      const result = await adapter.cancelAutoBone(jobId);
      commitSnapshot(epoch, parseUserProportionsSnapshot(result));
    },

    async onApplyAutoBone({ jobId, epoch }) {
      if (!adapter.applyAutoBone) throw new Error("AutoBone is unavailable in this session.");
      const activeEpoch = requireEpoch(epoch);
      const result = await adapter.applyAutoBone(jobId, activeEpoch);
      commitSnapshot(activeEpoch, parseUserProportionsSnapshot(result));
    },

    async onChangeProportions({ update, epoch }) {
      const activeEpoch = requireEpoch(epoch);
      const current = snapshot();
      if (!current) throw new Error("Body proportions are unavailable.");
      const updates = resolveProportionUpdate(current.measurements, update);
      if (Object.keys(updates).length === 0) return;
      const result = await adapter.setBoneProportions(updates, false, activeEpoch);
      commitSnapshot(activeEpoch, parseUserProportionsSnapshot(result));
    },

    async onResetDefaults({ epoch }) {
      const activeEpoch = requireEpoch(epoch);
      const result = await adapter.setBoneProportions({}, true, activeEpoch);
      commitSnapshot(activeEpoch, parseUserProportionsSnapshot(result));
    },

    async onExport(options) {
      const activeEpoch = requireEpoch(options.epoch);
      const current = snapshot();
      if (!current) throw new Error("Body proportions are unavailable.");
      if (!adapter.exportProportions || !adapter.pickExportFile) {
        throw new Error("Exporting body proportions is unavailable.");
      }
      const format = options.format ?? "current";
      const path = await adapter.pickExportFile({ ...options, format });
      if (path === null) return null;
      requireEpoch(activeEpoch);
      const bones: Record<string, number> = {};
      for (const row of current.measurements) bones[row.bone] = row.metres;
      const payload = JSON.stringify(
        {
          version: 2,
          eyeHeightMetres: current.eyeHeightMetres,
          eyeHeightSource: current.eyeHeightSource,
          standingHeight: current.hasStandingHeight ? current.standingHeightMetres : undefined,
          bones,
        },
        null,
        2,
      );
      return adapter.exportProportions(payload, path, format);
    },

    async onImport({ epoch }) {
      const activeEpoch = requireEpoch(epoch);
      if (!snapshot()) throw new Error("Body proportions are unavailable.");
      const raw = await (adapter.pickImportFile ?? defaultPickImportFile)();
      if (raw === null) return null;
      requireEpoch(activeEpoch);
      if (!adapter.importProportions) throw new Error("Importing body proportions is unavailable.");
      const result = await adapter.importProportions(raw, activeEpoch) as { snapshot: unknown; legacy: boolean };
      commitSnapshot(activeEpoch, parseUserProportionsSnapshot(result.snapshot));
      return { legacy: result.legacy };
    },

    refresh,
    dispose,
  };
}
