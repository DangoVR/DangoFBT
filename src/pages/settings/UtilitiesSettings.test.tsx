import { expect, open, test } from "nsh/test";

const tracker = "text:COM4 — SlimeNRF Tracker ProMicro (VID:1209 PID:7692)";
const portSelect = "label:Select a serial port";

test("Auto waits for a port choice on startup and after switching back from a manual connection", async () => {
  const app = await open("./fixtures/serialConsole.tsx", {
    width: 1200, height: 800, platform: "linux",
  });
  function expectWaiting() {
    expect(app.shows("id:serial-console-toolbar >> text:Auto")).toBe(true);
    expect(app.shows("id:serial-console-toolbar >> text:Select a serial port")).toBe(true);
    expect(app.shows("text:No serial device selected")).toBe(true);
    expect(app.enabled("id:serial-console-connect")).toBe(false);
    expect(app.enabled("id:serial-console-command-input")).toBe(false);
  }

  expectWaiting();
  await app.press(portSelect);
  await app.press(tracker);
  await app.waitFor("text:Connected");
  expect(app.enabled("id:serial-console-command-input")).toBe(true);

  await app.press(portSelect);
  await app.press("text:Auto");
  await app.waitFor("text:No serial device selected");
  expectWaiting();
});

test("reboot keeps the selected tracker while its port is absent and lets the user cancel recovery", async () => {
  const app = await open("./fixtures/serialConsole.tsx", {
    width: 1200, height: 800, platform: "windows", clock: {},
  });
  const input = "id:serial-console-command-input";
  await app.press(portSelect);
  await app.press(tracker);
  await app.waitFor("text:Connected");

  async function reboot() {
    await app.type(input, "reboot");
    await app.press("id:serial-console-command-send");
    await app.waitFor("text:Connection to serial lost. Reconnecting...");
    expect(app.shows(tracker)).toBe(true);
    expect(app.shows("text:Disconnect")).toBe(false);
    expect(app.enabled(input)).toBe(false);
  }

  await reboot();
  await app.clock!.runFor(2100);
  expect(app.shows("text:Connected")).toBe(true);
  expect(app.shows("text:/Reconnected to COM4/")).toBe(true);
  expect(app.shows("text:/Rebooting nRF/")).toBe(true);
  expect(app.enabled(input)).toBe(true);

  await reboot();
  await app.press("text:Cancel");
  await app.waitFor("text:Disconnected");
  expect(app.enabled("id:serial-console-connect")).toBe(false);
  await app.clock!.runFor(2100);
  await app.press("id:serial-console-connect");
  await app.waitFor("text:Connected");
  expect(app.shows(tracker)).toBe(true);
  await app.press("id:serial-console-disconnect");
  await app.waitFor("text:Disconnected");
  expect(app.shows(tracker)).toBe(true);
  expect(app.enabled("id:serial-console-connect")).toBe(true);
});

test("long USB receiver labels leave room for the baud readout", async () => {
  const app = await open("./fixtures/serialConsole.tsx", {
    width: 1200,
    height: 800,
    platform: "macos",
  });
  const toolbar = "id:serial-console-toolbar";
  const baudSelector = `${toolbar} >> text:115200 baud`;
  expect(app.shows(`${toolbar} >> text:Auto`)).toBe(true);
  expect(app.shows("id:serial-console-disconnect")).toBe(true);
  expect(app.shows("text:No serial device selected")).toBe(false);
  const portSelector = `${toolbar} >> text:/SlimeNRF Receiver USB Serial Interface/`;

  function checkToolbar() {
    const bounds = app.layout(toolbar)!;
    const baud = app.layout(baudSelector)!;
    const port = app.layout(portSelector)!;
    expect(baud).not.toBeNull();
    expect(port).not.toBeNull();
    expect(baud.hidden).toBe(false);
    expect(baud.clipped).toBe(false);
    expect(baud.width).toBeGreaterThan(0);
    expect(baud.x + baud.width).toBeLessThanOrEqual(bounds.x + bounds.width + 1);
    // The headless engine exposes text boxes, not the painted ellipsis.
    expect(port.width).toBeLessThanOrEqual(256);
    expect(port.x + port.width).toBeLessThanOrEqual(baud.x);
    return baud;
  }

  const normal = checkToolbar();
  // Check both sides of the settings breakpoint, including the narrowest desktop shell.
  for (const width of [900, 800]) {
    await app.setViewport(width, 800);
    const baud = checkToolbar();
    expect(baud.width).toBe(normal.width);
    expect(baud.height).toBe(normal.height);
  }
});

test("switching pages preserves per-port logs, clear persists, and Keep open exposes TopBar indicator with disconnect", async () => {
  const app = await open("./fixtures/serialConsole.tsx", {
    width: 1200,
    height: 800,
    platform: "windows",
  });
  const input = "id:serial-console-command-input";

  // 1. Connect COM4, emit device output, then switch to Home with Keep open OFF.
  await app.press(portSelect);
  await app.press(tracker);
  await app.waitFor("text:Connected");
  await app.type(input, "info");
  await app.press("id:serial-console-command-send");
  await app.waitFor("text:/Tracker ready/");

  await app.press("id:topbar-home");
  await app.waitFor("id:fixture-home-page");
  expect(app.layout("id:topbar-serial-pill")).toBeNull();

  // 2. Returning to Serial Console still displays COM4's previous logs and Disconnected marker.
  await app.press("id:fixture-back-to-serial");
  await app.waitFor("id:serial-console-page");
  expect(app.shows("text:/Tracker ready/")).toBe(true);
  expect(app.shows("text:/Disconnected/")).toBe(true);

  // 3. Enable Keep open, reconnect COM4, leave to Home -> TopBar pill appears and navigates back.
  await app.press("id:serial-console-keep-open");
  await app.press("id:serial-console-connect");
  await app.waitFor("text:Connected");

  await app.press("id:topbar-home");
  await app.waitFor("id:fixture-home-page");
  await app.waitFor("id:topbar-serial-pill");
  expect(app.shows("id:topbar-serial-open >> text:/COM4/")).toBe(true);

  await app.press("id:topbar-serial-open");
  await app.waitFor("id:serial-console-page");
  expect(app.shows("text:Connected")).toBe(true);
  expect(app.layout("id:topbar-serial-pill")).toBeNull();

  // 4. Leave to Home again and disconnect directly from TopBar pill.
  await app.press("id:topbar-home");
  await app.waitFor("id:topbar-serial-pill");
  await app.press("id:topbar-serial-disconnect");
  expect(app.layout("id:topbar-serial-pill")).toBeNull();

  // 5. Return to Serial Console, clear logs, leave and return -> cleared logs stay cleared.
  await app.press("id:fixture-back-to-serial");
  await app.waitFor("id:serial-console-page");
  expect(app.shows("text:/Tracker ready/")).toBe(true);
  await app.press("id:serial-console-clear");
  expect(app.shows("text:/Tracker ready/")).toBe(false);

  await app.press("id:topbar-home");
  await app.waitFor("id:fixture-home-page");
  await app.press("id:fixture-back-to-serial");
  await app.waitFor("id:serial-console-page");
  expect(app.shows("text:/Tracker ready/")).toBe(false);
});
