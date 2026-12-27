import { NativeI18n } from "dangofbt-native";
import { expect, open, test } from "nsh/test";
import type { DriverFallbackHandStatus, DriverFallbackStatus, RoutingMatrix } from "./settingsBackend";

const SIX_TRACKER_MATRIX: RoutingMatrix = {
  UpperChest: { driver: "on", vrchat: "off", vmc: "required" },
  Hip: { driver: "on", vrchat: "off", vmc: "required" },
  LeftUpperLeg: { driver: "on", vrchat: "off", vmc: "required" },
  RightUpperLeg: { driver: "on", vrchat: "off", vmc: "required" },
  LeftLowerLeg: { driver: "unsupported", vrchat: "unsupported", vmc: "required" },
  RightLowerLeg: { driver: "unsupported", vrchat: "unsupported", vmc: "required" },
  LeftFoot: { driver: "on", vrchat: "off", vmc: "required" },
  RightFoot: { driver: "on", vrchat: "off", vmc: "required" },
};

function makeHandStatus(overrides: Partial<DriverFallbackHandStatus> = {}): DriverFallbackHandStatus {
  return {
    availability: "unknown",
    state: "unavailable",
    reason: "none",
    controllerHardwareId: null,
    virtualHandSuppressed: false,
    skeletalHandActive: false,
    divergenceM: null,
    ...overrides,
  };
}

function makeFallbackStatus(
  negotiated: boolean,
  left: Partial<DriverFallbackHandStatus> = {},
  right: Partial<DriverFallbackHandStatus> = {},
): DriverFallbackStatus {
  return {
    negotiated,
    hookStatus: negotiated ? "active" : "peer_unsupported",
    left: makeHandStatus(left),
    right: makeHandStatus(right),
  };
}

test("DriverSettings distinguishes 0 output, sending count, foot-merge scoping, hand suppression, input-only, and offline states", async () => {
  const app = await open("./fixtures/driverStatus.tsx", { width: 1000, height: 900, platform: "linux", host: {} });
  await app.waitFor("id:driver-status-card");

  // Connected with 0 routed virtual trackers in Automatic mode: never claim trackers are being received.
  expect(app.accessibility("id:driver-connection-description")?.name).toBe(
    NativeI18n.format("en", "settings-driver-status-connection-no_trackers"),
  );
  expect(app.shows(`id:driver-output-status >> text:${NativeI18n.format("en", "settings-driver-status-badge-not_sending")}`)).toBe(true);
  expect(app.accessibility("id:driver-output-tracker-count")?.name).toBe(
    NativeI18n.format("en", "settings-driver-status-trackers-count", { count: 0 }),
  );
  expect(app.accessibility("id:driver-output-description")?.name).toBe(
    NativeI18n.format("en", "settings-driver-status-trackers-empty-auto"),
  );
  expect(app.accessibility("id:driver-foot-merge-note")).toBeNull();

  // Manual routing with 0 bones selected explains manual mode.
  await app.host.send("state", { values: { automaticRouting: false } });
  await app.waitFor(`id:driver-output-status >> text:${NativeI18n.format("en", "settings-driver-status-trackers-empty-manual")}`);

  // Hip-only output does not display the lower-leg/foot merge explanation.
  await app.host.send("state", { values: { automaticRouting: true }, routing: { Hip: { driver: "on" } } });
  await app.waitFor(`id:driver-output-status >> text:${NativeI18n.format("en", "settings-driver-status-trackers-count", { count: 1 })}`);
  expect(app.accessibility("id:driver-foot-merge-note")).toBeNull();

  // Sending 6 virtual trackers (with LeftFoot/RightFoot) shows exact count, bone list, and SteamVR merge explanation.
  await app.host.send("state", { routing: SIX_TRACKER_MATRIX });
  await app.waitFor(`id:driver-output-status >> text:${NativeI18n.format("en", "settings-driver-status-trackers-count", { count: 6 })}`);
  expect(app.accessibility("id:driver-connection-description")?.name).toBe(
    NativeI18n.format("en", "settings-driver-status-connection-connected"),
  );
  expect(app.shows(`id:driver-output-status >> text:${NativeI18n.format("en", "settings-routing-output-badge-sending")}`)).toBe(true);
  expect(app.accessibility("id:driver-foot-merge-note")?.name).toBe(
    NativeI18n.format("en", "settings-driver-foot_merge_note"),
  );
  expect(app.accessibility("id:driver-output-description")?.name).toContain(
    NativeI18n.format("en", "body_part-LEFT_FOOT"),
  );

  // Fallback enabled in config MUST NOT suppress virtual hands when the connected peer has not negotiated fallback.
  await app.host.send("state", {
    values: { driverControllerTrackingFallback: true },
    routing: { LeftHand: { driver: "on" }, RightHand: { driver: "on" }, Hip: { driver: "on" } },
    fallbackStatus: makeFallbackStatus(false),
  });
  await app.waitFor(`id:driver-output-status >> text:${NativeI18n.format("en", "settings-driver-status-trackers-count", { count: 3 })}`);

  // Single-side skeletal hand active suppresses only that hand even with fallback disabled.
  await app.host.send("state", {
    values: { driverControllerTrackingFallback: false },
    fallbackStatus: makeFallbackStatus(true, { skeletalHandActive: true }, { skeletalHandActive: false }),
  });
  await app.waitFor(`id:driver-output-status >> text:${NativeI18n.format("en", "settings-driver-status-trackers-count", { count: 2 })}`);
  expect(app.accessibility("id:driver-output-description")?.name).toContain(
    NativeI18n.format("en", "body_part-RIGHT_HAND"),
  );
  expect(app.accessibility("id:driver-output-description")?.name).not.toContain(
    NativeI18n.format("en", "body_part-LEFT_HAND"),
  );

  // Negotiated fallback with only hands routed suppresses both virtual hands, bringing output count to 0 ("Not sending").
  await app.host.send("state", {
    values: { automaticRouting: false, driverControllerTrackingFallback: true },
    routing: { LeftHand: { driver: "on" }, RightHand: { driver: "on" } },
    fallbackStatus: makeFallbackStatus(true, { virtualHandSuppressed: true }, { virtualHandSuppressed: true }),
  });
  await app.waitFor(`id:driver-output-status >> text:${NativeI18n.format("en", "settings-driver-status-trackers-count", { count: 0 })}`);
  expect(app.shows(`id:driver-output-status >> text:${NativeI18n.format("en", "settings-driver-status-badge-not_sending")}`)).toBe(true);
  expect(app.accessibility("id:driver-connection-description")?.name).toBe(
    NativeI18n.format("en", "settings-driver-status-connection-no_trackers"),
  );

  // Disabling tracker output switches connection copy to input-only and marks virtual trackers Off.
  await app.host.send("state", { values: { driverTrackerOutput: false, driverControllerTrackingFallback: false } });
  await app.waitFor(`id:driver-connection-status >> text:${NativeI18n.format("en", "settings-driver-status-connection-input_only")}`);
  expect(app.accessibility("id:driver-output-description")?.name).toBe(
    NativeI18n.format("en", "settings-driver-status-trackers-off"),
  );
  expect(app.accessibility("id:driver-output-tracker-count")).toBeNull();
  expect(app.accessibility("id:driver-foot-merge-note")).toBeNull();

  // Null routing matrix while connected with tracker output enabled omits the live tracker row instead of showing a bogus 0.
  await app.host.send("state", { values: { driverTrackerOutput: true }, routing: null });
  await app.waitFor(`id:driver-connection-status >> text:${NativeI18n.format("en", "settings-driver-status-connection-connected")}`);
  expect(app.accessibility("id:driver-output-status")).toBeNull();

  // Waiting, disabled, and unavailable states hide the live virtual tracker row.
  for (const state of ["waiting", "disabled", "unavailable"] as const) {
    await app.host.send("state", { binding: state, routing: {} });
    await app.waitFor(`id:driver-connection-status >> text:${NativeI18n.format("en", `settings-driver-status-connection-${state}`)}`);
    expect(app.accessibility("id:driver-output-status")).toBeNull();
  }
});

test("RoutingSettings Legs group explains virtual-tracker foot merging on desktop and narrow mobile", async () => {
  for (const viewport of [
    { width: 1000, height: 900, platform: "linux" as const },
    { width: 390, height: 844, platform: "android" as const },
  ]) {
    const app = await open("./fixtures/driverStatus.tsx", { ...viewport, host: {} });
    await app.host.send("state", { view: "routing", routing: SIX_TRACKER_MATRIX });
    await app.waitFor("id:routing-legs-foot-merge-note");
    expect(app.accessibility("id:routing-legs-foot-merge-note")?.name).toBe(
      NativeI18n.format("en", "settings-routing-legs-foot_merge_note"),
    );
  }
});

test("Zero virtual tracker count formats as 0 (not 1) in French, Brazilian Portuguese, and Arabic", () => {
  expect(NativeI18n.format("fr", "settings-driver-status-trackers-count", { count: 0 })).toContain("0");
  expect(NativeI18n.format("fr", "settings-driver-status-trackers-count", { count: 0 })).not.toContain("1");
  expect(NativeI18n.format("fr", "settings-driver-status-trackers-count", { count: 1 })).toContain("1");

  expect(NativeI18n.format("pt-BR", "settings-driver-status-trackers-count", { count: 0 })).toContain("0");
  expect(NativeI18n.format("pt-BR", "settings-driver-status-trackers-count", { count: 0 })).not.toContain("1");
  expect(NativeI18n.format("pt-BR", "settings-driver-status-trackers-count", { count: 1 })).toContain("1");

  expect(NativeI18n.format("ar", "settings-driver-status-trackers-count", { count: 0 })).toContain("0");
  expect(NativeI18n.format("zh-Hans", "settings-driver-status-trackers-count", { count: 0 })).toBe("0 个虚拟追踪器");
  expect(NativeI18n.format("zh-Hans", "settings-driver-status-trackers-count", { count: 6 })).toBe("6 个虚拟追踪器");
});
