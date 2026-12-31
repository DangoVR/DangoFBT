import { signal, type Signal } from "nsh";
import type {
  FirmwareUpdateKind,
  RemoteFirmwareArtifact,
  RemoteFirmwareChannel,
  RemoteFirmwareVersion,
} from "../../store/deviceManagement";
import type { FirmwareReviewItem } from "./FirmwareReviewDialog";

export type FirmwareStagedItem = FirmwareReviewItem & { artifactUrl?: string };
export type FirmwareSelectionMap = ReadonlyMap<string, FirmwareStagedItem | null>;

export interface FirmwareWorkspaceState {
  readonly kind: Signal<FirmwareUpdateKind>;
  readonly selection: Signal<FirmwareSelectionMap>;
  readonly submitting: Signal<readonly FirmwareReviewItem[] | null>;
  readonly enqueueBatches: Signal<readonly (readonly number[])[]>;
  readonly initialEsbJobIds: Signal<ReadonlySet<number> | null>;
  readonly channel: Signal<RemoteFirmwareChannel>;
  readonly versions: Signal<readonly RemoteFirmwareVersion[] | null>;
  readonly version: Signal<RemoteFirmwareVersion | null>;
  readonly artifacts: Signal<readonly RemoteFirmwareArtifact[] | null>;
  readonly query: Signal<string>;
  readonly matching: Signal<boolean>;
  readonly dismissedJobIds: Signal<ReadonlySet<number>>;
}

export interface DevicesWorkspaceState {
  readonly firmware: FirmwareWorkspaceState;
}

/** Keeps non-destructive UI selections and filters across Devices tab switches. */
export function createDevicesWorkspaceState(): DevicesWorkspaceState {
  return {
    firmware: {
      kind: signal<FirmwareUpdateKind>("application"),
      selection: signal<FirmwareSelectionMap>(new Map()),
      submitting: signal<readonly FirmwareReviewItem[] | null>(null),
      enqueueBatches: signal<readonly (readonly number[])[]>([]),
      initialEsbJobIds: signal<ReadonlySet<number> | null>(null),
      channel: signal<RemoteFirmwareChannel>("release"),
      versions: signal<readonly RemoteFirmwareVersion[] | null>(null),
      version: signal<RemoteFirmwareVersion | null>(null),
      artifacts: signal<readonly RemoteFirmwareArtifact[] | null>(null),
      query: signal(""),
      matching: signal(true),
      dismissedJobIds: signal<ReadonlySet<number>>(new Set()),
    },
  };
}
