import { NativeI18n } from "dangofbt-native";
import { expect, open, test } from "nsh/test";

const fixture = "./BodyCheck.harness.tsx";
const desktop = { width: 1080, height: 900, platform: "linux", reducedMotion: true, clock: {}, host: {} } as const;
const message = (key: string, args?: Record<string, string>) => NativeI18n.format("en", `body-check-${key}`, args);

test("compact VR check starts at the left knee and Escape stops the right-hand probe", async () => {
  const app = await open(fixture, { ...desktop, width: 390, height: 540 });
  await app.press("id:body-check-start");
  await app.waitFor(`text:${message("waiting")}`);
  expect(app.shows(`text:${message("knee", { side: "Left" })}`)).toBe(true);
  const stop = app.layout("id:body-check-stop")!;
  expect(stop.clipped).toBe(false);
  expect(stop.x + stop.width).toBeLessThanOrEqual(390);
  expect(stop.y + stop.height).toBeLessThanOrEqual(540);
  await app.keyboard.press("Escape");
  await app.waitFor("text:right joint LeftLowerLeg 0,0,0");
  const stopped = app.texts().find((line) => line.startsWith("Stops 1 · Reads "));
  expect(stopped).toBeDefined();
  await app.clock!.runFor(600);
  expect(app.texts()).toContain(stopped);
});

test("a trigger mark stays separate from live heights and can be saved after controller tracking drops", async () => {
  const app = await open(fixture, desktop);
  await app.press("id:body-check-start");
  expect(app.shows("id:body-check-save")).toBe(false);
  await app.press("id:body-check-mode");
  await app.press(`role:option[${message("mount")}]`);
  expect(app.enabled("id:body-check-save")).toBe(false);
  const mark = { probeCm: 45.12, targetCm: 47, deltaCm: -1.88, localCm: [1, 2, 3] };
  const frozen = `text:${message("values", { probe: "45.1", target: "47.0", delta: "-1.9" })}`;
  await app.host.send("frame", { state: "ready", probeCm: 53, targetCm: 50, deltaCm: 3, mark });
  await app.clock!.runFor(210);
  expect(app.shows(`text:${message("values", { probe: "53.0", target: "50.0", delta: "+3.0" })}`)).toBe(true);
  expect(app.shows(frozen)).toBe(true);
  await app.host.send("frame", { state: "hand", mark });
  await app.clock!.runFor(210);
  expect(app.shows(`text:${message("hand")}`)).toBe(true);
  expect(app.shows(frozen)).toBe(true);
  await app.press("id:body-check-save");
  await app.waitFor(`text:${message("saved")}`);
  await app.press("id:body-check-clear");
  expect(app.shows(`text:${message("saved")}`)).toBe(false);
  await app.press("id:body-check-hand");
  await app.press("role:option[Left]");
  expect(app.shows(frozen)).toBe(false);
  expect(app.enabled("id:body-check-save")).toBe(false);
  await app.press("id:body-check-stop");
  await app.waitFor("text:left mount LeftLowerLeg 0,0,0");
});

test("the probe uses the selected joint and holds typed contact offsets to the controller range", async () => {
  const app = await open(fixture, desktop);
  await app.press("id:body-check-start");
  await app.press("id:body-check-target");
  await app.press(`role:option[${message("hip", { side: "Right" })}]`);
  await app.type("id:body-check-tip-Z", "25");
  await app.submit("id:body-check-tip-Z");
  await app.press("id:body-check-stop");
  await app.waitFor("text:right joint RightUpperLeg 0,0,20");
});

test("layer switches preserve the physical measurement and a new mark revokes confirmation", async () => {
  const app = await open(fixture, { ...desktop, height: 1280 });
  await app.press("id:body-check-start");
  const frame = {
    state: "ready", sample: 5, marked: ["LeftLowerLeg", "LeftFoot"],
    mark: { probeCm: 47, targetCm: 48, deltaCm: -1 },
    lengths: [{ bone: "LOWER_LEG", before: 0.43, after: 0.41 }],
  };
  await app.host.send("frame", frame);
  await app.clock!.runFor(210);
  await app.press("id:body-check-game");
  await app.press("id:body-check-physical");
  await app.press("id:body-check-bindings");
  expect(app.texts()).toContain("Layers game bindings · Applied 0");
  expect(app.texts()).toContain(message("values", { probe: "47.0", target: "48.0", delta: "-1.0" }));
  expect(app.texts()).toContain("43.0 cm → 41.0 cm");
  expect(app.enabled("id:body-check-apply")).toBe(false);
  await app.press("id:body-check-confirm");
  expect(app.enabled("id:body-check-apply")).toBe(true);
  await app.host.send("frame", { ...frame, sample: 6 });
  await app.clock!.runFor(210);
  expect(app.enabled("id:body-check-apply")).toBe(false);
  await app.press("id:body-check-confirm");
  await app.press("id:body-check-apply");
  await app.waitFor(`text:${message("applied")}`);
  await app.press("id:body-check-stop");
  await app.waitFor("text:Layers game bindings · Applied 1");
});

test("inconsistent joint marks can be cleared but never applied", async () => {
  const app = await open(fixture, { ...desktop, height: 1280 });
  await app.press("id:body-check-start");
  await app.host.send("frame", {
    state: "ready", sample: 8, marked: ["LeftLowerLeg", "LeftFoot"],
    lengths: [{ bone: "LOWER_LEG", before: 0.43, after: null }],
  });
  await app.clock!.runFor(210);
  expect(app.shows(`text:${message("remeasure")}`)).toBe(true);
  expect(app.shows("id:body-check-apply")).toBe(false);
  await app.press("id:body-check-reset");
  expect(app.shows("id:body-check-reset")).toBe(false);
});

test("unpackaged Linux explains how to enable the overlay and never polls it", async () => {
  const app = await open(fixture, desktop);
  await app.host.send("frame", { state: "unavailable" });
  await app.press("id:body-check-start");
  await app.waitFor(`text:${message("unavailable")}`);
  await app.clock!.runFor(600);
  expect(app.shows("id:body-check-mode")).toBe(false);
  await app.press("id:body-check-stop");
  await app.waitFor("text:Stops 0 · Reads 0");
});

test("profile switch and leaving the manual page release the probe", async () => {
  const app = await open(fixture, desktop);
  await app.press("id:body-check-start");
  await app.host.send("profile", 2);
  await app.waitFor("id:body-check-stop", { state: "gone" });
  await app.press("id:body-check-start");
  await app.host.send("visible", false);
  expect(app.texts().some((line) => line.startsWith("Stops 2 · Reads "))).toBe(true);
});

test("an ended native session closes the panel and stops reading", async () => {
  const app = await open(fixture, desktop);
  await app.press("id:body-check-start");
  await app.host.send("frame", { state: "off" });
  await app.clock!.runFor(210);
  expect(app.shows("id:body-check-stop")).toBe(false);
  const stopped = app.texts().find((line) => line.startsWith("Stops "));
  expect(stopped).toBeDefined();
  await app.clock!.runFor(600);
  expect(app.texts()).toContain(stopped);
});
