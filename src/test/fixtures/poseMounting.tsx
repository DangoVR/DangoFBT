import { cleanup, host, mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n } from "dangofbt-native";
import { Viewport3D } from "../../components/Viewport3D";
import { AutoMountingPage, type AutoMountingPageProps } from "../../pages/calibration/AutoMountingPage";
import { MountingChoosePage } from "../../pages/calibration/MountingChoosePage";
import { createEngineStore, createRouter, type TrackerSummary } from "../../store";

type PoseSettings = Pick<AutoMountingPageProps, "armsPose" | "mountingFeet" | "countdownMs" | "mountingAvailability" | "fullResetDelayMs">;

function PoseFixture() {
  const settings = signal<PoseSettings>({});
  const reset = signal("");
  const foot: TrackerSummary = {
    key: { slot: 1, generation: 1 }, rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadioV3", hardwareId: [1, 2, 3, 4, 5, 6, 7, 8] } },
    status: { kind: "Active", status: "Ok" }, assignedBone: "RightFoot", tps: 60,
  };
  const store = createEngineStore({
    onOverview(listener) {
      listener({ initial: true, profileEpoch: 1, updatedTrackers: [foot], removedTrackers: [] });
      return () => {};
    },
    onUiState(listener) {
      listener({ bvhRecording: false, themeId: "dango-dark", locale: "zh-Hans", fastMode: false });
      return () => {};
    },
    async dispatchCommand(command) {
      if (command.kind === "Reset") {
        const value = command.reset;
        reset.set(value.kind === "MountingPose" ? value.parts?.join(",") ?? "body" : value.kind);
      }
      return { kind: "Applied", acceptedRev: 1 };
    },
    format: (locale, key, args) => NativeI18n.format(locale, key, args),
    formatRich: (locale, key, args) => [{ kind: "Text", text: NativeI18n.format(locale, key, args) }],
  });
  cleanup(store.dispose);
  const router = createRouter("/onboarding/mounting/auto");
  host.on<PoseSettings>("settings", (value) => settings.set(value));
  host.on("choose", () => router.navigate("/onboarding/mounting/choose"));
  let revision = 1;
  host.on<Partial<TrackerSummary>>("arm", (update) => store.applyDelta({
    initial: false, profileEpoch: 1, removedTrackers: [],
    updatedTrackers: [{
      key: { slot: 2, generation: 1 }, rowRevision: ++revision,
      identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "arm", sensorIndex: 0 } },
      status: { kind: "Active", status: "Ok" }, assignedBone: "LeftHand", tps: 60,
      ...update,
    }],
  }));
  host.on("unassign", () => store.applyDelta({
    initial: false, profileEpoch: 1, updatedTrackers: [{ ...foot, rowRevision: 2, assignedBone: null }], removedTrackers: [],
  }));
  return (
    <View class="flex-1 bg-background">
      <If when={router.route() === "/onboarding/mounting/choose"} else={
        <AutoMountingPage store={store} router={router} alonePage armsPose={settings().armsPose}
          mountingFeet={settings().mountingFeet} countdownMs={settings().countdownMs}
          mountingAvailability={settings().mountingAvailability ?? "Available"} fullResetDelayMs={settings().fullResetDelayMs}
          skeletonSlot={() => <Viewport3D t={store.t} class="min-h-0 flex-1 w-full" scene="skeleton" cameraPreset="default" />} />
      }>
        <MountingChoosePage store={store} router={router} armsPose={settings().armsPose} mountingFeet={settings().mountingFeet} />
      </If>
      <If when={reset()}><Text testID="reset-target">{reset()}</Text></If>
    </View>
  );
}

mount(() => <Window id="main" title="Pose mounting"><PoseFixture /></Window>);
