import { expect, open, test } from "nsh/test";

const fixture = "../../test/fixtures/motionSession.tsx";

test("closing the recorder leaves a compact stop control and the saved take can be reviewed", async () => {
  const app = await open(fixture, { platform: "linux", width: 540, height: 760 });
  await app.press("id:motion-strip");
  await app.press("id:motion-record");
  await app.waitFor("id:motion-stop");
  await app.press("id:motion-close");
  await app.press("id:motion-strip-stop");
  await app.press("id:motion-review");
  await app.waitFor("id:motion-viewport");
  expect(app.texts().includes("take.dango")).toBe(true);
  expect(app.layout("id:motion-viewport")!.width).toBeGreaterThan(0);
});

test("a failed clip export keeps the calibration selection for another save", async () => {
  const app = await open(fixture, { platform: "linux", width: 1280, height: 900 });
  await app.press("id:motion-strip");
  await app.press("id:motion-open");
  await app.waitFor("id:motion-event-0");
  await app.press("id:motion-event-0");
  await app.waitFor("text:0:01.250 / 0:06.400");
  await app.press("id:motion-excerpt");
  await app.press("id:motion-in");
  await app.press("id:motion-next");
  await app.press("id:motion-out");
  await app.press("id:motion-export");
  await app.waitFor("text:Disk full");
  expect(app.shows("id:motion-exported")).toBe(false);
  await app.press("id:motion-export");
  await app.waitFor("id:motion-exported");
  expect(app.shows("text:Disk full")).toBe(false);
});
