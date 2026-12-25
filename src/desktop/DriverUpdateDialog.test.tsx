import { expect, open, test } from "nsh/test";
import { NativeI18n } from "dangofbt-native";

const fixture = "./fixtures/driverUpdateDialog.tsx";
const desktop = { width: 960, height: 640, platform: "windows", reducedMotion: true } as const;

const openDialog = (params: {
  locale?: string;
  checkResponses?: string[];
  checkError?: string;
  withIgnore?: boolean;
  ignoreError?: string;
}) => open(fixture, {
  ...desktop,
  host: { params },
});

test("missing SteamVR configuration shows failure title, manual path hint, and Ignore/Close/Retry actions", async () => {
  const t = (key: string) => NativeI18n.format("en", key);
  const app = await openDialog({ checkResponses: ["missing"] });

  await app.waitFor("id:driver-update-dialog");

  const title = t("settings-maintenance-driver-update_failed_title");
  const description = t("settings-maintenance-driver-update_missing");
  const hint = t("settings-maintenance-driver-update_ignore_hint");

  expect(title).toBe("SteamVR OpenVR driver registration failed");
  expect(hint).toContain("Settings → Add-on Maintenance → Register & Enable");
  expect(app.shows(`text:${title}`)).toBe(true);
  expect(app.shows(`text:${description}`)).toBe(true);
  expect(app.shows(`text:${hint}`)).toBe(true);
  expect(app.shows(`id:driver-update-ignore >> text:${t("settings-maintenance-driver-update_ignore")}`)).toBe(true);
  expect(app.shows(`id:driver-update-close >> text:${t("version_update-close")}`)).toBe(true);
  expect(app.shows(`id:driver-update-retry >> text:${t("firmware_tool-retry")}`)).toBe(true);

  const a11y = app.accessibility("id:driver-update-dialog");
  expect(a11y?.label).toBe(title);
  expect(a11y?.description).toBe(`${description} ${hint}`);

  const ignoreBox = app.layout("id:driver-update-ignore")!;
  const closeBox = app.layout("id:driver-update-close")!;
  const retryBox = app.layout("id:driver-update-retry")!;
  expect(ignoreBox.hidden || ignoreBox.clipped).toBe(false);
  expect(closeBox.hidden || closeBox.clipped).toBe(false);
  expect(retryBox.hidden || retryBox.clipped).toBe(false);
  expect(ignoreBox.x + ignoreBox.width).toBeLessThan(closeBox.x);
  expect(closeBox.x + closeBox.width).toBeLessThan(retryBox.x);

  await app.keyboard.press("escape");
  await app.waitFor("id:driver-update-dialog", { state: "gone" });
});

test("clicking Ignore invokes ignore() and closes the dialog", async () => {
  const app = await openDialog({ checkResponses: ["missing"] });

  await app.waitFor("id:driver-update-ignore");
  await app.press("id:driver-update-ignore");
  await app.waitFor("id:driver-update-dialog", { state: "gone" });
  expect(app.shows("id:ignore-calls >> text:1")).toBe(true);
});

test("clicking Retry re-runs check() and closes once startup returns empty", async () => {
  const app = await openDialog({ checkResponses: ["missing", ""] });

  await app.waitFor("id:driver-update-retry");
  expect(app.shows("id:check-calls >> text:1")).toBe(true);

  await app.press("id:driver-update-retry");
  await app.waitFor("id:driver-update-dialog", { state: "gone" });
  expect(app.shows("id:check-calls >> text:2")).toBe(true);
});

test("running SteamVR warning hides Ignore and hint while keeping Close and Retry", async () => {
  const t = (key: string) => NativeI18n.format("en", key);
  const app = await openDialog({ checkResponses: ["running"] });

  await app.waitFor("id:driver-update-dialog");
  expect(app.shows(`text:${t("settings-maintenance-driver-update_failed_title")}`)).toBe(true);
  expect(app.shows(`text:${t("settings-maintenance-driver-update_running")}`)).toBe(true);
  expect(app.shows(`text:${t("settings-maintenance-driver-update_ignore_hint")}`)).toBe(false);
  expect(app.shows("id:driver-update-ignore")).toBe(false);
  expect(app.shows("id:driver-update-close")).toBe(true);
  expect(app.shows("id:driver-update-retry")).toBe(true);

  const a11y = app.accessibility("id:driver-update-dialog");
  expect(a11y?.description).toBe(t("settings-maintenance-driver-update_running"));
});

test("failed ignore() shows error message and keeps the dialog open", async () => {
  const app = await openDialog({
    checkResponses: ["missing"],
    ignoreError: "Permission denied writing config",
  });

  await app.waitFor("id:driver-update-ignore");
  await app.press("id:driver-update-ignore");
  await app.waitFor("text:Permission denied writing config");

  expect(app.shows("id:ignore-calls >> text:1")).toBe(true);
  expect(app.shows("id:driver-update-dialog")).toBe(true);
  expect(app.enabled("id:driver-update-ignore")).toBe(true);
  expect(app.enabled("id:driver-update-close")).toBe(true);
  expect(app.enabled("id:driver-update-retry")).toBe(true);
});

test("zh-Hans resolves manual registration instructions with localized labels", async () => {
  const t = (key: string) => NativeI18n.format("zh-Hans", key);
  const app = await openDialog({
    locale: "zh-Hans",
    checkResponses: ["missing"],
  });

  await app.waitFor("id:driver-update-dialog");
  const hint = t("settings-maintenance-driver-update_ignore_hint");
  expect(hint).toContain("设置 → 附加组件维护");
  expect(hint).toContain("注册并启用");
  expect(app.shows(`text:${t("settings-maintenance-driver-update_failed_title")}`)).toBe(true);
  expect(app.shows(`text:${hint}`)).toBe(true);
  expect(app.shows("id:driver-update-ignore >> text:忽略")).toBe(true);
});

test("rejected check() opens failed state with error detail and allows ignoring", async () => {
  const t = (key: string) => NativeI18n.format("en", key);
  const app = await openDialog({ checkError: "Registry read error" });

  await app.waitFor("id:driver-update-dialog");
  expect(app.shows(`text:${t("settings-maintenance-driver-update_failed")}`)).toBe(true);
  expect(app.shows(`text:${t("settings-maintenance-driver-update_ignore_hint")}`)).toBe(true);
  expect(app.shows("text:Registry read error")).toBe(true);
  expect(app.shows("id:driver-update-ignore")).toBe(true);

  await app.press("id:driver-update-ignore");
  await app.waitFor("id:driver-update-dialog", { state: "gone" });
  expect(app.shows("id:ignore-calls >> text:1")).toBe(true);
});

test("omitting ignore prop hides Ignore button while preserving Close and Retry", async () => {
  const app = await openDialog({ checkResponses: ["missing"], withIgnore: false });

  await app.waitFor("id:driver-update-dialog");
  expect(app.shows("id:driver-update-ignore")).toBe(false);
  expect(app.shows("id:driver-update-close")).toBe(true);
  expect(app.shows("id:driver-update-retry")).toBe(true);
});

test("closing SteamVR automatically retries a deferred running-SteamVR driver update", async () => {
  const app = await openDialog({ checkResponses: ["running", ""] });

  await app.waitFor("id:driver-update-dialog");
  expect(app.shows("id:check-calls >> text:1")).toBe(true);

  await app.host.send("steamvrExit", true);
  await app.waitFor("id:driver-update-dialog", { state: "gone" });
  expect(app.shows("id:check-calls >> text:2")).toBe(true);
});

test("dismissing a running-SteamVR driver warning still auto-applies silently when SteamVR exits", async () => {
  const app = await openDialog({ checkResponses: ["running", ""] });

  await app.waitFor("id:driver-update-dialog");
  await app.press("id:driver-update-close");
  await app.waitFor("id:driver-update-dialog", { state: "gone" });
  expect(app.shows("id:check-calls >> text:1")).toBe(true);

  await app.host.send("steamvrExit", true);
  await app.waitFor("id:check-calls >> text:2");
  expect(app.shows("id:driver-update-dialog")).toBe(false);
});
