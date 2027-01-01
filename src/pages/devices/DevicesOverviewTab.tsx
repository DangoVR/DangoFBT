import { cleanup, computed, effect, ErrorBoundary, LayoutAnimation, linkedSignal, reduceMotion, Scroll, signal, Text, View, type JSX } from "nsh";
import { TrackerStatusBadge } from "../../components";
import { getPlatformCapabilities, isSettingsRouteSupported } from "../../lib/platformCapabilities";
import {
  donglePluginPanels,
  executePluginMenuAction,
  findVisibleDevicesWorkspaceTab,
  hasFirmwarePluginForMethod,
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
import { trackerBoneLabel } from "../../lib/trackerDisplay";
import { trackerGlowStyle } from "../../lib/trackerVelocity";
import type {
  DeviceManagementController, ReceiverManagementSnapshot,
  TrackerManagementSnapshot, UntrackedDeviceSnapshot,
} from "../../store/deviceManagement";
import { persistentTrackerId, type DeviceMetadata, type DongleSummary, type TrackerSummary, type Translate } from "../../store/types";
import {
  AlertDialog, Badge, batteryLevelIcon, batteryLevelTone, Button, Card, CardDescription, CardHeader, CardTitle,
  Icon, IconButton, isIconName, Popover, signalLevelIcon, signalLevelTone, Tooltip,
} from "../../ui";
import { trackerGlowMotion } from "../../ui/styles";
import {
  canStartPairing, formatActionError, protocolFamilyLabelKey, receiverDisplayName,
  receiverMatchesDongleId, supportsWirelessCommand, trackerDisplayName, wirelessCommandTarget,
} from "./deviceHelpers";
import { PairingDialog } from "./PairingDialog";
import { sameTarget } from "./calibrationHelpers";

function isSlimeNrfFamily(family: ReceiverManagementSnapshot["capabilities"]["family"]): boolean {
  return family === "slimeNrfCustom"
    || family === "slimeNrfV3"
    || family === "slimeNrfLegacy"
    || family === "slimeNrfUsbDirect";
}

export interface DevicesOverviewTabProps {
  controller: DeviceManagementController;
  trackers: readonly TrackerSummary[];
  dongles: readonly DongleSummary[];
  metadata?: DeviceMetadata;
  t: Translate;
  velocityFor?: (persistentId: string) => number;
  onOpenDongle: (id: string) => void;
  onOpenTracker: (persistentId: string) => void;
  onOpenWifiConnect: () => void;
  onOpenRemoteReceivers: () => void;
  onStartCalibrationFor?: (persistentId: string) => void;
  onOpenFirmwareFor?: (targetId?: string) => void;
}

const touch = "pointer-coarse:min-h-12";
const touchIcon = "pointer-coarse:min-h-12 pointer-coarse:min-w-12";
const menuItem = `w-full justify-start ${touch}`;
const actions = "flex-row flex-wrap items-center gap-2";
const metric = "text-(length:--type-sm) tabular-nums text-muted-foreground";

type WiredDevice = UntrackedDeviceSnapshot | TrackerManagementSnapshot;

function wiredId(device: WiredDevice) {
  if ("persistentId" in device) return device.persistentId;
  if ("wiredUsbTracker" in device) return device.wiredUsbTracker.identity;
  if ("uf2Volume" in device) return device.uf2Volume.volumeIdentity;
  return device.openDfuBootloader.identity;
}

export function DevicesOverviewTab(props: DevicesOverviewTabProps) {
  const snapshot = () => props.controller.snapshot();
  const summaries = computed(() => {
    const byId = new Map<string, TrackerSummary>();
    for (const row of props.trackers) {
      const id = persistentTrackerId(row);
      if (id) byId.set(id, row);
    }
    return byId;
  });
  const groups = computed(() => {
    const data = snapshot();
    const paired = new Map<string, TrackerManagementSnapshot[]>();
    const wifi: TrackerManagementSnapshot[] = [];
    const external: TrackerManagementSnapshot[] = [];
    const unassigned: TrackerManagementSnapshot[] = [];
    const wired: WiredDevice[] = [];
    const identities = new Set<string>();
    for (const receiver of data?.receivers ?? []) paired.set(receiver.serial, []);
    for (const tracker of data?.trackers ?? []) {
      const link = tracker.capabilities.link;
      if (link === "external") external.push(tracker);
      else if ("wifiUdp" in link) wifi.push(tracker);
      else if ("wirelessViaReceiver" in link) {
        const group = paired.get(link.wirelessViaReceiver.receiverSerial) ?? unassigned;
        group.push(tracker);
      } else {
        wired.push(tracker);
        identities.add(tracker.persistentId.toLowerCase());
        if (tracker.target && "directSerial" in tracker.target) identities.add(tracker.target.directSerial.identity.toLowerCase());
      }
    }
    for (const device of data?.untrackedDevices ?? []) {
      if ("wiredUsbTracker" in device && identities.has(device.wiredUsbTracker.identity.toLowerCase())) continue;
      wired.push(device);
    }
    return { paired, wifi, wired, external, unassigned };
  });
  const refreshing = signal(false);
  async function refresh() {
    refreshing.set(true);
    try {
      await props.controller.inspect().catch(() => undefined);
    } finally {
      refreshing.set(false);
    }
  }

  return (
    <Scroll class="min-h-0 flex-1" testID="devices-overview">
      <View class="w-full max-w-6xl self-center gap-4 p-4">
        <If when={snapshot()} else={(
          <If when={!props.controller.error()}>
            <CardDescription testID="devices-loading">{props.t("devices-loading")}</CardDescription>
          </If>
        )}>
          {(data) => (
            <View class="gap-4">
              <If when={!data().receivers.length && !data().trackers.length && !data().untrackedDevices.length}>
                <Card testID="devices-empty">
                  <CardHeader>
                    <CardTitle>{props.t("devices-empty")}</CardTitle>
                    <CardDescription>{props.t("devices-empty-hint")}</CardDescription>
                  </CardHeader>
                  <View class={actions}>
                    <Button class={touch} icon="refresh-cw" testID="devices-empty-refresh" label={props.t("devices-refresh")} busy={refreshing()} onPress={() => void refresh()} />
                    <Button class={touch} icon="wifi" testID="devices-wifi-connect" label={props.t("devices-wifi-connect")} onPress={() => props.onOpenWifiConnect()} />
                    <If when={isSettingsRouteSupported("/settings/remote-receivers")}>
                      <Button class={touch} icon="router" testID="devices-remote" label={props.t("devices-remote")} onPress={() => props.onOpenRemoteReceivers()} />
                    </If>
                  </View>
                </Card>
              </If>
              <If when={data().receivers.length > 0}>
                <Text role="header" class="font-semibold text-foreground" testID="devices-receivers">{props.t("devices-receivers")}</Text>
              </If>
              <Each of={data().receivers} key={(receiver) => receiver.serial}>
                {(receiver) => <ReceiverCard overview={props} receiver={receiver()} summaries={summaries()}
                  paired={groups().paired.get(receiver().serial) ?? []} />}
              </Each>
              <If when={groups().unassigned.length > 0}>
                <Card testID="devices-unassigned">
                  <CardTitle>{props.t("devices-missing-receiver")}</CardTitle>
                  <Each of={groups().unassigned} key={(tracker) => tracker.persistentId}>
                    {(tracker) => <TrackerRow overview={props} tracker={tracker()} summary={summaries().get(tracker().persistentId)} />}
                  </Each>
                </Card>
              </If>
              <If when={groups().wired.length > 0}>
                <Card testID="devices-wired">
                  <CardTitle>{props.t("devices-wired")}</CardTitle>
                  <Each of={groups().wired} key={wiredId}>
                    {(device) => <WiredRow overview={props} device={device()} summary={summaries().get(wiredId(device()))} />}
                  </Each>
                </Card>
              </If>
              <If when={groups().wifi.length > 0}>
                <Card testID="devices-wifi">
                  <View class={actions}>
                    <CardTitle class="min-w-32 flex-1">{props.t("devices-wifi")}</CardTitle>
                    <Button class={touch} icon="wifi" testID="devices-wifi-setup" label={props.t("devices-wifi-connect")} onPress={() => props.onOpenWifiConnect()} />
                  </View>
                  <Each of={groups().wifi} key={(tracker) => tracker.persistentId}>
                    {(tracker) => <TrackerRow overview={props} tracker={tracker()} summary={summaries().get(tracker().persistentId)} />}
                  </Each>
                </Card>
              </If>
              <If when={groups().external.length > 0}>
                <Card testID="devices-external" class="gap-2">
                  <CardHeader>
                    <CardTitle>{props.t("devices-external")}</CardTitle>
                    <CardDescription>{props.t("devices-external-hint")}</CardDescription>
                  </CardHeader>
                  <Each of={groups().external} key={(tracker) => tracker.persistentId}>
                    {(tracker) => <TrackerRow overview={props} tracker={tracker()} />}
                  </Each>
                </Card>
              </If>
            </View>
          )}
        </If>
      </View>
    </Scroll>
  );
}

interface WiredRowProps {
  overview: DevicesOverviewTabProps;
  device: WiredDevice;
  summary?: TrackerSummary;
}

function WiredRow(props: WiredRowProps) {
  const id = () => wiredId(props.device);
  const platform = getPlatformCapabilities();
  const hasDetails = () => !!props.summary;
  const direct = () => {
    const device = props.device;
    if ("persistentId" in device) return device;
    if ("wiredUsbTracker" in device) return device.wiredUsbTracker;
  };
  const label = () => {
    const device = props.device;
    if ("persistentId" in device) return trackerDisplayName(device, props.overview.trackers, props.overview.metadata);
    if ("uf2Volume" in device) return props.overview.t(protocolFamilyLabelKey("uf2Bootloader"));
    if ("openDfuBootloader" in device) return props.overview.t(protocolFamilyLabelKey("openDfuBootloader"));
    return device.wiredUsbTracker.identity;
  };
  const canUpdate = () => {
    const update = direct()?.capabilities.firmwareUpdate;
    return (platform.wiredUf2AndOpenDfu && (!update || update.uf2 === "available"))
      || (platform.desktopSerialAndFlash && update?.espSerial === "available")
      || (Boolean(update?.esbApp || update?.esbBootloader) && hasFirmwarePluginForMethod("esbOta"));
  };
  const canCalibrate = () => {
    const tracker = direct();
    return platform.desktopSerialAndFlash
      && tracker
      && Object.values(tracker.capabilities.calibrations).includes("available")
      && findVisibleDevicesWorkspaceTab("calibration") !== undefined;
  };
  const pluginOpen = signal(false);
  const pluginBusy = signal(false);
  const pluginError = signal<string | null>(null);
  let mounted = true;
  cleanup(() => { mounted = false; });
  const trackerPluginContext = computed<PluginTrackerContext | null>(() => {
    const device = props.device;
    if ("persistentId" in device) {
      return buildTrackerPluginContext(device, props.summary, device.online, props.overview.metadata);
    }
    if ("wiredUsbTracker" in device) {
      const wired = device.wiredUsbTracker;
      const info = props.overview.metadata?.trackers[wired.identity];
      return {
        key: props.summary ? { slot: props.summary.key.slot, generation: props.summary.key.generation } : null,
        persistentId: wired.identity,
        connected: true,
        manufacturer: info?.manufacturer ?? undefined,
        model: info?.model?.trim() || undefined,
        capabilities: summarizeTrackerCapabilities(wired.capabilities),
      };
    }
    return null;
  });
  const matchedPluginActions = computed(() => {
    const ctx = trackerPluginContext();
    if (!ctx) return [];
    return trackerMenuPluginActions().filter((action) => {
      if (!action.matches) return true;
      try {
        return action.matches(ctx);
      } catch {
        return false;
      }
    });
  });
  const menuLabel = computed(() => props.overview.t("devices-row-more", { name: label() }));
  async function runWiredPluginAction(action: PluginTrackerMenuAction) {
    pluginOpen.set(false);
    const ctx = trackerPluginContext();
    if (!ctx || pluginBusy()) return;
    pluginBusy.set(true);
    pluginError.set(null);
    try {
      await executePluginMenuAction(
        action,
        ctx,
        props.overview.t("settings-profiles-cancel"),
      );
    } catch (error) {
      if (mounted) pluginError.set(formatActionError(error, props.overview.t));
    } finally {
      if (mounted) pluginBusy.set(false);
    }
  }
  const glow = computed(() =>
    "persistentId" in props.device ? trackerGlowStyle(props.overview.velocityFor?.(props.device.persistentId) ?? 0) : undefined,
  );
  const assignedPart = computed(() => {
    const bone = props.summary?.assignedBone;
    return bone ? trackerBoneLabel(props.overview.t, bone) : null;
  });
  return (
    <View class="gap-1">
      <View class={`${actions} rounded-lg border border-transparent px-2 py-1.5 ${trackerGlowMotion}`} style={glow()} testID={`devices-wired-${id()}`}>
        <View class="min-w-36 flex-1 gap-1">
          <View class={actions}>
            <Text class="min-w-0 shrink font-medium">{label()}</Text>
            <If when={assignedPart()}>
              {(part) => <Badge testID={`devices-tracker-part-${id()}`} class="self-center" label={part()} />}
            </If>
            <If when={direct()}><Badge class="self-center" label={props.overview.t("devices-direct-usb")} /></If>
          </View>
          <If when={"uf2Volume" in props.device && props.device.uf2Volume.boardId}>
            {(board) => <CardDescription>{board()}</CardDescription>}
          </If>
          <If when={label() !== id()}><CardDescription>{id()}</CardDescription></If>
        </View>
        <If when={"persistentId" in props.device && hasDetails()}>
          <Button class={touch} variant="ghost" testID={`devices-tracker-details-${id()}`} label={props.overview.t("overlay-details")} onPress={() => props.overview.onOpenTracker(id())} />
        </If>
        <If when={props.overview.onStartCalibrationFor && canCalibrate()}>
          <Button class={touch} testID={`devices-calibrate-${id()}`} label={props.overview.t("settings-serial-calibrate")} onPress={() => props.overview.onStartCalibrationFor?.(id())} />
        </If>
        <If when={props.overview.onOpenFirmwareFor && canUpdate()}>
          <Button class={touch} testID={`devices-firmware-${id()}`} label={props.overview.t("firmware-update-title")} onPress={() => props.overview.onOpenFirmwareFor?.(id())} />
        </If>
        <If when={matchedPluginActions().length > 0 && trackerPluginContext() !== null}>
          <Popover open={pluginOpen()} align="end" onOpenChange={(event) => pluginOpen.set(event.open)} popupClass="w-60 gap-0 p-1"
            trigger={<IconButton class={touchIcon} testID={`devices-tracker-more-${id()}`} icon="more" hasPopup expanded={pluginOpen()}
              accessibilityLabel={menuLabel()} tooltip={<Tooltip label={menuLabel()} />} disabled={pluginBusy()} />}>
            <Each of={matchedPluginActions()} key={(action) => action.id}>
              {(action) => (
                <View>
                  <ErrorBoundary
                    fallback={(error) => (
                      <Text class="px-2 py-1 text-(length:--type-xs) text-destructive">
                        {props.overview.t("settings-plugins-panel_error", { error: String(error) })}
                      </Text>
                    )}
                  >
                    {() => {
                      try {
                        const item = action();
                        const ctx = trackerPluginContext();
                        if (!ctx) return null;
                        const text = typeof item.label === "function" ? item.label() : item.label;
                        const isDisabled = pluginBusy() || Boolean(item.disabled?.(ctx));
                        const icon = item.icon && isIconName(item.icon) ? item.icon : undefined;
                        const destructive = item.tone === "destructive" || item.destructive === true;
                        return (
                          <Button
                            class={`${menuItem}${destructive ? " text-destructive hover:text-destructive" : ""}`}
                            variant="ghost"
                            size="sm"
                            icon={icon}
                            iconTone={destructive ? "destructive" : "foreground"}
                            testID={item.testID ?? `devices-plugin-tracker-${item.id}-${id()}`}
                            label={text}
                            disabled={isDisabled}
                            onPress={() => { void runWiredPluginAction(item); }}
                          />
                        );
                      } catch (error) {
                        return (
                          <Text class="px-2 py-1 text-(length:--type-xs) text-destructive">
                            {props.overview.t("settings-plugins-panel_error", { error: String(error) })}
                          </Text>
                        );
                      }
                    }}
                  </ErrorBoundary>
                </View>
              )}
            </Each>
          </Popover>
        </If>
      </View>
      <If when={pluginError()}>
        {(message) => (
          <View class="flex-row items-center gap-2 px-2 pb-1">
            <Icon name="alert-circle" tone="destructive" />
            <Text testID={`devices-tracker-feedback-${id()}`} role="alert"
              class="min-w-0 flex-1 text-(length:--type-sm) text-destructive">
              {message()}
            </Text>
            <IconButton class={touchIcon} size="sm" icon="close"
              accessibilityLabel={props.overview.t("devices-dismiss")}
              tooltip={<Tooltip label={props.overview.t("devices-dismiss")} />}
              onPress={() => pluginError.set(null)} />
          </View>
        )}
      </If>
    </View>
  );
}

interface TrackerRowProps {
  overview: DevicesOverviewTabProps;
  tracker: TrackerManagementSnapshot;
  summary?: TrackerSummary | null;
  receiverOnline?: boolean;
  controls?: (name: () => string) => JSX.Element;
}

function buildTrackerPluginContext(
  tracker: TrackerManagementSnapshot,
  summary: TrackerSummary | null | undefined,
  online: boolean,
  metadata?: DeviceMetadata,
): PluginTrackerContext | null {
  if (!summary) return null;
  const info = metadata?.trackers[tracker.persistentId];
  return {
    key: summary.key,
    persistentId: tracker.persistentId,
    connected: online,
    manufacturer: info?.manufacturer ?? undefined,
    model: info?.model?.trim() || undefined,
    capabilities: summarizeTrackerCapabilities(tracker.capabilities),
  };
}

function TrackerRow(props: TrackerRowProps) {
  const tracker = () => props.tracker;
  const id = () => tracker().persistentId;
  const name = computed(() => trackerDisplayName(tracker(), props.overview.trackers, props.overview.metadata));
  const external = () => tracker().capabilities.link === "external";
  const online = () => tracker().online && props.receiverOnline !== false;
  const battery = () => tracker().batteryPct! / 100;
  const charging = () => (props.summary?.batteryVolts ?? 0) > 4.3;
  const detailsLabel = computed(() => props.overview.t("devices-details", { name: name() }));
  const pluginOpen = signal(false);
  const pluginBusy = signal(false);
  const pluginError = signal<string | null>(null);
  let mounted = true;
  cleanup(() => { mounted = false; });
  const trackerPluginContext = computed<PluginTrackerContext | null>(() =>
    buildTrackerPluginContext(tracker(), props.summary, online(), props.overview.metadata),
  );
  const matchedPluginActions = computed(() => {
    if (props.controls || external()) return [];
    const ctx = trackerPluginContext();
    if (!ctx) return [];
    return trackerMenuPluginActions().filter((action) => {
      if (!action.matches) return true;
      try {
        return action.matches(ctx);
      } catch {
        return false;
      }
    });
  });
  const menuLabel = computed(() => props.overview.t("devices-row-more", { name: name() }));
  async function runRowPluginAction(action: PluginTrackerMenuAction) {
    pluginOpen.set(false);
    const ctx = trackerPluginContext();
    if (!ctx || pluginBusy()) return;
    pluginBusy.set(true);
    pluginError.set(null);
    try {
      await executePluginMenuAction(
        action,
        ctx,
        props.overview.t("settings-profiles-cancel"),
      );
    } catch (error) {
      if (mounted) pluginError.set(formatActionError(error, props.overview.t));
    } finally {
      if (mounted) pluginBusy.set(false);
    }
  }
  const status = computed(() => {
    if (!online()) return { tone: "disconnected", key: "tracker-status-disconnected" } as const;
    if (props.summary === null) return { tone: undefined, key: "tracker-status-none" };
    return { tone: "ok", key: "dongle-status-connected" } as const;
  });
  const glow = computed(() => trackerGlowStyle(props.overview.velocityFor?.(id()) ?? 0));
  const assignedPart = computed(() => {
    const bone = props.summary?.assignedBone;
    return bone ? trackerBoneLabel(props.overview.t, bone) : null;
  });
  return (
    <View class="border-t border-border pt-1.5">
      <View class={`${actions} rounded-lg border border-transparent px-2 py-1.5 ${trackerGlowMotion}`} style={glow()} testID={`devices-tracker-${id()}`}>
        <View class="min-w-36 flex-1 gap-1">
          <View class="flex-row flex-wrap items-center gap-1.5">
            <Text class="min-w-0 shrink font-medium">{name()}</Text>
            <If when={assignedPart()}>
              {(part) => <Badge testID={`devices-tracker-part-${id()}`} class="self-center" label={part()} />}
            </If>
          </View>
          <View class={actions}>
            <If when={online() ? props.summary : null} else={
              <Badge class="self-center" status={status().tone} label={props.overview.t(status().key)} />
            }>
              {(entry) => <TrackerStatusBadge tracker={entry()} t={props.overview.t} showTelemetry={false} />}
            </If>
            <If when={!external()}>
              <If when={tracker().batteryPct != null}>
                <View class="flex-row items-center gap-1">
                  <Icon name={batteryLevelIcon(battery(), charging())} tone={batteryLevelTone(battery(), charging())} />
                  <Text class={metric}>{props.overview.t("devices-battery-value", { value: Math.round(tracker().batteryPct!) })}</Text>
                </View>
              </If>
              <If when={tracker().rssiDbm != null}>
                <View class="flex-row items-center gap-1">
                  <Icon name={signalLevelIcon(tracker().rssiDbm)} tone={signalLevelTone(tracker().rssiDbm)} />
                  <Text class={metric}>{props.overview.t("devices-rssi-value", { value: tracker().rssiDbm! })}</Text>
                </View>
              </If>
            </If>
          </View>
        </View>
        <If when={!external()}>
          <View class={`max-w-full ${actions}`}>
            {props.controls?.(name)}
            <If when={!props.controls && props.overview.onOpenFirmwareFor && online() && tracker().capabilities.firmwareUpdate.espArduinoOta === "available"}>
              <Button class={touch} testID={`devices-firmware-${id()}`} label={props.overview.t("firmware-update-title")} onPress={() => props.overview.onOpenFirmwareFor?.(id())} />
            </If>
            <If when={!props.controls && matchedPluginActions().length > 0}>
              <Popover open={pluginOpen()} align="end" onOpenChange={(event) => pluginOpen.set(event.open)} popupClass="w-60 gap-0 p-1"
                trigger={<IconButton class={touchIcon} testID={`devices-tracker-more-${id()}`} icon="more" hasPopup expanded={pluginOpen()}
                  accessibilityLabel={menuLabel()} tooltip={<Tooltip label={menuLabel()} />} disabled={pluginBusy()} />}>
                <Each of={matchedPluginActions()} key={(action) => action.id}>
                  {(action) => (
                    <View>
                      <ErrorBoundary
                        fallback={(error) => (
                          <Text class="px-2 py-1 text-(length:--type-xs) text-destructive">
                            {props.overview.t("settings-plugins-panel_error", { error: String(error) })}
                          </Text>
                        )}
                      >
                        {() => {
                          try {
                            const item = action();
                            const ctx = trackerPluginContext();
                            if (!ctx) return null;
                            const label = typeof item.label === "function" ? item.label() : item.label;
                            const isDisabled = pluginBusy() || Boolean(item.disabled?.(ctx));
                            const icon = item.icon && isIconName(item.icon) ? item.icon : undefined;
                            const destructive = item.tone === "destructive" || item.destructive === true;
                            return (
                              <Button
                                class={`${menuItem}${destructive ? " text-destructive hover:text-destructive" : ""}`}
                                variant="ghost"
                                size="sm"
                                icon={icon}
                                iconTone={destructive ? "destructive" : "foreground"}
                                testID={item.testID ?? `devices-plugin-tracker-${item.id}-${id()}`}
                                label={label}
                                disabled={isDisabled}
                                onPress={() => { void runRowPluginAction(item); }}
                              />
                            );
                          } catch (error) {
                            return (
                              <Text class="px-2 py-1 text-(length:--type-xs) text-destructive">
                                {props.overview.t("settings-plugins-panel_error", { error: String(error) })}
                              </Text>
                            );
                          }
                        }}
                      </ErrorBoundary>
                    </View>
                  )}
                </Each>
              </Popover>
            </If>
            <If when={props.summary}>
              <IconButton class={touchIcon} icon="chevron-right" testID={`devices-tracker-details-${id()}`}
                accessibilityLabel={detailsLabel()} tooltip={<Tooltip label={detailsLabel()} />} onPress={() => props.overview.onOpenTracker(id())} />
            </If>
          </View>
        </If>
      </View>
      <If when={!props.controls && pluginError()}>
        {(message) => (
          <View class="flex-row items-center gap-2 px-2 pb-1">
            <Icon name="alert-circle" tone="destructive" />
            <Text testID={`devices-tracker-feedback-${id()}`} role="alert"
              class="min-w-0 flex-1 text-(length:--type-sm) text-destructive">
              {message()}
            </Text>
            <IconButton class={touchIcon} size="sm" icon="close"
              accessibilityLabel={props.overview.t("devices-dismiss")}
              tooltip={<Tooltip label={props.overview.t("devices-dismiss")} />}
              onPress={() => pluginError.set(null)} />
          </View>
        )}
      </If>
    </View>
  );
}

const rowCommands = {
  identify: { id: "identify", icon: "zap", tone: undefined },
  enterWomSleep: { id: "sleep", icon: "moon", tone: "warning-text" },
  shutdown: { id: "shutdown", icon: "power", tone: "destructive" },
} as const;
type TrackerCommand = keyof typeof rowCommands;
const maintenance = [
  { action: "reboot", icon: "rotate-ccw", tone: "warning-text" },
  { action: "enterDfu", icon: "usb", tone: "warning-text" },
  { action: "relayDiagnostics", icon: "activity", tone: "foreground" },
  { action: "clearAllPairings", icon: "trash", tone: "destructive" },
] as const;
type Maintenance = typeof maintenance[number]["action"];
type Batch = TrackerCommand;
const labels = {
  identify: "devices-identify",
  enterWomSleep: "devices-sleep",
  shutdown: "devices-shutdown",
  reboot: "devices-reboot",
  enterDfu: "devices-update-mode",
  relayDiagnostics: "devices-relay-diagnostics",
  clearAllPairings: "devices-clear-all",
};

interface ReceiverCardProps {
  receiver: ReceiverManagementSnapshot;
  summaries: ReadonlyMap<string, TrackerSummary>;
  paired: readonly TrackerManagementSnapshot[];
  overview: DevicesOverviewTabProps;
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

function sameDonglePluginContext(a: PluginDongleContext, b: PluginDongleContext): boolean {
  if (a === b) return true;
  return a.id === b.id
    && a.connected === b.connected
    && a.manufacturer === b.manufacturer
    && a.model === b.model
    && a.board === b.board
    && sameReceiverCaps(a.capabilities, b.capabilities);
}

function sameStringSet(a: ReadonlySet<string>, b: ReadonlySet<string>): boolean {
  if (a === b) return true;
  if (a.size !== b.size) return false;
  for (const item of a) {
    if (!b.has(item)) return false;
  }
  return true;
}

function ReceiverCard(props: ReceiverCardProps) {
  const rx = () => props.receiver;
  const serial = () => rx().serial;
  const caps = () => rx().capabilities;
  const isSlimeNrf = () => isSlimeNrfFamily(caps().family);
  const name = () => receiverDisplayName(rx(), props.overview.metadata);
  const t: Translate = (key, args) => props.overview.t(key, args);
  const pairing = signal(false);
  const more = signal(false);
  const pending = signal<string | null>(null);
  const feedback = signal<{ kind: "error" | "ok"; text: string } | null>(null);
  const supported = computed(() =>
    isSlimeNrf()
      ? []
      : maintenance.filter(({ action }) => caps().actions[action === "relayDiagnostics" ? "relayDiag" : action]),
  );
  const receiverPluginContext = computed<PluginDongleContext>(() => {
    const current = rx();
    const byDongleId = current.dongleId ? props.overview.metadata?.dongles[current.dongleId] : undefined;
    const bySerial = props.overview.metadata?.dongles[current.serial];
    return {
      id: current.dongleId ?? current.serial,
      connected: current.online,
      manufacturer: byDongleId?.manufacturer ?? bySerial?.manufacturer ?? undefined,
      model: byDongleId?.model?.trim() || bySerial?.model?.trim() || undefined,
      board: byDongleId?.board?.trim() || bySerial?.board?.trim() || undefined,
      capabilities: summarizeReceiverCapabilities(current.capabilities),
    };
  }, { equals: sameDonglePluginContext });
  const matchedOverviewPluginPanels = computed(() => {
    const ctx = receiverPluginContext();
    return donglePluginPanels().filter((panel) => {
      if (panel.placement !== "overview" && panel.placement !== "both") return false;
      if (!panel.matches) return true;
      try {
        return panel.matches(ctx);
      } catch {
        return false;
      }
    });
  });
  const overviewTogglePanels = computed(() =>
    matchedOverviewPluginPanels().filter((panel) => panel.overviewToggle !== undefined),
  );
  const matchedOverviewTogglePanelIds = computed(
    () => new Set(overviewTogglePanels().map((panel) => panel.id)),
    { equals: sameStringSet },
  );
  let lastOverviewPanelStates: ReadonlyMap<string, boolean> = new Map();
  const overviewPanelStates = linkedSignal<ReadonlyMap<string, boolean>>(() => {
    const activeIds = matchedOverviewTogglePanelIds();
    const next = new Map<string, boolean>();
    for (const [id, open] of lastOverviewPanelStates.entries()) {
      if (activeIds.has(id)) next.set(id, open);
    }
    lastOverviewPanelStates = next;
    return next;
  });
  const isOverviewPanelOpen = (panelId: string) =>
    matchedOverviewTogglePanelIds().has(panelId) && overviewPanelStates().get(panelId) === true;
  const hasMountedOverviewPanel = (panelId: string) =>
    matchedOverviewTogglePanelIds().has(panelId) && overviewPanelStates().has(panelId);
  function toggleOverviewPanel(panelId: string) {
    if (!reduceMotion()) LayoutAnimation.configureNext(LayoutAnimation.create(160, "easeInEaseOut", "opacity"));
    overviewPanelStates.update((prev) => {
      const next = new Map(prev);
      next.set(panelId, prev.get(panelId) !== true);
      lastOverviewPanelStates = next;
      return next;
    });
  }
  const matchedPluginReceiverActions = computed(() => {
    const ctx = receiverPluginContext();
    return receiverMenuPluginActions().filter((action) => {
      if (!action.matches) return true;
      try {
        return action.matches(ctx);
      } catch {
        return false;
      }
    });
  });
  const canUpdate = () => {
    if (!props.overview.onOpenFirmwareFor) return false;
    const fw = caps().firmwareUpdate;
    if (fw === "none") return false;
    if (!isSlimeNrf()) return true;
    return typeof fw === "object" && "wiredOnly" in fw && getPlatformCapabilities().wiredUf2AndOpenDfu;
  };

  effect(() => {
    if (feedback()?.kind !== "ok") return;
    const timer = setTimeout(() => feedback.set(null), 4000);
    cleanup(() => clearTimeout(timer));
  });

  function sent(action: Maintenance | TrackerCommand, errors?: string[]) {
    feedback.set(errors?.length
      ? { kind: "error", text: errors.join("\n") }
      : { kind: "ok", text: t("devices-command-sent", { action: t(labels[action]) }) });
  }

  let mounted = true;
  cleanup(() => { mounted = false; });

  function summary(id: string) {
    const row = props.summaries.get(id);
    return row && (row.dongleId == null || receiverMatchesDongleId(rx(), row.dongleId)) ? row : null;
  }
  function awake(tracker: TrackerManagementSnapshot) {
    const status = summary(tracker.persistentId)?.status;
    return rx().online && tracker.online && status?.kind === "Active" && status.status === "Ok";
  }
  function supports(tracker: TrackerManagementSnapshot, action: TrackerCommand) {
    return supportsWirelessCommand(rx(), tracker, action);
  }
  function commandTarget(tracker: TrackerManagementSnapshot, action: TrackerCommand) {
    return wirelessCommandTarget(rx(), tracker, summary(tracker.persistentId), action);
  }
  function targets(action: Batch) {
    const result = [];
    for (const tracker of props.paired) {
      const target = commandTarget(tracker, action);
      if (target) result.push(target);
    }
    return result;
  }
  const identify = computed(() => targets("identify"));
  const sleep = computed(() => targets("enterWomSleep"));
  const shutdown = computed(() => targets("shutdown"));

  async function run(id: string, execute: (controller: DeviceManagementController) => Promise<void>) {
    if (pending()) return;
    pending.set(id);
    feedback.set(null);
    try {
      await execute(props.overview.controller);
    } catch (error) {
      feedback.set({ kind: "error", text: formatActionError(error, t) });
    } finally {
      pending.set(null);
    }
  }

  async function confirm(action: Maintenance, description: string) {
    const label = t(labels[action]);
    const choice = await AlertDialog.show({
      title: label, description,
      actions: [
        { id: "cancel", label: t("settings-profiles-cancel"), role: "cancel" },
        { id: action, label, role: action === "clearAllPairings" ? "destructive" : "default" },
      ],
      closeOnEscape: true,
    });
    return mounted && choice.action === action;
  }

  function batch(action: Batch) {
    const frozen = action === "identify" ? identify() : action === "enterWomSleep" ? sleep() : shutdown();
    if (!frozen.length) return;
    void run(action, async (controller) => {
      if (action === "enterWomSleep" || action === "shutdown") {
        const single = frozen.length === 1 && props.paired.find((row) => row.persistentId === frozen[0].wireless.persistentId);
        const confirmed = await confirmReceiverPowerAction({
          t,
          action,
          count: frozen.length,
          singleName: single ? trackerDisplayName(single, props.overview.trackers, props.overview.metadata) : undefined,
        });
        if (!confirmed || !mounted) return;
        const current = action === "enterWomSleep" ? sleep() : shutdown();
        if (controller !== props.overview.controller || !frozen.every((target) => current.some((live) => sameTarget(target, live)))) {
          throw new Error("targetChanged");
        }
      }
      const results = await controller.executeBatchActions(frozen, action);
      const errors: string[] = [];
      results.forEach((result, index) => {
        const target = frozen[index];
        if ("Err" in result && target) {
          errors.push(`${target.wireless.persistentId}: ${formatActionError(result.Err, t)}`);
        }
      });
      sent(action, errors);
    });
  }

  function send(action: TrackerCommand, tracker: TrackerManagementSnapshot, trackerName: string) {
    const target = commandTarget(tracker, action);
    if (!target) return;
    void run(`${action}:${tracker.persistentId}`, async (controller) => {
      if (action === "enterWomSleep" || action === "shutdown") {
        const confirmed = await confirmReceiverPowerAction({
          t,
          action,
          count: 1,
          singleName: trackerName,
        });
        if (!confirmed || !mounted) return;
        const current = props.paired.find((row) => row.persistentId === tracker.persistentId);
        const live = current && commandTarget(current, action);
        if (controller !== props.overview.controller || !live || !sameTarget(target, live)) throw new Error("targetChanged");
      }
      await controller.executeAction({ tracker: { target, action } });
      sent(action);
    });
  }

  function maintain(action: Maintenance) {
    more.set(false);
    const receiverSerial = serial();
    void run(action, async (controller) => {
      if (action !== "relayDiagnostics" && !await confirm(action, t(`${labels[action]}-warning`, { serial: receiverSerial }))) return;
      if (controller !== props.overview.controller || !rx().online || !supported().some((item) => item.action === action)) throw new Error("targetChanged");
      await controller.executeAction({ receiver: { receiverSerial, action } });
      sent(action);
    });
  }

  function runPluginReceiverAction(action: PluginReceiverMenuAction) {
    more.set(false);
    const ctx = receiverPluginContext();
    void run(`plugin:${action.id}`, async () => {
      const { executed } = await executePluginMenuAction(action, ctx, t("settings-profiles-cancel"));
      if (
        mounted
        && executed
        && !action.id.endsWith(".rx-batch-commands")
        && receiverMenuPluginActions().includes(action)
      ) {
        const label = typeof action.label === "function" ? action.label() : action.label;
        feedback.set({ kind: "ok", text: t("devices-command-sent", { action: label }) });
      }
    });
  }

  function PairedActions(row: { tracker: TrackerManagementSnapshot; name: string }) {
    const open = signal(false);
    const id = () => row.tracker.persistentId;
    const isSlimeNrfRow = () => isSlimeNrf() || isSlimeNrfFamily(row.tracker.capabilities.family);
    const menuLabel = computed(() => t("devices-row-more", { name: row.name }));
    const calibrate = computed(() => !isSlimeNrfRow()
      && !!props.overview.onStartCalibrationFor
      && findVisibleDevicesWorkspaceTab("calibration") !== undefined
      && Object.values(row.tracker.capabilities.calibrations).includes("available"));
    const update = computed(() => {
      if (isSlimeNrfRow() || !props.overview.onOpenFirmwareFor) return false;
      const fw = row.tracker.capabilities.firmwareUpdate;
      return ((fw.esbApp || fw.esbBootloader) && hasFirmwarePluginForMethod("esbOta"))
        || fw.espArduinoOta === "available";
    });
    const sleep = () => !isSlimeNrfRow() && supports(row.tracker, "enterWomSleep");
    const canShutdown = () => !isSlimeNrfRow() && supports(row.tracker, "shutdown");
    const toolsDisabled = () => !!pending() || !rx().online || !row.tracker.online;
    const trackerPluginContext = computed<PluginTrackerContext | null>(() =>
      buildTrackerPluginContext(
        row.tracker,
        summary(row.tracker.persistentId),
        rx().online && row.tracker.online,
        props.overview.metadata,
      ),
    );
    const matchedPluginTrackerActions = computed(() => {
      const ctx = trackerPluginContext();
      if (!ctx) return [];
      return trackerMenuPluginActions().filter((action) => {
        if (!action.matches) return true;
        try {
          return action.matches(ctx);
        } catch {
          return false;
        }
      });
    });

    function runPluginTrackerAction(action: PluginTrackerMenuAction) {
      open.set(false);
      const ctx = trackerPluginContext();
      if (!ctx) return;
      void run(`plugin:${action.id}:${id()}`, async () => {
        await executePluginMenuAction(action, ctx, t("settings-profiles-cancel"));
      });
    }

    function command(action: TrackerCommand) {
      const item = rowCommands[action];
      return (
        <Button class={action === "identify" ? touch : `${menuItem}${item.tone === "destructive" ? " text-destructive hover:text-destructive" : ""}`}
          size="sm" variant={action === "identify" ? "secondary" : "ghost"}
          icon={item.icon} iconTone={item.tone} testID={`devices-paired-${item.id}-${id()}`}
          label={t(labels[action])} accessibilityLabel={`${t(labels[action])}: ${row.name}`}
          disabled={!!pending() || !commandTarget(row.tracker, action)} busy={pending() === `${action}:${id()}`}
          onPress={() => { open.set(false); send(action, row.tracker, row.name); }} />
      );
    }

    const inlinePluginIdentify = computed(() =>
      isSlimeNrfRow()
        ? matchedPluginTrackerActions().find((action) => action.id.endsWith(".tracker-identify")) ?? null
        : null,
    );
    const menuPluginTrackerActions = computed(() => {
      const promoted = inlinePluginIdentify();
      return promoted
        ? matchedPluginTrackerActions().filter((action) => action.id !== promoted.id)
        : matchedPluginTrackerActions();
    });

    const hasBuiltInMore = () => calibrate() || update() || sleep() || canShutdown();

    return (
      <>
        <If when={!isSlimeNrfRow() && supports(row.tracker, "identify")}>{command("identify")}</If>
        <If when={inlinePluginIdentify()}>
          {(entry) => {
            const label = computed(() => {
              const item = entry();
              return typeof item.label === "function" ? item.label() : item.label;
            });
            const isDisabled = computed(() => {
              const ctx = trackerPluginContext();
              return !!pending() || !ctx || Boolean(entry().disabled?.(ctx));
            });
            return (
              <Button
                class={touch}
                size="sm"
                variant="secondary"
                icon="zap"
                testID={`devices-paired-identify-${id()}`}
                label={label()}
                accessibilityLabel={`${label()}: ${row.name}`}
                disabled={isDisabled()}
                busy={pending() === `plugin:${entry().id}:${id()}`}
                onPress={() => runPluginTrackerAction(entry())}
              />
            );
          }}
        </If>
        <If when={hasBuiltInMore() || menuPluginTrackerActions().length > 0}>
          <Popover open={open()} align="end" onOpenChange={(event) => open.set(event.open)} popupClass="w-60 gap-0 p-1"
            trigger={<IconButton class={touchIcon} testID={`devices-paired-more-${id()}`} icon="more" hasPopup expanded={open()}
              accessibilityLabel={menuLabel()} tooltip={<Tooltip label={menuLabel()} />} disabled={!!pending()} />}>
            <If when={calibrate()}>
              <Button class={menuItem} variant="ghost" size="sm" icon="sliders" testID={`devices-calibrate-${id()}`}
                label={t("settings-serial-calibrate")} disabled={toolsDisabled()}
                onPress={() => { open.set(false); props.overview.onStartCalibrationFor?.(id()); }} />
            </If>
            <If when={update()}>
              <Button class={menuItem} variant="ghost" size="sm" icon="download" testID={`devices-firmware-${id()}`}
                label={t("firmware-update-title")} disabled={toolsDisabled()}
                onPress={() => { open.set(false); props.overview.onOpenFirmwareFor?.(id()); }} />
            </If>
            <If when={sleep()}>{command("enterWomSleep")}</If>
            <If when={canShutdown()}>
              <View class={calibrate() || update() || sleep() ? "border-t border-border mt-1 pt-1" : undefined}>
                {command("shutdown")}
              </View>
            </If>
            <If when={menuPluginTrackerActions().length > 0}>
              <View class={hasBuiltInMore() ? "border-t border-border mt-1 pt-1" : undefined}>
                <Each of={menuPluginTrackerActions()} key={(action) => action.id}>
                  {(action) => (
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
                            const item = action();
                            const ctx = trackerPluginContext();
                            if (!ctx) return null;
                            const label = typeof item.label === "function" ? item.label() : item.label;
                            const isDisabled = !!pending() || Boolean(item.disabled?.(ctx));
                            const icon = item.icon && isIconName(item.icon) ? item.icon : undefined;
                            const destructive = item.tone === "destructive" || item.destructive === true;
                            return (
                              <Button
                                class={`${menuItem}${destructive ? " text-destructive hover:text-destructive" : ""}`}
                                variant="ghost"
                                size="sm"
                                icon={icon}
                                iconTone={destructive ? "destructive" : "foreground"}
                                testID={item.testID ?? `devices-plugin-tracker-${item.id}-${id()}`}
                                label={label}
                                disabled={isDisabled}
                                onPress={() => runPluginTrackerAction(item)}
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
      </>
    );
  }

  return (
    <Card testID={`devices-receiver-${serial()}`} class="min-w-0 gap-3">
      <CardHeader>
        <View class="flex-row items-center gap-2">
          <View class={`min-w-0 flex-1 ${actions}`}>
            <CardTitle class="min-w-24 flex-1">{name()}</CardTitle>
            <Badge class="self-center" status={rx().online ? "ok" : "disconnected"} label={t(rx().online ? "dongle-status-connected" : "dongle-status-disconnected")} />
            <If when={caps().channels.remoteForwarded}><Badge class="self-center" label={t("devices-remote-forwarded")} /></If>
          </View>
          <Button class={touch} variant="ghost" testID={`devices-details-${serial()}`} label={t("overlay-details")}
            onPress={() => props.overview.onOpenDongle(rx().dongleId ?? serial())} />
          <If when={(rx().online && supported().length > 0) || matchedPluginReceiverActions().length > 0}>
            <Popover open={more()} align="end" onOpenChange={(event) => more.set(event.open)} popupClass="w-60 gap-0 p-1"
              trigger={<IconButton class={touchIcon} testID={`devices-more-${serial()}`} icon="more" hasPopup expanded={more()}
                accessibilityLabel={t("navbar-more")} tooltip={<Tooltip label={t("navbar-more")} />} disabled={!!pending()} />}>
              <If when={rx().online}>
                <Each of={supported()} key={(item) => item.action}>
                  {(item, index) => (
                    <View class={index() > 0 && item().action === "clearAllPairings" ? "border-t border-border mt-1 pt-1" : undefined}>
                      <Button class={`${menuItem}${item().tone === "destructive" ? " text-destructive hover:text-destructive" : ""}`}
                        variant="ghost" icon={item().icon} iconTone={item().tone}
                        testID={`devices-${item().action}-${serial()}`} label={t(labels[item().action])}
                        disabled={!!pending()} onPress={() => maintain(item().action)} />
                    </View>
                  )}
                </Each>
              </If>
              <If when={matchedPluginReceiverActions().length > 0}>
                <View class={rx().online && supported().length > 0 ? "border-t border-border mt-1 pt-1" : undefined}>
                  <Each of={matchedPluginReceiverActions()} key={(action) => action.id}>
                    {(action) => (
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
                              const item = action();
                              const ctx = receiverPluginContext();
                              const label = typeof item.label === "function" ? item.label() : item.label;
                              const isDisabled = !!pending() || Boolean(item.disabled?.(ctx));
                              const icon = item.icon && isIconName(item.icon) ? item.icon : undefined;
                              const destructive = item.tone === "destructive" || item.destructive === true;
                              return (
                                <Button
                                  class={`${menuItem}${destructive ? " text-destructive hover:text-destructive" : ""}`}
                                  variant="ghost"
                                  icon={icon}
                                  iconTone={destructive ? "destructive" : "foreground"}
                                  testID={item.testID ?? `devices-plugin-rx-${item.id}-${serial()}`}
                                  label={label}
                                  disabled={isDisabled}
                                  onPress={() => runPluginReceiverAction(item)}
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
        <View class={actions}>
          <If when={name() !== serial()}><CardDescription>{serial()}</CardDescription></If>
          <Badge class="self-center" label={t(protocolFamilyLabelKey(caps().family))} />
          <If when={rx().firmwareVersion}><CardDescription>{rx().firmwareVersion}</CardDescription></If>
          <CardDescription>{t("devices-online-count", { count: props.paired.filter(awake).length })}</CardDescription>
          <If when={!isOverviewPanelOpen(`${SLIMENRF_EXTENSION_ID}.channel`) && rx().channel.currentChannel != null}>
            <Badge class="self-center" testID={`devices-channel-badge-${serial()}`} label={t("devices-channel-current", { channel: rx().channel.currentChannel! })} />
          </If>
        </View>
      </CardHeader>
      <If when={(rx().online && canStartPairing(caps())) || canUpdate() || overviewTogglePanels().length > 0}>
        <View class={actions}>
          <If when={rx().online && canStartPairing(caps())}>
            <Button class={touch} variant="primary" icon="plus" testID={`devices-pair-${serial()}`} label={t("devices-pair")} onPress={() => pairing.set(true)} />
          </If>
          <Each of={overviewTogglePanels()} key={(panel) => panel.id}>
            {(panel) => (
              <ErrorBoundary
                fallback={(error) => (
                  <Text class="text-(length:--type-xs) text-destructive">
                    {t("settings-plugins-panel_error", { error: String(error) })}
                  </Text>
                )}
              >
                {() => {
                  const entry = panel();
                  const toggle = entry.overviewToggle!;
                  const ctx = receiverPluginContext();
                  const label = typeof toggle.label === "function" ? toggle.label() : toggle.label;
                  const icon = toggle.icon && isIconName(toggle.icon) ? toggle.icon : undefined;
                  const testID = toggle.testID ? toggle.testID(ctx) : `devices-plugin-toggle-${entry.id}-${serial()}`;
                  return (
                    <Button
                      class={touch}
                      icon={icon}
                      testID={testID}
                      label={label}
                      expanded={isOverviewPanelOpen(entry.id)}
                      onPress={() => toggleOverviewPanel(entry.id)}
                    />
                  );
                }}
              </ErrorBoundary>
            )}
          </Each>
          <If when={canUpdate()}>
            <Button class={touch} icon="download" testID={`devices-firmware-${serial()}`} label={t("firmware-update-title")}
              onPress={() => props.overview.onOpenFirmwareFor?.(serial())} />
          </If>
        </View>
      </If>
      <If when={feedback()}>
        {(notice) => (
          <View class="flex-row items-center gap-2">
            <Icon name={notice().kind === "error" ? "alert-circle" : "check"} tone={notice().kind === "error" ? "destructive" : "success"} />
            <Text testID={`devices-feedback-${serial()}`} role={notice().kind === "error" ? "alert" : undefined}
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
      <If when={rx().online}>
        <If when={caps().pairing === "physicalButtonOnly"}><CardDescription>{t("devices-pair-physical")}</CardDescription></If>
        <If when={caps().pairing === "clearOnlyV3"}><CardDescription>{t("devices-pair-clear-only")}</CardDescription></If>
      </If>
      <If when={matchedOverviewPluginPanels().length > 0}>
        <Each of={matchedOverviewPluginPanels()} key={(panel) => panel.id}>
          {(panel) => {
            const isToggled = () => panel().overviewToggle !== undefined;
            const shouldMount = () => !isToggled() || hasMountedOverviewPanel(panel().id);
            const isOpen = () => !isToggled() || isOverviewPanelOpen(panel().id);
            return (
              <If when={shouldMount()}>
                <View
                  testID={`devices-plugin-overview-panel-${panel().id}-${serial()}`}
                  class={isOpen() ? undefined : "hidden"}
                >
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
                    {() => panel().render(receiverPluginContext())}
                  </ErrorBoundary>
                </View>
              </If>
            );
          }}
        </Each>
      </If>
      <If when={pairing()}>
        <PairingDialog receiver={rx()} controller={props.overview.controller} t={t} metadata={props.overview.metadata}
          pairedCount={rx().pairedSlotCount ?? Math.max(props.paired.length,
            props.overview.dongles.find((entry) => receiverMatchesDongleId(rx(), entry.id))?.pairedCount ?? 0)}
          canOpenTracker={(id) => !!summary(id)} onOpenTracker={props.overview.onOpenTracker}
          onClose={() => pairing.set(false)} />
      </If>
      <If when={props.paired.length > 0}>
        <View class="gap-2 border-t border-border pt-3">
          <View class="flex-wrap gap-2 sm:flex-row sm:items-center">
            <Text class="font-medium sm:min-w-32 sm:flex-1">{t("dongle-settings-paired_trackers")}</Text>
            <If when={!isSlimeNrf() && props.paired.some((tracker) => supports(tracker, "identify"))}>
              <Button class={touch} size="sm" variant="secondary" testID={`devices-identify-all-${serial()}`} icon="zap"
                label={t("devices-identify-all", { count: identify().length })}
                busy={pending() === "identify"} disabled={!!pending() || !identify().length} onPress={() => batch("identify")} />
            </If>
            <If when={!isSlimeNrf() && props.paired.some((tracker) => supports(tracker, "enterWomSleep"))}>
              <Button class={touch} size="sm" variant="warning" testID={`devices-sleep-all-${serial()}`} icon="moon"
                label={t("devices-sleep-all", { count: sleep().length })}
                busy={pending() === "enterWomSleep"} disabled={!!pending() || !sleep().length} onPress={() => batch("enterWomSleep")} />
            </If>
            <If when={!isSlimeNrf() && caps().remoteTrackerCommands.shutdown && props.paired.some((tracker) => supports(tracker, "shutdown"))}>
              <Button class={touch} size="sm" variant="destructive" testID={`devices-shutdown-all-${serial()}`} icon="power"
                label={t("devices-shutdown-all", { count: shutdown().length })}
                busy={pending() === "shutdown"} disabled={!!pending() || !shutdown().length} onPress={() => batch("shutdown")} />
            </If>
          </View>
          <Each of={props.paired} key={(tracker) => tracker.persistentId}>
            {(tracker) => (
              <TrackerRow overview={props.overview} tracker={tracker()} receiverOnline={rx().online}
                summary={summary(tracker().persistentId)}
                controls={(displayName) => <PairedActions tracker={tracker()} name={displayName()} />} />
            )}
          </Each>
        </View>
      </If>
    </Card>
  );
}
