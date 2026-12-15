import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { BodyProportionsAutoPage } from "../../pages/calibration/BodyProportionsAutoPage";
import type { AutoBoneRecordingProgress, AutoBoneState } from "../../pages/calibration/liveProportions";
import { createRouter, type EngineStore } from "../../store";
import { Button } from "../../ui";

function fixtureStore(): EngineStore {
  return {
    applyDelta: () => {},
    tracker: () => undefined,
    trackerKeys: () => [],
    trackersByKey: () => new Map(),
    dongles: () => [],
    activeSettingsProfile: () => "default",
    activeUserProfile: () => "default",
    profileEpoch: () => 5,
    checklistBits: () => 0,
    acceptedRevision: () => 1,
    appliedRevision: () => 1,
    durableRevision: () => 1,
    revisions: () => ({ accepted: 1, applied: 1, durable: 1 }),
    trackingPaused: () => false,
    bvhRecording: () => false,
    themeId: () => "dango-dark",
    locale: () => "en",
    fastMode: () => false,
    availableLocales: () => ["en", "zh-Hans"],
    setThemeId: () => {},
    setLocale: () => {},
    setFastMode: () => {},
    t: (key, args) => {
      if (!args) return key;
      const pairs = Object.entries(args).map(([k, v]) => `${k}=${v}`).join(",");
      return `${key}:${pairs}`;
    },
    tRich: (key) => [{ kind: "Text", text: key }],
    requestReset: async () => ({ kind: "Applied", acceptedRev: 1 }),
    calibrateGlove: async () => { throw new Error("Unexpected glove calibration"); },
    assignTracker: async () => ({ kind: "Applied", acceptedRev: 1 }),
    swapTrackerAssignments: async () => { throw new Error("Unexpected assignment swap"); },
    setPauseTracking: async () => ({ kind: "Applied", acceptedRev: 1 }),
    switchSettingsProfile: async () => ({ kind: "Applied", acceptedRev: 1 }),
    switchUserProfile: async () => ({ kind: "Applied", acceptedRev: 1 }),
    toggleBvhRecording: async () => ({ kind: "Applied", acceptedRev: 1 }),
    startHeightCalibration: async () => ({ kind: "Applied", acceptedRev: 1 }),
    recenterMocap: async () => ({ kind: "Applied", acceptedRev: 1 }),
    dispose: () => {},
  };
}

const readyFlags = {
  workerAvailable: true,
  hasHeadPosition: true,
  hasHeadRotation: true,
  hasTorso: true,
  hasLegs: true,
  busyOtherCalibration: false,
  paused: false,
  isReady: true,
};

function makeState(phase: AutoBoneState["phase"], opts?: { recording?: Partial<AutoBoneRecordingProgress>; failure?: AutoBoneState["failure"] }): AutoBoneState {
  const elapsedSecs = opts?.recording?.elapsedSecs ?? 1;
  return {
    availability: "available",
    phase,
    jobId: phase === "idle" ? null : 42,
    epoch: phase === "idle" ? null : 5,
    readiness: readyFlags,
    recording: phase === "recording"
      ? {
          subPhase: elapsedSecs < 2 ? "startNeutral" : "moving",
          elapsedSecs,
          totalSecs: 20,
          progressRatio: elapsedSecs / 20,
          usableFrames: elapsedSecs * 40,
          hmdExcursionMetres: 0.01,
          kneeExcursionDeg: 2,
          canFinishEarly: false,
          preserveUserHeight: false,
          ...opts?.recording,
        }
      : null,
    processing: phase === "processing"
      ? { step: 12, totalSteps: 25, slideRmsMetres: 0.014 }
      : null,
    result: phase === "ready"
      ? {
          updatedEyeHeightMetres: null,
          updatedStandingHeightMetres: null,
          heightEstimationFallback: false,
          ankleSlideRmsBeforeMetres: 0.045,
          ankleSlideRmsAfterMetres: 0.012,
          ankleSlideP90AfterMetres: 0.018,
          fkSlideRmsBeforeMetres: 0.048,
          fkSlideRmsAfterMetres: 0.013,
          inlierRatioLeft: 0.96,
          inlierRatioRight: 0.95,
          usableFrames: 700,
          totalFrames: 740,
          spineBandCount: 3,
          estimates: [
            { bone: "NECK", previousMetres: 0.10, estimatedMetres: 0.11, deltaMetres: 0.01, support: "bandCoupled" },
            { bone: "UPPER_LEG", previousMetres: 0.40, estimatedMetres: 0.42, deltaMetres: 0.02, support: "dataDriven" },
            { bone: "LOWER_LEG", previousMetres: 0.50, estimatedMetres: 0.48, deltaMetres: -0.02, support: "clamped" },
          ],
        }
      : null,
    failure: phase === "failed" ? (opts?.failure ?? "InsufficientMovement") : null,
  };
}

function AutoBoneFlowFixture() {
  const store = fixtureStore();
  const router = createRouter("/onboarding/body-proportions/auto");
  const state = signal<AutoBoneState>(makeState("idle"));
  const lastLog = signal("none");

  return (
    <View class="flex-1 gap-2 p-2">
      <View class="flex-row flex-wrap gap-1.5">
        <Button testID="ab-set-missing" label="missing" onPress={() => state.set({
          ...makeState("idle"), readiness: { ...readyFlags, hasLegs: false, isReady: false },
        })} />
        <Button testID="ab-set-idle" label="idle" onPress={() => state.set(makeState("idle"))} />
        <Button testID="ab-set-ready" label="ready" onPress={() => state.set(makeState("ready"))} />
        <Button testID="ab-set-failed" label="failed" onPress={() => state.set(makeState("failed", { failure: "HmdTrackingUnstable" }))} />
        <Button testID="ab-set-knees" label="knees" onPress={() => state.set(makeState("recording", { recording: { elapsedSecs: 3 } }))} />
        <Button testID="ab-set-lower" label="lower" onPress={() => state.set(makeState("recording", { recording: { elapsedSecs: 5, kneeExcursionDeg: 25 } }))} />
        <Button testID="ab-set-lean" label="lean" onPress={() => state.set(makeState("recording", { recording: { elapsedSecs: 8, kneeExcursionDeg: 32, hmdExcursionMetres: 0.23 } }))} />
        <Button testID="ab-set-return" label="return" onPress={() => state.set(makeState("recording", { recording: { elapsedSecs: 16, kneeExcursionDeg: 32, hmdExcursionMetres: 0.23 } }))} />
        <Button testID="ab-set-early" label="early" onPress={() => state.set(makeState("recording", { recording: { elapsedSecs: 17, kneeExcursionDeg: 32, hmdExcursionMetres: 0.23, canFinishEarly: true } }))} />
      </View>
      <View testID="ab-last-action" class="min-h-0 flex-1">
        <BodyProportionsAutoPage
          store={store}
          router={router}
          autobone={state()}
          heightMetres={1.73}
          onStartAutoBone={async ({ preserveUserHeight, epoch }) => {
            lastLog.set(`start:${preserveUserHeight}:${epoch}`);
            state.set(makeState("recording"));
          }}
          onFinishAutoBone={async (jobId) => {
            lastLog.set(`finish:${jobId}`);
            state.set(makeState("processing"));
          }}
          onCancelAutoBone={async (jobId) => {
            lastLog.set(`cancel:${jobId}`);
            state.set(makeState("idle"));
          }}
          onApplyAutoBone={async ({ jobId, epoch }) => {
            lastLog.set(`apply:${jobId}:${epoch}`);
            state.set(makeState("idle"));
          }}
        />
      </View>
      <Button testID="ab-log-probe" label={lastLog()} onPress={() => {}} />
    </View>
  );
}

mount(() => (
  <Window id="main" title="AutoBoneFlowFixture">
    <AutoBoneFlowFixture />
  </Window>
));
