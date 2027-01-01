import { host, mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { DangoFbtEngineSession, NativeI18n } from "dangofbt-native";
import { BodyProportionsManualPage, createLiveProportionsAdapter, type ProportionBone, type ProportionMeasurement, type ProportionsFormat } from "../../pages/calibration";
import { createEngineStore, createRouter, type OverviewDelta, type DangoFbtNativeBridge, type UiState } from "../../store";
import legacyProportions from "./body-proportions-v21.json";

const initialLengths: Record<ProportionBone, number> = {
  NECK: 0.1, UPPER_CHEST: 0.1, LOWER_CHEST: 0.15, UPPER_WAIST: 0.1, LOWER_WAIST: 0.1,
  HIP: 0.1, HIPS_WIDTH: 0.3, UPPER_LEG: 0.42, LOWER_LEG: 0.42, FOOT_DISTANCE: 0.04,
  FOOT_LENGTH: 0.05, FOOT_SHIFT: 0, SHOULDERS_DISTANCE: 0.02, SHOULDERS_WIDTH: 0.36,
  UPPER_ARM: 0.29, LOWER_ARM: 0.25, HAND: 0.1,
};
const initialMeasurements = Object.entries(initialLengths).map(([bone, metres]) => ({
  bone: bone as ProportionBone, metres, minMetres: bone === "FOOT_SHIFT" ? -0.5 : 0, maxMetres: 1.5,
}));
const measurements = signal<readonly ProportionMeasurement[]>(initialMeasurements);
const eyeHeight = signal(1.6);
const armAvailable = signal(true);
let skeletonStandingHeightMetres = 1.635;
const writes = signal<readonly { path: string; format: ProportionsFormat }[]>([]);
const pickerOpen = signal(false);
let epoch = 3;
let overviewListener: ((delta: OverviewDelta) => void) | null = null;
let uiState: UiState = { bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false };
let uiStateListener: ((state: UiState) => void) | null = null;
let exportPath: string | null = "/tmp/body-proportions.json";
let importFile: string | null = JSON.stringify(legacyProportions);
let holdExportPicker = false;
let holdImportPicker = false;
let writeFailure = false;
let resolvePicker: ((value: string | null) => void) | null = null;

const bridge: DangoFbtNativeBridge = {
  onOverview(listener) { overviewListener = listener; return () => { overviewListener = null; }; },
  onUiState(listener) {
    uiStateListener = listener;
    listener(uiState);
    return () => { uiStateListener = null; };
  },
  dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
  format: (locale, key, args) => NativeI18n.format(locale, key, args),
  formatRich: (locale, key, args) => [{ kind: "Text", text: NativeI18n.format(locale, key, args) }],
};
const store = createEngineStore(bridge);
const publishEpoch = () => overviewListener?.({ initial: true, profileEpoch: epoch, updatedTrackers: [], removedTrackers: [] });
publishEpoch();

const snapshot = () => ({
  eyeHeightMetres: eyeHeight(), standingHeightMetres: eyeHeight() / 0.936,
  skeletonStandingHeightMetres,
  customProportions: true, measurements: measurements(),
});
async function pick(hold: boolean, value: string | null) {
  if (!hold) return value;
  pickerOpen.set(true);
  return new Promise<string | null>((resolve) => { resolvePicker = resolve; });
}
const live = createLiveProportionsAdapter({
  store,
  getUserProportions: snapshot,
  setUserHeight: snapshot,
  saveHeight(kind, metres) {
    if (kind === "eye") eyeHeight.set(metres);
    return snapshot();
  },
  setBoneProportions(updates, reset) {
    measurements.set(reset ? initialMeasurements : measurements().map((row) => ({ ...row, metres: updates[row.bone] ?? row.metres })));
    return snapshot();
  },
  cancelHeightCalibration: snapshot,
  cancelStepMounting: snapshot,
  pickExportFile: () => pick(holdExportPicker, exportPath),
  pickImportFile: () => pick(holdImportPicker, importFile),
  importProportions(raw) {
    const { bones, legacy } = DangoFbtEngineSession.parseProportions(raw, eyeHeight()) as { bones: Record<string, number>; legacy: boolean };
    measurements.set(measurements().map((row) => ({ ...row, metres: bones[row.bone] ?? row.metres })));
    return { legacy, snapshot: snapshot() };
  },
  exportProportions(_json, path, format) {
    if (writeFailure) throw new Error("Permission denied.");
    writes.update((saved) => [...saved, { path, format }]);
    return path;
  },
});

host.on<{ path: string | null; hold?: boolean }>("exportPicker", (next) => {
  exportPath = next.path;
  holdExportPicker = next.hold === true;
});
host.on<{ raw: string | null; hold?: boolean }>("importPicker", (next) => {
  importFile = next.raw;
  holdImportPicker = next.hold === true;
});
host.on<string | null>("pickerResult", (value) => {
  resolvePicker?.(value);
  resolvePicker = null;
  pickerOpen.set(false);
});
host.on<boolean>("writeFailure", (value) => { writeFailure = value; });
host.on<number>("epoch", (value) => { epoch = value; publishEpoch(); });
host.on<number>("eyeHeight", (value) => { eyeHeight.set(value); live.refresh(); });
host.on<number>("skeletonHeight", (value) => { skeletonStandingHeightMetres = value; live.refresh(); });
host.on<boolean>("armAvailable", (value) => { armAvailable.set(value); });
host.on<string>("locale", (locale) => {
  uiState = { ...uiState, locale };
  uiStateListener?.(uiState);
});

mount(() => (
  <Window id="main" title="Proportions transfer fixture">
    <View class="flex-1 bg-background">
      <BodyProportionsManualPage
        store={store}
        router={createRouter("/onboarding/body-proportions/manual", 1280)}
        proportions={live.measurements()}
        heightMetres={live.skeletonStandingHeightMetres()}
        armFromControllersAvailable={armAvailable()}
        skeletonSlot={() => <View />}
        onChangeProportions={live.onChangeProportions}
        onSaveHeight={live.onSaveHeight}
        onResetDefaults={live.onResetDefaults}
        onImport={live.onImport}
        onExport={live.onExport}
      />
      <View class="gap-1 border-t border-border p-2">
        <Text testID="proportions-fixture-eye" class="text-muted-foreground">{`Eye height: ${eyeHeight().toFixed(2)}`}</Text>
        <Text testID="proportions-fixture-writes" class="text-muted-foreground">{`Saved files: ${writes().length}`}</Text>
        <Text testID="proportions-fixture-format" class="text-muted-foreground">{`Last format: ${writes()[writes().length - 1]?.format ?? "none"}`}</Text>
        <If when={pickerOpen()}><Text testID="proportions-fixture-picker" class="text-muted-foreground">File picker open</Text></If>
      </View>
    </View>
  </Window>
));
