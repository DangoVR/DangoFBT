import { cleanup, computed, effect, signal, Text, View, type JSX } from "nsh";
import type { GuideMotion } from "../../components/Viewport3D";
import { FEET_BONES, hasFeetTrackers } from "../../lib/trackerDisplay";
import { StepMotionGuide } from "./StepMotionGuide";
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
  const clock = signal<{ pose: GuideMotion; remaining: number; duration: number } | null>(null);
  const separateFeet = computed(() => !props.mountingFeet && hasFeetTrackers(props.store));
  const feetOnly = signal(false);
  const target = computed<GuideMotion>(() => feetOnly() ? "PoseFeet"
    : `Pose${props.armsPose ?? "Back"}${props.mountingFeet ? "Tiptoe" : ""}`);
  const fullReset = () => fullResetCountdown.counting() !== null;
  const locked = () => action.busy() || clock() !== null || fullReset();
  const completedTarget = signal<GuideMotion | null>(null);
  const completed = () => completedTarget() === target();
  const instruction = computed(() => {
    if (fullReset()) return props.store.t("onboarding-automatic_mounting-preparation-example-front");
    if (feetOnly()) return props.store.t("onboarding-automatic_mounting-mounting_reset-feet-step-0");
    return props.store.t("onboarding-automatic_mounting-mounting_reset-step-0", {
      arms: armInstruction[props.armsPose ?? "Back"],
      feet: props.mountingFeet ? "tiptoe" : "flat",
    });
  });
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

  effect(() => {
    if (!separateFeet()) feetOnly.set(false);
  });

  effect(() => {
    target();
    cancelCountdown();
    action.error.set(null);
  });

  async function calibrate(pose: GuideMotion) {
    if (disposed || pose !== target() || mountingBlocker(props.mountingAvailability)) return;
    const applied = await action.run(() => props.store.requestReset(pose === "PoseFeet"
      ? { kind: "MountingPose", parts: FEET_BONES }
      : { kind: "MountingPose" }), props.store.t("calibration-mounting-calibrate_error"));
    if (applied && !disposed) completedTarget.set(pose);
  }

  function startCountdown() {
    if (locked() || mountingBlocker(props.mountingAvailability)) return;
    const pose = target();
    action.error.set(null);
    completedTarget.set(null);
    const duration = Math.max(0, props.countdownMs ?? 3_000);
    const start = performance.now();
    let lastTickSecond = 0;
    if (duration > 0) props.audio?.playResetInit("mounting");

    function tick() {
      const remaining = duration - (performance.now() - start);
      if (remaining <= 0) {
        cancelCountdown();
        void calibrate(pose);
      } else {
        const elapsedSec = Math.floor((duration - remaining) / 1000);
        if (elapsedSec > lastTickSecond) {
          lastTickSecond = elapsedSec;
          props.audio?.playResetTick("mounting", elapsedSec);
        }
        clock.set({ pose, remaining, duration });
        timer = setTimeout(tick, Math.min(100, remaining));
      }
    }

    tick();
  }

  function triggerFullReset() {
    if (action.busy() || clock() !== null) return;
    completedTarget.set(null);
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
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <MountingPreparation
            store={props.store}
            availability={props.mountingAvailability}
            disabled={action.busy() || clock() !== null}
            fullResetCountdownSeconds={fullResetCountdown.counting()?.secondsLeft ?? null}
            onFullReset={triggerFullReset}
          />
          <If when={separateFeet()}>
            <View class="flex-row gap-1">
              <Button testID="pose-body" label={t("toolbar-mounting_calibration-default")} selected={!feetOnly()}
                variant={feetOnly() ? "secondary" : "primary"} disabled={locked()} onPress={() => feetOnly.set(false)} />
              <Button testID="pose-feet" label={t("toolbar-mounting_calibration-feet")} selected={feetOnly()}
                variant={feetOnly() ? "primary" : "secondary"} disabled={locked()} onPress={() => feetOnly.set(true)} />
            </View>
          </If>
        </View>
        <View class="gap-2">
          <Text class="text-foreground" accessibilityLiveRegion="polite">{instruction()}</Text>
          <If when={!fullReset()}>
            <Text class="text-muted-foreground">{t("calibration-mounting-auto_hint")}</Text>
          </If>
        </View>
        <View class="gap-3 sm:flex-row">
          <View class="min-w-0 gap-1 sm:flex-1">
            <Text class="self-center font-medium text-foreground">{t("calibration-mounting-example")}</Text>
            <StepMotionGuide motion={fullReset() ? "Stand" : target()} large hold={clock()?.pose === target()}
              label={instruction()} replayLabel={t("step_mounting-replay")} />
          </View>
          <If when={props.skeletonSlot}>
            <View class="min-w-0 gap-1 sm:flex-1">
              <Text class="self-center font-medium text-foreground">{t("calibration-mounting-live")}</Text>
              <View class="h-64 w-full" testID="pose-live">
                {typeof props.skeletonSlot === "function" ? props.skeletonSlot() : props.skeletonSlot}
              </View>
            </View>
          </If>
        </View>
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
              label={t(completed() ? "onboarding-automatic_mounting-done-restart"
                : feetOnly() ? "reset-mounting-feet" : "onboarding-automatic_mounting-mounting_reset-title")}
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
              label={t("step_mounting-cancel")}
              onPress={cancelCountdown}
            />
          </If>
          <If when={completed()}>
            <Button variant="primary" label={t(props.alonePage ? "onboarding-automatic_mounting-return-home" : "onboarding-automatic_mounting-next")} onPress={() => goNext(props, "/onboarding/body-proportions/scaled")} />
          </If>
        </View>
      </Card>
      <Button class="self-start" icon="arrow-left" label={t("onboarding-previous_step")} onPress={() => { cancelCountdown(); goBack(props, "/onboarding/mounting/choose"); }} />
    </CalibrationLayout>
  );
}
