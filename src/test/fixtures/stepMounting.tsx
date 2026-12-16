import { cleanup, host, mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n } from "dangofbt-native";
import { StepMountingPage, StepMountingProgressModal, type StepMountingState } from "../../pages/calibration/StepMountingPage";
import type { MountingAvailability } from "../../pages/calibration/CalibrationLayout";
import { createEngineStore, createRouter, type DangoFbtNativeBridge, type UiState } from "../../store";

function StepMountingFixture() {
  const state = signal<StepMountingState>({ status: "None", attemptId: 0, needsFullReset: false });
  const surface = signal<"page" | "modal">("page");
  const availability = signal<MountingAvailability>("Available");
  const standalone = signal(false);
  const continued = signal(false);
  const opened = signal(false);
  const openLogsDirectory = async () => { opened.set(true); };
  let holdStart = false;
  let uiListener: ((state: UiState) => void) | undefined;
  let locale = "en";
  const bridge: DangoFbtNativeBridge = {
    onOverview(listener) {
      listener({ initial: true, profileEpoch: 1, updatedTrackers: [], removedTrackers: [] });
      return () => {};
    },
    onUiState(listener) {
      uiListener = listener;
      listener({ bvhRecording: false, themeId: "dango-dark", locale, fastMode: false });
      return () => { uiListener = undefined; };
    },
    async dispatchCommand(command) {
      if ((command.kind === "SetStepSwap" || command.kind === "UndoStepSwap") && command.attemptId === state().attemptId) {
        state.set(command.kind === "UndoStepSwap" ? { status: "None", needsFullReset: true }
          : { ...state(), swap: command.enabled ? "Armed" : "Suggested" });
      }
      if (command.kind === "Reset" && command.reset.kind === "MountingStep" && !holdStart) {
        state.set({ status: "WaitingForMovement", attemptId: (state().attemptId ?? 0) + 1, motion: "Stand", needsFullReset: false,
          bones: [{ bone: "LeftUpperLeg", issue: "Pending" }, { bone: "RightUpperLeg", issue: "Pending" }] });
      }
      return { kind: "Applied", acceptedRev: 1 };
    },
    format: (language, key, args) => NativeI18n.format(language, key, args),
    formatRich: (language, key, args) => [{ kind: "Text", text: NativeI18n.format(language, key, args) }],
  };
  const store = createEngineStore(bridge);
  const router = createRouter("/onboarding/mounting/step");
  cleanup(store.dispose);
  host.on<StepMountingState>("state", (next) => state.set(next));
  host.on<"page" | "modal">("surface", (next) => surface.set(next));
  host.on<MountingAvailability>("availability", (next) => availability.set(next));
  host.on<boolean>("holdStart", (next) => { holdStart = next; });
  host.on<boolean>("standalone", (next) => standalone.set(next));
  host.on<string>("locale", (next) => {
    locale = next;
    uiListener?.({ bvhRecording: false, themeId: "dango-dark", locale, fastMode: false });
  });
  const cancel = () => state.set({ ...state(), status: "Canceled", bones: [] });

  return (
    <View testID="step-mounting-real-fixture" class="flex-1 bg-background">
      <If when={surface() === "page"}>
        <StepMountingPage store={store} router={router} alonePage={standalone()} mountingAvailability={availability()}
          stepMounting={state()} onCancelStepMounting={cancel} onStepSwap={bridge.dispatchCommand} openLogsDirectory={openLogsDirectory} onNext={() => continued.set(true)} />
      </If>
      <StepMountingProgressModal t={store.t} locale={store.locale()} state={state()} suppressed={surface() === "page"} onCancel={cancel}
        onStepSwap={bridge.dispatchCommand} openLogsDirectory={openLogsDirectory} onRetry={async () => { await store.requestReset({ kind: "MountingStep" }); }} />
      <If when={opened()}><Text testID="step-logs-opened">Opened</Text></If>
      <If when={continued()}><Text testID="step-mounting-continued">Continued</Text></If>
    </View>
  );
}

mount(() => <Window id="main" title="Step mounting"><StepMountingFixture /></Window>);
