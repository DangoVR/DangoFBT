import { computed, effect, signal, Text, View, type JSX } from "nsh";
import { createResetCountdown, type ResetCountdownAudio } from "../../lib/resetCountdown";
import type { Translate } from "../../store";
import { Button, Card, Dialog, Progress } from "../../ui";
import { CalibrationError, CalibrationLayout, createCalibrationAction, goBack, goNext, MountingPreparation, mountingBlocker, type CalibrationPageProps, type MountingAvailability } from "./CalibrationLayout";

export interface StepMountingState {
  readonly status: "None" | "WaitingForMovement" | "Recording" | "NeedMoreMovement" | "Processing" | "Done" | "Canceled"
    | "ErrorNoData" | "ErrorThresholdExceeded" | "ErrorTimeout";
  /** Stable across updates in one run and distinct for the next run. */
  readonly attemptId?: number;
}

export interface StepMountingPageProps extends CalibrationPageProps {
  mountingAvailability?: MountingAvailability;
  /** Latest native status, including runs initiated outside this page. */
  stepMounting?: StepMountingState | null;
  onCancelStepMounting?: () => void | Promise<void>;
  fullResetDelayMs?: number | (() => number | undefined);
  audio?: ResetCountdownAudio;
  skeletonSlot?: JSX.Element | (() => JSX.Element);
}

const statusText = {
  WaitingForMovement: "step_mounting-instructions-WAITING_FOR_MOVEMENT",
  Recording: "step_mounting-instructions-RECORDING",
  NeedMoreMovement: "step_mounting-instructions-NEED_MORE_MOVEMENT",
  Processing: "step_mounting-instructions-PROCESSING",
  Done: "onboarding-automatic_mounting-done-title",
  ErrorNoData: "step_mounting-status-ERROR_NO_DATA",
  ErrorThresholdExceeded: "step_mounting-status-ERROR_THRESHOLD_EXCEEDED",
  ErrorTimeout: "step_mounting-status-ERROR_TIMEOUT",
} as const;

const progressByStatus = { WaitingForMovement: 0, Recording: 100 / 3, NeedMoreMovement: 50, Processing: 200 / 3, Done: 100 } as const;

function isRunning(status: StepMountingState["status"] | undefined) {
  return status === "WaitingForMovement" || status === "Recording" || status === "NeedMoreMovement" || status === "Processing";
}

function StepMountingProgress(props: { state: StepMountingState | (() => StepMountingState); t: Translate }) {
  const current = () => (typeof props.state === "function" ? props.state() : props.state);
  const progress = () => {
    const status = current().status;
    return status in progressByStatus
      ? progressByStatus[status as keyof typeof progressByStatus]
      : null;
  };

  function message() {
    const status = current().status;
    if (status === "None") return null;
    if (status === "Canceled") return props.t("calibration-mounting-step_canceled");
    return props.t(statusText[status]);
  }

  return (
    <View class="min-h-14 gap-2">
      <If when={progress() !== null}>
        <Progress value={progress() ?? 0} accessibilityLabel={props.t("step_mounting-title")} />
      </If>
      <Text accessibilityLiveRegion="polite" class={current().status.startsWith("Error") ? "text-destructive" : "text-foreground"}>{message()}</Text>
    </View>
  );
}

/** Start Step Mounting and follow the engine-reported movement, recording and processing phases. */
export function StepMountingPage(props: StepMountingPageProps) {
  const action = createCalibrationAction();
  const requested = signal(false);
  const t = (key: string) => props.store.t(key);
  const running = () => isRunning(props.stepMounting?.status);
  const status = () => props.stepMounting?.status;

  async function start() {
    if (running() || mountingBlocker(props.mountingAvailability)) return;
    requested.set(await action.run(() => props.store.requestReset({ kind: "MountingStep" }), "Couldn't start step mounting."));
  }

  async function cancel() {
    if (!props.onCancelStepMounting) return;
    await action.run(props.onCancelStepMounting, "Couldn't cancel step mounting.");
  }

  const fullResetCountdown = createResetCountdown<"Full">();

  function triggerFullReset() {
    if (running() || action.busy()) return;
    action.error.set(null);
    const delayMs = typeof props.fullResetDelayMs === "function"
      ? (props.fullResetDelayMs() ?? 3_000)
      : (props.fullResetDelayMs ?? 3_000);
    fullResetCountdown.start(
      "Full",
      delayMs,
      () => { void action.run(() => props.store.requestReset({ kind: "Full" }), "Couldn't run a full reset."); },
      { audio: props.audio, soundType: "full" },
    );
  }

  return (
    <CalibrationLayout title={t("onboarding-step_mounting-title")} description={t("mounting_method-step-description")}>
      <Card>
        <MountingPreparation
          store={props.store}
          availability={props.mountingAvailability}
          disabled={running() || action.busy()}
          fullResetCountdownSeconds={fullResetCountdown.counting()?.secondsLeft ?? null}
          onFullReset={triggerFullReset}
        />
        <If when={status() !== undefined && status() !== "None" ? props.stepMounting : null} else={
          <View class="gap-2">
            <Text class="text-foreground">{t("calibration-mounting-step_hint")}</Text>
            <If when={requested()}>
              <Text accessibilityLiveRegion="polite" class="text-muted-foreground">{t("calibration-mounting-step_no_progress")}</Text>
            </If>
          </View>
        }>
          {(state) => <StepMountingProgress state={state()} t={t} />}
        </If>
        <CalibrationError message={action.error()} />
        <View class="flex-row flex-wrap gap-2">
          <If when={running()} else={
            <Button
              testID="start-step-mounting"
              variant={status() === "Done" ? "secondary" : "primary"}
              label={status() === "Done" || status()?.startsWith("Error") ? t("step_mounting-retry") : t("calibration-mounting-step_start")}
              busy={action.busy()}
              disabled={mountingBlocker(props.mountingAvailability) !== null}
              onPress={() => { void start(); }}
            />
          }>
            <If when={props.onCancelStepMounting}>
              <Button label={t("step_mounting-cancel")} busy={action.busy()} onPress={() => { void cancel(); }} />
            </If>
          </If>
          <If when={status() === "Done"}>
            <Button variant="primary" label={t(props.alonePage ? "onboarding-automatic_mounting-return-home" : "step_mounting-next")} onPress={() => goNext(props, "/onboarding/body-proportions/scaled")} />
          </If>
        </View>
      </Card>
      {typeof props.skeletonSlot === "function" ? props.skeletonSlot() : props.skeletonSlot}
      <Button class="self-start" icon="arrow-left" label={t("onboarding-previous_step")} onPress={() => goBack(props, "/onboarding/mounting/choose")} />
    </CalibrationLayout>
  );
}

export interface StepMountingProgressModalProps {
  t: Translate;
  /** Mount at the app shell; set `suppressed` while the active route already shows this run inline. */
  state?: StepMountingState | null;
  suppressed?: boolean;
  onCancel?: () => void | Promise<void>;
  onRetry?: () => void | Promise<void>;
}

/** Shows the same authoritative Step Mounting status for resets started elsewhere in the app. */
export function StepMountingProgressModal(props: StepMountingProgressModalProps) {
  const action = createCalibrationAction();
  const dismissed = signal<string | null>(null);
  let lastRunKey: string | null = null;
  const running = computed(() => isRunning(props.state?.status));
  const dismissible = () => !running() || !props.onCancel;
  const outcome = () => props.state ? `${props.state.attemptId ?? ""}:${running() ? "running" : props.state.status}` : null;
  const open = () =>
    !props.suppressed
    && props.state != null
    && props.state.status !== "None"
    && props.state.status !== "Canceled"
    && props.state.status !== "Done"
    && outcome() !== dismissed();

  effect(() => {
    const state = props.state;
    const currentOutcome = outcome();
    const runKey = state && isRunning(state.status) ? `${state.attemptId ?? ""}` : null;
    if (props.suppressed) {
      if (currentOutcome !== null) dismissed.set(currentOutcome);
    } else if (runKey !== null && runKey !== lastRunKey) {
      dismissed.set(null);
    }
    lastRunKey = runKey;
    action.error.set(null);
  });

  return (
    <Dialog
      open={open()}
      animation="fade"
      closeOnEscape={dismissible() && !action.busy()}
      closeOnBackdropPress={dismissible() && !action.busy()}
      onOpenChange={(event) => { if (!event.open && dismissible() && !action.busy()) dismissed.set(outcome()); }}
      accessibilityLabel={props.t("step_mounting-title")}
      class="max-w-md"
    >
      <View class="gap-4">
        <Text role="header" class="text-(length:--type-lg) font-semibold text-foreground">{props.t("step_mounting-title")}</Text>
        <If when={props.state != null}>
          <StepMountingProgress state={() => props.state!} t={props.t} />
        </If>
        <CalibrationError message={action.error()} />
        <View class="flex-row flex-wrap justify-end gap-2">
          <If when={dismissible()}>
            <Button label={props.t("step_mounting-close")} disabled={action.busy()} onPress={() => dismissed.set(outcome())} />
          </If>
          <If when={running() ? props.onCancel : null}>
            {(cancel) => <Button label={props.t("step_mounting-cancel")} busy={action.busy()} onPress={() => { void action.run(cancel(), "Couldn't cancel step mounting."); }} />}
          </If>
          <If when={props.state?.status.startsWith("Error") ? props.onRetry : null}>
            {(retry) => <Button variant="primary" label={props.t("step_mounting-retry")} busy={action.busy()} onPress={() => { void action.run(retry(), "Couldn't retry step mounting."); }} />}
          </If>
        </View>
      </View>
    </Dialog>
  );
}
