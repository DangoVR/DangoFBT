import { RemoteHidLink } from "../../components/RemoteHidLink";
import { remoteReceiver } from "../../store/hidForward";
import { computed, ErrorBoundary, Scroll, signal, Text, View } from "nsh";
import { TrackerStatusBadge } from "../../components";
import type { DateFormatPreference } from "../../lib/dateFormat";
import type { SerialPort } from "../settings";
import { donglePluginPanels, type PluginDongleContext } from "../../lib/plugins";
import { trackerRoute, type AppRouter, type DeviceFirmware, type EngineStore, type Stop, type TrackerKey, type Translate } from "../../store";
import { FirmwareDetails, HardwareHeader } from "./FirmwareDetails";
import { Badge, Button, Card, CardDescription, CardTitle, Input } from "../../ui";
import { detailAction, DetailMetric, measurement, observeDetail, percentage, trackerDisplayName, type DetailWindow, type DiagnosticSlot, type DiagnosticSlotProps } from "./detailState";

export interface PairedTracker {
  /** Receiver link identity, stable even when the tracker is not in the live registry. */
  readonly id: string;
  readonly key?: TrackerKey;
  readonly name?: string;
  readonly rssiDbm?: number;
  /** Link loss ratio (0–1). */
  readonly packetLoss?: number;
}

export interface DongleDetailSnapshot extends DeviceFirmware {
  readonly displayName?: string;
  readonly customName?: string | null;
  readonly manufacturer?: string;
  readonly model?: string;
  readonly board?: string;
  readonly hardwareRevision?: string;
  readonly pairedTrackers?: readonly PairedTracker[];
  readonly rssiDbm?: number;
  /** Receiver-wide loss ratio (0–1), measured by the native receiver feed. */
  readonly packetLoss?: number;
  readonly packetsLost?: number;
  readonly packetsReceived?: number;
}

/** Native receiver capabilities that are not part of the overview stream. */
export interface DongleDetailSource<T> {
  onDetails?: (id: string, publish: (snapshot: DongleDetailSnapshot) => void) => Stop;
  refreshFirmware?: (id: string) => void;
  onTelemetry?: (id: string, windowSec: DetailWindow | (() => DetailWindow), publish: (frame: T) => void) => Stop;
  /** Null restores the default receiver name. */
  rename?: (id: string, name: string | null) => Promise<void>;
}

export interface DongleDetailPageProps<T> {
  id: string;
  store: EngineStore;
  router: AppRouter;
  source?: DongleDetailSource<T>;
  charts: DiagnosticSlot<T>;
  dateFormat?: () => DateFormatPreference | undefined;
  findSerialPort?: (dongleId: string) => SerialPort | null;
  onOpenSerialConsole?: (portId: string) => void;
}

const NO_TRACKERS: readonly PairedTracker[] = [];

function sameDonglePluginContext(a: PluginDongleContext | null, b: PluginDongleContext | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.id === b.id
    && a.connected === b.connected
    && a.manufacturer === b.manufacturer
    && a.model === b.model
    && a.board === b.board;
}

/** Visits a receiver by its serial or host-supplied fallback identity. */
export function DongleDetailPage<T>(props: DongleDetailPageProps<T>) {
  return (
    <Each of={[props.id]}>
      {(id) => (
        <DongleDetails
          id={id()}
          store={props.store}
          router={props.router}
          source={props.source}
          charts={props.charts}
          dateFormat={props.dateFormat}
          findSerialPort={props.findSerialPort}
          onOpenSerialConsole={props.onOpenSerialConsole}
        />
      )}
    </Each>
  );
}

function DongleDetails<T>(props: DongleDetailPageProps<T>) {
  const dongle = computed(() => props.store.dongles().find((row) => row.id === props.id));
  const present = computed(() => dongle() !== undefined);
  const target = computed(() => present() ? { source: props.source, id: props.id } : undefined);
  const details = observeDetail(target, ({ source, id }, publish: (snapshot: DongleDetailSnapshot) => void) =>
    source?.onDetails?.(id, publish));
  const windowSec = signal<DetailWindow>(30);
  const telemetry = observeDetail(target, ({ source, id }, publish: (frame: T) => void) =>
    source?.onTelemetry?.(id, windowSec, publish));
  const action = detailAction();
  const draft = signal<string | null>(null);
  const currentName = () => details.value()?.customName ?? "";
  const renameReady = () => details.value() !== null && props.source?.rename !== undefined;
  const matchedSerialPort = computed<SerialPort | null>(() => {
    const entry = dongle();
    if (!entry?.connected || !props.findSerialPort || !props.onOpenSerialConsole) return null;
    try {
      return props.findSerialPort(entry.id);
    } catch {
      return null;
    }
  });
  const t: Translate = (key, args) => props.store.t(key, args);
  const Scopes = (scopeProps: DiagnosticSlotProps<T>) => props.charts(scopeProps);
  const pluginContext = computed<PluginDongleContext | null>(() => {
    const entry = dongle();
    if (!entry) return null;
    const info = details.value();
    return {
      id: entry.id,
      connected: entry.connected,
      manufacturer: info?.manufacturer,
      model: info?.model,
      board: info?.board,
    };
  }, { equals: sameDonglePluginContext });
  const matchedPluginPanels = computed(() => {
    const ctx = pluginContext();
    if (!ctx) return [];
    return donglePluginPanels().filter((panel) => {
      if (!panel.matches) return true;
      try {
        return panel.matches(ctx);
      } catch {
        return false;
      }
    });
  });

  const rename = (submitted?: string) => {
    const source = props.source;
    const commitName = source?.rename;
    const name = (submitted ?? draft() ?? currentName()).trim();
    if (!commitName || !renameReady() || name === currentName()) return;
    void action.run(t("dongle-detail-rename_error"), async (isMounted) => {
      await commitName.call(source, props.id, name || null);
      if (isMounted()) draft.set(null);
    });
  };

  return (
    <Scroll class="min-h-0 flex-1" testID="dongle-detail">
      <View class="gap-4 p-4">
        <Button class="self-start" variant="ghost" label={t("dongle-settings-back")} onPress={() => props.router.navigate("/")} />
        <If when={dongle()} else={<Text class="text-muted-foreground">{t("dongle-detail-unavailable")}</Text>}>
          {(entry) => (
            <>
              <View class="flex-row flex-wrap items-center justify-between gap-2">
                <Text role="header" class="text-(length:--type-xl) font-semibold text-foreground">
                  {details.value()?.customName || details.value()?.displayName || t("dongle-settings-title")}
                </Text>
                <View class="flex-row flex-wrap items-center gap-2">
                  <If when={matchedSerialPort()}>
                    {(port) => (
                      <Button
                        testID="dongle-open-serial"
                        size="sm"
                        variant="secondary"
                        icon="usb"
                        label={t("dongle-detail-open_serial_console", { port: port().id })}
                        onPress={() => props.onOpenSerialConsole?.(port().id)}
                      />
                    )}
                  </If>
                  <Badge
                    status={entry().connected ? "ok" : "disconnected"}
                    label={t(entry().connected ? "dongle-status-connected" : "dongle-status-disconnected")}
                  />
                </View>
              </View>
              <If when={remoteReceiver(props.store.hidForward?.status(), props.id)}>
                {(device) => <RemoteHidLink device={device()} t={t} detailed />}
              </If>
              <View class="grid grid-cols-1 items-start gap-4 lg:grid-cols-2">
                <Card>
                  <CardTitle>{t("dongle-settings-name_section")}</CardTitle>
                  <View class="flex-row flex-wrap items-end gap-2">
                    <Input
                      class="min-w-40 flex-1" value={draft() ?? currentName()}
                      placeholder={details.value()?.displayName ?? t("dongle-settings-name_section")}
                      accessibilityLabel={t("dongle-settings-name_section")}
                      disabled={!renameReady() || action.busy()} autoCorrect={false} autoComplete="off"
                      onChange={(event) => draft.set(event.value)} onSubmit={(event) => rename(event.text)}
                    />
                    <Button
                      label={t("dongle-detail-save_name")} busy={action.busy()}
                      disabled={!renameReady() || (draft() ?? currentName()).trim() === currentName()}
                      onPress={() => rename()}
                    />
                  </View>
                  <If when={!props.source?.rename}>
                    <CardDescription>{t("dongle-detail-rename_unavailable")}</CardDescription>
                  </If>
                  <If when={action.error()}>
                    {(message) => <Text class="text-destructive">{message()}</Text>}
                  </If>
                </Card>
                <Card class="min-w-0" testID="device-hardware">
                  <HardwareHeader
                    t={t} state={props.source?.refreshFirmware ? details.value()?.firmwareQueryState : undefined}
                    onRefresh={() => props.source?.refreshFirmware?.(props.id)}
                  />
                  <View class="grid min-w-0 grid-cols-1 gap-x-3 gap-y-2 sm:grid-cols-2">
                    <DetailMetric label={t("tracker-infos-hardware_identifier")} value={entry().id} />
                    <DetailMetric label={t("tracker-infos-manufacturer")} value={details.value()?.manufacturer} />
                    <DetailMetric label={t("dongle-infos-model")} value={details.value()?.model} />
                    <DetailMetric label={t("tracker-infos-board_type")} value={details.value()?.board} />
                    <DetailMetric label={t("dongle-infos-hardware_revision")} value={details.value()?.hardwareRevision} />
                    <FirmwareDetails device={details.value()} kind="dongle" store={props.store} dateFormat={props.dateFormat} />
                    <DetailMetric label={t("tracker-detail-rssi")} value={measurement(details.value()?.rssiDbm, " dBm")} />
                    <DetailMetric label={t("tracker-infos-packet_loss")} value={percentage(details.value()?.packetLoss, 1)} />
                    <DetailMetric label={t("tracker-infos-packets_lost")} value={details.value()?.packetsLost} />
                    <DetailMetric label={t("tracker-infos-packets_received")} value={details.value()?.packetsReceived} />
                  </View>
                  <If when={details.failed()}><CardDescription>{t("dongle-detail-info_error")}</CardDescription></If>
                </Card>
              </View>
              <Card>
                <View class="flex-row flex-wrap items-center justify-between gap-2">
                  <View class="flex-row items-center gap-2">
                    <CardTitle>{t("dongle-settings-paired_trackers")}</CardTitle>
                    <Text class="text-(length:--type-sm) tabular-nums text-muted-foreground">{entry().pairedCount}</Text>
                  </View>
                  <Button label={t("dongle-settings-pair")} disabled size="sm" />
                </View>
                <If when={details.value()?.pairedTrackers?.length ?? 0} else={
                  <CardDescription>{entry().pairedCount === 0 ? t("dongle-settings-paired_trackers-empty") : t("dongle-detail-paired_unavailable")}</CardDescription>
                }>
                  <Each of={details.value()?.pairedTrackers ?? NO_TRACKERS} key={(row) => row.id}>
                    {(row) => (
                      <PairedTrackerRow row={row()} store={props.store} router={props.router} t={t} />
                    )}
                  </Each>
                </If>
              </Card>
              <If when={matchedPluginPanels().length > 0 && pluginContext() !== null}>
                <View class="gap-3" testID="dongle-plugin-panels">
                  <Each of={matchedPluginPanels()}>
                    {(panel) => (
                      <Card class="gap-2">
                        <CardTitle>{panel().title}</CardTitle>
                        <ErrorBoundary
                          fallback={(error, reset) => (
                            <View class="gap-2">
                              <Text class="text-(length:--type-xs) text-destructive">
                                {t("settings-plugins-panel_error", { error: String(error) })}
                              </Text>
                              <Button
                                size="sm"
                                variant="secondary"
                                class="self-start"
                                label={t("settings-plugins-panel_retry")}
                                onPress={reset}
                              />
                            </View>
                          )}
                        >
                          {() => panel().render(pluginContext()!)}
                        </ErrorBoundary>
                      </Card>
                    )}
                  </Each>
                </View>
              </If>
              <If when={telemetry.failed()}><Text class="text-destructive">{t("dongle-detail-telemetry_error")}</Text></If>
              <Scopes
                frame={telemetry.value()} windowSec={windowSec()} onWindowChange={windowSec.set}
                available={props.source?.onTelemetry !== undefined && !telemetry.failed()} t={t}
              />
            </>
          )}
        </If>
      </View>
    </Scroll>
  );
}

function PairedTrackerRow(props: { row: PairedTracker; store: EngineStore; router: AppRouter; t: Translate }) {
  const tracker = computed(() => {
    const key = props.row.key;
    return key === undefined ? undefined : props.store.tracker(key);
  });
  const name = computed(() => {
    const entry = tracker();
    return props.row.name ?? (entry ? trackerDisplayName(entry, props.t) : props.row.id);
  });
  const rssi = () => props.row.rssiDbm ?? tracker()?.rssiDbm;
  return (
    <View class="flex-row flex-wrap items-center justify-between gap-2 border-t border-border pt-2">
      <View class="min-w-0 flex-1 gap-1">
        <Text class="font-medium text-card-foreground">{name()}</Text>
        <If when={tracker()} else={<Badge status="disconnected" label={props.t("tracker-status-disconnected")} />}>
          {(entry) => <TrackerStatusBadge tracker={entry()} t={props.t} showTelemetry={false} />}
        </If>
        <View class="flex-row flex-wrap gap-2">
          <If when={rssi() != null}>
            <Text class="text-(length:--type-sm) tabular-nums text-muted-foreground">{props.t("tracker-detail-rssi")} {measurement(rssi(), " dBm")}</Text>
          </If>
          <If when={props.row.packetLoss != null}>
            <Text class="text-(length:--type-sm) tabular-nums text-muted-foreground">{props.t("tracker-infos-packet_loss")} {percentage(props.row.packetLoss, 1)}</Text>
          </If>
        </View>
      </View>
      <If when={tracker()}>
        {(entry) => <Button
          size="sm" label={props.t("dongle-detail-tracker_details")} accessibilityLabel={`${props.t("dongle-detail-tracker_details")}: ${name()}`}
          onPress={() => props.router.navigate(trackerRoute(entry().key))}
        />}
      </If>
      <Button size="sm" label={props.t("dongle-settings-forget_tracker")} accessibilityLabel={props.t("dongle-settings-forget_tracker_aria", { name: name() })} disabled />
    </View>
  );
}
