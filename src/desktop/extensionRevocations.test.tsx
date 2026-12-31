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

test("waitForSettledSync waits for deferred_trial retry completion, proceeds offline/404, and unblocks on dispose", async () => {
  // 1. Waits across deferred_trial retries until CRL sync settles to updated.
  const scheduled: { delayMs: number; fn: () => void; cancelled: boolean }[] = [];
  const responses: unknown[] = [
    { status: "deferred_trial", revokedInstalledIds: [] },
    { status: "updated", sequence: 4, revokedInstalledIds: ["dev.dangovr.dangofbt.slimenrf"] },
  ];
  const controller = createExtensionRevocationsController({
    enabled: true,
    scheduleDelayed: (fn, delayMs) => {
      const entry = { delayMs, fn, cancelled: false };
      scheduled.push(entry);
      return () => { entry.cancelled = true; };
    },
    session: {
      async syncExtensionRevocations() {
        return responses.shift() ?? { status: "up_to_date", revokedInstalledIds: [] };
      },
    },
  });

  let settled = false;
  let settledValue: unknown = "pending";
  const waitPromise = controller.waitForSettledSync().then((res) => {
    settled = true;
    settledValue = res;
    return res;
  });

  await Promise.resolve();
  await Promise.resolve();
  expect(settled).toBe(false);
  expect(scheduled.length).toBe(1);
  expect(scheduled[0]!.delayMs).toBe(EXTENSION_REVOCATIONS_TRIAL_RETRY_MS);

  scheduled[0]!.fn();
  const finalResult = await waitPromise;
  expect(settled).toBe(true);
  expect(settledValue).toEqual({
    status: "updated",
    sequence: 4,
    revokedInstalledIds: ["dev.dangovr.dangofbt.slimenrf"],
  });
  expect(finalResult).toEqual(settledValue);
  expect(controller.revokedInstalledIds()).toEqual(["dev.dangovr.dangofbt.slimenrf"]);
  controller.dispose();

  // 2. Offline errors and 404 not_found resolve immediately so offline startup proceeds.
  const offlineCtrl = createExtensionRevocationsController({
    enabled: true,
    session: {
      async syncExtensionRevocations() {
        throw new Error("network unreachable");
      },
    },
  });
  expect(await offlineCtrl.waitForSettledSync()).toBeNull();
  offlineCtrl.dispose();

  const notFoundCtrl = createExtensionRevocationsController({
    enabled: true,
    session: {
      async syncExtensionRevocations() {
        return { status: "not_found", revokedInstalledIds: [] };
      },
    },
  });
  expect(await notFoundCtrl.waitForSettledSync()).toEqual({
    status: "not_found",
    revokedInstalledIds: [],
  });
  notFoundCtrl.dispose();

  // 3. Disposing while waiting on a deferred_trial retry cancels the timer and resolves to null.
  const disposeScheduled: { delayMs: number; fn: () => void; cancelled: boolean }[] = [];
  const disposeCtrl = createExtensionRevocationsController({
    enabled: true,
    scheduleDelayed: (fn, delayMs) => {
      const entry = { delayMs, fn, cancelled: false };
      disposeScheduled.push(entry);
      return () => { entry.cancelled = true; };
    },
    session: {
      async syncExtensionRevocations() {
        return { status: "deferred_trial", revokedInstalledIds: [] };
      },
    },
  });
  const pendingDisposeWait = disposeCtrl.waitForSettledSync();
  await Promise.resolve();
  await Promise.resolve();
  expect(disposeScheduled.length).toBe(1);
  disposeCtrl.dispose();
  expect(disposeScheduled[0]!.cancelled).toBe(true);
  expect(await pendingDisposeWait).toBeNull();

  // 4. Exhausting all trial retries returns deferred_trial so caller does not preinstall on stale trust state.
  const exhaustScheduled: { delayMs: number; fn: () => void; cancelled: boolean }[] = [];
  const exhaustCtrl = createExtensionRevocationsController({
    enabled: true,
    scheduleDelayed: (fn, delayMs) => {
      const entry = { delayMs, fn, cancelled: false };
      exhaustScheduled.push(entry);
      return () => { entry.cancelled = true; };
    },
    session: {
      async syncExtensionRevocations() {
        return { status: "deferred_trial", revokedInstalledIds: [] };
      },
    },
  });
  const exhaustWait = exhaustCtrl.waitForSettledSync();
  for (let i = 0; i < 3; i += 1) {
    await Promise.resolve();
    await Promise.resolve();
    expect(exhaustScheduled.length).toBe(i + 1);
    exhaustScheduled[i]!.fn();
  }
  expect(await exhaustWait).toEqual({
    status: "deferred_trial",
    revokedInstalledIds: [],
  });
  exhaustCtrl.dispose();
});

test("dispose immediately resolves waitForSettledSync while initial syncExtensionRevocations is still pending", async () => {
  let resolveNativeSync!: (value: unknown) => void;
  let syncCalls = 0;
  const controller = createExtensionRevocationsController({
    enabled: true,
    session: {
      syncExtensionRevocations() {
        syncCalls += 1;
        return new Promise((resolve) => {
          resolveNativeSync = resolve;
        });
      },
    },
  });

  let settled = false;
  let settledValue: unknown = "pending";
  const waitPromise = controller.waitForSettledSync().then((res) => {
    settled = true;
    settledValue = res;
    return res;
  });

  expect(syncCalls).toBe(1);
  await Promise.resolve();
  expect(settled).toBe(false);

  // Disposing while the initial native sync call is still unresolved must unblock immediately.
  controller.dispose();
  const result = await waitPromise;
  expect(settled).toBe(true);
  expect(settledValue).toBeNull();
  expect(result).toBeNull();

  // Late completion of the abandoned native sync call has no effect.
  resolveNativeSync({
    status: "updated",
    sequence: 9,
    revokedInstalledIds: ["dev.dangovr.dangofbt.slimenrf"],
  });
  await Promise.resolve();
  await Promise.resolve();
  expect(controller.revokedInstalledIds()).toEqual([]);
});
