import { cleanup, host, mount, Scroll, signal, Text } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n } from "dangofbt-native";
import { createEngineStore } from "../../../store";
import { refreshLoadedNshExtensions } from "../../../lib/plugins";
import { PluginsSettings } from "../PluginsSettings";
import type { ExtensionPackageInfo, ExtensionStoreEntry, SettingsBackend, SettingValues } from "../settingsBackend";

mount(() => {
  const store = createEngineStore({
    onOverview: () => () => {},
    onUiState: () => () => {},
    dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
    format: (_, key, args) => NativeI18n.format("en", key, args),
    formatRich: (_, key, args) => [{ kind: "Text", text: NativeI18n.format("en", key, args) }],
  });
  cleanup(() => store.dispose());
  const initialStore: readonly ExtensionStoreEntry[] = Array.isArray(host.params.store)
    ? (host.params.store as unknown as readonly ExtensionStoreEntry[])
    : [
        { id: "dev.example.enabled", disabled: false },
        { id: "dev.example.disabled", disabled: true },
      ];
  const initialLoaded = Array.isArray(host.params.loaded)
    ? (host.params.loaded as unknown as readonly import("nsh/extensions").ExtensionInfo[])
    : [];
  const loaded = signal<readonly import("nsh/extensions").ExtensionInfo[]>(initialLoaded);
  const extensionStore = signal<readonly ExtensionStoreEntry[]>(initialStore);
  const calls = signal("");
  const refuse = signal(false);
  host.on("refuse", () => refuse.set(true));
  host.on("setStore", (next) => extensionStore.set(next as unknown as readonly ExtensionStoreEntry[]));
  host.on("refreshLoaded", () => refreshLoadedNshExtensions());

  const record = (call: string) => calls.set([calls(), call].filter(Boolean).join(" | "));
  const values = signal<Partial<SettingValues>>({});
  const verified: ExtensionPackageInfo = {
    id: "dev.example.new",
    name: "New Tools",
    version: "0.2.0",
    build: 3,
    installedBuild: 0,
    host: "dev.dangovr.dangofbt",
    api: "1.0",
    capabilities: null,
    signer: "1a2b3c4d5e6f7a8b",
  };
  const add = () => {
    extensionStore.set([...extensionStore(), { id: "dev.example.new", disabled: false }]);
  };
  const allowRestart = host.params.devMode !== true;
  const allowInstall = host.params.canInstall !== false;

  const settings: SettingsBackend = {
    values,
    set: async () => {},
    extensionStore: () => extensionStore(),
    extensionStoreError: () => null,
    loadedExtensions: () => loaded(),
    setExtensionDisabled: async (id, disabled) => {
      record(`setExtensionDisabled:${id}:${disabled}`);
      if (refuse()) {
        throw new Error(`extension is not ${disabled ? "installed" : "disabled"}: ${id}`);
      }
      extensionStore.set(
        extensionStore().map((entry) => (entry.id === id ? { ...entry, disabled } : entry)),
      );
    },
    uninstallExtension: async (id) => {
      record(`uninstallExtension:${id}`);
      extensionStore.set(extensionStore().filter((entry) => entry.id !== id));
    },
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
            add();
          },
        }
      : {}),
    ...(allowRestart
      ? {
          restartApp: async () => {
            record("restartApp");
            return true;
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
