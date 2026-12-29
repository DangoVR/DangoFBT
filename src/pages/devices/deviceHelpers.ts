import {
  formatDeviceActionError,
  receiverMatchesDongleId,
  resolveWirelessCommandTarget,
  supportsWirelessTrackerCommand,
  type WirelessTrackerCommand,
} from "../../lib/receiverCommands";
import { defaultTrackerName } from "../../lib/trackerDisplay";
import type {
  CapabilityAvailability, ProtocolFamily, ReceiverCapabilities, ReceiverManagementSnapshot, TrackerManagementSnapshot,
} from "../../store/deviceManagement";
import { persistentTrackerId, type DeviceMetadata, type TrackerSummary } from "../../store/types";

export {
  formatDeviceActionError as formatActionError,
  receiverMatchesDongleId,
  resolveWirelessCommandTarget as wirelessCommandTarget,
  supportsWirelessTrackerCommand as supportsWirelessCommand,
  type WirelessTrackerCommand,
};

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

export function canStartPairing(caps: ReceiverCapabilities): boolean {
  return caps.pairing === "consoleOnly" || (typeof caps.pairing === "object" && caps.pairing.fullBinary.maxSlots > 0);
}

export function hasChannelControl(caps: ReceiverCapabilities): boolean {
  return caps.channel !== "none";
}

export function formatRfAddr(addr: readonly [number, number, number, number, number, number]): string {
  return addr.map((byte) => byte.toString(16).padStart(2, "0")).join(":").toUpperCase();
}
