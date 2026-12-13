import { cleanup, Scroll, signal, Text, View, type JSX } from "nsh";
import type { AppRouter, EngineStore, RouteId } from "../../store";
import { Button } from "../../ui";

export interface CalibrationPageProps {
  store: EngineStore;
  router: AppRouter;
  /** Standalone calibration returns home instead of advancing onboarding. */
  alonePage?: boolean;
  onBack?: () => void;
  onNext?: () => void;
}

export function goBack(props: CalibrationPageProps, fallback: RouteId) {
  if (props.onBack) props.onBack();
  else props.router.navigate(fallback);
}

export function goNext(props: CalibrationPageProps, fallback: RouteId) {
  if (props.onNext) props.onNext();
  else props.router.navigate(props.alonePage ? "/" : fallback);
}

export function CalibrationLayout(props: { title: string; description?: string; wide?: boolean; children?: JSX.Element }) {
  return (
    <Scroll class="flex-1">
      <View class={`w-full ${props.wide ? "max-w-6xl" : "max-w-3xl"} self-center gap-5 p-4`}>
        <View class="gap-2">
          <Text role="header" class="text-(length:--type-xl) font-semibold text-foreground">{props.title}</Text>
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
export function createCalibrationAction() {
  const busy = signal(false);
  const error = signal<string | null>(null);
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

export function mountingBlocker(availability: MountingAvailability | undefined, t?: (key: string) => string) {
  switch (availability) {
    case "NeedsFullReset": return t ? t("calibration-mounting-blocker-full_reset") : "Stand upright, look straight ahead, and run a full reset before starting mounting calibration.";
    case "NoTrackers": return t ? t("calibration-mounting-blocker-no_trackers") : "Connect and assign at least one active tracker before calibrating mounting.";
    case "NeedsPositionalHead": return t ? t("calibration-mounting-blocker-positional_head") : "Step mounting requires a headset or head tracker with position tracking.";
    default: return null;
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
    <View class="gap-2">
      <If when={mountingBlocker(props.availability, props.store.t)}>
        {(blocker) => <Text class="text-muted-foreground">{blocker()}</Text>}
      </If>
      <If when={props.availability === undefined || props.availability === "NeedsFullReset"}>
        <Button
          testID="mounting-prep-full-reset"
          class={`self-start ${counting() ? "border-2 border-ring" : ""}`.trim()}
          label={counting() ? `${props.fullResetCountdownSeconds}s` : props.store.t("reset-full")}
          accessibilityLabel={props.store.t("reset-full")}
          icon={counting() ? undefined : "reset"}
          disabled={props.disabled}
          accessibilityHint={props.store.t("calibration-mounting-stand_upright_hint")}
          onPress={props.onFullReset}
        />
      </If>
    </View>
  );
}
