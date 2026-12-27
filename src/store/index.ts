import { DangoFbtEngineSession } from "dangofbt-native";
import { FileDialog } from "nsh/desktop";
import { createDeviceManagementController, type DeviceManagementController } from "./deviceManagement";
import { createDevToolsController, type DevToolsController } from "./devTools";
import {
  createEngineStore as createBaseEngineStore,
  type EngineStore as BaseEngineStore,
} from "./engineStore";
import type { DangoFbtNativeBridge } from "./types";

export * from "./types";
export * from "./router";
export * from "./deviceManagement";
export * from "./devTools";

export type OfficialConfigKind = "vrconfig-yml" | "v22-dir" | "v22-file";

export interface OfficialImportSummary {
  readonly kind: OfficialConfigKind;
  readonly modelVersion: number | null;
  readonly userHeightM: number | null;
  readonly standingHeightM?: number | null;
  readonly customBoneCount: number;
  readonly assignedTrackerCount: number;
  readonly totalTrackerCount: number;
  readonly allowedUdpCount: number;
  readonly settingsProfileNames: readonly string[];
  readonly userProfileNames: readonly string[];
  readonly vrcOscEnabled: boolean;
  readonly vmcEnabled: boolean;
  readonly continuousCalibrationEnabled: boolean;
}

export interface DiscoveredOfficialConfig {
  readonly path: string;
  readonly label: string;
  readonly kind: OfficialConfigKind;
  readonly modifiedUnixSecs: number | null;
  readonly summary: OfficialImportSummary;
}

export interface OfficialImportOptions {
  readonly createNewProfile: boolean;
  readonly profileName?: string | null;
}

export interface OfficialImportResult {
  readonly activeSettingsProfile: string;
  readonly activeUserProfile: string;
  readonly importedSettingsProfiles: readonly string[];
  readonly importedUserProfiles: readonly string[];
  readonly summary: OfficialImportSummary;
}

export interface OfficialConfigImporter {
  pickOfficialConfigFile?: (title: string) => Promise<string | null>;
  discoverOfficialConfigs: () => Promise<readonly DiscoveredOfficialConfig[]>;
  importOfficialConfigPath: (path: string, options: OfficialImportOptions) => Promise<OfficialImportResult>;
  importOfficialConfigContent: (
    fileName: string,
    content: string,
    options: OfficialImportOptions,
  ) => Promise<OfficialImportResult>;
}

export interface EngineStore extends BaseEngineStore {
  readonly deviceMgmt?: DeviceManagementController;
  readonly devTools?: DevToolsController;
  readonly pickOfficialConfigFile?: (title: string) => Promise<string | null>;
  readonly discoverOfficialConfigs?: () => Promise<readonly DiscoveredOfficialConfig[]>;
  readonly importOfficialConfigPath?: (
    path: string,
    options: OfficialImportOptions,
  ) => Promise<OfficialImportResult>;
  readonly importOfficialConfigContent?: (
    fileName: string,
    content: string,
    options: OfficialImportOptions,
  ) => Promise<OfficialImportResult>;
}

function parseKind(value: unknown): OfficialConfigKind {
  if (value === "v22-dir" || value === "v22-file" || value === "vrconfig-yml") return value;
  return "vrconfig-yml";
}

function parseStringList(value: unknown): readonly string[] {
  if (!Array.isArray(value)) return [];
  return value.filter((item): item is string => typeof item === "string");
}

function parseOfficialSummary(raw: unknown): OfficialImportSummary {
  const obj = raw && typeof raw === "object" ? (raw as Record<string, unknown>) : {};
  return {
    kind: parseKind(obj.kind),
    modelVersion: typeof obj.modelVersion === "number" && Number.isFinite(obj.modelVersion) ? obj.modelVersion : null,
    userHeightM: typeof obj.userHeightM === "number" && Number.isFinite(obj.userHeightM) ? obj.userHeightM : null,
    standingHeightM: typeof obj.standingHeightM === "number" && Number.isFinite(obj.standingHeightM) ? obj.standingHeightM : null,
    customBoneCount: typeof obj.customBoneCount === "number" ? obj.customBoneCount : 0,
    assignedTrackerCount: typeof obj.assignedTrackerCount === "number" ? obj.assignedTrackerCount : 0,
    totalTrackerCount: typeof obj.totalTrackerCount === "number" ? obj.totalTrackerCount : 0,
    allowedUdpCount: typeof obj.allowedUdpCount === "number" ? obj.allowedUdpCount : 0,
    settingsProfileNames: parseStringList(obj.settingsProfileNames),
    userProfileNames: parseStringList(obj.userProfileNames),
    vrcOscEnabled: obj.vrcOscEnabled === true,
    vmcEnabled: obj.vmcEnabled === true,
    continuousCalibrationEnabled: obj.continuousCalibrationEnabled === true || obj.stayAlignedEnabled === true,
  };
}

function parseDiscoveredConfigs(raw: unknown): readonly DiscoveredOfficialConfig[] {
  if (!Array.isArray(raw)) return [];
  const items: DiscoveredOfficialConfig[] = [];
  for (const entry of raw) {
    if (!entry || typeof entry !== "object") continue;
    const obj = entry as Record<string, unknown>;
    if (typeof obj.path !== "string" || typeof obj.label !== "string") continue;
    items.push({
      path: obj.path,
      label: obj.label,
      kind: parseKind(obj.kind),
      modifiedUnixSecs:
        typeof obj.modifiedUnixSecs === "number" && Number.isFinite(obj.modifiedUnixSecs)
          ? obj.modifiedUnixSecs
          : null,
      summary: parseOfficialSummary(obj.summary),
    });
  }
  return items;
}

function parseOfficialImportResult(raw: unknown): OfficialImportResult {
  const obj = raw && typeof raw === "object" ? (raw as Record<string, unknown>) : {};
  return {
    activeSettingsProfile: typeof obj.activeSettingsProfile === "string" ? obj.activeSettingsProfile : "default",
    activeUserProfile: typeof obj.activeUserProfile === "string" ? obj.activeUserProfile : "default",
    importedSettingsProfiles: parseStringList(obj.importedSettingsProfiles),
    importedUserProfiles: parseStringList(obj.importedUserProfiles),
    summary: parseOfficialSummary(obj.summary),
  };
}

/** Discovers and imports SlimeVR configurations through the native bridge. */
export const nativeOfficialConfigImporter: OfficialConfigImporter = {
  pickOfficialConfigFile: (title) => FileDialog.openFile({
    title,
    filters: [{ name: "SlimeVR", extensions: ["yml", "yaml", "json"] }],
  }),
  async discoverOfficialConfigs() {
    const raw = await DangoFbtEngineSession.discoverOfficialConfigsAuto();
    return parseDiscoveredConfigs(raw);
  },
  async importOfficialConfigPath(path, options) {
    const raw = await DangoFbtEngineSession.importOfficialConfigFromPathAuto(
      path,
      options.createNewProfile,
      options.profileName ?? null,
    );
    return parseOfficialImportResult(raw);
  },
  async importOfficialConfigContent(fileName, content, options) {
    const raw = await DangoFbtEngineSession.importOfficialConfigFromContentAuto(
      fileName,
      content,
      options.createNewProfile,
      options.profileName ?? null,
    );
    return parseOfficialImportResult(raw);
  },
};

export function createEngineStore(
  bridge: DangoFbtNativeBridge & Partial<OfficialConfigImporter>,
): EngineStore {
  const devTools = bridge.devTools && createDevToolsController(bridge.devTools);
  const base = createBaseEngineStore(bridge);
  let deviceMgmt: DeviceManagementController | undefined;
  try {
    deviceMgmt = bridge.deviceMgmt && createDeviceManagementController(bridge.deviceMgmt);
  } catch (error) {
    base.dispose();
    throw error;
  }
  return {
    ...base,
    deviceMgmt,
    devTools,
    dispose() {
      deviceMgmt?.dispose();
      base.dispose();
    },
    pickOfficialConfigFile:
      bridge.pickOfficialConfigFile ?? nativeOfficialConfigImporter.pickOfficialConfigFile,
    discoverOfficialConfigs:
      bridge.discoverOfficialConfigs ?? nativeOfficialConfigImporter.discoverOfficialConfigs,
    importOfficialConfigPath:
      bridge.importOfficialConfigPath ?? nativeOfficialConfigImporter.importOfficialConfigPath,
    importOfficialConfigContent:
      bridge.importOfficialConfigContent ?? nativeOfficialConfigImporter.importOfficialConfigContent,
  };
}
