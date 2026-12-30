import { FileDialog } from "nsh/desktop";
import type { DangoFbtEngineSession } from "dangofbt-native";
import type { DesktopShellHandle } from "../bridge/createNativeBridge";
import { readStartOnBoot, syncStartOnBoot, type ExtensionRevocationsController } from "../desktop";
import type { CustomSoundSlot } from "../desktop/audio";
import { supportsSteamVrOutputs, type PlatformCapabilities } from "../lib/platformCapabilities";
import { createNativeSettingsBackend, type SettingsBackend } from "../pages/settings";
import type { EngineStore, RouteId } from "../store";

export interface CreateAppSettingsBackendOptions {
  readonly store: EngineStore;
  readonly session: DangoFbtEngineSession;
  readonly desktopShell?: DesktopShellHandle | null;
  readonly capabilities: PlatformCapabilities;
  readonly canManageExtensionStore: boolean;
  readonly currentRoute: () => RouteId;
  readonly windowVisible: () => boolean;
  readonly onShortcutRecordingChange: (recording: boolean) => void;
  readonly onCustomSoundChanged: (slot: CustomSoundSlot) => void;
  readonly onConfigBackupRestored: () => void;
  readonly onResetGuiSettings: () => Promise<void>;
  readonly extensionRevocations?: ExtensionRevocationsController;
}

export function createAppSettingsBackend(options: CreateAppSettingsBackendOptions): SettingsBackend {
  const {
    store,
    session,
    desktopShell,
    capabilities,
    canManageExtensionStore,
    currentRoute,
    windowVisible,
    extensionRevocations,
  } = options;

  return createNativeSettingsBackend({
    store,
    getPreferences: () => session.getPreferences(),
    setPreference: (key, value) => session.setPreference(key, value),
    getEngineSettings: () => session.getEngineSettings(),
    setEngineSetting: (key, value) => session.setEngineSetting(key, value),
    createProfile: (kind, name) => session.createProfile(kind, name),
    duplicateProfile: (kind, source, name) => session.duplicateProfile(kind, source, name),
    renameProfile: (kind, oldName, newName) => session.renameProfile(kind, oldName, newName),
    deleteProfile: (kind, name) => session.deleteProfile(kind, name),
    setChecklistMuted: (step, muted) => session.setChecklistMuted(step, muted),
    setKeybind: (id, keys, delayMs) => session.setKeybind(id, [...keys], delayMs),
    onShortcutRecordingChange: options.onShortcutRecordingChange,
    setBoneRouting: (bones, output, enabled, epoch) =>
      session.setBoneRouting([...bones], output, enabled, epoch),
    gameOffsetsActive: () => currentRoute() === "/onboarding/body-proportions/game-offsets",
    previewGameOffsets: (offsets, epoch) => session.previewGameOffsets(offsets, epoch),
    setGameOffsets: (offsets, epoch) => session.setGameOffsets(offsets, epoch),
    listGameAvatars: (epoch) => session.listGameAvatars(epoch),
    clearGameAvatar: (epoch) => session.clearGameAvatar(epoch),
    setGameAvatarName: (avatarId, name, epoch) => session.setGameAvatarName(avatarId, name, epoch),
    setDriverFallbackSettings: (patch, epoch) =>
      session.setDriverFallbackSettings(patch, epoch),
    setVmcAvatarGlb: (name, bytes, epoch) => session.setVmcAvatarGlb(name, bytes, epoch),
    addVmcAvatarGlb: (name, bytes, epoch) => session.addVmcAvatarGlb(name, bytes, epoch),
    selectVmcAvatar: (id, epoch) => session.selectVmcAvatar(id, epoch),
    removeVmcAvatar: (id, epoch) => session.removeVmcAvatar(id, epoch),
    clearVmcAvatar: (epoch) => session.clearVmcAvatar(epoch),
    setCustomSound: (slot, fileName, bytes) => session.setCustomSound(slot, fileName, bytes),
    clearCustomSound: (slot) => session.clearCustomSound(slot),
    onCustomSoundChanged: options.onCustomSoundChanged,
    pickDirectory: capabilities.desktopFileDialogs
      ? (title) => FileDialog.openFolder({ title })
      : undefined,
    selectVrcOscTarget: (targetId) => session.selectVrcOscTarget(targetId),
    getVrcWarnings: () => session.getVrcWarnings(),
    setVrcWarningMuted: (id, muted) => session.setVrcWarningMuted(id, muted),
    getLogs: () => session.getLogs(),
    getLogsRevision: () => session.getLogsRevision(),
    clearLogs: () => session.clearLogs(),
    listLogFiles: () => session.listLogFiles(),
    readLogFile: (fileId) => session.readLogFile(fileId),
    openLogsDirectory: desktopShell && capabilities.desktopFileDialogs
      ? () => desktopShell.openLogsDirectory()
      : undefined,
    exportLogs: async (minimumLevel, exportOptions) =>
      typeof session.exportLogsFiltered === "function"
        ? session.exportLogsFiltered(minimumLevel, exportOptions?.source ?? null, exportOptions?.fileId ?? null)
        : session.exportLogs(minimumLevel),
    logsActive: () => windowVisible() && currentRoute() === "/settings/logs",
    getConnectionHealth: () => session.getConnectionHealth(),
    clearConnectionEvents: () => session.clearConnectionEvents(),
    diagnosticsActive: () => windowVisible() && currentRoute() === "/settings/diagnostics",
    warningsActive: () => windowVisible() && currentRoute() === "/settings/vrc-warnings",
    routingOrDriverActive: () =>
      windowVisible()
      && (currentRoute() === "/settings/driver"
        || currentRoute() === "/settings/routing"
        || currentRoute() === "/onboarding/body-proportions/game-offsets"
        || currentRoute() === "/settings/osc/vrchat"
        || currentRoute() === "/settings/osc/vmc"),
    syncStartOnBoot: capabilities.desktopLifecycle ? syncStartOnBoot : undefined,
    readStartOnBoot: capabilities.desktopLifecycle ? readStartOnBoot : undefined,
    steamvrLifecycleSupported: () => capabilities.steamvr && session.steamvrLifecycleSupported(),
    syncStartWithSteamVr: capabilities.steamvr
      ? (enabled) => session.syncStartWithSteamvr(enabled)
      : undefined,
    readStartWithSteamVr: capabilities.steamvr
      ? () => session.readStartWithSteamvr()
      : undefined,
    serialStart: capabilities.desktopSerialAndFlash
      ? (selection, baud) => session.serialStart(selection, baud)
      : undefined,
    serialResumeAfterTool: capabilities.desktopSerialAndFlash
      ? (selection, baud) => session.serialResumeAfterTool(selection, baud)
      : undefined,
    serialPoll: capabilities.desktopSerialAndFlash
      ? () => session.serialPoll()
      : undefined,
    serialPollStatus: capabilities.desktopSerialAndFlash
      ? () => session.serialPollStatus()
      : undefined,
    serialInspect: capabilities.desktopSerialAndFlash
      ? (port) => session.serialInspect(port)
      : undefined,
    serialDisconnect: capabilities.desktopSerialAndFlash
      ? () => session.serialDisconnect()
      : undefined,
    serialCloseSession: capabilities.desktopSerialAndFlash
      ? () => session.serialCloseSession()
      : undefined,
    serialPauseForTool: capabilities.desktopSerialAndFlash
      ? () => session.serialPauseForTool()
      : undefined,
    serialClear: capabilities.desktopSerialAndFlash
      ? (port) => session.serialClear(port)
      : undefined,
    serialSendCommand: capabilities.desktopSerialAndFlash
      ? (port, command) => session.serialSendCommand(port, command)
      : undefined,
    serialSendRawCommand: capabilities.desktopSerialAndFlash
      ? (port, command) => session.serialSendRawCommand(port, command)
      : undefined,
    serialSetWifi: capabilities.desktopSerialAndFlash
      ? (port, ssid, password) => session.serialSetWifi(port, ssid, password)
      : undefined,
    serialExportLogs: capabilities.desktopSerialAndFlash
      ? (content) => session.serialExportLogs(content)
      : undefined,
    serialStop: capabilities.desktopSerialAndFlash
      ? () => session.serialStop()
      : undefined,
    openConfigDirectory: desktopShell && capabilities.desktopFileDialogs
      ? () => desktopShell.openConfigDirectory()
      : undefined,
    maintenanceStatus: capabilities.steamvr
      ? () => session.maintenanceStatus()
      : undefined,
    steamvrDriverAction: capabilities.steamvr
      ? (action) => session.steamvrDriverAction(action)
      : undefined,
    setBindingsProviderAutoStart: supportsSteamVrOutputs(capabilities)
      ? (enabled) => session.setBindingsProviderAutoStart(enabled)
      : undefined,
    bindingsProviderAction: supportsSteamVrOutputs(capabilities)
      ? (action) => session.bindingsProviderAction(action)
      : undefined,
    openAppDirectory: desktopShell && capabilities.desktopFileDialogs
      ? () => desktopShell.openAppDirectory()
      : undefined,
    openMaintenanceTools: desktopShell && capabilities.desktopFileDialogs && capabilities.steamvr
      ? () => desktopShell.openMaintenanceTools()
      : undefined,
    exportConfigBackupToPath: capabilities.configBackupExport
      ? (path, includeMedia, nshStorageJson) =>
          session.exportConfigBackupToPath(path, includeMedia, nshStorageJson)
      : undefined,
    exportConfigBackupBytes: capabilities.configBackupExport
      ? (includeMedia, nshStorageJson) =>
          session.exportConfigBackupBytes(includeMedia, nshStorageJson)
      : undefined,
    inspectConfigBackupFile: (path) => session.inspectConfigBackupFile(path),
    inspectConfigBackupBytes: (bytes) => session.inspectConfigBackupBytes(bytes),
    importConfigBackupFile: (path) => session.importConfigBackupFile(path),
    importConfigBackupBytes: (bytes) => session.importConfigBackupBytes(bytes),
    pickSaveConfigBackupPath: capabilities.desktopFileDialogs
      ? (suggestedName) => FileDialog.saveFile({
          title: store.t("settings-maintenance-backup-save_title"),
          fileName: suggestedName,
          filters: [{ name: store.t("settings-maintenance-backup-filter"), extensions: ["zip"] }],
        })
      : undefined,
    pickOpenConfigBackupPath: capabilities.desktopFileDialogs
      ? () => FileDialog.openFile({
          title: store.t("settings-maintenance-backup-open_title"),
          filters: [{ name: store.t("settings-maintenance-backup-filter"), extensions: ["zip"] }],
        })
      : undefined,
    onConfigBackupRestored: options.onConfigBackupRestored,
    readRawConfig: () => session.readRawConfig(),
    resetSettings: async (scope) => {
      const result = session.resetSettings(scope);
      if (scope === "gui" || scope === "all") {
        await options.onResetGuiSettings();
      }
      return result;
    },
    getUserProportions: () => session.getUserProportions(),
    setUserHeight: (standingHeightMetres, epoch) =>
      session.setUserHeight(standingHeightMetres, epoch),
    setBoneProportions: (updates, resetToDefaults, epoch) =>
      session.setBoneProportions(updates, resetToDefaults, epoch),
    listDisabledExtensions: canManageExtensionStore
      ? () => session.listDisabledExtensions()
      : undefined,
    backupExtensionForDisable: canManageExtensionStore
      ? (id) => session.backupExtensionForDisable(id)
      : undefined,
    finishDisableBackup: canManageExtensionStore
      ? (id, commit) => session.finishDisableBackup(id, commit)
      : undefined,
    readDisabledExtensionBytes: canManageExtensionStore
      ? (id) => session.readDisabledExtensionBytes(id)
      : undefined,
    removeDisabledExtension: canManageExtensionStore
      ? (id) => session.removeDisabledExtension(id)
      : undefined,
    readExtensionFile: canManageExtensionStore
      ? (path) => session.readExtensionFile(path)
      : undefined,
    inspectExtensionBytes: canManageExtensionStore
      ? (bytes) => session.inspectExtensionBytes(bytes)
      : undefined,
    syncExtensionRevocations: extensionRevocations
      ? async () => { await extensionRevocations.syncNow(); }
      : undefined,
    ensureExtensionRevocationsFresh: extensionRevocations
      ? () => extensionRevocations.ensureFreshForInstall()
      : undefined,
    revokedExtensions: extensionRevocations
      ? () => extensionRevocations.revokedInstalledIds()
      : undefined,
  });
}
