import { computed, signal, Text, View } from "nsh";
import type { AppRouter, Bone, Translate } from "../../store";
import { Accordion, AccordionItem, Badge, Button, Card, Checkbox, RichLocalizedText, Switch, type Status } from "../../ui";
import { createAction, createSettingsForm, SettingAddress, SettingNumber, SettingSwitch, SettingsError, SettingsGroup, type SettingsFormProps } from "./SettingsControls";
import type { RoutingCell, RoutingMatrix, RoutingOutput, VrcOscStatus } from "./settingsBackend";

type IntegrationProps = SettingsFormProps & { router: AppRouter };
type BoneRow = { id: string; labelKey: string; bones: readonly Bone[] };
const sides = ["Left", "Right"] as const;
const fingerNames = ["Index", "Middle", "Ring", "Little"] as const;
const fingerJoints = ["Proximal", "Intermediate", "Distal"] as const;
const toeNames = ["Big", ...fingerNames] as const;
const boneRow = (bone: Bone): BoneRow => ({ id: bone, labelKey: `body_part-${bone.replace(/([a-z])([A-Z])/g, "$1_$2").toUpperCase()}`, bones: [bone] });
const groups: readonly { id: string; rows: readonly BoneRow[] }[] = [
  { id: "spine", rows: (["Head", "Neck", "UpperChest", "LowerChest", "UpperWaist", "LowerWaist", "Hip"] as const).map(boneRow) },
  { id: "legs", rows: sides.flatMap((side) => (["UpperLeg", "LowerLeg", "Foot"] as const).map((part) => boneRow(`${side}${part}`))) },
  { id: "arms", rows: sides.flatMap((side) => (["Shoulder", "UpperArm", "LowerArm", "Hand"] as const).map((part) => boneRow(`${side}${part}`))) },
  { id: "fingers", rows: sides.map((side) => ({
    id: `${side}Fingers`, labelKey: `settings-routing-row-${side.toLowerCase()}_fingers`, bones: [
      `${side}ThumbMetacarpal`, `${side}ThumbProximal`, `${side}ThumbDistal`,
      ...fingerNames.flatMap((finger) => fingerJoints.map((joint) => `${side}${finger}${joint}` as const)),
    ],
  })) },
  { id: "toes", rows: sides.map((side) => ({
    id: `${side}Toes`, labelKey: `settings-routing-row-${side.toLowerCase()}_toes`, bones: toeNames.map((toe) => `${side}${toe}Toe` as const),
  })) },
];
const outputs = [
  { id: "driver", labelKey: "settings-routing-output-driver_short" },
  { id: "vrchat", labelKey: "settings-routing-output-vrc_short" },
  { id: "vmc", labelKey: "settings-routing-output-vmc" },
] as const satisfies readonly { id: RoutingOutput; labelKey: string }[];

function MatrixCell(props: {
  row: BoneRow;
  output: (typeof outputs)[number];
  matrix: RoutingMatrix;
  disabled: boolean;
  t: Translate;
  onChange: (bones: readonly Bone[], output: RoutingOutput, checked: boolean) => void;
}) {
  const cells = computed(() => props.row.bones.map((bone) => ({ bone, state: props.matrix[bone]?.[props.output.id] })));
  const writable = computed(() => cells().filter((cell) => cell.state === "on" || cell.state === "off").map((cell) => cell.bone));
  const state = (cell: RoutingCell) => cells().filter((entry) => entry.state === cell).length;
  const required = computed(() => state("required"));
  const off = computed(() => state("off"));
  const on = computed(() => state("on"));
  const label = () => `${props.t(props.row.labelKey)}, ${props.t(props.output.labelKey)}`;
  return (
    <View class="w-14 shrink-0 items-center justify-center">
      <If when={writable().length > 0} else={(
        <Text class="text-xs text-muted-foreground" accessibilityLabel={`${label()}: ${props.t(required() ? "settings-routing-cell-required" : "settings-routing-legend-unsupported")}`}>
          {props.t(required() ? "settings-routing-cell-fixed" : "settings-routing-cell-na")}
        </Text>
      )}>
        <Checkbox size="sm" checked={off() === 0} indeterminate={off() > 0 && on() + required() > 0}
          accessibilityLabel={label()} disabled={props.disabled}
          onChange={({ checked }) => props.onChange(writable(), props.output.id, checked)} />
      </If>
    </View>
  );
}

export function RoutingSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  const t = props.store.t;
  const openGroups = signal(["spine", "legs", "arms"]);
  function change(bones: readonly Bone[], output: RoutingOutput, enabled: boolean) {
    const set = props.settings?.setRouting;
    if (!set || bones.length === 0 || form.value("automaticRouting") !== false) return;
    const epoch = props.store.profileEpoch();
    void form.run(() => set(bones, output, enabled, epoch));
  }
  return (
    <View class="gap-4">
      <SettingsGroup title={t("settings-routing-mode")} description={t("settings-routing-automatic-description")}>
        <SettingSwitch form={form} name="automaticRouting" label={t("settings-routing-automatic-label")} />
      </SettingsGroup>
      <SettingsGroup title={t("settings-routing-bones")} description={t("settings-routing-bones-description")}>
        <If when={props.settings?.routing?.()} else={<Text class="text-sm text-muted-foreground">{t("settings-host-feature_unavailable", { feature: t("settings-routing") })}</Text>}>
          {(matrix) => (
            <View>
              <View class="flex-row items-center border-b border-border py-2">
                <Text class="min-w-0 flex-1 font-semibold text-foreground">{t("settings-routing-bone")}</Text>
                <Each of={outputs} key={(output) => output.id}>
                  {(output) => <Text class="w-14 text-center text-sm text-muted-foreground">{t(output().labelKey)}</Text>}
                </Each>
              </View>
              <Accordion multiple value={openGroups()} onChange={({ value }) => openGroups.set([...value])}>
                <Each of={groups} key={(group) => group.id}>
                  {(group) => (
                    <AccordionItem value={group().id} label={t(`settings-routing-group-${group().id}`)}>
                      <Each of={group().rows} key={(row) => row.id}>
                        {(row) => (
                          <View class="flex-row items-center border-b border-border">
                            <Text class="min-w-0 flex-1 text-sm text-foreground">{t(row().labelKey)}</Text>
                            <Each of={outputs} key={(output) => output.id}>
                              {(output) => <MatrixCell row={row()} output={output()} matrix={matrix()} onChange={change} t={t}
                                disabled={!props.settings?.setRouting || form.value("automaticRouting") !== false || form.pending()} />}
                            </Each>
                          </View>
                        )}
                      </Each>
                    </AccordionItem>
                  )}
                </Each>
              </Accordion>
            </View>
          )}
        </If>
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}

const bindingLabels = {
  connected: "ok", waiting: "info", disabled: "disconnected", unavailable: "disconnected",
} as const satisfies Record<string, Status>;

export function DriverSettings(props: IntegrationProps) {
  const form = createSettingsForm(props);
  const binding = () => props.settings?.driverBindings?.() ?? "unavailable";
  const t = props.store.t;
  return (
    <View class="gap-4">
      <SettingsGroup title={t("settings-driver")}>
        <SettingSwitch form={form} name="driverEnabled" label={t("settings-driver-enable")} />
        <SettingSwitch form={form} name="driverSendVelocity" label={t("settings-driver-velocity")} disabled={!form.value("driverEnabled")} />
        <View class="flex-row flex-wrap items-center gap-2">
          <Text class="text-sm text-foreground">{t("settings-driver-status-connection")}</Text>
          <Badge label={t(`settings-driver-status-badge-${binding()}`)} status={bindingLabels[binding()]} />
        </View>
        <Button class="self-start" variant="secondary" label={t("settings-driver-bones-link")} onPress={() => props.router.navigate("/settings/routing")} />
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}

const vrcOscLinks = {
  OscTrackingLink: "https://docs.slimevr.dev/server/osc-information.html",
};

const vrcBadgeStatus: Record<string, Status> = {
  listening: "ok",
  ready: "ok",
  found: "ok",
  received: "ok",
  searching: "info",
  "not-sent": "warning",
  error: "error",
  idle: "disconnected",
  disabled: "disconnected",
  unknown: "disconnected",
};

function formatElapsedMs(ms: number | null | undefined): string | null {
  if (ms == null || !Number.isFinite(ms)) return null;
  if (ms < 1_000) return "< 1s";
  const secs = Math.floor(ms / 1_000);
  if (secs < 60) return `${secs}s`;
  const mins = Math.floor(secs / 60);
  return `${mins}m ${secs % 60}s`;
}

function VrchatOscStatusCard(props: { status: VrcOscStatus; t: Translate; tRich: IntegrationProps["store"]["tRich"] }) {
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
    <Card testID="vrc-osc-status-card" class="gap-2.5">
      <Text role="header" class="text-sm font-semibold text-foreground">{t("settings-osc-vrchat-status-title")}</Text>

      <View class="gap-1 border-t border-border pt-2">
        <View class="flex-row items-center justify-between gap-2">
          <Text class="text-sm font-medium text-foreground">{t("settings-osc-vrchat-status-input")}</Text>
          <Badge
            label={t(`settings-osc-vrchat-status-badge-${props.status.inputState}`)}
            status={vrcBadgeStatus[props.status.inputState]}
          />
        </View>
        <If when={props.status.inputState !== "idle"} else={(
          <Text class="text-xs text-muted-foreground">{t("settings-osc-vrchat-status-input-idle")}</Text>
        )}>
          <If when={props.status.inputPort !== null}>
            <Text class="text-xs text-muted-foreground">
              {t("settings-osc-vrchat-status-input-listening", { port: String(props.status.inputPort) })}
            </Text>
          </If>
          <If when={props.status.inputState === "error" && props.status.inputError} else={(
            <Text class="text-xs text-muted-foreground">
              {inputElapsed()
                ? t("settings-osc-vrchat-status-input-last-data", { elapsed: inputElapsed()! })
                : t("settings-osc-vrchat-status-input-no-data")}
            </Text>
          )}>
            <Text class="text-xs text-destructive">{props.status.inputError}</Text>
          </If>
        </If>
      </View>

      <View class="gap-1 border-t border-border pt-2">
        <View class="flex-row items-center justify-between gap-2">
          <Text class="text-sm font-medium text-foreground">{t("settings-osc-vrchat-status-tracking")}</Text>
          <Badge
            label={t(`settings-osc-vrchat-status-badge-${props.status.trackingDataState}`)}
            status={vrcBadgeStatus[props.status.trackingDataState]}
          />
        </View>
        <If when={props.status.trackingDataState === "not-sent"} else={(
          <Text class="text-xs text-muted-foreground">
            {props.status.trackingDataState === "received" && trackingElapsed()
              ? t("settings-osc-vrchat-status-tracking-received", { elapsed: trackingElapsed()! })
              : t("settings-osc-vrchat-status-tracking-unknown")}
          </Text>
        )}>
          <RichLocalizedText
            class="text-xs text-muted-foreground"
            spans={props.tRich("settings-osc-vrchat-status-tracking-disabled")}
            externalLinks={vrcOscLinks}
          />
        </If>
      </View>

      <View class="gap-1 border-t border-border pt-2">
        <View class="flex-row items-center justify-between gap-2">
          <Text class="text-sm font-medium text-foreground">{t("settings-osc-vrchat-status-output")}</Text>
          <Badge
            label={t(`settings-osc-vrchat-status-badge-${props.status.outputState}`)}
            status={vrcBadgeStatus[props.status.outputState]}
          />
        </View>
        <If when={props.status.outputState !== "idle" && props.status.outputAddress && props.status.outputPort !== null} else={(
          <Text class="text-xs text-muted-foreground">{t("settings-osc-vrchat-status-output-idle")}</Text>
        )}>
          <Text class="text-xs text-muted-foreground">
            {t(props.status.outputState === "ready" ? "settings-osc-vrchat-status-output-sending" : "settings-osc-vrchat-status-output-target", {
              address: props.status.outputAddress ?? "",
              port: String(props.status.outputPort ?? ""),
              source: sourceLabel(),
            })}
          </Text>
          <Text class="text-xs text-muted-foreground">
            {frameElapsed()
              ? t("settings-osc-vrchat-status-output-last-frame", { elapsed: frameElapsed()! })
              : t("settings-osc-vrchat-status-output-no-frame")}
          </Text>
        </If>
      </View>

      <View class="gap-1 border-t border-border pt-2">
        <View class="flex-row items-center justify-between gap-2">
          <Text class="text-sm font-medium text-foreground">{t("settings-osc-vrchat-status-oscquery")}</Text>
          <Badge
            label={t(`settings-osc-vrchat-status-badge-${props.status.oscqueryState}`)}
            status={vrcBadgeStatus[props.status.oscqueryState]}
          />
        </View>
        <Text class="text-xs text-muted-foreground">
          {props.status.oscqueryState === "disabled"
            ? t(props.status.enabled ? "settings-osc-vrchat-status-oscquery-manual" : "settings-osc-vrchat-status-oscquery-disabled")
            : props.status.oscqueryPort !== null
              ? t("settings-osc-vrchat-status-oscquery-advertising", { port: String(props.status.oscqueryPort) })
              : t("settings-osc-vrchat-status-oscquery-searching")}
        </Text>
      </View>
    </Card>
  );
}

export function VrchatOscSettings(props: IntegrationProps) {
  const form = createSettingsForm(props);
  const t = props.store.t;
  const manualNetwork = () => form.value("vrcOscQuery") === false;
  return (
    <View class="gap-4">
      <If when={props.settings?.vrcOscStatus?.()}>
        {(status) => <VrchatOscStatusCard status={status()} t={t} tRich={props.store.tRich} />}
      </If>
      <SettingsGroup title={t("settings-osc-vrchat")}>
        <SettingSwitch form={form} name="vrcEnabled" label={t("settings-osc-vrchat-enable")} />
        <SettingSwitch form={form} name="vrcSendToes" label={t("settings-osc-vrchat-send_toes")} />
        <SettingSwitch form={form} name="vrcSendHead" label={t("settings-osc-vrchat-send_head")} />
        <Button class="self-start" variant="secondary" label={t("settings-driver-bones-link")} onPress={() => props.router.navigate("/settings/routing")} />
      </SettingsGroup>
      <SettingsGroup title={t("settings-osc-vrchat-network_group")} description={t("settings-osc-vrchat-status-network-mode-description")}>
        <SettingSwitch form={form} name="vrcOscQuery" label={t("settings-osc-vrchat-use_oscquery")} />
        <SettingAddress form={form} name="vrcHost" label={t("settings-osc-vrchat-network-address")} disabled={!manualNetwork()} />
        <SettingNumber form={form} name="vrcPortOut" label={t("settings-osc-vrchat-network-port_out.label")} min={1} max={65535} placeholder="9000" disabled={!manualNetwork()} />
        <SettingNumber form={form} name="vrcPortIn" label={t("settings-osc-vrchat-network-port_in.label")} min={1} max={65535} placeholder="9001" disabled={!manualNetwork()} />
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}

export function VmcSettings(props: IntegrationProps) {
  const form = createSettingsForm(props);
  const t = props.store.t;
  function changeAvatar(pick: boolean) {
    const backend = props.settings;
    if (!backend?.setVmcAvatar || (pick && !backend.pickVmcAvatar)) return;
    const epoch = props.store.profileEpoch();
    void form.run(async () => {
      const path = pick ? await backend.pickVmcAvatar!([".vrm", ".glb"]) : null;
      if (!pick || path !== null) await backend.setVmcAvatar!(path, epoch);
    });
  }
  return (
    <View class="gap-4">
      <SettingsGroup title={t("settings-osc-vmc")}>
        <SettingSwitch form={form} name="vmcEnabled" label={t("settings-osc-vmc-enable")} />
        <Button class="self-start" variant="secondary" label={t("settings-driver-bones-link")} onPress={() => props.router.navigate("/settings/routing")} />
      </SettingsGroup>
      <SettingsGroup title={t("settings-osc-vmc-avatar_group")} description={t("settings-osc-vmc-vrm-description")}>
        <Text class="text-sm text-muted-foreground" style={{ userSelect: "text" }}>{props.settings?.vmcAvatar?.() ?? t("settings-osc-vmc-status-vrm-none")}</Text>
        <View class="flex-row flex-wrap gap-2">
          <Button variant="secondary" label={t("settings-osc-vmc-avatar-pick")} disabled={!props.settings?.pickVmcAvatar || !props.settings.setVmcAvatar || form.pending()}
            onPress={() => changeAvatar(true)} />
          <Button variant="ghost" label={t("settings-osc-vmc-avatar-clear")} disabled={!props.settings?.vmcAvatar?.() || !props.settings.setVmcAvatar || form.pending()}
            onPress={() => changeAvatar(false)} />
        </View>
        <SettingSwitch form={form} name="vmcAnchorHip" label={t("settings-osc-vmc-anchor_hip")} />
        <SettingSwitch form={form} name="vmcMirrorTracking" label={t("settings-osc-vmc-mirror_tracking")} />
      </SettingsGroup>
      <SettingsGroup title={t("settings-osc-vmc-network_group")}>
        <SettingAddress form={form} name="vmcHost" label={t("settings-osc-vmc-network-address")} />
        <SettingNumber form={form} name="vmcPortIn" label={t("settings-osc-vmc-network-port_in.label")} min={1} max={65535} placeholder="39540" />
        <SettingNumber form={form} name="vmcPortOut" label={t("settings-osc-vmc-network-port_out.label")} min={1} max={65535} placeholder="39539" />
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}

export function VrcWarningsSettings(props: SettingsFormProps) {
  const action = createAction();
  const t = props.store.t;
  return (
    <SettingsGroup title={t("vrc_config-page-title")} description={t("vrc_config-page-desc")}>
      <If when={props.settings?.vrcWarnings?.()} else={<Text class="text-sm text-muted-foreground">{t("settings-host-feature_unavailable", { feature: t("vrc_config-page-title") })}</Text>}>
        {(warnings) => (
          <View class="gap-3">
            <If when={warnings().length === 0}><Text class="text-sm text-muted-foreground">{t("vrc_config-empty")}</Text></If>
            <Each of={warnings()} key={(warning) => warning.id}>
              {(warning) => (
                <View class="gap-2 border-t border-border pt-3">
                  <View class="flex-row flex-wrap items-center gap-2">
                    <Text class="font-medium text-foreground">{warning().label}</Text>
                    <Badge label={t(warning().valid ? "vrc_config-badge-matches" : warning().muted ? "vrc_config-badge-muted" : "vrc_config-badge-review")}
                      status={warning().valid ? "ok" : warning().muted ? "info" : "warning"} />
                  </View>
                  <Text class="text-sm text-muted-foreground">{t("vrc_config-current_value")}: {warning().current}</Text>
                  <Text class="text-sm text-muted-foreground">{t("vrc_config-recommended_value")}: {warning().recommended}</Text>
                  <Switch label={t("vrc_config-mute")} accessibilityLabel={`Mute warning for ${warning().label}`} checked={warning().muted}
                    disabled={!props.settings?.setVrcWarningMuted || action.pending()}
                    onChange={({ checked }) => {
                      const command = props.settings?.setVrcWarningMuted;
                      const id = warning().id;
                      if (command) void action.run(() => command(id, checked));
                    }} />
                </View>
              )}
            </Each>
          </View>
        )}
      </If>
      <SettingsError message={action.error()} />
    </SettingsGroup>
  );
}
