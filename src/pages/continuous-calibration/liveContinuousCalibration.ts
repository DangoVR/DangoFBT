import { cleanup, computed, effect, signal } from "nsh";
import type { EngineStore, ProfileEpoch } from "../../store";
import type {
  ContinuousCalibrationTrackerEntry,
  ContinuousCalibrationUiState,
  ContinuousCalibrationUpdate,
} from "./types";

export interface NativeContinuousCalibrationAdapter {
  store: Pick<EngineStore, "profileEpoch">;
  /** Reactive predicate; when true, periodically refreshes native heading diagnostics. */
  active?: () => boolean;
  getContinuousCalibrationState(): unknown;
  setContinuousCalibrationEnabled(enabled: boolean): unknown;
  setContinuousCalibrationBypass(bypassed: boolean): unknown;
}

export interface LiveContinuousCalibrationHandle {
  state: () => ContinuousCalibrationUiState | null;
  onUpdateContinuousCalibration: (update: ContinuousCalibrationUpdate) => Promise<void>;
  refresh: () => void;
  dispose: () => void;
}

function parseTrackerEntry(raw: unknown): ContinuousCalibrationTrackerEntry | null {
  if (!raw || typeof raw !== "object") return null;
  const obj = raw as Record<string, unknown>;
  if (typeof obj.name !== "string") return null;
  let id: ContinuousCalibrationTrackerEntry["id"];
  if (obj.id && typeof obj.id === "object") {
    const rawId = obj.id as Record<string, unknown>;
    if (typeof rawId.slot === "number" && typeof rawId.generation === "number") {
      id = { slot: rawId.slot, generation: rawId.generation };
    }
  }
  return {
    id,
    name: obj.name,
    bone: typeof obj.bone === "string" ? obj.bone : null,
    status: typeof obj.status === "string" ? obj.status : "Ok",
    locked: obj.locked === true,
    yawCorrectionDeg:
      typeof obj.yawCorrectionDeg === "number" && Number.isFinite(obj.yawCorrectionDeg)
        ? obj.yawCorrectionDeg
        : null,
    sigmaDeg:
      typeof obj.sigmaDeg === "number" && Number.isFinite(obj.sigmaDeg)
        ? obj.sigmaDeg
        : null,
    mountingMismatchDeg:
      typeof obj.mountingMismatchDeg === "number" && Number.isFinite(obj.mountingMismatchDeg)
        ? obj.mountingMismatchDeg
        : null,
    magEnabled: obj.magEnabled === true,
    reliableReference: obj.reliableReference === true,
  };
}

export function parseContinuousCalibrationState(raw: unknown): ContinuousCalibrationUiState | null {
  if (!raw || typeof raw !== "object") return null;
  const obj = raw as Record<string, unknown>;
  if (typeof obj.enabled !== "boolean") return null;
  const trackers = Array.isArray(obj.trackers)
    ? obj.trackers
        .map(parseTrackerEntry)
        .filter((item): item is ContinuousCalibrationTrackerEntry => item !== null)
    : undefined;
  return {
    enabled: obj.enabled,
    bypassed: obj.enabled && obj.bypassed === true,
    trackers,
  };
}

/** Reactive Continuous Calibration state, enable, and bypass adapter backed by the native session. */
export function createLiveContinuousCalibrationAdapter(
  adapter: NativeContinuousCalibrationAdapter,
): LiveContinuousCalibrationHandle {
  const snapshot = signal<{ epoch: ProfileEpoch | null; state: ContinuousCalibrationUiState | null } | null>(null);
  let disposed = false;

  const refresh = () => {
    if (disposed) return;
    const epoch = adapter.store.profileEpoch();
    snapshot.set({ epoch, state: parseContinuousCalibrationState(adapter.getContinuousCalibrationState()) });
  };

  const state = computed(() => {
    const epoch = adapter.store.profileEpoch();
    const cached = snapshot();
    return cached && cached.epoch === epoch
      ? cached.state
      : parseContinuousCalibrationState(adapter.getContinuousCalibrationState());
  });

  let timer: ReturnType<typeof setInterval> | null = null;
  const stopTimer = () => {
    if (timer !== null) {
      clearInterval(timer);
      timer = null;
    }
  };

  const dispose = () => {
    disposed = true;
    stopTimer();
  };

  if (adapter.active) {
    effect(() => {
      const shouldPoll = !disposed && adapter.active!();
      stopTimer();
      if (!shouldPoll) return;
      timer = setInterval(refresh, 500);
    });
    cleanup(dispose);
  }

  return {
    state,
    async onUpdateContinuousCalibration(update) {
      const epoch = adapter.store.profileEpoch();
      const result =
        update.kind === "enabled"
          ? await adapter.setContinuousCalibrationEnabled(update.enabled)
          : await adapter.setContinuousCalibrationBypass(update.bypassed);
      if (!disposed) {
        snapshot.set({ epoch, state: parseContinuousCalibrationState(result) });
      }
    },
    refresh,
    dispose,
  };
}
