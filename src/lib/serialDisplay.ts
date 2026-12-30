import type { Translate } from "../store";

export type SerialDeviceKind =
  | "esp-bridge"
  | "slimenrf-receiver"
  | "slimenrf-tracker"
  | "native-nrf"
  | "other";

export interface SerialPortLabelInput {
  readonly id: string;
  readonly label?: string | null;
  readonly rawLabel?: string | null;
  readonly product?: string | null;
  readonly kind?: SerialDeviceKind | null;
  readonly matchedDongleId?: string | null;
  readonly matchedName?: string | null;
}

const SERIAL_KIND_DEFAULTS: Readonly<Record<SerialDeviceKind, string>> = {
  "slimenrf-receiver": "SlimeNRF Receiver",
  "slimenrf-tracker": "SlimeNRF Tracker",
  "native-nrf": "Native nRF USB",
  "esp-bridge": "ESP serial bridge",
  other: "USB Serial",
};

const SERIAL_KIND_I18N_KEYS: Readonly<Record<SerialDeviceKind, string>> = {
  "slimenrf-receiver": "settings-serial-kind-slimenrf_receiver",
  "slimenrf-tracker": "settings-serial-kind-slimenrf_tracker",
  "native-nrf": "settings-serial-kind-native_nrf",
  "esp-bridge": "settings-serial-kind-esp_bridge",
  other: "settings-serial-kind-other",
};

const UTF8_ENCODER = new TextEncoder();

/** Returns a compact USB serial suffix without splitting multi-byte Unicode code points. */
export function shortSerialSuffix(serial: string): string {
  const trimmed = serial.trim();
  if (UTF8_ENCODER.encode(trimmed).length <= 10) return trimmed;
  return Array.from(trimmed).slice(-8).join("");
}

/** Returns the localized display label for a serial device kind, falling back to English defaults. */
export function serialKindDisplayName(
  kind: SerialDeviceKind | null | undefined,
  t?: Translate,
): string {
  const resolved: SerialDeviceKind =
    kind && Object.prototype.hasOwnProperty.call(SERIAL_KIND_DEFAULTS, kind) ? kind : "other";
  const fallback = SERIAL_KIND_DEFAULTS[resolved];
  if (!t) return fallback;
  const key = SERIAL_KIND_I18N_KEYS[resolved];
  const translated = t(key).trim();
  return translated && translated !== key ? translated : fallback;
}

/** Formats a serial console port label from structured native metadata. */
export function formatSerialPortLabel(port: SerialPortLabelInput, t?: Translate): string {
  const dongleId = port.matchedDongleId?.trim();
  if (dongleId) {
    const kindLabel = serialKindDisplayName(port.kind, t);
    const custom = port.matchedName?.trim();
    if (custom) {
      return port.id.startsWith("/")
        ? `${custom} — ${port.id} (${kindLabel})`
        : `${port.id} — ${custom} (${kindLabel})`;
    }
    const base = port.product?.trim() || kindLabel;
    const sn = shortSerialSuffix(dongleId);
    return port.id.startsWith("/")
      ? `${base} — ${port.id} (S/N ${sn})`
      : `${port.id} — ${base} (S/N ${sn})`;
  }
  const raw = port.rawLabel?.trim();
  if (raw) return raw;
  const label = port.label?.trim();
  if (label) return label;
  return port.id;
}
