import { batch, cleanup, computed, effect, linkedSignal, platform, reduceMotion, Scroll, signal, Text, untracked, View, windowSize, type JSX, type ViewRef } from "nsh";
import { BackHandler } from "nsh/mobile";
import { QuickCalibrationBar, type QuickMountingMethod, type QuickStepAlgorithm } from "../../components/QuickCalibrationBar";
import { Viewport3D, type ArmStatus } from "../../components/Viewport3D";
import { formatAvatarDisplay, MAX_GAME_AVATAR_NAME_CHARS } from "../../lib/avatarDisplay";
import { activeGameOutputs, gameOutputBones as bones, markGameOutputChanged } from "../../lib/gameOutputs";
import { supportsSteamVrOutputs } from "../../lib/platformCapabilities";
import type { ResetCountdownAudio, ResetDelaysMs } from "../../lib/resetCountdown";
import type { AppRouter, Bone } from "../../store";
import { activeSettingHighlight } from "../../store/router";
import {
  AlertDialog,
  Badge,
  Button,
  Card,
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
  Slider,
  Switch,
  Tabs,
  Tooltip,
} from "../../ui";
import { createAction, SettingsError, type SettingsFormProps } from "./SettingsControls";
import type { FootOutputAnchor, GameAvatar, GameOffsetEdit, GameOffsets, GameProportions, RoutingCell } from "./settingsBackend";

export interface GameOffsetsSettingsProps extends SettingsFormProps {
  router?: AppRouter;
  audio?: ResetCountdownAudio;
  resetDelaysMs?: () => Partial<ResetDelaysMs>;
  onSelectMountingMethod?: (method: Exclude<QuickMountingMethod, "unknown">, algorithm?: QuickStepAlgorithm) => Promise<unknown> | void;
  /** Explicit developer-mode override (defaults to `settings.values().developerMode === true`). */
  developerMode?: boolean;
  /** 3D skeleton render style (`true` = mesh, `false` = lines); defaults to `settings.values().skeletonMesh !== false`. */
  skeletonMesh?: boolean;
  /** Optional handler toggling 3D skeleton render style. */
  onToggleSkeletonMesh?: () => void;
  /** True when mounted inside the unified Body Proportions workspace (full-height split pane). */
  embeddedInWorkspace?: boolean;
  previewWidth?: number;
  onPreviewWidthChange?: (width: number) => void;
  /** Optional layout transition hook (e.g. collapsing compact preview). */
  onBeforeLayoutChange?: () => void;
  /** Optional header tabs above the right preview viewport (e.g. VR BodyCheck vs 3D Preview). */
  showAsideTabs?: () => boolean;
  renderAsideTabs?: () => JSX.Element;
  /** Optional docked panel replacing the right 3D preview viewport (e.g. VR BodyCheckPanel). */
  showAsideOverride?: () => boolean;
  renderAsideOverride?: () => JSX.Element;
}

const groups = [
  { id: "hip", first: 0, paired: false, hint: "torso" },
  { id: "chest", first: 5, paired: false, hint: "torso" },
  { id: "knee", first: 3, paired: true, hint: "knee" },
  { id: "foot", first: 1, paired: true, hint: "foot" },
  { id: "elbow", first: 6, paired: true, hint: "elbow" },
] as const;
const sections = ["torso", "leg", "arm"] as const;
type Section = typeof sections[number];
const neutral: GameProportions = {
  armPercent: 100, elbowShiftCm: 0,
  legPercent: 100, kneeShiftCm: 0, ankleMode: "skeleton", ankleHeightCm: 0, ankleShiftCm: 0,
  torsoPercent: 100, chestShiftCm: 0, chestAnchor: "center", chestRotationPercent: 50,
  shoulderPercent: 100, hipPercent: 100, hipAnchor: "legs",
};
const physicalIdentity: GameProportions = {
  ...neutral,
  chestAnchor: "upper",
  chestRotationPercent: 0,
};
const DEV_ONLY_PROPORTION_KEYS: ReadonlySet<keyof GameProportions> = new Set([
  "legPercent",
  "shoulderPercent",
  "hipPercent",
  "hipAnchor",
]);
const proportionKeys = Object.keys(neutral) as (keyof GameProportions)[];
const differ = (a: GameProportions, b: GameProportions) => proportionKeys.some((key) => a[key] !== b[key]);
type Draft = Partial<Omit<GameOffsets, "enabled" | "footAnchor">> & { avatarPoints?: boolean };
const hipPositions = { legs: 0, pelvis: 50, waist: 100 };
const chestRotations = { upper: 0, center: 50, lower: 100 };
const views = ["live", "front", "side", "lift", "bend", "reach"] as const;
const axes = ["up", "forward"] as const;
type Axis = typeof axes[number];
type Points = GameOffsets["points"];
const equal = (a: Points[number], b: Points[number]) => a.up === b.up && a.forward === b.forward;
const displaced = (point: Points[number]) => point.up !== 0 || point.forward !== 0;
const routed = (cell: RoutingCell | undefined) => cell === "on" || cell === "required";

function outputChanged(saved: GameOffsets, next: GameOffsets) {
  if (saved.footAnchor !== next.footAnchor) return true;
  const before = saved.enabled && saved.proportionsEnabled;
  const after = next.enabled && next.proportionsEnabled;
  if (differ(before ? saved : physicalIdentity, after ? next : physicalIdentity)) return true;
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

function SearchTarget(props: { label: string; children: JSX.Element; class?: string }) {
  const ref = signal<ViewRef | null>(null);
  const highlighted = () => {
    const target = activeSettingHighlight();
    return target?.route === "/onboarding/body-proportions/game-offsets" && target.label === props.label;
  };
  effect(() => {
    if (highlighted()) ref()?.reveal({ vertical: "center", animated: !reduceMotion() });
  });
  return (
    <View ref={(node) => ref.set(node ?? null)}
      testID={highlighted() ? "game-offsets-highlight" : undefined}
      class={`min-w-0 ${props.class ?? ""} ${highlighted() ? "rounded-lg bg-primary/15 ring-1 ring-inset ring-primary" : ""}`}>
      {props.children}
    </View>
  );
}

function Info(props: { label: string; text: string; testID?: string }) {
  const open = signal(false);
  return (
    <Popover open={open()} onOpenChange={({ open: next }) => open.set(next)} popupClass="w-72"
      trigger={<IconButton testID={props.testID} size="sm" variant="ghost" icon="info" hasPopup expanded={open()}
        class="pointer-coarse:min-h-12 pointer-coarse:min-w-12" accessibilityLabel={props.label}
        tooltip={<Tooltip label={props.text} />} />}>
      <Text class="text-(length:--type-sm) text-popover-foreground">{props.text}</Text>
    </Popover>
  );
}

export function GameOffsetsSettings(props: GameOffsetsSettingsProps) {
  const avatarId = computed(() => props.settings?.vrcOscStatus?.()?.avatarId || null);
  const discarded = signal(false);
  const saved = computed<GameOffsetEdit | null>(() => {
    const base = props.settings?.gameOffsets?.();
    if (!base) return null;
    const id = avatarId();
    const override = id && props.settings?.gameAvatars?.()?.[id];
    return id && override ? { ...base, ...override, avatarId: id, avatarPoints: !!override.points } : base;
  });
  return (
    <If when={!!saved() && !!props.settings?.setGameOffsets && !!props.settings.gameOffsetLimits?.()} else={
      <View class={props.embeddedInWorkspace ? "flex-1 p-4" : "min-w-0"}>
        <Text class="text-(length:--type-sm) text-muted-foreground">{props.store.t("game-offsets-unavailable")}</Text>
      </View>
    }>
      <Each of={[`${props.store.profileEpoch()}:${avatarId() ?? ""}`]} key={(key) => key}>
        {() => <Editor
          store={props.store}
          settings={props.settings}
          router={props.router}
          audio={props.audio}
          resetDelaysMs={props.resetDelaysMs}
          onSelectMountingMethod={props.onSelectMountingMethod}
          developerMode={props.developerMode}
          skeletonMesh={props.skeletonMesh}
          onToggleSkeletonMesh={props.onToggleSkeletonMesh}
          embeddedInWorkspace={props.embeddedInWorkspace}
          previewWidth={props.previewWidth}
          onPreviewWidthChange={props.onPreviewWidthChange}
          onBeforeLayoutChange={props.onBeforeLayoutChange}
          showAsideTabs={props.showAsideTabs}
          renderAsideTabs={props.renderAsideTabs}
          showAsideOverride={props.showAsideOverride}
          renderAsideOverride={props.renderAsideOverride}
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
  const shared = () => props.settings!.gameOffsets!()!;
  const saved = (): GameOffsetEdit => editingGeneral() ? shared() : props.saved;
  const profiles = signal<Record<string, GameAvatar> | null>(null);
  const deleting = signal<string | null>(null);
  const revealAvatarIds = signal(false);
  const renaming = signal<string | null>(null);
  const renameDraft = signal("");
  const profileIds = computed(() => Object.keys(profiles() ?? {}));
  const avatarRemark = (id: string) => props.settings?.gameAvatarNames?.()?.[id] ?? null;
  const avatarLabel = (id: string) => formatAvatarDisplay(id, avatarRemark(id), revealAvatarIds());
  const fields: Record<Section, readonly { key: keyof GameProportions; id: string; label: string }[]> = {
    arm: [
      { key: "armPercent", id: "arm", label: "arm-length" },
      { key: "elbowShiftCm", id: "elbow-shift", label: "elbow-shift" },
    ],
    leg: [
      { key: "legPercent", id: "leg", label: "leg-length" },
      { key: "kneeShiftCm", id: "knee-shift", label: "knee-shift" },
      { key: "ankleMode", id: "ankle-mode", label: "ankle-mode" },
      { key: "ankleHeightCm", id: "ankle-height", label: "ankle-height" },
      { key: "ankleShiftCm", id: "ankle-shift", label: "ankle-shift" },
    ],
    torso: [
      { key: "torsoPercent", id: "torso", label: "torso-length" },
      { key: "chestShiftCm", id: "chest-shift", label: "chest-shift" },
      { key: "chestAnchor", id: "chest-anchor", label: "chest-anchor" },
      { key: "chestRotationPercent", id: "chest-rotation", label: "chest-rotation" },
      { key: "shoulderPercent", id: "shoulder-width", label: "shoulder-width" },
      { key: "hipPercent", id: "hip-width", label: "hip-width" },
      { key: "hipAnchor", id: "hip-anchor", label: "hip-anchor" },
    ],
  };
  const action = createAction();
  const notice = signal<"saved" | "recalibrate" | null>(null);
  const migrationNoticeDismissed = linkedSignal(() => {
    void props.settings?.values?.()?.gameOffsetsDevMigrationNotice;
    return false;
  });
  const manualCameraReset = signal(0);
  const localSkeletonMesh = signal<boolean | null>(null);
  const devMode = computed(() => props.developerMode ?? (props.settings?.values?.()?.developerMode === true));
  const skeletonMesh = () => localSkeletonMesh() ?? props.skeletonMesh ?? (props.settings?.values?.()?.skeletonMesh !== false);
  const toggleRenderMode = () => {
    const next = !skeletonMesh();
    if (props.onToggleSkeletonMesh) {
      localSkeletonMesh.set(null);
      props.onToggleSkeletonMesh();
    } else if (props.settings?.set) {
      localSkeletonMesh.set(null);
      void props.settings.set("skeletonMesh", next, props.store.profileEpoch());
    } else {
      localSkeletonMesh.set(next);
    }
  };
  const showMigrationNotice = () =>
    !migrationNoticeDismissed() && props.settings?.values?.()?.gameOffsetsDevMigrationNotice === true;
  const dismissMigrationNotice = () => {
    migrationNoticeDismissed.set(true);
    if (props.settings?.set) {
      void props.settings.set("gameOffsetsDevMigrationNotice", false, props.store.profileEpoch());
    }
  };
  const visibleFields = (id: Section) => (
    devMode() ? fields[id] : fields[id].filter(({ key }) => !DEV_ONLY_PROPORTION_KEYS.has(key))
  );
  const visibleProportionKeys = () => (
    devMode() ? proportionKeys : proportionKeys.filter((key) => !DEV_ONLY_PROPORTION_KEYS.has(key))
  );
  let lastSection: Section = "torso";
  let lastPoint: typeof groups[number] = groups[0];
  const selection = signal<typeof groups[number] | Section>(lastSection);
  const modesOpen = signal(false);
  const workflowOpen = signal(false);
  const narrowControls = signal(false);
  let modeBar: ViewRef | undefined;
  const group = () => {
    const selected = selection();
    return selected === "arm" ? groups[4] : selected === "leg" ? groups[2] : selected === "torso" ? groups[1] : selected;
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
  const draft = signal<Draft>({});
  const offsets = computed(() => {
    const next = { ...saved(), ...draft(), currentAvatarId: avatar };
    if (next.avatarPoints && avatar) next.avatarId = avatar;
    else if (!next.avatarId) delete next.avatarPoints;
    return next;
  });
  const points = () => offsets().points;
  const linked = () => {
    const { first, paired } = group();
    const base = offsets().avatarPoints ? props.saved : shared();
    return paired && (linkOverrides()[first] ?? equal(base.points[first]!, base.points[first + 1]!));
  };
  const hipPosition = () => {
    const anchor = offsets().hipAnchor;
    return typeof anchor === "number" ? anchor : hipPositions[anchor];
  };
  const limbStatus = signal<readonly ArmStatus[]>([]);
  const sectionChanged = computed(() => visibleFields(section()).some(({ key }) => offsets()[key] !== neutral[key]));
  function resetSection() {
    patch(Object.fromEntries(visibleFields(section()).map(({ key }) => [key, neutral[key]])));
  }
  const selected = () => points()[index()]!;
  const text = { up: signal<string | null>(null), forward: signal<string | null>(null) };
  const error = { up: signal(false), forward: signal(false) };
  const blocked = () => error.up() || error.forward();
  const sharedChanged = computed(() => {
    const next = offsets();
    const base = shared();
    return next.proportionsEnabled !== base.proportionsEnabled || next.pointsEnabled !== base.pointsEnabled
      || (!next.avatarPoints && next.points.some((p, i) => !equal(p, base.points[i]!)));
  });
  const profileChanged = computed(() => {
    const next = offsets();
    const base = saved();
    return differ(next, base) || !!next.avatarPoints !== !!base.avatarPoints
      || (!!next.avatarPoints && next.points.some((p, i) => !equal(p, base.points[i]!)));
  });
  const changed = () => profileChanged() || sharedChanged();
  const mixed = () => !!offsets().avatarId && profileChanged() && sharedChanged();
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
  const previewCollapsedCompact = signal(false);
  const dockedWorkspace = computed(() => windowSize().width >= 1024);
  let previewOnLeft = false;
  const previewPane = createResizablePaneWidth({
    controlledWidth: () => props.previewWidth ?? props.settings?.values?.()?.proportionsPreviewWidth,
    bounds: {
      defaultWidth: PROPORTIONS_PREVIEW_DEFAULT_WIDTH,
      minWidth: PROPORTIONS_PREVIEW_MIN_WIDTH,
      maxWidth: PROPORTIONS_PREVIEW_MAX_WIDTH,
      reservePx: PROPORTIONS_PREVIEW_CONTROLS_RESERVE_PX,
    },
    onCommit: (width) => {
      if (props.onPreviewWidthChange) {
        props.onPreviewWidthChange(width);
      } else if (props.settings?.set) {
        void props.settings.set("proportionsPreviewWidth", width, props.store.profileEpoch());
      }
    },
  });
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
      return !dirty();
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
    lastPoint = next;
    selection.set(next);
    side.set(nextSide);
  }

  function pick(i: number) {
    const next = groups.find((item) => i === item.first || (item.paired && i === item.first + 1));
    if (!next || blocked()) return;
    if (proportions() && pose() === "live" && !live()) pose.set(example());
    select(next, next.paired ? (i === next.first ? 0 : 1) : side());
    if (props.embeddedInWorkspace) modeBar?.reveal({ vertical: "start", animated: !reduceMotion() });
  }

  function selectSection(next: Section) {
    if (blocked()) return;
    clearText();
    lastSection = next;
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
    if (!devMode() && typeof selection() !== "string") {
      untracked(() => selectSection(lastSection));
    }
  });

  effect(() => {
    const highlight = activeSettingHighlight();
    if (highlight?.route !== "/onboarding/body-proportions/game-offsets") return;
    const matches = (id: string) => highlight.label === t(`game-offsets-${id}`);
    const point = devMode() ? groups.find((item) => matches(item.id)) : undefined;
    const target = sections.find((id) => matches(id) || visibleFields(id).some(({ label }) => matches(label)));
    untracked(() => {
      if (point) select(point, 0);
      else if (devMode() && (matches("points-enabled") || matches("avatar-points"))) select(lastPoint, side());
      else if (target) selectSection(target);
      else if (devMode() && matches("hip-position")) selectSection("torso");
      else if (matches("proportions-enabled")) selectSection(lastSection);
      else if (matches("profiles") && props.settings?.listGameAvatars && !profiles()) loadProfiles();
      else if (matches("modes")) modesOpen.set(true);
    });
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

  function setAvatarPoints(checked: boolean) {
    clearText();
    linkOverrides.set({});
    patch({ avatarPoints: checked, points: checked ? points() : shared().points });
  }

  function copyProportions(id: string) {
    const { points: _, ...body } = profiles()![id]!;
    if (devMode()) {
      patch(body);
      return;
    }
    const filtered = Object.fromEntries(
      Object.entries(body).filter(([key]) => !DEV_ONLY_PROPORTION_KEYS.has(key as keyof GameProportions)),
    ) as Draft;
    patch(filtered);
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
    const { points, pointsEnabled, proportionsEnabled } = shared();
    const next = offsets();
    void save({
      ...next, avatarId: avatar, points: next.avatarPoints ? next.points : points, pointsEnabled, proportionsEnabled,
    }, true, sharedChanged());
  }

  function loadProfiles() {
    if (epoch === null || epoch !== props.store.profileEpoch()) return;
    void action.run(async () => profiles.set(props.settings!.listGameAvatars!(epoch)));
  }

  function removeProfile(id: string) {
    if (dirty() || deleting() !== id) return;
    void save({ ...shared(), currentAvatarId: avatar, avatarId: id, removeAvatar: true }, true);
  }

  function startRename(id: string) {
    deleting.set(null);
    action.clearError();
    renameDraft.set(avatarRemark(id) ?? "");
    renaming.set(id);
  }

  function cancelRename() {
    renaming.set(null);
    renameDraft.set("");
  }

  async function commitRename(id: string) {
    if (!props.settings?.setGameAvatarName || epoch === null || action.pending()) return;
    const trimmed = renameDraft().trim();
    const ok = await action.run(() => props.settings!.setGameAvatarName!(id, trimmed.length > 0 ? trimmed : null, epoch));
    if (ok) cancelRename();
  }

  async function save(next: GameOffsetEdit & { currentAvatarId: string | null }, apply: boolean, keepShared = false): Promise<boolean> {
    if (action.pending() || epoch !== props.store.profileEpoch() || avatar !== props.avatarId) return false;
    const before = props.saved;
    const remaining = keepShared ? {
      ...(!offsets().avatarPoints && { points: offsets().points }),
      pointsEnabled: offsets().pointsEnabled, proportionsEnabled: offsets().proportionsEnabled,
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
      } else if (before.enabled && props.saved.enabled) {
        updatePreview();
      }
      if (next.removeAvatar && next.avatarId === avatar) general.set(false);
      const recalibrate = outputChanged(before, props.saved);
      if (recalibrate) markGameOutputChanged(props.store);
      notice.set(recalibrate ? "recalibrate" : apply && !next.enabled ? "saved" : null);
    });
    if (apply && profiles() && next.avatarId) loadProfiles();
    return true;
  }

  function openBodyProportions() {
    props.router?.navigate("/onboarding/body-proportions/manual", { alonePage: true });
  }

  const outputs = computed(() => activeGameOutputs(props));
  const unrouted = () => outputs().checked && outputs().targets.length === 0;
  const untouched = () =>
    offsets().footAnchor === "ankle"
    && visibleProportionKeys().every((key) => offsets()[key] === neutral[key])
    && (!devMode() || !points().some(displaced));
  const warning = computed(() => {
    if (!props.saved.enabled) return "disabled";
    if (!devMode()) {
      return offsets().proportionsEnabled ? null : "layer-muted";
    }
    if (!offsets().proportionsEnabled && !offsets().pointsEnabled) return "layers-off";
    if (!(proportions() ? offsets().proportionsEnabled : offsets().pointsEnabled)) return "layer-muted";
    return null;
  });
  const scopeText = () => {
    if (!avatar) return t("game-offsets-scope-general");
    const id = avatarLabel(avatar);
    if (editingGeneral()) return t("game-offsets-scope-general-overridden", { id });
    return t(offsets().avatarId ? "game-offsets-scope-avatar" : "game-offsets-scope-general-for-avatar", { id });
  };
  const setEnabled = (enabled: boolean) => void save({ ...props.saved, enabled, currentAvatarId: avatar }, false);
  const setLayer = (enabled: boolean) => patch(proportions() ? { proportionsEnabled: enabled } : { pointsEnabled: enabled });
  const fixWarning = () => {
    if (warning() === "disabled") setEnabled(true);
    else setLayer(true);
  };
  const footAnchorItems = computed<{ value: FootOutputAnchor; title: string }[]>(() => [
    { value: "ankle", title: t("game-offsets-foot-anchor-ankle") },
    { value: "instep", title: t("game-offsets-foot-anchor-instep") },
    { value: "classic", title: t("game-offsets-foot-anchor-classic") },
  ]);

  const renderMigrationNotice = () => (
    <If when={showMigrationNotice()}>
      <Card testID="game-offsets-dev-migration-notice" class="min-w-0 gap-2 border-warning/40 bg-warning/10 p-3">
        <View class="min-w-0 gap-1">
          <Text role="header" class="text-(length:--type-sm) font-semibold text-foreground">
            {t("game-offsets-dev-migration-notice-title")}
          </Text>
          <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
            {t("game-offsets-dev-migration-notice-desc")}
          </Text>
        </View>
        <View class="flex-row flex-wrap items-center justify-end gap-2">
          <If when={!devMode() && props.router}>
            <Button
              testID="game-offsets-dev-migration-open-dev"
              size="sm"
              variant="secondary"
              label={t("game-offsets-dev-migration-open-dev")}
              onPress={() => { props.router?.navigate("/settings/advanced", { highlight: t("settings-general-interface-dev_mode") }); }}
            />
          </If>
          <Button
            testID="game-offsets-dev-migration-dismiss"
            size="sm"
            variant="primary"
            label={t("game-offsets-dev-migration-dismiss")}
            onPress={dismissMigrationNotice}
          />
        </View>
      </Card>
    </If>
  );

  const renderTopCard = () => (
    <Card class="min-w-0 gap-2 p-3">
      <View class="flex-row flex-wrap items-center gap-2">
        <SearchTarget label={t("game-offsets-enabled")}>
          <Switch testID="game-offsets-enabled" label={t("game-offsets-enabled")}
            checked={props.saved.enabled} disabled={action.pending()} onChange={({ checked }) => setEnabled(checked)} />
        </SearchTarget>
        <If when={!warning() && !unrouted()}>
          <Badge testID="game-offsets-status-badge" class="self-center" status={outputs().checked ? "ok" : "info"}
            label={t(outputs().checked ? "game-offsets-status-active" : "settings-routing-output-badge-unavailable")} />
        </If>
        <View testID="game-offsets-scope-summary" class="min-w-24 flex-1">
          <Text testID={avatar ? "game-offsets-current-avatar-id" : undefined} style={{ userSelect: "text" }}
            class="text-(length:--type-xs) font-medium text-foreground">{scopeText()}</Text>
        </View>
        <If when={avatar}>
          <IconButton testID="game-offsets-toggle-avatar-mask" size="sm" variant="ghost"
            icon={revealAvatarIds() ? "eye-off" : "eye"}
            accessibilityLabel={t(revealAvatarIds() ? "game-offsets-avatar-mask-id" : "game-offsets-avatar-reveal-id")}
            tooltip={<Tooltip label={t(revealAvatarIds() ? "game-offsets-avatar-mask-id" : "game-offsets-avatar-reveal-id")} />}
            onPress={() => revealAvatarIds.update((v) => !v)} />
          <If when={props.settings?.setGameAvatarName && epoch !== null}>
            <IconButton testID="game-offsets-edit-avatar-name" size="sm" variant="ghost" icon="pencil"
              accessibilityLabel={t("game-offsets-avatar-remark")} tooltip={<Tooltip label={t("game-offsets-avatar-remark")} />}
              disabled={action.pending()} onPress={() => renaming() === avatar ? cancelRename() : startRename(avatar!)} />
          </If>
        </If>
        <If when={props.saved.enabled && unrouted() && props.router}>
          <Button testID="game-offsets-routing" size="sm" variant="ghost" label={t("settings-routing")}
            disabled={action.pending()} onPress={() => props.router?.navigate("/settings/routing")} />
        </If>
        <If when={!warning() && outputs().targets.length > 0}>
          <Text class="text-(length:--type-xs) text-muted-foreground">
            {t("game-offsets-status-targets", { targets: outputs().targets.join(" / ") })}
          </Text>
        </If>
      </View>
      <If when={avatar && renaming() === avatar}>{renderAvatarRenameRow(avatar!)}</If>
      <If when={!warning() && unrouted() && untouched()}>
        <Text class="text-(length:--type-xs) text-muted-foreground">{t("game-offsets-status-no-route-hint")}</Text>
      </If>
      <If when={warning()}>
        {(issue) => (
          <View testID="game-offsets-status-banner" class="flex-row flex-wrap items-center gap-2 rounded-lg bg-warning/10 p-2">
            <Badge testID="game-offsets-status-badge" class="self-center" status="warning"
              label={t(issue() === "disabled" ? "game-offsets-status-off" : `game-offsets-status-${issue()}`)} />
            <Text class="min-w-32 flex-1 text-(length:--type-xs) text-warning-text">
              {t(`game-offsets-status-${issue()}-hint`)}
            </Text>
            <Button testID="game-offsets-fix" size="sm" variant="warning"
              disabled={action.pending() || (blocked() && issue() !== "disabled")}
              label={t(issue() === "disabled" ? "game-offsets-turn-on" : "game-offsets-enable-layer")}
              onPress={fixWarning} />
          </View>
        )}
      </If>
      <SearchTarget label={t("game-offsets-foot-anchor")} class="flex-row flex-wrap items-center gap-2">
        <View class="flex-row items-center gap-1">
          <Text class="text-(length:--type-sm) font-medium text-foreground">{t("game-offsets-foot-anchor")}</Text>
          <Info testID="game-offsets-foot-anchor-info" label={t("game-offsets-foot-anchor")} text={t("game-offsets-foot-anchor-desc")} />
        </View>
        <Select
          testID="game-offsets-foot-anchor"
          class="min-w-52 max-w-full flex-1"
          accessibilityLabel={t("game-offsets-foot-anchor")}
          value={props.saved.footAnchor}
          items={footAnchorItems()}
          disabled={action.pending()}
          onChange={({ value }) => {
            if ((value === "instep" || value === "ankle" || value === "classic") && value !== props.saved.footAnchor) {
              void save({ ...props.saved, footAnchor: value, currentAvatarId: avatar }, false);
            }
          }}
        />
      </SearchTarget>
      <If when={props.saved.avatarId}>
        <Switch size="sm" testID="game-offsets-edit-general" label={t("game-offsets-edit-general")}
          checked={editingGeneral()} disabled={dirty() || action.pending()}
          onChange={({ checked }) => { discard(); linkOverrides.set({}); general.set(checked); }} />
      </If>
      <If when={!props.embeddedInWorkspace}>
        <QuickCalibrationBar
          store={props.store}
          router={props.router}
          mountingMethod={() => props.settings?.values?.()?.mountingMethod}
          resetMountingFeet={() => props.settings?.values?.()?.resetMountingFeet === true}
          onSelectMountingMethod={props.onSelectMountingMethod}
          audio={props.audio}
          resetDelaysMs={props.resetDelaysMs}
          trailing={props.router ? () => (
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
      </If>
    </Card>
  );

  const changedProportionsCount = () =>
    visibleProportionKeys().reduce((n, key) => n + Number(offsets()[key] !== neutral[key]), 0);
  const modeLabel = (id: "proportions" | "points") => {
    const count = id === "proportions"
      ? changedProportionsCount()
      : points().reduce((n, point) => n + Number(displaced(point)), 0);
    const label = t(`game-offsets-tab-${id}`);
    return count ? `${label} (${count})` : label;
  };
  const layerLabel = () => t(proportions() ? "game-offsets-proportions-enabled" : "game-offsets-points-enabled");
  const guidance = (id: string, hint: string) => (
    <View class="flex-row items-center gap-1">
      <Text class="min-w-0 flex-1 text-(length:--type-xs) text-muted-foreground">{t(`game-offsets-tip-${id}`)}</Text>
      <Info label={t(`game-offsets-${id}`)} text={t(`game-offsets-${hint}-hint`)} />
    </View>
  );

  const renderControlsCard = () => (
    <Card testID="game-offsets-controls-card" class="min-w-0 gap-2 p-3">
      <View ref={modeBar} class="min-w-0 flex-row flex-wrap items-center justify-between gap-2"
        onLayout={({ bounds }) => narrowControls.set(bounds.size.width < 420)}>
        <If when={devMode()} else={(
          <View class="flex-row flex-wrap items-center gap-2">
            <SearchTarget label={t("game-offsets-proportions-enabled")}>
              <Switch size="sm" testID="game-offsets-proportions-enabled"
                label={t("game-offsets-proportions-enabled")} checked={offsets().proportionsEnabled}
                disabled={blocked() || action.pending()} onChange={({ checked }) => setLayer(checked)} />
            </SearchTarget>
            <If when={changedProportionsCount() > 0}>
              <Badge testID="game-offsets-changed-count" class="self-center" label={String(changedProportionsCount())} />
            </If>
          </View>
        )}>
          <Tabs size="sm" orientation={narrowControls() ? "vertical" : "horizontal"}
            options={[
              { value: "proportions", testID: "game-offsets-tab-proportions", label: modeLabel("proportions"), disabled: blocked() },
              { value: "points", testID: "game-offsets-tab-points", label: modeLabel("points") },
            ]}
            value={proportions() ? "proportions" : "points"}
            onChange={({ value }) => value === "proportions" ? selectSection(lastSection) : select(lastPoint, side())} />
          <SearchTarget label={layerLabel()}>
            <Switch size="sm" testID={proportions() ? "game-offsets-proportions-enabled" : "game-offsets-points-enabled"}
              label={layerLabel()} checked={proportions() ? offsets().proportionsEnabled : offsets().pointsEnabled}
              disabled={blocked() || action.pending()} onChange={({ checked }) => setLayer(checked)} />
          </SearchTarget>
        </If>
      </View>
      <If when={proportions()} else={(
        <View testID="game-offsets-points-group" class="min-w-0 gap-2">
          <If when={avatar && !editingGeneral()} else={(
            <If when={activeSettingHighlight()?.label === t("game-offsets-avatar-points")}>
              <SearchTarget label={t("game-offsets-avatar-points")}>
                <Text class="text-(length:--type-sm) text-foreground">{t(avatar ? "game-offsets-override-kept" : "game-offsets-no-avatar")}</Text>
              </SearchTarget>
            </If>
          )}>
            <SearchTarget label={t("game-offsets-avatar-points")} class="flex-row items-center gap-1">
              <Switch size="sm" testID="game-offsets-avatar-points" label={t("game-offsets-avatar-points")}
                checked={!!offsets().avatarPoints} disabled={blocked() || action.pending()}
                onChange={({ checked }) => setAvatarPoints(checked)} />
              <Info label={t("game-offsets-avatar-points")} text={t("game-offsets-avatar-points-desc")} />
            </SearchTarget>
          </If>
          <View class="flex-row flex-wrap items-center gap-1.5">
            <Each of={groups} key={(item) => item.id}>
              {(item) => (
                <SearchTarget label={t(`game-offsets-${item().id}`)}>
                  <Button size="sm" testID={`game-offsets-${item().id}`} label={t(`game-offsets-${item().id}`)}
                    selected={selection() === item()} variant={selection() === item() ? "primary" : "secondary"}
                    disabled={blocked()} onPress={() => select(item(), side())} />
                </SearchTarget>
              )}
            </Each>
            <Button size="sm" testID="game-offsets-reset" icon="rotate-ccw" variant="ghost"
              label={t(linked() ? "game-offsets-reset-pair" : "game-offsets-reset")}
              disabled={!canReset() || action.pending()} onPress={resetPoints} />
          </View>
        </View>
      )}>
        <View testID="game-offsets-proportions-group" class="flex-row flex-wrap items-center gap-1.5">
          <Each of={sections} key={(id) => id}>
            {(id) => (
              <SearchTarget label={t(`game-offsets-${id()}`)}>
                <Button size="sm" testID={`game-offsets-${id()}`} label={t(`game-offsets-${id()}`)}
                  selected={selection() === id()} variant={selection() === id() ? "primary" : "secondary"}
                  onPress={() => selectSection(id())} />
              </SearchTarget>
            )}
          </Each>
          <Button size="sm" testID={`game-${section()}-reset`} icon="rotate-ccw" variant="ghost"
            label={t(`game-offsets-${section()}-reset`)} disabled={action.pending() || !sectionChanged()} onPress={resetSection} />
        </View>
      </If>

      <View class="min-w-0 gap-2 border-t border-border pt-2">
        <If when={proportions()} else={<>
          <If when={group().paired}>
            <View class="flex-row flex-wrap items-center justify-between gap-2 rounded-lg bg-secondary/40 px-2.5 py-1.5">
              <View class="flex-row flex-wrap items-center gap-1.5">
                <Each of={[0, 1] as const} key={(i) => i}>
                  {(i) => (
                    <Button size="sm" testID={`game-offsets-side-${i()}`} selected={side() === i()}
                      label={t(i() ? "onboarding-assign_trackers-side-right" : "onboarding-assign_trackers-side-left")}
                      variant={side() === i() ? "primary" : "secondary"} disabled={blocked()}
                      onPress={() => select(group(), i())} />
                  )}
                </Each>
              </View>
              <Switch size="sm" testID="game-offsets-link" label={t("game-offsets-link")} checked={linked()}
                disabled={blocked()} onChange={({ checked }) => linkOverrides.set({ ...linkOverrides(), [group().first]: checked })} />
            </View>
          </If>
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
          {guidance(group().id, group().hint)}
          <View class="rounded-lg bg-secondary/40 px-3 py-2">
            <Text testID="game-offsets-destination" class="text-(length:--type-xs) font-medium text-foreground">
              {`${t("settings-routing-outputs")}: ${route()}`}
            </Text>
          </View>
        </>}>
          <View class="min-w-0 gap-2.5">
            <Each of={visibleFields(section())} key={(field) => field.key}>
              {(field) => {
                const key = field().key;
                if (key === "hipAnchor" || key === "chestAnchor" || key === "ankleMode") {
                  const id = `game-offsets-${field().id}`;
                  const choices = key === "hipAnchor" ? Object.keys(hipPositions)
                    : key === "chestAnchor" ? Object.keys(chestRotations) : ["skeleton", "tracker"];
                  const selected = computed(() => {
                    const value = offsets()[key];
                    return typeof value === "number" ? "custom" : value;
                  });
                  const items = computed(() => {
                    const presets = choices.map((value) => ({ value, title: t(`${id}-${value}`) }));
                    return selected() === "custom"
                      ? [...presets, { value: "custom", title: t("game-offsets-hip-anchor-custom"), disabled: true }]
                      : presets;
                  });
                  return (
                    <View class="min-w-0 gap-1.5">
                      <SearchTarget label={t(id)} class="flex-row flex-wrap items-center gap-1">
                        <Text class="text-(length:--type-sm) font-semibold text-foreground">{t(id)}</Text>
                        <Info label={t(id)} text={t(`${id}-desc`)} />
                        <Select
                          testID={id}
                          class="min-w-44 max-w-full flex-1"
                          accessibilityLabel={t(id)}
                          value={selected()}
                          items={items()}
                          disabled={action.pending()}
                          onChange={({ value }) => {
                            if (!value || !choices.includes(value)) return;
                            if (key === "chestAnchor") {
                              const chestAnchor = value as GameProportions["chestAnchor"];
                              patch({ chestAnchor, chestRotationPercent: chestRotations[chestAnchor] });
                            } else patch({ [key]: value });
                          }}
                        />
                      </SearchTarget>
                      <If when={key === "hipAnchor"}>
                        <SearchTarget label={t("game-offsets-hip-position")}>
                          <ProportionSlider id="game-hip-position" label={t("game-offsets-hip-position")}
                            unit="%" step={1} min={0} max={100} value={hipPosition()} disabled={action.pending()}
                            onChange={(value) => patch({
                              hipAnchor: value === 0 ? "legs" : value === 50 ? "pelvis" : value === 100 ? "waist" : value,
                            })} />
                        </SearchTarget>
                      </If>
                    </View>
                  );
                }
                if (key === "chestRotationPercent") {
                  return (
                    <SearchTarget label={t("game-offsets-chest-rotation")} class="flex-row items-center gap-1">
                      <View class="min-w-0 flex-1">
                        <ProportionSlider id="game-chest-rotation" label={t("game-offsets-chest-rotation")}
                          unit="%" step={1} min={0} max={100} value={offsets().chestRotationPercent}
                          disabled={action.pending()} onChange={(chestRotationPercent) => patch({ chestRotationPercent })} />
                      </View>
                      <Info label={t("game-offsets-chest-rotation")} text={t("game-offsets-chest-rotation-desc")} />
                    </SearchTarget>
                  );
                }
                const percent = neutral[key] === 100;
                const min = key === "legPercent"
                  ? limits.legMin
                  : key === "torsoPercent"
                    ? (limits.torsoMin ?? limits.legMin)
                    : percent ? limits.armMin : -limits.shiftCm;
                const max = key === "legPercent"
                  ? limits.legMax
                  : key === "torsoPercent"
                    ? (limits.torsoMax ?? limits.legMax)
                    : percent ? limits.armMax : limits.shiftCm;
                return (
                  <SearchTarget label={t(`game-offsets-${field().label}`)} class="gap-1">
                    <ProportionSlider id={`game-${field().id}`} label={t(`game-offsets-${field().label}`)}
                      unit={percent ? "%" : t("unit-cm")} step={percent ? 1 : 0.1}
                      min={min} max={max}
                      value={offsets()[key]} disabled={action.pending()} onChange={(value) => patch({ [key]: value })} />
                    <If when={(key === "armPercent" || key === "legPercent" || key === "torsoPercent") && offsets()[key] !== saved()[key]}>
                      <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                        {t("game-offsets-arm-saved", { percent: saved()[key] })}
                      </Text>
                    </If>
                  </SearchTarget>
                );
              }}
            </Each>
            {guidance(section(), section() === "torso" ? "chest-shift" : section())}
          </View>
          <View class="gap-1.5 rounded-lg bg-secondary/40 px-3 py-2">
            <Each of={[0, 1] as const} key={(i) => i}>
              {(i) => {
                const torso = () => section() === "torso";
                const name = () => torso() ? t(i() ? "game-offsets-chest" : "game-offsets-hip")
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
                  <View class="gap-0.5">
                    <Text class="text-(length:--type-xs) font-medium text-foreground">
                      {`${name()} · ${destination(props, bones[torso() ? groups[i()].first : group().first + i()]!)}`}
                    </Text>
                    <If when={status()}>
                      {(message) => <Text class="text-(length:--type-xs) text-muted-foreground">{message()}</Text>}
                    </If>
                  </View>
                );
              }}
            </Each>
          </View>
        </If>
      </View>
    </Card>
  );

  const renderPreviewControlsStrip = () => (
    <View class="shrink-0 gap-2">
      <Scroll horizontal class="min-w-0 max-w-full shrink-0" contentClass="flex-row items-center gap-1">
        <Each of={views} key={(id) => id}>
          {(id) => (
            <Button size="sm" testID={`game-offsets-view-${id()}`} label={t(`game-offsets-${id()}`)}
              selected={view() === id()} variant={view() === id() ? "primary" : "secondary"}
              disabled={id() === "live" && !live()} onPress={() => pose.set(id())} />
          )}
        </Each>
      </Scroll>
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <View class="flex-row flex-wrap items-center gap-x-3 gap-y-1">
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
        <If when={!proportions()}>
          <Switch size="sm" testID="game-offsets-detail" label={t("game-offsets-detail")} checked={detail()}
            onChange={({ checked }) => detail.set(checked)} />
        </If>
      </View>
      <Popover open={workflowOpen()} onOpenChange={({ open }) => workflowOpen.set(open)} popupClass="w-72"
        trigger={<Button testID="game-offsets-vrc-workflow" size="sm" class="self-center rounded-full"
          hasPopup expanded={workflowOpen()} icon="info" label={t("game-offsets-workflow")} />}>
        <Text class="text-(length:--type-sm) text-popover-foreground">{t("game-offsets-vrc-workflow-hint")}</Text>
        <If when={devMode()}>
          <Text class="text-(length:--type-xs) text-muted-foreground">{t("game-offsets-pick")}</Text>
        </If>
      </Popover>
    </View>
  );

  const renderViewportSurface = (viewportClass: string) => (
    <View class={`relative min-h-0 overflow-hidden bg-viewport ${viewportClass}`}>
      <Viewport3D
        testID="game-offsets-preview"
        scene="skeleton"
        t={t}
        class="h-full w-full"
        styleMode={skeletonMesh() ? "mesh" : "lines"}
        resetCamera={manualCameraReset() * 100 + (detail() ? index() + 1 : 0) * views.length + views.indexOf(view())}
        gamePoint={{
          bone: bone(), points: points(), view: view(), detail: detail(), armPercent: offsets().armPercent,
          elbowShiftCm: offsets().elbowShiftCm, kneeShiftCm: offsets().kneeShiftCm,
          hipAnchor: offsets().hipAnchor, ankleMode: offsets().ankleMode,
          ankleHeightCm: offsets().ankleHeightCm, ankleShiftCm: offsets().ankleShiftCm,
          legPercent: offsets().legPercent, torsoPercent: offsets().torsoPercent,
          chestShiftCm: offsets().chestShiftCm, chestAnchor: offsets().chestAnchor,
          chestRotationPercent: offsets().chestRotationPercent,
          shoulderPercent: offsets().shoulderPercent, hipPercent: offsets().hipPercent,
          proportionsEnabled: offsets().proportionsEnabled, pointsEnabled: offsets().pointsEnabled,
          footAnchor: offsets().footAnchor,
        }}
        onGamePick={devMode() ? pick : undefined}
        onArmStatus={limbStatus.set}
      />
      <View
        style={{ pointerEvents: "none" }}
        class="absolute top-2.5 start-2.5 rounded-md border border-border/60 bg-background/85 px-2 py-0.5"
      >
        <Text class="text-(length:--type-xs) font-semibold text-foreground">
          {t(view() === "live" ? "game-offsets-live" : "game-offsets-example")}
        </Text>
      </View>
      <View class="absolute bottom-3 end-3 flex-row items-center gap-1.5">
        <IconButton
          testID="game-offsets-reset-camera"
          size="sm"
          variant="secondary"
          icon="camera"
          class="rounded-full bg-secondary/90"
          accessibilityLabel={t("preview-reset_camera")}
          tooltip={<Tooltip label={t("preview-reset_camera")} />}
          onPress={() => manualCameraReset.update((v) => v + 1)}
        />
        <IconButton
          testID="game-offsets-render-mode"
          size="sm"
          variant="secondary"
          icon={skeletonMesh() ? "cube" : "activity"}
          class="rounded-full bg-secondary/90"
          accessibilityLabel={t("preview-render_mode")}
          tooltip={<Tooltip label={t("preview-render_mode")} />}
          onPress={toggleRenderMode}
        />
      </View>
    </View>
  );

  const renderActionContent = () => (
    <View class="min-w-0 gap-2">
      <If when={props.discarded}>
        <Text accessibilityLiveRegion="polite" class="text-(length:--type-xs) text-foreground">{t("game-offsets-discarded")}</Text>
      </If>
      <SettingsError message={previewFailed() || action.error() !== null ? t("game-offsets-failed") : null} />
      <If when={notice()}>
        {(id) => <Text accessibilityLiveRegion="polite" class="text-(length:--type-xs) font-medium text-foreground">{t(`game-offsets-${id()}`)}</Text>}
      </If>
      <View class="flex-row flex-wrap items-center justify-end gap-2">
        <If when={dirty()}>
          <Text class="min-w-24 flex-1 text-(length:--type-sm) font-medium text-foreground">
            {t(sharedChanged() ? "game-offsets-shared-dirty" : "game-offsets-dirty")}
          </Text>
        </If>
        <Button size="sm" testID="game-offsets-cancel" label={t("settings-profiles-cancel")} disabled={!dirty() || action.pending()} onPress={discard} />
        <If when={avatar && (!props.saved.avatarId || mixed())}>
          <Button size="sm" testID="game-offsets-avatar-save" label={t("game-offsets-avatar-save")}
            disabled={action.pending() || blocked()} onPress={saveAvatar} />
        </If>
        <Button size="sm" testID="game-offsets-apply" label={t(mixed() ? "game-offsets-save-all" : "game-offsets-apply")} variant="primary"
          disabled={!dirty() || blocked() || action.pending()}
          onPress={applyDraft} />
      </View>
    </View>
  );

  const renderAvatarRenameRow = (id: string) => (
    <View testID={`game-offsets-rename-row-${id}`} class="min-w-0 flex-row flex-wrap items-center gap-1.5">
      <Input
        testID="game-offsets-avatar-name-input"
        size="sm"
        class="min-w-44 flex-1"
        accessibilityLabel={t("game-offsets-avatar-remark")}
        placeholder={t("game-offsets-avatar-remark-placeholder")}
        maxLength={MAX_GAME_AVATAR_NAME_CHARS}
        value={renameDraft()}
        disabled={action.pending()}
        returnKeyType="done"
        onChange={({ value }) => renameDraft.set(value)}
        onSubmit={() => { void commitRename(id); }}
        onKeyDown={({ key }) => { if (key === "Escape") cancelRename(); }}
      />
      <Button
        testID="game-offsets-avatar-name-save"
        size="sm"
        variant="primary"
        label={t("game-offsets-avatar-remark-save")}
        disabled={action.pending()}
        onPress={() => { void commitRename(id); }}
      />
      <Button
        testID="game-offsets-avatar-name-cancel"
        size="sm"
        variant="ghost"
        label={t("settings-profiles-cancel")}
        disabled={action.pending()}
        onPress={cancelRename}
      />
    </View>
  );

  const renderAvatarCard = () => (
    <SearchTarget label={t("game-offsets-profiles")}>
      <Collapsible testID="game-offsets-profiles" class="rounded-lg border border-border bg-card"
        open={!!profiles()} disabled={action.pending() || epoch === null || !props.settings?.listGameAvatars}
        label={t("game-offsets-profiles")}
        summary={<Badge label={profiles() ? String(profileIds().length) : t(offsets().avatarId ? "game-offsets-avatar" : "game-offsets-general")} />}
        onOpenChange={({ open }) => {
          deleting.set(null);
          if (open) loadProfiles();
          else profiles.set(null);
        }}>
      <Text class="text-(length:--type-xs) text-muted-foreground">{t(devMode() ? "game-offsets-shared" : "game-offsets-shared-basic")}</Text>
      <View class="flex-row flex-wrap items-center gap-2 pt-0.5">
        <If when={avatar && props.settings?.clearGameAvatar}>
          <Button size="sm" testID="game-offsets-clear-avatar" label={t("game-offsets-clear-avatar")}
            disabled={dirty() || action.pending() || epoch === null}
            onPress={() => { if (epoch !== null) void action.run(() => props.settings!.clearGameAvatar!(epoch)); }} />
        </If>
        <If when={!avatar && profileIds().length > 0}>
          <IconButton
            testID="game-offsets-toggle-avatar-mask"
            size="sm"
            variant="ghost"
            icon={revealAvatarIds() ? "eye-off" : "eye"}
            accessibilityLabel={t(revealAvatarIds() ? "game-offsets-avatar-mask-id" : "game-offsets-avatar-reveal-id")}
            tooltip={<Tooltip label={t(revealAvatarIds() ? "game-offsets-avatar-mask-id" : "game-offsets-avatar-reveal-id")} />}
            onPress={() => revealAvatarIds.update((v) => !v)}
          />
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
          <View class="min-w-0 gap-2 border-t border-border/60 pt-2">
            <View class="min-w-0 flex-row flex-wrap items-center gap-2">
              <Text class="min-w-44 flex-1 text-(length:--type-sm) text-foreground">
                {deleting() === id() ? t("settings-profiles-delete_confirm", { name: avatarLabel(id()) }) : avatarLabel(id())}
              </Text>
              <If when={deleting() === id()} else={<>
                <If when={props.settings?.setGameAvatarName && epoch !== null}>
                  <IconButton
                    size="sm"
                    variant="ghost"
                    icon="pencil"
                    testID={`game-offsets-rename-${id()}`}
                    accessibilityLabel={t("game-offsets-avatar-remark")}
                    tooltip={<Tooltip label={t("game-offsets-avatar-remark")} />}
                    disabled={action.pending()}
                    onPress={() => (renaming() === id() ? cancelRename() : startRename(id()))}
                  />
                </If>
                <Button size="sm" testID={`game-offsets-copy-${id()}`} label={t("game-offsets-copy")}
                  disabled={blocked() || action.pending()} onPress={() => copyProportions(id())} />
                <Button size="sm" testID={`game-offsets-delete-${id()}`} label={t("settings-profiles-delete")}
                  disabled={dirty() || action.pending()} onPress={() => { cancelRename(); deleting.set(id()); }} />
              </>}>
                <Button size="sm" variant="destructive" testID={`game-offsets-confirm-${id()}`} label={t("settings-profiles-delete_action")}
                  disabled={dirty() || action.pending()} onPress={() => removeProfile(id())} />
                <Button size="sm" variant="ghost" label={t("settings-profiles-cancel")}
                  disabled={action.pending()} onPress={() => deleting.set(null)} />
              </If>
            </View>
            <If when={renaming() === id() && id() !== avatar}>
              {renderAvatarRenameRow(id())}
            </If>
          </View>
        )}
      </Each>
      </Collapsible>
    </SearchTarget>
  );

  if (props.embeddedInWorkspace) {
    if (platform.os === "android") {
      cleanup(BackHandler.on("press", () => {
        if (dockedWorkspace() || previewCollapsedCompact() || props.showAsideOverride?.()) return false;
        props.onBeforeLayoutChange?.();
        previewCollapsedCompact.set(true);
        return true;
      }));
    }
    return (
      <View
        testID="game-offsets-workspace-split"
        class={`min-h-0 flex-1 ${dockedWorkspace() ? "flex-row" : "flex-col"}`}
        onLayout={({ bounds }) => previewPane.setContainerWidth(bounds.size.width)}
      >
        <View
          testID="game-offsets-controls-pane"
          class="min-h-0 min-w-0 flex-1 flex-col"
          onLayout={({ bounds }) => {
            previewOnLeft = bounds.origin.x > 0;
          }}
        >
          <Scroll class="min-h-0 flex-1" contentClass="gap-3 p-3 sm:p-4">
            {renderMigrationNotice()}
            {renderTopCard()}
            {renderControlsCard()}
            {renderAvatarCard()}
            <VrchatModes store={props.store} settings={props.settings} open={modesOpen()} onChange={modesOpen.set} />
          </Scroll>
          <View
            testID="game-offsets-action-bar"
            class={`shrink-0 border-t px-3 py-2.5 sm:px-4 ${dirty() ? "border-primary/50 bg-card" : "border-border bg-background"}`}
          >
            {renderActionContent()}
          </View>
        </View>
        <If when={dockedWorkspace()}>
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
        <View
          testID="game-offsets-preview-pane"
          style={dockedWorkspace() ? { width: previewPane.width() } : undefined}
          class={`${
            dockedWorkspace()
              ? "h-auto border-t-0"
              : previewCollapsedCompact()
                ? "h-auto w-full border-t"
                : "h-72 sm:h-80 w-full border-t"
          } shrink-0 flex-col border-border bg-background`}
        >
          <View class="shrink-0 flex-row items-center gap-2 p-2.5 sm:p-3">
            <View class="min-w-0 flex-1">
              <QuickCalibrationBar
                bare
                store={props.store}
                router={props.router}
                mountingMethod={() => props.settings?.values?.()?.mountingMethod}
                resetMountingFeet={() => props.settings?.values?.()?.resetMountingFeet === true}
                onSelectMountingMethod={props.onSelectMountingMethod}
                audio={props.audio}
                resetDelaysMs={props.resetDelaysMs}
              />
            </View>
            <If when={!dockedWorkspace()}>
              <IconButton
                testID="game-offsets-toggle-preview-pane"
                class="min-h-12 min-w-12"
                size="sm"
                variant="secondary"
                icon={previewCollapsedCompact() ? "eye" : "eye-off"}
                accessibilityLabel={t(previewCollapsedCompact() ? "preview-enable_render" : "preview-disable_render")}
                onPress={() => {
                  props.onBeforeLayoutChange?.();
                  previewCollapsedCompact.update((v) => !v);
                }}
              />
            </If>
          </View>
          <If when={props.showAsideTabs?.()}>
            {props.renderAsideTabs?.()}
          </If>
          <If when={props.showAsideOverride?.()} else={(
            <If when={dockedWorkspace() || !previewCollapsedCompact()}>
              {renderViewportSurface("flex-1 border-t border-border")}
              <View class="shrink-0 border-t border-border bg-background px-3 py-2.5">
                {renderPreviewControlsStrip()}
              </View>
            </If>
          )}>
            {props.renderAsideOverride?.()}
          </If>
        </View>
      </View>
    );
  }

  return (
    <View class="min-w-0 gap-3 pb-3" onLayout={({ bounds }) => wide.set(bounds.size.width >= 720)}>
      {renderMigrationNotice()}
      {renderTopCard()}
      <View class={wide() ? "min-w-0 flex-row items-start gap-3" : "min-w-0 gap-3"}>
        <View testID="game-offsets-controls-pane" class="min-w-0 flex-1">
          {renderControlsCard()}
        </View>
        <Card testID="game-offsets-preview-pane" class={wide() ? "w-80 xl:w-96 shrink-0 gap-2.5 p-3" : "min-w-0 gap-2.5 p-3"}>
          {renderViewportSurface(wide() ? "h-72 rounded-lg border border-border/60" : "h-56 rounded-lg border border-border/60")}
          {renderPreviewControlsStrip()}
        </Card>
      </View>
      <Card testID="game-offsets-action-bar" class={`min-w-0 p-3 ${dirty() ? "border-primary/50" : ""}`}>
        {renderActionContent()}
      </Card>
      {renderAvatarCard()}
      <VrchatModes store={props.store} settings={props.settings} open={modesOpen()} onChange={modesOpen.set} />
    </View>
  );
}

function VrchatModes(props: SettingsFormProps & { open: boolean; onChange: (open: boolean) => void }) {
  const t = props.store.t;
  const warnings = computed(() => props.settings?.vrcWarnings?.()?.filter((item) =>
    item.id === "avatarMeasurementTypeOk" || item.id === "spineModeOk",
  ));
  const conflict = () => warnings()?.some((item) => !item.valid);
  const current = (id: string, key: string) => {
    const value = props.settings?.vrcWarnings?.()?.find((item) => item.id === id)?.current;
    return `${t(key)}: ${!value || value === "—" ? t(`${key}-UNKNOWN`) : value}`;
  };
  return (
    <SearchTarget label={t("game-offsets-modes")}>
      <Collapsible testID="game-offsets-modes" class="rounded-lg border border-border bg-card"
        label={t("game-offsets-modes")} open={props.open} onOpenChange={({ open }) => props.onChange(open)}
        summary={<Badge testID="game-offsets-modes-status" status={conflict() ? "warning" : warnings()?.length ? "ok" : "info"}
          class={conflict() ? "bg-warning/15" : ""} textClass={conflict() ? "text-warning-text" : ""}
          label={t(conflict() ? "game-offsets-modes-conflict" : warnings()?.length ? "game-offsets-modes-ok" : "game-offsets-modes-unknown")} />}>
      <View class="flex-row flex-wrap items-center justify-end gap-2">
        <If when={props.settings?.refreshVrcWarnings}>
          <Button testID="game-offsets-reread" size="sm" variant="secondary" label={t("game-offsets-reread")}
            onPress={() => props.settings!.refreshVrcWarnings!()} />
        </If>
      </View>
      <View class="flex-row flex-wrap gap-2">
        <View class="min-w-44 flex-1 rounded-lg bg-secondary/40 px-3 py-1.5">
          <Text class="text-(length:--type-sm) text-foreground">{current("avatarMeasurementTypeOk", "vrc_config-avatar_measurement_type")}</Text>
        </View>
        <View class="min-w-44 flex-1 rounded-lg bg-secondary/40 px-3 py-1.5">
          <Text class="text-(length:--type-sm) text-foreground">{current("spineModeOk", "vrc_config-spine_mode")}</Text>
        </View>
      </View>
      <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">{t("game-offsets-modes-hint")}</Text>
      </Collapsible>
    </SearchTarget>
  );
}
