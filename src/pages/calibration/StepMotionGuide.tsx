import { computed, linkedSignal, reduceMotion, signal, Text, View } from "nsh";
import { Viewport3D, type GuideMotion } from "../../components/Viewport3D";
import type { Translate } from "../../store";
import { Button } from "../../ui";

export interface StepMotionGuideProps {
  motion: GuideMotion;
  retry?: number;
  hold?: boolean;
  views?: readonly { angle: "front" | "side" | "feet"; label: string }[];
  viewHeight?: number;
  label: string;
  t: Translate;
}

let nextGuideRun = 0;

function MotionExample(props: StepMotionGuideProps) {
  const reduced = computed(() => reduceMotion());
  const runId = signal(++nextGuideRun);
  // Under normal motion, loop smoothly from mount; under reduced motion, stay on the static keyframe until explicitly played.
  const userPlaying = linkedSignal<boolean>(() => !reduced());
  const playing = computed<boolean>(() => !props.hold && props.motion !== "Stand" && userPlaying());

  function togglePlay() {
    if (props.hold || props.motion === "Stand") return;
    if (!userPlaying()) {
      runId.set(++nextGuideRun);
      userPlaying.set(true);
    } else {
      userPlaying.set(false);
    }
  }

  function replay() {
    if (props.hold || props.motion === "Stand") return;
    runId.set(++nextGuideRun);
    userPlaying.set(true);
  }

  const toggleLabel = () =>
    props.t(playing() ? "widget-skeleton_visualizer-pause" : "widget-skeleton_visualizer-resume");

  return (
    <View class="min-w-0 gap-1">
      <View
        class={props.views ? "w-full min-w-0 flex-row gap-2" : "h-40 w-full min-w-0 max-w-96 self-center"}
        accessible
        role="image"
        accessibilityLabel={props.label}
        testID={`motion-guide-${playing() ? "playback" : "keyframes"}-${props.motion}`}
      >
        <If when={props.views} else={(
          <View class="h-full w-full overflow-hidden rounded-lg border border-border bg-viewport">
            <Viewport3D
              t={props.t}
              class="w-full h-full"
              scene="skeleton"
              guideMotion={props.motion}
              guideRun={runId()}
              guideLoop
              guidePlaying={playing()}
            />
          </View>
        )}>
          {(views) => (
            <Each of={views()} key={(view) => view.angle}>
              {(view) => (
                <View class="min-w-0 flex-1 gap-1">
                  <Text class="self-center font-medium text-foreground">{view().label}</Text>
                  <View
                    class="w-full overflow-hidden rounded-lg border border-border bg-viewport"
                    style={{ height: props.viewHeight }}
                    testID={`guide-view-${view().angle}`}
                  >
                    <Viewport3D
                      t={props.t}
                      class="w-full h-full"
                      scene="skeleton"
                      guideMotion={props.motion}
                      guideRun={runId()}
                      guideView={view().angle}
                      guideLoop
                      guidePlaying={playing()}
                    />
                  </View>
                </View>
              )}
            </Each>
          )}
        </If>
      </View>
      <If when={props.motion !== "Stand"}>
        <View class="flex-row items-center justify-center gap-1">
          <Button
            testID={`toggle-motion-guide-${props.motion}`}
            size="sm"
            variant="ghost"
            icon={playing() ? "pause" : "play"}
            label={toggleLabel()}
            disabled={props.hold}
            onPress={togglePlay}
          />
          <Button
            testID={`replay-motion-guide-${props.motion}`}
            size="sm"
            variant="ghost"
            label={props.t("step_mounting-replay")}
            disabled={props.hold}
            onPress={replay}
          />
        </View>
      </If>
    </View>
  );
}

export function StepMotionGuide(props: StepMotionGuideProps) {
  return (
    <View testID="step-motion-guide" class="min-w-0">
      <Each of={[{ motion: props.motion, retry: props.retry ?? 0 }]} key={(run) => `${run.motion}:${run.retry}`}>
        {(run) => <MotionExample {...props} motion={run().motion} />}
      </Each>
    </View>
  );
}
