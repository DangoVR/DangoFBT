import { computed, signal, Text, View } from "nsh";
import type { AppRouter, Bone } from "../../store";
import { Accordion, AccordionItem, Badge, Button, Checkbox, Switch, type Status } from "../../ui";
import { createAction, createSettingsForm, SettingAddress, SettingNumber, SettingSwitch, SettingsError, SettingsGroup, type SettingsFormProps } from "./SettingsControls";
import type { RoutingCell, RoutingMatrix, RoutingOutput } from "./settingsBackend";

type IntegrationProps = SettingsFormProps & { router: AppRouter };
type BoneRow = { id: string; title: string; bones: readonly Bone[] };
const sides = ["Left", "Right"] as const;
const fingerNames = ["Index", "Middle", "Ring", "Little"] as const;
const fingerJoints = ["Proximal", "Intermediate", "Distal"] as const;
const toeNames = ["Big", ...fingerNames] as const;
const boneRow = (bone: Bone): BoneRow => ({ id: bone, title: bone.replace(/([a-z])([A-Z])/g, "$1 $2"), bones: [bone] });
const groups: readonly { id: string; title: string; rows: readonly BoneRow[] }[] = [
  { id: "spine", title: "Spine", rows: (["Head", "Neck", "UpperChest", "LowerChest", "UpperWaist", "LowerWaist", "Hip"] as const).map(boneRow) },
  { id: "legs", title: "Legs", rows: sides.flatMap((side) => (["UpperLeg", "LowerLeg", "Foot"] as const).map((part) => boneRow(`${side}${part}`))) },
  { id: "arms", title: "Arms", rows: sides.flatMap((side) => (["Shoulder", "UpperArm", "LowerArm", "Hand"] as const).map((part) => boneRow(`${side}${part}`))) },
  { id: "fingers", title: "Fingers", rows: sides.map((side) => ({
    id: `${side}Fingers`, title: `${side} fingers`, bones: [
      `${side}ThumbMetacarpal`, `${side}ThumbProximal`, `${side}ThumbDistal`,
      ...fingerNames.flatMap((finger) => fingerJoints.map((joint) => `${side}${finger}${joint}` as const)),
    ],
  })) },
  { id: "toes", title: "Toes", rows: sides.map((side) => ({
    id: `${side}Toes`, title: `${side} toes`, bones: toeNames.map((toe) => `${side}${toe}Toe` as const),
  })) },
];
const outputs = [
  { id: "driver", title: "Driver" }, { id: "vrchat", title: "VRC" }, { id: "vmc", title: "VMC" },
] as const satisfies readonly { id: RoutingOutput; title: string }[];

function MatrixCell(props: {
  row: BoneRow;
  output: (typeof outputs)[number];
  matrix: RoutingMatrix;
  disabled: boolean;
  onChange: (bones: readonly Bone[], output: RoutingOutput, checked: boolean) => void;
}) {
  const cells = computed(() => props.row.bones.map((bone) => ({ bone, state: props.matrix[bone]?.[props.output.id] })));
  const writable = computed(() => cells().filter((cell) => cell.state === "on" || cell.state === "off").map((cell) => cell.bone));
  const state = (cell: RoutingCell) => cells().filter((entry) => entry.state === cell).length;
  const required = computed(() => state("required"));
  const off = computed(() => state("off"));
  const on = computed(() => state("on"));
  const label = () => `${props.row.title}, ${props.output.title}`;
  return (
    <View class="w-14 shrink-0 items-center justify-center">
      <If when={writable().length > 0} else={(
        <Text class="text-xs text-muted-foreground" accessibilityLabel={`${label()}: ${required() ? "required" : "not supported"}`}>
          {required() ? "Fixed" : "N/A"}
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
  const openGroups = signal(["spine", "legs", "arms"]);
  function change(bones: readonly Bone[], output: RoutingOutput, enabled: boolean) {
    const set = props.settings?.setRouting;
    if (!set || bones.length === 0 || form.value("automaticRouting") !== false) return;
    const epoch = props.store.profileEpoch();
    void form.run(() => set(bones, output, enabled, epoch));
  }
  return (
    <View class="gap-4">
      <SettingsGroup title="Routing mode" description="Automatic routing selects outputs based on the connected applications.">
        <SettingSwitch form={form} name="automaticRouting" label="Auto routing" />
      </SettingsGroup>
      <SettingsGroup title="Bone routing" description="Choose where each bone is sent. Auto routing must be off to change the matrix.">
        <If when={props.settings?.routing?.()} else={<Text class="text-sm text-muted-foreground">No routing matrix was provided by this host.</Text>}>
          {(matrix) => (
            <View>
              <View class="flex-row items-center border-b border-border py-2">
                <Text class="min-w-0 flex-1 font-semibold text-foreground">Bone</Text>
                <Each of={outputs} key={(output) => output.id}>
                  {(output) => <Text class="w-14 text-center text-sm text-muted-foreground">{output().title}</Text>}
                </Each>
              </View>
              <Accordion multiple value={openGroups()} onChange={({ value }) => openGroups.set([...value])}>
                <Each of={groups} key={(group) => group.id}>
                  {(group) => (
                    <AccordionItem value={group().id} label={group().title}>
                      <Each of={group().rows} key={(row) => row.id}>
                        {(row) => (
                          <View class="flex-row items-center border-b border-border">
                            <Text class="min-w-0 flex-1 text-sm text-foreground">{row().title}</Text>
                            <Each of={outputs} key={(output) => output.id}>
                              {(output) => <MatrixCell row={row()} output={output()} matrix={matrix()} onChange={change}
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
  connected: { label: "Connected", status: "ok" }, waiting: { label: "Waiting for SteamVR", status: "info" },
  disabled: { label: "Disabled", status: "disconnected" }, unavailable: { label: "Unavailable", status: "disconnected" },
} as const satisfies Record<string, { label: string; status: Status }>;

export function DriverSettings(props: IntegrationProps) {
  const form = createSettingsForm(props);
  const binding = () => bindingLabels[props.settings?.driverBindings?.() ?? "unavailable"];
  return (
    <View class="gap-4">
      <SettingsGroup title="SteamVR driver">
        <SettingSwitch form={form} name="driverEnabled" label="Enable SteamVR driver" />
        <SettingSwitch form={form} name="driverSendVelocity" label="Send tracker velocity" disabled={!form.value("driverEnabled")} />
        <View class="flex-row flex-wrap items-center gap-2">
          <Text class="text-sm text-foreground">Bindings provider</Text>
          <Badge label={binding().label} status={binding().status} />
        </View>
        <Button class="self-start" variant="secondary" label="Configure bone routing" onPress={() => props.router.navigate("/settings/routing")} />
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}

export function VrchatOscSettings(props: IntegrationProps) {
  const form = createSettingsForm(props);
  const manualNetwork = () => form.value("vrcOscQuery") === false;
  return (
    <View class="gap-4">
      <SettingsGroup title="VRChat output">
        <SettingSwitch form={form} name="vrcEnabled" label="Enable VRChat OSC" />
        <SettingSwitch form={form} name="vrcSendToes" label="Send toes" />
        <SettingSwitch form={form} name="vrcSendHead" label="Send head" />
        <Button class="self-start" variant="secondary" label="Configure bone routing" onPress={() => props.router.navigate("/settings/routing")} />
      </SettingsGroup>
      <SettingsGroup title="Network" description="OSCQuery finds the VRChat endpoint automatically. Turn it off to set the host and ports manually.">
        <SettingSwitch form={form} name="vrcOscQuery" label="Discover with OSCQuery" />
        <SettingAddress form={form} name="vrcHost" label="Destination host" disabled={!manualNetwork()} />
        <SettingNumber form={form} name="vrcPortOut" label="Outgoing port" min={1} max={65535} placeholder="9000" disabled={!manualNetwork()} />
        <SettingNumber form={form} name="vrcPortIn" label="Incoming port" min={1} max={65535} placeholder="9001" disabled={!manualNetwork()} />
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}

export function VmcSettings(props: IntegrationProps) {
  const form = createSettingsForm(props);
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
      <SettingsGroup title="VMC output">
        <SettingSwitch form={form} name="vmcEnabled" label="Enable VMC" />
        <Button class="self-start" variant="secondary" label="Configure bone routing" onPress={() => props.router.navigate("/settings/routing")} />
      </SettingsGroup>
      <SettingsGroup title="Avatar" description="Load an avatar to send tracking data for its proportions.">
        <Text class="text-sm text-muted-foreground" style={{ userSelect: "text" }}>{props.settings?.vmcAvatar?.() ?? "No avatar loaded"}</Text>
        <View class="flex-row flex-wrap gap-2">
          <Button variant="secondary" label="Choose avatar (.vrm or .glb)…" disabled={!props.settings?.pickVmcAvatar || !props.settings.setVmcAvatar || form.pending()}
            onPress={() => changeAvatar(true)} />
          <Button variant="ghost" label="Clear avatar" disabled={!props.settings?.vmcAvatar?.() || !props.settings.setVmcAvatar || form.pending()}
            onPress={() => changeAvatar(false)} />
        </View>
        <SettingSwitch form={form} name="vmcAnchorHip" label="Anchor hip" />
        <SettingSwitch form={form} name="vmcMirrorTracking" label="Mirror tracking" />
      </SettingsGroup>
      <SettingsGroup title="Network">
        <SettingAddress form={form} name="vmcHost" label="Destination host" />
        <SettingNumber form={form} name="vmcPortIn" label="Incoming port" min={1} max={65535} placeholder="39540" />
        <SettingNumber form={form} name="vmcPortOut" label="Outgoing port" min={1} max={65535} placeholder="39539" />
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}

export function VrcWarningsSettings(props: SettingsFormProps) {
  const action = createAction();
  return (
    <SettingsGroup title="VRChat configuration" description="Compare the current VRChat settings with the recommended values for SlimeVR tracking.">
      <If when={props.settings?.vrcWarnings?.()} else={<Text class="text-sm text-muted-foreground">VRChat configuration is unavailable on this host.</Text>}>
        {(warnings) => (
          <View class="gap-3">
            <If when={warnings().length === 0}><Text class="text-sm text-muted-foreground">No settings to check.</Text></If>
            <Each of={warnings()} key={(warning) => warning.id}>
              {(warning) => (
                <View class="gap-2 border-t border-border pt-3">
                  <View class="flex-row flex-wrap items-center gap-2">
                    <Text class="font-medium text-foreground">{warning().label}</Text>
                    <Badge label={warning().valid ? "Matches" : warning().muted ? "Muted" : "Review"}
                      status={warning().valid ? "ok" : warning().muted ? "info" : "warning"} />
                  </View>
                  <Text class="text-sm text-muted-foreground">Current: {warning().current}</Text>
                  <Text class="text-sm text-muted-foreground">Recommended: {warning().recommended}</Text>
                  <Switch label="Mute warning" accessibilityLabel={`Mute warning for ${warning().label}`} checked={warning().muted}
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
