import { defaultTrackerName } from "../../lib/trackerDisplay";
import type {
  CapabilityAvailability, ProtocolFamily, ReceiverCapabilities, ReceiverManagementSnapshot, RemoteTrackerCommands, TrackerManagementSnapshot,
} from "../../store/deviceManagement";
import { persistentTrackerId, type DeviceMetadata, type TrackerSummary, type Translate } from "../../store/types";

const familyKeys = {
  slimeNrfCustom: "devices-family-custom",
  slimeNrfV3: "devices-family-v3",
  slimeNrfLegacy: "devices-family-legacy",
  slimeNrfUsbDirect: "devices-family-usb",
  espWifi: "devices-family-wifi",
  uf2Bootloader: "devices-family-uf2",
  openDfuBootloader: "devices-family-opendfu",
} satisfies Record<Extract<ProtocolFamily, string>, string>;

export function protocolFamilyLabelKey(family: ProtocolFamily): string {
  return typeof family === "string" ? familyKeys[family] : "devices-family-external";
}

export function capabilityAvailabilityReasonKey(avail: CapabilityAvailability): string | null {
  switch (avail) {
    case "available": return null;
    case "requiresWiredUsb": return "devices-requires-usb";
    case "requiresDesktopConsole": return "devices-requires-desktop";
    case "unsupported": return "devices-unsupported";
    default: return "devices-blocked";
  }
}

export function formatActionError(err: unknown, t: Translate): string {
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
    case "notConnected": case "device is not connected": return t("devices-error-offline");
    case "targetChanged": case "device identity or connection changed": return t("devices-error-changed");
    case "unsupported": case "device does not support this action": return t("devices-unsupported");
    case "timedOut": case "device response timed out": return t("devices-error-timeout");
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

export function receiverDisplayName(rx: ReceiverManagementSnapshot, metadata?: DeviceMetadata): string {
  const info = metadata?.dongles[rx.dongleId ?? rx.serial] ?? metadata?.dongles[rx.serial];
  return info?.customName?.trim() || info?.model?.trim() || info?.board?.trim() || rx.serial;
}

export function trackerDisplayName(
  tracker: TrackerManagementSnapshot, overviewTrackers?: readonly TrackerSummary[], metadata?: DeviceMetadata,
): string {
  const info = metadata?.trackers[tracker.persistentId];
  const customName = info?.customName?.trim();
  if (customName) return customName;
  const summary = overviewTrackers?.find((row) => persistentTrackerId(row) === tracker.persistentId);
  if (summary) return defaultTrackerName(summary, { model: info?.model ?? undefined, pairingId: info?.pairingId ?? undefined });
  return info?.model?.trim() || info?.customBoard?.trim() || info?.board?.trim() || tracker.persistentId;
}

type WirelessAction = "identify" | "enterWomSleep" | "unpair";

export function supportsWirelessCommand(
  rx: ReceiverManagementSnapshot, tracker: TrackerManagementSnapshot, action: WirelessAction | keyof RemoteTrackerCommands,
): boolean {
  const remote = rx.capabilities.remoteTrackerCommands;
  if (action === "enterWomSleep" || action === "womSleep") return remote.womSleep && tracker.capabilities.power.womSleep;
  if (action === "identify" || action === "unpair") return remote[action] && tracker.capabilities[action];
  return remote[action];
}

export function receiverMatchesDongleId(rx: ReceiverManagementSnapshot, id: string): boolean {
  return id === rx.serial || (!!rx.dongleId && id === rx.dongleId);
}

export function wirelessCommandTarget(
  rx: ReceiverManagementSnapshot | undefined, tracker: TrackerManagementSnapshot | undefined,
  summary: TrackerSummary | null | undefined, action?: WirelessAction,
) {
  if (!rx?.online || !tracker?.online || summary?.status.kind !== "Active" || summary.status.status !== "Ok") return;
  const { target, capabilities, persistentId } = tracker;
  const link = capabilities.link;
  if (!target || !("wireless" in target) || link === "external" || !("wirelessViaReceiver" in link)
    || link.wirelessViaReceiver.receiverSerial !== rx.serial || target.wireless.receiverSerial !== rx.serial
    || target.wireless.slot !== link.wirelessViaReceiver.slot || target.wireless.persistentId !== persistentId
    || (summary.dongleId != null && !receiverMatchesDongleId(rx, summary.dongleId)) || persistentTrackerId(summary) !== persistentId) return;
  const hardware = summary.identity.kind === "Persistent" && summary.identity.hardwareId;
  if (hardware && hardware.kind === "HidRadio" && hardware.wirelessAddr.some((byte, i) => byte !== target.wireless.rfAddr[i])) return;
  if (action && !supportsWirelessCommand(rx, tracker, action)) return;
  return target;
}

export function canStartPairing(caps: ReceiverCapabilities): boolean {
  return caps.pairing === "consoleOnly" || (typeof caps.pairing === "object" && caps.pairing.fullBinary.maxSlots > 0);
}

export function hasChannelControl(caps: ReceiverCapabilities): boolean {
  return caps.channel !== "none";
}

export function formatRfAddr(addr: readonly [number, number, number, number, number, number]): string {
  return addr.map((byte) => byte.toString(16).padStart(2, "0")).join(":").toUpperCase();
}
