import { host, mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n } from "dangofbt-native";
import { createEngineStore, createRouter, type OverviewDelta, type UiState } from "../../store";
import { applyDangoFbtTheme } from "../../themes/presets";
import { BodyProportionsManualPage, type ProportionMeasurement, type ProportionsUpdate } from "./BodyProportionsManualPage";

let overview: (delta: OverviewDelta) => void;
let uiStateListener: ((state: UiState) => void) | null = null;
applyDangoFbtTheme("dango-dark", { locale: "en" });
const store = createEngineStore({
  onOverview(listener) { overview = listener; return () => {}; },
  onUiState(listener) {
    uiStateListener = listener;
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

const defaultProportions = (): ProportionMeasurement[] => [
  { bone: "UPPER_LEG", metres: 0.42, minMetres: 0.1, maxMetres: 1.0 },
  { bone: "LOWER_LEG", metres: 0.41, minMetres: 0.1, maxMetres: 1.0 },
  { bone: "FOOT_DISTANCE", metres: 0.07, minMetres: 0.0, maxMetres: 0.5 },
];

const visible = signal(true);
const showSkeleton = signal(false);
const proportions = signal<ProportionMeasurement[]>(defaultProportions());
const stops = signal(0);
const reads = signal(0);
const selected = signal("");
const layers = signal("");
const applied = signal(0);
let frame: Record<string, unknown> = { state: "waiting" };

host.on<number>("profile", profile);
host.on<boolean>("visible", (show) => visible.set(show));
host.on<boolean>("skeleton", (show) => showSkeleton.set(show));
host.on<{ themeId?: UiState["themeId"]; locale?: string }>("ui", (next) => {
  const themeId = next.themeId ?? "dango-dark";
  const locale = next.locale ?? "en";
  applyDangoFbtTheme(themeId, { locale });
  uiStateListener?.({
    bvhRecording: false,
    themeId,
    locale,
    fastMode: false,
  });
});
host.on<Record<string, unknown>>("frame", (next) => { frame = next; });

function onChangeProportions({ update }: { update: ProportionsUpdate }) {
  if (update.kind !== "length") return;
  proportions.update((rows) => rows.map((row) => (
    row.bone === update.bone ? { ...row, metres: update.metres } : row
  )));
}

function bodyCheck(action: string, options: unknown) {
  if (action === "select" || action === "start") {
    const { hand, mode, bone, tipCm, tapeBone } = options as {
      hand: string; mode: string; bone: string; tipCm: number[]; tapeBone?: string;
    };
    selected.set(`${hand} ${mode} ${mode === "tape" ? (tapeBone ?? "FREE") : bone} ${tipCm.join(",")}`);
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
        <BodyProportionsManualPage
          store={store}
          router={router}
          proportions={proportions()}
          heightMetres={1.65}
          onChangeProportions={onChangeProportions}
          skeletonSlot={showSkeleton() ? () => (
            <View testID="skeleton-slot-placeholder" class="flex-1 items-center justify-center">
              <Text class="text-muted-foreground">3D</Text>
            </View>
          ) : undefined}
          bodyCheck={bodyCheck}
          onBodyLengthsApplied={() => applied.update((count) => count + 1)}
        />
      </If>
      <Text class="text-foreground">{selected()}</Text>
      <Text class="text-foreground">{`Layers ${layers()} · Applied ${applied()}`}</Text>
      <Text class="text-foreground">{`Stops ${stops()} · Reads ${reads()}`}</Text>
    </View>
  </Window>
));
