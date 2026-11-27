import { Text, View } from "nsh";
import { createSettingsForm, SettingNumber, SettingSelect, SettingSwitch, SettingsError, SettingsGroup, type SettingsFormProps } from "./SettingsControls";

export function TrackingSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  return (
    <View class="gap-4">
      <SettingsGroup title="Filtering" description="Balance reduced jitter against tracking delay.">
        <SettingNumber form={form} name="smoothingStrength" label="Smoothing strength" min={0} max={1} step={0.05} />
        <SettingNumber form={form} name="predictionStrength" label="Prediction strength" min={0} max={1} step={0.05} />
      </SettingsGroup>
      <SettingsGroup title="Leg tracking">
        <SettingSwitch form={form} name="skatingCorrection" label="Skating correction" />
        <SettingNumber form={form} name="skatingCorrectionStrength" label="Skating correction strength" min={0.05} max={1} step={0.05}
          disabled={!form.value("skatingCorrection")} />
        <SettingSwitch form={form} name="floorClip" label="Floor clip" />
        <SettingSwitch form={form} name="footPlant" label="Foot plant" />
        <SettingSwitch form={form} name="toeSnap" label="Toe snap" />
      </SettingsGroup>
      <SettingsGroup title="Position and constraints">
        <SettingSwitch form={form} name="useTrackerPositions" label="Use tracker positions" />
        <SettingSwitch form={form} name="mocapMode" label="Self-localization" />
        <SettingSwitch form={form} name="enforceConstraints" label="Enforce joint constraints" />
      </SettingsGroup>
      <SettingsGroup title="Skeleton ratios">
        <SettingNumber form={form} name="imputeSpineFromUpperToLower" label="Impute spine from upper to lower" min={0} max={1} step={0.05} />
        <SettingNumber form={form} name="spineCurvature" label="Spine curvature" min={0} max={1} step={0.05} />
        <SettingNumber form={form} name="interpolateUpperLegsTwistWithLowerLegs" label="Upper legs twist from lower legs" min={0} max={1} step={0.05} />
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}

const calibrationModes = [{ value: "automatic", title: "Automatic" }, { value: "manual", title: "Manual" }] as const;

export function TrackersSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  return (
    <View class="gap-4">
      <SettingsGroup title="Magnetometer and calibration">
        <SettingSwitch form={form} name="magnetometer" label="Use magnetometers on supported trackers" />
        <SettingSwitch form={form} name="driftCompensation" label="Drift compensation" />
        <SettingSelect form={form} name="calibrationMode" label="Calibration mode" items={calibrationModes} />
      </SettingsGroup>
      <SettingsGroup title="Connection">
        <SettingNumber form={form} name="disconnectDelaySeconds" label="Disconnect after (seconds)" min={0} max={3600} />
        <SettingSwitch form={form} name="trackersOverUsb" label="Trackers over USB" />
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}

const mountingMethods = [{ value: "pose", title: "Pose" }, { value: "step", title: "Step" }] as const;
const armPoses = [{ value: "back", title: "Back" }, { value: "forward", title: "Forward" }, { value: "side", title: "T-pose" }] as const;

export function ResetsSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  const poseMounting = () => form.value("mountingMethod") === "pose";
  return (
    <View class="gap-4">
      <SettingsGroup title="Reset delays" description="Time to get into position before each reset.">
        <SettingNumber form={form} name="fullResetDelaySeconds" label="Full reset (seconds)" min={0} max={60} step={0.1} />
        <SettingNumber form={form} name="yawResetDelaySeconds" label="Yaw reset (seconds)" min={0} max={60} step={0.1} />
        <SettingNumber form={form} name="mountingResetDelaySeconds" label="Mounting reset (seconds)" min={0} max={60} step={0.1} />
      </SettingsGroup>
      <SettingsGroup title="Mounting">
        <SettingSelect form={form} name="mountingMethod" label="Mounting method" items={mountingMethods} />
        <SettingSelect form={form} name="armsMountingResetMode" label="Arm mounting pose" items={armPoses} disabled={!poseMounting()} />
        <SettingSwitch form={form} name="resetMountingFeet" label="Include feet in mounting calibration" disabled={!poseMounting()} />
        <SettingSwitch form={form} name="saveMountingReset" label="Save mounting calibration" />
      </SettingsGroup>
      <SettingsGroup title="Reset behavior">
        <SettingNumber form={form} name="yawResetSmoothSeconds" label="Yaw reset smoothing (seconds)" min={0} max={1} step={0.05} />
        <SettingSwitch form={form} name="resetHmdAttitude" label="Reset the reference headset’s orientation" />
      </SettingsGroup>
      <SettingsGroup title="Tap to reset">
        <Text class="text-sm text-muted-foreground">Enable reset gestures on supported trackers.</Text>
        <SettingSwitch form={form} name="tapYawReset" label="Tap for yaw reset" />
        <SettingSwitch form={form} name="tapFullReset" label="Tap for full reset" />
        <SettingSwitch form={form} name="tapMountingReset" label="Tap for mounting reset" />
        <SettingNumber form={form} name="tapTrackerThreshold" label="Trackers over tap threshold" min={1} max={20} />
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}
