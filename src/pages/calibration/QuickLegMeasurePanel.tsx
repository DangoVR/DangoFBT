import { cleanup, computed, signal, Text, View } from "nsh";
import { createResetCountdown, type ResetCountdownAudio } from "../../lib/resetCountdown";
import { Badge, Button, Card } from "../../ui";
import type { ProfileEpoch } from "../../store";

export interface QuickMeasureSample {
  readonly side: "left" | "right";
  readonly yMetres: number;
  readonly gravityLocal: readonly [number, number, number];
  readonly tiltDeg?: number;
  readonly tiltOk?: boolean;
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
      readonly kneeSpreadMetres: number;
      readonly hipSpreadMetres: number;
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
  t: (key: string, args?: Record<string, string>) => string;
  /** Profile epoch bound when this wizard mounted. */
  epoch: ProfileEpoch | null;
  /** Live reactive profile epoch used to reject stale async completions. */
  currentEpoch: () => ProfileEpoch | null;
  available: boolean;
  locked: boolean;
  delayMs: () => number;
  audio?: ResetCountdownAudio;
  onActiveChange?: (active: boolean) => void;
  onSample: (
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

/** In-page same-grip 3-point controller quick-measure wizard (Floor -> Lateral Knee -> Lateral Hip). */
export function QuickLegMeasurePanel(props: QuickLegMeasurePanelProps) {
  const floor = signal<QuickMeasureSample | null>(null);
  const kneeSamples = signal<readonly QuickMeasureSample[]>([]);
  const hipSamples = signal<readonly QuickMeasureSample[]>([]);
  const evaluation = signal<QuickMeasureEvaluation | null>(null);
  const errorText = signal<string | null>(null);
  const busy = signal(false);
  let disposed = false;

  const isEpochCurrent = () => !disposed && props.currentEpoch() === props.epoch;
  const canSampleNow = () => isEpochCurrent() && props.available && !props.locked;
  const countdown = createResetCountdown<CaptureStep>(canSampleNow);

  cleanup(() => {
    disposed = true;
    countdown.cancel();
    props.onActiveChange?.(false);
  });

  const counting = () => countdown.counting();
  const controlsDisabled = () => props.locked || busy() || !props.available;

  function syncActive(nextBusy: boolean, nextCounting: boolean) {
    props.onActiveChange?.(nextBusy || nextCounting);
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

  async function runCapture(step: CaptureStep) {
    if (!canSampleNow()) {
      syncActive(false, false);
      return;
    }
    busy.set(true);
    syncActive(true, false);
    errorText.set(null);
    try {
      const refFloor = step === "floor" ? null : floor();
      if (step !== "floor" && !refFloor) return;
      const response = await props.onSample(
        refFloor ? refFloor.side : null,
        refFloor ? refFloor.gravityLocal : null,
      );
      if (!isEpochCurrent()) return;
      if (!response.ok) {
        errorText.set(formatSampleError(response.error));
        return;
      }
      if (step !== "floor" && response.tiltOk === false) {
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
      };
      if (step === "floor") {
        floor.set(sample);
        kneeSamples.set([]);
        hipSamples.set([]);
        evaluation.set(null);
        return;
      }

      const nextKnee = step === "knee" ? [...kneeSamples(), sample] : kneeSamples();
      const nextHip = step === "hip" ? [...hipSamples(), sample] : hipSamples();
      // Always clear any prior preview before re-evaluating updated samples.
      evaluation.set(null);
      if (refFloor && nextKnee.length > 0 && nextHip.length > 0) {
        const result = await props.onEvaluate(refFloor, nextKnee, nextHip);
        if (!isEpochCurrent()) return;
        kneeSamples.set(nextKnee);
        hipSamples.set(nextHip);
        evaluation.set(result);
        if (!result.ok) {
          errorText.set(formatEvalError(result));
        }
      } else {
        kneeSamples.set(nextKnee);
        hipSamples.set(nextHip);
      }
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
    if (step === "knee" && !floor()) return;
    if (step === "hip" && (!floor() || kneeSamples().length === 0)) return;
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

  function clearStep(step: CaptureStep) {
    if (busy() || counting() || props.locked) return;
    errorText.set(null);
    if (step === "floor") {
      floor.set(null);
      kneeSamples.set([]);
      hipSamples.set([]);
    } else if (step === "knee") {
      kneeSamples.set([]);
      hipSamples.set([]);
    } else {
      hipSamples.set([]);
    }
    evaluation.set(null);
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

  const stepName = (step: CaptureStep) =>
    props.t(
      step === "floor"
        ? "calibration-quick_measure-step_floor"
        : step === "knee"
          ? "calibration-quick_measure-step_knee"
          : "calibration-quick_measure-step_hip",
    );

  const buttonLabel = (step: CaptureStep, hasSamples: boolean) => {
    const active = counting();
    if (active && active.kind === step) return `${active.secondsLeft}s`;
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

      {/* Step 1: Floor */}
      <View class="gap-1.5 rounded-lg bg-secondary/50 p-2.5">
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

      {/* Step 2: Lateral Knee */}
      <View class="gap-1.5 rounded-lg bg-secondary/50 p-2.5">
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <Text class="text-(length:--type-sm) font-medium text-foreground">
            {props.t("calibration-quick_measure-step_knee")}
          </Text>
          <If when={kneeSamples().length > 0}>
            <Badge
              status="ok"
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
            variant={floor() && kneeSamples().length === 0 ? "primary" : "secondary"}
            accessibilityLabel={captureA11y("knee")}
            disabled={!floor() || controlsDisabled() || (!!counting() && counting()!.kind !== "knee")}
            label={buttonLabel("knee", kneeSamples().length > 0)}
            onPress={() => startCapture("knee")}
          />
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
      <View class="gap-1.5 rounded-lg bg-secondary/50 p-2.5">
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <Text class="text-(length:--type-sm) font-medium text-foreground">
            {props.t("calibration-quick_measure-step_hip")}
          </Text>
          <If when={hipSamples().length > 0}>
            <Badge
              status="ok"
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
            variant={floor() && kneeSamples().length > 0 && hipSamples().length === 0 ? "primary" : "secondary"}
            accessibilityLabel={captureA11y("hip")}
            disabled={!floor() || kneeSamples().length === 0 || controlsDisabled() || (!!counting() && counting()!.kind !== "hip")}
            label={buttonLabel("hip", hipSamples().length > 0)}
            onPress={() => startCapture("hip")}
          />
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
            <Text class="text-(length:--type-xs) font-semibold text-foreground">
              {props.t("calibration-quick_measure-preview_title")}
            </Text>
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
