import { cleanup, computed, effect, Picker, signal } from "nsh";
import {
  ESP_OTA_PORT,
  type FirmwareArtifact,
  type FirmwareBoard,
  type FirmwareCatalog,
  type FirmwareTarget,
  type FirmwareToolBackend,
  type FirmwareUpdateBackend,
  type FirmwareUpdateCandidate,
  type FirmwareUpdateJob,
  type TransferProgress,
  type TransferStage,
} from "./firmwareBackend";

export interface RawFirmwareTarget {
  readonly id: string;
  readonly label: string;
  readonly boardId?: string | null;
  readonly currentVersion?: string | null;
  readonly online?: boolean;
  readonly batteryPct?: number | null;
  readonly otaEligible?: boolean;
  readonly ineligibleReason?: string | null;
  readonly method: "ota" | "serial";
  readonly host?: string;
  readonly port?: number | string;
}

export interface RawFirmwareJob {
  readonly id: string;
  readonly target: RawFirmwareTarget;
  readonly version: string;
  readonly stage: TransferStage | "complete" | "failed";
  readonly percent?: number;
  readonly detail?: string;
  readonly error?: string;
}

export interface StagedLocalImage {
  readonly artifactId: string;
  readonly label: string;
}

export interface NativeFirmwareAdapter {
  /** Reactive predicate; when true (or while jobs are active), polls targets and jobs. */
  active?: () => boolean;
  firmwareTargets(): unknown;
  firmwareJobs(): unknown;
  firmwareStageLocalImage(name: string, bytes: Uint8Array): unknown;
  firmwareEnqueueOta(
    targets: readonly { id: string; label: string; host: string; port: number; boardId: string | null }[],
    artifactId: string,
    version: string,
  ): unknown;
  firmwareRetry(jobId: string): unknown;
  pickLocalBinFile?(): Promise<{ name: string; bytes: Uint8Array } | null>;
}

export interface LiveFirmwareHandle {
  updateBackend: FirmwareUpdateBackend;
  toolBackend: FirmwareToolBackend;
  refresh: () => void;
  dispose: () => void;
}

const LOCAL_BOARDS: readonly FirmwareBoard[] = [
  { id: "BOARD_SLIMEVR", label: "SlimeVR", imus: [] },
  { id: "BOARD_SLIMEVR_V1_2", label: "SlimeVR v1.2", imus: [] },
  { id: "BOARD_NODEMCU", label: "NodeMCU (ESP8266)", imus: [] },
  { id: "BOARD_WEMOSD1MINI", label: "Wemos D1 Mini", imus: [] },
  { id: "BOARD_WROOM32", label: "ESP32 WROOM", imus: [], requiresBootButton: true },
  { id: "BOARD_LOLIN_C3_MINI", label: "Lolin C3 Mini", imus: [], requiresBootButton: true },
  { id: "BOARD_ESP32S3_SUPERMINI", label: "ESP32-S3 SuperMini", imus: [], requiresBootButton: true },
  { id: "BOARD_CUSTOM", label: "Custom ESP Board", imus: [] },
];

const LOCAL_CATALOG: FirmwareCatalog = {
  status: "ready",
  sources: [{ id: "local-bin", label: "Local firmware image (.bin)", boards: LOCAL_BOARDS }],
};

type ParsedFirmwareTarget = FirmwareTarget & {
  currentVersion: string | null;
  online: boolean;
  batteryPct: number | null;
  otaEligible: boolean;
  ineligibleReason: string | null;
};

function parseTarget(raw: unknown): ParsedFirmwareTarget | null {
  if (!raw || typeof raw !== "object") return null;
  const obj = raw as Record<string, unknown>;
  if (typeof obj.id !== "string" || typeof obj.label !== "string") return null;
  const boardId = typeof obj.boardId === "string" ? obj.boardId : null;
  const currentVersion = typeof obj.currentVersion === "string" ? obj.currentVersion : null;
  const online = typeof obj.online === "boolean" ? obj.online : true;
  const batteryPct = typeof obj.batteryPct === "number" ? obj.batteryPct : null;
  const otaEligible = typeof obj.otaEligible === "boolean" ? obj.otaEligible : true;
  const ineligibleReason = typeof obj.ineligibleReason === "string" ? obj.ineligibleReason : null;
  if (obj.method === "ota" && typeof obj.host === "string") {
    return {
      id: obj.id,
      label: obj.label,
      boardId,
      currentVersion,
      online,
      batteryPct,
      otaEligible,
      ineligibleReason,
      method: "ota",
      host: obj.host,
      port: ESP_OTA_PORT,
    };
  }
  if (obj.method === "serial" && typeof obj.port === "string") {
    return {
      id: obj.id,
      label: obj.label,
      boardId,
      currentVersion,
      online,
      batteryPct,
      otaEligible,
      ineligibleReason,
      method: "serial",
      port: obj.port,
    };
  }
  return null;
}

function parseProgress(obj: Record<string, unknown>): TransferProgress {
  const stage = typeof obj.stage === "string" ? obj.stage : "queued";
  if (stage === "complete") return { stage: "complete" };
  if (stage === "failed") {
    return {
      stage: "failed",
      error: typeof obj.error === "string" && obj.error ? obj.error : "Firmware transfer failed.",
      percent: typeof obj.percent === "number" ? obj.percent : undefined,
    };
  }
  return {
    stage: stage as TransferStage,
    percent: typeof obj.percent === "number" ? obj.percent : undefined,
    detail: typeof obj.detail === "string" ? obj.detail : undefined,
  };
}

export function parseFirmwareTargets(raw: unknown): readonly ParsedFirmwareTarget[] {
  if (!Array.isArray(raw)) return [];
  return raw.flatMap((entry) => {
    const parsed = parseTarget(entry);
    return parsed ? [parsed] : [];
  });
}

export function parseFirmwareJobs(raw: unknown): readonly FirmwareUpdateJob[] {
  if (!Array.isArray(raw)) return [];
  const jobs: FirmwareUpdateJob[] = [];
  for (const entry of raw) {
    if (!entry || typeof entry !== "object") continue;
    const obj = entry as Record<string, unknown>;
    const target = parseTarget(obj.target);
    if (typeof obj.id !== "string" || !target || typeof obj.version !== "string") continue;
    jobs.push({
      id: obj.id,
      target,
      version: obj.version,
      progress: parseProgress(obj),
    });
  }
  return jobs;
}

async function defaultPickLocalBinFile(): Promise<{ name: string; bytes: Uint8Array } | null> {
  const picked = await Picker.pickFiles({
    filters: [{ name: "Firmware Binary", extensions: [".bin"] }],
    multiple: false,
    maxSize: 16 * 1024 * 1024,
  });
  const first = picked[0];
  if (!first || first.status !== "read" || !first.file) return null;
  const bytes = new Uint8Array(await first.file.arrayBuffer());
  return { name: first.name || first.file.name || "firmware.bin", bytes };
}

function parseStagedImage(raw: unknown, fallbackLabel: string): StagedLocalImage {
  if (!raw || typeof raw !== "object") {
    throw new Error("Failed to stage local firmware image.");
  }
  const obj = raw as Record<string, unknown>;
  if (typeof obj.artifactId !== "string" || !obj.artifactId) {
    throw new Error("Native host did not return a firmware artifact ID.");
  }
  return {
    artifactId: obj.artifactId,
    label: typeof obj.label === "string" && obj.label ? obj.label : fallbackLabel,
  };
}

/** Bridges FirmwareUpdatePage and FirmwareToolPage to native ESP OTA & serial target discovery. */
export function createLiveFirmwareBackend(adapter: NativeFirmwareAdapter): LiveFirmwareHandle {
  const discoveredTargets = signal<readonly ParsedFirmwareTarget[]>(
    parseFirmwareTargets(adapter.firmwareTargets()),
  );
  const jobs = signal<readonly FirmwareUpdateJob[]>(parseFirmwareJobs(adapter.firmwareJobs()));
  const localImage = signal<StagedLocalImage | null>(null);
  let disposed = false;

  const refresh = () => {
    if (disposed) return;
    discoveredTargets.set(parseFirmwareTargets(adapter.firmwareTargets()));
    jobs.set(parseFirmwareJobs(adapter.firmwareJobs()));
  };

  let timer: ReturnType<typeof setInterval> | null = null;
  const activeFlashCleanups = new Set<() => void>();
  const stopTimer = () => {
    if (timer !== null) {
      clearInterval(timer);
      timer = null;
    }
  };

  const dispose = () => {
    disposed = true;
    stopTimer();
    for (const stopFlash of [...activeFlashCleanups]) stopFlash();
    activeFlashCleanups.clear();
  };

  if (adapter.active) {
    effect(() => {
      const hasActiveJobs = jobs().some((job) => job.progress.stage !== "complete" && job.progress.stage !== "failed");
      const shouldPoll = !disposed && (adapter.active!() || hasActiveJobs);
      stopTimer();
      if (!shouldPoll) return;
      timer = setInterval(refresh, 250);
    });
    cleanup(dispose);
  }

  async function pickAndStageLocalBin(): Promise<StagedLocalImage | null> {
    const picked = await (adapter.pickLocalBinFile ?? defaultPickLocalBinFile)();
    if (!picked) return null;
    if (picked.bytes.length === 0) throw new Error("Selected firmware image is empty.");
    const staged = parseStagedImage(
      await adapter.firmwareStageLocalImage(picked.name, picked.bytes),
      picked.name,
    );
    if (!disposed) {
      localImage.set(staged);
      refresh();
    }
    return staged;
  }

  const candidates = computed<readonly FirmwareUpdateCandidate[]>(() => {
    const staged = localImage();
    if (!staged) return [];
    return discoveredTargets()
      .filter((target): target is Extract<ParsedFirmwareTarget, { method: "ota" }> =>
        target.method === "ota")
      .map((target) => ({
        ...target,
        availableVersion: staged.label,
        releaseId: staged.artifactId,
      }));
  });

  const updateBackend: FirmwareUpdateBackend = {
    candidates: () => candidates(),
    jobs: () => jobs(),
    selectedLocalImage: () => localImage()?.label ?? null,
    async pickLocalImage() {
      await pickAndStageLocalBin();
    },
    async enqueue(selected) {
      const ineligible = selected.find((target) => target.otaEligible === false);
      if (ineligible) {
        throw new Error(ineligible.ineligibleReason ?? `${ineligible.label} is not eligible for OTA.`);
      }
      const otaTargets = selected.filter(
        (target): target is FirmwareUpdateCandidate & { method: "ota" } => target.method === "ota",
      );
      if (otaTargets.length === 0) return;
      const artifactId = otaTargets[0]!.releaseId;
      const version = otaTargets[0]!.availableVersion;
      const result = await adapter.firmwareEnqueueOta(
        otaTargets.map((t) => ({ id: t.id, label: t.label, host: t.host, port: t.port, boardId: t.boardId })),
        artifactId,
        version,
      );
      if (!disposed) jobs.set(parseFirmwareJobs(result));
    },
    async retry(jobId) {
      const result = await adapter.firmwareRetry(jobId);
      if (!disposed) jobs.set(parseFirmwareJobs(result));
    },
  };

  const toolBackend: FirmwareToolBackend = {
    catalog: () => LOCAL_CATALOG,
    async refreshCatalog() {
      refresh();
    },
    targets(boardId) {
      return discoveredTargets().filter((entry) =>
        entry.method === "ota" && entry.otaEligible && (entry.boardId === boardId || entry.boardId === null));
    },
    async build(config, onProgress): Promise<FirmwareArtifact> {
      onProgress({ stage: "packaging", percent: 25 });
      const staged = await pickAndStageLocalBin();
      if (!staged) throw new Error("No firmware image (.bin) selected.");
      onProgress({ stage: "packaging", percent: 100 });
      return { id: staged.artifactId, label: staged.label, boardId: config.boardId };
    },
    async flash({ artifactId, target }, onProgress) {
      if (target.method !== "ota") {
        throw new Error("USB serial flashing is not bundled; select a Wi-Fi OTA target or use Serial Console.");
      }
      onProgress({ stage: "queued" });
      const beforeIds = new Set(jobs().map((j) => j.id));
      const next = parseFirmwareJobs(await adapter.firmwareEnqueueOta(
        [{ id: target.id, label: target.label, host: target.host, port: target.port, boardId: target.boardId }],
        artifactId,
        localImage()?.label ?? artifactId,
      ));
      if (!disposed) jobs.set(next);
      const tracked = next.find((job) => !beforeIds.has(job.id) && job.target.id === target.id)
        ?? next.find((job) => job.target.id === target.id);
      if (!tracked) throw new Error("Failed to enqueue OTA upload.");

      onProgress(tracked.progress);
      if (tracked.progress.stage === "complete") return;
      if (tracked.progress.stage === "failed") throw new Error(tracked.progress.error);

      // Poll native job until terminal state, forwarding progress callbacks.
      await new Promise<void>((resolve, reject) => {
        let settled = false;
        const finish = (err?: Error) => {
          if (settled) return;
          settled = true;
          clearInterval(pollJob);
          activeFlashCleanups.delete(abortOnDispose);
          if (err) reject(err);
          else resolve();
        };
        const abortOnDispose = () => finish();
        const pollJob = setInterval(() => {
          if (disposed) {
            finish();
            return;
          }
          try {
            const latest = parseFirmwareJobs(adapter.firmwareJobs());
            jobs.set(latest);
            const current = latest.find((job) => job.id === tracked.id);
            if (!current) {
              finish(new Error("Firmware transfer job is no longer tracked."));
              return;
            }
            onProgress(current.progress);
            if (current.progress.stage === "complete") {
              finish();
            } else if (current.progress.stage === "failed") {
              finish(new Error(current.progress.error));
            }
          } catch (cause) {
            finish(cause instanceof Error ? cause : new Error(String(cause)));
          }
        }, 150);
        activeFlashCleanups.add(abortOnDispose);
      });
    },
  };

  return {
    updateBackend,
    toolBackend,
    refresh,
    dispose,
  };
}
