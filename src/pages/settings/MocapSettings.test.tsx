import { NativeI18n } from "dangofbt-native";
import { expect, open, test } from "nsh/test";

const fixture = "./fixtures/mocap.tsx";
const mode = `label:${NativeI18n.format("en", "settings-general-fk_settings-self_localization-title")}`;
const vmc = `label:${NativeI18n.format("en", "settings-osc-vmc-enable")}`;
const record = "id:settings-bvh";
const directory = "id:behavior-bvh-directory-input";
const clear = "id:behavior-bvh-directory-clear";

test("Tracking and Mocap use the active profile, while the BVH directory survives switching to VRChat", async () => {
  const app = await open(fixture, { width: 1280, height: 1600, platform: "linux", host: {} });
  await app.press(mode);
  await app.waitUntil(() => app.accessibility(mode)?.checked === "true");
  expect(app.accessibility(vmc)?.checked).toBe("false");
  await app.type(directory, "/tmp/takes");
  await app.press(record);
  await app.waitFor("text:events:1:mocapMode=true|1:bvhDirectory=/tmp/takes|/tmp/takes/");
  await app.host.send("navigate", "/settings/tracking");
  await app.waitUntil(() => !app.shows(record));
  expect(app.accessibility(mode)?.checked).toBe("true");
  await app.host.send("vrchat");
  await app.waitUntil(() => app.accessibility(mode)?.checked === "false");
  await app.press(mode);
  await app.waitUntil(() => app.accessibility(mode)?.checked === "true");
  await app.host.send("navigate", "/settings/osc/vmc");
  await app.waitFor(record);
  expect(app.accessibility(mode)?.checked).toBe("true");
  expect(app.accessibility(vmc)?.checked).toBe("false");
  expect(app.value(directory)).toBe("/tmp/takes");
  await app.press("id:settings-recenter-mocap");
  await app.press(vmc);
  await app.waitUntil(() => app.accessibility(vmc)?.checked === "true");
  expect(app.texts().find((text) => text.startsWith("events:"))).toBe(
    "events:1:mocapMode=true|1:bvhDirectory=/tmp/takes|/tmp/takes/|2:mocapMode=true|RecenterMocap|2:vmcEnabled=true",
  );
});

test("Settings can stop an external recording after a directory edit and show a late writer error", async () => {
  const app = await open(fixture, { width: 580, height: 980, platform: "linux", host: {} });
  await app.host.send("ui", { bvhRecording: true });
  await app.waitFor(`text:${NativeI18n.format("en", "bvh-recording")}`);
  expect(app.accessibility(record)?.name).toBe(NativeI18n.format("en", "bvh-stop_recording"));
  await app.type(directory, "/tmp/next");
  await app.press(record);
  await app.waitFor("text:events:1:bvhDirectory=/tmp/next|StopBvhRecording");
  await app.host.send("ui", { bvhRecording: false, bvhError: "Disk full" });
  await app.waitFor("text:Disk full");
  await app.host.send("ui", { bvhRecording: false, bvhError: "Failed to start BVH recording at /tmp/next: Permission denied" });
  await app.waitFor(`text:${NativeI18n.format("en", "bvh-open_error")}`);
  await app.press(clear);
  await app.waitUntil(() => app.value(directory) === "");
  await app.press(record);
  await app.waitFor("text:events:1:bvhDirectory=/tmp/next|StopBvhRecording|1:bvhDirectory=|/tmp/once.bvh");
});

test("Narrow Android settings offer a one-off BVH file without a directory picker or VMC", async () => {
  const app = await open(fixture, { width: 390, height: 844, platform: "android", host: {} });
  await app.waitFor(record);
  expect(app.shows("id:behavior-bvh-directory-browse")).toBe(false);
  for (const selector of [directory, record, "id:settings-recenter-mocap", vmc]) {
    const box = app.layout(selector)!;
    expect(box.x).toBeGreaterThanOrEqual(0);
    expect(box.x + box.width).toBeLessThanOrEqual(390);
  }
  await app.press(record);
  await app.waitFor("id:bvh-path");
  await app.type("id:bvh-path", "/sdcard/take.bvh");
  await app.press("id:bvh-path-start");
  await app.waitFor("text:events:/sdcard/take.bvh");
  expect(app.value(directory)).toBe("");
  expect(app.accessibility(vmc)?.checked).toBe("false");
  expect(app.accessibility(mode)?.checked).toBe("false");
});
