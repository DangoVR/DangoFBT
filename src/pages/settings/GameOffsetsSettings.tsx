import { batch, cleanup, computed, effect, signal, Text, untracked, View } from "nsh";
import { QuickCalibrationBar, type QuickMountingMethod, type QuickStepAlgorithm } from "../../components/QuickCalibrationBar";
import { Viewport3D, type ArmStatus } from "../../components/Viewport3D";
import { supportsSteamVrOutputs } from "../../lib/platformCapabilities";
import type { ResetCountdownAudio, ResetDelaysMs } from "../../lib/resetCountdown";
import type { AppRouter, Bone } from "../../store";
import { activeSettingHighlight } from "../../store/router";
import { AlertDialog, Button, Card, IconButton, Input, Slider, Switch } from "../../ui";
import { createAction, SettingsError, SettingsField, type SettingsFormProps } from "./SettingsControls";
import type { GameOffsetEdit, GameOffsets, GameProportions, RoutingCell } from "./settingsBackend";

export interface GameOffsetsSettingsProps extends SettingsFormProps {
  router?: AppRouter;
  audio?: ResetCountdownAudio;
  resetDelaysMs?: () => Partial<ResetDelaysMs>;
  onSelectMountingMethod?: (method: Exclude<QuickMountingMethod, "unknown">, algorithm?: QuickStepAlgorithm) => Promise<unknown> | void;
  /** True when mounted inside the unified Body Proportions workspace. */
  embeddedInWorkspace?: boolean;
}

const bones = ["Hip", "LeftFoot", "RightFoot", "LeftUpperLeg", "RightUpperLeg", "UpperChest", "LeftUpperArm", "RightUpperArm"] as const satisfies readonly Bone[];
const groups = [
  { id: "chest", first: 5, paired: false, hint: "torso" },
  { id: "hip", first: 0, paired: false, hint: "torso" },
  { id: "knee", first: 3, paired: true, hint: "knee" },
  { id: "foot", first: 1, paired: true, hint: "foot" },
  { id: "elbow", first: 6, paired: true, hint: "elbow" },
] as const;
const sections = ["arm", "leg", "torso"] as const;
type Section = typeof sections[number];
const neutral: GameProportions = {
  armPercent: 100, elbowShiftCm: 0, legPercent: 100, kneeShiftCm: 0,
  chestShiftCm: 0, shoulderPercent: 100, hipPercent: 100,
};
const proportionKeys = Object.keys(neutral) as (keyof GameProportions)[];
const differ = (a: GameProportions, b: GameProportions) => proportionKeys.some((key) => a[key] !== b[key]);
type Draft = Partial<Omit<GameOffsets, "enabled">>;
const views = ["live", "front", "side", "lift", "bend", "reach"] as const;
const axes = ["up", "forward"] as const;
type Axis = typeof axes[number];
type Points = GameOffsets["points"];
const equal = (a: Points[number], b: Points[number]) => a.up === b.up && a.forward === b.forward;
const displaced = (point: Points[number]) => point.up !== 0 || point.forward !== 0;
const routed = (cell: RoutingCell | undefined) => cell === "on" || cell === "required";

function outputChanged(saved: GameOffsets, next: GameOffsets) {
  const before = saved.enabled && saved.proportionsEnabled;
  const after = next.enabled && next.proportionsEnabled;
  if (differ(before ? saved : neutral, after ? next : neutral)) return true;
  const oldPoints = saved.enabled && saved.pointsEnabled;
  const newPoints = next.enabled && next.pointsEnabled;
  if (oldPoints !== newPoints) return (newPoints ? next : saved).points.some(displaced);
  return newPoints && next.points.some((point, i) => !equal(point, saved.points[i]!));
}

function destination(props: SettingsFormProps, bone: Bone) {
  const { settings, store: { t } } = props;
  const matrix = settings?.routing?.();
  if (!matrix) return t("settings-routing-output-badge-unavailable");
  const row = matrix[bone];
  const values = settings?.values?.();
  const labels: string[] = [];
  if (supportsSteamVrOutputs() && routed(row?.driver)) {
    const state = values?.driverEnabled === false || values?.driverTrackerOutput === false
      ? "disabled" : settings?.driverBindings?.() ?? "unavailable";
    labels.push(`${t("settings-routing-output-driver")} (${t(`settings-driver-status-badge-${state}`)})`);
  }
  if (routed(row?.vrchat)) {
    const state = values?.vrcEnabled === false ? "disabled" : settings?.vrcOscStatus?.()?.outputState ?? "unknown";
    labels.push(`${t("settings-routing-output-vrc_osc")} (${t(`settings-osc-vrchat-status-badge-${state}`)})`);
  }
  return labels.join(" · ") || t("game-offsets-unrouted");
}

export function GameOffsetsSettings(props: GameOffsetsSettingsProps) {
  const avatarId = computed(() => props.settings?.vrcOscStatus?.()?.avatarId || null);
  const discarded = signal(false);
  const saved = computed<GameOffsetEdit | null>(() => {
    const base = props.settings?.gameOffsets?.();
    if (!base) return null;
    const id = avatarId();
    const override = id && props.settings?.gameAvatars?.()?.[id];
    return id && override ? { ...base, ...override, avatarId: id } : base;
  });
  return (
    <If when={!!saved() && !!props.settings?.setGameOffsets && !!props.settings.gameOffsetLimits?.()} else={
      <Text class="text-(length:--type-sm) text-muted-foreground">{props.store.t("game-offsets-unavailable")}</Text>
    }>
      <Each of={[`${props.store.profileEpoch()}:${avatarId() ?? ""}`]} key={(key) => key}>
        {() => <Editor
          store={props.store}
          settings={props.settings}
          router={props.router}
          audio={props.audio}
          resetDelaysMs={props.resetDelaysMs}
          onSelectMountingMethod={props.onSelectMountingMethod}
          embeddedInWorkspace={props.embeddedInWorkspace}
          saved={saved()!}
          avatarId={avatarId()}
          discarded={discarded()}
          onDiscarded={discarded.set}
        />}
      </Each>
    </If>
  );
}

function ProportionSlider(props: {
  id: string;
  label: string;
  unit: string;
  min: number;
  max: number;
  step: 1 | 0.1;
  value: number;
  disabled: boolean;
  onChange: (value: number) => void;
}) {
  const change = (value: number) => props.onChange(Math.max(props.min, Math.min(props.max, Number(value.toFixed(1)))));
  return (
    <View class="min-w-0 gap-1">
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <Text class="text-(length:--type-sm) font-semibold text-foreground">{props.label}</Text>
        <Text class="text-(length:--type-sm) tabular-nums font-semibold text-foreground">
          {props.step === 1 ? `${props.value}%` : `${props.value > 0 ? "+" : ""}${props.value.toFixed(1)} ${props.unit}`}
        </Text>
      </View>
      <View class="min-w-0 flex-row items-center gap-2">
        <IconButton testID={`${props.id}-less`} size="sm" icon="minus" variant="secondary"
          accessibilityLabel={`${props.label} −${props.step} ${props.unit}`} disabled={props.disabled || props.value <= props.min}
          onPress={() => change(props.value - props.step)} />
        <Slider class="min-w-0 flex-1" testID={`${props.id}-slider`} min={props.min} max={props.max} step={props.step}
          accessibilityLabel={props.label} value={props.value} disabled={props.disabled}
          onChange={({ value }) => change(Number(value))} />
        <IconButton testID={`${props.id}-more`} size="sm" icon="plus" variant="secondary"
          accessibilityLabel={`${props.label} +${props.step} ${props.unit}`} disabled={props.disabled || props.value >= props.max}
          onPress={() => change(props.value + props.step)} />
      </View>
    </View>
  );
}

function Editor(props: GameOffsetsSettingsProps & {
  saved: GameOffsetEdit;
  avatarId: string | null;
  discarded: boolean;
  onDiscarded: (discarded: boolean) => void;
}) {
  const t = props.store.t;
  const epoch = props.store.profileEpoch();
  const limits = props.settings!.gameOffsetLimits!()!;
  const avatar = props.avatarId;
  const general = signal(false);
  const editingGeneral = () => !!props.saved.avatarId && general();
  const saved = () => editingGeneral() ? props.settings!.gameOffsets!()! : props.saved;
  const profiles = signal<Record<string, GameProportions> | null>(null);
  const deleting = signal<string | null>(null);
  const profileIds = computed(() => Object.keys(profiles() ?? {}));
  const fields: Record<Section, readonly { key: keyof GameProportions; id: string; label: string }[]> = {
    arm: [
      { key: "armPercent", id: "arm", label: "arm-length" },
      { key: "elbowShiftCm", id: "elbow-shift", label: "elbow-shift" },
    ],
    leg: [
      { key: "legPercent", id: "leg", label: "leg-length" },
      { key: "kneeShiftCm", id: "knee-shift", label: "knee-shift" },
    ],
    torso: [
      { key: "chestShiftCm", id: "chest-shift", label: "chest-shift" },
      { key: "shoulderPercent", id: "shoulder-width", label: "shoulder-width" },
      { key: "hipPercent", id: "hip-width", label: "hip-width" },
    ],
  };
  const action = createAction();
  const notice = signal<"saved" | "recalibrate" | null>(null);
  const selection = signal<typeof groups[number] | Section>(groups[1]);
  const group = () => {
    const selected = selection();
    return selected === "arm" ? groups[4] : selected === "leg" ? groups[2] : selected === "torso" ? groups[0] : selected;
  };
  const proportions = () => typeof selection() === "string";
  const section = (): Section => {
    const selected = selection();
    return typeof selected === "string" ? selected : "torso";
  };
  const arms = () => selection() === "arm";
  const side = signal<0 | 1>(0);
  const index = () => group().first + (group().paired ? side() : 0);
  const bone = () => bones[index()]!;
  const linkOverrides = signal<Partial<Record<number, boolean>>>({});
  const linked = () => group().paired && (linkOverrides()[group().first]
    ?? equal(props.saved.points[group().first]!, props.saved.points[group().first + 1]!));
  const draft = signal<Draft>({});
  const offsets = computed(() => ({ ...saved(), ...draft(), currentAvatarId: avatar }));
  const points = () => offsets().points;
  const limbStatus = signal<readonly ArmStatus[]>([]);
  const sectionChanged = computed(() => fields[section()].some(({ key }) => offsets()[key] !== neutral[key]));
  function resetSection() {
    const values: Draft = {};
    for (const { key } of fields[section()]) values[key] = neutral[key];
    patch(values);
  }
  const selected = () => points()[index()]!;
  const text = { up: signal<string | null>(null), forward: signal<string | null>(null) };
  const error = { up: signal(false), forward: signal(false) };
  const blocked = () => error.up() || error.forward();
  const sharedChanged = computed(() => {
    const next = offsets();
    const base = props.saved;
    return next.proportionsEnabled !== base.proportionsEnabled || next.pointsEnabled !== base.pointsEnabled
      || next.points.some((p, i) => !equal(p, base.points[i]!));
  });
  const proportionsChanged = computed(() => differ(offsets(), saved()));
  const changed = () => proportionsChanged() || sharedChanged();
  const mixed = () => !!props.saved.avatarId && !editingGeneral() && proportionsChanged() && sharedChanged();
  const dirty = () => blocked() || changed();
  const scope = (i: number) => i === index() || (linked() && (i === group().first || i === group().first + 1));
  const canReset = () => blocked() || points().some((p, i) => scope(i) && displaced(p));
  const live = computed(() => !props.store.trackingPaused() && props.store.trackerKeys().some((key) => {
    const tracker = props.store.tracker(key);
    return tracker?.assignedBone && tracker.status.kind === "Active" && tracker.status.status === "Ok";
  }));
  const pose = signal<typeof views[number]>("live");
  const example = () => arms() ? "bend" : selection() === "leg" ? "lift" : "front";
  const view = () => pose() === "live" && !live() ? example() : pose();
  const detail = signal(false);
  const wide = signal(false);
  const route = computed(() => destination(props, bone()));

  const previewFailed = signal(false);
  const previewMode = computed(() => props.settings?.gameOffsetsActive?.() === false
    ? "away" : props.saved.enabled ? "live" : "disabled");
  let previewing = false;

  function updatePreview(active = previewMode() === "live") {
    const send = props.settings?.previewGameOffsets;
    if (!send || epoch === null || epoch !== props.store.profileEpoch()) return;
    previewFailed.set(false);
    if (active && !blocked() && changed()) {
      try {
        send(offsets(), epoch);
        previewing = true;
        return;
      } catch {
        previewFailed.set(true);
      }
    }
    if (!previewing) return;
    try {
      send(null, epoch);
      previewing = false;
    } catch {
      previewFailed.set(true);
    }
  }

  effect(() => {
    const mode = previewMode();
    untracked(() => {
      if (mode === "away") {
        discard();
        profiles.set(null);
        deleting.set(null);
        general.set(false);
        props.onDiscarded(false);
      } else updatePreview(mode === "live");
    });
  });
  async function promptConfirmLeave(): Promise<boolean> {
    const canSave = !blocked() && !action.pending();
    const actions: { id: string; label: string; role?: "cancel" | "destructive" }[] = [
      { id: "cancel", label: t("settings-profiles-cancel"), role: "cancel" },
      { id: "discard", label: t("game-offsets-leave_discard"), role: "destructive" },
    ];
    if (canSave) {
      actions.push({ id: "save", label: t("game-offsets-leave_save") });
    }
    const result = await AlertDialog.show({
      title: t("game-offsets-leave_title"),
      description: t("game-offsets-leave_desc"),
      actions,
      closeOnEscape: true,
    });
    if (result.action === "save") {
      return await save(offsets(), true);
    }
    if (result.action === "discard") {
      discard();
      return true;
    }
    return false;
  }

  function confirmLeave(): boolean | Promise<boolean> {
    if (!dirty()) return true;
    return promptConfirmLeave();
  }

  const unregisterLeaveGuard = props.router?.registerBeforeNavigate?.(confirmLeave);
  cleanup(() => {
    unregisterLeaveGuard?.();
    if (dirty()) props.onDiscarded(true);
    updatePreview(false);
  });

  function clearText() {
    for (const axis of axes) {
      text[axis].set(null);
      error[axis].set(false);
    }
  }

  function select(next: typeof groups[number], nextSide: 0 | 1) {
    if (blocked()) return;
    clearText();
    if (proportions() && pose() === "live" && !live()) pose.set(example());
    selection.set(next);
    side.set(nextSide);
  }

  function pick(i: number) {
    const next = groups.find((item) => i === item.first || (item.paired && i === item.first + 1));
    if (next) select(next, next.paired ? (i === next.first ? 0 : 1) : side());
  }

  function selectSection(next: Section) {
    if (blocked()) return;
    clearText();
    selection.set(next);
    detail.set(false);
    if (pose() !== "live" && !(next === "arm" && pose() === "reach")) pose.set(example());
  }

  function patch(values: Draft) {
    props.onDiscarded(false);
    deleting.set(null);
    action.clearError();
    notice.set(null);
    draft.set({ ...draft(), ...values });
    updatePreview();
  }

  effect(() => {
    const highlight = activeSettingHighlight();
    if (highlight?.route !== "/settings/game-offsets") return;
    const match = groups.find((item) => t(`game-offsets-${item.id}`) === highlight.label);
    if (match) untracked(() => select(match, 0));
    else {
      const target = sections.find((id) => highlight.label === t(`game-offsets-${id}`)
        || fields[id].some(({ label }) => highlight.label === t(`game-offsets-${label}`)));
      if (target) untracked(() => selectSection(target));
    }
  });

  function edit(axis: Axis, raw: string | number) {
    action.clearError();
    notice.set(null);
    const input = typeof raw === "string" ? raw.trim().replace(",", ".") : raw.toFixed(1);
    const value = Number(input);
    text[axis].set(typeof raw === "string" ? raw : null);
    error[axis].set(!/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)$/.test(input) || Math.abs(value) > limits.cm);
    if (error[axis]()) return;
    editPoints({ [axis]: value });
  }

  function editPoints(values: Partial<Points[number]>) {
    patch({ points: points().map((p, i) => scope(i) ? { ...p, ...values } : p) });
  }

  function resetPoints() {
    clearText();
    editPoints({ up: 0, forward: 0 });
  }

  function discard() {
    updatePreview(false);
    if (previewing) return;
    clearText();
    draft.set({});
    action.clearError();
    notice.set(null);
  }

  function applyDraft() {
    if (dirty() && !blocked()) void save(offsets(), true);
  }

  function saveAvatar() {
    if (!avatar || blocked() || editingGeneral()) return;
    const { points, pointsEnabled, proportionsEnabled } = props.saved;
    void save({ ...offsets(), avatarId: avatar, points, pointsEnabled, proportionsEnabled }, true, sharedChanged());
  }

  function loadProfiles() {
    if (epoch === null || epoch !== props.store.profileEpoch()) return;
    void action.run(async () => profiles.set(props.settings!.listGameAvatars!(epoch)));
  }

  function removeProfile(id: string) {
    if (dirty() || deleting() !== id) return;
    void save({ ...props.settings!.gameOffsets!()!, currentAvatarId: avatar, avatarId: id, removeAvatar: true }, true);
  }

  async function save(next: GameOffsetEdit & { currentAvatarId: string | null }, apply: boolean, keepShared = false): Promise<boolean> {
    if (action.pending() || epoch !== props.store.profileEpoch() || avatar !== props.avatarId) return false;
    const before = props.saved;
    const remaining = keepShared ? {
      points: offsets().points, pointsEnabled: offsets().pointsEnabled, proportionsEnabled: offsets().proportionsEnabled,
    } : null;
    notice.set(null);
    const ok = await action.run(() => props.settings!.setGameOffsets!(next, epoch));
    if (!ok || epoch !== props.store.profileEpoch() || avatar !== props.avatarId) return false;
    batch(() => {
      props.onDiscarded(false);
      deleting.set(null);
      if (apply) {
        previewing = false;
        discard();
        if (remaining) patch(remaining);
      }
      if (next.removeAvatar && next.avatarId === avatar) general.set(false);
      notice.set(outputChanged(before, props.saved) ? "recalibrate" : apply && !next.enabled ? "saved" : null);
    });
    if (apply && profiles() && next.avatarId) loadProfiles();
    return true;
  }

  function openBodyProportions() {
    props.router?.navigate("/onboarding/body-proportions/manual", { alonePage: true });
  }

  return (
    <View class="min-w-0 gap-3 pb-3" onLayout={({ bounds }) => wide.set(bounds.size.width >= 640)}>
      <Card class="p-0">
        <SettingsField inlineControl label={t("game-offsets-enabled")} description={t("game-offsets-description")}>
          <Switch testID="game-offsets-enabled" accessibilityLabel={t("game-offsets-enabled")}
            checked={props.saved.enabled} disabled={action.pending()}
            onChange={({ checked }) => void save({ ...props.saved, enabled: checked, currentAvatarId: avatar }, false)} />
        </SettingsField>
        <View class="min-w-0 flex-row flex-wrap items-center gap-x-3 gap-y-1 px-3 pb-2">
          <Switch size="sm" testID="game-offsets-proportions-enabled" label={t("game-offsets-proportions-enabled")}
            class={activeSettingHighlight()?.label === t("game-offsets-proportions-enabled") ? "bg-primary/15 ring-1 ring-primary" : ""}
            checked={offsets().proportionsEnabled} disabled={blocked() || action.pending()}
            onChange={({ checked }) => patch({ proportionsEnabled: checked })} />
          <Switch size="sm" testID="game-offsets-points-enabled" label={t("game-offsets-points-enabled")}
            class={activeSettingHighlight()?.label === t("game-offsets-points-enabled") ? "bg-primary/15 ring-1 ring-primary" : ""}
            checked={offsets().pointsEnabled} disabled={blocked() || action.pending()}
            onChange={({ checked }) => patch({ pointsEnabled: checked })} />
        </View>
        <QuickCalibrationBar
          store={props.store}
          router={props.router}
          mountingMethod={() => props.settings?.values?.()?.mountingMethod}
          resetMountingFeet={() => props.settings?.values?.()?.resetMountingFeet === true}
          onSelectMountingMethod={props.onSelectMountingMethod}
          audio={props.audio}
          resetDelaysMs={props.resetDelaysMs}
          trailing={!props.embeddedInWorkspace && props.router ? () => (
            <Button
              testID="game-offsets-open-proportions"
              size="sm"
              variant="ghost"
              icon="ruler"
              label={t("game-offsets-open_proportions")}
              onPress={openBodyProportions}
            />
          ) : undefined}
        />
      </Card>
      <View class="flex-row flex-wrap gap-1.5">
        <Each of={groups} key={(item) => item.id}>
          {(item) => (
            <Button testID={`game-offsets-${item().id}`} label={t(`game-offsets-${item().id}`)}
              selected={selection() === item()} variant={selection() === item() ? "primary" : "secondary"}
              disabled={blocked()} onPress={() => select(item(), side())} />
          )}
        </Each>
        <Each of={sections} key={(id) => id}>
          {(id) => (
            <Button testID={`game-offsets-${id()}`} label={t(`game-offsets-${id()}`)} selected={selection() === id()}
              variant={selection() === id() ? "primary" : "secondary"} disabled={blocked()} onPress={() => selectSection(id())} />
          )}
        </Each>
      </View>
      <View class={wide() ? "min-w-0 flex-row items-start gap-4" : "min-w-0 gap-3"}>
        <View class={wide() ? "min-w-0 flex-1 gap-2" : "min-w-0 gap-2"}>
          <Viewport3D testID="game-offsets-preview" scene="skeleton" t={t}
            class={wide() ? "h-72 rounded-xl" : "h-56 rounded-xl"}
            resetCamera={(detail() ? index() + 1 : 0) * views.length + views.indexOf(view())}
            gamePoint={{
              bone: bone(), points: points(), view: view(), detail: detail(), armPercent: offsets().armPercent,
              elbowShiftCm: offsets().elbowShiftCm, kneeShiftCm: offsets().kneeShiftCm,
              legPercent: offsets().legPercent, chestShiftCm: offsets().chestShiftCm,
              shoulderPercent: offsets().shoulderPercent, hipPercent: offsets().hipPercent,
              proportionsEnabled: offsets().proportionsEnabled, pointsEnabled: offsets().pointsEnabled,
            }}
            onGamePick={pick} onArmStatus={limbStatus.set} />
          <View class="flex-row flex-wrap items-center gap-x-3 gap-y-1">
            <Text class="text-(length:--type-sm) font-semibold text-foreground">{t(view() === "live" ? "game-offsets-live" : "game-offsets-example")}</Text>
            <View class="flex-row items-center gap-1.5">
              <View class="size-2.5 rounded-full border-2 border-foreground" />
              <Text class="text-(length:--type-xs) text-foreground">{t("game-offsets-original")}</Text>
            </View>
            <View class="flex-row items-center gap-1.5">
              <View class="size-2.5 rounded-full bg-foreground" />
              <Text class="text-(length:--type-xs) text-foreground">{t("game-offsets-draft")}</Text>
            </View>
            <View class="flex-row items-center gap-1.5">
              <View class="h-1.5 w-4 rounded-full border border-viewport bg-game-chain" />
              <Text class="text-(length:--type-xs) text-foreground">{t("game-offsets-chain")}</Text>
            </View>
          </View>
          <View class="flex-row flex-wrap items-center gap-1.5">
            <Each of={views} key={(id) => id}>
              {(id) => (
                <Button size="sm" testID={`game-offsets-view-${id()}`} label={t(`game-offsets-${id()}`)}
                  selected={view() === id()} variant={view() === id() ? "primary" : "secondary"}
                  disabled={id() === "live" && !live()} onPress={() => pose.set(id())} />
              )}
            </Each>
          </View>
          <If when={!proportions()}>
            <Switch size="sm" testID="game-offsets-detail" label={t("game-offsets-detail")} checked={detail()}
              onChange={({ checked }) => detail.set(checked)} />
          </If>
          <If when={!detail()}>
            <Text class="text-(length:--type-xs) text-muted-foreground">{t("game-offsets-pick")}</Text>
          </If>
        </View>
        <View class={wide() ? "min-w-0 flex-1 gap-3" : "min-w-0 gap-3"}>
          <If when={proportions()} else={<>
          <If when={group().paired}>
            <View class="flex-row flex-wrap items-center gap-2">
              <Each of={[0, 1] as const} key={(i) => i}>
                {(i) => (
                  <Button size="sm" testID={`game-offsets-side-${i()}`} selected={side() === i()}
                    label={t(i() ? "onboarding-assign_trackers-side-right" : "onboarding-assign_trackers-side-left")}
                    variant={side() === i() ? "primary" : "secondary"} disabled={blocked()}
                    onPress={() => select(group(), i())} />
                )}
              </Each>
              <Switch size="sm" testID="game-offsets-link" label={t("game-offsets-link")} checked={linked()}
                disabled={blocked()} onChange={({ checked }) => linkOverrides.set({ ...linkOverrides(), [group().first]: checked })} />
            </View>
          </If>
          <Text testID="game-offsets-destination" class="text-(length:--type-sm) font-semibold text-foreground">
            {`${t("settings-routing-outputs")}: ${route()}`}
          </Text>
          <Each of={axes} key={(axis) => axis}>
            {(axis) => (
              <View class="gap-1">
                <Text class="text-(length:--type-sm) font-semibold text-foreground">{t(`game-offsets-${axis()}`)}</Text>
                <View class="flex-row items-center gap-2">
                  <Slider class="min-w-0 flex-1" testID={`game-offsets-${axis()}-slider`} min={-limits.cm} max={limits.cm} step={0.1}
                    accessibilityLabel={t(`game-offsets-${axis()}`)} value={selected()[axis()]} disabled={action.pending()}
                    onChange={({ value }) => edit(axis(), Number(value))} />
                  <Input class="w-24 text-center tabular-nums" testID={`game-offsets-${axis()}`}
                    accessibilityLabel={`${t(`game-offsets-${axis()}`)} (${t("unit-cm")})`}
                    value={text[axis()]() ?? String(Number(selected()[axis()].toFixed(5)))} disabled={action.pending()}
                    onSubmit={applyDraft}
                    onKeyDown={({ key }) => { if (key === "Escape") discard(); }}
                    selectTextOnFocus keyboardType="numbers-and-punctuation" autoCorrect={false} autoCapitalize="none" returnKeyType="done"
                    onChange={({ value }) => edit(axis(), value)} />
                  <Text class="text-(length:--type-sm) text-muted-foreground">{t("unit-cm")}</Text>
                </View>
                <SettingsError message={error[axis()]() ? t("game-offsets-invalid", { cm: limits.cm }) : null} />
              </View>
            )}
          </Each>
          <Text class="text-(length:--type-sm) leading-relaxed text-muted-foreground">{t(`game-offsets-${group().hint}-hint`)}</Text>
          <Button class="self-start" testID="game-offsets-reset" icon="rotate-ccw" variant="ghost"
            label={t(linked() ? "game-offsets-reset-pair" : "game-offsets-reset")}
            disabled={!canReset() || action.pending()} onPress={resetPoints} />
          </>}>
            <View class="min-w-0 gap-2">
              <Each of={fields[section()]} key={(field) => field.key}>
                {(field) => {
                  const key = field().key;
                  const percent = neutral[key] === 100;
                  const leg = key === "legPercent";
                  return (
                    <View class="gap-1">
                      <ProportionSlider id={`game-${field().id}`} label={t(`game-offsets-${field().label}`)}
                        unit={percent ? "%" : t("unit-cm")} step={percent ? 1 : 0.1}
                        min={leg ? limits.legMin : percent ? limits.armMin : -limits.shiftCm}
                        max={leg ? limits.legMax : percent ? limits.armMax : limits.shiftCm}
                        value={offsets()[key]} disabled={action.pending()} onChange={(value) => patch({ [key]: value })} />
                      <If when={percent && selection() !== "torso"}>
                        <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                          {t("game-offsets-arm-saved", { percent: saved()[key] })}
                        </Text>
                      </If>
                    </View>
                  );
                }}
              </Each>
              <Text class="text-(length:--type-sm) leading-relaxed text-muted-foreground">
                {t(section() === "torso" ? "game-offsets-chest-shift-hint" : `game-offsets-${section()}-hint`)}
              </Text>
              <Button class="self-start" testID={`game-${section()}-reset`} icon="rotate-ccw" variant="ghost"
                label={t(`game-offsets-${section()}-reset`)} disabled={action.pending() || !sectionChanged()}
                onPress={resetSection} />
            </View>
            <Each of={[0, 1] as const} key={(i) => i}>
              {(i) => {
                const torso = () => section() === "torso";
                const name = () => torso() ? t(i() ? "game-offsets-hip" : "game-offsets-chest")
                  : t(i() ? "onboarding-assign_trackers-side-right" : "onboarding-assign_trackers-side-left");
                const status = () => {
                  if (torso() || !offsets().proportionsEnabled) return null;
                  const state = limbStatus()[(arms() ? 0 : 2) + i()];
                  if (!state || state === "neutral") return null;
                  if (!arms()) return t(state === "adjusted" ? "game-offsets-leg-adjusted" : "game-offsets-leg-fallback", { side: name() });
                  if (typeof state === "object") return t("game-offsets-arm-gap", { side: name(), cm: state.gapCm });
                  return t(`game-offsets-arm-${state}`, { side: name() });
                };
                return (
                  <View class="gap-1">
                    <Text class="text-(length:--type-sm) font-semibold text-foreground">
                      {`${name()} · ${destination(props, bones[torso() ? groups[i()].first : group().first + i()]!)}`}
                    </Text>
                    <If when={status()}>
                      {(message) => <Text class="text-(length:--type-sm) text-muted-foreground">{message()}</Text>}
                    </If>
                  </View>
                );
              }}
            </Each>
          </If>
        </View>
      </View>
      <View class="min-w-0 gap-1 border-t border-border pt-3">
        <If when={props.discarded}>
          <Text accessibilityLiveRegion="polite" class="text-(length:--type-sm) text-foreground">{t("game-offsets-discarded")}</Text>
        </If>
        <View class="flex-row flex-wrap items-center gap-2">
          <View class="min-w-48 flex-1 gap-1">
            <Text class="text-(length:--type-sm) font-semibold text-foreground">
              {t(!avatar ? "game-offsets-no-avatar" : !props.saved.avatarId || editingGeneral() ? "game-offsets-general" : "game-offsets-avatar")}
            </Text>
            <If when={avatar}>
              <Text class="text-(length:--type-sm) text-foreground">{avatar}</Text>
            </If>
          </View>
          <If when={props.saved.avatarId}>
            <Switch testID="game-offsets-edit-general" label={t("game-offsets-edit-general")}
              checked={editingGeneral()} disabled={dirty() || action.pending()}
              onChange={({ checked }) => { discard(); general.set(checked); }} />
          </If>
        </View>
        <If when={editingGeneral()}>
          <Text class="text-(length:--type-sm) text-foreground">{t("game-offsets-override-kept")}</Text>
        </If>
        <Text class="text-(length:--type-xs) text-muted-foreground">{t("game-offsets-shared")}</Text>
      </View>
      <View class="flex-row flex-wrap items-center justify-end gap-2">
        <If when={dirty()}>
          <Text class="min-w-24 flex-1 text-(length:--type-sm) font-medium text-foreground">
            {t(sharedChanged() ? "game-offsets-shared-dirty" : "game-offsets-dirty")}
          </Text>
        </If>
        <Button testID="game-offsets-cancel" label={t("settings-profiles-cancel")} disabled={!dirty() || action.pending()} onPress={discard} />
        <If when={avatar && (!props.saved.avatarId || mixed())}>
          <Button testID="game-offsets-avatar-save" label={t("game-offsets-avatar-save")}
            disabled={action.pending() || blocked()} onPress={saveAvatar} />
        </If>
        <Button testID="game-offsets-apply" label={t(mixed() ? "game-offsets-save-all" : "game-offsets-apply")} variant="primary"
          disabled={!dirty() || blocked() || action.pending()}
          onPress={applyDraft} />
      </View>
      <SettingsError message={previewFailed() || action.error() !== null ? t("game-offsets-failed") : null} />
      <If when={notice()}>
        {(id) => <Text accessibilityLiveRegion="polite" class="text-(length:--type-sm) text-foreground">{t(`game-offsets-${id()}`)}</Text>}
      </If>
      <View class="min-w-0 gap-2">
        <View class="flex-row flex-wrap items-center gap-2">
          <If when={props.settings?.listGameAvatars}>
            <Button testID="game-offsets-profiles" label={t("game-offsets-profiles")} selected={!!profiles()}
              icon={profiles() ? "chevron-up" : "chevron-down"} disabled={action.pending() || epoch === null}
              onPress={() => { deleting.set(null); if (profiles()) profiles.set(null); else loadProfiles(); }} />
          </If>
          <If when={avatar && props.settings?.clearGameAvatar}>
            <Button testID="game-offsets-clear-avatar" label={t("game-offsets-clear-avatar")}
              disabled={dirty() || action.pending() || epoch === null}
              onPress={() => { if (epoch !== null) void action.run(() => props.settings!.clearGameAvatar!(epoch)); }} />
          </If>
        </View>
        <If when={avatar && props.settings?.clearGameAvatar}>
          <Text class="text-(length:--type-xs) text-muted-foreground">{t("game-offsets-clear-hint")}</Text>
        </If>
        <If when={profiles() && !profileIds().length}>
          <Text class="text-(length:--type-sm) text-muted-foreground">{t("game-offsets-empty-profiles")}</Text>
        </If>
        <Each of={profileIds()} key={(id) => id}>
          {(id) => (
            <View class="min-w-0 flex-row flex-wrap items-center gap-2 border-t border-border pt-2">
              <Text class="min-w-48 flex-1 text-(length:--type-sm) text-foreground">
                {deleting() === id() ? t("settings-profiles-delete_confirm", { name: id() }) : id()}
              </Text>
              <If when={deleting() === id()} else={<>
                <Button size="sm" testID={`game-offsets-copy-${id()}`} label={t("game-offsets-copy")}
                  disabled={blocked() || action.pending()} onPress={() => patch(profiles()![id()]!)} />
                <Button size="sm" testID={`game-offsets-delete-${id()}`} label={t("settings-profiles-delete")}
                  disabled={dirty() || action.pending()} onPress={() => deleting.set(id())} />
              </>}>
                <Button size="sm" variant="destructive" testID={`game-offsets-confirm-${id()}`} label={t("settings-profiles-delete_action")}
                  disabled={dirty() || action.pending()} onPress={() => removeProfile(id())} />
                <Button size="sm" variant="ghost" label={t("settings-profiles-cancel")}
                  disabled={action.pending()} onPress={() => deleting.set(null)} />
              </If>
            </View>
          )}
        </Each>
      </View>
      <VrchatModes store={props.store} settings={props.settings} />
    </View>
  );
}

function VrchatModes(props: SettingsFormProps) {
  const t = props.store.t;
  const current = (id: string, key: string) => {
    const value = props.settings?.vrcWarnings?.()?.find((item) => item.id === id)?.current;
    return `${t(key)}: ${!value || value === "—" ? t(`${key}-UNKNOWN`) : value}`;
  };
  return (
    <View class="min-w-0 gap-1 border-t border-border pt-2">
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <Text class="text-(length:--type-sm) font-semibold text-foreground">{t("game-offsets-modes")}</Text>
        <If when={props.settings?.refreshVrcWarnings}>
          <Button testID="game-offsets-reread" size="sm" label={t("game-offsets-reread")}
            onPress={() => props.settings!.refreshVrcWarnings!()} />
        </If>
      </View>
      <View class="flex-row flex-wrap gap-x-4 gap-y-1">
        <Text class="text-(length:--type-sm) text-foreground">{current("avatarMeasurementTypeOk", "vrc_config-avatar_measurement_type")}</Text>
        <Text class="text-(length:--type-sm) text-foreground">{current("spineModeOk", "vrc_config-spine_mode")}</Text>
      </View>
      <Text class="text-(length:--type-sm) leading-relaxed text-muted-foreground">{t("game-offsets-modes-hint")}</Text>
    </View>
  );
}
