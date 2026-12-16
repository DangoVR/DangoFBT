import { cleanup, host, mount, Scroll, signal } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n } from "dangofbt-native";
import { createEngineStore } from "../../../store";
import { ResetsSettings, TrackingSettings } from "../TrackingAndResetsSettings";
import type { SettingsBackend, SettingValues } from "../settingsBackend";

mount(() => {
  const store = createEngineStore({
    onOverview: () => () => {},
    onUiState: () => () => {},
    dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
    format: (_, key, args) => NativeI18n.format("en", key, args),
    formatRich: (_, key, args) => [{ kind: "Text", text: NativeI18n.format("en", key, args) }],
  });
  cleanup(() => store.dispose());
  const tracking = signal(false);
  host.on("tracking", () => tracking.set(true));
  const values = signal<Partial<SettingValues>>({
    mountingMethod: "pose", mountingFootYawDeg: 15, stepMountingAlgorithm: "quick",
    kneeSeparationDeg: 0, kneeValgusStandingLeftDeg: -3.5,
  });
  const settings: SettingsBackend = {
    values,
    async set(key, value) {
      values.set({ ...values(), [key]: value });
    },
  };
  return (
    <Window id="main" title="Resets">
      <If when={tracking()} else={<ResetsSettings store={store} settings={settings} />}>
        <Scroll class="flex-1" testID="tracking-fields">
          <TrackingSettings store={store} settings={settings} />
        </Scroll>
      </If>
    </Window>
  );
});
