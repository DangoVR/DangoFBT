import { computed, linkedSignal, Scroll, signal, Text, View, type JSX } from "nsh";
import { createResetCountdown, type ResetCountdownAudio } from "../../lib/resetCountdown";
import { boneSortRank, formatHeadingDegrees, hasMountingArm, isArm } from "../../lib/trackerDisplay";
import type { Bone, EngineCommand, Translate } from "../../store";
import { Button, Card, Dialog } from "../../ui";
import { CalibrationError, CalibrationLayout, createCalibrationAction, goBack, goNext, MountingPreparation, type CalibrationPageProps, type MountingAvailability } from "./CalibrationLayout";
import { StepMotionGuide } from './StepMotionGuide';

export type StepMotion = "Stand" | "Step" | "Bend" | "Heels" | "Arms" | "Lean";
export type StepIssue = "Pending" | "Missing" | "Gap" | "Moving" | "Weak" | "Inconsistent" | "Ready" | "Applied" | "AppliedEstimate" | "Unavailable";

type StepSwapHandler = (command: Extract<EngineCommand, { kind: "SetStepSwap" | "UndoStepSwap" }>) => Promise<unknown>;

export interface StepMountingState {
  readonly status: "None" | "WaitingForMovement" | "Recording" | "NeedMoreMovement" | "Processing" | "Done" | "Partial" | "Canceled"
    | "ErrorNoData" | "ErrorThresholdExceeded" | "ErrorTimeout" | "ErrorHeadTracking";
  /** Stable across updates in one run and distinct for the next admitted run. */
  readonly attemptId?: number;
  readonly algorithm?: "Enhanced" | "Quick" | "Classic";
  readonly swap?: "Suggested" | "Armed" | "Swapped";
  readonly reversed?: readonly Bone[];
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
  onStepSwap?: StepSwapHandler;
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

function isShin(bone: Bone) {
  return bone === "LeftLowerLeg" || bone === "RightLowerLeg";
}

/** Shared live instructions and per-body results for inline and quick-reset calibration. */
function StepMountingProgress(props: { state: StepMountingState | (() => StepMountingState); t: Translate; locale: string; onStepSwap?: StepSwapHandler; openLogsDirectory?: () => Promise<void> }) {
  const logs = createCalibrationAction();
  const swapAction = createCalibrationAction();
  const current = () => (typeof props.state === "function" ? props.state() : props.state);
  const swapped = () => current().swap === "Swapped";
  const boneLabel = (bone: Bone) => props.t(`body_part-${bone.replace(/([a-z])([A-Z])/g, "$1_$2").toUpperCase()}`);

  function changeSwap() {
    const { swap, attemptId } = current();
    const dispatch = props.onStepSwap;
    if (!swap || !dispatch || attemptId == null) return;
    void swapAction.run(
      () => dispatch(swap === "Swapped"
        ? { kind: "UndoStepSwap", attemptId }
        : { kind: "SetStepSwap", attemptId, enabled: swap === "Suggested" }),
      props.t("onboarding-assign_trackers-update_error"),
    );
  }

  const motion = () => current().motion ?? "Stand";
  const quick = () => current().algorithm === "Quick";
  const bones = computed(() => {
    const rows = current().bones ?? [];
    const filtered = swapped() ? rows.filter(({ bone }) => !current().reversed?.includes(bone)) : rows;
    return [...filtered].sort((a, b) => boneSortRank(a.bone) - boneSortRank(b.bone));
  });
  const reversed = computed(() => [...(current().reversed ?? [])].sort((a, b) => boneSortRank(a) - boneSortRank(b)));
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
    if (swapped()) return props.t("step_mounting-side-swapped");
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
            <StepMotionGuide t={props.t} motion={motion()} retry={current().retry} label={motionDescription()} />
          </View>
        </View>
      </If>
      <If when={terminal() && current().swap}>
        <View testID="step-side-check" class="min-w-0 gap-2">
          <If when={!swapped()}>
            <Text accessibilityLiveRegion="polite" class="text-warning-text">{props.t("step_mounting-side-warning")}</Text>
          </If>
          <Text class="text-foreground">{reversed().map(boneLabel).join(" · ")}</Text>
          <If when={props.onStepSwap}>
            <Button class="min-h-11 max-w-full self-start" variant="secondary" testID="step-side-action"
              label={props.t(swapped() ? "step_mounting-side-undo" : current().swap === "Armed" ? "step_mounting-side-disarm" : "step_mounting-side-arm")}
              busy={swapAction.busy()} onPress={changeSwap} />
          </If>
          <CalibrationError message={swapAction.error()} />
        </View>
      </If>
      <If when={!swapped() && quick() && (current().status === "Partial" || current().status === "ErrorThresholdExceeded")}>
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
                <Text class="min-w-28 flex-1 text-foreground">{boneLabel(bone().bone)}</Text>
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
      <If when={!swapped() && !quick() && terminal() && applied() > 0}>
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

function createStepAttempt(state: () => StepMountingState | null | undefined, suppressed?: () => boolean) {
  type Request = { after: number | null } | null;
  const request = signal<Request>(null);
  type Attempt = { request: Request; pending: number | null; observed: number | null };
  const attempt = computed<Attempt>((previous: Attempt | undefined) => {
    const next = request();
    const current = state();
    const changed = !previous || next !== previous.request;
    let pending = changed ? next?.after ?? null : previous.pending;
    let observed = changed && next?.after === null ? null : previous?.observed ?? null;
    if (current) {
      const id = current.attemptId ?? 0;
      // A requested run can finish between polls. Unsolicited results need a running sample.
      if (isRunning(current.status) || (pending !== null && pending !== id)) {
        if (!suppressed?.()) observed = id;
        pending = null;
      }
    }
    if (previous && !changed && previous.pending === pending && previous.observed === observed) return previous;
    return { request: next, pending, observed };
  });
  return { request, attempt };
}

/** Start upright, follow one motion at a time, and continue only after actual calibration writes. */
export function StepMountingPage(props: StepMountingPageProps) {
  const action = createCalibrationAction();
  const { request, attempt } = createStepAttempt(() => props.stepMounting);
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
    if (attempt().pending !== null || attempt().observed !== (state.attemptId ?? 0)) return null;
    return state;
  };
  const running = () => attempt().pending !== null || isRunning(props.stepMounting?.status);
  const status = () => current()?.status;
  const successful = () => isTerminal(status()) && current()?.swap !== "Swapped" && appliedCount(current()) > 0;
  props.bindNextEnabled?.(() => successful() && !action.busy());
  const counting = () => fullResetCountdown.counting() !== null;
  const preparing = () => counting() || availability() !== "Available";

  async function start() {
    if (running() || preparing()) return;
    request.set({ after: props.stepMounting?.attemptId ?? 0 });
    if (!await action.run(() => props.store.requestReset({ kind: "MountingStep" }), t("step_mounting-error-start"))) request.set(null);
  }

  async function cancel() {
    if (!props.onCancelStepMounting) return;
    if (await action.run(props.onCancelStepMounting, t("step_mounting-error-cancel"))) request.set(null);
  }

  const fullResetCountdown = createResetCountdown<"Full">();

  function triggerFullReset() {
    if (running() || action.busy()) return;
    action.error.set(null);
    request.set({ after: null });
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
      description={props.quick ? t("settings-general-step_mounting_algorithm-quick") : t("step_mounting-intro")}>
      <Card>
        <If when={!running()}>
          <MountingPreparation
            store={props.store}
            availability={availability()}
            disabled={action.busy()}
            fullResetCountdownSeconds={fullResetCountdown.counting()?.secondsLeft ?? null}
            onFullReset={triggerFullReset}
          />
        </If>
        <If when={!running() && preparing() && (counting() || availability() === "NeedsFullReset")}>
          <StepMotionGuide t={t} motion="Stand" label={t("onboarding-automatic_mounting-preparation-example-front")} />
        </If>
        <If when={!running() && !preparing() && !current()}>
          <Text class="text-foreground">{t("step_mounting-space")}</Text>
          <View class="min-w-0 gap-4 sm:flex-row sm:items-center">
            <View class="w-full sm:w-56 sm:shrink-0">
              <StepMotionGuide t={t} motion="Step" label={t("step_mounting-motion-Step-description")} />
            </View>
            <View class="min-w-0 flex-1 gap-2">
              <If when={props.quick} else={
                <View class="gap-2">
                  <Text class="text-foreground">{t("step_mounting-motion-Step-description")}</Text>
                  <Text class="text-muted-foreground">{t("step_mounting-stance")}</Text>
                </View>
              }>
                <Text class="text-foreground">{t("step_mounting-quick-intro")}</Text>
              </If>
              <If when={hasMountingArm(props.store)}>
                <Text class="text-foreground">{t("step_mounting-arm-stance")}</Text>
              </If>
            </View>
          </View>
        </If>
        <If when={!running() && !preparing() && !successful()}>
          <Text testID="step-mounting-ready" class="text-muted-foreground">{t("step_mounting-ready")}</Text>
        </If>
        <If when={running() && props.onCancelStepMounting}>
          <Button class="self-start" label={t("step_mounting-cancel")} busy={action.busy()} onPress={() => { void cancel(); }} />
        </If>
        <If when={current()} else={
          <If when={attempt().pending !== null}>
            <Text accessibilityLiveRegion="polite" class="text-foreground">{t("calibration-mounting-step_no_progress")}</Text>
          </If>
        }>
          {(state) => <StepMountingProgress state={state} t={t} locale={props.store.locale()} onStepSwap={props.onStepSwap} openLogsDirectory={props.openLogsDirectory} />}
        </If>
        <CalibrationError message={action.error()} />
        <View class="flex-row flex-wrap gap-2">
          <If when={!running()}>
            <Button
              testID="start-step-mounting"
              variant={successful() ? "secondary" : "primary"}
              label={successful() ? t("step_mounting-start-new") : status()?.startsWith("Error") ? t("step_mounting-retry") : t("calibration-mounting-step_start")}
              busy={action.busy()}
              disabled={preparing()}
              onPress={() => { void start(); }}
            />
          </If>
          <If when={successful() && !props.bindNextEnabled}>
            <Button variant="primary" label={t(props.alonePage ? "onboarding-automatic_mounting-return-home" : "step_mounting-next")} onPress={() => goNext(props, "/onboarding/quiz/usage")} />
          </If>
        </View>
      </Card>
      {typeof props.skeletonSlot === "function" ? props.skeletonSlot() : props.skeletonSlot}
      <If when={props.alonePage}>
        <Button class="self-start" disabled={running()} icon="arrow-left" label={t("onboarding-previous_step")} onPress={() => goBack(props, "/onboarding/mounting/choose")} />
      </If>
    </CalibrationLayout>
  );
}

export interface StepMountingProgressModalProps {
  onStepSwap?: StepSwapHandler;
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
  const { request, attempt } = createStepAttempt(() => props.state, () => !!props.suppressed);
  const running = computed(() => attempt().pending !== null || isRunning(props.state?.status));
  const outcome = computed(() => props.state ? `${props.state.attemptId ?? 0}:${isRunning(props.state.status) ? "running" : props.state.status}` : null);
  const activeAttempt = computed(() => isRunning(props.state?.status) ? props.state?.attemptId ?? 0 : null);
  type Dismissal = { active: number | null; value: string | null };
  const dismissal = computed<Dismissal>((previous: Dismissal | undefined) => {
    const active = activeAttempt();
    if (props.suppressed) return { active: active === attempt().observed ? active : null, value: outcome() };
    if (previous?.active === active) return previous;
    return { active, value: active === null ? previous?.value ?? null : null };
  });
  const dismissed = linkedSignal(() => dismissal().value);
  const open = () => outcome() !== dismissed()
    && !props.suppressed
    && props.state != null
    && props.state.status !== "None"
    && props.state.status !== "Canceled"
    && attempt().observed === (props.state.attemptId ?? 0);
  const dismissible = () => !running();
  const canRetry = () => props.state?.status.startsWith("Error")
    || (isTerminal(props.state?.status) && props.state?.swap !== "Swapped" && !props.state?.needsFullReset
      && (props.state?.algorithm === "Quick" || props.state?.swap != null));

  async function retry() {
    if (!props.onRetry || running()) return;
    request.set({ after: props.state?.attemptId ?? 0 });
    if (!await action.run(props.onRetry, props.t("step_mounting-error-start"))) request.set(null);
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
        <If when={props.state != null && attempt().pending === null} else={<Text class="text-foreground">{props.t("calibration-mounting-step_no_progress")}</Text>}>
          <StepMountingProgress state={() => props.state!} t={props.t} locale={props.locale} onStepSwap={props.onStepSwap} openLogsDirectory={props.openLogsDirectory} />
        </If>
        <CalibrationError message={action.error()} />
      </Scroll>
      <View testID="step-mounting-actions" class="shrink-0 flex-row flex-wrap justify-end gap-2">
        <If when={dismissible()}>
          <Button label={props.t("step_mounting-close")} disabled={action.busy()} onPress={() => dismissed.set(outcome())} />
        </If>
        <If when={running() ? props.onCancel : null}>
          {(cancel) => <Button label={props.t("step_mounting-cancel")} busy={action.busy()} onPress={() => { void action.run(cancel(), props.t("step_mounting-error-cancel")).then((canceled) => { if (canceled) request.set(null); }); }} />}
        </If>
        <If when={canRetry() && !running() ? props.onRetry : null}>
          <Button variant="primary" label={props.t("step_mounting-retry")} busy={action.busy()} onPress={() => { void retry(); }} />
        </If>
      </View>
    </Dialog>
  );
}
