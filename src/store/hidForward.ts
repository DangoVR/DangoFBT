import type { Stop } from "./types";

export type HidRedundancyPolicy = "auto" | "off" | "copy1" | "copy2";

export interface LocalHidAddress {
  readonly interface: string;
  readonly address: string;
}

export interface HidPeer {
  readonly name: string;
  readonly fingerprint: string;
}

export interface RemoteReceiver {
  readonly peer: string;
  readonly fingerprint: string;
  readonly generation: number;
  readonly product: string;
  readonly dongleId: string | null;
  readonly rttUs: number;
  readonly owdUs: number | null;
  readonly jitterUs: number;
  readonly lossPermille: number;
  readonly esbLossPermille: number | null;
  readonly redundancy: number;
  readonly recovered: number;
  readonly lost: number;
}

/** Public, low-rate summaries only. Pairing keys never enter this mirror. */
export interface HidForwardStatus {
  readonly mode: "off" | "host" | "relay";
  readonly networkGranted: boolean;
  readonly batteryUnrestricted: boolean;
  readonly serviceRunning: boolean;
  readonly name: string;
  readonly target: string;
  readonly port: number;
  readonly localAddress: string | null;
  readonly localAddresses: readonly LocalHidAddress[];
  readonly keepAwake: boolean;
  readonly redundancy: HidRedundancyPolicy;
  readonly pairingAvailable: boolean;
  readonly listening: boolean;
  readonly connected: boolean;
  readonly browsing: boolean;
  readonly error: string | null;
  readonly discoveryError: string | null;
  readonly peers: readonly HidPeer[];
  readonly pending: readonly (HidPeer & { readonly id: string; readonly sas: string; readonly confirmed: boolean })[];
  readonly discovered: readonly (HidPeer & { readonly address: string })[];
  readonly devices: readonly RemoteReceiver[];
}

export type HidForwardAction =
  | { kind: "host"; port: number; name: string }
  | { kind: "relay"; target: string; name: string }
  | { kind: "browse" | "keepAwake" | "window"; enabled: boolean }
  | { kind: "redundancy"; mode: HidRedundancyPolicy }
  | { kind: "createLink"; address: string }
  | { kind: "confirm"; id: string; approved: boolean }
  | { kind: "revoke"; fingerprint: string }
  | { kind: "disable" | "cancelLink" | "permission" | "batteryOptimization" };

export interface HidForwardBridge {
  subscribe(listener: (value: HidForwardStatus) => void): Stop;
  run(action: HidForwardAction): Promise<unknown>;
}

export interface HidForwardController {
  status(): HidForwardStatus | undefined;
  run(action: HidForwardAction): Promise<unknown>;
}

export function forwardedCount(status?: HidForwardStatus): number {
  return status?.mode === "relay" ? status.devices.length : 0;
}

export function remoteReceiver(status: HidForwardStatus | undefined, id?: string): RemoteReceiver | undefined {
  return status?.mode === "host" && id ? status.devices.find((d) => d.dongleId === id) : undefined;
}
