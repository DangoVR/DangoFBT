import { expect, open, test } from "nsh/test";
import { createLiveProportionsAdapter } from "./liveProportions";
import type { StepMountingState } from "./StepMountingPage";

const fixture = "../../test/fixtures/stepMounting.tsx";

test("Pose readiness follows full reset expiry independently of positional head tracking", () => {
  let mountingAvailable = false;
  let availability = "NeedsPositionalHead";
  const live = createLiveProportionsAdapter({
    store: { profileEpoch: () => 1 },
    getUserProportions: () => ({ mountingAvailable, stepMounting: { status: "None", availability } }),
    setUserHeight: () => null,
    setBoneProportions: () => null,
    cancelHeightCalibration: () => null,
    cancelStepMounting: () => null,
  });
  live.refresh();
  expect(live.poseAvailability()).toBe("NeedsFullReset");
  mountingAvailable = true;
  live.refresh();
  expect(live.poseAvailability()).toBe("Available");
  expect(live.stepMounting()?.availability).toBe("NeedsPositionalHead");
  mountingAvailable = false;
  live.refresh();
  expect(live.poseAvailability()).toBe("NeedsFullReset");
  availability = "NoTrackers";
  live.refresh();
  expect(live.poseAvailability()).toBe("NoTrackers");
  live.dispose();
});

test("Step progress refreshes the next motion and pending body parts without a phase change", () => {
  let step: StepMountingState = { algorithm: "Enhanced", status: "NeedMoreMovement", attemptId: 4, motion: "Bend", needsFullReset: false,
    availability: "Available", bones: [{ bone: "LeftUpperLeg", issue: "Ready" }, { bone: "LeftFoot", issue: "Weak" }] };
  const live = createLiveProportionsAdapter({
    store: { profileEpoch: () => 1 },
    getUserProportions: () => ({ stepMounting: step, measurements: [] }),
    setUserHeight: () => null,
    setBoneProportions: () => null,
    cancelHeightCalibration: () => null,
    cancelStepMounting: () => null,
  });
  live.refresh();
  const first = live.stepMounting();
  live.refresh();
  expect(live.stepMounting()).toBe(first);
  step = { ...step, retry: 1 };
  live.refresh();
  expect(live.stepMounting()?.retry).toBe(1);
  for (const prepareSeconds of [2, 1, 0]) {
    step = { ...step, prepareSeconds };
    live.refresh();
    expect(live.stepMounting()?.prepareSeconds).toBe(prepareSeconds);
    expect(live.stepMounting()?.bones).toEqual(step.bones);
  }
  step = { ...step, retry: 0 };
  live.refresh();
  expect(live.stepMounting()?.retry).toBe(0);
  step = { ...step, motion: "Heels", bones: [{ bone: "LeftUpperLeg", issue: "Ready" }, { bone: "LeftFoot", issue: "Gap" }] };
  live.refresh();
  expect(live.stepMounting()?.motion).toBe("Heels");
  expect(live.stepMounting()?.bones).toEqual(step.bones);
  step = { ...step, status: "Partial", bones: [{ bone: "LeftUpperLeg", issue: "Applied" }, { bone: "LeftFoot", issue: "Gap" }] };
  live.refresh();
  expect(live.stepMounting()?.status).toBe("Partial");
  expect(live.stepMounting()?.bones?.[0].issue).toBe("Applied");
  step = { ...step, bones: [{ bone: "LeftUpperLeg", issue: "Applied", mountingYawDeg: 0 }, { bone: "LeftFoot", issue: "Gap", mountingYawDeg: 66 }] };
  live.refresh();
  expect(live.stepMounting()?.bones?.[0].mountingYawDeg).toBe(0);
  expect(live.stepMounting()?.bones?.[1].mountingYawDeg).toBeUndefined();
  step = { ...step, swap: "Suggested", reversed: ["LeftUpperLeg", "RightUpperLeg"],
    bones: [{ bone: "LeftUpperLeg", issue: "Applied" }, { bone: "RightUpperLeg", issue: "Applied" }] };
  live.refresh();
  expect(live.stepMounting()?.reversed).toEqual(["LeftUpperLeg", "RightUpperLeg"]);
  step = { ...step, swap: "Armed" };
  live.refresh();
  expect(live.stepMounting()?.swap).toBe("Armed");
  step = { ...step, status: "None", needsFullReset: true, availability: "NeedsFullReset" };
  live.refresh();
  expect(live.stepMounting()?.needsFullReset).toBe(true);
  expect(live.stepMounting()?.availability).toBe("NeedsFullReset");
  live.dispose();
});

test("Quick cues follow actual readiness and failure, not polling or old results", () => {
  const cues: string[] = [];
  let step: StepMountingState = { algorithm: "Quick", attemptId: 4, status: "ErrorTimeout" };
  const live = createLiveProportionsAdapter({
    store: { profileEpoch: () => 1 },
    getUserProportions: () => ({ stepMounting: step, measurements: [] }),
    onQuickStepCue: (cue) => cues.push(cue),
    setUserHeight: () => null,
    setBoneProportions: () => null,
    cancelHeightCalibration: () => null,
    cancelStepMounting: () => null,
  });
  function update(patch: Partial<StepMountingState>) {
    step = { ...step, ...patch };
    live.refresh();
  }
  live.refresh();
  update({ status: "WaitingForMovement", motion: "Stand", attemptId: 5 });
  expect(cues).toEqual([]);
  update({ motion: "Step" });
  update({ needsFullReset: false });
  update({ status: "Recording" });
  update({ status: "ErrorHeadTracking" });
  update({ needsFullReset: true });
  expect(cues).toEqual(["ready", "failed"]);
  update({ attemptId: 6, status: "WaitingForMovement", motion: "Step", algorithm: "Quick" });
  update({ status: "Partial", bones: [
    { bone: "Hip", issue: "Applied", mountingYawDeg: 0 },
    { bone: "LeftLowerLeg", issue: "AppliedEstimate", mountingYawDeg: -82.5 },
    { bone: "LeftFoot", issue: "Missing" },
  ] });
  expect(live.stepMounting()?.bones).toEqual(step.bones);
  update({ attemptId: 7, status: "WaitingForMovement", algorithm: "Enhanced" });
  update({ status: "ErrorTimeout" });
  expect(cues).toEqual(["ready", "failed", "ready"]);
  live.dispose();
});

test("Quick counts estimated angles and leaves only missing data unchanged after an external reset", async () => {
  const app = await open(fixture, { width: 800, height: 720, platform: "linux", host: {} });
  await app.host.send("surface", "modal");
  const run = { algorithm: "Quick", attemptId: 2, motion: "Stand", status: "WaitingForMovement" };
  await app.host.send("state", run);
  await app.waitFor("Stand upright and hold still");
  await app.host.send("state", { ...run, status: "Partial", motion: "Step", bones: [
    { bone: "Hip", issue: "Applied" },
    { bone: "LeftLowerLeg", issue: "AppliedEstimate", mountingYawDeg: -82.5 },
    { bone: "LeftFoot", issue: "Missing" },
  ] });
  await app.waitFor("id:step-quick-advice");
  expect(app.shows("id:step-mounting-shin-next-run")).toBe(false);
  expect(app.shows("id:step-mounting-verification")).toBe(false);
  expect(app.shows("id:step-motion-guide")).toBe(false);
  expect(app.shows("Mounting applied to 2 of 3 body parts. The others are unchanged.")).toBe(true);
  expect(app.shows("Applied (estimate)")).toBe(true);
  expect(app.shows("Mounting -82.5 deg")).toBe(true);
  expect(app.shows("Back 0° · left +90° · right −90° · front ±180°")).toBe(true);
  expect(app.shows("Unchanged; no recent tracker samples")).toBe(true);
});

test("Quick lets the wearer retry immediately or opt into a repeated pair swap and undo it", async () => {
  const app = await open(fixture, { width: 560, height: 720, platform: "linux", host: {} });
  await app.host.send("surface", "modal");
  await app.host.send("state", { algorithm: "Quick", status: "Recording", attemptId: 3, motion: "Step" });
  const reversed = ["LeftLowerLeg", "RightLowerLeg"];
  const result = { algorithm: "Quick", status: "Done", attemptId: 3, motion: "Step",
    bones: reversed.map((bone) => ({ bone, issue: "AppliedEstimate" })) };
  await app.host.send("state", result);
  await app.waitFor("Try again");
  expect(app.shows("id:step-side-check")).toBe(false);
  await app.host.send("state", { ...result, reversed, swap: "Suggested" });
  await app.waitFor("Right moved first. If you led with your left foot, check these assignments.");
  await app.press("Swap if repeated on the next step");
  await app.waitFor("Cancel automatic swap");
  await app.press("Cancel automatic swap");
  await app.press("Swap if repeated on the next step");
  await app.press("Try again");
  await app.waitFor("Stand upright and hold still");
  expect(app.shows("id:step-side-check")).toBe(false);
  await app.host.send("state", { ...result, attemptId: 4, status: "Partial", swap: "Swapped",
    needsFullReset: true, reversed, bones: reversed.map((bone) => ({ bone, issue: "Unavailable" })) });
  await app.waitFor("Left and right swapped. Do a full reset and calibrate again.");
  expect(app.shows("Try again")).toBe(false);
  expect(app.shows("id:step-quick-advice")).toBe(false);
  await app.press("Undo swap");
  expect(app.shows("id:step-side-check")).toBe(false);
});

test("Quick retry accepts a new result between polls without reopening a dismissed result", async () => {
  const app = await open(fixture, { width: 800, height: 720, platform: "linux", host: {} });
  await app.host.send("surface", "modal");
  const run = { algorithm: "Quick", attemptId: 3, motion: "Step" };
  await app.host.send("state", { ...run, status: "Recording" });
  await app.host.send("state", { ...run, status: "ErrorTimeout" });
  await app.waitFor("Try again");
  await app.host.send("holdStart", true);
  await app.press("Try again");
  const result = { ...run, attemptId: 4, status: "Done", bones: [{ bone: "Hip", issue: "Applied" }] };
  await app.host.send("state", result);
  await app.waitFor("Mounting applied to 1 of 1 body parts.");
  await app.press("Close");
  await app.host.send("state", result);
  expect(app.shows("id:step-mounting-actions")).toBe(false);
});

test("Step page follows automatic supplementary motions and reports actual partial application", async () => {
  const app = await open(fixture, { width: 800, height: 720, platform: "linux", host: {} });
  await app.waitFor("id:start-step-mounting");
  await app.press("id:start-step-mounting");
  await app.waitFor("Stand upright and hold still");
  await app.host.send("state", { algorithm: "Enhanced", status: "NeedMoreMovement", attemptId: 1, motion: "Bend", bones: [
    { bone: "LeftUpperLeg", issue: "Ready" }, { bone: "RightUpperLeg", issue: "Weak" },
  ] });
  await app.waitFor("Make a shallow knee bend");
  expect(app.shows("Ready; kept for this run")).toBe(true);
  expect(app.shows("Try again")).toBe(false);
  expect(app.shows("id:start-step-mounting")).toBe(false);
  const heels = { algorithm: "Enhanced", status: "NeedMoreMovement", attemptId: 1, motion: "Heels", bones: [
    { bone: "LeftUpperLeg", issue: "Ready" }, { bone: "LeftFoot", issue: "Gap" },
  ] };
  await app.host.send("state", { ...heels, prepareSeconds: 2 });
  await app.waitFor("Next movement");
  expect(app.shows("Lift and lower your heels")).toBe(true);
  expect(app.shows("Hold still. Start in 2 s")).toBe(true);
  expect(app.shows("id:step-motion-guide")).toBe(false);
  expect(app.shows("Ready; kept for this run")).toBe(true);
  await app.host.send("state", { ...heels, prepareSeconds: 0 });
  await app.waitFor("Start now");
  expect(app.shows("id:motion-guide-playback-Heels")).toBe(true);
  expect(app.shows("Too few continuous samples")).toBe(true);
  await app.host.send("state", { algorithm: "Enhanced", status: "Partial", attemptId: 1, bones: [
    { bone: "LeftUpperLeg", issue: "Applied" }, { bone: "LeftFoot", issue: "Gap" },
  ] });
  await app.waitFor("Mounting applied to 1 of 2 body parts. The others are unchanged.");
  expect(app.shows("id:step-mounting-shin-next-run")).toBe(false);
  await app.waitFor("Check the result");
  expect(app.shows("Start new calibration")).toBe(true);
  await app.press("Open logs folder");
  await app.waitFor("id:step-logs-opened");
  await app.press("Next step");
  await app.waitFor("id:step-mounting-continued");
});

test("Same-motion retry resets manual playback even if polling skips preparation", async () => {
  const app = await open(fixture, { width: 800, height: 720, platform: "linux", reducedMotion: true, host: {} });
  const bend = { algorithm: "Enhanced", status: "NeedMoreMovement", attemptId: 1, motion: "Bend", prepareSeconds: 0 };
  await app.host.send("state", { ...bend, retry: 0 });
  await app.waitFor("id:motion-guide-keyframes-Bend");
  await app.press("Replay movement");
  await app.waitFor("id:motion-guide-playback-Bend");
  await app.host.send("state", { ...bend, retry: 1 });
  await app.waitFor("Repeat this movement now");
  expect(app.shows("id:motion-guide-keyframes-Bend")).toBe(true);
  await app.press("Replay movement");
  await app.waitFor("id:motion-guide-playback-Bend");
});

test("Step readiness blocks missing trackers, positional head and stale full-reset baselines", async () => {
  const app = await open(fixture, { width: 800, height: 720, platform: "linux", host: {} });
  await app.host.send("state", { status: "None", attemptId: 0, availability: "NoTrackers", needsFullReset: false });
  expect(app.enabled("id:start-step-mounting")).toBe(false);
  await app.waitFor("Connect and assign at least one active tracker before calibrating mounting.");
  await app.host.send("state", { status: "None", attemptId: 0, availability: "NeedsPositionalHead", needsFullReset: false });
  expect(app.enabled("id:start-step-mounting")).toBe(false);
  await app.waitFor("Step mounting requires a headset or head tracker with position tracking.");
  await app.host.send("state", { status: "None", attemptId: 0, availability: "NeedsFullReset", needsFullReset: true });
  expect(app.enabled("id:start-step-mounting")).toBe(false);
  expect(app.shows("id:mounting-prep-full-reset")).toBe(true);
  await app.host.send("state", { status: "None", attemptId: 0, availability: "Available", needsFullReset: false });
  expect(app.enabled("id:start-step-mounting")).toBe(true);
  await app.press("id:mounting-prep-full-reset");
  await app.waitFor("id:motion-guide-keyframes-Stand");
  expect(app.enabled("id:start-step-mounting")).toBe(false);
  await app.press("id:mounting-prep-full-reset");
  expect(app.enabled("id:start-step-mounting")).toBe(true);
});

test("Starting a new run hides stale success until a new attempt actually applies results", async () => {
  const app = await open(fixture, { width: 800, height: 720, platform: "linux", host: {} });
  await app.press("id:start-step-mounting");
  await app.host.send("state", { status: "Done", attemptId: 1, bones: [{ bone: "LeftUpperLeg", issue: "Applied" }] });
  await app.waitFor("Mounting applied to 1 of 1 body parts.");
  await app.host.send("holdStart", true);
  await app.press("Start new calibration");
  expect(app.shows("Mounting applied to 1 of 1 body parts.")).toBe(false);
  expect(app.shows("Next step")).toBe(false);
  await app.host.send("state", { status: "Done", attemptId: 2, bones: [{ bone: "LeftUpperLeg", issue: "Ready" }] });
  await app.waitFor("No mounting changes were applied. Check the affected body parts and start again.");
  expect(app.shows("Next step")).toBe(false);
});

test("Standalone Quick completion allows returning home when every applied angle is an estimate", async () => {
  const app = await open(fixture, { width: 800, height: 720, platform: "linux", host: {} });
  await app.host.send("standalone", true);
  await app.press("id:start-step-mounting");
  await app.host.send("state", { algorithm: "Quick", status: "Done", attemptId: 1, bones: [
    { bone: "LeftUpperLeg", issue: "AppliedEstimate", mountingYawDeg: 0 },
  ] });
  await app.waitFor("Mounting applied to 1 of 1 body parts.");
  expect(app.shows("Next step")).toBe(false);
  await app.press("Done");
  await app.waitFor("id:step-mounting-continued");
});

test("Step modal fits eight trackers during countdown, motion and verification on desktop", async () => {
  const app = await open(fixture, { width: 1604, height: 1004, platform: "linux", host: {} });
  await app.host.send("surface", "modal");
  const parts = ["UpperChest", "Hip", "LeftUpperLeg", "LeftLowerLeg", "LeftFoot", "RightUpperLeg", "RightLowerLeg", "RightFoot"];
  const step = { algorithm: "Enhanced", status: "NeedMoreMovement", attemptId: 1, motion: "Bend", bones: parts.map((bone) => ({ bone, issue: "Weak" })) };
  await app.host.send("state", { ...step, prepareSeconds: 2 });
  await app.waitFor("id:step-body-RightFoot");
  const expectedOrder = ["UpperChest", "Hip", "LeftUpperLeg", "RightUpperLeg", "LeftLowerLeg", "RightLowerLeg", "LeftFoot", "RightFoot"];
  for (let i = 1; i < expectedOrder.length; i++) {
    expect(app.layout(`id:step-body-${expectedOrder[i - 1]}`)!.y).toBeLessThan(app.layout(`id:step-body-${expectedOrder[i]}`)!.y);
  }
  const width = app.layout("id:step-mounting-scroll")!.width;
  function expectProgressFits() {
    const body = app.layout("id:step-mounting-scroll")!;
    const progress = app.layout("id:step-mounting-progress")!;
    expect(body.width).toBe(width);
    expect(progress.height).toBeLessThanOrEqual(body.height);
    const actions = app.layout("id:step-mounting-actions")!;
    expect(actions.y + actions.height).toBeLessThanOrEqual(1004);
  }
  expectProgressFits();
  await app.host.send("state", step);
  await app.waitFor("id:step-motion-guide");
  expectProgressFits();
  await app.host.send("state", { ...step, status: "Partial", bones: parts.map((bone) =>
    bone.endsWith("LowerLeg") ? { bone, issue: "Inconsistent" } : { bone, issue: "Applied", mountingYawDeg: -93.25 }) });
  await app.waitFor("id:step-mounting-verification");
  expectProgressFits();
});

test("Step modal keeps actions reachable when the guidance needs scrolling", async () => {
  const app = await open(fixture, { width: 360, height: 480, platform: "linux", host: {} });
  await app.host.send("surface", "modal");
  await app.host.send("state", { algorithm: "Enhanced", status: "NeedMoreMovement", attemptId: 1, motion: "Step", bones: [
    { bone: "LeftUpperArm", issue: "Weak" }, { bone: "LeftLowerLeg", issue: "Ready" }, { bone: "RightFoot", issue: "Pending" },
  ] });
  await app.waitFor("id:step-mounting-arm-cue");
  const body = app.layout("id:step-mounting-scroll")!;
  const actions = app.layout("id:step-mounting-actions")!;
  expect(body.height).toBeGreaterThan(0);
  expect(body.height).toBeLessThan(app.layout("id:step-mounting-progress")!.height);
  expect(actions.y).toBeGreaterThanOrEqual(body.y + body.height);
  expect(actions.y + actions.height).toBeLessThanOrEqual(480);
  expect(actions.x + actions.width).toBeLessThanOrEqual(360);
});

test("Step modal replaces knee bend instructions with next-run advice for two unchanged shins", async () => {
  const app = await open(fixture, { width: 560, height: 720, platform: "linux", host: {} });
  await app.host.send("locale", "zh-Hans");
  await app.host.send("surface", "modal");
  await app.host.send("state", { algorithm: "Enhanced", status: "NeedMoreMovement", attemptId: 1, motion: "Bend", bones: [
    { bone: "LeftUpperLeg", issue: "Ready" }, { bone: "RightUpperLeg", issue: "Ready" },
    { bone: "LeftLowerLeg", issue: "Weak" }, { bone: "RightLowerLeg", issue: "Weak" },
    { bone: "LeftFoot", issue: "Ready" }, { bone: "RightFoot", issue: "Ready" },
  ] });
  await app.waitFor("双脚平行、双臂下垂，直立站稳片刻。轻轻屈膝，让膝盖朝脚尖正前方前移（避免外八），脚跟贴地。站直后再停稳片刻。");
  expect(app.shows("小腿方向尚不明确")).toBe(true);
  expect(app.shows("方向尚不明确")).toBe(false);
  await app.host.send("state", { algorithm: "Enhanced", status: "Partial", attemptId: 1, bones: [
    { bone: "LeftUpperLeg", issue: "Applied", mountingYawDeg: 0 }, { bone: "RightUpperLeg", issue: "Applied", mountingYawDeg: -93.25 },
    { bone: "LeftLowerLeg", issue: "Inconsistent", mountingYawDeg: 72 }, { bone: "RightLowerLeg", issue: "Inconsistent" },
    { bone: "LeftFoot", issue: "Applied", mountingYawDeg: 89.5 }, { bone: "RightFoot", issue: "Applied", mountingYawDeg: 179.9 },
  ] });
  await app.waitFor("已为 6 个部位中的 4 个应用佩戴校准，其余保持原样。");
  expect(app.shows("佩戴角 0.0°")).toBe(true);
  expect(app.shows("佩戴角 -93.3°")).toBe(true);
  expect(app.shows("佩戴角 72.0°")).toBe(false);
  expect(app.shows("下次校准时，始终面向前方。屈膝时让小腿随膝盖朝脚尖方向前倾，脚跟贴地，动作前后都要直立站稳片刻。")).toBe(true);
  expect(app.shows("未改动，测得的方向不一致")).toBe(true);
  expect(app.shows("id:step-mounting-bend-cue")).toBe(false);
  expect(app.shows("重试")).toBe(false);
});

test("Step modal uses real localized components at narrow size and leaves success visible", async () => {
  const app = await open(fixture, { width: 560, height: 720, platform: "linux", host: {} });
  await app.host.send("locale", "zh-Hans");
  await app.host.send("surface", "modal");
  await app.host.send("state", { status: "WaitingForMovement", attemptId: 1, motion: "Stand" });
  await app.waitFor("直立站稳，保持静止");
  expect(app.shows("id:step-mounting-arm-cue")).toBe(false);
  await app.host.send("state", { status: "WaitingForMovement", attemptId: 1, motion: "Step", bones: [
    { bone: "LeftHand", issue: "Pending" }, { bone: "RightLowerArm", issue: "Pending" },
  ] });
  await app.waitFor("id:step-mounting-arm-cue");
  const arms = { algorithm: "Enhanced", status: "NeedMoreMovement", attemptId: 1, motion: "Arms", bones: [
    { bone: "LeftUpperArm", issue: "Weak" }, { bone: "RightUpperArm", issue: "Ready" },
  ] };
  await app.host.send("state", { ...arms, prepareSeconds: 2 });
  await app.waitFor("下一个动作");
  expect(app.shows("双臂伸直向前抬起")).toBe(true);
  expect(app.shows("id:step-motion-guide")).toBe(false);
  await app.host.send("state", { ...arms, prepareSeconds: 0 });
  await app.waitFor("id:motion-guide-playback-Arms");
  expect(app.shows("id:step-mounting-arm-cue")).toBe(false);
  for (const prepareSeconds of [2, 1]) {
    await app.host.send("state", { ...arms, retry: 1, prepareSeconds });
    await app.waitFor(`保持静止，${prepareSeconds} 秒后开始`);
    expect(app.shows("刚才的动作没识别清楚，请准备再做一次")).toBe(true);
    expect(app.shows("双臂伸直向前抬起")).toBe(true);
    expect(app.shows("已测好，本轮保留")).toBe(true);
    expect(app.shows("id:motion-guide-playback-Arms")).toBe(false);
    expect(app.shows("重播动作")).toBe(false);
  }
  await app.host.send("state", { ...arms, retry: 1, prepareSeconds: 0 });
  await app.waitFor("现在请再做一次");
  expect(app.shows("id:motion-guide-playback-Arms")).toBe(true);
  await app.press("重播动作");
  await app.host.send("state", { ...arms, status: "Done", bones: [
    { bone: "LeftUpperArm", issue: "Applied" }, { bone: "RightUpperArm", issue: "Applied" },
  ] });
  await app.waitFor("已为 2 个部位中的 2 个应用佩戴校准。");
  expect(app.shows("检查校准结果")).toBe(true);
  await app.press("关闭");
  expect(app.shows("跨步佩戴校准")).toBe(false);
});
