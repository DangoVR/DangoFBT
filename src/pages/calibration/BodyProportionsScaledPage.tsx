import { computed, effect, Image, Scroll, signal, Text, View, type JSX } from "nsh";
import { createResetCountdown, type ResetCountdownAudio } from "../../lib/resetCountdown";
import floorPose from "../../../assets/images/user-height/touch-floor.webp";
import controllerPose from "../../../assets/images/user-height/controller-ok.webp";
import risePose from "../../../assets/images/user-height/stand-still.webp";
import forwardPose from "../../../assets/images/user-height/look-forward-ok.webp";
import { AlertDialog, Button, Icon, IconButton, Progress, Tooltip } from "../../ui";
import type { ProfileEpoch } from "../../store";
import type { ProportionsUpdate } from "./BodyProportionsManualPage";
import { CalibrationError, createCalibrationAction, goBack, goNext, type CalibrationPageProps } from "./CalibrationLayout";

export interface HeightCalibrationState {
  readonly status: "None" | "RecordingFloor" | "WaitingForControllerPitch" | "WaitingForRise"
    | "WaitingForForwardLook" | "RecordingHeight" | "Done" | "ErrorTimeout" | "ErrorTooSmall" | "ErrorTooHigh";
  readonly eyeHeightMetres?: number;
}

export type EyeHeightSource = "estimated" | "manual" | "measured" | "unknown";
export interface SaveHeightEvent {
  kind: "standing" | "eye" | "clear";
  metres: number;
  epoch: ProfileEpoch | null;
}

export interface BodyProportionsScaledPageProps extends CalibrationPageProps {
  heightMetres?: number | null;
  hasStandingHeight?: boolean;
  eyeHeightMetres?: number | null;
  eyeHeightSource?: EyeHeightSource;
  onSaveHeight?: (event: SaveHeightEvent) => void | Promise<void>;
  onResetDefaults?: (event: { epoch: ProfileEpoch | null }) => void | Promise<void>;
  heightCalibration?: HeightCalibrationState | null;
  heightCalibrationAvailable?: boolean;
  customProportions?: boolean;
  skeletonSlot?: JSX.Element | (() => JSX.Element);
  skeletonMesh?: boolean;
  onResetCamera?: () => void;
  onToggleSkeletonMesh?: () => void;
  /** Apply standing height and rescale the current user's proportions. */
  onApplyHeight?: (event: { heightMetres: number; epoch?: ProfileEpoch | null }) => void | Promise<void>;
  onCancelHeightCalibration?: () => void | Promise<void>;
  /** Whether an active positional HMD and at least one live 6DoF wrist controller are ready to measure arm reach. */
  armFromControllersAvailable?: boolean;
  /** Persist proportion updates (used for measuring arm lengths directly from controllers). */
  onChangeProportions?: (event: { update: ProportionsUpdate; epoch: ProfileEpoch | null }) => void | Promise<void>;
  /** Full reset countdown delay in milliseconds (defaults to 3000 ms). */
  fullResetDelayMs?: number | (() => number | undefined);
  /** Desktop audio cue player for reset countdowns. */
  audio?: ResetCountdownAudio;
}

type Unit = "metric" | "imperial";
const metrePerInch = 0.0254;
const eyeHeightRatio = 0.936;
const defaultStandingHeight = 1.65;
const sourceKeys = {
  estimated: "calibration-height-estimated",
  manual: "calibration-height-manual_source",
  measured: "calibration-height-measured_source",
  unknown: "calibration-height-unknown",
} as const;

const phases = {
  RecordingFloor: { copy: "RECORDING_FLOOR", progress: 0, image: floorPose },
  WaitingForControllerPitch: { copy: "WAITING_FOR_CONTROLLER_PITCH", progress: 0, image: controllerPose },
  WaitingForRise: { copy: "WAITING_FOR_RISE", progress: 40, image: risePose },
  WaitingForForwardLook: { copy: "WAITING_FOR_FW_LOOK", progress: 60, image: forwardPose },
  RecordingHeight: { copy: "RECORDING_HEIGHT", progress: 80, image: risePose },
} as const;
const errors = { ErrorTimeout: "ERROR_TIMEOUT", ErrorTooSmall: "ERROR_TOO_SMALL", ErrorTooHigh: "ERROR_TOO_HIGH" } as const;

function formatStandingHeight(metres: number, unit: Unit): string {
  if (unit === "metric") {
    return `${metres.toFixed(2)} m`;
  }
  const totalInches = Math.round(metres / metrePerInch);
  const feet = Math.floor(totalInches / 12);
  const inches = totalInches % 12;
  return `${feet}' ${inches}"`;
}

/** Adjust standing height against the live skeleton or follow the guided VR measurement. */
export function BodyProportionsScaledPage(props: BodyProportionsScaledPageProps) {
  const unit = signal<Unit>("metric");
  const field = signal<"standing" | "eye">("standing");
  const editingEye = () => field() === "eye";
  const minHeight = () => editingEye() ? 0.9 : 0.97;
  const maxHeight = () => editingEye() ? 2.5 : 2.56;
  const fullResetPending = signal(false);
  const action = createCalibrationAction();
  const t = (key: string) => props.store.t(key);
  const status = computed(() => props.heightCalibration?.status ?? "None");

  const phase = computed(() => {
    const current = status();
    switch (current) {
      case "RecordingFloor":
      case "WaitingForControllerPitch":
      case "WaitingForRise":
      case "WaitingForForwardLook":
      case "RecordingHeight":
        return phases[current];
      default:
        return null;
    }
  });

  const eye = () => props.eyeHeightMetres ?? props.heightCalibration?.eyeHeightMetres ?? defaultStandingHeight * eyeHeightRatio;
  const standing = () => props.heightMetres ?? eye() / eyeHeightRatio;
  const displayedHeight = () => editingEye() ? eye() : standing();
  const canSaveValue = () => editingEye() ? props.eyeHeightSource !== "manual" : !props.hasStandingHeight;
  const source = (): EyeHeightSource => editingEye() ? (props.eyeHeightSource ?? "unknown") : props.hasStandingHeight ? "manual" : "estimated";
  effect(() => {
    if (status() === "Done") field.set("eye");
  });
  const fullResetCountdown = createResetCountdown<"Full">();
  const armsCountdown = createResetCountdown<"Arms">();
  const busy = () => !!phase() || action.busy() || fullResetPending();
  const locked = () => busy() || !!fullResetCountdown.counting() || !!armsCountdown.counting();
  const devicesReady = () => props.heightCalibrationAvailable ?? props.armFromControllersAvailable ?? false;

  function saveHeight(delta: number, clear = false) {
    const save = props.onSaveHeight;
    if (!save || locked()) return;
    const step = unit() === "metric" ? 0.01 : metrePerInch;
    const rounded = Math.round(displayedHeight() / step) * step;
    const metres = Math.min(maxHeight(), Math.max(minHeight(), rounded + delta));
    const epoch = props.store.profileEpoch();
    void action.run(() => save({ kind: clear ? "clear" : field(), metres, epoch }), t("calibration-height-apply_error"));
  }

  function scale() {
    if (locked()) return;
    const epoch = props.store.profileEpoch();
    const fromEye = editingEye();
    const heightMetres = displayedHeight();
    void action.run(async () => {
      const result = await AlertDialog.show({
        title: t(props.customProportions ? "calibration-height-replace_title" : "calibration-height-reset_title"),
        description: t(fromEye ? "calibration-proportions-reset_desc" : "calibration-height-scale_warning"),
        actions: [
          { id: "cancel", label: t("step_mounting-cancel"), role: "cancel" },
          { id: "scale", label: t("calibration-height-replace_confirm"), role: "destructive" },
        ],
      });
      if (result.action !== "scale" || props.store.profileEpoch() !== epoch) return;
      if (fromEye) await props.onResetDefaults?.({ epoch });
      else await props.onApplyHeight?.({ heightMetres, epoch });
    }, t("calibration-height-apply_error"));
  }

  function start() {
    if (locked() || !devicesReady()) return;
    void action.run(() => props.store.startHeightCalibration(), t("calibration-height-start_error"));
  }

  function resolveCountdownDelayMs() {
    return typeof props.fullResetDelayMs === "function"
      ? (props.fullResetDelayMs() ?? 3_000)
      : (props.fullResetDelayMs ?? 3_000);
  }

  async function executeFullReset() {
    if (busy() || armsCountdown.counting()) return;
    fullResetPending.set(true);
    try {
      await props.store.requestReset({ kind: "Full" });
    } catch (cause) {
      action.error.set(cause instanceof Error ? cause.message : t("calibration-mounting-full_reset_error"));
    } finally {
      fullResetPending.set(false);
    }
  }

  function runFullReset() {
    if (busy() || armsCountdown.counting()) return;
    action.error.set(null);
    fullResetCountdown.start(
      "Full",
      resolveCountdownDelayMs(),
      () => { void executeFullReset(); },
      { audio: props.audio, soundType: "full" },
    );
  }

  function runArmsFromControllers() {
    const save = props.onChangeProportions;
    if (!save || busy() || fullResetCountdown.counting()) return;
    if (!armsCountdown.counting() && props.armFromControllersAvailable === false) return;
    const epoch = props.store.profileEpoch();
    action.error.set(null);
    armsCountdown.start(
      "Arms",
      resolveCountdownDelayMs(),
      () => {
        if (phase() || props.armFromControllersAvailable === false) return;
        void action.run(
          () => save({ update: { kind: "armFromControllers" }, epoch }),
          t("calibration-proportions-save_error"),
        );
      },
      { audio: props.audio, soundType: "mounting" },
    );
  }

  const bigDelta = () => unit() === "metric" ? 0.1 : 12 * metrePerInch;
  const smallDelta = () => unit() === "metric" ? 0.01 : metrePerInch;
  const bigLabel = () => unit() === "metric" ? "10" : "1";
  const smallLabel = () => "1";
  const bigUnit = () => unit() === "metric" ? "cm" : "ft";
  const smallUnit = () => unit() === "metric" ? "cm" : "in";
  const compact = () => props.router.breakpoints().compactShell;

  const adjust = (direction: "minus" | "plus", size: "big" | "small") => {
    const minus = direction === "minus";
    const big = size === "big";
    const value = () => `${minus ? "−" : "+"}${big ? bigLabel() : smallLabel()}`;
    const suffix = () => big ? bigUnit() : smallUnit();
    return (
      <Button
        testID={`height-step-${direction}-${size}`}
        variant="secondary"
        class={compact() ? "min-h-12 flex-1 flex-col gap-0 rounded-lg py-2" : "w-16 flex-col gap-0 rounded-lg py-2"}
        accessibilityLabel={`${value()} ${suffix()}`}
        disabled={!props.onSaveHeight || locked() || (minus ? displayedHeight() <= minHeight() + 1e-4 : displayedHeight() >= maxHeight() - 1e-4)}
        onPress={() => saveHeight((minus ? -1 : 1) * (big ? bigDelta() : smallDelta()))}
      >
        <Text class="text-(length:--type-base) font-bold tabular-nums text-foreground">{value()}</Text>
        <Text class="text-(length:--type-xs) text-muted-foreground">{suffix()}</Text>
      </Button>
    );
  };

  const renderManual = () => (
    <View class="relative min-h-0 flex-1">
      <If when={props.skeletonSlot} else={<View class="min-h-0 flex-1" />}>
        <View class="min-h-0 flex-1">{typeof props.skeletonSlot === "function" ? props.skeletonSlot() : props.skeletonSlot}</View>
      </If>

      <View class="absolute left-3 right-3 top-3 flex-row items-start justify-between gap-2 sm:left-4 sm:right-4 sm:top-4 sm:gap-3">
        <View class="hidden w-16 shrink-0 sm:flex" />
        <View class="min-w-0 flex-1 max-w-xl flex-row items-center gap-2.5 rounded-xl border border-primary/40 bg-accent/90 px-4 py-2.5">
          <Icon name="info" size={16} tone="ring" />
          <Text class="min-w-0 flex-1 text-(length:--type-xs) leading-relaxed text-foreground">{t("calibration-height-tip")}</Text>
        </View>
        <View class="shrink-0 flex-row items-center gap-1.5">
          <If when={props.onResetCamera}>
            <IconButton
              testID="scaled-reset-camera"
              size="sm" variant="secondary" icon="camera" class="rounded-full bg-secondary/90"
              accessibilityLabel={t("preview-reset_camera")}
              tooltip={<Tooltip label={t("preview-reset_camera")} />}
              onPress={() => props.onResetCamera?.()}
            />
          </If>
          <If when={props.onToggleSkeletonMesh}>
            <IconButton
              size="sm" variant="secondary" icon={props.skeletonMesh === false ? "activity" : "cube"}
              class="rounded-full bg-secondary/90"
              accessibilityLabel={t("preview-render_mode")}
              tooltip={<Tooltip label={t("preview-render_mode")} />}
              onPress={() => props.onToggleSkeletonMesh?.()}
            />
          </If>
        </View>
      </View>

      <View class="absolute bottom-3 left-3 right-3 top-20 items-center justify-end sm:bottom-4 sm:left-4 sm:right-4">
        <Scroll class="min-h-0 w-full max-w-xl shrink rounded-xl border border-border bg-card/95" contentClass="gap-3 p-3 sm:p-4">
          <View class="gap-3">
            <View class="flex-row items-center gap-2">
              <Button testID="height-standing" class="min-w-0 flex-1" variant={editingEye() ? "secondary" : "primary"}
                label={`${t("calibration-height-standing")} ${props.hasStandingHeight ? "" : "≈ "}${formatStandingHeight(standing(), unit())}`}
                disabled={locked()} onPress={() => field.set("standing")} />
              <Button testID="height-eye" class="min-w-0 flex-1" variant={editingEye() ? "primary" : "secondary"}
                label={`${t("calibration-height-eye")} ${formatStandingHeight(eye(), unit())}`}
                disabled={locked()} onPress={() => field.set("eye")} />
            </View>
            <View class="flex-row items-stretch gap-2">
              <If when={!compact()}>{adjust("minus", "big")}{adjust("minus", "small")}</If>
              <View class="min-w-0 flex-1 flex-row items-center justify-between gap-2 rounded-lg bg-secondary/70 px-3 py-2">
                <View class="min-w-0 flex-1 items-center">
                  <Text testID="height-readout" class="text-(length:--type-2xl) font-bold tabular-nums text-foreground">
                    {formatStandingHeight(displayedHeight(), unit())}
                  </Text>
                  <Text testID="height-source" class="text-(length:--type-xs) text-muted-foreground">{t(sourceKeys[source()])}</Text>
                </View>
                <View class={compact() ? "flex-row gap-1" : "gap-1"}>
                  <Button size="sm" variant={unit() === "metric" ? "primary" : "ghost"} class="min-h-8 min-w-12 rounded px-2"
                    label={t("calibration-unit-metric")} onPress={() => unit.set("metric")} />
                  <Button size="sm" variant={unit() === "imperial" ? "primary" : "ghost"} class="min-h-8 min-w-12 rounded px-2"
                    label={t("calibration-unit-imperial")} onPress={() => unit.set("imperial")} />
                </View>
              </View>
              <If when={!compact()}>{adjust("plus", "small")}{adjust("plus", "big")}</If>
            </View>
            <If when={compact()}>
              <View class="flex-row items-stretch gap-2">
                {adjust("minus", "big")}{adjust("minus", "small")}{adjust("plus", "small")}{adjust("plus", "big")}
              </View>
            </If>
            <View class="flex-row flex-wrap items-center gap-2">
              <If when={canSaveValue()}>
                <Button testID="height-save" variant="secondary" size="sm" label={t("calibration-height-save")}
                  disabled={!props.onSaveHeight || locked()} onPress={() => saveHeight(0)} />
              </If>
              <If when={!editingEye() && props.hasStandingHeight}>
                <Button testID="height-clear" variant="ghost" size="sm" label={t("calibration-height-clear")}
                  disabled={!props.onSaveHeight || locked()} onPress={() => saveHeight(0, true)} />
              </If>
              <Button testID="height-scale" variant="secondary" size="sm"
                label={t(editingEye() ? "calibration-height-scale_eye" : "calibration-height-scale_standing")}
                disabled={locked() || (editingEye() ? !props.onResetDefaults : !props.onApplyHeight || !props.hasStandingHeight)} onPress={scale} />
            </View>
            <Button
              testID="start-height-calibration"
              variant="primary"
              class="w-full rounded-lg"
              label={t("calibration-height-measure_vr")}
              disabled={!devicesReady() || locked()}
              busy={action.busy()}
              onPress={start}
            />
            <If when={!devicesReady()}>
              <Text class="text-(length:--type-xs) text-muted-foreground">{t("calibration-height-devices_required")}</Text>
            </If>
            <If when={status() === "Done"}>
              <Text accessibilityLiveRegion="polite" class="text-(length:--type-xs) text-success">{t("calibration-height-eye_saved")}</Text>
            </If>
            <If when={status() in errors}>
              <Text accessibilityLiveRegion="polite" class="text-(length:--type-xs) text-destructive">
                {t(`onboarding-user_height-calibration-${errors[status() as keyof typeof errors]}`)}
              </Text>
            </If>
            <If when={!props.onSaveHeight}>
              <Text class="text-(length:--type-xs) text-muted-foreground">{t("calibration-height-unavailable")}</Text>
            </If>
            <CalibrationError message={action.error()} />

            <View class="flex-col gap-2 sm:flex-row sm:flex-wrap sm:items-center sm:justify-between">
              <View class="min-w-0 max-w-full flex-row flex-wrap items-center gap-2">
                <If when={props.onBack}>
                  <Button size="sm" variant="ghost" icon="arrow-left" disabled={locked()} label={t("onboarding-previous_step")} onPress={() => goBack(props, "/onboarding/mounting/choose")} />
                </If>
                <Button testID="scaled-manual-proportions" size="sm" variant="secondary" disabled={locked()} label={t("onboarding-user_height-manual-proportions")} onPress={() => props.router.navigate("/onboarding/body-proportions/manual")} />
                <Button size="sm" variant="ghost" disabled={locked()} label={t("calibration-proportions-autobone")} onPress={() => props.router.navigate("/onboarding/body-proportions/auto")} />
                <If when={props.onChangeProportions}>
                  <Button
                    testID="scaled-arms-from-controllers"
                    size="sm"
                    variant={armsCountdown.counting() ? "secondary" : "ghost"}
                    icon={armsCountdown.counting() ? undefined : "controller"}
                    class={armsCountdown.counting() ? "border border-ring" : undefined}
                    accessibilityLabel={t("onboarding-manual_proportions-arms_from_controllers")}
                    label={
                      armsCountdown.counting()
                        ? `${armsCountdown.counting()!.secondsLeft}s`
                        : t("onboarding-manual_proportions-arms_from_controllers")
                    }
                    tooltip={(
                      <Tooltip
                        label={t(
                          props.armFromControllersAvailable === false
                            ? "onboarding-manual_proportions-arms_from_controllers-disabled_tip"
                            : "onboarding-manual_proportions-arms_from_controllers-tip",
                        )}
                      />
                    )}
                    disabled={busy() || !!fullResetCountdown.counting() || (!armsCountdown.counting() && props.armFromControllersAvailable === false)}
                    onPress={runArmsFromControllers}
                  />
                </If>
              </View>
              <View class="flex-row flex-wrap items-center justify-end gap-2">
                <Button
                  testID="scaled-full-reset"
                  size="sm" variant="secondary"
                  icon={fullResetCountdown.counting() ? undefined : "reset"}
                  class={fullResetCountdown.counting() ? "border-2 border-ring" : undefined}
                  accessibilityLabel={t("reset-full")}
                  label={fullResetCountdown.counting() ? `${fullResetCountdown.counting()!.secondsLeft}s` : t("reset-full")}
                  busy={fullResetPending()}
                  disabled={busy() || !!armsCountdown.counting()}
                  onPress={runFullReset}
                />
                <If when={props.onNext}>
                  <Button size="sm" variant="primary" disabled={locked()} label={t("onboarding-continue")} onPress={() => goNext(props, "/onboarding/quiz/usage")} />
                </If>
              </View>
            </View>
          </View>
        </Scroll>
      </View>
    </View>
  );

  return (
    <View testID="body-proportions-scaled" class="min-h-0 flex-1 bg-viewport">
      <If when={phase()} else={renderManual()}>
        {(active) => (
          <View class="min-h-0 w-full max-w-2xl flex-1 self-center justify-center gap-3 p-3 sm:gap-5 sm:p-6">
            <Text role="header" class="shrink-0 text-center text-(length:--type-lg) font-semibold text-foreground sm:text-(length:--type-xl)" accessibilityLiveRegion="polite">
              {active().progress === 0 && !devicesReady()
                ? t("calibration-height-devices_required")
                : t(`onboarding-user_height-calibration-${active().copy}`)}
            </Text>
            <Image
              testID="height-calibration-pose"
              src={active().image}
              class="min-h-0 max-h-[512px] w-full flex-1 object-contain"
              accessible={false}
            />
            <View class="w-full max-w-xl shrink-0 self-center gap-3">
              <Progress value={active().progress} accessibilityLabel={t("onboarding-user_height-calibration-title")} />
              <CalibrationError message={action.error()} />
              <If when={props.onCancelHeightCalibration}>
                {(cancel) => (
                  <Button
                    testID="cancel-height-calibration"
                    variant="secondary" class="min-h-11 min-w-32 self-center"
                    label={t("step_mounting-cancel")} busy={action.busy()}
                    onPress={() => { void action.run(cancel(), t("calibration-height-cancel_error")); }}
                  />
                )}
              </If>
            </View>
          </View>
        )}
      </If>
    </View>
  );
}
