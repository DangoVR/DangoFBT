import { signal } from "nsh";
import { expect, open, test } from "nsh/test";
import { observeDetail } from "./detailState";

test("a replacement detail feed clears failures and ignores late frames from the old tracker", () => {
  const target = signal<string | undefined>("foot");
  const frames = new Map<string, (value: number) => void>();
  const stopped: string[] = [];
  const detail = observeDetail(target, (key, publish: (value: number) => void) => {
    if (key === "offline") throw new Error("disconnected");
    frames.set(key, publish);
    publish(key === "foot" ? 12 : 34);
    return () => { stopped.push(key); };
  });

  expect(detail.value()).toBe(12);
  target.set("offline");
  expect(detail.value()).toBe(null);
  expect(detail.failed()).toBe(true);
  target.set("hip");
  frames.get("foot")!(56);
  expect(detail.failed()).toBe(false);
  expect(detail.value()).toBe(34);
  frames.get("hip")!(78);
  expect(detail.value()).toBe(78);
  target.set(undefined);
  expect(detail.value()).toBe(null);
  expect(stopped).toEqual(["foot", "hip"]);
});

test("Tracker details keep raw rotation, output rotation and position independent", async () => {
  const app = await open("../../test/fixtures/manualMounting.tsx", {
    width: 1280, height: 940, platform: "linux", host: {},
  });
  const reading = (label: string) => {
    const texts = app.texts();
    const index = texts.indexOf(label);
    return index < 0 ? undefined : texts[index + 1];
  };
  await app.waitFor("Raw rotation (°)");
  await app.host.send("pose", {
    rawRotationDeg: [-123.75, 6, 8.25], rotationDeg: [12, -34.5, 0], positionM: [0, 1.625, -0.007],
  });
  await app.waitFor("0.000 / 1.625 / -0.007");
  expect(reading("Raw rotation (°)")).toBe("-123.75 / 6.00 / 8.25");
  expect(reading("Output rotation (°)")).toBe("12.00 / -34.50 / 0.00");
  expect(reading("Position X/Y/Z (m)")).toBe("0.000 / 1.625 / -0.007");

  await app.host.send("pose", { rawRotationDeg: null, rotationDeg: [0, 90, 0], positionM: null });
  await app.waitFor("0.00 / 90.00 / 0.00");
  expect(reading("Raw rotation (°)")).toBe("—");
  expect(reading("Position X/Y/Z (m)")).toBe("—");
});
