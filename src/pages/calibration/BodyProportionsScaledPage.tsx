import { cleanup, computed, effect, Image, LayoutAnimation, reduceMotion, Scroll, setAccessibilityFocus, signal, Text, View, windowSize, type JSX, type ViewRef } from "nsh";
import { createResetCountdown, type ResetCountdownAudio } from "../../lib/resetCountdown";
import { hasWornArmTracker } from "../../lib/trackerDisplay";
import floorPose from "../../../assets/images/user-height/touch-floor.webp";
import controllerPose from "../../../assets/images/user-height/controller-ok.webp";
import risePose from "../../../assets/images/user-height/stand-still.webp";
import forwardPose from "../../../assets/images/user-height/look-forward-ok.webp";
import {
  AlertDialog,
  Button,
  Collapsible,
  createResizablePaneWidth,
  Icon,
  IconButton,
  PaneResizeHandle,
  Progress,
  PROPORTIONS_PREVIEW_CONTROLS_RESERVE_PX,
  PROPORTIONS_PREVIEW_DEFAULT_WIDTH,
  PROPORTIONS_PREVIEW_MAX_WIDTH,
  PROPORTIONS_PREVIEW_MIN_WIDTH,
  Slider,
  Tabs,
  Tooltip,
} from "../../ui";
import type { ProfileEpoch, Translate } from "../../store";
import type { ProportionMeasurement, ProportionsUpdate } from "./BodyProportionsManualPage";
import { BodyCheckActiveBar, BodyCheckDialog, BodyCheckPanel, type BodyCheckController } from "./BodyCheck";
import { CalibrationError, createCalibrationAction, goBack, goNext, type CalibrationPageProps } from "./CalibrationLayout";
import { ProportionsWorkspaceBar } from "./ProportionsWorkspaceBar";
import type { PhysicalTarget, SymptomTarget } from "./ProportionsGuideSheetOrDialog";
import { QuickLegMeasurePanel, type QuickMeasureEvaluation, type QuickMeasureSample, type QuickMeasureSampleResponse } from "./QuickLegMeasurePanel";
import { ArmLengthMeasurePanel, type ArmMeasureEvaluation, type ArmMeasureEvaluationInput, type ArmMeasureInspection, type MeasurementAssistantRequest } from "./ArmLengthMeasurePanel";

export interface HeightCalibrationState {
  readonly status: "None" | "RecordingFloor" | "WaitingForControllerPitch" | "WaitingForRise"
    | "WaitingForForwardLook" | "RecordingHeight" | "Done" | "ErrorTimeout" | "ErrorTooSmall" | "ErrorTooHigh";
  readonly eyeHeightMetres?: number;
}

export type EyeHeightSource = "estimated" | "manual" | "measured" | "unknown";

export interface MacroProportions {
  readonly hipHeightMetres: number;
  readonly hipMinMetres: number;
  readonly hipMaxMetres: number;
  readonly kneeHeightMetres: number;
  readonly kneeMinMetres: number;
  readonly kneeMaxMetres: number;
  readonly legRatio: number;
  readonly kneeRatio: number;
}

export interface SaveHeightEvent {
  kind: "standing" | "eye" | "clear" | "match_eye";
  metres: number;
  epoch: ProfileEpoch | null;
}

export interface SetMacroProportionsEvent {
  hipHeightMetres?: number | null;
  kneeHeightMetres?: number | null;
  epoch: ProfileEpoch | null;
}

export interface BodyProportionsScaledPageProps extends CalibrationPageProps {
  /** Standalone route mode (outside the onboarding wizard). */
  alonePage?: boolean;
  showGameOffsets?: boolean;
  gameOffsetsActive?: boolean;
  developerMode?: boolean;
  heightMetres?: number | null;
  hasStandingHeight?: boolean;
  eyeHeightMetres?: number | null;
  skeletonEyeHeightMetres?: number | null;
  eyeHeightSource?: EyeHeightSource;
  macroProportions?: MacroProportions | null;
  hipsWidth?: ProportionMeasurement | null;
  upperArm?: ProportionMeasurement | null;
  lowerArm?: ProportionMeasurement | null;
  onSaveHeight?: (event: SaveHeightEvent) => void | Promise<void>;
  onSetMacroProportions?: (event: SetMacroProportionsEvent) => void | Promise<void>;
  onSampleControllerHeight?: (
    preferredSide: "left" | "right" | null,
    referenceGravity: readonly [number, number, number] | null,
  ) => Promise<QuickMeasureSampleResponse>;
  /** Optional read-only poller for live controller tilt feedback while positioning. */
  onPollControllerTilt?: (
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
  vrGuidanceAvailable?: boolean;
  vrGuidanceDefault?: boolean;
  onMeasurementAssistant?: MeasurementAssistantRequest;
  onRefreshProportions?: () => void;
  onResetDefaults?: (event: { epoch: ProfileEpoch | null }) => void | Promise<void>;
  heightCalibration?: HeightCalibrationState | null;
  heightCalibrationAvailable?: boolean;
  /** Whether a fresh, synchronized room-space Driver controller is live for 3-point Quick Measure. */
  quickMeasureAvailable?: boolean;
  customProportions?: boolean;
  skeletonSlot?: JSX.Element | (() => JSX.Element);
  skeletonMesh?: boolean;
  onResetCamera?: () => void;
  onToggleSkeletonMesh?: () => void;
  /** Switch eye height to an estimate from standing height and proportionally scale the skeleton. */
  onApplyHeight?: (event: { heightMetres: number; epoch?: ProfileEpoch | null }) => void | Promise<void>;
  onCancelHeightCalibration?: () => void | Promise<void>;
  /** Whether an active positional HMD and at least one live 6DoF wrist controller are ready to measure arm reach. */
  armFromControllersAvailable?: boolean;
  /** Persist proportion updates (used for measuring arm lengths directly from controllers). */
  onChangeProportions?: (event: { update: ProportionsUpdate; epoch: ProfileEpoch | null }) => void | Promise<void>;
  /** Full reset countdown delay in milliseconds (defaults to 3000 ms). */
  fullResetDelayMs?: number | (() => number | undefined);
  /** Desktop audio cue player for reset countdowns. */
  audio?: ResetCountdownAudio;
  /** Shared VR BodyCheck controller persisted across Body Proportions workspace tabs. */
  bodyCheckController?: BodyCheckController;
  previewWidth?: number;
  onPreviewWidthChange?: (width: number) => void;
}

type Unit = "metric" | "imperial";
const metrePerInch = 0.0254;
const eyeHeightRatio = 0.936;
const defaultStandingHeight = 1.65;
const minStandingHeight = 0.97;
const maxStandingHeight = 2.56;
const minEyeHeight = 0.9;
const maxEyeHeight = 2.5;
const eyeMismatchThresholdMetres = 0.015;

const sourceKeys = {
  estimated: "calibration-height-estimated",
  manual: "calibration-height-manual_source",
  measured: "calibration-height-measured_source",
  unknown: "calibration-height-unknown",
} as const;

const phases = {
  RecordingFloor: { copy: "RECORDING_FLOOR", progress: 0, image: floorPose },
  WaitingForControllerPitch: { copy: "WAITING_FOR_CONTROLLER_PITCH", progress: 0, image: controllerPose },
  WaitingForRise: { copy: "WAITING_FOR_RISE", progress: 40, image: risePose },
  WaitingForForwardLook: { copy: "WAITING_FOR_FW_LOOK", progress: 60, image: forwardPose },
  RecordingHeight: { copy: "RECORDING_HEIGHT", progress: 80, image: risePose },
} as const;
const errors = { ErrorTimeout: "ERROR_TIMEOUT", ErrorTooSmall: "ERROR_TOO_SMALL", ErrorTooHigh: "ERROR_TOO_HIGH" } as const;

function formatHeight(metres: number, unit: Unit): string {
  if (unit === "metric") {
    return `${metres.toFixed(2)} m`;
  }
  const totalInches = Math.round(metres / metrePerInch);
  const feet = Math.floor(totalInches / 12);
  const inches = totalInches % 12;
  return `${feet}' ${inches}"`;
}

function formatCm(metres: number): string {
  return `${(metres * 100).toFixed(1)} cm`;
}

function clampValue(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value));
}

/** L1 physical body proportions page: standing height, eye-height-conserving hip & knee sliders, and VR measurement. */
export function BodyProportionsScaledPage(props: BodyProportionsScaledPageProps) {
  const unit = signal<Unit>("metric");
  const eyeDetailsOpen = signal(false);
  const quickMeasureOpen = signal(false);
  const quickMeasureBusy = signal(false);
  const quickMeasureAppliedEpoch = signal<ProfileEpoch | null>(null);
  const armMeasureOpen = signal(false);
  const armMeasureBusy = signal(false);
  const armMeasureAppliedEpoch = signal<ProfileEpoch | null>(null);
  const previewCollapsedCompact = signal(false);
  const hipDraft = signal<{ epoch: ProfileEpoch | null; value: number } | null>(null);
  const kneeDraft = signal<{ epoch: ProfileEpoch | null; value: number } | null>(null);
  const hipsWidthDraft = signal<{ epoch: ProfileEpoch | null; value: number } | null>(null);
  const armLengthDraft = signal<{ epoch: ProfileEpoch | null; value: number } | null>(null);
  const upperArmDraft = signal<{ epoch: ProfileEpoch | null; value: number } | null>(null);
  const fullResetPending = signal(false);
  const action = createCalibrationAction();
  const t: Translate = (key, args) => props.store.t(key, args);
  const status = computed(() => props.heightCalibration?.status ?? "None");
  const dockedLayout = computed(() => windowSize().width >= 1024);
  let previewOnLeft = false;
  const previewPane = createResizablePaneWidth({
    controlledWidth: () => props.previewWidth,
    bounds: {
      defaultWidth: PROPORTIONS_PREVIEW_DEFAULT_WIDTH,
      minWidth: PROPORTIONS_PREVIEW_MIN_WIDTH,
      maxWidth: PROPORTIONS_PREVIEW_MAX_WIDTH,
      reservePx: PROPORTIONS_PREVIEW_CONTROLS_RESERVE_PX,
    },
    onCommit: (width) => props.onPreviewWidthChange?.(width),
  });
  const bodyCheck = props.bodyCheckController;
  const showDockedBodyCheck = computed(() =>
    Boolean(bodyCheck?.available() && dockedLayout() && bodyCheck.state() !== "off" && bodyCheck.panelOpen()),
  );
  const showBodyCheckTabs = computed(() =>
    Boolean(props.skeletonSlot && bodyCheck?.available() && dockedLayout() && bodyCheck.active()),
  );
  const showActiveBodyCheckBar = computed(() =>
    Boolean(bodyCheck?.available() && bodyCheck.active() && !bodyCheck.panelOpen()),
  );
  const animatePane = () => {
    if (!reduceMotion()) {
      LayoutAnimation.configureNext(LayoutAnimation.create(160, "easeInEaseOut", "opacity"));
    }
  };

  const phase = computed(() => {
    const current = status();
    switch (current) {
      case "RecordingFloor":
      case "WaitingForControllerPitch":
      case "WaitingForRise":
      case "WaitingForForwardLook":
      case "RecordingHeight":
        return phases[current];
      default:
        return null;
    }
  });
  bodyCheck?.registerDockedHost(() => dockedLayout() && phase() === null);

  const eye = () => props.eyeHeightMetres ?? props.heightCalibration?.eyeHeightMetres ?? defaultStandingHeight * eyeHeightRatio;
  const skeletonEye = () => props.skeletonEyeHeightMetres ?? eye();
  const skeletonStanding = () => skeletonEye() / eyeHeightRatio;
  const standing = () => (props.hasStandingHeight ? (props.heightMetres ?? skeletonStanding()) : skeletonStanding());
  const eyeSource = (): EyeHeightSource => props.eyeHeightSource ?? "unknown";
  const skeletonEyeDiverged = () => Math.abs(skeletonEye() - eye()) > 0.005;
  const standingSourceKey = () => {
    if (props.hasStandingHeight) return sourceKeys.manual;
    if (skeletonEyeDiverged()) return "calibration-height-from_skeleton";
    if (eyeSource() === "measured") return sourceKeys.measured;
    return sourceKeys.estimated;
  };
  const eyeLocked = () => eyeSource() !== "estimated";
  const eyeMismatch = () => Math.abs(skeletonEye() - eye()) > eyeMismatchThresholdMetres;
  const canAdoptSkeletonEye = () => skeletonEye() >= minEyeHeight && skeletonEye() <= maxEyeHeight;

  const fullResetCountdown = createResetCountdown<"Full">();
  const busy = () => !!phase() || action.busy() || fullResetPending();
  const parentLocked = () => busy() || !!fullResetCountdown.counting();
  const locked = () => parentLocked() || quickMeasureBusy() || armMeasureBusy();
  props.bindNextEnabled?.(() => !locked());
  const devicesReady = () => props.heightCalibrationAvailable ?? props.armFromControllersAvailable ?? false;
  const quickMeasureReady = () => props.quickMeasureAvailable ?? false;
  const isStandalone = () => props.alonePage ?? !props.onNext;
  const quickMeasureApplied = () => quickMeasureAppliedEpoch() !== null && quickMeasureAppliedEpoch() === props.store.profileEpoch();
  const armMeasureApplied = () => armMeasureAppliedEpoch() !== null && armMeasureAppliedEpoch() === props.store.profileEpoch();
  const quickMeasureSessionKey = () => {
    const m = props.macroProportions;
    return `${props.store.profileEpoch() ?? "none"}:${skeletonEye().toFixed(4)}:${m?.hipMinMetres.toFixed(4) ?? ""}:${m?.hipMaxMetres.toFixed(4) ?? ""}`;
  };

  const hipValue = () => {
    const m = props.macroProportions;
    if (!m) return 0;
    const draft = hipDraft();
    const raw = draft && draft.epoch === props.store.profileEpoch() ? draft.value : m.hipHeightMetres;
    return clampValue(raw, m.hipMinMetres, m.hipMaxMetres);
  };
  const kneeValue = () => {
    const m = props.macroProportions;
    if (!m) return 0;
    const draft = kneeDraft();
    const raw = draft && draft.epoch === props.store.profileEpoch() ? draft.value : m.kneeHeightMetres;
    return clampValue(raw, m.kneeMinMetres, m.kneeMaxMetres);
  };
  const hipsWidthRange = () => {
    const hw = props.hipsWidth;
    if (!hw) return null;
    const min = clampValue(Math.min(0.10, hw.metres), hw.minMetres, hw.maxMetres);
    const max = clampValue(Math.max(0.50, hw.metres), hw.minMetres, hw.maxMetres);
    return { min, max };
  };
  const hipsWidthValue = () => {
    const hw = props.hipsWidth;
    const range = hipsWidthRange();
    if (!hw || !range) return 0;
    const draft = hipsWidthDraft();
    const raw = draft && draft.epoch === props.store.profileEpoch() ? draft.value : hw.metres;
    return clampValue(raw, range.min, range.max);
  };
  const showArmSliders = computed(() =>
    Boolean(props.upperArm && props.lowerArm && hasWornArmTracker(props.store)),
  );
  const armLengthRange = () => {
    const u = props.upperArm;
    const l = props.lowerArm;
    if (!u || !l) return null;
    const total = u.metres + l.metres;
    const minBound = u.minMetres + l.minMetres;
    const maxBound = u.maxMetres + l.maxMetres;
    const min = clampValue(Math.min(0.30, total), minBound, maxBound);
    const max = clampValue(Math.max(0.95, total), minBound, maxBound);
    return { min, max, total };
  };
  const armLengthValue = () => {
    const range = armLengthRange();
    if (!range) return 0;
    const draft = armLengthDraft();
    const raw = draft && draft.epoch === props.store.profileEpoch() ? draft.value : range.total;
    return clampValue(raw, range.min, range.max);
  };
  const upperArmRange = () => {
    const u = props.upperArm;
    const l = props.lowerArm;
    if (!u || !l) return null;
    const total = u.metres + l.metres;
    if (total <= 1e-4) return null;
    const hardMin = Math.max(u.minMetres, total - l.maxMetres);
    const hardMax = Math.min(u.maxMetres, total - l.minMetres);
    if (hardMax <= hardMin + 1e-4) return null;
    const min = clampValue(Math.min(u.metres, total * 0.30), hardMin, hardMax);
    const max = clampValue(Math.max(u.metres, total * 0.70), hardMin, hardMax);
    return { min, max, total };
  };
  const upperArmValue = () => {
    const u = props.upperArm;
    const range = upperArmRange();
    if (!u || !range) return 0;
    const draft = upperArmDraft();
    const raw = draft && draft.epoch === props.store.profileEpoch() ? draft.value : u.metres;
    return clampValue(raw, range.min, range.max);
  };
  const upperArmPercent = () => {
    const range = upperArmRange();
    if (!range || range.total <= 1e-4) return 50;
    return Math.round((upperArmValue() / range.total) * 100);
  };

  function stepHeight(target: "standing" | "eye", delta: number) {
    const save = props.onSaveHeight;
    if (!save || locked()) return;
    const step = unit() === "metric" ? 0.01 : metrePerInch;
    const base = target === "eye" ? eye() : standing();
    const min = target === "eye" ? minEyeHeight : minStandingHeight;
    const max = target === "eye" ? maxEyeHeight : maxStandingHeight;
    const rounded = Math.round(base / step) * step;
    const metres = clampValue(rounded + delta, min, max);
    const epoch = props.store.profileEpoch();
    void action.run(() => save({ kind: target, metres, epoch }), t("calibration-height-apply_error"));
  }

  function clearStandingHeight() {
    const save = props.onSaveHeight;
    if (!save || locked()) return;
    const epoch = props.store.profileEpoch();
    void action.run(() => save({ kind: "clear", metres: 0, epoch }), t("calibration-height-apply_error"));
  }

  function matchSkeletonToEyeHeight() {
    const save = props.onSaveHeight;
    if (!save || locked()) return;
    const epoch = props.store.profileEpoch();
    void action.run(() => save({ kind: "match_eye", metres: eye(), epoch }), t("calibration-height-apply_error"));
  }

  function adoptSkeletonEyeHeight() {
    const save = props.onSaveHeight;
    if (!save || locked() || !canAdoptSkeletonEye()) return;
    const epoch = props.store.profileEpoch();
    void action.run(() => save({ kind: "eye", metres: skeletonEye(), epoch }), t("calibration-height-apply_error"));
  }

  function useStandingEstimate() {
    const apply = props.onApplyHeight;
    if (!apply || !props.hasStandingHeight || locked()) return;
    const epoch = props.store.profileEpoch();
    const heightMetres = standing();
    void action.run(async () => {
      if (eyeLocked()) {
        const result = await AlertDialog.show({
          title: t("calibration-height-use_standing_estimate"),
          description: t("calibration-height-scale_warning"),
          actions: [
            { id: "cancel", label: t("step_mounting-cancel"), role: "cancel" },
            { id: "scale", label: t("calibration-height-use_standing_estimate"), role: "destructive" },
          ],
        });
        if (result.action !== "scale" || props.store.profileEpoch() !== epoch) return;
      }
      await apply({ heightMetres, epoch });
    }, t("calibration-height-apply_error"));
  }

  function resetToStandardProportions() {
    const reset = props.onResetDefaults;
    if (!reset || locked()) return;
    const epoch = props.store.profileEpoch();
    void action.run(async () => {
      const result = await AlertDialog.show({
        title: t(props.customProportions ? "calibration-height-replace_title" : "calibration-height-reset_title"),
        description: t("calibration-proportions-reset_desc"),
        actions: [
          { id: "cancel", label: t("step_mounting-cancel"), role: "cancel" },
          { id: "reset", label: t("calibration-height-replace_confirm"), role: "destructive" },
        ],
      });
      if (result.action !== "reset" || props.store.profileEpoch() !== epoch) return;
      await reset({ epoch });
    }, t("calibration-height-apply_error"));
  }

  function commitMacro(patch: { hipHeightMetres?: number; kneeHeightMetres?: number }, gestureEpoch: ProfileEpoch | null) {
    const save = props.onSetMacroProportions;
    if (!save || locked() || gestureEpoch === null || gestureEpoch !== props.store.profileEpoch()) return;
    void action.run(
      () => save({ ...patch, epoch: gestureEpoch }),
      t("calibration-proportions-save_error"),
    );
  }

  function commitHipsWidth(metres: number, gestureEpoch: ProfileEpoch | null) {
    const save = props.onChangeProportions;
    if (!save || locked() || gestureEpoch === null || gestureEpoch !== props.store.profileEpoch()) return;
    void action.run(
      () => save({ update: { kind: "length", bone: "HIPS_WIDTH", metres }, epoch: gestureEpoch }),
      t("calibration-proportions-save_error"),
    );
  }

  function commitArmLength(metres: number, gestureEpoch: ProfileEpoch | null) {
    const save = props.onChangeProportions;
    if (!save || locked() || gestureEpoch === null || gestureEpoch !== props.store.profileEpoch()) return;
    void action.run(
      () => save({ update: { kind: "groupLength", group: "arms", metres }, epoch: gestureEpoch }),
      t("calibration-proportions-save_error"),
    );
  }

  function commitUpperArmSplit(metres: number, gestureEpoch: ProfileEpoch | null) {
    const save = props.onChangeProportions;
    const range = upperArmRange();
    if (!save || !range || locked() || gestureEpoch === null || gestureEpoch !== props.store.profileEpoch()) return;
    const ratio = clampValue(metres / range.total, 0, 1);
    void action.run(
      () => save({ update: { kind: "groupRatio", group: "arms", bone: "UPPER_ARM", ratio }, epoch: gestureEpoch }),
      t("calibration-proportions-save_error"),
    );
  }

  function start() {
    if (locked() || !devicesReady()) return;
    void action.run(() => props.store.startHeightCalibration(), t("calibration-height-start_error"));
  }

  function resolveCountdownDelayMs() {
    return typeof props.fullResetDelayMs === "function"
      ? (props.fullResetDelayMs() ?? 3_000)
      : (props.fullResetDelayMs ?? 3_000);
  }

  async function executeFullReset() {
    if (busy()) return;
    fullResetPending.set(true);
    try {
      await props.store.requestReset({ kind: "Full" });
    } catch (cause) {
      action.error.set(cause instanceof Error ? cause.message : t("calibration-mounting-full_reset_error"));
    } finally {
      fullResetPending.set(false);
    }
  }

  function runFullReset() {
    if (busy() || quickMeasureBusy() || armMeasureBusy()) return;
    action.error.set(null);
    fullResetCountdown.start(
      "Full",
      resolveCountdownDelayMs(),
      () => { void executeFullReset(); },
      { audio: props.audio, soundType: "full" },
    );
  }

  function toggleQuickMeasure() {
    animatePane();
    quickMeasureAppliedEpoch.set(null);
    const opening = !quickMeasureOpen();
    if (opening && armMeasureOpen()) {
      armMeasureBusy.set(false);
      armMeasureOpen.set(false);
    }
    quickMeasureOpen.set(opening);
  }

  function toggleArmMeasure() {
    animatePane();
    armMeasureAppliedEpoch.set(null);
    const opening = !armMeasureOpen();
    if (opening && quickMeasureOpen()) {
      quickMeasureBusy.set(false);
      quickMeasureOpen.set(false);
    }
    armMeasureOpen.set(opening);
  }

  const bigDelta = () => (unit() === "metric" ? 0.1 : 12 * metrePerInch);
  const smallDelta = () => (unit() === "metric" ? 0.01 : metrePerInch);
  const bigLabel = () => (unit() === "metric" ? "10" : "1");
  const smallLabel = () => "1";
  const bigUnit = () => (unit() === "metric" ? "cm" : "ft");
  const smallUnit = () => (unit() === "metric" ? "cm" : "in");
  const compact = () => props.router.breakpoints().compactShell;
  const showGameOffsets = () => props.showGameOffsets ?? isStandalone();
  const controls: Partial<Record<PhysicalTarget, { node: ViewRef; focus(): void }>> = {};
  const highlighted = signal<PhysicalTarget | null>(null);
  let clearFeedback: number | undefined;
  cleanup(() => clearTimeout(clearFeedback));

  function diagnose(target: SymptomTarget) {
    if (target === "game-offsets") {
      props.router.navigate("/onboarding/body-proportions/game-offsets", { alonePage: isStandalone() });
      return;
    }
    const control = controls[target];
    if (!control) return;
    highlighted.set(target);
    control.node.reveal({ vertical: "center", animated: !reduceMotion() });
    control.focus();
    setAccessibilityFocus(control.node);
    clearTimeout(clearFeedback);
    clearFeedback = setTimeout(() => highlighted.set(null), 3000);
  }

  effect(() => {
    const highlight = props.router.highlightedSetting?.();
    if (highlight?.route !== "/onboarding/body-proportions/scaled" || phase()) return;
    const target = highlight.label;
    if (target !== "height" && target !== "hip" && target !== "knee") return;
    if (target !== "height" && !props.macroProportions) return;
    const frame = requestAnimationFrame(() => {
      diagnose(target);
      props.router.clearHighlight?.();
    });
    return () => cancelAnimationFrame(frame);
  });

  const adjustStanding = (direction: "minus" | "plus", size: "big" | "small") => {
    const minus = direction === "minus";
    const big = size === "big";
    const value = () => `${minus ? "−" : "+"}${big ? bigLabel() : smallLabel()}`;
    const suffix = () => (big ? bigUnit() : smallUnit());
    return (
      <Button
        testID={`height-step-${direction}-${size}`}
        variant="secondary"
        class={compact() ? "min-h-12 flex-1 flex-col gap-0 rounded-lg py-2" : "w-16 flex-col gap-0 rounded-lg py-2"}
        accessibilityLabel={`${t("calibration-height-standing")} ${value()} ${suffix()}`}
        disabled={!props.onSaveHeight || locked() || (minus ? standing() <= minStandingHeight + 1e-4 : standing() >= maxStandingHeight - 1e-4)}
        onPress={() => stepHeight("standing", (minus ? -1 : 1) * (big ? bigDelta() : smallDelta()))}
      >
        <Text class="text-(length:--type-base) font-bold tabular-nums text-foreground">{value()}</Text>
        <Text class="text-(length:--type-xs) text-muted-foreground">{suffix()}</Text>
      </Button>
    );
  };

  const adjustEye = (direction: "minus" | "plus", size: "big" | "small") => {
    const minus = direction === "minus";
    const big = size === "big";
    const value = () => `${minus ? "−" : "+"}${big ? bigLabel() : smallLabel()}`;
    const suffix = () => (big ? bigUnit() : smallUnit());
    return (
      <Button
        testID={`height-eye-step-${direction}-${size}`}
        size="sm"
        variant="secondary"
        class="min-w-12 rounded-md px-2"
        accessibilityLabel={`${t("calibration-height-eye")} ${value()} ${suffix()}`}
        label={`${value()} ${suffix()}`}
        disabled={!props.onSaveHeight || locked() || (minus ? eye() <= minEyeHeight + 1e-4 : eye() >= maxEyeHeight - 1e-4)}
        onPress={() => stepHeight("eye", (minus ? -1 : 1) * (big ? bigDelta() : smallDelta()))}
      />
    );
  };

  const renderFullResetButton = (fullWidth: boolean) => (
    <Button
      testID="scaled-full-reset"
      size={fullWidth ? "md" : "sm"}
      variant="secondary"
      icon={fullResetCountdown.counting() ? undefined : "reset"}
      class={`${fullWidth ? "min-h-12 flex-1 rounded-lg" : ""} ${fullResetCountdown.counting() ? "border-2 border-ring" : ""}`.trim() || undefined}
      accessibilityLabel={t("reset-full")}
      label={fullResetCountdown.counting() ? `${fullResetCountdown.counting()!.secondsLeft}s` : t("reset-full")}
      busy={fullResetPending()}
      disabled={busy() || quickMeasureBusy() || armMeasureBusy()}
      onPress={runFullReset}
    />
  );

  const renderManual = () => (
    <View class="min-h-0 flex-1 flex-col bg-background">
      <If when={isStandalone() || props.bindNextEnabled}>
        <ProportionsWorkspaceBar
          active="scaled"
          wizard={!isStandalone()}
          includeGameOffsets={showGameOffsets()}
          gameOffsetsActive={props.gameOffsetsActive}
          developerMode={props.developerMode}
          hasSliders={!!props.macroProportions}
          onSymptom={diagnose}
          router={props.router}
          t={t}
          disabled={locked()}
          bodyCheck={bodyCheck}
          onBeforeLayoutChange={animatePane}
        />
      </If>
      <View
        class="min-h-0 flex-1 flex-col lg:flex-row"
        onLayout={({ bounds }) => previewPane.setContainerWidth(bounds.size.width)}
      >
        {/* Left Pane: Unobstructed Scrollable Form + Pinned Footer */}
        <View
          class="min-h-0 min-w-0 flex-1 flex-col"
          onLayout={({ bounds }) => {
            previewOnLeft = bounds.origin.x > 0;
          }}
        >
          <If when={!bodyCheck?.globalHosted && showActiveBodyCheckBar() ? bodyCheck ?? null : null}>
          {(ctrl) => (
            <View class="shrink-0 border-b border-border px-3 py-2 sm:px-4">
              <BodyCheckActiveBar
                controller={ctrl()}
                showQuickLayers={dockedLayout()}
                onBeforeLayoutChange={animatePane}
              />
            </View>
          )}
        </If>

        <Scroll class="min-h-0 flex-1" contentClass="px-3 py-3 sm:px-4">
          <View class="mx-auto w-full max-w-2xl gap-2">
            <View class="gap-2 rounded-xl border border-border bg-card p-3">
              <View class="flex-row items-center justify-between gap-2">
                <Text class="text-(length:--type-sm) font-semibold text-foreground">{t("calibration-height-standing")}</Text>
                <Text testID="height-source" class="text-(length:--type-xs) text-muted-foreground">{t(standingSourceKey())}</Text>
              </View>
              <If when={!props.hasStandingHeight && !props.customProportions && eyeSource() !== "measured" && eyeSource() !== "manual"}>
                <Text class="text-(length:--type-xs) text-muted-foreground">{t("calibration-height-tip")}</Text>
              </If>
              <View class="flex-row items-stretch gap-2">
                <If when={!compact()}>{adjustStanding("minus", "big")}{adjustStanding("minus", "small")}</If>
                <View class="min-w-0 flex-1 flex-row items-center justify-between gap-2 rounded-lg bg-secondary/70 px-3 py-2">
                  <View class="min-w-0 flex-1 items-center">
                    <Text testID="height-readout" class="text-(length:--type-2xl) font-bold tabular-nums text-foreground">
                      {formatHeight(standing(), unit())}
                    </Text>
                  </View>
                  <View class={compact() ? "flex-row gap-1" : "gap-1"}>
                    <Button size="sm" variant={unit() === "metric" ? "primary" : "ghost"} class="min-h-8 min-w-12 rounded px-2"
                      label={t("calibration-unit-metric")} onPress={() => unit.set("metric")} />
                    <Button size="sm" variant={unit() === "imperial" ? "primary" : "ghost"} class="min-h-8 min-w-12 rounded px-2"
                      label={t("calibration-unit-imperial")} onPress={() => unit.set("imperial")} />
                  </View>
                </View>
                <If when={!compact()}>{adjustStanding("plus", "small")}{adjustStanding("plus", "big")}</If>
              </View>
              <If when={compact()}>
                <View class="flex-row items-stretch gap-2">
                  {adjustStanding("minus", "big")}{adjustStanding("minus", "small")}{adjustStanding("plus", "small")}{adjustStanding("plus", "big")}
                </View>
              </If>
              <If when={eyeLocked() && props.hasStandingHeight}>
                <View class="flex-row flex-wrap items-center justify-between gap-2 rounded-lg bg-secondary/50 px-3 py-2">
                  <Text class="min-w-0 flex-1 text-(length:--type-xs) text-muted-foreground">{t("calibration-height-eye_locked")}</Text>
                  <If when={props.onApplyHeight}>
                    <Button
                      testID="height-scale"
                      size="sm"
                      variant="secondary"
                      label={t("calibration-height-use_standing_estimate")}
                      disabled={locked()}
                      onPress={useStandingEstimate}
                    />
                  </If>
                </View>
              </If>
            </View>

            {/* Primary VR Height Calibration CTA */}
            <View class="flex-row flex-wrap items-center gap-2">
              <Button
                testID="start-height-calibration"
                ref={(node) => { controls.height = { node, focus: () => node.focus() }; }}
                variant="primary"
                class={`min-w-44 flex-1 rounded-lg pointer-coarse:min-h-12 ${highlighted() === "height" ? "ring-1 ring-primary" : ""}`}
                label={t("calibration-height-measure_vr")}
                disabled={!devicesReady() || locked()}
                busy={action.busy()}
                onPress={start}
              />
            </View>
            <If when={highlighted() === "height" && devicesReady()}>
              <Text accessibilityLiveRegion="polite" class="text-(length:--type-xs) text-foreground">{t("calibration-guide-height")}</Text>
            </If>
            <If when={!devicesReady()}>
              <Text class="text-(length:--type-xs) text-muted-foreground">{t("calibration-height-devices_required")}</Text>
            </If>
            <If when={status() === "Done"}>
              <Text accessibilityLiveRegion="polite" class="text-(length:--type-xs) text-success">{t("calibration-height-eye_saved")}</Text>
            </If>
            <If when={status() in errors}>
              <Text accessibilityLiveRegion="polite" class="text-(length:--type-xs) text-destructive">
                {t(`onboarding-user_height-calibration-${errors[status() as keyof typeof errors]}`)}
              </Text>
            </If>

            {/* Eye Height Mismatch Warning */}
            <If when={eyeMismatch()}>
              <View testID="height-eye-mismatch" class="flex-row flex-wrap items-center justify-between gap-2 rounded-lg border border-warning/40 bg-warning/10 px-3 py-2">
                <Text class="min-w-0 flex-1 text-(length:--type-xs) text-foreground">
                  {t("calibration-height-eye_mismatch", {
                    skeletonCm: (skeletonEye() * 100).toFixed(1),
                    eyeCm: (eye() * 100).toFixed(1),
                  })}
                </Text>
                <If when={props.onSaveHeight}>
                  <View class="flex-row flex-wrap items-center gap-1.5">
                    <If when={canAdoptSkeletonEye()}>
                      <Button
                        testID="height-adopt-skeleton-eye"
                        size="sm"
                        variant="secondary"
                        label={t("calibration-height-adopt_skeleton_eye")}
                        disabled={locked()}
                        onPress={adoptSkeletonEyeHeight}
                      />
                    </If>
                    <Button
                      testID="height-match-eye"
                      size="sm"
                      variant="secondary"
                      label={t("calibration-height-match_eye")}
                      disabled={locked()}
                      onPress={matchSkeletonToEyeHeight}
                    />
                  </View>
                </If>
              </View>
            </If>

            {/* L1 Macro Proportions Sliders (Hip Height, Knee Height, Hips Width, and conditional Arm Proportions) */}
            <If when={props.macroProportions || props.hipsWidth || showArmSliders()}>
              <Each of={[props.store.profileEpoch() ?? -1]} key={(epochKey) => epochKey}>
                {() => (
                  <View testID="macro-proportions-section" class="gap-2 rounded-xl border border-border bg-card p-3">
                    <If when={props.macroProportions}>
                      {(macro) => (
                        <>
                          <View class={`gap-1 rounded-md ${highlighted() === "hip" ? "ring-1 ring-primary" : ""}`}>
                            <View class="flex-row items-baseline justify-between gap-2">
                              <Text class="text-(length:--type-sm) font-medium text-foreground">{t("calibration-height-macro_hip")}</Text>
                              <Text testID="macro-hip-readout" class="text-(length:--type-sm) font-semibold tabular-nums text-foreground">
                                {formatCm(hipValue())}
                              </Text>
                            </View>
                            <Slider
                              testID="macro-hip-slider"
                              ref={(slider) => { controls.hip = slider; }}
                              tooltip={<Tooltip label={t("calibration-height-macro_hip_hint")} />}
                              accessibilityLabel={t("calibration-height-macro_hip")}
                              min={macro().hipMinMetres}
                              max={macro().hipMaxMetres}
                              step={0.005}
                              value={hipValue()}
                              disabled={!props.onSetMacroProportions || locked() || props.store.profileEpoch() === null || macro().hipMaxMetres <= macro().hipMinMetres + 1e-4}
                              onChange={({ value }) => {
                                const prev = hipDraft();
                                hipDraft.set({
                                  epoch: prev ? prev.epoch : props.store.profileEpoch(),
                                  value: Number(value),
                                });
                              }}
                              onChangeEnd={({ value }) => {
                                const startEpoch = hipDraft()?.epoch ?? props.store.profileEpoch();
                                const metres = Number(value);
                                hipDraft.set(null);
                                commitMacro({ hipHeightMetres: metres }, startEpoch);
                              }}
                            />
                            <If when={highlighted() === "hip"}>
                              <Text testID="scaled-hip-advice" accessibilityLiveRegion="polite" class="text-(length:--type-xs) text-foreground">{t("calibration-guide-hip_fix")}</Text>
                            </If>
                          </View>

                          <View class={`gap-1 rounded-md ${highlighted() === "knee" ? "ring-1 ring-primary" : ""}`}>
                            <View class="flex-row items-baseline justify-between gap-2">
                              <Text class="text-(length:--type-sm) font-medium text-foreground">{t("calibration-height-macro_knee")}</Text>
                              <Text testID="macro-knee-readout" class="text-(length:--type-sm) font-semibold tabular-nums text-foreground">
                                {formatCm(kneeValue())}
                              </Text>
                            </View>
                            <Slider
                              testID="macro-knee-slider"
                              ref={(slider) => { controls.knee = slider; }}
                              tooltip={<Tooltip label={t("calibration-height-macro_knee_hint")} />}
                              accessibilityLabel={t("calibration-height-macro_knee")}
                              min={macro().kneeMinMetres}
                              max={macro().kneeMaxMetres}
                              step={0.005}
                              value={kneeValue()}
                              disabled={!props.onSetMacroProportions || locked() || props.store.profileEpoch() === null || macro().kneeMaxMetres <= macro().kneeMinMetres + 1e-4}
                              onChange={({ value }) => {
                                const prev = kneeDraft();
                                kneeDraft.set({
                                  epoch: prev ? prev.epoch : props.store.profileEpoch(),
                                  value: Number(value),
                                });
                              }}
                              onChangeEnd={({ value }) => {
                                const startEpoch = kneeDraft()?.epoch ?? props.store.profileEpoch();
                                const metres = Number(value);
                                kneeDraft.set(null);
                                commitMacro({ kneeHeightMetres: metres }, startEpoch);
                              }}
                            />
                            <If when={highlighted() === "knee"}>
                              <Text testID="scaled-knee-advice" accessibilityLiveRegion="polite" class="text-(length:--type-xs) text-foreground">{t("calibration-guide-knee_fix")}</Text>
                            </If>
                          </View>
                        </>
                      )}
                    </If>

                    <If when={hipsWidthRange()}>
                      {(range) => (
                        <View class="gap-1 rounded-md">
                          <View class="flex-row items-baseline justify-between gap-2">
                            <Text class="text-(length:--type-sm) font-medium text-foreground">{t("skeleton_bone-HIPS_WIDTH")}</Text>
                            <Text testID="macro-hips-width-readout" class="text-(length:--type-sm) font-semibold tabular-nums text-foreground">
                              {formatCm(hipsWidthValue())}
                            </Text>
                          </View>
                          <Slider
                            testID="macro-hips-width-slider"
                            tooltip={<Tooltip label={t("skeleton_bone-HIPS_WIDTH-desc")} />}
                            accessibilityLabel={t("skeleton_bone-HIPS_WIDTH")}
                            min={range().min}
                            max={range().max}
                            step={0.005}
                            value={hipsWidthValue()}
                            disabled={!props.onChangeProportions || locked() || props.store.profileEpoch() === null || range().max <= range().min + 1e-4}
                            onChange={({ value }) => {
                              const prev = hipsWidthDraft();
                              hipsWidthDraft.set({
                                epoch: prev ? prev.epoch : props.store.profileEpoch(),
                                value: Number(value),
                              });
                            }}
                            onChangeEnd={({ value }) => {
                              const startEpoch = hipsWidthDraft()?.epoch ?? props.store.profileEpoch();
                              const metres = Number(value);
                              hipsWidthDraft.set(null);
                              commitHipsWidth(metres, startEpoch);
                            }}
                          />
                        </View>
                      )}
                    </If>

                    <If when={showArmSliders() ? armLengthRange() : null}>
                      {(armRange) => (
                        <View
                          testID="macro-arm-proportions"
                          class={`gap-2 ${props.macroProportions || props.hipsWidth ? "border-t border-border/60 pt-2" : ""}`.trim()}
                        >
                          <View class="gap-1 rounded-md">
                            <View class="flex-row items-baseline justify-between gap-2">
                              <Text class="text-(length:--type-sm) font-medium text-foreground">{t("skeleton_bone-arm_group")}</Text>
                              <Text testID="macro-arm-length-readout" class="text-(length:--type-sm) font-semibold tabular-nums text-foreground">
                                {formatCm(armLengthValue())}
                              </Text>
                            </View>
                            <Slider
                              testID="macro-arm-length-slider"
                              tooltip={<Tooltip label={t("calibration-height-macro_arm_hint")} />}
                              accessibilityLabel={t("skeleton_bone-arm_group")}
                              min={armRange().min}
                              max={armRange().max}
                              step={0.005}
                              value={armLengthValue()}
                              disabled={!props.onChangeProportions || locked() || props.store.profileEpoch() === null || armRange().max <= armRange().min + 1e-4}
                              onChange={({ value }) => {
                                const prev = armLengthDraft();
                                armLengthDraft.set({
                                  epoch: prev ? prev.epoch : props.store.profileEpoch(),
                                  value: Number(value),
                                });
                              }}
                              onChangeEnd={({ value }) => {
                                const startEpoch = armLengthDraft()?.epoch ?? props.store.profileEpoch();
                                const metres = Number(value);
                                armLengthDraft.set(null);
                                commitArmLength(metres, startEpoch);
                              }}
                            />
                          </View>

                          <If when={upperArmRange()}>
                            {(upperRange) => (
                              <View class="gap-1 rounded-md">
                                <View class="flex-row items-baseline justify-between gap-2">
                                  <Text class="text-(length:--type-sm) font-medium text-foreground">{t("skeleton_bone-UPPER_ARM")}</Text>
                                  <Text testID="macro-upper-arm-readout" class="text-(length:--type-sm) font-semibold tabular-nums text-foreground">
                                    {`${formatCm(upperArmValue())} (${upperArmPercent()}%)`}
                                  </Text>
                                </View>
                                <Slider
                                  testID="macro-upper-arm-slider"
                                  tooltip={<Tooltip label={t("calibration-height-macro_upper_arm_hint")} />}
                                  accessibilityLabel={t("skeleton_bone-UPPER_ARM")}
                                  min={upperRange().min}
                                  max={upperRange().max}
                                  step={0.005}
                                  value={upperArmValue()}
                                  disabled={!props.onChangeProportions || locked() || props.store.profileEpoch() === null || upperRange().max <= upperRange().min + 1e-4}
                                  onChange={({ value }) => {
                                    const prev = upperArmDraft();
                                    upperArmDraft.set({
                                      epoch: prev ? prev.epoch : props.store.profileEpoch(),
                                      value: Number(value),
                                    });
                                  }}
                                  onChangeEnd={({ value }) => {
                                    const startEpoch = upperArmDraft()?.epoch ?? props.store.profileEpoch();
                                    const metres = Number(value);
                                    upperArmDraft.set(null);
                                    commitUpperArmSplit(metres, startEpoch);
                                  }}
                                />
                              </View>
                            )}
                          </If>
                        </View>
                      )}
                    </If>
                  </View>
                )}
              </Each>
            </If>

            {/* Guided Measurement Tools (kept below sliders so expanding panels never shift Hip/Knee controls) */}
            <If when={(props.onSampleControllerHeight && props.onEvaluateQuickLegMeasure && props.onSetMacroProportions) || props.developerMode === true || props.onChangeProportions}>
              <View testID="scaled-guided-tools" class="gap-2 rounded-xl border border-border bg-card p-3">
                <View class="gap-0.5">
                  <Text class="text-(length:--type-sm) font-semibold text-foreground">{t("calibration-proportions-assistants-title")}</Text>
                  <Text class="text-(length:--type-xs) text-muted-foreground">{t("calibration-proportions-assistants-desc")}</Text>
                </View>
                <View class="gap-1.5">
                  <If when={props.onSampleControllerHeight && props.onEvaluateQuickLegMeasure && props.onSetMacroProportions}>
                    <View class="flex-row flex-wrap items-center justify-between gap-2 rounded-lg bg-secondary/40 px-3 py-2">
                      <Text class="min-w-40 flex-1 text-(length:--type-xs) text-muted-foreground">
                        {t("calibration-proportions-assistant-quick-leg-desc")}
                      </Text>
                      <Button
                        testID="scaled-quick-measure"
                        size="sm"
                        variant={quickMeasureOpen() ? "primary" : "secondary"}
                        class="rounded-lg pointer-coarse:min-h-12"
                        icon="ruler"
                        label={t("calibration-quick_measure-open")}
                        disabled={(!quickMeasureOpen() && !quickMeasureReady()) || locked()}
                        onPress={toggleQuickMeasure}
                      />
                    </View>
                  </If>
                  <If when={props.developerMode === true}>
                    <View class="flex-row flex-wrap items-center justify-between gap-2 rounded-lg bg-secondary/40 px-3 py-2">
                      <Text class="min-w-40 flex-1 text-(length:--type-xs) text-muted-foreground">
                        {t("calibration-proportions-assistant-autobone-desc")}
                      </Text>
                      <Button
                        testID={isStandalone() ? "proportions-tab-auto" : "scaled-autobone"}
                        size="sm"
                        variant="secondary"
                        class="rounded-lg pointer-coarse:min-h-12"
                        icon="activity"
                        label={t("calibration-proportions-tab_auto")}
                        disabled={locked()}
                        onPress={() => props.router.navigate("/onboarding/body-proportions/auto", { alonePage: isStandalone() })}
                      />
                    </View>
                  </If>
                <If when={props.onChangeProportions}>
                  <View class="flex-row flex-wrap items-center justify-between gap-2 rounded-lg bg-secondary/40 px-3 py-2">
                    <Text class="min-w-40 flex-1 text-(length:--type-xs) text-muted-foreground">
                      {t("calibration-proportions-assistant-arms-desc")}
                    </Text>
                    <Button
                      testID="scaled-arms-from-controllers"
                      size="sm"
                      variant={armMeasureOpen() ? "primary" : "secondary"}
                      icon="controller"
                      class="rounded-lg pointer-coarse:min-h-12"
                      accessibilityLabel={t("onboarding-manual_proportions-arms_from_controllers")}
                      label={t("onboarding-manual_proportions-arms_from_controllers")}
                      tooltip={(
                        <Tooltip
                          label={t(
                            props.armFromControllersAvailable === false
                              ? "onboarding-manual_proportions-arms_from_controllers-disabled_tip"
                              : "calibration-quick_measure-arms_only_note",
                          )}
                        />
                      )}
                      disabled={locked() || (!armMeasureOpen() && props.armFromControllersAvailable === false)}
                      onPress={toggleArmMeasure}
                    />
                  </View>
                </If>
              </View>
              <If when={quickMeasureOpen() && props.onSampleControllerHeight && props.onEvaluateQuickLegMeasure && props.onSetMacroProportions}>
                <Each of={[quickMeasureSessionKey()]} key={(key) => key}>
                  {() => {
                    const capturedEpoch = props.store.profileEpoch();
                    return (
                      <QuickLegMeasurePanel
                        t={t}
                        epoch={capturedEpoch}
                        currentEpoch={() => props.store.profileEpoch()}
                        available={quickMeasureReady()}
                        locked={parentLocked()}
                        delayMs={resolveCountdownDelayMs}
                        audio={props.audio}
                        vrGuidanceAvailable={props.vrGuidanceAvailable}
                        vrGuidanceDefault={props.vrGuidanceDefault}
                        onMeasurementAssistant={props.onMeasurementAssistant}
                        onVrApplied={(epoch) => {
                          quickMeasureAppliedEpoch.set(epoch);
                          props.onRefreshProportions?.();
                        }}
                        onActiveChange={(active) => quickMeasureBusy.set(active)}
                        onSample={props.onSampleControllerHeight!}
                        onPollTilt={props.onPollControllerTilt}
                        onEvaluate={props.onEvaluateQuickLegMeasure!}
                        onApply={async ({ hipHeightMetres, kneeHeightMetres, epoch }) => {
                          await props.onSetMacroProportions!({ hipHeightMetres, kneeHeightMetres, epoch });
                          quickMeasureAppliedEpoch.set(epoch);
                        }}
                        onClose={() => {
                          animatePane();
                          quickMeasureBusy.set(false);
                          quickMeasureOpen.set(false);
                        }}
                      />
                    );
                  }}
                </Each>
              </If>
              <If when={armMeasureOpen() && props.onChangeProportions}>
                <Each of={[props.store.profileEpoch() ?? -1]} key={(key) => key}>
                  {() => {
                    const capturedEpoch = props.store.profileEpoch();
                    return (
                      <ArmLengthMeasurePanel
                        t={t}
                        epoch={capturedEpoch}
                        currentEpoch={() => props.store.profileEpoch()}
                        available={props.armFromControllersAvailable !== false}
                        locked={parentLocked()}
                        delayMs={resolveCountdownDelayMs}
                        audio={props.audio}
                        vrGuidanceAvailable={props.vrGuidanceAvailable}
                        vrGuidanceDefault={props.vrGuidanceDefault}
                        onMeasurementAssistant={props.onMeasurementAssistant}
                        onVrApplied={(epoch) => {
                          armMeasureAppliedEpoch.set(epoch);
                          props.onRefreshProportions?.();
                        }}
                        onActiveChange={(active) => armMeasureBusy.set(active)}
                        onInspect={props.onInspectArmLength}
                        onEvaluate={props.onEvaluateArmLength}
                        onApply={async ({ upperArmMetres, lowerArmMetres, shouldersWidthMetres, epoch }) => {
                          await props.onChangeProportions!({
                            update: { kind: "armLengths", upperArmMetres, lowerArmMetres, shouldersWidthMetres },
                            epoch,
                          });
                          armMeasureAppliedEpoch.set(epoch);
                        }}
                        onLegacyApply={async (epoch) => {
                          await props.onChangeProportions!({
                            update: { kind: "armFromControllers" },
                            epoch,
                          });
                          armMeasureAppliedEpoch.set(epoch);
                        }}
                        onClose={() => {
                          animatePane();
                          armMeasureBusy.set(false);
                          armMeasureOpen.set(false);
                        }}
                      />
                    );
                  }}
                </Each>
              </If>
              <If when={quickMeasureApplied()}>
                <Text testID="quick-measure-applied" accessibilityLiveRegion="polite" class="text-(length:--type-xs) text-success">
                  {t("calibration-quick_measure-applied")}
                </Text>
              </If>
              <If when={armMeasureApplied()}>
                <Text testID="arm-measure-applied" accessibilityLiveRegion="polite" class="text-(length:--type-xs) text-success">
                  {t("calibration-arm_measure-applied")}
                </Text>
              </If>
            </View>
            </If>

            {/* Collapsible Eye Height & Reset Details */}
            <Collapsible
              open={eyeDetailsOpen()}
              onOpenChange={({ open }) => eyeDetailsOpen.set(open)}
              label={`${t("calibration-height-eye_details")} · ${formatHeight(eye(), unit())}`}
            >
              <View testID="eye-height-details" class="gap-2">
                <View class="flex-row items-center justify-between gap-2">
                  <Text testID="height-eye-readout" class="text-(length:--type-base) font-semibold tabular-nums text-foreground">
                    {formatHeight(eye(), unit())}
                  </Text>
                  <Text testID="height-eye-source" class="text-(length:--type-xs) text-muted-foreground">
                    {t(sourceKeys[eyeSource()])}
                  </Text>
                </View>
                <View class="flex-row flex-wrap items-center gap-1.5">
                  {adjustEye("minus", "big")}
                  {adjustEye("minus", "small")}
                  {adjustEye("plus", "small")}
                  {adjustEye("plus", "big")}
                </View>
                <View class="flex-row flex-wrap items-center gap-2 pt-1">
                  <If when={props.hasStandingHeight && props.onSaveHeight}>
                    <Button
                      testID="height-clear"
                      size="sm"
                      variant="ghost"
                      label={t("calibration-height-clear")}
                      disabled={locked()}
                      onPress={clearStandingHeight}
                    />
                  </If>
                  <If when={props.onResetDefaults}>
                    <Button
                      testID="height-reset-defaults"
                      size="sm"
                      variant="secondary"
                      label={t("calibration-height-reset_standard")}
                      disabled={locked()}
                      onPress={resetToStandardProportions}
                    />
                  </If>
                </View>
              </View>
            </Collapsible>

            <If when={!props.onSaveHeight}>
              <Text class="text-(length:--type-xs) text-muted-foreground">{t("calibration-height-unavailable")}</Text>
            </If>
            <CalibrationError message={action.error()} />
          </View>
        </Scroll>

        {/* Pinned Footer for Wizard Navigation or Standalone Fallback Full Reset */}
        <If when={(!isStandalone() && !props.bindNextEnabled) || !props.skeletonSlot}>
          <View class="shrink-0 flex-row flex-wrap items-center justify-between gap-2 border-t border-border bg-background px-3 py-2.5 sm:px-4">
            <View class="min-w-0 flex-row flex-wrap items-center gap-2">
              <If when={props.onBack && !props.bindNextEnabled}>
                <Button size="sm" variant="ghost" icon="arrow-left" disabled={locked()} label={t("onboarding-previous_step")} onPress={() => goBack(props, "/onboarding/mounting/choose")} />
              </If>
              <If when={!isStandalone() && !props.bindNextEnabled}>
                <Button testID="scaled-manual-proportions" size="sm" variant="secondary" disabled={locked()} label={t("onboarding-user_height-manual-proportions")} onPress={() => props.router.navigate("/onboarding/body-proportions/manual")} />
              </If>
            </View>
            <View class="flex-row flex-wrap items-center justify-end gap-2">
              <If when={!props.skeletonSlot}>
                {renderFullResetButton(false)}
              </If>
              <If when={props.onNext && !props.bindNextEnabled}>
                <Button size="sm" variant="primary" disabled={locked()} label={t("onboarding-continue")} onPress={() => goNext(props, "/onboarding/quiz/usage")} />
              </If>
            </View>
          </View>
        </If>
      </View>

      {/* Right Pane (Desktop) / Bottom Pane (Compact): Dedicated Unobstructed 3D Preview or Docked VR BodyCheck */}
      <If when={dockedLayout() && (Boolean(props.skeletonSlot) || showDockedBodyCheck())}>
        <PaneResizeHandle
          testID="proportions-preview-resize-handle"
          label={t("proportions-preview-resize")}
          class="border-s border-border bg-background"
          getStartWidth={previewPane.width}
          clampWidth={previewPane.clamp}
          widthDelta={(dx) => (previewOnLeft ? dx : -dx)}
          onDrag={previewPane.onDrag}
          onCommit={previewPane.onCommit}
          onCancel={previewPane.onCancel}
          onReset={previewPane.onReset}
        />
      </If>
      <If when={props.skeletonSlot} else={(
        <If when={showDockedBodyCheck() ? bodyCheck ?? null : null}>
          {(ctrl) => (
            <View
              testID="body-check-docked-pane"
              style={{ width: previewPane.width() }}
              class="min-h-0 shrink-0 flex-col bg-background"
            >
              <BodyCheckPanel controller={ctrl()} showHeader showHide onBeforeLayoutChange={animatePane} />
            </View>
          )}
        </If>
      )}>
        <View
          testID="scaled-preview-pane"
          style={dockedLayout() ? { width: previewPane.width() } : undefined}
          class={`${
            dockedLayout()
              ? "h-auto border-t-0"
              : previewCollapsedCompact()
                ? "h-auto w-full border-t"
                : showActiveBodyCheckBar()
                  ? "h-44 sm:h-52 w-full border-t"
                  : "h-56 sm:h-72 w-full border-t"
          } shrink-0 flex-col border-border bg-background`}
        >
          <View class="shrink-0 flex-row items-center gap-2 p-3">
            {renderFullResetButton(true)}
            <View class="min-h-12 items-center justify-center rounded-lg bg-secondary/80 px-3 py-2">
              <Text class="text-(length:--type-xs) text-muted-foreground">{t("calibration-height-skeleton")}</Text>
              <Text style={{ numberOfLines: 1 }} class="text-(length:--type-base) font-bold tabular-nums text-foreground">
                {formatHeight(skeletonEye() / eyeHeightRatio, unit())}
              </Text>
            </View>
            <If when={!dockedLayout()}>
              <IconButton
                testID="scaled-toggle-preview-pane"
                size="sm"
                variant="secondary"
                icon={previewCollapsedCompact() ? "eye" : "eye-off"}
                accessibilityLabel={t(previewCollapsedCompact() ? "preview-enable_render" : "preview-disable_render")}
                onPress={() => {
                  animatePane();
                  previewCollapsedCompact.update((v) => !v);
                }}
              />
            </If>
          </View>
          <If when={showBodyCheckTabs() ? bodyCheck ?? null : null}>
            {(ctrl) => (
              <View class="shrink-0 border-t border-border px-3 py-2">
                <Tabs
                  testID="body-check-pane-tabs"
                  size="sm"
                  options={[
                    { value: "vr", label: t("body-check-panel-tab") },
                    { value: "preview", label: t("body-check-preview-tab") },
                  ]}
                  value={ctrl().panelOpen() ? "vr" : "preview"}
                  onChange={({ value }) => {
                    animatePane();
                    if (value === "vr") ctrl().openPanel();
                    else ctrl().hidePanel();
                  }}
                />
              </View>
            )}
          </If>
          <If when={showDockedBodyCheck() ? bodyCheck ?? null : null} else={(
            <If when={dockedLayout() || !previewCollapsedCompact()}>
              <View class="relative min-h-0 flex-1 border-t border-border bg-viewport">
                {typeof props.skeletonSlot === "function" ? props.skeletonSlot() : props.skeletonSlot}
                <View class="absolute bottom-3 end-3 flex-row items-center gap-1.5">
                  <If when={props.onResetCamera}>
                    <IconButton
                      testID="scaled-reset-camera"
                      size="sm" variant="secondary" icon="camera" class="rounded-full bg-secondary/90"
                      accessibilityLabel={t("preview-reset_camera")}
                      tooltip={<Tooltip label={t("preview-reset_camera")} />}
                      onPress={() => props.onResetCamera?.()}
                    />
                  </If>
                  <If when={props.onToggleSkeletonMesh}>
                    <IconButton
                      size="sm" variant="secondary" icon={props.skeletonMesh === false ? "activity" : "cube"}
                      class="rounded-full bg-secondary/90"
                      accessibilityLabel={t("preview-render_mode")}
                      tooltip={<Tooltip label={t("preview-render_mode")} />}
                      onPress={() => props.onToggleSkeletonMesh?.()}
                    />
                  </If>
                </View>
              </View>
            </If>
          )}>
            {(ctrl) => (
              <BodyCheckPanel
                controller={ctrl()}
                showHeader={!showBodyCheckTabs()}
                showHide={false}
                topBorder
                onBeforeLayoutChange={animatePane}
              />
            )}
          </If>
        </View>
      </If>
      <If when={!bodyCheck?.globalHosted && bodyCheck?.available() && !dockedLayout() ? bodyCheck : null}>
        {(ctrl) => <BodyCheckDialog controller={ctrl()} onBeforeLayoutChange={animatePane} />}
      </If>
      </View>
    </View>
  );

  return (
    <View testID="body-proportions-scaled" class="min-h-0 flex-1 bg-viewport">
      <If when={phase()} else={renderManual()}>
        {(active) => (
          <View class="min-h-0 w-full max-w-2xl flex-1 self-center justify-center gap-3 p-3 sm:gap-5 sm:p-6">
            <Text role="header" class="shrink-0 text-center text-(length:--type-lg) font-semibold text-foreground sm:text-(length:--type-xl)" accessibilityLiveRegion="polite">
              {active().progress === 0 && !devicesReady()
                ? t("calibration-height-devices_required")
                : t(`onboarding-user_height-calibration-${active().copy}`)}
            </Text>
            <Image
              testID="height-calibration-pose"
              src={active().image}
              class="min-h-0 max-h-[512px] w-full flex-1 object-contain"
              accessible={false}
            />
            <View class="w-full max-w-xl shrink-0 self-center gap-3">
              <Progress value={active().progress} accessibilityLabel={t("onboarding-user_height-calibration-title")} />
              <CalibrationError message={action.error()} />
              <If when={props.onCancelHeightCalibration}>
                {(cancel) => (
                  <Button
                    testID="cancel-height-calibration"
                    variant="secondary" class="min-h-11 min-w-32 self-center"
                    label={t("step_mounting-cancel")} busy={action.busy()}
                    onPress={() => { void action.run(cancel(), t("calibration-height-cancel_error")); }}
                  />
                )}
              </If>
            </View>
          </View>
        )}
      </If>
    </View>
  );
}
