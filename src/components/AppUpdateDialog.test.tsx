import { expect, open, test } from "nsh/test";

const fixture = "./fixtures/appUpdateDialog.tsx";
const desktop = { width: 1024, height: 720, platform: "windows", reducedMotion: true } as const;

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
  expect(app.shows("text:/26\\.12\\.0-nightly\\.1 → v26\\.12\\.0-nightly\\.2/")).toBe(true);
  expect(app.shows("text:/Announcement Center/")).toBe(true);

  // Dismiss via Later -> TopBar pill stays visible and re-opens the modal.
  await app.press("id:app-update-later");
  await app.waitFor("id:app-update-dialog", { state: "gone" });
  expect(app.shows("id:topbar-update-pill")).toBe(true);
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

test("Windows Portable standalone blocks restarting while SteamVR is running", async () => {
  const app = await open(fixture, {
    ...desktop,
    host: {
      params: {
        locale: "en",
        mode: "windows-portable",
        steamvrRunning: true,
      },
    },
  });

  await app.waitFor("id:app-update-available-view");
  await app.press("id:app-update-download");
  await app.waitFor("id:app-update-ready-view");
  expect(app.shows("id:app-update-steamvr-deferred")).toBe(false);

  await app.press("id:app-update-restart-now");
  await app.waitFor("id:app-update-blocker-banner");
  expect(app.shows("text:nshInstall:0")).toBe(true);
});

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
