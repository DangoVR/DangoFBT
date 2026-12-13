import { cleanup, mount, signal } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n } from "slimevr-native";
import { createEngineStore } from "../../../store";
import { ResetsSettings } from "../TrackingAndResetsSettings";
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
  const values = signal<Partial<SettingValues>>({ mountingMethod: "pose", stepMountingAlgorithm: "enhanced" });
  const settings: SettingsBackend = {
    values,
    async set(key, value) {
      values.set({ ...values(), [key]: value });
    },
  };
  return (
    <Window id="main" title="Resets">
      <ResetsSettings store={store} settings={settings} />
    </Window>
  );
});
