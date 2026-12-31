import { expect, open, test } from "nsh/test";

const enabledRow = "id:extension-row-dev.example.enabled";
const disabledRow = "id:extension-row-dev.example.disabled";
const newRow = "id:extension-row-dev.example.new";
const devOnlyRow = "id:extension-row-dev.example.devonly";
const disableEnabled = "text:setExtensionDisabled:dev.example.enabled:true";
const enableDisabled = "text:setExtensionDisabled:dev.example.disabled:false";
const installZone = "id:extensions-install-zone";
const chooseButton = "id:extensions-choose-button";

/** Stand-ins for native module exports, as `open` takes them. */
type StandIns = Record<string, Record<string, {} | null | ((...args: never[]) => unknown)>>;

interface Dialog {
  title: string;
  description?: string;
  actions: { id: string; label: string; role?: string }[];
}

/** The system's alert dialog is not on a headless screen: stand in for it, answering in order. */
function dialogs(answers: string[]) {
  const asked: Dialog[] = [];
  const modules: StandIns = {
    "nsh/base": {
      "AlertDialog.show": async (options: Dialog) => {
        asked.push(options);
        return { action: answers.shift() ?? null, value: null };
      },
    },
  };
  return { asked, modules };
}

function openPlugins(modules: StandIns, params?: Record<string, unknown>) {
  return open("./fixtures/plugins.tsx", {
    width: 1100,
    height: 1200,
    platform: "windows",
    modules,
    ...(params ? { host: { params } } : {}),
  });
}

test("loaded and disabled extensions display live badges and metadata without any restart banner", async () => {
  const app = await openPlugins({});
  await app.waitFor(enabledRow);

  expect(app.shows(`${enabledRow} >> text:Running`)).toBe(true);
  expect(app.shows(`${enabledRow} >> text:v0.1.0 · API 2.0`)).toBe(true);
  expect(app.shows(`${disabledRow} >> text:Disabled`)).toBe(true);
  expect(app.shows(`${disabledRow} >> text:v0.1.0 · API 2.0`)).toBe(true);
  expect(app.shows("id:extensions-restart-button")).toBe(false);
  expect(app.shows("text:Starts on next launch")).toBe(false);
});

test("dev mode omits install zone and management controls while keeping runtime rows visible", async () => {
  const app = await openPlugins({}, {
    devMode: true,
    loaded: [
      { id: "dev.example.devonly", version: "0.1.0", build: 1, api: "2.0", state: "running" },
    ],
    disabled: [],
  });
  await app.waitFor(devOnlyRow);

  expect(app.shows(installZone)).toBe(false);
  expect(app.shows("id:extensions-restart-button")).toBe(false);
  expect(app.shows(`${devOnlyRow} >> text:Running`)).toBe(true);
  expect(app.accessibility(`${devOnlyRow} >> label:Enabled`)).toBeNull();
  expect(app.shows(`${devOnlyRow} >> text:Uninstall`)).toBe(false);
});

test("runtime states (running, trial, incompatible, failed) and disabled backups render distinct badges", async () => {
  const app = await openPlugins({}, {
    loaded: [
      { id: "dev.example.running", version: "0.1.0", build: 2, api: "2.0", state: "running" },
      { id: "dev.example.trial", version: "0.2.0", build: 3, api: "2.0", state: "trial" },
      { id: "dev.example.old", version: "0.0.9", build: 1, api: "0.9", state: "incompatible" },
      { id: "dev.example.broken", version: "0.1.0", build: 2, api: "2.0", state: "failed" },
    ],
    disabled: [
      {
        id: "dev.example.disabled",
        name: "Disabled Tools",
        version: "0.1.0",
        build: 1,
        api: "2.0",
        signer: "1a2b3c4d5e6f7a8b",
      },
    ],
  });
  await app.waitFor("id:extension-row-dev.example.running");

  expect(app.shows("id:extension-row-dev.example.running >> text:Running")).toBe(true);
  expect(app.shows("id:extension-row-dev.example.trial >> text:Trial")).toBe(true);
  expect(app.shows("id:extension-row-dev.example.old >> text:Incompatible")).toBe(true);
  expect(app.shows("id:extension-row-dev.example.broken >> text:Failed")).toBe(true);
  expect(app.shows(`${disabledRow} >> text:Disabled`)).toBe(true);
  expect(app.shows("id:extensions-restart-button")).toBe(false);
});

test("switching disables and re-enables immediately, and Uninstall confirms before immediately removing", async () => {
  const dialog = dialogs(["cancel", "uninstall"]);
  const app = await openPlugins(dialog.modules);
  await app.waitFor(disabledRow);

  // Enable a disabled extension -> transitions immediately to Trial with no restart banner.
  const disabledToggle = `${disabledRow} >> label:Enabled`;
  expect(app.accessibility(disabledToggle)?.checked).toBe("false");
  await app.press(disabledToggle);
  await app.waitFor(enableDisabled);
  await app.waitFor(`${disabledRow} >> text:Trial`);
  expect(app.accessibility(disabledToggle)?.checked).toBe("true");
  expect(app.shows("id:extensions-restart-button")).toBe(false);

  // Disable a running extension -> transitions immediately to Disabled.
  const enabledToggle = `${enabledRow} >> label:Enabled`;
  expect(app.accessibility(enabledToggle)?.checked).toBe("true");
  await app.press(enabledToggle);
  await app.waitFor(`${enableDisabled} | ${disableEnabled.slice("text:".length)}`);
  await app.waitFor(`${enabledRow} >> text:Disabled`);
  expect(app.accessibility(enabledToggle)?.checked).toBe("false");

  // Cancelling uninstall keeps the row intact.
  await app.press(`${enabledRow} >> text:Uninstall`);
  await app.waitUntil(() => dialog.asked.length === 1);
  expect(dialog.asked[0]).toEqual({
    title: "Uninstall dev.example.enabled? Its files are removed from this device.",
    actions: [
      { id: "cancel", label: "Cancel", role: "cancel" },
      { id: "uninstall", label: "Uninstall", role: "destructive" },
    ],
  });
  await app.waitUntil(() => app.enabled(`${enabledRow} >> text:Uninstall`));
  expect(app.shows(enabledRow)).toBe(true);

  // Confirming uninstall removes the row immediately.
  await app.press(`${enabledRow} >> text:Uninstall`);
  await app.waitUntil(() => !app.shows(enabledRow));
  expect(dialog.asked.length).toBe(2);
  expect(
    app.shows(`${enableDisabled} | ${disableEnabled.slice("text:".length)} | uninstallExtension:dev.example.enabled`),
  ).toBe(true);
  expect(app.shows(disabledRow)).toBe(true);
});

test("a refused change names the extension and leaves the list as it was", async () => {
  const app = await openPlugins({});
  await app.waitFor(enabledRow);
  app.host.send("refuse", true);

  await app.press(`${enabledRow} >> label:Enabled`);
  await app.waitFor("text:extension is not installed: dev.example.enabled");

  expect(app.shows(`${enabledRow} >> text:Running`)).toBe(true);
  expect(app.accessibility(`${enabledRow} >> label:Enabled`)?.checked).toBe("true");
});

test("a package dropped on the install zone is verified, confirmed, then hot-installed immediately", async () => {
  const dialog = dialogs(["install"]);
  const app = await openPlugins(dialog.modules);
  await app.waitFor(installZone);

  await app.dropFiles(installZone, ["file:///C:/Users/me/tools.nshpkg"]);
  await app.waitUntil(() => dialog.asked.length === 1);
  expect(dialog.asked[0]).toEqual({
    title: "Install New Tools?",
    description:
      "dev.example.new, version 0.2.0 (build 3). Signed under 1a2b3c4d5e6f7a8b. It activates immediately after you confirm.",
    actions: [
      { id: "cancel", label: "Cancel", role: "cancel" },
      { id: "install", label: "Install" },
    ],
  });
  await app.waitFor(newRow);
  expect(app.shows(`${newRow} >> text:Trial`)).toBe(true);
  expect(app.shows("id:extensions-restart-button")).toBe(false);
  expect(
    app.shows(
      "text:readExtensionFile:C:/Users/me/tools.nshpkg | inspectExtensionBytes:4 | installExtensionBytes:4",
    ),
  ).toBe(true);
});

test("a package chosen with the file dialog hot-installs from its bytes immediately", async () => {
  const dialog = dialogs(["install"]);
  const app = await openPlugins(dialog.modules);
  await app.waitFor(chooseButton);

  await app.press(chooseButton);
  await app.waitUntil(() => dialog.asked.length === 1);
  expect(dialog.asked[0]?.title).toBe("Install New Tools?");
  await app.waitFor(newRow);
  expect(app.shows(`${newRow} >> text:Trial`)).toBe(true);
  expect(app.shows("text:inspectExtensionBytes:3 | installExtensionBytes:3")).toBe(true);
});

test("cancelling the confirmation installs nothing", async () => {
  const dialog = dialogs(["cancel"]);
  const app = await openPlugins(dialog.modules);
  await app.waitFor(installZone);

  await app.dropFiles(installZone, ["file:///C:/Users/me/tools.nshpkg"]);
  await app.waitUntil(() => app.enabled(chooseButton));

  expect(dialog.asked.length).toBe(1);
  expect(app.shows("text:installExtensionBytes")).toBe(false);
  expect(app.shows(newRow)).toBe(false);
});

test("a package NSH refuses is reported, and nothing is asked or installed", async () => {
  const dialog = dialogs([]);
  const app = await openPlugins(dialog.modules);
  await app.waitFor(installZone);

  await app.dropFiles(installZone, ["file:///C:/Users/me/untrusted.nshpkg"]);
  await app.waitFor("text:not a signed NSH package");

  expect(dialog.asked.length).toBe(0);
  expect(app.shows("text:installExtensionBytes")).toBe(false);
  expect(app.shows(newRow)).toBe(false);
});

test("a failed uninstall that leaves an extension in runtime list marks it Failed with its error instead of Running", async () => {
  const app = await openPlugins({});
  await app.waitFor(`${enabledRow} >> text:Running`);

  await app.host.send("simulateFailedUninstall", "dev.example.enabled");
  await app.waitFor(`${enabledRow} >> text:Failed`);
  expect(app.shows(`${enabledRow} >> text:Running`)).toBe(false);
  expect(app.shows(`${enabledRow} >> text:EBUSY: extension directory locked`)).toBe(true);
});
