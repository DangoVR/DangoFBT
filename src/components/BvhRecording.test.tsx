import { expect, open, test } from "nsh/test";

const fixture = "../test/fixtures/bvhRecording.tsx";

test("BVH uses the current directory only on start and stops from either page without a picker", async () => {
  const app = await open(fixture, { width: 1280, height: 900, platform: "windows" });
  await app.host.send("directory", " D:\\New takes ");
  await app.press("id:sidebar-bvh");
  expect(app.texts()).toContain("1 StartBvhRecording D:\\New takes\\");
  await app.host.send("directory", "");
  await app.press("id:vr-mode-bvh");
  await app.waitFor("text:2 StopBvhRecording");
  await app.host.send("directory", "D:/Takes/");
  await app.press("id:vr-mode-bvh");
  await app.waitFor("text:3 StartBvhRecording D:/Takes/");
  await app.press("id:sidebar-bvh");
  await app.waitFor("text:4 StopBvhRecording");
  expect(app.texts()).toContain("picks 0");
});

test("BVH picker cancellation and a competing recording send no commands", async () => {
  const app = await open(fixture, { width: 1280, height: 900, platform: "linux" });
  await app.host.send("directory", "  ");
  await app.press("id:sidebar-bvh");
  await app.waitFor("text:picks 1");
  await app.host.send("pick", "/tmp/ignored.bvh");
  await app.host.send("competing", true);
  await app.press("id:sidebar-bvh");
  await app.waitFor("text:picks 2");
  await app.host.send("competing", false);
  await app.press("id:vr-mode-bvh");
  await app.waitFor("text:1 StopBvhRecording");
  await app.host.send("pick", "/tmp/take.bvh");
  await app.press("id:vr-mode-bvh");
  await app.waitFor("text:picks 3");
  await app.waitFor("text:2 StartBvhRecording /tmp/take.bvh");
});

test("manual BVH entry can be cancelled or retried after a rejected start", async () => {
  const app = await open(fixture, {
    width: 1280, height: 900, platform: "linux", host: { params: { manual: true, failOnce: true } },
  });
  await app.press("id:sidebar-bvh");
  await app.press("id:bvh-path-cancel");
  await app.press("id:vr-mode-bvh");
  await app.type("id:bvh-path", "/tmp/manual.bvh");
  await app.press("id:bvh-path-start");
  await app.waitFor("text:Permission denied");
  await app.press("id:bvh-path-start");
  await app.waitFor("text:2 StartBvhRecording /tmp/manual.bvh");
  await app.waitUntil(() => !app.shows("id:bvh-path"));
  expect(app.texts()).not.toContain("Permission denied");
});

test("a pending manual start cannot stop another recording", async () => {
  const app = await open(fixture, {
    width: 1280, height: 900, platform: "linux", host: { params: { manual: true } },
  });
  await app.press("id:sidebar-bvh");
  await app.type("id:bvh-path", "/tmp/ignored.bvh");
  await app.host.send("recording", true);
  await app.press("id:bvh-path-start");
  await app.waitUntil(() => !app.shows("id:bvh-path"));
  await app.press("id:vr-mode-bvh");
  await app.waitFor("text:1 StopBvhRecording");
  await app.host.send("directory", "/tmp/new");
  await app.press("id:sidebar-bvh");
  await app.waitFor("text:2 StartBvhRecording /tmp/new/");
});
