import { cleanup, computed, Scroll, signal, Text, View, type InputRef, type JSX } from "nsh";
import { TrackerStatusBadge } from "../../components";
import type { AppRouter, EngineStore, TrackerSummary } from "../../store";
import { Badge, Button, Card, CardContent, CardDescription, CardHeader, CardTitle, Input, Progress } from "../../ui";

export interface WifiCredentials {
  readonly ssid: string;
  readonly password: string;
}

export interface WifiScanNetwork {
  readonly ssid: string;
  readonly rssi: number;
  readonly authMode: string;
}

export type WifiScanStatus =
  | "idle"
  | "scanning"
  | "results"
  | "failed"
  | "unsupported"
  | "no_serial_device_found"
  | "no_serial_log";

export interface WifiScanResult {
  readonly status: WifiScanStatus;
  readonly networks: readonly WifiScanNetwork[];
  readonly port?: string;
}

export interface WifiPortInfo {
  readonly id: string;
  readonly label: string;
}

export interface WifiPortProgress {
  readonly port: string;
  readonly label?: string;
  readonly mac?: string;
  readonly phase?: WifiProvisioningPhase;
  readonly status: "pending" | "done" | "error";
  readonly error?: WifiProvisioningError | null;
}

/** Owns the USB session. Resolve after the tracker reaches the server, or reject with a provisioning error code. */
export interface WifiProvisioner {
  (credentials: WifiCredentials, session: {
    readonly signal: AbortSignal;
    readonly report: (phase: WifiProvisioningPhase) => void;
    readonly portId?: string;
    readonly reportPort?: (progress: WifiPortProgress) => void;
  }): Promise<void>;
  listEspPorts?: () => readonly WifiPortInfo[];
  scanNetworks?: (session: {
    readonly signal: AbortSignal;
    readonly portId?: string;
    readonly onStatus?: (status: WifiScanStatus) => void;
  }) => Promise<WifiScanResult>;
}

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

/** Accepts a scanned or manual 2.4 GHz SSID and optional WPA2 password, and shows per-port USB progress. */
export function WifiProvisioningStep(props: {
  store: EngineStore;
  router: AppRouter;
  provisionWifi?: WifiProvisioner;
  renderPendingWifi?: () => JSX.Element;
}) {
  const ssid = signal("");
  const password = signal("");
  const state = signal<ProvisioningState>({ kind: "idle" });
  const manualEntry = signal(false);
  const scanStatus = signal<WifiScanStatus>("idle");
  const scannedNetworks = signal<readonly WifiScanNetwork[]>([]);
  const espPorts = signal<readonly WifiPortInfo[]>(props.provisionWifi?.listEspPorts?.() ?? []);
  // `undefined` means Auto: try all discovered ESP ports in order, falling back across occupied/non-tracker ports.
  const selectedPort = signal<string | undefined>(undefined);
  const portProgress = signal<readonly WifiPortProgress[]>([]);

  const t = (key: string) => props.store.t(key);
  const trackerKeys = computed(() => props.store.trackerKeys().filter((key) => {
    const row = props.store.tracker(key);
    return row && row.status.kind !== "Disconnected" && udpAddress(row) !== undefined;
  }));
  const passwordValid = computed(() => !password() || new TextEncoder().encode(password()).length >= 8);
  const pending = () => state().kind === "pending";
  const scanning = () => scanStatus() === "scanning";
  const busy = () => pending() || scanning();
  const canScan = () => Boolean(props.provisionWifi?.scanNetworks);

  let passwordField!: InputRef;
  let controller: AbortController | undefined;
  let scanController: AbortController | undefined;
  cleanup(() => {
    controller?.abort();
    scanController?.abort();
  });

  const refreshPorts = () => {
    const ports = props.provisionWifi?.listEspPorts?.() ?? [];
    const prev = espPorts();
    if (
      prev.length !== ports.length
      || prev.some((item, idx) => item.id !== ports[idx]?.id || item.label !== ports[idx]?.label)
    ) {
      espPorts.set(ports);
    }
    const current = selectedPort();
    if (current && !ports.some((p) => p.id === current)) {
      selectedPort.set(undefined);
    }
  };

  if (props.provisionWifi?.listEspPorts) {
    const portPoll = setInterval(() => {
      if (!busy()) refreshPorts();
    }, 1500);
    cleanup(() => clearInterval(portPoll));
  }

  const editCredentials = (field: "ssid" | "password", value: string) => {
    if (pending()) return;
    (field === "ssid" ? ssid : password).set(value);
    if (state().kind !== "idle") state.set({ kind: "idle" });
  };

  const upsertPortProgress = (entry: WifiPortProgress) => {
    const prev = portProgress();
    const idx = prev.findIndex((item) => item.port === entry.port);
    if (idx === -1) portProgress.set([...prev, entry]);
    else portProgress.set([...prev.slice(0, idx), entry, ...prev.slice(idx + 1)]);
  };

  const runScan = async () => {
    const scanner = props.provisionWifi?.scanNetworks;
    if (!scanner || busy()) return;
    refreshPorts();
    const request = new AbortController();
    scanController = request;
    scanStatus.set("scanning");
    try {
      const result = await scanner({
        signal: request.signal,
        portId: selectedPort(),
        onStatus: (status) => { if (!request.signal.aborted && scanController === request) scanStatus.set(status); },
      });
      if (!request.signal.aborted && scanController === request) {
        scanStatus.set(result.status);
        scannedNetworks.set(result.networks);
        if (result.networks.length > 0) manualEntry.set(false);
      }
    } catch {
      if (!request.signal.aborted && scanController === request) scanStatus.set("failed");
    } finally {
      if (scanController === request) scanController = undefined;
    }
  };

  const submit = async () => {
    const provision = props.provisionWifi;
    if (!provision || !ssid() || !passwordValid() || busy()) return;
    refreshPorts();
    const request = new AbortController();
    controller = request;
    state.set({ kind: "pending", phase: "serial_init" });
    try {
      await provision({ ssid: ssid(), password: password() }, {
        signal: request.signal,
        portId: selectedPort(),
        report: (phase) => { if (!request.signal.aborted && controller === request) state.set({ kind: "pending", phase }); },
        reportPort: (progress) => { if (!request.signal.aborted && controller === request) upsertPortProgress(progress); },
      });
      if (!request.signal.aborted) state.set({ kind: "done" });
    } catch (error) {
      if (!request.signal.aborted) state.set({ kind: "error", code: provisioningError(error) });
    } finally {
      if (controller === request) controller = undefined;
    }
  };

  const statusLabel = () => {
    if (!props.provisionWifi) return t("onboarding-wifi-unavailable");
    const current = state();
    switch (current.kind) {
      case "idle": return t("onboarding-connect_tracker-waiting_first_desc");
      case "done": return t("onboarding-connect_tracker-connection_status-done");
      case "pending": return t(`onboarding-connect_tracker-connection_status-${current.phase}`);
      case "error": return current.code ? t(`onboarding-connect_tracker-connection_status-${current.code}`)
        : t("onboarding-wifi-generic_error");
    }
  };

  const scanStatusLabel = () => {
    switch (scanStatus()) {
      case "idle": return t("onboarding-wifi_creds-scan_idle");
      case "scanning": return t("onboarding-wifi_creds-scanning");
      case "results": return t("onboarding-connect_tracker-scan_results_title");
      case "unsupported": return t("onboarding-wifi_creds-scan_unsupported");
      case "no_serial_device_found": return t("onboarding-wifi_creds-scan_error_no_device");
      case "no_serial_log": return t("onboarding-wifi_creds-scan_error_no_logs");
      case "failed": return t("onboarding-wifi_creds-scan_failed");
    }
  };

  const portStatusLabel = (entry: WifiPortProgress) => {
    if (entry.status === "done") return t("onboarding-connect_tracker-connection_status-done");
    if (entry.status === "error") {
      return entry.error ? t(`onboarding-connect_tracker-connection_status-${entry.error}`) : t("onboarding-wifi-generic_error");
    }
    return entry.phase ? t(`onboarding-connect_tracker-connection_status-${entry.phase}`) : t("onboarding-connect_tracker-connection_status-serial_init");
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
      <If when={props.renderPendingWifi}>
        {(render) => <View class="px-4 pt-4">{render()()}</View>}
      </If>
      <View class={props.router.breakpoints().compactShell ? "gap-4 p-4" : "flex-row gap-4 p-4"}>
        <Card class="flex-1 min-w-0">
          <CardHeader>
            <CardTitle>{t("onboarding-connect_tracker-title")}</CardTitle>
            <CardDescription>{t("onboarding-wifi_creds-description-v2")}</CardDescription>
          </CardHeader>
          <CardContent>
            <If when={espPorts().length > 1}>
              <View class="gap-2">
                <Text class="text-foreground font-medium">{t("onboarding-connect_tracker-usb")}</Text>
                <View class="flex-row flex-wrap gap-2">
                  <Button
                    variant={selectedPort() === undefined ? "primary" : "secondary"}
                    label={t("settings-serial-auto")}
                    disabled={busy()}
                    onPress={() => selectedPort.set(undefined)}
                  />
                  <Each of={espPorts()}>
                    {(port) => (
                      <Button
                        variant={selectedPort() === port().id ? "primary" : "secondary"}
                        label={port().label}
                        disabled={busy()}
                        onPress={() => selectedPort.set(port().id)}
                      />
                    )}
                  </Each>
                </View>
              </View>
            </If>
            <If when={canScan()}>
              <View class="gap-2">
                <View class="flex-row flex-wrap items-center justify-between gap-2">
                  <Text class="text-muted-foreground">{scanStatusLabel()}</Text>
                  <Button
                    variant="secondary"
                    icon="wifi"
                    label={t("onboarding-wifi_creds-rescan")}
                    busy={scanning()}
                    disabled={busy()}
                    onPress={runScan}
                  />
                </View>
                <If when={scanning()}><Progress indeterminate accessibilityLabel={t("onboarding-wifi_creds-scanning")} /></If>
                <If when={!manualEntry() && scannedNetworks().length > 0}>
                  <View class="gap-1">
                    <Each of={scannedNetworks()}>
                      {(network) => (
                        <Button
                          variant={ssid() === network().ssid ? "primary" : "secondary"}
                          label={`${network().ssid} (${network().rssi} dBm · ${network().authMode})`}
                          disabled={busy()}
                          onPress={() => {
                            editCredentials("ssid", network().ssid);
                            if (network().authMode === "OPEN") editCredentials("password", "");
                            else passwordField?.focus();
                          }}
                        />
                      )}
                    </Each>
                    <Button
                      variant="ghost"
                      label={t("onboarding-wifi_creds-enter_manually")}
                      class="self-start"
                      disabled={busy()}
                      onPress={() => manualEntry.set(true)}
                    />
                  </View>
                </If>
                <If when={manualEntry() && scannedNetworks().length > 0}>
                  <Button
                    variant="ghost"
                    label={t("onboarding-wifi_creds-use_scanned")}
                    class="self-start"
                    disabled={busy()}
                    onPress={() => manualEntry.set(false)}
                  />
                </If>
              </View>
            </If>
            <If when={manualEntry() || scannedNetworks().length === 0}>
              <Text class="text-foreground font-medium">{t("onboarding-wifi_creds-ssid-label")}</Text>
              <Input
                accessibilityLabel={t("onboarding-wifi_creds-ssid-label")}
                placeholder={t("onboarding-wifi_creds-ssid.placeholder")}
                value={ssid()}
                onChange={(event) => editCredentials("ssid", event.value)}
                autoCapitalize="none"
                returnKeyType="next"
                onSubmit={() => passwordField?.focus()}
                disabled={busy() || !props.provisionWifi}
              />
            </If>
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
              disabled={busy() || !props.provisionWifi}
            />
            <If when={!passwordValid()}>
              <Text class="text-destructive">{t("onboarding-wifi-password_min")}</Text>
            </If>
            <Button
              variant="primary"
              icon="wifi"
              label={t(state().kind === "error" ? "onboarding-wifi_creds-retry" : "onboarding-wifi_creds-submit")}
              class="self-start"
              busy={pending()}
              disabled={!props.provisionWifi || !ssid() || !passwordValid() || scanning()}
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
          <If when={portProgress().length > 0}>
            <View class="gap-2">
              <Text class="text-foreground font-medium">{props.store.t("onboarding-connect_tracker-setting_up", { amount: portProgress().length })}</Text>
              <Each of={portProgress()}>
                {(entry) => (
                  <View class="flex-row flex-wrap items-center justify-between gap-2">
                    <Text class="text-foreground">
                      {entry().mac
                        ? props.store.t("onboarding-connect_tracker-tracker_mac_name", { suffix: entry().mac!.slice(-5) })
                        : props.store.t("onboarding-connect_tracker-tracker_port_name", { port: entry().port })}
                    </Text>
                    <Badge
                      status={entry().status === "done" ? "ok" : entry().status === "error" ? "error" : "info"}
                      label={portStatusLabel(entry())}
                    />
                  </View>
                )}
              </Each>
            </View>
          </If>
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
