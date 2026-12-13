import { nativeComponent } from "nsh";

export type GuideMotion =
  | "Stand" | "Step" | "Bend" | "Heels" | "Arms" | "Lean" | "HingeShift"
  | "PoseFeet" | `Pose${"Back" | "Forward" | "Side"}${"" | "Tiptoe"}`;

/** Both live and instructional poses stay on the Rust side of the viewport. */
export const Viewport3D = nativeComponent<
  {
    scene: "skeleton" | "imu";
    guideMotion?: GuideMotion;
    guideView?: "front" | "side" | "feet";
    guideRun?: number;
    guidePlaying?: boolean;
    styleMode?: "mesh" | "lines";
    cameraPreset?: "sidebar" | "vr-mode" | "manual" | "scaled" | "default";
    trackerKey?: string;
    imuModel?: "OfficialTracker" | "Extension" | "Butterfly" | "auto";
    paused?: boolean;
    throttled?: boolean;
  },
  {
    availability: { backend: "gpu" | "projected-fallback" };
  }
>("slimevr.viewport3d", {
  props: ["scene", "guideMotion", "guideView", "guideRun", "guidePlaying", "styleMode", "cameraPreset", "trackerKey", "imuModel", "paused", "throttled"],
  events: ["availability"],
});
