import { expect, open, test } from "nsh/test";

const enabledRow = "id:extension-row-dev.example.enabled";
const disabledRow = "id:extension-row-dev.example.disabled";
const newRow = "id:extension-row-dev.example.new";
const devOnlyRow = "id:extension-row-dev.example.devonly";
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

test("extensions the store holds and the session did not load wait for a restart", async () => {
  const app = await openPlugins({});
  await app.waitFor(enabledRow);

  expect(app.shows(`${enabledRow} >> text:Starts on next launch`)).toBe(true);
  expect(app.shows(`${disabledRow} >> text:Disabled`)).toBe(true);
  expect(
    app.shows(
      "text:Installing, updating, enabling, disabling, or uninstalling an extension takes effect after DangoFBT restarts.",
    ),
  ).toBe(true);
  expect(app.enabled("id:extensions-restart-button")).toBe(true);

  await app.press("id:extensions-restart-button");
  await app.waitFor("text:restartApp");
});

test("dev mode without restartApp shows manual restart hint and omits install zone when disabled", async () => {
  const app = await openPlugins({}, { devMode: true, canInstall: false });
  await app.waitFor(enabledRow);

  expect(app.shows(installZone)).toBe(false);
  expect(app.shows("id:extensions-restart-button")).toBe(false);
  expect(app.shows("text:Restart DangoFBT manually to apply extension changes.")).toBe(true);
});

test("runtime-only, updating, disabling, and uninstalling rows show distinct badges and permissions", async () => {
  const dialog = dialogs(["uninstall"]);
  const loaded = [
    { id: "dev.example.devonly", version: "0.1.0", build: 1, api: "1.1", state: "running" },
    { id: "dev.example.enabled", version: "0.1.0", build: 2, api: "1.1", state: "running" },
    { id: "dev.example.upgrading", version: "0.1.0", build: 2, api: "1.1", state: "running" },
    { id: "dev.example.trial", version: "0.1.0", build: 2, api: "1.1", state: "trial" },
    { id: "dev.example.reinstalled", version: "0.1.0", build: 2, api: "1.1", state: "failed" },
  ];
  const app = await openPlugins(
    dialog.modules,
    {
      loaded,
      store: [
        { id: "dev.example.enabled", disabled: false },
        { id: "dev.example.upgrading", disabled: false, pendingBuild: 3 },
        { id: "dev.example.trial", disabled: false },
        { id: "dev.example.reinstalled", disabled: false, pendingBuild: 2 },
      ],
    },
  );
  await app.waitFor(devOnlyRow);

  // Runtime-only extension has no store switch or Uninstall button.
  expect(app.shows(`${devOnlyRow} >> text:Running`)).toBe(true);
  expect(app.accessibility(`${devOnlyRow} >> label:Enabled`)).toBeNull();
  expect(app.shows(`${devOnlyRow} >> text:Uninstall`)).toBe(false);

  // Staged next package shows Updates on restart for running extensions, Trial stays Trial
  // when no next is staged, and a reinstalled failed build shows Starts on next launch + restart banner.
  expect(app.shows("id:extension-row-dev.example.upgrading >> text:Updates on restart")).toBe(true);
  expect(app.shows("id:extension-row-dev.example.trial >> text:Trial")).toBe(true);
  expect(app.shows("id:extension-row-dev.example.reinstalled >> text:Starts on next launch")).toBe(true);
  expect(app.enabled("id:extensions-restart-button")).toBe(true);

  // Disabling a loaded extension shows Disabling on restart.
  await app.press(`${enabledRow} >> label:Enabled`);
  await app.waitFor(`${enabledRow} >> text:Disabling on restart`);

  // Uninstalling a loaded extension keeps the row with Removing on restart and hides controls.
  await app.press(`${enabledRow} >> text:Uninstall`);
  await app.waitFor(`${enabledRow} >> text:Removing on restart`);
  expect(app.accessibility(`${enabledRow} >> label:Enabled`)).toBeNull();
  expect(app.shows(`${enabledRow} >> text:Uninstall`)).toBe(false);
});

test("the switch enables a disabled extension and Uninstall asks before it deletes one", async () => {
  const dialog = dialogs(["cancel", "uninstall"]);
  const app = await openPlugins(dialog.modules);
  await app.waitFor(disabledRow);

  const toggle = `${disabledRow} >> label:Enabled`;
  expect(app.accessibility(toggle)?.checked).toBe("false");
  await app.press(toggle);
  await app.waitFor(enableDisabled);
  await app.waitFor(`${disabledRow} >> text:Starts on next launch`);
  expect(app.accessibility(toggle)?.checked).toBe("true");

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
  expect(app.shows(enableDisabled)).toBe(true);

  await app.press(`${enabledRow} >> text:Uninstall`);
  await app.waitUntil(() => !app.shows(enabledRow));
  expect(dialog.asked.length).toBe(2);
  expect(
    app.shows(`${enableDisabled} | uninstallExtension:dev.example.enabled`),
  ).toBe(true);
  expect(app.shows(disabledRow)).toBe(true);
});

test("a refused change names the extension and leaves the list as it was", async () => {
  const app = await openPlugins({});
  await app.waitFor(enabledRow);
  app.host.send("refuse", true);

  await app.press(`${enabledRow} >> label:Enabled`);
  await app.waitFor("text:extension is not installed: dev.example.enabled");

  expect(app.shows(`${enabledRow} >> text:Starts on next launch`)).toBe(true);
  expect(app.accessibility(`${enabledRow} >> label:Enabled`)?.checked).toBe("true");
});

test("a package dropped on the install zone is verified, confirmed, then installed", async () => {
  const dialog = dialogs(["install"]);
  const app = await openPlugins(dialog.modules);
  await app.waitFor(installZone);

  await app.dropFiles(installZone, ["file:///C:/Users/me/tools.nshpkg"]);
  await app.waitUntil(() => dialog.asked.length === 1);
  expect(dialog.asked[0]).toEqual({
    title: "Install New Tools?",
    description:
      "dev.example.new, version 0.2.0 (build 3). Signed under 1a2b3c4d5e6f7a8b. It runs from the next start.",
    actions: [
      { id: "cancel", label: "Cancel", role: "cancel" },
      { id: "install", label: "Install" },
    ],
  });
  await app.waitFor(newRow);
  expect(app.shows(`${newRow} >> text:Starts on next launch`)).toBe(true);
  expect(
    app.shows(
      "text:readExtensionFile:C:/Users/me/tools.nshpkg | inspectExtensionBytes:4 | installExtensionBytes:4",
    ),
  ).toBe(true);
});

test("a package chosen with the file dialog installs from its bytes", async () => {
  const dialog = dialogs(["install"]);
  const app = await openPlugins(dialog.modules);
  await app.waitFor(chooseButton);

  await app.press(chooseButton);
  await app.waitUntil(() => dialog.asked.length === 1);
  expect(dialog.asked[0]?.title).toBe("Install New Tools?");
  await app.waitFor(newRow);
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
