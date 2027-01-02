import { cleanup, computed, effect, signal, Text, untracked, View } from "nsh";
import { createResetCountdown, type ResetCountdownAudio } from "../../lib/resetCountdown";
import { Badge, Button, Card, StatusDot, Switch, type Status } from "../../ui";
import type { ProfileEpoch, Translate } from "../../store";
import { StepMotionGuide } from "./StepMotionGuide";

export type ArmMeasureIssueCode =
  | "tracking_unavailable"
  | "no_head"
  | "no_controller"
  | "head_tilted"
  | "crossed"
  | "not_outward"
  | "asymmetric"
  | "out_of_range"
  | "hands_off_level";

export interface ArmMeasureInspection {
  readonly available: boolean;
  readonly ready: boolean;
  readonly issue: ArmMeasureIssueCode | null;
  readonly mode: "none" | "left" | "right" | "both";
  readonly leftReachMetres?: number | null;
  readonly rightReachMetres?: number | null;
  readonly asymmetryMetres?: number | null;
  readonly asymmetryWarning?: boolean;
  readonly levelOffsetMetres?: number | null;
  readonly levelWarning?: boolean;
  readonly estimatedTotalMetres?: number | null;
  readonly estimatedUpperMetres?: number | null;
  readonly estimatedLowerMetres?: number | null;
  readonly currentUpperMetres: number;
  readonly currentLowerMetres: number;
}

export type ArmMeasureEvaluation =
  | {
      readonly ok: true;
      readonly totalArmMetres: number;
      readonly upperArmMetres: number;
      readonly lowerArmMetres: number;
      readonly currentUpperMetres: number;
      readonly currentLowerMetres: number;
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
  onEvaluate?: (samples: readonly number[]) => Promise<ArmMeasureEvaluation>;
  onApply: (event: {
    upperArmMetres: number;
    lowerArmMetres: number;
    epoch: ProfileEpoch | null;
  }) => void | Promise<void>;
  /** Fallback one-shot apply when live inspection is unavailable in minimal test harnesses. */
  onLegacyApply?: (epoch: ProfileEpoch | null) => void | Promise<void>;
  onClose: () => void;
}

const fmtCm = (metres: number) => `${(metres * 100).toFixed(1)} cm`;
const SAMPLE_WINDOW_MS = 500;
const SAMPLE_INTERVAL_MS = 90;

/** Expandable guided panel for T-pose arm-length measurement with 3D demonstration, live checks, and VR guidance. */
export function ArmLengthMeasurePanel(props: ArmLengthMeasurePanelProps) {
  const sessionToken = allocAssistantToken();
  const vrEnabled = signal(Boolean(props.vrGuidanceAvailable && (props.vrGuidanceDefault ?? true)));
  const live = signal<ArmMeasureInspection | null>(null);
  const evaluation = signal<ArmMeasureEvaluation | null>(null);
  const errorText = signal<string | null>(null);
  const sampling = signal(false);
  const busy = signal(false);
  const vrCountdown = signal<number | null>(null);
  const vrSampling = signal(false);
  let disposed = false;
  let lastVrRevision = -1;

  const isEpochCurrent = () => !disposed && props.currentEpoch() === props.epoch;
  const canMeasureNow = () => isEpochCurrent() && props.available && !props.locked;
  const countdown = createResetCountdown<"Arms">(canMeasureNow);

  function syncActive(nextBusy: boolean, nextCounting: boolean, nextSampling: boolean) {
    props.onActiveChange?.(nextBusy || nextCounting || nextSampling);
  }

  function trackVrRevision(raw: unknown) {
    if (raw && typeof raw === "object" && "revision" in raw) {
      const rev = (raw as { revision?: unknown }).revision;
      if (typeof rev === "number") lastVrRevision = rev;
    }
  }

  // Open synchronized SteamVR panel + 3D room markers on mount, and always close on unmount.
  if (props.onMeasurementAssistant && props.vrGuidanceAvailable) {
    void Promise.resolve(
      props.onMeasurementAssistant("open", {
        token: sessionToken,
        kind: "arms",
        vrEnabled: vrEnabled(),
        delayMs: props.delayMs(),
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

  // Poll live T-pose posture status (and mirror VR-driven sampling / preview / apply).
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
              if (raw.arms.live) live.set(raw.arms.live);
              vrCountdown.set(raw.arms.countdownSeconds ?? null);
              vrSampling.set(Boolean(raw.arms.sampling));
              if (rev !== lastVrRevision) {
                lastVrRevision = rev;
                if (raw.arms.applied) {
                  props.onVrApplied?.(props.epoch);
                  props.onClose();
                  return;
                }
                if (raw.arms.evaluation) {
                  evaluation.set(raw.arms.evaluation);
                  errorText.set(
                    raw.arms.evaluation.ok ? null : formatEvalError(raw.arms.evaluation),
                  );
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
          if (inspect && !untracked(sampling)) {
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
        }),
      )
        .then(trackVrRevision)
        .catch(() => {});
    }
  }

  async function collectStableSamples() {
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

    sampling.set(true);
    evaluation.set(null);
    errorText.set(null);
    syncActive(false, false, true);

    const collected: number[] = [];
    let lastIssue: ArmMeasureIssueCode | null = null;
    const deadline = performance.now() + SAMPLE_WINDOW_MS;
    try {
      while (!disposed && isEpochCurrent()) {
        const res = await props.onInspect();
        if (disposed || !isEpochCurrent()) return;
        live.set(res);
        if (res.ready && typeof res.estimatedTotalMetres === "number") {
          collected.push(res.estimatedTotalMetres);
        } else if (res.issue) {
          lastIssue = res.issue;
        }
        if (performance.now() >= deadline && (collected.length >= 4 || collected.length > 0)) {
          break;
        }
        if (performance.now() >= deadline + 200) break;
        await new Promise((resolve) => setTimeout(resolve, SAMPLE_INTERVAL_MS));
      }
      if (disposed || !isEpochCurrent()) return;
      if (collected.length === 0) {
        errorText.set(formatIssue(lastIssue ?? "not_outward"));
        return;
      }
      const evaluated = await props.onEvaluate(collected);
      if (disposed || !isEpochCurrent()) return;
      evaluation.set(evaluated);
      errorText.set(evaluated.ok ? null : formatEvalError(evaluated));
    } catch {
      if (isEpochCurrent()) {
        errorText.set(props.t("calibration-arm_measure-issue_tracking_unavailable"));
      }
    } finally {
      if (!disposed) {
        sampling.set(false);
        syncActive(busy(), !!countdown.counting(), false);
      }
    }
  }

  function startMeasurement() {
    if (countdown.counting()) {
      countdown.cancel();
      syncActive(busy(), false, sampling());
      return;
    }
    if (props.locked || busy() || sampling() || !props.available) return;
    errorText.set(null);
    evaluation.set(null);
    if (props.onMeasurementAssistant && props.vrGuidanceAvailable && vrEnabled()) {
      void Promise.resolve(
        props.onMeasurementAssistant("sync", { clearPreview: true, delayMs: props.delayMs() }),
      )
        .then(trackVrRevision)
        .catch(() => {});
    }
    syncActive(busy(), true, false);
    countdown.start(
      "Arms",
      props.delayMs(),
      () => {
        void collectStableSamples();
      },
      { audio: props.audio, soundType: "mounting" },
    );
    if (!countdown.counting()) {
      syncActive(busy(), false, sampling());
    }
  }

  async function applyMeasured() {
    const res = evaluation();
    if (!res || !res.ok || busy() || sampling() || countdown.counting() || props.locked || !isEpochCurrent()) {
      return;
    }
    busy.set(true);
    syncActive(true, false, false);
    errorText.set(null);
    try {
      await props.onApply({
        upperArmMetres: res.upperArmMetres,
        lowerArmMetres: res.lowerArmMetres,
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

  const liveStatus = computed<{ tone: Status; text: string; detail: string }>(() => {
    const cur = live();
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
    if (typeof cur.estimatedTotalMetres === "number") {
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
        text: formatIssue(cur.issue ?? "not_outward"),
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
      text: props.t("calibration-arm_measure-status_ready"),
      detail,
    };
  });

  const activeCountdown = () => countdown.counting()?.secondsLeft ?? vrCountdown();
  const isSamplingNow = () => sampling() || vrSampling();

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

      {/* 3D T-Pose Demonstration + Structured Posture Checklist */}
      <View testID="arm-measure-guide" class="gap-3 sm:flex-row sm:items-start">
        <View class="w-full sm:w-52 sm:shrink-0">
          <StepMotionGuide
            t={props.t}
            motion="MeasureArms"
            label={props.t("calibration-arm_measure-guide_a11y")}
          />
        </View>
        <View class="min-w-0 flex-1 gap-2">
          <Text class="text-(length:--type-xs) font-semibold text-foreground">
            {props.t("calibration-arm_measure-checklist_title")}
          </Text>
          <View class="gap-1.5">
            <Text class="text-(length:--type-xs) leading-relaxed text-foreground">
              {props.t("calibration-arm_measure-tip_stance")}
            </Text>
            <Text class="text-(length:--type-xs) leading-relaxed text-foreground">
              {props.t("calibration-arm_measure-tip_extend")}
            </Text>
            <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
              {props.t("calibration-arm_measure-tip_grip")}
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

      {/* Primary Action Row */}
      <View class="flex-row flex-wrap items-center gap-2">
        <Button
          testID="arm-measure-start"
          size="sm"
          variant={readyPreview() ? "secondary" : "primary"}
          class={`rounded-lg pointer-coarse:min-h-12 ${activeCountdown() !== null ? "border border-ring" : ""}`.trim()}
          disabled={props.locked || busy() || isSamplingNow() || (!countdown.counting() && !props.available)}
          busy={isSamplingNow()}
          label={
            isSamplingNow()
              ? props.t("calibration-arm_measure-sampling")
              : activeCountdown() !== null
                ? props.t("calibration-arm_measure-countdown_cancel", { seconds: String(activeCountdown()) })
                : props.t(readyPreview() ? "calibration-arm_measure-remeasure" : "calibration-arm_measure-start")
          }
          onPress={startMeasurement}
        />
        <Text class="min-w-0 flex-1 text-(length:--type-xs) text-muted-foreground">
          {props.t("calibration-quick_measure-arms_only_note")}
        </Text>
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
              <If when={preview().spreadWarning}>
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
            <Button
              testID="arm-measure-apply"
              variant="primary"
              busy={busy()}
              disabled={busy() || isSamplingNow() || !!countdown.counting() || props.locked}
              label={props.t("calibration-arm_measure-apply")}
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
