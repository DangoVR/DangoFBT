import { cleanup, computed, Scroll, signal, Text, View } from "nsh";
import type { ResetSoundType } from "../desktop/audio";
import { createResetCountdown, formatResetError, FULL_COUNTDOWN_MS, MOUNTING_COUNTDOWN_MS, YAW_COUNTDOWN_MS, type ResetCountdownAudio, type ResetDelaysMs } from "../lib/resetCountdown";
import { hasMountingGroup, mountingParts } from "../lib/trackerDisplay";
import type { AppRouter, EngineStore } from "../store";
import { Badge, Button, Dialog, Icon, Tooltip, type IconName } from "../ui";
import {
  MOUNTING_METHOD_CARDS,
  StepAlgorithmSelector,
  type MountingMethodChoice,
  type QuickMountingMethod,
  type StepAlgorithmChoice,
} from "./MountingMethodPicker";

export type { QuickMountingMethod, StepAlgorithmChoice as QuickStepAlgorithm };

type QuickAction = "Full" | "Yaw" | "MountingPose" | "MountingStep" | "feet";

export interface QuickCalibrationBarProps {
  store: EngineStore;
  router?: AppRouter;
  mountingMethod?: () => QuickMountingMethod | undefined;
  resetMountingFeet?: () => boolean | undefined;
  onSelectMountingMethod?: (method: MountingMethodChoice, algorithm?: StepAlgorithmChoice) => Promise<unknown> | void;
  audio?: ResetCountdownAudio;
  resetDelaysMs?: () => Partial<ResetDelaysMs>;
  /** Omit outer top border and default padding when embedded inside a custom header container. */
  bare?: boolean;
  /** Extra trailing actions (e.g. jump to body proportions). */
  trailing?: () => import("nsh").JSX.Element;
}

function soundFor(kind: QuickAction): ResetSoundType | null {
  switch (kind) {
    case "Full": return "full";
    case "Yaw": return "yaw";
    case "MountingPose":
    case "feet": return "mounting";
    case "MountingStep": return null;
  }
}

/** Compact inline Full/Yaw/Mounting calibration bar that executes without leaving the active editor. */
export function QuickCalibrationBar(props: QuickCalibrationBarProps) {
  const pending = signal<QuickAction | null>(null);
  const finished = signal<QuickAction | null>(null);
  const error = signal<string | null>(null);
  const pickerOpen = signal(false);
  const choosingStep = signal(false);
  const savingChoice = signal(false);
  const pickerError = signal<string | null>(null);
  let finishTimer: ReturnType<typeof setTimeout> | null = null;
  let disposed = false;

  const t = (key: string, args?: Record<string, string | number>) => props.store.t(key, args);
  const activeMethod = (): QuickMountingMethod => props.mountingMethod?.() ?? "unknown";
  const hasAssignedTrackers = computed(() => {
    for (const key of props.store.trackerKeys()) {
      if (props.store.tracker(key)?.assignedBone != null) return true;
    }
    return false;
  });
  const showFeet = computed(() =>
    activeMethod() === "pose" && !props.resetMountingFeet?.() && hasMountingGroup(props.store, "feet"),
  );
  const countdown = createResetCountdown<QuickAction>((kind) => (kind === "feet" ? showFeet() : true));
  const counting = countdown.counting;

  cleanup(() => {
    disposed = true;
    countdown.cancel();
    if (finishTimer !== null) {
      clearTimeout(finishTimer);
      finishTimer = null;
    }
  });

  function markFinished(kind: QuickAction) {
    if (finishTimer !== null) clearTimeout(finishTimer);
    finished.set(kind);
    finishTimer = setTimeout(() => {
      finishTimer = null;
      if (!disposed) finished.set(null);
    }, 2_000);
  }

  function delayMsFor(kind: QuickAction): number {
    const overrides = props.resetDelaysMs?.();
    switch (kind) {
      case "Full": return Math.max(0, overrides?.full ?? FULL_COUNTDOWN_MS);
      case "Yaw": return Math.max(0, overrides?.yaw ?? YAW_COUNTDOWN_MS);
      case "MountingPose":
      case "feet": return Math.max(0, overrides?.mounting ?? MOUNTING_COUNTDOWN_MS);
      case "MountingStep": return 0;
    }
  }

  async function execute(kind: QuickAction) {
    if (pending() !== null) return;
    pending.set(kind);
    error.set(null);
    try {
      if (kind === "feet") {
        await props.store.requestReset({ kind: "MountingPose", parts: mountingParts.feet });
      } else {
        await props.store.requestReset({ kind });
      }
      if (!disposed && kind !== "MountingStep") markFinished(kind);
    } catch (cause) {
      if (!disposed) error.set(formatResetError(props.store.t, kind === "feet" ? "MountingPose" : kind, cause));
    } finally {
      if (!disposed) pending.set(null);
    }
  }

  function trigger(kind: QuickAction) {
    if (pending() !== null) return;
    if (counting()?.kind === kind) {
      countdown.cancel();
      return;
    }
    countdown.cancel();
    if (!hasAssignedTrackers()) {
      error.set(t("reset-error-no_trackers"));
      return;
    }
    error.set(null);
    countdown.start(
      kind,
      delayMsFor(kind),
      () => { void execute(kind); },
      { audio: props.audio, soundType: soundFor(kind) },
    );
  }

  function runMounting(method: MountingMethodChoice) {
    if (method === "step") trigger("MountingStep");
    else if (method === "pose") trigger("MountingPose");
    else props.router?.navigate("/onboarding/mounting/manual", { alonePage: true });
  }

  function onMountingPress() {
    const method = activeMethod();
    if (method === "unknown") {
      if (props.onSelectMountingMethod) {
        pickerError.set(null);
        choosingStep.set(false);
        pickerOpen.set(true);
      } else {
        // Fallback when no method picker callback is wired: trigger pose mounting directly.
        trigger("MountingPose");
      }
      return;
    }
    runMounting(method);
  }

  async function pickMethod(method: MountingMethodChoice, algorithm?: StepAlgorithmChoice) {
    if (method === "step" && !algorithm) {
      pickerError.set(null);
      choosingStep.set(true);
      return;
    }
    if (savingChoice()) return;
    savingChoice.set(true);
    pickerError.set(null);
    try {
      await props.onSelectMountingMethod?.(method, algorithm);
      if (disposed) return;
      pickerOpen.set(false);
      choosingStep.set(false);
      runMounting(method);
    } catch (cause) {
      if (!disposed) {
        pickerError.set(cause instanceof Error && cause.message ? cause.message : t("calibration-mounting-select_error"));
      }
    } finally {
      if (!disposed) savingChoice.set(false);
    }
  }

  const primaryMountingKind = (): QuickAction => activeMethod() === "step" ? "MountingStep" : "MountingPose";
  const primaryMountingIcon = (): IconName => {
    switch (activeMethod()) {
      case "step": return "activity";
      case "pose": return "tracker";
      case "manual": return "sliders";
      default: return "tracker";
    }
  };
  const buttonDisabled = (kind: QuickAction) => {
    if (!hasAssignedTrackers() || pending() !== null) return true;
    const active = counting();
    return active !== null && active.kind !== kind;
  };
  const mountingDisabled = () => {
    const method = activeMethod();
    if (method === "manual") return !props.router || pending() !== null || counting() !== null;
    if (method === "unknown") return !hasAssignedTrackers() || pending() !== null || counting() !== null;
    return buttonDisabled(primaryMountingKind());
  };
  const statusBorder = (kind: QuickAction) =>
    finished() === kind
      ? "border-2 border-success"
      : counting()?.kind === kind
        ? "border-2 border-ring"
        : undefined;

  return (
    <View
      testID="quick-calibration-bar"
      class={props.bare ? "gap-1.5" : "gap-1.5 border-t border-border/60 px-3 py-2"}
    >
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <View class="flex-row flex-wrap items-center gap-1.5">
          <Button
            testID="quick-cal-full"
            size="sm"
            variant="secondary"
            icon={counting()?.kind === "Full" ? undefined : "reset"}
            class={statusBorder("Full")}
            accessibilityLabel={t("reset-full")}
            label={counting()?.kind === "Full" ? `${counting()!.secondsLeft}s` : t("reset-full")}
            busy={pending() === "Full"}
            disabled={buttonDisabled("Full")}
            tooltip={!hasAssignedTrackers() ? <Tooltip label={t("reset-error-no_trackers")} /> : undefined}
            onPress={() => trigger("Full")}
          />
          <Button
            testID="quick-cal-yaw"
            size="sm"
            variant="secondary"
            icon={counting()?.kind === "Yaw" ? undefined : "reset"}
            class={statusBorder("Yaw")}
            accessibilityLabel={t("reset-yaw")}
            label={counting()?.kind === "Yaw" ? `${counting()!.secondsLeft}s` : t("reset-yaw")}
            busy={pending() === "Yaw"}
            disabled={buttonDisabled("Yaw")}
            tooltip={!hasAssignedTrackers() ? <Tooltip label={t("reset-error-no_trackers")} /> : undefined}
            onPress={() => trigger("Yaw")}
          />
          <Button
            testID="quick-cal-mounting"
            size="sm"
            variant="secondary"
            icon={counting()?.kind === primaryMountingKind() ? undefined : primaryMountingIcon()}
            class={statusBorder(primaryMountingKind())}
            accessibilityLabel={t("toolbar-mounting_calibration")}
            label={
              counting()?.kind === primaryMountingKind()
                ? `${counting()!.secondsLeft}s`
                : t("toolbar-mounting_calibration")
            }
            busy={pending() === primaryMountingKind()}
            disabled={mountingDisabled()}
            tooltip={!hasAssignedTrackers() && activeMethod() !== "manual" ? <Tooltip label={t("reset-error-no_trackers")} /> : undefined}
            onPress={onMountingPress}
          />
          <If when={showFeet()}>
            <Button
              testID="quick-cal-feet"
              size="sm"
              variant="secondary"
              icon={counting()?.kind === "feet" ? undefined : "bone"}
              class={statusBorder("feet")}
              accessibilityLabel={t("toolbar-mounting_calibration-feet")}
              label={counting()?.kind === "feet" ? `${counting()!.secondsLeft}s` : t("toolbar-mounting_calibration-feet")}
              busy={pending() === "feet"}
              disabled={buttonDisabled("feet")}
              onPress={() => trigger("feet")}
            />
          </If>
        </View>
        <If when={props.trailing}>
          {(renderTrailing) => <View class="flex-row flex-wrap items-center gap-1.5">{renderTrailing()()}</View>}
        </If>
      </View>
      <If when={error()}>
        {(msg) => (
          <Text testID="quick-cal-error" accessibilityLiveRegion="polite" class="text-(length:--type-xs) text-destructive">
            {msg()}
          </Text>
        )}
      </If>
      <Dialog
        open={pickerOpen()}
        closeOnEscape={!savingChoice()}
        closeOnBackdropPress={!savingChoice()}
        onOpenChange={({ open }) => {
          pickerOpen.set(open);
          if (!open) {
            choosingStep.set(false);
            pickerError.set(null);
          }
        }}
        accessibilityLabel={t(choosingStep() ? "settings-general-step_mounting_algorithm" : "onboarding-choose_mounting")}
        class="w-[92%] max-w-md max-h-[90%]"
      >
        <If when={choosingStep()} else={(
          <View class="min-h-0 shrink gap-3">
            <Text role="header" class="text-(length:--type-lg) font-bold text-foreground">
              {t("onboarding-choose_mounting")}
            </Text>
            <Scroll class="min-h-0 shrink" contentClass="gap-2">
              <Each of={MOUNTING_METHOD_CARDS} key={(choice) => choice.id}>
                {(choice) => (
                  <Button
                    testID={`quick-cal-pick-${choice().id}`}
                    variant={choice().recommended ? "primary" : "secondary"}
                    class="h-auto justify-start gap-2.5 p-3"
                    disabled={savingChoice()}
                    onPress={() => { void pickMethod(choice().id); }}
                  >
                    <Icon name={choice().icon} size={18} tone={choice().recommended ? "primary-foreground" : "foreground"} />
                    <View class="min-w-0 flex-1 gap-0.5">
                      <View class="flex-row flex-wrap items-center gap-1.5">
                        <Text class={`text-(length:--type-sm) font-semibold ${choice().recommended ? "text-primary-foreground" : "text-foreground"}`}>
                          {t(`mounting_method-${choice().id}`)}
                        </Text>
                        <If when={choice().recommended}>
                          <Badge status="info" label={t("mounting_method-recommended")} />
                        </If>
                      </View>
                      <Text class={`text-(length:--type-xs) ${choice().recommended ? "text-primary-foreground/85" : "text-muted-foreground"}`}>
                        {t(`mounting_method-${choice().id}-description`)}
                      </Text>
                    </View>
                  </Button>
                )}
              </Each>
            </Scroll>
            <If when={pickerError()}>
              {(msg) => <Text accessibilityLiveRegion="polite" class="text-(length:--type-xs) text-destructive">{msg()}</Text>}
            </If>
          </View>
        )}>
          <StepAlgorithmSelector
            t={t}
            busy={savingChoice()}
            error={pickerError()}
            onChoose={(algorithm) => { void pickMethod("step", algorithm); }}
            onBack={() => {
              pickerError.set(null);
              choosingStep.set(false);
            }}
          />
        </If>
      </Dialog>
    </View>
  );
}
