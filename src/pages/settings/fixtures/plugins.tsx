import { cleanup, host, mount, Scroll, signal, Text } from "nsh";
import { Window } from "nsh/desktop";
import type { ExtensionInfo } from "nsh/extensions";
import { NativeI18n } from "dangofbt-native";
import { createDevToolsController, createEngineStore, type UiState } from "../../../store";
import {
  SLIMENRF_DEVTOOLS_EXTENSION_ID,
  cachedPluginMetadataMap,
  clearDevToolsCaptureShutdownError,
  createPluginHostDevTools,
  isExtensionActive,
  refreshLoadedNshExtensions,
  registerOfficialPluginId,
  registerPluginMetadata,
  setExtensionsRuntimeForTest,
  setPluginMetadataStorageForTest,
  setRevokedInstalledExtensionIds,
  uninstallHostExtension,
  unregisterPluginByOwner,
  type PluginLocalizedText,
  type StorageLike,
} from "../../../lib/plugins";
import { PluginsSettings } from "../PluginsSettings";
import type { DisabledExtensionEntry, ExtensionPackageInfo, SettingsBackend, SettingValues } from "../settingsBackend";

mount(() => {
  let emitUiState: ((state: UiState) => void) | null = null;
  const initialLocale = typeof host.params.locale === "string" ? host.params.locale : "en";
  const store = createEngineStore({
    onOverview: () => () => {},
    onUiState: (listener) => {
      emitUiState = listener;
      listener({
        bvhRecording: false,
        themeId: "dango-dark",
        locale: initialLocale,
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
  cleanup(() => store.dispose());

  const memoryBacking = new Map<string, string>();
  const memoryStorage: StorageLike = {
    getItem: (key) => memoryBacking.get(key) ?? null,
    setItem: (key, value) => {
      memoryBacking.set(key, value);
    },
    removeItem: (key) => {
      memoryBacking.delete(key);
    },
  };
  setPluginMetadataStorageForTest(memoryStorage);

  type FixtureMetadataEntry = {
    readonly pluginId: string;
    readonly name?: PluginLocalizedText;
    readonly description?: PluginLocalizedText;
    readonly throwDescription?: boolean;
    readonly throwName?: boolean;
  };
  const registeredMetadataIds = new Set<string>();
  const initialMetadataById = new Map<string, FixtureMetadataEntry>();
  const applyMetadataList = (
    entries: readonly FixtureMetadataEntry[],
    remember = false,
  ) => {
    for (const entry of entries) {
      if (remember) initialMetadataById.set(entry.pluginId, entry);
      registeredMetadataIds.add(entry.pluginId);
      registerPluginMetadata({
        pluginId: entry.pluginId,
        ...(entry.throwName
          ? {
              name: () => {
                throw new Error("broken name getter");
              },
            }
          : entry.name !== undefined
            ? { name: entry.name }
            : {}),
        ...(entry.throwDescription
          ? {
              description: () => {
                throw new Error("broken description getter");
              },
            }
          : entry.description !== undefined
            ? { description: entry.description }
            : {}),
      });
    }
  };
  if (Array.isArray(host.params.metadata)) {
    applyMetadataList(host.params.metadata as unknown as readonly FixtureMetadataEntry[], true);
  }
  host.on("setLocale", (locale) => {
    emitUiState?.({
      bvhRecording: false,
      themeId: "dango-dark",
      locale: String(locale),
      fastMode: true,
    });
  });
  host.on("registerMetadata", (payload) => {
    applyMetadataList([payload as FixtureMetadataEntry], true);
  });
  host.on("unregisterMetadata", (pluginId) => {
    const id = String(pluginId);
    unregisterPluginByOwner(id);
    registeredMetadataIds.delete(id);
  });
  cleanup(() => {
    for (const id of registeredMetadataIds) {
      unregisterPluginByOwner(id);
    }
    registeredMetadataIds.clear();
    initialMetadataById.clear();
    setPluginMetadataStorageForTest(null);
  });

  const initialLoaded: readonly ExtensionInfo[] = Array.isArray(host.params.loaded)
    ? (host.params.loaded as unknown as readonly ExtensionInfo[])
    : [
        { id: "dev.example.enabled", version: "0.1.0", build: 2, api: "2.0", state: "running" },
      ];
  const initialDisabled: readonly DisabledExtensionEntry[] = Array.isArray(host.params.disabled)
    ? (host.params.disabled as unknown as readonly DisabledExtensionEntry[])
    : [
        {
          id: "dev.example.disabled",
          name: "Disabled Tools",
          version: "0.1.0",
          build: 1,
          api: "2.0",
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
  host.on("setRevoked", (ids) => {
    setRevokedInstalledExtensionIds(Array.isArray(ids) ? ids.map(String) : []);
  });
  host.on("simulateCaptureShutdownFailure", async (rawMessage) => {
    const errorMessage = String(rawMessage || "Capture write failed");
    const disposeOfficial = registerOfficialPluginId(SLIMENRF_DEVTOOLS_EXTENSION_ID);
    try {
      const devTools = createDevToolsController({
        queryHidLog: async () => ({ entries: [], total: 0, dropped: 0, recording: true }),
        exportHidLogRecent: async () => ({ records: 0, reports: 0, bytes: 0, dropped: 0, sources: 0 }),
        startHidLogRecording: async () => {},
        stopHidLogRecording: async () => {
          throw new Error(errorMessage);
        },
        listRawCaptureSources: async () => [],
        startRawCapture: async () => ({ sampleCount: 0, tracks: [], warnings: [], error: null }),
        pollRawCapture: async () => ({ sampleCount: 0, tracks: [], warnings: [], error: null }),
        stopRawCapture: async () => ({ path: "", sampleCount: 0, trackCount: 0, warnings: [] }),
        loadVqfRecording: async () => { throw new Error("unused"); },
        pollVqfReplay: async () => { throw new Error("unused"); },
        selectVqfTrack: async () => { throw new Error("unused"); },
        updateVqfSettings: async () => { throw new Error("unused"); },
        vqfChartPoints: async () => [],
        vqfDrift: async () => ({
          a: 0, b: 0, durationS: 0, continuous: true,
          drift6Deg: null, drift9Deg: null, rate6DegMin: null, rate9DegMin: null,
        }),
        importVqfPreset: async () => { throw new Error("unused"); },
        exportVqfPreset: async () => {},
        exportVqfZip: async () => {},
      });
      await devTools.startHidLogRecording("/logs/shutdown.hidlog");
      const wrapped = createPluginHostDevTools(devTools, () => true).acquire(SLIMENRF_DEVTOOLS_EXTENSION_ID);
      await wrapped.stopActiveCaptures?.().catch(() => {});
    } finally {
      disposeOfficial();
    }
  });
  host.on("simulateListError", (rawMessage) => {
    const message = String(rawMessage || "Extensions runtime list failed");
    setExtensionsRuntimeForTest({
      list: () => {
        throw new Error(message);
      },
      activate: async () => [],
      install: async () => ({ id: "dev.example.none", ok: false }),
      uninstall: async () => {},
    });
    refreshLoadedNshExtensions();
  });
  cleanup(() => {
    clearDevToolsCaptureShutdownError();
    setRevokedInstalledExtensionIds([]);
    setExtensionsRuntimeForTest(null);
  });

  const record = (call: string) => calls.set([calls(), call].filter(Boolean).join(" | "));
  const values = signal<Partial<SettingValues>>(
    host.params.developerMode === true ? { developerMode: true } : {},
  );
  host.on("setDeveloperMode", (enabled) => {
    values.set({ ...values(), developerMode: enabled === true });
  });
  const verified: ExtensionPackageInfo = {
    id: "dev.example.new",
    name: "New Tools",
    version: "0.2.0",
    build: 3,
    installedBuild: 0,
    host: "dev.dangovr.dangofbt",
    api: "2.0",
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
              unregisterPluginByOwner(id);
              registeredMetadataIds.delete(id);
              loaded.set(loaded().filter((ext) => ext.id !== id));
              disabledList.set([
                ...disabledList().filter((entry) => entry.id !== id),
                {
                  id,
                  name: id,
                  version: current?.version ?? "0.1.0",
                  build: current?.build ?? 1,
                  api: current?.api ?? "2.0",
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
                  api: backup?.api ?? "2.0",
                  state: "trial",
                },
              ]);
              const savedMeta = initialMetadataById.get(id);
              if (savedMeta) applyMetadataList([savedMeta]);
            }
          },
          uninstallExtension: async (id) => {
            record(`uninstallExtension:${id}`);
            unregisterPluginByOwner(id);
            registeredMetadataIds.delete(id);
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
                api: verified.api ?? "2.0",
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
      <Text testID="slimenrf-active-state">{`slimenrfActive:${String(isExtensionActive("dev.dangovr.dangofbt.slimenrf"))}`}</Text>
      <Text testID="cached-metadata-ids">{`cachedMetadata:${Array.from(cachedPluginMetadataMap().keys()).sort().join(",")}`}</Text>
    </Window>
  );
});
