import { mount, signal, View } from "nsh";
import { createEngineStore, createRouter, type OverviewDelta, type SlimeNativeBridge, type TrackerSummary } from "../../store";
import { Button } from "../../ui";
import { HomePage } from "./HomePage";
import type { SortState } from "./TrackerTable";

const overviewRef: { current: ((delta: OverviewDelta) => void) | null } = { current: null };
const bridge: SlimeNativeBridge = {
  onOverview(listener) {
    overviewRef.current = listener;
    return () => { overviewRef.current = null; };
  },
  onUiState(listener) {
    listener({ bvhRecording: false, themeId: "slime", locale: "en", fastMode: false });
    return () => {};
  },
  async dispatchCommand() {
    return { kind: "Applied", acceptedRev: 1 };
  },
  format: (_locale, key) => key,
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
  batteryPct: 0.90,
  tps: 100,
};
const tHead: TrackerSummary = {
  key: { slot: 1, generation: 1 },
  rowRevision: 1,
  identity: { kind: "Persistent", hardwareId: { kind: "Driver", hardwareId: "hmd-sort-1" } },
  status: { kind: "Active", status: "Ok" },
  assignedBone: "Head",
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

mount(() => (
  <View class="flex-1">
    <View class="flex-row gap-2 px-4 pt-2">
      <Button testID="sort-body-asc" label="sort-body-asc" onPress={() => sort.set({ key: "bodyPart", dir: "asc" })} />
      <Button testID="sort-body-desc" label="sort-body-desc" onPress={() => sort.set({ key: "bodyPart", dir: "desc" })} />
      <Button testID="sort-clear" label="sort-clear" onPress={() => sort.set(null)} />
    </View>
    <View class="min-h-0 flex-1">
      <HomePage
        store={store}
        router={router}
        sort={sort}
        onSortChange={sort.set}
      />
    </View>
  </View>
));
