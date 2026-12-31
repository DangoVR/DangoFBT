import { expect, open, test } from "nsh/test";
import { displayVersion } from "../brand";

const fixture = "./fixtures/appUpdateDialog.tsx";
const desktop = { width: 1024, height: 720, platform: "windows", reducedMotion: true } as const;

test("A project release without a matching package opens notes, not an installer", async () => {
  const app = await open(fixture, {
    ...desktop, width: 390, height: 760, host: { params: { locale: "en", mode: "no-package" } },
  });
  await app.waitFor("id:app-update-available-view");
  expect(app.shows("text:/no package/")).toBe(true);
  const notes = app.layout("id:app-update-notes")!;
  expect(notes.x).toBeGreaterThan(0);
  expect(notes.x + notes.width).toBeLessThan(390);
  expect(app.shows("id:app-update-download")).toBe(false);
  await app.press("id:app-update-later");
  await app.waitFor("id:app-update-dialog", { state: "gone" });
  await app.press("id:topbar-update-pill");
  await app.waitFor("id:app-update-open-download");
  await app.press("id:app-update-open-download");
  await app.waitFor("text:https://updates.dangovr.dev/dangofbt/releases/v27.1.0-main.21/index.html");
  expect(app.shows("text:phase:no-platform-asset")).toBe(true);
});

test("Managed updates keep the distributor and copyable release URL visible when opening fails", async () => {
  const app = await open(fixture, {
    ...desktop, platform: "linux", host: { params: { locale: "en", mode: "managed" } },
  });
  await app.waitFor("id:app-update-manual-notice");
  expect(app.shows("id:app-update-manual-notice >> text:/Update through/")).toBe(true);
  expect(app.shows("id:app-update-download")).toBe(false);
  await app.press("id:app-update-open-download");
  await app.waitFor("id:app-update-open-error-copy");
  await app.press("id:app-update-open-error-copy");
  expect(app.clipboard()).toBe("https://updates.dangovr.dev/dangofbt/releases/v27.1.0-main.21/index.html");
  expect(app.shows("id:app-update-open-download")).toBe(true);
});

test("Main uses the short commit, never the build number or a missing SHA", () => {
  expect(displayVersion("26.12.0-main.65535", "ABCDEF0123456789")).toBe("main#abcdef01");
  expect(displayVersion("26.12.0-main.1", "unknown")).toBe("main");
  expect(displayVersion("26.12.0-main.1", null)).toBe("main");
  expect(displayVersion("26.12.0-beta.3", "abcdef01")).toBe("26.12.0-beta.3");
  expect(displayVersion("26.12.0", "abcdef01")).toBe("26.12.0");
});

test("Switching to an earlier beta requires confirmation and keeping Main preserves the subscription", async () => {
  const app = await open(fixture, { ...desktop, host: { params: { locale: "en", mode: "switch" } } });
  await app.waitFor("id:app-update-available-view");
  expect(app.shows("text:main#abc12345 → 26.12.0-beta.3")).toBe(true);
  expect(app.shows("text:/Older versions may not read your settings/")).toBe(true);
  expect(app.shows("id:update-switch-notice >> text:/channel-backups/")).toBe(true);
  expect(app.shows("text:/stay subscribed to Beta/")).toBe(true);
  await app.press("id:app-update-later");
  await app.waitFor("id:app-update-dialog", { state: "gone" });
  expect(app.shows("text:channel:beta")).toBe(true);
  expect(app.shows("id:topbar-update-pill >> text:Switch to 26.12.0-beta.3")).toBe(true);
  await app.press("id:topbar-update-pill");
  await app.press("id:app-update-download");
  await app.waitFor("id:app-update-downloading-view");
  await app.host.send("finishDownload", true);
  await app.waitFor("id:app-update-ready-view");
  expect(app.shows("text:Switch and restart")).toBe(true);
  expect(app.shows("text:Keep current version")).toBe(true);
  await app.press("id:app-update-not-now");
  await app.waitFor("id:app-update-dialog", { state: "gone" });
  expect(app.shows("text:handoff:0")).toBe(true);
  expect(app.shows("text:channel:beta")).toBe(true);
  await app.press("id:topbar-update-pill");
  await app.press("id:app-update-restart-now");
  await app.waitFor("text:handoff:1");
  await app.waitFor("text:quit:1");
});

test("startup check auto-opens update modal with Markdown notes, supports background download, re-opens when ready with SteamVR deferred notice, and restarts cleanly", async () => {
  const app = await open(fixture, {
    ...desktop,
    host: {
      params: {
        locale: "zh-Hans",
        mode: "windows-setup",
        steamvrRunning: true,
        connectedTrackers: 2,
      },
    },
  });

  // Startup background check opens the modal with version diff, size, and Markdown notes.
  await app.waitFor("id:app-update-dialog");
  await app.waitFor("id:app-update-available-view");
  expect(app.shows("text:主线版")).toBe(true);
  expect(app.shows("text:main#abc12345 → main#def67890")).toBe(true);
  expect(app.shows("text:/Announcement Center/")).toBe(true);
  expect(app.layout("id:app-update-notes")!.width).toBeGreaterThanOrEqual(580);

  // Dismiss via Later -> TopBar pill stays visible and re-opens the modal.
  await app.press("id:app-update-later");
  await app.waitFor("id:app-update-dialog", { state: "gone" });
  expect(app.shows("id:topbar-version-pill >> text:main#abc12345")).toBe(true);
  expect(app.shows("id:topbar-update-pill >> text:更新 main#def67890")).toBe(true);
  await app.press("id:topbar-update-pill");
  await app.waitFor("id:app-update-available-view");

  // Start download -> shows progress bar and continue-running message -> minimize to background.
  await app.press("id:app-update-download");
  await app.waitFor("id:app-update-downloading-view");
  expect(app.shows("id:app-update-progress")).toBe(true);
  expect(app.shows("id:app-update-progress-text")).toBe(true);

  await app.press("id:app-update-background");
  await app.waitFor("id:app-update-dialog", { state: "gone" });
  expect(app.shows("text:phase:downloading")).toBe(true);

  // Completing the background download automatically re-opens the Update Ready modal.
  await app.press("id:fixture-finish-download");
  await app.waitFor("id:app-update-ready-view");
  expect(app.shows("id:app-update-steamvr-deferred")).toBe(true);
  expect(app.shows("id:app-update-trackers-notice")).toBe(true);
  expect(app.shows("id:app-update-blocker-banner")).toBe(false);

  // Clicking Restart and install commits Windows Setup handoff and exits without blocking on SteamVR.
  await app.press("id:app-update-restart-now");
  await app.waitFor("text:handoff:1");
  await app.waitFor("text:quit:1");
});

test("suppressed modal stays hidden during onboarding and appears once onboarding completes", async () => {
  const app = await open(fixture, {
    ...desktop,
    host: {
      params: {
        locale: "en",
        mode: "windows-setup",
        suppressed: true,
      },
    },
  });

  await app.waitFor("text:phase:available");
  expect(app.shows("id:app-update-dialog")).toBe(false);

  await app.press("id:fixture-toggle-suppressed");
  await app.waitFor("id:app-update-dialog");
  expect(app.shows("id:app-update-available-view")).toBe(true);
});

for (const mode of ["windows-portable", "portable-switch"] as const) {
  test(`Windows Portable blocks restarting while SteamVR is running (${mode})`, async () => {
    const app = await open(fixture, {
      ...desktop,
      host: { params: { locale: "en", mode, steamvrRunning: true } },
    });
    await app.waitFor("id:app-update-available-view");
    if (mode === "portable-switch") {
      expect(app.shows("id:update-switch-notice >> text:/channel-backups/")).toBe(true);
    }
    await app.press("id:app-update-download");
    await app.waitFor("id:app-update-ready-view");
    expect(app.shows("id:app-update-steamvr-deferred")).toBe(false);
    await app.press("id:app-update-restart-now");
    await app.waitFor("id:app-update-blocker-banner");
    expect(app.shows("text:restart:0")).toBe(true);
    expect(app.shows("text:handoff:0")).toBe(true);
    await app.host.send("setBlockers", { steamvrRunning: false });
    await app.press("id:app-update-restart-now");
    await app.waitFor("text:restart:1");
    expect(app.shows(`text:handoff:${mode === "portable-switch" ? 1 : 0}`)).toBe(true);
  });
}

test("tracker confirmation is not bypassed after a recording blocker clears", async () => {
  const app = await open(fixture, {
    ...desktop,
    host: {
      params: {
        locale: "en",
        mode: "windows-setup",
        bvhRecording: true,
        connectedTrackers: 0,
      },
    },
  });

  await app.waitFor("id:app-update-available-view");
  await app.press("id:app-update-download");
  await app.waitFor("id:app-update-downloading-view");
  await app.host.send("finishDownload", true);
  await app.waitFor("id:app-update-ready-view");

  // Trackers connect while BVH recording is still blocking; pressing Restart shows the blocker banner and hides the tracker notice.
  await app.host.send("setBlockers", { bvhRecording: true, connectedTrackers: 3 });
  await app.press("id:app-update-restart-now");
  await app.waitFor("id:app-update-blocker-banner");
  expect(app.shows("id:app-update-trackers-notice")).toBe(false);
  expect(app.shows("text:handoff:0")).toBe(true);

  // Recording stops -> next Restart click must display the tracker warning first rather than bypassing confirmation!
  await app.host.send("setBlockers", { bvhRecording: false, connectedTrackers: 3 });
  await app.press("id:app-update-restart-now");
  await app.waitFor("id:app-update-trackers-notice");
  expect(app.shows("id:app-update-blocker-banner")).toBe(false);
  expect(app.shows("text:handoff:0")).toBe(true);

  // Now that the user sees the tracker warning, clicking Restart commits handoff cleanly.
  await app.press("id:app-update-restart-now");
  await app.waitFor("text:handoff:1");
  await app.waitFor("text:quit:1");
});

test("standalone onboarding route keeps update pill responsive while wizard mode suppresses both pill and modal, and failed downloads recover via Retry", async () => {
  // Standalone onboarding route (`alonePage: true`): pill is visible and opens the modal cleanly.
  const standalone = await open(fixture, {
    ...desktop,
    host: {
      params: {
        locale: "en",
        mode: "windows-setup",
        initialRoute: "/onboarding/trackers-assign",
        alonePage: true,
        failFirstDownload: true,
      },
    },
  });

  await standalone.waitFor("id:app-update-available-view");
  await standalone.press("id:app-update-later");
  await standalone.waitFor("id:app-update-dialog", { state: "gone" });
  expect(standalone.shows("id:topbar-update-pill")).toBe(true);
  await standalone.press("id:topbar-update-pill");
  await standalone.waitFor("id:app-update-available-view");

  // First download fails -> shows failed view -> Retry recovers cleanly into downloading -> ready.
  await standalone.press("id:app-update-download");
  await standalone.waitFor("id:app-update-failed-view");
  expect(standalone.shows("text:/connection interrupted/")).toBe(true);
  await standalone.press("id:app-update-retry");
  await standalone.waitFor("id:app-update-downloading-view");
  await standalone.host.send("finishDownload", true);
  await standalone.waitFor("id:app-update-ready-view");

  // Full wizard route (`alonePage: false`): both pill and modal stay suppressed.
  const wizard = await open(fixture, {
    ...desktop,
    host: {
      params: {
        locale: "en",
        mode: "windows-setup",
        initialRoute: "/onboarding/home",
        alonePage: false,
      },
    },
  });

  await wizard.waitFor("text:phase:available");
  expect(wizard.shows("id:topbar-update-pill")).toBe(false);
  expect(wizard.shows("id:app-update-dialog")).toBe(false);
});

test("[H1][L1] desktop package OTA dialog hides Cancel while downloading and uses honest Restart later wording once staged", async () => {
  const aboutFixture = "../pages/settings/fixtures/aboutUpdates.tsx";
  const app = await open(aboutFixture, {
    ...desktop,
    platform: "linux",
    host: { params: { locale: "en", mode: "package-ota", deferPackageDownload: true } },
  });

  await app.waitFor("id:about-updates-package-status");
  await app.press("id:about-updates-check");
  await app.waitFor("text:phase:available");
  await app.press("id:fixture-open-dialog");
  await app.waitFor("id:app-update-available-view");

  // Downloading a package must NOT show Cancel, while keeping Download in background.
  await app.press("id:app-update-download");
  await app.waitFor("id:app-update-downloading-view");
  expect(app.shows("id:app-update-background")).toBe(true);
  expect(app.shows("id:app-update-cancel")).toBe(false);

  // Once staged on desktop, show honest package-ready notice and "Restart later" button.
  await app.host.send("finishPackageDownload", true);
  await app.waitFor("id:app-update-ready-view");
  expect(app.shows("id:app-update-package-ready-notice")).toBe(true);
  expect(app.shows("text:/apply automatically on the next launch/")).toBe(true);
  expect(app.shows("text:/stays ready to install anytime/")).toBe(false);
  expect(app.shows("id:app-update-not-now >> text:Restart later")).toBe(true);
  expect(app.shows("text:Keep current version")).toBe(false);

  await app.press("id:app-update-not-now");
  await app.waitFor("id:app-update-dialog", { state: "gone" });
  expect(app.shows("text:phase:ready-to-install")).toBe(true);
});

test("[L1] desktop package channel-switch dialog never offers Keep current version after staging", async () => {
  const aboutFixture = "../pages/settings/fixtures/aboutUpdates.tsx";
  const app = await open(aboutFixture, {
    ...desktop,
    platform: "linux",
    host: { params: { locale: "en", mode: "package-switch-ota" } },
  });

  await app.waitFor("id:about-updates-package-status");
  await app.press("id:about-updates-check");
  await app.waitFor("text:phase:available");
  await app.press("id:fixture-open-dialog");
  await app.waitFor("id:app-update-available-view");
  expect(app.shows("id:app-update-dialog >> id:update-switch-notice")).toBe(true);
  expect(app.shows("id:app-update-dialog >> id:update-switch-notice >> text:/stay subscribed to Beta/")).toBe(true);
  expect(app.shows("id:app-update-dialog >> text:/channel-backups/")).toBe(false);
  expect(app.shows("id:app-update-later >> text:Keep current version")).toBe(true);

  await app.press("id:app-update-download");
  await app.waitFor("id:app-update-ready-view");
  expect(app.shows("id:app-update-package-ready-notice")).toBe(true);
  expect(app.shows("id:app-update-dialog >> id:about-updates-staged-package-notice")).toBe(false);
  expect(app.shows("id:app-update-not-now >> text:Restart later")).toBe(true);
  expect(app.shows("text:Keep current version")).toBe(false);
  expect(app.shows("id:app-update-restart-now >> text:Switch and restart")).toBe(true);
  await app.press("id:app-update-restart-now");
  await app.waitFor("text:pkgRestart:1");
});

test("AppUpdateDialog shows persistent staged-package notice when opened after switching to an up-to-date channel", async () => {
  const aboutFixture = "../pages/settings/fixtures/aboutUpdates.tsx";
  const app = await open(aboutFixture, {
    ...desktop,
    platform: "linux",
    host: { params: { locale: "en", mode: "package-switch-ota" } },
  });

  await app.waitFor("id:about-updates-package-status");
  await app.press("id:about-updates-check");
  await app.waitFor("text:phase:available");
  await app.press("id:about-updates-primary-action");
  await app.waitFor("text:phase:ready-to-install");

  await app.press("id:about-updates-channel");
  await app.waitFor("text:Stable");
  await app.press("text:Stable");
  await app.waitFor("text:channel:stable");
  await app.waitFor("text:phase:up-to-date");

  await app.press("id:fixture-open-dialog");
  await app.waitFor("id:app-update-dialog");
  expect(app.shows("id:app-update-dialog >> id:about-updates-staged-package-notice")).toBe(true);
  expect(app.shows("id:app-update-dialog >> id:about-updates-staged-package-notice >> text:/26\\.12\\.2-beta\\.25/")).toBe(true);
  expect(app.shows("id:app-update-dialog >> id:about-updates-staged-package-notice >> text:/Beta/")).toBe(true);
});
