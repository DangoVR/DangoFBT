import { computed, LayoutAnimation, reduceMotion, Scroll, signal, Text, View, type JSX } from "nsh";
import { ResetActionBar } from "../../components";
import { CHECKLIST_STEPS, type AppRouter, type EngineStore } from "../../store";
import { Button, Dialog, Icon, Input, Tabs } from "../../ui";

const checklistSteps = Object.entries(CHECKLIST_STEPS).filter(([, bit]) => bit !== CHECKLIST_STEPS.UNKNOWN);
const sidebarTransitionMs = 200;

type Panel = "checklist" | "skeleton";
type Action = "reset" | "pause" | "bvh";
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

function ChecklistSummary(props: Pick<SidebarProps, "store" | "router">) {
  const pending = computed(() => checklistSteps.filter(([, bit]) => (props.store.checklistBits() & (1 << bit)) !== 0));
  return (
    <Scroll class="min-h-0 flex-1" contentClass="gap-3">
      <If when={props.store.revisions() != null}>
        <If when={pending().length > 0} else={<Text class="text-success">{props.store.t("tracking_checklist-status-complete")}</Text>}>
          <Each of={pending()} key={(step) => step[1]}>
            {(step) => (
              <View class="flex-row items-center gap-2">
                <Icon name="alert-circle" tone="warning-text" />
                <Text class="flex-1 text-foreground">{props.store.t(`tracking_checklist-${step()[0]}`)}</Text>
              </View>
            )}
          </Each>
        </If>
      </If>
      <Button
        variant="ghost" role="link" icon="checklist" size="sm"
        label={props.store.t("tracking_checklist")}
        onPress={() => props.router.navigate("/checklist")}
      />
    </Scroll>
  );
}

export function Sidebar(props: SidebarProps) {
  const panel = signal<Panel>("checklist");
  const action = signal<Action | null>(null);
  const error = signal<string | null>(null);
  const pathDialog = signal(false);
  const bvhPath = signal("");
  const panelOptions = computed(() => [
    { value: "checklist", label: props.store.t("tracking_checklist") },
    { value: "skeleton", label: "3D Skeleton" },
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
    <View testID="sidebar" class="w-72 min-h-0 shrink-0 gap-3 overflow-hidden rounded-(--radius) bg-card p-3">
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
      <View class="min-h-0 flex-1">
        <If when={panel() === "checklist"} else={(
          <View class="min-h-0 flex-1">
            {renderSlot(props.skeletonSlot) ?? <Text class="text-muted-foreground">Skeleton preview unavailable</Text>}
          </View>
        )}>
          {renderSlot(props.checklistSlot) ?? <ChecklistSummary store={props.store} router={props.router} />}
        </If>
      </View>
      <View class="shrink-0 gap-2 border-t border-border pt-2">
        <Button
          role="link" variant="ghost" class="self-start justify-start" size="sm"
          accessibilityLabel={`${props.store.t("onboarding-manual_proportions-estimated_height")}: ${height()}`}
          onPress={() => props.router.navigate("/onboarding/body-proportions/scaled")}
        >
          <Text class="text-muted-foreground">{props.store.t("onboarding-manual_proportions-estimated_height")}</Text>
          <Text class="tabular-nums">{height()}</Text>
        </Button>
        <ResetActionBar
          t={props.store.t}
          disabled={action() != null}
          onReset={(reset) => { void run("reset", () => props.store.requestReset(reset)); }}
        />
        <View class="flex-row flex-wrap gap-2">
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
      <Dialog open={pathDialog()} onOpenChange={({ open }) => pathDialog.set(open)} accessibilityLabel={props.store.t("bvh-save_title")}>
        <Text role="header" class="font-semibold">{props.store.t("bvh-save_title")}</Text>
        <Input
          accessibilityLabel="BVH file path"
          placeholder="BVH file path"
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
