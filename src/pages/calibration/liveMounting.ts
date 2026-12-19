import { untracked } from "nsh";
import { persistentTrackerId, type DeviceMetadata, type EngineCommand, type EngineStore, type TrackerKey } from "../../store";
import type { ManualMountingUpdate } from "./ManualMountingPage";

interface MountingAdapterOptions {
  store: Pick<EngineStore, "tracker">;
  getDeviceMetadata(): unknown;
  dispatchCommand(command: Extract<EngineCommand, { kind: "SetManualMounting" }>): Promise<unknown>;
}

function signedYaw(degrees: number): number {
  const angle = degrees % 360;
  return angle > 180 ? angle - 360 : angle < -180 ? angle + 360 : angle;
}

function wheelYaw(yaw: number): number {
  // The wheel matches exact 45° presets; allow for native f32 quaternion roundoff.
  const preset = Math.round(yaw / 45) * 45;
  return Math.abs(yaw - preset) < 0.00005 ? preset : yaw;
}

/** Prefer the active calibration over an older manual preset when fixing a tracker. */
export function createLiveMountingAdapter(adapter: MountingAdapterOptions) {
  return {
    mountingYawDeg(tracker: TrackerKey): number | null {
      // Opening the editor reads the mounting once; live IMU samples don't change it.
      const row = untracked(() => adapter.store.tracker(tracker));
      const id = row && persistentTrackerId(row);
      if (id === undefined) return null;
      if (row?.mountingYawDeg != null) return wheelYaw(row.mountingYawDeg);
      const metadata = adapter.getDeviceMetadata() as DeviceMetadata;
      const q = metadata.trackers[id]?.mountingOrientation;
      if (!q || (q[1] === 0 && q[3] === 0)) return null;
      const angle = 2 * Math.atan2(q[1], q[3]) * 180 / Math.PI;
      return wheelYaw(signedYaw(angle + (row?.mountingYawOffsetDeg ?? 0)));
    },
    async onSetMountingYaw({ tracker, epoch, yawDeg, fixed }: ManualMountingUpdate): Promise<void> {
      if (epoch === null) throw new Error("No active profile for mounting calibration.");
      const offset = untracked(() => adapter.store.tracker(tracker)?.mountingYawOffsetDeg) ?? 0;
      const halfAngle = signedYaw(yawDeg - offset) * Math.PI / 360;
      await adapter.dispatchCommand({ kind: "SetManualMounting", tracker, epoch, fixed, rotationXyzw: [0, Math.sin(halfAngle), 0, Math.cos(halfAngle)] });
    },
  };
}
