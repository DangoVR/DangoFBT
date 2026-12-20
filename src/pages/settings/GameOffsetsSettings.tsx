import { batch, cleanup, computed, effect, signal, Text, untracked, View } from "nsh";
import { Viewport3D, type ArmStatus } from "../../components/Viewport3D";
import { supportsSteamVrOutputs } from "../../lib/platformCapabilities";
import type { Bone } from "../../store";
import { activeSettingHighlight } from "../../store/router";
import { Button, Card, IconButton, Input, Slider, Switch } from "../../ui";
import { createAction, SettingsError, SettingsField, type SettingsFormProps } from "./SettingsControls";
import type { GameOffsets, RoutingCell } from "./settingsBackend";

const bones = ["Hip", "LeftFoot", "RightFoot", "LeftUpperLeg", "RightUpperLeg", "UpperChest", "LeftUpperArm", "RightUpperArm"] as const satisfies readonly Bone[];
const groups = [
  { id: "chest", first: 5, paired: false, hint: "torso" },
  { id: "hip", first: 0, paired: false, hint: "torso" },
  { id: "knee", first: 3, paired: true, hint: "knee" },
  { id: "foot", first: 1, paired: true, hint: "foot" },
  { id: "elbow", first: 6, paired: true, hint: "elbow" },
] as const;
const limbs = ["arm", "leg"] as const;
type Limb = typeof limbs[number];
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
  if ((before ? saved.armPercent : 100) !== (after ? next.armPercent : 100)
    || (before ? saved.elbowShiftCm : 0) !== (after ? next.elbowShiftCm : 0)
    || (before ? saved.kneeShiftCm : 0) !== (after ? next.kneeShiftCm : 0)) return true;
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

export function GameOffsetsSettings(props: SettingsFormProps) {
  const saved = () => props.settings?.gameOffsets?.();
  return (
    <If when={!!saved() && !!props.settings?.setGameOffsets && !!props.settings.gameOffsetLimits?.()} else={
      <Text class="text-(length:--type-sm) text-muted-foreground">{props.store.t("game-offsets-unavailable")}</Text>
    }>
      <Each of={[props.store.profileEpoch()]} key={(epoch) => String(epoch)}>
        {() => <Editor store={props.store} settings={props.settings} saved={saved()!} />}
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

function Editor(props: SettingsFormProps & { saved: GameOffsets }) {
  const t = props.store.t;
  const epoch = props.store.profileEpoch();
  const limits = props.settings!.gameOffsetLimits!()!;
  const action = createAction();
  const notice = signal<"saved" | "recalibrate" | null>(null);
  const selection = signal<typeof groups[number] | Limb>(groups[1]);
  const group = () => {
    const selected = selection();
    return selected === "arm" ? groups[4] : selected === "leg" ? groups[2] : selected;
  };
  const proportions = () => typeof selection() === "string";
  const arms = () => selection() === "arm";
  const side = signal<0 | 1>(0);
  const index = () => group().first + (group().paired ? side() : 0);
  const bone = () => bones[index()]!;
  const linkOverrides = signal<Partial<Record<number, boolean>>>({});
  const linked = () => group().paired && (linkOverrides()[group().first]
    ?? equal(props.saved.points[group().first]!, props.saved.points[group().first + 1]!));
  const draft = signal<Draft>({});
  const offsets = computed(() => ({ ...props.saved, ...draft() }));
  const points = () => offsets().points;
  const limbStatus = signal<readonly ArmStatus[]>([]);
  const limbChanged = () => arms() ? offsets().armPercent !== 100 || offsets().elbowShiftCm !== 0 : offsets().kneeShiftCm !== 0;
  const selected = () => points()[index()]!;
  const text = { up: signal<string | null>(null), forward: signal<string | null>(null) };
  const error = { up: signal(false), forward: signal(false) };
  const blocked = () => error.up() || error.forward();
  const changed = computed(() => {
    const next = offsets();
    const saved = props.saved;
    return next.armPercent !== saved.armPercent || next.elbowShiftCm !== saved.elbowShiftCm || next.kneeShiftCm !== saved.kneeShiftCm
      || next.proportionsEnabled !== saved.proportionsEnabled || next.pointsEnabled !== saved.pointsEnabled
      || next.points.some((p, i) => !equal(p, saved.points[i]!));
  });
  const dirty = () => blocked() || changed();
  const scope = (i: number) => i === index() || (linked() && (i === group().first || i === group().first + 1));
  const canReset = () => blocked() || points().some((p, i) => scope(i) && displaced(p));
  const live = computed(() => !props.store.trackingPaused() && props.store.trackerKeys().some((key) => {
    const tracker = props.store.tracker(key);
    return tracker?.assignedBone && tracker.status.kind === "Active" && tracker.status.status === "Ok";
  }));
  const pose = signal<typeof views[number]>("live");
  const example = () => arms() ? "bend" : proportions() ? "lift" : "front";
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
    untracked(() => mode === "away" ? discard() : updatePreview(mode === "live"));
  });
  cleanup(() => updatePreview(false));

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

  function selectLimb(limb: Limb) {
    if (blocked()) return;
    clearText();
    selection.set(limb);
    detail.set(false);
    if (pose() !== "live" && !(limb === "arm" && pose() === "reach")) pose.set(example());
  }

  function patch(values: Draft) {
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
    else if (["arm", "arm-length", "elbow-shift"].some((key) => highlight.label === t(`game-offsets-${key}`))) {
      untracked(() => selectLimb("arm"));
    } else if (highlight.label === t("game-offsets-leg") || highlight.label === t("game-offsets-knee-shift")) {
      untracked(() => selectLimb("leg"));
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

  async function save(next: GameOffsets, apply: boolean) {
    if (action.pending() || epoch !== props.store.profileEpoch()) return;
    const recalibrate = outputChanged(props.saved, next);
    notice.set(null);
    const ok = await action.run(() => props.settings!.setGameOffsets!(next, epoch));
    if (!ok || epoch !== props.store.profileEpoch()) return;
    batch(() => {
      if (apply) {
        previewing = false;
        discard();
      }
      notice.set(recalibrate ? "recalibrate" : apply && !next.enabled ? "saved" : null);
    });
  }

  return (
    <View class="min-w-0 gap-3 pb-3" onLayout={({ bounds }) => wide.set(bounds.size.width >= 640)}>
      <Card class="p-0">
        <SettingsField inlineControl label={t("game-offsets-enabled")} description={t("game-offsets-description")}>
          <Switch testID="game-offsets-enabled" accessibilityLabel={t("game-offsets-enabled")}
            checked={props.saved.enabled} disabled={action.pending()}
            onChange={({ checked }) => void save({ ...props.saved, enabled: checked }, false)} />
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
      </Card>
      <View class="flex-row flex-wrap gap-1.5">
        <Each of={groups} key={(item) => item.id}>
          {(item) => (
            <Button testID={`game-offsets-${item().id}`} label={t(`game-offsets-${item().id}`)}
              selected={selection() === item()} variant={selection() === item() ? "primary" : "secondary"}
              disabled={blocked()} onPress={() => select(item(), side())} />
          )}
        </Each>
        <Each of={limbs} key={(limb) => limb}>
          {(limb) => (
            <Button testID={`game-offsets-${limb()}`} label={t(`game-offsets-${limb()}`)} selected={selection() === limb()}
              variant={selection() === limb() ? "primary" : "secondary"} disabled={blocked()} onPress={() => selectLimb(limb())} />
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
                <SettingsError message={error[axis()]() ? t("game-offsets-invalid") : null} />
              </View>
            )}
          </Each>
          <Text class="text-(length:--type-sm) leading-relaxed text-muted-foreground">{t(`game-offsets-${group().hint}-hint`)}</Text>
          <Button class="self-start" testID="game-offsets-reset" icon="rotate-ccw" variant="ghost"
            label={t(linked() ? "game-offsets-reset-pair" : "game-offsets-reset")}
            disabled={!canReset() || action.pending()} onPress={resetPoints} />
          </>}>
            <View class="min-w-0 gap-2">
              <If when={arms()}>
                <ProportionSlider id="game-arm" label={t("game-offsets-arm-length")} unit="%"
                  min={limits.armMin} max={limits.armMax} step={1} value={offsets().armPercent}
                  disabled={action.pending()} onChange={(armPercent) => patch({ armPercent })} />
                <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                  {t("game-offsets-arm-saved", { percent: props.saved.armPercent })}
                </Text>
              </If>
              <ProportionSlider id={arms() ? "game-elbow-shift" : "game-knee-shift"}
                label={t(arms() ? "game-offsets-elbow-shift" : "game-offsets-knee-shift")} unit={t("unit-cm")}
                min={-limits.shiftCm} max={limits.shiftCm} step={0.1} value={arms() ? offsets().elbowShiftCm : offsets().kneeShiftCm}
                disabled={action.pending()} onChange={(value) => patch(arms() ? { elbowShiftCm: value } : { kneeShiftCm: value })} />
              <Text class="text-(length:--type-sm) leading-relaxed text-muted-foreground">
                {t(arms() ? "game-offsets-arm-hint" : "game-offsets-leg-hint")}
              </Text>
              <Button class="self-start" testID={arms() ? "game-arm-reset" : "game-leg-reset"} icon="rotate-ccw" variant="ghost"
                label={t(arms() ? "game-offsets-arm-reset" : "game-offsets-leg-reset")} disabled={action.pending() || !limbChanged()}
                onPress={() => patch(arms() ? { armPercent: 100, elbowShiftCm: 0 } : { kneeShiftCm: 0 })} />
            </View>
            <Each of={[0, 1] as const} key={(i) => i}>
              {(i) => {
                const name = () => t(i() ? "onboarding-assign_trackers-side-right" : "onboarding-assign_trackers-side-left");
                const status = () => {
                  if (!offsets().proportionsEnabled || !limbChanged()) return null;
                  const state = limbStatus()[(arms() ? 0 : 2) + i()];
                  if (!state || state === "neutral") return null;
                  if (!arms()) return t(state === "adjusted" ? "game-offsets-leg-adjusted" : "game-offsets-leg-fallback", { side: name() });
                  if (typeof state === "object") return t("game-offsets-arm-gap", { side: name(), cm: state.gapCm });
                  return t(`game-offsets-arm-${state}`, { side: name() });
                };
                return (
                  <View class="gap-1">
                    <Text class="text-(length:--type-sm) font-semibold text-foreground">
                      {`${name()} · ${destination(props, bones[group().first + i()]!)}`}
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
      <View class="flex-row flex-wrap items-center justify-end gap-2 border-t border-border pt-3">
        <If when={dirty()}>
          <Text class="min-w-24 flex-1 text-(length:--type-sm) font-medium text-foreground">{t("game-offsets-dirty")}</Text>
        </If>
        <Button testID="game-offsets-cancel" label={t("settings-profiles-cancel")} disabled={!dirty() || action.pending()} onPress={discard} />
        <Button testID="game-offsets-apply" label={t("game-offsets-apply")} variant="primary"
          disabled={!dirty() || blocked() || action.pending()}
          onPress={applyDraft} />
      </View>
      <SettingsError message={previewFailed() || action.error() !== null ? t("game-offsets-failed") : null} />
      <If when={notice()}>
        {(id) => <Text accessibilityLiveRegion="polite" class="text-(length:--type-sm) text-foreground">{t(`game-offsets-${id()}`)}</Text>}
      </If>
    </View>
  );
}
