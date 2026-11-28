import { computed, Text, View } from "nsh";
import {
  createSettingsForm,
  SettingNumber,
  SettingSelect,
  SettingSwitch,
  SettingsError,
  SettingsGroup,
  SettingsSectionDivider,
  type SettingsFormProps,
} from "./SettingsControls";

export function TrackingSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  const t = props.store.t;
  return (
    <View class="gap-4">
      <SettingsGroup title={t("settings-general-tracker_mechanics-filtering")} description={t("settings-tracking-filtering-description")}>
        <SettingNumber
          form={form} name="smoothingStrength" format="percent" defaultValue={0.15}
          label={t("settings-general-tracker_mechanics-filtering-smoothing-strength")}
          description={t("settings-general-tracker_mechanics-filtering-smoothing-strength-description")}
          min={0} max={1} step={0.05}
        />
        <SettingNumber
          form={form} name="predictionStrength" format="percent" defaultValue={0.3}
          label={t("settings-general-tracker_mechanics-filtering-prediction-strength")}
          description={t("settings-general-tracker_mechanics-filtering-prediction-strength-description")}
          min={0} max={1} step={0.05}
        />
      </SettingsGroup>
      <SettingsSectionDivider title={t("settings-general-fk_settings-leg_fk")} />
      <SettingsGroup title={t("settings-general-fk_settings-leg_fk")}>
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
      <SettingsSectionDivider title={t("settings-general-fk_settings-position_group")} />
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
      <View class="gap-4 rounded-xl border border-border p-4">
        <Text class="text-xs font-semibold uppercase text-muted-foreground">{t("settings-advanced_section")}</Text>
        <SettingsGroup title={t("settings-general-fk_settings-constraints_group")}>
          <SettingSwitch
            form={form} name="enforceConstraints" defaultValue={true}
            label={t("settings-general-fk_settings-enforce_joint_constraints")}
            description={t("settings-general-fk_settings-enforce_joint_constraints-enforce_constraints-description")}
          />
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
      </View>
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
        <SettingSwitch form={form} name="magnetometer" defaultValue={false} label={t("settings-general-tracker_mechanics-use_mag_on_all_trackers")} />
        <SettingSwitch form={form} name="driftCompensation" defaultValue={false} label={t("settings-trackers-drift_compensation")} />
        <SettingSelect form={form} name="calibrationMode" defaultValue="automatic" label={t("settings-trackers-calibration_mode")} items={calibrationModes()} />
      </SettingsGroup>
      <SettingsGroup title={t("settings-general-tracker_mechanics-connection_group")}>
        <SettingNumber
          form={form} name="disconnectDelaySeconds" defaultValue={15}
          label={t("settings-value-seconds", { label: t("settings-general-tracker_mechanics-timeout_delay") })}
          description={t("settings-general-tracker_mechanics-timeout_delay-description")}
          min={0} max={3600}
        />
        <SettingSwitch form={form} name="trackersOverUsb" defaultValue={false} label={t("settings-general-tracker_mechanics-trackers_over_usb")} />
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
        <SettingNumber form={form} name="fullResetDelaySeconds" defaultValue={1.4} label={seconds("reset-full")} min={0} max={60} step={0.1} />
        <SettingNumber form={form} name="yawResetDelaySeconds" defaultValue={0.2} label={seconds("reset-yaw")} min={0} max={60} step={0.1} />
        <SettingNumber form={form} name="mountingResetDelaySeconds" defaultValue={1.0} label={seconds("reset-mounting")} min={0} max={60} step={0.1} />
      </SettingsGroup>
      <SettingsGroup title={t("reset-mounting")}>
        <SettingSelect form={form} name="mountingMethod" defaultValue="pose" label={t("settings-general-mounting_method")} description={t("settings-general-mounting_method-description")} items={mountingMethods()} />
        <SettingSelect form={form} name="armsMountingResetMode" defaultValue="back" label={t("settings-general-fk_settings-arms_mounting_reset_mode")} items={armPoses()} disabled={!poseMounting()} />
        <SettingSwitch form={form} name="resetMountingFeet" defaultValue={false} label={t("settings-general-fk_settings-leg_fk-reset_mounting_feet-v1")} description={t("settings-general-fk_settings-leg_fk-reset_mounting_feet-description-v1")} disabled={!poseMounting()} />
        <SettingSwitch form={form} name="saveMountingReset" defaultValue={false} label={t("settings-general-tracker_mechanics-save_mounting_reset")} />
      </SettingsGroup>
      <SettingsGroup title={t("settings-general-fk_settings-reset_behaviour_group")}>
        <SettingNumber form={form} name="yawResetSmoothSeconds" defaultValue={0} label={seconds("settings-general-tracker_mechanics-yaw-reset-smooth-time")} min={0} max={1} step={0.05} />
        <SettingSwitch form={form} name="resetHmdAttitude" defaultValue={false} label={t("settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude")} description={t("settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude-description")} />
      </SettingsGroup>
      <SettingsGroup title={t("settings-resets-tap")} description={t("settings-resets-tap-description")}>
        <SettingSwitch form={form} name="tapYawReset" defaultValue={true} label={t("settings-general-gesture_control-yawReset-name")} />
        <SettingSwitch form={form} name="tapFullReset" defaultValue={true} label={t("settings-general-gesture_control-fullReset-name")} />
        <SettingSwitch form={form} name="tapMountingReset" defaultValue={true} label={t("settings-general-gesture_control-mountingReset-name")} />
        <SettingNumber form={form} name="tapTrackerThreshold" defaultValue={1} label={t("settings-general-gesture_control-tapsTrackersOverThreshold")} min={1} max={20} />
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}
