import { cleanup, computed, linkedSignal, PanResponder, signal, View, windowSize, type ViewRef } from "nsh";
import { Tooltip } from "./Overlays";

export const SETTINGS_SIDEBAR_DEFAULT_WIDTH = 224;
export const SETTINGS_SIDEBAR_MIN_WIDTH = 180;
export const SETTINGS_SIDEBAR_MAX_WIDTH = 420;
export const SETTINGS_SIDEBAR_CONTENT_RESERVE_PX = 360;

export const PROPORTIONS_PREVIEW_DEFAULT_WIDTH = 384;
export const PROPORTIONS_PREVIEW_MIN_WIDTH = 280;
export const PROPORTIONS_PREVIEW_MAX_WIDTH = 720;
export const PROPORTIONS_PREVIEW_CONTROLS_RESERVE_PX = 360;

export interface PaneWidthBounds {
  readonly defaultWidth: number;
  readonly minWidth: number;
  readonly maxWidth: number;
  readonly reservePx: number;
}

export function clampPaneWidth(
  requestedWidth: number,
  containerWidth: number,
  bounds: PaneWidthBounds,
): number {
  const maxAllowed = Number.isFinite(containerWidth) && containerWidth > 0
    ? Math.max(bounds.minWidth, Math.min(bounds.maxWidth, Math.floor(containerWidth - bounds.reservePx)))
    : bounds.maxWidth;
  const target = Number.isFinite(requestedWidth) ? Math.round(requestedWidth) : bounds.defaultWidth;
  return Math.min(maxAllowed, Math.max(bounds.minWidth, target));
}

export function clampSettingsSidebarWidth(requestedWidth: number, containerWidth = 0): number {
  return clampPaneWidth(requestedWidth, containerWidth, {
    defaultWidth: SETTINGS_SIDEBAR_DEFAULT_WIDTH,
    minWidth: SETTINGS_SIDEBAR_MIN_WIDTH,
    maxWidth: SETTINGS_SIDEBAR_MAX_WIDTH,
    reservePx: SETTINGS_SIDEBAR_CONTENT_RESERVE_PX,
  });
}

export function clampProportionsPreviewWidth(requestedWidth: number, containerWidth = 0): number {
  return clampPaneWidth(requestedWidth, containerWidth, {
    defaultWidth: PROPORTIONS_PREVIEW_DEFAULT_WIDTH,
    minWidth: PROPORTIONS_PREVIEW_MIN_WIDTH,
    maxWidth: PROPORTIONS_PREVIEW_MAX_WIDTH,
    reservePx: PROPORTIONS_PREVIEW_CONTROLS_RESERVE_PX,
  });
}

export interface ResizablePaneController {
  readonly width: () => number;
  readonly setContainerWidth: (width: number) => void;
  readonly clamp: (requestedWidth: number) => number;
  readonly onDrag: (width: number) => void;
  readonly onCommit: (width: number) => void;
  readonly onCancel: () => void;
  readonly onReset: () => void;
}

export function createResizablePaneWidth(options: {
  controlledWidth: () => number | undefined;
  bounds: PaneWidthBounds;
  onCommit?: (width: number) => void;
}): ResizablePaneController {
  const containerWidth = signal(windowSize().width);
  const localWidth = linkedSignal(() => options.controlledWidth() ?? options.bounds.defaultWidth);
  const dragWidth = signal<number | null>(null);
  const clamp = (requested: number) => clampPaneWidth(requested, containerWidth(), options.bounds);
  const width = computed(() => clamp(dragWidth() ?? localWidth()));

  function commit(nextWidth: number) {
    const clamped = clamp(nextWidth);
    dragWidth.set(null);
    localWidth.set(clamped);
    options.onCommit?.(clamped);
  }

  return {
    width,
    setContainerWidth: (next: number) => {
      if (Number.isFinite(next) && next > 0) containerWidth.set(next);
    },
    clamp,
    onDrag: (next: number) => dragWidth.set(next),
    onCommit: commit,
    onCancel: () => dragWidth.set(null),
    onReset: () => commit(options.bounds.defaultWidth),
  };
}

export interface PaneResizeHandleProps {
  testID?: string;
  label: string;
  class?: string;
  getStartWidth: () => number;
  clampWidth: (requestedWidth: number) => number;
  /** Maps horizontal pointer/key delta (+right / -left) to target pane width delta. */
  widthDelta: (dx: number) => number;
  onDrag: (width: number) => void;
  onCommit: (width: number) => void;
  onCancel: () => void;
  onReset: () => void;
}

export function PaneResizeHandle(props: PaneResizeHandleProps) {
  const hovered = signal(false);
  const dragging = signal(false);
  let handleRef: ViewRef | undefined;
  let startWidth = 0;
  let lastWidth = 0;
  let moved = false;
  let suppressPress = false;
  let lastTapMs = 0;

  cleanup(() => {
    if (dragging()) props.onCancel();
  });

  function finishDrag() {
    dragging.set(false);
    if (moved) {
      moved = false;
      suppressPress = true;
      queueMicrotask(() => {
        suppressPress = false;
      });
      props.onCommit(lastWidth);
    } else {
      props.onCancel();
    }
  }

  const panResponder = PanResponder.create({
    onStartShouldSetPanResponder: () => true,
    onMoveShouldSetPanResponder: () => true,
    onShouldBlockNativeResponder: () => true,
    onPanResponderTerminationRequest: () => false,
    onPanResponderGrant: () => {
      startWidth = props.getStartWidth();
      lastWidth = startWidth;
      moved = false;
      suppressPress = false;
      dragging.set(true);
    },
    onPanResponderMove: (_e, g) => {
      if (!moved && Math.abs(g.dx) < 2) return;
      moved = true;
      lastTapMs = 0;
      lastWidth = props.clampWidth(Math.round(startWidth + props.widthDelta(g.dx)));
      props.onDrag(lastWidth);
    },
    onPanResponderRelease: finishDrag,
    onPanResponderTerminate: finishDrag,
  });

  return (
    <View
      ref={(node) => { handleRef = node; }}
      testID={props.testID ?? "pane-resize-handle"}
      focusable
      role="adjustable"
      accessibilityLabel={props.label}
      tooltip={<Tooltip label={props.label} />}
      class={`w-2 shrink-0 self-stretch items-center justify-center rounded-sm focus-visible:ring-2 focus-visible:ring-ring ${props.class ?? ""}`.trim()}
      hitSlop={{ left: 3, right: 3 }}
      style={{ cursor: "col-resize" }}
      onMouseEnter={() => hovered.set(true)}
      onMouseLeave={() => hovered.set(false)}
      onPress={(e) => {
        handleRef?.focus();
        if (suppressPress) {
          suppressPress = false;
          return;
        }
        const now = Date.now();
        if (e.clickCount >= 2 || now - lastTapMs < 350) {
          lastTapMs = 0;
          props.onReset();
        } else {
          lastTapMs = now;
        }
      }}
      captureKeys={["left", "right", "home", "backspace", "delete", "enter"]}
      onKeyDown={(e) => {
        const step = e.modifiers.shift ? 32 : 16;
        if (e.key === "ArrowLeft") {
          props.onCommit(props.clampWidth(props.getStartWidth() + props.widthDelta(-step)));
        } else if (e.key === "ArrowRight") {
          props.onCommit(props.clampWidth(props.getStartWidth() + props.widthDelta(step)));
        } else if (e.key === "Home" || e.key === "Backspace" || e.key === "Delete" || e.key === "Enter") {
          props.onReset();
        }
      }}
      {...panResponder.panHandlers}
    >
      <View
        class={`w-1 h-10 rounded-full transition duration-120 ease-out motion-reduce:transition-none ${
          dragging()
            ? "bg-primary"
            : hovered()
              ? "bg-muted-foreground/70"
              : "bg-border/60"
        }`}
      />
    </View>
  );
}
