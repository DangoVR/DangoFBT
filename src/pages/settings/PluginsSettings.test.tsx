import { cleanup, host, mount, nativeModule, Scroll, signal } from "nsh";
import { Window } from "nsh/desktop";
import type { ExtensionInfo } from "nsh/extensions";
import type * as Test from "nsh/test";
import { NativeI18n } from "dangofbt-native";
import {
  SLIMENRF_META_DESCRIPTION,
  SLIMENRF_META_NAME,
} from "../../../extensions/slimenrf-manager/i18n";
import {
  SLIMENRF_DEVTOOLS_META_DESCRIPTION,
  SLIMENRF_DEVTOOLS_META_NAME,
} from "../../../extensions/slimenrf-devtools/i18n";
import {
  activateHostExtensions,
  releaseHostExtensionsForStore,
  setExtensionsRuntimeForTest,
  setPluginMetadataStorageForTest,
  uninstallHostExtension,
  type DangoFbtPluginApi,
  type StorageLike,
} from "../../lib/plugins";
import { createEngineStore, type UiState } from "../../store";
import { PluginsSettings } from "./PluginsSettings";
import type { DisabledExtensionEntry, SettingsBackend } from "./settingsBackend";

const GETTER_PLUGIN_ID = "dev.example.getter.ui";

function GetterMetadataPluginsFixture() {
  let emitUiState: ((state: UiState) => void) | null = null;
  const store = createEngineStore({
    onOverview: () => () => {},
    onUiState: (listener) => {
      emitUiState = listener;
      listener({
        bvhRecording: false,
        themeId: "dango-dark",
        locale: "en",
        fastMode: true,
      });
      return () => {
        emitUiState = null;
      };
    },
    dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
    format: (locale, key, args) => NativeI18n.format(locale, key, args),
    formatRich: (locale, key, args) => [{ kind: "Text", text: NativeI18n.format(locale, key, args) }],
  });

  const backing = new Map<string, string>();
  const storage: StorageLike = {
    getItem: (key) => backing.get(key) ?? null,
    setItem: (key, value) => {
      backing.set(key, value);
    },
    removeItem: (key) => {
      backing.delete(key);
    },
  };
  const installed = new Map<string, ExtensionInfo>([
    [GETTER_PLUGIN_ID, { id: GETTER_PLUGIN_ID, version: "1.0.0", build: 1, api: "2.0", state: "running" }],
  ]);
  const disabledList = signal<readonly DisabledExtensionEntry[]>([]);

  setExtensionsRuntimeForTest({
    list: () => Array.from(installed.values()),
    activate: async (rawApi) => {
      const api = rawApi as DangoFbtPluginApi;
      api.i18n.registerCatalog(GETTER_PLUGIN_ID, {
        en: {
          "getter.name": "Getter Tools EN",
          "getter.desc": "Dynamic English description",
        },
        "zh-Hans": {
          "getter.name": "动态工具简体",
          "getter.desc": "动态简体中文描述",
        },
      });
      api.registerPluginMetadata?.({
        pluginId: GETTER_PLUGIN_ID,
        name: () => api.i18n.t("getter.name"),
        description: () => api.i18n.t("getter.desc"),
      });
      return [{ id: GETTER_PLUGIN_ID, ok: true }];
    },
    install: async () => ({ id: GETTER_PLUGIN_ID, ok: true }),
    uninstall: async (id) => {
      installed.delete(id);
    },
  });
  setPluginMetadataStorageForTest(storage);
  void activateHostExtensions(store);

  host.on("setLocale", (locale) => {
    emitUiState?.({
      bvhRecording: false,
      themeId: "dango-dark",
      locale: String(locale),
      fastMode: true,
    });
  });

  cleanup(() => {
    releaseHostExtensionsForStore(store);
    setExtensionsRuntimeForTest(null);
    setPluginMetadataStorageForTest(null);
    store.dispose();
  });

  const settings: SettingsBackend = {
    values: signal({}),
    set: async () => {},
    disabledExtensions: () => disabledList(),
    disabledExtensionsError: () => null,
    setExtensionDisabled: async (id, disable) => {
      if (disable) {
        const current = installed.get(id);
        await uninstallHostExtension(id, { storage });
        disabledList.set([
          ...disabledList().filter((entry) => entry.id !== id),
          {
            id,
            name: id,
            version: current?.version ?? "1.0.0",
            build: current?.build ?? 1,
            api: current?.api ?? "2.0",
            signer: "1a2b3c4d5e6f7a8b",
          },
        ]);
      }
    },
    uninstallExtension: async (id) => {
      await uninstallHostExtension(id, { storage });
      disabledList.set(disabledList().filter((entry) => entry.id !== id));
    },
  };

  return (
    <Window id="main" title="Plugins Getter Metadata">
      <Scroll class="flex-1" testID="plugins-scroll">
        <PluginsSettings store={store} settings={settings} />
      </Scroll>
    </Window>
  );
}

if (host.params.getterMetadataFixture) {
  mount(() => <GetterMetadataPluginsFixture />);
} else {
  const { expect, open, test } = nativeModule<typeof Test>("nsh/test");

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

test("official extensions hide Uninstall unless Developer Mode is enabled while third-party extensions always allow Uninstall", async () => {
  const dialog = dialogs(["uninstall"]);
  const officialRow = "id:extension-row-dev.dangovr.dangofbt.slimenrf";
  const app = await openPlugins(dialog.modules, {
    developerMode: false,
    loaded: [
      { id: "dev.dangovr.dangofbt.slimenrf", version: "0.2.0", build: 2, api: "2.0", state: "running" },
      { id: "dev.example.enabled", version: "0.1.0", build: 2, api: "2.0", state: "running" },
    ],
    disabled: [],
  });
  await app.waitFor(officialRow);

  // Official extension keeps Enable/Disable switch, hides Uninstall when Developer Mode is off.
  expect(app.accessibility(`${officialRow} >> label:Enabled`)?.checked).toBe("true");
  expect(app.shows(`${officialRow} >> text:Uninstall`)).toBe(false);
  // Third-party extension still shows Uninstall when Developer Mode is off.
  expect(app.shows(`${enabledRow} >> text:Uninstall`)).toBe(true);

  // Enabling Developer Mode reveals Uninstall on official extensions and allows uninstalling after confirmation.
  await app.host.send("setDeveloperMode", true);
  await app.waitFor(`${officialRow} >> text:Uninstall`);
  await app.press(`${officialRow} >> text:Uninstall`);
  await app.waitUntil(() => !app.shows(officialRow));
  expect(dialog.asked.length).toBe(1);
  expect(app.shows("text:uninstallExtension:dev.dangovr.dangofbt.slimenrf")).toBe(true);
});

test("dev.dangovr.dangofbt.slimenrf.devtools shows Paused status and dependency hint when dev.dangovr.dangofbt.slimenrf is inactive and recovers when enabled", async () => {
  const coreRow = "id:extension-row-dev.dangovr.dangofbt.slimenrf";
  const devToolsRow = "id:extension-row-dev.dangovr.dangofbt.slimenrf.devtools";
  const hint = "text:Paused — requires dev.dangovr.dangofbt.slimenrf to be enabled.";

  // Case 1: dev.dangovr.dangofbt.slimenrf is disabled; devtools is loaded and running -> Paused + dependency hint.
  const app = await openPlugins({}, {
    loaded: [
      { id: "dev.dangovr.dangofbt.slimenrf.devtools", version: "0.2.0", build: 2, api: "2.0", state: "running" },
    ],
    disabled: [
      {
        id: "dev.dangovr.dangofbt.slimenrf",
        name: "SlimeNRF Manager",
        version: "0.2.0",
        build: 2,
        api: "2.0",
        signer: "1a2b3c4d5e6f7a8b",
      },
    ],
  });
  await app.waitFor(devToolsRow);

  expect(app.shows(`${devToolsRow} >> text:Paused`)).toBe(true);
  expect(app.shows(`${devToolsRow} >> text:Running`)).toBe(false);
  expect(app.shows(`${devToolsRow} >> ${hint}`)).toBe(true);

  // Enabling dev.dangovr.dangofbt.slimenrf transitions it to Trial -> devtools returns to Running without hint.
  await app.press(`${coreRow} >> label:Enabled`);
  await app.waitFor(`${coreRow} >> text:Trial`);
  await app.waitFor(`${devToolsRow} >> text:Running`);
  expect(app.shows(`${devToolsRow} >> text:Paused`)).toBe(false);
  expect(app.shows(`${devToolsRow} >> ${hint}`)).toBe(false);

  // Disabling dev.dangovr.dangofbt.slimenrf again flips devtools back to Paused + hint.
  await app.press(`${coreRow} >> label:Enabled`);
  await app.waitFor(`${coreRow} >> text:Disabled`);
  await app.waitFor(`${devToolsRow} >> text:Paused`);
  expect(app.shows(`${devToolsRow} >> ${hint}`)).toBe(true);

  // Case 2: dev.dangovr.dangofbt.slimenrf is absent completely -> still Paused + hint, then transitions to Running when active.
  await app.host.send("setDisabled", []);
  await app.waitUntil(() => !app.shows(coreRow));
  expect(app.shows(`${devToolsRow} >> text:Paused`)).toBe(true);
  expect(app.shows(`${devToolsRow} >> ${hint}`)).toBe(true);

  await app.host.send("setLoaded", [
    { id: "dev.dangovr.dangofbt.slimenrf", version: "0.2.0", build: 2, api: "2.0", state: "running" },
    { id: "dev.dangovr.dangofbt.slimenrf.devtools", version: "0.2.0", build: 2, api: "2.0", state: "running" },
  ]);
  await app.waitFor(`${devToolsRow} >> text:Running`);
  expect(app.shows(`${devToolsRow} >> text:Paused`)).toBe(false);
  expect(app.shows(`${devToolsRow} >> ${hint}`)).toBe(false);
});

test("third-party extensions display optional registered name and description, omit description when absent, and survive throwing getters", async () => {
  const richId = "dev.example.rich";
  const plainId = "dev.example.plain";
  const throwingId = "dev.example.throwing";
  const richRow = `id:extension-row-${richId}`;
  const plainRow = `id:extension-row-${plainId}`;
  const throwingRow = `id:extension-row-${throwingId}`;

  const app = await openPlugins({}, {
    loaded: [
      { id: richId, version: "1.2.0", build: 4, api: "2.0", state: "running" },
      { id: plainId, version: "0.3.0", build: 1, api: "2.0", state: "running" },
      { id: throwingId, version: "0.4.0", build: 2, api: "2.0", state: "running" },
    ],
    disabled: [],
    metadata: [
      {
        pluginId: richId,
        name: "Motion Telemetry",
        description: "Streams per-tracker latency diagnostics to local logs.",
      },
      {
        pluginId: throwingId,
        name: "Faulty Metadata Plugin",
        throwDescription: true,
      },
    ],
  });
  await app.waitFor(richRow);

  // Registered third-party plugin shows display name, monospace ID, and description.
  expect(app.shows(`${richRow} >> text:Motion Telemetry`)).toBe(true);
  expect(app.shows(`${richRow} >> text:${richId}`)).toBe(true);
  expect(app.shows(`id:extension-description-${richId}`)).toBe(true);
  expect(app.shows(`${richRow} >> text:Streams per-tracker latency diagnostics to local logs.`)).toBe(true);

  // Third-party plugin without metadata renders cleanly with its ID and no description element.
  expect(app.shows(`${plainRow} >> text:${plainId}`)).toBe(true);
  expect(app.shows(`${plainRow} >> text:Running`)).toBe(true);
  expect(app.shows(`id:extension-description-${plainId}`)).toBe(false);

  // Throwing description getter does not break the Plugins page and omits the description element.
  expect(app.shows(`${throwingRow} >> text:Faulty Metadata Plugin`)).toBe(true);
  expect(app.shows(`${throwingRow} >> text:${throwingId}`)).toBe(true);
  expect(app.shows(`${throwingRow} >> text:Running`)).toBe(true);
  expect(app.shows(`id:extension-description-${throwingId}`)).toBe(false);

  // Unregistering metadata updates the row reactively back to ID-only without description.
  await app.host.send("unregisterMetadata", richId);
  await app.waitUntil(() => !app.shows(`id:extension-description-${richId}`));
  expect(app.shows(`${richRow} >> text:Motion Telemetry`)).toBe(false);
  expect(app.shows(`${richRow} >> text:${richId}`)).toBe(true);
});

test("official extensions display localized name and description both when active and when disabled", async () => {
  const coreId = "dev.dangovr.dangofbt.slimenrf";
  const devToolsId = "dev.dangovr.dangofbt.slimenrf.devtools";
  const coreRow = `id:extension-row-${coreId}`;
  const devToolsRow = `id:extension-row-${devToolsId}`;

  const app = await openPlugins({}, {
    loaded: [
      { id: coreId, version: "26.12.0", build: 10, api: "2.0", state: "running" },
      { id: devToolsId, version: "26.12.0", build: 10, api: "2.0", state: "running" },
    ],
    disabled: [],
    metadata: [
      {
        pluginId: coreId,
        name: SLIMENRF_META_NAME,
        description: SLIMENRF_META_DESCRIPTION,
      },
      {
        pluginId: devToolsId,
        name: SLIMENRF_DEVTOOLS_META_NAME,
        description: SLIMENRF_DEVTOOLS_META_DESCRIPTION,
      },
    ],
  });
  await app.waitFor(coreRow);

  // English active state.
  expect(app.shows(`${coreRow} >> text:SlimeNRF Manager`)).toBe(true);
  expect(app.shows(`${coreRow} >> text:${coreId}`)).toBe(true);
  expect(app.shows(`id:extension-description-${coreId}`)).toBe(true);
  expect(
    app.shows(
      `${coreRow} >> text:RF channel scanning, sensor calibration wizards, remote commands, and wireless ESB firmware updates for SlimeNRF receivers and trackers.`,
    ),
  ).toBe(true);

  expect(app.shows(`${devToolsRow} >> text:SlimeNRF DevTools`)).toBe(true);
  expect(app.shows(`${devToolsRow} >> text:${devToolsId}`)).toBe(true);
  expect(app.shows(`id:extension-description-${devToolsId}`)).toBe(true);
  expect(
    app.shows(
      `${devToolsRow} >> text:HID packet inspector, raw IMU capture, and offline VQF replay diagnostics for SlimeNRF hardware.`,
    ),
  ).toBe(true);

  // Disable both official extensions (live metadata unloads, cached 30-locale metadata persists).
  await app.press(`${devToolsRow} >> label:Enabled`);
  await app.waitFor(`${devToolsRow} >> text:Disabled`);
  await app.press(`${coreRow} >> label:Enabled`);
  await app.waitFor(`${coreRow} >> text:Disabled`);

  expect(app.shows(`${coreRow} >> text:SlimeNRF Manager`)).toBe(true);
  expect(app.shows(`id:extension-description-${coreId}`)).toBe(true);
  expect(app.shows(`${devToolsRow} >> text:SlimeNRF DevTools`)).toBe(true);
  expect(app.shows(`id:extension-description-${devToolsId}`)).toBe(true);

  // Switch locale to zh-Hans while disabled -> cached extension metadata localizes live.
  await app.host.send("setLocale", "zh-Hans");
  await app.waitFor(`${coreRow} >> text:SlimeNRF 设备管理`);
  expect(
    app.shows(
      `${coreRow} >> text:为 SlimeNRF 接收器与追踪器提供射频信道扫描、传感器校准向导、远程指令与无线 ESB 固件更新。`,
    ),
  ).toBe(true);
  expect(app.shows(`${devToolsRow} >> text:SlimeNRF 开发者工具`)).toBe(true);
  expect(
    app.shows(
      `${devToolsRow} >> text:面向 SlimeNRF 硬件的 HID 报文查看、原始 IMU 数据抓包与离线 VQF 融合重放诊断工具。`,
    ),
  ).toBe(true);

  // Regional alias while disabled: zh-TW resolves to zh-Hant.
  await app.host.send("setLocale", "zh-TW");
  await app.waitFor(`${coreRow} >> text:SlimeNRF 裝置管理`);
  expect(app.shows(`${devToolsRow} >> text:SlimeNRF 開發者工具`)).toBe(true);

  // Re-enable both under zh-Hans -> active localized names & descriptions stay active.
  await app.host.send("setLocale", "zh-Hans");
  await app.waitFor(`${coreRow} >> text:SlimeNRF 设备管理`);
  await app.press(`${coreRow} >> label:启用`);
  await app.waitFor(`${coreRow} >> text:试用中`);
  await app.press(`${devToolsRow} >> label:启用`);
  await app.waitFor(`${devToolsRow} >> text:试用中`);
  expect(app.shows(`${coreRow} >> text:SlimeNRF 设备管理`)).toBe(true);
  expect(app.shows(`${devToolsRow} >> text:SlimeNRF 开发者工具`)).toBe(true);
});

test("partial localized metadata falls back across sibling, English, and first-available locales when active and disabled, and uninstall clears cached metadata", async () => {
  const dialog = dialogs(["uninstall"]);
  const partialId = "dev.example.partial";
  const jaOnlyId = "dev.example.jaonly";
  const esLatAmId = "dev.example.eslatam";
  const partialRow = `id:extension-row-${partialId}`;
  const jaOnlyRow = `id:extension-row-${jaOnlyId}`;
  const esLatAmRow = `id:extension-row-${esLatAmId}`;

  const app = await openPlugins(dialog.modules, {
    locale: "zh-Hant",
    loaded: [
      { id: partialId, version: "1.0.0", build: 1, api: "2.0", state: "running" },
      { id: jaOnlyId, version: "1.0.0", build: 1, api: "2.0", state: "running" },
      { id: esLatAmId, version: "1.0.0", build: 1, api: "2.0", state: "running" },
    ],
    disabled: [],
    metadata: [
      {
        pluginId: partialId,
        name: { en: "Partial EN", "zh-Hans": "部分简体" },
        description: { en: "English fallback description", "zh-Hans": "简体描述" },
      },
      {
        pluginId: jaOnlyId,
        name: { ja: "日本語プラグイン" },
        description: { ja: "日本語のみの説明" },
      },
      {
        pluginId: esLatAmId,
        name: { "es-419": "Complemento LatAm" },
        description: { "es-419": "Descripción regional" },
      },
    ],
  });
  await app.waitFor(partialRow);

  // Under zh-Hant: partial falls back to zh-Hans sibling; ja-only and es-419 fall back to first available.
  expect(app.shows(`${partialRow} >> text:部分简体`)).toBe(true);
  expect(app.shows(`${partialRow} >> text:简体描述`)).toBe(true);
  expect(app.shows(`${jaOnlyRow} >> text:日本語プラグイン`)).toBe(true);
  expect(app.shows(`${jaOnlyRow} >> text:日本語のみの説明`)).toBe(true);
  expect(app.shows(`${esLatAmRow} >> text:Complemento LatAm`)).toBe(true);

  // Disable all three -> cached metadata preserves fallback behavior across locale switches.
  await app.press(`${partialRow} >> label:已啟用`);
  await app.waitFor(`${partialRow} >> text:已停用`);
  await app.press(`${jaOnlyRow} >> label:已啟用`);
  await app.waitFor(`${jaOnlyRow} >> text:已停用`);
  await app.press(`${esLatAmRow} >> label:已啟用`);
  await app.waitFor(`${esLatAmRow} >> text:已停用`);

  // Switch to es-ES while disabled: es-419 resolves via Spanish sibling, partial falls back to en, ja-only keeps ja.
  await app.host.send("setLocale", "es-ES");
  await app.waitFor(`${partialRow} >> text:Partial EN`);
  expect(app.shows(`${partialRow} >> text:English fallback description`)).toBe(true);
  expect(app.shows(`${esLatAmRow} >> text:Complemento LatAm`)).toBe(true);
  expect(app.shows(`${esLatAmRow} >> text:Descripción regional`)).toBe(true);
  expect(app.shows(`${jaOnlyRow} >> text:日本語プラグイン`)).toBe(true);
  expect(app.shows(`${jaOnlyRow} >> text:日本語のみの説明`)).toBe(true);

  // Switch to en and uninstall disabled partialId -> removes its row and clears its cached metadata entry.
  await app.host.send("setLocale", "en");
  await app.waitFor(`${partialRow} >> text:Uninstall`);
  expect(app.shows(`text:cachedMetadata:${esLatAmId},${jaOnlyId},${partialId}`)).toBe(true);

  await app.press(`${partialRow} >> text:Uninstall`);
  await app.waitUntil(() => !app.shows(partialRow));
  await app.waitFor(`text:cachedMetadata:${esLatAmId},${jaOnlyId}`);
});

test("failed SlimeNRF Manager uninstall and revocation keep Settings and isExtensionActive in agreement (Paused on DevTools)", async () => {
  const coreId = "dev.dangovr.dangofbt.slimenrf";
  const devToolsId = "dev.dangovr.dangofbt.slimenrf.devtools";
  const coreRow = `id:extension-row-${coreId}`;
  const devToolsRow = `id:extension-row-${devToolsId}`;
  const hint = `text:Paused — requires ${coreId} to be enabled.`;

  const app = await openPlugins({}, {
    loaded: [
      { id: coreId, version: "26.12.0", build: 10, api: "2.0", state: "running" },
      { id: devToolsId, version: "26.12.0", build: 10, api: "2.0", state: "running" },
    ],
    disabled: [],
  });
  await app.waitFor(`${devToolsRow} >> text:Running`);

  // Failed uninstall leaves runtime state "running" on locked directory -> Manager is Failed,
  // isExtensionActive(coreId) becomes false, and DevTools flips to Paused with dependency hint.
  await app.host.send("simulateFailedUninstall", coreId);
  await app.waitFor(`${coreRow} >> text:Failed`);
  await app.waitFor(`${devToolsRow} >> text:Paused`);
  expect(app.shows(`${devToolsRow} >> ${hint}`)).toBe(true);
  expect(app.shows("text:slimenrfActive:false")).toBe(true);

  // Separate check: revocation of Manager marks Manager Failed and DevTools Paused.
  const appRevoked = await openPlugins({}, {
    loaded: [
      { id: coreId, version: "26.12.0", build: 10, api: "2.0", state: "running" },
      { id: devToolsId, version: "26.12.0", build: 10, api: "2.0", state: "running" },
    ],
    disabled: [],
  });
  await appRevoked.waitFor(`${devToolsRow} >> text:Running`);
  await appRevoked.host.send("setRevoked", [coreId]);
  await appRevoked.waitFor(`${coreRow} >> text:Failed`);
  await appRevoked.waitFor(`${devToolsRow} >> text:Paused`);
  expect(appRevoked.shows(`${devToolsRow} >> ${hint}`)).toBe(true);
  expect(appRevoked.shows("text:slimenrfActive:false")).toBe(true);
});

test("PluginsSettings visibly displays and dismisses DevTools capture shutdown errors and runtime list errors", async () => {
  const app = await openPlugins({});
  await app.waitFor(enabledRow);

  await app.host.send("simulateCaptureShutdownFailure", "HID flush failed on disconnect");
  await app.waitFor("id:extensions-capture-shutdown-error");
  expect(app.shows("text:HID flush failed on disconnect")).toBe(true);

  await app.press("id:extensions-capture-shutdown-dismiss");
  await app.waitUntil(() => !app.shows("id:extensions-capture-shutdown-error"));

  await app.host.send("simulateListError", "NSH extension list IPC timeout");
  await app.waitFor("id:extensions-list-error");
  expect(app.shows("text:NSH extension list IPC timeout")).toBe(true);
});

test("disabling a plugin with getter-based metadata in a switched locale displays the switched locale while disabled and retains the earlier locale", async () => {
  const getterRow = `id:extension-row-${GETTER_PLUGIN_ID}`;
  const app = await open("./PluginsSettings.test.tsx", {
    width: 1100,
    height: 1200,
    platform: "windows",
    host: { params: { getterMetadataFixture: true } },
  });
  await app.waitFor(`${getterRow} >> text:Getter Tools EN`);
  expect(app.shows(`${getterRow} >> text:Dynamic English description`)).toBe(true);

  // Switch locale from en -> zh-Hans while plugin is active.
  await app.host.send("setLocale", "zh-Hans");
  await app.waitFor(`${getterRow} >> text:动态工具简体`);
  expect(app.shows(`${getterRow} >> text:动态简体中文描述`)).toBe(true);

  // Disable in zh-Hans -> PluginsSettings snapshots getter metadata before disabling,
  // so the disabled row continues showing zh-Hans localized name & description.
  await app.press(`${getterRow} >> label:启用`);
  await app.waitFor(`${getterRow} >> text:已禁用`);
  expect(app.shows(`${getterRow} >> text:动态工具简体`)).toBe(true);
  expect(app.shows(`${getterRow} >> text:动态简体中文描述`)).toBe(true);

  // Switching back to en while disabled retains the originally captured en metadata too.
  await app.host.send("setLocale", "en");
  await app.waitFor(`${getterRow} >> text:Getter Tools EN`);
  expect(app.shows(`${getterRow} >> text:Dynamic English description`)).toBe(true);
});
}
