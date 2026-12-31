import { reduceMotion, token, type TextStyle, type ViewStyle } from "nsh";
import type {
  CalibrationSessionSnapshot,
  CalibrationStage,
  CapabilityAvailability,
  DeviceManagementSnapshot,
  FrozenTrackerTarget,
  PluginFluentArgs,
  PluginUiStatus,
  ProtocolFamily,
  ReceiverCapabilities,
  ReceiverManagementSnapshot,
  TrackerManagementSnapshot,
} from "./host";

declare module "nsh" {
  interface Tokens {
    "success": string;
    "warning": string;
    "warning-text": string;
    "type-xs": number;
    "type-sm": number;
  }
}

export const typeXsStyle = (): TextStyle => ({ fontSize: token("type-xs") });
export const typeSmStyle = (): TextStyle => ({ fontSize: token("type-sm") });
export const warningTextStyle = (): TextStyle => ({ color: token("warning-text") });
export const warningSmStyle = (): TextStyle => ({
  fontSize: token("type-sm"),
  color: token("warning-text"),
});

export const SLIMENRF_NAMESPACE = "slimenrf";
export const DEFAULT_SLIMENRF_PLUGIN_ID = "dev.dangovr.dangofbt.slimenrf";

export type PluginTranslate = (key: string, args?: PluginFluentArgs) => string;

export type CalibrationFeedback = {
  readonly label: string;
  readonly status: PluginUiStatus;
};

export interface SlimeNrfReceiverExtensionCaps {
  readonly family?: string;
  readonly commands?: readonly string[];
  readonly setAllTestMode?: boolean;
  readonly relayDiagnostics?: boolean;
}

export interface SlimeNrfTrackerExtensionCaps {
  readonly family?: string;
  readonly commands?: readonly string[];
  readonly meow?: boolean;
  readonly setTdma?: boolean;
  readonly setTestMode?: boolean;
  readonly setTestModeTps?: boolean;
  readonly setTcal?: boolean;
}

const SLIMENRF_FAMILY_NAMES = new Set<string>([
  "slimeNrfCustom",
  "slimeNrfV3",
  "slimeNrfLegacy",
  "slimeNrfUsbDirect",
]);

export function isSlimeNrfFamily(family: ProtocolFamily | string | undefined): boolean {
  return typeof family === "string" && SLIMENRF_FAMILY_NAMES.has(family);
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

export function findWiredUsbTracker(
  snapshot: DeviceManagementSnapshot | undefined,
  persistentId: string | undefined,
): TrackerManagementSnapshot | undefined {
  if (!snapshot || !persistentId) return undefined;
  const needle = persistentId.toLowerCase();
  for (const item of snapshot.untrackedDevices) {
    if (!("wiredUsbTracker" in item)) continue;
    const { identity, portId, portGen, capabilities } = item.wiredUsbTracker;
    if (identity.toLowerCase() !== needle) continue;
    return {
      persistentId: identity,
      online: true,
      firmwareVersion: null,
      batteryPct: null,
      rssiDbm: null,
      capabilities,
      target: { directSerial: { identity, portId, portGen } },
    };
  }
  return undefined;
}

export function findManagedTracker(
  snapshot: DeviceManagementSnapshot | undefined,
  persistentId: string | undefined,
): TrackerManagementSnapshot | undefined {
  if (!snapshot || !persistentId) return undefined;
  return (
    snapshot.trackers.find((tracker) => tracker.persistentId === persistentId)
    ?? findWiredUsbTracker(snapshot, persistentId)
  );
}

export function hasChannelControl(caps: ReceiverCapabilities): boolean {
  return caps.channel !== "none";
}

export function hasChannelFeature(caps: ReceiverCapabilities): boolean {
  return hasChannelControl(caps)
    || caps.rssiScan === "available"
    || caps.autoChannel === "available";
}

function readRecord(value: unknown): Readonly<Record<string, unknown>> | null {
  return value !== null && typeof value === "object" && !Array.isArray(value)
    ? (value as Readonly<Record<string, unknown>>)
    : null;
}

function readStringArray(value: unknown): readonly string[] | undefined {
  if (!Array.isArray(value)) return undefined;
  const out: string[] = [];
  for (const item of value) {
    if (typeof item === "string") out.push(item);
  }
  return out;
}

export function readSlimeNrfReceiverExtension(
  extensions: Readonly<Record<string, unknown>> | undefined,
): SlimeNrfReceiverExtensionCaps | null {
  const raw = readRecord(extensions?.[SLIMENRF_NAMESPACE]);
  if (!raw) return null;
  return {
    family: typeof raw.family === "string" ? raw.family : undefined,
    commands: readStringArray(raw.commands),
    setAllTestMode: typeof raw.setAllTestMode === "boolean" ? raw.setAllTestMode : undefined,
    relayDiagnostics: typeof raw.relayDiagnostics === "boolean" ? raw.relayDiagnostics : undefined,
  };
}

export function readSlimeNrfTrackerExtension(
  extensions: Readonly<Record<string, unknown>> | undefined,
): SlimeNrfTrackerExtensionCaps | null {
  const raw = readRecord(extensions?.[SLIMENRF_NAMESPACE]);
  if (!raw) return null;
  return {
    family: typeof raw.family === "string" ? raw.family : undefined,
    commands: readStringArray(raw.commands),
    meow: typeof raw.meow === "boolean" ? raw.meow : undefined,
    setTdma: typeof raw.setTdma === "boolean" ? raw.setTdma : undefined,
    setTestMode: typeof raw.setTestMode === "boolean" ? raw.setTestMode : undefined,
    setTestModeTps: typeof raw.setTestModeTps === "boolean" ? raw.setTestModeTps : undefined,
    setTcal: typeof raw.setTcal === "boolean" ? raw.setTcal : undefined,
  };
}

export function capabilityAvailabilityReasonKey(avail: CapabilityAvailability): string | null {
  switch (avail) {
    case "available":
      return null;
    case "requiresWiredUsb":
      return "devices-requires-usb";
    case "requiresDesktopConsole":
      return "devices-requires-desktop";
    case "unsupported":
      return "devices-unsupported";
    default:
      return "devices-blocked";
  }
}

export function formatActionError(err: unknown, t: PluginTranslate): string {
  const error = err instanceof Error ? err.message : err;
  if (error && typeof error === "object") {
    if ("busy" in error) return t("devices-error-busy");
    if ("blockedByPolicy" in error) return t("devices-blocked");
    if ("invalidArgument" in error) return t("devices-error-invalid");
    if ("rejected" in error) return t("devices-error-rejected");
    if ("transport" in error) return t("devices-error-connection");
    if ("abortCooldown" in error) {
      const wait = (error as { readonly abortCooldown?: unknown }).abortCooldown;
      if (wait && typeof wait === "object" && "remainingMs" in wait) {
        const remainingMs = (wait as { readonly remainingMs?: unknown }).remainingMs;
        if (typeof remainingMs === "number") {
          return t("devices-error-cooldown", { seconds: Math.ceil(remainingMs / 1000) });
        }
      }
    }
  }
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
  if (!message || /^(?:\[|\{)|\b(?:hid_dev_|OP_|0x[\da-f])|(?:^|\s)--\w/i.test(message)) {
    return t("devices-error-action");
  }
  return message;
}

export function sameTarget(a: FrozenTrackerTarget, b: FrozenTrackerTarget): boolean {
  if ("wireless" in a) {
    if (!("wireless" in b)) return false;
    const left = a.wireless;
    const right = b.wireless;
    return left.persistentId === right.persistentId
      && left.receiverSerial === right.receiverSerial
      && left.slot === right.slot
      && left.rfAddr.length === right.rfAddr.length
      && left.rfAddr.every((byte, index) => byte === right.rfAddr[index]);
  }
  if ("directSerial" in a) {
    return "directSerial" in b
      && a.directSerial.identity === b.directSerial.identity
      && a.directSerial.portGen === b.directSerial.portGen
      && a.directSerial.portId === b.directSerial.portId;
  }
  return "wifiUdp" in b
    && a.wifiUdp.deviceId === b.wifiUdp.deviceId
    && a.wifiUdp.host === b.wifiUdp.host;
}

export function runningStep(stage: CalibrationStage) {
  return typeof stage === "object" && "running" in stage ? stage.running : undefined;
}

export function calibrationStageActive(stage: CalibrationStage): boolean {
  return stage === "preparing"
    || stage === "dispatched"
    || stage === "accepted"
    || runningStep(stage) !== undefined;
}

export function isCalibrationObserving(session: CalibrationSessionSnapshot): boolean {
  return session.observing ?? calibrationStageActive(session.stage);
}

export function isCalibrationTerminal(stage: CalibrationStage): boolean {
  return stage === "applied"
    || stage === "appliedWithStorageWarning"
    || (typeof stage === "object" && ("failed" in stage || "rejected" in stage));
}

export function calibrationReceiptLabel(session: CalibrationSessionSnapshot, t: PluginTranslate): string {
  return "directSerial" in session.target ? t("devices-cal-usb-sent") : t("devices-cal-received");
}

const phaseKeys: Partial<Record<number, string>> = {
  1: "devices-cal-phase-identify",
  2: "devices-cal-phase-wait-still",
  3: "devices-cal-phase-retrim",
  4: "devices-cal-phase-collect",
  5: "devices-cal-phase-wait-pose",
  6: "devices-cal-phase-capture-pose",
  7: "devices-cal-phase-pose-done",
  8: "devices-cal-phase-retry",
  9: "devices-cal-phase-wait-rotation",
  10: "devices-cal-phase-record-rotation",
  11: "devices-cal-phase-fit",
  12: "devices-cal-phase-freeze",
  13: "devices-cal-phase-validate",
  14: "devices-cal-phase-probation",
  15: "devices-cal-phase-apply-pending",
  16: "devices-cal-applied",
  17: "devices-cal-phase-confirm",
  18: "devices-cal-phase-storage",
  19: "devices-cal-phase-coverage",
};

export function calibrationStageStatus(
  session: CalibrationSessionSnapshot,
  t: PluginTranslate,
): CalibrationFeedback {
  const stage = session.stage;
  if (typeof stage === "object") {
    if ("rejected" in stage) return { label: t("devices-cal-rejected"), status: "error" };
    if ("failed" in stage) return { label: t("devices-cal-failed"), status: "error" };
    if ("uncertain" in stage) return { label: t("devices-cal-uncertain"), status: "warning" };
    const { phase, detail } = stage.running;
    const key = phaseKeys[phase];
    if (!key) return { label: t("devices-cal-phase", stage.running), status: "info" };
    const label = phase === 5 || phase === 6
      ? t(key, { pose: Math.max(1, Math.min(18, detail)) })
      : phase === 7
        ? t(key, { count: Math.min(18, detail) })
        : t(key);
    return { label, status: "info" };
  }
  switch (stage) {
    case "idle":
      return { label: t("devices-cal-idle"), status: "info" };
    case "preparing":
      return { label: t("devices-cal-preparing"), status: "info" };
    case "dispatched":
      return {
        label: session.evidence.writeReceipt
          ? calibrationReceiptLabel(session, t)
          : t("devices-cal-sent"),
        status: "info",
      };
    case "accepted":
      return { label: t("devices-cal-accepted"), status: "info" };
    case "observingStopped":
      return { label: t("devices-cal-stopped"), status: "warning" };
    case "appliedWithStorageWarning":
    case "applied":
      if (stage === "appliedWithStorageWarning" || session.evidence.storageWarning) {
        return { label: t("devices-cal-storage-warning"), status: "warning" };
      }
      return {
        label: session.kind === "tcalHeated"
          ? t("devices-cal-heat-applied")
          : t("devices-cal-applied"),
        status: "ok",
      };
  }
}

export const trackerGlowMotion = "transition-[opacity,transform,filter] motion-reduce:transition-none";

const GLOW_BUCKETS = 8;
let cachedGlowThemeKey = "";
let cachedGlowBuckets: (ViewStyle | undefined)[] = [];
let cachedReducedMotionStyle: ViewStyle | undefined;

/**
 * Maps a `[0, 1]` movement velocity to a quantized highlight outline and outer halo
 * using only semantic theme tokens (`primary`, `ring`).
 */
export function trackerGlowStyle(velocity: number): ViewStyle | undefined {
  if (!Number.isFinite(velocity) || velocity <= 0.01) {
    return undefined;
  }
  const primary = token("primary");
  const ring = token("ring");
  const themeKey = `${String(primary)}|${String(ring)}`;
  if (themeKey !== cachedGlowThemeKey) {
    cachedGlowThemeKey = themeKey;
    cachedReducedMotionStyle = {
      boxShadow: [{ x: 0, y: 0, blur: 0, spread: 2, color: ring }],
      borderColor: ring,
    };
    cachedGlowBuckets = Array.from({ length: GLOW_BUCKETS + 1 }, (_, idx) => {
      if (idx === 0) return undefined;
      const v = idx / GLOW_BUCKETS;
      const spread = Math.max(1, Math.floor(v * 7));
      const blur = Math.round(v * 12);
      return {
        boxShadow: [{ x: 0, y: 0, blur, spread, color: primary }],
        borderColor: ring,
      };
    });
  }
  if (reduceMotion()) {
    return cachedReducedMotionStyle;
  }
  const v = Math.min(1, Math.max(0, velocity));
  const bucket = Math.min(GLOW_BUCKETS, Math.max(1, Math.ceil(v * GLOW_BUCKETS)));
  return cachedGlowBuckets[bucket];
}
