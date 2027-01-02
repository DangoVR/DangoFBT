import { host, mount, signal, Text, View } from "nsh";
import { setLocale } from "nsh/i18n";
import { Window } from "nsh/desktop";
import { BodyAssignmentPage, type TapSetupEvent } from "../../pages/assignment/BodyAssignmentPage";
import { BodyProportionsManualPage, type ProportionsUpdate } from "../../pages/calibration/BodyProportionsManualPage";
import { BodyProportionsScaledPage, type EyeHeightSource, type HeightCalibrationState } from "../../pages/calibration/BodyProportionsScaledPage";
import type { QuickMeasureEvaluation, QuickMeasureSampleResponse } from "../../pages/calibration/QuickLegMeasurePanel";
import type { ArmMeasureEvaluation, ArmMeasureEvaluationInput, ArmMeasureInspection } from "../../pages/calibration/ArmLengthMeasurePanel";
import { createEngineStore, createRouter, trackerKeyId, type Bone, type OverviewDelta, type DangoFbtNativeBridge, type TrackerSummary } from "../../store";
import { Button } from "../../ui";

const overviewRef: { current: ((delta: OverviewDelta) => void) | null } = { current: null };
const armUpdates = signal(0);
const lastShouldersCm = signal<string>("none");
const delayMs = signal(2_000);
const armAvailable = signal(true);
const showScaledSkeleton = signal(false);
const scaledMode = signal<"standalone" | "mocap" | "game">("standalone");
const canContinue = signal<() => boolean>(() => false);
const height = signal(1.72);
const eye = signal(1.61);
const skeletonEye = signal(1.61);
const eyeSource = signal<EyeHeightSource>("manual");
const hasStanding = signal(true);
const hipHeight = signal(0.89);
const kneeHeight = signal(0.49);
const upperArmMetres = signal(0.28);
const lowerArmMetres = signal(0.28);
const quickSampleQueue: QuickMeasureSampleResponse[] = [];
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
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadioV3", hardwareId: [1, 2, 3, 4, 5, 6, 7, 1] } },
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
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadioV3", hardwareId: [1, 2, 3, 4, 5, 6, 7, 3] } },
    status: { kind: "Active", status: "Ok" },
    assignedBone: "RightHand",
    tps: 100,
  },
];

function physical(slot: number, assignedBone: Bone): TrackerSummary {
  return {
    ...initialTrackers[1]!,
    key: { slot, generation: 1 },
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadioV3", hardwareId: [1, 2, 3, 4, 5, 6, 7, slot] } },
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

host.on<"physicalWrists" | "controllersOnly" | "upperArm">("armTrackers", (mode) => {
  const removed: { slot: number; generation: number }[] = [];
  currentTrackers = currentTrackers.filter((tr) => {
    if (tr.key.slot === 9) {
      removed.push(tr.key);
      return false;
    }
    return true;
  });
  currentTrackers = currentTrackers.map((tr) => {
    if (tr.key.slot !== 1 && tr.key.slot !== 3) return tr;
    return {
      ...tr,
      rowRevision: tr.rowRevision + 1,
      status: mode === "physicalWrists" ? { kind: "Active", status: "Ok" } : { kind: "Disconnected" },
    };
  });
  if (mode === "upperArm") {
    currentTrackers = [...currentTrackers, physical(9, "LeftUpperArm")];
  }
  overviewRef.current?.({
    initial: false,
    profileEpoch: 1,
    updatedTrackers: currentTrackers,
    removedTrackers: removed,
  });
});

host.on<number>("delayMs", (next) => {
  delayMs.set(next);
});

host.on<boolean>("armAvailable", (next) => {
  armAvailable.set(next);
});
host.on<boolean>("showScaledSkeleton", (next) => {
  showScaledSkeleton.set(next);
});
host.on<"standalone" | "mocap" | "game">("scaledMode", (next) => scaledMode.set(next));
host.on<{ height?: number; eye?: number; skeletonEye?: number; eyeSource?: EyeHeightSource; hasStanding?: boolean }>("heightState", (next) => {
  if (next.height !== undefined) height.set(next.height);
  if (next.eye !== undefined) eye.set(next.eye);
  if (next.skeletonEye !== undefined) skeletonEye.set(next.skeletonEye);
  if (next.eyeSource !== undefined) eyeSource.set(next.eyeSource);
  if (next.hasStanding !== undefined) hasStanding.set(next.hasStanding);
});

host.on<TapSetupEvent | null>("tapSetup", (event) => {
  latestTapSetup = event;
});
host.on<QuickMeasureSampleResponse[]>("quickSamples", (samples) => {
  quickSampleQueue.length = 0;
  quickSampleQueue.push(...samples);
});
host.on<number>("profileEpoch", (nextEpoch) => {
  overviewRef.current?.({
    initial: false,
    profileEpoch: nextEpoch,
    updatedTrackers: [],
    removedTrackers: [],
  });
});
function AssignmentAndArmsFixture() {
  const tab = signal<"assign" | "manual" | "scaled">("assign");

  const handleChangeProportions = async (event: { update: ProportionsUpdate }) => {
    if (event.update.kind === "armFromControllers" || event.update.kind === "armLengths") {
      armUpdates.update((c) => c + 1);
      if (event.update.kind === "armLengths") {
        upperArmMetres.set(event.update.upperArmMetres);
        lowerArmMetres.set(event.update.lowerArmMetres);
        if (typeof event.update.shouldersWidthMetres === "number") {
          lastShouldersCm.set((event.update.shouldersWidthMetres * 100).toFixed(1));
        }
      }
    } else if (event.update.kind === "groupLength" && event.update.group === "arms") {
      const total = upperArmMetres() + lowerArmMetres();
      const ratio = total > 1e-4 ? upperArmMetres() / total : 0.5;
      const nextUpper = event.update.metres * ratio;
      upperArmMetres.set(nextUpper);
      lowerArmMetres.set(Math.max(0.05, event.update.metres - nextUpper));
    } else if (event.update.kind === "groupRatio" && event.update.group === "arms" && event.update.bone === "UPPER_ARM") {
      const total = upperArmMetres() + lowerArmMetres();
      const nextUpper = total * event.update.ratio;
      upperArmMetres.set(nextUpper);
      lowerArmMetres.set(Math.max(0.05, total - nextUpper));
    }
  };

  return (
    <View testID="assignment-arms-fixture" class="flex-1">
      <View class="flex-row items-center gap-2 p-2">
        <Button testID="tab-assign" label="assign" onPress={() => tab.set("assign")} />
        <Button testID="tab-manual-props" label="manual" onPress={() => tab.set("manual")} />
        <Button testID="tab-scaled-props" label="scaled" onPress={() => tab.set("scaled")} />
        <Text testID="arm-updates-count">{`armUpdates:${armUpdates()}`}</Text>
        <Text testID="arm-shoulders-cm">{`shouldersCm:${lastShouldersCm()}`}</Text>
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
          alonePage={scaledMode() === "standalone"}
          showGameOffsets={scaledMode() === "mocap" ? false : scaledMode() === "game" ? true : undefined}
          bindNextEnabled={scaledMode() === "standalone" ? undefined : canContinue.set}
          heightMetres={height()}
          hasStandingHeight={hasStanding()}
          eyeHeightMetres={eye()}
          skeletonEyeHeightMetres={skeletonEye()}
          eyeHeightSource={eyeSource()}
          macroProportions={{
            hipHeightMetres: hipHeight(),
            hipMinMetres: 0.56,
            hipMaxMetres: 1.06,
            kneeHeightMetres: kneeHeight(),
            kneeMinMetres: 0.33,
            kneeMaxMetres: 0.63,
            legRatio: 0.58,
            kneeRatio: 0.52,
          }}
          upperArm={{ bone: "UPPER_ARM", metres: upperArmMetres(), minMetres: 0.05, maxMetres: 1.5 }}
          lowerArm={{ bone: "LOWER_ARM", metres: lowerArmMetres(), minMetres: 0.05, maxMetres: 1.5 }}
          onSetMacroProportions={({ hipHeightMetres, kneeHeightMetres }) => {
            if (hipHeightMetres != null) hipHeight.set(hipHeightMetres);
            if (kneeHeightMetres != null) kneeHeight.set(kneeHeightMetres);
          }}
          onSampleControllerHeight={async () => {
            const next = quickSampleQueue.shift();
            if (!next) return { ok: false, error: "no_controller" };
            return next;
          }}
          onEvaluateQuickLegMeasure={async (floor, knee, hip): Promise<QuickMeasureEvaluation> => {
            const ys = (list: readonly { yMetres: number }[]) => list.map((s) => s.yMetres).sort((a, b) => a - b);
            const ks = ys(knee);
            const hs = ys(hip);
            const kSpread = ks[ks.length - 1]! - ks[0]!;
            const hSpread = hs[hs.length - 1]! - hs[0]!;
            if (kSpread > 0.015 + 1e-6) return { ok: false, error: "knee_spread", spreadMetres: kSpread };
            if (hSpread > 0.015 + 1e-6) return { ok: false, error: "hip_spread", spreadMetres: hSpread };
            const med = (arr: number[]) => arr.length % 2 ? arr[arr.length >> 1]! : 0.5 * (arr[(arr.length >> 1) - 1]! + arr[arr.length >> 1]!);
            const kMed = med(ks);
            const hMed = med(hs);
            const maxTilt = Math.max(0, ...knee.map((s) => s.tiltDeg ?? 0), ...hip.map((s) => s.tiltDeg ?? 0));
            return {
              ok: true,
              hipHeightMetres: hMed - floor.yMetres,
              kneeHeightMetres: kMed - floor.yMetres,
              lowerLegMetres: kMed - floor.yMetres - 0.07,
              upperLegMetres: hMed - kMed,
              inferredTorsoMetres: eye() - 0.10 - (hMed - floor.yMetres),
              maxTiltDeg: maxTilt || 1.2,
              tiltWarning: maxTilt > 20.0001,
              kneeSpreadMetres: kSpread,
              hipSpreadMetres: hSpread,
              spreadWarning: kSpread > 0.015 + 1e-6 || hSpread > 0.015 + 1e-6,
              kneeSamples: knee.length,
              hipSamples: hip.length,
            };
          }}
          skeletonSlot={showScaledSkeleton() ? () => (
            <View testID="scaled-skeleton-placeholder" class="flex-1 items-center justify-center">
              <Text>3D</Text>
            </View>
          ) : undefined}
          onSaveHeight={({ kind, metres }) => {
            if (kind === "eye") {
              eye.set(metres);
              eyeSource.set("manual");
              if (!hasStanding()) height.set(metres / 0.936);
            } else if (kind === "match_eye") {
              skeletonEye.set(eye());
            } else {
              hasStanding.set(kind === "standing");
              height.set(kind === "standing" ? metres : skeletonEye() / 0.936);
            }
          }}
          heightCalibration={calibration()}
          onApplyHeight={({ heightMetres }) => { height.set(heightMetres); }}
          onCancelHeightCalibration={() => { calibration.set({ status: "None" }); }}
          armFromControllersAvailable={armAvailable()}
          quickMeasureAvailable={armAvailable()}
          onInspectArmLength={async (): Promise<ArmMeasureInspection> => {
            const avail = armAvailable();
            const tposeSample = avail ? { xOutwardM: 0.78, yRelM: -0.08, zRelM: 0.0, reachM: 0.60 } : null;
            const forwardSample = avail ? { xOutwardM: 0.21, yRelM: -0.08, zRelM: -0.57, reachM: 0.57 } : null;
            const bentSample = avail ? { xOutwardM: 0.21, yRelM: -0.38, zRelM: -0.27, reachM: 0.40 } : null;
            return {
              available: avail,
              ready: avail,
              issue: avail ? null : "no_controller",
              mode: avail ? "both" : "none",
              usingWristTarget: avail,
              leftReachMetres: avail ? 0.60 : null,
              rightReachMetres: avail ? 0.60 : null,
              asymmetryMetres: avail ? 0.0 : null,
              asymmetryWarning: false,
              levelOffsetMetres: 0.01,
              levelWarning: false,
              estimatedTotalMetres: avail ? 0.60 : null,
              estimatedUpperMetres: avail ? 0.30 : null,
              estimatedLowerMetres: avail ? 0.30 : null,
              sample: tposeSample,
              currentUpperMetres: 0.26,
              currentLowerMetres: 0.26,
              currentShouldersWidthMetres: 0.36,
              poses: {
                tpose: {
                  available: avail,
                  ready: avail,
                  issue: avail ? null : "no_controller",
                  mode: avail ? "both" : "none",
                  usingWristTarget: avail,
                  asymmetryMetres: avail ? 0.0 : null,
                  asymmetryWarning: false,
                  levelOffsetMetres: 0.01,
                  levelWarning: false,
                  estimatedTotalMetres: avail ? 0.60 : null,
                  sample: tposeSample,
                },
                forward: {
                  available: avail,
                  ready: avail,
                  issue: avail ? null : "no_controller",
                  mode: avail ? "both" : "none",
                  usingWristTarget: avail,
                  asymmetryMetres: avail ? 0.0 : null,
                  asymmetryWarning: false,
                  levelOffsetMetres: 0.01,
                  levelWarning: false,
                  estimatedTotalMetres: avail ? 0.57 : null,
                  sample: forwardSample,
                },
                bent: {
                  available: avail,
                  ready: avail,
                  issue: avail ? null : "no_controller",
                  mode: avail ? "both" : "none",
                  usingWristTarget: avail,
                  asymmetryMetres: avail ? 0.0 : null,
                  asymmetryWarning: false,
                  levelOffsetMetres: null,
                  levelWarning: false,
                  estimatedTotalMetres: avail ? 0.40 : null,
                  sample: bentSample,
                },
              },
            };
          }}
          onEvaluateArmLength={async (input: ArmMeasureEvaluationInput): Promise<ArmMeasureEvaluation> => {
            if (!("tpose" in input)) {
              const sorted = [...input].sort((a, b) => a - b);
              const med = sorted[sorted.length >> 1] ?? 0.56;
              const spread = (sorted[sorted.length - 1] ?? med) - (sorted[0] ?? med);
              return {
                ok: true,
                totalArmMetres: med,
                upperArmMetres: Math.round(med * 500) / 1000,
                lowerArmMetres: Math.round(med * 500) / 1000,
                shouldersWidthMetres: 0.36,
                shouldersMeasured: false,
                ratioMeasured: false,
                currentUpperMetres: 0.26,
                currentLowerMetres: 0.26,
                currentShouldersWidthMetres: 0.36,
                spreadMetres: spread,
                spreadWarning: spread > 0.015,
                samples: sorted.length,
              };
            }
            const hasForward = Boolean(input.forward && input.forward.length > 0);
            const hasBent = Boolean(input.bent && input.bent.length > 0);
            const shouldersWidthMetres = hasForward ? 0.42 : 0.36;
            const totalArmMetres = hasForward ? 0.57 : 0.60;
            const upperArmMetres = hasBent ? 0.30 : Math.round(totalArmMetres * 500) / 1000;
            const lowerArmMetres = Math.round((totalArmMetres - upperArmMetres) * 1000) / 1000;
            return {
              ok: true,
              totalArmMetres,
              upperArmMetres,
              lowerArmMetres,
              shouldersWidthMetres,
              shouldersMeasured: hasForward,
              shouldersClamped: false,
              ratioMeasured: hasBent,
              ratioClamped: false,
              currentUpperMetres: 0.26,
              currentLowerMetres: 0.26,
              currentShouldersWidthMetres: 0.36,
              spreadMetres: 0.002,
              spreadWarning: false,
              samples: input.tpose.length + (input.forward?.length ?? 0) + (input.bent?.length ?? 0),
            };
          }}
          onChangeProportions={handleChangeProportions}
          fullResetDelayMs={() => delayMs()}
        />
        <If when={scaledMode() !== "standalone"}>
          <Text>{canContinue()() ? "Can continue" : "Measuring"}</Text>
        </If>
      </If>
    </View>
  );
}

mount(() => (
  <Window id="main" title="AssignmentAndArmsFixture">
    <AssignmentAndArmsFixture />
  </Window>
));
