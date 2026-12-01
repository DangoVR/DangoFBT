import { expect, test } from "nsh/test";
import {
  formatSerialTimestamp,
  parseSerialLogLine,
  passesSerialLevel,
  serialModuleColor,
} from "./serialLogParser";

test("parseSerialLogLine parses Zephyr and ESP firmware log prefixes while preserving ANSI message", () => {
  const zephyr = parseSerialLogLine("[00:01:23.456,000] <inf> esb_event: Total TPS: 294");
  expect(zephyr.level).toBe("info");
  expect(zephyr.module).toBe("esb_event");
  expect(zephyr.message).toBe("Total TPS: 294");

  const zephyrAnsi = parseSerialLogLine("\x1b[33m[00:00:01.000,000] <wrn> status: \x1b[31mLow battery\x1b[0m");
  expect(zephyrAnsi.level).toBe("warn");
  expect(zephyrAnsi.module).toBe("status");
  expect(zephyrAnsi.message).toBe("\x1b[31mLow battery\x1b[0m");

  const esp = parseSerialLogLine("...[ERROR] [Sensor] IMU init failed");
  expect(esp.level).toBe("error");
  expect(esp.module).toBe("Sensor");
  expect(esp.message).toBe("IMU init failed");

  const raw = parseSerialLogLine("*** Styria SlimeNRF Receiver ***");
  expect(raw.level).toBe(null);
  expect(raw.module).toBe(null);
  expect(raw.message).toBe("*** Styria SlimeNRF Receiver ***");
});

test("passesSerialLevel filters structured levels and always passes unparsed lines", () => {
  expect(passesSerialLevel(null, "error")).toBe(true);
  expect(passesSerialLevel("debug", "debug")).toBe(true);
  expect(passesSerialLevel("debug", "info")).toBe(false);
  expect(passesSerialLevel("warn", "info")).toBe(true);
  expect(passesSerialLevel("error", "warn")).toBe(true);
  expect(passesSerialLevel("trace", "all")).toBe(true);
});

test("serialModuleColor is deterministic and formatSerialTimestamp formats HH:MM:SS.mmm", () => {
  expect(serialModuleColor("esb_event")).toBe(serialModuleColor("esb_event"));
  expect(formatSerialTimestamp(0)).toBe("--:--:--.---");
  expect(formatSerialTimestamp(Date.now())).toMatch(/^\d{2}:\d{2}:\d{2}\.\d{3}$/);
});
