import { cleanup, signal, Text, View, type JSX } from "nsh";
import { createResetCountdown, type ResetCountdownAudio } from "../../lib/resetCountdown";
import { Button, Card, Progress } from "../../ui";
import { CalibrationError, CalibrationLayout, createCalibrationAction, goBack, goNext, MountingPreparation, mountingBlocker, type CalibrationPageProps, type MountingAvailability } from "./CalibrationLayout";

export interface AutoMountingPageProps extends CalibrationPageProps {
  mountingAvailability?: MountingAvailability;
  armsPose?: "Back" | "Forward" | "Side";
  mountingFeet?: boolean;
  countdownMs?: number;
  fullResetDelayMs?: number | (() => number | undefined);
  audio?: ResetCountdownAudio;
  skeletonSlot?: JSX.Element | (() => JSX.Element);
}

const armInstruction = { Back: "back", Forward: "forward", Side: "tpose_up" } as const;

/** Give the user time to hold the pose, then request the immediate native reset. */
export function AutoMountingPage(props: AutoMountingPageProps) {
  const action = createCalibrationAction();
  const fullResetCountdown = createResetCountdown<"Full">();
  const clock = signal<{ remaining: number; duration: number } | null>(null);
  const completed = signal(false);
  let timer: ReturnType<typeof setTimeout> | undefined;
  let disposed = false;

  function cancelCountdown() {
    clearTimeout(timer);
    timer = undefined;
    clock.set(null);
  }

  cleanup(() => {
    disposed = true;
    clearTimeout(timer);
  });

  async function calibrate() {
    if (disposed || mountingBlocker(props.mountingAvailability)) return;
    const applied = await action.run(() => props.store.requestReset({ kind: "MountingPose" }), props.store.t("calibration-mounting-calibrate_error"));
    if (applied && !disposed) completed.set(true);
  }

  function startCountdown() {
    if (clock() || action.busy() || mountingBlocker(props.mountingAvailability)) return;
    action.error.set(null);
    completed.set(false);
    const duration = Math.max(0, props.countdownMs ?? 3_000);
    const start = performance.now();
    let lastTickSecond = 0;
    if (duration > 0) props.audio?.playResetInit("mounting");

    function tick() {
      const remaining = duration - (performance.now() - start);
      if (remaining <= 0) {
        cancelCountdown();
        void calibrate();
      } else {
        const elapsedSec = Math.floor((duration - remaining) / 1000);
        if (elapsedSec > lastTickSecond) {
          lastTickSecond = elapsedSec;
          props.audio?.playResetTick("mounting", elapsedSec);
        }
        clock.set({ remaining, duration });
        timer = setTimeout(tick, Math.min(100, remaining));
      }
    }

    tick();
  }

  function triggerFullReset() {
    if (action.busy() || clock() !== null) return;
    action.error.set(null);
    const delayMs = typeof props.fullResetDelayMs === "function"
      ? (props.fullResetDelayMs() ?? 3_000)
      : (props.fullResetDelayMs ?? 3_000);
    fullResetCountdown.start(
      "Full",
      delayMs,
      () => { void action.run(() => props.store.requestReset({ kind: "Full" }), t("calibration-mounting-full_reset_error")); },
      { audio: props.audio, soundType: "full" },
    );
  }

  const t = (key: string) => props.store.t(key);
  return (
    <CalibrationLayout title={t("mounting_method-pose")} description={t("onboarding-automatic_mounting-description")}>
      <Card>
        <MountingPreparation
          store={props.store}
          availability={props.mountingAvailability}
          disabled={action.busy() || clock() !== null}
          fullResetCountdownSeconds={fullResetCountdown.counting()?.secondsLeft ?? null}
          onFullReset={triggerFullReset}
        />
        <Text class="text-foreground">{props.store.t("onboarding-automatic_mounting-mounting_reset-step-0", {
          arms: armInstruction[props.armsPose ?? "Back"],
          feet: props.mountingFeet ? "tiptoe" : "flat",
        })}</Text>
        <Text class="text-muted-foreground">{t("calibration-mounting-auto_hint")}</Text>
        <If when={clock()}>
          {(active) => (
            <Progress value={100 * (1 - active().remaining / active().duration)} accessibilityLabel={t("calibration-mounting-countdown")}>
              <Text class="tabular-nums text-foreground" accessibilityLiveRegion="polite">{Math.ceil(active().remaining / 1_000)} s</Text>
            </Progress>
          )}
        </If>
        <If when={completed()}>
          <Text class="text-success" accessibilityLiveRegion="polite">{t("onboarding-automatic_mounting-done-title")}</Text>
        </If>
        <CalibrationError message={action.error()} />
        <View class="flex-row flex-wrap items-center gap-2">
          <If when={clock() !== null} else={
            <Button
              testID="start-pose-mounting"
              variant={completed() ? "secondary" : "primary"}
              label={t(completed() ? "onboarding-automatic_mounting-done-restart" : "onboarding-automatic_mounting-mounting_reset-title")}
              busy={action.busy()}
              disabled={mountingBlocker(props.mountingAvailability) !== null || fullResetCountdown.counting() !== null}
              onPress={startCountdown}
            />
          }>
            <Button
              testID="start-pose-mounting-countdown"
              variant="secondary"
              class="border-2 border-ring"
              accessibilityLabel={t("step_mounting-cancel")}
              label={`${Math.ceil((clock()?.remaining ?? 0) / 1_000)}s`}
              onPress={cancelCountdown}
            />
          </If>
          <If when={completed()}>
            <Button variant="primary" label={t(props.alonePage ? "onboarding-automatic_mounting-return-home" : "onboarding-automatic_mounting-next")} onPress={() => goNext(props, "/onboarding/body-proportions/scaled")} />
          </If>
        </View>
      </Card>
      {typeof props.skeletonSlot === "function" ? props.skeletonSlot() : props.skeletonSlot}
      <Button class="self-start" icon="arrow-left" label={t("onboarding-previous_step")} onPress={() => { cancelCountdown(); goBack(props, "/onboarding/mounting/choose"); }} />
    </CalibrationLayout>
  );
}
