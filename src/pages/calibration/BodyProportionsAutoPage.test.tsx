import { expect, open, test } from "nsh/test";
import type { EngineStore } from "../../store";
import { createLiveProportionsAdapter, parseUserProportionsSnapshot } from "./liveProportions";

function mockProportionsStore(epochValue = 7): Pick<EngineStore, "profileEpoch"> {
  return {
    profileEpoch: () => epochValue,
  };
}

function makeRawAutoBone(phase: "idle" | "recording" | "processing" | "ready" | "failed", step = 0) {
  return {
    availability: "available",
    phase,
    jobId: phase === "idle" ? null : 11,
    epoch: phase === "idle" ? null : 7,
    readiness: {
      workerAvailable: true,
      hasHeadPosition: true,
      hasHeadRotation: true,
      hasTorso: true,
      hasLegs: true,
      busyOtherCalibration: false,
      paused: false,
      isReady: true,
    },
    recording: phase === "recording"
      ? {
          subPhase: "moving",
          elapsedSecs: 6.0,
          totalSecs: 20.0,
          progressRatio: 0.3,
          usableFrames: 250,
          hmdExcursionMetres: 0.22,
          kneeExcursionDeg: 28,
          canFinishEarly: true,
          preserveUserHeight: true,
        }
      : null,
    processing: phase === "processing"
      ? { step, totalSteps: 25, slideRmsMetres: 0.015 }
      : null,
    result: phase === "ready"
      ? {
          updatedEyeHeightMetres: null,
          updatedStandingHeightMetres: null,
          heightEstimationFallback: true,
          ankleSlideRmsBeforeMetres: 0.044,
          ankleSlideRmsAfterMetres: 0.011,
          ankleSlideP90AfterMetres: 0.016,
          fkSlideRmsBeforeMetres: 0.046,
          fkSlideRmsAfterMetres: 0.012,
          inlierRatioLeft: 0.95,
          inlierRatioRight: 0.94,
          usableFrames: 640,
          totalFrames: 700,
          spineBandCount: 3,
          estimates: [
            { bone: "NECK", previousMetres: 0.10, estimatedMetres: 0.11, deltaMetres: 0.01, support: "dataDriven" },
          ],
        }
      : null,
    failure: phase === "failed" ? "FkRegression" : null,
  };
}

test("createLiveProportionsAdapter parses autobone snapshots, preserves reference equality, and forwards actions", async () => {
  const calls: string[] = [];
  let currentPhase: "idle" | "recording" | "processing" | "ready" | "failed" = "idle";
  let currentStep = 0;

  const buildPayload = () => ({
    eyeHeightMetres: 1.59,
    standingHeightMetres: 1.70,
    customProportions: false,
    measurements: [{ bone: "NECK", metres: 0.10, minMetres: 0.02, maxMetres: 0.30 }],
    heightCalibration: { status: "None" },
    stepMounting: { status: "None" },
    autobone: makeRawAutoBone(currentPhase, currentStep),
  });

  const parsed = parseUserProportionsSnapshot(buildPayload());
  expect(parsed?.autobone?.phase).toBe("idle");
  expect(parsed?.autobone?.readiness.isReady).toBe(true);

  const handle = createLiveProportionsAdapter({
    store: mockProportionsStore(7),
    getUserProportions: buildPayload,
    setUserHeight: async () => buildPayload(),
    setBoneProportions: async () => buildPayload(),
    cancelHeightCalibration: async () => buildPayload(),
    cancelStepMounting: async () => buildPayload(),
    startAutoBoneRecording: async (preserveUserHeight, epoch) => {
      calls.push(`start:${preserveUserHeight}:${epoch}`);
      currentPhase = "recording";
      return buildPayload();
    },
    finishAutoBoneRecording: async (jobId) => {
      calls.push(`finish:${jobId}`);
      currentPhase = "processing";
      currentStep = 5;
      return buildPayload();
    },
    cancelAutoBone: async (jobId) => {
      calls.push(`cancel:${jobId}`);
      currentPhase = "idle";
      return buildPayload();
    },
    applyAutoBone: async (jobId, epoch) => {
      calls.push(`apply:${jobId}:${epoch}`);
      currentPhase = "idle";
      return buildPayload();
    },
  });

  handle.refresh();
  const ab1 = handle.autobone();
  handle.refresh();
  expect(handle.autobone()).toBe(ab1);

  await handle.onStartAutoBone({ preserveUserHeight: false, epoch: 7 });
  expect(handle.autobone()?.phase).toBe("recording");
  await handle.onFinishAutoBone(11);
  expect(handle.autobone()?.phase).toBe("processing");
  expect(handle.autobone()?.processing?.step).toBe(5);
  await handle.onCancelAutoBone(11);
  expect(handle.autobone()?.phase).toBe("idle");
  currentPhase = "ready";
  handle.refresh();
  expect(handle.autobone()?.result?.heightEstimationFallback).toBe(true);
  await handle.onApplyAutoBone({ jobId: 11, epoch: 7 });
  expect(handle.autobone()?.phase).toBe("idle");

  await expect(handle.onApplyAutoBone({ jobId: 11, epoch: 6 })).rejects.toThrow("The active profile changed.");
  expect(calls).toEqual(["start:false:7", "finish:11", "cancel:11", "apply:11:7"]);
  handle.dispose();
});

test("BodyProportionsAutoPage drives idle, recording, processing, ready, apply, and failed states", async () => {
  const app = await open("../../test/fixtures/autoboneFlow.tsx", {
    width: 960,
    height: 820,
    platform: "linux",
  });

  await app.waitFor("id:autobone-start");
  expect(app.texts().some((text) => text.includes("173.0"))).toBe(true);
  await app.press("id:ab-set-missing");
  await app.waitFor("id:autobone-assign");
  expect(app.accessibility("id:autobone-start")?.disabled).toBe(true);
  await app.press("id:ab-set-idle");
  await app.press("id:autobone-full-reset");
  expect(app.accessibility("id:autobone-start")?.disabled).toBe(true);
  await app.press("id:autobone-full-reset");
  expect(app.accessibility("id:autobone-start")?.disabled).toBe(false);
  await app.press("id:autobone-preserve-height");
  await app.press("id:autobone-start");
  await app.waitFor("id:autobone-finish");
  expect(app.accessibility("id:ab-log-probe")?.name).toBe("start:false:5");

  await app.waitFor("text:calibration-autobone-recording-phase-startNeutral");
  await app.press("id:ab-set-knees");
  await app.waitFor("text:calibration-autobone-recording-knees");
  await app.press("id:ab-set-lower");
  await app.waitFor("text:calibration-autobone-recording-lower");
  await app.press("id:ab-set-lean");
  await app.waitFor("text:calibration-autobone-recording-phase-moving");
  await app.press("id:ab-set-return");
  await app.waitFor("text:calibration-autobone-recording-return");
  expect(app.accessibility("id:autobone-finish")?.disabled).toBe(true);
  await app.press("id:ab-set-early");
  await app.wait(60);
  expect(app.accessibility("id:autobone-finish")?.disabled).toBe(false);
  await app.press("id:autobone-finish");
  await app.waitFor("id:autobone-cancel");
  expect(app.accessibility("id:ab-log-probe")?.name).toBe("finish:42");

  // Transition to Ready -> apply -> Applied feedback.
  await app.press("id:ab-set-ready");
  await app.waitFor("id:autobone-apply");
  await app.waitFor("text:calibration-autobone-review-weak");
  expect(app.accessibility("id:ab-log-probe")?.name).toBe("finish:42");
  await app.press("id:autobone-apply");
  await app.waitFor("id:autobone-start");
  expect(app.accessibility("id:ab-log-probe")?.name).toBe("apply:42:5");

  // Failed state -> Dismiss back to Idle.
  await app.press("id:ab-set-failed");
  await app.waitFor("id:autobone-dismiss");
  await app.press("id:autobone-dismiss");
  await app.waitFor("id:autobone-start");
  expect(app.accessibility("id:ab-log-probe")?.name).toBe("cancel:42");
});
