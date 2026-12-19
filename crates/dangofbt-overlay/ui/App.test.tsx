import { expect, open, test } from "nsh/test";

const options = { width: 800, height: 430, host: { handlers: { press: null } } };
const prompt = {
  prompt: { title: "准备校准", detail: "" },
  motion: null,
  buttons: [],
  tools: [],
  input_hint: "请在桌面应用中继续",
  placement: { opacity_percent: 100 },
};

test("calibration results post each action and give way to the reset countdown", async () => {
  const app = await open("./App.tsx", options);
  expect(app.texts()).toEqual([]);
  await app.host.send("panel", {
    ...prompt,
    prompt: { title: "校准结果", detail: "" },
    tools: [
      { action: "Details", label: "详情" },
      { action: "RetryUnapplied", label: "重新测量未应用的部位" },
    ],
    buttons: [
      { action: "Retry", label: "重新校准" },
      { action: "FullReset", label: "完全重置" },
      { action: "Exit", label: "退出" },
    ],
  });
  expect(app.shows(prompt.input_hint)).toBe(false);
  expect(app.layout("label:重新校准")).toMatchObject({ x: 42, y: 361, width: 228, height: 51 });
  for (const label of ["详情", "重新测量未应用的部位", "重新校准", "退出", "完全重置"]) {
    await app.press(`label:${label}`);
  }
  expect(app.host.posts()).toEqual([
    { name: "press", data: "Details" },
    { name: "press", data: "RetryUnapplied" },
    { name: "press", data: "Retry" },
    { name: "press", data: "Exit" },
    { name: "press", data: "FullReset" },
  ]);

  await app.host.send("panel", {
    ...prompt,
    prompt: { title: "3", detail: "完全重置" },
    buttons: [{ action: "Cancel", label: "取消" }],
  });
  expect(app.shows("校准结果")).toBe(false);
  expect(app.shows("详情")).toBe(false);
  expect(app.shows("label:完全重置")).toBe(false);
  expect(app.shows(prompt.input_hint)).toBe(false);
  expect(app.layout("label:取消")).toMatchObject({ x: 286, y: 361, width: 228, height: 51 });
  await app.press("label:取消", { position: { x: 114, y: 6.5 } });
  expect(app.host.posts()[5]).toEqual({ name: "press", data: "Cancel" });
});

test("a changing guide cue keeps four tools clear of the demonstration and the footer clickable", async () => {
  const app = await open("./App.tsx", options);
  const cue = {
    ...prompt,
    motion: "Step",
    tools: [
      { action: "Retry", label: "Fehlende Körperteile erneut vermessen" },
      { action: "Replay", label: "Wiederholen" },
      { action: "Pause", label: "Pausieren" },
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
