import { computed, View } from "nsh";
import { createSettingsForm, SettingNumber, SettingSelect, SettingSwitch, SettingsError, SettingsGroup, type SettingsFormProps } from "./SettingsControls";

export function TrackingSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  const t = props.store.t;
  return (
    <View class="gap-4">
      <SettingsGroup title={t("settings-general-tracker_mechanics-filtering")} description={t("settings-tracking-filtering-description")}>
        <SettingNumber form={form} name="smoothingStrength" label={t("settings-general-tracker_mechanics-filtering-smoothing-strength")} min={0} max={1} step={0.05} />
        <SettingNumber form={form} name="predictionStrength" label={t("settings-general-tracker_mechanics-filtering-prediction-strength")} min={0} max={1} step={0.05} />
      </SettingsGroup>
      <SettingsGroup title={t("settings-general-fk_settings-leg_fk")}>
        <SettingSwitch form={form} name="skatingCorrection" label={t("settings-general-fk_settings-leg_tweak-skating_correction")} />
        <SettingNumber form={form} name="skatingCorrectionStrength" label={t("settings-general-fk_settings-leg_tweak-skating_correction-amount")} min={0.05} max={1} step={0.05}
          disabled={!form.value("skatingCorrection")} />
        <SettingSwitch form={form} name="floorClip" label={t("settings-general-fk_settings-leg_tweak-floor_clip")} />
        <SettingSwitch form={form} name="footPlant" label={t("settings-general-fk_settings-leg_tweak-foot_plant")} />
        <SettingSwitch form={form} name="toeSnap" label={t("settings-general-fk_settings-leg_tweak-toe_snap")} />
      </SettingsGroup>
      <SettingsGroup title={t("settings-tracking-position_constraints")}>
        <SettingSwitch form={form} name="useTrackerPositions" label={t("settings-general-fk_settings-ik")} />
        <SettingSwitch form={form} name="mocapMode" label={t("settings-general-fk_settings-self_localization-title")} />
        <SettingSwitch form={form} name="enforceConstraints" label={t("settings-general-fk_settings-enforce_joint_constraints")} />
      </SettingsGroup>
      <SettingsGroup title={t("settings-general-fk_settings-skeleton_settings-ratios")}>
        <SettingNumber form={form} name="imputeSpineFromUpperToLower" label={t("settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower")} min={0} max={1} step={0.05} />
        <SettingNumber form={form} name="spineCurvature" label={t("settings-general-fk_settings-skeleton_settings-spine_curvature")} min={0} max={1} step={0.05} />
        <SettingNumber form={form} name="interpolateUpperLegsTwistWithLowerLegs" label={t("settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs")} min={0} max={1} step={0.05} />
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}

export function TrackersSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  const t = props.store.t;
  const calibrationModes = computed(() => [
    { value: "automatic", title: t("settings-osc-vrchat-status-network-mode-auto") },
    { value: "manual", title: t("settings-osc-vrchat-status-network-mode-manual") },
  ] as const);
  return (
    <View class="gap-4">
      <SettingsGroup title={t("settings-trackers-calibration_group")}>
        <SettingSwitch form={form} name="magnetometer" label={t("settings-general-tracker_mechanics-use_mag_on_all_trackers")} />
        <SettingSwitch form={form} name="driftCompensation" label={t("settings-trackers-drift_compensation")} />
        <SettingSelect form={form} name="calibrationMode" label={t("settings-trackers-calibration_mode")} items={calibrationModes()} />
      </SettingsGroup>
      <SettingsGroup title={t("settings-general-tracker_mechanics-connection_group")}>
        <SettingNumber form={form} name="disconnectDelaySeconds" label={t("settings-value-seconds", { label: t("settings-general-tracker_mechanics-timeout_delay") })} min={0} max={3600} />
        <SettingSwitch form={form} name="trackersOverUsb" label={t("settings-general-tracker_mechanics-trackers_over_usb")} />
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}

export function ResetsSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  const poseMounting = () => form.value("mountingMethod") === "pose";
  const t = props.store.t;
  const mountingMethods = computed(() => [
    { value: "pose", title: t("mounting_method-pose") },
    { value: "step", title: t("mounting_method-step") },
  ] as const);
  const armPoses = computed(() => [
    { value: "back", title: t("settings-general-fk_settings-arms_mounting_reset_mode-back") },
    { value: "forward", title: t("settings-general-fk_settings-arms_mounting_reset_mode-forward") },
    { value: "side", title: t("settings-general-fk_settings-arms_mounting_reset_mode-t_pose") },
  ] as const);
  const seconds = (labelKey: string) => t("settings-value-seconds", { label: t(labelKey) });
  return (
    <View class="gap-4">
      <SettingsGroup title={t("settings-resets-delays")} description={t("settings-resets-delays-description")}>
        <SettingNumber form={form} name="fullResetDelaySeconds" label={seconds("reset-full")} min={0} max={60} step={0.1} />
        <SettingNumber form={form} name="yawResetDelaySeconds" label={seconds("reset-yaw")} min={0} max={60} step={0.1} />
        <SettingNumber form={form} name="mountingResetDelaySeconds" label={seconds("reset-mounting")} min={0} max={60} step={0.1} />
      </SettingsGroup>
      <SettingsGroup title={t("reset-mounting")}>
        <SettingSelect form={form} name="mountingMethod" label={t("settings-general-mounting_method")} items={mountingMethods()} />
        <SettingSelect form={form} name="armsMountingResetMode" label={t("settings-general-fk_settings-arms_mounting_reset_mode")} items={armPoses()} disabled={!poseMounting()} />
        <SettingSwitch form={form} name="resetMountingFeet" label={t("settings-general-fk_settings-leg_fk-reset_mounting_feet-v1")} disabled={!poseMounting()} />
        <SettingSwitch form={form} name="saveMountingReset" label={t("settings-general-tracker_mechanics-save_mounting_reset")} />
      </SettingsGroup>
      <SettingsGroup title={t("settings-general-fk_settings-reset_behaviour_group")}>
        <SettingNumber form={form} name="yawResetSmoothSeconds" label={seconds("settings-general-tracker_mechanics-yaw-reset-smooth-time")} min={0} max={1} step={0.05} />
        <SettingSwitch form={form} name="resetHmdAttitude" label={t("settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude")} />
      </SettingsGroup>
      <SettingsGroup title={t("settings-resets-tap")} description={t("settings-resets-tap-description")}>
        <SettingSwitch form={form} name="tapYawReset" label={t("settings-general-gesture_control-yawReset-name")} />
        <SettingSwitch form={form} name="tapFullReset" label={t("settings-general-gesture_control-fullReset-name")} />
        <SettingSwitch form={form} name="tapMountingReset" label={t("settings-general-gesture_control-mountingReset-name")} />
        <SettingNumber form={form} name="tapTrackerThreshold" label={t("settings-general-gesture_control-tapsTrackersOverThreshold")} min={1} max={20} />
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}
