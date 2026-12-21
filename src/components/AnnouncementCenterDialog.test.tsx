import { expect, open, test } from "nsh/test";

test("Desktop Announcement Center renders unread badge, master-detail split, explicit mark-read, and error recovery", async () => {
  const app = await open("./fixtures/announcementCenter.tsx", {
    width: 1280,
    height: 800,
    platform: "linux",
  });

  await app.waitFor("id:topbar-announcements");
  await app.waitFor("id:topbar-announcements-badge");
  expect(app.texts()).toContain("1");

  await app.press("id:topbar-announcements");
  await app.waitFor("id:announcements-dialog");
  await app.waitFor("id:announcements-list-pane");
  await app.waitFor("id:announcements-detail-pane");
  await app.waitFor("text:Winter Nightly Preview");
  await app.waitFor("id:announcements-new-badge");

  // Switching to a read item does NOT auto-mark the unread item read.
  await app.press("id:announcement-row-read-v1");
  await app.waitFor("text:Earlier maintenance has completed.");
  expect(app.layout("id:topbar-announcements-badge")).not.toBeNull();

  // Collapsing and expanding read announcements works cleanly.
  await app.press("id:announcements-toggle-read");
  expect(app.layout("id:announcement-row-read-v1")).toBeNull();
  await app.press("id:announcements-toggle-read");
  await app.waitFor("id:announcement-row-read-v1");

  // Returning to unread item and clicking explicit Mark as read clears unread badge.
  await app.press("id:announcement-row-unread-event");
  await app.waitFor("id:announcements-mark-read");
  await app.press("id:announcements-mark-read");
  await app.waitFor("text:Read");
  expect(app.layout("id:topbar-announcements-badge")).toBeNull();
  expect(app.layout("id:announcements-new-badge")).toBeNull();

  await app.press("id:announcements-close");
  expect(app.layout("id:announcements-dialog")).toBeNull();

  // Manual refresh failure surfaces non-blocking error banner while keeping cached items,
  // and clicking Retry in the error banner recovers cleanly.
  await app.press("id:fixture-toggle-fail");
  await app.press("id:topbar-announcements");
  await app.waitFor("id:announcements-dialog");
  await app.press("id:announcements-refresh");
  await app.waitFor("id:announcements-error");
  await app.waitFor("id:announcements-error-retry");
  await app.waitFor("text:Winter Nightly Preview");

  await app.press("id:announcements-close");
  await app.press("id:fixture-toggle-fail");
  await app.press("id:topbar-announcements");
  await app.waitFor("id:announcements-dialog");
  await app.waitFor("id:announcements-error-retry");
  await app.press("id:announcements-error-retry");
  await app.waitFor("text:Winter Nightly Preview");
  expect(app.layout("id:announcements-error")).toBeNull();
});

test("Compact Announcement Center navigates between list and detail views cleanly", async () => {
  const app = await open("./fixtures/announcementCenter.tsx", {
    width: 360,
    height: 680,
    platform: "linux",
  });

  await app.waitFor("id:topbar-announcements");
  await app.press("id:topbar-announcements");
  await app.waitFor("id:announcements-dialog");
  await app.waitFor("id:announcements-list-pane");
  expect(app.layout("id:announcements-detail-pane")).toBeNull();

  // Verify close button stays fully inside the dialog bounds on narrow screens.
  const dialogBox = app.layout("id:announcements-dialog");
  const closeBox = app.layout("id:announcements-close");
  expect(dialogBox).not.toBeNull();
  expect(closeBox).not.toBeNull();
  expect(closeBox!.width).toBeGreaterThan(0);
  expect(closeBox!.x + closeBox!.width).toBeLessThanOrEqual(dialogBox!.x + dialogBox!.width + 1);

  await app.press("id:announcement-row-unread-event");
  await app.waitFor("id:announcements-detail-pane");
  await app.waitFor("id:announcements-back");
  await app.waitFor("text:Winter Nightly Preview");

  await app.press("id:announcements-back");
  await app.waitFor("id:announcements-list-pane");
  await app.press("id:announcements-mark-all-read");
  expect(app.layout("id:topbar-announcements-badge")).toBeNull();
});
