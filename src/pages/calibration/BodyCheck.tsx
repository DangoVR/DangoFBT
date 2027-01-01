import { cleanup, computed, effect, Scroll, signal, Text, untracked, View } from "nsh";
import type { Bone, ProfileEpoch, Translate } from "../../store";
import { Badge, Button, Checkbox, Collapsible, Dialog, Icon, NumberInput, Select, StatusDot, Switch, Toggle, type Status } from "../../ui";

const layerNames = ["physical", "game", "bindings"] as const;
type Layer = typeof layerNames[number];

export type TapeBone =
  | "HIPS_WIDTH"
  | "SHOULDERS_WIDTH"
  | "UPPER_LEG"
  | "LOWER_LEG"
  | "UPPER_ARM"
  | "LOWER_ARM"
  | "FOOT_LENGTH"
  | "TORSO";

interface Length {
  bone:
    | "UPPER_ARM"
    | "LOWER_ARM"
    | "UPPER_LEG"
    | "LOWER_LEG"
    | "FOOT_SHIFT"
    | "SHOULDERS_WIDTH"
    | "HIPS_WIDTH"
    | "FOOT_LENGTH"
    | "TORSO";
  before: number;
  after: number | null;
  count: number;
  spread: number;
  left?: number;
  right?: number;
  confidence: "single" | "repeat" | "stable" | "unstable";
}

interface Selection {
  bone: Bone;
  mode: "joint" | "mount" | "tape";
  hand: "left" | "right";
  tipCm: [number, number, number];
  tapeBone: TapeBone | null;
}

interface Reading {
  probeCm: number;
  targetCm: number;
  deltaCm: number;
  distanceCm?: number;
  horizontalCm?: number;
}

interface TapeReading {
  distanceCm: number;
  dyCm: number;
  horizontalCm: number;
}

interface Snapshot extends Partial<Reading> {
  state: "off" | "unavailable" | "waiting" | "head" | "hand" | "tracker" | "ready" | "busy" | "error";
  saved?: boolean;
  mark?: Reading & { localCm?: number[] };
  sample?: number;
  marked?: Bone[];
  counts?: Partial<Record<Bone, number>>;
  lengths?: Length[];
  applied?: boolean;
  tapeDragging?: boolean;
  tapeLive?: TapeReading;
  tapeLast?: TapeReading;
  tapeHistory?: TapeReading[];
}

type BodyCheckRequest = (action: string, options: unknown) => unknown;

const joints: readonly Bone[] = [
  "Neck", "UpperChest", "Hip", "LeftUpperLeg", "RightUpperLeg", "LeftLowerLeg", "RightLowerLeg",
  "LeftFoot", "RightFoot", "LeftUpperArm", "RightUpperArm", "LeftLowerArm", "RightLowerArm", "LeftHand", "RightHand",
];
const mounts: readonly Bone[] = [
  "Head", "Neck", "UpperChest", "LowerChest", "UpperWaist", "LowerWaist", "Hip",
  "LeftUpperLeg", "RightUpperLeg", "LeftLowerLeg", "RightLowerLeg", "LeftFoot", "RightFoot",
  "LeftShoulder", "RightShoulder", "LeftUpperArm", "RightUpperArm", "LeftLowerArm", "RightLowerArm", "LeftHand", "RightHand",
];
const tapeBones: readonly TapeBone[] = [
  "HIPS_WIDTH", "SHOULDERS_WIDTH", "UPPER_LEG", "LOWER_LEG", "UPPER_ARM", "LOWER_ARM", "FOOT_LENGTH", "TORSO",
];
const jointNames: Record<string, string> = {
  UpperLeg: "hip", LowerLeg: "knee", Foot: "ankle", LowerArm: "elbow", Hand: "wrist",
};

const defaultSelection = (): Selection => ({
  bone: "LeftLowerLeg",
  mode: "tape",
  hand: "right",
  tipCm: [0, 0, 0],
  tapeBone: null,
});

const defaultLayers = () => ({ physical: true, game: false, bindings: false, preview: false });

function targetLabel(t: Translate, mode: Selection["mode"], bone: Bone) {
  if (mode === "joint") {
    const joint = jointNames[bone.replace(/^(Left|Right)/, "")];
    if (joint) return t(`body-check-${joint}`, { side: t(bone.startsWith("Left") ? "tracker-rotation-left" : "tracker-rotation-right") });
    bone = bone.replace("UpperArm", "Shoulder") as Bone;
  }
  return t(`body_part-${bone.replace(/([a-z])([A-Z])/g, "$1_$2").toUpperCase()}`);
}

function tapeBoneLabel(t: Translate, bone: TapeBone | null) {
  if (bone === null) return t("body-check-tape-free");
  return t(`skeleton_bone-${bone === "TORSO" ? "torso_group" : bone}`);
}

function signedOneDecimal(value: number) {
  const fixed = value.toFixed(1);
  return Number(fixed) > 0 ? `+${fixed}` : fixed === "-0.0" ? "0.0" : fixed;
}

function values(t: Translate, { probeCm, targetCm, deltaCm }: Partial<Reading>) {
  if (probeCm == null || targetCm == null || deltaCm == null) return "";
  return t("body-check-values", {
    probe: probeCm.toFixed(1),
    target: targetCm.toFixed(1),
    delta: signedOneDecimal(deltaCm),
  });
}

function distanceBreakdown(t: Translate, { distanceCm, horizontalCm }: Partial<Reading>) {
  if (distanceCm == null || horizontalCm == null) return "";
  return t("body-check-distance_breakdown", {
    distance: distanceCm.toFixed(1),
    horizontal: horizontalCm.toFixed(1),
  });
}

export interface BodyCheckController {
  available: () => boolean;
  globalHosted: boolean;
  hasDockedHost: () => boolean;
  registerDockedHost: (active: () => boolean) => void;
  t: Translate;
  state: () => Snapshot["state"];
  active: () => boolean;
  panelOpen: () => boolean;
  statusTone: () => Status;
  selection: () => Selection;
  snapshot: () => Snapshot;
  layers: () => ReturnType<typeof defaultLayers>;
  mode: () => Selection["mode"];
  targets: () => { value: Bone; title: string }[];
  tapeTargets: () => { value: string; title: string }[];
  live: () => string;
  liveDistance: () => string;
  mark: () => string | undefined;
  markDistance: () => string;
  tapeDisplay: () => TapeReading | null;
  pointCount: () => number | undefined;
  marked: () => string | undefined;
  hasChange: () => boolean;
  confirmed: () => number | null;
  setConfirmed: (value: number | null) => void;
  applied: () => boolean;
  barSummary: () => string;
  cm: (meters: number) => string;
  comparison: (row: Length) => string;
  sides: (row: Length) => string;
  start: () => void;
  stop: () => void;
  openPanel: () => void;
  hidePanel: () => void;
  dismissOverlay: () => void;
  refresh: () => void;
  send: (action: "start" | "select" | "read" | "save" | "clear" | "layers" | "reset" | "apply") => void;
  toggle: (layer: Layer | "preview", checked: boolean) => void;
  select: (change: Partial<Selection>) => void;
  setTip: (index: number, value: number | null) => void;
}

export function createBodyCheckController(options: {
  request: () => BodyCheckRequest | undefined;
  epoch: () => ProfileEpoch | null;
  onApplied?: () => void;
  globalHost?: boolean;
  t: Translate;
}): BodyCheckController {
  const t = options.t;
  const globalHosted = options.globalHost === true;
  const selection = signal<Selection>(defaultSelection());
  const snapshot = signal<Snapshot>({ state: "off" });
  const layers = signal(defaultLayers());
  const confirmed = signal<number | null>(null);
  const applied = signal(false);
  const dockedHosts = signal<readonly (() => boolean)[]>([]);
  const hasDockedHost = computed(() => dockedHosts().some((hostActive) => hostActive()));
  const dockedOpen = signal(false);
  const dialogOpen = signal(false);
  const panelOpen = computed(() => (hasDockedHost() ? dockedOpen() : dialogOpen()));

  function registerDockedHost(hostActive: () => boolean) {
    dockedHosts.update((list) => [...list, hostActive]);
    cleanup(() => {
      dockedHosts.update((list) => list.filter((item) => item !== hostActive));
    });
  }

  const available = computed(() => Boolean(options.request()));
  const state = computed(() => snapshot().state);
  const active = computed(() => state() !== "off" && state() !== "unavailable");
  const mode = computed(() => selection().mode);
  const targets = computed(() => (mode() === "joint" ? joints : mounts).map((bone) => ({
    value: bone, title: targetLabel(t, mode(), bone),
  })));
  const tapeTargets = computed(() => [
    { value: "FREE", title: t("body-check-tape-free") },
    ...tapeBones.map((bone) => ({ value: bone, title: tapeBoneLabel(t, bone) })),
  ]);
  const marked = computed(() => {
    const { marked, counts } = snapshot();
    return marked?.map((bone) => `${targetLabel(t, "joint", bone)} ×${counts?.[bone]}`).join(" · ");
  });
  const hasChange = computed(() => Boolean(
    (selection().mode === "joint" || selection().mode === "tape")
    && snapshot().sample != null
    && snapshot().lengths?.some((row) => row.after != null && row.after !== row.before),
  ));
  const live = computed(() => values(t, snapshot()));
  const liveDistance = computed(() => distanceBreakdown(t, snapshot()));
  const pointCount = computed(() => mode() === "joint" ? snapshot().counts?.[selection().bone] : undefined);
  const mark = computed(() => {
    const reading = snapshot().mark;
    return reading && values(t, reading);
  });
  const markDistance = computed(() => {
    const reading = snapshot().mark;
    return reading ? distanceBreakdown(t, reading) : "";
  });
  const tapeDisplay = computed<TapeReading | null>(() => {
    const s = snapshot();
    return s.tapeLive ?? s.tapeLast ?? null;
  });
  const statusTone = computed<Status>(() => {
    switch (state()) {
      case "ready": return "ok";
      case "error": return "error";
      case "unavailable": return "info";
      default: return "warning";
    }
  });
  const barSummary = computed(() => {
    const current = state();
    if (current !== "ready") return t(`body-check-${current}`);
    if (mode() === "tape") {
      const reading = tapeDisplay();
      const target = tapeBoneLabel(t, selection().tapeBone);
      if (!reading) return `${t("body-check-tape")} · ${target}`;
      return `${target} · ${reading.distanceCm.toFixed(1)} ${t("unit-cm")}`;
    }
    const reading = live() || mark();
    if (!reading) return t("body-check-active");
    return `${targetLabel(t, mode(), selection().bone)} · ${reading}`;
  });

  function cm(meters: number) {
    const fixed = (meters * 100).toFixed(1);
    return `${fixed === "-0.0" ? "0.0" : fixed} ${t("unit-cm")}`;
  }

  function comparison({ before, after }: Length) {
    if (after == null) return t("body-check-remeasure");
    return after === before ? cm(before) : `${cm(before)} → ${cm(after)}`;
  }

  function sides({ left, right }: Length) {
    const parts = [];
    if (left != null) parts.push(`${t("tracker-rotation-left")} ${cm(left)}`);
    if (right != null) parts.push(`${t("tracker-rotation-right")} ${cm(right)}`);
    if (left != null && right != null) parts.push(t("body-check-difference", { delta: cm(Math.abs(left - right)) }));
    return parts.join(" · ");
  }

  function send(action: "start" | "select" | "read" | "save" | "clear" | "layers" | "reset" | "apply") {
    const request = options.request();
    if (!request) return;
    let payload: unknown = {};
    if (action === "start" || action === "select") {
      const sel = selection();
      payload = {
        bone: sel.bone,
        mode: sel.mode,
        hand: sel.hand,
        tipCm: sel.tipCm,
        ...(sel.mode === "tape" && sel.tapeBone ? { tapeBone: sel.tapeBone } : {}),
        layers: layers(),
      };
    }
    if (action === "layers") payload = layers();
    if (action === "apply") payload = { sample: confirmed() };
    try {
      const next = request(action, payload) as Snapshot;
      snapshot.set(next);
      if (next.state === "off") {
        dockedOpen.set(false);
        dialogOpen.set(false);
        confirmed.set(null);
        layers.set({ ...layers(), preview: false });
        return;
      }
      if (action === "apply" || confirmed() !== next.sample || !hasChange()) confirmed.set(null);
      if (action !== "read" || next.marked?.length || next.lengths?.length) applied.set(next.applied === true);
    } catch {
      snapshot.set({ state: "error" });
      confirmed.set(null);
    }
    if (layers().preview && !hasChange()) layers.set({ ...layers(), preview: false });
    if (action === "apply" && snapshot().applied) options.onApplied?.();
  }

  function release() {
    const request = untracked(options.request);
    if (request && untracked(active)) request("stop", {});
  }

  function resetAll() {
    release();
    selection.set(defaultSelection());
    snapshot.set({ state: "off" });
    layers.set(defaultLayers());
    confirmed.set(null);
    applied.set(false);
    dockedOpen.set(false);
    dialogOpen.set(false);
  }

  cleanup(release);

  let lastEpoch = untracked(options.epoch);
  effect(() => {
    const current = options.epoch();
    if (current === lastEpoch) return;
    lastEpoch = current;
    untracked(resetAll);
  });

  effect(() => {
    if (!available()) {
      untracked(resetAll);
    }
  });

  effect(() => {
    if (!active()) return;
    const timer = setInterval(() => send("read"), 200);
    return () => clearInterval(timer);
  });

  function start() {
    if (hasDockedHost()) {
      dockedOpen.set(true);
      dialogOpen.set(false);
    } else {
      dialogOpen.set(true);
    }
    send("start");
  }

  function stop() {
    release();
    snapshot.set({ state: "off" });
    confirmed.set(null);
    applied.set(false);
    layers.set({ ...layers(), preview: false });
    dockedOpen.set(false);
    dialogOpen.set(false);
  }

  function openPanel() {
    if (state() === "off") return;
    if (hasDockedHost()) {
      dockedOpen.set(true);
      dialogOpen.set(false);
    } else {
      dialogOpen.set(true);
    }
  }

  function hidePanel() {
    if (active()) {
      if (hasDockedHost()) dockedOpen.set(false);
      else dialogOpen.set(false);
    } else {
      stop();
    }
  }

  function dismissOverlay() {
    if (active()) dialogOpen.set(false);
    else stop();
  }

  function refresh() {
    if (active()) send("read");
  }

  function toggle(layer: Layer | "preview", checked: boolean) {
    layers.set({ ...layers(), [layer]: checked });
    send("layers");
  }

  function select(change: Partial<Selection>) {
    const prev = selection();
    const next = { ...prev, ...change };
    if (next.mode === "joint" && !joints.includes(next.bone)) next.bone = "LeftLowerLeg";
    if (
      next.hand !== prev.hand
      || next.mode !== prev.mode
      || next.tipCm !== prev.tipCm
      || next.tapeBone !== prev.tapeBone
    ) {
      layers.set({ ...layers(), preview: false });
    }
    selection.set(next);
    send("select");
  }

  function setTip(index: number, value: number | null) {
    const tipCm: Selection["tipCm"] = [...selection().tipCm];
    tipCm[index] = Math.min(20, Math.max(-20, value ?? 0));
    if (tipCm[index] !== selection().tipCm[index]) select({ tipCm });
  }

  return {
    available,
    globalHosted,
    hasDockedHost,
    registerDockedHost,
    t,
    state,
    active,
    panelOpen,
    statusTone,
    selection,
    snapshot,
    layers,
    mode,
    targets,
    tapeTargets,
    live,
    liveDistance,
    mark,
    markDistance,
    tapeDisplay,
    pointCount,
    marked,
    hasChange,
    confirmed,
    setConfirmed: (value) => confirmed.set(value),
    applied,
    barSummary,
    cm,
    comparison,
    sides,
    start,
    stop,
    openPanel,
    hidePanel,
    dismissOverlay,
    refresh,
    send,
    toggle,
    select,
    setTip,
  };
}

export function BodyCheckHeaderAction(props: {
  controller: BodyCheckController;
  onBeforeLayoutChange?: () => void;
}) {
  const ctrl = props.controller;
  const t = ctrl.t;
  return (
    <If when={ctrl.available()}>
      <If when={ctrl.active()} else={(
        <Button
          testID="body-check-start"
          size="sm"
          variant="secondary"
          icon="headset"
          label={t("body-check-title")}
          onPress={() => {
            props.onBeforeLayoutChange?.();
            ctrl.start();
          }}
        />
      )}>
        <View testID="body-check-status-badge">
          <Badge status={ctrl.statusTone()} label={t("body-check-active")} class="border border-primary/50 bg-secondary/80" />
        </View>
      </If>
    </If>
  );
}

export function BodyCheckActiveBar(props: {
  controller: BodyCheckController;
  showQuickLayers: boolean;
  flush?: boolean;
  onBeforeLayoutChange?: () => void;
}) {
  const ctrl = props.controller;
  const t = ctrl.t;
  return (
    <View
      testID="body-check-active-bar"
      class={props.flush
        ? "shrink-0 flex-row items-center gap-2.5 border-t border-primary/40 bg-card px-3 py-1.5"
        : "shrink-0 flex-row items-center gap-2 rounded-lg border border-primary/40 bg-card px-2.5 py-1.5"}
    >
      <View class={`flex-1 flex-row items-center gap-1.5 ${props.showQuickLayers ? "min-w-28" : "min-w-0"}`}>
        <StatusDot status={ctrl.statusTone()} class="shrink-0" />
        <Text
          testID="body-check-bar-summary"
          accessibilityLiveRegion="polite"
          style={{ numberOfLines: 1, textAlignVertical: "center" }}
          class="min-w-0 flex-1 truncate text-(length:--type-xs) leading-tight tabular-nums text-foreground"
        >
          {ctrl.barSummary()}
        </Text>
      </View>
      <If when={props.showQuickLayers}>
        <View class="h-4 w-px shrink-0 bg-border" />
        <Scroll horizontal class="min-w-0 max-w-full shrink" contentClass="flex-row items-center gap-1.5">
          <Each of={layerNames} key={(layer) => layer}>
            {(layer) => {
              const active = () => (ctrl.layers().preview ? layer() === "physical" : ctrl.layers()[layer()]);
              return (
                <Toggle
                  testID={`body-check-bar-${layer()}`}
                  size="sm"
                  class="min-h-0 h-7 shrink-0 gap-1.5 rounded-md px-2.5 py-0 pointer-coarse:min-h-10"
                  disabled={ctrl.layers().preview}
                  pressed={active()}
                  accessibilityLabel={t(`body-check-${layer()}`)}
                  onChange={({ pressed }) => ctrl.toggle(layer(), pressed)}
                >
                  <Icon
                    name={active() ? "eye" : "eye-off"}
                    size={12}
                    tone={active() ? "ring" : "muted-foreground"}
                  />
                  <Text
                    style={{ numberOfLines: 1, textAlignVertical: "center" }}
                    class={`text-(length:--type-xs) leading-tight ${active() ? "font-medium text-accent-foreground" : "text-muted-foreground"}`}
                  >
                    {t(`body-check-${layer()}`)}
                  </Text>
                </Toggle>
              );
            }}
          </Each>
          <If when={ctrl.hasChange()}>
            <Toggle
              testID="body-check-bar-preview"
              size="sm"
              class="min-h-0 h-7 shrink-0 gap-1.5 rounded-md px-2.5 py-0 pointer-coarse:min-h-10"
              pressed={ctrl.layers().preview}
              accessibilityLabel={t("body-check-preview")}
              onChange={({ pressed }) => ctrl.toggle("preview", pressed)}
            >
              <Icon
                name={ctrl.layers().preview ? "eye" : "eye-off"}
                size={12}
                tone={ctrl.layers().preview ? "ring" : "muted-foreground"}
              />
              <Text
                style={{ numberOfLines: 1, textAlignVertical: "center" }}
                class={`text-(length:--type-xs) leading-tight ${ctrl.layers().preview ? "font-medium text-accent-foreground" : "text-muted-foreground"}`}
              >
                {t("body-check-preview")}
              </Text>
            </Toggle>
          </If>
        </Scroll>
      </If>
      <View class="h-4 w-px shrink-0 bg-border" />
      <View class="shrink-0 flex-row items-center gap-2">
        <Button
          testID="body-check-open"
          size="sm"
          variant="secondary"
          icon="sliders"
          class="min-h-0 h-7 rounded-md px-2.5 py-0 pointer-coarse:min-h-10"
          label={t("body-check-open-panel")}
          onPress={() => {
            props.onBeforeLayoutChange?.();
            ctrl.openPanel();
          }}
        />
        <Button
          testID="body-check-stop"
          size="sm"
          variant="destructive"
          class="min-h-0 h-7 rounded-md px-2.5 py-0 pointer-coarse:min-h-10"
          label={t("body-check-stop")}
          onPress={() => {
            props.onBeforeLayoutChange?.();
            ctrl.stop();
          }}
        />
      </View>
    </View>
  );
}

function confidenceTone(confidence: Length["confidence"]): Status {
  switch (confidence) {
    case "stable": return "ok";
    case "unstable": return "warning";
    default: return "info";
  }
}

function BodyCheckBody(props: { controller: BodyCheckController }) {
  const ctrl = props.controller;
  const t = ctrl.t;
  const hasLengthSection = () =>
    (ctrl.mode() === "joint" || ctrl.mode() === "tape")
    && (ctrl.applied() || Boolean(ctrl.marked()) || (ctrl.snapshot().lengths?.length ?? 0) > 0);

  return (
    <>
      <If when={ctrl.state() !== "ready" && ctrl.state() !== "off"}>
        <View class="flex-row items-start gap-2 rounded-lg border border-border bg-secondary/40 px-3 py-2">
          <StatusDot status={ctrl.statusTone()} class="mt-0.5 shrink-0" />
          <Text testID="body-check-status" accessibilityLiveRegion="polite" class="min-w-0 flex-1 text-(length:--type-sm) text-foreground">
            {t(`body-check-${ctrl.state()}`)}
          </Text>
        </View>
      </If>
      <If when={ctrl.active()}>
        <View class="gap-1.5">
          <View class="flex-row flex-wrap items-center gap-x-3 gap-y-1">
            <Each of={layerNames} key={(layer) => layer}>
              {(layer) => (
                <Switch
                  testID={`body-check-${layer()}`}
                  size="sm"
                  label={t(`body-check-${layer()}`)}
                  disabled={ctrl.layers().preview}
                  checked={ctrl.layers().preview ? layer() === "physical" : ctrl.layers()[layer()]}
                  onChange={({ checked }) => ctrl.toggle(layer(), checked)}
                />
              )}
            </Each>
          </View>
          <If when={ctrl.hasChange()}>
            <Switch
              testID="body-check-preview"
              size="sm"
              label={t("body-check-preview")}
              checked={ctrl.layers().preview}
              onChange={({ checked }) => ctrl.toggle("preview", checked)}
            />
          </If>
          <If when={ctrl.layers().preview}>
            <Text accessibilityLiveRegion="polite" class="text-(length:--type-xs) text-foreground">
              {t("body-check-preview-help")}
            </Text>
          </If>
        </View>

        <View class="gap-2 border-t border-border/60 pt-2.5">
          <View class="flex-row flex-wrap gap-2">
            <Select
              testID="body-check-mode"
              size="sm"
              class="min-w-36 flex-1"
              accessibilityLabel={t("body-check-title")}
              value={ctrl.mode()}
              items={[
                { value: "tape", title: t("body-check-tape") },
                { value: "joint", title: t("body-check-joint") },
                { value: "mount", title: t("body-check-mount") },
              ]}
              onChange={({ value }) => {
                if (value === "joint" || value === "mount" || value === "tape") {
                  ctrl.select({ mode: value });
                }
              }}
            />
            <If when={ctrl.mode() === "tape"} else={(
              <Select
                testID="body-check-target"
                size="sm"
                class="min-w-36 flex-1"
                accessibilityLabel={t(`body-check-${ctrl.mode()}`)}
                items={ctrl.targets()}
                value={ctrl.selection().bone}
                onChange={({ value }) => { if (value) ctrl.select({ bone: value as Bone }); }}
              />
            )}>
              <Select
                testID="body-check-tape-target"
                size="sm"
                class="min-w-36 flex-1"
                accessibilityLabel={t("body-check-tape-target")}
                items={ctrl.tapeTargets()}
                value={ctrl.selection().tapeBone ?? "FREE"}
                onChange={({ value }) => {
                  if (!value) return;
                  ctrl.select({ tapeBone: value === "FREE" ? null : (value as TapeBone) });
                }}
              />
            </If>
          </View>
          <View class="flex-row flex-wrap items-center gap-2">
            <Text class="text-(length:--type-xs) text-muted-foreground">{t("body-check-controller")}</Text>
            <Select
              testID="body-check-hand"
              size="sm"
              class="w-32 shrink-0"
              accessibilityLabel={t("body-check-controller")}
              value={ctrl.selection().hand}
              items={[
                { value: "left", title: t("tracker-rotation-left") },
                { value: "right", title: t("tracker-rotation-right") },
              ]}
              onChange={({ value }) => { if (value === "left" || value === "right") ctrl.select({ hand: value }); }}
            />
          </View>

          <If when={ctrl.mode() === "tape"} else={(
            <View class="gap-1 rounded-lg bg-secondary/40 px-3 py-2">
              <Text class="text-(length:--type-xs) text-muted-foreground">{t("body-check-live")}</Text>
              <Text testID="body-check-live" class="text-(length:--type-sm) tabular-nums text-foreground">{ctrl.live() || "—"}</Text>
              <If when={ctrl.liveDistance()}>
                {(line) => <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">{line()}</Text>}
              </If>
              <Text class="text-(length:--type-xs) text-muted-foreground">
                {ctrl.pointCount() ? `${t("body-check-mark")} ×${ctrl.pointCount()}` : t("body-check-mark")}
              </Text>
              <Text testID="body-check-mark" accessibilityLiveRegion="polite" class="text-(length:--type-sm) font-semibold tabular-nums text-foreground">
                {ctrl.mark() || "—"}
              </Text>
              <If when={ctrl.markDistance()}>
                {(line) => <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">{line()}</Text>}
              </If>
              <If when={ctrl.mode() === "mount"}>
                <If when={ctrl.snapshot().saved}>
                  <Text accessibilityLiveRegion="polite" class="text-(length:--type-sm) text-foreground">{t("body-check-saved")}</Text>
                </If>
                <View class="flex-row flex-wrap gap-2 pt-1">
                  <Button
                    testID="body-check-save"
                    size="sm"
                    label={t("body-check-save")}
                    variant="primary"
                    disabled={!ctrl.snapshot().mark || ctrl.state() === "busy" || ctrl.state() === "tracker"}
                    onPress={() => ctrl.send("save")}
                  />
                  <Button
                    testID="body-check-clear"
                    size="sm"
                    label={t("body-check-clear")}
                    variant="secondary"
                    disabled={!ctrl.snapshot().saved || ctrl.state() === "busy"}
                    onPress={() => ctrl.send("clear")}
                  />
                </View>
              </If>
            </View>
          )}>
            <View testID="body-check-tape-card" class="gap-1.5 rounded-lg bg-secondary/40 px-3 py-2.5">
              <View class="flex-row flex-wrap items-center justify-between gap-2">
                <Text class="text-(length:--type-xs) text-muted-foreground">
                  {t(ctrl.snapshot().tapeDragging ? "body-check-tape-live" : "body-check-tape-last")}
                </Text>
                <If when={ctrl.snapshot().tapeDragging}>
                  <Badge status="info" label={t("body-check-tape-dragging")} />
                </If>
              </View>
              <Text testID="body-check-tape-distance" accessibilityLiveRegion="polite" class="text-(length:--type-2xl) font-bold tabular-nums text-foreground">
                {ctrl.tapeDisplay() ? `${ctrl.tapeDisplay()!.distanceCm.toFixed(1)} ${t("unit-cm")}` : "—"}
              </Text>
              <If when={ctrl.tapeDisplay()}>
                {(reading) => (
                  <Text testID="body-check-tape-axes" class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                    {t("body-check-tape-axes", {
                      dy: signedOneDecimal(reading().dyCm),
                      horizontal: reading().horizontalCm.toFixed(1),
                    })}
                  </Text>
                )}
              </If>
              <If when={(ctrl.snapshot().tapeHistory?.length ?? 0) > 0}>
                <View class="flex-row flex-wrap items-center gap-1.5 pt-1">
                  <Text class="text-(length:--type-xs) text-muted-foreground">{t("body-check-tape-history")}</Text>
                  <Each of={ctrl.snapshot().tapeHistory ?? []} key={(_, idx) => idx}>
                    {(item) => (
                      <Badge status="info" label={`${item().distanceCm.toFixed(1)} ${t("unit-cm")}`} />
                    )}
                  </Each>
                </View>
              </If>
              <If when={ctrl.selection().tapeBone === null && Boolean(ctrl.snapshot().tapeLast)}>
                <View class="pt-1">
                  <Button
                    testID="body-check-reset"
                    size="sm"
                    variant="secondary"
                    class="self-start"
                    label={t("body-check-reset")}
                    onPress={() => ctrl.send("reset")}
                  />
                </View>
              </If>
            </View>
          </If>
        </View>

        <If when={hasLengthSection()}>
          <View class="gap-2 border-t border-border/60 pt-2.5">
            <If when={ctrl.applied()}>
              <Text accessibilityLiveRegion="polite" class="text-(length:--type-sm) text-foreground">{t("body-check-applied")}</Text>
            </If>
            <If when={ctrl.marked()}>
              <Text accessibilityLiveRegion="polite" class="text-(length:--type-sm) tabular-nums text-foreground">
                {t("body-check-marked", { joints: ctrl.marked() ?? "" })}
              </Text>
            </If>
            <Each of={ctrl.snapshot().lengths ?? []} key={(row) => row.bone}>
              {(row) => (
                <View class="gap-1 border-t border-border pt-2">
                  <View class="flex-row flex-wrap justify-between gap-2">
                    <Text class="text-(length:--type-sm) font-medium text-foreground">
                      {t(`skeleton_bone-${row().bone === "TORSO" ? "torso_group" : row().bone}`)}
                    </Text>
                    <Text class="text-(length:--type-sm) font-semibold tabular-nums text-foreground">
                      {ctrl.comparison(row())}
                    </Text>
                  </View>
                  <If when={row().left != null || row().right != null}>
                    <Text class="text-(length:--type-xs) tabular-nums text-foreground">{ctrl.sides(row())}</Text>
                  </If>
                  <View class="flex-row flex-wrap items-center gap-2">
                    <Badge status={confidenceTone(row().confidence)} label={t(`body-check-${row().confidence}`)} />
                    <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                      {t("body-check-stats", { count: String(row().count), spread: ctrl.cm(row().spread) })}
                    </Text>
                  </View>
                </View>
              )}
            </Each>
            <If when={ctrl.hasChange()}>
              <Checkbox
                testID="body-check-confirm"
                size="sm"
                label={t("body-check-confirm")}
                class="self-stretch"
                checked={ctrl.confirmed() != null && ctrl.confirmed() === ctrl.snapshot().sample}
                onChange={({ checked }) => ctrl.setConfirmed(checked ? ctrl.snapshot().sample ?? null : null)}
              />
            </If>
            <If when={Boolean(ctrl.marked()) || (ctrl.snapshot().lengths?.length ?? 0) > 0}>
              <View class="flex-row flex-wrap gap-2">
                <If when={ctrl.hasChange()}>
                  <Button
                    testID="body-check-apply"
                    size="sm"
                    label={t("body-check-apply")}
                    variant="primary"
                    disabled={ctrl.state() === "busy" || ctrl.confirmed() == null || ctrl.confirmed() !== ctrl.snapshot().sample}
                    onPress={() => ctrl.send("apply")}
                  />
                </If>
                <Button
                  testID="body-check-reset"
                  size="sm"
                  label={t("body-check-reset")}
                  variant="secondary"
                  onPress={() => ctrl.send("reset")}
                />
              </View>
            </If>
          </View>
        </If>

        <View class="border-t border-border/60 pt-1.5">
          <BodyCheckTipOffsetSection controller={ctrl} />
        </View>

        <View class="gap-1.5 border-t border-border/60 pt-2.5">
          <Text class="text-(length:--type-xs) text-muted-foreground">
            {t(ctrl.mode() === "tape" ? "body-check-tape-how" : "body-check-how")}
          </Text>
          <If when={ctrl.layers().physical && !ctrl.layers().preview}>
            <Text class="text-(length:--type-xs) text-muted-foreground">{t("body-check-colors")}</Text>
          </If>
          <If when={ctrl.mode() === "joint"}>
            <Text class="text-(length:--type-xs) text-muted-foreground">{t("body-check-length-help")}</Text>
            <Text class="text-(length:--type-xs) text-muted-foreground">{t("body-check-repeat-help")}</Text>
          </If>
        </View>
      </If>
    </>
  );
}

function BodyCheckTipOffsetSection(props: { controller: BodyCheckController }) {
  const open = signal(false);
  const ctrl = props.controller;
  const t = ctrl.t;
  const tipSummary = computed(() => {
    const tip = ctrl.selection().tipCm;
    return tip.some((v) => Math.abs(v) > 1e-4) ? tip.join(", ") : null;
  });
  return (
    <Collapsible
      testID="body-check-tip-offset"
      open={open()}
      onOpenChange={({ open: next }) => open.set(next)}
      label={t("body-check-tip-offset-section")}
      summary={
        <If when={tipSummary()}>
          {(summary) => <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">{summary()}</Text>}
        </If>
      }
    >
      <View class="gap-2">
        <View class="flex-row flex-wrap gap-2">
          <Each of={["X", "Y", "Z"]} key={(axis) => axis}>
            {(axis, index) => (
              <View class="min-w-24 flex-1 gap-1 pointer-coarse:min-w-36">
                <Text class="text-(length:--type-xs) text-muted-foreground">{axis()}</Text>
                <NumberInput
                  testID={`body-check-tip-${axis()}`}
                  size="sm"
                  class="w-full"
                  min={-20}
                  max={20}
                  step={0.5}
                  accessibilityLabel={`${t("body-check-tip")} ${axis()}`}
                  placeholder="0"
                  defaultValue={ctrl.selection().tipCm[index()]}
                  onChange={({ value }) => ctrl.setTip(index(), value)}
                />
              </View>
            )}
          </Each>
        </View>
        <Text class="text-(length:--type-xs) text-muted-foreground">{t("body-check-axes")}</Text>
      </View>
    </Collapsible>
  );
}

export function BodyCheckPanel(props: {
  controller: BodyCheckController;
  showHeader?: boolean;
  showHide?: boolean;
  topBorder?: boolean;
  onBeforeLayoutChange?: () => void;
}) {
  const ctrl = props.controller;
  const t = ctrl.t;
  return (
    <View testID="body-check-panel" class={`min-h-0 flex-1 flex-col ${props.topBorder ? "border-t border-border " : ""}bg-background`}>
      <If when={props.showHeader}>
        <View class="shrink-0 flex-row items-center gap-2 border-b border-border px-3 py-2.5">
          <If when={ctrl.active()}>
            <StatusDot status={ctrl.statusTone()} class="shrink-0" />
          </If>
          <Text role="header" class="min-w-0 flex-1 text-(length:--type-base) font-semibold text-foreground">
            {t("body-check-title")}
          </Text>
        </View>
      </If>
      <Scroll testID="body-check-scroll" class="min-h-0 flex-1" contentClass="gap-2.5 p-3">
        <BodyCheckBody controller={ctrl} />
      </Scroll>
      <View class="shrink-0 flex-row flex-wrap items-center justify-end gap-2 border-t border-border p-3">
        <If when={props.showHide && ctrl.active()}>
          <Button
            testID="body-check-hide"
            size="sm"
            variant="secondary"
            label={t("body-check-hide-panel")}
            onPress={() => {
              props.onBeforeLayoutChange?.();
              ctrl.hidePanel();
            }}
          />
        </If>
        <Button
          testID="body-check-stop"
          size="sm"
          variant={ctrl.active() ? "destructive" : "secondary"}
          label={t(ctrl.state() === "unavailable" ? "step_mounting-close" : "body-check-stop")}
          onPress={() => {
            props.onBeforeLayoutChange?.();
            ctrl.stop();
          }}
        />
      </View>
    </View>
  );
}

export function BodyCheckDialog(props: {
  controller: BodyCheckController;
  onBeforeLayoutChange?: () => void;
}) {
  const ctrl = props.controller;
  const t = ctrl.t;
  return (
    <Dialog
      open={ctrl.state() !== "off" && ctrl.panelOpen()}
      onOpenChange={({ open }) => {
        if (!open) {
          props.onBeforeLayoutChange?.();
          ctrl.dismissOverlay();
        }
      }}
      accessibilityLabel={t("body-check-title")}
      class="w-[94%] max-w-2xl max-h-[90%]"
    >
      <View class="shrink-0 flex-row items-center gap-2">
        <If when={ctrl.active()}>
          <StatusDot status={ctrl.statusTone()} class="shrink-0" />
        </If>
        <Text role="header" class="min-w-0 flex-1 text-(length:--type-lg) font-semibold text-foreground">
          {t("body-check-title")}
        </Text>
      </View>
      <Scroll testID="body-check-scroll" class="min-h-0 shrink" contentClass="gap-2.5 p-1">
        <BodyCheckBody controller={ctrl} />
      </Scroll>
      <View class="shrink-0 flex-row flex-wrap items-center justify-end gap-2 border-t border-border pt-2">
        <If when={ctrl.active()}>
          <Button
            testID="body-check-hide"
            variant="secondary"
            label={t("body-check-hide-panel")}
            onPress={() => {
              props.onBeforeLayoutChange?.();
              ctrl.hidePanel();
            }}
          />
        </If>
        <Button
          testID="body-check-stop"
          variant={ctrl.active() ? "destructive" : "secondary"}
          label={t(ctrl.state() === "unavailable" ? "step_mounting-close" : "body-check-stop")}
          onPress={() => {
            props.onBeforeLayoutChange?.();
            ctrl.stop();
          }}
        />
      </View>
    </Dialog>
  );
}
