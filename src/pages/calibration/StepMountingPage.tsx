import { computed, effect, Scroll, signal, Text, View, type JSX } from "nsh";
import { createResetCountdown, type ResetCountdownAudio } from "../../lib/resetCountdown";
import { formatHeadingDegrees } from "../../lib/trackerDisplay";
import type { Bone, Translate } from "../../store";
import { Button, Card, Dialog } from "../../ui";
import { CalibrationError, CalibrationLayout, createCalibrationAction, goBack, goNext, MountingPreparation, mountingBlocker, type CalibrationPageProps, type MountingAvailability } from "./CalibrationLayout";
import { StepMotionGuide } from './StepMotionGuide';

export type StepMotion = "Stand" | "Step" | "Bend" | "Heels" | "Arms" | "Lean";
export type StepIssue = "Pending" | "Missing" | "Gap" | "Moving" | "Weak" | "Inconsistent" | "Ready" | "Applied" | "AppliedEstimate" | "Unavailable";

export interface StepMountingState {
  readonly status: "None" | "WaitingForMovement" | "Recording" | "NeedMoreMovement" | "Processing" | "Done" | "Partial" | "Canceled"
    | "ErrorNoData" | "ErrorThresholdExceeded" | "ErrorTimeout" | "ErrorHeadTracking";
  /** Stable across updates in one run and distinct for the next admitted run. */
  readonly attemptId?: number;
  readonly algorithm?: "Enhanced" | "Quick" | "Classic";
  readonly motion?: StepMotion;
  readonly retry?: number;
  readonly prepareSeconds?: number;
  readonly needsFullReset?: boolean;
  readonly availability?: MountingAvailability;
  readonly bones?: readonly { readonly bone: Bone; readonly issue: StepIssue; readonly mountingYawDeg?: number }[];
}

export interface StepMountingPageProps extends CalibrationPageProps {
  quick?: boolean;
  mountingAvailability?: MountingAvailability;
  /** Latest native status, including runs initiated outside this page. */
  stepMounting?: StepMountingState | null;
  onCancelStepMounting?: () => void | Promise<void>;
  openLogsDirectory?: () => Promise<void>;
  fullResetDelayMs?: number | (() => number | undefined);
  audio?: ResetCountdownAudio;
  skeletonSlot?: JSX.Element | (() => JSX.Element);
}

const statusText = {
  Recording: "step_mounting-instructions-RECORDING",
  Processing: "step_mounting-instructions-PROCESSING",
  ErrorNoData: "step_mounting-status-ERROR_NO_DATA",
  ErrorThresholdExceeded: "step_mounting-error-directions",
  ErrorTimeout: "step_mounting-status-ERROR_TIMEOUT",
  ErrorHeadTracking: "step_mounting-status-ERROR_HEAD_TRACKING",
} as const;

function isRunning(status: StepMountingState["status"] | undefined) {
  return status === "WaitingForMovement" || status === "Recording" || status === "NeedMoreMovement" || status === "Processing";
}

function isTerminal(status: StepMountingState["status"] | undefined) {
  return status === "Done" || status === "Partial";
}

export function isStepApplied(issue: StepIssue) {
  return issue === "Applied" || issue === "AppliedEstimate";
}

function appliedCount(state: StepMountingState | null | undefined) {
  return state?.bones?.reduce((count, bone) => isStepApplied(bone.issue) ? count + 1 : count, 0) ?? 0;
}

function isArm(bone: Bone) {
  return bone.endsWith("UpperArm") || bone.endsWith("LowerArm") || bone === "LeftHand" || bone === "RightHand";
}

function isShin(bone: Bone) {
  return bone === "LeftLowerLeg" || bone === "RightLowerLeg";
}

/** Shared live instructions and per-body results for inline and quick-reset calibration. */
function StepMountingProgress(props: { state: StepMountingState | (() => StepMountingState); t: Translate; locale: string; openLogsDirectory?: () => Promise<void> }) {
  const logs = createCalibrationAction();
  const current = () => (typeof props.state === "function" ? props.state() : props.state);
  const motion = () => current().motion ?? "Stand";
  const quick = () => (current().algorithm ?? "Quick") === "Quick";
  const bones = () => current().bones ?? [];
  const arms = () => bones().some(({ bone }) => isArm(bone));
  const legs = () => bones().some(({ bone }) => isShin(bone) || bone.endsWith("UpperLeg") || bone.endsWith("Foot"));
  const terminal = () => isTerminal(current().status);
  const finished = () => !isRunning(current().status) && current().status !== "None";
  const applied = () => appliedCount(current());
  const ready = () => bones().filter((bone) => bone.issue === "Ready").length;
  const preparing = () => (current().prepareSeconds ?? 0) > 0;
  const repeating = () => current().retry === 1;
  const showGuide = () => isRunning(current().status) && current().status !== "Processing";
  const cue = () => {
    if (preparing()) return props.t(repeating() ? "step_mounting-prepare-repeat" : "step_mounting-prepare-next");
    return props.t(repeating() ? "step_mounting-repeat-now" : "step_mounting-start-now");
  };
  const motionDescription = () => props.t(current().status === "NeedMoreMovement" && motion() === "Step"
    ? "step_mounting-motion-Step-again"
    : `step_mounting-motion-${motion()}-description`);

  const showShinAdvice = () => current().status === "Partial" && bones().some(({ bone, issue }) =>
    isShin(bone) && (issue === "Weak" || issue === "Inconsistent" || issue === "Moving"));

  function issueText(bone: Bone, issue: StepIssue) {
    if (finished() && !isStepApplied(issue)) return props.t(`step_mounting-unapplied-${issue}`);
    if (motion() === "Bend" && issue === "Weak" && isShin(bone)) return props.t("step_mounting-shin-weak");
    return props.t(`step_mounting-issue-${issue}`);
  }

  function message() {
    const status = current().status;
    if (status === "None") return null;
    if (status === "Canceled") return props.t("calibration-mounting-step_canceled");
    if (quick() && status === "ErrorThresholdExceeded") return props.t("step_mounting-result-none");
    if (terminal()) {
      if (applied() === 0) return props.t("step_mounting-result-none");
      return props.t(status === "Partial" ? "step_mounting-result-partial" : "step_mounting-result-applied", { applied: applied(), total: bones().length });
    }
    if (status === "WaitingForMovement" || status === "NeedMoreMovement") return props.t(`step_mounting-motion-${motion()}-title`);
    return props.t(statusText[status as keyof typeof statusText]);
  }

  return (
    <View testID="step-mounting-progress" class="min-w-0 gap-3">
      <View class="min-w-0 gap-1">
        <If when={showGuide() && (preparing() || (motion() !== "Stand" && current().status !== "Recording"))}>
          <Text accessibilityLiveRegion="polite" class={repeating() ? "font-semibold text-warning-text" : "font-semibold text-foreground"}>{cue()}</Text>
        </If>
        <Text testID="step-mounting-instruction" accessibilityLiveRegion="polite" class={current().status.startsWith("Error") ? "font-semibold text-destructive" : "text-(length:--type-lg) font-semibold text-foreground"}>{message()}</Text>
      </View>
      <If when={showGuide() && preparing()}>
        <View class="min-h-40 justify-center rounded-lg bg-muted p-4">
          <Text accessibilityLiveRegion="polite" class="text-center text-(length:--type-xl) font-semibold tabular-nums text-foreground">
            {props.t("step_mounting-countdown", { seconds: current().prepareSeconds ?? 0 })}
          </Text>
        </View>
      </If>
      <If when={showGuide() && !preparing()}>
        <View class="min-w-0 gap-3 sm:flex-row sm:items-center">
          <View class="min-w-0 gap-2 sm:flex-1">
            <Text testID={motion() === "Bend" ? "step-mounting-bend-cue" : undefined} class="text-foreground">
              {quick() && motion() === "Stand" ? props.t("step_mounting-quick-intro") : motionDescription()}
            </Text>
            <If when={arms() && (motion() === "Stand" || motion() === "Step")}>
              <Text testID="step-mounting-arm-cue" class="text-foreground">{props.t("step_mounting-arm-stance")}</Text>
            </If>
            <If when={current().status === "WaitingForMovement" && motion() === "Stand"}>
              <Text class="text-muted-foreground">{props.t("step_mounting-space")}</Text>
            </If>
            <Text class="text-muted-foreground">{props.t("step_mounting-keep-facing")}</Text>
          </View>
          <View class="w-full sm:w-64 sm:shrink-0">
            <StepMotionGuide motion={motion()} retry={current().retry} label={motionDescription()} replayLabel={props.t("step_mounting-replay")} />
          </View>
        </View>
      </If>
      <If when={quick() && (current().status === "Partial" || current().status === "ErrorThresholdExceeded")}>
        <Text testID="step-quick-advice" class="text-foreground">{props.t("step_mounting-quick-partial")}</Text>
      </If>
      <If when={!quick() && showShinAdvice()}>
        <Text testID="step-mounting-shin-next-run" class="text-foreground">{props.t("step_mounting-shin-next-run")}</Text>
      </If>
      <If when={bones().length > 0}>
        <View class="gap-1">
          <Text accessibilityLiveRegion="polite" class="text-muted-foreground">{props.t(finished() ? "step_mounting-body-results" : "step_mounting-body-progress", { ready: ready(), total: bones().length })}</Text>
          <Each of={bones()} key={(bone) => bone.bone}>
            {(bone) => (
              <View testID={`step-body-${bone().bone}`} class="flex-row flex-wrap items-baseline gap-x-3 gap-y-1 border-t border-border pt-1">
                <Text class="min-w-28 flex-1 text-foreground">{props.t(`body_part-${bone().bone.replace(/([a-z])([A-Z])/g, "$1_$2").toUpperCase()}`)}</Text>
                <If when={terminal() && isStepApplied(bone().issue) && bone().mountingYawDeg != null}>
                  <Text class="text-(length:--type-sm) font-semibold tabular-nums text-foreground">
                    {props.t("tracker-mounting-angle-value", { angle: formatHeadingDegrees(bone().mountingYawDeg!, props.locale) })}
                  </Text>
                </If>
                <Text class={`min-w-0 shrink text-(length:--type-sm) ${bone().issue === "AppliedEstimate" ? "text-warning-text" : "text-muted-foreground"}`}>
                  {issueText(bone().bone, bone().issue)}
                </Text>
              </View>
            )}
          </Each>
          <If when={terminal() && bones().some((row) => isStepApplied(row.issue) && row.mountingYawDeg != null)}>
            <Text class="text-(length:--type-xs) text-muted-foreground">{props.t("tracker-mounting-angle-reference")}</Text>
          </If>
        </View>
      </If>
      <If when={!quick() && terminal() && applied() > 0}>
        <View testID="step-mounting-verification" class="gap-2">
          <Text class="font-semibold text-foreground">{props.t("step_mounting-verify-title")}</Text>
          <If when={legs() || !arms()}>
            <Text class="text-foreground">{props.t("step_mounting-verify-description")}</Text>
          </If>
          <If when={arms()}>
            <Text class="text-foreground">{props.t("step_mounting-verify-arms")}</Text>
          </If>
        </View>
      </If>
      <If when={finished() ? props.openLogsDirectory : null}>
        {(open) => (
          <View class="min-w-0 gap-2">
            <View class="min-w-0 items-start gap-2 sm:flex-row sm:items-center">
              <Text class="min-w-0 text-(length:--type-sm) text-muted-foreground sm:flex-1">{props.t("step_mounting-recording")}</Text>
              <Button class="shrink-0" size="sm" variant="secondary" label={props.t("settings-logs-open_folder")}
                busy={logs.busy()} onPress={() => { void logs.run(open(), props.t("step_mounting-open-error")); }} />
            </View>
            <CalibrationError message={logs.error()} />
          </View>
        )}
      </If>
    </View>
  );
}

/** Start upright, follow one motion at a time, and continue only after actual calibration writes. */
export function StepMountingPage(props: StepMountingPageProps) {
  const action = createCalibrationAction();
  const requestedAfter = signal<number | null>(null);
  const observedAttempt = signal<number | null>(null);
  const t: Translate = (key, args) => props.store.t(key, args);
  const availability = () => {
    const shared = props.stepMounting?.availability ?? props.mountingAvailability;
    if (shared === "NoTrackers" || shared === "NeedsPositionalHead") return shared;
    if (props.stepMounting?.needsFullReset !== undefined) return props.stepMounting.needsFullReset ? "NeedsFullReset" : "Available";
    return shared;
  };
  const current = () => {
    const state = props.stepMounting;
    if (!state) return null;
    if (requestedAfter() !== null && (state.attemptId ?? 0) === requestedAfter()) return null;
    if (!isRunning(state.status) && observedAttempt() !== (state.attemptId ?? 0)) return null;
    return state;
  };
  const running = () => isRunning(props.stepMounting?.status) || requestedAfter() !== null;
  const status = () => current()?.status;
  const successful = () => isTerminal(status()) && appliedCount(current()) > 0;
  const counting = () => fullResetCountdown.counting() !== null;

  effect(() => {
    const state = props.stepMounting;
    if (!state) return;
    const attempt = state.attemptId ?? 0;
    if (isRunning(state.status) || (requestedAfter() !== null && attempt !== requestedAfter())) {
      if (observedAttempt() !== attempt) observedAttempt.set(attempt);
      if (requestedAfter() !== null) requestedAfter.set(null);
    }
  });

  async function start() {
    if (running() || counting() || availability() === undefined || mountingBlocker(availability())) return;
    requestedAfter.set(props.stepMounting?.attemptId ?? 0);
    if (!await action.run(() => props.store.requestReset({ kind: "MountingStep" }), t("step_mounting-error-start"))) requestedAfter.set(null);
  }

  async function cancel() {
    if (!props.onCancelStepMounting) return;
    if (await action.run(props.onCancelStepMounting, t("step_mounting-error-cancel"))) requestedAfter.set(null);
  }

  const fullResetCountdown = createResetCountdown<"Full">();

  function triggerFullReset() {
    if (running() || action.busy()) return;
    action.error.set(null);
    observedAttempt.set(null);
    const delayMs = typeof props.fullResetDelayMs === "function"
      ? (props.fullResetDelayMs() ?? 3_000)
      : (props.fullResetDelayMs ?? 3_000);
    fullResetCountdown.start(
      "Full",
      delayMs,
      () => { void action.run(() => props.store.requestReset({ kind: "Full" }), t("step_mounting-error-reset")); },
      { audio: props.audio, soundType: "full" },
    );
  }

  return (
    <CalibrationLayout title={t("onboarding-step_mounting-title")}
      description={props.quick !== false ? t("settings-general-step_mounting_algorithm-quick") : t("step_mounting-intro")}>
      <Card>
        <If when={!running() && !current()}>
          <Text class="text-foreground">{t("step_mounting-space")}</Text>
          <View class="min-w-0 gap-4 sm:flex-row sm:items-center">
            <View class="w-full sm:w-56 sm:shrink-0">
              <StepMotionGuide motion="Step" label={t("step_mounting-motion-Step-description")} replayLabel={t("step_mounting-replay")} />
            </View>
            <View class="min-w-0 flex-1 gap-2">
              <If when={props.quick !== false} else={
                <View class="gap-2">
                  <Text class="text-foreground">{t("step_mounting-motion-Step-description")}</Text>
                  <Text class="text-muted-foreground">{t("step_mounting-stance")}</Text>
                </View>
              }>
                <Text class="text-foreground">{t("step_mounting-quick-intro")}</Text>
              </If>
              <If when={props.store.trackerKeys().some((key) => {
                const row = props.store.tracker(key);
                return row?.assignedBone && isArm(row.assignedBone) && row.positionM == null && row.status.kind === "Active";
              })}>
                <Text class="text-foreground">{t("step_mounting-arm-stance")}</Text>
              </If>
            </View>
          </View>
        </If>
        <If when={!running()}>
          <If when={availability() !== undefined} else={<Text class="text-muted-foreground">{t("step_mounting-checking")}</Text>}>
            <MountingPreparation
              store={props.store}
              availability={availability()}
              disabled={action.busy()}
              fullResetCountdownSeconds={fullResetCountdown.counting()?.secondsLeft ?? null}
              onFullReset={triggerFullReset}
            />
          </If>
          <If when={availability() === "Available" && !successful()}>
            <Text testID="step-mounting-ready" class="text-muted-foreground">{t("step_mounting-ready")}</Text>
          </If>
        </If>
        <If when={running() && props.onCancelStepMounting}>
          <Button class="self-start" label={t("step_mounting-cancel")} busy={action.busy()} onPress={() => { void cancel(); }} />
        </If>
        <If when={current()} else={
          <If when={requestedAfter() !== null}>
            <Text accessibilityLiveRegion="polite" class="text-foreground">{t("calibration-mounting-step_no_progress")}</Text>
          </If>
        }>
          {(state) => <StepMountingProgress state={state} t={t} locale={props.store.locale()} openLogsDirectory={props.openLogsDirectory} />}
        </If>
        <CalibrationError message={action.error()} />
        <View class="flex-row flex-wrap gap-2">
          <If when={!running()}>
            <Button
              testID="start-step-mounting"
              variant={successful() ? "secondary" : "primary"}
              label={successful() ? t("step_mounting-start-new") : status()?.startsWith("Error") ? t("step_mounting-retry") : t("calibration-mounting-step_start")}
              busy={action.busy()}
              disabled={counting() || availability() === undefined || mountingBlocker(availability()) !== null}
              onPress={() => { void start(); }}
            />
          </If>
          <If when={successful()}>
            <Button variant="primary" label={t(props.alonePage ? "onboarding-automatic_mounting-return-home" : "step_mounting-next")} onPress={() => goNext(props, "/onboarding/body-proportions/scaled")} />
          </If>
        </View>
      </Card>
      {typeof props.skeletonSlot === "function" ? props.skeletonSlot() : props.skeletonSlot}
      <Button class="self-start" disabled={running()} icon="arrow-left" label={t("onboarding-previous_step")} onPress={() => goBack(props, "/onboarding/mounting/choose")} />
    </CalibrationLayout>
  );
}

export interface StepMountingProgressModalProps {
  openLogsDirectory?: () => Promise<void>;
  t: Translate;
  locale: string;
  /** Mount at the app shell; set `suppressed` while the active route already shows this run inline. */
  state?: StepMountingState | null;
  suppressed?: boolean;
  onCancel?: () => void | Promise<void>;
  onRetry?: () => void | Promise<void>;
}

/** Quick-reset guidance remains open for applied results and never reopens a dismissed run. */
export function StepMountingProgressModal(props: StepMountingProgressModalProps) {
  const action = createCalibrationAction();
  const dismissed = signal<string | null>(null);
  const observedAttempt = signal<number | null>(null);
  const requestedAfter = signal<number | null>(null);
  let wasRunning = false;
  const running = computed(() => isRunning(props.state?.status) || requestedAfter() !== null);
  const outcome = () => props.state ? `${props.state.attemptId ?? 0}:${isRunning(props.state.status) ? "running" : props.state.status}` : null;
  const open = () => !props.suppressed
    && props.state != null
    && props.state.status !== "None"
    && props.state.status !== "Canceled"
    && (isRunning(props.state.status) || observedAttempt() === (props.state.attemptId ?? 0))
    && outcome() !== dismissed();
  const dismissible = () => !running();

  effect(() => {
    const state = props.state;
    const active = isRunning(state?.status);
    if (props.suppressed) {
      dismissed.set(outcome());
    } else if (state && active) {
      if (!wasRunning || observedAttempt() !== (state.attemptId ?? 0)) dismissed.set(null);
      if (observedAttempt() !== (state.attemptId ?? 0)) observedAttempt.set(state.attemptId ?? 0);
    }
    if (state && requestedAfter() !== null && (state.attemptId ?? 0) !== requestedAfter()) requestedAfter.set(null);
    wasRunning = active;
  });

  async function retry() {
    if (!props.onRetry || running()) return;
    requestedAfter.set(props.state?.attemptId ?? 0);
    if (!await action.run(props.onRetry, props.t("step_mounting-error-start"))) requestedAfter.set(null);
  }

  return (
    <Dialog
      open={open()}
      animation="fade"
      closeOnEscape={dismissible() && !action.busy()}
      closeOnBackdropPress={dismissible() && !action.busy()}
      onOpenChange={(event) => { if (!event.open && dismissible() && !action.busy()) dismissed.set(outcome()); }}
      accessibilityLabel={props.t("step_mounting-title")}
      class="w-[94%] max-w-[736px] max-h-[90%]"
    >
      <Text role="header" class="shrink-0 text-(length:--type-lg) font-semibold text-foreground">{props.t("step_mounting-title")}</Text>
      <Scroll testID="step-mounting-scroll" class="min-h-0 shrink" contentClass="gap-3">
        <If when={props.state != null && requestedAfter() === null} else={<Text class="text-foreground">{props.t("calibration-mounting-step_no_progress")}</Text>}>
          <StepMountingProgress state={() => props.state!} t={props.t} locale={props.locale} openLogsDirectory={props.openLogsDirectory} />
        </If>
        <CalibrationError message={action.error()} />
      </Scroll>
      <View testID="step-mounting-actions" class="shrink-0 flex-row flex-wrap justify-end gap-2">
        <If when={dismissible()}>
          <Button label={props.t("step_mounting-close")} disabled={action.busy()} onPress={() => dismissed.set(outcome())} />
        </If>
        <If when={running() ? props.onCancel : null}>
          {(cancel) => <Button label={props.t("step_mounting-cancel")} busy={action.busy()} onPress={() => { void action.run(cancel(), props.t("step_mounting-error-cancel")).then((canceled) => { if (canceled) requestedAfter.set(null); }); }} />}
        </If>
        <If when={props.state?.status.startsWith("Error") && !running() ? props.onRetry : null}>
          <Button variant="primary" label={props.t("step_mounting-retry")} busy={action.busy()} onPress={() => { void retry(); }} />
        </If>
      </View>
    </Dialog>
  );
}
