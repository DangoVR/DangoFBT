import { expect, open, test } from "nsh/test";

const fixture = "../../test/fixtures/digitMounting.tsx";
const desktop = { width: 1080, height: 900, platform: "linux", reducedMotion: true, host: {}, clock: {} } as const;
const fingers = ["Left", "Right"].flatMap((side) => [
  "ThumbMetacarpal", "ThumbProximal", "ThumbDistal",
  "IndexProximal", "IndexIntermediate", "IndexDistal",
  "MiddleProximal", "MiddleIntermediate", "MiddleDistal",
  "RingProximal", "RingIntermediate", "RingDistal",
  "LittleProximal", "LittleIntermediate", "LittleDistal",
].map((part) => side + part)).join(",");
const toes = "LeftBigToe,LeftIndexToe,LeftMiddleToe,LeftRingToe,LeftLittleToe,RightBigToe,RightIndexToe,RightMiddleToe,RightRingToe,RightLittleToe";

test("Home keeps body, feet and digit commands independent, including when feet join body", async () => {
  const app = await open(fixture, desktop);
  await app.press("id:reset-mounting-feet");
  await app.waitFor("text:LeftFoot,RightFoot");
  await app.host.send("feet", true);
  expect(app.shows("id:reset-mounting-feet")).toBe(false);
  await app.press("id:reset-mounting");
  await app.waitFor("text:body");
  await app.host.send("delay", 2900);
  await app.press("id:reset-mounting-fingers");
  await app.waitFor("id:reset-mounting-fingers >> text:3s");
  expect(app.enabled("id:reset-mounting-toes")).toBe(false);
  expect(app.enabled("id:glove-calibration")).toBe(false);
  await app.press("id:reset-mounting-fingers");
  await app.host.send("delay", 0);
  await app.host.send("fail", "full reset required");
  await app.press("id:reset-mounting-toes");
  await app.waitFor("text:Need a full reset before mounting");
  expect(app.shows("text:body")).toBe(true);
  await app.press("id:reset-mounting-fingers");
  await app.waitFor(`text:${fingers}`);
  await app.host.send("assign", { bones: ["RightBigToe"] });
  expect(app.shows("id:glove-calibration")).toBe(false);
  expect(app.shows("id:reset-mounting-fingers")).toBe(false);
  await app.press("id:reset-mounting-toes");
  await app.waitFor(`text:${toes}`);
});

test("Pose selection changes the actual reset even when two groups share a guide", async () => {
  const app = await open(fixture, desktop);
  await app.host.send("page", "pose");
  for (const [group, result] of [["feet", "LeftFoot,RightFoot"], ["toes", toes], ["fingers", fingers], ["body", "body"]]) {
    await app.press(`id:pose-${group}`);
    await app.press("id:start-pose-mounting");
    await app.waitFor(`text:${result}`);
  }
  await app.host.send("feet", true);
  expect(app.shows("id:pose-feet")).toBe(false);
  await app.press("id:pose-toes");
  await app.host.send("delay", 2000);
  await app.press("id:start-pose-mounting");
  await app.waitFor("id:start-pose-mounting-countdown");
  await app.host.send("assign", { bones: ["LeftIndexIntermediate"] });
  expect(app.shows("id:pose-toes")).toBe(false);
  expect(app.shows("id:start-pose-mounting-countdown")).toBe(false);
  await app.waitFor("id:motion-guide-keyframes-PoseDownTiptoe");
  await app.clock!.runFor(2_000);
  expect(app.shows(`text:${toes}`)).toBe(false);
});

test("VR countdown belongs to its own group, not the selected step mounting action", async () => {
  const app = await open(fixture, { ...desktop, width: 480 });
  await app.host.send("page", "vr");
  await app.press("id:reset-mounting");
  await app.waitFor("text:MountingStep");
  for (const [group, result] of [["toes", toes], ["fingers", fingers], ["feet", "LeftFoot,RightFoot"]]) {
    await app.host.send("delay", 2000);
    await app.press(`id:reset-${group}`);
    await app.waitFor(`id:reset-${group} >> text:2s`);
    expect(app.enabled("id:reset-mounting")).toBe(false);
    expect(app.enabled("id:glove-calibration")).toBe(false);
    await app.press(`id:reset-${group}`);
    await app.host.send("delay", 0);
    await app.press(`id:reset-${group}`);
    await app.waitFor(`text:${result}`);
  }
  await app.press("id:glove-calibration");
  await app.press("id:glove-open");
  await app.waitFor("id:glove-fist");
  await app.press("id:glove-close");
  await app.host.send("assign", { bones: ["LeftHand", "RightFoot"] });
  expect(app.shows("id:reset-fingers")).toBe(false);
  expect(app.shows("id:reset-toes")).toBe(false);
  expect(app.shows("id:reset-feet")).toBe(true);
});

test("A disconnected group cannot resume its pending reset when it reconnects", async () => {
  const app = await open(fixture, desktop);
  await app.host.send("delay", 2000);
  for (const page of ["home", "vr"]) {
    await app.host.send("page", page);
    const button = page === "home" ? "id:reset-mounting-toes" : "id:reset-toes";
    await app.press(button);
    await app.waitFor(`${button} >> text:2s`);
    await app.host.send("assign", { bones: ["RightFoot"] });
    await app.host.send("assign", { bones: ["RightFoot", "LeftLittleToe"] });
    expect(app.enabled("id:reset-full")).toBe(true);
    await app.clock!.runFor(2100);
    expect(app.shows(`text:${toes}`)).toBe(false);
  }
});

test("Glove capture requires the matching wrist, retries failed poses and saves only after a fist", async () => {
  const app = await open(fixture, { ...desktop, width: 390, height: 720 });
  await app.host.send("assign", { bones: ["LeftHand", "RightLittleDistal"] });
  await app.press("id:glove-calibration");
  await app.waitFor("id:glove-missing-trackers");
  expect(app.enabled("id:glove-open")).toBe(false);
  await app.host.send("assign", { bones: ["RightHand", "RightLittleDistal"] });
  await app.host.send("fail", "fresh wrist and finger rotations required");
  await app.press("id:glove-open");
  await app.waitFor("id:glove-error");
  expect(app.shows("id:glove-fist")).toBe(false);
  await app.host.send("delay", 400);
  await app.press("id:glove-open");
  await app.waitFor("id:glove-countdown");
  await app.waitFor("id:glove-fist", { timeout: 800 });
  await app.host.send("fail", "finger bend too small");
  await app.press("id:glove-fist");
  await app.waitFor("id:glove-countdown");
  await app.waitFor("id:glove-error");
  await app.host.send("delay", 0);
  await app.press("id:glove-fist");
  await app.waitFor("id:glove-complete");
  await app.press("id:glove-close");
  await app.host.send("inspect", null);
  await app.waitFor("text:glove:7:open,7:open,7:fist,7:fist");
});

test("Glove cancellation never clears calibration; clearing requires explicit confirmation", async () => {
  const app = await open(fixture, desktop);
  await app.press("id:glove-calibration");
  await app.press("id:glove-open");
  await app.host.send("delay", 2000);
  await app.press("id:glove-fist");
  await app.waitFor("id:glove-countdown >> text:2 s");
  await app.press("id:glove-close");
  await app.press("id:glove-calibration");
  expect(app.shows("id:glove-open")).toBe(true);
  await app.press("id:glove-clear-confirm");
  await app.press("id:glove-close");
  await app.host.send("inspect", null);
  await app.waitFor("text:glove:7:open");
  await app.press("id:glove-calibration");
  await app.press("id:glove-clear-confirm");
  await app.host.send("fail", "Cannot save profile");
  await app.press("id:glove-clear");
  await app.waitFor("text:Cannot save profile");
  await app.press("id:glove-clear");
  await app.waitFor("text:Glove calibration cleared.");
  await app.press("id:glove-close");
  await app.host.send("inspect", null);
  await app.waitFor("text:glove:7:open,7:clear,7:clear");
});

test("A changed glove or profile cannot reuse the previous open-hand sample", async () => {
  const app = await open(fixture, desktop);
  await app.press("id:glove-calibration");
  await app.press("id:glove-open");
  await app.host.send("fail", "glove trackers changed");
  await app.press("id:glove-fist");
  await app.waitFor("id:glove-error");
  await app.press("id:glove-open");
  await app.waitFor("id:glove-fist");
  await app.host.send("assign", { bones: ["LeftHand", "LeftThumbProximal"], epoch: 8 });
  await app.press("id:glove-calibration");
  await app.press("id:glove-open");
  await app.press("id:glove-close");
  await app.host.send("inspect", null);
  await app.waitFor("text:glove:7:open,7:fist,7:open,8:open");
});
