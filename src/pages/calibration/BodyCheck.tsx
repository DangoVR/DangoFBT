import { cleanup, computed, effect, Scroll, signal, Text, View } from "nsh";
import type { Bone, Translate } from "../../store";
import { Button, Dialog, NumberInput, Select } from "../../ui";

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
  t: Translate;
}) {
  const t = props.t;
  const selection = signal<Selection>({ bone: "LeftLowerLeg", mode: "joint", hand: "right", tipCm: [0, 0, 0] });
  const snapshot = signal<Snapshot>({ state: "off" });
  const state = computed(() => snapshot().state);
  const active = computed(() => state() !== "off" && state() !== "unavailable");
  const mode = computed(() => selection().mode);
  const targets = computed(() => (mode() === "joint" ? joints : mounts).map((bone) => ({
    value: bone, title: targetLabel(t, mode(), bone),
  })));
  const live = computed(() => values(t, snapshot()));
  const mark = computed(() => {
    const reading = snapshot().mark;
    return reading && values(t, reading);
  });

  function send(action: "start" | "select" | "read" | "save" | "clear") {
    try {
      snapshot.set(props.request(action, action === "start" || action === "select" ? selection() : {}) as Snapshot);
    } catch {
      snapshot.set({ state: "error" });
    }
  }

  function release() {
    if (active()) props.request("stop", {});
  }
  cleanup(release);

  function stop() {
    release();
    snapshot.set({ state: "off" });
  }

  effect(() => {
    if (!active()) return;
    const timer = setInterval(() => send("read"), 200);
    return () => clearInterval(timer);
  });

  function select(change: Partial<Selection>) {
    const next = { ...selection(), ...change };
    if (next.mode === "joint" && !joints.includes(next.bone)) next.bone = "LeftLowerLeg";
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
              <Text class="text-(length:--type-sm) text-muted-foreground">{t("body-check-mark")}</Text>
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
            <Text class="text-(length:--type-sm) text-muted-foreground">{t("body-check-colors")}</Text>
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
