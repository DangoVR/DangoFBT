import { host, mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { StepMountingProgressModal, type StepMountingState } from "../../pages/calibration/StepMountingPage";

function StepMountingModalFixture() {
  const state = signal<StepMountingState | null>({ status: "None" });
  const suppressed = signal(false);
  const t = (key: string) => key;

  host.on<StepMountingState | null>("state", (next) => {
    state.set(next);
  });
  host.on<boolean>("suppressed", (next) => {
    suppressed.set(Boolean(next));
  });

  return (
    <View testID="step-mounting-fixture" class="flex-1 p-2">
      <StepMountingProgressModal
        t={t}
        locale="en"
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
