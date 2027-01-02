import { signal, type Signal } from "nsh";
import type { RouteId } from "../../store/types";

export type FirmwareTransportMode = "wireless" | "wired";

export interface DevicesReturnContext {
  readonly route: RouteId;
  readonly label: string;
}

export interface PreDfuDeviceMemory {
  readonly recordedAtMs: number;
  readonly boardFamilyHint: string | null;
  readonly exactBoardTarget: string | null;
  readonly role: "receiver" | "tracker";
  readonly label: string;
  readonly ignoredVolumeIds?: readonly string[];
}

export interface FirmwareWorkspaceState {
  readonly mode: Signal<FirmwareTransportMode>;
  readonly preDfuMemory: Signal<PreDfuDeviceMemory | null>;
  readonly enqueueBatches: Signal<readonly (readonly number[])[]>;
  readonly initialActiveJobIds: Signal<ReadonlySet<number> | null>;
  readonly dismissedJobIds: Signal<ReadonlySet<number>>;
  readonly acknowledgedUnconfirmedJobIds: Signal<ReadonlySet<number>>;
}

export interface DevicesWorkspaceState {
  readonly firmware: FirmwareWorkspaceState;
  readonly returnContext: Signal<DevicesReturnContext | null>;
}

/** Keeps non-destructive firmware queue, transport mode, and return state across Devices tab switches. */
export function createDevicesWorkspaceState(): DevicesWorkspaceState {
  return {
    firmware: {
      mode: signal<FirmwareTransportMode>("wireless"),
      preDfuMemory: signal<PreDfuDeviceMemory | null>(null),
      enqueueBatches: signal<readonly (readonly number[])[]>([]),
      initialActiveJobIds: signal<ReadonlySet<number> | null>(null),
      dismissedJobIds: signal<ReadonlySet<number>>(new Set()),
      acknowledgedUnconfirmedJobIds: signal<ReadonlySet<number>>(new Set()),
    },
    returnContext: signal<DevicesReturnContext | null>(null),
  };
}
