import { signal } from "nsh";

export const EXTENSION_REVOCATIONS_STARTUP_DELAY_MS = 8_000;
export const EXTENSION_REVOCATIONS_TRIAL_RETRY_MS = 15_000;
export const EXTENSION_REVOCATIONS_FRESH_MS = 60_000;
const MAX_TRIAL_RETRIES = 3;

export type ExtensionRevocationsSyncStatus =
  | "skipped"
  | "not_found"
  | "deferred_trial"
  | "updated"
  | "up_to_date";

export interface ExtensionRevocationsSyncResult {
  readonly status: ExtensionRevocationsSyncStatus;
  readonly sequence?: number;
  readonly revokedInstalledIds: readonly string[];
}

export interface NativeExtensionRevocationsSessionAdapter {
  syncExtensionRevocations(): Promise<unknown>;
}

export interface ExtensionRevocationsControllerOptions {
  readonly session: NativeExtensionRevocationsSessionAdapter;
  readonly enabled: boolean;
  readonly now?: () => number;
  readonly scheduleDelayed?: (fn: () => void, delayMs: number) => () => void;
}

export interface ExtensionRevocationsController {
  readonly revokedInstalledIds: () => readonly string[];
  maybeStartBackgroundSync(): void;
  syncNow(): Promise<ExtensionRevocationsSyncResult | null>;
  ensureFreshForInstall(): Promise<void>;
  dispose(): void;
}

function defaultScheduleDelayed(fn: () => void, delayMs: number): () => void {
  const timer = setTimeout(fn, delayMs);
  return () => clearTimeout(timer);
}

function isValidStatus(value: unknown): value is ExtensionRevocationsSyncStatus {
  return value === "skipped"
    || value === "not_found"
    || value === "deferred_trial"
    || value === "updated"
    || value === "up_to_date";
}

export function parseExtensionRevocationsResult(raw: unknown): ExtensionRevocationsSyncResult {
  const obj = raw !== null && typeof raw === "object" ? raw as Record<string, unknown> : {};
  const status: ExtensionRevocationsSyncStatus = isValidStatus(obj.status) ? obj.status : "skipped";
  const sequence = typeof obj.sequence === "number" && Number.isFinite(obj.sequence) && obj.sequence >= 0
    ? Math.trunc(obj.sequence)
    : undefined;
  const revokedInstalledIds = Array.isArray(obj.revokedInstalledIds)
    ? obj.revokedInstalledIds.filter((item): item is string => typeof item === "string" && item.length > 0)
    : [];
  return sequence !== undefined
    ? { status, sequence, revokedInstalledIds }
    : { status, revokedInstalledIds };
}

export function createExtensionRevocationsController(
  options: ExtensionRevocationsControllerOptions,
): ExtensionRevocationsController {
  const now = options.now ?? (() => Date.now());
  const scheduleDelayed = options.scheduleDelayed ?? defaultScheduleDelayed;

  const revokedInstalledIds = signal<readonly string[]>([]);
  let disposed = false;
  let startupStarted = false;
  let trialRetries = 0;
  let lastFreshAtMs = 0;
  let activeSync: Promise<ExtensionRevocationsSyncResult | null> | null = null;
  let cancelTimer: (() => void) | null = null;

  function clearTimer(): void {
    cancelTimer?.();
    cancelTimer = null;
  }

  function runSync(): Promise<ExtensionRevocationsSyncResult | null> {
    if (disposed || !options.enabled) return Promise.resolve(null);
    if (activeSync) return activeSync;

    let promise: Promise<ExtensionRevocationsSyncResult | null> | null = null;
    promise = (async (): Promise<ExtensionRevocationsSyncResult | null> => {
      try {
        const raw = await options.session.syncExtensionRevocations();
        if (disposed) return null;
        const parsed = parseExtensionRevocationsResult(raw);
        if (parsed.status === "updated" || parsed.status === "up_to_date") {
          revokedInstalledIds.set(parsed.revokedInstalledIds);
        }
        if (parsed.status !== "deferred_trial") {
          lastFreshAtMs = now();
          trialRetries = 0;
        }
        return parsed;
      } catch {
        return null;
      } finally {
        if (activeSync === promise) activeSync = null;
      }
    })();

    activeSync = promise;
    return promise;
  }

  function scheduleBackgroundAttempt(delayMs: number): void {
    if (disposed || !options.enabled) return;
    clearTimer();
    cancelTimer = scheduleDelayed(() => {
      cancelTimer = null;
      void runSync().then((result) => {
        if (disposed) return;
        if (result?.status === "deferred_trial" && trialRetries < MAX_TRIAL_RETRIES) {
          trialRetries += 1;
          scheduleBackgroundAttempt(EXTENSION_REVOCATIONS_TRIAL_RETRY_MS);
        }
      });
    }, delayMs);
  }

  return {
    revokedInstalledIds: () => revokedInstalledIds(),
    maybeStartBackgroundSync() {
      if (disposed || !options.enabled || startupStarted) return;
      startupStarted = true;
      scheduleBackgroundAttempt(EXTENSION_REVOCATIONS_STARTUP_DELAY_MS);
    },
    syncNow() {
      return runSync();
    },
    async ensureFreshForInstall() {
      if (disposed || !options.enabled) return;
      if (lastFreshAtMs > 0 && now() - lastFreshAtMs < EXTENSION_REVOCATIONS_FRESH_MS) return;
      await runSync();
    },
    dispose() {
      disposed = true;
      clearTimer();
    },
  };
}
