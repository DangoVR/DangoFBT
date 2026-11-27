import { batch, computed, Image, signal, Text, View, type JSX } from "nsh";
import floorPose from "../../../assets/images/user-height/touch-floor.webp";
import controllerPose from "../../../assets/images/user-height/controller-ok.webp";
import risePose from "../../../assets/images/user-height/stand-still.webp";
import forwardPose from "../../../assets/images/user-height/look-forward-ok.webp";
import { AlertDialog, Button, Card, NumberInput, Progress, Tabs } from "../../ui";
import type { ProfileEpoch } from "../../store";
import { CalibrationError, CalibrationLayout, createCalibrationAction, goBack, goNext, type CalibrationPageProps } from "./CalibrationLayout";

export interface HeightCalibrationState {
  readonly status: "None" | "RecordingFloor" | "WaitingForControllerPitch" | "WaitingForRise"
    | "WaitingForForwardLook" | "RecordingHeight" | "Done" | "ErrorTimeout" | "ErrorTooSmall" | "ErrorTooHigh";
  readonly eyeHeightMetres?: number;
}

export interface BodyProportionsScaledPageProps extends CalibrationPageProps {
  /** Saved standing height (not eye height) in metres. */
  heightMetres?: number | null;
  heightCalibration?: HeightCalibrationState | null;
  heightCalibrationAvailable?: boolean;
  customProportions?: boolean;
  skeletonSlot?: JSX.Element;
  /** Apply standing height and rescale the current user's proportions. */
  onApplyHeight?: (event: { heightMetres: number; epoch?: ProfileEpoch | null }) => void | Promise<void>;
  onCancelHeightCalibration?: () => void | Promise<void>;
}

type Unit = "metric" | "imperial";
type HeightDraft = ({ unit: "metric"; cm: number | null } | { unit: "imperial"; feet: number | null; inches: number | null })
  & { exactMetres?: number };
const units = [{ value: "metric", label: "calibration-unit-metric" }, { value: "imperial", label: "calibration-unit-imperial" }] as const;
const metrePerInch = 0.0254;
const eyeHeightRatio = 0.936;
const minHeight = 0.97;
const maxHeight = 2.56;

const phases = {
  RecordingFloor: { copy: "RECORDING_FLOOR", progress: 0, image: floorPose },
  WaitingForControllerPitch: { copy: "WAITING_FOR_CONTROLLER_PITCH", progress: 0, image: controllerPose },
  WaitingForRise: { copy: "WAITING_FOR_RISE", progress: 40, image: risePose },
  WaitingForForwardLook: { copy: "WAITING_FOR_FW_LOOK", progress: 60, image: forwardPose },
  RecordingHeight: { copy: "RECORDING_HEIGHT", progress: 80, image: risePose },
} as const;
const errors = { ErrorTimeout: "ERROR_TIMEOUT", ErrorTooSmall: "ERROR_TOO_SMALL", ErrorTooHigh: "ERROR_TOO_HIGH" } as const;

function heightFields(height: number | null, unit: Unit): HeightDraft {
  if (unit === "metric") return height === null ? { unit, cm: null } : { unit, cm: Math.round(height * 1_000) / 10, exactMetres: height };
  if (height === null) return { unit, feet: null, inches: null };
  const tenthsOfInch = Math.round(height / metrePerInch * 10);
  return { unit, feet: Math.floor(tenthsOfInch / 120), inches: (tenthsOfInch % 120) / 10, exactMetres: height };
}

function enteredHeight(draft: HeightDraft): number | null {
  // Unit changes reformat the draft without rounding the value to be applied.
  if (draft.exactMetres !== undefined) return draft.exactMetres;
  if (draft.unit === "metric") return draft.cm === null ? null : draft.cm / 100;
  if (draft.feet === null || !Number.isInteger(draft.feet) || draft.feet < 0) return null;
  const inches = draft.inches ?? 0;
  if (inches < 0 || inches >= 12) return null;
  return (draft.feet * 12 + inches) * metrePerInch;
}

/** Enter your standing height, or measure from the controller's floor level to the headset. */
export function BodyProportionsScaledPage(props: BodyProportionsScaledPageProps) {
  const unit = signal<Unit>("metric");
  const draft = signal<HeightDraft | null>(null);
  const requested = signal(false);
  const action = createCalibrationAction();
  const t = (key: string) => props.store.t(key);
  const status = () => props.heightCalibration?.status ?? "None";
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
  const reportedHeight = () => {
    const eye = props.heightCalibration?.eyeHeightMetres;
    return props.heightMetres ?? (status() === "Done" && eye != null ? eye / eyeHeightRatio : null);
  };
  const fields = computed(() => draft() ?? heightFields(reportedHeight(), unit()));
  const metric = computed(() => {
    const current = fields();
    return current.unit === "metric" ? current : null;
  });
  const imperial = computed(() => {
    const current = fields();
    return current.unit === "imperial" ? current : null;
  });
  const metres = computed(() => enteredHeight(fields()));
  const validHeight = () => {
    const height = metres();
    return height !== null && Number.isFinite(height) && height >= minHeight && height <= maxHeight;
  };

  function selectUnit(next: Unit) {
    if (next === unit()) return;
    const height = metres();
    batch(() => {
      if (draft()) draft.set(heightFields(height, next));
      unit.set(next);
    });
  }

  function setInches(inches: number | null) {
    const current = fields();
    if (current.unit === "imperial") draft.set({ unit: "imperial", feet: current.feet, inches });
  }

  function setFeet(feet: number | null) {
    const current = fields();
    if (current.unit === "imperial") draft.set({ unit: "imperial", feet, inches: current.inches });
  }

  async function confirmScaling() {
    if (!props.customProportions) return true;
    const result = await AlertDialog.show({
      title: t("calibration-height-replace_title"),
      description: t("calibration-height-replace_desc"),
      actions: [
        { id: "cancel", label: t("step_mounting-cancel"), role: "cancel" },
        { id: "scale", label: t("calibration-height-replace_confirm"), role: "destructive" },
      ],
    });
    return result.action === "scale";
  }

  async function applyHeight() {
    const height = metres();
    const apply = props.onApplyHeight;
    const epoch = props.store.profileEpoch();
    if (!validHeight() || height === null || !apply || phase()) return;
    let applied = false;
    const active = await action.run(async () => {
      if (!await confirmScaling()) return;
      await apply({ heightMetres: height, epoch });
      applied = true;
    }, t("calibration-height-apply_error"));
    if (active && applied) {
      draft.set(null);
      requested.set(false);
      goNext(props, "/onboarding/quiz/usage");
    }
  }

  async function start() {
    if (phase() || props.heightCalibrationAvailable === false) return;
    await action.run(async () => {
      if (!await confirmScaling()) return;
      await props.store.startHeightCalibration();
      batch(() => {
        requested.set(true);
        draft.set(null);
      });
    }, t("calibration-height-start_error"));
  }

  const unitOptions = computed(() => units.map((entry) => ({ value: entry.value, label: t(entry.label) })));

  return (
    <CalibrationLayout title={t("onboarding-user_height-title")}>
      <Card>
        <Text role="header" class="font-semibold text-card-foreground">{t("calibration-height-measure_vr")}</Text>
        <Text class="text-muted-foreground">{t("onboarding-user_height-need_head_tracker")}</Text>
        <Text class="text-foreground">{t("calibration-height-measure_instructions")}</Text>
        <If when={phase()}>
          {(active) => (
            <View class="gap-3">
              <Progress value={active().progress} accessibilityLabel={t("onboarding-user_height-calibration-title")} />
              <Text class="font-medium text-foreground" accessibilityLiveRegion="polite">{t(`onboarding-user_height-calibration-${active().copy}`)}</Text>
              <Image src={active().image} class="h-32 w-full object-contain" accessible={false} />
              <If when={props.onCancelHeightCalibration}>
                {(cancel) => <Button class="self-start" label={t("step_mounting-cancel")} busy={action.busy()} onPress={() => { void action.run(cancel(), t("calibration-height-cancel_error")); }} />}
              </If>
            </View>
          )}
        </If>
        <If when={status() === "Done"}>
          <Text accessibilityLiveRegion="polite" class="text-success">{t("calibration-height-measured")}</Text>
        </If>
        <If when={status() in errors}>
          <Text accessibilityLiveRegion="polite" class="text-destructive">{t(`onboarding-user_height-calibration-${errors[status() as keyof typeof errors]}`)}</Text>
        </If>
        <If when={requested() && status() === "None"}>
          <Text accessibilityLiveRegion="polite" class="text-muted-foreground">{t("calibration-height-no_progress")}</Text>
        </If>
        <If when={!phase()}>
          <Button
            testID="start-height-calibration"
            class="self-start"
            icon="activity"
            variant="primary"
            label={t("onboarding-user_height-calculate")}
            disabled={props.heightCalibrationAvailable === false}
            busy={action.busy()}
            onPress={() => { void start(); }}
          />
        </If>
      </Card>
      <Card>
        <Text role="header" class="font-semibold text-card-foreground">{t("calibration-height-manual")}</Text>
        <Tabs options={unitOptions()} value={unit()} onChange={(event) => selectUnit(event.value)} />
        <If when={metric()} else={
          <If when={imperial()}>
            {(imperial) => (
              <View class="flex-row flex-wrap gap-3">
                <View class="min-w-28 flex-1 gap-1">
                  <Text class="text-foreground">{t("calibration-height-feet")}</Text>
                  <NumberInput value={imperial().feet} min={0} max={8} step={1} accessibilityLabel={t("calibration-height-feet")} disabled={action.busy() || !!phase()} onChange={(event) => setFeet(event.value)} />
                </View>
                <View class="min-w-28 flex-1 gap-1">
                  <Text class="text-foreground">{t("calibration-height-inches")}</Text>
                  <NumberInput value={imperial().inches} min={0} max={11.9} step={0.1} accessibilityLabel={t("calibration-height-inches")} disabled={action.busy() || !!phase()} onChange={(event) => setInches(event.value)} />
                </View>
              </View>
            )}
          </If>
        }>
          {(metric) => (
            <View class="gap-1">
              <Text class="text-foreground">{t("calibration-height-cm")}</Text>
              <NumberInput value={metric().cm} min={97} max={256} step={0.1} accessibilityLabel={t("calibration-height-cm")} disabled={action.busy() || !!phase()} onChange={(event) => draft.set({ unit: "metric", cm: event.value })} />
            </View>
          )}
        </If>
        <If when={draft() && !validHeight()}>
          <Text class="text-sm text-destructive">{t("onboarding-user_height-error_bounds")}</Text>
        </If>
        <If when={!props.onApplyHeight}>
          <Text class="text-sm text-muted-foreground">{t("calibration-height-unavailable")}</Text>
        </If>
        <View class="flex-row flex-wrap gap-2">
          <Button
            testID="apply-scaled-height"
            label={props.alonePage ? t("calibration-height-apply") : t("onboarding-user_height-next_step")}
            variant={draft() ? "primary" : "secondary"}
            disabled={!props.onApplyHeight || !draft() || !validHeight() || !!phase()}
            busy={action.busy()}
            onPress={() => { void applyHeight(); }}
          />
          <If when={status() === "Done" && !draft()}>
            <Button label={props.alonePage ? t("onboarding-automatic_mounting-return-home") : t("onboarding-continue")} onPress={() => goNext(props, "/onboarding/quiz/usage")} />
          </If>
        </View>
      </Card>
      <CalibrationError message={action.error()} />
      <If when={props.skeletonSlot}>
        <Card>
          <Text role="header" class="font-semibold text-card-foreground">{t("sidebar-skeleton")}</Text>
          <View class="min-h-52">{props.skeletonSlot}</View>
        </Card>
      </If>
      <View class="flex-row flex-wrap gap-2">
        <Button variant="ghost" icon="arrow-left" label={t("onboarding-previous_step")} onPress={() => goBack(props, props.alonePage ? "/" : "/onboarding/mounting/choose")} />
        <Button label={t("onboarding-user_height-manual-proportions")} onPress={() => props.router.navigate("/onboarding/body-proportions/manual")} />
        <Button label="AutoBone" onPress={() => props.router.navigate("/onboarding/body-proportions/auto")} />
      </View>
    </CalibrationLayout>
  );
}
