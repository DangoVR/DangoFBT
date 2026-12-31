import { cleanup, computed, effect, linkedSignal, signal, Text, View, type JSX } from "nsh";
import type { GuideMotion } from "../../components/Viewport3D";
import { hasMountingGroup, mountingParts, type MountingGroup } from "../../lib/trackerDisplay";
import { StepMotionGuide } from "./StepMotionGuide";
import { createResetCountdown, MOUNTING_COUNTDOWN_MS, type ResetCountdownAudio } from "../../lib/resetCountdown";
import { Button, Card, Progress } from "../../ui";
import { CalibrationError, CalibrationLayout, createCalibrationAction, createGuideArms, createMountingSelection, goBack, goNext, MountingPreparation, poseInstruction, poseMotion, type MountingAvailability, type MountingPoseProps } from "./CalibrationLayout";

export interface AutoMountingPageProps extends MountingPoseProps {
  mountingAvailability?: MountingAvailability;
  countdownMs?: number;
  fullResetDelayMs?: number | (() => number | undefined);
  audio?: ResetCountdownAudio;
  skeletonSlot?: JSX.Element | (() => JSX.Element);
}

/** Give the user time to hold the pose, then request the immediate native reset. */
export function AutoMountingPage(props: AutoMountingPageProps) {
  const fullResetCountdown = createResetCountdown<"Full">();
  const groups = computed(() => (["feet", "fingers", "toes"] as const)
    .filter((id) => (id !== "feet" || !props.mountingFeet) && hasMountingGroup(props.store, id)));
  const { selected: group, select } = createMountingSelection<MountingGroup>((id) => groups().includes(id));
  const arms = createGuideArms(props);
  const target = computed<GuideMotion>(() => group() === "feet" || group() === "toes"
    ? "PoseFeet" : poseMotion(arms(), group() === null && props.mountingFeet));
  const resetForTarget = () => {
    group();
    target();
    return null;
  };
  const action = createCalibrationAction(linkedSignal<string | null>(resetForTarget));
  const completed = linkedSignal(() => {
    resetForTarget();
    return false;
  });
  const ready = computed(() => props.mountingAvailability === "Available");
  const clock = linkedSignal<{ remaining: number; duration: number } | null>(() => {
    ready();
    return resetForTarget();
  });
  const fullReset = () => fullResetCountdown.counting() !== null;
  const locked = () => action.busy() || clock() !== null || fullReset();
  const preparing = () => fullReset() || !ready();
  props.bindNextEnabled?.(() => completed() && !locked());
  const instruction = computed(() => {
    if (preparing()) return props.store.t("onboarding-automatic_mounting-preparation-example-front");
    if (group() === "feet" || group() === "toes") return props.store.t("onboarding-automatic_mounting-mounting_reset-feet-step-0");
    return poseInstruction(props.store.t, arms(), group() === null && props.mountingFeet);
  });
  let timer: ReturnType<typeof setTimeout> | undefined;
  let disposed = false;

  cleanup(() => { disposed = true; });
  const counting = computed(() => clock() !== null);
  effect(() => {
    if (counting()) return () => clearTimeout(timer);
  });

  async function calibrate() {
    if (disposed || preparing()) return;
    const selected = group();
    const pose = target();
    const applied = await action.run(() => props.store.requestReset(selected
      ? { kind: "MountingPose", parts: mountingParts[selected] }
      : { kind: "MountingPose" }), props.store.t("calibration-mounting-calibrate_error"));
    if (applied && !disposed && selected === group() && pose === target()) completed.set(true);
  }

  function startCountdown() {
    if (locked() || preparing()) return;
    action.error.set(null);
    completed.set(false);
    const duration = Math.max(0, props.countdownMs ?? MOUNTING_COUNTDOWN_MS);
    const start = performance.now();
    let lastTickSecond = 0;
    if (duration > 0) props.audio?.playResetInit("mounting");

    function tick() {
      const remaining = duration - (performance.now() - start);
      if (remaining <= 0) {
        clock.set(null);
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
    completed.set(false);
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
    if (preparing() || (target() !== "PoseFeet" && !target().endsWith("Tiptoe"))) return [front, side];
    return [front, side, feet];
  });
  const width = signal(0);
  const stacked = () => width() < 600;
  const panelWidth = () => Math.floor((width() + 8) / (views().length + (props.skeletonSlot && !stacked() ? 1 : 0))) - 8;
  const panelHeight = () => Math.min(280, Math.max(72, Math.floor(panelWidth() / 1.1)));
  return (
    <CalibrationLayout wide title={t("mounting_method-pose")}>
      <Card>
        <MountingPreparation
          store={props.store}
          availability={props.mountingAvailability}
          disabled={action.busy() || clock() !== null}
          fullResetCountdownSeconds={fullResetCountdown.counting()?.secondsLeft ?? null}
          onFullReset={triggerFullReset}
        />
        <If when={!preparing() && groups().length > 0}>
          <View class="flex-row flex-wrap gap-1">
            <Button testID="pose-body" label={t("toolbar-mounting_calibration-default")} selected={group() === null}
              variant={group() ? "secondary" : "primary"} disabled={locked()} onPress={() => select(null)} />
            <Each of={groups()} key={(id) => id}>
              {(id) => (
                <Button testID={`pose-${id()}`} label={t(`toolbar-mounting_calibration-${id()}`)} selected={group() === id()}
                  variant={group() === id() ? "primary" : "secondary"} disabled={locked()} onPress={() => select(id())} />
              )}
            </Each>
          </View>
        </If>
        <If when={!preparing()}>
          <View class="gap-1">
            <If when={group() === null}>
              <Text class="font-medium text-foreground">{t("calibration-mounting-alignment")}</Text>
            </If>
            <Text class="text-foreground" accessibilityLiveRegion="polite">{instruction()}</Text>
            <If when={group() === "fingers" || group() === "toes"}>
              <Text class="font-medium text-foreground">{t(`calibration-mounting-${group()}`)}</Text>
            </If>
            <Text class="text-muted-foreground">{t("calibration-mounting-auto_hint")}</Text>
          </View>
        </If>
        <View class={stacked() ? "gap-2" : "flex-row gap-2"} onLayout={({ bounds }) => width.set(bounds.size.width)}>
          <View class={stacked() ? "w-full" : "min-w-0 flex-1"}>
            <StepMotionGuide motion={preparing() ? "Stand" : target()} hold={clock() !== null}
              views={views()} viewHeight={panelHeight()} label={instruction()} t={t} />
          </View>
          <If when={props.skeletonSlot}>
            <View class="min-w-0 gap-1" style={stacked() ? undefined : { width: panelWidth() }}>
              <Text class="self-center font-medium text-foreground">{t("calibration-mounting-live")}</Text>
              <View class="w-full overflow-hidden rounded-lg border border-border bg-viewport" style={{ height: stacked() ? 180 : panelHeight() }} testID="pose-live">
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
                : group() ? `reset-mounting-${group()}` : "onboarding-automatic_mounting-mounting_reset-title")}
              busy={action.busy()}
              disabled={preparing()}
              onPress={startCountdown}
            />
          }>
            <Button
              testID="start-pose-mounting-countdown"
              variant="secondary"
              class="border-2 border-ring"
              accessibilityLabel={t("step_mounting-cancel")}
              label={t("step_mounting-cancel")}
              onPress={() => clock.set(null)}
            />
          </If>
          <If when={completed() && !props.bindNextEnabled}>
            <Button variant="primary" label={t(props.alonePage ? "onboarding-automatic_mounting-return-home" : "onboarding-automatic_mounting-next")} onPress={() => goNext(props, "/onboarding/quiz/usage")} />
          </If>
        </View>
      </Card>
      <If when={props.alonePage}>
        <Button class="self-start" icon="arrow-left" label={t("onboarding-previous_step")} onPress={() => goBack(props, "/onboarding/mounting/choose")} />
      </If>
    </CalibrationLayout>
  );
}
