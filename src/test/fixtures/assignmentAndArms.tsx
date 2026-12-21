import { host, mount, signal, Text, View } from "nsh";
import { setLocale } from "nsh/i18n";
import { Window } from "nsh/desktop";
import { BodyAssignmentPage, type TapSetupEvent } from "../../pages/assignment/BodyAssignmentPage";
import { BodyProportionsManualPage, type ProportionsUpdate } from "../../pages/calibration/BodyProportionsManualPage";
import { BodyProportionsScaledPage, type HeightCalibrationState } from "../../pages/calibration/BodyProportionsScaledPage";
import { createEngineStore, createRouter, trackerKeyId, type Bone, type OverviewDelta, type DangoFbtNativeBridge, type TrackerSummary } from "../../store";
import { Button } from "../../ui";

const overviewRef: { current: ((delta: OverviewDelta) => void) | null } = { current: null };
const armUpdates = signal(0);
const delayMs = signal(2_000);
const armAvailable = signal(true);
const height = signal(1.72);
const eye = signal(1.61);
const hasStanding = signal(true);
const calibration = signal<HeightCalibrationState>({ status: "None" });
let latestTapSetup: TapSetupEvent | null = null;
const initialTrackers: TrackerSummary[] = [
  {
    key: { slot: 0, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "Driver", hardwareId: "Left Controller" } },
    status: { kind: "Active", status: "Ok" },
    assignedBone: "LeftHand",
    tps: 90,
  },
  {
    key: { slot: 1, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadioV3", hardwareId: [1, 2, 3, 4, 5, 6, 7, 8] } },
    status: { kind: "Active", status: "Ok" },
    assignedBone: "LeftHand",
    tps: 100,
  },
  {
    key: { slot: 2, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "Driver", hardwareId: "Right Controller" } },
    status: { kind: "Active", status: "Ok" },
    assignedBone: "RightHand",
    tps: 90,
  },
  {
    key: { slot: 3, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadioV3", hardwareId: [9, 2, 3, 4, 5, 6, 7, 8] } },
    status: { kind: "Active", status: "Ok" },
    assignedBone: "RightHand",
    tps: 100,
  },
];

function physical(slot: number, assignedBone: Bone): TrackerSummary {
  return {
    ...initialTrackers[1]!,
    key: { slot, generation: 1 },
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadioV3", hardwareId: [slot, 2, 3, 4, 5, 6, 7, 8] } },
    assignedBone,
  };
}

let currentTrackers = [
  ...initialTrackers,
  physical(4, "LeftUpperLeg"), physical(5, "LeftLowerLeg"), physical(6, "RightUpperLeg"),
  physical(7, "RightIndexDistal"), physical(8, "RightMiddleToe"),
];

const bridge: DangoFbtNativeBridge = {
  onOverview(listener) {
    overviewRef.current = listener;
    return () => { overviewRef.current = null; };
  },
  onUiState(listener) {
    listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
    return () => {};
  },
  async dispatchCommand(command) {
    if (command.kind === "StartHeightCalibration") calibration.set({ status: "RecordingFloor" });
    if (command.kind === "AssignTracker" || command.kind === "SwapTrackerAssignments") {
      currentTrackers = currentTrackers.map((tr) => {
        const key = trackerKeyId(tr.key);
        const next = { ...tr, rowRevision: tr.rowRevision + 1 };
        if (command.kind === "SwapTrackerAssignments" && key === trackerKeyId(command.other)) {
          return { ...next, assignedBone: command.bone };
        }
        if (key !== trackerKeyId(command.tracker)) return tr;
        return { ...next, assignedBone: command.kind === "AssignTracker" ? command.bone : command.otherBone };
      });
      overviewRef.current?.({
        initial: false,
        profileEpoch: 1,
        updatedTrackers: currentTrackers,
        removedTrackers: [],
      });
    }
    return { kind: "Applied", acceptedRev: 1 };
  },
  format: (_locale, key, args) => (args && "part" in args ? `${key}:${String(args.part)}` : key),
  formatRich: (_locale, key) => [{ kind: "Text", text: key }],
};

const store = createEngineStore(bridge);
const router = createRouter("/", 1280);
overviewRef.current?.({
  initial: true,
  profileEpoch: 1,
  updatedTrackers: currentTrackers,
  removedTrackers: [],
});

host.on<string>("uiLocale", setLocale);

host.on<boolean>("fallbackActive", (active) => {
  currentTrackers = currentTrackers.map((tr) =>
    tr.key.slot === 1 ? { ...tr, rowRevision: tr.rowRevision + 1, fallbackActive: active } : tr,
  );
  overviewRef.current?.({
    initial: false,
    profileEpoch: 1,
    updatedTrackers: currentTrackers,
    removedTrackers: [],
  });
});

host.on<number>("delayMs", (next) => {
  delayMs.set(next);
});

host.on<boolean>("armAvailable", (next) => {
  armAvailable.set(next);
});

host.on<TapSetupEvent | null>("tapSetup", (event) => {
  latestTapSetup = event;
});
function AssignmentAndArmsFixture() {
  const tab = signal<"assign" | "manual" | "scaled">("assign");

  const handleChangeProportions = async (event: { update: ProportionsUpdate }) => {
    if (event.update.kind === "armFromControllers") {
      armUpdates.update((c) => c + 1);
    }
  };

  return (
    <View testID="assignment-arms-fixture" class="flex-1">
      <View class="flex-row items-center gap-2 p-2">
        <Button testID="tab-assign" label="assign" onPress={() => tab.set("assign")} />
        <Button testID="tab-manual-props" label="manual" onPress={() => tab.set("manual")} />
        <Button testID="tab-scaled-props" label="scaled" onPress={() => tab.set("scaled")} />
        <Text testID="arm-updates-count">{`armUpdates:${armUpdates()}`}</Text>
      </View>
      <If when={tab() === "assign"}>
        <BodyAssignmentPage store={store} router={router} pollTapSetup={() => latestTapSetup} />
      </If>
      <If when={tab() === "manual"}>
        <BodyProportionsManualPage
          store={store}
          router={router}
          proportions={[
            { bone: "UPPER_ARM", metres: 0.29, minMetres: 0.05, maxMetres: 1.5 },
            { bone: "LOWER_ARM", metres: 0.27, minMetres: 0.05, maxMetres: 1.5 },
          ]}
          heightMetres={1.72}
          armFromControllersAvailable={armAvailable()}
          onChangeProportions={handleChangeProportions}
          fullResetDelayMs={() => delayMs()}
        />
      </If>
      <If when={tab() === "scaled"}>
        <BodyProportionsScaledPage
          store={store}
          router={router}
          heightMetres={height()}
          hasStandingHeight={hasStanding()}
          eyeHeightMetres={eye()}
          eyeHeightSource="manual"
          onSaveHeight={({ kind, metres }) => {
            if (kind === "eye") eye.set(metres);
            else {
              hasStanding.set(kind === "standing");
              height.set(kind === "standing" ? metres : eye() / 0.936);
            }
          }}
          heightCalibration={calibration()}
          onApplyHeight={({ heightMetres }) => { height.set(heightMetres); }}
          onCancelHeightCalibration={() => { calibration.set({ status: "None" }); }}
          armFromControllersAvailable={armAvailable()}
          onChangeProportions={handleChangeProportions}
          fullResetDelayMs={() => delayMs()}
        />
      </If>
    </View>
  );
}

mount(() => (
  <Window id="main" title="AssignmentAndArmsFixture">
    <AssignmentAndArmsFixture />
  </Window>
));
