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
  const views = computed(() => {
    const front = { angle: "front", label: t("calibration-mounting-front") } as const;
    const side = { angle: "side", label: t("calibration-mounting-side") } as const;
    const feet = { angle: "feet", label: t("calibration-mounting-feet_detail") } as const;
    if (fullReset() || (!feetOnly() && !props.mountingFeet)) return [front, side];
    return [front, side, feet];
  });
  const width = signal(0);
  const stacked = () => width() < 600;
  const panelWidth = () => Math.floor((width() + 8) / (views().length + (props.skeletonSlot && !stacked() ? 1 : 0))) - 8;
  const panelHeight = () => Math.min(280, Math.max(72, Math.floor(panelWidth() / 1.1)));
  return (
    <CalibrationLayout wide title={t("mounting_method-pose")} description={t("onboarding-automatic_mounting-description")}>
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
        <View class="gap-1">
          <If when={!fullReset() && !feetOnly()}>
            <Text class="font-medium text-foreground">{t("calibration-mounting-alignment")}</Text>
          </If>
          <Text class="text-foreground" accessibilityLiveRegion="polite">{instruction()}</Text>
          <If when={!fullReset()}>
            <Text class="text-muted-foreground">{t("calibration-mounting-auto_hint")}</Text>
          </If>
        </View>
        <View class={stacked() ? "gap-2" : "flex-row gap-2"} onLayout={({ bounds }) => width.set(bounds.size.width)}>
          <View class={stacked() ? "w-full" : "min-w-0 flex-1"}>
            <StepMotionGuide motion={fullReset() ? "Stand" : target()} hold={clock()?.pose === target()}
              views={views()} viewHeight={panelHeight()} label={instruction()} replayLabel={t("step_mounting-replay")} />
          </View>
          <If when={props.skeletonSlot}>
            <View class="min-w-0 gap-1" style={stacked() ? undefined : { width: panelWidth() }}>
              <Text class="self-center font-medium text-foreground">{t("calibration-mounting-live")}</Text>
              <View class="w-full" style={{ height: stacked() ? 180 : panelHeight() }} testID="pose-live">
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
