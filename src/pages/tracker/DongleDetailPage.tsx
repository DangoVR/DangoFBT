import { RemoteHidLink } from "../../components/RemoteHidLink";
import { remoteReceiver } from "../../store/hidForward";
import { cleanup, computed, effect, ErrorBoundary, linkedSignal, Scroll, signal, Text, untracked, View } from "nsh";
import { TrackerStatusBadge } from "../../components";
import type { DateFormatPreference } from "../../lib/dateFormat";
import { getPlatformCapabilities } from "../../lib/platformCapabilities";
import type { SerialPort } from "../settings";
import {
  donglePluginPanels,
  executePluginMenuAction,
  receiverMenuPluginActions,
  SLIMENRF_EXTENSION_ID,
  summarizeReceiverCapabilities,
  summarizeTrackerCapabilities,
  trackerMenuPluginActions,
  type PluginDongleContext,
  type PluginReceiverCapabilitiesSummary,
  type PluginReceiverMenuAction,
  type PluginTrackerContext,
  type PluginTrackerMenuAction,
} from "../../lib/plugins";
import { confirmReceiverPowerAction } from "../../lib/receiverCommands";
import { createPersistentTrackerVelocity, trackerGlowStyle } from "../../lib/trackerVelocity";
import { persistentTrackerId, trackerRoute, type AppRouter, type DeviceFirmware, type DeviceMetadata, type EngineStore, type Stop, type TrackerKey, type Translate } from "../../store";
import type { DeviceManagementController, FrozenTrackerTarget, ReceiverManagementSnapshot, TrackerManagementSnapshot } from "../../store/deviceManagement";
import {
  canStartPairing, formatActionError, PairingDialog,
  sameTarget, supportsWirelessCommand, wirelessCommandTarget,
} from "../devices";
import { FirmwareDetails, HardwareHeader } from "./FirmwareDetails";
import { AlertDialog, Badge, Button, Card, CardDescription, CardTitle, Collapsible, Icon, IconButton, Input, isIconName, Popover, Tooltip } from "../../ui";
import { trackerGlowMotion } from "../../ui/styles";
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
  deviceMgmt?: DeviceManagementController;
  metadata?: DeviceMetadata;
  onOpenFirmware?: (targetId?: string) => void;
}

const NO_TRACKERS: readonly PairedTracker[] = [];
const touch = "pointer-coarse:min-h-12";
const touchIcon = "pointer-coarse:min-h-12 pointer-coarse:min-w-12";
const menuItem = `w-full justify-start ${touch}`;
const maintenance = [
  { action: "reboot", icon: "rotate-ccw", tone: "warning-text" },
  { action: "enterDfu", icon: "usb", tone: "warning-text" },
  { action: "relayDiagnostics", icon: "activity", tone: "foreground" },
  { action: "clearAllPairings", icon: "trash", tone: "destructive" },
] as const;
const commands = {
  identify: { id: "identify", icon: "zap", tone: undefined },
  enterWomSleep: { id: "sleep", icon: "moon", tone: "warning-text" },
  shutdown: { id: "shutdown", icon: "power", tone: "destructive" },
} as const;
type Maintenance = typeof maintenance[number]["action"];
type Command = keyof typeof commands;
const labels = {
  reboot: "devices-reboot",
  enterDfu: "devices-update-mode",
  relayDiagnostics: "devices-relay-diagnostics",
  clearAllPairings: "devices-clear-all",
  identify: "devices-identify",
  enterWomSleep: "devices-sleep",
  shutdown: "devices-shutdown",
};

function isSlimeNrfFamily(family: ReceiverManagementSnapshot["capabilities"]["family"]): boolean {
  return family === "slimeNrfCustom"
    || family === "slimeNrfV3"
    || family === "slimeNrfLegacy"
    || family === "slimeNrfUsbDirect";
}

interface PairedRow extends PairedTracker {
  managed?: TrackerManagementSnapshot;
}

function matchesReceiver(rx: ReceiverManagementSnapshot, id: string | null | undefined) {
  return id == null || id === rx.serial || (!!rx.dongleId && id === rx.dongleId);
}

function pairedRows(
  store: EngineStore, rx: ReceiverManagementSnapshot, details: readonly PairedTracker[], trackers: readonly TrackerManagementSnapshot[],
): readonly PairedRow[] {
  const rows = new Map<string, PairedRow>();
  for (const tracker of trackers) {
    const link = tracker.capabilities.link;
    if (link === "external" || !("wirelessViaReceiver" in link) || link.wirelessViaReceiver.receiverSerial !== rx.serial) continue;
    rows.set(tracker.persistentId, { id: tracker.persistentId, managed: tracker });
  }
  if (!rows.size) return details;
  for (const row of details) {
    const entry = row.key && store.tracker(row.key);
    if (!matchesReceiver(rx, entry?.dongleId)) continue;
    const id = rows.has(row.id) ? row.id : (entry && persistentTrackerId(entry)) ?? row.id;
    const managed = rows.get(id)?.managed;
    rows.set(id, managed ? { ...row, id, key: undefined, managed } : row);
  }
  for (const entry of store.trackersByKey().values()) {
    if (!matchesReceiver(rx, entry.dongleId)) continue;
    const id = persistentTrackerId(entry);
    if (!id) continue;
    const row = rows.get(id);
    if (row?.managed) rows.set(id, { ...row, key: entry.key });
  }
  return Array.from(rows.values());
}

function signalStrength(t: Translate, dbm: number | null | undefined) {
  const value = measurement(dbm, "");
  return value === null ? null : t("devices-rssi-value", { value });
}

function commandTarget(store: EngineStore, rx: ReceiverManagementSnapshot | undefined, row: PairedRow, action: Command) {
  return wirelessCommandTarget(rx, row.managed, row.key && store.tracker(row.key), action);
}

function pairedName(store: EngineStore, row: PairedRow, t: Translate) {
  const entry = row.key && store.tracker(row.key);
  return row.name ?? (entry ? trackerDisplayName(entry, t) : row.id);
}

type DongleMetaEntry = DeviceMetadata["dongles"][string];

function mergeDongleMetadata(
  primary: DongleMetaEntry | undefined,
  secondary: DongleMetaEntry | undefined,
): DongleMetaEntry | undefined {
  if (!primary) return secondary;
  if (!secondary) return primary;
  const merged: Record<string, unknown> = { ...secondary };
  for (const [key, value] of Object.entries(primary)) {
    if (value == null) continue;
    if ((key === "board" || key === "model") && typeof value === "string" && !value.trim()) continue;
    merged[key] = value;
  }
  return merged as DongleMetaEntry;
}

function sameReceiverCaps(
  a: PluginReceiverCapabilitiesSummary | undefined,
  b: PluginReceiverCapabilitiesSummary | undefined,
): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.family === b.family
    && a.remoteForwarded === b.remoteForwarded
    && a.pairing === b.pairing
    && a.channelControl === b.channelControl
    && a.rssiScan === b.rssiScan
    && a.firmwareUpdate === b.firmwareUpdate;
}

function sameDonglePluginContext(a: PluginDongleContext | null, b: PluginDongleContext | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.id === b.id
    && a.connected === b.connected
    && a.manufacturer === b.manufacturer
    && a.model === b.model
    && a.board === b.board
    && sameReceiverCaps(a.capabilities, b.capabilities);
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
          deviceMgmt={props.deviceMgmt}
          metadata={props.metadata}
          onOpenFirmware={props.onOpenFirmware}
        />
      )}
    </Each>
  );
}

function DongleDetails<T>(props: DongleDetailPageProps<T>) {
  const managedReceiver = computed(() => props.deviceMgmt?.receiverBySerial(props.id)
    ?? props.deviceMgmt?.snapshot()?.receivers.find((rx) => rx.dongleId && rx.dongleId === props.id));
  const engineId = computed(() => managedReceiver()?.dongleId || props.id);
  const dongle = computed(() => {
    const entry = props.store.dongles().find((row) => row.id === engineId());
    const rx = managedReceiver();
    return rx ? { id: rx.serial, connected: rx.online, pairedCount: entry?.pairedCount ?? 0 } : entry;
  });
  const present = computed(() => dongle() !== undefined);
  const target = computed(() => present() ? { source: props.source, id: engineId() } : undefined);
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
  const paired = computed<readonly PairedRow[]>(() => {
    const rows = details.value()?.pairedTrackers ?? NO_TRACKERS;
    const trackers = props.deviceMgmt?.snapshot()?.trackers;
    const rx = managedReceiver();
    return rx && trackers ? pairedRows(props.store, rx, rows, trackers) : rows;
  });
  const pairedCount = computed(() => managedReceiver()?.pairedSlotCount ?? Math.max(dongle()?.pairedCount ?? 0, paired().length));
  const velocityFor = createPersistentTrackerVelocity(props.store);
  const receiverPresent = computed(() => !!managedReceiver());
  const canOpenHostFirmware = (rx: ReceiverManagementSnapshot) => {
    if (!props.onOpenFirmware) return false;
    const fw = rx.capabilities.firmwareUpdate;
    if (fw === "none") return false;
    if (!isSlimeNrfFamily(rx.capabilities.family)) return true;
    return typeof fw === "object" && "wiredOnly" in fw && getPlatformCapabilities().wiredUf2AndOpenDfu;
  };
  const pairing = linkedSignal(() => {
    receiverPresent();
    return false;
  });
  function trackerKey(persistentId: string) {
    const rx = managedReceiver();
    if (!rx) return;
    for (const entry of props.store.trackersByKey().values()) {
      if (matchesReceiver(rx, entry.dongleId) && persistentTrackerId(entry) === persistentId) return entry.key;
    }
  }
  const more = signal(false);
  const receiverOnlineKey = computed(() => `${engineId()}:${Boolean(managedReceiver()?.online)}`);
  const channelOpen = linkedSignal(() => {
    receiverOnlineKey();
    return false;
  });
  const advancedOpen = signal(false);
  const pending = signal<string | null>(null);
  const feedback = signal<{ kind: "error" | "ok"; text: string } | null>(null);
  const supported = computed(() => {
    const rx = managedReceiver();
    return rx?.online && !isSlimeNrfFamily(rx.capabilities.family)
      ? maintenance.filter(({ action }) => rx.capabilities.actions[action === "relayDiagnostics" ? "relayDiag" : action])
      : [];
  });
  effect(() => {
    if (feedback()?.kind !== "ok") return;
    const timer = setTimeout(() => feedback.set(null), 4000);
    cleanup(() => clearTimeout(timer));
  });

  function sent(op: Maintenance | Command, errors?: string[]) {
    feedback.set(errors?.length
      ? { kind: "error", text: errors.join("\n") }
      : { kind: "ok", text: t("devices-command-sent", { action: t(labels[op]) }) });
  }
  let mounted = true;
  cleanup(() => { mounted = false; });

  function targets(op: Command) {
    const rx = managedReceiver();
    if (!rx || isSlimeNrfFamily(rx.capabilities.family)) return;
    const remote = rx.capabilities.remoteTrackerCommands;
    if (!(op === "identify" ? remote.identify : op === "enterWomSleep" ? remote.womSleep : remote.shutdown)) return;
    const result: Extract<FrozenTrackerTarget, { wireless: unknown }>[] = [];
    let hasManaged = false;
    let supported = false;
    for (const row of paired()) {
      if (!row.managed) continue;
      hasManaged = true;
      supported ||= supportsWirelessCommand(rx, row.managed, op);
      const target = commandTarget(props.store, rx, row, op);
      if (target) result.push(target);
    }
    return !hasManaged || supported ? result : undefined;
  }
  const identify = computed(() => targets("identify"));
  const sleep = computed(() => targets("enterWomSleep"));
  const shutdown = computed(() => targets("shutdown"));

  async function run(id: string, execute: (controller: DeviceManagementController) => Promise<void>) {
    if (pending() || !props.deviceMgmt) return;
    pending.set(id);
    feedback.set(null);
    try {
      await execute(props.deviceMgmt);
    } catch (error) {
      feedback.set({ kind: "error", text: formatActionError(error, t) });
    } finally {
      pending.set(null);
    }
  }

  function batch(op: Command) {
    const frozen = op === "identify" ? identify() : op === "enterWomSleep" ? sleep() : shutdown();
    if (!frozen?.length) return;
    void run(op, async (controller) => {
      if (op === "enterWomSleep" || op === "shutdown") {
        const single = frozen.length === 1 && paired().find((row) => row.id === frozen[0]!.wireless.persistentId);
        const confirmed = await confirmReceiverPowerAction({
          t,
          action: op,
          count: frozen.length,
          singleName: single ? pairedName(props.store, single, t) : undefined,
        });
        if (!confirmed || !mounted) return;
        const current = op === "enterWomSleep" ? sleep() : shutdown();
        if (controller !== props.deviceMgmt || !current || !frozen.every((target) => current.some((live) => sameTarget(target, live)))) {
          throw new Error("targetChanged");
        }
      }
      const results = await controller.executeBatchActions(frozen, op);
      const errors: string[] = [];
      results.forEach((result, index) => {
        const target = frozen[index];
        if ("Err" in result && target) {
          errors.push(`${target.wireless.persistentId}: ${formatActionError(result.Err, t)}`);
        }
      });
      sent(op, errors);
    });
  }

  async function confirm(op: Maintenance, description: string) {
    const label = t(labels[op]);
    const choice = await AlertDialog.show({
      title: label, description,
      actions: [
        { id: "cancel", label: t("settings-profiles-cancel"), role: "cancel" },
        { id: op, label, role: op === "clearAllPairings" ? "destructive" : "default" },
      ],
      closeOnEscape: true,
    });
    return mounted && choice.action === op;
  }

  function maintain(op: Maintenance) {
    more.set(false);
    const receiverSerial = managedReceiver()?.serial;
    if (!receiverSerial) return;
    void run(op, async (controller) => {
      if (op !== "relayDiagnostics" && !await confirm(op, t(`${labels[op]}-warning`, { serial: receiverSerial }))) return;
      if (controller !== props.deviceMgmt || managedReceiver()?.serial !== receiverSerial || !supported().some((item) => item.action === op)) {
        throw new Error("targetChanged");
      }
      await controller.executeAction({ receiver: { receiverSerial, action: op } });
      sent(op);
    });
  }

  function send(op: Command, row: PairedRow, name: string) {
    const target = commandTarget(props.store, managedReceiver(), row, op);
    if (!target) return;
    void run(`${op}:${row.id}`, async (controller) => {
      if (op === "enterWomSleep" || op === "shutdown") {
        const confirmed = await confirmReceiverPowerAction({
          t,
          action: op,
          count: 1,
          singleName: name,
        });
        if (!confirmed || !mounted) return;
        const current = paired().find((candidate) => candidate.id === row.id);
        const live = current && commandTarget(props.store, managedReceiver(), current, op);
        if (controller !== props.deviceMgmt || !live || !sameTarget(target, live)) throw new Error("targetChanged");
      }
      await controller.executeAction({ tracker: { target, action: op } });
      sent(op);
    });
  }
  const pluginContext = computed<PluginDongleContext | null>(() => {
    const entry = dongle();
    if (!entry) return null;
    const info = details.value();
    const rx = managedReceiver();
    const metaInfo = mergeDongleMetadata(
      props.metadata?.dongles[engineId()],
      rx ? props.metadata?.dongles[rx.serial] : undefined,
    );
    const capabilities: PluginReceiverCapabilitiesSummary | undefined = rx
      ? summarizeReceiverCapabilities(rx.capabilities)
      : undefined;
    return {
      id: engineId(),
      connected: entry.connected,
      manufacturer: info?.manufacturer ?? metaInfo?.manufacturer ?? undefined,
      model: info?.model?.trim() || metaInfo?.model?.trim() || undefined,
      board: info?.board?.trim() || metaInfo?.board?.trim() || undefined,
      capabilities,
    };
  }, { equals: sameDonglePluginContext });
  const matchedPluginPanels = computed(() => {
    const ctx = pluginContext();
    if (!ctx) return [];
    return donglePluginPanels().filter((panel) => {
      if ((panel.placement ?? "detail") === "overview") return false;
      if (!panel.matches) return true;
      try {
        return panel.matches(ctx);
      } catch {
        return false;
      }
    });
  });
  const receiverControlsPanel = computed(() =>
    matchedPluginPanels().find((panel) => panel.id === `${SLIMENRF_EXTENSION_ID}.receiver-controls`) ?? null,
  );
  const channelPluginPanel = computed(() =>
    matchedPluginPanels().find((panel) => panel.id === `${SLIMENRF_EXTENSION_ID}.channel`) ?? null,
  );
  const otherPluginPanels = computed(() =>
    matchedPluginPanels().filter(
      (panel) => panel.id !== `${SLIMENRF_EXTENSION_ID}.receiver-controls` && panel.id !== `${SLIMENRF_EXTENSION_ID}.channel`,
    ),
  );
  const createLiveDonglePluginContext = (): PluginDongleContext => ({
    get id() { return pluginContext()?.id ?? engineId(); },
    get connected() { return pluginContext()?.connected ?? Boolean(dongle()?.connected); },
    get manufacturer() { return pluginContext()?.manufacturer; },
    get model() { return pluginContext()?.model; },
    get board() { return pluginContext()?.board; },
    get capabilities() { return pluginContext()?.capabilities; },
  });
  const matchedPluginReceiverActions = computed(() => {
    const ctx = pluginContext();
    if (!ctx) return [];
    return receiverMenuPluginActions().filter((action) => {
      if (!action.matches) return true;
      try {
        return action.matches(ctx);
      } catch {
        return false;
      }
    });
  });

  async function runPluginReceiverAction(pluginAction: PluginReceiverMenuAction) {
    more.set(false);
    const ctx = pluginContext();
    if (!ctx || pending()) return;
    pending.set(`plugin:${pluginAction.id}`);
    feedback.set(null);
    try {
      const { executed } = await executePluginMenuAction(pluginAction, ctx, t("settings-profiles-cancel"));
      if (
        mounted
        && executed
        && !pluginAction.id.endsWith(".rx-batch-commands")
        && receiverMenuPluginActions().includes(pluginAction)
      ) {
        const label = typeof pluginAction.label === "function" ? pluginAction.label() : pluginAction.label;
        feedback.set({ kind: "ok", text: t("devices-command-sent", { action: label }) });
      }
    } catch (error) {
      if (mounted) feedback.set({ kind: "error", text: formatActionError(error, t) });
    } finally {
      if (mounted) pending.set(null);
    }
  }

  function runPluginTrackerAction(
    pluginAction: PluginTrackerMenuAction,
    ctx: PluginTrackerContext,
    rowId: string,
  ) {
    void run(`plugin:${pluginAction.id}:${rowId}`, async () => {
      await executePluginMenuAction(pluginAction, ctx, t("settings-profiles-cancel"));
    });
  }

  const rename = (submitted?: string) => {
    const source = props.source;
    const commitName = source?.rename;
    const name = (submitted ?? draft() ?? currentName()).trim();
    if (!commitName || !renameReady() || name === currentName()) return;
    void action.run(t("dongle-detail-rename_error"), async (isMounted) => {
      await commitName.call(source, engineId(), name || null);
      if (isMounted()) draft.set(null);
    });
  };

  return (
    <Scroll class="min-h-0 flex-1" testID="dongle-detail">
      <View class="gap-4 p-4">
        <Button class={`self-start ${touch}`} variant="ghost" label={t("dongle-settings-back")} onPress={() => {
          if (!props.router.goBack()) props.router.navigate("/");
        }} />
        <If when={dongle()} else={<Text class="text-muted-foreground">{t("dongle-detail-unavailable")}</Text>}>
          {(entry) => (
            <>
              <View class="flex-row flex-wrap items-center justify-between gap-2">
                <Text role="header" class="text-(length:--type-xl) font-semibold text-foreground">
                  {details.value()?.customName || details.value()?.displayName || t("dongle-settings-title")}
                </Text>
                <Badge
                  status={entry().connected ? "ok" : "disconnected"}
                  label={t(entry().connected ? "dongle-status-connected" : "dongle-status-disconnected")}
                />
              </View>
              <If when={remoteReceiver(props.store.hidForward?.status(), engineId())}>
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
                <Card class="min-w-0" testID="dongle-health-summary">
                  <HardwareHeader
                    t={t}
                    title={t("tracker-detail-health-summary")}
                    state={props.source?.refreshFirmware ? details.value()?.firmwareQueryState : undefined}
                    onRefresh={() => props.source?.refreshFirmware?.(engineId())}
                  />
                  <View class="grid min-w-0 grid-cols-1 gap-x-3 gap-y-2 sm:grid-cols-2">
                    <DetailMetric label={t("tracker-infos-hardware_identifier")} value={entry().id} />
                    <DetailMetric label={t("dongle-infos-model")} value={details.value()?.model} />
                    <DetailMetric label={t("tracker-infos-board_type")} value={details.value()?.board} />
                    <DetailMetric label={t("dongle-settings-update-title")} value={details.value()?.firmwareVersion} />
                    <DetailMetric label={t("tracker-detail-rssi")} value={signalStrength(t, details.value()?.rssiDbm)} />
                    <DetailMetric label={t("tracker-infos-packet_loss")} value={percentage(details.value()?.packetLoss, 1)} />
                  </View>
                  <If when={details.failed()}><CardDescription>{t("dongle-detail-info_error")}</CardDescription></If>
                </Card>
              </View>
              <Card>
                <View class="flex-row flex-wrap items-center justify-between gap-2">
                  <View class="flex-row items-center gap-2">
                    <CardTitle>{t("dongle-settings-paired_trackers")}</CardTitle>
                    <Text class="text-(length:--type-sm) tabular-nums text-muted-foreground">{pairedCount()}</Text>
                  </View>
                  <View class="flex-row flex-wrap items-center gap-2">
                    <If when={managedReceiver()}>
                      {(rx) => (
                        <>
                          <If when={rx().online && canStartPairing(rx().capabilities)}>
                            <Button class={touch} size="sm" variant="primary" icon="plus" testID="dongle-settings-pair"
                              label={t("dongle-settings-pair")} disabled={!!pending()} onPress={() => pairing.set(true)} />
                          </If>
                          <If when={canOpenHostFirmware(rx())}>
                            <Button class={touch} size="sm" icon="download" testID="dongle-firmware" label={t("firmware-update-title")}
                              onPress={() => props.onOpenFirmware?.(rx().serial)} />
                          </If>
                        </>
                      )}
                    </If>
                    <If when={identify()}>
                      {(targets) => <Button class={touch} size="sm" variant="secondary" icon="zap" testID="dongle-identify-all"
                        label={t("devices-identify-all", { count: targets().length })}
                        busy={pending() === "identify"} disabled={!!pending() || !targets().length} onPress={() => batch("identify")} />}
                    </If>
                    <If when={sleep()}>
                      {(targets) => <Button class={touch} size="sm" variant="warning" icon="moon" testID="dongle-sleep-all"
                        label={t("devices-sleep-all", { count: targets().length })}
                        busy={pending() === "enterWomSleep"} disabled={!!pending() || !targets().length} onPress={() => batch("enterWomSleep")} />}
                    </If>
                    <If when={shutdown()}>
                      {(targets) => <Button class={touch} size="sm" variant="destructive" icon="power" testID="dongle-shutdown-all"
                        label={t("devices-shutdown-all", { count: targets().length })}
                        busy={pending() === "shutdown"} disabled={!!pending() || !targets().length} onPress={() => batch("shutdown")} />}
                    </If>
                    <If when={receiverControlsPanel() && pluginContext() !== null}>
                      <ErrorBoundary
                        fallback={(error, reset) => (
                          <View class="flex-row items-center gap-2">
                            <Text class="text-(length:--type-xs) text-destructive">
                              {t("settings-plugins-panel_error", { error: String(error) })}
                            </Text>
                            <Button size="sm" variant="secondary" label={t("settings-plugins-panel_retry")} onPress={reset} />
                          </View>
                        )}
                      >
                        {() => {
                          const panel = receiverControlsPanel();
                          return panel ? untracked(() => panel.render(createLiveDonglePluginContext())) : null;
                        }}
                      </ErrorBoundary>
                    </If>
                    <If when={matchedSerialPort() !== null || supported().length > 0 || matchedPluginReceiverActions().length > 0}>
                      <Popover open={more()} align="end" onOpenChange={(event) => more.set(event.open)} popupClass="w-60 gap-0 p-1"
                        trigger={<IconButton class={touchIcon} testID="dongle-maintenance-menu" icon="more" hasPopup expanded={more()}
                          accessibilityLabel={t("navbar-more")} tooltip={<Tooltip label={t("navbar-more")} />} disabled={!!pending()} />}>
                        <If when={matchedSerialPort()}>
                          {(port) => (
                            <Button
                              class={menuItem}
                              variant="ghost"
                              icon="usb"
                              testID="dongle-open-serial"
                              label={t("dongle-detail-open_serial_console", { port: port().id })}
                              onPress={() => {
                                more.set(false);
                                props.onOpenSerialConsole?.(port().id);
                              }}
                            />
                          )}
                        </If>
                        <Each of={supported()} key={(item) => item.action}>
                          {(item, index) => (
                            <View class={index() > 0 && item().action === "clearAllPairings" ? "border-t border-border mt-1 pt-1" : undefined}>
                              <Button class={`${menuItem}${item().tone === "destructive" ? " text-destructive hover:text-destructive" : ""}`}
                                variant="ghost" icon={item().icon} iconTone={item().tone}
                                testID={`dongle-${item().action}`} label={t(labels[item().action])}
                                disabled={!!pending()} onPress={() => maintain(item().action)} />
                            </View>
                          )}
                        </Each>
                        <If when={matchedPluginReceiverActions().length > 0 && pluginContext() !== null}>
                          <View class={matchedSerialPort() !== null || supported().length > 0 ? "border-t border-border mt-1 pt-1" : undefined}>
                            <Each of={matchedPluginReceiverActions()} key={(item) => item.id}>
                              {(item) => (
                                <View>
                                  <ErrorBoundary
                                    fallback={(error) => (
                                      <Text class="px-2 py-1 text-(length:--type-xs) text-destructive">
                                        {t("settings-plugins-panel_error", { error: String(error) })}
                                      </Text>
                                    )}
                                  >
                                    {() => {
                                      try {
                                        const entry = item();
                                        const ctx = pluginContext()!;
                                        const label = typeof entry.label === "function" ? entry.label() : entry.label;
                                        const isDisabled = !!pending() || Boolean(entry.disabled?.(ctx));
                                        const icon = entry.icon && isIconName(entry.icon) ? entry.icon : undefined;
                                        const destructive = entry.tone === "destructive" || entry.destructive === true;
                                        return (
                                          <Button
                                            class={`${menuItem}${destructive ? " text-destructive hover:text-destructive" : ""}`}
                                            variant="ghost"
                                            icon={icon}
                                            iconTone={destructive ? "destructive" : "foreground"}
                                            testID={entry.testID ?? `dongle-plugin-rx-${entry.id}`}
                                            label={label}
                                            disabled={isDisabled}
                                            onPress={() => { void runPluginReceiverAction(entry); }}
                                          />
                                        );
                                      } catch (error) {
                                        return (
                                          <Text class="px-2 py-1 text-(length:--type-xs) text-destructive">
                                            {t("settings-plugins-panel_error", { error: String(error) })}
                                          </Text>
                                        );
                                      }
                                    }}
                                  </ErrorBoundary>
                                </View>
                              )}
                            </Each>
                          </View>
                        </If>
                      </Popover>
                    </If>
                  </View>
                </View>
                <If when={managedReceiver()?.capabilities.pairing === "physicalButtonOnly"}>
                  <CardDescription>{t("devices-pair-physical")}</CardDescription>
                </If>
                <If when={managedReceiver()?.capabilities.pairing === "clearOnlyV3"}>
                  <CardDescription>{t("devices-pair-clear-only")}</CardDescription>
                </If>
                <If when={feedback()}>
                  {(notice) => (
                    <View class="flex-row items-center gap-2">
                      <Icon name={notice().kind === "error" ? "alert-circle" : "check"} tone={notice().kind === "error" ? "destructive" : "success"} />
                      <Text testID="dongle-feedback" role={notice().kind === "error" ? "alert" : undefined}
                        class={`min-w-0 flex-1 text-(length:--type-sm) ${notice().kind === "error" ? "text-destructive" : "text-muted-foreground"}`}>
                        {notice().text}
                      </Text>
                      <If when={notice().kind === "error"}>
                        <IconButton class={touchIcon} size="sm" icon="close" accessibilityLabel={t("devices-dismiss")}
                          tooltip={<Tooltip label={t("devices-dismiss")} />} onPress={() => feedback.set(null)} />
                      </If>
                    </View>
                  )}
                </If>
                <If when={paired().length} else={
                  <CardDescription>{pairedCount() === 0 ? t("dongle-settings-paired_trackers-empty") : t("dongle-detail-paired_unavailable")}</CardDescription>
                }>
                  <Each of={paired()} key={(row) => row.id}>
                    {(row) => (
                      <PairedTrackerRow row={row()} store={props.store} router={props.router} t={t}
                        receiver={managedReceiver()} metadata={props.metadata} pending={pending()}
                        send={send} onRunPluginAction={runPluginTrackerAction}
                        velocity={() => {
                          const key = row().key;
                          const live = key !== undefined ? props.store.tracker(key) : undefined;
                          const id = (live && persistentTrackerId(live)) || row().id;
                          return velocityFor(id);
                        }} />
                    )}
                  </Each>
                </If>
              </Card>
              <If when={managedReceiver()}>
                {(rx) => (
                  <If when={pairing()}>
                    <PairingDialog controller={props.deviceMgmt!} receiver={rx()} t={t}
                      receiverName={details.value()?.customName || details.value()?.displayName}
                      pairedCount={pairedCount()} onClose={() => pairing.set(false)}
                      canOpenTracker={(id) => !!trackerKey(id)}
                      onOpenTracker={(id) => {
                        const key = trackerKey(id);
                        if (key) props.router.navigate(trackerRoute(key));
                      }} />
                  </If>
                )}
              </If>
              <If when={channelPluginPanel() && pluginContext() !== null}>
                <Card testID="dongle-channel-summary" class="min-w-0 gap-3">
                  <View class="flex-row flex-wrap items-center justify-between gap-2">
                    <View class="flex-row flex-wrap items-center gap-2">
                      <If when={!channelOpen()}>
                        <CardTitle>{t("devices-channel-manage")}</CardTitle>
                        <If when={managedReceiver()?.channel.currentChannel != null}>
                          <Badge
                            testID="dongle-channel-current-badge"
                            label={t("devices-channel-current", { channel: managedReceiver()!.channel.currentChannel! })}
                          />
                        </If>
                        <If when={managedReceiver()?.channel.autoChannel}>
                          <Badge testID="dongle-channel-auto-badge" status="info" label={t("devices-channel-auto")} />
                        </If>
                      </If>
                    </View>
                    <Button
                      testID="dongle-detail-channel-toggle"
                      size="sm"
                      variant={channelOpen() ? "secondary" : "card"}
                      icon="radio"
                      class={touch}
                      expanded={channelOpen()}
                      label={t("dongle-detail-channel-toggle")}
                      onPress={() => channelOpen.update((v) => !v)}
                    />
                  </View>
                  <If when={channelOpen()}>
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
                      {() => {
                        const panel = channelPluginPanel();
                        return panel ? untracked(() => panel.render(createLiveDonglePluginContext())) : null;
                      }}
                    </ErrorBoundary>
                  </If>
                </Card>
              </If>
              <If when={otherPluginPanels().length > 0 && pluginContext() !== null}>
                <View class="gap-3" testID="dongle-plugin-panels">
                  <Each of={otherPluginPanels()}>
                    {(panel) => (
                      <Card class="min-w-0 gap-2">
                        <If when={panel().selfTitled !== true}>
                          <CardTitle>
                            {(() => {
                              const entry = panel();
                              if (typeof entry.title !== "function") return entry.title;
                              try {
                                return entry.title();
                              } catch {
                                return entry.id;
                              }
                            })()}
                          </CardTitle>
                        </If>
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
              <Collapsible
                testID="dongle-advanced-diagnostics"
                open={advancedOpen()}
                onOpenChange={(event) => advancedOpen.set(event.open)}
                label={t("dongle-detail-advanced-diagnostics")}
                class="rounded-xl border border-border bg-card/60 px-4 py-1"
              >
                <If when={advancedOpen()}>
                  <View testID="dongle-advanced-diagnostics-content" class="gap-4 pb-3">
                    <Card class="min-w-0" testID="device-hardware">
                      <CardTitle class="text-(length:--type-sm) font-semibold">{t("tracker-detail-hardware_radio")}</CardTitle>
                      <View class="grid min-w-0 grid-cols-1 gap-x-3 gap-y-2 sm:grid-cols-2">
                        <DetailMetric label={t("tracker-infos-hardware_identifier")} value={entry().id} />
                        <DetailMetric label={t("tracker-infos-manufacturer")} value={details.value()?.manufacturer} />
                        <DetailMetric label={t("dongle-infos-model")} value={details.value()?.model} />
                        <DetailMetric label={t("tracker-infos-board_type")} value={details.value()?.board} />
                        <DetailMetric label={t("dongle-infos-hardware_revision")} value={details.value()?.hardwareRevision} />
                        <FirmwareDetails device={details.value()} kind="dongle" store={props.store} dateFormat={props.dateFormat} />
                        <DetailMetric label={t("tracker-detail-rssi")} value={signalStrength(t, details.value()?.rssiDbm)} />
                        <DetailMetric label={t("tracker-infos-packet_loss")} value={percentage(details.value()?.packetLoss, 1)} />
                        <DetailMetric label={t("tracker-infos-packets_lost")} value={details.value()?.packetsLost} />
                        <DetailMetric label={t("tracker-infos-packets_received")} value={details.value()?.packetsReceived} />
                      </View>
                    </Card>
                    <If when={telemetry.failed()}><Text class="text-destructive">{t("dongle-detail-telemetry_error")}</Text></If>
                    <Scopes
                      frame={telemetry.value()} windowSec={windowSec()} onWindowChange={windowSec.set}
                      available={props.source?.onTelemetry !== undefined && !telemetry.failed()} t={t}
                    />
                  </View>
                </If>
              </Collapsible>
            </>
          )}
        </If>
      </View>
    </Scroll>
  );
}

function PairedTrackerRow(props: {
  row: PairedRow; store: EngineStore; router: AppRouter; t: Translate;
  receiver?: ReceiverManagementSnapshot;
  metadata?: DeviceMetadata;
  pending: string | null;
  send: (op: Command, row: PairedRow, name: string) => void;
  onRunPluginAction: (action: PluginTrackerMenuAction, ctx: PluginTrackerContext, rowId: string) => void;
  velocity: () => number;
}) {
  const tracker = computed(() => {
    const key = props.row.key;
    return key === undefined ? undefined : props.store.tracker(key);
  });
  const name = computed(() => pairedName(props.store, props.row, props.t));
  const rssi = () => props.row.rssiDbm ?? props.row.managed?.rssiDbm ?? tracker()?.rssiDbm;
  const open = signal(false);
  const menuLabel = computed(() => props.t("devices-row-more", { name: name() }));
  const isSlimeNrf = () => Boolean(
    (props.receiver && isSlimeNrfFamily(props.receiver.capabilities.family))
    || (props.row.managed && isSlimeNrfFamily(props.row.managed.capabilities.family)),
  );
  const supported = (op: Command) => !isSlimeNrf() && props.receiver && props.row.managed && supportsWirelessCommand(props.receiver, props.row.managed, op);
  const offline = () => props.receiver?.online === false || props.row.managed?.online === false;
  const glow = computed(() => trackerGlowStyle(props.velocity()));
  const trackerPluginContext = computed<PluginTrackerContext | null>(() => {
    const entry = tracker();
    const managed = props.row.managed;
    if (!entry || !managed) return null;
    const info = props.metadata?.trackers[props.row.id];
    return {
      key: entry.key,
      persistentId: props.row.id,
      connected: !offline(),
      manufacturer: info?.manufacturer ?? undefined,
      model: info?.model?.trim() || undefined,
      capabilities: summarizeTrackerCapabilities(managed.capabilities),
    };
  });
  const matchedPluginActions = computed(() => {
    const ctx = trackerPluginContext();
    if (!ctx) return [];
    return trackerMenuPluginActions().filter((item) => {
      if (!item.matches) return true;
      try {
        return item.matches(ctx);
      } catch {
        return false;
      }
    });
  });

  const inlinePluginIdentify = computed(() =>
    isSlimeNrf()
      ? matchedPluginActions().find((item) => item.id.endsWith(".tracker-identify")) ?? null
      : null,
  );
  const menuPluginActions = computed(() => {
    const promoted = inlinePluginIdentify();
    return promoted
      ? matchedPluginActions().filter((item) => item.id !== promoted.id)
      : matchedPluginActions();
  });

  function command(op: Command) {
    const item = commands[op];
    return (
      <Button class={op === "identify" ? touch : `${menuItem}${item.tone === "destructive" ? " text-destructive hover:text-destructive" : ""}`}
        size="sm" variant={op === "identify" ? "secondary" : "ghost"}
        icon={item.icon} iconTone={item.tone} testID={`dongle-${item.id}-${props.row.id}`}
        label={props.t(labels[op])} accessibilityLabel={`${props.t(labels[op])}: ${name()}`}
        disabled={!!props.pending || !commandTarget(props.store, props.receiver, props.row, op)}
        busy={props.pending === `${op}:${props.row.id}`}
        onPress={() => { open.set(false); props.send(op, props.row, name()); }} />
    );
  }
  const hasBuiltInMenu = () => Boolean(supported("enterWomSleep") || supported("shutdown"));
  return (
    <View class="border-t border-border pt-1.5">
      <View
        testID={`dongle-paired-row-${props.row.id}`}
        class={`flex-row flex-wrap items-center justify-between gap-2 rounded-lg border border-transparent px-2 py-1.5 ${trackerGlowMotion}`}
        style={glow()}
      >
        <View class="min-w-32 flex-1 gap-1">
          <Text class="font-medium text-card-foreground">{name()}</Text>
          <If when={offline() ? undefined : tracker()} else={<Badge status={offline() ? "disconnected" : undefined}
            label={props.t(offline() ? "tracker-status-disconnected" : "tracker-status-none")} />}>
            {(entry) => <TrackerStatusBadge tracker={entry()} t={props.t} showTelemetry={false} />}
          </If>
          <View class="flex-row flex-wrap gap-2">
            <If when={rssi() != null}>
              <Text class="text-(length:--type-sm) tabular-nums text-muted-foreground">
                {props.t("tracker-detail-rssi")} {signalStrength(props.t, rssi())}
              </Text>
            </If>
            <If when={props.row.packetLoss != null}>
              <Text class="text-(length:--type-sm) tabular-nums text-muted-foreground">{props.t("tracker-infos-packet_loss")} {percentage(props.row.packetLoss, 1)}</Text>
            </If>
          </View>
        </View>
        <View class="max-w-full flex-row flex-wrap items-center gap-2">
          <If when={supported("identify")}>{command("identify")}</If>
          <If when={inlinePluginIdentify()}>
            {(entry) => {
              const label = computed(() => {
                const item = entry();
                return typeof item.label === "function" ? item.label() : item.label;
              });
              const isDisabled = computed(() => {
                const ctx = trackerPluginContext();
                return !!props.pending || !ctx || Boolean(entry().disabled?.(ctx));
              });
              return (
                <Button
                  class={touch}
                  size="sm"
                  variant="secondary"
                  icon="zap"
                  testID={`dongle-paired-identify-${props.row.id}`}
                  label={label()}
                  accessibilityLabel={`${label()}: ${name()}`}
                  disabled={isDisabled()}
                  onPress={() => {
                    const ctx = trackerPluginContext();
                    if (ctx) props.onRunPluginAction(entry(), ctx, props.row.id);
                  }}
                />
              );
            }}
          </If>
          <If when={hasBuiltInMenu() || menuPluginActions().length > 0}>
            <Popover open={open()} align="end" onOpenChange={(event) => open.set(event.open)} popupClass="w-60 gap-0 p-1"
              trigger={<IconButton class={touchIcon} testID={`dongle-row-more-${props.row.id}`} icon="more" hasPopup expanded={open()}
                accessibilityLabel={menuLabel()} tooltip={<Tooltip label={menuLabel()} />} disabled={!!props.pending} />}>
              <If when={supported("enterWomSleep")}>{command("enterWomSleep")}</If>
              <If when={supported("shutdown")}>
                <View class={supported("enterWomSleep") ? "border-t border-border mt-1 pt-1" : undefined}>
                  {command("shutdown")}
                </View>
              </If>
              <If when={menuPluginActions().length > 0}>
                <View class={hasBuiltInMenu() ? "border-t border-border mt-1 pt-1" : undefined}>
                  <Each of={menuPluginActions()} key={(item) => item.id}>
                    {(item) => (
                      <View>
                        <ErrorBoundary
                          fallback={(error) => (
                            <Text class="px-2 py-1 text-(length:--type-xs) text-destructive">
                              {props.t("settings-plugins-panel_error", { error: String(error) })}
                            </Text>
                          )}
                        >
                          {() => {
                            try {
                              const entry = item();
                              const ctx = trackerPluginContext();
                              if (!ctx) return null;
                              const label = typeof entry.label === "function" ? entry.label() : entry.label;
                              const isDisabled = !!props.pending || Boolean(entry.disabled?.(ctx));
                              const icon = entry.icon && isIconName(entry.icon) ? entry.icon : undefined;
                              const destructive = entry.tone === "destructive" || entry.destructive === true;
                              return (
                                <Button
                                  class={`${menuItem}${destructive ? " text-destructive hover:text-destructive" : ""}`}
                                  variant="ghost"
                                  size="sm"
                                  icon={icon}
                                  iconTone={destructive ? "destructive" : "foreground"}
                                  testID={entry.testID ?? `dongle-plugin-tracker-${entry.id}-${props.row.id}`}
                                  label={label}
                                  disabled={isDisabled}
                                  onPress={() => {
                                    open.set(false);
                                    props.onRunPluginAction(entry, ctx, props.row.id);
                                  }}
                                />
                              );
                            } catch (error) {
                              return (
                                <Text class="px-2 py-1 text-(length:--type-xs) text-destructive">
                                  {props.t("settings-plugins-panel_error", { error: String(error) })}
                                </Text>
                              );
                            }
                          }}
                        </ErrorBoundary>
                      </View>
                    )}
                  </Each>
                </View>
              </If>
            </Popover>
          </If>
          <If when={tracker()}>
            {(entry) => <Button
              class={touch} size="sm" variant="ghost" label={props.t("dongle-detail-tracker_details")}
              accessibilityLabel={`${props.t("dongle-detail-tracker_details")}: ${name()}`}
              onPress={() => props.router.navigate(trackerRoute(entry().key))}
            />}
          </If>
        </View>
      </View>
    </View>
  );
}
