import { expect, test } from "nsh/test";
import {
  createExtensionRevocationsController,
  EXTENSION_REVOCATIONS_FRESH_MS,
  EXTENSION_REVOCATIONS_STARTUP_DELAY_MS,
  EXTENSION_REVOCATIONS_TRIAL_RETRY_MS,
  parseExtensionRevocationsResult,
} from "./extensionRevocations";

test("parseExtensionRevocationsResult normalizes status, sequence, and revoked IDs", () => {
  expect(parseExtensionRevocationsResult({
    status: "updated",
    sequence: 3,
    revokedInstalledIds: ["dev.pixelteam.a", "", 42],
  })).toEqual({
    status: "updated",
    sequence: 3,
    revokedInstalledIds: ["dev.pixelteam.a"],
  });

  expect(parseExtensionRevocationsResult({ status: "bogus" })).toEqual({
    status: "skipped",
    revokedInstalledIds: [],
  });
});

test("controller retries deferred_trial on startup, coalesces concurrent syncs, and respects install freshness", async () => {
  const scheduled: { delayMs: number; fn: () => void; cancelled: boolean }[] = [];
  let clock = 10_000;
  let calls = 0;
  const responses: unknown[] = [
    { status: "deferred_trial", revokedInstalledIds: [] },
    { status: "updated", sequence: 2, revokedInstalledIds: ["dev.pixelteam.tools"] },
    { status: "up_to_date", sequence: 2, revokedInstalledIds: ["dev.pixelteam.tools"] },
  ];

  const controller = createExtensionRevocationsController({
    enabled: true,
    now: () => clock,
    scheduleDelayed: (fn, delayMs) => {
      const entry = { delayMs, fn, cancelled: false };
      scheduled.push(entry);
      return () => { entry.cancelled = true; };
    },
    session: {
      async syncExtensionRevocations() {
        calls += 1;
        return responses.shift() ?? { status: "not_found", revokedInstalledIds: [] };
      },
    },
  });

  controller.maybeStartBackgroundSync();
  controller.maybeStartBackgroundSync();
  expect(scheduled.length).toBe(1);
  expect(scheduled[0]!.delayMs).toBe(EXTENSION_REVOCATIONS_STARTUP_DELAY_MS);

  // First attempt defers because an extension trial is active -> schedules retry.
  scheduled[0]!.fn();
  await Promise.resolve();
  await Promise.resolve();
  expect(calls).toBe(1);
  expect(scheduled.length).toBe(2);
  expect(scheduled[1]!.delayMs).toBe(EXTENSION_REVOCATIONS_TRIAL_RETRY_MS);
  expect(controller.revokedInstalledIds()).toEqual([]);

  // Retry succeeds -> updates revokedInstalledIds and records freshness timestamp.
  scheduled[1]!.fn();
  await Promise.resolve();
  await Promise.resolve();
  expect(calls).toBe(2);
  expect(controller.revokedInstalledIds()).toEqual(["dev.pixelteam.tools"]);

  // Within freshness window, ensureFreshForInstall does not trigger another fetch.
  clock += EXTENSION_REVOCATIONS_FRESH_MS - 1;
  await controller.ensureFreshForInstall();
  expect(calls).toBe(2);

  // After freshness window expires, ensureFreshForInstall triggers a fresh sync.
  clock += 2;
  await controller.ensureFreshForInstall();
  expect(calls).toBe(3);

  controller.dispose();
});

test("controller swallows network errors so offline installs are never blocked", async () => {
  const controller = createExtensionRevocationsController({
    enabled: true,
    session: {
      async syncExtensionRevocations() {
        throw new Error("offline");
      },
    },
  });

  await controller.ensureFreshForInstall();
  expect(await controller.syncNow()).toBeNull();
  expect(controller.revokedInstalledIds()).toEqual([]);
  controller.dispose();
});
