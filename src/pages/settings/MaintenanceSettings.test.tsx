import { expect, open, test } from "nsh/test";
import type { Translate } from "../../store";
import { formatBundledDriverVersion, formatUnregisterAllFeedback } from "./MaintenanceSettings";

type StandIns = Record<string, Record<string, {} | null | ((...args: never[]) => unknown)>>;

interface DialogOptions {
  title: string;
  description?: string;
  actions: { id: string; label: string; role?: string }[];
}

function dialogs(answers: string[]) {
  const asked: DialogOptions[] = [];
  const modules: StandIns = {
    "nsh/base": {
      "AlertDialog.show": async (options: DialogOptions) => {
        asked.push(options);
        return { action: answers.shift() ?? null, value: null };
      },
    },
  };
  return { asked, modules };
}

const mockT: Translate = (key, args) => {
  if (key === "settings-maintenance-driver-version_bundled") {
    return `Bundled v${String(args?.version ?? "")}`;
  }
  if (key === "settings-maintenance-driver-version_mismatch") {
    return `Registered v${String(args?.registered ?? "")} · Bundled v${String(args?.bundled ?? "")}`;
  }
  if (key === "settings-maintenance-unregister_all-success") {
    return "All integrations unregistered.";
  }
  if (key === "settings-maintenance-unregister_all-partial") {
    return `Partial failure: ${String(args?.details ?? "")}`;
  }
  if (key === "settings-maintenance-unregister_all-failed") {
    return `All failed: ${String(args?.details ?? "")}`;
  }
  if (key === "settings-maintenance-unregister_all-step-driver") return "SteamVR driver";
  if (key === "settings-maintenance-unregister_all-step-steamvr_autolaunch") return "Start with SteamVR";
  if (key === "settings-maintenance-unregister_all-step-launch_at_login") return "Launch at Login";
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

test("formatUnregisterAllFeedback separates full success, partial completion, and all-failed outcomes", () => {
  expect(
    formatUnregisterAllFeedback(mockT, {
      steamvrDriver: { status: "ok" },
      steamvrAutolaunch: { status: "ok" },
      launchAtLogin: { status: "skipped" },
      allSucceeded: true,
    }),
  ).toEqual({ message: "All integrations unregistered.", tone: "neutral" });

  expect(
    formatUnregisterAllFeedback(mockT, {
      steamvrDriver: { status: "failed", detail: "SteamVR is running" },
      steamvrAutolaunch: { status: "ok" },
      launchAtLogin: { status: "failed" },
      allSucceeded: false,
    }),
  ).toEqual({
    message: "Partial failure: SteamVR driver: SteamVR is running; Launch at Login",
    tone: "warning",
  });

  // When zero applicable steps succeeded, never claim that other steps completed.
  expect(
    formatUnregisterAllFeedback(mockT, {
      steamvrDriver: { status: "skipped" },
      steamvrAutolaunch: { status: "skipped" },
      launchAtLogin: { status: "failed", detail: "Permission denied" },
      allSucceeded: false,
    }),
  ).toEqual({
    message: "All failed: Launch at Login: Permission denied",
    tone: "warning",
  });
});

test("MaintenanceSettings exports config backup with and without media toggle and handles cancel/count-only results", async () => {
  const app = await open("./fixtures/maintenanceVersions.tsx", {
    width: 960,
    height: 1100,
    platform: "windows",
    host: {},
  });

  await app.waitFor("id:maintenance-backup-export");

  // Default export omits media.
  await app.press("id:maintenance-backup-export");
  await app.waitFor("id:maintenance-feedback");
  expect(app.accessibility("id:maintenance-calls")?.name).toContain("export:false");
  expect(app.shows("text:Exported 6 file(s) to C:/Backups/dangofbt-backup.zip.")).toBe(true);

  // Toggling include-media forwards includeMedia: true.
  await app.press("id:maintenance-backup-include-media");
  await app.press("id:maintenance-backup-export");
  await app.waitFor("text:Exported 9 file(s) to C:/Backups/dangofbt-backup.zip.");
  expect(app.accessibility("id:maintenance-calls")?.name).toContain("export:true");

  // Count-only result (when path is null) displays the count-only message.
  await app.host.send("setExportResult", {
    path: null,
    fileCount: 7,
    mediaFileCount: 0,
    hasNshStorage: false,
    totalBytes: 2048,
  });
  await app.press("id:maintenance-backup-export");
  await app.waitFor("text:Exported configuration backup (7 file(s)).");

  // Cancelled save dialog returns null and leaves no feedback card visible.
  await app.host.send("setExportResult", null);
  await app.press("id:maintenance-backup-export");
  await app.waitUntil(() => !app.shows("id:maintenance-feedback"));
});

test("MaintenanceSettings imports config backup through confirmation dialog preview and handles cancel, restore, and partial storage warning", async () => {
  const dialog = dialogs(["cancel", "import", "import"]);
  const app = await open("./fixtures/maintenanceVersions.tsx", {
    width: 960,
    height: 1100,
    platform: "windows",
    modules: dialog.modules,
    host: {},
  });

  await app.waitFor("id:maintenance-backup-import");

  // First attempt: user cancels after seeing backup preview details.
  await app.press("id:maintenance-backup-import");
  await app.waitUntil(() => dialog.asked.length === 1);
  expect(dialog.asked[0]?.title).toBe("Restore configuration backup?");
  expect(dialog.asked[0]?.description).toContain("26.12.0-beta.9");
  expect(dialog.asked[0]?.description).toContain("8 file(s)");
  expect(dialog.asked[0]?.description).toContain("2 media file(s)");
  expect(app.accessibility("id:maintenance-calls")?.name).toContain("inspect:C:/Backups/restore.zip");
  expect(app.accessibility("id:maintenance-calls")?.name).not.toContain("import:");
  expect(app.shows("id:maintenance-feedback")).toBe(false);

  // Second attempt: user confirms restore -> import runs and feedback reports restored count.
  await app.press("id:maintenance-backup-import");
  await app.waitFor("id:maintenance-feedback");
  expect(dialog.asked.length).toBe(2);
  expect(app.accessibility("id:maintenance-calls")?.name).toContain("import:C:/Backups/restore.zip");
  expect(
    app.shows("text:Restored 8 file(s) from backup. A safety copy of your previous settings was saved automatically."),
  ).toBe(true);

  // Third attempt: native restore succeeds with a Storage warning -> shows partial-restore warning.
  await app.host.send("setImportStorageWarning", "dangofbt.blob: ERR_NSH_QUOTA_EXCEEDED");
  await app.press("id:maintenance-backup-import");
  await app.waitFor(
    "text:Restored 8 file(s) from backup, but some local app storage entries could not be restored: dangofbt.blob: ERR_NSH_QUOTA_EXCEEDED. A safety copy of your previous settings was saved automatically.",
  );
});

test("MaintenanceSettings unregisters all integrations with accurate confirmation, full success, partial failure, and all-failed reporting", async () => {
  const dialog = dialogs(["cancel", "unregister", "unregister", "unregister"]);
  const app = await open("./fixtures/maintenanceVersions.tsx", {
    width: 960,
    height: 1200,
    platform: "windows",
    modules: dialog.modules,
    host: {},
  });

  await app.waitFor("id:maintenance-unregister-all");

  // Cancelling the dialog skips unregisterAllIntegrations and confirmation promises profiles/calibration, not all settings.
  await app.press("id:maintenance-unregister-all");
  await app.waitUntil(() => dialog.asked.length === 1);
  expect(dialog.asked[0]?.title).toBe("Unregister all system integrations?");
  expect(dialog.asked[0]?.description).toContain("Your user profiles, calibration, and personal data remain untouched.");
  expect(dialog.asked[0]?.description).not.toContain("settings remain untouched");
  expect(app.accessibility("id:maintenance-calls")?.name).toBe("none");

  // Confirming with all steps succeeding shows the full-success message.
  await app.press("id:maintenance-unregister-all");
  await app.waitFor("id:maintenance-feedback");
  expect(app.accessibility("id:maintenance-calls")?.name).toBe("unregisterAll");
  expect(
    app.shows("text:Unregistered all system integrations. Your profiles, calibration, and personal data were not modified."),
  ).toBe(true);

  // Confirming with SteamVR running reports partial failure details cleanly.
  await app.host.send("setUnregisterResult", {
    steamvrDriver: { status: "failed", detail: "SteamVR is currently running" },
    steamvrAutolaunch: { status: "ok" },
    launchAtLogin: { status: "ok" },
    allSucceeded: false,
  });
  await app.press("id:maintenance-unregister-all");
  await app.waitFor(
    "text:Some system integrations could not be unregistered: SteamVR driver: SteamVR is currently running. Other steps completed, and your personal data was not modified.",
  );

  // Confirming when every applicable step fails uses the all-failed copy without claiming other steps completed.
  await app.host.send("setUnregisterResult", {
    steamvrDriver: { status: "failed", detail: "SteamVR is running" },
    steamvrAutolaunch: { status: "failed", detail: "OpenVR busy" },
    launchAtLogin: { status: "failed", detail: "Registry access denied" },
    allSucceeded: false,
  });
  await app.press("id:maintenance-unregister-all");
  await app.waitFor(
    "text:Could not unregister system integrations: SteamVR driver: SteamVR is running; Start with SteamVR: OpenVR busy; Launch at Login: Registry access denied. Your profiles, calibration, and personal data were not modified.",
  );
});

test("MaintenanceSettings renders backup-only mobile copy, hides desktop export, and imports backups on Android", async () => {
  const dialog = dialogs(["import"]);
  const app = await open("./fixtures/maintenanceVersions.tsx", {
    width: 412,
    height: 860,
    platform: "android",
    modules: dialog.modules,
    host: { params: { mobileBackupOnly: true } },
  });

  await app.waitFor("id:maintenance-backup-import");
  expect(app.accessibility("id:maintenance-description")?.name).toBe(
    "Restore your profiles, tracker assignments, and app settings from a portable .zip backup created on desktop.",
  );
  expect(app.shows("text:CONFIGURATION BACKUP")).toBe(true);
  expect(app.shows("id:maintenance-backup-export")).toBe(false);
  expect(app.shows("id:maintenance-backup-include-media")).toBe(false);
  expect(app.shows("id:maintenance-unregister-all")).toBe(false);

  await app.press("id:maintenance-backup-import");
  await app.waitFor("id:maintenance-feedback");
  expect(app.accessibility("id:maintenance-calls")?.name).toContain("import:mobile-restore.zip");
  expect(
    app.shows("text:Restored 8 file(s) from backup. A safety copy of your previous settings was saved automatically."),
  ).toBe(true);
});

test("MaintenanceSettings shows launch-at-login-only unregister copy on macOS without SteamVR or Flatpak claims", async () => {
  const dialog = dialogs(["cancel", "unregister"]);
  const app = await open("./fixtures/maintenanceVersions.tsx", {
    width: 960,
    height: 1100,
    platform: "macos",
    modules: dialog.modules,
    host: { params: { macosLoginOnly: true } },
  });

  await app.waitFor("id:maintenance-unregister-all");
  expect(
    app.shows(
      "text:Prepare this installation for removal by turning off Launch at Login. Your calibration, profiles, and user data are never deleted.",
    ),
  ).toBe(true);
  expect(
    app.shows("text:Removes OS and SteamVR registrations while keeping all personal data and profiles intact."),
  ).toBe(false);

  // Cancel confirmation and verify copy makes no SteamVR or Flatpak promises.
  await app.press("id:maintenance-unregister-all");
  await app.waitUntil(() => dialog.asked.length === 1);
  expect(dialog.asked[0]?.title).toBe("Unregister all system integrations?");
  expect(dialog.asked[0]?.description).toBe(
    "This will turn off Launch at Login. Your user profiles, calibration, and personal data remain untouched.",
  );
  expect(dialog.asked[0]?.description).not.toContain("SteamVR");
  expect(dialog.asked[0]?.description).not.toContain("Flatpak");
  expect(app.accessibility("id:maintenance-calls")?.name).toBe("none");

  // Confirming runs unregisterAllIntegrations and shows success feedback.
  await app.press("id:maintenance-unregister-all");
  await app.waitFor("id:maintenance-feedback");
  expect(app.accessibility("id:maintenance-calls")?.name).toBe("unregisterAll");
  expect(
    app.shows("text:Unregistered all system integrations. Your profiles, calibration, and personal data were not modified."),
  ).toBe(true);
});
