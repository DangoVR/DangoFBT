import { cleanup, computed, effect, signal } from "nsh";
import type { EngineStore, ProfileEpoch } from "../../store";
import type { StayAlignedTrackerEntry, StayAlignedUiState, StayAlignedUpdate } from "./poses";

export interface NativeStayAlignedAdapter {
  store: Pick<EngineStore, "profileEpoch">;
  /** Reactive predicate; when true, periodically refreshes native heading diagnostics. */
  active?: () => boolean;
  getStayAlignedState(): unknown;
  setStayAlignedEnabled(enabled: boolean): unknown;
}

export interface LiveStayAlignedHandle {
  state: () => StayAlignedUiState | null;
  onUpdateStayAligned: (update: StayAlignedUpdate) => Promise<void>;
  refresh: () => void;
  dispose: () => void;
}

function parseTrackerEntry(raw: unknown): StayAlignedTrackerEntry | null {
  if (!raw || typeof raw !== "object") return null;
  const obj = raw as Record<string, unknown>;
  if (typeof obj.name !== "string") return null;
  let id: StayAlignedTrackerEntry["id"];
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

export function parseStayAlignedState(raw: unknown): StayAlignedUiState | null {
  if (!raw || typeof raw !== "object") return null;
  const obj = raw as Record<string, unknown>;
  if (typeof obj.enabled !== "boolean") return null;
  const trackers = Array.isArray(obj.trackers)
    ? obj.trackers.map(parseTrackerEntry).filter((item): item is StayAlignedTrackerEntry => item !== null)
    : undefined;
  return {
    enabled: obj.enabled,
    trackers,
  };
}

/** Reactive Stay Aligned state and toggle adapter backed by the native session. */
export function createLiveStayAlignedAdapter(adapter: NativeStayAlignedAdapter): LiveStayAlignedHandle {
  const snapshot = signal<{ epoch: ProfileEpoch | null; state: StayAlignedUiState | null } | null>(null);
  let disposed = false;

  const refresh = () => {
    if (disposed) return;
    const epoch = adapter.store.profileEpoch();
    snapshot.set({ epoch, state: parseStayAlignedState(adapter.getStayAlignedState()) });
  };

  const state = computed(() => {
    const epoch = adapter.store.profileEpoch();
    const cached = snapshot();
    return cached && cached.epoch === epoch ? cached.state : parseStayAlignedState(adapter.getStayAlignedState());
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
    async onUpdateStayAligned(update) {
      const epoch = adapter.store.profileEpoch();
      const result = await adapter.setStayAlignedEnabled(update.enabled);
      if (!disposed) {
        snapshot.set({ epoch, state: parseStayAlignedState(result) });
      }
    },
    refresh,
    dispose,
  };
}
