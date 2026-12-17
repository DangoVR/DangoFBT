import { host, mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n } from "dangofbt-native";
import { OfficialConfigImportCard } from "../../pages/settings/OfficialConfigImportCard";
import { createEngineStore, type OfficialConfigImporter, type OfficialImportResult, type OfficialImportSummary, type DangoFbtNativeBridge } from "../../store";

const summary: OfficialImportSummary = {
  kind: "v22-dir", modelVersion: null, userHeightM: 1.7, customBoneCount: 3,
  assignedTrackerCount: 6, totalTrackerCount: 6, allowedUdpCount: 1,
  settingsProfileNames: ["vrchat"], userProfileNames: ["tall"],
  vrcOscEnabled: true, vmcEnabled: false, continuousCalibrationEnabled: true,
};
const applied = signal(0);
const pickerOpen = signal(false);
let selectedPath: string | null = "/SlimeVR/settings/default.json";
let holdPicker = false;
let failure = false;
let resolvePicker: ((path: string | null) => void) | null = null;

const importer: OfficialConfigImporter = {
  async discoverOfficialConfigs() {
    return [{ path: "/SlimeVR", label: "SlimeVR (v22)", kind: "v22-dir", modifiedUnixSecs: 1, summary }];
  },
  async pickOfficialConfigFile() {
    if (!holdPicker) return selectedPath;
    pickerOpen.set(true);
    return new Promise<string | null>((resolve) => { resolvePicker = resolve; });
  },
  async importOfficialConfigPath(_path, options) {
    if (failure) throw new Error("The selected user profile is missing.");
    const profile = options.createNewProfile ? "imported" : "default";
    return {
      activeSettingsProfile: profile, activeUserProfile: profile,
      importedSettingsProfiles: [profile], importedUserProfiles: [profile], summary,
    };
  },
  async importOfficialConfigContent(_name, _raw, options): Promise<OfficialImportResult> {
    if (failure) throw new Error("The selected configuration is invalid.");
    const profile = options.createNewProfile ? "imported" : "default";
    return {
      activeSettingsProfile: profile, activeUserProfile: profile,
      importedSettingsProfiles: [profile], importedUserProfiles: [profile], summary,
    };
  },
};
const bridge: DangoFbtNativeBridge = {
  onOverview() { return () => {}; },
  onUiState(listener) {
    listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
    return () => {};
  },
  dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
  format: (locale, key, args) => NativeI18n.format(locale, key, args),
  formatRich: (locale, key, args) => [{ kind: "Text", text: NativeI18n.format(locale, key, args) }],
};
const store = createEngineStore({ ...bridge, ...importer });

host.on<{ path: string | null; hold?: boolean }>("picker", (next) => {
  selectedPath = next.path;
  holdPicker = next.hold === true;
});
host.on<string | null>("pickerResult", (path) => {
  resolvePicker?.(path);
  resolvePicker = null;
  pickerOpen.set(false);
});
host.on<boolean>("failure", (value) => { failure = value; });

mount(() => (
  <Window id="main" title="SlimeVR configuration import">
    <View class="flex-1 bg-background">
      <OfficialConfigImportCard store={store} onImported={() => applied.update((count) => count + 1)} />
      <Text testID="official-import-applied" class="text-foreground">{`Imports applied: ${applied()}`}</Text>
      <If when={pickerOpen()}><Text testID="official-import-picker-open" class="text-foreground">File picker open</Text></If>
    </View>
  </Window>
));
