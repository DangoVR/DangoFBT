import { host, mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n } from "dangofbt-native";
import { createEngineStore, createRouter, type OverviewDelta } from "../../store";
import { BodyProportionsManualPage } from "./BodyProportionsManualPage";

let overview: (delta: OverviewDelta) => void;
const store = createEngineStore({
  onOverview(listener) { overview = listener; return () => {}; },
  onUiState(listener) {
    listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
    return () => {};
  },
  dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
  format: (locale, key, args) => NativeI18n.format(locale, key, args),
  formatRich: (locale, key, args) => [{ kind: "Text", text: NativeI18n.format(locale, key, args) }],
});
const router = createRouter("/onboarding/body-proportions/manual", 1280);
function profile(profileEpoch: number) {
  overview({ initial: true, profileEpoch, updatedTrackers: [], removedTrackers: [] });
}
profile(1);
const visible = signal(true);
const stops = signal(0);
const reads = signal(0);
const selected = signal("");
const layers = signal("");
const applied = signal(0);
let frame: Record<string, unknown> = { state: "waiting" };
host.on<number>("profile", profile);
host.on<boolean>("visible", (show) => visible.set(show));
host.on<Record<string, unknown>>("frame", (next) => { frame = next; });

function bodyCheck(action: string, options: unknown) {
  if (action === "select" || action === "start") {
    const { hand, mode, bone, tipCm } = options as { hand: string; mode: string; bone: string; tipCm: number[] };
    selected.set(`${hand} ${mode} ${bone} ${tipCm.join(",")}`);
    frame = { ...frame, mark: undefined };
  }
  if (action === "layers") {
    layers.set(Object.entries(options as Record<string, boolean>).filter(([, visible]) => visible).map(([key]) => key).join(" "));
  }
  if (action === "reset") frame = { state: "ready" };
  if (action === "apply" && options && typeof options === "object" && "sample" in options && options.sample === frame.sample) {
    frame = { state: "ready", applied: true };
  }
  if (action === "stop") stops.update((count) => count + 1);
  if (action === "read") reads.update((count) => count + 1);
  if (action === "save" || action === "clear") frame = { ...frame, saved: action === "save" };
  return frame;
}

mount(() => (
  <Window id="main" title="Body check">
    <View class="flex-1 bg-background">
      <If when={visible()}>
        <BodyProportionsManualPage store={store} router={router} bodyCheck={bodyCheck}
          onBodyLengthsApplied={() => applied.update((count) => count + 1)} />
      </If>
      <Text>{selected()}</Text>
      <Text>{`Layers ${layers()} · Applied ${applied()}`}</Text>
      <Text>{`Stops ${stops()} · Reads ${reads()}`}</Text>
    </View>
  </Window>
));
