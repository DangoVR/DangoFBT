import { cleanup, computed, Scroll, signal, Text, View, type JSX } from "nsh";
import type { GuideMotion } from "../../components/Viewport3D";
import { hasMountingArm } from "../../lib/trackerDisplay";
import type { AppRouter, EngineStore, RouteId, Translate } from "../../store";
import { Button } from "../../ui";

export interface CalibrationPageProps {
  store: EngineStore;
  router: AppRouter;
  /** Standalone calibration returns home instead of advancing onboarding. */
  alonePage?: boolean;
  onBack?: () => void;
  onNext?: () => void;
  bindNextEnabled?: (enabled: () => boolean) => void;
}

export function goBack(props: CalibrationPageProps, fallback: RouteId) {
  if (props.onBack) props.onBack();
  else props.router.navigate(fallback);
}

export function goNext(props: CalibrationPageProps, fallback: RouteId) {
  if (props.onNext) props.onNext();
  else props.router.navigate(props.alonePage ? "/" : fallback);
}

export function CalibrationLayout(props: {
  title: string;
  badge?: JSX.Element;
  description?: string;
  wide?: boolean;
  children?: JSX.Element;
}) {
  return (
    <Scroll class="flex-1">
      <View class={`w-full ${props.wide ? "max-w-6xl" : "max-w-3xl"} self-center gap-5 p-4`}>
        <View class="gap-2">
          <View class="flex-row flex-wrap items-center gap-2">
            <Text role="header" class="text-(length:--type-xl) font-semibold text-foreground">{props.title}</Text>
            {props.badge}
          </View>
          <If when={props.description}>
            {(description) => <Text class="text-muted-foreground">{description()}</Text>}
          </If>
        </View>
        {props.children}
      </View>
    </Scroll>
  );
}

export function CalibrationError(props: { message: string | null }) {
  return (
    <If when={props.message}>
      {(message) => <Text accessibilityLiveRegion="polite" class="text-(length:--type-sm) text-destructive">{message()}</Text>}
    </If>
  );
}

/** A single in-flight UI action. Its result is not a mirror of calibration state. */
export function createCalibrationAction(error = signal<string | null>(null)) {
  const busy = signal(false);
  let active = true;
  cleanup(() => { active = false; });

  async function run(action: () => unknown, failure: string) {
    if (!active || busy()) return false;
    busy.set(true);
    error.set(null);
    try {
      await action();
      return active;
    } catch (cause) {
      if (active) error.set(cause instanceof Error && cause.message ? `${failure} ${cause.message}` : failure);
      return false;
    } finally {
      if (active) busy.set(false);
    }
  }

  return { busy, error, run };
}

export type MountingAvailability = "Available" | "NeedsFullReset" | "NoTrackers" | "NeedsPositionalHead";

export interface MountingPoseProps extends CalibrationPageProps {
  armsPose?: "Back" | "Forward" | "Side";
  mountingFeet?: boolean;
}

type GuideArms = NonNullable<MountingPoseProps["armsPose"]> | "Down";

export function createMountingSelection<T>(available: (value: T) => boolean) {
  type Selection = { value: T } | null;
  const choice = signal<Selection>(null);
  // A reconnected tracker must not reopen its editor or reselect a canceled pose.
  const invalidated = computed<Selection>((previous: Selection | undefined) => {
    const next = choice();
    return next && (next === previous || !available(next.value)) ? next : null;
  });
  const selected = computed(() => invalidated() ? null : choice()?.value ?? null);
  return { selected, select: (value: T | null) => choice.set(value === null ? null : { value }) };
}

export function createGuideArms(props: MountingPoseProps) {
  return computed<GuideArms>(() => hasMountingArm(props.store) ? props.armsPose ?? "Back" : "Down");
}

export function poseMotion(armsPose: GuideArms, mountingFeet = false): GuideMotion {
  return `Pose${armsPose}${mountingFeet ? "Tiptoe" : ""}`;
}

export function poseInstruction(t: Translate, armsPose: GuideArms, mountingFeet = false) {
  return t("onboarding-automatic_mounting-mounting_reset-step-0", {
    arms: { Back: "back", Forward: "forward", Side: "tpose_up", Down: "tpose_down" }[armsPose],
    feet: mountingFeet ? "tiptoe" : "flat",
  });
}

function preparationMessage(availability: MountingAvailability | undefined, t: Translate) {
  switch (availability) {
    case "NeedsFullReset": return t("calibration-mounting-blocker-full_reset");
    case "NoTrackers": return t("calibration-mounting-blocker-no_trackers");
    case "NeedsPositionalHead": return t("calibration-mounting-blocker-positional_head");
    case "Available": return t("onboarding-automatic_mounting-preparation-v2-done");
    default: return t("step_mounting-checking");
  }
}

export function MountingPreparation(props: {
  store: EngineStore;
  availability?: MountingAvailability;
  disabled?: boolean;
  fullResetCountdownSeconds?: number | null;
  onFullReset: () => void;
}) {
  const counting = () => props.fullResetCountdownSeconds != null && props.fullResetCountdownSeconds > 0;
  return (
    <View class="min-w-0 gap-2">
      <Text class="font-semibold text-foreground">{props.store.t("onboarding-automatic_mounting-preparation-title")}</Text>
      <Text class="text-foreground" accessibilityLiveRegion="polite">
        {counting() ? props.store.t("onboarding-automatic_mounting-preparation-example-front")
          : preparationMessage(props.availability, props.store.t)}
      </Text>
      <If when={counting() || (props.availability !== undefined && props.availability !== "NoTrackers")}>
        <Button
          variant={props.availability === "NeedsFullReset" && !counting() ? "primary" : "secondary"}
          testID="mounting-prep-full-reset"
          class={`self-start ${counting() ? "border-2 border-ring" : ""}`.trim()}
          label={counting() ? `${props.fullResetCountdownSeconds}s` : props.store.t("reset-full")}
          accessibilityLabel={props.store.t(counting() ? "step_mounting-cancel" : "reset-full")}
          icon={counting() ? undefined : "reset"}
          disabled={props.disabled}
          accessibilityHint={props.store.t("calibration-mounting-stand_upright_hint")}
          onPress={props.onFullReset}
        />
      </If>
    </View>
  );
}
