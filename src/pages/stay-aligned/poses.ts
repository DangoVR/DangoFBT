import flatImage from "../../../assets/images/stay-aligned/StayAlignedFloor.webp";
import sittingImage from "../../../assets/images/stay-aligned/StayAlignedSitting.webp";
import standingImage from "../../../assets/images/stay-aligned/StayAlignedStanding.webp";
import type { StayAlignedPreset } from "../../store";

export const poseOrder: readonly StayAlignedPreset[] = ["Standing", "SittingChair", "FlatGround"];
export const poses = {
  Standing: { key: "settings-stay_aligned-pose-standing", image: standingImage },
  SittingChair: { key: "settings-stay_aligned-pose-sitting", image: sittingImage },
  FlatGround: { key: "settings-stay_aligned-pose-flat", image: flatImage },
};

/** A snapshot of one preset from the active user profile. */
export interface StayAlignedPoseState {
  readonly source: "recorded" | "default" | "unrecorded";
  readonly enabled: boolean;
  readonly angles?: { readonly upperLeg: number; readonly lowerLeg: number; readonly foot: number };
}

export type StayAlignedRecordingFailureReason =
  | "missing_trackers"
  | "not_calibrated"
  | "not_still"
  | "position_unknown"
  | "wrong_pose";

/** Recording outcomes are published by the engine; command admission alone does not save a pose. */
export type StayAlignedRecording = {
  /** A new ID for every accepted recording, including retries of the same pose. */
  readonly id: number;
  readonly pose: StayAlignedPreset;
} & (
  | { readonly phase: "running" | "completed" | "cancelled" }
  | { readonly phase: "failed"; readonly message?: string; readonly reason?: StayAlignedRecordingFailureReason }
);

export type StayAlignedPosition = StayAlignedPreset | "Kneeling";

export interface StayAlignedUiState {
  readonly enabled: boolean;
  readonly pauseCenteringWhenNotUpright?: boolean;
  readonly poses: Readonly<Partial<Record<StayAlignedPreset, StayAlignedPoseState>>>;
  readonly recording: StayAlignedRecording | null;
  readonly detectedPose?: StayAlignedPosition | null;
  readonly missingParts?: readonly string[];
}

export type StayAlignedUpdate =
  | { kind: "enabled"; enabled: boolean }
  | { kind: "pauseNotUpright"; enabled: boolean }
  | { kind: "poseEnabled"; pose: StayAlignedPreset; enabled: boolean }
  | { kind: "resetPose"; pose: StayAlignedPreset };
