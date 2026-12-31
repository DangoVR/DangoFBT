import { cleanup, computed, effect, signal, Text, View } from "nsh";
import {
  capabilityAvailabilityReasonKey,
  DEFAULT_SLIMENRF_PLUGIN_ID,
  formatActionError,
  typeSmStyle,
  typeXsStyle,
  warningSmStyle,
  type PluginTranslate,
} from "../helpers";
import type {
  ChannelScope,
  DangoFbtPluginUi,
  PluginHostDevices,
  ReceiverAction,
  ReceiverManagementSnapshot,
} from "../host";
import { RssiScanChart } from "./RssiScanChart";

export interface ChannelPanelProps {
  receiver: ReceiverManagementSnapshot;
  devices: Pick<PluginHostDevices, "executeReceiverAction">;
  ui: DangoFbtPluginUi;
  t: PluginTranslate;
  pluginId?: string;
}

type ChannelOperation = "apply" | "clear" | "auto" | "scan" | "recommended";
type ChannelRequest = { channel: number | null };
type ScanReport = { channel: number };

export function ChannelPanel(props: ChannelPanelProps) {
  const {
    AlertDialog,
    Badge,
    Button,
    CardDescription,
    CardTitle,
    Checkbox,
    Collapsible,
    Input,
    Switch,
  } = props.ui;

  const advanced = signal(false);
  const localOnly = signal(false);
  const draft = signal<string | null>(null);
  const submitted = signal<ChannelRequest | null>(null);
  const filled = signal<{ channel: number } | null>(null);
  let mounted = true;
  cleanup(() => { mounted = false; });

  effect(() => {
    if (!filled()) return;
    const timer = setTimeout(() => filled.set(null), 3000);
    cleanup(() => clearTimeout(timer));
  });

  function editDraft(value: string | null) {
    submitted.set(null);
    draft.set(value);
    filled.set(null);
  }

  function fillDraft(channel: number) {
    editDraft(String(channel));
    filled.set({ channel });
  }

  const pending = signal<ChannelOperation | null>(null);
  const error = signal<string | null>(null);
  const caps = () => props.receiver.capabilities;
  const state = () => props.receiver.channel;
  const scan = () => props.receiver.rssiScan;
  const range = computed(() => {
    const channel = caps().channel;
    if (channel === "none") return null;
    return "coordinatedAll" in channel ? channel.coordinatedAll : channel.localOnly;
  });
  const coordinated = () => {
    const channel = caps().channel;
    return channel !== "none" && "coordinatedAll" in channel;
  };
  const scope = (): ChannelScope => (coordinated() && !localOnly() ? "coordinatedAll" : "local");
  const scanning = () => {
    const value = scan();
    return value !== "idle" && "scanning" in value;
  };
  const disabled = () => !props.receiver.online || pending() !== null || scanning();
  const complete = computed(() => {
    const value = scan();
    return caps().rssiScan === "available" && value !== "idle" && "complete" in value
      ? value.complete
      : null;
  });
  const configuredChannel = () => state().currentChannel;
  const scanReport = computed<ScanReport | null>((previous) => {
    const channel = complete()?.currentChannel;
    if (channel == null) return null;
    return previous?.channel === channel ? previous : { channel };
  });
  const previousScan = signal<{ report: ScanReport; awaitingReport: boolean } | null>(null);
  const obsoleteScan = computed<ScanReport | null>((previous) => {
    const command = previousScan();
    if (!command || command.report !== scanReport()) return null;
    return command.report === previous || !command.awaitingReport || configuredChannel() !== null
      ? command.report
      : null;
  });
  const scannedChannel = () => {
    if (obsoleteScan()) return null;
    const value = scan();
    return value !== "idle" && "scanning" in value
      ? value.scanning.currentChannel
      : scanReport()?.channel ?? null;
  };
  const currentChannel = computed(() => {
    const scanned = scannedChannel();
    return configuredChannel() ?? scanned;
  });
  const confirmed = computed<ChannelRequest | null>((previous) => {
    const request = submitted();
    if (!request || request === previous) return request;
    return configuredChannel() === request.channel ? request : null;
  });
  const requested = () => (submitted() === confirmed() ? undefined : submitted()?.channel);
  const input = () => {
    const request = requested();
    return draft() ?? String((request === undefined ? currentChannel() : request) ?? "");
  };
  const candidate = computed(() => (/^\d+$/.test(input()) ? Number(input()) : null));

  function validationError(channel: number | null) {
    const bounds = range();
    if (!bounds) return null;
    if (channel === null || !Number.isInteger(channel) || channel < bounds.min || channel > bounds.max) {
      return props.t("devices-channel-invalid-range", bounds);
    }
    const value = scan();
    const data = value !== "idle" && "scanning" in value ? value.scanning : complete();
    return data?.excludedChannels.includes(channel)
      ? props.t("devices-channel-invalid-excluded", { channel })
      : null;
  }
  const invalid = computed(() => validationError(candidate()));

  async function send(kind: ChannelOperation, action: ReceiverAction) {
    if (disabled()) return;
    pending.set(kind);
    error.set(null);
    try {
      const devices = props.devices;
      const receiverSerial = props.receiver.serial;
      if (typeof action === "object" && "clearChannel" in action) {
        const label = props.t("devices-channel-clear");
        const choice = await AlertDialog.show({
          title: label,
          description: props.t("devices-channel-clear-warning"),
          actions: [
            { id: "cancel", label: props.t("settings-profiles-cancel"), role: "cancel" },
            { id: "clear", label, role: "destructive" },
          ],
          closeOnEscape: true,
        });
        if (!mounted || choice.action !== "clear") return;
        if (
          devices !== props.devices
          || receiverSerial !== props.receiver.serial
          || !props.receiver.online
          || !range()
          || scope() !== action.clearChannel.scope
          || scanning()
        ) {
          throw new Error("targetChanged");
        }
      }
      const report = scanReport();
      const outcome = await devices.executeReceiverAction(receiverSerial, action, {
        pluginId: props.pluginId ?? DEFAULT_SLIMENRF_PLUGIN_ID,
      });
      if (typeof action === "object" && ("setChannel" in action || "clearChannel" in action)) {
        const awaitingConfirmation = outcome === "accepted" || outcome === "dispatched";
        if (report) {
          previousScan.set({ report, awaitingReport: awaitingConfirmation && "setChannel" in action });
        }
        editDraft(null);
        if (awaitingConfirmation) {
          submitted.set({ channel: "setChannel" in action ? action.setChannel.channel : null });
        }
      }
    } catch (cause) {
      error.set(formatActionError(cause, props.t));
    } finally {
      pending.set(null);
    }
  }

  function apply(kind: "apply" | "recommended", channel: number | null) {
    if (range() && channel !== null && validationError(channel) === null) {
      void send(kind, { setChannel: { scope: scope(), channel } });
    }
  }

  return (
    <View testID="devices-channel-panel" class="min-w-0 gap-3">
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <CardTitle>{props.t("devices-channel-manage")}</CardTitle>
        <If when={currentChannel() !== null}>
          <Badge label={props.t("devices-channel-current", { channel: currentChannel()! })} />
        </If>
      </View>
      <If when={coordinated() || caps().autoChannel === "available"}>
        <Collapsible
          open={advanced()}
          onOpenChange={(event) => advanced.set(event.open)}
          label={props.t("devices-channel-advanced")}
        >
          <If when={coordinated()}>
            <Checkbox
              testID="devices-channel-local"
              class="pointer-coarse:min-h-12"
              label={props.t("devices-channel-local")}
              checked={localOnly()}
              disabled={disabled()}
              onChange={(event) => localOnly.set(event.checked)}
            />
          </If>
          <If when={caps().autoChannel === "available"}>
            <Switch
              testID="devices-channel-auto"
              class="pointer-coarse:min-h-12"
              label={props.t("devices-channel-auto")}
              checked={state().autoChannel === true}
              disabled={disabled()}
              onChange={(event) => void send("auto", { setAutoChannel: { enabled: event.checked } })}
            />
            <CardDescription>{props.t("devices-channel-auto-hint")}</CardDescription>
          </If>
        </Collapsible>
      </If>
      <If when={range()}>
        {(bounds) => (
          <View class="gap-2">
            <Text
              class={scope() === "local" ? undefined : "text-muted-foreground"}
              style={scope() === "local" ? warningSmStyle() : typeSmStyle()}
            >
              {props.t(scope() === "local" ? "devices-channel-local-warning" : "devices-channel-coordinated-hint")}
            </Text>
            <View class="flex-row flex-wrap items-center gap-2">
              <Text class="font-medium text-foreground" style={typeSmStyle()}>
                {props.t("devices-channel-range", bounds())}
              </Text>
              <If when={state().autoChannel === true}>
                <Badge testID="devices-channel-auto-active" status="ok" label={props.t("devices-channel-auto")} />
              </If>
            </View>
            <View class="flex-row flex-wrap items-center gap-2">
              <Input
                testID="devices-channel-input"
                class="w-24 tabular-nums pointer-coarse:min-h-12"
                keyboardType="number-pad"
                accessibilityLabel={props.t("devices-channel-range", bounds())}
                value={input()}
                disabled={disabled()}
                onChange={(event) => editDraft(event.value)}
              />
              <Button
                testID="devices-channel-apply"
                class="pointer-coarse:min-h-12"
                variant={draft() !== null && invalid() === null ? "primary" : "secondary"}
                label={props.t("devices-channel-apply")}
                busy={pending() === "apply"}
                disabled={disabled() || invalid() !== null}
                onPress={() => apply("apply", candidate())}
              />
              <Button
                testID="devices-channel-clear"
                variant="ghost"
                class="pointer-coarse:min-h-12"
                label={props.t("devices-channel-clear")}
                busy={pending() === "clear"}
                disabled={disabled()}
                onPress={() => void send("clear", { clearChannel: { scope: scope() } })}
              />
              <If when={requested() !== undefined && currentChannel() !== null}>
                <Button
                  testID="devices-channel-reset"
                  variant="ghost"
                  class="pointer-coarse:min-h-12"
                  label={props.t("devices-channel-use-current")}
                  disabled={disabled()}
                  onPress={() => editDraft(null)}
                />
              </If>
            </View>
            <If when={draft() !== null ? invalid() : null}>
              {(message) => (
                <Text accessibilityLiveRegion="polite" class="text-destructive" style={typeXsStyle()}>
                  {message()}
                </Text>
              )}
            </If>
            <If when={invalid() === null ? filled() : null}>
              {(hint) => (
                <Text accessibilityLiveRegion="polite" class="text-muted-foreground" style={typeXsStyle()}>
                  {props.t("devices-channel-filled", hint())}
                </Text>
              )}
            </If>
          </View>
        )}
      </If>
      <If when={error()}>{(message) => <Text class="text-destructive">{message()}</Text>}</If>
      <View class="gap-2 border-t border-border pt-3">
        <Text class="font-medium text-foreground">{props.t("devices-scan-title")}</Text>
        <If when={capabilityAvailabilityReasonKey(caps().rssiScan)}>
          {(key) => <Badge status="info" label={props.t(key())} />}
        </If>
        <If when={caps().rssiScan === "available"}>
          <CardDescription>{props.t("devices-scan-warning")}</CardDescription>
          <Button
            testID="devices-scan-start"
            class="self-start pointer-coarse:min-h-12"
            label={props.t("devices-scan-start")}
            busy={pending() === "scan" || scanning()}
            disabled={disabled()}
            onPress={() => void send("scan", "startRssiScan")}
          />
          <RssiScanChart
            scan={scan()}
            currentChannel={currentChannel()}
            ui={props.ui}
            t={props.t}
            disabled={disabled()}
            allowedRange={range()}
            onSelectChannel={(channel) => apply("recommended", channel)}
            onDraftChannel={
              props.receiver.online && (pending() === null || pending() === "scan")
                ? fillDraft
                : undefined
            }
          />
        </If>
      </View>
    </View>
  );
}
