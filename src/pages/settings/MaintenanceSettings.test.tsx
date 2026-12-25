import { expect, open, test } from "nsh/test";
import type { Translate } from "../../store";
import { formatBundledDriverVersion } from "./MaintenanceSettings";

const mockT: Translate = (key, args) => {
  if (key === "settings-maintenance-driver-version_bundled") {
    return `Bundled v${String(args?.version ?? "")}`;
  }
  if (key === "settings-maintenance-driver-version_mismatch") {
    return `Registered v${String(args?.registered ?? "")} · Bundled v${String(args?.bundled ?? "")}`;
  }
  return key;
};

test("formatBundledDriverVersion distinguishes matching, mismatched, bundled-only, and missing versions", () => {
  expect(formatBundledDriverVersion(mockT, null)).toBeNull();
  expect(formatBundledDriverVersion(mockT, {
    bundledRegistered: false,
    bundledVersion: null,
    registeredVersion: null,
  })).toBeNull();

  expect(formatBundledDriverVersion(mockT, {
    bundledRegistered: true,
    bundledVersion: "0.3.2",
    registeredVersion: "0.3.2",
  })).toEqual({ text: "v0.3.2", mismatch: false });

  expect(formatBundledDriverVersion(mockT, {
    bundledRegistered: true,
    bundledVersion: "0.3.2",
    registeredVersion: "0.2.0",
  })).toEqual({ text: "Registered v0.2.0 · Bundled v0.3.2", mismatch: true });

  expect(formatBundledDriverVersion(mockT, {
    bundledRegistered: true,
    bundledVersion: "0.3.2",
    registeredVersion: null,
  })).toEqual({ text: "Bundled v0.3.2", mismatch: false });

  expect(formatBundledDriverVersion(mockT, {
    bundledRegistered: false,
    bundledVersion: "0.3.2",
    registeredVersion: null,
  })).toEqual({ text: "v0.3.2", mismatch: false });
});

test("MaintenanceSettings displays bundled, mismatched, and official SteamVR driver versions", async () => {
  const app = await open("./fixtures/maintenanceVersions.tsx", {
    width: 960,
    height: 800,
    platform: "windows",
    host: {},
  });

  await app.waitFor("id:maintenance-driver-rust-version");
  expect(app.accessibility("id:maintenance-driver-rust-version")?.name).toBe("v0.3.2");
  expect(app.accessibility("id:maintenance-driver-official-version")?.name).toBe("v0.14.1");

  await app.host.send("steamvr", { registeredVersion: "0.2.0", bundledVersion: "0.3.2", officialVersion: null });
  await app.press("id:maintenance-refresh");
  await app.waitFor("text:Registered v0.2.0 · Bundled v0.3.2");
  expect(app.accessibility("id:maintenance-driver-rust-version")?.name).toBe("Registered v0.2.0 · Bundled v0.3.2");
  expect(app.shows("id:maintenance-driver-official-version")).toBe(false);
});
