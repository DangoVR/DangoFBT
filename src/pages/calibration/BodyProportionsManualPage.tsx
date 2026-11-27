import { computed, signal, Text, View, type JSX } from "nsh";
import type { ProfileEpoch, Translate } from "../../store";
import { AlertDialog, Button, Card, Collapsible, NumberInput, Tabs } from "../../ui";
import { CalibrationError, CalibrationLayout, createCalibrationAction, goBack, goNext, type CalibrationPageProps } from "./CalibrationLayout";

/** SolarXR proportion names, rather than the left/right bones resolved by the solver. */
export type ProportionBone = "NECK" | "UPPER_CHEST" | "LOWER_CHEST" | "UPPER_WAIST" | "LOWER_WAIST" | "HIP"
  | "HIPS_WIDTH" | "UPPER_LEG" | "LOWER_LEG" | "FOOT_LENGTH" | "FOOT_SHIFT"
  | "SHOULDERS_DISTANCE" | "SHOULDERS_WIDTH" | "UPPER_ARM" | "LOWER_ARM" | "HAND";
export type ProportionGroup = "torso" | "legs" | "arms";

export interface ProportionMeasurement {
  readonly bone: ProportionBone;
  readonly metres: number;
  readonly minMetres: number;
  readonly maxMetres: number;
}

/** Group updates preserve ratios or the group total as a single Rust-owned edit. */
export type ProportionsUpdate =
  | { kind: "length"; bone: ProportionBone; metres: number }
  | { kind: "groupLength"; group: ProportionGroup; metres: number }
  | { kind: "groupRatio"; group: ProportionGroup; bone: ProportionBone; ratio: number };

export interface ProportionsFileOptions {
  readonly suggestedName: "body-proportions.json";
  readonly mimeType: "application/json";
  readonly epoch: ProfileEpoch | null;
}

export interface BodyProportionsManualPageProps extends CalibrationPageProps {
  proportions?: readonly ProportionMeasurement[] | null;
  skeletonSlot?: JSX.Element;
  onChangeProportions?: (event: { update: ProportionsUpdate; epoch: ProfileEpoch | null }) => void | Promise<void>;
  onResetDefaults?: (event: { epoch: ProfileEpoch | null }) => void | Promise<void>;
  /** Select, validate and apply a versioned body-proportions JSON file to the active profile. */
  onImport?: (options: ProportionsFileOptions) => void | Promise<void>;
  /** Save a versioned body-proportions JSON file for the active profile. */
  onExport?: (options: ProportionsFileOptions) => void | Promise<void>;
}

const groups = [
  { id: "torso", label: "skeleton_bone-torso_group", bones: ["UPPER_CHEST", "LOWER_CHEST", "UPPER_WAIST", "LOWER_WAIST", "HIP"] },
  { id: "legs", label: "skeleton_bone-leg_group", bones: ["UPPER_LEG", "LOWER_LEG"] },
  { id: "arms", label: "skeleton_bone-arm_group", bones: ["UPPER_ARM", "LOWER_ARM"] },
] as const satisfies readonly { id: ProportionGroup; label: string; bones: readonly ProportionBone[] }[];
const modes = [{ value: "grouped", label: "calibration-proportions-grouped" }, { value: "precise", label: "calibration-proportions-precise" }] as const;
const roundTenth = (value: number) => Math.round(value * 10) / 10;

interface MeasurementFieldProps {
  id: string;
  label: string;
  unit: "cm" | "%";
  value: number;
  min: number;
  max: number;
  step: number;
  epoch: ProfileEpoch | null;
  disabled: boolean;
  applyLabel: string;
  onSave: (value: number) => Promise<boolean>;
}

function MeasurementField(props: MeasurementFieldProps) {
  const draft = signal<{ epoch: ProfileEpoch | null; initial: number; value: number | null } | null>(null);
  const active = computed(() => {
    const pending = draft();
    return pending && pending.epoch === props.epoch && pending.initial === props.value ? pending : null;
  });
  const value = () => {
    const edit = active();
    return edit ? edit.value : roundTenth(props.value);
  };
  const valid = () => {
    const entered = value();
    return entered !== null && Number.isFinite(entered) && entered >= props.min && entered <= props.max;
  };

  async function save() {
    const edit = active();
    if (!edit || edit.value === null || props.disabled || !valid()) return;
    if (await props.onSave(edit.value) && draft() === edit) draft.set(null);
  }

  return (
    <View class="flex-row flex-wrap items-center gap-2">
      <Text class="min-w-32 flex-1 text-foreground">{props.label}</Text>
      <NumberInput
        testID={`proportion-${props.id}`}
        class="w-36"
        value={value()}
        min={props.min}
        max={props.max}
        step={props.step}
        disabled={props.disabled}
        accessibilityLabel={`${props.label} (${props.unit === "cm" ? "centimetres" : "percent"})`}
        suffix={<Text class="text-muted-foreground">{props.unit}</Text>}
        onChange={(event) => draft.set({ epoch: props.epoch, initial: props.value, value: event.value })}
        onSubmit={() => { void save(); }}
      />
      <Button
        variant="ghost"
        label={props.applyLabel}
        accessibilityLabel={`${props.applyLabel} ${props.label}`}
        disabled={props.disabled || !active() || !valid()}
        onPress={() => { void save(); }}
      />
    </View>
  );
}

interface EditorProps {
  t: Translate;
  disabled: boolean;
  epoch: ProfileEpoch | null;
  onSave: (update: ProportionsUpdate) => Promise<boolean>;
}

function LengthField(props: EditorProps & { measurement: ProportionMeasurement; step: number }) {
  return (
    <MeasurementField
      id={props.measurement.bone}
      label={props.t(`skeleton_bone-${props.measurement.bone}`)}
      unit="cm"
      step={props.step}
      value={props.measurement.metres * 100}
      min={props.measurement.minMetres * 100}
      max={props.measurement.maxMetres * 100}
      disabled={props.disabled}
      epoch={props.epoch}
      applyLabel={props.t("calibration-proportions-apply")}
      onSave={(cm) => props.onSave({ kind: "length", bone: props.measurement.bone, metres: cm / 100 })}
    />
  );
}

function GroupFields(props: EditorProps & { group: typeof groups[number]; byBone: ReadonlyMap<ProportionBone, ProportionMeasurement> }) {
  const open = signal(false);
  const measurements = computed(() => props.group.bones.flatMap((bone) => {
    const row = props.byBone.get(bone);
    return row ? [row] : [];
  }));
  const total = computed(() => measurements().reduce((sum, row) => sum + row.metres, 0));
  const complete = () => measurements().length === props.group.bones.length && total() > 0;

  return (
    <If when={complete()}>
      <View class="gap-2 border-b border-border pb-3">
        <MeasurementField
          id={props.group.id}
          label={props.t(props.group.label)}
          unit="cm"
          step={1}
          value={total() * 100}
          min={measurements().reduce((sum, row) => sum + row.minMetres, 0) * 100}
          max={measurements().reduce((sum, row) => sum + row.maxMetres, 0) * 100}
          disabled={props.disabled}
          epoch={props.epoch}
          applyLabel={props.t("calibration-proportions-apply")}
          onSave={(cm) => props.onSave({ kind: "groupLength", group: props.group.id, metres: cm / 100 })}
        />
        <Collapsible open={open()} label={props.t("calibration-proportions-adjust_ratios", { group: props.t(props.group.label) })} onOpenChange={(event) => open.set(event.open)}>
          <Text class="text-sm text-muted-foreground">{props.t("calibration-proportions-ratios_desc")}</Text>
          <Each of={measurements()} key={(row) => row.bone}>
            {(row) => (
              <MeasurementField
                id={`${props.group.id}-${row().bone}-ratio`}
                label={props.t(`skeleton_bone-${row().bone}`)}
                unit="%"
                step={0.5}
                value={100 * row().metres / total()}
                min={0}
                max={100}
                disabled={props.disabled}
                epoch={props.epoch}
                applyLabel={props.t("calibration-proportions-apply")}
                onSave={(percent) => props.onSave({ kind: "groupRatio", group: props.group.id, bone: row().bone, ratio: percent / 100 })}
              />
            )}
          </Each>
        </Collapsible>
      </View>
    </If>
  );
}

/** Adjust grouped ratios or individual measurements on the profile supplied by the shell. */
export function BodyProportionsManualPage(props: BodyProportionsManualPageProps) {
  const mode = signal<(typeof modes)[number]["value"]>("grouped");
  const action = createCalibrationAction();
  const t: Translate = (key, args) => props.store.t(key, args);
  const modeOptions = computed(() => modes.map((entry) => ({ value: entry.value, label: t(entry.label) })));
  const epoch = () => props.store.profileEpoch();
  const byBone = computed(() => new Map((props.proportions ?? []).map((row) => [row.bone, row] as const)));
  const editingDisabled = () => !props.onChangeProportions || action.busy();
  const displayedLengths = computed(() => (props.proportions ?? []).filter((row) =>
    mode() === "precise" || !groups.some((group) => group.bones.some((bone) => bone === row.bone)
      && group.bones.every((bone) => byBone().has(bone))),
  ));

  async function change(update: ProportionsUpdate) {
    const apply = props.onChangeProportions;
    if (!apply) return false;
    const currentEpoch = epoch();
    return action.run(() => apply({ update, epoch: currentEpoch }), t("calibration-proportions-save_error"));
  }

  async function resetDefaults() {
    const reset = props.onResetDefaults;
    if (!reset) return;
    const currentEpoch = epoch();
    await action.run(async () => {
      const result = await AlertDialog.show({
        title: t("calibration-proportions-reset_title"),
        description: t("calibration-proportions-reset_desc"),
        actions: [
          { id: "cancel", label: t("step_mounting-cancel"), role: "cancel" },
          { id: "reset", label: t("reset-reset_all_warning-reset"), role: "destructive" },
        ],
      });
      if (result.action === "reset") await reset({ epoch: currentEpoch });
    }, t("calibration-proportions-reset_error"));
  }

  function transfer(direction: "import" | "export") {
    const save = direction === "import" ? props.onImport : props.onExport;
    if (!save) return;
    const currentEpoch = epoch();
    void action.run(() => save({ suggestedName: "body-proportions.json", mimeType: "application/json", epoch: currentEpoch }),
      t(direction === "import" ? "calibration-proportions-import_error" : "calibration-proportions-export_error"));
  }

  return (
    <CalibrationLayout title={t("onboarding-user_height-manual-proportions")}>
      <Card>
        <View class="flex-row flex-wrap gap-2">
          <Button label={t("calibration-proportions-reset_button")} icon="reset" disabled={!props.onResetDefaults || action.busy()} onPress={() => { void resetDefaults(); }} />
          <Button label={t("calibration-proportions-import")} disabled={!props.onImport || action.busy()} onPress={() => transfer("import")} />
          <Button label={t("calibration-proportions-export")} icon="download" disabled={!props.onExport || action.busy()} onPress={() => transfer("export")} />
        </View>
        <CalibrationError message={action.error()} />
        <If when={(props.proportions?.length ?? 0) > 0} else={
          <Text class="text-muted-foreground">{t("calibration-proportions-empty")}</Text>
        }>
          <Tabs options={modeOptions()} value={mode()} onChange={(event) => mode.set(event.value)} />
          <Text class="text-muted-foreground">{t(mode() === "grouped"
            ? "calibration-proportions-grouped_hint"
            : "calibration-proportions-precise_hint")}</Text>
          <If when={!props.onChangeProportions}>
            <Text class="text-sm text-muted-foreground">{t("calibration-proportions-editing_unavailable")}</Text>
          </If>
          <If when={mode() === "grouped"}>
            <Each of={groups} key={(group) => group.id}>
              {(group) => <GroupFields group={group()} byBone={byBone()} t={t} epoch={epoch()} disabled={editingDisabled()} onSave={change} />}
            </Each>
          </If>
          <Each of={displayedLengths()} key={(row) => row.bone}>
            {(row) => <LengthField measurement={row()} step={mode() === "precise" ? 0.1 : 1} t={t} epoch={epoch()} disabled={editingDisabled()} onSave={change} />}
          </Each>
        </If>
      </Card>
      {props.skeletonSlot}
      <View class="flex-row flex-wrap gap-2">
        <Button variant="ghost" icon="arrow-left" label={t("onboarding-manual_proportions-back-scaled")} onPress={() => goBack(props, "/onboarding/body-proportions/scaled")} />
        <Button label="AutoBone" onPress={() => props.router.navigate("/onboarding/body-proportions/auto")} />
        <If when={props.onNext}>
          <Button variant="primary" label={t("onboarding-continue")} onPress={() => goNext(props, "/onboarding/quiz/usage")} />
        </If>
      </View>
    </CalibrationLayout>
  );
}
