import { signal, type Signal } from "nsh";

export interface FirmwareWorkspaceState {
  readonly enqueueBatches: Signal<readonly (readonly number[])[]>;
  readonly initialActiveJobIds: Signal<ReadonlySet<number> | null>;
  readonly dismissedJobIds: Signal<ReadonlySet<number>>;
}

export interface DevicesWorkspaceState {
  readonly firmware: FirmwareWorkspaceState;
}

/** Keeps non-destructive firmware queue state across Devices tab switches. */
export function createDevicesWorkspaceState(): DevicesWorkspaceState {
  return {
    firmware: {
      enqueueBatches: signal<readonly (readonly number[])[]>([]),
      initialActiveJobIds: signal<ReadonlySet<number> | null>(null),
      dismissedJobIds: signal<ReadonlySet<number>>(new Set()),
    },
  };
}
