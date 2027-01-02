import { computed, LayoutAnimation, reduceMotion, Scroll, signal, Text, View, windowSize, type JSX } from "nsh";
import { createResetCountdown, type ResetCountdownAudio } from "../../lib/resetCountdown";
import type { ProfileEpoch, Translate } from "../../store";
import {
  AlertDialog,
  Button,
  Collapsible,
  createResizablePaneWidth,
  IconButton,
  Input,
  PaneResizeHandle,
  Popover,
  PROPORTIONS_PREVIEW_CONTROLS_RESERVE_PX,
  PROPORTIONS_PREVIEW_DEFAULT_WIDTH,
  PROPORTIONS_PREVIEW_MAX_WIDTH,
  PROPORTIONS_PREVIEW_MIN_WIDTH,
  Select,
  Tabs,
  Tooltip,
} from "../../ui";
import { CalibrationError, createCalibrationAction, goBack, goNext, type CalibrationPageProps } from "./CalibrationLayout";
import { BodyCheckActiveBar, BodyCheckDialog, BodyCheckHeaderAction, BodyCheckPanel, createBodyCheckController, type BodyCheckController } from "./BodyCheck";
import { ProportionsWorkspaceBar } from "./ProportionsWorkspaceBar";

/** SolarXR proportion names, rather than the left/right bones resolved by the solver. */
export type ProportionBone = "NECK" | "UPPER_CHEST" | "LOWER_CHEST" | "UPPER_WAIST" | "LOWER_WAIST" | "HIP"
  | "HIPS_WIDTH" | "UPPER_LEG" | "LOWER_LEG" | "FOOT_DISTANCE" | "FOOT_LENGTH" | "FOOT_SHIFT"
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
  | { kind: "groupRatio"; group: ProportionGroup; bone: ProportionBone; ratio: number }
  | { kind: "measuredHeights"; lowerLegMetres: number; upperLegMetres: number; torsoMetres: number }
  | { kind: "armLengths"; upperArmMetres: number; lowerArmMetres: number; shouldersWidthMetres?: number }
  | { kind: "armFromControllers" };

export interface MeasuredHeightsPlan {
  readonly eyeHeightMetres: number;
  readonly hipHeightMetres: number;
  readonly kneeHeightMetres: number;
  readonly lowerLegMetres: number;
  readonly upperLegMetres: number;
  readonly inferredTorsoMetres: number;
}

const MEASURED_MIN_SHIN_M = 0.15;
const MEASURED_MIN_THIGH_M = 0.15;
const MEASURED_MIN_TORSO_M = 0.18;
const MEASURED_MIN_EYE_M = 0.9;
const MEASURED_MAX_EYE_M = 2.5;
const TORSO_BONES = ["UPPER_CHEST", "LOWER_CHEST", "UPPER_WAIST", "LOWER_WAIST", "HIP"] as const satisfies readonly ProportionBone[];

function parseCentimetres(raw: string): number | null {
  const normalized = raw.trim().replace(",", ".");
  if (!/^\d+(?:\.\d+)?$|^\.\d+$/.test(normalized)) return null;
  const cm = Number(normalized);
  return Number.isFinite(cm) && cm > 0 ? cm / 100 : null;
}

/**
 * Derives thigh, shin, and torso lengths from tape-measured floor-to-joint heights using
 * the same geometry convention as `evaluate_quick_leg_measure`.
 */
export function computeMeasuredHeightsPlan(
  byBone: ReadonlyMap<ProportionBone, ProportionMeasurement>,
  input: { hipCm: string; kneeCm: string; eyeCm: string },
): { readonly ok: true; readonly plan: MeasuredHeightsPlan } | { readonly ok: false; readonly reason: "missing" | "parse" | "range" } {
  const neckRow = byBone.get("NECK");
  const footRow = byBone.get("FOOT_DISTANCE");
  const upperRow = byBone.get("UPPER_LEG");
  const lowerRow = byBone.get("LOWER_LEG");
  const torsoRows = TORSO_BONES.map((bone) => byBone.get(bone));
  if (!neckRow || !footRow || !upperRow || !lowerRow || torsoRows.some((row) => !row)) {
    return { ok: false, reason: "missing" };
  }
  const hipHeightMetres = parseCentimetres(input.hipCm);
  const kneeHeightMetres = parseCentimetres(input.kneeCm);
  const eyeHeightMetres = parseCentimetres(input.eyeCm);
  if (hipHeightMetres === null || kneeHeightMetres === null || eyeHeightMetres === null) {
    return { ok: false, reason: "parse" };
  }
  const lowerLegMetres = kneeHeightMetres - footRow.metres;
  const upperLegMetres = hipHeightMetres - kneeHeightMetres;
  const inferredTorsoMetres = eyeHeightMetres - neckRow.metres - hipHeightMetres;
  const torsoMin = torsoRows.reduce((sum, row) => sum + row!.minMetres, 0);
  const torsoMax = torsoRows.reduce((sum, row) => sum + row!.maxMetres, 0);
  const validEye = eyeHeightMetres >= MEASURED_MIN_EYE_M && eyeHeightMetres <= MEASURED_MAX_EYE_M;
  const validLower = lowerLegMetres >= Math.max(MEASURED_MIN_SHIN_M, lowerRow.minMetres) && lowerLegMetres <= lowerRow.maxMetres;
  const validUpper = upperLegMetres >= Math.max(MEASURED_MIN_THIGH_M, upperRow.minMetres) && upperLegMetres <= upperRow.maxMetres;
  const validTorso = inferredTorsoMetres >= Math.max(MEASURED_MIN_TORSO_M, torsoMin) && inferredTorsoMetres <= torsoMax;
  if (!validEye || !validLower || !validUpper || !validTorso) {
    return { ok: false, reason: "range" };
  }
  return {
    ok: true,
    plan: {
      eyeHeightMetres,
      hipHeightMetres,
      kneeHeightMetres,
      lowerLegMetres,
      upperLegMetres,
      inferredTorsoMetres,
    },
  };
}

export type ProportionsFormat = "current" | "v21";

export interface ProportionsImportResult {
  readonly legacy: boolean;
}

export interface ProportionsFileOptions {
  readonly suggestedName: "body-proportions.json";
  readonly mimeType: "application/json";
  readonly epoch: ProfileEpoch | null;
  readonly format?: ProportionsFormat;
}

export interface BodyProportionsManualPageProps extends CalibrationPageProps {
  showGameOffsets?: boolean;
  gameOffsetsActive?: boolean;
  developerMode?: boolean;
  bodyCheck?: (action: string, options: unknown) => unknown;
  /** Optional shared BodyCheck controller preserved across workspace tabs. */
  bodyCheckController?: BodyCheckController;
  onBodyLengthsApplied?: () => void;
  proportions?: readonly ProportionMeasurement[] | null;
  heightMetres?: number | null;
  armFromControllersAvailable?: boolean;
  skeletonSlot?: JSX.Element | (() => JSX.Element);
  skeletonMesh?: boolean;
  onResetCamera?: () => void;
  onToggleSkeletonMesh?: () => void;
  onChangeProportions?: (event: { update: ProportionsUpdate; epoch: ProfileEpoch | null }) => void | Promise<void>;
  onSaveHeight?: (event: { kind: "standing" | "eye" | "clear" | "match_eye"; metres: number; epoch: ProfileEpoch | null }) => void | Promise<void>;
  onResetDefaults?: (event: { epoch: ProfileEpoch | null }) => void | Promise<void>;
  /** Select, validate and apply a versioned body-proportions JSON file to the active profile. */
  onImport?: (options: ProportionsFileOptions) => ProportionsImportResult | null | void | Promise<ProportionsImportResult | null | void>;
  /** Save a versioned body-proportions JSON file for the active profile. */
  onExport?: (options: ProportionsFileOptions) => string | null | void | Promise<string | null | void>;
  /** Full reset countdown delay in milliseconds (defaults to 3000 ms). */
  fullResetDelayMs?: number | (() => number | undefined);
  /** Desktop audio cue player for reset countdowns. */
  audio?: ResetCountdownAudio;
  previewWidth?: number;
  onPreviewWidthChange?: (width: number) => void;
}

const groups = [
  { id: "torso", label: "skeleton_bone-torso_group", desc: "skeleton_bone-torso_group-desc", bones: ["UPPER_CHEST", "LOWER_CHEST", "UPPER_WAIST", "LOWER_WAIST", "HIP"] },
  { id: "legs", label: "skeleton_bone-leg_group", desc: "skeleton_bone-leg_group-desc", bones: ["UPPER_LEG", "LOWER_LEG"] },
  { id: "arms", label: "skeleton_bone-arm_group", desc: "skeleton_bone-arm_group-desc", bones: ["UPPER_ARM", "LOWER_ARM"] },
] as const satisfies readonly { id: ProportionGroup; label: string; desc: string; bones: readonly ProportionBone[] }[];

const roundTenth = (value: number) => Math.round(value * 10) / 10;

interface StepperRowProps {
  id: string;
  label: string;
  description?: string;
  unit: "cm" | "%";
  value: number;
  min: number;
  max: number;
  precise: boolean;
  disabled: boolean;
  onStep: (nextValue: number) => Promise<boolean>;
}

function ProportionStepperRow(props: StepperRowProps) {
  const showInfo = signal(false);
  const bigStep = () => props.unit === "%" ? 5 : (props.precise ? 1 : 5);
  const smallStep = () => props.unit === "%" ? 1 : (props.precise ? 0.5 : 1);
  const formatted = () => {
    const rounded = roundTenth(props.value);
    const num = Number.isInteger(rounded) ? String(rounded) : rounded.toFixed(1);
    return props.unit === "%" ? `${num}%` : `${num} cm`;
  };

  function applyDelta(delta: number) {
    if (props.disabled) return;
    const clamped = Math.min(props.max, Math.max(props.min, roundTenth(props.value + delta)));
    if (Math.abs(clamped - props.value) < 1e-4) return;
    void props.onStep(clamped);
  }

  return (
    <View testID={`proportion-${props.id}`} class="gap-2 rounded-lg border border-border/60 bg-secondary/40 px-4 py-2.5">
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <View class="min-w-36 flex-1 flex-row items-center gap-1.5">
          <Text class="min-w-0 shrink text-(length:--type-sm) font-medium text-foreground">{props.label}</Text>
          <If when={props.description}>
            <IconButton
              size="sm" icon="info" class="size-6 shrink-0 opacity-70 hover:opacity-100"
              accessibilityLabel={props.label}
              onPress={() => showInfo.update((open) => !open)}
            />
          </If>
        </View>
        <View class="flex-row items-center gap-1.5">
          <Button
            size="sm" variant="secondary" class="min-w-10 px-2"
            label={`-${bigStep()}`}
            accessibilityLabel={`${props.label} -${bigStep()} ${props.unit}`}
            disabled={props.disabled || props.value <= props.min + 1e-4}
            onPress={() => applyDelta(-bigStep())}
          />
          <Button
            size="sm" variant="secondary" class="min-w-10 px-2"
            label={`-${smallStep()}`}
            accessibilityLabel={`${props.label} -${smallStep()} ${props.unit}`}
            disabled={props.disabled || props.value <= props.min + 1e-4}
            onPress={() => applyDelta(-smallStep())}
          />
          <Text class="w-20 text-center text-(length:--type-sm) font-semibold tabular-nums text-foreground">{formatted()}</Text>
          <Button
            size="sm" variant="secondary" class="min-w-10 px-2"
            label={`+${smallStep()}`}
            accessibilityLabel={`${props.label} +${smallStep()} ${props.unit}`}
            disabled={props.disabled || props.value >= props.max - 1e-4}
            onPress={() => applyDelta(smallStep())}
          />
          <Button
            size="sm" variant="secondary" class="min-w-10 px-2"
            label={`+${bigStep()}`}
            accessibilityLabel={`${props.label} +${bigStep()} ${props.unit}`}
            disabled={props.disabled || props.value >= props.max - 1e-4}
            onPress={() => applyDelta(bigStep())}
          />
        </View>
      </View>
      <If when={showInfo() && props.description}>
        {(desc) => <Text class="text-(length:--type-xs) text-muted-foreground">{desc()}</Text>}
      </If>
    </View>
  );
}

interface EditorProps {
  t: Translate;
  disabled: boolean;
  precise: boolean;
  onSave: (update: ProportionsUpdate) => Promise<boolean>;
}

function LengthRow(props: EditorProps & { measurement: ProportionMeasurement }) {
  const descKey = () => `skeleton_bone-${props.measurement.bone}-desc`;
  const descText = computed(() => {
    const text = props.t(descKey());
    return text && text !== descKey() ? text : undefined;
  });
  return (
    <ProportionStepperRow
      id={props.measurement.bone}
      label={props.t(`skeleton_bone-${props.measurement.bone}`)}
      description={descText()}
      unit="cm"
      precise={props.precise}
      value={props.measurement.metres * 100}
      min={props.measurement.minMetres * 100}
      max={props.measurement.maxMetres * 100}
      disabled={props.disabled}
      onStep={(cm) => props.onSave({ kind: "length", bone: props.measurement.bone, metres: cm / 100 })}
    />
  );
}

function GroupRows(props: EditorProps & { group: typeof groups[number]; byBone: ReadonlyMap<ProportionBone, ProportionMeasurement> }) {
  const open = signal(false);
  const measurements = computed(() => props.group.bones.flatMap((bone) => {
    const row = props.byBone.get(bone);
    return row ? [row] : [];
  }));
  const total = computed(() => measurements().reduce((sum, row) => sum + row.metres, 0));
  const complete = () => measurements().length === props.group.bones.length && total() > 0;
  const groupDesc = computed(() => {
    const text = props.t(props.group.desc);
    return text && text !== props.group.desc ? text : undefined;
  });

  return (
    <If when={complete()}>
      <View class="gap-2">
        <ProportionStepperRow
          id={props.group.id}
          label={props.t(props.group.label)}
          description={groupDesc()}
          unit="cm"
          precise={props.precise}
          value={total() * 100}
          min={measurements().reduce((sum, row) => sum + row.minMetres, 0) * 100}
          max={measurements().reduce((sum, row) => sum + row.maxMetres, 0) * 100}
          disabled={props.disabled}
          onStep={(cm) => props.onSave({ kind: "groupLength", group: props.group.id, metres: cm / 100 })}
        />
        <View class="ps-4">
          <Collapsible open={open()} label={props.t("calibration-proportions-adjust_ratios", { group: props.t(props.group.label) })} onOpenChange={(event) => open.set(event.open)}>
            <Text class="text-(length:--type-xs) text-muted-foreground">{props.t("calibration-proportions-ratios_desc")}</Text>
            <Each of={measurements()} key={(row) => row.bone}>
              {(row) => (
                <ProportionStepperRow
                  id={`${props.group.id}-${row().bone}-ratio`}
                  label={props.t(`skeleton_bone-${row().bone}`)}
                  unit="%"
                  precise={props.precise}
                  value={100 * row().metres / total()}
                  min={0}
                  max={100}
                  disabled={props.disabled}
                  onStep={(percent) => props.onSave({ kind: "groupRatio", group: props.group.id, bone: row().bone, ratio: percent / 100 })}
                />
              )}
            </Each>
          </Collapsible>
        </View>
      </View>
    </If>
  );
}

function MeasuredHeightsPanel(props: {
  t: Translate;
  epoch: () => ProfileEpoch | null;
  byBone: ReadonlyMap<ProportionBone, ProportionMeasurement>;
  disabled: boolean;
  onSave: (update: ProportionsUpdate) => Promise<boolean>;
  onSyncEyeHeight?: (eyeHeightMetres: number, epoch: ProfileEpoch | null) => Promise<boolean>;
}) {
  const open = signal(false);
  const hipDraft = signal<{ epoch: ProfileEpoch | null; value: string } | null>(null);
  const kneeDraft = signal<{ epoch: ProfileEpoch | null; value: string } | null>(null);
  const eyeDraft = signal<{ epoch: ProfileEpoch | null; value: string } | null>(null);
  const appliedEpoch = signal<ProfileEpoch | null>(null);

  const currentHeights = computed(() => {
    const neck = props.byBone.get("NECK");
    const foot = props.byBone.get("FOOT_DISTANCE");
    const upper = props.byBone.get("UPPER_LEG");
    const lower = props.byBone.get("LOWER_LEG");
    const torsoRows = TORSO_BONES.map((bone) => props.byBone.get(bone));
    if (!neck || !foot || !upper || !lower || torsoRows.some((row) => !row)) return null;
    const torso = torsoRows.reduce((sum, row) => sum + row!.metres, 0);
    const knee = lower.metres + foot.metres;
    const hip = upper.metres + knee;
    const eye = neck.metres + torso + hip;
    return { eye, hip, knee };
  });

  const activeDraft = (draft: { epoch: ProfileEpoch | null; value: string } | null) =>
    draft && draft.epoch === props.epoch() ? draft.value : null;

  const savedHeight = (field: "hip" | "knee" | "eye") => {
    const heights = currentHeights();
    return heights ? (heights[field] * 100).toFixed(1) : "";
  };

  const hasDraft = () =>
    activeDraft(hipDraft()) !== null || activeDraft(kneeDraft()) !== null || activeDraft(eyeDraft()) !== null;

  const evaluated = computed(() => {
    const h = currentHeights();
    return computeMeasuredHeightsPlan(props.byBone, {
      hipCm: activeDraft(hipDraft()) ?? (h ? String(h.hip * 100) : ""),
      kneeCm: activeDraft(kneeDraft()) ?? (h ? String(h.knee * 100) : ""),
      eyeCm: activeDraft(eyeDraft()) ?? (h ? String(h.eye * 100) : ""),
    });
  });

  const changed = computed(() => {
    const cur = currentHeights();
    const res = evaluated();
    if (!cur || !res.ok || !hasDraft()) return false;
    return Math.abs(res.plan.hipHeightMetres - cur.hip) > 1e-4
      || Math.abs(res.plan.kneeHeightMetres - cur.knee) > 1e-4
      || Math.abs(res.plan.eyeHeightMetres - cur.eye) > 1e-4;
  });

  function clearDrafts() {
    hipDraft.set(null);
    kneeDraft.set(null);
    eyeDraft.set(null);
  }

  function setField(target: typeof hipDraft, value: string) {
    appliedEpoch.set(null);
    target.set({ epoch: props.epoch(), value });
  }

  async function apply() {
    if (props.disabled) return;
    const cur = currentHeights();
    const res = evaluated();
    if (!cur || !res.ok || !changed()) return;
    const targetEpoch = props.epoch();
    const eyeEdited = activeDraft(eyeDraft()) !== null
      && Math.abs(res.plan.eyeHeightMetres - cur.eye) > 1e-4;
    const ok = await props.onSave({
      kind: "measuredHeights",
      lowerLegMetres: res.plan.lowerLegMetres,
      upperLegMetres: res.plan.upperLegMetres,
      torsoMetres: res.plan.inferredTorsoMetres,
    });
    if (ok && props.epoch() === targetEpoch) {
      if (eyeEdited && props.onSyncEyeHeight) {
        const eyeSynced = await props.onSyncEyeHeight(res.plan.eyeHeightMetres, targetEpoch);
        if (!eyeSynced || props.epoch() !== targetEpoch) return;
      }
      clearDrafts();
      appliedEpoch.set(targetEpoch);
    }
  }

  const showApplied = () => appliedEpoch() !== null && appliedEpoch() === props.epoch();

  return (
    <If when={currentHeights()}>
      <View class="rounded-lg border border-border/70 bg-secondary/25 px-1 py-0.5">
        <Collapsible
          open={open()}
          label={props.t("calibration-measured_heights-title")}
          onOpenChange={(event) => open.set(event.open)}
        >
          <View testID="measured-heights-panel" class="gap-2.5">
            <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
              {props.t("calibration-measured_heights-desc")}
            </Text>
            <View class="flex-row flex-wrap gap-2.5">
              <View class="min-w-28 flex-1 gap-1">
                <Text class="text-(length:--type-xs) font-medium text-foreground">
                  {`${props.t("calibration-measured_heights-hip")} (${props.t("unit-cm")})`}
                </Text>
                <Input
                  testID="measured-heights-hip"
                  size="sm"
                  class="tabular-nums"
                  accessibilityLabel={`${props.t("calibration-measured_heights-hip")} (${props.t("unit-cm")})`}
                  value={activeDraft(hipDraft()) ?? savedHeight("hip")}
                  disabled={props.disabled}
                  keyboardType="numbers-and-punctuation"
                  autoCorrect={false}
                  autoCapitalize="none"
                  returnKeyType="done"
                  selectTextOnFocus
                  onSubmit={() => { void apply(); }}
                  onChange={({ value }) => setField(hipDraft, value)}
                />
              </View>
              <View class="min-w-28 flex-1 gap-1">
                <Text class="text-(length:--type-xs) font-medium text-foreground">
                  {`${props.t("calibration-measured_heights-knee")} (${props.t("unit-cm")})`}
                </Text>
                <Input
                  testID="measured-heights-knee"
                  size="sm"
                  class="tabular-nums"
                  accessibilityLabel={`${props.t("calibration-measured_heights-knee")} (${props.t("unit-cm")})`}
                  value={activeDraft(kneeDraft()) ?? savedHeight("knee")}
                  disabled={props.disabled}
                  keyboardType="numbers-and-punctuation"
                  autoCorrect={false}
                  autoCapitalize="none"
                  returnKeyType="done"
                  selectTextOnFocus
                  onSubmit={() => { void apply(); }}
                  onChange={({ value }) => setField(kneeDraft, value)}
                />
              </View>
              <View class="min-w-28 flex-1 gap-1">
                <Text class="text-(length:--type-xs) font-medium text-foreground">
                  {`${props.t("calibration-measured_heights-eye")} (${props.t("unit-cm")})`}
                </Text>
                <Input
                  testID="measured-heights-eye"
                  size="sm"
                  class="tabular-nums"
                  accessibilityLabel={`${props.t("calibration-measured_heights-eye")} (${props.t("unit-cm")})`}
                  value={activeDraft(eyeDraft()) ?? savedHeight("eye")}
                  disabled={props.disabled}
                  keyboardType="numbers-and-punctuation"
                  autoCorrect={false}
                  autoCapitalize="none"
                  returnKeyType="done"
                  selectTextOnFocus
                  onSubmit={() => { void apply(); }}
                  onChange={({ value }) => setField(eyeDraft, value)}
                />
              </View>
            </View>
            <If when={evaluated().ok ? evaluated() : null} else={(
              <Text testID="measured-heights-error" accessibilityLiveRegion="polite" class="text-(length:--type-xs) text-destructive">
                {props.t("calibration-measured_heights-invalid")}
              </Text>
            )}>
              {(valid) => {
                const plan = () => (valid() as { readonly ok: true; readonly plan: MeasuredHeightsPlan }).plan;
                return (
                  <Text testID="measured-heights-preview" class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                    {props.t("calibration-measured_heights-preview", {
                      thighCm: (plan().upperLegMetres * 100).toFixed(1),
                      shinCm: (plan().lowerLegMetres * 100).toFixed(1),
                      torsoCm: (plan().inferredTorsoMetres * 100).toFixed(1),
                    })}
                  </Text>
                );
              }}
            </If>
            <If when={showApplied()}>
              <Text testID="measured-heights-applied" accessibilityLiveRegion="polite" class="text-(length:--type-xs) text-success">
                {props.t("calibration-measured_heights-applied")}
              </Text>
            </If>
            <View class="flex-row flex-wrap items-center justify-end gap-2">
              <Button
                testID="measured-heights-reset"
                size="sm"
                variant="ghost"
                label={props.t("calibration-measured_heights-reset")}
                disabled={props.disabled || !hasDraft()}
                onPress={() => {
                  clearDrafts();
                  appliedEpoch.set(null);
                }}
              />
              <Button
                testID="measured-heights-apply"
                size="sm"
                variant="primary"
                label={props.t("calibration-measured_heights-apply")}
                disabled={props.disabled || !evaluated().ok || !changed()}
                onPress={() => { void apply(); }}
              />
            </View>
          </View>
        </Collapsible>
      </View>
    </If>
  );
}

/** Side-by-side manual body proportions editor with instant steppers and sticky 3D skeleton preview. */
export function BodyProportionsManualPage(props: BodyProportionsManualPageProps) {
  const grouped = signal(true);
  const precise = signal(false);
  const transferToolsOpen = signal(false);
  const fullResetPending = signal(false);
  const exportFormat = signal<ProportionsFormat>("current");
  const transferring = signal<"import" | "export" | null>(null);
  const transferResult = signal<
    { epoch: ProfileEpoch | null; kind: "import"; legacy: boolean }
    | { epoch: ProfileEpoch | null; kind: "export"; path: string }
    | null
  >(null);
  const action = createCalibrationAction();
  const t: Translate = (key, args) => props.store.t(key, args);
  const epoch = () => props.store.profileEpoch();
  const isStandalone = () => props.alonePage ?? !props.onNext;
  const showGameOffsets = () => props.showGameOffsets ?? isStandalone();
  const bodyCheck = props.bodyCheckController ?? createBodyCheckController({
    request: () => props.bodyCheck,
    epoch,
    onApplied: () => props.onBodyLengthsApplied?.(),
    t,
  });
  const dockedBodyCheck = computed(() => windowSize().width >= 1024);
  bodyCheck.registerDockedHost(() => dockedBodyCheck());
  let previewOnLeft = false;
  const previewPane = createResizablePaneWidth({
    controlledWidth: () => props.previewWidth,
    bounds: {
      defaultWidth: PROPORTIONS_PREVIEW_DEFAULT_WIDTH,
      minWidth: PROPORTIONS_PREVIEW_MIN_WIDTH,
      maxWidth: PROPORTIONS_PREVIEW_MAX_WIDTH,
      reservePx: PROPORTIONS_PREVIEW_CONTROLS_RESERVE_PX,
    },
    onCommit: (width) => props.onPreviewWidthChange?.(width),
  });
  const showQuickLayersInBar = computed(() => dockedBodyCheck());
  const showDockedBodyCheck = computed(() =>
    bodyCheck.available() && dockedBodyCheck() && bodyCheck.state() !== "off" && bodyCheck.panelOpen(),
  );
  const showBodyCheckTabs = computed(() =>
    Boolean(props.skeletonSlot) && bodyCheck.available() && dockedBodyCheck() && bodyCheck.active(),
  );
  const showActiveBodyCheckBar = computed(() =>
    bodyCheck.available() && bodyCheck.active() && !bodyCheck.panelOpen(),
  );
  const animatePane = () => {
    if (!reduceMotion()) {
      LayoutAnimation.configureNext(LayoutAnimation.create(160, "easeInEaseOut", "opacity"));
    }
  };
  const byBone = computed(() => new Map((props.proportions ?? []).map((row) => [row.bone, row] as const)));
  const editingDisabled = () => !props.onChangeProportions || action.busy();
  const displayedLengths = computed(() => (props.proportions ?? []).filter((row) =>
    !grouped() || !groups.some((group) =>
      group.bones.some((bone) => bone === row.bone)
      && group.bones.every((bone) => byBone().has(bone))
      && group.bones.reduce((sum, bone) => sum + (byBone().get(bone)?.metres ?? 0), 0) > 0),
  ));
  const heightReadout = computed(() => {
    const meters = props.heightMetres;
    return meters == null ? "—" : `${(meters * 100).toFixed(1)} cm`;
  });
  const transferMessage = () => {
    const result = transferResult();
    if (!result || result.epoch !== epoch()) return null;
    return result.kind === "export"
      ? t("calibration-proportions-export_saved", { path: result.path })
      : t(result.legacy ? "calibration-proportions-import_converted" : "calibration-proportions-import_applied");
  };

  async function change(update: ProportionsUpdate) {
    const apply = props.onChangeProportions;
    if (!apply) return false;
    const currentEpoch = epoch();
    const ok = await action.run(() => apply({ update, epoch: currentEpoch }), t("calibration-proportions-save_error"));
    if (ok) bodyCheck.refresh();
    return ok;
  }

  async function syncMeasuredEyeHeight(eyeHeightMetres: number, targetEpoch: ProfileEpoch | null) {
    const saveHeight = props.onSaveHeight;
    if (!saveHeight) return true;
    const ok = await action.run(
      () => saveHeight({ kind: "eye", metres: eyeHeightMetres, epoch: targetEpoch }),
      t("calibration-proportions-save_error"),
    );
    if (ok) bodyCheck.refresh();
    return ok;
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
      if (result.action === "reset") {
        await reset({ epoch: currentEpoch });
        bodyCheck.refresh();
      }
    }, t("calibration-proportions-reset_error"));
  }

  async function transfer(direction: "import" | "export") {
    if (action.busy()) return;
    const save = direction === "import" ? props.onImport : props.onExport;
    if (!save) return;
    const currentEpoch = epoch();
    transferResult.set(null);
    transferring.set(direction);
    try {
      const ok = await action.run(async () => {
        const result = await save({
          suggestedName: "body-proportions.json",
          mimeType: "application/json",
          epoch: currentEpoch,
          format: exportFormat(),
        });
        if (currentEpoch !== epoch()) return;
        if (direction === "export" && typeof result === "string") {
          transferResult.set({ epoch: currentEpoch, kind: "export", path: result });
          transferToolsOpen.set(false);
        } else if (direction === "import" && result && typeof result === "object") {
          transferResult.set({ epoch: currentEpoch, kind: "import", legacy: result.legacy });
          transferToolsOpen.set(false);
        }
      }, t(direction === "import" ? "calibration-proportions-import_error" : "calibration-proportions-export_error"));
      if (!ok) transferToolsOpen.set(false);
    } finally {
      transferring.set(null);
    }
  }

  const fullResetCountdown = createResetCountdown<"Full">();
  const armsCountdown = createResetCountdown<"Arms">(() => props.armFromControllersAvailable !== false);
  const locked = () => action.busy() || !!transferring() || fullResetPending() || !!fullResetCountdown.counting() || !!armsCountdown.counting();
  props.bindNextEnabled?.(() => !locked());

  function resolveCountdownDelayMs() {
    return typeof props.fullResetDelayMs === "function"
      ? (props.fullResetDelayMs() ?? 3_000)
      : (props.fullResetDelayMs ?? 3_000);
  }

  async function executeFullReset() {
    if (fullResetPending()) return;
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
    if (fullResetPending() || action.busy() || !!transferring() || !!armsCountdown.counting()) return;
    if (fullResetCountdown.counting()) {
      fullResetCountdown.cancel();
      return;
    }
    action.error.set(null);
    fullResetCountdown.start(
      "Full",
      resolveCountdownDelayMs(),
      () => { void executeFullReset(); },
      { audio: props.audio, soundType: "full" },
    );
  }

  function runArmsFromControllers() {
    if (armsCountdown.counting()) {
      armsCountdown.cancel();
      return;
    }
    if (editingDisabled() || fullResetPending() || !!fullResetCountdown.counting() || props.armFromControllersAvailable === false) return;
    const startEpoch = epoch();
    action.error.set(null);
    armsCountdown.start(
      "Arms",
      resolveCountdownDelayMs(),
      () => {
        if (startEpoch !== epoch() || props.armFromControllersAvailable === false) return;
        transferToolsOpen.set(false);
        void change({ kind: "armFromControllers" });
      },
      { audio: props.audio, soundType: "mounting" },
    );
  }

  return (
    <View testID="body-proportions-manual" class="min-h-0 flex-1 flex-col">
      <If when={isStandalone() || props.bindNextEnabled}>
        <ProportionsWorkspaceBar
          active="manual"
          wizard={!isStandalone()}
          includeGameOffsets={showGameOffsets()}
          gameOffsetsActive={props.gameOffsetsActive}
          developerMode={props.developerMode}
          disabled={locked()}
          router={props.router}
          t={t}
          bodyCheck={bodyCheck}
          onBeforeLayoutChange={animatePane}
        />
      </If>
      <View
        class="min-h-0 flex-1 flex-col lg:flex-row"
        onLayout={({ bounds }) => previewPane.setContainerWidth(bounds.size.width)}
      >
        <View
          class="min-h-0 min-w-0 flex-1 flex-col"
          onLayout={({ bounds }) => {
            previewOnLeft = bounds.origin.x > 0;
          }}
        >
          <View class="shrink-0 gap-2 border-b border-border px-4 py-2.5">
          <If when={!isStandalone() && !props.bindNextEnabled}>
            <View class="flex-row flex-wrap items-center justify-between gap-2">
              <Button
                size="sm" variant="ghost" icon="arrow-left" class="px-1"
                label={t("onboarding-manual_proportions-back-scaled")}
                onPress={() => goBack(props, "/onboarding/body-proportions/scaled")}
              />
              <BodyCheckHeaderAction controller={bodyCheck} onBeforeLayoutChange={animatePane} />
            </View>
          </If>
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <View class="flex-row flex-wrap items-center gap-1.5">
              <Button
                testID="proportions-toggle-grouped"
                size="sm" variant={grouped() ? "secondary" : "ghost"} icon="ruler"
                label={t(grouped() ? "onboarding-manual_proportions-grouped_proportions" : "onboarding-manual_proportions-all_proportions")}
                onPress={() => grouped.update((v) => !v)}
              />
              <Button
                testID="proportions-toggle-precise"
                size="sm" variant={precise() ? "secondary" : "ghost"} icon="sliders"
                label={t(precise() ? "onboarding-manual_proportions-precise_increment" : "onboarding-manual_proportions-normal_increment")}
                onPress={() => precise.update((v) => !v)}
              />
              <Button
                size="sm" variant="ghost" icon="reset"
                label={t("reset-reset_all")}
                disabled={!props.onResetDefaults || locked()}
                onPress={() => { void resetDefaults(); }}
              />
              <If when={props.developerMode === true && !isStandalone() && !props.bindNextEnabled}>
                <Button
                  size="sm" variant="ghost" icon="user"
                  label={t("onboarding-manual_proportions-fine_tuning_button")}
                  onPress={() => props.router.navigate("/onboarding/body-proportions/auto")}
                />
              </If>
            </View>
            <View class="min-w-0 max-w-full flex-row flex-wrap items-center gap-1.5">
              <Popover
                open={transferToolsOpen()}
                align="end"
                onOpenChange={(event) => transferToolsOpen.set(event.open)}
                popupClass="w-72 gap-2.5 p-3"
                trigger={
                  <Button
                    testID="proportions-transfer-tools"
                    size="sm"
                    variant={armsCountdown.counting() ? "primary" : "secondary"}
                    icon="more"
                    hasPopup
                    expanded={transferToolsOpen()}
                    class="pointer-coarse:min-h-12"
                    label={
                      armsCountdown.counting()
                        ? `${t("calibration-proportions-transfer-tools")} (${armsCountdown.counting()!.secondsLeft}s)`
                        : t("calibration-proportions-transfer-tools")
                    }
                  />
                }
              >
                <View class="gap-1.5">
                  <Button
                    testID="proportions-import"
                    size="sm" variant="ghost" icon="upload"
                    class="w-full justify-start pointer-coarse:min-h-12"
                    label={t("onboarding-manual_proportions-import")}
                    disabled={!props.onImport || locked()}
                    busy={transferring() === "import"}
                    onPress={() => { void transfer("import"); }}
                  />
                  <Button
                    testID="proportions-export"
                    size="sm" variant="ghost" icon="download"
                    class="w-full justify-start pointer-coarse:min-h-12"
                    label={t("onboarding-manual_proportions-export")}
                    disabled={!props.onExport || locked()}
                    busy={transferring() === "export"}
                    onPress={() => { void transfer("export"); }}
                  />
                  <If when={props.onExport}>
                    <View class="gap-1 px-1 pt-1">
                      <Text class="text-(length:--type-xs) text-muted-foreground">{t("calibration-proportions-export_format")}</Text>
                      <Select
                        testID="proportions-export-format"
                        size="sm"
                        class="w-full min-w-0"
                        accessibilityLabel={t("calibration-proportions-export_format")}
                        value={exportFormat()}
                        disabled={locked()}
                        items={[
                          { value: "current", title: t("calibration-proportions-export_format_current") },
                          { value: "v21", title: t("calibration-proportions-export_format_v21") },
                        ]}
                        onChange={({ value }) => { if (value === "current" || value === "v21") exportFormat.set(value); }}
                      />
                      <If when={exportFormat() === "v21"}>
                        <Text class="text-(length:--type-xs) text-muted-foreground">{t("calibration-proportions-export_v21_note")}</Text>
                      </If>
                    </View>
                  </If>
                </View>
                <View class="h-px bg-border" />
                <Button
                  testID="manual-arms-from-controllers"
                  size="sm"
                  variant={armsCountdown.counting() ? "primary" : "ghost"}
                  icon={armsCountdown.counting() ? undefined : "controller"}
                  class={`w-full justify-start pointer-coarse:min-h-12 ${armsCountdown.counting() ? "border border-ring" : ""}`.trim()}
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
                  disabled={
                    !props.onChangeProportions
                    || action.busy()
                    || !!transferring()
                    || fullResetPending()
                    || !!fullResetCountdown.counting()
                    || (!armsCountdown.counting() && props.armFromControllersAvailable === false)
                  }
                  onPress={runArmsFromControllers}
                />
              </Popover>
              <If when={props.onNext && !props.bindNextEnabled}>
                <Button size="sm" variant="primary" label={t("onboarding-continue")} onPress={() => goNext(props, "/onboarding/quiz/usage")} />
              </If>
            </View>
          </View>
          <CalibrationError message={action.error()} />
          <If when={transferMessage()}>
            {(message) => (
              <Text
                testID="proportions-transfer-status"
                accessibilityLiveRegion="polite"
                class="min-w-0 max-w-full select-text text-(length:--type-sm) text-foreground"
              >
                {message()}
              </Text>
            )}
          </If>
          <If when={!props.onChangeProportions}>
            <Text class="text-(length:--type-xs) text-muted-foreground">{t("calibration-proportions-editing_unavailable")}</Text>
          </If>
          <If when={!bodyCheck.globalHosted && showActiveBodyCheckBar()}>
            <BodyCheckActiveBar
              controller={bodyCheck}
              showQuickLayers={showQuickLayersInBar()}
              onBeforeLayoutChange={animatePane}
            />
          </If>
        </View>

        <Scroll class="min-h-0 flex-1" contentClass="gap-2 p-4">
          <If when={(props.proportions?.length ?? 0) > 0} else={
            <Text class="text-muted-foreground">{t("calibration-proportions-empty")}</Text>
          }>
            <MeasuredHeightsPanel
              t={t}
              epoch={epoch}
              byBone={byBone()}
              disabled={editingDisabled()}
              onSave={change}
              onSyncEyeHeight={props.onSaveHeight ? syncMeasuredEyeHeight : undefined}
            />
            <If when={grouped()}>
              <Each of={groups} key={(group) => group.id}>
                {(group) => <GroupRows group={group()} byBone={byBone()} t={t} precise={precise()} disabled={editingDisabled()} onSave={change} />}
              </Each>
            </If>
            <Each of={displayedLengths()} key={(row) => row.bone}>
              {(row) => <LengthRow measurement={row()} t={t} precise={precise()} disabled={editingDisabled()} onSave={change} />}
            </Each>
          </If>
        </Scroll>
      </View>

      <If when={dockedBodyCheck() && (Boolean(props.skeletonSlot) || showDockedBodyCheck())}>
        <PaneResizeHandle
          testID="proportions-preview-resize-handle"
          label={t("proportions-preview-resize")}
          class="border-s border-border bg-background"
          getStartWidth={previewPane.width}
          clampWidth={previewPane.clamp}
          widthDelta={(dx) => (previewOnLeft ? dx : -dx)}
          onDrag={previewPane.onDrag}
          onCommit={previewPane.onCommit}
          onCancel={previewPane.onCancel}
          onReset={previewPane.onReset}
        />
      </If>
      <If when={props.skeletonSlot} else={(
        <If when={showDockedBodyCheck()}>
          <View
            testID="body-check-docked-pane"
            style={{ width: previewPane.width() }}
            class="min-h-0 shrink-0 flex-col bg-background"
          >
            <BodyCheckPanel controller={bodyCheck} showHeader showHide onBeforeLayoutChange={animatePane} />
          </View>
        </If>
      )}>
        <View
          testID="manual-preview-pane"
          style={dockedBodyCheck() ? { width: previewPane.width() } : undefined}
          class={`${
            dockedBodyCheck()
              ? "h-auto border-t-0"
              : `${showActiveBodyCheckBar() ? "h-36 sm:h-40" : "h-52 sm:h-72"} w-full border-t`
          } shrink-0 flex-col border-border bg-background`}
        >
          <View class="shrink-0 flex-row items-center gap-2 p-3">
            <Button
              testID="manual-full-reset"
              variant="secondary"
              icon={fullResetCountdown.counting() ? undefined : "reset"}
              class={`min-h-12 flex-1 rounded-lg ${fullResetCountdown.counting() ? "border-2 border-ring" : ""}`.trim()}
              accessibilityLabel={t("reset-full")}
              label={fullResetCountdown.counting() ? `${fullResetCountdown.counting()!.secondsLeft}s` : t("reset-full")}
              busy={fullResetPending()}
              disabled={fullResetPending() || action.busy() || !!transferring() || !!armsCountdown.counting()}
              onPress={runFullReset}
            />
            <View class="min-h-12 items-center justify-center rounded-lg bg-secondary/80 px-4 py-2">
              <Text class="text-(length:--type-xs) text-muted-foreground">{t("calibration-height-skeleton")}</Text>
              <Text style={{ numberOfLines: 1 }} class="text-(length:--type-base) font-bold tabular-nums text-foreground">{heightReadout()}</Text>
            </View>
          </View>
          <If when={showBodyCheckTabs()}>
            <View class="shrink-0 border-t border-border px-3 py-2">
              <Tabs
                testID="body-check-pane-tabs"
                size="sm"
                options={[
                  { value: "vr", label: t("body-check-panel-tab") },
                  { value: "preview", label: t("body-check-preview-tab") },
                ]}
                value={bodyCheck.panelOpen() ? "vr" : "preview"}
                onChange={({ value }) => {
                  animatePane();
                  if (value === "vr") bodyCheck.openPanel();
                  else bodyCheck.hidePanel();
                }}
              />
            </View>
          </If>
          <If when={showDockedBodyCheck()} else={(
            <View class="relative min-h-0 flex-1 border-t border-border bg-viewport">
              {typeof props.skeletonSlot === "function" ? props.skeletonSlot() : props.skeletonSlot}
              <View class="absolute bottom-3 end-3 flex-row items-center gap-1.5">
                <If when={props.onResetCamera}>
                  <IconButton
                    testID="manual-reset-camera"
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
          )}>
            <BodyCheckPanel
              controller={bodyCheck}
              showHeader={!showBodyCheckTabs()}
              showHide={false}
              topBorder
              onBeforeLayoutChange={animatePane}
            />
          </If>
        </View>
      </If>
      <If when={!bodyCheck.globalHosted && bodyCheck.available() && !dockedBodyCheck()}>
        <BodyCheckDialog controller={bodyCheck} onBeforeLayoutChange={animatePane} />
      </If>
      </View>
    </View>
  );
}
