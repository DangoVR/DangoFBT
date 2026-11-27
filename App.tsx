import { mount, nativeComponent, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";

/**
 * Native 3D viewport backed directly in Rust (`ext/slimevr-native` + `crates/slimevr-viewport`).
 * High-rate 61-bone poses flow directly from `slimevr-host` to `wgpu` in Rust without crossing JS.
 */
export const Viewport3D = nativeComponent<
  {
    scene: "skeleton" | "imu";
    styleMode?: "mesh" | "lines";
    cameraPreset?: "sidebar" | "vr-mode" | "manual" | "scaled" | "default";
    trackerKey?: string;
  },
  {
    availability: { backend: "gpu" | "projected-fallback" };
  }
>("slimevr.viewport3d", {
  props: ["scene", "styleMode", "cameraPreset", "trackerKey"],
  events: ["availability"],
});

export function App() {
  const activeRoute = signal<"home" | "checklist" | "settings" | "onboarding">("home");

  return (
    <View class="flex-1 bg-background">
      <Text class="p-4 text-foreground">SlimeVR Rust + NSH Shell ({activeRoute()})</Text>
    </View>
  );
}

mount(() => (
  <Window id="main" title="SlimeVR">
    <App />
  </Window>
));
