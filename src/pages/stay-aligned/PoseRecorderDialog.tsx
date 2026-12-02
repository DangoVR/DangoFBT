import { batch, cleanup, computed, effect, Image, Scroll, signal, Text, View } from "nsh";
import type { EngineStore, StayAlignedPreset } from "../../store";
import { Button, Dialog, Progress } from "../../ui";
import { poses, type StayAlignedPosition, type StayAlignedRecording } from "./poses";

const COUNTDOWN_MS = 3_000;
const STILLNESS_WINDOW_MS = 10_000;
const MAX_ELAPSED_MS = COUNTDOWN_MS + STILLNESS_WINDOW_MS;

export interface PoseRecorderDialogProps {
  store: EngineStore;
  pose: StayAlignedPreset;
  recording?: () => StayAlignedRecording | null;
  detectedPose?: () => StayAlignedPosition | null;
  missingParts?: () => readonly string[];
  onCancelPoseRecording?: (pose: StayAlignedPreset) => Promise<void>;
  onClose: () => void;
}

/** Guides a single pose recording; the native result determines whether a pose was saved. */
export function PoseRecorderDialog(props: PoseRecorderDialogProps) {
  const attempt = signal<{ startedAt: number; previousId: number | undefined } | null>(null);
  const elapsed = signal(0);
  const busy = signal<"starting" | "cancelling" | null>(null);
  const commandError = signal<string | null>(null);
  let mounted = true;

  const result = computed(() => {
    const current = attempt();
    const state = props.recording?.();
    return current && state?.pose === props.pose && state.id !== current.previousId ? state : null;
  });
  const running = () => attempt() !== null && (result() === null || result()?.phase === "running");
  const ready = () => props.recording !== undefined && props.onCancelPoseRecording !== undefined;
  const countdown = () => elapsed() < COUNTDOWN_MS;
  const clockLabel = () => props.store.t(countdown() ? "settings-stay_aligned-recorder-get_into_position" : "settings-stay_aligned-recorder-live-hold");
  const failure = computed(() => {
    const state = result();
    if (state?.phase === "failed") {
      switch (state.reason) {
        case "missing_trackers": return props.store.t("settings-stay_aligned-recorder-live-missing");
        case "not_calibrated": return props.store.t("settings-stay_aligned-recorder-live-not_calibrated");
        case "not_still": return props.store.t("settings-stay_aligned-recorder-live-not_still");
        case "wrong_pose": return props.store.t("settings-stay_aligned-recorder-live-wrong_pose");
        default: return state.message ?? props.store.t("settings-stay_aligned-recorder-live-not_still");
      }
    }
    if (state?.phase === "cancelled") return props.store.t("settings-stay_aligned-recorder-cancelled");
    return null;
  });

  effect(() => {
    const current = attempt();
    if (!current || !running()) return;
    // This clock shows the remaining waiting window, not a measurement of tracker stillness.
    const timer = setInterval(() => {
      const ms = Math.min(MAX_ELAPSED_MS, performance.now() - current.startedAt);
      elapsed.set(ms);
      if (ms >= MAX_ELAPSED_MS) clearInterval(timer);
    }, 100);
    cleanup(() => clearInterval(timer));
  });

  effect(() => {
    if (result()?.phase === "completed" && busy() !== "cancelling") props.onClose();
  });

  cleanup(() => {
    mounted = false;
    if (running() && busy() !== "cancelling") {
      void props.onCancelPoseRecording?.(props.pose).catch(() => {});
    }
  });

  async function start() {
    const readRecording = props.recording;
    const cancel = props.onCancelPoseRecording;
    if (!readRecording || !cancel || busy() || running()) return;
    const previous = readRecording();
    if (previous?.phase === "running") return;
    const pose = props.pose;
    batch(() => {
      commandError.set(null);
      busy.set("starting");
    });
    try {
      await props.store.recordStayAlignedPose(pose);
      if (!mounted) {
        await cancel(pose);
        return;
      }
      batch(() => {
        elapsed.set(0);
        attempt.set({ startedAt: performance.now(), previousId: previous?.id });
        busy.set(null);
      });
    } catch (cause) {
      if (mounted) batch(() => {
        commandError.set(cause instanceof Error ? cause.message : props.store.t("settings-stay_aligned-recorder-start_error"));
        busy.set(null);
      });
    }
  }

  async function dismiss() {
    if (busy()) return;
    if (!running()) {
      props.onClose();
      return;
    }
    const cancel = props.onCancelPoseRecording;
    if (!cancel) return;
    batch(() => {
      commandError.set(null);
      busy.set("cancelling");
    });
    try {
      await cancel(props.pose);
    } catch (cause) {
      if (mounted) batch(() => {
        commandError.set(cause instanceof Error ? cause.message : props.store.t("settings-stay_aligned-recorder-cancel_error"));
        busy.set(null);
      });
      return;
    }
    if (mounted) props.onClose();
  }

  return (
    <Dialog
      testID="stay-aligned-recorder"
      class="max-h-[90%] max-w-lg"
      accessibilityLabel={props.store.t("settings-stay_aligned-recorder-step-record")}
      closeOnEscape={false}
      closeOnSwipe={false}
      closeOnBackdropPress={false}
      onCancel={dismiss}
    >
      <Text role="header" class="text-(length:--type-xl) font-semibold text-popover-foreground">
        {props.store.t("settings-stay_aligned-recorder-step-record")}
      </Text>
      <Scroll class="min-h-0">
        <View class="gap-3">
          <Image src={poses[props.pose].image} class="h-40 w-full object-contain" accessible={false} />
          <Text role="header" class="font-semibold text-popover-foreground">{props.store.t(poses[props.pose].key)}</Text>
          <Text class="text-popover-foreground">{props.store.t(`${poses[props.pose].key}-description`)}</Text>
          <Text class="text-(length:--type-sm) text-muted-foreground">{props.store.t("settings-stay_aligned-recorder-arms")}</Text>
          <If when={running()} else={
            <View class="gap-1">
              <Text class="text-(length:--type-sm) text-muted-foreground">{props.store.t("settings-stay_aligned-recorder-record-step-0")}</Text>
              <Text class="text-(length:--type-sm) text-muted-foreground">{props.store.t("settings-stay_aligned-recorder-record-step-1")}</Text>
            </View>
          }>
            <Progress
              testID="stay-aligned-recorder-progress"
              accessibilityLabel={clockLabel()}
              value={countdown() ? 100 * elapsed() / COUNTDOWN_MS : 100 * (elapsed() - COUNTDOWN_MS) / STILLNESS_WINDOW_MS}
            >
              <View class="flex-row flex-wrap items-center justify-between gap-2">
                <Text class="text-popover-foreground">{clockLabel()}</Text>
                <Text class="tabular-nums text-popover-foreground">
                  {Math.ceil(((countdown() ? COUNTDOWN_MS : MAX_ELAPSED_MS) - elapsed()) / 1_000)} s
                </Text>
              </View>
            </Progress>
          </If>
          <If when={(props.missingParts?.().length ?? 0) > 0}>
            <Text class="text-(length:--type-xs) text-warning">{props.store.t("settings-stay_aligned-recorder-live-missing")}</Text>
          </If>
          <If when={running() && props.detectedPose?.()}>
            {(detected) => (
              <Text class="text-(length:--type-xs) text-muted-foreground">
                {props.store.t("settings-stay_aligned-recorder-live-detected", {
                  position: props.store.t(
                    detected() === "Standing" ? "settings-stay_aligned-position-standing"
                      : detected() === "SittingChair" ? "settings-stay_aligned-position-sitting"
                        : detected() === "FlatGround" ? "settings-stay_aligned-position-flat"
                          : "settings-stay_aligned-position-kneeling",
                  ),
                })}
              </Text>
            )}
          </If>
          <If when={!ready()}>
            <Text class="text-(length:--type-sm) text-muted-foreground">{props.store.t("settings-stay_aligned-recorder-unavailable")}</Text>
          </If>
          <If when={props.recording?.()?.phase === "running" && !running() && !busy()}>
            <Text class="text-(length:--type-sm) text-muted-foreground">{props.store.t("settings-stay_aligned-recorder-already_running")}</Text>
          </If>
          <If when={commandError() ?? failure()}>
            {(error) => <Text class="text-(length:--type-sm) text-destructive">{error()}</Text>}
          </If>
        </View>
      </Scroll>
      <View class="flex-row flex-wrap justify-end gap-2">
        <Button
          variant="ghost"
          label={props.store.t("settings-stay_aligned-recorder-close")}
          busy={busy() === "cancelling"}
          disabled={busy() === "starting" || (running() && !props.onCancelPoseRecording)}
          onPress={dismiss}
        />
        <If when={!running()}>
          <Button
            testID="stay-aligned-recorder-start"
            variant="primary"
            icon="record"
            label={props.store.t(commandError() || failure() ? "settings-stay_aligned-recorder-try_again" : "settings-stay_aligned-recorder-start")}
            busy={busy() === "starting"}
            disabled={!ready() || busy() === "cancelling" || props.recording?.()?.phase === "running"}
            onPress={start}
          />
        </If>
      </View>
    </Dialog>
  );
}
