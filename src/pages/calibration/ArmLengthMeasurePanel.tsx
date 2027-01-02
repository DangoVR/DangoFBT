import { cleanup, computed, effect, signal, Text, untracked, View } from "nsh";
import type { GuideMotion } from "../../components/Viewport3D";
import { createResetCountdown, type ResetCountdownAudio } from "../../lib/resetCountdown";
import { Badge, Button, Card, StatusDot, Switch, type Status } from "../../ui";
import type { ProfileEpoch, Translate } from "../../store";
import { StepMotionGuide } from "./StepMotionGuide";

export type ArmMeasureStep = "tpose" | "forward" | "bent";

export type ArmMeasureIssueCode =
  | "tracking_unavailable"
  | "no_head"
  | "no_controller"
  | "head_tilted"
  | "crossed"
  | "not_outward"
  | "not_forward"
  | "not_bent"
  | "asymmetric"
  | "out_of_range"
  | "hands_off_level";

export interface ArmPoseSample {
  readonly xOutwardM: number;
  readonly yRelM: number;
  readonly zRelM: number;
  readonly reachM: number;
}

export interface ArmPoseInspection {
  readonly available: boolean;
  readonly ready: boolean;
  readonly issue: ArmMeasureIssueCode | null;
  readonly mode: "none" | "left" | "right" | "both";
  readonly usingWristTarget?: boolean;
  readonly asymmetryMetres?: number | null;
  readonly asymmetryWarning?: boolean;
  readonly levelOffsetMetres?: number | null;
  readonly levelWarning?: boolean;
  readonly estimatedTotalMetres?: number | null;
  readonly sample?: ArmPoseSample | null;
}

export interface ArmMeasureInspection extends ArmPoseInspection {
  readonly leftReachMetres?: number | null;
  readonly rightReachMetres?: number | null;
  readonly estimatedUpperMetres?: number | null;
  readonly estimatedLowerMetres?: number | null;
  readonly currentUpperMetres: number;
  readonly currentLowerMetres: number;
  readonly currentShouldersWidthMetres?: number;
  readonly poses?: {
    readonly tpose?: ArmPoseInspection;
    readonly forward?: ArmPoseInspection;
    readonly bent?: ArmPoseInspection;
  };
}

export type ArmMeasureEvaluationInput =
  | readonly number[]
  | {
      readonly tpose: readonly ArmPoseSample[];
      readonly forward?: readonly ArmPoseSample[];
      readonly bent?: readonly ArmPoseSample[];
    };

export type ArmMeasureEvaluation =
  | {
      readonly ok: true;
      readonly totalArmMetres: number;
      readonly upperArmMetres: number;
      readonly lowerArmMetres: number;
      readonly shouldersWidthMetres?: number;
      readonly shouldersMeasured?: boolean;
      readonly shouldersClamped?: boolean;
      readonly ratioMeasured?: boolean;
      readonly ratioClamped?: boolean;
      readonly currentUpperMetres: number;
      readonly currentLowerMetres: number;
      readonly currentShouldersWidthMetres?: number;
      readonly spreadMetres: number;
      readonly spreadWarning?: boolean;
      readonly samples: number;
    }
  | {
      readonly ok: false;
      readonly error: "spread" | "out_of_range" | "invalid";
      readonly spreadMetres?: number;
    };

export type MeasurementAssistantRequest = (action: string, options: unknown) => unknown;

let nextAssistantToken = 1;
export function allocAssistantToken(): number {
  return nextAssistantToken++;
}

export interface ArmLengthMeasurePanelProps {
  t: Translate;
  epoch: ProfileEpoch | null;
  currentEpoch: () => ProfileEpoch | null;
  available: boolean;
  locked: boolean;
  delayMs: () => number;
  audio?: ResetCountdownAudio;
  vrGuidanceAvailable?: boolean;
  vrGuidanceDefault?: boolean;
  onMeasurementAssistant?: MeasurementAssistantRequest;
  onVrApplied?: (epoch: ProfileEpoch | null) => void;
  onActiveChange?: (active: boolean) => void;
  onInspect?: () => Promise<ArmMeasureInspection>;
  onEvaluate?: (samples: ArmMeasureEvaluationInput) => Promise<ArmMeasureEvaluation>;
  onApply: (event: {
    upperArmMetres: number;
    lowerArmMetres: number;
    shouldersWidthMetres?: number;
    epoch: ProfileEpoch | null;
  }) => void | Promise<void>;
  /** Fallback one-shot apply when live inspection is unavailable in minimal test harnesses. */
  onLegacyApply?: (epoch: ProfileEpoch | null) => void | Promise<void>;
  onClose: () => void;
}

const fmtCm = (metres: number) => `${(metres * 100).toFixed(1)} cm`;
const SAMPLE_WINDOW_MS = 500;
const SAMPLE_INTERVAL_MS = 90;

function stepMotion(step: ArmMeasureStep): GuideMotion {
  if (step === "forward") return "MeasureArmsForward";
  if (step === "bent") return "MeasureArmsBent";
  return "MeasureArms";
}

function defaultIssueForStep(step: ArmMeasureStep): ArmMeasureIssueCode {
  if (step === "forward") return "not_forward";
  if (step === "bent") return "not_bent";
  return "not_outward";
}

function poseStatusForStep(
  cur: ArmMeasureInspection | null,
  step: ArmMeasureStep,
): ArmPoseInspection | null {
  if (!cur) return null;
  const nested = cur.poses?.[step];
  if (nested) return nested;
  if (step === "tpose") return cur;
  return cur;
}

/** Expandable progressive 3-pose panel for wrist-aligned arm length, shoulder width, and upper/lower split calibration. */
export function ArmLengthMeasurePanel(props: ArmLengthMeasurePanelProps) {
  const sessionToken = allocAssistantToken();
  const vrEnabled = signal(Boolean(props.vrGuidanceAvailable && (props.vrGuidanceDefault ?? true)));
  const activeStep = signal<ArmMeasureStep>("tpose");
  const tposeSamples = signal<ArmPoseSample[]>([]);
  const forwardSamples = signal<ArmPoseSample[]>([]);
  const bentSamples = signal<ArmPoseSample[]>([]);
  const live = signal<ArmMeasureInspection | null>(null);
  const evaluation = signal<ArmMeasureEvaluation | null>(null);
  const errorText = signal<string | null>(null);
  const samplingStep = signal<ArmMeasureStep | null>(null);
  const busy = signal(false);
  const vrCountdown = signal<number | null>(null);
  const vrSampling = signal(false);
  let disposed = false;
  let lastVrRevision = -1;

  const isEpochCurrent = () => !disposed && props.currentEpoch() === props.epoch;
  const canMeasureNow = () => isEpochCurrent() && props.available && !props.locked;
  const countdown = createResetCountdown<ArmMeasureStep>(canMeasureNow);

  function syncActive(nextBusy: boolean, nextCounting: boolean, nextSampling: boolean) {
    props.onActiveChange?.(nextBusy || nextCounting || nextSampling);
  }

  function trackVrRevision(raw: unknown) {
    if (raw && typeof raw === "object" && "revision" in raw) {
      const rev = (raw as { revision?: unknown }).revision;
      if (typeof rev === "number") lastVrRevision = rev;
    }
  }

  function pushVrSync(patch?: {
    vrEnabled?: boolean;
    step?: ArmMeasureStep;
    tpose?: readonly ArmPoseSample[];
    forward?: readonly ArmPoseSample[];
    bent?: readonly ArmPoseSample[];
    clearPreview?: boolean;
  }) {
    if (!props.onMeasurementAssistant || !props.vrGuidanceAvailable) return;
    if (patch?.vrEnabled === undefined && !vrEnabled()) return;
    void Promise.resolve(
      props.onMeasurementAssistant("sync", {
        delayMs: props.delayMs(),
        step: patch?.step ?? activeStep(),
        tpose: patch?.tpose ?? tposeSamples(),
        forward: patch?.forward ?? forwardSamples(),
        bent: patch?.bent ?? bentSamples(),
        ...(patch?.vrEnabled !== undefined ? { vrEnabled: patch.vrEnabled } : {}),
        ...(patch?.clearPreview ? { clearPreview: true } : {}),
      }),
    )
      .then(trackVrRevision)
      .catch(() => {});
  }

  // Open synchronized SteamVR panel + 3D room markers on mount, and always close on unmount.
  if (props.onMeasurementAssistant && props.vrGuidanceAvailable) {
    void Promise.resolve(
      props.onMeasurementAssistant("open", {
        token: sessionToken,
        kind: "arms",
        vrEnabled: vrEnabled(),
        delayMs: props.delayMs(),
        step: activeStep(),
      }),
    )
      .then(trackVrRevision)
      .catch(() => {});
  }

  cleanup(() => {
    disposed = true;
    countdown.cancel();
    props.onActiveChange?.(false);
    if (props.onMeasurementAssistant && props.vrGuidanceAvailable) {
      void Promise.resolve(props.onMeasurementAssistant("close", { token: sessionToken, kind: "arms" })).catch(() => {});
    }
  });

  function formatIssue(issue: ArmMeasureIssueCode): string {
    return props.t(`calibration-arm_measure-issue_${issue}`);
  }

  function formatEvalError(res: Extract<ArmMeasureEvaluation, { ok: false }>): string {
    if (res.error === "spread") {
      return props.t("calibration-arm_measure-error_spread", {
        spreadCm: ((res.spreadMetres ?? 0) * 100).toFixed(1),
      });
    }
    if (res.error === "out_of_range") {
      return props.t("calibration-arm_measure-issue_out_of_range");
    }
    return props.t("calibration-arm_measure-error_invalid");
  }

  function formatVrArmError(code: string, value?: number | null): string {
    if (code === "spread") {
      return props.t("calibration-arm_measure-error_spread", {
        spreadCm: ((value ?? 0) * 100).toFixed(1),
      });
    }
    if (code === "save_failed") {
      return props.t("calibration-proportions-save_error");
    }
    if (code === "invalid") {
      return props.t("calibration-arm_measure-error_invalid");
    }
    return formatIssue(code as ArmMeasureIssueCode);
  }

  // Poll live posture status (and mirror VR-driven multi-pose capture / preview / apply).
  effect(() => {
    const inspect = props.onInspect;
    const assist = props.vrGuidanceAvailable ? props.onMeasurementAssistant : undefined;
    if (!inspect && !assist) return;
    let inFlight = false;
    let active = true;
    const tick = () => {
      if (!active || disposed || inFlight || untracked(busy)) return;
      inFlight = true;
      void (async () => {
        try {
          if (assist && untracked(vrEnabled)) {
            const raw = (await assist("read", null)) as {
              state?: string;
              kind?: string;
              vrEnabled?: boolean;
              revision?: number;
              arms?: {
                step?: ArmMeasureStep;
                tpose?: ArmPoseSample[];
                forward?: ArmPoseSample[];
                bent?: ArmPoseSample[];
                live?: ArmMeasureInspection | null;
                sampling?: boolean;
                countdownSeconds?: number | null;
                evaluation?: ArmMeasureEvaluation | null;
                error?: string | null;
                errorValue?: number | null;
                applied?: boolean;
              };
            } | null;
            if (!active || disposed) return;
            if (raw && raw.kind === "arms" && raw.arms) {
              const rev = typeof raw.revision === "number" ? raw.revision : -1;
              if (!inspect && raw.arms.live) live.set(raw.arms.live);
              vrCountdown.set(raw.arms.countdownSeconds ?? null);
              vrSampling.set(Boolean(raw.arms.sampling));
              if (rev !== lastVrRevision) {
                lastVrRevision = rev;
                if (raw.arms.applied) {
                  props.onVrApplied?.(props.epoch);
                  props.onClose();
                  return;
                }
                if (raw.arms.step === "tpose" || raw.arms.step === "forward" || raw.arms.step === "bent") {
                  activeStep.set(raw.arms.step);
                }
                if (Array.isArray(raw.arms.tpose)) tposeSamples.set(raw.arms.tpose);
                if (Array.isArray(raw.arms.forward)) forwardSamples.set(raw.arms.forward);
                if (Array.isArray(raw.arms.bent)) bentSamples.set(raw.arms.bent);
                if (raw.arms.evaluation !== undefined) {
                  evaluation.set(raw.arms.evaluation ?? null);
                  if (raw.arms.evaluation && !raw.arms.evaluation.ok) {
                    errorText.set(formatEvalError(raw.arms.evaluation));
                  } else if (raw.arms.error) {
                    errorText.set(formatVrArmError(raw.arms.error, raw.arms.errorValue));
                  } else {
                    errorText.set(null);
                  }
                } else if (raw.arms.error) {
                  errorText.set(formatVrArmError(raw.arms.error, raw.arms.errorValue));
                }
              }
              if (raw.state === "off" && raw.vrEnabled === false && !raw.arms.applied) {
                vrCountdown.set(null);
                vrSampling.set(false);
                vrEnabled.set(false);
              }
            } else if (raw && raw.state === "off" && !raw.kind) {
              vrCountdown.set(null);
              vrSampling.set(false);
              vrEnabled.set(false);
            }
          }
          if (inspect && !untracked(samplingStep)) {
            const inspected = await inspect();
            if (active && !disposed) live.set(inspected);
          }
        } catch {
          // Ignore transient polling failures.
        } finally {
          inFlight = false;
        }
      })();
    };
    tick();
    const timer = setInterval(tick, 220);
    return () => {
      active = false;
      clearInterval(timer);
    };
  });

  function selectStepPreview(step: ArmMeasureStep) {
    if (samplingStep() || countdown.counting()) return;
    activeStep.set(step);
    pushVrSync({ step });
  }

  function toggleVrGuidance(checked: boolean) {
    if (!checked) {
      vrCountdown.set(null);
      vrSampling.set(false);
    }
    vrEnabled.set(checked);
    if (props.onMeasurementAssistant && props.vrGuidanceAvailable) {
      void Promise.resolve(
        props.onMeasurementAssistant(checked ? "open" : "sync", {
          token: sessionToken,
          kind: "arms",
          vrEnabled: checked,
          delayMs: props.delayMs(),
          step: activeStep(),
        }),
      )
        .then(trackVrRevision)
        .catch(() => {});
      if (checked) pushVrSync({ vrEnabled: true });
    }
  }

  async function reevaluatePoses(
    nextTpose: readonly ArmPoseSample[],
    nextForward: readonly ArmPoseSample[],
    nextBent: readonly ArmPoseSample[],
    nextStep: ArmMeasureStep,
  ) {
    tposeSamples.set([...nextTpose]);
    forwardSamples.set([...nextForward]);
    bentSamples.set([...nextBent]);
    activeStep.set(nextStep);
    if (nextTpose.length === 0) {
      evaluation.set(null);
      pushVrSync({ tpose: [], forward: nextForward, bent: nextBent, step: nextStep });
      return;
    }
    if (!props.onEvaluate) return;
    try {
      const evaluated = await props.onEvaluate({
        tpose: nextTpose,
        forward: nextForward.length > 0 ? nextForward : undefined,
        bent: nextBent.length > 0 ? nextBent : undefined,
      });
      if (disposed || !isEpochCurrent()) return;
      evaluation.set(evaluated);
      errorText.set(evaluated.ok ? null : formatEvalError(evaluated));
      pushVrSync({ tpose: nextTpose, forward: nextForward, bent: nextBent, step: nextStep });
    } catch {
      if (isEpochCurrent()) {
        errorText.set(props.t("calibration-arm_measure-issue_tracking_unavailable"));
      }
    }
  }

  async function collectStepSamples(step: ArmMeasureStep) {
    if (!canMeasureNow()) {
      syncActive(false, false, false);
      return;
    }
    if (!props.onInspect || !props.onEvaluate) {
      if (!props.onLegacyApply) return;
      busy.set(true);
      syncActive(true, false, false);
      errorText.set(null);
      try {
        await props.onLegacyApply(props.epoch);
        if (isEpochCurrent()) props.onClose();
      } catch (cause) {
        if (isEpochCurrent()) {
          errorText.set(
            cause instanceof Error ? cause.message : props.t("calibration-proportions-save_error"),
          );
        }
      } finally {
        if (!disposed) {
          busy.set(false);
          syncActive(false, false, false);
        }
      }
      return;
    }

    samplingStep.set(step);
    errorText.set(null);
    syncActive(false, false, true);

    const collectedSamples: ArmPoseSample[] = [];
    const legacyTotals: number[] = [];
    let lastIssue: ArmMeasureIssueCode | null = null;
    const deadline = performance.now() + SAMPLE_WINDOW_MS;
    try {
      while (!disposed && isEpochCurrent()) {
        const res = await props.onInspect();
        if (disposed || !isEpochCurrent()) return;
        live.set(res);
        const pose = poseStatusForStep(res, step);
        if (pose && pose.ready) {
          if (pose.sample) {
            collectedSamples.push(pose.sample);
          } else if (step === "tpose" && typeof pose.estimatedTotalMetres === "number") {
            legacyTotals.push(pose.estimatedTotalMetres);
          }
        } else if (pose?.issue) {
          lastIssue = pose.issue;
        }
        const count = Math.max(collectedSamples.length, legacyTotals.length);
        if (performance.now() >= deadline && count >= 1) break;
        if (performance.now() >= deadline + 200) break;
        await new Promise((resolve) => setTimeout(resolve, SAMPLE_INTERVAL_MS));
      }
      if (disposed || !isEpochCurrent()) return;
      if (collectedSamples.length === 0 && legacyTotals.length === 0) {
        errorText.set(formatIssue(lastIssue ?? defaultIssueForStep(step)));
        return;
      }

      if (collectedSamples.length === 0) {
        // Minimal fixture compatibility path without structured ArmPoseSample vectors.
        const evaluated = await props.onEvaluate(legacyTotals);
        if (disposed || !isEpochCurrent()) return;
        evaluation.set(evaluated);
        errorText.set(evaluated.ok ? null : formatEvalError(evaluated));
        return;
      }

      const nextTpose = step === "tpose" ? collectedSamples : tposeSamples();
      const nextForward = step === "forward" ? collectedSamples : forwardSamples();
      const nextBent = step === "bent" ? collectedSamples : bentSamples();
      if (nextTpose.length === 0) {
        tposeSamples.set([...nextTpose]);
        forwardSamples.set([...nextForward]);
        bentSamples.set([...nextBent]);
        activeStep.set("tpose");
        pushVrSync({ tpose: nextTpose, forward: nextForward, bent: nextBent, step: "tpose" });
        return;
      }

      const evaluated = await props.onEvaluate({
        tpose: nextTpose,
        forward: nextForward.length > 0 ? nextForward : undefined,
        bent: nextBent.length > 0 ? nextBent : undefined,
      });
      if (disposed || !isEpochCurrent()) return;

      if (!evaluated.ok) {
        // Keep prior valid Step 1 capture intact if optional Step 2 or Step 3 failed validation.
        errorText.set(formatEvalError(evaluated));
        if (tposeSamples().length === 0) {
          evaluation.set(evaluated);
        }
        return;
      }

      const nextStep: ArmMeasureStep =
        step === "tpose"
          ? (nextForward.length === 0 ? "forward" : nextBent.length === 0 ? "bent" : "tpose")
          : step === "forward"
            ? (nextBent.length === 0 ? "bent" : "forward")
            : "bent";
      tposeSamples.set([...nextTpose]);
      forwardSamples.set([...nextForward]);
      bentSamples.set([...nextBent]);
      activeStep.set(nextStep);
      evaluation.set(evaluated);
      errorText.set(null);
      pushVrSync({ tpose: nextTpose, forward: nextForward, bent: nextBent, step: nextStep });
    } catch {
      if (isEpochCurrent()) {
        errorText.set(props.t("calibration-arm_measure-issue_tracking_unavailable"));
      }
    } finally {
      if (!disposed) {
        samplingStep.set(null);
        syncActive(busy(), !!countdown.counting(), false);
      }
    }
  }

  function startStepCapture(step: ArmMeasureStep) {
    const active = countdown.counting();
    if (active) {
      countdown.cancel();
      syncActive(busy(), false, !!samplingStep());
      if (active.kind === step) return;
    }
    if (props.locked || busy() || samplingStep() || !props.available) return;
    activeStep.set(step);
    errorText.set(null);
    pushVrSync({ step });
    syncActive(busy(), true, false);
    countdown.start(
      step,
      props.delayMs(),
      () => {
        void collectStepSamples(step);
      },
      { audio: props.audio, soundType: "mounting" },
    );
    if (!countdown.counting()) {
      syncActive(busy(), false, !!samplingStep());
    }
  }

  function clearStep(step: ArmMeasureStep) {
    if (busy() || samplingStep() || countdown.counting() || props.locked) return;
    errorText.set(null);
    if (step === "tpose") {
      tposeSamples.set([]);
      forwardSamples.set([]);
      bentSamples.set([]);
      evaluation.set(null);
      activeStep.set("tpose");
      pushVrSync({ clearPreview: true, step: "tpose", tpose: [], forward: [], bent: [] });
    } else if (step === "forward") {
      void reevaluatePoses(tposeSamples(), [], bentSamples(), "forward");
    } else {
      void reevaluatePoses(tposeSamples(), forwardSamples(), [], "bent");
    }
  }

  async function applyMeasured() {
    const res = evaluation();
    if (!res || !res.ok || busy() || samplingStep() || countdown.counting() || props.locked || !isEpochCurrent()) {
      return;
    }
    busy.set(true);
    syncActive(true, false, false);
    errorText.set(null);
    try {
      await props.onApply({
        upperArmMetres: res.upperArmMetres,
        lowerArmMetres: res.lowerArmMetres,
        shouldersWidthMetres: res.shouldersMeasured ? res.shouldersWidthMetres : undefined,
        epoch: props.epoch,
      });
      if (isEpochCurrent()) {
        props.onClose();
      }
    } catch (cause) {
      if (isEpochCurrent()) {
        errorText.set(
          cause instanceof Error ? cause.message : props.t("calibration-proportions-save_error"),
        );
      }
    } finally {
      if (!disposed) {
        busy.set(false);
        syncActive(false, false, false);
      }
    }
  }

  const readyPreview = computed(() => {
    const res = evaluation();
    return res && res.ok ? res : null;
  });

  const step1Done = computed(() => tposeSamples().length > 0 || readyPreview() !== null);

  const liveStatus = computed<{ tone: Status; text: string; detail: string }>(() => {
    const step = activeStep();
    const cur = poseStatusForStep(live(), step);
    if (!props.available) {
      return {
        tone: "warning",
        text: props.t("onboarding-manual_proportions-arms_from_controllers-disabled_tip"),
        detail: "",
      };
    }
    if (!cur) {
      return {
        tone: "info",
        text: props.t("calibration-arm_measure-status_checking"),
        detail: "",
      };
    }
    const modeLabel = props.t(`calibration-arm_measure-mode_${cur.mode}`);
    const metrics: string[] = [];
    if (step !== "bent" && typeof cur.estimatedTotalMetres === "number") {
      metrics.push(
        props.t("calibration-arm_measure-live_reach", {
          armCm: (cur.estimatedTotalMetres * 100).toFixed(1),
        }),
      );
    }
    if (cur.mode === "both" && typeof cur.asymmetryMetres === "number") {
      metrics.push(
        props.t("calibration-arm_measure-live_asymmetry", {
          diffCm: (cur.asymmetryMetres * 100).toFixed(1),
        }),
      );
    }
    const detail = [modeLabel, ...metrics].join(" · ");
    if (!cur.ready) {
      const tone: Status = cur.issue === "crossed" || cur.issue === "out_of_range" ? "error" : "warning";
      return {
        tone,
        text: formatIssue(cur.issue ?? defaultIssueForStep(step)),
        detail,
      };
    }
    if (cur.asymmetryWarning || cur.levelWarning) {
      return {
        tone: "warning",
        text: cur.levelWarning
          ? formatIssue("hands_off_level")
          : props.t("calibration-arm_measure-warn_asymmetry"),
        detail,
      };
    }
    return {
      tone: "ok",
      text: props.t(step === "bent" ? "calibration-arm_measure-vr_ready_bent" : "calibration-arm_measure-status_ready"),
      detail,
    };
  });

  const activeTipKey = computed(() => {
    const step = activeStep();
    if (step === "forward") return "calibration-arm_measure-step_forward_hint";
    if (step === "bent") return "calibration-arm_measure-step_bent_hint";
    return "calibration-arm_measure-step_tpose_hint";
  });

  const stepLabel = (step: ArmMeasureStep) =>
    props.t(
      step === "forward"
        ? "calibration-arm_measure-step_forward"
        : step === "bent"
          ? "calibration-arm_measure-step_bent"
          : "calibration-arm_measure-step_tpose",
    );

  const isSamplingNow = () => samplingStep() !== null || vrSampling();
  const controlsDisabled = () => props.locked || busy() || isSamplingNow() || !props.available;

  const stepButtonLabel = (step: ArmMeasureStep, captured: boolean) => {
    if (samplingStep() === step || (vrSampling() && activeStep() === step)) {
      return props.t("calibration-arm_measure-sampling");
    }
    const active = countdown.counting();
    if (active && active.kind === step) {
      return props.t("calibration-arm_measure-countdown_cancel", { seconds: String(active.secondsLeft) });
    }
    const vrSecs = vrCountdown();
    if (vrSecs !== null && activeStep() === step) {
      return props.t("calibration-arm_measure-countdown_cancel", { seconds: String(vrSecs) });
    }
    if (captured) return props.t("calibration-arm_measure-remeasure");
    if (step === "forward") return props.t("calibration-arm_measure-capture_forward");
    if (step === "bent") return props.t("calibration-arm_measure-capture_bent");
    return props.t("calibration-arm_measure-start");
  };

  return (
    <Card testID="arm-measure-panel" class="gap-3 border-primary/40">
      <View class="flex-row items-start justify-between gap-2">
        <View class="min-w-0 flex-1 gap-1">
          <Text role="header" class="text-(length:--type-sm) font-semibold text-foreground">
            {props.t("calibration-arm_measure-title")}
          </Text>
          <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
            {props.t("calibration-arm_measure-desc")}
          </Text>
        </View>
        <Button
          testID="arm-measure-close"
          size="sm"
          variant="ghost"
          label={props.t("step_mounting-cancel")}
          disabled={busy()}
          onPress={() => {
            countdown.cancel();
            syncActive(false, false, false);
            props.onClose();
          }}
        />
      </View>

      {/* Step-Synced 3D Posture Demonstration + Key Points */}
      <View testID="arm-measure-guide" class="gap-3 sm:flex-row sm:items-start">
        <View class="w-full sm:w-52 sm:shrink-0">
          <StepMotionGuide
            t={props.t}
            motion={stepMotion(activeStep())}
            label={`${stepLabel(activeStep())}: ${props.t(activeTipKey())}`}
          />
        </View>
        <View class="min-w-0 flex-1 gap-2">
          <View class="flex-row flex-wrap items-center gap-1.5">
            <Button
              testID="arm-measure-preview-tpose"
              size="sm"
              variant={activeStep() === "tpose" ? "primary" : "ghost"}
              label={props.t("calibration-arm_measure-step_tpose")}
              onPress={() => selectStepPreview("tpose")}
            />
            <Button
              testID="arm-measure-preview-forward"
              size="sm"
              variant={activeStep() === "forward" ? "primary" : "ghost"}
              label={props.t("calibration-arm_measure-step_forward")}
              onPress={() => selectStepPreview("forward")}
            />
            <Button
              testID="arm-measure-preview-bent"
              size="sm"
              variant={activeStep() === "bent" ? "primary" : "ghost"}
              label={props.t("calibration-arm_measure-step_bent")}
              onPress={() => selectStepPreview("bent")}
            />
          </View>
          <View class="gap-1.5">
            <Text class="text-(length:--type-xs) leading-relaxed text-foreground">
              {props.t(activeTipKey())}
            </Text>
            <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
              {props.t("calibration-arm_measure-tip_wrist_target")}
            </Text>
          </View>
          <If when={props.vrGuidanceAvailable && props.onMeasurementAssistant}>
            <View class="gap-1 border-t border-border/70 pt-2">
              <Switch
                testID="arm-measure-vr-toggle"
                size="sm"
                label={props.t("calibration-measure-vr_guide_toggle")}
                checked={vrEnabled()}
                disabled={busy() || props.locked}
                onChange={({ checked }) => toggleVrGuidance(checked)}
              />
              <If when={vrEnabled()}>
                <Text class="text-(length:--type-xs) text-muted-foreground">
                  {props.t("calibration-arm_measure-vr_trigger_hint")}
                </Text>
              </If>
            </View>
          </If>
        </View>
      </View>

      {/* Live Posture & Symmetry Readiness Strip */}
      <View
        testID="arm-measure-live-status"
        class="flex-row items-start gap-2 rounded-lg bg-secondary/50 px-3 py-2"
      >
        <StatusDot status={liveStatus().tone} class="mt-1 shrink-0" />
        <View class="min-w-0 flex-1 gap-0.5">
          <Text class="text-(length:--type-xs) font-medium text-foreground">
            {liveStatus().text}
          </Text>
          <If when={liveStatus().detail}>
            <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
              {liveStatus().detail}
            </Text>
          </If>
        </View>
      </View>

      {/* Step 1: T-Pose (Required — immediately applicable) */}
      <View class={`gap-1.5 rounded-lg bg-secondary/50 p-2.5 ${activeStep() === "tpose" ? "border border-primary/40" : ""}`.trim()}>
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <Text class="text-(length:--type-sm) font-medium text-foreground">
            {props.t("calibration-arm_measure-step_tpose")}
          </Text>
          <If when={step1Done()}>
            <Badge status="ok" label={props.t("calibration-arm_measure-captured_badge")} />
          </If>
        </View>
        <Text class="text-(length:--type-xs) text-muted-foreground">
          {props.t("calibration-arm_measure-step_tpose_hint")}
        </Text>
        <View class="flex-row flex-wrap gap-2">
          <Button
            testID="arm-measure-start"
            size="sm"
            variant={step1Done() ? "secondary" : "primary"}
            busy={samplingStep() === "tpose"}
            disabled={controlsDisabled() && !(countdown.counting()?.kind === "tpose")}
            label={stepButtonLabel("tpose", step1Done())}
            onPress={() => startStepCapture("tpose")}
          />
          <If when={step1Done()}>
            <Button
              testID="arm-measure-tpose-clear"
              size="sm"
              variant="ghost"
              disabled={busy() || isSamplingNow() || !!countdown.counting() || props.locked}
              label={props.t("calibration-quick_measure-clear_step")}
              onPress={() => clearStep("tpose")}
            />
          </If>
        </View>
      </View>

      {/* Step 2: Arms Straight Forward (Optional — resolves shoulder width) */}
      <View class={`gap-1.5 rounded-lg bg-secondary/50 p-2.5 ${activeStep() === "forward" ? "border border-primary/40" : ""}`.trim()}>
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <Text class="text-(length:--type-sm) font-medium text-foreground">
            {props.t("calibration-arm_measure-step_forward")}
          </Text>
          <If when={forwardSamples().length > 0} else={(
            <Badge status="info" label={props.t("calibration-arm_measure-optional_badge")} />
          )}>
            <Badge status="ok" label={props.t("calibration-arm_measure-captured_badge")} />
          </If>
        </View>
        <Text class="text-(length:--type-xs) text-muted-foreground">
          {props.t("calibration-arm_measure-step_forward_hint")}
        </Text>
        <View class="flex-row flex-wrap gap-2">
          <Button
            testID="arm-measure-forward"
            size="sm"
            variant={step1Done() && forwardSamples().length === 0 ? "primary" : "secondary"}
            busy={samplingStep() === "forward"}
            disabled={(!step1Done() || controlsDisabled()) && !(countdown.counting()?.kind === "forward")}
            label={stepButtonLabel("forward", forwardSamples().length > 0)}
            onPress={() => startStepCapture("forward")}
          />
          <If when={forwardSamples().length > 0}>
            <Button
              testID="arm-measure-forward-clear"
              size="sm"
              variant="ghost"
              disabled={busy() || isSamplingNow() || !!countdown.counting() || props.locked}
              label={props.t("calibration-quick_measure-clear_step")}
              onPress={() => clearStep("forward")}
            />
          </If>
        </View>
      </View>

      {/* Step 3: 90° Bent Elbows (Optional — refines upper/lower arm split) */}
      <View class={`gap-1.5 rounded-lg bg-secondary/50 p-2.5 ${activeStep() === "bent" ? "border border-primary/40" : ""}`.trim()}>
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <Text class="text-(length:--type-sm) font-medium text-foreground">
            {props.t("calibration-arm_measure-step_bent")}
          </Text>
          <If when={bentSamples().length > 0} else={(
            <Badge status="info" label={props.t("calibration-arm_measure-optional_badge")} />
          )}>
            <Badge status="ok" label={props.t("calibration-arm_measure-captured_badge")} />
          </If>
        </View>
        <Text class="text-(length:--type-xs) text-muted-foreground">
          {props.t("calibration-arm_measure-step_bent_hint")}
        </Text>
        <View class="flex-row flex-wrap gap-2">
          <Button
            testID="arm-measure-bent"
            size="sm"
            variant={step1Done() && forwardSamples().length > 0 && bentSamples().length === 0 ? "primary" : "secondary"}
            busy={samplingStep() === "bent"}
            disabled={(!step1Done() || controlsDisabled()) && !(countdown.counting()?.kind === "bent")}
            label={stepButtonLabel("bent", bentSamples().length > 0)}
            onPress={() => startStepCapture("bent")}
          />
          <If when={bentSamples().length > 0}>
            <Button
              testID="arm-measure-bent-clear"
              size="sm"
              variant="ghost"
              disabled={busy() || isSamplingNow() || !!countdown.counting() || props.locked}
              label={props.t("calibration-quick_measure-clear_step")}
              onPress={() => clearStep("bent")}
            />
          </If>
        </View>
      </View>

      <If when={errorText()}>
        {(msg) => (
          <Text
            testID="arm-measure-error"
            accessibilityLiveRegion="polite"
            class="text-(length:--type-xs) text-destructive"
          >
            {msg()}
          </Text>
        )}
      </If>

      {/* Measured Preview & Confirm Apply */}
      <If when={readyPreview()}>
        {(preview) => (
          <View testID="arm-measure-preview" class="gap-2 rounded-lg border border-primary/40 bg-background/60 p-3">
            <View class="flex-row flex-wrap items-center justify-between gap-2">
              <Text class="text-(length:--type-xs) font-semibold text-foreground">
                {props.t("calibration-arm_measure-preview_title")}
              </Text>
              <If when={preview().spreadWarning || preview().shouldersClamped || preview().ratioClamped}>
                <Badge status="warning" label={props.t("calibration-quick_measure-soft_warn_badge")} />
              </If>
            </View>
            <View class="flex-row items-center justify-between gap-2">
              <Text class="text-(length:--type-xs) text-muted-foreground">
                {props.t("skeleton_bone-UPPER_ARM")}
              </Text>
              <Text class="text-(length:--type-sm) font-semibold tabular-nums text-foreground">
                {`${fmtCm(preview().currentUpperMetres)} → ${fmtCm(preview().upperArmMetres)}`}
              </Text>
            </View>
            <View class="flex-row items-center justify-between gap-2">
              <Text class="text-(length:--type-xs) text-muted-foreground">
                {props.t("skeleton_bone-LOWER_ARM")}
              </Text>
              <Text class="text-(length:--type-sm) font-semibold tabular-nums text-foreground">
                {`${fmtCm(preview().currentLowerMetres)} → ${fmtCm(preview().lowerArmMetres)}`}
              </Text>
            </View>
            <If when={preview().shouldersMeasured && typeof preview().shouldersWidthMetres === "number"}>
              <View testID="arm-measure-preview-shoulders" class="flex-row items-center justify-between gap-2">
                <Text class="text-(length:--type-xs) text-muted-foreground">
                  {props.t("skeleton_bone-SHOULDERS_WIDTH")}
                </Text>
                <Text class="text-(length:--type-sm) font-semibold tabular-nums text-foreground">
                  {`${fmtCm(preview().currentShouldersWidthMetres ?? preview().shouldersWidthMetres!)} → ${fmtCm(preview().shouldersWidthMetres!)}`}
                </Text>
              </View>
            </If>
            <View class="flex-row items-center justify-between gap-2">
              <Text class="text-(length:--type-xs) text-muted-foreground">
                {props.t("calibration-arm_measure-total_single_arm")}
              </Text>
              <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                {fmtCm(preview().totalArmMetres)}
              </Text>
            </View>
            <If when={preview().spreadWarning}>
              <Text testID="arm-measure-spread-warning" class="text-(length:--type-xs) text-warning-text">
                {props.t("calibration-arm_measure-warn_spread", {
                  spreadCm: (preview().spreadMetres * 100).toFixed(1),
                })}
              </Text>
            </If>
            <If when={preview().shouldersClamped}>
              <Text testID="arm-measure-shoulders-warning" class="text-(length:--type-xs) text-warning-text">
                {props.t("calibration-arm_measure-warn_shoulders_clamped")}
              </Text>
            </If>
            <If when={preview().ratioClamped}>
              <Text testID="arm-measure-ratio-warning" class="text-(length:--type-xs) text-warning-text">
                {props.t("calibration-arm_measure-warn_ratio_clamped")}
              </Text>
            </If>
            <Button
              testID="arm-measure-apply"
              variant="primary"
              busy={busy()}
              disabled={busy() || isSamplingNow() || !!countdown.counting() || props.locked}
              label={props.t(
                preview().shouldersMeasured
                  ? "calibration-arm_measure-apply_with_shoulders"
                  : "calibration-arm_measure-apply",
              )}
              onPress={() => {
                void applyMeasured();
              }}
            />
          </View>
        )}
      </If>
    </Card>
  );
}
