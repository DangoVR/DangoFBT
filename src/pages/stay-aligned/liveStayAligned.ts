import { cleanup, computed, effect, signal } from "nsh";
import type { EngineStore, ProfileEpoch, StayAlignedPreset } from "../../store";
import type { StayAlignedPoseState, StayAlignedPosition, StayAlignedRecording, StayAlignedUiState, StayAlignedUpdate } from "./poses";

export interface NativeStayAlignedAdapter {
  store: Pick<EngineStore, "profileEpoch">;
  /** Reactive predicate; when true (or while recording), polls recording status. */
  active?: () => boolean;
  getStayAlignedState(): unknown;
  setStayAlignedEnabled(enabled: boolean): unknown;
  setStayAlignedPauseNotUpright?(enabled: boolean): unknown;
  setStayAlignedPoseEnabled(pose: StayAlignedPreset, enabled: boolean): unknown;
  resetStayAlignedPose(pose: StayAlignedPreset): unknown;
  cancelStayAlignedPoseRecording(): unknown;
}

export interface LiveStayAlignedHandle {
  state: () => StayAlignedUiState | null;
  onUpdateStayAligned: (update: StayAlignedUpdate) => Promise<void>;
  onCancelPoseRecording: (pose: StayAlignedPreset) => Promise<void>;
  refresh: () => void;
  dispose: () => void;
}

const POSES: readonly StayAlignedPreset[] = ["Standing", "SittingChair", "FlatGround"];

function parsePose(raw: unknown): StayAlignedPoseState | undefined {
  if (!raw || typeof raw !== "object") return undefined;
  const obj = raw as Record<string, unknown>;
  const source = obj.source === "recorded" || obj.source === "default" || obj.source === "unrecorded"
    ? obj.source
    : "unrecorded";
  const enabled = obj.enabled === true;
  let angles: StayAlignedPoseState["angles"];
  if (obj.angles && typeof obj.angles === "object") {
    const a = obj.angles as Record<string, unknown>;
    if (typeof a.upperLeg === "number" && typeof a.lowerLeg === "number" && typeof a.foot === "number") {
      angles = { upperLeg: a.upperLeg, lowerLeg: a.lowerLeg, foot: a.foot };
    }
  }
  return { source, enabled, angles };
}

function parseRecording(raw: unknown): StayAlignedRecording | null {
  if (!raw || typeof raw !== "object") return null;
  const obj = raw as Record<string, unknown>;
  if (typeof obj.id !== "number") return null;
  const pose = POSES.find((p) => p === obj.pose);
  if (!pose) return null;
  if (obj.phase === "running" || obj.phase === "completed" || obj.phase === "cancelled") {
    return { id: obj.id, pose, phase: obj.phase };
  }
  if (obj.phase === "failed") {
    const reason = obj.reason === "missing_trackers"
      || obj.reason === "not_calibrated"
      || obj.reason === "not_still"
      || obj.reason === "position_unknown"
      || obj.reason === "wrong_pose"
      ? obj.reason
      : undefined;
    return {
      id: obj.id,
      pose,
      phase: "failed",
      message: typeof obj.message === "string" ? obj.message : undefined,
      reason,
    };
  }
  return null;
}

const ALL_POSES: readonly StayAlignedPosition[] = ["Standing", "SittingChair", "FlatGround", "Kneeling"];

export function parseStayAlignedState(raw: unknown): StayAlignedUiState | null {
  if (!raw || typeof raw !== "object") return null;
  const obj = raw as Record<string, unknown>;
  if (typeof obj.enabled !== "boolean") return null;
  const rawPoses = obj.poses && typeof obj.poses === "object" ? obj.poses as Record<string, unknown> : {};
  const poses: Partial<Record<StayAlignedPreset, StayAlignedPoseState>> = {};
  for (const pose of POSES) {
    const parsed = parsePose(rawPoses[pose]);
    if (parsed) poses[pose] = parsed;
  }
  const detectedPose = ALL_POSES.find((p) => p === obj.detectedPose) ?? null;
  const missingParts = Array.isArray(obj.missingParts)
    ? obj.missingParts.filter((entry): entry is string => typeof entry === "string")
    : [];
  return {
    enabled: obj.enabled,
    pauseCenteringWhenNotUpright: obj.pauseCenteringWhenNotUpright === true,
    poses,
    recording: parseRecording(obj.recording),
    detectedPose,
    missingParts,
  };
}

/** Reactive Stay Aligned state and command adapter backed by the native session. */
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
      const shouldPoll = !disposed && (adapter.active!() || state()?.recording?.phase === "running");
      stopTimer();
      if (!shouldPoll) return;
      timer = setInterval(refresh, 250);
    });
    cleanup(dispose);
  }

  return {
    state,
    async onUpdateStayAligned(update) {
      const epoch = adapter.store.profileEpoch();
      let result: unknown;
      switch (update.kind) {
        case "enabled":
          result = await adapter.setStayAlignedEnabled(update.enabled);
          break;
        case "pauseNotUpright":
          result = adapter.setStayAlignedPauseNotUpright
            ? await adapter.setStayAlignedPauseNotUpright(update.enabled)
            : adapter.getStayAlignedState();
          break;
        case "poseEnabled":
          result = await adapter.setStayAlignedPoseEnabled(update.pose, update.enabled);
          break;
        case "resetPose":
          result = await adapter.resetStayAlignedPose(update.pose);
          break;
      }
      if (!disposed) {
        snapshot.set({ epoch, state: parseStayAlignedState(result) });
      }
    },
    async onCancelPoseRecording() {
      const epoch = adapter.store.profileEpoch();
      const result = await adapter.cancelStayAlignedPoseRecording();
      if (!disposed) {
        snapshot.set({ epoch, state: parseStayAlignedState(result) });
      }
    },
    refresh,
    dispose,
  };
}
