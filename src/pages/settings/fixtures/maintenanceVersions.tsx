import { cleanup, host, mount, Scroll, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n } from "dangofbt-native";
import { createEngineStore, type DangoFbtNativeBridge } from "../../../store";
import { applyDangoFbtTheme } from "../../../themes/presets";
import { MaintenanceSettings } from "../MaintenanceSettings";
import type {
  ConfigBackupExportResult,
  ConfigBackupPreview,
  MaintenanceStatus,
  PickedConfigBackup,
  SettingsBackend,
  UnregisterAllIntegrationsResult,
} from "../settingsBackend";

const baseStatus: MaintenanceStatus = {
  platform: "windows",
  steamvr: {
    running: false,
    openvrFound: true,
    bundledDirFound: true,
    bundledRegistered: true,
    bundledPaths: ["C:/Program Files/DangoFBT/driver"],
    bundledVersion: "0.3.2",
    registeredVersion: "0.3.2",
    bundledEnabled: true,
    bundledBlocked: false,
    officialDetected: true,
    officialPaths: ["C:/Program Files/SlimeVR/driver"],
    officialVersion: "0.14.1",
    officialEnabled: false,
    officialBlocked: false,
    driverConnected: false,
    conflictBothEnabled: false,
    flatpak: null,
  },
  bindingsProvider: {
    state: "stopped",
    lastError: null,
    retry: null,
    autoLaunchError: null,
    autoStart: true,
  },
  tools: {
    appDir: "C:/Program Files/DangoFBT",
    toolsLauncherFound: false,
    toolsLauncherPath: null,
  },
};

mount(() => {
  applyDangoFbtTheme("dango-dark", { locale: "en" });
  const mobileBackupOnly = host.params.mobileBackupOnly === true;
  const macosLoginOnly = host.params.macosLoginOnly === true;
  const currentStatus = signal<MaintenanceStatus>(baseStatus);
  const calls = signal("");
  const record = (entry: string) => calls.set([calls(), entry].filter(Boolean).join(" | "));

  let exportOverride: ConfigBackupExportResult | null | undefined = undefined;
  let importStorageWarning: string | null = null;
  let pickResult: PickedConfigBackup | null = mobileBackupOnly
    ? {
        kind: "bytes",
        bytes: new Uint8Array([0x50, 0x4b, 0x03, 0x04]),
        name: "mobile-restore.zip",
      }
    : {
        kind: "path",
        path: "C:/Backups/restore.zip",
        name: "restore.zip",
      };
  let previewResult: ConfigBackupPreview = {
    schemaVersion: 1,
    appId: "dev.dangovr.dangofbt",
    appVersion: "26.12.0-beta.9",
    createdAtMs: Date.UTC(2026, 11, 30, 12, 0, 0),
    fileCount: 8,
    mediaFileCount: 2,
    hasNshStorage: true,
    totalBytes: 8192,
  };
  let unregisterResult: UnregisterAllIntegrationsResult = {
    steamvrDriver: { status: "ok" },
    steamvrAutolaunch: { status: "ok" },
    launchAtLogin: { status: "ok" },
    allSucceeded: true,
  };

  const store = createEngineStore({
    onOverview: () => () => {},
    onUiState: () => () => {},
    dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
    format: (_locale, key, args) => NativeI18n.format("en", key, args ?? null),
    formatRich: (_locale, key, args) =>
      NativeI18n.formatRich("en", key, args ?? null) as ReturnType<DangoFbtNativeBridge["formatRich"]>,
  });
  cleanup(store.dispose);

  host.on<Partial<MaintenanceStatus["steamvr"]>>("steamvr", (patch) => {
    currentStatus.update((prev) => ({
      ...prev,
      steamvr: { ...prev.steamvr, ...patch },
    }));
  });
  host.on<ConfigBackupExportResult | null>("setExportResult", (next) => {
    exportOverride = next;
  });
  host.on<PickedConfigBackup | null>("setPickResult", (next) => {
    pickResult = next;
  });
  host.on<ConfigBackupPreview>("setImportPreview", (next) => {
    previewResult = next;
  });
  host.on<string | null>("setImportStorageWarning", (next) => {
    importStorageWarning = next;
  });
  host.on<UnregisterAllIntegrationsResult>("setUnregisterResult", (next) => {
    unregisterResult = next;
  });

  const backupImportHandlers: Pick<
    SettingsBackend,
    "pickConfigBackup" | "inspectConfigBackup" | "importConfigBackup"
  > = {
    pickConfigBackup: async () => {
      record("pick");
      return pickResult;
    },
    inspectConfigBackup: async (source) => {
      record(`inspect:${source.kind === "path" ? source.path : source.name}`);
      return previewResult;
    },
    importConfigBackup: async (source) => {
      record(`import:${source.kind === "path" ? source.path : source.name}`);
      return importStorageWarning
        ? { ...previewResult, restoredNshStorageKeys: 1, storageWarning: importStorageWarning }
        : { ...previewResult, restoredNshStorageKeys: 2 };
    },
  };

  const settings: SettingsBackend = mobileBackupOnly
    ? {
        values: () => ({ dateFormat: "YYYY-MM-DD" }),
        ...backupImportHandlers,
      }
    : macosLoginOnly
      ? {
          values: () => ({ dateFormat: "YYYY-MM-DD" }),
          steamvrLifecycleSupported: () => false,
          exportConfigBackup: async ({ includeMedia }) => {
            record(`export:${includeMedia}`);
            if (exportOverride !== undefined) return exportOverride;
            return {
              path: "/Users/test/Backups/dangofbt-backup.zip",
              fileCount: includeMedia ? 9 : 6,
              mediaFileCount: includeMedia ? 3 : 0,
              hasNshStorage: true,
              totalBytes: includeMedia ? 16384 : 4096,
            };
          },
          ...backupImportHandlers,
          unregisterAllIntegrations: async () => {
            record("unregisterAll");
            return unregisterResult;
          },
        }
      : {
          values: () => ({ bindingsProviderAutoStart: true, dateFormat: "YYYY-MM-DD" }),
          maintenanceStatus: async () => currentStatus(),
          steamvrDriverAction: async () => "ok",
          bindingsProviderAction: async () => {},
          exportConfigBackup: async ({ includeMedia }) => {
            record(`export:${includeMedia}`);
            if (exportOverride !== undefined) return exportOverride;
            return {
              path: "C:/Backups/dangofbt-backup.zip",
              fileCount: includeMedia ? 9 : 6,
              mediaFileCount: includeMedia ? 3 : 0,
              hasNshStorage: true,
              totalBytes: includeMedia ? 16384 : 4096,
            };
          },
          ...backupImportHandlers,
          unregisterAllIntegrations: async () => {
            record("unregisterAll");
            return unregisterResult;
          },
        };

  return (
    <Window id="main" title="Maintenance">
      <View class="min-h-0 flex-1 bg-background">
        <Scroll class="flex-1">
          <View class="p-4">
            <MaintenanceSettings store={store} settings={settings} />
          </View>
        </Scroll>
        <Text testID="maintenance-calls">{calls() || "none"}</Text>
      </View>
    </Window>
  );
});
