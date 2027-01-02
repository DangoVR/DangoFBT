import { computed, effect, gpuView, linkedSignal, nativeComponent, platform, signal, View, type KeyEvent, type MouseEvent, type TouchPoint, type ViewProps } from "nsh";
import { SoftwareViewport } from "dangofbt-viewport-nshm";
import type { GameOffsets } from "../pages/settings/settingsBackend";
import type { Bone, Translate } from "../store/types";

export type GuideMotion =
  | "Stand" | "Step" | "Bend" | "Heels" | "Arms" | "Lean" | "HingeShift"
  | "ReachLeft" | "ReachRight"
  | "PoseFeet" | `Pose${"Down" | "Back" | "Forward" | "Side"}${"" | "Tiptoe"}`
  | "MeasureLegFloor" | "MeasureLegKnee" | "MeasureLegHip"
  | "MeasureArms" | "MeasureArmsForward" | "MeasureArmsBent";

type Availability = { backend: "gpu" | "projected-fallback" };
export type ArmStatus = "neutral" | "adjusted" | "missing" | "ambiguous" | { gapCm: number };

export interface CalibrationGuideConfig {
  readonly mode: "accel18" | "magSphere" | "gyroAxis";
  readonly sessionKey?: string;
  readonly axis?: "x" | "y" | "z";
  readonly targetTurns?: number;
  readonly firmwareCompletedCount?: number;
  readonly active?: boolean;
  readonly resetToken?: number;
}

export interface CalibrationCoverageEvent {
  readonly mode: CalibrationGuideConfig["mode"];
  readonly covered: number;
  readonly total: number;
  readonly turns: number;
  readonly targetTurns: number;
  readonly rateDps: number;
}

type Interaction = {
  pick: number | null;
  status: readonly ArmStatus[] | null;
  calibrationCoverage?: CalibrationCoverageEvent;
};

interface ViewportProps extends Pick<ViewProps, "class" | "testID" | "style"> {
  t: Translate;
  scene: "skeleton" | "imu";
  replay?: boolean;
  replaySide?: "a" | "b";
  gamePoint?: Omit<GameOffsets, "enabled"> & {
    bone: Bone;
    view: "live" | "front" | "side" | "lift" | "bend" | "reach";
    detail: boolean;
  };
  onGamePick?: (index: number) => void;
  onArmStatus?: (status: readonly ArmStatus[]) => void;
  guideMotion?: GuideMotion;
  guideView?: "front" | "side" | "feet";
  guideRun?: number;
  guidePlaying?: boolean;
  guideLoop?: boolean;
  styleMode?: "mesh" | "lines";
  cameraPreset?: "sidebar" | "vr-mode" | "manual" | "scaled" | "default";
  trackerKey?: string;
  imuModel?: "Wifi" | "Generic" | "Hid" | "auto";
  calibrationGuide?: CalibrationGuideConfig;
  onCalibrationCoverage?: (event: CalibrationCoverageEvent) => void;
  paused?: boolean;
  throttled?: boolean;
  resetCamera?: number;
  camera?: ViewportCamera;
  onAvailability?: (event: Availability) => void;
}

const viewport = platform.os === "windows" ? nativeComponent : gpuView;
const GpuViewport = viewport<{ config: string }, { availability: Availability; interaction: Interaction }>("dangofbt.viewport3d", {
  props: ["config"],
  events: ["availability", "interaction"],
});

const wheelStep = Math.log(0.95);
const home = () => ({ orbitX: 0, orbitY: 0, panX: 0, panY: 0, zoom: 0 });
type Finger = Pick<TouchPoint, "pageX" | "pageY">;

export interface ViewportCamera {
  state(): { resetCamera: number; camera: { orbitX: number; orbitY: number; panX: number; panY: number; zoom: number } };
  reset(): void;
  start(points: Finger[], shift?: boolean): void;
  move(points: Finger[], shift: boolean, touch: boolean): void;
  end(points: Finger[], time: number, release?: Finger): boolean;
  cancel(): void;
  mouseMove(event: Pick<MouseEvent, "pressedButton" | "pagePosition">): void;
  mouseLeave(): void;
  keyDown(event: KeyEvent): void;
  wheel(dy: number, lines: boolean): void;
  pinch(delta: number): void;
}

export function createViewportCamera(request: number | (() => number) = 0): ViewportCamera {
  const requested = computed(() => typeof request === "function" ? request() : request);
  const localResets = signal(0);
  const generation = computed<number>((previous: number | undefined) => {
    const initial = requested();
    localResets();
    return previous === undefined ? initial : previous + 1;
  });
  const state = linkedSignal(() => ({ resetCamera: generation(), camera: home() }));
  let x = 0, y = 0, span = 0;
  let dragging = false, pinching = false, multiple = false, tapping = false;
  let lastTap: { x: number; y: number; time: number; generation: number } | undefined;
  let mouse: MouseEvent["pagePosition"] | undefined;

  function cancel() {
    tapping = false;
    lastTap = undefined;
  }

  function reset() {
    cancel();
    localResets.update((count) => count + 1);
  }

  function change(dx: number, dy: number, pan: boolean, zoom = 0) {
    if (!dx && !dy && !zoom) return;
    cancel();
    const { resetCamera, camera: current } = state();
    const camera = { ...current };
    if (pan) {
      camera.panX += dx;
      camera.panY += dy;
    } else {
      camera.orbitX += dx;
      camera.orbitY += dy;
    }
    camera.zoom += zoom;
    state.set({ resetCamera, camera });
  }

  function start([a, b]: Finger[], shift = false) {
    multiple = !!b;
    tapping = !multiple && !shift;
    dragging = pinching = false;
    x = b ? (a.pageX + b.pageX) / 2 : a.pageX;
    y = b ? (a.pageY + b.pageY) / 2 : a.pageY;
    span = b ? Math.hypot(a.pageX - b.pageX, a.pageY - b.pageY) : 0;
    if (!tapping) lastTap = undefined;
  }

  function move([a, b]: Finger[], shift: boolean, touch: boolean) {
    if (!a || multiple !== !!b) return;
    const nextX = b ? (a.pageX + b.pageX) / 2 : a.pageX;
    const nextY = b ? (a.pageY + b.pageY) / 2 : a.pageY;
    const dx = nextX - x, dy = nextY - y;
    let zoom = 0;
    if (b) {
      const distance = Math.hypot(a.pageX - b.pageX, a.pageY - b.pageY);
      if (distance < 16 || span < 16) {
        pinching = false;
        span = distance;
      } else if (pinching || Math.abs(distance - span) >= 3) {
        pinching = true;
        zoom = Math.log(Math.max(0.5, Math.min(2, distance / span)));
        span = distance;
      }
    }
    if (!dragging && (touch ? Math.hypot(dx, dy) >= (b ? 8 : 3) : dx || dy)) dragging = true;
    if (dragging) {
      x = nextX;
      y = nextY;
    }
    change(dragging ? dx : 0, dragging ? dy : 0, multiple || shift, zoom);
  }

  function end(remaining: Finger[], time: number, release?: Finger) {
    if (remaining.length >= 2) start(remaining);
    if (remaining.length || !tapping) return false;
    tapping = false;
    if (release && Math.hypot(release.pageX - x, release.pageY - y) >= 3) {
      lastTap = undefined;
      return false;
    }
    const epoch = generation();
    if (lastTap?.generation === epoch && time - lastTap.time <= 300 && Math.hypot(x - lastTap.x, y - lastTap.y) <= 16) {
      reset();
      return false;
    }
    lastTap = { x, y, time, generation: epoch };
    return true;
  }

  function mouseMove(event: Pick<MouseEvent, "pressedButton" | "pagePosition">) {
    const point = event.pagePosition;
    if (mouse && (event.pressedButton === "middle" || event.pressedButton === "right")) {
      change(point.x - mouse.x, point.y - mouse.y, true);
    }
    mouse = point;
  }

  function keyDown({ key, modifiers }: KeyEvent) {
    if (modifiers.control || modifiers.alt || modifiers.platform) return;
    switch (key) {
      case "ArrowLeft": change(-12, 0, modifiers.shift); break;
      case "ArrowRight": change(12, 0, modifiers.shift); break;
      case "ArrowUp": change(0, -12, modifiers.shift); break;
      case "ArrowDown": change(0, 12, modifiers.shift); break;
      case "+": case "=": change(0, 0, false, -wheelStep); break;
      case "-": change(0, 0, false, wheelStep); break;
      case "Home": reset(); break;
    }
  }

  return {
    state, reset, start, move, end, mouseMove, keyDown,
    cancel,
    mouseLeave: () => { mouse = undefined; },
    wheel: (dy: number, lines: boolean) => change(0, 0, false, dy * wheelStep * (lines ? 1 : 0.01)),
    pinch: (delta: number) => { if (delta > -1) change(0, 0, false, Math.log1p(delta)); },
  };
}

const windowVisibleSources: Array<() => boolean> = [];

/** Registers the host window visibility accessor so all viewports unmount native surfaces when hidden. */
export function registerViewportWindowVisible(read: () => boolean): () => void {
  windowVisibleSources.push(read);
  return () => {
    const index = windowVisibleSources.lastIndexOf(read);
    if (index >= 0) windowVisibleSources.splice(index, 1);
  };
}

function readViewportWindowVisible(): boolean {
  const current = windowVisibleSources[windowVisibleSources.length - 1];
  return current ? current() : true;
}

export function Viewport3D(props: ViewportProps) {
  const size = signal({ width: 0, height: 0 });
  const camera = props.camera ?? createViewportCamera(() => props.resetCamera ?? 0);
  const visible = computed(() => readViewportWindowVisible());
  const backend = linkedSignal<Availability["backend"] | undefined>(() => {
    visible();
    return undefined;
  });
  let pickId = 0;
  const pick = linkedSignal<{ id: number; x: number; y: number } | undefined>(() => {
    backend();
    return undefined;
  });
  function interaction({ pick, status, calibrationCoverage }: Interaction) {
    if (status) props.onArmStatus?.(status);
    if (pick !== null) props.onGamePick?.(pick);
    if (calibrationCoverage) props.onCalibrationCoverage?.(calibrationCoverage);
  }
  const config = computed(() => JSON.stringify({
    scene: props.scene, guideMotion: props.guideMotion, guideView: props.guideView,
    replay: props.replay, replaySide: props.replaySide, gamePoint: props.gamePoint, pick: pick(),
    guideRun: props.guideRun, guidePlaying: props.guidePlaying, guideLoop: props.guideLoop, styleMode: props.styleMode,
    cameraPreset: props.cameraPreset, trackerKey: props.trackerKey, imuModel: props.imuModel,
    calibrationGuide: props.calibrationGuide,
    paused: props.paused, throttled: props.throttled, ...size(), ...camera.state(),
  }));

  const drawable = computed(() => visible() && size().width > 0 && size().height > 0);
  effect(() => {
    if (!drawable() || backend()) return;
    // A host without a GPU may never call availability. Allow time for cold device creation.
    const deadline = setTimeout(() => backend.set("projected-fallback"), 1500);
    return () => clearTimeout(deadline);
  });
  function availability(event: Availability) {
    backend.set(event.backend);
    props.onAvailability?.(event);
  }

  return (
    <View
      testID={props.testID}
      class={`bg-viewport overflow-hidden ${props.class ?? ""}`}
      style={[props.style, { direction: "ltr" }]}
      onLayout={({ bounds }) => size.set(bounds.size)}
      accessibilityLabel={props.t("preview-tracking")}
      accessibilityDescription={props.t("preview-camera_controls")}
      focusable
      captureKeys={["left", "right", "up", "down", "shift+left", "shift+right", "shift+up", "shift+down", "home", "=", "-", "shift+="]}
      onKeyDown={camera.keyDown}
      onStartShouldSetResponder={() => true}
      onResponderGrant={() => true}
      onResponderTerminationRequest={() => false}
      onResponderStart={(event) => camera.start(event.touches, event.modifiers.shift)}
      onResponderMove={(event) => camera.move(event.touches, event.modifiers.shift, event.pointerType === "touch")}
      onResponderEnd={(event) => {
        if (!camera.end(event.touches, event.timestamp, event) || !props.onGamePick || !drawable()) return;
        const { width, height } = size();
        pick.set({ id: ++pickId, x: event.locationX / width, y: event.locationY / height });
      }}
      onResponderTerminate={camera.cancel}
      onMouseEnter={camera.mouseMove}
      onMouseMove={camera.mouseMove}
      onMouseLeave={camera.mouseLeave}
      onWheel={(event) => camera.wheel(event.delta.y, event.deltaMode === "lines")}
      onPinch={(event) => camera.pinch(event.delta)}
    >
      {/* NSH needs the clip on the native view itself to bound each frame's damage. */}
      <If when={visible()}>
        <GpuViewport class="absolute inset-0 overflow-hidden pointer-events-none" config={config()}
          onAvailability={availability} onInteraction={interaction} />
        <If when={backend() === "projected-fallback"}>
          <View class="absolute inset-0 pointer-events-none" testID={props.testID && `${props.testID}-software`}>
            <SoftwareViewport config={config()} onInteraction={({ value }) => interaction(value as Interaction)} />
          </View>
        </If>
      </If>
    </View>
  );
}
