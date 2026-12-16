import { cleanup, host, mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n } from "dangofbt-native";
import { AutoMountingPage } from "../../pages/calibration/AutoMountingPage";
import { MountingChoosePage, type MountingMethod } from "../../pages/calibration/MountingChoosePage";
import type { StepAlgorithmChoice } from "../../pages/calibration/StepAlgorithmChoice";
import { HomePage } from "../../pages/home/HomePage";
import { VrModePage } from "../../pages/vr-mode/VrModePage";
import { createEngineStore, createRouter, type Bone, type TrackerSummary } from "../../store";
import { applyDangoFbtTheme } from "../../themes/presets";

function trackers(bones: Bone[]): TrackerSummary[] {
  return bones.map((assignedBone, slot) => ({
    key: { slot, generation: 1 }, rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "sensor", sensorIndex: slot } },
    status: { kind: "Active", status: "Ok" }, assignedBone, tps: 60,
  }));
}

function DigitFixture() {
  const themeId = host.params.theme === "hanami" ? "hanami" : "dango-dark";
  applyDangoFbtTheme(themeId);
  const chooseRoute = "/onboarding/mounting/choose";
  const router = createRouter(host.params.page === "choose" ? chooseRoute : "/");
  const page = signal<"home" | "vr" | "pose" | "choose">(host.params.page === "choose" ? "choose" : "home");
  type Method = Lowercase<MountingMethod>;
  const method = signal<Method | "unknown">(host.params.method === "unknown" ? "unknown" : "pose");
  const saved = signal("");
  host.on<Method | "unknown">("method", (value) => method.set(value));
  async function select(next: Method, algorithm?: StepAlgorithmChoice) {
    if (host.params.hold) await new Promise<void>((resolve) => setTimeout(resolve, 500));
    if (failure) {
      const message = failure;
      failure = "";
      throw new Error(message);
    }
    method.set(next);
    saved.set(`saved:${next}${algorithm ? `:${algorithm}` : ""}`);
  }
  const delay = signal(0);
  const feet = signal(false);
  const result = signal("");
  const phases: string[] = [];
  let failure = "";
  const store = createEngineStore({
    onOverview(listener) {
      listener({ initial: true, profileEpoch: 7, removedTrackers: [],
        updatedTrackers: trackers(["RightFoot", "LeftLittleToe", "RightHand", "RightThumbMetacarpal", "RightIndexDistal"]) });
      return () => {};
    },
    onUiState(listener) {
      listener({ bvhRecording: false, themeId, locale: String(host.params.locale ?? "en"), fastMode: false });
      return () => {};
    },
    async dispatchCommand(command) {
      if (command.kind === "CalibrateGlove") phases.push(`${command.epoch}:${command.phase}`);
      if (failure) {
        const message = failure;
        failure = "";
        throw new Error(message);
      }
      if (command.kind === "Reset") {
        const reset = command.reset;
        result.set(reset.kind === "MountingPose" ? reset.parts?.join(",") ?? "body" : reset.kind);
      }
      return { kind: "Applied", acceptedRev: 1 };
    },
    format: (locale, key, args) => NativeI18n.format(locale, key, args),
    formatRich: (locale, key, args) => [{ kind: "Text", text: NativeI18n.format(locale, key, args) }],
  });
  cleanup(store.dispose);
  host.on<"home" | "vr" | "pose">("page", (value) => page.set(value));
  host.on<number>("delay", (ms) => delay.set(ms));
  host.on<boolean>("feet", (value) => feet.set(value));
  host.on<string>("fail", (message) => { failure = message; });
  host.on("inspect", () => result.set(`glove:${phases.join(",")}`));
  host.on<{ bones: Bone[]; epoch?: number }>("assign", ({ bones, epoch }) => store.applyDelta({
    initial: true, profileEpoch: epoch ?? 7, updatedTrackers: trackers(bones), removedTrackers: [],
  }));
  const delays = () => ({ mounting: delay() });
  return (
    <View class="flex-1 bg-background" onLayout={({ bounds }) => router.setWidth(bounds.size.width)}>
      <If when={page() === "home"}>
        <HomePage store={store} router={router} mountingMethod={method} onSelectMountingMethod={select}
          resetMountingFeet={feet()} resetDelaysMs={delays} />
      </If>
      <If when={page() === "choose"}>
        <If when={router.route() === chooseRoute} else={<Text testID="destination">{router.route()}</Text>}>
          <MountingChoosePage store={store} router={router} onSelectMethod={select} />
        </If>
      </If>
      <If when={page() === "vr"}>
        <VrModePage store={store} router={router} mountingKind="MountingStep" resetDelaysMs={delays} />
      </If>
      <If when={page() === "pose"}>
        <AutoMountingPage store={store} router={router} mountingAvailability="Available" mountingFeet={feet()} countdownMs={delay()} />
      </If>
      <If when={saved()}><Text testID="saved-method">{saved()}</Text></If>
      <If when={result()}><Text testID="dispatch-result">{result()}</Text></If>
    </View>
  );
}

mount(() => <Window id="main" title="DangoFBT"><DigitFixture /></Window>);
