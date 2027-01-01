import { computed, LayoutAnimation, reduceMotion, Scroll, signal, Text, View, windowSize, type JSX } from "nsh";
import type { GuideMotion } from "../../components/Viewport3D";
import { createResetCountdown, type ResetCountdownAudio } from "../../lib/resetCountdown";
import {
  Badge,
  Button,
  Card,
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
  Switch,
  Tabs,
  Tooltip,
  type Status,
} from "../../ui";
import type { ProfileEpoch } from "../../store";
import { StepMotionGuide } from "./StepMotionGuide";
import { BodyCheckActiveBar, BodyCheckDialog, BodyCheckPanel, type BodyCheckController } from "./BodyCheck";
import { CalibrationError, CalibrationLayout, createCalibrationAction, goBack, goNext, type CalibrationPageProps } from "./CalibrationLayout";
import { ProportionsWorkspaceBar } from "./ProportionsWorkspaceBar";
import type {
  AutoBoneBoneEstimate,
  AutoBoneBoneSupport,
  AutoBoneRecordingProgress,
  AutoBoneState,
} from "./liveProportions";

export interface BodyProportionsAutoPageProps extends CalibrationPageProps {
  showGameOffsets?: boolean;
  gameOffsetsActive?: boolean;
  developerMode?: boolean;
  autobone?: AutoBoneState | null;
  heightMetres?: number | null;
  /** Resolved ankle-to-floor offset (FOOT_DISTANCE) added to leg estimates for floor-relative Hip/Knee heights. */
  footDistanceMetres?: number | null;
  skeletonSlot?: JSX.Element | (() => JSX.Element);
  skeletonMesh?: boolean;
  onResetCamera?: () => void;
  onToggleSkeletonMesh?: () => void;
  onStartAutoBone?: (event: { preserveUserHeight: boolean; epoch: ProfileEpoch | null }) => void | Promise<void>;
  onFinishAutoBone?: (jobId: number) => void | Promise<void>;
  onCancelAutoBone?: (jobId: number) => void | Promise<void>;
  onApplyAutoBone?: (event: { jobId: number; epoch: ProfileEpoch | null }) => void | Promise<void>;
  /** Full reset countdown delay in milliseconds (defaults to 3000 ms). */
  fullResetDelayMs?: number | (() => number | undefined);
  /** Desktop audio cue player for reset countdowns. */
  audio?: ResetCountdownAudio;
  /** Shared VR BodyCheck controller persisted across workspace tabs. */
  bodyCheckController?: BodyCheckController;
  previewWidth?: number;
  onPreviewWidthChange?: (width: number) => void;
}

const SUPPORT_STATUS: Readonly<Record<AutoBoneBoneSupport, Status>> = {
  dataDriven: "ok",
  bandCoupled: "info",
  priorGuided: "warning",
  clamped: "warning",
};

const fmtCm = (metres: number) => (metres * 100).toFixed(1);

const fmtSignedCm = (metres: number) => {
  const cm = metres * 100;
  const rounded = Math.abs(cm) < 0.05 ? 0 : cm;
  return `${rounded > 0 ? "+" : ""}${rounded.toFixed(1)}`;
};

function ReadinessBadge(props: { ready: boolean; label: string }) {
  return (
    <Badge
      status={props.ready ? "ok" : "disconnected"}
      label={props.label}
    />
  );
}

function EstimateRow(props: {
  estimate: AutoBoneBoneEstimate;
  t: (key: string, args?: Readonly<Record<string, string | number>>) => string;
}) {
  return (
    <View class="flex-row flex-wrap items-center justify-between gap-2 rounded-lg border border-border/60 bg-background/50 px-3 py-2">
      <View class="min-w-0 flex-1 gap-0.5">
        <Text class="text-(length:--type-sm) font-medium text-foreground">
          {() => props.t(`skeleton_bone-${props.estimate.bone}`)}
        </Text>
        <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
          {() => props.t("calibration-autobone-estimate-delta", {
            prevCm: fmtCm(props.estimate.previousMetres),
            nextCm: fmtCm(props.estimate.estimatedMetres),
            deltaCm: fmtSignedCm(props.estimate.deltaMetres),
          })}
        </Text>
      </View>
      <Badge
        status={SUPPORT_STATUS[props.estimate.support]}
        label={props.t(`calibration-autobone-support-${props.estimate.support}`)}
      />
    </View>
  );
}

const cueMotion = {
  startNeutral: "Stand",
  knees: "Bend",
  left: "ReachLeft",
  right: "ReachRight",
  lower: "Bend",
  repeat: "Bend",
  return: "Stand",
  endNeutral: "Stand",
} as const satisfies Record<AutoBoneRecordingProgress["cue"], GuideMotion>;

export function BodyProportionsAutoPage(props: BodyProportionsAutoPageProps) {
  const preserveUserHeight = signal(true);
  const appliedFeedback = signal(false);
  const detailsOpen = signal(false);
  const fullResetPending = signal(false);
  const previewCollapsedCompact = signal(false);
  const action = createCalibrationAction();
  const t = (key: string, args?: Readonly<Record<string, string | number>>) => props.store.t(key, args);
  const isStandalone = () => props.alonePage ?? !props.onNext;
  const showGameOffsets = () => props.showGameOffsets ?? isStandalone();
  const heightReadout = computed(() => (props.heightMetres == null ? "--" : `${fmtCm(props.heightMetres)} ${t("unit-cm")}`));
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
  bodyCheck?.registerDockedHost(() => dockedLayout() && Boolean(props.skeletonSlot));
  const showDockedBodyCheck = computed(() =>
    Boolean(bodyCheck?.available() && dockedLayout() && Boolean(props.skeletonSlot)
      && bodyCheck.state() !== "off" && bodyCheck.panelOpen()),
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

  const ab = () => props.autobone ?? null;
  const phase = () => ab()?.phase ?? "idle";
  const unavailable = () => !props.onStartAutoBone || ab()?.availability === "unavailable";
  const fullResetCountdown = createResetCountdown<"Full">();
  const locked = () => phase() === "recording" || phase() === "processing" || action.busy() || !!fullResetCountdown.counting() || fullResetPending();
  props.bindNextEnabled?.(() => !locked());
  const canStart = () => !unavailable() && (ab()?.readiness.isReady ?? false)
    && !action.busy() && !fullResetCountdown.counting() && !fullResetPending();

  const recording = () => ab()?.recording ?? null;
  const processing = () => ab()?.processing ?? null;
  const readyResult = () => ab()?.result ?? null;
  const activeRecording = () => (phase() === "recording" ? recording() : null);
  const cue = computed(() => activeRecording()?.cue ?? "startNeutral");
  const direction = computed(() => {
    const current = cue();
    return t(current === "startNeutral" || current === "endNeutral"
      ? `calibration-autobone-recording-phase-${current}`
      : `calibration-autobone-recording-${current}`);
  });
  const cueSeconds = computed(() => activeRecording()?.cueSeconds ?? 0);
  const activeResult = () => (phase() === "ready" ? readyResult() : null);
  const readyEstimates = () => readyResult()?.estimates ?? [];
  const activeJobId = () => ab()?.jobId ?? null;

  const processingPercent = computed(() => {
    const proc = processing();
    if (!proc || proc.totalSteps <= 0) return 0;
    return Math.min(100, Math.max(0, (100 * proc.step) / proc.totalSteps));
  });

  function startRecording() {
    const start = props.onStartAutoBone;
    if (!start || !canStart()) return;
    appliedFeedback.set(false);
    const epoch = props.store.profileEpoch();
    void action.run(
      () => start({ preserveUserHeight: preserveUserHeight(), epoch }),
      t("calibration-autobone-action_error"),
    );
  }

  function finishEarly() {
    const finish = props.onFinishAutoBone;
    const jobId = activeJobId();
    if (!finish || jobId === null || !activeRecording()?.canFinishEarly) return;
    void action.run(() => finish(jobId), t("calibration-autobone-action_error"));
  }

  function cancelOrDismiss() {
    const cancel = props.onCancelAutoBone;
    const jobId = activeJobId();
    if (!cancel || jobId === null) return;
    appliedFeedback.set(false);
    void action.run(() => cancel(jobId), t("calibration-autobone-action_error"));
  }

  async function applyResults() {
    const apply = props.onApplyAutoBone;
    const jobId = activeJobId();
    if (!apply || jobId === null) return;
    const epoch = ab()?.epoch ?? null;
    const ok = await action.run(
      () => apply({ jobId, epoch }),
      t("calibration-autobone-action_error"),
    );
    if (ok) appliedFeedback.set(true);
  }

  async function executeFullReset() {
    if (fullResetPending() || action.busy() || phase() !== "idle" || ab()?.readiness.busyOtherCalibration) return;
    fullResetPending.set(true);
    try {
      await props.store.requestReset({ kind: "Full" });
    } catch (cause) {
      action.error.set(cause instanceof Error ? cause.message : t("calibration-autobone-action_error"));
    } finally {
      fullResetPending.set(false);
    }
  }

  function runFullReset() {
    if (fullResetPending()) return;
    action.error.set(null);
    const delayMs = typeof props.fullResetDelayMs === "function"
      ? (props.fullResetDelayMs() ?? 3_000)
      : (props.fullResetDelayMs ?? 3_000);
    fullResetCountdown.start(
      "Full",
      delayMs,
      () => { void executeFullReset(); },
      { audio: props.audio, soundType: "full" },
    );
  }

  const content = (
    <View testID="body-proportions-auto" class="gap-4">
      <If when={unavailable()}>
        <Card>
          <Badge class="self-start" label={t("common-unavailable")} status="info" />
          <Text class="text-foreground">{t("calibration-autobone-unavailable_desc")}</Text>
          <Text class="text-muted-foreground">{t("calibration-autobone-alternative")}</Text>
          <View class="flex-row flex-wrap gap-2">
            <Button
              variant="primary"
              label={t("calibration-autobone-scaled")}
              onPress={() => props.router.navigate("/onboarding/body-proportions/scaled")}
            />
            <Button
              label={t("onboarding-user_height-manual-proportions")}
              onPress={() => props.router.navigate("/onboarding/body-proportions/manual")}
            />
          </View>
        </Card>
      </If>

      <If when={phase() === "idle" && appliedFeedback()}>
        <Card class="border-success/50 bg-success/10">
          <View class="flex-row items-center gap-2">
            <Icon name="check" size={16} tone="success" />
            <Text class="text-(length:--type-sm) font-medium text-foreground">
              {t("calibration-autobone-applied")}
            </Text>
          </View>
        </Card>
      </If>

      <If when={phase() === "failed"}>
        <Card>
          <Text role="header" class="text-(length:--type-base) font-semibold text-card-foreground">
            {t("calibration-autobone-failure-title")}
          </Text>
          <Text accessibilityLiveRegion="polite" class="text-(length:--type-sm) text-destructive">
            {t(`calibration-autobone-failure-${ab()?.failure ?? "WorkerFailed"}`)}
          </Text>
          <If when={ab()?.failure === "InsufficientMovement"}>
            <Text class="text-(length:--type-sm) text-foreground">{t("calibration-autobone-guide-step_1")}</Text>
            <Text class="text-(length:--type-sm) text-foreground">{t("calibration-autobone-guide-step_2")}</Text>
            <Text class="text-(length:--type-sm) text-foreground">{t("calibration-autobone-guide-step_3")}</Text>
          </If>
          <View class="flex-row flex-wrap gap-2 pt-1">
            <Button
              testID="autobone-retry"
              variant="primary"
              disabled={!canStart()}
              busy={action.busy()}
              label={t("calibration-autobone-retry")}
              onPress={startRecording}
            />
            <If when={props.onCancelAutoBone && activeJobId() !== null}>
              <Button
                testID="autobone-dismiss"
                variant="secondary"
                disabled={action.busy()}
                label={t("calibration-autobone-dismiss")}
                onPress={cancelOrDismiss}
              />
            </If>
          </View>
          <CalibrationError message={action.error()} />
        </Card>
      </If>

      <If when={!unavailable() && (phase() === "idle" || phase() === "failed" || (phase() === "ready" && !ab()?.readiness.isReady))}>
        <Card>
          <Text class="text-(length:--type-base) font-semibold text-card-foreground">
            {t("calibration-autobone-readiness-title")}
          </Text>
          <View class="flex-row flex-wrap gap-2">
            <ReadinessBadge
              ready={ab()?.readiness.hasHeadPosition ?? false}
              label={t("calibration-autobone-readiness-head_pos")}
            />
            <ReadinessBadge
              ready={ab()?.readiness.hasHeadRotation ?? false}
              label={t("calibration-autobone-readiness-head_rot")}
            />
            <ReadinessBadge
              ready={ab()?.readiness.hasTorso ?? false}
              label={t("calibration-autobone-readiness-torso")}
            />
            <ReadinessBadge
              ready={ab()?.readiness.hasLegs ?? false}
              label={t("calibration-autobone-readiness-legs")}
            />
          </View>
          <If when={ab()?.readiness.paused}>
            <Text class="text-(length:--type-xs) text-warning-text">
              {t("calibration-autobone-readiness-paused")}
            </Text>
          </If>
          <If when={ab()?.readiness.busyOtherCalibration}>
            <Text class="text-(length:--type-xs) text-warning-text">
              {t("calibration-autobone-readiness-busy")}
            </Text>
          </If>
          <If when={!ab()?.readiness.paused && !ab()?.readiness.busyOtherCalibration}>
            <Text class="text-(length:--type-sm) text-muted-foreground">
              {() => t(ab()?.readiness.isReady
                ? "calibration-autobone-readiness-ready"
                : "calibration-autobone-readiness-not_ready")}
            </Text>
          </If>
          <View class="flex-row flex-wrap items-center gap-2">
            <If when={!ab()?.readiness.hasTorso || !ab()?.readiness.hasLegs}>
              <Button
                testID="autobone-assign"
                size="sm"
                variant="secondary"
                label={t("onboarding-assign_trackers-title")}
                onPress={() => props.router.navigate("/onboarding/trackers-assign")}
              />
            </If>
            <Button
              size="sm"
              variant="secondary"
              label={t("mounting_method-step")}
              onPress={() => props.router.navigate("/onboarding/mounting/step")}
            />
            <Button
              size="sm"
              variant="secondary"
              label={t("calibration-autobone-scaled")}
              onPress={() => props.router.navigate("/onboarding/body-proportions/scaled")}
            />
          </View>
        </Card>
      </If>

      <If when={!unavailable() && phase() === "idle"}>
        <Card>
          <Switch
            testID="autobone-preserve-height"
            checked={preserveUserHeight()}
            label={props.heightMetres == null
              ? t("calibration-autobone-keep_skeleton")
              : `${t("calibration-autobone-keep_skeleton")} (${fmtCm(props.heightMetres)} ${t("unit-cm")})`}
            onChange={({ checked }) => preserveUserHeight.set(checked)}
          />
          <Text class="text-(length:--type-xs) text-muted-foreground">
            {t("calibration-autobone-keep_desc")}
          </Text>
        </Card>

        <Card>
          <Text class="text-(length:--type-base) font-semibold text-card-foreground">
            {t("calibration-autobone-guide-title")}
          </Text>
          <Text class="text-(length:--type-sm) text-foreground">{t("calibration-autobone-guide-step_1")}</Text>
          <Text class="text-(length:--type-sm) text-foreground">{t("calibration-autobone-guide-step_2")}</Text>
          <Text class="text-(length:--type-sm) text-foreground">{t("calibration-autobone-guide-step_3")}</Text>
          <View class="flex-row flex-wrap items-center gap-2 pt-1">
            <Button
              testID="autobone-start"
              variant="primary"
              disabled={!canStart()}
              busy={action.busy()}
              label={t("calibration-autobone-start")}
              onPress={startRecording}
            />
            <If when={!props.skeletonSlot}>
              <Button
                testID="autobone-full-reset"
                size="sm"
                variant="secondary"
                icon={fullResetCountdown.counting() ? undefined : "reset"}
                class={fullResetCountdown.counting() ? "border-2 border-ring" : undefined}
                accessibilityLabel={t("reset-full")}
                label={fullResetCountdown.counting() ? `${fullResetCountdown.counting()!.secondsLeft}s` : t("reset-full")}
                busy={fullResetPending()}
                disabled={fullResetPending() || action.busy() || (!fullResetCountdown.counting() && !!ab()?.readiness.busyOtherCalibration)}
                onPress={runFullReset}
              />
            </If>
          </View>
        </Card>
      </If>

      <If when={activeRecording()}>
        {(rec) => (
          <Card>
            <View class="flex-row flex-wrap items-center justify-between gap-2">
              <Text role="header" class="text-(length:--type-base) font-semibold text-card-foreground">
                {t("calibration-autobone-recording-title")}
              </Text>
              <Text class="text-(length:--type-base) font-medium tabular-nums text-foreground">
                {t("calibration-autobone-cue-timer", { seconds: cueSeconds() })}
              </Text>
            </View>
            <Text accessibilityLiveRegion="polite" class="text-(length:--type-lg) font-semibold text-foreground">
              {direction()}
            </Text>
            <StepMotionGuide t={t} motion={cueMotion[cue()]} label={direction()} />
            <Progress
              value={Math.min(100, Math.max(0, rec().progressRatio * 100))}
              accessibilityLabel={t("calibration-autobone-recording-title")}
            />
            <View class="flex-row flex-wrap items-center justify-between gap-2">
              <Text class="text-(length:--type-sm) font-medium tabular-nums text-foreground">
                {t("calibration-autobone-recording-timer", {
                  elapsed: rec().elapsedSecs.toFixed(1),
                  total: rec().totalSecs.toFixed(0),
                })}
              </Text>
              <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                {t("calibration-autobone-recording-frames", { frames: rec().usableFrames })}
              </Text>
            </View>
            <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
              {() => {
                const base = t("calibration-autobone-recording-coverage", {
                  hmdCm: fmtCm(rec().hmdExcursionMetres),
                  kneeDeg: rec().kneeExcursionDeg.toFixed(0),
                });
                const torso = rec().torsoPitchExcursionDeg;
                return torso != null
                  ? `${base} · ${t("calibration-autobone-recording-torso", { torsoDeg: torso.toFixed(0) })}`
                  : base;
              }}
            </Text>
            <View class="flex-row flex-wrap gap-2 pt-1">
              <Button
                testID="autobone-finish"
                variant="primary"
                disabled={!rec().canFinishEarly || action.busy()}
                busy={action.busy()}
                label={t("calibration-autobone-recording-finish_early")}
                onPress={finishEarly}
              />
              <Button
                testID="autobone-cancel"
                variant="secondary"
                disabled={action.busy()}
                label={t("step_mounting-cancel")}
                onPress={cancelOrDismiss}
              />
            </View>
          </Card>
        )}
      </If>

      <If when={phase() === "processing"}>
        <Card>
          <Text class="text-(length:--type-base) font-semibold text-card-foreground">
            {t("calibration-autobone-processing-title")}
          </Text>
          <Progress
            value={processingPercent()}
            accessibilityLabel={t("calibration-autobone-processing-title")}
          />
          <Text class="text-(length:--type-sm) tabular-nums text-muted-foreground">
            {() => {
              const proc = processing();
              return proc
                ? t("calibration-autobone-processing-step", {
                    step: proc.step,
                    total: proc.totalSteps,
                    rmsCm: fmtCm(proc.slideRmsMetres),
                  })
                : t("calibration-autobone-processing-title");
            }}
          </Text>
          <Button
            testID="autobone-cancel"
            size="sm"
            variant="secondary"
            class="self-start"
            disabled={action.busy()}
            label={t("step_mounting-cancel")}
            onPress={cancelOrDismiss}
          />
        </Card>
      </If>

      <If when={activeResult()}>
        {(res) => (
          <Card>
            <Text class="text-(length:--type-base) font-semibold text-card-foreground">
              {t("calibration-autobone-review-title")}
            </Text>
            <If
              when={res().contactUncertain}
              else={
                <Text class="text-(length:--type-xs) text-muted-foreground">
                  {t("calibration-autobone-review-subtitle")}
                </Text>
              }
            >
              <Text
                testID="autobone-review-contact"
                accessibilityLiveRegion="polite"
                class="text-(length:--type-sm) font-medium text-warning-text"
              >
                {t("calibration-autobone-review-contact")}
              </Text>
            </If>
            <View class="gap-2 rounded-lg border border-border bg-background/50 p-3">
              <View class="flex-row flex-wrap items-center justify-between gap-2">
                <Text class="text-(length:--type-xs) text-muted-foreground">
                  {t("calibration-autobone-metric-fk_slide-label")}
                </Text>
                <Text class="text-(length:--type-sm) font-semibold tabular-nums text-foreground">
                  {t("calibration-autobone-metric-fk_slide-value", {
                    beforeCm: fmtCm(res().fkSlideRmsBeforeMetres),
                    afterCm: fmtCm(res().fkSlideRmsAfterMetres),
                  })}
                </Text>
              </View>
              <View class="flex-row flex-wrap items-center justify-between gap-2">
                <Text class="text-(length:--type-xs) text-muted-foreground">
                  {t("calibration-autobone-metric-ankle_shift-label")}
                </Text>
                <Text class="text-(length:--type-sm) font-semibold tabular-nums text-foreground">
                  {t("calibration-autobone-metric-ankle_shift-value", {
                    beforeCm: fmtCm(res().ankleSlideRmsBeforeMetres),
                    afterCm: fmtCm(res().ankleSlideRmsAfterMetres),
                    p90Cm: fmtCm(res().ankleSlideP90AfterMetres),
                  })}
                </Text>
              </View>
              <View class="flex-row flex-wrap items-center justify-between gap-2">
                <Text class="text-(length:--type-xs) text-muted-foreground">
                  {t("calibration-autobone-metric-samples-label")}
                </Text>
                <Text class="text-(length:--type-xs) tabular-nums text-foreground">
                  {t("calibration-autobone-metric-samples-value", {
                    usable: res().usableFrames,
                    total: res().totalFrames,
                    bands: res().spineBandCount,
                  })}
                </Text>
              </View>
            </View>

            <If when={res().updatedEyeHeightMetres !== null}>
              <Text class="text-(length:--type-xs) font-medium text-foreground">
                {t("calibration-autobone-eye_updated", {
                  heightCm: fmtCm(res().updatedEyeHeightMetres ?? 0),
                })}
              </Text>
            </If>
            <If when={res().heightEstimationFallback}>
              <Text class="text-(length:--type-xs) text-warning-text">
                {t("calibration-autobone-eye_fallback")}
              </Text>
            </If>

            <If when={readyEstimates().some((est) => est.support === "priorGuided" || est.support === "clamped")}>
              <Text class="text-(length:--type-sm) text-warning-text">
                {t("calibration-autobone-review-weak")}
              </Text>
            </If>
            {(() => {
              const estimates = readyEstimates();
              const byBone = new Map(estimates.map((est) => [est.bone, est] as const));
              const upperLeg = byBone.get("UPPER_LEG");
              const lowerLeg = byBone.get("LOWER_LEG");
              const footDistance = props.footDistanceMetres ?? 0;
              const isReliable = (list: readonly (AutoBoneBoneEstimate | undefined)[]) =>
                list.every((item) => item && (item.support === "dataDriven" || item.support === "bandCoupled"));
              const summaryRows: Array<{
                id: string;
                label: string;
                prev: number;
                next: number;
                reliable: boolean;
              }> = [];
              if (upperLeg && lowerLeg) {
                summaryRows.push({
                  id: "hip",
                  label: t("calibration-autobone-summary-hip"),
                  prev: upperLeg.previousMetres + lowerLeg.previousMetres + footDistance,
                  next: upperLeg.estimatedMetres + lowerLeg.estimatedMetres + footDistance,
                  reliable: isReliable([upperLeg, lowerLeg]),
                });
              }
              if (lowerLeg) {
                summaryRows.push({
                  id: "knee",
                  label: t("calibration-autobone-summary-knee"),
                  prev: lowerLeg.previousMetres + footDistance,
                  next: lowerLeg.estimatedMetres + footDistance,
                  reliable: isReliable([lowerLeg]),
                });
              }
              return (
                <View class="gap-2">
                  <If when={summaryRows.length > 0}>
                    <View testID="autobone-summary-rows" class="gap-1.5">
                      <Each of={summaryRows} key={(row) => row.id}>
                        {(row) => (
                          <View class="flex-row flex-wrap items-center justify-between gap-2 rounded-lg border border-border bg-background/60 px-3 py-2">
                            <View class="min-w-0 flex-1 gap-0.5">
                              <Text class="text-(length:--type-sm) font-medium text-foreground">{row().label}</Text>
                              <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                                {t("calibration-autobone-estimate-delta", {
                                  prevCm: fmtCm(row().prev),
                                  nextCm: fmtCm(row().next),
                                  deltaCm: fmtSignedCm(row().next - row().prev),
                                })}
                              </Text>
                            </View>
                            <Badge
                              status={row().reliable ? "ok" : "warning"}
                              label={t(row().reliable ? "calibration-autobone-summary-reliable" : "calibration-autobone-summary-recheck")}
                            />
                          </View>
                        )}
                      </Each>
                    </View>
                  </If>
                  <Collapsible
                    open={detailsOpen()}
                    onOpenChange={({ open }) => detailsOpen.set(open)}
                    label={t("calibration-autobone-review-details", { count: estimates.length })}
                  >
                    <View testID="autobone-bone-details" class="gap-1.5">
                      <Each of={estimates} key={(est) => est.bone}>
                        {(est) => <EstimateRow estimate={est()} t={t} />}
                      </Each>
                    </View>
                  </Collapsible>
                </View>
              );
            })()}

            <View class="flex-row flex-wrap gap-2 pt-2">
              <Button
                testID="autobone-apply"
                variant="primary"
                busy={action.busy()}
                disabled={action.busy()}
                label={t("calibration-autobone-apply")}
                onPress={() => { void applyResults(); }}
              />
              <Button
                testID="autobone-redo"
                variant="secondary"
                disabled={!canStart()}
                label={t("calibration-autobone-redo")}
                onPress={startRecording}
              />
              <Button
                testID="autobone-discard"
                variant="ghost"
                disabled={action.busy()}
                label={t("calibration-autobone-discard")}
                onPress={cancelOrDismiss}
              />
            </View>
          </Card>
        )}
      </If>

      <CalibrationError message={phase() === "failed" ? null : action.error()} />

      <If when={!props.bindNextEnabled}>
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <View class="flex-row flex-wrap items-center gap-2">
            <If when={props.onBack}>
              <Button
                size="sm"
                variant="ghost"
                icon="arrow-left"
                label={t("onboarding-previous_step")}
                onPress={() => goBack(props, "/onboarding/body-proportions/scaled")}
              />
            </If>
            <Button
              size="sm"
              variant="secondary"
              label={t("onboarding-user_height-manual-proportions")}
              onPress={() => props.router.navigate("/onboarding/body-proportions/manual")}
            />
            <If when={phase() === "ready" && ab()?.readiness.isReady}>
              <Button
                size="sm"
                variant="ghost"
                label={t("calibration-autobone-scaled")}
                onPress={() => props.router.navigate("/onboarding/body-proportions/scaled")}
              />
            </If>
          </View>
          <If when={props.onNext}>
            <Button
              size="sm"
              variant="primary"
              label={t("onboarding-continue")}
              onPress={() => goNext(props, "/onboarding/quiz/usage")}
            />
          </If>
        </View>
      </If>
    </View>
  );

  return (
    <View class="min-h-0 flex-1 flex-col">
      <If when={isStandalone() || props.bindNextEnabled}>
        <ProportionsWorkspaceBar
          active="auto"
          wizard={!isStandalone()}
          includeGameOffsets={showGameOffsets()}
          gameOffsetsActive={props.gameOffsetsActive}
          developerMode={props.developerMode}
          router={props.router}
          t={t}
          disabled={locked()}
          bodyCheck={bodyCheck}
          onBeforeLayoutChange={animatePane}
        />
      </If>
      <If
        when={props.developerMode === false}
        else={(
          <>
            <If when={!bodyCheck?.globalHosted && showActiveBodyCheckBar() ? bodyCheck ?? null : null}>
        {(ctrl) => (
          <View class="shrink-0 border-b border-border px-3 py-2 sm:px-4">
            <BodyCheckActiveBar controller={ctrl()} showQuickLayers={dockedLayout()} onBeforeLayoutChange={animatePane} />
          </View>
        )}
      </If>
      <If
        when={props.skeletonSlot}
        else={
          <CalibrationLayout
            title={t("onboarding-automatic_proportions-title")}
            badge={<Badge testID="autobone-beta-badge" class="self-center" status="warning" label={t("calibration-autobone-beta_badge")} />}
            description={phase() === "idle" ? t("calibration-autobone-intro") : undefined}
          >
            <Button
              testID="autobone-back-scaled"
              size="sm"
              variant="ghost"
              icon="arrow-left"
              class="self-start px-1 pointer-coarse:min-h-12"
              disabled={locked()}
              label={t("calibration-proportions-back-scaled")}
              onPress={() => props.router.navigate("/onboarding/body-proportions/scaled", { alonePage: isStandalone() })}
            />
            <View testID="autobone-beta-notice" class="flex-row items-start gap-2 rounded-lg border border-warning/40 bg-warning/10 px-3 py-2">
              <Icon name="alert-triangle" size={16} tone="warning-text" class="mt-0.5 shrink-0" />
              <Text class="min-w-0 flex-1 text-(length:--type-xs) leading-relaxed text-foreground">
                {t("calibration-autobone-beta_notice")}
              </Text>
            </View>
            {content}
          </CalibrationLayout>
        }
      >
        <View
          class="min-h-0 flex-1 flex-col lg:flex-row"
          onLayout={({ bounds }) => previewPane.setContainerWidth(bounds.size.width)}
        >
          <View
            class="min-h-0 min-w-0 flex-1"
            onLayout={({ bounds }) => {
              previewOnLeft = bounds.origin.x > 0;
            }}
          >
            <Scroll class="min-h-0 flex-1" contentClass="w-full max-w-3xl self-center gap-5 p-4">
              <View class="gap-2">
                <Button
                  testID="autobone-back-scaled"
                  size="sm"
                  variant="ghost"
                  icon="arrow-left"
                  class="self-start px-1 pointer-coarse:min-h-12"
                  disabled={locked()}
                  label={t("calibration-proportions-back-scaled")}
                  onPress={() => props.router.navigate("/onboarding/body-proportions/scaled", { alonePage: isStandalone() })}
                />
                <View class="flex-row flex-wrap items-center gap-2">
                  <Text role="header" class="text-(length:--type-xl) font-semibold text-foreground">
                    {t("onboarding-automatic_proportions-title")}
                  </Text>
                  <Badge testID="autobone-beta-badge" class="self-center" status="warning" label={t("calibration-autobone-beta_badge")} />
                </View>
                <If when={phase() === "idle"}>
                  <Text class="text-muted-foreground">{t("calibration-autobone-intro")}</Text>
                </If>
                <View testID="autobone-beta-notice" class="flex-row items-start gap-2 rounded-lg border border-warning/40 bg-warning/10 px-3 py-2">
                  <Icon name="alert-triangle" size={16} tone="warning-text" class="mt-0.5 shrink-0" />
                  <Text class="min-w-0 flex-1 text-(length:--type-xs) leading-relaxed text-foreground">
                    {t("calibration-autobone-beta_notice")}
                  </Text>
                </View>
              </View>
              {content}
            </Scroll>
          </View>
          <If when={dockedLayout()}>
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
          <View
            testID="auto-preview-pane"
            style={dockedLayout() ? { width: previewPane.width() } : undefined}
            class={`relative shrink-0 flex-col border-border bg-background ${
              dockedLayout()
                ? "h-auto border-t-0"
                : previewCollapsedCompact()
                  ? "h-auto w-full border-t"
                  : "h-64 w-full border-t"
            }`}
          >
            <View class="shrink-0 flex-row items-center gap-2 p-3">
              <Button
                testID="autobone-full-reset"
                variant="secondary"
                icon={fullResetCountdown.counting() ? undefined : "reset"}
                class={`min-h-12 flex-1 rounded-lg ${fullResetCountdown.counting() ? "border-2 border-ring" : ""}`.trim()}
                accessibilityLabel={t("reset-full")}
                label={fullResetCountdown.counting() ? `${fullResetCountdown.counting()!.secondsLeft}s` : t("reset-full")}
                busy={fullResetPending()}
                disabled={fullResetPending() || action.busy() || (!fullResetCountdown.counting() && (phase() !== "idle" || !!ab()?.readiness.busyOtherCalibration))}
                onPress={runFullReset}
              />
              <View class="min-h-12 items-center justify-center rounded-lg bg-secondary/80 px-3 py-2">
                <Text class="text-(length:--type-xs) text-muted-foreground">{t("calibration-height-skeleton")}</Text>
                <Text style={{ numberOfLines: 1 }} class="text-(length:--type-base) font-bold tabular-nums text-foreground">
                  {heightReadout()}
                </Text>
              </View>
              <If when={!dockedLayout()}>
                <IconButton
                  testID="auto-toggle-preview-pane"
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
                        testID="auto-reset-camera"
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
        </View>
      </If>
      <If when={!bodyCheck?.globalHosted && bodyCheck?.available() && (!dockedLayout() || !props.skeletonSlot) ? bodyCheck : null}>
        {(ctrl) => <BodyCheckDialog controller={ctrl()} onBeforeLayoutChange={animatePane} />}
      </If>
          </>
        )}
      >
        <View class="min-h-0 flex-1 items-center justify-center p-4">
          <Card testID="autobone-dev-only-gate" class="w-full max-w-lg gap-3 p-4">
            <View class="flex-row items-center gap-2">
              <Icon name="alert-triangle" size={18} tone="warning-text" />
              <Text role="header" class="min-w-0 flex-1 text-(length:--type-base) font-semibold text-foreground">
                {t("onboarding-automatic_proportions-title")}
              </Text>
              <Badge class="self-center" status="warning" label={t("settings-general-interface-dev_mode")} />
            </View>
            <Text class="text-(length:--type-sm) leading-relaxed text-muted-foreground">
              {t("calibration-autobone-dev_only")}
            </Text>
            <View class="flex-row flex-wrap items-center gap-2 pt-1">
              <Button
                testID="autobone-dev-back-scaled"
                size="sm"
                variant="primary"
                icon="arrow-left"
                label={t("calibration-proportions-back-scaled")}
                onPress={() => props.router.navigate("/onboarding/body-proportions/scaled", { alonePage: isStandalone() })}
              />
              <Button
                testID="autobone-dev-open-settings"
                size="sm"
                variant="secondary"
                icon="settings"
                label={t("game-offsets-dev-migration-open-dev")}
                onPress={() => props.router.navigate("/settings/advanced", { highlight: t("settings-general-interface-dev_mode") })}
              />
            </View>
          </Card>
        </View>
      </If>
    </View>
  );
}
