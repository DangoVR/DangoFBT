import { computed, Text, View } from "nsh";
import { RemoteReceivers } from "./RemoteReceivers";
import { AppSettings } from "nsh/mobile";
import { getPlatformCapabilities } from "../../lib/platformCapabilities";
import { Button, Card, Icon, IconButton, RichLocalizedText, Select, Switch, Tooltip, type IconName } from "../../ui";
import {
  createSettingsForm,
  SettingNumber,
  SettingResetButton,
  SettingSelect,
  SettingSwitch,
  SettingsAdvancedBox,
  SettingsError,
  SettingsField,
  SettingsGroup,
  SettingsSectionDivider,
  type SettingsForm,
  type SettingsFormProps,
} from "./SettingsControls";

export function TrackingSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  const t = props.store.t;
  return (
    <View class="gap-5 pb-6">
      <SettingsGroup title={t("settings-general-tracker_mechanics-filtering")} description={t("settings-tracking-filtering-description")}>
        <SettingNumber
          form={form} name="smoothingStrength" format="percent" defaultValue={0.15}
          label={t("settings-general-tracker_mechanics-filtering-smoothing-strength")}
          description={t("settings-general-tracker_mechanics-filtering-smoothing-strength-description")}
          min={0} max={1} step={0.05}
        />
        <SettingSwitch
          form={form} name="adaptiveSmoothing" defaultValue={true}
          label={t("settings-general-tracker_mechanics-filtering-adaptive_smoothing")}
          description={t("settings-general-tracker_mechanics-filtering-adaptive_smoothing-description")}
          disabled={(form.value("smoothingStrength") ?? 0.15) <= 0}
        />
        <SettingNumber
          form={form} name="predictionStrength" format="percent" defaultValue={0.2}
          label={t("settings-general-tracker_mechanics-filtering-prediction-strength")}
          description={t("settings-general-tracker_mechanics-filtering-prediction-strength-description")}
          min={0} max={1} step={0.05}
        />
      </SettingsGroup>
      <SettingsGroup title={t("settings-general-fk_settings-leg_fk")}>
        <SettingNumber
          form={form} name="kneeSeparationDeg" format="signedDegrees" defaultValue={0}
          label={t("settings-general-fk_settings-knee_separation")}
          description={t("settings-general-fk_settings-knee_separation-description")}
          min={-10} max={10} step={2}
        />
        <SettingSwitch
          form={form} name="skatingCorrection" defaultValue={true}
          label={t("settings-general-fk_settings-leg_tweak-skating_correction")}
          description={t("settings-general-fk_settings-leg_tweak-skating_correction-description")}
        />
        <SettingNumber
          form={form} name="skatingCorrectionStrength" format="percent" defaultValue={0.5}
          label={t("settings-general-fk_settings-leg_tweak-skating_correction-amount")}
          description={t("settings-general-fk_settings-leg_tweak-skating_correction-amount-description")}
          min={0.05} max={1} step={0.05}
          disabled={!form.value("skatingCorrection")}
        />
        <SettingSwitch
          form={form} name="floorClip" defaultValue={true}
          label={t("settings-general-fk_settings-leg_tweak-floor_clip")}
          description={t("settings-general-fk_settings-leg_tweak-floor_clip-description")}
        />
        <SettingSwitch
          form={form} name="footPlant" defaultValue={true}
          label={t("settings-general-fk_settings-leg_tweak-foot_plant")}
          description={t("settings-general-fk_settings-leg_tweak-foot_plant-description")}
        />
        <SettingSwitch
          form={form} name="toeSnap" defaultValue={true}
          label={t("settings-general-fk_settings-leg_tweak-toe_snap")}
          description={t("settings-general-fk_settings-leg_tweak-toe_snap-description")}
        />
      </SettingsGroup>
      <SettingsGroup title={t("settings-general-fk_settings-position_group")}>
        <SettingSwitch
          form={form} name="useTrackerPositions" defaultValue={true}
          label={t("settings-general-fk_settings-ik")}
          description={t("settings-general-fk_settings-ik-use_position-description")}
        />
        <SettingSwitch
          form={form} name="mocapMode" defaultValue={false}
          label={t("settings-general-fk_settings-self_localization-title")}
          description={t("settings-general-fk_settings-self_localization-description")}
        />
      </SettingsGroup>
      <SettingsAdvancedBox title={t("settings-advanced_section")}>
        <SettingsGroup title={t("settings-general-fk_settings-constraints_group")}>
          <SettingSwitch
            form={form} name="enforceConstraints" defaultValue={true}
            label={t("settings-general-fk_settings-enforce_joint_constraints")}
            description={t("settings-general-fk_settings-enforce_joint_constraints-enforce_constraints-description")}
          />
          <View class={`gap-2.5 border-t border-border px-3 py-3 sm:gap-3 sm:px-4 sm:py-3.5 ${!(form.value("enforceConstraints") ?? true) ? "opacity-65" : ""}`}>
            <View class="min-w-0 gap-1">
              <View class="flex-row items-center justify-between gap-2 sm:justify-start">
                <Text class="min-w-0 flex-1 sm:flex-initial text-(length:--type-sm) font-semibold text-foreground">{t("settings-general-fk_settings-constraint_mode")}</Text>
                <SettingResetButton
                  modified={(form.value("enforceConstraints") ?? true) && (form.value("constraintMode") ?? "anatomical") !== "anatomical"}
                  disabled={!(form.value("enforceConstraints") ?? true) || form.disabled("constraintMode")}
                  label={form.resetLabel()}
                  onReset={() => form.set("constraintMode", "anatomical")}
                />
              </View>
              <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">{t("settings-general-fk_settings-constraint_mode-description")}</Text>
            </View>
            <View class="flex-col gap-2 sm:flex-row sm:gap-3">
              <RadioCard
                title={t("settings-general-fk_settings-constraint_mode-anatomical")}
                description={t("settings-general-fk_settings-constraint_mode-anatomical-description")}
                selected={(form.value("constraintMode") ?? "anatomical") === "anatomical"}
                disabled={!(form.value("enforceConstraints") ?? true) || form.disabled("constraintMode")}
                onSelect={() => form.set("constraintMode", "anatomical")}
              />
              <RadioCard
                title={t("settings-general-fk_settings-constraint_mode-classic")}
                description={t("settings-general-fk_settings-constraint_mode-classic-description")}
                selected={(form.value("constraintMode") ?? "anatomical") === "classic"}
                disabled={!(form.value("enforceConstraints") ?? true) || form.disabled("constraintMode")}
                onSelect={() => form.set("constraintMode", "classic")}
              />
            </View>
          </View>
        </SettingsGroup>
        <SettingsGroup
          title={t("settings-general-fk_settings-skeleton_settings-ratios")}
          description={t("settings-general-fk_settings-skeleton_settings-ratios-description")}
        >
          <SettingNumber
            form={form} name="imputeSpineFromUpperToLower" format="percent" defaultValue={0.5}
            label={t("settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower")}
            description={t("settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower-description")}
            min={0} max={1} step={0.05}
          />
          <SettingNumber
            form={form} name="spineCurvature" format="percent" defaultValue={0.75}
            label={t("settings-general-fk_settings-skeleton_settings-spine_curvature")}
            description={t("settings-general-fk_settings-skeleton_settings-spine_curvature-description")}
            min={0} max={1} step={0.05}
          />
          <SettingNumber
            form={form} name="interpolateUpperLegsTwistWithLowerLegs" format="percent" defaultValue={0.85}
            label={t("settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs")}
            description={t("settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs-description")}
            min={0} max={1} step={0.05}
          />
        </SettingsGroup>
        <SettingsGroup
          title={t("settings-general-fk_settings-knee_alignment")}
          description={t("settings-general-fk_settings-knee_alignment-description")}
        >
          <SettingNumber
            form={form} name="kneeValgusStandingLeftDeg" format="signedDegrees" defaultValue={0}
            label={t("settings-general-fk_settings-knee_alignment-standing_left")}
            description={t("settings-general-fk_settings-knee_alignment-standing_left-description")}
            min={-20} max={20} step={2}
          />
          <SettingNumber
            form={form} name="kneeValgusStandingRightDeg" format="signedDegrees" defaultValue={0}
            label={t("settings-general-fk_settings-knee_alignment-standing_right")}
            description={t("settings-general-fk_settings-knee_alignment-standing_right-description")}
            min={-20} max={20} step={2}
          />
          <SettingNumber
            form={form} name="kneeValgusBentLeftDeg" format="signedDegrees" defaultValue={0}
            label={t("settings-general-fk_settings-knee_alignment-bent_left")}
            description={t("settings-general-fk_settings-knee_alignment-bent_left-description")}
            min={-20} max={20} step={2}
          />
          <SettingNumber
            form={form} name="kneeValgusBentRightDeg" format="signedDegrees" defaultValue={0}
            label={t("settings-general-fk_settings-knee_alignment-bent_right")}
            description={t("settings-general-fk_settings-knee_alignment-bent_right-description")}
            min={-20} max={20} step={2}
          />
        </SettingsGroup>
      </SettingsAdvancedBox>
      <SettingsError message={form.error()} />
    </View>
  );
}

export function TrackersSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  const t = props.store.t;
  const capabilities = getPlatformCapabilities();
  const openDriverSettings = () => {
    void form.run(async () => {
      if (!(await AppSettings.open()).opened) throw new Error(form.unavailableLabel());
    });
  };
  return (
    <View class="gap-5 pb-6">
      <If when={capabilities.os === "ios" && capabilities.isMobile}>
        <SettingsGroup>
          <SettingsField label={t("settings-ipad-hid-title")} description={t("settings-ipad-hid-description")}>
            <Button
              testID="ipad-hid-open-settings"
              size="sm"
              variant="secondary"
              label={t("settings-keybinds-open-system-settings-button")}
              disabled={form.pending()}
              onPress={openDriverSettings}
            />
          </SettingsField>
        </SettingsGroup>
      </If>
      <If when={props.store.hidForward}>
        {(controller) => <RemoteReceivers controller={controller()} t={t} android={capabilities.isAndroid} />}
      </If>
      <SettingsGroup title={t("settings-general-tracker_mechanics-magnetometer_group")}>
        <SettingSwitch
          form={form}
          name="magnetometer"
          defaultValue={false}
          label={t("settings-general-tracker_mechanics-use_mag_on_all_trackers")}
          description={(
            <RichLocalizedText
              class="text-muted-foreground"
              spans={props.store.tRich("settings-general-tracker_mechanics-use_mag_on_all_trackers-description")}
            />
          )}
        />
      </SettingsGroup>
      <SettingsAdvancedBox title={t("settings-advanced_section")}>
        <SettingsGroup title={t("settings-general-tracker_mechanics-connection_group")}>
          <SettingNumber
            form={form} name="disconnectDelaySeconds" defaultValue={15}
            label={t("settings-value-seconds", { label: t("settings-general-tracker_mechanics-timeout_delay") })}
            description={t("settings-general-tracker_mechanics-timeout_delay-description")}
            min={0} max={3600}
          />
          <SettingSwitch
            form={form}
            name="trackersOverUsb"
            defaultValue={false}
            label={t("settings-general-tracker_mechanics-trackers_over_usb")}
            description={(
              <RichLocalizedText
                class="text-muted-foreground"
                spans={props.store.tRich("settings-general-tracker_mechanics-trackers_over_usb-description")}
              />
            )}
          />
        </SettingsGroup>
      </SettingsAdvancedBox>
      <SettingsError message={form.error()} />
    </View>
  );
}

const TAP_BODY_PARTS = [
  "UPPER_CHEST",
  "LOWER_CHEST",
  "HIP",
  "LEFT_UPPER_ARM",
  "RIGHT_UPPER_ARM",
  "LEFT_UPPER_LEG",
  "RIGHT_UPPER_LEG",
  "LEFT_LOWER_LEG",
  "RIGHT_LOWER_LEG",
  "LEFT_FOOT",
  "RIGHT_FOOT",
] as const;

const TAP_METHODS = ["BOTH", "TAP", "BUTTON"] as const;

function RadioCard(props: {
  testID?: string;
  title: string;
  description: string;
  warning?: string;
  selected: boolean;
  disabled?: boolean;
  onSelect: () => void;
}) {
  return (
    <Button
      testID={props.testID}
      variant="ghost"
      size="sm"
      disabled={props.disabled}
      selected={props.selected}
      onPress={props.onSelect}
      class={`h-auto w-full flex-col items-start justify-start gap-1.5 rounded-xl border p-3 text-start sm:flex-1 sm:p-3.5 ${
        props.selected
          ? "border-primary bg-primary/15"
          : "border-border bg-secondary/40 hover:bg-secondary/70"
      }`}
    >
      <View class="flex-row items-center gap-2">
        <View
          class={`size-4 shrink-0 items-center justify-center rounded-full border-2 ${
            props.selected ? "border-primary" : "border-muted-foreground"
          }`}
        >
          <If when={props.selected}>
            <View class="size-2 rounded-full bg-primary" />
          </If>
        </View>
        <Text class="min-w-0 flex-1 text-(length:--type-sm) font-semibold leading-tight text-foreground">{props.title}</Text>
      </View>
      <Text class="min-w-0 ps-6 text-(length:--type-xs) leading-relaxed text-muted-foreground">{props.description}</Text>
      <If when={props.warning}>
        {(warning) => <Text class="min-w-0 ps-6 text-(length:--type-xs) text-warning-text">{warning()}</Text>}
      </If>
    </Button>
  );
}

function StepperControl(props: {
  value: number;
  min: number;
  max: number;
  step: number;
  label: string;
  disabled?: boolean;
  onChange: (next: number) => void;
}) {
  const clamp = (v: number) => Math.min(props.max, Math.max(props.min, Number(v.toFixed(2))));
  return (
    <View class={`h-8 flex-row items-center justify-between rounded-lg border border-border bg-secondary/60 px-1 ${props.disabled ? "opacity-50" : ""}`}>
      <IconButton
        size="sm"
        icon="minus"
        accessibilityLabel={`Decrease ${props.label}`}
        disabled={props.disabled || props.value <= props.min}
        onPress={() => props.onChange(clamp(props.value - props.step))}
      />
      <Text class="px-1.5 text-(length:--type-xs) font-medium leading-none tabular-nums text-foreground">{props.label}</Text>
      <IconButton
        size="sm"
        icon="plus"
        accessibilityLabel={`Increase ${props.label}`}
        disabled={props.disabled || props.value >= props.max}
        onPress={() => props.onChange(clamp(props.value + props.step))}
      />
    </View>
  );
}

interface ActionRowSpec {
  readonly id: "yawReset" | "fullReset" | "mountingReset";
  readonly icon: IconName;
  readonly enabledKey: "tapYawReset" | "tapFullReset" | "tapMountingReset";
  readonly bodyPartKey: "tapYawResetBodyPart" | "tapFullResetBodyPart" | "tapMountingResetBodyPart";
  readonly methodKey: "tapYawResetMethod" | "tapFullResetMethod" | "tapMountingResetMethod";
  readonly tapsKey: "tapYawResetTaps" | "tapFullResetTaps" | "tapMountingResetTaps";
  readonly delayKey: "yawResetDelaySeconds" | "fullResetDelaySeconds" | "mountingResetDelaySeconds";
  readonly defaults: {
    readonly enabled: boolean;
    readonly bodyPart: string;
    readonly method: "BOTH" | "TAP" | "BUTTON";
    readonly taps: number;
    readonly delay: number;
  };
}

const ACTION_ROWS: readonly ActionRowSpec[] = [
  {
    id: "yawReset",
    icon: "reset",
    enabledKey: "tapYawReset",
    bodyPartKey: "tapYawResetBodyPart",
    methodKey: "tapYawResetMethod",
    tapsKey: "tapYawResetTaps",
    delayKey: "yawResetDelaySeconds",
    defaults: { enabled: true, bodyPart: "UPPER_CHEST", method: "BOTH", taps: 2, delay: 0.2 },
  },
  {
    id: "fullReset",
    icon: "activity",
    enabledKey: "tapFullReset",
    bodyPartKey: "tapFullResetBodyPart",
    methodKey: "tapFullResetMethod",
    tapsKey: "tapFullResetTaps",
    delayKey: "fullResetDelaySeconds",
    defaults: { enabled: true, bodyPart: "LEFT_UPPER_LEG", method: "BOTH", taps: 3, delay: 1.4 },
  },
  {
    id: "mountingReset",
    icon: "sliders",
    enabledKey: "tapMountingReset",
    bodyPartKey: "tapMountingResetBodyPart",
    methodKey: "tapMountingResetMethod",
    tapsKey: "tapMountingResetTaps",
    delayKey: "mountingResetDelaySeconds",
    defaults: { enabled: true, bodyPart: "RIGHT_UPPER_LEG", method: "BOTH", taps: 3, delay: 1.0 },
  },
];

function TrackerActionRow(props: {
  form: SettingsForm;
  spec: ActionRowSpec;
  t: SettingsFormProps["store"]["t"];
  bodyPartItems: { value: string; title: string }[];
  methodItems: { value: string; title: string }[];
  divider: boolean;
}) {
  const s = props.spec;
  const enabled = () => props.form.value(s.enabledKey) ?? s.defaults.enabled;
  const bodyPart = () => props.form.value(s.bodyPartKey) ?? s.defaults.bodyPart;
  const method = () => props.form.value(s.methodKey) ?? s.defaults.method;
  const taps = () => Math.round(props.form.value(s.tapsKey) ?? s.defaults.taps);
  const delay = () => Number((props.form.value(s.delayKey) ?? s.defaults.delay).toFixed(2));
  const modified = () =>
    enabled() !== s.defaults.enabled
    || bodyPart() !== s.defaults.bodyPart
    || method() !== s.defaults.method
    || taps() !== s.defaults.taps
    || Math.abs(delay() - s.defaults.delay) > 0.01;

  const resetRow = () => {
    props.form.set(s.enabledKey, s.defaults.enabled);
    props.form.set(s.bodyPartKey, s.defaults.bodyPart);
    props.form.set(s.methodKey, s.defaults.method);
    props.form.set(s.tapsKey, s.defaults.taps);
    props.form.set(s.delayKey, s.defaults.delay);
  };

  return (
    <View class={`flex-row flex-wrap items-center gap-2 py-3 ${props.divider ? "border-t border-border" : ""}`}>
      <View class="w-full min-w-0 flex-row items-center gap-2 sm:w-auto sm:min-w-60 sm:flex-1">
        <Switch
          size="sm"
          accessibilityLabel={props.t(`settings-general-gesture_control-${s.id}-name`)}
          checked={enabled()}
          disabled={props.form.disabled(s.enabledKey)}
          onChange={(event) => props.form.set(s.enabledKey, event.checked)}
        />
        <Icon name={s.icon} size={15} tone="foreground" />
        <Text class="min-w-0 flex-1 truncate text-(length:--type-sm) font-semibold text-foreground">
          {props.t(`settings-general-gesture_control-${s.id}-name`)}
        </Text>
        <SettingResetButton
          modified={modified()}
          disabled={props.form.disabled(s.enabledKey)}
          label={props.form.resetLabel()}
          onReset={resetRow}
        />
      </View>
      <View class={`min-w-36 flex-1 sm:w-44 sm:flex-none sm:shrink-0 ${!enabled() ? "opacity-50" : ""}`}>
        <Select
          size="sm"
          accessibilityLabel={props.t("settings-general-gesture_control-column-tracker")}
          items={props.bodyPartItems}
          value={bodyPart()}
          disabled={!enabled() || props.form.disabled(s.bodyPartKey)}
          onChange={({ value }) => { if (value) props.form.set(s.bodyPartKey, value); }}
        />
      </View>
      <View class={`min-w-28 flex-1 sm:w-28 sm:flex-none sm:shrink-0 ${!enabled() ? "opacity-50" : ""}`}>
        <Select
          size="sm"
          accessibilityLabel={props.t("settings-general-gesture_control-column-method")}
          items={props.methodItems}
          value={method()}
          disabled={!enabled() || props.form.disabled(s.methodKey)}
          onChange={({ value }) => {
            if (value === "BOTH" || value === "TAP" || value === "BUTTON") {
              props.form.set(s.methodKey, value);
            }
          }}
        />
      </View>
      <View class="min-w-32 flex-1 sm:w-32 sm:flex-none sm:shrink-0">
        <StepperControl
          value={taps()}
          min={2}
          max={10}
          step={1}
          label={props.t("settings-general-gesture_control-taps", { amount: taps() })}
          disabled={!enabled() || method() === "BUTTON" || props.form.disabled(s.tapsKey)}
          onChange={(next) => props.form.set(s.tapsKey, Math.round(next))}
        />
      </View>
      <View class="min-w-28 flex-1 sm:w-28 sm:flex-none sm:shrink-0">
        <StepperControl
          value={delay()}
          min={0}
          max={3}
          step={0.2}
          label={`${delay()}s`}
          disabled={!enabled() || props.form.disabled(s.delayKey)}
          onChange={(next) => props.form.set(s.delayKey, next)}
        />
      </View>
    </View>
  );
}

export function ResetsSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  const t = props.store.t;
  const mountingMethod = () => form.value("mountingMethod") ?? "unknown";
  const stepAlgorithm = () => form.value("stepMountingAlgorithm") ?? "enhanced";
  const stepMounting = () => mountingMethod() === "step";
  const armsMode = () => form.value("armsMountingResetMode") ?? "back";
  const poseMounting = () => mountingMethod() === "pose";
  const threshold = () => Math.round(form.value("tapTrackerThreshold") ?? 1);
  const seconds = (labelKey: string) => t("settings-value-seconds", { label: t(labelKey) });

  const bodyPartItems = computed(() =>
    TAP_BODY_PARTS.map((code) => ({ value: code, title: t(`body_part-${code}`) })),
  );
  const methodItems = computed(() =>
    TAP_METHODS.map((code) => ({ value: code, title: t(`settings-general-gesture_control-${code}`) })),
  );

  return (
    <View class="gap-5 pb-6">
      <Card class="gap-3.5 p-3 sm:gap-4 sm:p-4">
        <View class="gap-2.5 sm:gap-3">
          <View class="min-w-0 gap-1">
            <View class="flex-row items-center justify-between gap-2 sm:justify-start">
              <Text class="min-w-0 flex-1 sm:flex-initial text-(length:--type-sm) font-semibold text-foreground">{t("settings-general-mounting_method")}</Text>
              <SettingResetButton
                modified={mountingMethod() !== "unknown"}
                disabled={form.disabled("mountingMethod")}
                label={form.resetLabel()}
                onReset={() => form.set("mountingMethod", "unknown")}
              />
            </View>
            <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">{t("settings-general-mounting_method-description")}</Text>
          </View>
          <View class="flex-col gap-2 sm:flex-row sm:gap-3">
            <RadioCard
              testID="mounting-method-step"
              title={t("mounting_method-step")}
              description={`${t("mounting_method-step-description")} ${t("calibration-mounting-blocker-positional_head")}`}
              selected={mountingMethod() === "step"}
              disabled={form.disabled("mountingMethod")}
              onSelect={() => form.set("mountingMethod", "step")}
            />
            <RadioCard
              title={t("mounting_method-pose")}
              description={t("mounting_method-pose-description")}
              selected={mountingMethod() === "pose"}
              disabled={form.disabled("mountingMethod")}
              onSelect={() => form.set("mountingMethod", "pose")}
            />
            <RadioCard
              title={t("mounting_method-manual")}
              description={t("mounting_method-manual-description")}
              selected={mountingMethod() === "manual"}
              disabled={form.disabled("mountingMethod")}
              onSelect={() => form.set("mountingMethod", "manual")}
            />
          </View>
        </View>

        <View class={`gap-2.5 border-t border-border pt-3.5 sm:gap-3 sm:pt-4 sm:ps-4 ${!stepMounting() ? "opacity-65" : ""}`}>
          <View class="min-w-0 gap-1">
            <View class="flex-row items-center justify-between gap-2 sm:justify-start">
              <Text class="min-w-0 flex-1 sm:flex-initial text-(length:--type-sm) font-semibold text-foreground">{t("settings-general-step_mounting_algorithm")}</Text>
              <SettingResetButton
                modified={stepMounting() && stepAlgorithm() !== "enhanced"}
                disabled={!stepMounting() || form.disabled("stepMountingAlgorithm")}
                label={`${t("settings-general-step_mounting_algorithm")}: ${form.resetLabel()}`}
                onReset={() => form.set("stepMountingAlgorithm", "enhanced")}
              />
            </View>
            <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">{t("settings-general-step_mounting_algorithm-description")}</Text>
          </View>
          <View class="flex-col gap-2 sm:flex-row sm:gap-3">
            <RadioCard
              testID="step-mounting-enhanced"
              title={t("settings-general-step_mounting_algorithm-enhanced")}
              description={t("settings-general-step_mounting_algorithm-enhanced-description")}
              selected={stepAlgorithm() === "enhanced"}
              disabled={!stepMounting() || form.disabled("stepMountingAlgorithm")}
              onSelect={() => form.set("stepMountingAlgorithm", "enhanced")}
            />
            <RadioCard
              testID="step-mounting-quick"
              title={t("settings-general-step_mounting_algorithm-quick")}
              description={t("settings-general-step_mounting_algorithm-quick-description")}
              warning={t("settings-general-step_mounting_algorithm-quick-warning")}
              selected={stepAlgorithm() === "quick"}
              disabled={!stepMounting() || form.disabled("stepMountingAlgorithm")}
              onSelect={() => form.set("stepMountingAlgorithm", "quick")}
            />
            <RadioCard
              testID="step-mounting-classic"
              title={t("settings-general-step_mounting_algorithm-classic")}
              description={t("settings-general-step_mounting_algorithm-classic-description")}
              selected={stepAlgorithm() === "classic"}
              disabled={!stepMounting() || form.disabled("stepMountingAlgorithm")}
              onSelect={() => form.set("stepMountingAlgorithm", "classic")}
            />
          </View>
        </View>

        <View class={`gap-3.5 border-t border-border pt-3.5 sm:gap-4 sm:pt-4 sm:ps-4 ${!poseMounting() ? "opacity-65" : ""}`}>
          <View class="gap-2.5 sm:gap-3">
            <View class="min-w-0 gap-1">
              <View class="flex-row items-center justify-between gap-2 sm:justify-start">
                <Text class="min-w-0 flex-1 sm:flex-initial text-(length:--type-sm) font-semibold text-foreground">{t("settings-general-fk_settings-arms_mounting_reset_mode")}</Text>
                <SettingResetButton
                  modified={poseMounting() && armsMode() !== "back"}
                  disabled={!poseMounting() || form.disabled("armsMountingResetMode")}
                  label={form.resetLabel()}
                  onReset={() => form.set("armsMountingResetMode", "back")}
                />
              </View>
              <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">{t("settings-general-fk_settings-arms_mounting_reset_mode-description")}</Text>
            </View>
            <View class="flex-col gap-2 sm:flex-row sm:gap-3">
              <RadioCard
                title={t("settings-general-fk_settings-arms_mounting_reset_mode-back")}
                description={t("settings-general-fk_settings-arms_mounting_reset_mode-back-description")}
                selected={armsMode() === "back"}
                disabled={!poseMounting() || form.disabled("armsMountingResetMode")}
                onSelect={() => form.set("armsMountingResetMode", "back")}
              />
              <RadioCard
                title={t("settings-general-fk_settings-arms_mounting_reset_mode-forward")}
                description={t("settings-general-fk_settings-arms_mounting_reset_mode-forward-description")}
                selected={armsMode() === "forward"}
                disabled={!poseMounting() || form.disabled("armsMountingResetMode")}
                onSelect={() => form.set("armsMountingResetMode", "forward")}
              />
              <RadioCard
                title={t("settings-general-fk_settings-arms_mounting_reset_mode-t_pose")}
                description={t("settings-general-fk_settings-arms_mounting_reset_mode-t_pose-description")}
                selected={armsMode() === "side"}
                disabled={!poseMounting() || form.disabled("armsMountingResetMode")}
                onSelect={() => form.set("armsMountingResetMode", "side")}
              />
            </View>
          </View>
          <SettingSwitch
            form={form}
            name="resetMountingFeet"
            defaultValue={false}
            label={t("settings-general-fk_settings-leg_fk-reset_mounting_feet-v1")}
            description={t("settings-general-fk_settings-leg_fk-reset_mounting_feet-description-v1")}
            disabled={!poseMounting()}
          />
          <SettingNumber
            form={form}
            name="mountingFootYawDeg"
            format="degrees"
            defaultValue={0}
            label={t("settings-general-fk_settings-leg_fk-mounting_foot_yaw")}
            description={t("settings-general-fk_settings-leg_fk-mounting_foot_yaw-description")}
            min={0}
            max={30}
            step={2}
            disabled={!poseMounting()}
          />
        </View>
      </Card>

      <SettingsSectionDivider title={t("settings-general-gesture_control-subtitle")} />
      <Text class="text-(length:--type-xs) text-muted-foreground">{t("settings-general-gesture_control-description")}</Text>
      <Card class="gap-0 py-1">
        <View class="hidden flex-row flex-wrap items-center gap-2 border-b border-border py-2.5 sm:flex">
          <Text class="min-w-60 flex-1 ps-9 text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">
            {t("settings-general-gesture_control-column-action")}
          </Text>
          <Text class="w-44 shrink-0 text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">
            {t("settings-general-gesture_control-column-tracker")}
          </Text>
          <Text class="w-28 shrink-0 text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">
            {t("settings-general-gesture_control-column-method")}
          </Text>
          <Text class="w-32 shrink-0 text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">
            {t("settings-general-gesture_control-column-taps")}
          </Text>
          <Text class="w-28 shrink-0 text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">
            {t("settings-general-gesture_control-column-delay")}
          </Text>
        </View>
        <Each of={ACTION_ROWS} key={(row) => row.id}>
          {(row, idx) => (
            <TrackerActionRow
              form={form}
              spec={row()}
              t={t}
              bodyPartItems={bodyPartItems()}
              methodItems={methodItems()}
              divider={idx() > 0}
            />
          )}
        </Each>
      </Card>

      <Card class="gap-2 p-3 sm:p-4">
        <View class="flex-col gap-2.5 sm:flex-row sm:items-center sm:justify-between sm:gap-3">
          <View class="min-w-0 flex-1 gap-1">
            <View class="flex-row items-center justify-between gap-2 sm:justify-start">
              <Text class="min-w-0 flex-1 sm:flex-initial text-(length:--type-sm) font-semibold text-foreground">{t("settings-general-gesture_control-tapsTrackersOverThreshold")}</Text>
              <SettingResetButton
                modified={threshold() !== 1}
                disabled={form.disabled("tapTrackerThreshold")}
                label={form.resetLabel()}
                onReset={() => form.set("tapTrackerThreshold", 1)}
              />
            </View>
            <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">{t("settings-general-gesture_control-numberTrackersOverThreshold-description")}</Text>
          </View>
          <View class="w-full sm:w-40 sm:shrink-0">
            <StepperControl
              value={threshold()}
              min={1}
              max={20}
              step={1}
              label={t("settings-general-gesture_control-trackers", { amount: threshold() })}
              disabled={form.disabled("tapTrackerThreshold")}
              onChange={(next) => form.set("tapTrackerThreshold", Math.round(next))}
            />
          </View>
        </View>
      </Card>

      <SettingsGroup title={t("settings-general-fk_settings-reset_behaviour_group")}>
        <SettingNumber
          form={form}
          name="yawResetSmoothSeconds"
          defaultValue={0}
          label={seconds("settings-general-tracker_mechanics-yaw-reset-smooth-time")}
          description={t("settings-general-tracker_mechanics-yaw-reset-smooth-time-description")}
          min={0}
          max={1}
          step={0.05}
        />
        <SettingSwitch
          form={form}
          name="resetHmdAttitude"
          defaultValue={false}
          label={t("settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude")}
          description={t("settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude-description")}
        />
        <SettingSwitch
          form={form}
          name="saveMountingReset"
          defaultValue={false}
          label={t("settings-general-tracker_mechanics-save_mounting_reset")}
        />
        <SettingSwitch
          form={form}
          name="autoLyingYawReset"
          defaultValue={true}
          label={t("settings-general-fk_settings-reset_settings-auto_lying_yaw_reset")}
          description={t("settings-general-fk_settings-reset_settings-auto_lying_yaw_reset-description")}
        />
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}
