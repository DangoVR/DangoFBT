import { NativeI18n } from "dangofbt-native";
import { host, LayoutAnimation, mount, reduceMotion, signal, Text, View, windowSize } from "nsh";
import { Window } from "nsh/desktop";
import {
  BodyCheckActiveBar,
  BodyCheckDialog,
  BodyProportionsManualPage,
  createBodyCheckController,
  type ProportionMeasurement,
  type ProportionsUpdate,
} from "../../pages/calibration";
import { MainLayout } from "../../pages/shell";
import { createEngineStore, createRouter, type OverviewDelta, type RouteId, type UiState } from "../../store";
import { applyDangoFbtTheme } from "../../themes/presets";

const initialLocale = typeof host.params.locale === "string" ? host.params.locale : "en";
const initialTheme: UiState["themeId"] = host.params.theme === "hanami" ? "hanami" : "dango-dark";
const initialRoute: RouteId = "/onboarding/body-proportions/manual";

let overview: (delta: OverviewDelta) => void;
let uiStateListener: ((state: UiState) => void) | null = null;
applyDangoFbtTheme(initialTheme, { locale: initialLocale });

const store = createEngineStore({
  onOverview(listener) {
    overview = listener;
    return () => {};
  },
  onUiState(listener) {
    uiStateListener = listener;
    listener({ bvhRecording: false, themeId: initialTheme, locale: initialLocale, fastMode: false });
    return () => {};
  },
  dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
  format: (locale, key, args) => NativeI18n.format(locale, key, args),
  formatRich: (locale, key, args) => [{ kind: "Text", text: NativeI18n.format(locale, key, args) }],
});

const router = createRouter(initialRoute, windowSize().width || 1280);
router.navigate(initialRoute, { alonePage: true, replace: true });

function profile(profileEpoch: number) {
  overview({ initial: true, profileEpoch, updatedTrackers: [], removedTrackers: [] });
}
profile(1);

const proportions = signal<ProportionMeasurement[]>([
  { bone: "UPPER_LEG", metres: 0.42, minMetres: 0.1, maxMetres: 1.0 },
  { bone: "LOWER_LEG", metres: 0.41, minMetres: 0.1, maxMetres: 1.0 },
  { bone: "FOOT_DISTANCE", metres: 0.07, minMetres: 0.0, maxMetres: 0.5 },
]);
const stops = signal(0);
const reads = signal(0);
const selected = signal("");
const layers = signal("");
const applied = signal(0);
let frame: Record<string, unknown> = { state: "waiting" };

host.on<number>("profile", profile);
host.on<Record<string, unknown>>("frame", (next) => { frame = next; });
host.on<{ themeId?: UiState["themeId"]; locale?: string }>("ui", (next) => {
  const themeId = next.themeId ?? initialTheme;
  const locale = next.locale ?? initialLocale;
  applyDangoFbtTheme(themeId, { locale });
  uiStateListener?.({ bvhRecording: false, themeId, locale, fastMode: false });
});
host.on<{ route: RouteId; alonePage?: boolean }>("navigate", ({ route, alonePage }) => {
  router.navigate(route, alonePage !== undefined ? { alonePage } : undefined);
});

function onChangeProportions({ update }: { update: ProportionsUpdate }) {
  if (update.kind !== "length") return;
  proportions.update((rows) => rows.map((row) => (
    row.bone === update.bone ? { ...row, metres: update.metres } : row
  )));
}

function bodyCheckRequest(action: string, options: unknown) {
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

function BodyCheckGlobalFixture() {
  const sharedBodyCheck = createBodyCheckController({
    request: () => bodyCheckRequest,
    epoch: () => store.profileEpoch(),
    onApplied: () => applied.update((count) => count + 1),
    globalHost: true,
    t: store.t,
  });

  const animateBodyCheck = () => {
    if (!reduceMotion()) {
      LayoutAnimation.configureNext(LayoutAnimation.create(160, "easeInEaseOut", "opacity"));
    }
  };

  return (
    <View class="min-h-0 flex-1 bg-background">
      <MainLayout
        store={store}
        router={router}
        sidebarVisible={false}
        bodyCheckBar={(
          <If when={sharedBodyCheck.available() && sharedBodyCheck.active() && !sharedBodyCheck.panelOpen()}>
            <BodyCheckActiveBar
              controller={sharedBodyCheck}
              flush
              showQuickLayers={windowSize().width >= 1024}
              onBeforeLayoutChange={animateBodyCheck}
            />
          </If>
        )}
      >
        <If
          when={router.route().startsWith("/onboarding/body-proportions/")}
          else={(
            <View testID="other-route-page" class="min-h-0 flex-1 gap-2 p-4">
              <Text testID="other-route-label" class="text-(length:--type-lg) font-semibold text-foreground">
                {`Route ${router.route()}`}
              </Text>
              <Text class="text-foreground">{selected()}</Text>
              <Text class="text-foreground">{`Layers ${layers()} · Applied ${applied()}`}</Text>
              <Text class="text-foreground">{`Stops ${stops()} · Reads ${reads()}`}</Text>
            </View>
          )}
        >
          <View class="min-h-0 flex-1 flex-col">
            <BodyProportionsManualPage
              store={store}
              router={router}
              alonePage
              proportions={proportions()}
              heightMetres={1.65}
              onChangeProportions={onChangeProportions}
              bodyCheckController={sharedBodyCheck}
              skeletonSlot={() => (
                <View testID="skeleton-slot-placeholder" class="flex-1 items-center justify-center">
                  <Text class="text-muted-foreground">3D</Text>
                </View>
              )}
            />
            <View class="shrink-0 flex-row gap-3 border-t border-border px-3 py-1">
              <Text class="text-(length:--type-xs) text-foreground">{selected()}</Text>
              <Text class="text-(length:--type-xs) text-foreground">{`Layers ${layers()} · Applied ${applied()}`}</Text>
              <Text class="text-(length:--type-xs) text-foreground">{`Stops ${stops()} · Reads ${reads()}`}</Text>
            </View>
          </View>
        </If>
      </MainLayout>
      <If when={sharedBodyCheck.available() && !sharedBodyCheck.hasDockedHost()}>
        <BodyCheckDialog controller={sharedBodyCheck} onBeforeLayoutChange={animateBodyCheck} />
      </If>
    </View>
  );
}

mount(() => (
  <Window id="main" title="Body check global">
    <BodyCheckGlobalFixture />
  </Window>
));
