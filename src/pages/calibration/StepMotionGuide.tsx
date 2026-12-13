import { cleanup, effect, reduceMotion, signal, View } from "nsh";
import { Viewport3D, type GuideMotion } from "../../components/Viewport3D";
import { Button } from "../../ui";

export interface StepMotionGuideProps {
  motion: GuideMotion;
  retry?: number;
  hold?: boolean;
  large?: boolean;
  label: string;
  replayLabel: string;
}

const playbackMs = 4_800;

function MotionPlayback(props: StepMotionGuideProps & { explicitReplay: boolean }) {
  const playing = signal(!props.hold && props.motion !== "Stand" && (!reduceMotion() || props.explicitReplay));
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
      class={`${props.large ? "h-64" : "h-40"} w-full min-w-0 max-w-96 self-center`}
      accessible
      role="image"
      accessibilityLabel={props.label}
      testID={`motion-guide-${playing() ? "playback" : "keyframes"}-${props.motion}`}
    >
      <Viewport3D
        class="w-full h-full"
        scene="skeleton"
        guideMotion={props.motion}
        guidePlaying={playing()}
      />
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
          label={props.replayLabel}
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
