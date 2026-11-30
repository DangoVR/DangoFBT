import { expect, open, test } from "nsh/test";

test("long USB receiver labels leave room for the baud readout", async () => {
  const app = await open("./fixtures/serialConsole.tsx", {
    width: 1200,
    height: 800,
    platform: "macos",
  });
  const toolbar = "id:serial-console-toolbar";
  const baudSelector = `${toolbar} >> text:115200 baud`;
  expect(app.shows(`${toolbar} >> text:Auto`)).toBe(true);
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
