import { cleanup, host, mount, Scroll, signal, Text } from "nsh";
import { Window } from "nsh/desktop";
import type { ExtensionInfo } from "nsh/extensions";
import { NativeI18n } from "dangofbt-native";
import { createEngineStore } from "../../../store";
import {
  refreshLoadedNshExtensions,
  setExtensionsRuntimeForTest,
  uninstallHostExtension,
} from "../../../lib/plugins";
import { PluginsSettings } from "../PluginsSettings";
import type { DisabledExtensionEntry, ExtensionPackageInfo, SettingsBackend, SettingValues } from "../settingsBackend";

mount(() => {
  const store = createEngineStore({
    onOverview: () => () => {},
    onUiState: () => () => {},
    dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
    format: (_, key, args) => NativeI18n.format("en", key, args),
    formatRich: (_, key, args) => [{ kind: "Text", text: NativeI18n.format("en", key, args) }],
  });
  cleanup(() => store.dispose());

  const initialLoaded: readonly ExtensionInfo[] = Array.isArray(host.params.loaded)
    ? (host.params.loaded as unknown as readonly ExtensionInfo[])
    : [
        { id: "dev.example.enabled", version: "0.1.0", build: 2, api: "1.2", state: "running" },
      ];
  const initialDisabled: readonly DisabledExtensionEntry[] = Array.isArray(host.params.disabled)
    ? (host.params.disabled as unknown as readonly DisabledExtensionEntry[])
    : [
        {
          id: "dev.example.disabled",
          name: "Disabled Tools",
          version: "0.1.0",
          build: 1,
          api: "1.2",
          signer: "1a2b3c4d5e6f7a8b",
        },
      ];
  const loaded = signal<readonly ExtensionInfo[]>(initialLoaded);
  const disabledList = signal<readonly DisabledExtensionEntry[]>(initialDisabled);
  const calls = signal("");
  const refuse = signal(false);
  host.on("refuse", () => refuse.set(true));
  host.on("setLoaded", (next) => loaded.set(next as unknown as readonly ExtensionInfo[]));
  host.on("setDisabled", (next) => disabledList.set(next as unknown as readonly DisabledExtensionEntry[]));
  host.on("refreshLoaded", () => refreshLoadedNshExtensions());
  host.on("simulateFailedUninstall", async (rawId) => {
    const targetId = String(rawId);
    setExtensionsRuntimeForTest({
      list: () => [...loaded()],
      activate: async () => [],
      install: async () => ({ id: targetId, ok: false }),
      uninstall: async () => {
        throw new Error("EBUSY: extension directory locked");
      },
    });
    await uninstallHostExtension(targetId).catch(() => {});
  });
  cleanup(() => setExtensionsRuntimeForTest(null));

  const record = (call: string) => calls.set([calls(), call].filter(Boolean).join(" | "));
  const values = signal<Partial<SettingValues>>({});
  const verified: ExtensionPackageInfo = {
    id: "dev.example.new",
    name: "New Tools",
    version: "0.2.0",
    build: 3,
    installedBuild: 0,
    host: "dev.dangovr.dangofbt",
    api: "1.2",
    capabilities: null,
    signer: "1a2b3c4d5e6f7a8b",
  };
  const allowManage = host.params.devMode !== true;
  const allowInstall = allowManage && host.params.canInstall !== false;

  const settings: SettingsBackend = {
    values,
    set: async () => {},
    disabledExtensions: () => disabledList(),
    disabledExtensionsError: () => null,
    loadedExtensions: () => loaded(),
    ...(allowManage
      ? {
          setExtensionDisabled: async (id, disable) => {
            record(`setExtensionDisabled:${id}:${disable}`);
            if (refuse()) {
              throw new Error(`extension is not ${disable ? "installed" : "disabled"}: ${id}`);
            }
            if (disable) {
              const current = loaded().find((ext) => ext.id === id);
              loaded.set(loaded().filter((ext) => ext.id !== id));
              disabledList.set([
                ...disabledList().filter((entry) => entry.id !== id),
                {
                  id,
                  name: id,
                  version: current?.version ?? "0.1.0",
                  build: current?.build ?? 1,
                  api: current?.api ?? "1.2",
                  signer: "1a2b3c4d5e6f7a8b",
                },
              ]);
            } else {
              const backup = disabledList().find((entry) => entry.id === id);
              disabledList.set(disabledList().filter((entry) => entry.id !== id));
              loaded.set([
                ...loaded().filter((ext) => ext.id !== id),
                {
                  id,
                  version: backup?.version ?? "0.1.0",
                  build: backup?.build ?? 1,
                  api: backup?.api ?? "1.2",
                  state: "trial",
                },
              ]);
            }
          },
          uninstallExtension: async (id) => {
            record(`uninstallExtension:${id}`);
            loaded.set(loaded().filter((ext) => ext.id !== id));
            disabledList.set(disabledList().filter((entry) => entry.id !== id));
          },
        }
      : {}),
    ...(allowInstall
      ? {
          readExtensionFile: async (path: string) => {
            record(`readExtensionFile:${path}`);
            if (path.endsWith("untrusted.nshpkg")) {
              return new Uint8Array([0xff, 0x00]);
            }
            return new Uint8Array([4, 5, 6, 7]);
          },
          pickExtensionPackage: async () => new Uint8Array([1, 2, 3]),
          inspectExtensionBytes: async (bytes: Uint8Array) => {
            record(`inspectExtensionBytes:${bytes.length}`);
            if (bytes.length === 2 && bytes[0] === 0xff) {
              throw new Error("not a signed NSH package");
            }
            return verified;
          },
          installExtensionBytes: async (bytes: Uint8Array) => {
            record(`installExtensionBytes:${bytes.length}`);
            disabledList.set(disabledList().filter((entry) => entry.id !== verified.id));
            loaded.set([
              ...loaded().filter((ext) => ext.id !== verified.id),
              {
                id: verified.id,
                version: verified.version,
                build: verified.build,
                api: verified.api ?? "1.2",
                state: "trial",
              },
            ]);
          },
        }
      : {}),
  };
  return (
    <Window id="main" title="Plugins">
      <Scroll class="flex-1" testID="plugins-scroll">
        <PluginsSettings store={store} settings={settings} />
      </Scroll>
      <Text testID="extension-calls">{calls() || "none"}</Text>
    </Window>
  );
});
