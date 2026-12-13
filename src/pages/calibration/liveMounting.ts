import { untracked } from "nsh";
import { persistentTrackerId, type DeviceMetadata, type EngineCommand, type EngineStore, type TrackerKey } from "../../store";
import type { ManualMountingUpdate } from "./ManualMountingPage";

interface MountingAdapterOptions {
  store: Pick<EngineStore, "tracker">;
  getDeviceMetadata(): unknown;
  dispatchCommand(command: Extract<EngineCommand, { kind: "SetManualMounting" }>): Promise<unknown>;
}

/** Prefer the active calibration over an older manual preset when fixing a tracker. */
export function createLiveMountingAdapter(adapter: MountingAdapterOptions) {
  return {
    mountingYawDeg(tracker: TrackerKey): number | null {
      // Opening the editor reads the mounting once; live IMU samples don't change it.
      const row = untracked(() => adapter.store.tracker(tracker));
      const id = row && persistentTrackerId(row);
      if (id === undefined) return null;
      if (row?.mountingYawDeg != null) return row.mountingYawDeg;
      const metadata = adapter.getDeviceMetadata() as DeviceMetadata;
      const q = metadata.trackers[id]?.mountingOrientation;
      if (!q || (q[1] === 0 && q[3] === 0)) return null;
      const angle = 2 * Math.atan2(q[1], q[3]) * 180 / Math.PI;
      const yaw = angle > 180 ? angle - 360 : angle < -180 ? angle + 360 : angle;
      // The wheel matches exact 45° presets; account for native f32 quaternion roundoff.
      const preset = Math.round(yaw / 45) * 45;
      return Math.abs(yaw - preset) < 0.00001 ? preset : yaw;
    },
    async onSetMountingYaw({ tracker, epoch, yawDeg, fixed }: ManualMountingUpdate): Promise<void> {
      if (epoch === null) throw new Error("No active profile for mounting calibration.");
      const halfAngle = yawDeg * Math.PI / 360;
      await adapter.dispatchCommand({ kind: "SetManualMounting", tracker, epoch, fixed, rotationXyzw: [0, Math.sin(halfAngle), 0, Math.cos(halfAngle)] });
    },
  };
}
