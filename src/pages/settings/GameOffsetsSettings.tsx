import { batch, cleanup, computed, effect, signal, Text, untracked, View } from "nsh";
import { Viewport3D, type ArmStatus } from "../../components/Viewport3D";
import { supportsSteamVrOutputs } from "../../lib/platformCapabilities";
import type { Bone } from "../../store";
import { activeSettingHighlight } from "../../store/router";
import { Button, Card, Input, Slider, Switch } from "../../ui";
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
const views = ["live", "front", "side", "lift", "bend", "reach"] as const;
const axes = ["up", "forward"] as const;
type Axis = typeof axes[number];
type Points = GameOffsets["points"];
const equal = (a: Points[number], b: Points[number]) => a.up === b.up && a.forward === b.forward;
const displaced = (point: Points[number]) => point.up !== 0 || point.forward !== 0;
const routed = (cell: RoutingCell | undefined) => cell === "on" || cell === "required";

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

function Editor(props: SettingsFormProps & { saved: GameOffsets }) {
  const t = props.store.t;
  const epoch = props.store.profileEpoch();
  const limits = props.settings!.gameOffsetLimits!()!;
  const action = createAction();
  const notice = signal<"saved" | "recalibrate" | null>(null);
  const group = signal<typeof groups[number]>(groups[1]);
  const side = signal<0 | 1>(0);
  const index = () => group().first + (group().paired ? side() : 0);
  const bone = () => bones[index()]!;
  const linkOverrides = signal<Partial<Record<number, boolean>>>({});
  const linked = () => group().paired && (linkOverrides()[group().first]
    ?? equal(props.saved.points[group().first]!, props.saved.points[group().first + 1]!));
  const draft = signal<Points | null>(null);
  const points = () => draft() ?? props.saved.points;
  const editingArms = signal(false);
  const armDraft = signal<number | null>(null);
  const armPercent = () => armDraft() ?? props.saved.armPercent;
  const armStatus = signal<readonly ArmStatus[]>([]);
  const selected = () => points()[index()]!;
  const text = { up: signal<string | null>(null), forward: signal<string | null>(null) };
  const error = { up: signal(false), forward: signal(false) };
  const blocked = () => error.up() || error.forward();
  const changed = () => armPercent() !== props.saved.armPercent || points().some((p, i) => !equal(p, props.saved.points[i]!));
  const dirty = () => blocked() || changed();
  const offsets = (): GameOffsets => ({ enabled: props.saved.enabled, armPercent: armPercent(), points: points() });
  const scope = (i: number) => i === index() || (linked() && (i === group().first || i === group().first + 1));
  const canReset = () => blocked() || points().some((p, i) => scope(i) && displaced(p));
  const live = computed(() => !props.store.trackingPaused() && props.store.trackerKeys().some((key) => {
    const tracker = props.store.tracker(key);
    return tracker?.assignedBone && tracker.status.kind === "Active" && tracker.status.status === "Ok";
  }));
  const pose = signal<typeof views[number]>("live");
  const view = () => pose() === "live" && !live() ? (editingArms() ? "bend" : "front") : pose();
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
    if (editingArms() && pose() === "live" && !live()) pose.set("bend");
    editingArms.set(false);
    group.set(next);
    side.set(nextSide);
  }

  function pick(i: number) {
    const next = groups.find((item) => i === item.first || (item.paired && i === item.first + 1));
    if (next) select(next, next.paired ? (i === next.first ? 0 : 1) : side());
  }

  function selectArms() {
    if (blocked()) return;
    clearText();
    group.set(groups[4]);
    detail.set(false);
    if (pose() !== "live" && pose() !== "reach") pose.set("bend");
    editingArms.set(true);
  }

  function editArms(value: number) {
    action.clearError();
    notice.set(null);
    armDraft.set(value);
    updatePreview();
  }

  effect(() => {
    const highlight = activeSettingHighlight();
    if (highlight?.route !== "/settings/game-offsets") return;
    const match = groups.find((item) => t(`game-offsets-${item.id}`) === highlight.label);
    if (match) untracked(() => select(match, 0));
    else if (highlight.label === t("game-offsets-arm")) untracked(selectArms);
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
    draft.set(points().map((p, i) => scope(i) ? { ...p, ...values } : p));
    updatePreview();
  }

  function resetPoints() {
    clearText();
    action.clearError();
    notice.set(null);
    editPoints({ up: 0, forward: 0 });
  }

  function discard() {
    updatePreview(false);
    if (previewing) return;
    clearText();
    draft.set(null);
    armDraft.set(null);
    action.clearError();
    notice.set(null);
  }

  function applyDraft() {
    if (dirty() && !blocked()) void save(offsets(), true);
  }

  async function save(next: GameOffsets, apply: boolean) {
    if (action.pending() || epoch !== props.store.profileEpoch()) return;
    const recalibrate = next.enabled === props.saved.enabled ? next.enabled && dirty() : next.armPercent !== 100 || next.points.some(displaced);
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
      </Card>
      <View class="flex-row flex-wrap gap-1.5">
        <Each of={groups} key={(item) => item.id}>
          {(item) => (
            <Button testID={`game-offsets-${item().id}`} label={t(`game-offsets-${item().id}`)}
              selected={!editingArms() && group() === item()} variant={!editingArms() && group() === item() ? "primary" : "secondary"}
              disabled={blocked()} onPress={() => select(item(), side())} />
          )}
        </Each>
        <Button testID="game-offsets-arm" label={t("game-offsets-arm")} selected={editingArms()}
          variant={editingArms() ? "primary" : "secondary"} disabled={blocked()} onPress={selectArms} />
      </View>
      <View class={wide() ? "min-w-0 flex-row items-start gap-4" : "min-w-0 gap-3"}>
        <View class={wide() ? "min-w-0 flex-1 gap-2" : "min-w-0 gap-2"}>
          <Viewport3D testID="game-offsets-preview" scene="skeleton" t={t}
            class={wide() ? "h-72 rounded-xl" : "h-56 rounded-xl"}
            resetCamera={(detail() ? index() + 1 : 0) * views.length + views.indexOf(view())}
            gamePoint={{ bone: bone(), points: points(), armPercent: armPercent(), view: view(), detail: detail() }}
            onGamePick={pick} onArmStatus={armStatus.set} />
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
          <If when={!editingArms()}>
            <Switch size="sm" testID="game-offsets-detail" label={t("game-offsets-detail")} checked={detail()}
              onChange={({ checked }) => detail.set(checked)} />
          </If>
          <If when={!detail()}>
            <Text class="text-(length:--type-xs) text-muted-foreground">{t("game-offsets-pick")}</Text>
          </If>
        </View>
        <View class={wide() ? "min-w-0 flex-1 gap-3" : "min-w-0 gap-3"}>
          <If when={editingArms()} else={<>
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
            <View class="gap-2">
              <View class="flex-row flex-wrap items-center justify-between gap-2">
                <Text class="text-(length:--type-sm) font-semibold text-foreground">{t("game-offsets-arm")}</Text>
                <Text class="text-(length:--type-sm) tabular-nums text-muted-foreground">
                  {t("game-offsets-arm-saved", { percent: props.saved.armPercent })}
                </Text>
              </View>
              <View class="flex-row items-center gap-2">
                <Slider class="min-w-0 flex-1" testID="game-arm-slider" min={limits.armMin} max={limits.armMax} step={1}
                  accessibilityLabel={t("game-offsets-arm")} value={armPercent()} disabled={action.pending()}
                  onChange={({ value }) => editArms(Number(value))} />
                <Button testID="game-arm-less" size="sm" icon="minus" variant="secondary"
                  accessibilityLabel={`${t("game-offsets-arm")} −1%`} disabled={action.pending() || armPercent() <= limits.armMin}
                  onPress={() => editArms(armPercent() - 1)} />
                <Text class="w-12 text-center text-(length:--type-sm) tabular-nums font-semibold text-foreground">{`${armPercent()}%`}</Text>
                <Button testID="game-arm-more" size="sm" icon="plus" variant="secondary"
                  accessibilityLabel={`${t("game-offsets-arm")} +1%`} disabled={action.pending() || armPercent() >= limits.armMax}
                  onPress={() => editArms(armPercent() + 1)} />
              </View>
              <Text class="text-(length:--type-sm) leading-relaxed text-muted-foreground">{t("game-offsets-arm-hint")}</Text>
              <Button class="self-start" testID="game-arm-reset" icon="rotate-ccw" variant="ghost"
                label={t("game-offsets-arm-reset")} disabled={action.pending() || armPercent() === 100} onPress={() => editArms(100)} />
            </View>
            <Each of={[0, 1] as const} key={(i) => i}>
              {(i) => {
                const name = () => t(i() ? "onboarding-assign_trackers-side-right" : "onboarding-assign_trackers-side-left");
                const status = () => {
                  const state = armStatus()[i()];
                  if (armPercent() === 100 || !state || state === "neutral") return null;
                  if (typeof state === "object") return t("game-offsets-arm-gap", { side: name(), cm: state.gapCm });
                  return t(`game-offsets-arm-${state}`, { side: name() });
                };
                return (
                  <View class="gap-1">
                    <Text class="text-(length:--type-sm) font-semibold text-foreground">
                      {`${name()} · ${destination(props, i() ? "RightUpperArm" : "LeftUpperArm")}`}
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
