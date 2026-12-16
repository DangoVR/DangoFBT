import { mount, signal, View } from "nsh";
import { createEngineStore, createRouter, type OverviewDelta, type DangoFbtNativeBridge, type TrackerSummary } from "../../store";
import { Button } from "../../ui";
import { HomePage } from "./HomePage";
import type { SortState } from "./TrackerTable";

const overviewRef: { current: ((delta: OverviewDelta) => void) | null } = { current: null };
const bridge: DangoFbtNativeBridge = {
  onOverview(listener) {
    overviewRef.current = listener;
    return () => { overviewRef.current = null; };
  },
  onUiState(listener) {
    listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
    return () => {};
  },
  async dispatchCommand() {
    return { kind: "Applied", acceptedRev: 1 };
  },
  format: (_locale, key, args) => {
    switch (key) {
      case "tracker-mounting-angle-value": return `Mounting ${args?.angle}`;
      case "tracker-status-ok": return "OK";
      case "tracker-firmware-rest-not_rest": return "Moving";
      case "tracker-firmware-fusion_rest-rest_detected": return "Rest";
      case "body_part-RIGHT_FOOT": return "Right foot";
      case "body_part-HEAD": return "Head";
      default: return key;
    }
  },
  formatRich: (_locale, key) => [{ kind: "Text", text: key }],
};

const store = createEngineStore(bridge);
const router = createRouter("/");
const tFoot: TrackerSummary = {
  key: { slot: 0, generation: 1 },
  rowRevision: 1,
  identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "AA:01", sensorIndex: 0 } },
  status: { kind: "Active", status: "Ok" },
  assignedBone: "RightFoot",
  mountingYawDeg: -179.9,
  firmwareState: {
    trackerRest: { state: "not_rest", detail: "observed" },
    fusionRest: { state: "rest_detected", backend: "vqf" },
  },
  batteryPct: 0.90,
  tps: 100,
};
const tHead: TrackerSummary = {
  key: { slot: 1, generation: 1 },
  rowRevision: 1,
  identity: { kind: "Persistent", hardwareId: { kind: "Driver", hardwareId: "hmd-sort-1" } },
  status: { kind: "Active", status: "Ok" },
  assignedBone: "Head",
  mountingYawDeg: null,
  batteryPct: 0.20,
  tps: 100,
};

overviewRef.current?.({
  initial: true,
  profileEpoch: 1,
  updatedTrackers: [tFoot, tHead],
  removedTrackers: [],
});

const sort = signal<SortState>(null);
const angle = signal(true);
const details = signal(false);

mount(() => (
  <View class="flex-1">
    <View class="flex-row gap-2 px-4 pt-2">
      <Button testID="sort-body-asc" label="sort-body-asc" onPress={() => sort.set({ key: "bodyPart", dir: "asc" })} />
      <Button testID="sort-body-desc" label="sort-body-desc" onPress={() => sort.set({ key: "bodyPart", dir: "desc" })} />
      <Button testID="sort-clear" label="sort-clear" onPress={() => sort.set(null)} />
      <Button testID="toggle-angle" label="Angle" onPress={() => angle.set(!angle())} />
      <Button testID="toggle-details" label="Details" onPress={() => details.set(!details())} />
      <Button testID="mount-back" label="Mount at back" onPress={() => overviewRef.current?.({
        initial: false,
        profileEpoch: 1,
        updatedTrackers: [{ ...tFoot, rowRevision: 2, mountingYawDeg: 0 }],
        removedTrackers: [],
      })} />
    </View>
    <View class="min-h-0 flex-1">
      <HomePage
        store={store}
        router={router}
        columns={{ continuousCalibration: false }}
        showMountingAngle={angle}
        showTrackerStatusDetails={details}
        sort={sort}
        onSortChange={sort.set}
      />
    </View>
  </View>
));
