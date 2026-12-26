import { expect, open, test } from "nsh/test";

const fixture = "../../test/fixtures/motionSession.tsx";

test("returning to tracking keeps capture active and the stop action returns to the saved take", async () => {
  const app = await open(fixture, { platform: "linux", width: 540, height: 760 });
  expect(app.shows("id:motion-strip")).toBe(false);
  await app.press("id:nav-/recordings");
  await app.press("id:motion-record");
  await app.waitFor("id:motion-stop");
  expect(app.shows("id:motion-strip")).toBe(false);
  await app.press("id:motion-hide");
  expect(app.shows("id:recordings-page")).toBe(false);
  await app.press("id:motion-strip-stop");
  await app.waitFor("text:take.dangofbt_rec");
  await app.press("id:motion-recent-0");
  await app.waitFor("id:motion-viewport");
  expect(app.texts()).toContain("take.dangofbt_rec");
  expect(app.layout("id:motion-viewport")!.width).toBeGreaterThan(0);
});

test("recent entries show their folders, open directly and can be removed after a failed open", async () => {
  const app = await open(fixture, { platform: "linux", width: 540, height: 820, host: { params: { withRecents: true } } });
  await app.press("id:nav-/recordings");
  await app.waitFor("id:motion-recent-1");
  expect(app.texts()).toContain("/media/removed/");
  expect(app.texts()).toContain("D:\\captures\\");
  expect(app.texts()).toContain("23.01.2026 08:05:09");
  expect(app.texts()).toContain("23.01.2026 08:06:09");
  expect(app.accessibility("id:motion-recent-1")?.label).toContain("23.01.2026 08:05:09");
  await app.press("id:motion-recent-0");
  await app.waitUntil(() => app.texts().some(text => text.includes("walk.dangofbt_rec") && text.includes("File not found")));
  expect(app.shows("id:motion-viewport")).toBe(false);
  await app.press("id:motion-forget-0");
  await app.waitUntil(() => !app.shows("id:motion-recent-1"));
  expect(app.texts().some(text => text.includes("File not found"))).toBe(false);
  expect(app.texts()).toContain("23.01.2026 08:05:09");
  await app.press("id:motion-recent-0");
  await app.waitFor("id:motion-timeline");
  expect(app.texts()).toContain("walk.dangofbt_rec");
  expect(app.shows("id:motion-marker-0")).toBe(false);
  await app.press("id:motion-back");
  await app.press("id:motion-forget-0");
  await app.waitUntil(() => !app.shows("id:motion-recents"));
  expect(app.shows("id:motion-open")).toBe(true);
});

test("opening a recent folder targets the right take without playing, forgetting or reordering it", async () => {
  const app = await open(fixture, { platform: "linux", width: 540, height: 820, host: { params: { withRecents: true } } });
  await app.press("id:nav-/recordings");
  await app.press("id:motion-folder-1");
  expect(app.texts()).toContain("D:\\captures\\walk.dangofbt_rec");
  expect(app.shows("id:motion-viewport")).toBe(false);
  expect(app.accessibility("id:motion-folder-0")?.name).toBe("Open containing folder: /media/removed/");
  await app.press("id:motion-folder-0");
  await app.waitFor("text:Could not open the folder.");
  await app.press("id:motion-forget-0");
  expect(app.shows("text:Could not open the folder.")).toBe(false);
  await app.press("id:motion-folder-0");
  expect(app.texts()).toContain("D:\\captures\\walk.dangofbt_rec");
  await app.press("id:motion-recent-0");
  await app.waitFor("id:motion-viewport");
});

async function openPlayer(width = 1280) {
  const app = await open(fixture, { platform: "linux", width, height: 900 });
  await app.press("id:nav-/recordings");
  await app.press("id:motion-open");
  await app.waitFor("id:motion-timeline");
  return app;
}

test("calibration markers seek and pause independently of the nearby events, then clear with the file", async () => {
  const app = await openPlayer();
  await app.press("id:motion-play");
  await app.press("id:motion-marker-7");
  await app.waitFor("text:0:06.400 / 0:06.400");
  expect(app.shows("text:Play")).toBe(true);
  await app.hover("id:motion-marker-0");
  await app.waitFor("text:0:01.250 Mounting Calibration");
  expect(app.shows("text:0:06.400 / 0:06.400")).toBe(true);
  await app.press("id:motion-marker-0");
  await app.waitFor("text:0:01.250 / 0:06.400");
  await app.press("id:motion-back");
  await app.waitFor("id:motion-record");
  await app.press("id:motion-record");
  await app.press("id:motion-stop");
  await app.press("id:motion-recent-0");
  await app.waitFor("id:motion-timeline");
  expect(app.shows("id:motion-marker-0")).toBe(false);
});

test("nearby operations share a pin without losing individual calibration timestamps", async () => {
  const app = await openPlayer(540);
  await app.press("id:motion-marker-1");
  await app.waitFor("text:0:04.100 / 0:06.400");
  await app.waitFor("id:motion-marker-choice-2");
  await app.press("id:motion-marker-next");
  await app.waitFor("id:motion-marker-choice-6");
  await app.press("id:motion-marker-previous");
  await app.press("id:motion-marker-choice-2");
  await app.waitFor("text:0:04.110 / 0:06.400");
  await app.waitUntil(() => !app.shows("id:motion-marker-choice-2"));
  expect(app.shows("text:0:04.110 Yaw Reset")).toBe(true);
  await app.press("id:motion-marker-1");
  await app.press("id:motion-marker-next");
  await app.press("id:motion-marker-choice-6");
  await app.waitFor("text:0:04.150 / 0:06.400");
  await app.waitFor("text:0:04.150 Full Reset");
});

test("leaving playback pauses it and returning keeps the current take and markers", async () => {
  const app = await openPlayer();
  await app.press("id:motion-marker-0");
  await app.press("id:motion-play");
  await app.press("id:motion-back-page");
  await app.press("id:nav-/recordings");
  await app.waitFor("text:0:01.250 / 0:06.400");
  expect(app.shows("text:Play")).toBe(true);
  await app.press("id:motion-marker-7");
  await app.waitFor("text:0:06.400 / 0:06.400");
});

test("five-second jumps preserve playback and stop at either boundary without wrapping", async () => {
  const app = await openPlayer();
  expect(app.enabled("id:motion-rewind")).toBe(false);
  await app.press("id:motion-forward");
  await app.waitFor("text:0:05.000 / 0:06.400");
  expect(app.shows("text:Play")).toBe(true);
  await app.press("id:motion-play");
  await app.press("id:motion-forward");
  await app.waitFor("text:0:06.400 / 0:06.400");
  expect(app.enabled("id:motion-forward")).toBe(false);
  expect(app.shows("text:Play")).toBe(true);
  await app.press("id:motion-rewind");
  await app.waitFor("text:0:01.400 / 0:06.400");
  await app.press("id:motion-play");
  await app.press("id:motion-rewind");
  await app.waitFor("text:0:00.000 / 0:06.400");
  expect(app.shows("text:Pause")).toBe(true);
  await app.press("id:motion-forward");
  await app.waitFor("text:0:05.000 / 0:06.400");
  expect(app.shows("text:Pause")).toBe(true);
});

test("the timeline seeks from the thumb, previews a drag and stops at the end", async () => {
  const app = await openPlayer(540);
  const timeline = "id:motion-timeline";
  const track = app.layout(timeline)!;
  const middle = app.layout("text:0:03.200")!;
  expect(Math.abs(middle.x + middle.width / 2 - track.x - track.width / 2)).toBeLessThan(2);
  await app.press("id:motion-play");
  const thumb = "label:Playback position";
  const knob = app.layout(thumb)!;
  await app.drag(thumb, { x: (track.width - knob.width) / 2, y: 0 });
  expect(app.texts()).toContain("0:03.200 / 0:06.400");
  expect(app.shows("text:Pause")).toBe(true);
  await app.dragAndHold(thumb, { x: track.width / 2, y: 0 });
  expect(app.shows("text:0:06.400 / 0:06.400")).toBe(true);
  await app.drop();
  expect(app.shows("text:0:06.400 / 0:06.400")).toBe(true);
  expect(app.shows("text:Play")).toBe(true);
});

test("switching game proportions preserves paused and playing transport and survives a seek", async () => {
  const app = await openPlayer();
  const select = async (slot: "a" | "b", title: string) => {
    await app.press(slot === "a" ? "id:motion-game-profile" : "id:motion-game-profile-b");
    await app.press(`role:option[${title}]`);
    await app.waitFor(`role:option[${title}]`, { state: "gone" });
    await app.waitFor(`text:${title}`);
  };
  expect(app.shows("id:motion-viewport-b")).toBe(false);
  await app.press("id:motion-marker-0");
  await select("b", "avtr_re****ch");
  await app.waitFor("id:motion-viewport-b");
  expect(app.shows("text:General proportions")).toBe(true);
  await select("a", "Walking Cat (avtr_w****k)");
  expect(app.shows("text:avtr_re****ch")).toBe(true);
  expect(app.shows("text:0:01.250 / 0:06.400")).toBe(true);
  expect(app.shows("text:Play")).toBe(true);
  expect(app.layout("id:motion-viewport-b")!.width).toBeGreaterThan(0);
  await app.press("id:motion-play");
  await select("b", "General proportions");
  expect(app.shows("text:Walking Cat (avtr_w****k)")).toBe(true);
  expect(app.shows("text:Pause")).toBe(true);
  await app.press("id:motion-forward");
  await app.waitFor("text:0:06.250 / 0:06.400");
  expect(app.shows("text:Walking Cat (avtr_w****k)")).toBe(true);
  expect(app.shows("text:General proportions")).toBe(true);
  await select("b", "Off");
  expect(app.shows("id:motion-viewport-b")).toBe(false);
  expect(app.shows("id:motion-game-legend")).toBe(true);
  await select("a", "Original");
  expect(app.shows("id:motion-game-legend")).toBe(false);
  expect(app.shows("text:Pause")).toBe(true);
});

test("changing playback speed keeps the selected rate across seeks", async () => {
  const app = await openPlayer();
  await app.press("id:motion-rate-0.25");
  expect(app.accessibility("id:motion-rate-0.25")?.selected).toBe(true);
  await app.press("id:motion-rate-4");
  await app.press("id:motion-forward");
  expect(app.accessibility("id:motion-rate-4")?.selected).toBe(true);
  expect(app.accessibility("id:motion-rate-0.25")?.selected).toBe(false);
});

test("a failed clip export keeps the calibration selection for another save", async () => {
  const app = await openPlayer();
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
