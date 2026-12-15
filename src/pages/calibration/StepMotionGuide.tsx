import { cleanup, effect, reduceMotion, signal, Text, View } from "nsh";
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

const playbackMs = 4_800;
let nextGuideRun = 0;

function MotionPlayback(props: StepMotionGuideProps & { explicitReplay: boolean }) {
  const playing = signal(!props.hold && props.motion !== "Stand" && (!reduceMotion() || props.explicitReplay));
  const run = props.views ? ++nextGuideRun : undefined;
  let finish = playing() ? setTimeout(stop, playbackMs) : undefined;

  function stop() {
    clearTimeout(finish);
    finish = undefined;
    playing.set(false);
  }

  effect(() => {
    if (props.hold || (reduceMotion() && !props.explicitReplay)) stop();
  });
  cleanup(() => {
    clearTimeout(finish);
  });

  return (
    <View
      class={props.views ? "w-full min-w-0 flex-row gap-2" : "h-40 w-full min-w-0 max-w-96 self-center"}
      accessible
      role="image"
      accessibilityLabel={props.label}
      testID={`motion-guide-${playing() ? "playback" : "keyframes"}-${props.motion}`}
    >
      <If when={props.views} else={
        <View class="h-full w-full overflow-hidden rounded-lg border border-border bg-viewport">
          <Viewport3D t={props.t} class="w-full h-full" scene="skeleton" guideMotion={props.motion} guidePlaying={playing()} />
        </View>
      }>
        {(views) => (
          <Each of={views()} key={(view) => view.angle}>
            {(view) => (
              <View class="min-w-0 flex-1 gap-1">
                <Text class="self-center font-medium text-foreground">{view().label}</Text>
                <View class="w-full overflow-hidden rounded-lg border border-border bg-viewport" style={{ height: props.viewHeight }} testID={`guide-view-${view().angle}`}>
                  <Viewport3D t={props.t} class="w-full h-full" scene="skeleton" guideMotion={props.motion}
                    guideRun={run} guideView={view().angle} guidePlaying={playing()} />
                </View>
              </View>
            )}
          </Each>
        )}
      </If>
    </View>
  );
}

function MotionExample(props: StepMotionGuideProps) {
  const replay = signal(0);
  return (
    <View class="min-w-0 gap-1">
      <Each of={[replay()]} key={(run) => run}>
        {(run) => <MotionPlayback {...props} explicitReplay={run() > 0} />}
      </Each>
      <If when={props.motion !== "Stand"}>
        <Button
          testID={`replay-motion-guide-${props.motion}`}
          class="self-center"
          size="sm"
          variant="ghost"
          label={props.t("step_mounting-replay")}
          disabled={props.hold}
          onPress={() => replay.update((run) => run + 1)}
        />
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
