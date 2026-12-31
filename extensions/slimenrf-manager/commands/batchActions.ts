import {
  DEFAULT_SLIMENRF_PLUGIN_ID,
  findManagedReceiver,
  findManagedTracker,
  findWiredUsbTracker,
  isSlimeNrfFamily,
  readSlimeNrfReceiverExtension,
  readSlimeNrfTrackerExtension,
  sameTarget,
  SLIMENRF_NAMESPACE,
} from "../helpers";
import type {
  DangoFbtPluginApi,
  DeviceActionOutcome,
  DeviceManagementSnapshot,
  FrozenTrackerTarget,
  PluginDongleContext,
  PluginHostDevices,
  PluginTrackerContext,
  ReceiverManagementSnapshot,
  TcalSetting,
  TrackerManagementSnapshot,
} from "../host";

export type SlimeNrfTrackerCustomCommand = "capabilities" | "meow" | "setTdma" | "setTestMode" | "setTcal";
export type SlimeNrfReceiverCustomCommand = "capabilities" | "setAllTestMode";

type CustomDevices = Pick<PluginHostDevices, "invokeCustom">;

export function invokeSlimeNrfMeow(
  devices: CustomDevices,
  target: FrozenTrackerTarget,
  pluginId = DEFAULT_SLIMENRF_PLUGIN_ID,
): Promise<DeviceActionOutcome> {
  return devices.invokeCustom(
    { kind: "tracker", target },
    { namespace: SLIMENRF_NAMESPACE, command: "meow", lease: "exclusiveControl" },
    { pluginId },
  );
}

export function invokeSlimeNrfTdma(
  devices: CustomDevices,
  target: FrozenTrackerTarget,
  enabled: boolean,
  pluginId = DEFAULT_SLIMENRF_PLUGIN_ID,
): Promise<DeviceActionOutcome> {
  return devices.invokeCustom(
    { kind: "tracker", target },
    {
      namespace: SLIMENRF_NAMESPACE,
      command: "setTdma",
      lease: "exclusiveControl",
      payload: { enabled },
    },
    { pluginId },
  );
}

export function invokeSlimeNrfTestMode(
  devices: CustomDevices,
  target: FrozenTrackerTarget,
  enabled: boolean,
  tps?: number | null,
  pluginId = DEFAULT_SLIMENRF_PLUGIN_ID,
): Promise<DeviceActionOutcome> {
  return devices.invokeCustom(
    { kind: "tracker", target },
    {
      namespace: SLIMENRF_NAMESPACE,
      command: "setTestMode",
      lease: "exclusiveControl",
      payload: tps === undefined ? { enabled } : { enabled, tps },
    },
    { pluginId },
  );
}

export function invokeSlimeNrfAllTestMode(
  devices: CustomDevices,
  receiverSerial: string,
  enabled: boolean,
  tps?: number | null,
  pluginId = DEFAULT_SLIMENRF_PLUGIN_ID,
): Promise<DeviceActionOutcome> {
  return devices.invokeCustom(
    { kind: "receiver", receiverSerial },
    {
      namespace: SLIMENRF_NAMESPACE,
      command: "setAllTestMode",
      lease: "exclusiveControl",
      payload: tps === undefined ? { enabled } : { enabled, tps },
    },
    { pluginId },
  );
}

export function invokeSlimeNrfTcal(
  devices: CustomDevices,
  target: FrozenTrackerTarget,
  setting: TcalSetting,
  enabled: boolean,
  pluginId = DEFAULT_SLIMENRF_PLUGIN_ID,
): Promise<DeviceActionOutcome> {
  return devices.invokeCustom(
    { kind: "tracker", target },
    {
      namespace: SLIMENRF_NAMESPACE,
      command: "setTcal",
      lease: "exclusiveControl",
      payload: { setting, enabled },
    },
    { pluginId },
  );
}

export function querySlimeNrfReceiverCapabilities(
  devices: CustomDevices,
  receiverSerial: string,
  pluginId = DEFAULT_SLIMENRF_PLUGIN_ID,
): Promise<DeviceActionOutcome> {
  return devices.invokeCustom(
    { kind: "receiver", receiverSerial },
    { namespace: SLIMENRF_NAMESPACE, command: "capabilities", lease: "sharedRead" },
    { pluginId },
  );
}

export function querySlimeNrfTrackerCapabilities(
  devices: CustomDevices,
  target: FrozenTrackerTarget,
  pluginId = DEFAULT_SLIMENRF_PLUGIN_ID,
): Promise<DeviceActionOutcome> {
  return devices.invokeCustom(
    { kind: "tracker", target },
    { namespace: SLIMENRF_NAMESPACE, command: "capabilities", lease: "sharedRead" },
    { pluginId },
  );
}

export function supportsSlimeNrfReceiverCommand(
  receiver: ReceiverManagementSnapshot | undefined,
  command: SlimeNrfReceiverCustomCommand,
): boolean {
  if (!receiver?.online || !isSlimeNrfFamily(receiver.capabilities.family)) {
    return false;
  }
  const ext = readSlimeNrfReceiverExtension(receiver.capabilities.extensions);
  if (command === "capabilities") {
    return ext === null || ext.commands === undefined || ext.commands.includes("capabilities");
  }
  if (ext?.setAllTestMode !== undefined) return ext.setAllTestMode;
  if (ext?.commands) return ext.commands.includes("setAllTestMode");
  return typeof receiver.capabilities.pairing === "object"
    && "fullBinary" in receiver.capabilities.pairing
    && receiver.capabilities.remoteTrackerCommands.testMode;
}

export function supportsSlimeNrfTrackerCommand(
  tracker: TrackerManagementSnapshot | undefined,
  snapshot: DeviceManagementSnapshot | undefined,
  command: SlimeNrfTrackerCustomCommand,
  desktopSerialAndFlash: boolean,
): boolean {
  if (!tracker?.online || !tracker.target || !isSlimeNrfFamily(tracker.capabilities.family)) {
    return false;
  }
  const target = tracker.target;
  if ("wifiUdp" in target) return false;
  if ("directSerial" in target && !desktopSerialAndFlash) return false;

  const ext = readSlimeNrfTrackerExtension(tracker.capabilities.extensions);
  const trackerSupports = (() => {
    switch (command) {
      case "capabilities":
        return ext === null || ext.commands === undefined || ext.commands.includes("capabilities");
      case "meow":
        return ext?.meow ?? ext?.commands?.includes("meow") ?? tracker.capabilities.debug.meow;
      case "setTdma":
        return ext?.setTdma ?? ext?.commands?.includes("setTdma") ?? tracker.capabilities.debug.tdma;
      case "setTestMode":
        return ext?.setTestMode ?? ext?.commands?.includes("setTestMode") ?? tracker.capabilities.debug.testMode;
      case "setTcal":
        return ext?.setTcal ?? ext?.commands?.includes("setTcal") ?? tracker.capabilities.calibrations.tcalSettings === "available";
    }
  })();
  if (!trackerSupports) return false;

  if ("wireless" in target) {
    const rx = snapshot?.receivers.find((entry) => entry.serial === target.wireless.receiverSerial);
    if (!rx?.online) return false;
    if (command === "capabilities") return true;
    const remote = rx.capabilities.remoteTrackerCommands;
    switch (command) {
      case "meow":
        return remote.meow;
      case "setTdma":
        return remote.tdma;
      case "setTestMode":
        return remote.testMode;
      case "setTcal":
        return remote.tcalSettings;
    }
  }
  return true;
}

function formatCapabilitiesPayload(outcome: DeviceActionOutcome, emptyText: string): string {
  if (typeof outcome !== "object" || !("customPayload" in outcome)) {
    return emptyText;
  }
  const data = outcome.customPayload.data;
  if (data === null || data === undefined) return emptyText;
  if (typeof data !== "object") return String(data);
  const entries = Object.entries(data as Readonly<Record<string, unknown>>);
  if (entries.length === 0) return emptyText;
  return entries
    .map(([key, value]) => `${key}: ${Array.isArray(value) ? value.join(", ") : String(value)}`)
    .join("\n");
}

function resolveTrackerForContext(
  snapshot: DeviceManagementSnapshot | undefined,
  tracker: PluginTrackerContext,
): TrackerManagementSnapshot | undefined {
  if (!snapshot || !tracker.persistentId) return undefined;
  if (tracker.capabilities?.link === "directUsb") {
    const needle = tracker.persistentId.toLowerCase();
    const directManaged = snapshot.trackers.find(
      (entry) =>
        entry.target !== null
        && "directSerial" in entry.target
        && (entry.persistentId.toLowerCase() === needle
          || entry.target.directSerial.identity.toLowerCase() === needle),
    );
    return directManaged ?? findWiredUsbTracker(snapshot, tracker.persistentId);
  }
  return findManagedTracker(snapshot, tracker.persistentId);
}

function resolveLiveMeowTarget(
  host: DangoFbtPluginApi,
  snapshot: DeviceManagementSnapshot | undefined,
  managed: TrackerManagementSnapshot | undefined,
): FrozenTrackerTarget | null {
  if (
    !managed?.online
    || !managed.target
    || !supportsSlimeNrfTrackerCommand(managed, snapshot, "meow", host.platform.desktopSerialAndFlash)
  ) {
    return null;
  }
  const link = managed.capabilities.link;
  const isWireless =
    "wireless" in managed.target
    || (link !== "external" && "wirelessViaReceiver" in link);
  if (isWireless) {
    const receiverSerial =
      link !== "external" && "wirelessViaReceiver" in link
        ? link.wirelessViaReceiver.receiverSerial
        : ("wireless" in managed.target ? managed.target.wireless.receiverSerial : null);
    if (!receiverSerial) return null;
    const resolved = host.devices.resolveWirelessTrackerTarget?.(receiverSerial, managed.persistentId);
    return resolved && "wireless" in resolved && sameTarget(resolved, managed.target) ? resolved : null;
  }
  return "directSerial" in managed.target ? managed.target : null;
}

/**
 * Registers SlimeNRF-specific tracker and receiver menu actions backed by
 * `host.devices.invokeCustom` under the `"slimenrf"` namespace.
 */
export function registerSlimeNrfCommands(
  host: DangoFbtPluginApi,
  pluginId = DEFAULT_SLIMENRF_PLUGIN_ID,
): () => void {
  let disposed = false;

  const disposeTrackerMeow = host.registerTrackerMenuAction({
    id: `${pluginId}.meow`,
    pluginId,
    label: () => host.i18n.t("devices-meow"),
    icon: "bell",
    order: 20,
    matches: (tracker: PluginTrackerContext) => {
      if (!tracker.connected || !tracker.persistentId) return false;
      if (tracker.capabilities && !isSlimeNrfFamily(tracker.capabilities.family)) return false;
      const snapshot = host.devices.snapshot();
      const managed = resolveTrackerForContext(snapshot, tracker);
      return supportsSlimeNrfTrackerCommand(
        managed,
        snapshot,
        "meow",
        host.platform.desktopSerialAndFlash,
      );
    },
    disabled: (tracker: PluginTrackerContext) => {
      const snapshot = host.devices.snapshot();
      const managed = resolveTrackerForContext(snapshot, tracker);
      return host.devices.busy() || !resolveLiveMeowTarget(host, snapshot, managed);
    },
    onRun: async (tracker: PluginTrackerContext) => {
      if (disposed || host.isExtensionActive?.(pluginId) === false) return;
      const snapshot = host.devices.snapshot();
      const managed = resolveTrackerForContext(snapshot, tracker);
      const target = resolveLiveMeowTarget(host, snapshot, managed);
      if (!target) {
        throw new Error("notConnected");
      }
      await invokeSlimeNrfMeow(host.devices, target, pluginId);
    },
  });

  const disposeReceiverCapabilities = host.registerReceiverMenuAction({
    id: `${pluginId}.capabilities`,
    pluginId,
    label: () => host.i18n.t("slimenrf.capabilities.action"),
    icon: "info",
    order: 80,
    matches: (dongle: PluginDongleContext) => {
      if (!dongle.connected) return false;
      if (dongle.capabilities && !isSlimeNrfFamily(dongle.capabilities.family)) return false;
      const rx = findManagedReceiver(host.devices.snapshot(), dongle.id);
      return supportsSlimeNrfReceiverCommand(rx, "capabilities");
    },
    onRun: async (dongle: PluginDongleContext) => {
      if (disposed || host.isExtensionActive?.(pluginId) === false) return;
      const rx = findManagedReceiver(host.devices.snapshot(), dongle.id);
      if (!rx?.online) {
        throw new Error("notConnected");
      }
      const outcome = await querySlimeNrfReceiverCapabilities(host.devices, rx.serial, pluginId);
      if (disposed || host.isExtensionActive?.(pluginId) === false) return;
      const description = formatCapabilitiesPayload(
        outcome,
        host.i18n.t("slimenrf.capabilities.empty"),
      );
      await host.ui.AlertDialog.show({
        title: host.i18n.t("slimenrf.capabilities.title", { target: rx.serial }),
        description,
        actions: [{ id: "close", label: host.i18n.t("slimenrf.capabilities.close"), role: "cancel" }],
        closeOnEscape: true,
      });
    },
  });

  return () => {
    disposed = true;
    disposeTrackerMeow();
    disposeReceiverCapabilities();
  };
}
