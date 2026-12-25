import { cleanup, computed, LayoutAnimation, PanResponder, reduceMotion, signal, Text, View, type JSX, type ViewRef } from "nsh";
import { ChecklistSidebarWidget, createChecklistCollapseState, readChecklist } from "../checklist";
import type { AppRouter, EngineStore, Translate } from "../../store";
import { Button, Dialog, Icon, IconButton, Input, Tooltip } from "../../ui";

const sidebarTransitionMs = 160;

export const SIDEBAR_DEFAULT_WIDTH = 320;
export const SIDEBAR_MIN_WIDTH = 280;
export const SIDEBAR_MAX_WIDTH = 720;
export const SIDEBAR_MAIN_RESERVE_PX = 480;

/** Clamps a requested sidebar width to `[280, 720]` while reserving space for navigation and Home content. */
export function clampSidebarWidth(requestedWidth: number, windowWidth: number): number {
  const maxAllowed = Number.isFinite(windowWidth) && windowWidth > 0
    ? Math.max(SIDEBAR_MIN_WIDTH, Math.min(SIDEBAR_MAX_WIDTH, Math.floor(windowWidth - SIDEBAR_MAIN_RESERVE_PX)))
    : SIDEBAR_MAX_WIDTH;
  const target = Number.isFinite(requestedWidth) ? Math.round(requestedWidth) : SIDEBAR_DEFAULT_WIDTH;
  return Math.min(maxAllowed, Math.max(SIDEBAR_MIN_WIDTH, target));
}

export interface SidebarResizeHandleProps {
  t: Translate;
  getStartWidth: () => number;
  clampWidth: (requestedWidth: number) => number;
  /** Maps horizontal pointer/key delta (+right / -left) to sidebar width delta; defaults to LTR (`-dx`). */
  widthDelta?: (dx: number) => number;
  onDrag: (width: number) => void;
  onCommit: (width: number) => void;
  onCancel: () => void;
  onReset: () => void;
}

export function SidebarResizeHandle(props: SidebarResizeHandleProps) {
  const hovered = signal(false);
  const dragging = signal(false);
  let handleRef: ViewRef | undefined;
  let startWidth = SIDEBAR_DEFAULT_WIDTH;
  let lastWidth = SIDEBAR_DEFAULT_WIDTH;
  let moved = false;
  let lastTapMs = 0;

  const delta = (dx: number) => (props.widthDelta ? props.widthDelta(dx) : -dx);

  cleanup(() => {
    if (dragging()) props.onCancel();
  });

  const panResponder = PanResponder.create({
    onStartShouldSetPanResponder: () => true,
    onMoveShouldSetPanResponder: () => true,
    onShouldBlockNativeResponder: () => true,
    onPanResponderTerminationRequest: () => false,
    onPanResponderGrant: () => {
      startWidth = props.getStartWidth();
      lastWidth = startWidth;
      moved = false;
      dragging.set(true);
    },
    onPanResponderMove: (_e, g) => {
      if (!moved && Math.abs(g.dx) < 2) return;
      moved = true;
      lastWidth = props.clampWidth(Math.round(startWidth + delta(g.dx)));
      props.onDrag(lastWidth);
    },
    onPanResponderRelease: () => {
      dragging.set(false);
      if (moved) {
        props.onCommit(lastWidth);
      } else {
        props.onCancel();
      }
    },
    onPanResponderTerminate: () => {
      dragging.set(false);
      if (moved) {
        props.onCommit(lastWidth);
      } else {
        props.onCancel();
      }
    },
  });

  return (
    <View
      ref={(node) => { handleRef = node; }}
      testID="sidebar-resize-handle"
      focusable
      role="adjustable"
      accessibilityLabel={props.t("sidebar-resize")}
      tooltip={<Tooltip label={props.t("sidebar-resize")} />}
      class="w-2 shrink-0 self-stretch items-center justify-center rounded-sm focus-visible:ring-2 focus-visible:ring-ring"
      hitSlop={{ left: 3, right: 3 }}
      style={{ cursor: "col-resize" }}
      onMouseEnter={() => hovered.set(true)}
      onMouseLeave={() => hovered.set(false)}
      onPress={(e) => {
        handleRef?.focus();
        if (moved) return;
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
          props.onCommit(props.clampWidth(props.getStartWidth() + delta(-step)));
        } else if (e.key === "ArrowRight") {
          props.onCommit(props.clampWidth(props.getStartWidth() + delta(step)));
        } else if (e.key === "Home" || e.key === "Backspace" || e.key === "Delete" || e.key === "Enter") {
          props.onReset();
        }
      }}
      {...panResponder.panHandlers}
    >
      <View
        class={`w-1 h-10 rounded-full transition duration-120 ease-out ${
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

type Action = "pause" | "bvh" | "recenter";
type Slot = JSX.Element | (() => JSX.Element);

export interface SidebarProps {
  store: EngineStore;
  router: AppRouter;
  /** Rendered width in logical pixels (defaults to `SIDEBAR_DEFAULT_WIDTH`). */
  width?: number;
  /** Native 3D skeleton preview canvas. */
  skeletonSlot?: Slot;
  /** Optional custom checklist widget; receives reactive collapsed getter when provided as a function. */
  checklistSlot?: JSX.Element | ((opts: { collapsed: () => boolean; onCollapsedChange: (next: boolean) => void }) => JSX.Element);
  /** Optional controlled collapsed state for the checklist card; defaults to auto-collapsing when complete. */
  checklistCollapsed?: () => boolean;
  onChecklistCollapsedChange?: (collapsed: boolean) => void;
  userHeightMeters?: number | null;
  hasStandingHeight?: boolean;
  /** Whether the 3D skeleton preview renders solid meshes (true) or lines (false). */
  skeletonMesh?: boolean;
  /** Whether the 3D skeleton preview is enabled. */
  skeletonPreviewVisible?: boolean;
  onResetCamera?: () => void;
  onToggleSkeletonMesh?: () => void;
  onToggleSkeletonPreview?: () => void;
  /** Supply a native save picker when available; null cancels recording. */
  chooseBvhPath?: () => Promise<string | null>;
  /** Configured BVH directory (string or reactive getter); skips the save dialog when non-empty. */
  defaultBvhDirectory?: (() => string | undefined) | string;
}

function renderSlot(slot: Slot | undefined) {
  return typeof slot === "function" ? slot() : slot;
}

export function Sidebar(props: SidebarProps) {
  function animateSidebar() {
    if (!reduceMotion()) LayoutAnimation.configureNext(LayoutAnimation.create(sidebarTransitionMs, "easeInEaseOut", "opacity"));
  }
  const localChecklistCollapse = props.checklistCollapsed
    ? null
    : createChecklistCollapseState(
      () => readChecklist({ store: props.store, router: props.router }).completion,
      animateSidebar,
    );
  const checklistCollapsed = () => (props.checklistCollapsed ? props.checklistCollapsed() : localChecklistCollapse!.collapsed());
  const localPreviewVisible = signal<boolean | null>(null);
  const action = signal<Action | null>(null);
  const error = signal<string | null>(null);
  const pathDialog = signal(false);
  const bvhPath = signal("");

  const previewVisible = () => localPreviewVisible() ?? props.skeletonPreviewVisible ?? true;
  const hasMounts = computed(() => props.store.trackerKeys().some((key) => {
    const tracker = props.store.tracker(key);
    return tracker?.mountingYawDeg != null && !tracker.fallbackActive && tracker.status.kind === "Active" && tracker.status.status === "Ok";
  }));
  const height = computed(() => {
    const meters = props.userHeightMeters;
    return meters == null ? "—" : `${props.hasStandingHeight === false ? "≈ " : ""}${(meters * 100).toFixed(1)} cm`;
  });

  async function run(kind: Action, command: () => Promise<unknown>) {
    if (action() != null) return;
    action.set(kind);
    error.set(null);
    try {
      await command();
    } catch (cause) {
      error.set(cause instanceof Error ? cause.message : String(cause));
    } finally {
      action.set(null);
    }
  }

  function pressRecord() {
    if (action() != null) return;
    if (props.store.bvhRecording()) {
      void run("bvh", () => props.store.toggleBvhRecording());
      return;
    }
    const dir = (typeof props.defaultBvhDirectory === "function" ? props.defaultBvhDirectory() : props.defaultBvhDirectory)?.trim();
    if (dir) {
      void run("bvh", () => props.store.toggleBvhRecording(dir));
    } else if (props.chooseBvhPath) {
      const choose = props.chooseBvhPath;
      void run("bvh", async () => {
        const path = await choose();
        if (path && !props.store.bvhRecording()) await props.store.toggleBvhRecording(path);
      });
    } else {
      error.set(null);
      pathDialog.set(true);
    }
  }

  async function startRecording() {
    const path = bvhPath().trim();
    if (!path) return;
    await run("bvh", async () => {
      if (!props.store.bvhRecording()) await props.store.toggleBvhRecording(path);
      pathDialog.set(false);
    });
  }

  function togglePreviewVisibility() {
    if (props.onToggleSkeletonPreview) {
      props.onToggleSkeletonPreview();
    } else {
      localPreviewVisible.set(!previewVisible());
    }
  }

  function setCollapsed(next: boolean) {
    animateSidebar();
    if (props.onChecklistCollapsedChange) props.onChecklistCollapsedChange(next);
    else localChecklistCollapse?.setCollapsed(next);
  }

  const checklistNode = typeof props.checklistSlot === "function"
    ? props.checklistSlot({ collapsed: checklistCollapsed, onCollapsedChange: setCollapsed })
    : (props.checklistSlot ?? (
      <ChecklistSidebarWidget
        store={props.store} router={props.router}
        collapsed={checklistCollapsed()} onCollapsedChange={setCollapsed}
      />
    ));

  return (
    <View
      testID="sidebar"
      class="min-h-0 shrink-0 gap-2 overflow-hidden"
      style={{ width: props.width ?? SIDEBAR_DEFAULT_WIDTH }}
    >
      <View class={checklistCollapsed()
        ? "shrink-0 overflow-hidden rounded-(--radius) border border-border bg-background p-4"
        : "min-h-0 flex-1 overflow-hidden rounded-(--radius) border border-border bg-background p-4"}
      >
        {checklistNode}
      </View>
      <If when={checklistCollapsed()}>
        <View
          testID="sidebar-skeleton-panel"
          class={`relative min-h-0 flex-1 overflow-hidden rounded-(--radius) border border-border ${previewVisible() ? "bg-viewport" : "bg-background"}`}
        >
          <If when={previewVisible()} else={(
            <Button
              testID="sidebar-preview-reenable"
              variant="ghost"
              class="min-h-0 flex-1 flex-col items-center justify-center gap-2 rounded-none"
              accessibilityLabel={props.store.t("preview-hidden_click_to_enable")}
              onPress={togglePreviewVisibility}
            >
              <Icon name="eye-off" size={28} tone="muted-foreground" />
              <Text class="text-(length:--type-sm) font-medium text-muted-foreground">{props.store.t("preview-disabled_render")}</Text>
              <Text class="text-(length:--type-xs) text-muted-foreground">{props.store.t("preview-hidden_click_to_enable")}</Text>
            </Button>
          )}>
            <View class="min-h-0 flex-1">
              {renderSlot(props.skeletonSlot) ?? (
                <View class="flex-1 items-center justify-center p-4">
                  <Text class="text-muted-foreground">{props.store.t("sidebar-skeleton-unavailable")}</Text>
                </View>
              )}
            </View>
          </If>
          <View class="absolute left-3 top-3 right-3 flex-row items-center justify-between gap-2">
            <Button
              testID="sidebar-height-pill"
              role="link" variant="secondary" size="sm"
              class="h-8 rounded-lg bg-secondary/90 px-2.5"
              accessibilityLabel={`${props.store.t(props.hasStandingHeight ? "calibration-height-standing" : "onboarding-manual_proportions-estimated_height")}: ${height()}`}
              onPress={() => props.router.navigate("/onboarding/body-proportions/scaled")}
            >
              <Text class="text-(length:--type-xs) font-semibold tabular-nums text-foreground">{height()}</Text>
            </Button>
            <View class="flex-row items-center gap-1">
              <If when={props.onResetCamera && previewVisible()}>
                <IconButton
                  testID="sidebar-reset-camera"
                  size="sm" variant="secondary" icon="camera"
                  class="rounded-full bg-secondary/90"
                  accessibilityLabel={props.store.t("preview-reset_camera")}
                  tooltip={<Tooltip label={props.store.t("preview-reset_camera")} />}
                  onPress={() => props.onResetCamera?.()}
                />
              </If>
              <If when={props.onToggleSkeletonMesh && previewVisible()}>
                <IconButton
                  testID="sidebar-toggle-mesh"
                  size="sm" variant="secondary" icon={props.skeletonMesh === false ? "activity" : "cube"}
                  class="rounded-full bg-secondary/90"
                  accessibilityLabel={props.store.t("preview-render_mode")}
                  tooltip={<Tooltip label={props.store.t("preview-render_mode")} />}
                  onPress={() => props.onToggleSkeletonMesh?.()}
                />
              </If>
              <IconButton
                testID="sidebar-toggle-preview"
                size="sm" variant="secondary" icon={previewVisible() ? "eye-off" : "eye"}
                class="rounded-full bg-secondary/90"
                accessibilityLabel={props.store.t(previewVisible() ? "preview-disable_render" : "preview-enable_render")}
                tooltip={<Tooltip label={props.store.t(previewVisible() ? "preview-disable_render" : "preview-enable_render")} />}
                onPress={togglePreviewVisibility}
              />
            </View>
          </View>
          <View class="absolute bottom-3 left-0 right-0 items-center gap-1 px-2">
            <If when={previewVisible() && hasMounts()}>
              <Text testID="sidebar-mounts-legend" class="rounded-md bg-background/90 px-2 py-1 text-center text-(length:--type-xs) text-muted-foreground">
                {props.store.t("preview-tracker-mounts")}
              </Text>
            </If>
            <If when={!pathDialog() && (error() ?? props.store.bvhError?.() ?? null)}>
              {(message) => (
                <View class="rounded-md bg-background/90 px-2 py-1">
                  <Text class="text-(length:--type-xs) text-destructive">{message()}</Text>
                </View>
              )}
            </If>
            <View class="flex-row items-center gap-1.5 rounded-xl border border-border/80 bg-background/90 px-2.5 py-1.5">
              <IconButton
                testID="sidebar-bvh"
                size="sm"
                variant={props.store.bvhRecording() ? "destructive" : "ghost"}
                icon="record"
                selected={props.store.bvhRecording()}
                accessibilityLabel={props.store.t(props.store.bvhRecording() ? "bvh-stop_recording" : "bvh-start_recording")}
                tooltip={<Tooltip label={props.store.t(props.store.bvhRecording() ? "bvh-stop_recording" : "bvh-start_recording")} />}
                busy={action() === "bvh"}
                disabled={action() != null}
                onPress={pressRecord}
              />
              <IconButton
                testID="sidebar-pause"
                size="md"
                variant={props.store.trackingPaused() ? "primary" : "secondary"}
                class="rounded-full"
                icon={props.store.trackingPaused() ? "play" : "pause"}
                selected={props.store.trackingPaused()}
                accessibilityLabel={props.store.t(props.store.trackingPaused() ? "tracking-paused" : "tracking-unpaused")}
                tooltip={<Tooltip label={props.store.t(props.store.trackingPaused() ? "tracking-paused" : "tracking-unpaused")} />}
                busy={action() === "pause"}
                disabled={action() != null}
                onPress={() => { void run("pause", () => props.store.setPauseTracking(!props.store.trackingPaused())); }}
              />
              <IconButton
                testID="sidebar-recenter-mocap"
                size="sm"
                variant="ghost"
                icon="crosshair"
                accessibilityLabel={props.store.t("preview-recenter_mocap")}
                tooltip={<Tooltip label={props.store.t("preview-recenter_mocap")} />}
                busy={action() === "recenter"}
                disabled={action() != null}
                onPress={() => { void run("recenter", () => props.store.recenterMocap()); }}
              />
            </View>
          </View>
        </View>
      </If>
      <Dialog open={pathDialog()} onOpenChange={({ open }) => pathDialog.set(open)} accessibilityLabel={props.store.t("bvh-save_title")}>
        <Text role="header" class="font-semibold">{props.store.t("bvh-save_title")}</Text>
        <Input
          accessibilityLabel={props.store.t("bvh-save_path")}
          placeholder={props.store.t("bvh-save_path")}
          value={bvhPath()}
          autoCapitalize="none"
          autoCorrect={false}
          onChange={({ value }) => bvhPath.set(value)}
          onSubmit={startRecording}
        />
        <If when={error()}>{(message) => <Text class="text-destructive">{message()}</Text>}</If>
        <View class="flex-row flex-wrap justify-end gap-2">
          <Button variant="ghost" label={props.store.t("reset-reset_all_warning-cancel")} onPress={() => pathDialog.set(false)} />
          <Button variant="primary" label={props.store.t("bvh-start_recording")} busy={action() === "bvh"} disabled={!bvhPath().trim()} onPress={startRecording} />
        </View>
      </Dialog>
    </View>
  );
}
