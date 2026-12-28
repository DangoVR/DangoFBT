import { expect, test } from "nsh/test";
import {
  ConsoleCommandHistory,
  MAX_CONSOLE_COMMAND_HISTORY,
  recentUniqueCommands,
  WheelStepAccumulator,
} from "./consoleCommandHistory";

test("ConsoleCommandHistory preserves unsent draft and stops cleanly at both boundaries", () => {
  const history = new ConsoleCommandHistory();
  expect(history.navigate(true, "draft")).toBe(null);
  expect(history.navigate(false, "draft")).toBe(null);

  expect(history.recordSubmission("info")).toBe(true);
  expect(history.recordSubmission("status")).toBe(true);

  expect(history.navigate(true, "sta")).toBe("status");
  expect(history.navigate(true, "status")).toBe("info");
  // Boundary stop at oldest entry.
  expect(history.navigate(true, "info")).toBe(null);

  expect(history.navigate(false, "info")).toBe("status");
  expect(history.navigate(false, "status")).toBe("sta");
  // Boundary stop after restoring draft.
  expect(history.navigate(false, "sta")).toBe(null);
});

test("ConsoleCommandHistory deduplicates consecutive repeats only and bounds history to 100 entries", () => {
  const history = new ConsoleCommandHistory(["  ", "seed", ""]);
  expect(history.entries()).toEqual(["seed"]);

  expect(history.recordSubmission("   ")).toBe(false);
  expect(history.recordSubmission("seed")).toBe(false);
  expect(history.recordSubmission("scan")).toBe(true);
  expect(history.recordSubmission("seed")).toBe(true);
  expect(history.entries()).toEqual(["seed", "scan", "seed"]);
  expect(recentUniqueCommands(history.entries())).toEqual(["seed", "scan"]);

  const seeded = new ConsoleCommandHistory(
    Array.from({ length: MAX_CONSOLE_COMMAND_HISTORY + 15 }, (_, idx) => `cmd-${idx}`),
  );
  expect(seeded.entries()).toHaveLength(MAX_CONSOLE_COMMAND_HISTORY);
  expect(seeded.entries()[0]).toBe("cmd-15");
  expect(seeded.entries()[MAX_CONSOLE_COMMAND_HISTORY - 1]).toBe(`cmd-${MAX_CONSOLE_COMMAND_HISTORY + 14}`);

  expect(seeded.recordSubmission("cmd-latest")).toBe(true);
  expect(seeded.entries()).toHaveLength(MAX_CONSOLE_COMMAND_HISTORY);
  expect(seeded.entries()[0]).toBe("cmd-16");
  expect(seeded.entries()[MAX_CONSOLE_COMMAND_HISTORY - 1]).toBe("cmd-latest");
});

test("ConsoleCommandHistory preserves edited recalled command as the new draft", () => {
  const history = new ConsoleCommandHistory(["info", "reboot"]);

  expect(history.navigate(true, "partial")).toBe("reboot");
  // User edits the recalled entry, then moves older: edit becomes the new draft.
  expect(history.navigate(true, "reboot --fast")).toBe("reboot");
  expect(history.navigate(true, "reboot")).toBe("info");
  expect(history.navigate(false, "info")).toBe("reboot");
  expect(history.navigate(false, "reboot")).toBe("reboot --fast");

  // User recalls again, edits, then moves newer: exits navigation without overwriting edit.
  expect(history.navigate(true, "reboot --fast")).toBe("reboot");
  expect(history.navigate(false, "reboot --now")).toBe(null);
  expect(history.navigate(false, "reboot --now")).toBe(null);
});

test("ConsoleCommandHistory resets navigation on duplicate resubmission and resetNavigation", () => {
  const history = new ConsoleCommandHistory(["info", "status"]);

  expect(history.navigate(true, "")).toBe("status");
  expect(history.recordSubmission("status")).toBe(false);
  // Next Up must start from newest entry again rather than jumping to "info".
  expect(history.navigate(true, "")).toBe("status");

  history.resetNavigation();
  expect(history.navigate(false, "status")).toBe(null);
  expect(history.navigate(true, "draft")).toBe("status");
});

test("Separate ConsoleCommandHistory instances isolate per-port command history", () => {
  const com4 = new ConsoleCommandHistory();
  const receiver = new ConsoleCommandHistory();

  com4.recordSubmission("info");
  com4.recordSubmission("calib");
  receiver.recordSubmission("pair");

  expect(com4.entries()).toEqual(["info", "calib"]);
  expect(receiver.entries()).toEqual(["pair"]);
  expect(com4.navigate(true, "")).toBe("calib");
  expect(receiver.navigate(true, "")).toBe("pair");
});

test("WheelStepAccumulator filters axes, normalizes line vs points deltas, and resets on reversal", () => {
  const wheel = new WheelStepAccumulator();

  // Invalid or zero vertical deltas and horizontal-dominant gestures are ignored.
  expect(wheel.push(0, 0, "points")).toBe(null);
  expect(wheel.push(Number.NaN, -24, "points")).toBe(null);
  expect(wheel.push(0, Number.POSITIVE_INFINITY, "points")).toBe(null);
  expect(wheel.push(30, -10, "points")).toBe(null);

  // Fractional touchpad points accumulate until crossing 24pt.
  expect(wheel.push(0, -10, "points")).toBe(null);
  expect(wheel.push(0, -10, "points")).toBe(null);
  expect(wheel.push(0, -10, "points")).toBe("older");

  // Direction reversal discards opposite remainder.
  expect(wheel.push(0, 12, "points")).toBe(null);
  expect(wheel.push(0, 12, "points")).toBe("newer");

  // Large wheel notches clamp to a single step without leftover burst steps.
  expect(wheel.push(0, -120, "points")).toBe("older");
  expect(wheel.push(0, -10, "points")).toBe(null);

  wheel.reset();
  expect(wheel.push(0, -1, "lines")).toBe("older");
  expect(wheel.push(0, 3, "lines")).toBe("newer");
  expect(wheel.push(0, 0.5, "lines")).toBe(null);
});
