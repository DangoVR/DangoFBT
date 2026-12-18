import { expect, open, test } from "nsh/test";

const options = { width: 800, height: 430, host: { handlers: { press: null } } };
const prompt = {
  prompt: { title: "准备校准", detail: "" },
  motion: null,
  menu: null,
  buttons: [],
  tools: [],
  input_hint: "请在桌面应用中继续",
  placement: { opacity_percent: 100 },
};

test("the menu displays live metrics and posts the action under each controller target", async () => {
  const app = await open("./App.tsx", options);
  expect(app.texts()).toEqual([]);
  const home = {
    ...prompt,
    prompt: { title: "DangoFBT", detail: "" },
    menu: { metrics: [
      { label: "已连接", value: "6" },
      { label: "不可用", value: "1" },
      { label: "最低电量", value: "27%" },
    ] },
    tools: [
      { action: "Devices", label: "设备" },
      { action: "Results", label: "结果" },
      { action: "Settings", label: "显示设置" },
      { action: "ToggleTracking", label: "暂停追踪" },
    ],
    buttons: [
      { action: "Calibrate", label: "校准" },
      { action: "Resets", label: "重置" },
      { action: "Exit", label: "关闭" },
    ],
  };
  await app.host.send("panel", home);
  expect(app.shows("最低电量")).toBe(true);
  expect(app.shows("27%")).toBe(true);
  expect(app.shows(prompt.input_hint)).toBe(false);
  expect(app.layout("label:设备")).toMatchObject({ x: 42, y: 244, height: 62 });
  expect(app.layout("label:校准")).toMatchObject({ x: 42, y: 327, width: 228, height: 72 });
  for (const label of ["设备", "结果", "显示设置", "暂停追踪", "校准", "重置", "关闭"]) {
    await app.press(`label:${label}`);
  }
  expect(app.host.posts()).toEqual([
    { name: "press", data: "Devices" },
    { name: "press", data: "Results" },
    { name: "press", data: "Settings" },
    { name: "press", data: "ToggleTracking" },
    { name: "press", data: "Calibrate" },
    { name: "press", data: "Resets" },
    { name: "press", data: "Exit" },
  ]);

  await app.host.send("panel", {
    ...home,
    menu: { metrics: [{ label: "最低电量", value: "26%" }] },
    tools: home.tools.slice(0, 3),
  });
  expect(app.shows("26%")).toBe(true);
  expect(app.shows("27%")).toBe(false);
  expect(app.shows("暂停追踪")).toBe(false);
  await app.host.send("panel", { ...prompt, buttons: [{ action: "Back", label: "返回" }] });
  expect(app.shows("最低电量")).toBe(false);
  expect(app.shows("设备")).toBe(false);
  expect(app.shows("label:校准")).toBe(false);
  expect(app.shows(prompt.input_hint)).toBe(false);
  expect(app.layout("label:返回")).toMatchObject({ x: 286, y: 361, width: 228, height: 51 });
  await app.press("label:返回", { position: { x: 114, y: 6.5 } });
  expect(app.host.posts()[7]).toEqual({ name: "press", data: "Back" });
});

test("a changing guide cue keeps four tools clear of the demonstration and the footer clickable", async () => {
  const app = await open("./App.tsx", options);
  const cue = {
    ...prompt,
    motion: "Step",
    tools: [
      { action: "Retry", label: "Fehlende Körperteile erneut vermessen" },
      { action: "Replay", label: "Wiederholen" },
      { action: "Settings", label: "Einstellungen" },
      { action: "Back", label: "Zurück" },
    ],
    buttons: [{ action: "Cancel", label: "Abbrechen" }],
    placement: { opacity_percent: 40 },
  };
  await app.host.send("panel", { ...cue, motion: "Stand", prompt: { title: "Stillstehen", detail: "" } });
  expect(app.shows("Stillstehen")).toBe(true);
  await app.host.send("panel", cue);
  expect(app.layout("label:Fehlende Körperteile erneut vermessen")).toMatchObject({ x: 298, y: 20, width: 110, height: 51 });
  expect(app.layout("label:Zurück")).toMatchObject({ x: 658, y: 20, width: 110, height: 51 });
  await app.host.send("panel", { ...cue, motion: "Bend", prompt: { title: "Noch 2 Sekunden", detail: "" } });
  expect(app.shows("Noch 2 Sekunden")).toBe(true);
  expect(app.shows("准备校准")).toBe(false);
  expect(app.shows("Stillstehen")).toBe(false);
  await app.press("label:Abbrechen", { position: { x: 114, y: 6.5 } });
  expect(app.host.posts()).toEqual([{ name: "press", data: "Cancel" }]);
});

test("only a prompt without controls shows the host's input hint", async () => {
  const app = await open("./App.tsx", options);
  await app.host.send("panel", prompt);
  expect(app.shows(prompt.input_hint)).toBe(true);
  expect(app.layout("准备校准")!.y).toBeGreaterThanOrEqual(180);
  const label = "Fehlende Körperteile erneut vermessen";
  await app.host.send("panel", { ...prompt, tools: [{ label, action: "Retry" }] });
  expect(app.shows(prompt.input_hint)).toBe(false);
  expect(app.layout(`label:${label}`)).toMatchObject({ x: 286, y: 20, width: 228, height: 51 });
  await app.press(`label:${label}`);
  await app.host.send("panel", { ...prompt, tools: [{ label, action: "Replay" }] });
  await app.press(`label:${label}`);
  expect(app.host.posts()).toEqual([{ name: "press", data: "Retry" }, { name: "press", data: "Replay" }]);
  await app.host.send("panel", { ...prompt, input_hint: "" });
  expect(app.shows(label)).toBe(false);
  expect(app.shows(prompt.input_hint)).toBe(false);
  await app.host.send("panel", prompt);
  expect(app.shows(prompt.input_hint)).toBe(true);
});
