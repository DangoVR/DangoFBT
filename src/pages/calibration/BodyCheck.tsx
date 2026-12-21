import { cleanup, computed, effect, Scroll, signal, Text, View } from "nsh";
import type { Bone, Translate } from "../../store";
import { Button, Checkbox, Dialog, NumberInput, Select, Switch } from "../../ui";

const layerNames = ["physical", "game", "bindings"] as const;
type Layer = typeof layerNames[number];

interface Length {
  bone: "UPPER_ARM" | "LOWER_ARM" | "UPPER_LEG" | "LOWER_LEG" | "SHOULDERS_WIDTH" | "HIPS_WIDTH" | "TORSO";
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
  mode: "joint" | "mount";
  hand: "left" | "right";
  tipCm: [number, number, number];
}

interface Reading {
  probeCm: number;
  targetCm: number;
  deltaCm: number;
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
}

const joints: readonly Bone[] = [
  "Neck", "UpperChest", "Hip", "LeftUpperLeg", "RightUpperLeg", "LeftLowerLeg", "RightLowerLeg",
  "LeftFoot", "RightFoot", "LeftUpperArm", "RightUpperArm", "LeftLowerArm", "RightLowerArm", "LeftHand", "RightHand",
];
const mounts: readonly Bone[] = [
  "Head", "Neck", "UpperChest", "LowerChest", "UpperWaist", "LowerWaist", "Hip",
  "LeftUpperLeg", "RightUpperLeg", "LeftLowerLeg", "RightLowerLeg", "LeftFoot", "RightFoot",
  "LeftShoulder", "RightShoulder", "LeftUpperArm", "RightUpperArm", "LeftLowerArm", "RightLowerArm", "LeftHand", "RightHand",
];
const jointNames: Record<string, string> = {
  UpperLeg: "hip", LowerLeg: "knee", Foot: "ankle", LowerArm: "elbow", Hand: "wrist",
};

function targetLabel(t: Translate, mode: Selection["mode"], bone: Bone) {
  if (mode === "joint") {
    const joint = jointNames[bone.replace(/^(Left|Right)/, "")];
    if (joint) return t(`body-check-${joint}`, { side: t(bone.startsWith("Left") ? "tracker-rotation-left" : "tracker-rotation-right") });
    bone = bone.replace("UpperArm", "Shoulder") as Bone;
  }
  return t(`body_part-${bone.replace(/([a-z])([A-Z])/g, "$1_$2").toUpperCase()}`);
}

function values(t: Translate, { probeCm, targetCm, deltaCm }: Partial<Reading>) {
  if (probeCm == null || targetCm == null || deltaCm == null) return "";
  const delta = deltaCm.toFixed(1);
  return t("body-check-values", {
    probe: probeCm.toFixed(1), target: targetCm.toFixed(1),
    delta: Number(delta) > 0 ? `+${delta}` : delta === "-0.0" ? "0.0" : delta,
  });
}

export function BodyCheck(props: {
  request: (action: string, options: unknown) => unknown;
  onApplied?: () => void;
  t: Translate;
}) {
  const t = props.t;
  const selection = signal<Selection>({ bone: "LeftLowerLeg", mode: "joint", hand: "right", tipCm: [0, 0, 0] });
  const snapshot = signal<Snapshot>({ state: "off" });
  const layers = signal({ physical: true, game: false, bindings: false, preview: false });
  const confirmed = signal<number | null>(null);
  const applied = signal(false);
  const marked = computed(() => {
    const { marked, counts } = snapshot();
    return marked?.map((bone) => `${targetLabel(t, "joint", bone)} ×${counts?.[bone]}`).join(" · ");
  });
  const hasChange = computed(() => selection().mode === "joint" && snapshot().sample != null
    && snapshot().lengths?.some((row) => row.after != null && row.after !== row.before));
  function cm(meters: number) {
    return `${(meters * 100).toFixed(1)} ${t("unit-cm")}`;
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
  const state = computed(() => snapshot().state);
  const active = computed(() => state() !== "off" && state() !== "unavailable");
  const mode = computed(() => selection().mode);
  const targets = computed(() => (mode() === "joint" ? joints : mounts).map((bone) => ({
    value: bone, title: targetLabel(t, mode(), bone),
  })));
  const live = computed(() => values(t, snapshot()));
  const pointCount = computed(() => mode() === "joint" ? snapshot().counts?.[selection().bone] : undefined);
  const mark = computed(() => {
    const reading = snapshot().mark;
    return reading && values(t, reading);
  });

  function send(action: "start" | "select" | "read" | "save" | "clear" | "layers" | "reset" | "apply") {
    let options: unknown = {};
    if (action === "start" || action === "select") options = { ...selection(), layers: layers() };
    if (action === "layers") options = layers();
    if (action === "apply") options = { sample: confirmed() };
    try {
      const next = props.request(action, options) as Snapshot;
      snapshot.set(next);
      if (action === "apply" || confirmed() !== next.sample || !hasChange()) confirmed.set(null);
      if (action !== "read" || next.marked?.length) applied.set(next.applied === true);
    } catch {
      snapshot.set({ state: "error" });
      confirmed.set(null);
    }
    if (layers().preview && !hasChange()) layers.set({ ...layers(), preview: false });
    if (action === "apply" && snapshot().applied) props.onApplied?.();
  }

  function toggle(layer: Layer | "preview", checked: boolean) {
    layers.set({ ...layers(), [layer]: checked });
    send("layers");
  }

  function release() {
    if (active()) props.request("stop", {});
  }
  cleanup(release);

  function stop() {
    release();
    snapshot.set({ state: "off" });
    confirmed.set(null);
    layers.set({ ...layers(), preview: false });
  }

  effect(() => {
    if (!active()) return;
    const timer = setInterval(() => send("read"), 200);
    return () => clearInterval(timer);
  });

  function select(change: Partial<Selection>) {
    const next = { ...selection(), ...change };
    if (next.mode === "joint" && !joints.includes(next.bone)) next.bone = "LeftLowerLeg";
    if (next.hand !== selection().hand || next.mode !== selection().mode || next.tipCm !== selection().tipCm) {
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

  return (
    <>
      <Button testID="body-check-start" size="sm" variant="secondary" icon="headset" label={t("body-check-title")}
        onPress={() => send("start")} />
      <Dialog open={state() !== "off"} onOpenChange={({ open }) => { if (!open) stop(); }}
        accessibilityLabel={t("body-check-title")} class="w-[94%] max-w-2xl max-h-[90%]">
        <Text role="header" class="shrink-0 text-(length:--type-lg) font-semibold text-foreground">{t("body-check-title")}</Text>
        <Scroll testID="body-check-scroll" class="min-h-0 shrink" contentClass="gap-3 p-1">
          <If when={state() !== "ready" && state() !== "off"}>
            <Text testID="body-check-status" accessibilityLiveRegion="polite" class="text-foreground">{t(`body-check-${state()}`)}</Text>
          </If>
          <If when={active()}>
            <View class="flex-row flex-wrap items-end gap-2">
              <Select testID="body-check-mode" class="min-w-44 flex-1" accessibilityLabel={t("body-check-title")} value={mode()}
                items={[{ value: "joint", title: t("body-check-joint") }, { value: "mount", title: t("body-check-mount") }]}
                onChange={({ value }) => { if (value === "joint" || value === "mount") select({ mode: value }); }} />
              <Select testID="body-check-target" class="min-w-44 flex-1" accessibilityLabel={t(`body-check-${mode()}`)}
                items={targets()} value={selection().bone}
                onChange={({ value }) => { if (value) select({ bone: value as Bone }); }} />
              <View class="min-w-44 flex-1 gap-1">
                <Text class="text-(length:--type-sm) text-muted-foreground">{t("body-check-controller")}</Text>
                <Select testID="body-check-hand" accessibilityLabel={t("body-check-controller")} value={selection().hand}
                  items={[{ value: "left", title: t("tracker-rotation-left") }, { value: "right", title: t("tracker-rotation-right") }]}
                  onChange={({ value }) => { if (value === "left" || value === "right") select({ hand: value }); }} />
              </View>
            </View>
            <Text class="text-foreground">{t("body-check-how")}</Text>
            <View class="gap-2 rounded-lg bg-secondary/40 p-3">
              <Text class="text-(length:--type-sm) text-muted-foreground">{t("body-check-live")}</Text>
              <Text testID="body-check-live" class="tabular-nums text-foreground">{live() || "—"}</Text>
              <Text class="text-(length:--type-sm) text-muted-foreground">
                {pointCount() ? `${t("body-check-mark")} ×${pointCount()}` : t("body-check-mark")}
              </Text>
              <Text testID="body-check-mark" accessibilityLiveRegion="polite" class="font-semibold tabular-nums text-foreground">{mark() || "—"}</Text>
              <If when={mode() === "mount"}>
                <If when={snapshot().saved}>
                  <Text accessibilityLiveRegion="polite" class="text-foreground">{t("body-check-saved")}</Text>
                </If>
                <View class="flex-row flex-wrap gap-2">
                  <Button testID="body-check-save" label={t("body-check-save")} variant="primary"
                    disabled={!snapshot().mark || state() === "busy" || state() === "tracker"} onPress={() => send("save")} />
                  <Button testID="body-check-clear" label={t("body-check-clear")} variant="secondary"
                    disabled={!snapshot().saved || state() === "busy"} onPress={() => send("clear")} />
                </View>
              </If>
            </View>
            <View class="flex-row flex-wrap items-center gap-2">
              <Each of={layerNames} key={(layer) => layer}>
                {(layer) => (
                  <Switch testID={`body-check-${layer()}`} size="sm" label={t(`body-check-${layer()}`)}
                    disabled={layers().preview} checked={layers().preview ? layer() === "physical" : layers()[layer()]}
                    onChange={({ checked }) => toggle(layer(), checked)} />
                )}
              </Each>
            </View>
            <If when={hasChange()}>
              <Switch testID="body-check-preview" size="sm" label={t("body-check-preview")}
                checked={layers().preview} onChange={({ checked }) => toggle("preview", checked)} />
            </If>
            <If when={layers().preview}>
              <Text accessibilityLiveRegion="polite" class="text-foreground">{t("body-check-preview-help")}</Text>
            </If>
            <If when={layers().physical && !layers().preview}>
              <Text class="text-(length:--type-sm) text-muted-foreground">{t("body-check-colors")}</Text>
            </If>
            <If when={mode() === "joint"}>
              <Text class="text-(length:--type-sm) text-muted-foreground">{t("body-check-length-help")}</Text>
              <Text class="text-(length:--type-sm) text-muted-foreground">{t("body-check-repeat-help")}</Text>
              <If when={applied()}>
                <Text accessibilityLiveRegion="polite" class="text-foreground">{t("body-check-applied")}</Text>
              </If>
              <If when={marked()}>
                <Text accessibilityLiveRegion="polite" class="tabular-nums text-foreground">{t("body-check-marked", { joints: marked() ?? "" })}</Text>
                <Each of={snapshot().lengths ?? []} key={(row) => row.bone}>
                  {(row) => (
                    <View class="gap-1 border-t border-border pt-2">
                      <View class="flex-row flex-wrap justify-between gap-2">
                        <Text class="font-medium text-foreground">{t(`skeleton_bone-${row().bone === "TORSO" ? "torso_group" : row().bone}`)}</Text>
                        <Text class="font-semibold tabular-nums text-foreground">{comparison(row())}</Text>
                      </View>
                      <If when={row().left != null || row().right != null}>
                        <Text class="tabular-nums text-foreground">{sides(row())}</Text>
                      </If>
                      <View class="flex-row flex-wrap gap-2">
                        <Text class="text-(length:--type-sm) text-foreground">{t(`body-check-${row().confidence}`)}</Text>
                        <Text class="text-(length:--type-sm) tabular-nums text-muted-foreground">
                          {t("body-check-stats", { count: String(row().count), spread: cm(row().spread) })}
                        </Text>
                      </View>
                    </View>
                  )}
                </Each>
                <If when={hasChange()}>
                  <Checkbox testID="body-check-confirm" label={t("body-check-confirm")} class="self-stretch"
                    checked={confirmed() != null && confirmed() === snapshot().sample}
                    onChange={({ checked }) => confirmed.set(checked ? snapshot().sample ?? null : null)} />
                </If>
                <View class="flex-row flex-wrap gap-2">
                  <If when={hasChange()}>
                    <Button testID="body-check-apply" label={t("body-check-apply")} variant="primary"
                      disabled={state() === "busy" || confirmed() == null || confirmed() !== snapshot().sample}
                      onPress={() => send("apply")} />
                  </If>
                  <Button testID="body-check-reset" label={t("body-check-reset")} variant="secondary" onPress={() => send("reset")} />
                </View>
              </If>
            </If>
            <Text class="font-medium text-foreground">{t("body-check-tip")}</Text>
            <View class="flex-row flex-wrap gap-2">
              <Each of={["X", "Y", "Z"]} key={(axis) => axis}>
                {(axis, index) => (
                  <View class="min-w-40 flex-1 flex-row items-center gap-2">
                    <Text class="text-foreground">{axis()}</Text>
                    <NumberInput testID={`body-check-tip-${axis()}`} class="min-w-0 flex-1" min={-20} max={20} step={0.5}
                      accessibilityLabel={`${t("body-check-tip")} ${axis()}`} placeholder="0" defaultValue={selection().tipCm[index()]}
                      onChange={({ value }) => setTip(index(), value)} />
                  </View>
                )}
              </Each>
            </View>
            <Text class="text-(length:--type-sm) text-muted-foreground">{t("body-check-axes")}</Text>
          </If>
        </Scroll>
        <Button testID="body-check-stop" class="shrink-0 self-end" variant="secondary"
          label={t(state() === "unavailable" ? "step_mounting-close" : "body-check-stop")} onPress={stop} />
      </Dialog>
    </>
  );
}
