import { cleanup, computed, effect, Picker, signal, Storage, untracked } from "nsh";
import type { ExtensionInfo } from "nsh/extensions";
import {
  ANNOUNCEMENTS_CACHE_STORAGE_KEY,
  ANNOUNCEMENTS_READ_IDS_STORAGE_KEY,
  ANNOUNCEMENTS_SCHEMA_VERSION,
} from "../../desktop/announcementsFeed";
import { CUSTOM_SOUND_SLOTS, type CustomSoundSlot } from "../../desktop/audio";
import { isDateFormatPreference, type DateFormatPreference } from "../../lib/dateFormat";
import { defaultHomeLayout } from "../../lib/platformCapabilities";
import {
  beginUserExtensionLifecycleMutation,
  clearOfficialExtensionUninstalled,
  installHostExtension,
  markOfficialExtensionUninstalled,
  refreshLoadedNshExtensions,
  uninstallHostExtension,
  type ExtensionStorageWriteResult,
  type NshExtensionActivation,
  type StorageLike,
} from "../../lib/plugins";
import type { Bone, ChecklistStepId, EngineStore, ProfileEpoch, TrackerKey, Translate } from "../../store";
import { DANGOFBT_FONTS, type DangoFbtFontId } from "../../themes/fonts";
import {
  clampProportionsPreviewWidth,
  clampSettingsSidebarWidth,
  PROPORTIONS_PREVIEW_DEFAULT_WIDTH,
  SETTINGS_SIDEBAR_DEFAULT_WIDTH,
} from "../../ui";
import {
  LOG_LEVELS,
  type ConfigBackupExportResult,
  type ConfigBackupImportResult,
  type ConfigBackupPreview,
  type ConnectionEventItem,
  type ConnectionEventReason,
  type ConnectionHealthSnapshot,
  type DisabledExtensionEntry,
  type DriverFallbackPatch,
  type DriverFallbackStatus,
  type ExtensionPackageInfo,
  type FootOutputAnchor,
  type GameOffsets,
  type GameOffsetEdit,
  type GameAvatar,
  type GameOffsetLimits,
  type IntegrationCleanupStepResult,
  type LogEntry,
  type LogFileItem,
  type LogLevel,
  type LogOrigin,
  type LogSortOrder,
  type LogsViewState,
  type PickedConfigBackup,
  type ProfileKind,
  type RoutingMatrix,
  type RoutingOutput,
  type SerialCommand,
  type SerialState,
  type SettingValues,
  type SettingsBackend,
  type Shortcut,
  type SteamVrDriverAction,
  type TrackerConnectionHealth,
  type UnregisterAllIntegrationsResult,
  type VmcAvatarOption,
  type VmcStatus,
  type VrcOscStatus,
  type VrcWarning,
} from "./settingsBackend";
import { createSerialConsoleSession } from "./serialConsoleSession";

export interface RawShortcut {
  readonly id: string;
  readonly label?: string;
  readonly keys: readonly string[];
  readonly delayMs: number;
}

export interface RawVrcWarning {
  readonly id: string;
  readonly label?: string;
  readonly kind?: "bool" | "heightMetres" | "trackerModel" | "spineMode" | "avatarMeasurementType";
  readonly current: boolean | number | string | null;
  readonly recommended: boolean | number | string | readonly string[];
  readonly valid: boolean;
  readonly muted: boolean;
}

export interface NativeSettingsAdapter {
  store: EngineStore;
  getPreferences(): unknown;
  setPreference(key: string, value: SettingValues[keyof SettingValues]): unknown;
  getEngineSettings(): unknown;
  setEngineSetting(key: string, value: string | number | boolean): unknown;
  createProfile(kind: ProfileKind, name: string): unknown;
  duplicateProfile?(kind: ProfileKind, sourceName: string, newName: string): unknown;
  renameProfile?(kind: ProfileKind, oldName: string, newName: string): unknown;
  deleteProfile(kind: ProfileKind, name: string): unknown;
  setChecklistMuted(step: ChecklistStepId, muted: boolean): unknown;
  serialStart?(selection: string | null, baud: number): unknown;
  serialResumeAfterTool?(selection: string | null, baud: number): unknown;
  serialPoll?(): unknown;
  serialPollStatus?(): unknown;
  serialInspect?(port: string | null): unknown;
  serialDisconnect?(): unknown;
  serialCloseSession?(): unknown;
  serialPauseForTool?(): unknown;
  serialClear?(port: string | null): void;
  serialSendCommand?(port: string, command: SerialCommand): void | Promise<void>;
  serialSendRawCommand?(port: string, command: string): void | Promise<void>;
  serialSetWifi?(port: string, ssid: string, password: string): void | Promise<void>;
  serialExportLogs?(content: string): string | Promise<string>;
  serialStop?(): void;
  openConfigDirectory?(): void | Promise<void>;
  readRawConfig(): string | Promise<string>;
  resetSettings?(scope: "gui" | "server" | "all"): unknown;
  getUserProportions?(): unknown;
  setUserHeight?(standingHeightMetres: number, epoch: number): unknown;
  setBoneProportions?(updates: Record<string, number>, resetToDefaults: boolean, epoch: number): unknown;
  setKeybind?(id: string, keys: readonly string[], delayMs: number): unknown;
  onShortcutRecordingChange?(recording: boolean): void;
  setBoneRouting?(bones: readonly Bone[], output: RoutingOutput, enabled: boolean, epoch: number): unknown;
  gameOffsetsActive?: () => boolean;
  listGameAvatars?(epoch: number): unknown;
  clearGameAvatar?(epoch: number): unknown;
  setGameAvatarName?(avatarId: string, name: string | null, epoch: number): unknown;
  previewGameOffsets?(offsets: GameOffsetEdit | null, epoch: number): void;
  setGameOffsets?(offsets: GameOffsetEdit, epoch: number): unknown;
  setDriverFallbackSettings?(patch: DriverFallbackPatch, epoch: number): unknown;
  setVmcAvatarGlb?(name: string, bytes: Uint8Array, epoch: number): unknown;
  addVmcAvatarGlb?(name: string, bytes: Uint8Array, epoch: number): unknown;
  selectVmcAvatar?(id: string, epoch: number): unknown;
  removeVmcAvatar?(id: string, epoch: number): unknown;
  clearVmcAvatar?(epoch: number): unknown;
  pickVmcAvatarFile?(extensions: readonly [".vrm", ".glb"]): Promise<{ name: string; bytes: Uint8Array } | null>;
  setCustomSound?(slot: string, fileName: string, bytes: Uint8Array): unknown;
  clearCustomSound?(slot: string): unknown;
  pickSoundFile?(): Promise<{ name: string; bytes: Uint8Array } | null>;
  onCustomSoundChanged?(slot: CustomSoundSlot): void;
  pickDirectory?(title: string): Promise<string | null>;
  selectVrcOscTarget?(targetId: string): unknown;
  getVrcWarnings?(): unknown;
  setVrcWarningMuted?(id: string, muted: boolean): unknown;
  getLogs?(): unknown;
  getLogsRevision?(): string;
  clearLogs?(): void;
  getConnectionHealth?(): unknown;
  clearConnectionEvents?(): void;
  diagnosticsActive?: () => boolean;
  listLogFiles?(): unknown;
  readLogFile?(fileId: string): unknown;
  openLogsDirectory?(): void | Promise<void>;
  exportLogs?(minimumLevel: LogLevel | null, options?: { source?: "all" | LogOrigin; fileId?: string | null }): string | void | Promise<string | void>;
  logsActive?: () => boolean;
  warningsActive?: () => boolean;
  routingOrDriverActive?: () => boolean;
  syncStartOnBoot?(enabled: boolean): Promise<void>;
  readStartOnBoot?(): Promise<boolean | null>;
  steamvrLifecycleSupported?: () => boolean;
  syncStartWithSteamVr?(enabled: boolean): Promise<void>;
  readStartWithSteamVr?(): Promise<boolean | null>;
  maintenanceStatus?(): unknown;
  steamvrDriverAction?(action: SteamVrDriverAction): Promise<string>;
  setBindingsProviderAutoStart?(enabled: boolean): void | Promise<void>;
  bindingsProviderAction?(action: "start" | "stop" | "restart" | "disable"): void | Promise<void>;
  openAppDirectory?(): void | Promise<void>;
  openMaintenanceTools?(): void | Promise<void>;
  exportConfigBackupToPath?(
    path: string | null,
    includeMedia: boolean,
    nshStorageJson: string | null,
  ): unknown;
  exportConfigBackupBytes?(
    includeMedia: boolean,
    nshStorageJson: string | null,
  ): Uint8Array | Promise<Uint8Array>;
  inspectConfigBackupFile?(path: string): unknown;
  inspectConfigBackupBytes?(bytes: Uint8Array): unknown;
  importConfigBackupFile?(path: string): unknown;
  importConfigBackupBytes?(bytes: Uint8Array): unknown;
  pickSaveConfigBackupPath?(suggestedName: string): Promise<string | null>;
  pickOpenConfigBackupPath?(): Promise<string | null>;
  pickConfigBackupFiles?: typeof Picker.pickFiles;
  backupStorage?: BackupStorageAdapter;
  onConfigBackupRestored?(): void | Promise<void>;
  listDisabledExtensions?(): unknown;
  backupExtensionForDisable?(id: string): unknown;
  finishDisableBackup?(id: string, commit: boolean): unknown;
  readDisabledExtensionBytes?(id: string): Uint8Array | Promise<Uint8Array>;
  removeDisabledExtension?(id: string): unknown;
  readExtensionFile?(path: string): Uint8Array | Promise<Uint8Array>;
  inspectExtensionBytes?(bytes: Uint8Array): unknown;
  installHostExtension?(bytes: Uint8Array): Promise<NshExtensionActivation>;
  uninstallHostExtension?(id: string): Promise<void>;
  waitForExtensionDownload?(id: string): Promise<void>;
  listLoadedExtensions?(): readonly ExtensionInfo[];
  syncExtensionRevocations?(): Promise<void>;
  ensureExtensionRevocationsFresh?(): Promise<void>;
  revokedExtensions?: () => readonly string[];
  extensionStorage?: StorageLike;
  pickExtensionFiles?: typeof Picker.pickFiles;
}

/** Matches Rust `extension_store::MAX_PACKAGE_BYTES` (64 MiB). */
export const MAX_EXTENSION_PACKAGE_BYTES = 64 * 1024 * 1024;

/** Matches Rust `config_backup::MAX_ZIP_ARCHIVE_BYTES` (256 MiB). */
export const MAX_CONFIG_BACKUP_BYTES = 256 * 1024 * 1024;

/** Transient NSH Storage keys excluded from portable configuration backups. */
export const TRANSIENT_NSH_STORAGE_KEYS: ReadonlySet<string> = new Set([
  ANNOUNCEMENTS_CACHE_STORAGE_KEY,
]);

const EMPTY_ANNOUNCEMENTS_READ_STATE_JSON = JSON.stringify({
  schemaVersion: ANNOUNCEMENTS_SCHEMA_VERSION,
  readIds: [],
});

export interface BackupStorageAdapter {
  keys(): Promise<readonly string[]>;
  getItem(key: string): Promise<string | null>;
  setItem(key: string, value: string): Promise<void>;
}

function isTransientStorageKey(key: string): boolean {
  return TRANSIENT_NSH_STORAGE_KEYS.has(key) || key.endsWith(".cache");
}

/** Exports non-transient NSH `Storage` entries as a JSON object string, preserving empty announcement read history. */
export async function collectNshStorageSnapshot(
  storage: BackupStorageAdapter = Storage,
): Promise<string> {
  const keys = [...(await storage.keys())].sort();
  const entries = new Map<string, string>();
  for (const key of keys) {
    if (!key || isTransientStorageKey(key)) continue;
    const value = await storage.getItem(key);
    if (typeof value === "string") {
      entries.set(key, value);
    }
  }
  if (!entries.has(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY)) {
    entries.set(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY, EMPTY_ANNOUNCEMENTS_READ_STATE_JSON);
  }
  const snapshot: Record<string, string> = {};
  for (const key of [...entries.keys()].sort()) {
    snapshot[key] = entries.get(key)!;
  }
  return JSON.stringify(snapshot);
}

interface NshStorageRestoreReport {
  readonly restored: number;
  readonly failedKeys: readonly { readonly key: string; readonly error: string }[];
}

async function restoreNshStorageSnapshotWithReport(
  rawJson: string | null | undefined,
  storage: BackupStorageAdapter = Storage,
): Promise<NshStorageRestoreReport> {
  const failedKeys: { readonly key: string; readonly error: string }[] = [];
  const writeKey = async (key: string, value: string): Promise<boolean> => {
    try {
      await storage.setItem(key, value);
      return true;
    } catch (cause) {
      const detail = cause instanceof Error && cause.message.trim()
        ? cause.message.trim()
        : String(cause ?? "Unknown error");
      failedKeys.push({ key, error: detail });
      return false;
    }
  };

  if (!rawJson) {
    await writeKey(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY, EMPTY_ANNOUNCEMENTS_READ_STATE_JSON);
    return { restored: 0, failedKeys };
  }
  const parsed: unknown = JSON.parse(rawJson);
  if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
    throw new Error("Invalid NSH storage snapshot payload.");
  }
  let restored = 0;
  let sawAnnouncementsReadIds = false;
  for (const [key, value] of Object.entries(parsed as Record<string, unknown>)) {
    if (!key || isTransientStorageKey(key) || typeof value !== "string") continue;
    if (key === ANNOUNCEMENTS_READ_IDS_STORAGE_KEY) {
      sawAnnouncementsReadIds = true;
    }
    if (await writeKey(key, value)) {
      restored += 1;
    }
  }
  if (!sawAnnouncementsReadIds) {
    await writeKey(ANNOUNCEMENTS_READ_IDS_STORAGE_KEY, EMPTY_ANNOUNCEMENTS_READ_STATE_JSON);
  }
  return { restored, failedKeys };
}

/** Restores non-transient string entries from a backup's `nsh-storage.json` into NSH `Storage`. */
export async function restoreNshStorageSnapshot(
  rawJson: string | null | undefined,
  storage: BackupStorageAdapter = Storage,
): Promise<number> {
  const report = await restoreNshStorageSnapshotWithReport(rawJson, storage);
  if (report.failedKeys.length > 0) {
    const summary = report.failedKeys.map((entry) => `${entry.key}: ${entry.error}`).join("; ");
    throw new Error(summary);
  }
  return report.restored;
}

export function suggestedConfigBackupFilename(now = new Date()): string {
  const pad = (n: number) => String(n).padStart(2, "0");
  const stamp = [
    now.getUTCFullYear(),
    pad(now.getUTCMonth() + 1),
    pad(now.getUTCDate()),
    "-",
    pad(now.getUTCHours()),
    pad(now.getUTCMinutes()),
    pad(now.getUTCSeconds()),
  ].join("");
  return `dangofbt-backup-${stamp}.zip`;
}

function parseConfigBackupPreview(raw: unknown): ConfigBackupPreview {
  const row = (raw && typeof raw === "object" ? raw : {}) as Record<string, unknown>;
  const num = (value: unknown) => (typeof value === "number" && Number.isFinite(value) ? value : 0);
  const str = (value: unknown) => (typeof value === "string" ? value : "");
  return {
    schemaVersion: num(row.schemaVersion),
    appId: str(row.appId),
    appVersion: str(row.appVersion),
    createdAtMs: num(row.createdAtMs),
    fileCount: num(row.fileCount),
    mediaFileCount: num(row.mediaFileCount),
    hasNshStorage: row.hasNshStorage === true,
    totalBytes: num(row.totalBytes),
  };
}

function parseConfigBackupExportResult(raw: unknown): ConfigBackupExportResult {
  const row = (raw && typeof raw === "object" ? raw : {}) as Record<string, unknown>;
  const num = (value: unknown) => (typeof value === "number" && Number.isFinite(value) ? value : 0);
  return {
    path: typeof row.path === "string" ? row.path : null,
    fileCount: num(row.fileCount),
    mediaFileCount: num(row.mediaFileCount),
    hasNshStorage: row.hasNshStorage === true,
    totalBytes: num(row.totalBytes),
  };
}

const defaults = {
  dateFormat: "auto" as DateFormatPreference,
  font: "poppins" as DangoFbtFontId,
  fallbackFont: "",
  uiScalePercent: 100,
  minimizeToTray: false,
  trayBehaviorConfigured: false,
  closeBehavior: "ask" as SettingValues["closeBehavior"],
  bindingsProviderAutoStart: true,
  gamepadNavigation: true,
  startOnBoot: false,
  startWithSteamVr: false,
  closeWithSteamVr: false,
  steamVrOverlay: false,
  steamVrTrackerAlerts: true,
  steamVrHidTrackerAlerts: false,
  steamVrLowBatteryAlerts: true,
  steamVrCalibrationGuide: true,
  discordPresence: false,
  resetSounds: true,
  resetVolumePercent: 50,
  connectedTrackersWarning: true,
  bvhDirectory: "",
  homeLayout: "table" as SettingValues["homeLayout"],
  homeSidebarVisible: true,
  homeSidebarLayout: "split" as SettingValues["homeSidebarLayout"],
  homeSidebarWidth: 320,
  settingsSidebarWidth: SETTINGS_SIDEBAR_DEFAULT_WIDTH,
  proportionsPreviewWidth: PROPORTIONS_PREVIEW_DEFAULT_WIDTH,
  skeletonMesh: true,
  skeletonPreviewVisible: true,
  skeletonPreviewHeightVisible: true,
  trackerDisplay: "all" as SettingValues["trackerDisplay"],
  colType: false,
  colBattery: true,
  colPing: true,
  colTps: true,
  colRotation: true,
  colTemperature: true,
  colLinearAcceleration: true,
  colPosition: false,
  colContinuousCalibration: true,
  colUrl: false,
  colPairingId: false,
  homeTableColumnWidths: "",
  homeTableColumnOrder: "",
  homeTableSort: "",
  logSortOrder: "asc" as LogSortOrder,
  serialKeepOpen: false,
  radioChartWindowSec: 60,
  showBatteryVoltage: true,
  showNumericSignal: true,
  showMountingAngle: true,
  showTrackerStatusDetails: false,
  developerMode: false,
  gameOffsetsDevMigrationNotice: false,
  highContrast: false,
  preciseRotation: false,
  rawSlimeRotation: false,
  updateChannel: "stable" as SettingValues["updateChannel"],
  autoCheckUpdates: true,
  lastUpdateCheckAt: 0,
  dismissedUpdateVersions: {} as SettingValues["dismissedUpdateVersions"],
} satisfies Partial<SettingValues>;

const RADIO_WINDOW_MIN_SEC = 5;
const RADIO_WINDOW_MAX_SEC = 300;
const RADIO_WINDOW_STEP_SEC = 5;
const HOME_SIDEBAR_MIN_WIDTH = 280;
const HOME_SIDEBAR_MAX_WIDTH = 720;

function clampRadioChartWindowSec(value: number): number {
  const snapped = Math.round(value / RADIO_WINDOW_STEP_SEC) * RADIO_WINDOW_STEP_SEC;
  return Math.max(RADIO_WINDOW_MIN_SEC, Math.min(RADIO_WINDOW_MAX_SEC, snapped));
}

function clampHomeSidebarWidth(value: number): number {
  return Math.max(HOME_SIDEBAR_MIN_WIDTH, Math.min(HOME_SIDEBAR_MAX_WIDTH, Math.round(value)));
}

function parseFootOutputAnchor(raw: unknown): FootOutputAnchor {
  return raw === "instep" || raw === "ankle" || raw === "classic" ? raw : "ankle";
}

function parseHipAnchor(value: GameAvatar["hipAnchor"]): GameAvatar["hipAnchor"] {
  if (value === "pelvis" || value === 50) return "pelvis";
  if (value === "waist" || value === 100) return "waist";
  return typeof value === "number" && Number.isInteger(value) && value > 0 && value < 100 ? value : "legs";
}

function normalizeGameProportions(raw: GameAvatar): GameAvatar {
  const hipAnchor = parseHipAnchor(raw.hipAnchor);
  const chestAnchor = raw.chestAnchor === "upper" || raw.chestAnchor === "center" || raw.chestAnchor === "lower"
    ? raw.chestAnchor
    : "center";
  const rotation = raw.chestRotationPercent;
  const chestRotationPercent = Number.isInteger(rotation) && rotation >= 0 && rotation <= 100 ? rotation : 50;
  const ankleMode = raw.ankleMode === "tracker" ? "tracker" : "skeleton";
  if (hipAnchor === raw.hipAnchor && ankleMode === raw.ankleMode && raw.torsoPercent != null
    && chestAnchor === raw.chestAnchor && chestRotationPercent === raw.chestRotationPercent
    && raw.ankleHeightCm != null && raw.ankleShiftCm != null) return raw;
  return {
    ...raw, hipAnchor, chestAnchor, chestRotationPercent, ankleMode,
    torsoPercent: raw.torsoPercent ?? 100,
    ankleHeightCm: raw.ankleHeightCm ?? 0,
    ankleShiftCm: raw.ankleShiftCm ?? 0,
  };
}

function normalizeGameAvatars(raw: Record<string, GameAvatar>) {
  let profiles = raw;
  for (const id in raw) {
    const profile = raw[id]!;
    const normalized = normalizeGameProportions(profile);
    if (profile !== normalized) {
      if (profiles === raw) profiles = { ...raw };
      profiles[id] = normalized;
    }
  }
  return profiles;
}

function normalizeGameOffsets(raw: GameOffsetEdit): GameOffsetEdit {
  const proportions = normalizeGameProportions(raw);
  const footAnchor = parseFootOutputAnchor(raw.footAnchor);
  if (proportions === raw && footAnchor === raw.footAnchor) return raw;
  return { ...raw, ...proportions, footAnchor };
}

type UiPreferences = Pick<SettingValues, keyof typeof defaults>;

interface EngineSettingsSnapshot {
  values: Readonly<Partial<SettingValues>>;
  profiles: Readonly<Record<ProfileKind, readonly string[]>>;
  mutedChecklist: readonly ChecklistStepId[];
  shortcuts?: readonly RawShortcut[];
  routing?: RoutingMatrix | null;
  gameOffsets?: GameOffsets;
  gameAvatars?: Record<string, GameAvatar>;
  gameAvatarNames?: Record<string, string>;
  gameOffsetLimits?: GameOffsetLimits;
  manualTrackerOverlap?: boolean;
  driverBindings?: "connected" | "waiting" | "disabled" | "unavailable";
  driverFallbackStatus?: DriverFallbackStatus | null;
  vrcOscStatus?: VrcOscStatus | null;
  vmcStatus?: VmcStatus | null;
  vmcAvatar?: string | null;
  vmcAvatars?: readonly VmcAvatarOption[];
  errorReportingConfigured?: boolean;
}

const SHORTCUT_LABEL_KEYS: Readonly<Record<string, string>> = {
  FULL_RESET: "settings-keybinds_full-reset",
  YAW_RESET: "settings-keybinds_yaw-reset",
  MOUNTING_RESET: "settings-keybinds_mounting-reset",
  FEET_MOUNTING_RESET: "settings-keybinds_feet-mounting-reset",
  PAUSE_TRACKING: "settings-keybinds_pause-tracking",
};

const VRC_WARNING_LABEL_KEYS: Readonly<Record<string, string>> = {
  legacyModeOk: "vrc_config-legacy_mode",
  shoulderTrackingOk: "vrc_config-disable_shoulder_tracking",
  userHeightOk: "vrc_config-user_height",
  calibrationVisualsOk: "vrc_config-calibration_visuals",
  trackerModelOk: "vrc_config-tracker_model",
  spineModeOk: "vrc_config-spine_mode",
  avatarMeasurementTypeOk: "vrc_config-avatar_measurement_type",
};

function readCustomSounds(json: unknown): Readonly<Partial<Record<CustomSoundSlot, string>>> {
  const stored = json !== null && typeof json === "object" ? (json as Record<string, unknown>).customSounds : null;
  if (!stored || typeof stored !== "object") return {};
  const map = stored as Record<string, unknown>;
  const out: Partial<Record<CustomSoundSlot, string>> = {};
  for (const slot of CUSTOM_SOUND_SLOTS) {
    const entry = map[slot];
    if (entry && typeof entry === "object" && typeof (entry as { fileName?: unknown }).fileName === "string") {
      out[slot] = (entry as { fileName: string }).fileName;
    }
  }
  return out;
}

function readPreferences(json: unknown): UiPreferences {
  const stored = json !== null && typeof json === "object" ? json as Record<string, unknown> : {};
  const merged = { ...defaults, homeLayout: defaultHomeLayout() };
  for (const key of Object.keys(defaults) as (keyof UiPreferences)[]) {
    const value =
      key === "colContinuousCalibration" && stored[key] === undefined
        ? stored.colStayAligned
        : stored[key];
    if (key === "dateFormat") {
      if (isDateFormatPreference(value)) merged.dateFormat = value;
    } else if (key === "font") {
      if (typeof value === "string" && Object.hasOwn(DANGOFBT_FONTS, value)) merged.font = value as DangoFbtFontId;
    } else if (key === "homeLayout") {
      if (value === "cards" || value === "table") merged.homeLayout = value;
    } else if (key === "homeSidebarLayout") {
      if (value === "split" || value === "full") merged.homeSidebarLayout = value;
    } else if (key === "trackerDisplay") {
      if (value === "assigned" || value === "all") merged.trackerDisplay = value;
    } else if (key === "logSortOrder") {
      if (value === "asc" || value === "desc") merged.logSortOrder = value;
    } else if (key === "closeBehavior") {
      if (value === "ask" || value === "minimize" || value === "quit") merged.closeBehavior = value;
    } else if (key === "updateChannel") {
      if (value === "stable" || value === "beta" || value === "nightly") merged.updateChannel = value;
    } else if (key === "dismissedUpdateVersions") {
      if (value && typeof value === "object") merged.dismissedUpdateVersions = value as SettingValues["dismissedUpdateVersions"];
    } else if (key === "lastUpdateCheckAt") {
      if (typeof value === "number" && Number.isFinite(value) && value >= 0) {
        merged.lastUpdateCheckAt = Math.trunc(value);
      }
    } else if (key === "fallbackFont" || key === "bvhDirectory" || key === "homeTableColumnWidths" || key === "homeTableColumnOrder" || key === "homeTableSort") {
      if (typeof value === "string") merged[key] = value;
    } else if (key === "radioChartWindowSec") {
      if (typeof value === "number" && Number.isFinite(value)) {
        merged.radioChartWindowSec = clampRadioChartWindowSec(value);
      }
    } else if (key === "homeSidebarWidth") {
      if (typeof value === "number" && Number.isFinite(value)) {
        merged.homeSidebarWidth = clampHomeSidebarWidth(value);
      }
    } else if (key === "settingsSidebarWidth") {
      if (typeof value === "number" && Number.isFinite(value)) {
        merged.settingsSidebarWidth = clampSettingsSidebarWidth(value);
      }
    } else if (key === "proportionsPreviewWidth") {
      if (typeof value === "number" && Number.isFinite(value)) {
        merged.proportionsPreviewWidth = clampProportionsPreviewWidth(value);
      }
    } else if (key === "uiScalePercent" || key === "resetVolumePercent") {
      if (typeof value === "number") merged[key] = value;
    } else if (typeof value === "boolean") {
      (merged as Record<string, unknown>)[key] = value;
    }
  }
  if (stored.closeBehavior !== "ask" && stored.closeBehavior !== "minimize" && stored.closeBehavior !== "quit") {
    if (merged.trayBehaviorConfigured) {
      merged.closeBehavior = merged.minimizeToTray ? "minimize" : "quit";
    } else {
      merged.closeBehavior = "ask";
    }
  }
  return merged;
}

function formatVrcValue(t: Translate, kind: RawVrcWarning["kind"], value: RawVrcWarning["recommended"] | null): string {
  if (value === null) return "—";
  switch (kind) {
    case "bool":
      return t(value === true ? "vrc_config-on" : "vrc_config-off");
    case "heightMetres":
      return typeof value === "number" && Number.isFinite(value) ? `${(value * 100).toFixed(1)} cm` : String(value);
    case "trackerModel":
      return t(`vrc_config-tracker_model-${String(value).toUpperCase()}`);
    case "spineMode":
      return Array.isArray(value)
        ? value.map((mode) => t(`vrc_config-spine_mode-${mode}`)).join("\n")
        : t(`vrc_config-spine_mode-${value}`);
    case "avatarMeasurementType":
      return t(`vrc_config-avatar_measurement_type-${String(value).toUpperCase()}`);
    default:
      return String(value);
  }
}

function parseVrcWarnings(raw: unknown, t: Translate): readonly VrcWarning[] | null {
  if (raw === null || raw === undefined) return null;
  if (!Array.isArray(raw)) return null;
  const out: VrcWarning[] = [];
  for (const entry of raw) {
    if (!entry || typeof entry !== "object") continue;
    const item = entry as RawVrcWarning;
    if (typeof item.id !== "string") continue;
    const labelKey = VRC_WARNING_LABEL_KEYS[item.id];
    const label = labelKey ? t(labelKey) : (item.label ?? item.id);
    out.push({
      id: item.id,
      label,
      current: item.kind ? formatVrcValue(t, item.kind, item.current) : String(item.current ?? "—"),
      recommended: item.kind ? formatVrcValue(t, item.kind, item.recommended) : String(item.recommended),
      valid: item.valid === true,
      muted: item.muted === true,
    });
  }
  return out;
}

function parseLogOrigin(rawOrigin: unknown, source: string): LogOrigin {
  if (rawOrigin === "openvr_driver" || rawOrigin === "bindings_provider" || rawOrigin === "dangofbt_server") {
    return rawOrigin;
  }
  if (source === "openvr_driver" || source === "bindings_provider") {
    return source;
  }
  return "dangofbt_server";
}

function parseLogs(raw: unknown): readonly LogEntry[] {
  if (!Array.isArray(raw)) return [];
  const entries: LogEntry[] = [];
  for (const item of raw) {
    if (!item || typeof item !== "object") continue;
    const obj = item as Record<string, unknown>;
    const level = typeof obj.level === "string" && LOG_LEVELS.includes(obj.level as LogLevel)
      ? obj.level as LogLevel
      : "info";
    if (typeof obj.id !== "string" || typeof obj.message !== "string") continue;
    const source = typeof obj.source === "string" ? obj.source : "server";
    entries.push({
      id: obj.id,
      timestamp: typeof obj.timestamp === "string" ? obj.timestamp : "",
      source,
      origin: parseLogOrigin(obj.origin, source),
      level,
      message: obj.message,
    });
  }
  return entries;
}

function parseLogFiles(raw: unknown): readonly LogFileItem[] {
  if (!Array.isArray(raw)) return [];
  const out: LogFileItem[] = [];
  for (const item of raw) {
    if (!item || typeof item !== "object") continue;
    const obj = item as Record<string, unknown>;
    if (typeof obj.id !== "string" || typeof obj.name !== "string") continue;
    out.push({
      id: obj.id,
      name: obj.name,
      source: parseLogOrigin(obj.source, typeof obj.source === "string" ? obj.source : ""),
      sizeBytes: typeof obj.sizeBytes === "number" && Number.isFinite(obj.sizeBytes) ? obj.sizeBytes : 0,
    });
  }
  return out;
}

const CONNECTION_EVENT_REASONS: readonly ConnectionEventReason[] = [
  "disconnected",
  "timed_out",
  "error",
  "occluded",
  "frozen",
  "reconnected",
];

function parseTrackerKey(raw: unknown): TrackerKey | null {
  if (!raw || typeof raw !== "object") return null;
  const obj = raw as Record<string, unknown>;
  if (
    typeof obj.slot !== "number"
    || !Number.isFinite(obj.slot)
    || typeof obj.generation !== "number"
    || !Number.isFinite(obj.generation)
  ) {
    return null;
  }
  return { slot: obj.slot, generation: obj.generation };
}

function parseConnectionHealth(raw: unknown): ConnectionHealthSnapshot | null {
  if (!raw || typeof raw !== "object") return null;
  const obj = raw as Record<string, unknown>;
  if (typeof obj.revision !== "number" || !Number.isFinite(obj.revision)) return null;
  const sessionDurationMs = typeof obj.sessionDurationMs === "number" && Number.isFinite(obj.sessionDurationMs)
    ? Math.max(0, obj.sessionDurationMs)
    : 0;
  const trackerHealth: TrackerConnectionHealth[] = [];
  if (Array.isArray(obj.trackerHealth)) {
    for (const entry of obj.trackerHealth) {
      if (!entry || typeof entry !== "object") continue;
      const row = entry as Record<string, unknown>;
      const key = parseTrackerKey(row.key);
      if (!key) continue;
      trackerHealth.push({
        key,
        isFrozen: row.isFrozen === true,
        dropCount: typeof row.dropCount === "number" && Number.isFinite(row.dropCount) ? Math.max(0, row.dropCount) : 0,
      });
    }
  }
  const events: ConnectionEventItem[] = [];
  if (Array.isArray(obj.events)) {
    for (const entry of obj.events) {
      if (!entry || typeof entry !== "object") continue;
      const row = entry as Record<string, unknown>;
      const key = parseTrackerKey(row.key);
      if (!key || typeof row.seq !== "number" || typeof row.trackerName !== "string") continue;
      const reason = typeof row.reason === "string" && CONNECTION_EVENT_REASONS.includes(row.reason as ConnectionEventReason)
        ? row.reason as ConnectionEventReason
        : "disconnected";
      events.push({
        seq: row.seq,
        trackerName: row.trackerName,
        key,
        reason,
        unixMs: typeof row.unixMs === "number" && Number.isFinite(row.unixMs) ? row.unixMs : 0,
        elapsedMs: typeof row.elapsedMs === "number" && Number.isFinite(row.elapsedMs) ? row.elapsedMs : 0,
      });
    }
  }
  return {
    revision: obj.revision,
    sessionDurationMs,
    trackerHealth,
    events,
  };
}

function sameLogFiles(a: readonly LogFileItem[], b: readonly LogFileItem[]): boolean {
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i++) {
    if (
      a[i]!.id !== b[i]!.id
      || a[i]!.name !== b[i]!.name
      || a[i]!.source !== b[i]!.source
      || a[i]!.sizeBytes !== b[i]!.sizeBytes
    ) {
      return false;
    }
  }
  return true;
}

async function defaultPickVmcFile(
  extensions: readonly [".vrm", ".glb"],
): Promise<{ name: string; bytes: Uint8Array } | null> {
  const picked = await Picker.pickFiles({
    filters: [{ name: "VRM / GLB Avatar", extensions: [...extensions] }],
    multiple: false,
  });
  const first = picked[0];
  if (!first || first.status !== "read" || !first.file) return null;
  const bytes = new Uint8Array(await first.file.arrayBuffer());
  return { name: first.name || first.file.name || "avatar.vrm", bytes };
}

async function defaultPickSoundFile(): Promise<{ name: string; bytes: Uint8Array } | null> {
  const picked = await Picker.pickFiles({
    filters: [{ name: "Audio Files", extensions: [".wav", ".ogg", ".mp3", ".flac"] }],
    multiple: false,
    maxSize: 5 * 1024 * 1024,
  });
  const first = picked[0];
  if (!first) return null;
  if (first.status === "tooLarge") {
    throw new Error("Selected audio file exceeds 5 MB limit.");
  }
  if (first.status !== "read" || !first.file) return null;
  const bytes = new Uint8Array(await first.file.arrayBuffer());
  return { name: first.name || first.file.name || "sound.wav", bytes };
}

/** Settings, profile lists and console output are snapshots of the native session. */
export function createNativeSettingsBackend(adapter: NativeSettingsAdapter): SettingsBackend {
  const initialPrefs = adapter.getPreferences();
  const preferences = signal(readPreferences(initialPrefs));
  const customSounds = signal(readCustomSounds(initialPrefs));
  const updated = signal<{ epoch: ProfileEpoch | null; snapshot: EngineSettingsSnapshot } | null>(null);
  const eagerLogs = !adapter.logsActive || adapter.logsActive();
  const rawLogs = signal<readonly LogEntry[]>(eagerLogs && adapter.getLogs ? parseLogs(adapter.getLogs()) : []);
  const rawLogFiles = signal<readonly LogFileItem[]>(eagerLogs && adapter.listLogFiles ? parseLogFiles(adapter.listLogFiles()) : []);
  const parseDisabledExtensions = (raw: unknown): readonly DisabledExtensionEntry[] => {
    if (!Array.isArray(raw)) return [];
    const parsed: DisabledExtensionEntry[] = [];
    for (const item of raw) {
      if (!item || typeof item !== "object") continue;
      const row = item as Record<string, unknown>;
      if (typeof row.id !== "string" || !row.id) continue;
      parsed.push({
        id: row.id,
        name: typeof row.name === "string" && row.name ? row.name : row.id,
        version: typeof row.version === "string" ? row.version : "",
        build: typeof row.build === "number" && Number.isFinite(row.build) ? row.build : 0,
        api: typeof row.api === "string" ? row.api : null,
        signer: typeof row.signer === "string" ? row.signer : "",
      });
    }
    return parsed;
  };
  const parsePackage = (raw: unknown): ExtensionPackageInfo => {
    const row = (raw && typeof raw === "object" ? raw : {}) as Record<string, unknown>;
    const text = (value: unknown) => (typeof value === "string" ? value : "");
    return {
      id: text(row.id),
      name: text(row.name),
      version: text(row.version),
      build: typeof row.build === "number" ? row.build : 0,
      installedBuild: typeof row.installedBuild === "number" ? row.installedBuild : 0,
      host: typeof row.host === "string" ? row.host : null,
      api: typeof row.api === "string" ? row.api : null,
      capabilities: row.capabilities ?? null,
      signer: text(row.signer),
    };
  };
  const disabledExtensions = signal<readonly DisabledExtensionEntry[]>([]);
  const disabledExtensionsError = signal<string | null>(null);
  const extensionCleanupWarnings = signal<ReadonlyMap<string, string>>(new Map());
  let disposed = false;
  let disabledExtensionsGen = 0;
  const formatErrorDetail = (error: unknown): string =>
    error instanceof Error ? error.message : String(error);
  const setExtensionCleanupWarning = (id: string, message: string) => {
    if (disposed || !id) return;
    extensionCleanupWarnings.update((prev) => {
      const next = new Map(prev);
      next.set(id, message);
      return next;
    });
  };
  const clearExtensionCleanupWarning = (id: string) => {
    if (disposed || !id) return;
    if (!extensionCleanupWarnings().has(id)) return;
    extensionCleanupWarnings.update((prev) => {
      if (!prev.has(id)) return prev;
      const next = new Map(prev);
      next.delete(id);
      return next;
    });
  };
  const combinedDisabledExtensionsError = computed<string | null>(() => {
    const parts: string[] = [];
    const listError = disabledExtensionsError();
    if (listError) parts.push(listError);
    const warnings = Array.from(extensionCleanupWarnings().entries())
      .sort(([a], [b]) => a.localeCompare(b))
      .map(([, message]) => message);
    parts.push(...warnings);
    return parts.length > 0 ? parts.join("\n") : null;
  });
  const applyDisabledExtensionsResult = (gen: number, raw: unknown) => {
    if (disposed || gen !== disabledExtensionsGen) return;
    disabledExtensions.set(parseDisabledExtensions(raw));
    disabledExtensionsError.set(null);
  };
  const applyDisabledExtensionsError = (gen: number, error: unknown) => {
    if (disposed || gen !== disabledExtensionsGen) return;
    disabledExtensionsError.set(formatErrorDetail(error));
  };
  const refreshDisabledList = async () => {
    if (!adapter.listDisabledExtensions) return;
    const gen = ++disabledExtensionsGen;
    try {
      const raw = await adapter.listDisabledExtensions();
      applyDisabledExtensionsResult(gen, raw);
    } catch (error) {
      applyDisabledExtensionsError(gen, error);
      throw error;
    }
  };
  if (adapter.listDisabledExtensions) {
    const initGen = ++disabledExtensionsGen;
    try {
      const initial = adapter.listDisabledExtensions();
      if (initial !== null && typeof initial === "object" && "then" in initial && typeof (initial as PromiseLike<unknown>).then === "function") {
        void Promise.resolve(initial).then(
          (resolved) => applyDisabledExtensionsResult(initGen, resolved),
          (error) => applyDisabledExtensionsError(initGen, error),
        );
      } else {
        applyDisabledExtensionsResult(initGen, initial);
      }
    } catch (error) {
      applyDisabledExtensionsError(initGen, error);
    }
  }
  const runHostInstall = async (bytes: Uint8Array): Promise<NshExtensionActivation> => {
    const result = adapter.installHostExtension
      ? await adapter.installHostExtension(bytes)
      : await installHostExtension(bytes, adapter.store, {
          source: "manual",
          storage: adapter.extensionStorage,
        });
    if (!result.ok) {
      throw new Error(result.error || `Extension "${result.id}" failed to activate.`);
    }
    return result;
  };
  const runHostUninstall = (id: string): Promise<void> =>
    adapter.uninstallHostExtension
      ? adapter.uninstallHostExtension(id)
      : uninstallHostExtension(id);
  const currentLoadedExtensions = (): readonly ExtensionInfo[] =>
    adapter.listLoadedExtensions
      ? adapter.listLoadedExtensions()
      : refreshLoadedNshExtensions();
  const canManageDisabledLifecycle =
    adapter.backupExtensionForDisable !== undefined
    && adapter.readDisabledExtensionBytes !== undefined
    && adapter.removeDisabledExtension !== undefined;
  const canInstallExtensions =
    adapter.inspectExtensionBytes !== undefined || adapter.installHostExtension !== undefined;
  const canUninstallExtensions =
    adapter.removeDisabledExtension !== undefined || adapter.uninstallHostExtension !== undefined;
  const eagerDiagnostics = !adapter.diagnosticsActive || adapter.diagnosticsActive();
  const rawConnectionHealth = signal<ConnectionHealthSnapshot | null>(
    eagerDiagnostics && adapter.getConnectionHealth ? parseConnectionHealth(adapter.getConnectionHealth()) : null,
  );
  let logsViewState: LogsViewState = "live";
  const rawWarnings = signal<unknown>(adapter.getVrcWarnings ? adapter.getVrcWarnings() : undefined);
  let lastLogsRevision: string | null = null;
  let filesLoadedForVisit = false;
  let pendingVmcFile: { name: string; bytes: Uint8Array } | null = null;
  let startOnBootGen = 0;
  let startWithSteamVrGen = 0;

  const refreshStartOnBoot = async () => {
    if (!adapter.readStartOnBoot) return;
    const gen = startOnBootGen;
    try {
      const osEnabled = await adapter.readStartOnBoot();
      if (disposed || gen !== startOnBootGen || osEnabled === null) return;
      preferences.update((prev) => (prev.startOnBoot === osEnabled ? prev : { ...prev, startOnBoot: osEnabled }));
    } catch {
      // Keep current mirror when OS registration query fails.
    }
  };

  const refreshStartWithSteamVr = async () => {
    if (!adapter.readStartWithSteamVr) return;
    const gen = startWithSteamVrGen;
    try {
      const steamvrEnabled = await adapter.readStartWithSteamVr();
      if (disposed || gen !== startWithSteamVrGen || steamvrEnabled === null) return;
      preferences.update((prev) =>
        prev.startWithSteamVr === steamvrEnabled ? prev : { ...prev, startWithSteamVr: steamvrEnabled },
      );
    } catch {
      // Keep current mirror when SteamVR registration query fails.
    }
  };

  const applyPersistedPreferences = (raw: unknown, updatedKey?: keyof SettingValues) => {
    const nextPrefs = readPreferences(raw);
    preferences.update((prev) => ({
      ...nextPrefs,
      ...(updatedKey !== "startOnBoot" && adapter.readStartOnBoot ? { startOnBoot: prev.startOnBoot } : {}),
      ...(updatedKey !== "startWithSteamVr" && adapter.readStartWithSteamVr
        ? { startWithSteamVr: prev.startWithSteamVr }
        : {}),
    }));
  };

  void refreshStartOnBoot();
  void refreshStartWithSteamVr();

  // Switching either profile increments the epoch. Never use a write receipt from the old one.
  const engine = computed(() => {
    const epoch = adapter.store.profileEpoch();
    const latest = updated();
    return latest && latest.epoch === epoch ? latest.snapshot : adapter.getEngineSettings() as EngineSettingsSnapshot;
  });
  const applySnapshot = (result: unknown, epoch: ProfileEpoch | null) => {
    updated.set({ epoch, snapshot: result as EngineSettingsSnapshot });
  };
  const refreshEngine = (epoch = adapter.store.profileEpoch()) => {
    if (disposed) return;
    applySnapshot(adapter.getEngineSettings(), epoch);
  };
  const serialSession = adapter.serialStart && adapter.serialPoll && adapter.serialStop
    ? createSerialConsoleSession(
        {
          serialStart: (selection, baud) => adapter.serialStart!(selection, baud),
          serialResumeAfterTool: adapter.serialResumeAfterTool
            ? (selection, baud) => adapter.serialResumeAfterTool!(selection, baud)
            : undefined,
          serialPoll: () => adapter.serialPoll!(),
          serialPollStatus: adapter.serialPollStatus ? () => adapter.serialPollStatus!() : undefined,
          serialInspect: adapter.serialInspect ? (port) => adapter.serialInspect!(port) : undefined,
          serialDisconnect: adapter.serialDisconnect ? () => adapter.serialDisconnect!() : undefined,
          serialCloseSession: adapter.serialCloseSession ? () => adapter.serialCloseSession!() : undefined,
          serialPauseForTool: adapter.serialPauseForTool ? () => adapter.serialPauseForTool!() : undefined,
          serialClear: adapter.serialClear ? (port) => adapter.serialClear!(port) : undefined,
          serialSendCommand: adapter.serialSendCommand
            ? (port, command) => adapter.serialSendCommand!(port, command)
            : undefined,
          serialSendRawCommand: adapter.serialSendRawCommand
            ? (port, command) => adapter.serialSendRawCommand!(port, command)
            : undefined,
          serialSetWifi: adapter.serialSetWifi
            ? (port, ssid, password) => adapter.serialSetWifi!(port, ssid, password)
            : undefined,
          serialExportLogs: adapter.serialExportLogs
            ? (content) => adapter.serialExportLogs!(content)
            : undefined,
          serialStop: () => adapter.serialStop!(),
        },
        () => preferences().serialKeepOpen === true,
        {
          t: adapter.store.t,
          getLocale: adapter.store.locale,
        },
      )
    : null;
  const values = computed(() => ({
    ...engine().values,
    ...preferences(),
    themeId: adapter.store.themeId(),
    locale: adapter.store.locale(),
    fastMode: adapter.store.fastMode(),
  }));

  const gameOffsets = computed<GameOffsets | null>(() => {
    const offsets = engine().gameOffsets;
    return offsets ? normalizeGameOffsets(offsets) : null;
  });
  const gameAvatars = computed(() => {
    const avatars = engine().gameAvatars;
    return avatars && normalizeGameAvatars(avatars);
  });

  const shortcuts = computed<readonly Shortcut[]>(() => {
    // Re-evaluate labels when locale changes.
    adapter.store.locale();
    const list = engine().shortcuts ?? [];
    return list.map((item) => {
      const labelKey = SHORTCUT_LABEL_KEYS[item.id];
      return {
        id: item.id,
        label: labelKey ? adapter.store.t(labelKey) : (item.label ?? item.id),
        keys: item.keys,
        delayMs: item.delayMs,
      };
    });
  });

  const vrcWarnings = computed<readonly VrcWarning[] | null>(() => {
    // Re-evaluate warnings when locale or profile epoch changes.
    adapter.store.locale();
    adapter.store.profileEpoch();
    return parseVrcWarnings(rawWarnings(), adapter.store.t);
  });

  const syncLogsIfChanged = (force = false) => {
    if (!adapter.getLogs || disposed) return;
    if (adapter.getLogsRevision) {
      const rev = adapter.getLogsRevision();
      if (!force && rev === lastLogsRevision) return;
      lastLogsRevision = rev;
    }
    rawLogs.set(parseLogs(adapter.getLogs()));
  };

  const syncLogFilesIfChanged = () => {
    if (!adapter.listLogFiles || disposed) return;
    const next = parseLogFiles(adapter.listLogFiles());
    if (!sameLogFiles(rawLogFiles(), next)) {
      rawLogFiles.set(next);
    }
  };

  let pollLogs: ((mode: LogsViewState) => void) | undefined;
  if (adapter.getLogs && adapter.logsActive) {
    let pollingMode: LogsViewState | undefined;
    let timer: ReturnType<typeof setInterval> | null = null;
    const stop = () => {
      if (timer !== null) {
        clearInterval(timer);
        timer = null;
      }
    };
    pollLogs = (mode) => {
      if (mode === pollingMode || disposed) return;
      pollingMode = mode;
      stop();
      switch (mode) {
        case "inactive":
          if (rawLogs().length > 0) rawLogs.set([]);
          if (rawLogFiles().length > 0) rawLogFiles.set([]);
          lastLogsRevision = null;
          filesLoadedForVisit = false;
          break;
        case "live":
          syncLogsIfChanged(rawLogs().length === 0);
          if (adapter.listLogFiles && !filesLoadedForVisit) {
            syncLogFilesIfChanged();
            filesLoadedForVisit = true;
          }
          timer = setInterval(() => {
            if (!disposed) syncLogsIfChanged(false);
          }, 500);
          break;
        case "live-paused":
          break;
        case "files-list":
          if (rawLogs().length > 0) rawLogs.set([]);
          lastLogsRevision = null;
          if (adapter.listLogFiles) {
            syncLogFilesIfChanged();
            filesLoadedForVisit = true;
            timer = setInterval(() => {
              if (!disposed) syncLogFilesIfChanged();
            }, 3000);
          }
          break;
        case "files-view":
          if (rawLogs().length > 0) rawLogs.set([]);
          lastLogsRevision = null;
          break;
      }
    };
    effect(() => {
      const active = adapter.logsActive!();
      untracked(() => pollLogs!(active ? logsViewState : "inactive"));
    });
    cleanup(() => {
      disposed = true;
      stop();
    });
  }

  const syncConnectionHealth = (active = true) => {
    if (!adapter.getConnectionHealth || disposed) return;
    if (active) rawConnectionHealth.set(parseConnectionHealth(adapter.getConnectionHealth()));
    else if (rawConnectionHealth() !== null) rawConnectionHealth.set(null);
  };

  if (adapter.getConnectionHealth && adapter.diagnosticsActive) {
    let timer: ReturnType<typeof setInterval> | null = null;
    const stop = () => {
      if (timer !== null) {
        clearInterval(timer);
        timer = null;
      }
    };
    effect(() => {
      const active = !disposed && adapter.diagnosticsActive!();
      stop();
      untracked(() => syncConnectionHealth(active));
      if (!active) return;
      timer = setInterval(syncConnectionHealth, 1000);
      return stop;
    });
    cleanup(() => {
      disposed = true;
      stop();
    });
  }

  if (adapter.setBindingsProviderAutoStart) {
    try {
      void Promise.resolve(adapter.setBindingsProviderAutoStart(preferences().bindingsProviderAutoStart)).catch(() => {});
    } catch {
      // Ignore startup sync errors in headless/offline sessions.
    }
  }

  if (adapter.getVrcWarnings && adapter.warningsActive) {
    let timer: ReturnType<typeof setInterval> | null = null;
    const stop = () => {
      if (timer !== null) {
        clearInterval(timer);
        timer = null;
      }
    };
    const syncWarnings = () => {
      if (!disposed) rawWarnings.set(adapter.getVrcWarnings!());
    };
    effect(() => {
      // Refresh on profile switch or while VRC warnings page is mounted.
      adapter.store.profileEpoch();
      const active = !disposed && adapter.warningsActive!();
      stop();
      untracked(syncWarnings);
      if (active) timer = setInterval(syncWarnings, 2000);
    });
    cleanup(() => {
      disposed = true;
      stop();
    });
  }

  if (adapter.routingOrDriverActive) {
    const watchGameRoutes = computed(() => engine().gameOffsets?.enabled === true);
    let timer: ReturnType<typeof setInterval> | null = null;
    const stop = () => {
      if (timer !== null) {
        clearInterval(timer);
        timer = null;
      }
    };
    effect(() => {
      const active = adapter.routingOrDriverActive!();
      stop();
      if (disposed || (!active && !watchGameRoutes())) return;
      // The proportions tabs show active routes without polling the driver.
      adapter.store.acceptedRevision();
      adapter.store.trackerKeys();
      const epoch = adapter.store.profileEpoch();
      untracked(() => refreshEngine(epoch));
      if (active) timer = setInterval(refreshEngine, 1000);
    });
    cleanup(() => {
      disposed = true;
      stop();
    });
  }

  return {
    values,
    profiles: () => engine().profiles,
    mutedChecklist: () => engine().mutedChecklist,
    async set(key, value, epoch) {
      if (Object.hasOwn(defaults, key) || key === "themeId" || key === "locale" || key === "fastMode") {
        if (key === "startOnBoot") {
          startOnBootGen += 1;
          if (adapter.syncStartOnBoot) {
            await adapter.syncStartOnBoot(Boolean(value));
          }
        }
        if (key === "startWithSteamVr") {
          startWithSteamVrGen += 1;
          if (adapter.syncStartWithSteamVr) {
            await adapter.syncStartWithSteamVr(Boolean(value));
          }
        }
        if (key === "closeBehavior") {
          adapter.setPreference("minimizeToTray", value === "minimize");
          adapter.setPreference("trayBehaviorConfigured", value !== "ask");
        }
        if (key === "bindingsProviderAutoStart" && adapter.setBindingsProviderAutoStart) {
          await adapter.setBindingsProviderAutoStart(Boolean(value));
        }
        const persisted = key === "radioChartWindowSec" && typeof value === "number" && Number.isFinite(value)
          ? clampRadioChartWindowSec(value)
          : key === "homeSidebarWidth" && typeof value === "number" && Number.isFinite(value)
            ? clampHomeSidebarWidth(value)
            : key === "settingsSidebarWidth" && typeof value === "number" && Number.isFinite(value)
              ? clampSettingsSidebarWidth(value)
              : key === "proportionsPreviewWidth" && typeof value === "number" && Number.isFinite(value)
                ? clampProportionsPreviewWidth(value)
                : key === "lastUpdateCheckAt" && typeof value === "number" && Number.isFinite(value)
                  ? Math.max(0, Math.trunc(value))
                  : value;
        applyPersistedPreferences(adapter.setPreference(key, persisted), key);
        return;
      }
      if (epoch !== adapter.store.profileEpoch()) throw new Error("The active profile changed.");
      if (typeof value === "object" || !Object.hasOwn(engine().values, key)) throw new Error(`Unsupported engine setting: ${key}`);
      applySnapshot(await adapter.setEngineSetting(key, value), epoch);
    },
    async createProfile(kind, name) {
      const epoch = adapter.store.profileEpoch();
      applySnapshot(await adapter.createProfile(kind, name), epoch);
    },
    duplicateProfile: adapter.duplicateProfile
      ? async (kind, sourceName, newName) => {
          const epoch = adapter.store.profileEpoch();
          applySnapshot(await adapter.duplicateProfile!(kind, sourceName, newName), epoch);
        }
      : undefined,
    renameProfile: adapter.renameProfile
      ? async (kind, oldName, newName) => {
          const epoch = adapter.store.profileEpoch();
          applySnapshot(await adapter.renameProfile!(kind, oldName, newName), epoch);
        }
      : undefined,
    async deleteProfile(kind, name) {
      const epoch = adapter.store.profileEpoch();
      applySnapshot(await adapter.deleteProfile(kind, name), epoch);
    },
    async setChecklistMuted(step, muted) {
      const epoch = adapter.store.profileEpoch();
      applySnapshot(await adapter.setChecklistMuted(step, muted), epoch);
    },
    shortcuts: adapter.setKeybind ? shortcuts : undefined,
    setShortcut: adapter.setKeybind && (async (shortcut) => {
      const epoch = adapter.store.profileEpoch();
      applySnapshot(await adapter.setKeybind!(shortcut.id, shortcut.keys, shortcut.delayMs), epoch);
    }),
    setShortcutRecording: adapter.onShortcutRecordingChange,
    routing: () => engine().routing ?? null,
    gameOffsets,
    gameAvatars,
    gameAvatarNames: () => engine().gameAvatarNames,
    listGameAvatars: adapter.listGameAvatars && ((epoch) => {
      if (epoch !== adapter.store.profileEpoch()) throw new Error("The active profile changed.");
      return normalizeGameAvatars(adapter.listGameAvatars!(epoch) as Record<string, GameAvatar>);
    }),
    clearGameAvatar: adapter.clearGameAvatar && (async (epoch) => {
      if (epoch !== adapter.store.profileEpoch()) throw new Error("The active profile changed.");
      const result = adapter.clearGameAvatar!(epoch);
      if (epoch === adapter.store.profileEpoch()) applySnapshot(result, epoch);
    }),
    setGameAvatarName: adapter.setGameAvatarName && (async (avatarId, name, epoch) => {
      if (epoch === null || epoch !== adapter.store.profileEpoch()) {
        throw new Error("The active profile changed.");
      }
      const result = await adapter.setGameAvatarName!(avatarId, name, epoch);
      if (epoch === adapter.store.profileEpoch()) applySnapshot(result, epoch);
    }),
    gameOffsetLimits: () => engine().gameOffsetLimits,
    gameOffsetsActive: adapter.gameOffsetsActive,
    previewGameOffsets: adapter.previewGameOffsets && ((offsets, epoch) => {
      if (epoch !== adapter.store.profileEpoch()) throw new Error("The active profile changed.");
      adapter.previewGameOffsets!(offsets ? normalizeGameOffsets(offsets) : null, epoch);
    }),
    setGameOffsets: adapter.setGameOffsets && (async (offsets, epoch) => {
      if (epoch === null || epoch !== adapter.store.profileEpoch()) {
        throw new Error("The active profile changed.");
      }
      const avatarId = engine().vrcOscStatus?.avatarId;
      const result = await adapter.setGameOffsets!(normalizeGameOffsets(offsets), epoch);
      if (epoch !== adapter.store.profileEpoch()) return;
      if (engine().vrcOscStatus?.avatarId !== avatarId) refreshEngine(epoch);
      else applySnapshot(result, epoch);
    }),
    manualTrackerOverlap: () => engine().manualTrackerOverlap === true,
    async selectTrackerOutput(output, epoch) {
      if (epoch !== adapter.store.profileEpoch()) throw new Error("The active profile changed.");
      applySnapshot(await adapter.setEngineSetting("vrcTrackerDestination", output), epoch);
    },
    setRouting: adapter.setBoneRouting && (async (bones, output, enabled, epoch) => {
      if (epoch === null || epoch !== adapter.store.profileEpoch()) {
        throw new Error("The active profile changed.");
      }
      applySnapshot(await adapter.setBoneRouting!(bones, output, enabled, epoch), epoch);
    }),
    driverBindings: () => engine().driverBindings ?? "unavailable",
    driverFallbackStatus: () => engine().driverFallbackStatus ?? null,
    setDriverFallbackSettings: adapter.setDriverFallbackSettings && (async (patch, epoch) => {
      if (epoch === null || epoch !== adapter.store.profileEpoch()) {
        throw new Error("The active profile changed.");
      }
      applySnapshot(await adapter.setDriverFallbackSettings!(patch, epoch), epoch);
    }),
    vrcOscStatus: () => engine().vrcOscStatus ?? null,
    selectVrcOscTarget: adapter.selectVrcOscTarget && (async (targetId) => {
      const epoch = adapter.store.profileEpoch();
      applySnapshot(await adapter.selectVrcOscTarget!(targetId), epoch);
    }),
    vmcStatus: () => engine().vmcStatus ?? null,
    vmcAvatar: () => engine().vmcAvatar ?? null,
    vmcAvatars: () => engine().vmcAvatars ?? [],
    errorReportingConfigured: () => engine().errorReportingConfigured === true,
    pickBvhDirectory: adapter.pickDirectory && (() =>
      adapter.pickDirectory!(adapter.store.t("settings-interface-behavior-bvh_directory-label"))),
    pickVmcAvatar: adapter.setVmcAvatarGlb && (async (extensions) => {
      const picked = await (adapter.pickVmcAvatarFile ?? defaultPickVmcFile)(extensions);
      if (!picked) {
        pendingVmcFile = null;
        return null;
      }
      pendingVmcFile = picked;
      return picked.name;
    }),
    setVmcAvatar: (adapter.setVmcAvatarGlb || adapter.clearVmcAvatar) && (async (path, epoch) => {
      if (epoch === null || epoch !== adapter.store.profileEpoch()) {
        throw new Error("The active profile changed.");
      }
      if (path === null) {
        pendingVmcFile = null;
        if (!adapter.clearVmcAvatar) throw new Error("Clearing VMC avatar is unavailable.");
        applySnapshot(await adapter.clearVmcAvatar(epoch), epoch);
        return;
      }
      const picked = pendingVmcFile;
      pendingVmcFile = null;
      if (!picked || picked.name !== path || !adapter.setVmcAvatarGlb) {
        throw new Error("No VRM/GLB file selected.");
      }
      applySnapshot(await adapter.setVmcAvatarGlb(picked.name, picked.bytes, epoch), epoch);
    }),
    addVmcAvatar: (adapter.addVmcAvatarGlb || adapter.setVmcAvatarGlb) && (async (extensions, epoch) => {
      if (epoch === null || epoch !== adapter.store.profileEpoch()) {
        throw new Error("The active profile changed.");
      }
      const picked = await (adapter.pickVmcAvatarFile ?? defaultPickVmcFile)(extensions);
      if (!picked) return false;
      const fn = adapter.addVmcAvatarGlb ?? adapter.setVmcAvatarGlb!;
      applySnapshot(await fn(picked.name, picked.bytes, epoch), epoch);
      return true;
    }),
    selectVmcAvatar: adapter.selectVmcAvatar && (async (id, epoch) => {
      if (epoch === null || epoch !== adapter.store.profileEpoch()) {
        throw new Error("The active profile changed.");
      }
      applySnapshot(await adapter.selectVmcAvatar!(id, epoch), epoch);
    }),
    removeVmcAvatar: adapter.removeVmcAvatar && (async (id, epoch) => {
      if (epoch === null || epoch !== adapter.store.profileEpoch()) {
        throw new Error("The active profile changed.");
      }
      applySnapshot(await adapter.removeVmcAvatar!(id, epoch), epoch);
    }),
    customSounds: () => customSounds(),
    pickAndSetCustomSound: adapter.setCustomSound && (async (slot) => {
      const picked = await (adapter.pickSoundFile ?? defaultPickSoundFile)();
      if (!picked) return false;
      const next = await adapter.setCustomSound!(slot, picked.name, picked.bytes);
      applyPersistedPreferences(next);
      customSounds.set(readCustomSounds(next));
      adapter.onCustomSoundChanged?.(slot);
      return true;
    }),
    clearCustomSound: adapter.clearCustomSound && (async (slot) => {
      const next = await adapter.clearCustomSound!(slot);
      applyPersistedPreferences(next);
      customSounds.set(readCustomSounds(next));
      adapter.onCustomSoundChanged?.(slot);
    }),
    vrcWarnings: adapter.getVrcWarnings ? vrcWarnings : undefined,
    refreshVrcWarnings: adapter.getVrcWarnings && (() => rawWarnings.set(adapter.getVrcWarnings!())),
    setVrcWarningMuted: adapter.setVrcWarningMuted && (async (id, muted) => {
      const next = await adapter.setVrcWarningMuted!(id, muted);
      if (next !== undefined) rawWarnings.set(next);
      else if (adapter.getVrcWarnings) rawWarnings.set(adapter.getVrcWarnings());
    }),
    observeSerial: serialSession
      ? (listener, baud) => serialSession.observe(listener, baud)
      : undefined,
    selectSerialPort: serialSession
      ? (port) => serialSession.selectPort(port)
      : undefined,
    inspectSerialPort: serialSession && adapter.serialInspect
      ? (port) => serialSession.inspectPort(port)
      : undefined,
    disconnectSerial: serialSession && adapter.serialDisconnect
      ? () => serialSession.disconnect()
      : undefined,
    clearSerialLogs: serialSession && adapter.serialClear
      ? (port) => serialSession.clearLogs(port)
      : undefined,
    sendSerialCommand: serialSession && adapter.serialSendCommand
      ? (port, command) => serialSession.sendCommand(port, command)
      : undefined,
    sendSerialRawCommand: serialSession && adapter.serialSendRawCommand
      ? (port, command) => serialSession.sendRawCommand(port, command)
      : undefined,
    sendSerialWifi: serialSession && adapter.serialSetWifi
      ? (port, ssid, password) => serialSession.sendWifi(port, ssid, password)
      : undefined,
    exportSerialLogs: serialSession && adapter.serialExportLogs
      ? (content) => serialSession.exportLogs(content)
      : undefined,
    serialBackgroundStatus: serialSession
      ? () => serialSession.backgroundStatus()
      : undefined,
    requestSerialPort: serialSession
      ? (portId) => serialSession.requestPort(portId)
      : undefined,
    findSerialPortForDongle: serialSession
      ? (dongleId) => serialSession.findPortForDongle(dongleId)
      : undefined,
    serialUiState: serialSession?.uiState,
    suspendSerialForTool: serialSession
      ? () => serialSession.suspendForTool()
      : undefined,
    resumeSerialAfterTool: serialSession
      ? () => serialSession.resumeAfterTool()
      : undefined,
    logs: adapter.getLogs ? () => rawLogs() : undefined,
    setLogsViewState(mode) {
      logsViewState = mode;
      pollLogs?.(adapter.logsActive!() ? mode : "inactive");
    },
    clearLogs: adapter.clearLogs && (async () => {
      adapter.clearLogs!();
      lastLogsRevision = null;
      if (!disposed && (!adapter.logsActive || adapter.logsActive())) {
        syncLogsIfChanged(true);
      }
    }),
    connectionHealth: adapter.getConnectionHealth ? () => rawConnectionHealth() : undefined,
    clearConnectionEvents: adapter.clearConnectionEvents && (async () => {
      await adapter.clearConnectionEvents!();
      if (!disposed && (!adapter.diagnosticsActive || adapter.diagnosticsActive())) {
        syncConnectionHealth();
      }
    }),
    logFiles: adapter.listLogFiles ? () => rawLogFiles() : undefined,
    readLogFile: adapter.readLogFile && (async (fileId) => parseLogs(await adapter.readLogFile!(fileId))),
    openLogsDirectory: adapter.openLogsDirectory && (async () => {
      await adapter.openLogsDirectory!();
    }),
    exportLogs: adapter.exportLogs && (async (minimumLevel, options) => {
      const path = await adapter.exportLogs!(minimumLevel, options);
      if (!disposed) {
        const active = !adapter.logsActive || adapter.logsActive();
        if (active && logsViewState === "live") syncLogsIfChanged(true);
        if (active) syncLogFilesIfChanged();
      }
      return path;
    }),
    openConfigDirectory: adapter.openConfigDirectory && (async () => {
      await adapter.openConfigDirectory!();
    }),
    maintenanceStatus: adapter.maintenanceStatus && (async () => {
      return (await adapter.maintenanceStatus!()) as import("./settingsBackend").MaintenanceStatus;
    }),
    steamvrLifecycleSupported: adapter.steamvrLifecycleSupported,
    steamvrDriverAction: adapter.steamvrDriverAction && (async (action) => {
      return await adapter.steamvrDriverAction!(action);
    }),
    bindingsProviderAction: adapter.bindingsProviderAction && (async (action) => {
      await adapter.bindingsProviderAction!(action);
      if (action === "disable") {
        applyPersistedPreferences(
          adapter.setPreference("bindingsProviderAutoStart", false),
          "bindingsProviderAutoStart",
        );
      }
    }),
    openAppDirectory: adapter.openAppDirectory && (async () => {
      await adapter.openAppDirectory!();
    }),
    openMaintenanceTools: adapter.openMaintenanceTools && (async () => {
      await adapter.openMaintenanceTools!();
    }),
    exportConfigBackup: adapter.exportConfigBackupToPath
      ? async ({ includeMedia }) => {
          let targetPath: string | null = null;
          if (adapter.pickSaveConfigBackupPath) {
            targetPath = await adapter.pickSaveConfigBackupPath(suggestedConfigBackupFilename());
            if (!targetPath) return null;
          }
          const storage = adapter.backupStorage ?? Storage;
          const nshStorageJson = await collectNshStorageSnapshot(storage);
          const raw = await adapter.exportConfigBackupToPath!(targetPath, includeMedia, nshStorageJson);
          return parseConfigBackupExportResult(raw);
        }
      : undefined,
    pickConfigBackup:
      (adapter.pickOpenConfigBackupPath || adapter.importConfigBackupBytes || adapter.pickConfigBackupFiles)
        ? async (): Promise<PickedConfigBackup | null> => {
            if (adapter.pickOpenConfigBackupPath) {
              const path = await adapter.pickOpenConfigBackupPath();
              if (!path) return null;
              const name = path.split(/[\\/]/).pop() || "backup.zip";
              return { kind: "path", path, name };
            }
            const [picked] = await (adapter.pickConfigBackupFiles ?? Picker.pickFiles)({
              filters: [{ name: adapter.store.t("settings-maintenance-backup-filter"), extensions: [".zip"] }],
              multiple: false,
              maxSize: MAX_CONFIG_BACKUP_BYTES,
            });
            if (!picked) return null;
            if (picked.status === "tooLarge") {
              throw new Error(
                adapter.store.t("settings-maintenance-backup-too_large", {
                  maxMb: MAX_CONFIG_BACKUP_BYTES / (1024 * 1024),
                }),
              );
            }
            if (picked.status !== "read" || !picked.file) return null;
            const bytes = new Uint8Array(await picked.file.arrayBuffer());
            return { kind: "bytes", bytes, name: picked.name || picked.file.name || "backup.zip" };
          }
        : undefined,
    inspectConfigBackup:
      (adapter.inspectConfigBackupFile || adapter.inspectConfigBackupBytes)
        ? async (source) => {
            if (source.kind === "path") {
              if (!adapter.inspectConfigBackupFile) {
                throw new Error("Inspecting backup files by path is unavailable.");
              }
              return parseConfigBackupPreview(await adapter.inspectConfigBackupFile(source.path));
            }
            if (!adapter.inspectConfigBackupBytes) {
              throw new Error("Inspecting backup bytes is unavailable.");
            }
            return parseConfigBackupPreview(await adapter.inspectConfigBackupBytes(source.bytes));
          }
        : undefined,
    importConfigBackup:
      (adapter.importConfigBackupFile || adapter.importConfigBackupBytes)
        ? async (source): Promise<ConfigBackupImportResult> => {
            const raw = source.kind === "path"
              ? await (async () => {
                  if (!adapter.importConfigBackupFile) {
                    throw new Error("Importing backup files by path is unavailable.");
                  }
                  return adapter.importConfigBackupFile(source.path);
                })()
              : await (async () => {
                  if (!adapter.importConfigBackupBytes) {
                    throw new Error("Importing backup bytes is unavailable.");
                  }
                  return adapter.importConfigBackupBytes(source.bytes);
                })();
            const preview = parseConfigBackupPreview(raw);
            const row = (raw && typeof raw === "object" ? raw : {}) as Record<string, unknown>;
            const storage = adapter.backupStorage ?? Storage;
            const nshStorageJson = typeof row.nshStorageJson === "string" ? row.nshStorageJson : null;

            let restoredNshStorageKeys = 0;
            let storageWarning: string | null = null;
            try {
              const report = await restoreNshStorageSnapshotWithReport(nshStorageJson, storage);
              restoredNshStorageKeys = report.restored;
              if (report.failedKeys.length > 0) {
                storageWarning = report.failedKeys
                  .map((entry) => `${entry.key}: ${entry.error}`)
                  .join("; ");
              }
            } catch (cause) {
              storageWarning = formatErrorDetail(cause);
            } finally {
              const nextPrefsRaw = row.preferences !== undefined ? row.preferences : adapter.getPreferences();
              const nextPrefs = readPreferences(nextPrefsRaw);
              if (!disposed) {
                applyPersistedPreferences(nextPrefsRaw);
                customSounds.set(readCustomSounds(nextPrefsRaw));
              }
              for (const slot of CUSTOM_SOUND_SLOTS) {
                try {
                  adapter.onCustomSoundChanged?.(slot);
                } catch {
                  // Best-effort custom sound reload once native files are restored.
                }
              }
              if (!disposed) {
                if (row.engine !== undefined) {
                  applySnapshot(row.engine, adapter.store.profileEpoch());
                } else {
                  refreshEngine();
                }
              }
              if (adapter.setBindingsProviderAutoStart) {
                try {
                  await adapter.setBindingsProviderAutoStart(nextPrefs.bindingsProviderAutoStart);
                } catch {
                  // Best-effort runtime sync for restored bindings provider auto-start preference.
                }
              }
              await Promise.all([refreshStartOnBoot(), refreshStartWithSteamVr()]);
              try {
                await adapter.onConfigBackupRestored?.();
              } catch {
                // Post-restore refresh hooks are best-effort once files and Storage are restored.
              }
            }
            return storageWarning
              ? { ...preview, restoredNshStorageKeys, storageWarning }
              : { ...preview, restoredNshStorageKeys };
          }
        : undefined,
    unregisterAllIntegrations:
      (adapter.steamvrDriverAction || adapter.syncStartWithSteamVr || adapter.syncStartOnBoot)
        ? async (): Promise<UnregisterAllIntegrationsResult> => {
            const steamvrSupported = adapter.steamvrLifecycleSupported
              ? adapter.steamvrLifecycleSupported()
              : true;

            let steamvrDriver: IntegrationCleanupStepResult;
            if (adapter.steamvrDriverAction && steamvrSupported) {
              try {
                const detail = await adapter.steamvrDriverAction("unregister_all");
                steamvrDriver = { status: "ok", detail: detail || null };
              } catch (cause) {
                steamvrDriver = { status: "failed", detail: formatErrorDetail(cause) };
              }
            } else {
              steamvrDriver = { status: "skipped" };
            }

            let steamvrAutolaunch: IntegrationCleanupStepResult;
            if (adapter.syncStartWithSteamVr && steamvrSupported) {
              try {
                startWithSteamVrGen += 1;
                await adapter.syncStartWithSteamVr(false);
                adapter.setPreference("startWithSteamVr", false);
                if (!disposed) {
                  preferences.update((prev) =>
                    prev.startWithSteamVr === false ? prev : { ...prev, startWithSteamVr: false },
                  );
                }
                steamvrAutolaunch = { status: "ok" };
              } catch (cause) {
                steamvrAutolaunch = { status: "failed", detail: formatErrorDetail(cause) };
              }
            } else {
              steamvrAutolaunch = { status: "skipped" };
            }

            let launchAtLogin: IntegrationCleanupStepResult;
            if (adapter.syncStartOnBoot) {
              try {
                startOnBootGen += 1;
                await adapter.syncStartOnBoot(false);
                adapter.setPreference("startOnBoot", false);
                if (!disposed) {
                  preferences.update((prev) =>
                    prev.startOnBoot === false ? prev : { ...prev, startOnBoot: false },
                  );
                }
                launchAtLogin = { status: "ok" };
              } catch (cause) {
                launchAtLogin = { status: "failed", detail: formatErrorDetail(cause) };
              }
            } else {
              launchAtLogin = { status: "skipped" };
            }

            const failedRefreshes: Promise<void>[] = [];
            if (steamvrAutolaunch.status === "failed") {
              failedRefreshes.push(refreshStartWithSteamVr());
            }
            if (launchAtLogin.status === "failed") {
              failedRefreshes.push(refreshStartOnBoot());
            }
            if (failedRefreshes.length > 0) {
              await Promise.all(failedRefreshes);
            }

            const allSucceeded =
              steamvrDriver.status !== "failed"
              && steamvrAutolaunch.status !== "failed"
              && launchAtLogin.status !== "failed";
            return { steamvrDriver, steamvrAutolaunch, launchAtLogin, allSucceeded };
          }
        : undefined,
    disabledExtensions: adapter.listDisabledExtensions && (() => disabledExtensions()),
    disabledExtensionsError:
      (adapter.listDisabledExtensions || canManageDisabledLifecycle || canInstallExtensions || canUninstallExtensions)
        ? () => combinedDisabledExtensionsError()
        : undefined,
    loadedExtensions: adapter.listLoadedExtensions ? () => adapter.listLoadedExtensions!() : undefined,
    revokedExtensions: adapter.revokedExtensions,
    refreshExtensions: adapter.listDisabledExtensions && (async () => {
      refreshLoadedNshExtensions();
      await adapter.syncExtensionRevocations?.().catch(() => {});
      await refreshDisabledList();
    }),
    setExtensionDisabled: canManageDisabledLifecycle
      ? async (id, disabled) => {
          const endUserMutation = beginUserExtensionLifecycleMutation();
          try {
            if (disabled) {
              if (adapter.waitForExtensionDownload) {
                await Promise.resolve(adapter.waitForExtensionDownload(id)).catch(() => {});
              }
              const hadDisabledBackup = disabledExtensions().some((entry) => entry.id === id);
              let backedUp = false;
              let uninstalled = false;
              try {
                await adapter.backupExtensionForDisable!(id);
                backedUp = true;
                await runHostUninstall(id);
                uninstalled = true;
                if (adapter.finishDisableBackup) {
                  try {
                    await adapter.finishDisableBackup(id, true);
                    clearExtensionCleanupWarning(id);
                  } catch (err) {
                    console.warn(`Disabled extension "${id}", but failed to clean up staged backup snapshot:`, err);
                    setExtensionCleanupWarning(
                      id,
                      `Disabled ${id}, but failed to clean up its staged backup snapshot: ${formatErrorDetail(err)}`,
                    );
                  }
                } else {
                  clearExtensionCleanupWarning(id);
                }
              } catch (error) {
                if (backedUp && !uninstalled) {
                  if (adapter.finishDisableBackup) {
                    try {
                      await adapter.finishDisableBackup(id, false);
                    } catch (rollbackErr) {
                      console.warn(`Failed to roll back disabled backup for "${id}":`, rollbackErr);
                      setExtensionCleanupWarning(
                        id,
                        `Failed to roll back disabled backup for ${id}: ${formatErrorDetail(rollbackErr)}`,
                      );
                    }
                  } else if (!hadDisabledBackup) {
                    try {
                      await adapter.removeDisabledExtension!(id);
                    } catch (rollbackErr) {
                      console.warn(`Failed to roll back disabled backup for "${id}":`, rollbackErr);
                      setExtensionCleanupWarning(
                        id,
                        `Failed to roll back disabled backup for ${id}: ${formatErrorDetail(rollbackErr)}`,
                      );
                    }
                  }
                }
                throw error;
              } finally {
                await refreshDisabledList().catch(() => {});
              }
              return;
            }

            try {
              const rawBytes = await adapter.readDisabledExtensionBytes!(id);
              const bytes = rawBytes instanceof Uint8Array
                ? rawBytes
                : new Uint8Array(rawBytes as ArrayLike<number>);
              await adapter.ensureExtensionRevocationsFresh?.().catch(() => {});
              await runHostInstall(bytes);
              const clearRes = await clearOfficialExtensionUninstalled(id, adapter.extensionStorage);
              if (!clearRes.ok) {
                console.warn(`Enabled extension "${id}", but failed to clear official uninstall state:`, clearRes.error);
              }
              try {
                await adapter.removeDisabledExtension!(id);
                if (clearRes.ok) {
                  clearExtensionCleanupWarning(id);
                } else {
                  setExtensionCleanupWarning(
                    id,
                    `Enabled ${id}, but failed to update official extension state: ${clearRes.error}`,
                  );
                }
              } catch (error) {
                console.warn(`Enabled extension "${id}", but failed to remove disabled backup:`, error);
                const message = clearRes.ok
                  ? `Enabled ${id}, but failed to remove its disabled backup: ${formatErrorDetail(error)}`
                  : `Enabled ${id}, but failed to update official extension state (${clearRes.error}) and failed to remove its disabled backup: ${formatErrorDetail(error)}`;
                setExtensionCleanupWarning(id, message);
              }
            } finally {
              await refreshDisabledList().catch(() => {});
            }
          } finally {
            endUserMutation();
          }
        }
      : undefined,
    uninstallExtension: canUninstallExtensions
      ? async (id) => {
          const endUserMutation = beginUserExtensionLifecycleMutation();
          try {
            if (adapter.waitForExtensionDownload) {
              await Promise.resolve(adapter.waitForExtensionDownload(id)).catch(() => {});
            }
            let markRes: ExtensionStorageWriteResult = { ok: true };
            const isLoaded = currentLoadedExtensions().some((ext) => ext.id === id);
            if (isLoaded) {
              await runHostUninstall(id);
              markRes = await markOfficialExtensionUninstalled(id, adapter.extensionStorage);
              if (!markRes.ok) {
                console.warn(`Uninstalled extension "${id}", but failed to persist official uninstall state:`, markRes.error);
                setExtensionCleanupWarning(
                  id,
                  `Uninstalled ${id}, but failed to persist official uninstall state: ${markRes.error}`,
                );
              }
            }
            if (adapter.removeDisabledExtension) {
              await adapter.removeDisabledExtension(id);
              if (!isLoaded) {
                markRes = await markOfficialExtensionUninstalled(id, adapter.extensionStorage);
                if (!markRes.ok) {
                  console.warn(`Uninstalled extension "${id}", but failed to persist official uninstall state:`, markRes.error);
                  setExtensionCleanupWarning(
                    id,
                    `Uninstalled ${id}, but failed to persist official uninstall state: ${markRes.error}`,
                  );
                }
              }
            }
            if (markRes.ok) {
              clearExtensionCleanupWarning(id);
            }
          } finally {
            await refreshDisabledList().catch(() => {});
            endUserMutation();
          }
        }
      : undefined,
    pickExtensionPackage: canInstallExtensions || adapter.pickExtensionFiles
      ? async () => {
          const [picked] = await (adapter.pickExtensionFiles ?? Picker.pickFiles)({
            filters: [{ name: adapter.store.t("settings-plugins-install-filter"), extensions: ["nshpkg"] }],
            maxSize: MAX_EXTENSION_PACKAGE_BYTES,
          });
          if (picked?.status === "tooLarge") {
            throw new Error(
              adapter.store.t("settings-plugins-install-too_large", {
                maxMb: MAX_EXTENSION_PACKAGE_BYTES / (1024 * 1024),
              }),
            );
          }
          const file = picked?.file;
          return file ? new Uint8Array(await file.arrayBuffer()) : null;
        }
      : undefined,
    readExtensionFile: adapter.readExtensionFile && (async (path) =>
      adapter.readExtensionFile!(path)),
    inspectExtensionBytes: adapter.inspectExtensionBytes && (async (bytes) => {
      await adapter.ensureExtensionRevocationsFresh?.().catch(() => {});
      return parsePackage(await adapter.inspectExtensionBytes!(bytes));
    }),
    installExtensionBytes: canInstallExtensions
      ? async (bytes) => {
          const endUserMutation = beginUserExtensionLifecycleMutation();
          try {
            const activation = await runHostInstall(bytes);
            let clearRes: ExtensionStorageWriteResult = { ok: true };
            if (activation.id) {
              clearRes = await clearOfficialExtensionUninstalled(activation.id, adapter.extensionStorage);
              if (!clearRes.ok) {
                console.warn(
                  `Installed extension "${activation.id}", but failed to clear official uninstall state:`,
                  clearRes.error,
                );
              }
            }
            if (adapter.removeDisabledExtension && activation.id) {
              try {
                await adapter.removeDisabledExtension(activation.id);
                if (clearRes.ok) {
                  clearExtensionCleanupWarning(activation.id);
                } else {
                  setExtensionCleanupWarning(
                    activation.id,
                    `Installed ${activation.id}, but failed to update official extension state: ${clearRes.error}`,
                  );
                }
              } catch (error) {
                console.warn(
                  `Installed extension "${activation.id}", but failed to remove disabled backup:`,
                  error,
                );
                const message = clearRes.ok
                  ? `Installed ${activation.id}, but failed to remove its disabled backup: ${formatErrorDetail(error)}`
                  : `Installed ${activation.id}, but failed to update official extension state (${clearRes.error}) and failed to remove its disabled backup: ${formatErrorDetail(error)}`;
                setExtensionCleanupWarning(activation.id, message);
              }
            } else if (activation.id) {
              if (clearRes.ok) {
                clearExtensionCleanupWarning(activation.id);
              } else {
                setExtensionCleanupWarning(
                  activation.id,
                  `Installed ${activation.id}, but failed to update official extension state: ${clearRes.error}`,
                );
              }
            }
          } finally {
            await refreshDisabledList().catch(() => {});
            endUserMutation();
          }
        }
      : undefined,
    async readRawConfig() {
      return adapter.readRawConfig();
    },
    resetSettings: adapter.resetSettings && (async (scope) => {
      const hadSteamVrAutoStart = preferences().startWithSteamVr;
      const result = await adapter.resetSettings!(scope);
      if ((scope === "gui" || scope === "all") && hadSteamVrAutoStart && adapter.syncStartWithSteamVr) {
        await adapter.syncStartWithSteamVr(false).catch(() => {});
      }
      if (result && typeof result === "object") {
        const res = result as { preferences?: unknown; engine?: unknown };
        if (res.preferences !== undefined) {
          preferences.set(readPreferences(res.preferences));
          customSounds.set(readCustomSounds(res.preferences));
        }
        if (scope === "gui" || scope === "all") {
          for (const slot of CUSTOM_SOUND_SLOTS) {
            adapter.onCustomSoundChanged?.(slot);
          }
        }
        if (res.engine !== undefined) {
          applySnapshot(res.engine, adapter.store.profileEpoch());
        } else {
          refreshEngine();
        }
      } else {
        if (scope === "gui" || scope === "all") {
          preferences.set(readPreferences(adapter.getPreferences()));
        }
        if (scope === "server" || scope === "all") {
          refreshEngine();
        }
      }
    }),
  };
}
