import { host, mount, Text, View } from "nsh";
import { createRouter, type Bone, type OverviewDelta, type TrackerKeyId, type TrackerSummary } from "../store";
import { createTestStore } from "../test/fixtures/engineStore";
import { createTrackerVelocityTracker } from "./trackerVelocity";
import { TrackerTable } from "../pages/home/TrackerTable";
import { BodyFigureSelector } from "../pages/assignment/BodyFigureSelector";

interface SampleCommand {
  readonly slot?: 0 | 1;
  readonly yawDeg?: number;
  readonly accelX?: number;
  readonly tps?: number;
}

const mode = host.params.layout === "cards"
  ? "cards"
  : host.params.layout === "assignment"
    ? "assignment"
    : "table";

const { store, pushOverview, setFastMode } = createTestStore();
const router = createRouter("/");
setFastMode(host.params.fastMode !== false);

const trackers: [TrackerSummary, TrackerSummary] = [
  {
    key: { slot: 0, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadioV3", hardwareId: [1, 2, 3, 4, 5, 6, 7, 8] } },
    status: { kind: "Active", status: "Ok" },
    assignedBone: mode === "assignment" ? "RightIndexProximal" : "UpperChest",
    tps: 100,
    rotationXyzw: [0, 0, 0, 1],
    accelMps2: [0, 0, 0],
  },
  {
    key: { slot: 1, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadioV3", hardwareId: [2, 2, 3, 4, 5, 6, 7, 8] } },
    status: { kind: "Active", status: "Ok" },
    assignedBone: mode === "assignment" ? "RightIndexToe" : "Hip",
    tps: 100,
    rotationXyzw: [0, 0, 0, 1],
    accelMps2: [0, 0, 0],
  },
];

let rev = 1;
pushOverview({
  initial: true,
  profileEpoch: 1,
  updatedTrackers: [trackers[0], trackers[1]],
  removedTrackers: [],
} as OverviewDelta);

const velocityTracker = createTrackerVelocityTracker(store);

host.on<SampleCommand>("sample", (cmd) => {
  const idx = cmd.slot ?? 0;
  const prev = trackers[idx];
  rev += 1;
  const nextRot: readonly [number, number, number, number] = cmd.yawDeg === undefined
    ? prev.rotationXyzw!
    : (() => {
        const rad = (cmd.yawDeg * Math.PI) / 180;
        return [0, Math.sin(rad / 2), 0, Math.cos(rad / 2)] as const;
      })();
  const nextAccel: readonly [number, number, number] = cmd.accelX === undefined
    ? prev.accelMps2!
    : [cmd.accelX, 0, 0];
  const updated: TrackerSummary = {
    ...prev,
    rowRevision: rev,
    tps: cmd.tps ?? prev.tps,
    rotationXyzw: nextRot,
    accelMps2: nextAccel,
  };
  trackers[idx] = updated;
  pushOverview({ initial: false, updatedTrackers: [updated], removedTrackers: [] });
});

host.on<boolean>("fastMode", (enabled) => setFastMode(enabled));

const slotTrackerKey = (bone: Bone): TrackerKeyId | undefined => {
  if (bone === "RightIndexProximal") return "0:1";
  if (bone === "RightIndexToe") return "1:1";
  return undefined;
};

const tName = (bone: Bone): string | undefined => {
  if (bone === "RightIndexProximal") return "Finger Tracker";
  if (bone === "RightIndexToe") return "Toe Tracker";
  return undefined;
};

mount(() => (
  <View class="flex-1 gap-3 bg-background p-4">
    <Text testID="vel-0">{`v0:${velocityTracker.velocity("0:1").toFixed(2)}`}</Text>
    <Text testID="vel-1">{`v1:${velocityTracker.velocity("1:1").toFixed(2)}`}</Text>
    <If when={mode === "assignment"} else={(
      <TrackerTable
        store={store}
        router={router}
        groups={[{ id: "g1", label: "Dongle", icon: "usb", trackerKeys: ["0:1", "1:1"] }]}
        layout={mode === "cards" ? "cards" : "table"}
        velocityFor={velocityTracker.velocity}
      />
    )}>
      <BodyFigureSelector
        t={store.t}
        wide
        mirror={false}
        selected={null}
        tName={tName}
        slotTrackerKey={slotTrackerKey}
        velocityFor={velocityTracker.velocity}
        onSelect={() => {}}
        onMirrorChange={() => {}}
      />
    </If>
  </View>
));
