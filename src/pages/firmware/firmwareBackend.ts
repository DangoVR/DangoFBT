export const ESP_OTA_PORT = 8266;

/** The ID is shared by OTA and serial when discovery identifies the same tracker. */
export type FirmwareTarget = { id: string; label: string; boardId: string | null } & (
  | { method: "ota"; host: string; port: typeof ESP_OTA_PORT }
  | { method: "serial"; port: string }
);

export function firmwareTargetKey(target: FirmwareTarget) {
  return `${target.method}:${target.id}`;
}

export type FirmwareUpdateCandidate = FirmwareTarget & {
  currentVersion: string | null;
  availableVersion: string;
  /** Revalidate board, target, and release before transferring this artifact. */
  releaseId: string;
  online?: boolean;
  batteryPct?: number | null;
  otaEligible?: boolean;
  ineligibleReason?: string | null;
};

export type TransferStage =
  | "queued" | "downloading" | "connecting" | "authenticating" | "waiting-for-bootloader"
  | "uploading" | "verifying" | "rebooting" | "provisioning";
export type TransferProgress =
  | { stage: TransferStage; percent?: number; detail?: string }
  | { stage: "complete" }
  | { stage: "failed"; error: string; percent?: number };

export interface FirmwareUpdateJob {
  /** Queue entry ID; retry replaces the failed attempt shown for this target. */
  id: string;
  target: FirmwareTarget;
  version: string;
  progress: TransferProgress;
}

/** Native code owns the queue and I/O even when the update page is not mounted. */
export interface FirmwareUpdateBackend {
  candidates: () => readonly FirmwareUpdateCandidate[] | null;
  jobs: () => readonly FirmwareUpdateJob[];
  enqueue: (candidates: readonly FirmwareUpdateCandidate[]) => Promise<void>;
  retry: (jobId: string) => Promise<void>;
  /** Optional local `.bin` image picker for offline ESP OTA uploads. */
  selectedLocalImage?: () => string | null;
  pickLocalImage?: () => Promise<void>;
}

export interface FirmwareChoice { id: string; label: string }
export interface FirmwareBoard extends FirmwareChoice {
  imus: readonly FirmwareChoice[];
  defaultImuId?: string;
  requiresBootButton?: boolean;
}
export interface FirmwareSource extends FirmwareChoice {
  boards: readonly FirmwareBoard[];
}
export type FirmwareCatalog =
  | { status: "loading" }
  | { status: "error"; message: string }
  | { status: "ready"; sources: readonly FirmwareSource[] };
export interface FirmwareBuildConfig {
  sourceId: string;
  boardId: string;
  imuId: string | null;
}
export interface FirmwareArtifact {
  id: string;
  label: string;
  boardId: string;
}
export type FirmwareBuildStage = "queued" | "compiling" | "packaging";
export interface FirmwareBuildProgress { stage: FirmwareBuildStage; percent?: number }
export interface WifiProvisioning { ssid: string; password: string }

/** Build never receives Wi-Fi credentials; only the serial flashing operation may provision them. */
export interface FirmwareToolBackend {
  catalog: () => FirmwareCatalog;
  refreshCatalog: () => Promise<void>;
  targets: (boardId: string) => readonly FirmwareTarget[];
  build: (config: FirmwareBuildConfig, onProgress: (progress: FirmwareBuildProgress) => void) => Promise<FirmwareArtifact>;
  flash: (request: { artifactId: string; target: FirmwareTarget; wifi?: WifiProvisioning }, onProgress: (progress: TransferProgress) => void) => Promise<void>;
}
