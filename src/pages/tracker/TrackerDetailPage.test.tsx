import { expect, open, test } from "nsh/test";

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
