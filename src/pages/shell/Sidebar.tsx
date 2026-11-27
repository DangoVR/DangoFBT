import { computed, LayoutAnimation, reduceMotion, signal, Text, View, type JSX } from "nsh";
import { ChecklistSidebarWidget } from "../checklist";
import type { AppRouter, EngineStore } from "../../store";
import { Button, Dialog, Input, Tabs } from "../../ui";

const sidebarTransitionMs = 200;

type Panel = "checklist" | "skeleton";
type Action = "pause" | "bvh";
type Slot = JSX.Element | (() => JSX.Element);

export interface SidebarProps {
  store: EngineStore;
  router: AppRouter;
  /** The scene is built only when its tab is showing. */
  skeletonSlot?: Slot;
  checklistSlot?: Slot;
  /** Estimated user height, not skeleton height, in meters. */
  userHeightMeters?: number | null;
  /** Supply a native save picker when available; null cancels recording. */
  chooseBvhPath?: () => Promise<string | null>;
}

function renderSlot(slot: Slot | undefined) {
  return typeof slot === "function" ? slot() : slot;
}

export function Sidebar(props: SidebarProps) {
  const panel = signal<Panel>("checklist");
  const action = signal<Action | null>(null);
  const error = signal<string | null>(null);
  const pathDialog = signal(false);
  const bvhPath = signal("");
  const panelOptions = computed(() => [
    { value: "checklist", label: props.store.t("tracking_checklist") },
    { value: "skeleton", label: props.store.t("sidebar-skeleton") },
  ] as const);
  const height = computed(() => {
    const meters = props.userHeightMeters;
    return meters == null ? "—" : `${(meters * 100).toFixed(1)} cm`;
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

  return (
    <View testID="sidebar" class="w-72 min-h-0 shrink-0 gap-2 overflow-hidden rounded-(--radius) bg-card p-3">
      <Tabs<Panel>
        size="sm"
        value={panel()}
        options={panelOptions()}
        onChange={({ value }) => {
          if (value === panel()) return;
          if (!reduceMotion()) LayoutAnimation.configureNext(LayoutAnimation.create(sidebarTransitionMs, "easeInEaseOut", "opacity"));
          panel.set(value);
        }}
      />
      <If when={panel() === "checklist"} else={(
        <View class="min-h-0 flex-1 gap-2">
          <Button
            role="link" variant="ghost" class="self-start justify-start" size="sm"
            accessibilityLabel={`${props.store.t("onboarding-manual_proportions-estimated_height")}: ${height()}`}
            onPress={() => props.router.navigate("/onboarding/body-proportions/scaled")}
          >
            <Text class="text-muted-foreground">{props.store.t("onboarding-manual_proportions-estimated_height")}</Text>
            <Text class="tabular-nums">{height()}</Text>
          </Button>
          <View class="min-h-0 flex-1">
            {renderSlot(props.skeletonSlot) ?? <Text class="text-muted-foreground">{props.store.t("sidebar-skeleton-unavailable")}</Text>}
          </View>
          <View class="shrink-0 flex-row flex-wrap gap-2 border-t border-border pt-2">
            <Button
              testID="sidebar-bvh"
              size="sm"
              variant={props.store.bvhRecording() ? "destructive" : "secondary"}
              icon="record"
              selected={props.store.bvhRecording()}
              label={props.store.t(props.store.bvhRecording() ? "bvh-stop_recording" : "bvh-start_recording")}
              busy={action() === "bvh"}
              disabled={action() != null}
              onPress={pressRecord}
            />
            <Button
              testID="sidebar-pause"
              size="sm"
              icon={props.store.trackingPaused() ? "play" : "pause"}
              selected={props.store.trackingPaused()}
              label={props.store.t(props.store.trackingPaused() ? "tracking-paused" : "tracking-unpaused")}
              busy={action() === "pause"}
              disabled={action() != null}
              onPress={() => { void run("pause", () => props.store.setPauseTracking(!props.store.trackingPaused())); }}
            />
          </View>
          <If when={!pathDialog() && error()}>
            {(message) => <Text class="text-destructive">{message()}</Text>}
          </If>
        </View>
      )}>
        {renderSlot(props.checklistSlot) ?? <ChecklistSidebarWidget store={props.store} router={props.router} />}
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
