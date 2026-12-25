import { cleanup, host, mount, Scroll, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n } from "dangofbt-native";
import { createEngineStore, type DangoFbtNativeBridge } from "../../../store";
import { applyDangoFbtTheme } from "../../../themes/presets";
import { MaintenanceSettings } from "../MaintenanceSettings";
import type { MaintenanceStatus, SettingsBackend } from "../settingsBackend";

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
  const currentStatus = signal<MaintenanceStatus>(baseStatus);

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

  const settings: SettingsBackend = {
    values: () => ({ bindingsProviderAutoStart: true }),
    maintenanceStatus: async () => currentStatus(),
    steamvrDriverAction: async () => "ok",
    bindingsProviderAction: async () => {},
  };

  return (
    <Window id="main" title="Maintenance">
      <View class="min-h-0 flex-1 bg-background">
        <Scroll class="flex-1">
          <View class="p-4">
            <MaintenanceSettings store={store} settings={settings} />
          </View>
        </Scroll>
      </View>
    </Window>
  );
});
