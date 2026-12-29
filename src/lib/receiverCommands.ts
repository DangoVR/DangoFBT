import type {
  DeviceManagementSnapshot,
  FrozenTrackerTarget,
  ReceiverManagementSnapshot,
  RemoteTrackerCommands,
  TrackerManagementSnapshot,
} from "../store/deviceManagement";
import { persistentTrackerId, type TrackerSummary, type Translate } from "../store/types";
import { AlertDialog } from "../ui";

export type WirelessTarget = Extract<FrozenTrackerTarget, { readonly wireless: unknown }>;
export type WirelessTrackerCommand = keyof RemoteTrackerCommands | "enterWomSleep";
export type ReceiverPowerAction = "enterWomSleep" | "shutdown";

export interface ConfirmReceiverPowerActionOptions {
  readonly t: Translate;
  readonly action: ReceiverPowerAction;
  readonly count: number;
  readonly singleName?: string;
  readonly receiverName?: string;
}

export function receiverMatchesDongleId(rx: ReceiverManagementSnapshot, id: string): boolean {
  return id === rx.serial || (Boolean(rx.dongleId) && id === rx.dongleId);
}

export function findManagedReceiver(
  snapshot: DeviceManagementSnapshot | undefined,
  id: string,
): ReceiverManagementSnapshot | undefined {
  return snapshot?.receivers.find((rx) => receiverMatchesDongleId(rx, id));
}

export function sameWirelessTarget(a: FrozenTrackerTarget, b: FrozenTrackerTarget): boolean {
  if (!("wireless" in a) || !("wireless" in b)) return false;
  const left = a.wireless;
  const right = b.wireless;
  return left.receiverSerial === right.receiverSerial
    && left.slot === right.slot
    && left.persistentId === right.persistentId
    && left.rfAddr.length === right.rfAddr.length
    && left.rfAddr.every((byte, i) => byte === right.rfAddr[i]);
}

export function supportsWirelessTrackerCommand(
  rx: ReceiverManagementSnapshot,
  tracker: TrackerManagementSnapshot,
  command: WirelessTrackerCommand,
): boolean {
  const remote = rx.capabilities.remoteTrackerCommands;
  const caps = tracker.capabilities;
  switch (command) {
    case "enterWomSleep":
    case "womSleep":
      return remote.womSleep && caps.power.womSleep;
    case "womTimeout":
      return remote.womTimeout && caps.power.womTimeout;
    case "shutdown":
      return remote.shutdown && caps.power.shutdown;
    case "reboot":
      return remote.reboot && caps.power.reboot;
    case "identify":
      return remote.identify && caps.identify;
    case "unpair":
      return remote.unpair && caps.unpair;
    case "scanImu":
      return remote.scanImu && caps.scanImu;
    case "fusionReset":
      return remote.fusionReset && caps.resets.fusion;
    case "calZro":
      return remote.calZro && caps.calibrations.zro === "available";
    case "calAccel":
      return remote.calAccel && caps.calibrations.accel18pose === "available";
    case "calGyroSens":
      return remote.calGyroSens
        && (caps.calibrations.gyroSensAuto === "available" || caps.calibrations.gyroSensManual === "available");
    case "magToggle":
      return remote.magToggle && caps.calibrations.magToggle === "available";
    case "magCal":
      return remote.magCal && caps.calibrations.magCal === "available";
    case "magAuto":
      return remote.magAuto && caps.calibrations.magOnline === "available";
    case "tcalSettings":
      return remote.tcalSettings && caps.calibrations.tcalSettings === "available";
    case "tcalHeat":
      return remote.tcalHeat && caps.calibrations.tcalHeat === "available";
    case "resetScopes":
      return remote.resetScopes
        && (caps.resets.zro || caps.resets.acc || caps.resets.bat || caps.resets.mag || caps.resets.tcal);
    case "enterDfuUf2":
      return remote.enterDfuUf2 && caps.enterDfu.uf2;
    case "enterDfuBle":
      return remote.enterDfuBle && caps.enterDfu.ble;
    case "testMode":
      return remote.testMode && caps.debug.testMode;
    case "tdma":
      return remote.tdma && caps.debug.tdma;
    case "meow":
      return remote.meow && caps.debug.meow;
  }
}

export function resolveWirelessCommandTarget(
  rx: ReceiverManagementSnapshot | undefined,
  tracker: TrackerManagementSnapshot | undefined,
  summary: TrackerSummary | null | undefined,
  command?: WirelessTrackerCommand,
): WirelessTarget | undefined {
  if (!rx?.online || !tracker?.online || summary?.status.kind !== "Active" || summary.status.status !== "Ok") {
    return undefined;
  }
  const { target, capabilities, persistentId } = tracker;
  const link = capabilities.link;
  if (
    !target
    || !("wireless" in target)
    || link === "external"
    || !("wirelessViaReceiver" in link)
    || link.wirelessViaReceiver.receiverSerial !== rx.serial
    || target.wireless.receiverSerial !== rx.serial
    || target.wireless.slot !== link.wirelessViaReceiver.slot
    || target.wireless.persistentId !== persistentId
    || (summary.dongleId != null && !receiverMatchesDongleId(rx, summary.dongleId))
    || persistentTrackerId(summary) !== persistentId
  ) {
    return undefined;
  }
  const hardware = summary.identity.kind === "Persistent" && summary.identity.hardwareId;
  if (
    hardware
    && hardware.kind === "HidRadio"
    && hardware.wirelessAddr.some((byte, i) => byte !== target.wireless.rfAddr[i])
  ) {
    return undefined;
  }
  if (command && !supportsWirelessTrackerCommand(rx, tracker, command)) return undefined;
  return target;
}

export function collectReceiverWirelessTargets(
  rx: ReceiverManagementSnapshot | undefined,
  trackers: readonly TrackerManagementSnapshot[],
  summaryFor: (persistentId: string) => TrackerSummary | null | undefined,
  command: WirelessTrackerCommand,
): WirelessTarget[] {
  if (!rx?.online) return [];
  const targets: WirelessTarget[] = [];
  for (const tracker of trackers) {
    const target = resolveWirelessCommandTarget(rx, tracker, summaryFor(tracker.persistentId), command);
    if (target) targets.push(target);
  }
  return targets;
}

function powerWarningText(options: ConfirmReceiverPowerActionOptions): string {
  const { t, action, count, singleName, receiverName } = options;
  if (action === "enterWomSleep") {
    if (receiverName) {
      return count === 1 && singleName
        ? t("devices-receiver-sleep-one-warning", { receiver: receiverName, name: singleName })
        : t("devices-receiver-sleep-all-warning", { receiver: receiverName, count });
    }
    return count === 1 && singleName
      ? t("devices-sleep-warning", { name: singleName })
      : t("devices-sleep-all-warning", { count });
  }
  if (receiverName) {
    return count === 1 && singleName
      ? t("devices-receiver-shutdown-one-warning", { receiver: receiverName, name: singleName })
      : t("devices-receiver-shutdown-all-warning", { receiver: receiverName, count });
  }
  if (count === 1) {
    return singleName
      ? t("devices-shutdown-tracker-warning", { name: singleName })
      : t("devices-shutdown-warning");
  }
  return t("devices-shutdown-all-warning", { count });
}

export async function confirmReceiverPowerAction(options: ConfirmReceiverPowerActionOptions): Promise<boolean> {
  const { t, action } = options;
  const label = t(action === "shutdown" ? "devices-shutdown" : "devices-sleep");
  const choice = await AlertDialog.show({
    title: label,
    description: powerWarningText(options),
    actions: [
      { id: "cancel", label: t("settings-profiles-cancel"), role: "cancel" },
      { id: action, label, role: action === "shutdown" ? "destructive" : "default" },
    ],
    closeOnEscape: true,
  });
  return choice.action === action;
}

export function formatDeviceActionError(err: unknown, t: Translate): string {
  const error = err instanceof Error ? err.message : err;
  if (error && typeof error === "object") {
    if ("busy" in error) return t("devices-error-busy");
    if ("blockedByPolicy" in error) return t("devices-blocked");
    if ("invalidArgument" in error) return t("devices-error-invalid");
    if ("rejected" in error) return t("devices-error-rejected");
    if ("transport" in error) return t("devices-error-connection");
    if ("abortCooldown" in error) {
      const wait = error.abortCooldown;
      if (wait && typeof wait === "object" && "remainingMs" in wait && typeof wait.remainingMs === "number") {
        return t("devices-error-cooldown", { seconds: Math.ceil(wait.remainingMs / 1000) });
      }
    }
  }
  // Batch results carry typed errors; the native single-action bridge returns their display text.
  const message = typeof error === "string" ? error.trim() : "";
  switch (message) {
    case "notConnected":
    case "device is not connected":
      return t("devices-error-offline");
    case "targetChanged":
    case "device identity or connection changed":
      return t("devices-error-changed");
    case "unsupported":
    case "device does not support this action":
      return t("devices-unsupported");
    case "timedOut":
    case "device response timed out":
      return t("devices-error-timeout");
  }
  if (message.startsWith("device busy with ")) return t("devices-error-busy");
  if (message.startsWith("blocked by policy:")) return t("devices-blocked");
  if (message.startsWith("invalid device action:")) return t("devices-error-invalid");
  if (message.startsWith("device rejected the action:")) return t("devices-error-rejected");
  if (message.startsWith("device transport error:")) return t("devices-error-connection");
  const cooldown = /^retry OTA in (\d+) ms after abort$/.exec(message);
  if (cooldown) return t("devices-error-cooldown", { seconds: Math.ceil(Number(cooldown[1]) / 1000) });
  if (!message || /^(?:\[|\{)|\b(?:hid_dev_|OP_|0x[\da-f])|(?:^|\s)--\w/i.test(message)) return t("devices-error-action");
  return message;
}
