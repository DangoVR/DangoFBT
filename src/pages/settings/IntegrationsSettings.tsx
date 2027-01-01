import { computed, Scroll, signal, Text, View } from "nsh";
import { DOCS_LINKS } from "../../brand";
import { MocapSettings } from "./MocapSettings";
import { formatAvatarDisplay, MAX_GAME_AVATAR_NAME_CHARS } from "../../lib/avatarDisplay";
import { getPlatformCapabilities, supportsSteamVrOutputs } from "../../lib/platformCapabilities";
import type { AppRouter, Bone, Translate } from "../../store";
import { Badge, Button, Card, Checkbox, Dialog, Icon, IconButton, Input, RichLocalizedText, Select, Switch, Tooltip, type IconName } from "../../ui";
import {
  createAction,
  createSettingsForm,
  SettingAddress,
  SettingNumber,
  SettingResetButton,
  SettingSwitch,
  SettingsAdvancedBox,
  SettingsError,
  SettingsField,
  SettingsGroup,
  SettingsStatusPill,
  type SettingsForm,
  type SettingsFormProps,
  type StatusPillTone,
} from "./SettingsControls";
import type {
  DriverFallbackHandStatus,
  DriverFallbackPatch,
  DriverFallbackStatus,
  RoutingCell,
  RoutingMatrix,
  RoutingOutput,
  VmcStatus,
  VrcOscStatus,
  VrcWarning,
} from "./settingsBackend";

type IntegrationProps = SettingsFormProps & { router: AppRouter };
type BoneRow = { id: string; labelKey: string; bones: readonly Bone[] };
const sides = ["Left", "Right"] as const;
const fingerNames = ["Index", "Middle", "Ring", "Little"] as const;
const fingerJoints = ["Proximal", "Intermediate", "Distal"] as const;
const toeNames = ["Big", ...fingerNames] as const;
const boneLabelKey = (bone: Bone) => `body_part-${bone.replace(/([a-z])([A-Z])/g, "$1_$2").toUpperCase()}`;
const boneRow = (bone: Bone): BoneRow => ({ id: bone, labelKey: boneLabelKey(bone), bones: [bone] });

const BONE_GROUPS: readonly { id: string; icon: IconName; rows: readonly BoneRow[] }[] = [
  { id: "spine", icon: "bone", rows: (["Head", "Neck", "UpperChest", "LowerChest", "UpperWaist", "LowerWaist", "Hip"] as const).map(boneRow) },
  { id: "legs", icon: "footprints", rows: sides.flatMap((side) => (["UpperLeg", "LowerLeg", "Foot"] as const).map((part) => boneRow(`${side}${part}`))) },
  { id: "arms", icon: "hand", rows: sides.flatMap((side) => (["Shoulder", "UpperArm", "LowerArm", "Hand"] as const).map((part) => boneRow(`${side}${part}`))) },
  {
    id: "fingers",
    icon: "sliders",
    rows: sides.map((side) => ({
      id: `${side}Fingers`,
      labelKey: `settings-routing-row-${side.toLowerCase()}_fingers`,
      bones: [
        `${side}ThumbMetacarpal`, `${side}ThumbProximal`, `${side}ThumbDistal`,
        ...fingerNames.flatMap((finger) => fingerJoints.map((joint) => `${side}${finger}${joint}` as const)),
      ],
    })),
  },
  {
    id: "toes",
    icon: "footprints",
    rows: sides.map((side) => ({
      id: `${side}Toes`,
      labelKey: `settings-routing-row-${side.toLowerCase()}_toes`,
      bones: toeNames.map((toe) => `${side}${toe}Toe` as const),
    })),
  },
];

const ALL_ROUTING_BONES: readonly Bone[] = BONE_GROUPS.flatMap((g) => g.rows.flatMap((r) => r.bones));

const ROUTING_OUTPUTS = [
  { id: "driver", labelKey: "settings-routing-output-driver" },
  { id: "vrchat", labelKey: "settings-routing-output-vrc_osc" },
  { id: "vmc", labelKey: "settings-routing-output-vmc" },
] as const satisfies readonly { id: RoutingOutput; labelKey: string }[];

function isDriverHandOverridable(row: BoneRow, output: RoutingOutput): boolean {
  return output === "driver" && row.bones.every((b) => b === "LeftHand" || b === "RightHand");
}

function RoutingLegend(props: { automatic: boolean; t: Translate }) {
  return (
    <View class="flex-row flex-wrap items-center gap-x-5 gap-y-1.5 pt-1">
      <If when={props.automatic}>
        <View class="flex-row items-center gap-1.5">
          <View class="size-5 items-center justify-center">
            <Icon name="check" size={13} tone="ring" />
          </View>
          <Text class="text-(length:--type-xs) text-muted-foreground">{props.t("settings-routing-legend-sent")}</Text>
        </View>
        <View class="flex-row items-center gap-1.5">
          <View class="size-5 items-center justify-center">
            <View class="size-1.5 rounded-full bg-muted-foreground/60" />
          </View>
          <Text class="text-(length:--type-xs) text-muted-foreground">{props.t("settings-routing-legend-not_sent")}</Text>
        </View>
      </If>
      <View class="flex-row items-center gap-1.5">
        <View class="size-5 items-center justify-center">
          <View class="h-0.5 w-2.5 rounded bg-muted-foreground/60" />
        </View>
        <Text class="text-(length:--type-xs) text-muted-foreground">{props.t("settings-routing-legend-unsupported")}</Text>
      </View>
      <View class="flex-row items-center gap-1.5">
        <View class="size-5 items-center justify-center">
          <View class="size-3.5 rounded-sm border border-input bg-muted" />
        </View>
        <Text class="text-(length:--type-xs) text-muted-foreground">{props.t("settings-routing-legend-editable")}</Text>
      </View>
    </View>
  );
}

type OutputSummary = "sending" | "idle" | "empty" | "stopped" | "off" | "unavailable";
const OUTPUT_TONES: Record<OutputSummary, StatusPillTone> = {
  sending: "success",
  idle: "special",
  empty: "warning",
  stopped: "neutral",
  off: "neutral",
  unavailable: "neutral",
};

function resolveOutputSummary(
  output: RoutingOutput,
  form: SettingsForm,
  settings: SettingsFormProps["settings"],
  routed: number,
  accepts: number,
): OutputSummary {
  if (accepts === 0 && !settings?.routing?.()) return "unavailable";
  if (output === "driver") {
    const enabled = form.value("driverEnabled") !== false && form.value("driverTrackerOutput") !== false;
    if (!enabled) return "off";
    const binding = settings?.driverBindings?.() ?? "waiting";
    if (binding === "unavailable") return "unavailable";
    if (binding === "disabled") return "off";
    if (binding === "waiting") return "stopped";
    return routed === 0 ? "empty" : "sending";
  }
  if (output === "vrchat") {
    const enabled = form.value("vrcEnabled") === true;
    if (!enabled) return "off";
    const status = settings?.vrcOscStatus?.();
    if (status && status.outputState !== "ready") return "idle";
    return routed === 0 ? "empty" : "sending";
  }
  const enabled = form.value("vmcEnabled") === true;
  if (!enabled) return "off";
  const vmc = settings?.vmcStatus?.();
  if (vmc && vmc.outputState !== "ready") return "idle";
  return routed === 0 ? "empty" : "sending";
}

type OutputSwitch = "driverEnabled" | "driverTrackerOutput" | "vrcEnabled";
interface OutputPrompt {
  epoch: number | null;
  automatic: boolean;
  apply: () => void;
}

function createOutputGuard(props: SettingsFormProps, form: SettingsForm) {
  const steamVr = supportsSteamVrOutputs();
  const pending = signal<OutputPrompt | null>(null);
  const automatic = () => form.value("automaticRouting") !== false;
  const driver = () => steamVr && form.value("driverEnabled") && form.value("driverTrackerOutput");
  const both = () => driver() && form.value("vrcEnabled");
  const overlap = () => props.settings?.manualTrackerOverlap?.() === true;

  function confirm(apply: () => void, auto = false) {
    pending.set({ epoch: props.store.profileEpoch(), automatic: auto, apply });
  }

  function toggle(key: OutputSwitch, next: boolean) {
    const secondOutput = key === "vrcEnabled"
      ? driver()
      : steamVr && form.value("vrcEnabled") && form.value(key === "driverEnabled" ? "driverTrackerOutput" : "driverEnabled");
    if (next && secondOutput && (automatic() || overlap())) {
      confirm(() => form.set(key, next), automatic());
    } else {
      form.set(key, next);
    }
  }

  function choose(output: "driver" | "vrchat") {
    const select = props.settings?.selectTrackerOutput;
    const epoch = props.store.profileEpoch();
    pending.set(null);
    if (select) void form.run(() => select(output, epoch));
  }

  const t = props.store.t;
  const request = computed(() => pending()?.epoch === props.store.profileEpoch() ? pending() : null);
  const dismiss = () => pending.set(null);

  function Destinations() {
    const disabled = () => !props.settings?.selectTrackerOutput || form.pending();
    return (
      <View class="flex-row flex-wrap gap-2">
        <Button size="sm" label={t("settings-routing-only-driver")} disabled={disabled()} onPress={() => choose("driver")} />
        <Button size="sm" label={t("settings-routing-only-osc")} disabled={disabled()} onPress={() => choose("vrchat")} />
      </View>
    );
  }

  function Notice(props: { shortcuts?: boolean }) {
    if (!steamVr) return null;
    return (
      <>
        <If when={both() && (automatic() || overlap())}>
          <View testID="dual-output-notice" class="gap-2 border-t border-border/60 px-4 py-3">
            <Text class={`text-(length:--type-xs) leading-relaxed ${automatic() ? "text-muted-foreground" : "text-warning-text"}`}>
              {t(automatic() ? "settings-routing-dual-auto" : "settings-routing-dual-overlap")}
            </Text>
            <Destinations />
          </View>
        </If>
        <If when={props.shortcuts && form.value("driverEnabled") && Boolean(driver()) !== Boolean(form.value("vrcEnabled"))}>
          <View class="items-start px-4 pb-3">
            <Button
              size="sm"
              label={t(driver() ? "settings-routing-only-osc" : "settings-routing-only-driver")}
              disabled={form.pending()}
              onPress={() => choose(driver() ? "vrchat" : "driver")}
            />
          </View>
        </If>
        <Dialog
          open={request() !== null}
          onOpenChange={({ open }) => { if (!open) dismiss(); }}
          accessibilityLabel={t("settings-routing-dual-title")}
          class="max-w-md"
        >
          <Text role="header" testID="dual-output-title" class="text-(length:--type-base) font-semibold text-foreground">{t("settings-routing-dual-title")}</Text>
          <Text class="text-(length:--type-sm) leading-relaxed text-foreground">
            {t(request()?.automatic ? "settings-routing-dual-auto" : "settings-routing-dual-overlap")}
          </Text>
          <Destinations />
          <View class="flex-row flex-wrap justify-end gap-2 pt-2">
            <Button size="sm" variant="ghost" label={t("settings-routing-hands-warning-cancel")} onPress={dismiss} />
            <Button
              size="sm"
              variant="ghost"
              label={t("settings-routing-keep-both")}
              onPress={() => {
                const change = request();
                dismiss();
                change?.apply();
              }}
            />
          </View>
        </Dialog>
      </>
    );
  }

  return { both, overlap, toggle, confirm, Notice };
}

function MatrixCell(props: {
  row: BoneRow;
  output: (typeof ROUTING_OUTPUTS)[number];
  matrix: RoutingMatrix;
  automatic: boolean;
  disabled: boolean;
  t: Translate;
  onChange: (bones: readonly Bone[], output: RoutingOutput, checked: boolean) => void;
}) {
  const cells = computed(() => props.row.bones.map((bone) => ({ bone, state: props.matrix[bone]?.[props.output.id] })));
  const accepted = computed(() => cells().filter((c) => c.state !== undefined && c.state !== "unsupported"));
  const writable = computed(() => cells().filter((cell) => cell.state === "on" || cell.state === "off").map((cell) => cell.bone));
  const count = (cell: RoutingCell) => cells().filter((entry) => entry.state === cell).length;
  const required = computed(() => count("required"));
  const off = computed(() => count("off"));
  const on = computed(() => count("on"));
  const routed = () => on() + required() > 0;
  const overridable = () => isDriverHandOverridable(props.row, props.output.id);
  const label = () => `${props.t(props.row.labelKey)}, ${props.t(props.output.labelKey)}`;

  return (
    <View class="w-32 shrink-0 items-center justify-center">
      <If when={accepted().length > 0} else={(
        <View
          class="h-6 items-center justify-center"
          accessibilityLabel={`${label()}: ${props.t("settings-routing-legend-unsupported")}`}
        >
          <View class="h-0.5 w-2.5 rounded bg-muted-foreground/60" />
        </View>
      )}>
        <If when={props.automatic && !overridable()} else={(
          <If when={writable().length > 0} else={(
            <Tooltip label={props.t("settings-routing-cell-required")}>
              <Checkbox size="sm" checked indeterminate={false} accessibilityLabel={label()} disabled />
            </Tooltip>
          )}>
            <Checkbox
              size="sm"
              checked={off() === 0 && routed()}
              indeterminate={off() > 0 && on() + required() > 0}
              accessibilityLabel={label()}
              disabled={props.disabled}
              onChange={({ checked }) => props.onChange(writable(), props.output.id, checked)}
            />
          </If>
        )}>
          <View
            class="h-6 items-center justify-center"
            accessibilityLabel={`${label()}: ${props.t(routed() ? "settings-routing-legend-sent" : "settings-routing-legend-not_sent")}`}
          >
            <If when={routed()} else={<View class="size-1.5 rounded-full bg-muted-foreground/60" />}>
              <Icon name="check" size={14} tone="ring" />
            </If>
          </View>
        </If>
      </If>
    </View>
  );
}

export function RoutingSettings(props: IntegrationProps) {
  const form = createSettingsForm(props);
  const outputs = createOutputGuard(props, form);
  const t = props.store.t;
  const capabilities = getPlatformCapabilities();
  const visibleOutputs = capabilities.steamvr
    ? ROUTING_OUTPUTS
    : ROUTING_OUTPUTS.filter((output) => output.id !== "driver");
  const openGroups = signal<ReadonlySet<string>>(new Set(["spine", "legs", "arms"]));
  const pendingHands = signal<{ bones: readonly Bone[]; output: RoutingOutput } | null>(null);
  const automatic = () => form.value("automaticRouting") !== false;
  const fallbackActive = () => form.value("driverControllerTrackingFallback") === true;

  function toggleGroup(id: string) {
    openGroups.update((prev) => {
      const next = new Set(prev);
      if (!next.delete(id)) next.add(id);
      return next;
    });
  }

  function commitRouting(bones: readonly Bone[], output: RoutingOutput, enabled: boolean) {
    const set = props.settings?.setRouting;
    if (!set || bones.length === 0) return;
    const epoch = props.store.profileEpoch();
    void form.run(() => set(bones, output, enabled, epoch));
  }

  function change(bones: readonly Bone[], output: RoutingOutput, enabled: boolean) {
    if (!props.settings?.setRouting || bones.length === 0) return;
    const isHands = output === "driver" && bones.every((b) => b === "LeftHand" || b === "RightHand");
    if (automatic() && !isHands) return;
    if (enabled && isHands) {
      pendingHands.set({ bones, output });
      return;
    }
    if (enabled && output !== "vmc" && outputs.both()) {
      const matrix = props.settings.routing?.();
      const other = output === "driver" ? "vrchat" : "driver";
      if (bones.some((bone) => matrix?.[bone]?.[other] === "on")) {
        outputs.confirm(() => commitRouting(bones, output, true));
        return;
      }
    }
    commitRouting(bones, output, enabled);
  }

  const outputCounts = computed(() => {
    const matrix = props.settings?.routing?.();
    const map: Record<RoutingOutput, { routed: number; accepts: number }> = {
      driver: { routed: 0, accepts: 0 },
      vrchat: { routed: 0, accepts: 0 },
      vmc: { routed: 0, accepts: 0 },
    };
    if (!matrix) return map;
    for (const bone of ALL_ROUTING_BONES) {
      const entry = matrix[bone];
      if (!entry) continue;
      for (const out of ROUTING_OUTPUTS) {
        const cell = entry[out.id];
        if (cell && cell !== "unsupported") {
          map[out.id].accepts += 1;
          if (cell === "on" || cell === "required") map[out.id].routed += 1;
        }
      }
    }
    return map;
  });

  return (
    <View class="gap-5 pb-6">
      <View class="flex-row flex-wrap items-center gap-3">
        <Text class="min-w-44 max-w-3xl flex-1 text-(length:--type-sm) leading-relaxed text-muted-foreground">{t("settings-routing-description")}</Text>
        <Button
          testID="routing-game-offsets"
          icon="bone"
          label={t("game-offsets-edit")}
          onPress={() => props.router.navigate("/onboarding/body-proportions/game-offsets", { alonePage: true })}
        />
      </View>

      <SettingsGroup title={t("settings-routing-mode")}>
        <SettingSwitch
          form={form}
          name="automaticRouting"
          defaultValue={true}
          onChange={(next) => {
            if (!next && outputs.both() && outputs.overlap()) {
              outputs.confirm(() => form.set("automaticRouting", false));
            } else {
              form.set("automaticRouting", next);
            }
          }}
          label={t("settings-routing-automatic-label")}
          description={t("settings-routing-automatic-description")}
        />
        <SettingSwitch
          form={form}
          name="fallbackTracking"
          defaultValue={true}
          label={t("settings-routing-fallback-label")}
          description={t("settings-routing-fallback-description")}
          disabled={!automatic()}
        />
      </SettingsGroup>

      <SettingsGroup title={t("settings-routing-outputs")}>
        <outputs.Notice />
        <Each of={visibleOutputs} key={(output) => output.id}>
          {(output, idx) => {
            const counts = () => outputCounts()[output().id];
            const summary = () => resolveOutputSummary(output().id, form, props.settings, counts().routed, counts().accepts);
            const showCount = () => {
              const s = summary();
              return (s === "sending" || s === "idle" || s === "empty") && counts().accepts > 0;
            };
            return (
              <View class={`flex-row flex-wrap items-center justify-between gap-3 px-4 py-3 ${idx() > 0 ? "border-t border-border/60" : ""}`}>
                <View class="min-w-44 flex-1 gap-0.5">
                  <Text class="text-(length:--type-sm) font-semibold text-foreground">{t(output().labelKey)}</Text>
                  <Text class="text-(length:--type-xs) text-muted-foreground">{t(`settings-routing-output-${summary()}-description`)}</Text>
                </View>
                <View class="shrink-0 items-end gap-1">
                  <SettingsStatusPill
                    label={t(`settings-routing-output-badge-${summary()}`)}
                    tone={OUTPUT_TONES[summary()]}
                  />
                  <If when={showCount()}>
                    <Text style={{ numberOfLines: 1 }} class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                      {t("settings-routing-output-bone-count", { routed: counts().routed, accepts: counts().accepts })}
                    </Text>
                  </If>
                </View>
              </View>
            );
          }}
        </Each>
      </SettingsGroup>

      <SettingsGroup
        title={t("settings-routing-bones")}
        description={t("settings-routing-bones-description")}
        details={(
          <View class="gap-1.5">
            <RoutingLegend automatic={automatic()} t={t} />
            <If when={capabilities.steamvr && fallbackActive()}>
              <Text class="text-(length:--type-xs) text-muted-foreground">
                {t("settings-routing-virtual_hand_suppressed-note")}
              </Text>
            </If>
          </View>
        )}
      >
        <If when={props.settings?.routing?.()} else={(
          <Text class="px-4 py-3 text-(length:--type-sm) text-muted-foreground">
            {t("settings-host-feature_unavailable", { feature: t("settings-routing") })}
          </Text>
        )}>
          {(matrix) => (
            <Scroll horizontal class="min-w-0" contentClass="min-w-full">
              <View class={visibleOutputs.length < 3 ? "min-w-[400px] flex-1" : "min-w-[560px] flex-1"}>
                <View class="flex-row items-center border-b border-border px-4 py-3">
                  <Text class="min-w-44 flex-1 text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">
                    {t("settings-routing-bone")}
                  </Text>
                  <Each of={visibleOutputs} key={(output) => output.id}>
                    {(output) => (
                      <Text style={{ numberOfLines: 1 }} class="w-32 shrink-0 text-center text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">
                        {t(output().labelKey)}
                      </Text>
                    )}
                  </Each>
                </View>

                <Each of={BONE_GROUPS} key={(group) => group.id}>
                  {(group, gIdx) => {
                    const isOpen = () => openGroups().has(group().id);
                    return (
                      <View class={gIdx() > 0 ? "border-t border-border" : ""}>
                        <Button
                          testID={`routing-group-${group().id}`}
                          variant="ghost"
                          size="sm"
                          accessibilityLabel={t(`settings-routing-group-${group().id}`)}
                          class={`min-h-11 w-full justify-between rounded-none bg-secondary/45 px-4 py-2 hover:bg-secondary/75 ${isOpen() ? "border-b border-border/60" : ""}`}
                          onPress={() => toggleGroup(group().id)}
                        >
                          <View class="flex-row items-center gap-3">
                            <Icon name={group().icon} size={16} tone="foreground" />
                            <Text class="text-(length:--type-sm) font-semibold text-foreground">{t(`settings-routing-group-${group().id}`)}</Text>
                          </View>
                          <Icon name={isOpen() ? "chevron-up" : "chevron-down"} size={16} tone="muted-foreground" />
                        </Button>
                        <If when={isOpen()}>
                          <If when={group().id === "legs"}>
                            <Text testID="routing-legs-foot-merge-note" class="px-4 py-2 text-(length:--type-xs) leading-relaxed text-muted-foreground">
                              {t("settings-routing-legs-foot_merge_note")}
                            </Text>
                          </If>
                          <If when={capabilities.steamvr && group().id === "fingers"}>
                            <Text class="px-4 py-2 text-(length:--type-sm) text-muted-foreground">
                              {t("settings-routing-skeletal_hands")}
                            </Text>
                          </If>
                          <Each of={group().rows} key={(row) => row.id}>
                            {(row, rIdx) => (
                              <View class={`flex-row items-center px-4 py-1.5 ${rIdx() > 0 ? "border-t border-border/40" : ""}`}>
                                <Text style={{ numberOfLines: 1 }} class="min-w-44 flex-1 truncate text-(length:--type-sm) text-foreground">
                                  {t(row().labelKey)}
                                </Text>
                                <Each of={visibleOutputs} key={(output) => output.id}>
                                  {(output) => (
                                    <MatrixCell
                                      row={row()}
                                      output={output()}
                                      matrix={matrix()}
                                      automatic={automatic()}
                                      onChange={change}
                                      t={t}
                                      disabled={!props.settings?.setRouting || form.pending()}
                                    />
                                  )}
                                </Each>
                              </View>
                            )}
                          </Each>
                        </If>
                      </View>
                    );
                  }}
                </Each>
              </View>
            </Scroll>
          )}
        </If>
      </SettingsGroup>
      <SettingsError message={form.error()} />
      <Dialog
        open={pendingHands() !== null}
        onOpenChange={({ open }) => {
          if (!open) pendingHands.set(null);
        }}
        accessibilityLabel={t("settings-routing-hands-warning-done")}
        class="max-w-md"
      >
        <Text class="text-(length:--type-sm) leading-relaxed text-foreground">
          {fallbackActive() ? t("settings-routing-virtual_hand_suppressed-note") : t("settings-routing-hands-warning")}
        </Text>
        <Text class="text-(length:--type-sm) font-semibold text-foreground">
          {t("settings-routing-hands-question")}
        </Text>
        <View class="flex-row flex-wrap justify-end gap-2 pt-2">
          <Button
            variant="ghost"
            size="sm"
            label={t("settings-routing-hands-warning-cancel")}
            onPress={() => pendingHands.set(null)}
          />
          <Button
            variant="destructive"
            size="sm"
            label={t("settings-routing-hands-warning-done")}
            onPress={() => {
              const target = pendingHands();
              pendingHands.set(null);
              if (target) commitRouting(target.bones, target.output, true);
            }}
          />
        </View>
      </Dialog>
    </View>
  );
}

const DRIVER_PILL_TONES: Record<string, StatusPillTone> = {
  connected: "success",
  waiting: "special",
  disabled: "neutral",
  unavailable: "neutral",
};

const FALLBACK_STATE_TONES: Record<string, StatusPillTone> = {
  armed: "success",
  overriding: "special",
  recovering: "special",
  checking: "warning",
  pairing: "warning",
  needs_full_reset: "warning",
  suspended: "warning",
  unavailable: "neutral",
};

const FALLBACK_DEADZONE_MIN = 0.05;
const FALLBACK_DEADZONE_MAX = 2.0;
const FALLBACK_DEADZONE_DEFAULT = 0.2;
const FALLBACK_RANGE_MIN = 0.1;
const FALLBACK_RANGE_MAX = 4.0;
const FALLBACK_RANGE_DEFAULT = 0.5;
const FALLBACK_STEP_M = 0.05;

function roundMeters(value: number): number {
  return Math.round(value * 100) / 100;
}

function formatMeters(value: number | undefined): string {
  if (value === undefined || !Number.isFinite(value)) return "—";
  return `${value.toFixed(2)} m`;
}

function resolveFallbackHandDetail(hand: DriverFallbackHandStatus, t: Translate): string {
  if (
    hand.reason === "budget_exhausted" ||
    hand.reason === "transform_mismatch" ||
    hand.reason === "space_unknown" ||
    hand.reason === "source_stale" ||
    hand.reason === "awaiting_native_motion" ||
    hand.reason === "native_model_disagreement" ||
    hand.reason === "no_controller" ||
    (hand.state === "overriding" && hand.reason !== "none")
  ) {
    return t(`settings-driver-controller_fallback-reason-${hand.reason}`);
  }
  if (
    hand.activeMode === "two_imu_anchored" ||
    (hand.reducedChainTier === "two_imu_arm" && hand.reducedAvailability === "ready" && hand.state !== "unavailable")
  ) {
    if (hand.state === "armed") return t("settings-driver-controller_fallback-mode-two_imu_armed");
    if (hand.state === "overriding") return t("settings-driver-controller_fallback-mode-two_imu_overriding");
    return t(`settings-driver-controller_fallback-state_desc-${hand.state}`);
  }
  if (hand.availability !== "ready" && hand.availability !== "unknown") {
    return t(`settings-driver-controller_fallback-availability-${hand.availability}`);
  }
  if (hand.virtualHandSuppressed) {
    return t("settings-driver-controller_fallback-virtual_hand_suppressed");
  }
  return t(`settings-driver-controller_fallback-state_desc-${hand.state}`);
}

function FallbackStepperField(props: {
  label: string;
  description: string;
  value: number | undefined;
  defaultValue: number;
  min: number;
  max: number;
  step: number;
  disabled: boolean;
  resetLabel: string;
  onChange: (next: number) => void;
  onReset: () => void;
}) {
  const modified = () => props.value !== undefined && Math.abs(props.value - props.defaultValue) > 1e-4;
  const nudge = (delta: number) => {
    if (props.disabled || props.value === undefined) return;
    const next = Math.min(props.max, Math.max(props.min, roundMeters(props.value + delta)));
    if (Math.abs(next - props.value) > 1e-6) props.onChange(next);
  };
  return (
    <SettingsField
      label={props.label}
      description={props.description}
      disabled={props.disabled}
      resetControl={(
        <SettingResetButton
          modified={modified()}
          disabled={props.disabled}
          label={props.resetLabel}
          onReset={props.onReset}
        />
      )}
    >
      <View class="w-full sm:w-44 flex-row items-center justify-between rounded-lg bg-secondary/80 px-1.5 py-1 sm:px-1 sm:py-0.5">
        <Button
          size="sm"
          variant="ghost"
          icon="minus"
          hitSlop={4}
          class="size-8 min-h-0 min-w-0 p-0 sm:size-7"
          accessibilityLabel={`${props.label} -`}
          disabled={props.disabled || (props.value ?? props.min) <= props.min + 1e-6}
          onPress={() => nudge(-props.step)}
        />
        <Text class="flex-1 text-center text-(length:--type-sm) font-medium tabular-nums text-foreground">
          {formatMeters(props.value)}
        </Text>
        <Button
          size="sm"
          variant="ghost"
          icon="plus"
          hitSlop={4}
          class="size-8 min-h-0 min-w-0 p-0 sm:size-7"
          accessibilityLabel={`${props.label} +`}
          disabled={props.disabled || (props.value ?? props.max) >= props.max - 1e-6}
          onPress={() => nudge(props.step)}
        />
      </View>
    </SettingsField>
  );
}

function ControllerFallbackStatusRows(props: {
  status: DriverFallbackStatus;
  driverConnected: boolean;
  t: Translate;
}) {
  const hands = computed(() => [
    { id: "left", labelKey: "settings-driver-controller_fallback-left_hand", data: props.status.left },
    { id: "right", labelKey: "settings-driver-controller_fallback-right_hand", data: props.status.right },
  ] as const);

  const hookWarningKey = () => {
    if (props.driverConnected && !props.status.negotiated) {
      return "settings-driver-controller_fallback-hook-peer_unsupported";
    }
    switch (props.status.hookStatus) {
      case "peer_unsupported":
        return "settings-driver-controller_fallback-hook-peer_unsupported";
      case "runtime_unsupported":
        return "settings-driver-controller_fallback-hook-runtime_unsupported";
      case "install_failed":
        return "settings-driver-controller_fallback-hook-install_failed";
      default:
        return null;
    }
  };

  return (
    <View testID="driver-fallback-status" class="border-t border-border/60">
      <If when={hookWarningKey()}>
        {(key) => (
          <View class="border-b border-border/60 px-4 py-2.5">
            <Text class="text-(length:--type-xs) text-destructive">{props.t(key())}</Text>
          </View>
        )}
      </If>
      <Each of={hands()} key={(item) => item.id}>
        {(item, idx) => {
          const hand = () => item().data;
          const tone = (): StatusPillTone => {
            if (hand().reason === "transform_mismatch") return "destructive";
            return FALLBACK_STATE_TONES[hand().state] ?? "neutral";
          };
          return (
            <View class={`flex-row flex-wrap items-center justify-between gap-3 px-4 py-2.5 ${idx() > 0 ? "border-t border-border/40" : ""}`}>
              <View class="min-w-44 flex-1 gap-0.5">
                <View class="flex-row flex-wrap items-center gap-2">
                  <Text class="text-(length:--type-sm) font-medium text-foreground">{props.t(item().labelKey)}</Text>
                  <If when={hand().controllerHardwareId}>
                    {(serial) => (
                      <Text style={{ numberOfLines: 1 }} class="truncate text-(length:--type-xs) tabular-nums text-muted-foreground">
                        {serial()}
                      </Text>
                    )}
                  </If>
                </View>
                <Text class="text-(length:--type-xs) text-muted-foreground">
                  {resolveFallbackHandDetail(hand(), props.t)}
                </Text>
              </View>
              <SettingsStatusPill
                label={props.t(`settings-driver-controller_fallback-state-${hand().state}`)}
                tone={tone()}
              />
            </View>
          );
        }}
      </Each>
    </View>
  );
}

export function DriverSettings(props: IntegrationProps) {
  const form = createSettingsForm(props);
  const outputs = createOutputGuard(props, form);
  const binding = () => props.settings?.driverBindings?.() ?? "unavailable";
  const fallbackStatus = () => props.settings?.driverFallbackStatus?.() ?? null;
  const driverEnabled = () => form.value("driverEnabled") !== false;
  const trackerOutput = () => form.value("driverTrackerOutput") !== false;
  const automaticRouting = () => form.value("automaticRouting") !== false;
  const fallbackEnabled = () => form.value("driverControllerTrackingFallback") === true;
  const fallbackInterpolation = () => form.value("driverControllerTrackingFallbackInterpolation") !== false;
  const deadzone = () => form.value("driverControllerTrackingFallbackPoseDeadzone") ?? FALLBACK_DEADZONE_DEFAULT;
  const range = () => form.value("driverControllerTrackingFallbackInterpolationRange") ?? FALLBACK_RANGE_DEFAULT;
  const t = props.store.t;
  const outputBones = computed(() => {
    const matrix = props.settings?.routing?.();
    if (!matrix) return null;
    const fallback = fallbackStatus();
    const negotiatedFallback = fallback?.negotiated === true;
    const leftHandSuppressed =
      (negotiatedFallback && (fallbackEnabled() || fallback.left.virtualHandSuppressed))
      || fallback?.left.skeletalHandActive === true;
    const rightHandSuppressed =
      (negotiatedFallback && (fallbackEnabled() || fallback.right.virtualHandSuppressed))
      || fallback?.right.skeletalHandActive === true;
    const active: Bone[] = [];
    for (const bone of ALL_ROUTING_BONES) {
      const cell = matrix[bone]?.driver;
      if (cell !== "on" && cell !== "required") continue;
      if (bone === "LeftHand" && leftHandSuppressed) continue;
      if (bone === "RightHand" && rightHandSuppressed) continue;
      active.push(bone);
    }
    return active;
  });
  const hasFootOutput = computed(() =>
    outputBones()?.some((bone) => bone === "LeftFoot" || bone === "RightFoot") ?? false,
  );
  const connectionDescriptionKey = () => {
    const state = binding();
    if (state !== "connected") return `settings-driver-status-connection-${state}`;
    if (!trackerOutput()) return "settings-driver-status-connection-input_only";
    const bones = outputBones();
    if (bones !== null && bones.length === 0) return "settings-driver-status-connection-no_trackers";
    return "settings-driver-status-connection-connected";
  };
  const outputSummary = (): "off" | "empty" | "sending" => {
    if (!trackerOutput()) return "off";
    return (outputBones()?.length ?? 0) === 0 ? "empty" : "sending";
  };
  const outputBoneNames = computed(() => {
    const bones = outputBones();
    if (!bones || bones.length === 0) return "";
    return bones.map((bone) => t(boneLabelKey(bone))).join(" · ");
  });

  function applyFallbackPatch(patch: DriverFallbackPatch) {
    const saveAtomic = props.settings?.setDriverFallbackSettings;
    if (saveAtomic) {
      const epoch = props.store.profileEpoch();
      void form.run(() => saveAtomic(patch, epoch));
      return;
    }
    if (patch.enabled !== undefined) form.set("driverControllerTrackingFallback", patch.enabled);
    if (patch.poseDeadzone !== undefined) form.set("driverControllerTrackingFallbackPoseDeadzone", patch.poseDeadzone);
    if (patch.interpolation !== undefined) form.set("driverControllerTrackingFallbackInterpolation", patch.interpolation);
    if (patch.interpolationRange !== undefined) form.set("driverControllerTrackingFallbackInterpolationRange", patch.interpolationRange);
  }

  function updateDeadzone(next: number) {
    const clamped = Math.min(FALLBACK_DEADZONE_MAX, Math.max(FALLBACK_DEADZONE_MIN, roundMeters(next)));
    const curRange = range();
    if (clamped + FALLBACK_STEP_M > curRange + 1e-6) {
      const nextRange = Math.min(FALLBACK_RANGE_MAX, roundMeters(clamped + FALLBACK_STEP_M));
      applyFallbackPatch({ poseDeadzone: clamped, interpolationRange: nextRange });
    } else {
      applyFallbackPatch({ poseDeadzone: clamped });
    }
  }

  function updateRange(next: number) {
    const clamped = Math.min(FALLBACK_RANGE_MAX, Math.max(FALLBACK_RANGE_MIN, roundMeters(next)));
    const curDeadzone = deadzone();
    if (clamped - FALLBACK_STEP_M < curDeadzone - 1e-6) {
      const nextDeadzone = Math.max(FALLBACK_DEADZONE_MIN, roundMeters(clamped - FALLBACK_STEP_M));
      applyFallbackPatch({ poseDeadzone: nextDeadzone, interpolationRange: clamped });
    } else {
      applyFallbackPatch({ interpolationRange: clamped });
    }
  }

  const fallbackEditable = () =>
    !form.pending()
    && (Boolean(props.settings?.setDriverFallbackSettings) || form.editable("driverControllerTrackingFallback"));

  return (
    <View class="gap-5 pb-6">
      <Text class="max-w-3xl text-(length:--type-sm) leading-relaxed text-muted-foreground">{t("settings-driver-description")}</Text>

      <SettingsGroup title={t("settings-driver-output_group")}>
        <SettingSwitch
          form={form}
          name="driverEnabled"
          defaultValue={true}
          onChange={(next) => outputs.toggle("driverEnabled", next)}
          label={t("settings-driver-enable")}
          description={t("settings-driver-enable-description")}
        />
        <SettingSwitch
          form={form}
          name="driverTrackerOutput"
          defaultValue={true}
          disabled={!driverEnabled()}
          label={t("settings-driver-tracker-output")}
          description={t("settings-driver-tracker-output-description")}
          onChange={(next) => outputs.toggle("driverTrackerOutput", next)}
        />
        <outputs.Notice shortcuts={Boolean(props.settings?.selectTrackerOutput)} />
        <SettingsField
          label={t("settings-driver-bones")}
          description={t("settings-driver-bones-description")}
        >
          <Button
            variant="secondary"
            size="sm"
            label={t("settings-driver-bones-link")}
            onPress={() => props.router.navigate("/settings/routing")}
          />
        </SettingsField>
      </SettingsGroup>

      <SettingsGroup title={t("settings-driver-status-title")}>
        <View testID="driver-status-card" class="gap-0">
          <View testID="driver-connection-status" class="flex-row flex-wrap items-center justify-between gap-3 px-4 py-3">
            <View class="min-w-44 flex-1 gap-0.5">
              <Text class="text-(length:--type-sm) font-semibold text-foreground">{t("settings-driver-status-connection")}</Text>
              <Text testID="driver-connection-description" class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
                {t(connectionDescriptionKey())}
              </Text>
            </View>
            <SettingsStatusPill
              label={t(`settings-driver-status-badge-${binding()}`)}
              tone={DRIVER_PILL_TONES[binding()] ?? "neutral"}
            />
          </View>

          <If when={binding() === "connected" && (!trackerOutput() || outputBones() !== null)}>
            <View testID="driver-output-status" class="gap-1.5 border-t border-border/60 px-4 py-3">
              <View class="flex-row flex-wrap items-center justify-between gap-3">
                <View class="min-w-44 flex-1 gap-0.5">
                  <Text class="text-(length:--type-sm) font-semibold text-foreground">{t("settings-driver-status-trackers")}</Text>
                  <Text testID="driver-output-description" class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
                    {!trackerOutput()
                      ? t("settings-driver-status-trackers-off")
                      : (outputBones()?.length ?? 0) === 0
                        ? t(automaticRouting() ? "settings-driver-status-trackers-empty-auto" : "settings-driver-status-trackers-empty-manual")
                        : outputBoneNames()}
                  </Text>
                </View>
                <View class="shrink-0 items-end gap-1">
                  <SettingsStatusPill
                    label={t(
                      outputSummary() === "off"
                        ? "settings-driver-status-badge-disabled"
                        : outputSummary() === "empty"
                          ? "settings-driver-status-badge-not_sending"
                          : "settings-routing-output-badge-sending",
                    )}
                    tone={OUTPUT_TONES[outputSummary()]}
                  />
                  <If when={trackerOutput()}>
                    <Text
                      testID="driver-output-tracker-count"
                      style={{ numberOfLines: 1 }}
                      class="text-(length:--type-xs) font-medium tabular-nums text-foreground"
                    >
                      {t("settings-driver-status-trackers-count", { count: outputBones()?.length ?? 0 })}
                    </Text>
                  </If>
                </View>
              </View>
              <If when={trackerOutput() && hasFootOutput()}>
                <Text testID="driver-foot-merge-note" class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
                  {t("settings-driver-foot_merge_note")}
                </Text>
              </If>
            </View>
          </If>
        </View>
      </SettingsGroup>

      <SettingsAdvancedBox title={t("settings-advanced_section")}>
        <SettingsGroup title={t("settings-driver-data_group")}>
          <SettingSwitch
            form={form}
            name="driverSendVelocity"
            defaultValue={false}
            label={t("settings-driver-velocity")}
            description={t("settings-driver-velocity-description")}
            disabled={!driverEnabled()}
          />
          <SettingSwitch
            form={form}
            name="driverKeepOutputOnExit"
            defaultValue={false}
            label={t("settings-driver-keep_output_on_exit")}
            description={t("settings-driver-keep_output_on_exit-description")}
            disabled={!driverEnabled()}
          />
        </SettingsGroup>

        <SettingsGroup
          title={t("settings-driver-controller_fallback-group")}
          badge={<Badge testID="controller-fallback-beta-badge" class="self-center" status="warning" label={t("settings-driver-controller_fallback-beta_badge")} />}
          description={t("settings-driver-controller_fallback-description")}
          details={(
            <View
              testID="controller-fallback-beta-notice"
              class="flex-row items-start gap-2 rounded-lg border border-warning/40 bg-warning/10 px-3 py-2"
            >
              <Icon name="alert-triangle" size={16} tone="warning-text" class="mt-0.5 shrink-0" />
              <Text class="min-w-0 flex-1 text-(length:--type-xs) leading-relaxed text-foreground">
                {t("settings-driver-controller_fallback-beta_notice")}
              </Text>
            </View>
          )}
        >
          <SettingsField
            inlineControl
            label={t("settings-driver-controller_fallback-enable")}
            description={t("settings-driver-controller_fallback-enable-description")}
            disabled={!driverEnabled() || !fallbackEditable()}
            resetControl={(
              <SettingResetButton
                modified={fallbackEnabled()}
                disabled={!driverEnabled() || !fallbackEditable()}
                label={form.resetLabel()}
                onReset={() => applyFallbackPatch({ enabled: false })}
              />
            )}
          >
            <Switch
              accessibilityLabel={t("settings-driver-controller_fallback-enable")}
              checked={fallbackEnabled()}
              disabled={!driverEnabled() || !fallbackEditable()}
              onChange={({ checked }) => applyFallbackPatch({ enabled: checked })}
            />
          </SettingsField>

          <If when={fallbackStatus() && (fallbackEnabled() || binding() === "connected")}>
            <ControllerFallbackStatusRows
              status={fallbackStatus()!}
              driverConnected={binding() === "connected"}
              t={t}
            />
          </If>

          <If when={fallbackEnabled()}>
            <FallbackStepperField
              label={t("settings-driver-controller_fallback-deadzone")}
              description={t("settings-driver-controller_fallback-deadzone-description")}
              value={deadzone()}
              defaultValue={FALLBACK_DEADZONE_DEFAULT}
              min={FALLBACK_DEADZONE_MIN}
              max={FALLBACK_DEADZONE_MAX}
              step={FALLBACK_STEP_M}
              disabled={!driverEnabled() || !fallbackEditable()}
              resetLabel={form.resetLabel()}
              onChange={updateDeadzone}
              onReset={() => updateDeadzone(FALLBACK_DEADZONE_DEFAULT)}
            />
            <SettingsField
              inlineControl
              label={t("settings-driver-controller_fallback-interpolation")}
              description={t("settings-driver-controller_fallback-interpolation-description")}
              disabled={!driverEnabled() || !fallbackEditable()}
              resetControl={(
                <SettingResetButton
                  modified={!fallbackInterpolation()}
                  disabled={!driverEnabled() || !fallbackEditable()}
                  label={form.resetLabel()}
                  onReset={() => applyFallbackPatch({ interpolation: true })}
                />
              )}
            >
              <Switch
                accessibilityLabel={t("settings-driver-controller_fallback-interpolation")}
                checked={fallbackInterpolation()}
                disabled={!driverEnabled() || !fallbackEditable()}
                onChange={({ checked }) => applyFallbackPatch({ interpolation: checked })}
              />
            </SettingsField>
            <FallbackStepperField
              label={t("settings-driver-controller_fallback-interpolation_range")}
              description={t("settings-driver-controller_fallback-interpolation_range-description")}
              value={range()}
              defaultValue={FALLBACK_RANGE_DEFAULT}
              min={FALLBACK_RANGE_MIN}
              max={FALLBACK_RANGE_MAX}
              step={FALLBACK_STEP_M}
              disabled={!driverEnabled() || !fallbackInterpolation() || !fallbackEditable()}
              resetLabel={form.resetLabel()}
              onChange={updateRange}
              onReset={() => updateRange(FALLBACK_RANGE_DEFAULT)}
            />
          </If>
        </SettingsGroup>
      </SettingsAdvancedBox>

      <SettingsError message={form.error()} />
    </View>
  );
}

const vrcOscLinks = {
  OscTrackingLink: DOCS_LINKS.oscTracking,
};

const VRC_PILL_TONES: Record<string, StatusPillTone> = {
  listening: "success",
  ready: "success",
  found: "success",
  received: "success",
  searching: "special",
  "not-sent": "warning",
  error: "destructive",
  idle: "neutral",
  disabled: "neutral",
  unknown: "neutral",
};

function formatElapsedMs(ms: number | null | undefined): string | null {
  if (ms == null || !Number.isFinite(ms)) return null;
  if (ms < 1_000) return "< 1s";
  const secs = Math.floor(ms / 1_000);
  if (secs < 60) return `${secs}s`;
  const mins = Math.floor(secs / 60);
  return `${mins}m ${secs % 60}s`;
}

function VrchatOscStatusSection(props: {
  status: VrcOscStatus;
  tracking: boolean;
  t: Translate;
  tRich: IntegrationProps["store"]["tRich"];
  selectingTarget?: boolean;
  onSelectTarget?: (targetId: string) => void;
}) {
  const t = props.t;
  const inputElapsed = () => formatElapsedMs(props.status.lastInputElapsedMs);
  const trackingElapsed = () => formatElapsedMs(props.status.lastTrackingElapsedMs);
  const frameElapsed = () => formatElapsedMs(props.status.lastFrameSentElapsedMs);
  const sourceLabel = () => props.status.targetSource === "auto"
    ? t("settings-osc-vrchat-status-source-auto")
    : props.status.targetSource === "manual"
      ? t("settings-osc-vrchat-status-source-manual")
      : "";

  return (
    <SettingsGroup title={t("settings-osc-vrchat-status-title")}>
      <View testID="vrc-osc-status-card" class="gap-0">
        <View class="gap-1 px-4 py-3">
          <View class="flex-row items-center justify-between gap-2">
            <Text class="text-(length:--type-sm) font-semibold text-foreground">{t("settings-osc-vrchat-status-input")}</Text>
            <SettingsStatusPill
              label={t(`settings-osc-vrchat-status-badge-${props.status.inputState}`)}
              tone={VRC_PILL_TONES[props.status.inputState] ?? "neutral"}
            />
          </View>
          <If when={props.status.inputState !== "idle"} else={(
            <Text class="text-(length:--type-xs) text-muted-foreground">{t("settings-osc-vrchat-status-input-idle")}</Text>
          )}>
            <If when={props.status.inputPort !== null}>
              <Text class="text-(length:--type-xs) text-muted-foreground">
                {t("settings-osc-vrchat-status-input-listening", { port: String(props.status.inputPort) })}
              </Text>
            </If>
            <If when={props.status.inputState === "error" && props.status.inputError} else={(
              <Text class="text-(length:--type-xs) text-muted-foreground">
                {inputElapsed()
                  ? t("settings-osc-vrchat-status-input-last-data", { elapsed: inputElapsed()! })
                  : t("settings-osc-vrchat-status-input-no-data")}
              </Text>
            )}>
              <Text class="text-(length:--type-xs) text-destructive">{props.status.inputError}</Text>
            </If>
          </If>
        </View>

        <If when={props.tracking}>
          <View class="gap-1 border-t border-border/60 px-4 py-3">
            <View class="flex-row items-center justify-between gap-2">
              <Text class="text-(length:--type-sm) font-semibold text-foreground">{t("settings-osc-vrchat-status-tracking")}</Text>
              <SettingsStatusPill
                label={t(`settings-osc-vrchat-status-badge-${props.status.trackingDataState}`)}
                tone={VRC_PILL_TONES[props.status.trackingDataState] ?? "neutral"}
              />
            </View>
            <If when={props.status.trackingDataState === "not-sent"} else={(
              <Text class="text-(length:--type-xs) text-muted-foreground">
                {props.status.trackingDataState === "received" && trackingElapsed()
                  ? t("settings-osc-vrchat-status-tracking-received", { elapsed: trackingElapsed()! })
                  : t("settings-osc-vrchat-status-tracking-unknown")}
              </Text>
            )}>
              <RichLocalizedText
                class="text-(length:--type-xs) text-muted-foreground"
                spans={props.tRich("settings-osc-vrchat-status-tracking-disabled")}
                externalLinks={vrcOscLinks}
              />
            </If>
          </View>

          <View class="gap-1 border-t border-border/60 px-4 py-3">
            <View class="flex-row items-center justify-between gap-2">
              <Text class="text-(length:--type-sm) font-semibold text-foreground">{t("settings-osc-vrchat-status-output")}</Text>
              <SettingsStatusPill
                label={t(`settings-osc-vrchat-status-badge-${props.status.outputState}`)}
                tone={VRC_PILL_TONES[props.status.outputState] ?? "neutral"}
              />
            </View>
            <If when={props.status.outputState !== "idle" && props.status.outputAddress && props.status.outputPort !== null} else={(
              <Text class="text-(length:--type-xs) text-muted-foreground">{t("settings-osc-vrchat-status-output-idle")}</Text>
            )}>
              <Text class="text-(length:--type-xs) text-muted-foreground">
                {t(props.status.outputState === "ready" ? "settings-osc-vrchat-status-output-sending" : "settings-osc-vrchat-status-output-target", {
                  address: props.status.outputAddress ?? "",
                  port: String(props.status.outputPort ?? ""),
                  source: sourceLabel(),
                })}
              </Text>
              <Text class="text-(length:--type-xs) text-muted-foreground">
                {frameElapsed()
                  ? t("settings-osc-vrchat-status-output-last-frame", { elapsed: frameElapsed()! })
                  : t("settings-osc-vrchat-status-output-no-frame")}
              </Text>
            </If>
          </View>
        </If>

        <View class="gap-1 border-t border-border/60 px-4 py-3">
          <View class="flex-row items-center justify-between gap-2">
            <Text class="text-(length:--type-sm) font-semibold text-foreground">{t("settings-osc-vrchat-status-oscquery")}</Text>
            <SettingsStatusPill
              label={t(`settings-osc-vrchat-status-badge-${props.status.oscqueryState}`)}
              tone={VRC_PILL_TONES[props.status.oscqueryState] ?? "neutral"}
            />
          </View>
          <Text class="text-(length:--type-xs) text-muted-foreground">
            {props.status.oscqueryState === "disabled"
              ? t(props.status.enabled ? "settings-osc-vrchat-status-oscquery-manual" : "settings-osc-vrchat-status-oscquery-disabled")
              : props.status.oscqueryPort !== null
                ? t("settings-osc-vrchat-status-oscquery-advertising", { port: String(props.status.oscqueryPort) })
                : t("settings-osc-vrchat-status-oscquery-searching")}
          </Text>
          <If when={(props.status.discoveredTargets?.length ?? 0) > 0}>
            <View class="gap-1.5 pt-1">
              <Text class="pt-1 text-(length:--type-xs) font-medium text-foreground">
                {t("settings-osc-vrchat-status-oscquery-discovered-title")}
              </Text>
              <Each of={props.status.discoveredTargets ?? []} key={(target) => target.id}>
                {(target) => (
                  <View class="flex-row items-center justify-between gap-2">
                    <Text style={{ numberOfLines: 1 }} class="min-w-0 flex-1 truncate text-(length:--type-xs) text-muted-foreground">
                      {`${target().name} (${target().address}:${target().port})`}
                    </Text>
                    <If
                      when={target().selected}
                      else={(
                        <If when={(props.status.discoveredTargets?.length ?? 0) > 1}>
                          <Button
                            size="sm"
                            variant="secondary"
                            label={t("settings-osc-vrchat-status-oscquery-switch")}
                            disabled={props.selectingTarget || !props.onSelectTarget}
                            onPress={() => props.onSelectTarget?.(target().id)}
                          />
                        </If>
                      )}
                    >
                      <SettingsStatusPill
                        label={t("settings-osc-vrchat-status-oscquery-active")}
                        tone="success"
                      />
                    </If>
                  </View>
                )}
              </Each>
            </View>
          </If>
        </View>
      </View>
    </SettingsGroup>
  );
}

function VmcStatusSection(props: { status: VmcStatus; t: Translate }) {
  const inputElapsed = () => formatElapsedMs(props.status.lastInputElapsedMs);
  const frameElapsed = () => formatElapsedMs(props.status.lastFrameSentElapsedMs);
  const vrmBadge = () => (
    props.status.vrmState === "loaded"
      ? "ready"
      : props.status.vrmState === "error"
        ? "error"
        : "disabled"
  );

  return (
    <SettingsGroup title={props.t("settings-osc-vmc-status-title")}>
      <View testID="vmc-status-card" class="gap-0">
        <View class="gap-1 px-4 py-3">
          <View class="flex-row items-center justify-between gap-2">
            <Text class="text-(length:--type-sm) font-semibold text-foreground">{props.t("settings-osc-vmc-status-input")}</Text>
            <SettingsStatusPill
              label={props.t(`settings-osc-vmc-status-badge-${props.status.inputState}`)}
              tone={VRC_PILL_TONES[props.status.inputState] ?? "neutral"}
            />
          </View>
          <If when={props.status.inputState !== "idle"} else={(
            <Text class="text-(length:--type-xs) text-muted-foreground">{props.t("settings-osc-vmc-status-input-idle")}</Text>
          )}>
            <If when={props.status.inputPort !== null}>
              <Text class="text-(length:--type-xs) text-muted-foreground">
                {props.t("settings-osc-vmc-status-input-listening", { port: String(props.status.inputPort) })}
              </Text>
            </If>
            <If when={props.status.inputState === "error" && props.status.inputError} else={(
              <Text class="text-(length:--type-xs) text-muted-foreground">
                {inputElapsed()
                  ? props.t("settings-osc-vmc-status-input-last-data", { elapsed: inputElapsed()! })
                  : props.t("settings-osc-vmc-status-input-no-data")}
              </Text>
            )}>
              <Text class="text-(length:--type-xs) text-destructive">{props.status.inputError}</Text>
            </If>
          </If>
        </View>

        <View class="gap-1 border-t border-border/60 px-4 py-3">
          <View class="flex-row items-center justify-between gap-2">
            <Text class="text-(length:--type-sm) font-semibold text-foreground">{props.t("settings-osc-vmc-status-output")}</Text>
            <SettingsStatusPill
              label={props.t(`settings-osc-vmc-status-badge-${props.status.outputState}`)}
              tone={VRC_PILL_TONES[props.status.outputState] ?? "neutral"}
            />
          </View>
          <If
            when={props.status.outputState !== "idle"}
            else={(
              <Text class="text-(length:--type-xs) text-muted-foreground">
                {props.status.outputAddress && props.status.outputPort !== null
                  ? props.t("settings-osc-vmc-status-output-waiting", {
                      address: props.status.outputAddress,
                      port: String(props.status.outputPort),
                    })
                  : props.t("settings-osc-vmc-status-output-idle")}
              </Text>
            )}
          >
            <If when={props.status.outputAddress && props.status.outputPort !== null} else={(
              <Text class="text-(length:--type-xs) text-muted-foreground">{props.t("settings-osc-vmc-status-output-idle")}</Text>
            )}>
              <Text class="text-(length:--type-xs) text-muted-foreground">
                {props.t(props.status.outputState === "ready" ? "settings-osc-vmc-status-output-sending" : "settings-osc-vmc-status-output-target", {
                  address: props.status.outputAddress ?? "",
                  port: String(props.status.outputPort ?? ""),
                })}
              </Text>
            </If>
            <If when={props.status.outputState === "error" && props.status.outputError} else={(
              <Text class="text-(length:--type-xs) text-muted-foreground">
                {frameElapsed()
                  ? props.t("settings-osc-vmc-status-output-last-frame", { elapsed: frameElapsed()! })
                  : props.t("settings-osc-vmc-status-output-no-frame")}
              </Text>
            )}>
              <Text class="text-(length:--type-xs) text-destructive">{props.status.outputError}</Text>
            </If>
          </If>
        </View>

        <View class="gap-1 border-t border-border/60 px-4 py-3">
          <View class="flex-row items-center justify-between gap-2">
            <Text class="text-(length:--type-sm) font-semibold text-foreground">{props.t("settings-osc-vmc-status-vrm")}</Text>
            <SettingsStatusPill
              label={props.t(`settings-osc-vmc-status-badge-${vrmBadge()}`)}
              tone={VRC_PILL_TONES[vrmBadge()] ?? "neutral"}
            />
          </View>
          <If when={props.status.vrmState === "error" && props.status.vrmError} else={(
            <Text class="text-(length:--type-xs) text-muted-foreground">
              {props.t(props.status.vrmState === "loaded" ? "settings-osc-vmc-status-vrm-loaded" : "settings-osc-vmc-status-vrm-none")}
            </Text>
          )}>
            <Text class="text-(length:--type-xs) text-destructive">{props.status.vrmError}</Text>
          </If>
        </View>
      </View>
    </SettingsGroup>
  );
}

export function VrchatOscSettings(props: IntegrationProps) {
  const form = createSettingsForm(props);
  const t = props.store.t;
  const outputs = createOutputGuard(props, form);
  const eyeHeight = () => props.settings?.vrcOscStatus?.()?.avatarEyeHeightM;
  const headsetHeight = () => props.settings?.vrcOscStatus?.()?.headsetHeightM;
  const wristDistance = () => props.settings?.vrcOscStatus?.()?.wristDistanceM;
  const avatarId = () => props.settings?.vrcOscStatus?.()?.avatarId ?? null;
  const revealAvatarId = signal(false);
  const editingRemark = signal(false);
  const remarkDraft = signal("");
  const remarkAction = createAction();
  const avatarDisplay = () => {
    const id = avatarId();
    if (!id) return t("settings-osc-vrchat-waiting");
    return formatAvatarDisplay(id, props.settings?.gameAvatarNames?.()?.[id], revealAvatarId());
  };
  const openRemarkEditor = () => {
    const id = avatarId();
    if (!id) return;
    remarkAction.clearError();
    remarkDraft.set(props.settings?.gameAvatarNames?.()?.[id] ?? "");
    editingRemark.set(true);
  };
  const saveRemark = async () => {
    const id = avatarId();
    const epoch = props.store.profileEpoch();
    if (!id || epoch === null || !props.settings?.setGameAvatarName || remarkAction.pending()) return;
    const trimmed = remarkDraft().trim();
    const ok = await remarkAction.run(() => props.settings!.setGameAvatarName!(id, trimmed.length > 0 ? trimmed : null, epoch));
    if (ok) editingRemark.set(false);
  };
  const manualNetwork = () => form.value("vrcOscQuery") === false;
  const networkModes = computed(() => [
    { value: "auto", title: t("settings-osc-vrchat-status-network-mode-auto") },
    { value: "manual", title: t("settings-osc-vrchat-status-network-mode-manual") },
  ]);

  return (
    <View class="gap-5 pb-6">
      <Text testID="settings-vrchat-osc-description" class="text-(length:--type-sm) leading-relaxed text-muted-foreground">{t("settings-osc-vrchat-description-v1")}</Text>

      <SettingsGroup title={t("settings-osc-vrchat-status-input")}>
        <SettingSwitch
          form={form}
          name="vrcAvatarInfo"
          defaultValue={true}
          label={t("settings-osc-vrchat-avatar")}
          description={t("settings-osc-vrchat-avatar-description")}
        />
        <If when={form.value("vrcAvatarInfo")}>
          <View testID="vrc-avatar-info" class="gap-2 border-t border-border/60 px-4 py-3">
            <View class="flex-row flex-wrap items-center justify-between gap-x-4 gap-y-1">
              <Text class="text-(length:--type-xs) text-muted-foreground">{t("settings-osc-vrchat-avatar-id")}</Text>
              <View class="min-w-0 shrink flex-row items-center gap-1">
                <Text testID="vrc-avatar-id-value" style={{ userSelect: "text" }} class="min-w-0 shrink text-(length:--type-xs) text-foreground">
                  {avatarDisplay()}
                </Text>
                <If when={avatarId()}>
                  <IconButton
                    testID="vrc-avatar-id-toggle-mask"
                    size="sm"
                    variant="ghost"
                    icon={revealAvatarId() ? "eye-off" : "eye"}
                    accessibilityLabel={t(revealAvatarId() ? "game-offsets-avatar-mask-id" : "game-offsets-avatar-reveal-id")}
                    tooltip={<Tooltip label={t(revealAvatarId() ? "game-offsets-avatar-mask-id" : "game-offsets-avatar-reveal-id")} />}
                    onPress={() => revealAvatarId.update((v) => !v)}
                  />
                  <If when={props.settings?.setGameAvatarName && props.store.profileEpoch() !== null}>
                    <IconButton
                      testID="vrc-avatar-name-edit"
                      size="sm"
                      variant="ghost"
                      icon="pencil"
                      accessibilityLabel={t("game-offsets-avatar-remark")}
                      tooltip={<Tooltip label={t("game-offsets-avatar-remark")} />}
                      disabled={remarkAction.pending()}
                      onPress={() => (editingRemark() ? editingRemark.set(false) : openRemarkEditor())}
                    />
                  </If>
                </If>
              </View>
            </View>
            <If when={editingRemark() && avatarId()}>
              <View class="flex-row flex-wrap items-center gap-1.5">
                <Input
                  testID="vrc-avatar-name-input"
                  size="sm"
                  class="min-w-44 flex-1"
                  accessibilityLabel={t("game-offsets-avatar-remark")}
                  placeholder={t("game-offsets-avatar-remark-placeholder")}
                  maxLength={MAX_GAME_AVATAR_NAME_CHARS}
                  value={remarkDraft()}
                  disabled={remarkAction.pending()}
                  returnKeyType="done"
                  onChange={({ value }) => remarkDraft.set(value)}
                  onSubmit={() => { void saveRemark(); }}
                  onKeyDown={({ key }) => { if (key === "Escape") editingRemark.set(false); }}
                />
                <Button
                  testID="vrc-avatar-name-save"
                  size="sm"
                  variant="primary"
                  label={t("game-offsets-avatar-remark-save")}
                  disabled={remarkAction.pending()}
                  onPress={() => { void saveRemark(); }}
                />
                <Button
                  testID="vrc-avatar-name-cancel"
                  size="sm"
                  variant="ghost"
                  label={t("settings-profiles-cancel")}
                  disabled={remarkAction.pending()}
                  onPress={() => editingRemark.set(false)}
                />
              </View>
              <SettingsError message={remarkAction.error()} />
            </If>
            <View class="flex-row flex-wrap justify-between gap-x-4 gap-y-1">
              <Text class="text-(length:--type-xs) text-muted-foreground">{t("settings-osc-vrchat-eye-height")}</Text>
              <Text class="text-(length:--type-xs) tabular-nums text-foreground">
                {eyeHeight() == null ? t("settings-osc-vrchat-waiting") : formatMeters(eyeHeight()!)}
              </Text>
            </View>
            <View class="flex-row flex-wrap justify-between gap-x-4 gap-y-1">
              <Text class="text-(length:--type-xs) text-muted-foreground">{t("settings-osc-vrchat-headset-height")}</Text>
              <Text testID="vrc-headset-height" class="text-(length:--type-xs) tabular-nums text-foreground">
                {formatMeters(headsetHeight() ?? undefined)}
              </Text>
            </View>
            <View class="flex-row flex-wrap justify-between gap-x-4 gap-y-1">
              <Text class="text-(length:--type-xs) text-muted-foreground">{t("settings-osc-vrchat-wrist-distance")}</Text>
              <Text testID="vrc-wrist-distance" class="text-(length:--type-xs) tabular-nums text-foreground">
                {formatMeters(wristDistance() ?? undefined)}
              </Text>
            </View>
            <If when={headsetHeight() == null && wristDistance() == null}>
              <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
                {t("settings-osc-vrchat-wrist-hint")}
              </Text>
            </If>
          </View>
        </If>
      </SettingsGroup>

      <SettingsGroup title={t("settings-osc-vrchat-output_group")}>
        <SettingSwitch
          form={form}
          name="vrcEnabled"
          defaultValue={false}
          onChange={(next) => outputs.toggle("vrcEnabled", next)}
          label={t("settings-osc-vrchat-enable")}
          description={t("settings-osc-vrchat-enable-description")}
        />
        <outputs.Notice shortcuts={Boolean(props.settings?.selectTrackerOutput)} />
        <If when={form.editable("vrcSendToes")}>
          <SettingSwitch form={form} name="vrcSendToes" label={t("settings-osc-vrchat-send_toes")} />
        </If>
        <If when={form.editable("vrcSendHead")}>
          <SettingSwitch form={form} name="vrcSendHead" label={t("settings-osc-vrchat-send_head")} />
        </If>
        <SettingsField
          label={t("settings-driver-bones")}
          description={t("settings-driver-bones-description")}
        >
          <Button
            variant="secondary"
            size="sm"
            label={t("settings-driver-bones-link")}
            onPress={() => props.router.navigate("/settings/routing")}
          />
        </SettingsField>
      </SettingsGroup>

      <If when={props.settings?.vrcOscStatus?.()}>
        {(status) => (
          <VrchatOscStatusSection
            status={status()}
            tracking={form.value("vrcEnabled") === true}
            t={t}
            tRich={props.store.tRich}
            selectingTarget={form.pending()}
            onSelectTarget={props.settings?.selectVrcOscTarget ? (id) => {
              void form.run(() => props.settings!.selectVrcOscTarget!(id));
            } : undefined}
          />
        )}
      </If>

      <SettingsAdvancedBox title={t("settings-advanced_section")}>
        <SettingsGroup title={t("settings-osc-vrchat-network_group")}>
          <SettingsField
            label={t("settings-osc-vrchat-status-network-mode")}
            description={t("settings-osc-vrchat-status-network-mode-description")}
            resetControl={(
              <SettingResetButton
                modified={manualNetwork()}
                disabled={form.disabled("vrcOscQuery")}
                label={form.resetLabel()}
                onReset={() => form.set("vrcOscQuery", true)}
              />
            )}
          >
            <Select
              class="w-full sm:w-48"
              accessibilityLabel={t("settings-osc-vrchat-status-network-mode")}
              items={networkModes()}
              value={manualNetwork() ? "manual" : "auto"}
              disabled={form.disabled("vrcOscQuery")}
              onChange={({ value }) => {
                if (value === "auto" || value === "manual") form.set("vrcOscQuery", value === "auto");
              }}
            />
          </SettingsField>
          <If when={manualNetwork()}>
            <SettingNumber
              form={form}
              name="vrcPortIn"
              defaultValue={9001}
              label={t("settings-osc-vrchat-network-port_in.label")}
              description={t("settings-osc-vrchat-status-network-manual-description")}
              min={1}
              max={65535}
              placeholder="9001"
            />
            <SettingNumber
              form={form}
              name="vrcPortOut"
              defaultValue={9000}
              label={t("settings-osc-vrchat-network-port_out.label")}
              min={1}
              max={65535}
              placeholder="9000"
            />
            <SettingAddress
              form={form}
              name="vrcHost"
              defaultValue="127.0.0.1"
              label={t("settings-osc-vrchat-network-address")}
              description={t("settings-osc-vrchat-network-address-description-v1")}
              placeholder={t("settings-osc-vrchat-network-address-placeholder")}
            />
          </If>
        </SettingsGroup>
      </SettingsAdvancedBox>

      <SettingsError message={form.error()} />
    </View>
  );
}

export function VmcSettings(props: IntegrationProps & { chooseBvhPath?: () => Promise<string | null> }) {
  const form = createSettingsForm(props);
  const vrmAction = createAction();
  const t = props.store.t;
  const loadedAvatar = () => props.settings?.vmcAvatar?.() ?? null;
  const savedAvatars = () => props.settings?.vmcAvatars?.() ?? [];
  const vrmBusy = () => form.pending() || vrmAction.pending();
  function changeAvatar(pick: boolean) {
    const backend = props.settings;
    const epoch = props.store.profileEpoch();
    if (pick && backend?.addVmcAvatar) {
      void vrmAction.run(async () => {
        await backend.addVmcAvatar!([".vrm", ".glb"], epoch);
      });
      return;
    }
    if (!backend?.setVmcAvatar || (pick && !backend.pickVmcAvatar)) return;
    void vrmAction.run(async () => {
      const path = pick ? await backend.pickVmcAvatar!([".vrm", ".glb"]) : null;
      if (!pick || path !== null) await backend.setVmcAvatar!(path, epoch);
    });
  }
  function selectSavedAvatar(id: string) {
    const select = props.settings?.selectVmcAvatar;
    if (!select) return;
    const epoch = props.store.profileEpoch();
    void vrmAction.run(() => select(id, epoch));
  }
  function removeSavedAvatar(id: string) {
    const remove = props.settings?.removeVmcAvatar;
    if (!remove) return;
    const epoch = props.store.profileEpoch();
    void vrmAction.run(() => remove(id, epoch));
  }
  return (
    <View class="gap-5 pb-6">
      <MocapSettings store={props.store} settings={props.settings} chooseBvhPath={props.chooseBvhPath} />
      <SettingsGroup
        title={t("settings-osc-vmc-output_group")}
        details={<Text testID="settings-vmc-description" class="text-(length:--type-xs) leading-relaxed text-muted-foreground">{t("settings-osc-vmc-description")}</Text>}
      >
        <SettingSwitch
          form={form}
          name="vmcEnabled"
          defaultValue={false}
          label={t("settings-osc-vmc-enable")}
          description={t("settings-osc-vmc-enable-description")}
        />
        <SettingsField
          label={t("settings-driver-bones")}
          description={t("settings-driver-bones-description")}
        >
          <Button
            variant="secondary"
            size="sm"
            label={t("settings-driver-bones-link")}
            onPress={() => props.router.navigate("/settings/routing")}
          />
        </SettingsField>
      </SettingsGroup>

      <If when={props.settings?.vmcStatus?.()}>
        {(status) => <VmcStatusSection status={status()} t={t} />}
      </If>

      <SettingsGroup title={t("settings-osc-vmc-avatar_group")}>
        <SettingsField
          label={t("settings-osc-vmc-vrm")}
          description={t("settings-osc-vmc-vrm-description")}
          below={(
            <View class="gap-2">
              <View class="flex-row flex-wrap items-center justify-between gap-2 rounded-lg border border-border bg-muted/60 px-3 py-2">
                <View class="min-w-0 flex-1 flex-row items-center gap-2">
                  <Icon name="folder" size={15} tone={loadedAvatar() ? "success" : "muted-foreground"} />
                  <Text style={{ numberOfLines: 1, userSelect: "text" }} class="min-w-0 flex-1 truncate text-(length:--type-xs) text-foreground">
                    {loadedAvatar() ?? t("settings-osc-vmc-status-vrm-none")}
                  </Text>
                </View>
                <View class="flex-row items-center gap-1.5">
                  <Button
                    testID="vmc-avatar-add"
                    size="sm"
                    variant="secondary"
                    label={t(savedAvatars().length > 0 ? "settings-osc-vmc-avatar-add" : "settings-osc-vmc-avatar-pick")}
                    disabled={(!props.settings?.addVmcAvatar && (!props.settings?.pickVmcAvatar || !props.settings?.setVmcAvatar)) || vrmBusy()}
                    onPress={() => changeAvatar(true)}
                  />
                  <If when={loadedAvatar() !== null}>
                    <Button
                      testID="vmc-avatar-clear"
                      size="sm"
                      variant="ghost"
                      label={t("settings-osc-vmc-avatar-clear")}
                      disabled={!props.settings?.setVmcAvatar || vrmBusy()}
                      onPress={() => changeAvatar(false)}
                    />
                  </If>
                </View>
              </View>
              <If when={savedAvatars().length > 0}>
                <View testID="vmc-avatar-library" class="gap-1">
                  <Each of={savedAvatars()} key={(item) => item.id}>
                    {(item) => (
                      <View class={`flex-row items-center justify-between gap-2 rounded-md border px-2.5 py-1.5 ${
                        item().active ? "border-primary bg-primary/10" : "border-border bg-card/60"
                      }`}>
                        <Button
                          testID={`vmc-avatar-select-${item().id}`}
                          size="sm"
                          variant="ghost"
                          class="min-w-0 flex-1 justify-start px-1"
                          disabled={item().active || !props.settings?.selectVmcAvatar || vrmBusy()}
                          onPress={() => selectSavedAvatar(item().id)}
                        >
                          <Icon name={item().active ? "check" : "user"} size={14} tone={item().active ? "primary" : "muted-foreground"} />
                          <Text style={{ numberOfLines: 1 }} class="min-w-0 flex-1 truncate text-(length:--type-xs) text-foreground">
                            {item().name}
                          </Text>
                        </Button>
                        <If when={props.settings?.removeVmcAvatar}>
                          <IconButton
                            testID={`vmc-avatar-remove-${item().id}`}
                            size="sm"
                            icon="trash"
                            accessibilityLabel={t("settings-osc-vmc-avatar-remove", { name: item().name })}
                            disabled={vrmBusy()}
                            onPress={() => removeSavedAvatar(item().id)}
                          />
                        </If>
                      </View>
                    )}
                  </Each>
                </View>
              </If>
              <SettingsError message={vrmAction.error()} />
            </View>
          )}
        />
        <SettingSwitch
          form={form}
          name="vmcAnchorHip"
          defaultValue={true}
          label={t("settings-osc-vmc-anchor_hip")}
          description={t("settings-osc-vmc-anchor_hip-description")}
        />
        <SettingSwitch
          form={form}
          name="vmcMirrorTracking"
          defaultValue={false}
          label={t("settings-osc-vmc-mirror_tracking")}
          description={t("settings-osc-vmc-mirror_tracking-description")}
        />
      </SettingsGroup>

      <SettingsAdvancedBox title={t("settings-advanced_section")}>
        <SettingsGroup title={t("settings-osc-vmc-network_group")}>
          <SettingNumber
            form={form}
            name="vmcPortIn"
            defaultValue={39540}
            label={t("settings-osc-vmc-network-port_in.label")}
            description={t("settings-osc-vmc-network-description")}
            min={1}
            max={65535}
            placeholder="39540"
          />
          <SettingNumber
            form={form}
            name="vmcPortOut"
            defaultValue={39539}
            label={t("settings-osc-vmc-network-port_out.label")}
            min={1}
            max={65535}
            placeholder="39539"
          />
          <SettingAddress
            form={form}
            name="vmcHost"
            defaultValue="127.0.0.1"
            label={t("settings-osc-vmc-network-address")}
            description={t("settings-osc-vmc-network-address-description")}
            placeholder={t("settings-osc-vmc-network-address-placeholder")}
          />
        </SettingsGroup>
      </SettingsAdvancedBox>

      <SettingsError message={form.error()} />
    </View>
  );
}

function isWristMenuSetting(warning: VrcWarning): boolean {
  return warning.id === "spineModeOk" || warning.id === "avatarMeasurementTypeOk";
}

const vrcDocsLinks = {
  a: DOCS_LINKS.vrchatConfig,
};

function VrcWarningsTable(props: {
  title: string;
  description: string;
  rows: readonly VrcWarning[];
  pending: boolean;
  canMute: boolean;
  t: Translate;
  onMuteChange: (id: string, muted: boolean) => void;
}) {
  return (
    <SettingsGroup title={props.title} description={props.description}>
      <Scroll horizontal class="min-w-0" contentClass="min-w-full">
        <View class="min-w-[540px] flex-1">
          <View class="flex-row items-center gap-3 border-b border-border px-4 py-3">
            <Text class="min-w-44 flex-1 text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">
              {props.t("vrc_config-setting_name")}
            </Text>
            <Text class="w-32 shrink-0 text-end text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">
              {props.t("vrc_config-recommended_value")}
            </Text>
            <Text class="w-32 shrink-0 text-end text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">
              {props.t("vrc_config-current_value")}
            </Text>
            <Text class="w-28 shrink-0 text-end text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">
              {props.t("vrc_config-mute")}
            </Text>
          </View>
          <Each of={props.rows} key={(warning) => warning.id}>
            {(warning, idx) => (
              <View
                testID={`vrc-warning-row-${warning().id}`}
                class={`flex-row items-center gap-3 px-4 py-3 ${idx() > 0 ? "border-t border-border/60" : ""}`}
              >
                <View class="min-w-44 flex-1 flex-row items-center gap-2.5">
                  <Icon
                    name={warning().valid ? "check" : "alert-triangle"}
                    size={16}
                    tone={warning().valid ? "success" : warning().muted ? "muted-foreground" : "warning-text"}
                  />
                  <Text class="min-w-0 flex-1 text-(length:--type-sm) font-medium text-foreground">
                    {warning().label}
                  </Text>
                </View>
                <Text class="w-32 shrink-0 text-end text-(length:--type-sm) tabular-nums text-muted-foreground">
                  {warning().recommended}
                </Text>
                <Text
                  class={`w-32 shrink-0 text-end text-(length:--type-sm) font-medium tabular-nums ${
                    !warning().valid && !warning().muted ? "text-warning-text" : "text-foreground"
                  }`}
                >
                  {warning().current}
                </Text>
                <View class="w-28 shrink-0 items-end justify-center">
                  <Switch
                    size="sm"
                    class="self-end"
                    accessibilityLabel={`${props.t("vrc_config-mute")}: ${warning().label}`}
                    checked={warning().muted}
                    disabled={!props.canMute || props.pending}
                    onChange={({ checked }) => props.onMuteChange(warning().id, checked)}
                  />
                </View>
              </View>
            )}
          </Each>
        </View>
      </Scroll>
    </SettingsGroup>
  );
}

export function VrcWarningsSettings(props: SettingsFormProps) {
  const action = createAction();
  const t = props.store.t;
  const warnings = () => props.settings?.vrcWarnings?.() ?? null;
  const bigMenuRows = computed(() => (warnings() ?? []).filter((w) => !isWristMenuSetting(w)));
  const wristMenuRows = computed(() => (warnings() ?? []).filter(isWristMenuSetting));

  function toggleMute(id: string, muted: boolean) {
    const command = props.settings?.setVrcWarningMuted;
    if (command) void action.run(() => command(id, muted));
  }

  return (
    <View class="gap-5 pb-6">
      <Text testID="settings-vrc-warnings-description" class="text-(length:--type-sm) leading-relaxed text-muted-foreground">{t("vrc_config-page-desc")}</Text>

      <If when={warnings()} else={(
        <Card>
          <Text class="text-(length:--type-sm) text-muted-foreground">
            {t("settings-host-feature_unavailable", { feature: t("vrc_config-page-title") })}
          </Text>
        </Card>
      )}>
        {(all) => (
          <View class="gap-5">
            <If when={all().length === 0}>
              <Card>
                <Text class="text-(length:--type-sm) text-muted-foreground">{t("vrc_config-empty")}</Text>
              </Card>
            </If>
            <If when={bigMenuRows().length > 0}>
              <VrcWarningsTable
                title={t("vrc_config-page-big_menu")}
                description={t("vrc_config-page-big_menu-desc")}
                rows={bigMenuRows()}
                pending={action.pending()}
                canMute={!!props.settings?.setVrcWarningMuted}
                t={t}
                onMuteChange={toggleMute}
              />
            </If>
            <If when={wristMenuRows().length > 0}>
              <VrcWarningsTable
                title={t("vrc_config-page-wrist_menu")}
                description={t("vrc_config-page-wrist_menu-desc")}
                rows={wristMenuRows()}
                pending={action.pending()}
                canMute={!!props.settings?.setVrcWarningMuted}
                t={t}
                onMuteChange={toggleMute}
              />
            </If>
          </View>
        )}
      </If>

      <View class="gap-1 px-1 pt-1">
        <Text class="text-(length:--type-sm) font-semibold text-foreground">{t("vrc_config-page-help")}</Text>
        <RichLocalizedText
          class="text-(length:--type-xs) text-muted-foreground"
          spans={props.store.tRich("vrc_config-page-help-desc")}
          externalLinks={vrcDocsLinks}
        />
      </View>

      <SettingsError message={action.error()} />
    </View>
  );
}
