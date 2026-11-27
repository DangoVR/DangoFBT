import { cleanup, computed, Scroll, signal, Text, View, type InputRef } from "nsh";
import { TrackerStatusBadge } from "../../components";
import type { AppRouter, EngineStore, TrackerSummary } from "../../store";
import { Badge, Button, Card, CardContent, CardDescription, CardHeader, CardTitle, Input, Progress } from "../../ui";

export interface WifiCredentials {
  readonly ssid: string;
  readonly password: string;
}

/** Owns the USB session. Resolve after the tracker reaches the server, or reject with a provisioning error code. */
export type WifiProvisioner = (credentials: WifiCredentials, session: {
  readonly signal: AbortSignal;
  readonly report: (phase: WifiProvisioningPhase) => void;
}) => Promise<void>;

export type WifiProvisioningPhase = "serial_init" | "obtaining_mac_address" | "provisioning" | "connecting" | "looking_for_server";
export type WifiProvisioningError = "connection_error" | "could_not_find_server" | "no_serial_log" | "no_serial_device_found";

type ProvisioningState = { kind: "idle" } | { kind: "pending"; phase: WifiProvisioningPhase }
  | { kind: "done" } | { kind: "error"; code: WifiProvisioningError | null };

function provisioningError(error: unknown): WifiProvisioningError | null {
  if (typeof error !== "object" || error === null || !("code" in error)) return null;
  switch (error.code) {
    case "connection_error": case "could_not_find_server": case "no_serial_log": case "no_serial_device_found": return error.code;
    default: return null;
  }
}

function udpAddress(tracker: TrackerSummary): string | undefined {
  const identity = tracker.identity;
  if (identity.kind === "Persistent" && identity.hardwareId.kind === "Udp") return identity.hardwareId.deviceMacOrHost;
}

/** Accepts a manual 2.4 GHz SSID and optional WPA2 password, and shows native USB progress. */
export function WifiProvisioningStep(props: { store: EngineStore; router: AppRouter; provisionWifi?: WifiProvisioner }) {
  const ssid = signal("");
  const password = signal("");
  const state = signal<ProvisioningState>({ kind: "idle" });
  const t = (key: string) => props.store.t(key);
  const trackerKeys = computed(() => props.store.trackerKeys().filter((key) => {
    const row = props.store.tracker(key);
    return row && row.status.kind !== "Disconnected" && udpAddress(row) !== undefined;
  }));
  const passwordValid = computed(() => !password() || new TextEncoder().encode(password()).length >= 8);
  const pending = () => state().kind === "pending";
  let passwordField!: InputRef;
  let controller: AbortController | undefined;
  cleanup(() => controller?.abort());

  const editCredentials = (field: "ssid" | "password", value: string) => {
    if (pending()) return;
    (field === "ssid" ? ssid : password).set(value);
    if (state().kind !== "idle") state.set({ kind: "idle" });
  };

  const submit = async () => {
    const provision = props.provisionWifi;
    if (!provision || !ssid() || !passwordValid() || pending()) return;
    const request = new AbortController();
    controller = request;
    state.set({ kind: "pending", phase: "serial_init" });
    try {
      await provision({ ssid: ssid(), password: password() }, {
        signal: request.signal,
        report: (phase) => { if (!request.signal.aborted && controller === request) state.set({ kind: "pending", phase }); },
      });
      if (!request.signal.aborted) state.set({ kind: "done" });
    } catch (error) {
      if (!request.signal.aborted) state.set({ kind: "error", code: provisioningError(error) });
    } finally {
      if (controller === request) controller = undefined;
    }
  };

  const statusLabel = () => {
    if (!props.provisionWifi) return "USB Wi-Fi provisioning is unavailable in this session.";
    const current = state();
    switch (current.kind) {
      case "idle": return t("onboarding-connect_tracker-waiting_first_desc");
      case "done": return t("onboarding-connect_tracker-connection_status-done");
      case "pending": return t(`onboarding-connect_tracker-connection_status-${current.phase}`);
      case "error": return current.code ? t(`onboarding-connect_tracker-connection_status-${current.code}`)
        : "Could not configure the tracker over USB.";
    }
  };
  const errorHelp = () => {
    const current = state();
    if (current.kind !== "error") return null;
    if (current.code === "connection_error" || current.code === "could_not_find_server") {
      return t(`onboarding-connect_tracker-${current.code}-desc`);
    }
    return t("onboarding-connect_serial-error-modal-no_serial_log-desc");
  };

  return (
    <Scroll class="flex-1 min-h-0">
      <View class={props.router.breakpoints().compactShell ? "gap-4 p-4" : "flex-row gap-4 p-4"}>
        <Card class="flex-1 min-w-0">
          <CardHeader>
            <CardTitle>{t("onboarding-connect_tracker-title")}</CardTitle>
            <CardDescription>{t("onboarding-wifi_creds-description-v2")}</CardDescription>
          </CardHeader>
          <CardContent>
            <Text class="text-foreground font-medium">{t("onboarding-wifi_creds-ssid-label")}</Text>
            <Input
              accessibilityLabel={t("onboarding-wifi_creds-ssid-label")}
              placeholder={t("onboarding-wifi_creds-ssid.placeholder")}
              value={ssid()}
              onChange={(event) => editCredentials("ssid", event.value)}
              autoCapitalize="none"
              returnKeyType="next"
              onSubmit={() => passwordField?.focus()}
              disabled={pending() || !props.provisionWifi}
            />
            <Text class="text-muted-foreground">{t("onboarding-wifi_creds-network_band_tip")}</Text>
            <Text class="text-foreground font-medium">{t("onboarding-wifi_creds-password.label")}</Text>
            <Input
              ref={passwordField}
              accessibilityLabel={t("onboarding-wifi_creds-password.label")}
              placeholder={t("onboarding-wifi_creds-password.placeholder")}
              value={password()}
              onChange={(event) => editCredentials("password", event.value)}
              masked
              autoCapitalize="none"
              returnKeyType="done"
              onSubmit={submit}
              disabled={pending() || !props.provisionWifi}
            />
            <If when={!passwordValid()}>
              <Text class="text-destructive">Enter at least 8 bytes, or leave the password empty for an open network.</Text>
            </If>
            <Button
              variant="primary"
              icon="wifi"
              label={t(state().kind === "error" ? "onboarding-wifi_creds-retry" : "onboarding-wifi_creds-submit")}
              class="self-start"
              busy={pending()}
              disabled={!props.provisionWifi || !ssid() || !passwordValid()}
              onPress={submit}
            />
          </CardContent>
        </Card>
        <Card class="flex-1 min-w-0">
          <CardHeader>
            <CardTitle>{props.store.t("onboarding-connect_tracker-connected_trackers", { amount: trackerKeys().length })}</CardTitle>
            <CardDescription accessibilityLiveRegion="polite" class={state().kind === "error" ? "text-destructive" : undefined}>{statusLabel()}</CardDescription>
          </CardHeader>
          <If when={pending()}><Progress indeterminate accessibilityLabel={statusLabel()} /></If>
          <If when={state().kind === "done"}><Badge status="ok" label={statusLabel()} /></If>
          <If when={errorHelp()}>{(help) => <Text class="text-destructive">{help()}</Text>}</If>
          <Each of={trackerKeys()}>
            {(key) => (
              <If when={props.store.tracker(key())}>
                {(tracker) => (
                  <View class="flex-row flex-wrap items-center justify-between gap-2">
                    <Text class="text-foreground">{props.store.t("onboarding-connect_tracker-tracker_mac_name", {
                      suffix: udpAddress(tracker())?.slice(-5) ?? key(),
                    })}</Text>
                    <TrackerStatusBadge tracker={tracker()} t={props.store.t} showTelemetry={false} />
                  </View>
                )}
              </If>
            )}
          </Each>
          <Button variant="ghost" icon="activity" label={t("settings-sidebar-serial")} class="self-start" onPress={() => props.router.navigate("/settings/serial")} />
        </Card>
      </View>
    </Scroll>
  );
}
