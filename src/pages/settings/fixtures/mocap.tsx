import { batch, cleanup, host, mount, platform, signal, Text, View, windowSize } from "nsh";
import { NativeI18n } from "dangofbt-native";
import { createEngineStore, createRouter, type RouteId } from "../../../store";
import { SettingsRouter } from "../SettingsRouter";
import type { SettingsBackend, SettingValues } from "../settingsBackend";

mount(() => {
  const events = signal<string[]>([]);
  const store = createEngineStore({
    onOverview: () => () => {},
    onUiState: (receive) => host.on<{ bvhRecording: boolean; bvhError?: string }>("ui", (state) => {
      receive({ ...state, themeId: "dango-dark", locale: "en", fastMode: false });
    }),
    dispatchCommand: async (command) => {
      events.update((old) => [...old, command.kind === "StartBvhRecording" ? command.path : command.kind]);
      return { kind: "Applied", acceptedRev: 1 };
    },
    format: (_, key, args) => NativeI18n.format("en", key, args),
    formatRich: (_, key, args) => [{ kind: "Text", text: NativeI18n.format("en", key, args) }],
  });
  cleanup(() => store.dispose());
  store.applyDelta({ initial: true, activeSettingsProfile: "default", profileEpoch: 1, updatedTrackers: [], removedTrackers: [] });
  const router = createRouter("/settings/osc/vmc", windowSize().width);
  host.on<RouteId>("navigate", (route) => router.navigate(route));
  const values = signal<Partial<SettingValues>>({ mocapMode: false, vmcEnabled: false, vmcAnchorHip: true, bvhDirectory: "" });
  host.on("vrchat", () => batch(() => {
    store.applyDelta({ initial: true, activeSettingsProfile: "VRChat", profileEpoch: 2, updatedTrackers: [], removedTrackers: [] });
    values.set({
      bvhDirectory: values().bvhDirectory, mocapMode: false, vmcEnabled: false, vmcAnchorHip: true,
      vrcEnabled: true, driverTrackerOutput: false, automaticRouting: false,
    });
  }));
  const settings: SettingsBackend = {
    values,
    async set(key, value, epoch) {
      events.update((old) => [...old, `${epoch}:${key}=${value}`]);
      await Promise.resolve();
      values.set({ ...values(), [key]: value });
    },
  };
  return (
    <View class="min-h-0 flex-1">
      <SettingsRouter
        store={store} router={router} settings={settings}
        chooseBvhPath={platform.desktop ? async () => "/tmp/once.bvh" : undefined}
      />
      <Text style={{ numberOfLines: 1 }}>{`events:${events().join("|")}`}</Text>
    </View>
  );
});
