import { cleanup, computed, effect, signal, Text, untracked, View } from "nsh";
import { createResetCountdown, type ResetCountdownAudio } from "../../lib/resetCountdown";
import type { GuideMotion } from "../../components/Viewport3D";
import { Badge, Button, Card, StatusDot, Switch, type Status } from "../../ui";
import type { ProfileEpoch, Translate } from "../../store";
import { StepMotionGuide } from "./StepMotionGuide";
import { allocAssistantToken, type MeasurementAssistantRequest } from "./ArmLengthMeasurePanel";

export interface QuickMeasureSample {
  readonly side: "left" | "right";
  readonly yMetres: number;
  readonly gravityLocal: readonly [number, number, number];
  readonly tiltDeg?: number;
  readonly tiltOk?: boolean;
  readonly tiltWarn?: boolean;
}

export type QuickMeasureSampleResponse =
  | ({ readonly ok: true } & QuickMeasureSample)
  | {
      readonly ok: false;
      readonly error: "tracking_unavailable" | "no_controller" | "invalid_orientation";
    };

export type QuickMeasureEvaluation =
  | {
      readonly ok: true;
      readonly hipHeightMetres: number;
      readonly kneeHeightMetres: number;
      readonly lowerLegMetres: number;
      readonly upperLegMetres: number;
      readonly inferredTorsoMetres: number;
      readonly maxTiltDeg: number;
      readonly tiltWarning?: boolean;
      readonly kneeSpreadMetres: number;
      readonly hipSpreadMetres: number;
      readonly spreadWarning?: boolean;
      readonly kneeSamples: number;
      readonly hipSamples: number;
    }
  | {
      readonly ok: false;
      readonly error: "grip_tilt" | "knee_spread" | "hip_spread" | "mismatched_controller" | "implausible" | "invalid";
      readonly maxTiltDeg?: number;
      readonly spreadMetres?: number;
    };

export interface QuickLegMeasurePanelProps {
  t: Translate;
  /** Profile epoch bound when this wizard mounted. */
  epoch: ProfileEpoch | null;
  /** Live reactive profile epoch used to reject stale async completions. */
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
  onSample: (
    preferredSide: "left" | "right" | null,
    referenceGravity: readonly [number, number, number] | null,
  ) => Promise<QuickMeasureSampleResponse>;
  /** Optional read-only poller for live controller tilt feedback before capture. */
  onPollTilt?: (
    preferredSide: "left" | "right" | null,
    referenceGravity: readonly [number, number, number] | null,
  ) => Promise<QuickMeasureSampleResponse>;
  onEvaluate: (
    floor: QuickMeasureSample,
    knee: readonly QuickMeasureSample[],
    hip: readonly QuickMeasureSample[],
  ) => Promise<QuickMeasureEvaluation>;
  onApply: (event: { hipHeightMetres: number; kneeHeightMetres: number; epoch: ProfileEpoch | null }) => void | Promise<void>;
  onClose: () => void;
}

type CaptureStep = "floor" | "knee" | "hip";
const fmtCm = (metres: number) => `${(metres * 100).toFixed(1)} cm`;

function stepMotion(step: CaptureStep): GuideMotion {
  if (step === "floor") return "MeasureLegFloor";
  if (step === "knee") return "MeasureLegKnee";
  return "MeasureLegHip";
}

/** In-page controller leg quick-measure wizard with step-synced 3D demonstrations and SteamVR room markers. */
export function QuickLegMeasurePanel(props: QuickLegMeasurePanelProps) {
  const sessionToken = allocAssistantToken();
  const vrEnabled = signal(Boolean(props.vrGuidanceAvailable && (props.vrGuidanceDefault ?? true)));
  const useRoomFloor = signal(false);
  const activeStep = signal<CaptureStep>("floor");
  const floor = signal<QuickMeasureSample | null>(null);
  const kneeSamples = signal<readonly QuickMeasureSample[]>([]);
  const hipSamples = signal<readonly QuickMeasureSample[]>([]);
  const evaluation = signal<QuickMeasureEvaluation | null>(null);
  const errorText = signal<string | null>(null);
  const liveTilt = signal<{ deg: number; ok: boolean; warn: boolean } | null>(null);
  const liveHeightM = signal<number | null>(null);
  const vrCountdown = signal<number | null>(null);
  const busy = signal(false);
  let disposed = false;
  let lastVrRevision = -1;

  const isEpochCurrent = () => !disposed && props.currentEpoch() === props.epoch;
  const canSampleNow = () => isEpochCurrent() && props.available && !props.locked;
  const countdown = createResetCountdown<CaptureStep>(canSampleNow);

  function trackVrRevision(raw: unknown) {
    if (raw && typeof raw === "object" && "revision" in raw) {
      const rev = (raw as { revision?: unknown }).revision;
      if (typeof rev === "number") lastVrRevision = rev;
    }
  }

  function pushVrSync(
    overrides?: Partial<{
      vrEnabled: boolean;
      step: CaptureStep;
      useRoomFloor: boolean;
      floor: QuickMeasureSample | null;
      knee: readonly QuickMeasureSample[];
      hip: readonly QuickMeasureSample[];
    }>,
  ) {
    if (!props.onMeasurementAssistant || !props.vrGuidanceAvailable) return;
    void Promise.resolve(
      props.onMeasurementAssistant("sync", {
        vrEnabled: overrides?.vrEnabled ?? vrEnabled(),
        step: overrides?.step ?? activeStep(),
        useRoomFloor: overrides?.useRoomFloor ?? useRoomFloor(),
        floor: overrides && "floor" in overrides ? overrides.floor : floor(),
        knee: overrides?.knee ?? kneeSamples(),
        hip: overrides?.hip ?? hipSamples(),
        delayMs: props.delayMs(),
      }),
    )
      .then(trackVrRevision)
      .catch(() => {});
  }

  if (props.onMeasurementAssistant && props.vrGuidanceAvailable) {
    void Promise.resolve(
      props.onMeasurementAssistant("open", {
        token: sessionToken,
        kind: "leg",
        vrEnabled: vrEnabled(),
        delayMs: props.delayMs(),
        useRoomFloor: useRoomFloor(),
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
      void Promise.resolve(props.onMeasurementAssistant("close", { token: sessionToken, kind: "leg" })).catch(() => {});
    }
  });

  const counting = () => countdown.counting();
  const controlsDisabled = () => props.locked || busy() || vrCountdown() !== null || !props.available;
  const floorReady = () => useRoomFloor() || floor() !== null;
  const referenceGrip = computed<QuickMeasureSample | null>(() =>
    useRoomFloor() ? (kneeSamples()[0] ?? null) : floor(),
  );

  // Poll controller tilt gently (and mirror VR trigger captures, step advances, or apply).
  effect(() => {
    const poll = props.onPollTilt;
    const assist = props.vrGuidanceAvailable ? props.onMeasurementAssistant : undefined;
    const ref = referenceGrip();
    const vrOn = vrEnabled();
    if ((!poll || !ref || !props.available) && (!assist || !vrOn)) {
      return;
    }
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
              leg?: {
                step?: CaptureStep;
                useRoomFloor?: boolean;
                floor?: QuickMeasureSample | null;
                knee?: QuickMeasureSample[];
                hip?: QuickMeasureSample[];
                evaluation?: QuickMeasureEvaluation | null;
                liveTilt?: { deg: number; ok: boolean; warn: boolean } | null;
                liveHeightMetres?: number | null;
                countdownSeconds?: number | null;
                error?: string | null;
                errorValue?: number | null;
                applied?: boolean;
              };
            } | null;
            if (!active || disposed) return;
            if (raw && raw.kind === "leg" && raw.leg) {
              vrCountdown.set(raw.leg.countdownSeconds ?? null);
              if (typeof raw.leg.liveHeightMetres === "number") {
                liveHeightM.set(raw.leg.liveHeightMetres);
              }
              if (raw.leg.liveTilt) {
                liveTilt.set(raw.leg.liveTilt);
              }
              const rev = typeof raw.revision === "number" ? raw.revision : -1;
              if (rev !== lastVrRevision) {
                lastVrRevision = rev;
                if (raw.leg.applied) {
                  props.onVrApplied?.(props.epoch);
                  props.onClose();
                  return;
                }
                if (typeof raw.leg.useRoomFloor === "boolean") {
                  useRoomFloor.set(raw.leg.useRoomFloor);
                }
                if (raw.leg.step) {
                  activeStep.set(raw.leg.step);
                }
                if ("floor" in raw.leg) {
                  floor.set(raw.leg.floor ?? null);
                }
                if (Array.isArray(raw.leg.knee)) {
                  kneeSamples.set(raw.leg.knee);
                }
                if (Array.isArray(raw.leg.hip)) {
                  hipSamples.set(raw.leg.hip);
                }
                if (raw.leg.evaluation !== undefined) {
                  evaluation.set(raw.leg.evaluation ?? null);
                  errorText.set(
                    raw.leg.evaluation && !raw.leg.evaluation.ok
                      ? formatEvalError(raw.leg.evaluation)
                      : null,
                  );
                } else if (raw.leg.error) {
                  errorText.set(formatVrLegError(raw.leg.error, raw.leg.errorValue ?? undefined));
                }
              }
              if (raw.state === "off" && raw.vrEnabled === false && !raw.leg.applied) {
                vrCountdown.set(null);
                vrEnabled.set(false);
              }
            } else if (raw && raw.state === "off" && !raw.kind) {
              vrCountdown.set(null);
              vrEnabled.set(false);
            }
          }
          if (poll && ref && props.available) {
            const res = await poll(ref.side, ref.gravityLocal);
            if (!active || disposed) return;
            if (res.ok && typeof res.tiltDeg === "number") {
              liveTilt.set({
                deg: res.tiltDeg,
                ok: res.tiltOk !== false,
                warn: res.tiltWarn === true || (res.tiltOk !== false && res.tiltDeg > 20.0001),
              });
            } else {
              liveTilt.set(null);
            }
          }
        } catch {
          if (active && !disposed && !untracked(vrEnabled)) liveTilt.set(null);
        } finally {
          inFlight = false;
        }
      })();
    };
    tick();
    const timer = setInterval(tick, 250);
    return () => {
      active = false;
      clearInterval(timer);
    };
  });

  const activeLiveTilt = computed(() =>
    (props.onPollTilt || (props.vrGuidanceAvailable && vrEnabled())) && referenceGrip() && props.available
      ? liveTilt()
      : null,
  );

  function syncActive(nextBusy: boolean, nextCounting: boolean) {
    props.onActiveChange?.(nextBusy || nextCounting);
  }

  function effectiveFloor(nextKnee: readonly QuickMeasureSample[]): QuickMeasureSample | null {
    if (!useRoomFloor()) return floor();
    const anchor = nextKnee[0];
    if (!anchor) return null;
    return { side: anchor.side, yMetres: 0, gravityLocal: anchor.gravityLocal };
  }

  function formatSampleError(code: "tracking_unavailable" | "no_controller" | "invalid_orientation"): string {
    switch (code) {
      case "no_controller":
        return props.t("calibration-quick_measure-error_no_controller");
      case "invalid_orientation":
        return props.t("calibration-quick_measure-error_orientation");
      default:
        return props.t("calibration-quick_measure-error_tracking");
    }
  }

  function formatEvalError(result: Extract<QuickMeasureEvaluation, { ok: false }>): string {
    switch (result.error) {
      case "grip_tilt":
        return props.t("calibration-quick_measure-error_tilt", {
          tiltDeg: (result.maxTiltDeg ?? 0).toFixed(1),
        });
      case "knee_spread":
        return props.t("calibration-quick_measure-error_spread", {
          point: props.t("calibration-quick_measure-point_knee"),
          spreadCm: ((result.spreadMetres ?? 0) * 100).toFixed(1),
        });
      case "hip_spread":
        return props.t("calibration-quick_measure-error_spread", {
          point: props.t("calibration-quick_measure-point_hip"),
          spreadCm: ((result.spreadMetres ?? 0) * 100).toFixed(1),
        });
      case "mismatched_controller":
        return props.t("calibration-quick_measure-error_controller");
      default:
        return props.t("calibration-quick_measure-error_implausible");
    }
  }

  function formatVrLegError(code: string, value?: number): string {
    if (code === "save_failed") {
      return props.t("calibration-proportions-save_error");
    }
    if (code === "grip_tilt") {
      return props.t("calibration-quick_measure-error_tilt", { tiltDeg: (value ?? 0).toFixed(1) });
    }
    if (code === "knee_spread") {
      return props.t("calibration-quick_measure-error_spread", {
        point: props.t("calibration-quick_measure-point_knee"),
        spreadCm: ((value ?? 0) * 100).toFixed(1),
      });
    }
    if (code === "hip_spread") {
      return props.t("calibration-quick_measure-error_spread", {
        point: props.t("calibration-quick_measure-point_hip"),
        spreadCm: ((value ?? 0) * 100).toFixed(1),
      });
    }
    if (code === "no_controller" || code === "invalid_orientation" || code === "tracking_unavailable") {
      return formatSampleError(code);
    }
    if (code === "mismatched_controller") {
      return props.t("calibration-quick_measure-error_controller");
    }
    return props.t("calibration-quick_measure-error_implausible");
  }

  async function reevaluate(
    nextKnee: readonly QuickMeasureSample[],
    nextHip: readonly QuickMeasureSample[],
    nextStep?: CaptureStep,
  ) {
    evaluation.set(null);
    const refFloor = effectiveFloor(nextKnee);
    if (refFloor && nextKnee.length > 0 && nextHip.length > 0) {
      const result = await props.onEvaluate(refFloor, nextKnee, nextHip);
      if (!isEpochCurrent()) return;
      kneeSamples.set(nextKnee);
      hipSamples.set(nextHip);
      if (nextStep) activeStep.set(nextStep);
      evaluation.set(result);
      errorText.set(result.ok ? null : formatEvalError(result));
      pushVrSync({ knee: nextKnee, hip: nextHip, step: nextStep ?? activeStep() });
    } else {
      kneeSamples.set(nextKnee);
      hipSamples.set(nextHip);
      if (nextStep) activeStep.set(nextStep);
      pushVrSync({ knee: nextKnee, hip: nextHip, step: nextStep ?? activeStep() });
    }
  }

  async function runCapture(step: CaptureStep) {
    if (!canSampleNow()) {
      syncActive(false, false);
      return;
    }
    busy.set(true);
    syncActive(true, false);
    errorText.set(null);
    try {
      const ref = step === "floor" ? null : referenceGrip();
      if (step !== "floor" && !useRoomFloor() && !ref) return;
      const response = await props.onSample(
        ref ? ref.side : null,
        ref ? ref.gravityLocal : null,
      );
      if (!isEpochCurrent()) return;
      if (!response.ok) {
        errorText.set(formatSampleError(response.error));
        return;
      }
      if (ref && response.tiltOk === false) {
        errorText.set(
          props.t("calibration-quick_measure-error_tilt", {
            tiltDeg: (response.tiltDeg ?? 0).toFixed(1),
          }),
        );
        return;
      }
      const sample: QuickMeasureSample = {
        side: response.side,
        yMetres: response.yMetres,
        gravityLocal: response.gravityLocal,
        tiltDeg: response.tiltDeg,
        tiltOk: response.tiltOk,
        tiltWarn: response.tiltWarn,
      };
      if (step === "floor") {
        floor.set(sample);
        kneeSamples.set([]);
        hipSamples.set([]);
        evaluation.set(null);
        activeStep.set("knee");
        pushVrSync({ floor: sample, knee: [], hip: [], step: "knee" });
        return;
      }

      const nextKnee = step === "knee" ? [...kneeSamples(), sample] : kneeSamples();
      const nextHip = step === "hip" ? [...hipSamples(), sample] : hipSamples();
      const nextStep: CaptureStep = step === "knee" && nextHip.length === 0 ? "hip" : step;
      await reevaluate(nextKnee, nextHip, nextStep);
    } catch {
      if (isEpochCurrent()) {
        errorText.set(props.t("calibration-quick_measure-error_tracking"));
      }
    } finally {
      if (!disposed) {
        busy.set(false);
        syncActive(false, !!countdown.counting());
      }
    }
  }

  function startCapture(step: CaptureStep) {
    const active = counting();
    if (active && active.kind === step) {
      countdown.cancel();
      syncActive(busy(), false);
      return;
    }
    if (controlsDisabled()) return;
    if (step === "knee" && !floorReady()) return;
    if (step === "hip" && (!floorReady() || kneeSamples().length === 0)) return;
    activeStep.set(step);
    pushVrSync({ step });
    errorText.set(null);
    syncActive(busy(), true);
    countdown.start(
      step,
      props.delayMs(),
      () => { void runCapture(step); },
      { audio: props.audio, soundType: "mounting" },
    );
    if (!countdown.counting()) {
      syncActive(busy(), false);
    }
  }

  function selectStepPreview(step: CaptureStep) {
    if (step === "floor" && useRoomFloor()) return;
    activeStep.set(step);
    pushVrSync({ step });
  }

  function clearStep(step: CaptureStep) {
    if (busy() || counting() || props.locked) return;
    errorText.set(null);
    if (step === "floor") {
      floor.set(null);
      kneeSamples.set([]);
      hipSamples.set([]);
      activeStep.set("floor");
      pushVrSync({ floor: null, knee: [], hip: [], step: "floor" });
    } else if (step === "knee") {
      kneeSamples.set([]);
      hipSamples.set([]);
      activeStep.set("knee");
      pushVrSync({ knee: [], hip: [], step: "knee" });
    } else {
      hipSamples.set([]);
      activeStep.set("hip");
      pushVrSync({ hip: [], step: "hip" });
    }
    evaluation.set(null);
  }

  function undoLast(step: "knee" | "hip") {
    if (busy() || counting() || props.locked) return;
    const nextKnee = step === "knee" ? kneeSamples().slice(0, -1) : kneeSamples();
    const nextHip = step === "hip" ? hipSamples().slice(0, -1) : hipSamples();
    errorText.set(null);
    void reevaluate(nextKnee, nextHip, step);
  }

  function toggleRoomFloor(checked: boolean) {
    if (busy() || counting() || props.locked) return;
    const nextStep: CaptureStep = checked ? "knee" : "floor";
    useRoomFloor.set(checked);
    floor.set(null);
    kneeSamples.set([]);
    hipSamples.set([]);
    evaluation.set(null);
    errorText.set(null);
    liveTilt.set(null);
    activeStep.set(nextStep);
    pushVrSync({ useRoomFloor: checked, floor: null, knee: [], hip: [], step: nextStep });
  }

  function toggleVrGuidance(checked: boolean) {
    if (!checked) vrCountdown.set(null);
    vrEnabled.set(checked);
    if (props.onMeasurementAssistant && props.vrGuidanceAvailable) {
      void Promise.resolve(
        props.onMeasurementAssistant(checked ? "open" : "sync", {
          token: sessionToken,
          kind: "leg",
          vrEnabled: checked,
          delayMs: props.delayMs(),
          useRoomFloor: useRoomFloor(),
          step: activeStep(),
        }),
      )
        .then(trackVrRevision)
        .catch(() => {});
      if (checked) pushVrSync({ vrEnabled: true });
    }
  }

  async function applyMeasured() {
    const result = evaluation();
    if (!result || !result.ok || busy() || counting() || props.locked || !isEpochCurrent()) return;
    busy.set(true);
    syncActive(true, false);
    errorText.set(null);
    try {
      await props.onApply({
        hipHeightMetres: result.hipHeightMetres,
        kneeHeightMetres: result.kneeHeightMetres,
        epoch: props.epoch,
      });
      if (isEpochCurrent()) {
        props.onClose();
      }
    } catch (cause) {
      if (isEpochCurrent()) {
        errorText.set(cause instanceof Error ? cause.message : props.t("calibration-proportions-save_error"));
      }
    } finally {
      if (!disposed) {
        busy.set(false);
        syncActive(false, false);
      }
    }
  }

  const readyPreview = computed(() => {
    const result = evaluation();
    return result && result.ok ? result : null;
  });

  const liveTiltTone = computed<Status>(() => {
    const t = activeLiveTilt();
    if (!t) return "info";
    if (!t.ok) return "error";
    return t.warn ? "warning" : "ok";
  });

  const liveTiltLabel = computed(() => {
    const t = activeLiveTilt();
    if (!t) return "";
    const deg = t.deg.toFixed(1);
    if (!t.ok) return props.t("calibration-quick_measure-live_tilt_bad", { tiltDeg: deg });
    if (t.warn) return props.t("calibration-quick_measure-live_tilt_warn", { tiltDeg: deg });
    return props.t("calibration-quick_measure-live_tilt_ok", { tiltDeg: deg });
  });

  const stepName = (step: CaptureStep) =>
    props.t(
      step === "floor"
        ? "calibration-quick_measure-step_floor"
        : step === "knee"
          ? "calibration-quick_measure-step_knee"
          : "calibration-quick_measure-step_hip",
    );

  const activeTipKey = computed(() => {
    const step = activeStep();
    if (step === "floor") return "calibration-quick_measure-tip_floor";
    if (step === "knee") return "calibration-quick_measure-tip_knee";
    return "calibration-quick_measure-tip_hip";
  });

  const buttonLabel = (step: CaptureStep, hasSamples: boolean) => {
    const active = counting();
    if (active && active.kind === step) return `${active.secondsLeft}s`;
    const vrSecs = vrCountdown();
    if (vrSecs !== null && activeStep() === step) return `${vrSecs}s`;
    return props.t(hasSamples ? "calibration-quick_measure-capture_again" : "calibration-quick_measure-capture");
  };

  const captureA11y = (step: CaptureStep) => {
    const active = counting();
    const point = stepName(step);
    return active && active.kind === step
      ? props.t("calibration-quick_measure-a11y_cancel", { point, seconds: String(active.secondsLeft) })
      : props.t("calibration-quick_measure-a11y_capture", { point });
  };

  return (
    <Card testID="quick-measure-panel" class="gap-3 border-primary/40">
      <View class="flex-row items-start justify-between gap-2">
        <View class="min-w-0 flex-1 gap-1">
          <Text role="header" class="text-(length:--type-sm) font-semibold text-foreground">
            {props.t("calibration-quick_measure-title")}
          </Text>
          <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
            {props.t("calibration-quick_measure-desc")}
          </Text>
        </View>
        <Button
          testID="quick-measure-close"
          size="sm"
          variant="ghost"
          label={props.t("step_mounting-cancel")}
          disabled={busy()}
          onPress={() => {
            countdown.cancel();
            syncActive(false, false);
            props.onClose();
          }}
        />
      </View>

      {/* Step-Synced 3D Posture Demonstration + Key Points */}
      <View testID="quick-measure-guide" class="gap-3 sm:flex-row sm:items-start">
        <View class="w-full sm:w-52 sm:shrink-0">
          <StepMotionGuide
            t={props.t}
            motion={stepMotion(activeStep())}
            label={`${stepName(activeStep())}: ${props.t(activeTipKey())}`}
          />
        </View>
        <View class="min-w-0 flex-1 gap-2">
          <View class="flex-row flex-wrap items-center gap-1.5">
            <If when={!useRoomFloor()}>
              <Button
                testID="quick-measure-preview-floor"
                size="sm"
                variant={activeStep() === "floor" ? "primary" : "ghost"}
                label={props.t("calibration-quick_measure-step_floor")}
                onPress={() => selectStepPreview("floor")}
              />
            </If>
            <Button
              testID="quick-measure-preview-knee"
              size="sm"
              variant={activeStep() === "knee" ? "primary" : "ghost"}
              label={props.t("calibration-quick_measure-step_knee")}
              onPress={() => selectStepPreview("knee")}
            />
            <Button
              testID="quick-measure-preview-hip"
              size="sm"
              variant={activeStep() === "hip" ? "primary" : "ghost"}
              label={props.t("calibration-quick_measure-step_hip")}
              onPress={() => selectStepPreview("hip")}
            />
          </View>
          <View class="gap-1.5">
            <Text class="text-(length:--type-xs) leading-relaxed text-foreground">
              {props.t(activeTipKey())}
            </Text>
            <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
              {props.t("calibration-quick_measure-tip_controller_center")}
            </Text>
          </View>
          <If when={props.vrGuidanceAvailable && props.onMeasurementAssistant}>
            <View class="gap-1 border-t border-border/70 pt-2">
              <Switch
                testID="quick-measure-vr-toggle"
                size="sm"
                label={props.t("calibration-measure-vr_guide_toggle")}
                checked={vrEnabled()}
                disabled={busy() || props.locked}
                onChange={({ checked }) => toggleVrGuidance(checked)}
              />
              <If when={vrEnabled()}>
                <Text class="text-(length:--type-xs) text-muted-foreground">
                  {props.t("calibration-quick_measure-vr_trigger_hint")}
                </Text>
              </If>
            </View>
          </If>
        </View>
      </View>

      {/* Optional Room Floor Mode (skips bending down to touch the floor when SteamVR floor is calibrated) */}
      <View class="gap-1 rounded-lg bg-secondary/40 px-2.5 py-2">
        <Switch
          testID="quick-measure-room-floor"
          size="sm"
          label={props.t("calibration-quick_measure-use_room_floor")}
          checked={useRoomFloor()}
          disabled={busy() || !!counting() || props.locked}
          onChange={({ checked }) => toggleRoomFloor(checked)}
        />
        <Text class="text-(length:--type-xs) text-muted-foreground">
          {props.t("calibration-quick_measure-use_room_floor_hint")}
        </Text>
      </View>

      {/* Live Controller Tilt & Height Feedback */}
      <If when={activeLiveTilt() || liveHeightM() !== null}>
        <View testID="quick-measure-live-tilt" class="flex-row flex-wrap items-center gap-2 rounded-lg bg-secondary/50 px-2.5 py-1.5">
          <StatusDot status={liveTiltTone()} class="shrink-0" />
          <If when={activeLiveTilt()}>
            <Text class="min-w-0 flex-1 text-(length:--type-xs) tabular-nums text-foreground">
              {liveTiltLabel()}
            </Text>
          </If>
          <If when={liveHeightM() !== null}>
            <Text class="text-(length:--type-xs) font-medium tabular-nums text-muted-foreground">
              {fmtCm(liveHeightM()!)}
            </Text>
          </If>
        </View>
      </If>

      {/* Step 1: Floor (or Room Floor badge) */}
      <If when={!useRoomFloor()} else={(
        <View testID="quick-measure-room-floor-badge" class="flex-row flex-wrap items-center justify-between gap-2 rounded-lg bg-secondary/50 p-2.5">
          <Text class="text-(length:--type-sm) font-medium text-foreground">
            {props.t("calibration-quick_measure-step_floor")}
          </Text>
          <Badge status="info" label={props.t("calibration-quick_measure-room_floor_active")} />
        </View>
      )}>
        <View class={`gap-1.5 rounded-lg bg-secondary/50 p-2.5 ${activeStep() === "floor" ? "border border-primary/40" : ""}`.trim()}>
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <Text class="text-(length:--type-sm) font-medium text-foreground">
              {props.t("calibration-quick_measure-step_floor")}
            </Text>
            <If when={floor()}>
              <Badge status="ok" label={props.t("calibration-quick_measure-captured_count", { count: "1" })} />
            </If>
          </View>
          <Text class="text-(length:--type-xs) text-muted-foreground">
            {props.t("calibration-quick_measure-step_floor_hint")}
          </Text>
          <View class="flex-row flex-wrap gap-2">
            <Button
              testID="quick-measure-floor"
              size="sm"
              variant={floor() ? "secondary" : "primary"}
              accessibilityLabel={captureA11y("floor")}
              disabled={controlsDisabled() || (!!counting() && counting()!.kind !== "floor")}
              label={buttonLabel("floor", false)}
              onPress={() => startCapture("floor")}
            />
            <If when={floor()}>
              <Button
                testID="quick-measure-floor-clear"
                size="sm"
                variant="ghost"
                accessibilityLabel={props.t("calibration-quick_measure-a11y_clear", { point: stepName("floor") })}
                disabled={busy() || !!counting() || props.locked}
                label={props.t("calibration-quick_measure-clear_step")}
                onPress={() => clearStep("floor")}
              />
            </If>
          </View>
        </View>
      </If>

      {/* Step 2: Lateral Knee */}
      <View class={`gap-1.5 rounded-lg bg-secondary/50 p-2.5 ${activeStep() === "knee" ? "border border-primary/40" : ""}`.trim()}>
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <Text class="text-(length:--type-sm) font-medium text-foreground">
            {props.t("calibration-quick_measure-step_knee")}
          </Text>
          <If when={kneeSamples().length > 0}>
            <Badge
              status={kneeSamples().some((s) => s.tiltWarn) ? "warning" : "ok"}
              label={props.t("calibration-quick_measure-captured_count", { count: String(kneeSamples().length) })}
            />
          </If>
        </View>
        <Text class="text-(length:--type-xs) text-muted-foreground">
          {props.t("calibration-quick_measure-step_knee_hint")}
        </Text>
        <View class="flex-row flex-wrap gap-2">
          <Button
            testID="quick-measure-knee"
            size="sm"
            variant={floorReady() && kneeSamples().length === 0 ? "primary" : "secondary"}
            accessibilityLabel={captureA11y("knee")}
            disabled={!floorReady() || controlsDisabled() || (!!counting() && counting()!.kind !== "knee")}
            label={buttonLabel("knee", kneeSamples().length > 0)}
            onPress={() => startCapture("knee")}
          />
          <If when={kneeSamples().length > 1}>
            <Button
              testID="quick-measure-knee-undo"
              size="sm"
              variant="ghost"
              disabled={busy() || !!counting() || props.locked}
              label={props.t("calibration-quick_measure-undo_last")}
              onPress={() => undoLast("knee")}
            />
          </If>
          <If when={kneeSamples().length > 0}>
            <Button
              testID="quick-measure-knee-clear"
              size="sm"
              variant="ghost"
              accessibilityLabel={props.t("calibration-quick_measure-a11y_clear", { point: stepName("knee") })}
              disabled={busy() || !!counting() || props.locked}
              label={props.t("calibration-quick_measure-clear_step")}
              onPress={() => clearStep("knee")}
            />
          </If>
        </View>
      </View>

      {/* Step 3: Lateral Hip */}
      <View class={`gap-1.5 rounded-lg bg-secondary/50 p-2.5 ${activeStep() === "hip" ? "border border-primary/40" : ""}`.trim()}>
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <Text class="text-(length:--type-sm) font-medium text-foreground">
            {props.t("calibration-quick_measure-step_hip")}
          </Text>
          <If when={hipSamples().length > 0}>
            <Badge
              status={hipSamples().some((s) => s.tiltWarn) ? "warning" : "ok"}
              label={props.t("calibration-quick_measure-captured_count", { count: String(hipSamples().length) })}
            />
          </If>
        </View>
        <Text class="text-(length:--type-xs) text-muted-foreground">
          {props.t("calibration-quick_measure-step_hip_hint")}
        </Text>
        <View class="flex-row flex-wrap gap-2">
          <Button
            testID="quick-measure-hip"
            size="sm"
            variant={floorReady() && kneeSamples().length > 0 && hipSamples().length === 0 ? "primary" : "secondary"}
            accessibilityLabel={captureA11y("hip")}
            disabled={!floorReady() || kneeSamples().length === 0 || controlsDisabled() || (!!counting() && counting()!.kind !== "hip")}
            label={buttonLabel("hip", hipSamples().length > 0)}
            onPress={() => startCapture("hip")}
          />
          <If when={hipSamples().length > 1}>
            <Button
              testID="quick-measure-hip-undo"
              size="sm"
              variant="ghost"
              disabled={busy() || !!counting() || props.locked}
              label={props.t("calibration-quick_measure-undo_last")}
              onPress={() => undoLast("hip")}
            />
          </If>
          <If when={hipSamples().length > 0}>
            <Button
              testID="quick-measure-hip-clear"
              size="sm"
              variant="ghost"
              accessibilityLabel={props.t("calibration-quick_measure-a11y_clear", { point: stepName("hip") })}
              disabled={busy() || !!counting() || props.locked}
              label={props.t("calibration-quick_measure-clear_step")}
              onPress={() => clearStep("hip")}
            />
          </If>
        </View>
      </View>

      <If when={errorText()}>
        {(msg) => (
          <Text testID="quick-measure-error" accessibilityLiveRegion="polite" class="text-(length:--type-xs) text-destructive">
            {msg()}
          </Text>
        )}
      </If>

      {/* Preview & Atomic Apply */}
      <If when={readyPreview()}>
        {(preview) => (
          <View testID="quick-measure-preview" class="gap-2 rounded-lg border border-primary/40 bg-background/60 p-3">
            <View class="flex-row flex-wrap items-center justify-between gap-2">
              <Text class="text-(length:--type-xs) font-semibold text-foreground">
                {props.t("calibration-quick_measure-preview_title")}
              </Text>
              <If when={preview().tiltWarning || preview().spreadWarning}>
                <Badge status="warning" label={props.t("calibration-quick_measure-soft_warn_badge")} />
              </If>
            </View>
            <View class="flex-row items-center justify-between gap-2">
              <Text class="text-(length:--type-xs) text-muted-foreground">{props.t("calibration-height-macro_hip")}</Text>
              <Text class="text-(length:--type-sm) font-semibold tabular-nums text-foreground">
                {fmtCm(preview().hipHeightMetres)}
              </Text>
            </View>
            <View class="flex-row items-center justify-between gap-2">
              <Text class="text-(length:--type-xs) text-muted-foreground">{props.t("calibration-height-macro_knee")}</Text>
              <Text class="text-(length:--type-sm) font-semibold tabular-nums text-foreground">
                {fmtCm(preview().kneeHeightMetres)}
              </Text>
            </View>
            <View class="flex-row items-center justify-between gap-2">
              <Text class="text-(length:--type-xs) text-muted-foreground">
                {props.t("calibration-quick_measure-inferred_torso")}
              </Text>
              <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                {fmtCm(preview().inferredTorsoMetres)}
              </Text>
            </View>
            <Text class="text-(length:--type-xs) text-muted-foreground">
              {props.t("calibration-quick_measure-tilt_summary", { tiltDeg: preview().maxTiltDeg.toFixed(1) })}
            </Text>
            <If when={preview().tiltWarning}>
              <Text testID="quick-measure-tilt-warning" class="text-(length:--type-xs) text-warning-text">
                {props.t("calibration-quick_measure-warn_tilt", { tiltDeg: preview().maxTiltDeg.toFixed(1) })}
              </Text>
            </If>
            <If when={preview().spreadWarning}>
              <Text testID="quick-measure-spread-warning" class="text-(length:--type-xs) text-warning-text">
                {props.t("calibration-quick_measure-warn_spread", {
                  spreadCm: (Math.max(preview().kneeSpreadMetres, preview().hipSpreadMetres) * 100).toFixed(1),
                })}
              </Text>
            </If>
            <Button
              testID="quick-measure-apply"
              variant="primary"
              busy={busy()}
              disabled={busy() || !!counting() || props.locked}
              label={props.t("calibration-quick_measure-apply")}
              onPress={() => { void applyMeasured(); }}
            />
          </View>
        )}
      </If>
    </Card>
  );
}
