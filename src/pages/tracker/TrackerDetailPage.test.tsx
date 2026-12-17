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

test("Tracker details show the reported UF2 version only while available", async () => {
  const app = await open("../../test/fixtures/manualMounting.tsx", {
    width: 1280, height: 940, platform: "linux", host: {},
  });
  await app.waitFor("Firmware version");
  expect(app.shows("Bootloader")).toBe(false);
  expect(app.accessibility("id:firmware-refresh")).toBeNull();
  await app.host.send("details", { bootloaderVersion: "0.11.0" });
  await app.waitFor("UF2 0.11.0");
  expect(app.shows("Bootloader")).toBe(true);
  await app.host.send("details", { bootloaderVersion: "0.12.1" });
  await app.waitFor("UF2 0.12.1");
  await app.host.send("details", {});
  await app.waitUntil(() => !app.shows("Bootloader"));
  expect(app.shows("UF2 0.12.1")).toBe(false);
});

test("firmware details refresh only the selected device and retain its data until a reply", async () => {
  const app = await open("../../test/fixtures/deviceFirmware.tsx", {
    width: 1120, height: 920, platform: "linux", host: {},
  });
  for (const dongle of [false, true]) {
    if (dongle) await app.host.send("dongle", true);
    const target = dongle ? "promicro_nrf52840/nrf52840/receiver_cdc_usb" : "xiao_ble/nrf54l15/cpuapp/sense_ext_ant_spi_imu";
    await app.waitFor(target);
    expect(app.shows(dongle ? "UF2 0.11.0" : "MCUboot")).toBe(true);
    expect(app.shows("12/17/2026 08:04:31")).toBe(true);
    expect(app.shows("196608 B")).toBe(true);
    expect(app.shows("0x00027000")).toBe(true);
    const texts = app.texts();
    expect(texts[texts.indexOf("Protocol Version") + 1]).toBe("2");
    expect(texts[texts.indexOf("OTA protocol") + 1]).toBe("4");
    const card = app.layout("id:device-hardware")!;
    const board = app.layout("id:firmware-target")!;
    expect(board.x).toBeGreaterThan(card.x);
    expect(board.x + board.width).toBeLessThan(card.x + card.width);
    if (!dongle) expect(board.height).toBeGreaterThan(20);

    await app.press("label:Refresh firmware info");
    await app.waitFor("Refreshing…");
    expect(app.enabled("id:firmware-refresh")).toBe(false);
    expect(app.shows("1.2.3")).toBe(true);
    await app.host.send("result", dongle ? "success" : "failed");
    await app.waitFor(dongle ? "Info refreshed" : "Refresh failed");
    expect(app.enabled("id:firmware-refresh")).toBe(true);
    expect(app.shows(dongle ? "1.2.4" : "1.2.3")).toBe(true);
    expect(app.shows(target)).toBe(true);
  }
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
