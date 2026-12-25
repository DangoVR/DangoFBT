import { cleanup, Clipboard, computed, linkedSignal, signal, Text, View } from "nsh";
import { AppSettings } from "nsh/mobile";
import { RemoteHidLink } from "../../components/RemoteHidLink";
import { getPlatformCapabilities } from "../../lib/platformCapabilities";
import type { EngineStore, Translate } from "../../store";
import type {
  HidForwardAction,
  HidForwardController,
  HidForwardStatus,
  HidPeer,
  HidRedundancyPolicy,
} from "../../store/hidForward";
import { AlertDialog, Badge, Button, Input, Select, Switch, Tabs } from "../../ui";
import { createAction, SettingsError, SettingsField, SettingsGroup } from "./SettingsControls";

type Props = { controller: HidForwardController; t: Translate; android: boolean };
type Role = "host" | "relay";
const touch = "pointer-coarse:min-h-12";

export function RemoteReceivers(props: Props) {
  return (
    <If when={props.controller.status()}>
      {(status) => <ReceiverForm controller={props.controller} t={props.t} android={props.android} state={status()} />}
    </If>
  );
}

export function RemoteReceiversSettings(props: { store: EngineStore }) {
  const t = props.store.t;
  const capabilities = getPlatformCapabilities();
  return (
    <View testID="remote-receivers-settings-page" class="gap-5 pb-6">
      <Text class="max-w-3xl text-(length:--type-sm) leading-relaxed text-muted-foreground">
        {t("hid-forward-description")}
      </Text>
      <If
        when={props.store.hidForward}
        else={(
          <Text class="text-(length:--type-sm) text-muted-foreground">
            {t("settings-host-feature_unavailable", { feature: t("hid-forward-title") })}
          </Text>
        )}
      >
        {(controller) => <RemoteReceivers controller={controller()} t={t} android={capabilities.isAndroid} />}
      </If>
    </View>
  );
}

function ReceiverForm(props: Props & { state: HidForwardStatus }) {
  const t: Translate = (key, args) => props.t(key, args);
  const action = createAction();
  const role = signal<Role>(props.state.mode === "relay" ? "relay" : "host");
  const name = signal<string | undefined>(undefined);
  const port = signal<string | undefined>(undefined);
  const target = signal<string | undefined>(undefined);
  const address = signal<string | undefined>(undefined);
  // The command can finish before the next native status push. Retain only
  // the manual-copy fallback, and clear it when this invitation is consumed.
  let invitation = "";
  const link = linkedSignal(() => {
    if (!props.state.pairingAvailable) invitation = "";
    return invitation;
  });
  const currentName = () => (name() ?? props.state.name).trim();
  const currentPort = () => port() ?? String(props.state.port);
  const currentTarget = () => target() ?? props.state.target;
  const currentAddress = () => address() ?? props.state.localAddress ?? "";
  const setAddress = (value: string | undefined) => {
    address.set(value);
    if (invitation) {
      invitation = "";
      link.set("");
    }
  };
  const validPort = () => /^\d{1,5}$/.test(currentPort()) && Number(currentPort()) > 0 && Number(currentPort()) <= 65535;
  const redundancyOptions = computed(() => [
    { value: "auto", title: t("hid-forward-redundancy-auto") },
    { value: "off", title: t("hid-forward-redundancy-off") },
    { value: "copy1", title: t("hid-forward-redundancy-copy1") },
    { value: "copy2", title: t("hid-forward-redundancy-copy2") },
  ]);
  const run = (request: HidForwardAction) => action.run(() => props.controller.run(request));
  const stopBrowsing = () => {
    if (props.state.browsing) void props.controller.run({ kind: "browse", enabled: false }).catch(() => {});
  };
  cleanup(stopBrowsing);
  const connect = (value: string) => {
    if (!currentName() || !value.trim() || action.pending()) return;
    void action.run(async () => {
      await props.controller.run({ kind: "relay", target: value.trim(), name: currentName() });
      target.set(undefined);
    });
  };
  const copyLink = () => {
    void action.run(async () => {
      const uri = await props.controller.run({ kind: "createLink", address: currentAddress().trim() });
      if (typeof uri !== "string") return;
      const copied = await Clipboard.writeText(uri).catch(() => "failed");
      invitation = copied === "written" ? "copied" : uri;
      link.set(invitation);
    });
  };
  const forget = (peer: HidPeer) => {
    void action.run(async () => {
      const choice = await AlertDialog.show({
        title: t("hid-forward-forget", { name: peer.name }),
        description: peer.fingerprint,
        actions: [
          { id: "cancel", label: t("settings-profiles-cancel"), role: "cancel" },
          { id: "revoke", label: t("dongle-settings-forget_tracker"), role: "destructive" },
        ],
      });
      if (choice.action === "revoke") await props.controller.run({ kind: "revoke", fingerprint: peer.fingerprint });
    });
  };
  const error = computed(() => {
    const message = action.error() || props.state.error || props.state.discoveryError;
    switch (message) {
      case "hid-forward-invalid-target": return t("hid-forward-invalid-target");
      case "hid-forward-denied": return t("hid-forward-denied");
      case "hid-forward-pin-changed": return t("hid-forward-pin-changed");
      default: return message;
    }
  });
  const statusLabel = computed(() => {
    if (props.state.connected) return t("dongle-status-connected");
    if (props.state.listening) return t("settings-osc-vrchat-status-badge-listening");
    if (props.state.pending.length) return t("settings-driver-status-badge-waiting");
    return t("firmware-stage-connecting");
  });

  return (
    <SettingsGroup title={t("hid-forward-title")}>
      <If when={!props.state.networkGranted}>
        <SettingsField label={t("hid-forward-permission")} description={t("hid-forward-permission-help")}
          below={(
            <View class="flex-row flex-wrap gap-2">
              <Button class={touch} testID="hid-permission" label={t("hid-forward-allow")} disabled={action.pending()}
                onPress={() => void run({ kind: "permission" })} />
              <Button class={touch} variant="secondary" label={t("android-notification-permission-open_settings")}
                onPress={() => void action.run(() => AppSettings.open())} />
            </View>
          )}
        />
      </If>
      <If when={props.state.mode === "off" && props.state.networkGranted}>
        <View class="min-w-0 gap-2 px-3 py-3 sm:px-4">
          <Tabs<Role> size={props.android ? "lg" : "md"} value={role()}
            options={[{ value: "host", label: t("hid-forward-host") }, { value: "relay", label: t("hid-forward-relay") }]}
            onChange={(event) => {
              if (event.value === "host") stopBrowsing();
              role.set(event.value);
              action.clearError();
            }}
          />
          <Text class="text-(length:--type-sm) leading-relaxed text-muted-foreground">{t(role() === "host" ? "hid-forward-host-help" : "hid-forward-relay-help")}</Text>
        </View>
        <SettingsField label={t("hid-forward-name")}>
          <Input testID="hid-name" accessibilityLabel={t("hid-forward-name")} class={`w-full sm:w-52 ${touch}`}
            maxLength={32} value={name() ?? props.state.name} autoComplete="off" onChange={(e) => name.set(e.value)} />
        </SettingsField>
        <If when={role() === "host"} else={(
          <>
            <SettingsField label={t("hid-forward-target")} below={(
              <View class="gap-2">
                <Input testID="hid-target" accessibilityLabel={t("hid-forward-target")} class={`w-full ${touch}`}
                  placeholder="192.168.1.20:21120" keyboardType="url" autoComplete="off" autoCapitalize="none"
                  value={currentTarget()} masked={currentTarget().trim().startsWith("dhid://")}
                  onChange={(e) => target.set(e.value)} onSubmit={(e) => connect(e.text)} />
                <View class="flex-row flex-wrap gap-2">
                  <Button testID="hid-connect" class={touch} label={t("settings-serial-connect")}
                    disabled={action.pending() || !currentName() || !currentTarget().trim()} onPress={() => connect(currentTarget())} />
                  <Button testID="hid-browse" class={touch} variant="secondary"
                    label={t(props.state.browsing ? "settings-profiles-cancel" : "hid-forward-search")}
                    disabled={action.pending()} onPress={() => void run({ kind: "browse", enabled: !props.state.browsing })} />
                </View>
                <If when={props.state.browsing && !props.state.discovered.length && !props.state.discoveryError}>
                  <Text class="text-(length:--type-xs) text-muted-foreground">{t("hid-forward-searching")}</Text>
                </If>
              </View>
            )} />
            <Each of={props.state.discovered} key={(peer) => peer.fingerprint}>
              {(peer) => (
                <SettingsField label={peer().name} description={peer().address}>
                  <Button class={touch} variant="secondary" label={t("settings-serial-connect")} testID={`hid-discovered-${peer().fingerprint}`}
                    accessibilityLabel={`${t("settings-serial-connect")} ${peer().name} ${peer().address}`}
                    disabled={action.pending() || !currentName()} onPress={() => connect(peer().address)} />
                </SettingsField>
              )}
            </Each>
          </>
        )}>
          <SettingsField label={t("hid-forward-port")}>
            <View class="flex-row flex-wrap gap-2">
              <Input testID="hid-port" class={`w-24 ${touch}`} keyboardType="number-pad" autoComplete="off"
                accessibilityLabel={t("hid-forward-port")} value={currentPort()} maxLength={5} onChange={(e) => port.set(e.value)} />
              <Button class={touch} testID="hid-listen" label={t("settings-continuous_calibration-recorder-start")}
                disabled={action.pending() || !currentName() || !validPort()}
                onPress={() => {
                  setAddress(undefined);
                  void run({ kind: "host", name: currentName(), port: Number(currentPort()) });
                }} />
            </View>
          </SettingsField>
          <If when={!validPort()}><SettingsError message={t("hid-forward-port-error")} /></If>
        </If>
      </If>

      <If when={props.state.mode !== "off"}>
        <SettingsField label={props.state.name} description={props.state.mode === "host" ? `UDP ${props.state.port}` : props.state.target}
          details={<Badge status={props.state.connected ? "ok" : "info"} label={statusLabel()} />}>
          <Button class={touch} testID="hid-stop" label={t("settings-maintenance-bindings-stop")} variant="secondary"
            disabled={action.pending()} onPress={() => {
              setAddress(undefined);
              void run({ kind: "disable" });
            }} />
        </SettingsField>
      </If>
      <Each of={props.state.pending} key={(request) => request.id}>
        {(request) => (
          <SettingsField label={request().name} description={t("hid-forward-verify")} below={(
            <View class="gap-2">
              <Text testID="hid-sas" class="font-mono text-(length:--type-xl) font-semibold text-foreground">{request().sas}</Text>
              <If when={!request().confirmed} else={<Text class="text-muted-foreground">{t("hid-forward-wait")}</Text>}>
                <View class="flex-row flex-wrap gap-2">
                  <Button class={touch} testID={`hid-approve-${request().id}`} label={t("hid-forward-match")} disabled={action.pending()}
                    onPress={() => void run({ kind: "confirm", id: request().id, approved: true })} />
                  <Button class={touch} testID={`hid-reject-${request().id}`} label={t("hid-forward-reject")} variant="secondary"
                    disabled={action.pending()} onPress={() => void run({ kind: "confirm", id: request().id, approved: false })} />
                </View>
              </If>
            </View>
          )} />
        )}
      </Each>
      <If when={props.state.listening && props.state.networkGranted}>
        <SettingsField label={t("settings-osc-vrchat-network-address")} description={t("hid-forward-link-help")} below={(
          <View class="gap-2">
            <Input class={`w-full ${touch}`} accessibilityLabel={t("settings-osc-vrchat-network-address")} autoComplete="off"
              autoCapitalize="none" testID="hid-address" value={currentAddress()} onChange={(e) => setAddress(e.value)} />
            <If when={props.state.localAddresses.length > 0}>
              <View class="gap-1.5">
                <Text class="text-(length:--type-xs) text-muted-foreground">{t("hid-forward-interfaces")}</Text>
                <View class="flex-row flex-wrap gap-1.5">
                  <Each of={props.state.localAddresses} key={(entry) => entry.address}>
                    {(entry) => (
                      <Button
                        size="sm"
                        variant={currentAddress().trim() === entry().address ? "primary" : "card"}
                        class={`max-w-full ${touch}`}
                        testID={`hid-local-addr-${entry().address}`}
                        label={`${entry().interface} · ${entry().address}`}
                        accessibilityLabel={`${entry().interface} ${entry().address}`}
                        onPress={() => setAddress(entry().address)}
                      />
                    )}
                  </Each>
                </View>
              </View>
            </If>
            <View class="flex-row flex-wrap items-center gap-2">
              <Button class={touch} testID="hid-copy" variant="secondary" label={t("hid-forward-copy")}
                disabled={action.pending() || !currentAddress().trim()} onPress={copyLink} />
              <If when={props.state.pairingAvailable}>
                <Button class={touch} testID="hid-cancel-link" variant="ghost" label={t("hid-forward-cancel-link")}
                  disabled={action.pending()} onPress={() => void run({ kind: "cancelLink" })} />
              </If>
            </View>
            <If when={props.state.pairingAvailable && link()}>
              <If when={link() === "copied"} else={(
                <Input readonly selectTextOnFocus class={`w-full ${touch}`} accessibilityLabel={t("hid-forward-copy")} value={link()} />
              )}>
                <Text accessibilityLiveRegion="polite" class="text-(length:--type-xs) text-muted-foreground">{t("settings-about-licenses-copied")}</Text>
              </If>
            </If>
          </View>
        )} />
      </If>
      <If when={props.state.mode === "host" || (props.state.mode === "off" && props.state.networkGranted && role() === "host")}>
        <SettingsField label={t("hid-forward-redundancy-mode")} description={t("hid-forward-redundancy-mode-help")}>
          <Select
            testID="hid-redundancy"
            size={props.android ? "lg" : "md"}
            class="w-full sm:w-48"
            accessibilityLabel={t("hid-forward-redundancy-mode")}
            value={props.state.redundancy}
            items={redundancyOptions()}
            disabled={action.pending()}
            onChange={(e) => {
              const mode = e.value as HidRedundancyPolicy | null;
              if (mode && mode !== props.state.redundancy) {
                void run({ kind: "redundancy", mode });
              }
            }}
          />
        </SettingsField>
      </If>
      <If when={props.android && (props.state.mode !== "off" || props.state.networkGranted)}>
        <SettingsField
          label={t("hid-forward-battery")}
          description={t(props.state.batteryUnrestricted ? "hid-forward-battery-unrestricted-help" : "hid-forward-battery-restricted-help")}
          details={(
            <Badge
              testID="hid-battery-status"
              status={props.state.batteryUnrestricted ? "ok" : "warning"}
              label={t(props.state.batteryUnrestricted ? "hid-forward-battery-unrestricted" : "hid-forward-battery-restricted")}
            />
          )}
        >
          <If when={!props.state.batteryUnrestricted}>
            <Button
              class={touch}
              testID="hid-battery-opt"
              variant="secondary"
              label={t("hid-forward-battery-allow")}
              disabled={action.pending()}
              onPress={() => void run({ kind: "batteryOptimization" })}
            />
          </If>
        </SettingsField>
      </If>
      <If when={props.android && props.state.mode !== "off" && !props.state.serviceRunning}>
        <View class="min-w-0 px-3 py-2"><SettingsError message={t("hid-forward-service-inactive")} /></View>
      </If>
      <If when={props.android && (props.state.mode === "relay" || (props.state.mode === "off" && role() === "relay"))}>
        <SettingsField inlineControl label={t("hid-forward-awake")} description={t("hid-forward-awake-help")}>
          <Switch class={touch} testID="hid-keep-awake" accessibilityLabel={t("hid-forward-awake")} checked={props.state.keepAwake}
            disabled={action.pending()} onChange={(e) => void run({ kind: "keepAwake", enabled: e.checked })} />
        </SettingsField>
      </If>
      <Each of={props.state.devices} key={(d) => `${d.fingerprint}/${d.generation}`}>
        {(d) => <SettingsField label={d().product || d().dongleId || "USB HID"} below={(
          <RemoteHidLink device={d()} t={t} detailed relay={props.state.mode === "relay"} />
        )} />}
      </Each>
      <If when={error()}>
        <View class="min-w-0 px-3 py-2"><SettingsError message={error()} /></View>
      </If>
      <If when={props.state.peers.length > 0}>
        <Text class="px-3 pt-3 text-(length:--type-sm) font-semibold text-foreground sm:px-4">{t("hid-forward-trusted")}</Text>
        <Each of={props.state.peers} key={(peer) => peer.fingerprint}>
          {(peer) => (
            <SettingsField label={peer().name} description={peer().fingerprint}>
              <Button class={touch} variant="ghost" label={t("dongle-settings-forget_tracker")}
                accessibilityLabel={t("hid-forward-forget", { name: peer().name })} testID={`hid-forget-${peer().fingerprint}`}
                disabled={action.pending()} onPress={() => forget(peer())} />
            </SettingsField>
          )}
        </Each>
      </If>
    </SettingsGroup>
  );
}
