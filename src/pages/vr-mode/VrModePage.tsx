import { computed, effect, Scroll, signal, Text, View, type JSX } from "nsh";
import { GloveCalibration, ResetActionBar, type ResetActionId, type ResetCountdown } from "../../components";
import { hasMountingGroup } from "../../lib/trackerDisplay";
import { createResetCountdown, formatResetError, MOUNTING_COUNTDOWN_MS, type ResetCountdownAudio, type ResetDelaysMs } from "../../lib/resetCountdown";
import type { AppRouter, EngineStore, ResetKind } from "../../store";
import { Badge, Button, Dialog, Input } from "../../ui";

export interface VrModePageProps {
  store: EngineStore;
  router: AppRouter;
  /** Built by the caller with the VR Mode camera preset. */
  skeletonSlot?: JSX.Element | (() => JSX.Element);
  /** Supply a native save picker when available; null cancels recording. */
  chooseBvhPath?: () => Promise<string | null>;
  /** Configured BVH directory (string or reactive getter); skips the save dialog when non-empty. */
  defaultBvhDirectory?: (() => string | undefined) | string;
  /** Optional countdown duration overrides in milliseconds. */
  resetDelaysMs?: () => ResetDelaysMs;
  /** Desktop audio cue player for reset countdowns. */
  audio?: ResetCountdownAudio;
  mountingKind?: "MountingStep" | "MountingPose";
}

type Action = ResetKind["kind"] | "pause" | "bvh" | "recenter";

function countBits(mask: number): number {
  let value = mask >>> 0;
  let count = 0;
  while (value !== 0) {
    value &= value - 1;
    count++;
  }
  return count;
}

export function VrModePage(props: VrModePageProps) {
  const activeAction = signal<Action | null>(null);
  const resetCountdown = createResetCountdown<ResetActionId>();
  const error = signal<string | null>(null);
  const pathDialog = signal(false);
  const bvhPath = signal("");
  const pendingChecklistCount = computed(() => countBits(props.store.checklistBits()));
  const trackerStatus = computed(() => {
    const counts = { online: 0, sleeping: 0, unavailable: 0 };
    for (const key of props.store.trackerKeys()) {
      const status = props.store.tracker(key)?.status;
      if (!status) continue;
      if (status.kind === "Active" && status.status === "Ok") counts.online++;
      else if (status.kind === "Active" && status.status === "Sleeping") counts.sleeping++;
      else counts.unavailable++;
    }
    return counts;
  });

  function renderSkeleton() {
    const slot = props.skeletonSlot;
    return typeof slot === "function" ? slot() : slot;
  }

  async function run(kind: Action, command: () => Promise<unknown>) {
    if (activeAction() != null) return;
    activeAction.set(kind);
    error.set(null);
    try {
      await command();
    } catch (cause) {
      error.set(formatResetError(props.store.t, kind, cause));
    } finally {
      activeAction.set(null);
    }
  }

  function pressRecord() {
    if (activeAction() != null) return;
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

  const groups = computed(() => (["feet", "fingers", "toes"] as const)
    .filter((id) => hasMountingGroup(props.store, id)));
  effect(() => {
    const kind = resetCountdown.counting()?.kind;
    if ((kind === "feet" || kind === "fingers" || kind === "toes") && !groups().includes(kind)) {
      resetCountdown.cancel();
    }
  });

  function delayMsFor(reset: ResetKind): number {
    const overrides = props.resetDelaysMs?.();
    switch (reset.kind) {
      case "Full": return overrides ? Math.max(0, overrides.full ?? 3_000) : 0;
      case "Yaw": return Math.max(0, overrides?.yaw ?? 0);
      case "MountingPose": return Math.max(0, overrides?.mounting ?? MOUNTING_COUNTDOWN_MS);
      default: return 0;
    }
  }

  function triggerReset(reset: ResetKind, actionId: ResetActionId) {
    if (activeAction() != null) return;
    const soundType = reset.kind === "Full" ? "full" : reset.kind === "Yaw" ? "yaw" : reset.kind === "MountingPose" ? "mounting" : null;
    resetCountdown.start(
      actionId,
      delayMsFor(reset),
      () => { void run(reset.kind, () => props.store.requestReset(reset)); },
      { audio: props.audio, soundType },
    );
  }

  const barCountdown = (): ResetCountdown | null => {
    const active = resetCountdown.counting();
    if (!active) return null;
    return {
      action: active.kind,
      durationMs: active.durationMs,
      elapsedMs: Math.max(0, active.durationMs - active.secondsLeft * 1000),
    };
  };

  return (
    <View testID="vr-mode-page" class="min-h-0 flex-1">
      <Scroll class="min-h-0 flex-1" contentClass="min-h-full gap-3 p-3">
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <Text role="header" class="text-(length:--type-lg) font-semibold text-foreground">{props.store.t("navbar-vr_mode")}</Text>
          <View class="flex-row items-center gap-2">
            <If when={pendingChecklistCount() > 0}>
              <View testID="vr-mode-checklist-warning">
                <Badge status="warning" label={String(pendingChecklistCount())} />
              </View>
            </If>
            <Button
              testID="vr-mode-checklist"
              role="link" variant={pendingChecklistCount() > 0 ? "secondary" : "ghost"} size="lg" class="min-h-12 min-w-12" icon="checklist"
              label={props.store.t("tracking_checklist")}
              onPress={() => props.router.navigate("/checklist")}
            />
          </View>
        </View>
        <View class="flex-row flex-wrap items-center gap-2" accessibilityLabel={props.store.t("vr_mode-status_summary")}>
          <If when={props.store.trackerKeys().length > 0} else={<Text class="text-muted-foreground">{props.store.t("home-no_trackers-title")}</Text>}>
            <Badge status="ok" label={`${props.store.t("tracker-status-ok")}: ${trackerStatus().online}`} />
            <Badge status="sleeping" label={`${props.store.t("tracker-status-sleeping")}: ${trackerStatus().sleeping}`} />
            <Badge status="disconnected" label={props.store.t("vr_mode-unavailable_count", { count: trackerStatus().unavailable })} />
          </If>
        </View>
        <View class="min-h-56 flex-1 overflow-hidden rounded-(--radius) bg-background">
          {renderSkeleton()
            ?? <View class="min-h-56 items-center justify-center p-4"><Text class="text-muted-foreground">{props.store.t("sidebar-skeleton-unavailable")}</Text></View>}
        </View>
        <ResetActionBar
          t={props.store.t}
          mountingKind={props.mountingKind}
          groups={groups()}
          largeTargets
          countdown={barCountdown()}
          disabled={activeAction() != null}
          onReset={triggerReset}
        />
        <View class="flex-row flex-wrap gap-2">
          <If when={groups().includes("fingers")}>
            <GloveCalibration store={props.store} audio={props.audio} delayMs={props.resetDelaysMs?.().mounting}
              disabled={activeAction() !== null || resetCountdown.counting() !== null} />
          </If>
          <Button
            testID="vr-mode-pause" size="lg" class="min-h-12 min-w-12" variant="primary"
            icon={props.store.trackingPaused() ? "play" : "pause"}
            selected={props.store.trackingPaused()}
            label={props.store.t(props.store.trackingPaused() ? "tracking-paused" : "tracking-unpaused")}
            busy={activeAction() === "pause"}
            disabled={activeAction() != null}
            onPress={() => { void run("pause", () => props.store.setPauseTracking(!props.store.trackingPaused())); }}
          />
          <Button
            testID="vr-mode-bvh" size="lg" class="min-h-12 min-w-12" icon="record"
            variant={props.store.bvhRecording() ? "destructive" : "secondary"}
            selected={props.store.bvhRecording()}
            label={props.store.t(props.store.bvhRecording() ? "bvh-stop_recording" : "bvh-start_recording")}
            busy={activeAction() === "bvh"}
            disabled={activeAction() != null}
            onPress={pressRecord}
          />
          <Button
            testID="vr-mode-recenter" size="lg" class="min-h-12 min-w-12" icon="reset"
            variant="secondary"
            label={props.store.t("preview-recenter_mocap")}
            busy={activeAction() === "recenter"}
            disabled={activeAction() != null}
            onPress={() => { void run("recenter", () => props.store.recenterMocap()); }}
          />
          <Button
            testID="vr-mode-height-calibration" size="lg" class="min-h-12 min-w-12" icon="ruler"
            variant="secondary"
            label={props.store.t("onboarding-user_height-title")}
            disabled={activeAction() != null || resetCountdown.counting() !== null}
            onPress={() => props.router.navigate("/onboarding/body-proportions/scaled")}
          />
          <Button
            testID="vr-mode-autobone" size="lg" class="min-h-12 min-w-12"
            variant="secondary"
            label={props.store.t("calibration-proportions-autobone")}
            disabled={activeAction() != null || resetCountdown.counting() !== null}
            onPress={() => props.router.navigate("/onboarding/body-proportions/auto")}
          />
        </View>
        <If when={!pathDialog() && (error() ?? props.store.bvhError?.() ?? null)}>
          {(message) => <Text class="text-destructive">{message()}</Text>}
        </If>
      </Scroll>
      <Dialog open={pathDialog()} onOpenChange={({ open }) => pathDialog.set(open)} accessibilityLabel={props.store.t("bvh-save_title")}>
        <Text role="header" class="font-semibold">{props.store.t("bvh-save_title")}</Text>
        <Input
          class="min-h-12 min-w-12"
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
          <Button
            variant="ghost" size="lg" class="min-h-12 min-w-12"
            label={props.store.t("reset-reset_all_warning-cancel")}
            onPress={() => pathDialog.set(false)}
          />
          <Button
            variant="primary" size="lg" class="min-h-12 min-w-12"
            label={props.store.t("bvh-start_recording")} busy={activeAction() === "bvh"}
            disabled={!bvhPath().trim()}
            onPress={startRecording}
          />
        </View>
      </Dialog>
    </View>
  );
}
