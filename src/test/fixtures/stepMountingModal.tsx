import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { StepMountingProgressModal, type StepMountingState } from "../../pages/calibration/StepMountingPage";
import { Button } from "../../ui";

function StepMountingModalFixture() {
  const state = signal<StepMountingState | null>({ status: "None" });
  const suppressed = signal(false);
  const t = (key: string) => key;

  return (
    <View class="flex-1 p-2">
      <View class="flex-row flex-wrap gap-2">
        <Button testID="set-waiting" label="waiting" onPress={() => state.set({ status: "WaitingForMovement" })} />
        <Button testID="set-recording" label="recording" onPress={() => state.set({ status: "Recording" })} />
        <Button testID="set-need-more" label="need-more" onPress={() => state.set({ status: "NeedMoreMovement" })} />
        <Button testID="set-processing" label="processing" onPress={() => state.set({ status: "Processing" })} />
        <Button testID="set-done" label="done" onPress={() => state.set({ status: "Done" })} />
        <Button testID="set-error" label="error" onPress={() => state.set({ status: "ErrorTimeout" })} />
        <Button testID="set-canceled" label="canceled" onPress={() => state.set({ status: "Canceled" })} />
        <Button testID="suppress-on" label="suppress-on" onPress={() => suppressed.set(true)} />
        <Button testID="suppress-off" label="suppress-off" onPress={() => suppressed.set(false)} />
      </View>
      <StepMountingProgressModal
        t={t}
        state={state()}
        suppressed={suppressed()}
        onCancel={() => state.set({ status: "Canceled" })}
        onRetry={() => state.set({ status: "WaitingForMovement" })}
      />
    </View>
  );
}

mount(() => (
  <Window id="main" title="StepMountingModalFixture">
    <StepMountingModalFixture />
  </Window>
));
