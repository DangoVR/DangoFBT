import { expect, open, test } from "nsh/test";
import type { EngineStore } from "../../store";
import { createLiveProportionsAdapter, parseUserProportionsSnapshot } from "./liveProportions";

function mockProportionsStore(epochValue = 7): Pick<EngineStore, "profileEpoch"> {
  return {
    profileEpoch: () => epochValue,
  };
}

function makeRawAutoBone(phase: "idle" | "recording" | "processing" | "ready" | "failed", step = 0, contactUncertain = false) {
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
          cue: "left",
          cueSeconds: 6,
          elapsedSecs: 12.0,
          totalSecs: 40.0,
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
          heightEstimationFallback: true,
          contactUncertain,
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

test("AutoBone rejects missing or invalid recording cues instead of guessing a movement", () => {
  const raw = makeRawAutoBone("recording");
  for (const fields of [{ cue: undefined }, { cue: "moving" }, { cueSeconds: undefined }, { cueSeconds: 1.5 }, { cueSeconds: -1 }]) {
    const autobone = { ...raw, recording: { ...raw.recording, ...fields } };
    expect(parseUserProportionsSnapshot({ autobone })?.autobone).toBeNull();
  }
});

test("createLiveProportionsAdapter parses autobone snapshots, preserves reference equality, and forwards actions", async () => {
  const calls: string[] = [];
  let currentPhase: "idle" | "recording" | "processing" | "ready" | "failed" = "idle";
  let currentStep = 0;
  let contactUncertain = false;
  const recording = makeRawAutoBone("recording").recording!;

  const buildPayload = () => ({
    eyeHeightMetres: 1.59,
    standingHeightMetres: 1.70,
    skeletonStandingHeightMetres: 1.73,
    customProportions: true,
    measurements: [{ bone: "NECK", metres: 0.10, minMetres: 0.02, maxMetres: 0.30 }],
    heightCalibration: { status: "None" },
    stepMounting: { status: "None" },
    autobone: { ...makeRawAutoBone(currentPhase, currentStep, contactUncertain), recording: currentPhase === "recording" ? recording : null },
  });

  const parsed = parseUserProportionsSnapshot(buildPayload());
  expect(parsed?.skeletonStandingHeightMetres).toBe(1.73);
  expect(parsed?.standingHeightMetres).toBe(1.70);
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
  expect(handle.autobone()?.recording?.cue).toBe("left");
  expect(handle.autobone()?.recording?.cueSeconds).toBe(6);
  recording.cueSeconds = 5;
  handle.refresh();
  expect(handle.autobone()?.recording?.cueSeconds).toBe(5);
  recording.cue = "right";
  handle.refresh();
  expect(handle.autobone()?.recording?.cue).toBe("right");
  await handle.onFinishAutoBone(11);
  expect(handle.autobone()?.phase).toBe("processing");
  expect(handle.autobone()?.processing?.step).toBe(5);
  await handle.onCancelAutoBone(11);
  expect(handle.autobone()?.phase).toBe("idle");
  currentPhase = "ready";
  handle.refresh();
  expect(handle.autobone()?.result?.heightEstimationFallback).toBe(true);
  expect(handle.autobone()?.result?.contactUncertain).toBe(false);
  contactUncertain = true;
  handle.refresh();
  expect(handle.autobone()?.result?.contactUncertain).toBe(true);
  await handle.onApplyAutoBone({ jobId: 11, epoch: 7 });
  expect(handle.autobone()?.phase).toBe("idle");

  await expect(handle.onApplyAutoBone({ jobId: 11, epoch: 6 })).rejects.toThrow("The active profile changed.");
  expect(calls).toEqual(["start:false:7", "finish:11", "cancel:11", "apply:11:7"]);
  handle.dispose();
});

test("Uncertain foot contact keeps the preview available for apply, discard or redo", async () => {
  const app = await open("../../test/fixtures/autoboneFlow.tsx", {
    width: 960,
    height: 820,
    platform: "linux",
    reducedMotion: true,
  });

  await app.press("id:ab-set-uncertain");
  await app.waitFor("text:calibration-autobone-review-contact");
  await app.waitFor("text:calibration-autobone-metric-fk_slide-value:beforeCm=4.8,afterCm=1.3");
  await app.waitFor("text:calibration-autobone-metric-ankle_shift-value:beforeCm=4.5,afterCm=1.2,p90Cm=1.8");
  expect(app.accessibility("id:ab-log-probe")?.name).toBe("none");
  await app.press("id:ab-set-ready");
  await app.waitFor("text:calibration-autobone-review-subtitle");
  expect(app.shows("id:autobone-review-contact")).toBe(false);

  await app.press("id:ab-set-uncertain");
  await app.press("id:autobone-discard");
  await app.waitFor("id:autobone-start");
  expect(app.accessibility("id:ab-log-probe")?.name).toBe("cancel:42");

  await app.press("id:ab-set-uncertain");
  await app.press("id:autobone-redo");
  await app.waitFor("id:autobone-finish");
  expect(app.accessibility("id:ab-log-probe")?.name).toBe("start:true:5");

  await app.press("id:ab-set-uncertain");
  await app.waitFor("id:autobone-review-contact");
  expect(app.accessibility("id:ab-log-probe")?.name).toBe("start:true:5");
  await app.press("id:autobone-apply");
  await app.waitFor("text:calibration-autobone-applied");
  expect(app.accessibility("id:ab-log-probe")?.name).toBe("apply:42:5");
});

test("BodyProportionsAutoPage drives idle, recording, processing, ready, apply, and failed states", async () => {
  const app = await open("../../test/fixtures/autoboneFlow.tsx", {
    width: 960,
    height: 820,
    platform: "linux",
    reducedMotion: true,
  });

  await app.waitFor("id:autobone-start");
  expect(app.shows("id:autobone-beta-badge")).toBe(true);
  expect(app.shows("id:autobone-beta-notice")).toBe(true);
  expect(app.layout("id:autobone-beta-badge")!.clipped).toBe(false);
  expect(app.layout("id:autobone-beta-notice")!.clipped).toBe(false);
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
  await app.waitFor("id:motion-guide-keyframes-Stand");
  await app.waitFor("text:calibration-autobone-cue-timer:seconds=3");
  expect(app.accessibility("id:autobone-finish")?.disabled).toBe(true);
  for (const [cue, motion, seconds] of [
    ["knees", "Bend", 8],
    ["left", "ReachLeft", 6],
    ["right", "ReachRight", 5],
    ["lower", "Bend", 8],
    ["repeat", "Bend", 4],
    ["return", "Stand", 4],
  ]) {
    await app.press(`id:ab-set-${cue}`);
    await app.waitFor(`text:calibration-autobone-recording-${cue}`);
    await app.waitFor(`text:calibration-autobone-cue-timer:seconds=${seconds}`);
    await app.waitFor(`id:motion-guide-keyframes-${motion}`);
  }
  await app.waitFor("text:calibration-autobone-recording-timer:elapsed=32.0,total=40");
  expect(app.accessibility("id:autobone-finish")?.disabled).toBe(false);
  await app.press("id:autobone-finish");
  await app.waitFor("text:calibration-autobone-recording-phase-endNeutral");
  await app.waitFor("text:calibration-autobone-recording-timer:elapsed=32.0,total=36");
  expect(app.accessibility("id:autobone-finish")?.disabled).toBe(true);
  await app.press("id:ab-set-processing");
  await app.waitFor("text:calibration-autobone-processing-title");
  expect(app.accessibility("id:ab-log-probe")?.name).toBe("finish:42");

  // Transition to Ready -> summary rows show floor-relative Hip/Knee heights (including FOOT_DISTANCE=7cm), 9-bone table collapsed -> expand details -> apply -> Applied feedback.
  await app.press("id:ab-set-ready");
  await app.waitFor("id:autobone-apply");
  await app.waitFor("id:autobone-summary-rows");
  expect(app.shows("text:calibration-autobone-summary-hip")).toBe(true);
  expect(app.shows("text:calibration-autobone-summary-knee")).toBe(true);
  expect(app.shows("text:calibration-autobone-estimate-delta:prevCm=97.0,nextCm=97.0,deltaCm=0.0")).toBe(true);
  expect(app.shows("text:calibration-autobone-estimate-delta:prevCm=57.0,nextCm=55.0,deltaCm=-2.0")).toBe(true);
  expect(app.shows("id:autobone-bone-details")).toBe(false);
  await app.press("label:calibration-autobone-review-details:count=3");
  await app.waitFor("id:autobone-bone-details");
  await app.waitFor("text:calibration-autobone-review-weak");
  expect(app.accessibility("id:ab-log-probe")?.name).toBe("finish:42");
  await app.press("id:autobone-apply");
  await app.waitFor("id:autobone-start");
  expect(app.accessibility("id:ab-log-probe")?.name).toBe("apply:42:5");

  await app.waitFor("text:calibration-autobone-applied");
  await app.press("id:ab-set-failed");
  await app.waitFor("text:calibration-autobone-failure-InsufficientMovement");
  expect(app.shows("text:calibration-autobone-applied")).toBe(false);
  await app.press("id:autobone-retry");
  await app.waitFor("text:calibration-autobone-recording-phase-startNeutral");
  expect(app.accessibility("id:ab-log-probe")?.name).toBe("start:false:5");
  await app.press("id:ab-set-lost");
  await app.waitFor("text:calibration-autobone-failure-HmdTrackingUnstable");
  expect(app.accessibility("id:autobone-retry")?.disabled).toBe(true);
  await app.press("id:autobone-dismiss");
  await app.waitFor("id:autobone-start");
  expect(app.accessibility("id:ab-log-probe")?.name).toBe("cancel:42");
});

test("BodyProportionsAutoPage gates AutoBone behind Developer Mode when developerMode is false", async () => {
  const app = await open("../../test/fixtures/autoboneFlow.tsx", {
    width: 960,
    height: 820,
    platform: "linux",
    reducedMotion: true,
    host: { params: { developerMode: false } },
  });

  await app.waitFor("id:autobone-dev-only-gate");
  expect(app.shows("id:autobone-start")).toBe(false);
  await app.press("id:autobone-dev-open-settings");
  expect(app.accessibility("id:ab-route-probe")?.name).toBe("/settings/advanced");
  await app.press("id:autobone-dev-back-scaled");
  expect(app.accessibility("id:ab-route-probe")?.name).toBe("/onboarding/body-proportions/scaled");
});
