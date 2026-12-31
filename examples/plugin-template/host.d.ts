/**
 * DangoFBT Plugin Host API declaration (API 2.0).
 *
 * Copy BOTH `sdk/dango-plugin-api.d.ts` (for example as `host.d.ts`) AND
 * `sdk/dango-plugin-ui.d.ts` (keeping the filename `dango-plugin-ui.d.ts` next
 * to `host.d.ts`, because `host.d.ts` imports `./dango-plugin-ui`) into your
 * standalone NSH extension project so TypeScript can type-check your
 * `activate(host)` entry point without importing DangoFBT internals.
 *
 * Compatibility: DangoFBT declares its host API version in `nsh.json` under
 * `extensions.api` (`"2.0"`). NSH accepts an extension when `host.major === ext.major`
 * and `host.minor >= ext.minor`. Extensions should still inspect `host.apiVersion`
 * inside `activate(host)` before calling optional APIs added in later minor versions.
 */
import type { JSX } from "nsh";
import type {
  CalibrationPreview3DProps,
  CalibrationPreviewAxis,
  CalibrationPreviewCoverageEvent,
  CalibrationPreviewMode,
  DangoFbtPluginUi,
  PluginUiButtonVariant,
  PluginUiControlSize,
  PluginUiIconName,
  PluginUiIconTone,
  PluginUiStatus,
} from "./dango-plugin-ui";

export type {
  CalibrationPreview3DProps,
  CalibrationPreviewAxis,
  CalibrationPreviewCoverageEvent,
  CalibrationPreviewMode,
  DangoFbtPluginUi,
  PluginUiButtonVariant,
  PluginUiControlSize,
  PluginUiIconName,
  PluginUiIconTone,
  PluginUiStatus,
};

/** Host-injected themed UI kit shared between DangoFBT and extensions (API 2.0). */
export type PluginUiKit = DangoFbtPluginUi;

export type PluginHostApiVersion = "2.0";

/** Stable key identifying a tracker slot and generation within the current session. */
export interface PluginTrackerKey {
  readonly slot: number;
  readonly generation: number;
}

export type PluginTrackerKeyId = `${number}:${number}`;

/** Minimal read-only snapshot of a receiver exposed by the host store. */
export interface PluginDongleSummary {
  readonly id: string;
  readonly connected: boolean;
  readonly pairedCount: number;
}

/** Minimal read-only snapshot of a tracker exposed by the host store. */
export interface PluginTrackerSummary {
  readonly key: PluginTrackerKey;
  readonly assignedBone?: string | null;
  readonly status:
    | { readonly kind: "Active"; readonly status: string }
    | { readonly kind: "Occluded" | "Disconnected" | "Busy" | "Error" };
  readonly tps: number;
  /** Fraction of charge remaining, in `[0, 1]`. */
  readonly batteryPct?: number | null;
  readonly batteryVolts?: number | null;
  readonly tempC?: number | null;
  readonly rssiDbm?: number | null;
  readonly pingMs?: number | null;
  readonly dongleId?: string | null;
}

export type PluginFluentArgs = Readonly<Record<string, string | number>>;

/** Frozen snapshot of host platform capabilities exposed on `host.platform` (API 2.0). */
export interface PluginHostPlatform {
  readonly os: string;
  readonly isMobile: boolean;
  readonly desktopFileDialogs: boolean;
  readonly desktopSerialAndFlash: boolean;
  readonly developerRawTools: boolean;
}

/**
 * Subset of DangoFBT's `EngineStore` guaranteed for plugins.
 *
 * All getter functions (`locale()`, `dongles()`, `trackerKeys()`, etc.) are
 * reactive NSH signals: read them inside JSX expressions or `computed()` /
 * `effect()` callbacks rather than capturing them once inside `activate()`.
 */
export interface PluginHostStore {
  /** Current UI locale tag matching `assets/i18n/<tag>` (e.g. `"en"`, `"zh-Hans"`). */
  locale(): string;
  /** Active host theme identifier. */
  themeId(): string;
  /** Translates a DangoFBT Fluent message key using the active locale. */
  t(key: string, args?: PluginFluentArgs): string;
  /** Currently known receivers. */
  dongles(): readonly PluginDongleSummary[];
  /** Currently known tracker keys. */
  trackerKeys(): readonly PluginTrackerKeyId[];
  /** Looks up one tracker summary by key or key id (`"<slot>:<generation>"`). */
  tracker(key: PluginTrackerKey | PluginTrackerKeyId): PluginTrackerSummary | undefined;
  /** Whether tracking output is currently paused. */
  trackingPaused(): boolean;
}

/** Read-only summary of receiver capabilities added in API 1.2. */
export interface PluginReceiverCapabilitiesSummary {
  readonly family: string;
  readonly remoteForwarded: boolean;
  readonly pairing: boolean;
  readonly channelControl: boolean;
  readonly rssiScan: boolean;
  readonly firmwareUpdate: boolean;
}

/** Read-only summary of tracker capabilities added in API 1.2. */
export interface PluginTrackerCapabilitiesSummary {
  readonly family: string;
  readonly link: "wireless" | "directUsb" | "wifiUdp" | "external";
  readonly identify: boolean;
  readonly powerControl: boolean;
  readonly calibration: boolean;
  readonly firmwareUpdate: boolean;
}

/** Context passed to panels and actions rendered for a receiver. */
export interface PluginDongleContext {
  readonly id: string;
  readonly connected: boolean;
  readonly manufacturer?: string;
  readonly model?: string;
  readonly board?: string;
  /** Read-only device-management capability summary (API 1.2). */
  readonly capabilities?: PluginReceiverCapabilitiesSummary;
}

/** Read-only magnetometer control and status summary for a tracker. */
export interface PluginTrackerMagnetometerState {
  readonly control: "allowed" | "blocked" | "firmware";
  readonly enabled: boolean;
  readonly supported?: boolean | null;
}

/** Context passed to panels and actions rendered for a tracker. */
export interface PluginTrackerContext {
  /**
   * Active engine tracker session key, or `null` for standalone wired USB
   * devices that do not yet have an engine tracker session key. Always
   * non-null on `TrackerDetailPage` and engine-tracked rows.
   */
  readonly key: PluginTrackerKey | null;
  /** Hardware identifier when the tracker has a persistent identity. */
  readonly persistentId?: string;
  readonly connected: boolean;
  readonly manufacturer?: string;
  readonly model?: string;
  /** Read-only device-management capability summary (API 1.2). */
  readonly capabilities?: PluginTrackerCapabilitiesSummary;
  /** Read-only magnetometer control and status summary when known. */
  readonly magnetometer?: PluginTrackerMagnetometerState;
}

/** Placement target for a receiver panel (`"detail"` by default). */
export type PluginDonglePanelPlacement = "detail" | "overview" | "both";

/** Optional toggle button descriptor for overview-placed receiver panels. */
export interface PluginDonglePanelOverviewToggle {
  readonly label: string | (() => string);
  readonly icon?: string;
  readonly testID?: (dongle: PluginDongleContext) => string;
}

/** Card rendered on matching receiver detail pages and/or Devices overview cards. */
export interface PluginDonglePanel {
  /** Globally unique panel id (convention: `"<pluginId>.<panelName>"`). */
  readonly id: string;
  /** Owning extension id from `nsh.json`. */
  readonly pluginId: string;
  /** Card title (static string or reactive getter). */
  readonly title: string | (() => string);
  /**
   * When `true`, the panel renders its own heading inside `render()` and the
   * host skips rendering an outer card title on receiver detail pages.
   */
  readonly selfTitled?: boolean;
  /** Ascending sort order (default `100`); ties break by `id`. */
  readonly order?: number;
  /** Where to render the panel (`"detail"` by default). */
  readonly placement?: PluginDonglePanelPlacement;
  /** Optional toggle button for overview-placed panels; omit to render inline. */
  readonly overviewToggle?: PluginDonglePanelOverviewToggle;
  /** Return `false` to hide the panel for a given receiver. */
  readonly matches?: (dongle: PluginDongleContext) => boolean;
  readonly render: (dongle: PluginDongleContext) => JSX.Element;
}

/** Card rendered on matching tracker detail pages. */
export interface PluginTrackerPanel {
  /** Globally unique panel id (convention: `"<pluginId>.<panelName>"`). */
  readonly id: string;
  /** Owning extension id from `nsh.json`. */
  readonly pluginId: string;
  /** Card title (static string or reactive getter). */
  readonly title: string | (() => string);
  /**
   * When `true`, the panel renders its own heading inside `render()` and the
   * host skips rendering an outer card title on tracker detail pages.
   */
  readonly selfTitled?: boolean;
  /** Ascending sort order (default `100`); ties break by `id`. */
  readonly order?: number;
  /** Return `false` to hide the panel for a given tracker. */
  readonly matches?: (tracker: PluginTrackerContext) => boolean;
  readonly render: (tracker: PluginTrackerContext) => JSX.Element;
}

/** Card rendered under Settings -> Plugins. */
export interface PluginSettingsPanel {
  readonly id: string;
  readonly pluginId: string;
  readonly title: string;
  readonly order?: number;
  readonly render: () => JSX.Element;
}

/**
 * Standalone page added to the app's navigation rail (desktop left rail above
 * Settings, and compact overflow menu). Added in host API `1.1`.
 */
export interface PluginNavPage {
  readonly id: string;
  readonly pluginId: string;
  readonly title: string;
  /** Optional short label for the narrow desktop rail. */
  readonly shortTitle?: string;
  /** Optional icon name from DangoFBT's icon set (defaults to `"sliders"`). */
  readonly icon?: string;
  readonly order?: number;
  readonly render: () => JSX.Element;
}

/** Localization bundle map (`localeTag -> messageKey -> template`) registered by a plugin. */
export type PluginI18nMessages = Readonly<Record<string, string>>;
export type PluginI18nCatalog = Readonly<Record<string, PluginI18nMessages>>;

/** Localized message resolver and catalog registry exposed on `host.i18n` (API 2.0). */
export interface PluginHostI18n {
  /** Reactive active UI locale tag (e.g. `"en"`, `"zh-Hans"`). */
  locale(): string;
  /**
   * Resolves a localized message: registered plugin catalogs (exact normalized
   * locale -> regional/script aliases -> BCP-47 parent prefixes -> same
   * primary-language sibling -> English -> first available non-empty locale) ->
   * host `store.t(key, args)` when no registered catalog owns `key`. Supports
   * Fluent-style `{ $var }` placeholder interpolation for plugin catalogs.
   */
  t(key: string, args?: PluginFluentArgs): string;
  /**
   * Picks the best localized string from an inline `localeTag -> template` map
   * for the active UI locale using the same fallback chain as `t()`,
   * interpolating `{ $var }` placeholders. Returns `""` when no non-empty
   * entries exist.
   */
  pick(localized: Readonly<Record<string, string>>, args?: PluginFluentArgs): string;
  /**
   * Registers per-locale message catalogs owned by `pluginId`.
   * Automatically disposed when the plugin unloads or hot-upgrades.
   */
  registerCatalog(pluginId: string, bundles: PluginI18nCatalog): () => void;
}

// ---------------------------------------------------------------------------
// Device Management Wire Types (API 2.0)
// ---------------------------------------------------------------------------

export type CustomCommandLease = "sharedRead" | "exclusiveControl" | "exclusiveSession";

export type ProtocolFamily =
  | "slimeNrfCustom"
  | "slimeNrfV3"
  | "slimeNrfLegacy"
  | "slimeNrfUsbDirect"
  | "espWifi"
  | "uf2Bootloader"
  | "openDfuBootloader"
  | { readonly external: string };

export type BootloaderDeviceKind = "uf2" | "openDfu";

export type RadioAddress = readonly [number, number, number, number, number, number];

export interface DirectSerialTarget {
  readonly portId: string;
  readonly portGen: number;
  readonly identity: string;
}

export interface PairedTrackerNotice {
  readonly persistentId: string;
  readonly slot: number;
  readonly rfAddr: RadioAddress;
}

export type FrozenTrackerTarget =
  | { readonly wireless: PairedTrackerNotice & { readonly receiverSerial: string } }
  | { readonly directSerial: DirectSerialTarget }
  | { readonly wifiUdp: { readonly deviceId: string; readonly host: string } };

export type CapabilityAvailability =
  | "available"
  | "requiresWiredUsb"
  | "requiresDesktopConsole"
  | "unsupported"
  | { readonly blockedByPolicy: { readonly reason: string } };

export interface ChannelSupport {
  readonly mainHidOut: boolean;
  readonly hidConsole: boolean;
  readonly cdcSerial: boolean;
  readonly remoteForwarded: boolean;
}

export type PairingCapability =
  | "none"
  | "consoleOnly"
  | "clearOnlyV3"
  | "physicalButtonOnly"
  | { readonly fullBinary: { readonly maxSlots: number } };

export type ChannelCapability =
  | "none"
  | { readonly localOnly: { readonly min: number; readonly max: number } }
  | { readonly coordinatedAll: { readonly min: number; readonly max: number } };

export interface TrackerPower {
  readonly womSleep: boolean;
  readonly womTimeout: boolean;
  readonly shutdown: boolean;
  readonly reboot: boolean;
}

export interface RemoteTrackerCommands extends TrackerPower {
  readonly identify: boolean;
  readonly unpair: boolean;
  readonly scanImu: boolean;
  readonly fusionReset: boolean;
  readonly calZro: boolean;
  readonly calAccel: boolean;
  readonly calGyroSens: boolean;
  readonly magToggle: boolean;
  readonly magCal: boolean;
  readonly magAuto: boolean;
  readonly tcalSettings: boolean;
  readonly tcalHeat: boolean;
  readonly resetScopes: boolean;
  readonly enterDfuUf2: boolean;
  readonly enterDfuBle: boolean;
  readonly testMode: boolean;
  readonly tdma: boolean;
  readonly meow: boolean;
}

export type ReceiverUpdateSupport =
  | { readonly selfOta: { readonly app: boolean; readonly uf2Bootloader: boolean } }
  | { readonly wiredOnly: { readonly kind: BootloaderDeviceKind; readonly reason: string | null } }
  | "none";

export interface ReceiverActions {
  readonly reboot: boolean;
  readonly enterDfu: boolean;
  readonly clearAllPairings: boolean;
  readonly relayDiag: boolean;
}

export interface ReceiverCapabilities {
  readonly family: ProtocolFamily;
  readonly channels: ChannelSupport;
  readonly pairing: PairingCapability;
  readonly channel: ChannelCapability;
  readonly rssiScan: CapabilityAvailability;
  readonly autoChannel: CapabilityAvailability;
  readonly trackerEvents: boolean;
  readonly remoteTrackerCommands: RemoteTrackerCommands;
  readonly firmwareUpdate: ReceiverUpdateSupport;
  readonly actions: ReceiverActions;
  readonly extensions?: Readonly<Record<string, unknown>>;
}

export type TrackerLinkKind =
  | { readonly wirelessViaReceiver: { readonly receiverSerial: string; readonly slot: number } }
  | { readonly directUsb: { readonly portId: string } }
  | { readonly wifiUdp: { readonly host: string } }
  | "external";

export interface TrackerCalibrations {
  readonly zro: CapabilityAvailability;
  readonly accel18pose: CapabilityAvailability;
  readonly gyroSensAuto: CapabilityAvailability;
  readonly gyroSensManual: CapabilityAvailability;
  readonly magCal: CapabilityAvailability;
  readonly magToggle: CapabilityAvailability;
  readonly magOnline: CapabilityAvailability;
  readonly tcalSettings: CapabilityAvailability;
  readonly tcalHeat: CapabilityAvailability;
  readonly tcalDumpChart: CapabilityAvailability;
}

export interface TrackerResets {
  readonly zro: boolean;
  readonly acc: boolean;
  readonly bat: boolean;
  readonly mag: boolean;
  readonly tcal: boolean;
  readonly fusion: boolean;
  readonly factoryReset: boolean;
}

export interface TrackerUpdateSupport {
  readonly esbApp: boolean;
  readonly esbBootloader: boolean;
  readonly uf2: CapabilityAvailability;
  readonly espArduinoOta: CapabilityAvailability;
  readonly espSerial: CapabilityAvailability;
}

export interface DfuSupport {
  readonly uf2: boolean;
  readonly ble: boolean;
}

export interface TrackerDebugSupport {
  readonly testMode: boolean;
  readonly tdma: boolean;
  readonly meow: boolean;
}

export interface TrackerCapabilities {
  readonly family: ProtocolFamily;
  readonly link: TrackerLinkKind;
  readonly identify: boolean;
  readonly power: TrackerPower;
  readonly scanImu: boolean;
  readonly unpair: boolean;
  readonly forget: boolean;
  readonly calibrations: TrackerCalibrations;
  readonly resets: TrackerResets;
  readonly firmwareUpdate: TrackerUpdateSupport;
  readonly enterDfu: DfuSupport;
  readonly debug: TrackerDebugSupport;
  readonly wifiProvisioning: boolean;
  readonly extensions?: Readonly<Record<string, unknown>>;
}

export type PairingSessionSnapshot =
  | "idle"
  | "completed"
  | "failed"
  | {
      readonly active: {
        readonly receiverSerial: string;
        readonly startedAtMs: number;
        readonly targetCount: number | null;
        readonly newlyPaired: readonly PairedTrackerNotice[];
      };
    };

export interface ChannelStateSnapshot {
  readonly currentChannel: number | null;
  readonly autoChannel: boolean | null;
  readonly onlineTrackers: number;
}

export interface RssiChannelSample {
  readonly channel: number;
  readonly peakDbm: number;
}

export interface RssiScanProgress {
  readonly channelRange: readonly [number, number] | null;
  readonly currentChannel: number | null;
  readonly samples: readonly RssiChannelSample[];
  readonly excludedChannels: readonly number[];
}

export type RssiScanSnapshot =
  | "idle"
  | { readonly scanning: RssiScanProgress }
  | { readonly complete: RssiScanProgress & { readonly recommendedChannel: number | null } }
  | { readonly failed: { readonly reason: string } };

export interface ReceiverManagementSnapshot {
  readonly serial: string;
  readonly dongleId?: string | null;
  readonly pairedSlotCount?: number | null;
  readonly lastPaired?: readonly PairedTrackerNotice[];
  readonly online: boolean;
  readonly firmwareVersion: string | null;
  readonly capabilities: ReceiverCapabilities;
  readonly pairing: PairingSessionSnapshot;
  readonly channel: ChannelStateSnapshot;
  readonly rssiScan: RssiScanSnapshot;
}

export interface TrackerManagementSnapshot {
  readonly persistentId: string;
  readonly online: boolean;
  readonly firmwareVersion: string | null;
  readonly batteryPct: number | null;
  readonly rssiDbm: number | null;
  readonly magEnabled?: boolean | null;
  readonly capabilities: TrackerCapabilities;
  readonly target: FrozenTrackerTarget | null;
}

export type UntrackedDeviceSnapshot =
  | { readonly wiredUsbTracker: DirectSerialTarget & { readonly capabilities: TrackerCapabilities } }
  | { readonly uf2Volume: { readonly volumeIdentity: string; readonly boardId: string | null } }
  | { readonly openDfuBootloader: { readonly identity: string; readonly portId: string } };

export interface DeviceManagementSnapshot {
  readonly receivers: readonly ReceiverManagementSnapshot[];
  readonly trackers: readonly TrackerManagementSnapshot[];
  readonly untrackedDevices: readonly UntrackedDeviceSnapshot[];
}

export type ChannelScope = "local" | "coordinatedAll";
export type CalibrationResetScope = "zro" | "acc" | "bat" | "mag" | "tcal";
export type TcalSetting = "compensation" | "autoSampling" | "onBoot";
export type TrackerDfuMode = "uf2" | "ble";

export interface CustomCommandAction {
  readonly namespace: string;
  readonly command: string;
  readonly lease: CustomCommandLease;
  readonly payload?: unknown;
}

export type ReceiverAction =
  | { readonly startPairing: { readonly targetCount: number | null } }
  | "stopPairing"
  | "clearAllPairings"
  | { readonly addPairing: { readonly rfAddr: RadioAddress } }
  | { readonly removePairing: { readonly slot: number; readonly rfAddr: RadioAddress } }
  | { readonly setChannel: { readonly scope: ChannelScope; readonly channel: number } }
  | { readonly clearChannel: { readonly scope: ChannelScope } }
  | "startRssiScan"
  | { readonly setAutoChannel: { readonly enabled: boolean } }
  | { readonly setAllTestMode: { readonly enabled: boolean; readonly tps?: number | null } }
  | "reboot"
  | "enterDfu"
  | "relayDiagnostics"
  | { readonly custom: CustomCommandAction };

export type TrackerAction =
  | "identify"
  | "enterWomSleep"
  | "queryWomTimeout"
  | { readonly setWomTimeout: { readonly minutes: number } }
  | "resetWomTimeout"
  | "shutdown"
  | "reboot"
  | "unpair"
  | "forget"
  | { readonly setMagnetometer: { readonly enabled: boolean } }
  | { readonly setMagnetometerAuto: { readonly enabled: boolean } }
  | "clearMagnetometerCalibration"
  | { readonly setGyroSensitivity: { readonly xCdeg: number; readonly yCdeg: number; readonly zCdeg: number } }
  | "resetGyroSensitivity"
  | "scanImu"
  | "fusionReset"
  | { readonly resetCalibration: { readonly scopes: readonly CalibrationResetScope[] } }
  | "factoryReset"
  | { readonly setTcal: { readonly setting: TcalSetting; readonly enabled: boolean } }
  | { readonly enterDfu: { readonly mode: TrackerDfuMode } }
  | { readonly setTestMode: { readonly enabled: boolean; readonly tps?: number | null } }
  | { readonly setTdma: { readonly enabled: boolean } }
  | "meow"
  | { readonly custom: CustomCommandAction };

export type DeviceActionOutcome =
  | "dispatched"
  | "accepted"
  | "complete"
  | { readonly womTimeout: { readonly minutes: number } }
  | { readonly customPayload: { readonly namespace: string; readonly data: unknown } };

export type DeviceOperation =
  | "pairing"
  | "rssiScan"
  | "channelMigration"
  | "wirelessCalibration"
  | "wirelessOta"
  | "receiverSelfOta"
  | "rawCapture"
  | "wiredCalibration"
  | "deviceFirmwareUpdate"
  | "deviceAction"
  | "customSession";

export type DeviceActionError =
  | "notConnected"
  | "targetChanged"
  | "unsupported"
  | { readonly blockedByPolicy: { readonly reason: string } }
  | { readonly invalidArgument: { readonly reason: string } }
  | { readonly busy: { readonly operation: DeviceOperation } }
  | { readonly abortCooldown: { readonly remainingMs: number } }
  | { readonly rejected: { readonly reason: string } }
  | "timedOut"
  | { readonly transport: { readonly reason: string } };

export type DeviceActionResult =
  | { readonly Ok: DeviceActionOutcome }
  | { readonly Err: DeviceActionError };

export type SensorAxis = "x" | "y" | "z";

export type SensorCalibrationKind =
  | "gyroZro"
  | "accel18Pose"
  | "magnetometerManual"
  | "tcalHeated"
  | { readonly gyroSensitivity: { readonly axis: SensorAxis; readonly revolutions: number } };

export type CalibrationStage =
  | "idle"
  | "preparing"
  | "dispatched"
  | "accepted"
  | { readonly running: { readonly phase: number; readonly detail: number } }
  | "applied"
  | "appliedWithStorageWarning"
  | { readonly rejected: { readonly reason: string } }
  | { readonly failed: { readonly reason: string } }
  | { readonly uncertain: { readonly reason: string } }
  | "observingStopped";

export interface CalibrationEvidence {
  readonly writeReceipt: boolean;
  readonly trackerAccepted: boolean;
  readonly applied: boolean;
  readonly storageWarning: boolean;
  readonly details: readonly string[];
}

export interface CalibrationSessionSnapshot {
  readonly sessionId: number;
  readonly target: FrozenTrackerTarget;
  readonly kind: SensorCalibrationKind;
  readonly stage: CalibrationStage;
  readonly observing?: boolean;
  readonly evidence: CalibrationEvidence;
}

/** Optional call metadata used for capability tiering and confirmation prompts. */
export interface PluginDeviceCallOptions {
  /** Calling extension id from `nsh.json`. */
  readonly pluginId?: string;
  /** Optional user-facing rationale shown if a destructive-action prompt is triggered. */
  readonly reason?: string;
}

export type PluginCustomCommandTarget =
  | { readonly kind: "receiver"; readonly receiverSerial: string }
  | { readonly kind: "tracker"; readonly target: FrozenTrackerTarget };

export interface PluginCustomCommandRequest {
  readonly namespace: string;
  readonly command: string;
  /** Lease strength (defaults to `"exclusiveControl"`). */
  readonly lease?: CustomCommandLease;
  readonly payload?: unknown;
}

export interface PluginDeviceFirmwareInfo {
  readonly firmwareVersion?: string | null;
  readonly firmwareDate?: string | null;
  readonly buildTime?: string | null;
  readonly boardTarget?: string | null;
  readonly bootloaderType?: string | null;
  readonly bootloaderVersion?: string | null;
  readonly firmwareSize?: number | null;
  readonly otaProtocolVersion?: number | null;
  readonly flashBase?: string | null;
  readonly firmwareQueryState?: "idle" | "pending" | "success" | "failed" | null;
  readonly protocolVersion?: number | null;
}

export interface PluginDeviceInfo extends PluginDeviceFirmwareInfo {
  readonly customName?: string | null;
  readonly board?: string | null;
  readonly manufacturer?: string | null;
  readonly model?: string | null;
}

export interface PluginTrackerMetaEntry extends PluginDeviceInfo {
  readonly allowMag?: boolean | null;
  readonly hasMag?: boolean | null;
  readonly magEnabled?: boolean | null;
  readonly customBoard?: string | null;
  readonly mountingOrientation?: readonly [number, number, number, number] | null;
  readonly boneOffsets?: Readonly<
    Record<string, { readonly x: number; readonly y: number; readonly z: number }>
  >;
  readonly imu?: string | null;
  readonly mcu?: string | null;
  readonly pairingId?: number | null;
  readonly ipAddress?: string | null;
  readonly macAddress?: string | null;
}

export interface PluginDongleMetaEntry extends PluginDeviceInfo {
  readonly hardwareRevision?: string | null;
}

/** Read-only snapshot of persisted and live device metadata keyed by hardware id. */
export interface PluginDeviceMetadata {
  readonly trackers: Readonly<Record<string, PluginTrackerMetaEntry>>;
  readonly dongles: Readonly<Record<string, PluginDongleMetaEntry>>;
}

/** Read-only overview summary of a persistent tracker for command targeting and status display. */
export interface PluginTrackerOverviewSummary {
  readonly persistentId: string;
  readonly key: PluginTrackerKey;
  readonly dongleId?: string | null;
  readonly status: PluginTrackerSummary["status"];
  readonly batteryPct?: number | null;
  readonly rssiDbm?: number | null;
  readonly wirelessAddr?: RadioAddress | null;
}

export interface FirmwareReceiverId {
  readonly family: ProtocolFamily;
  readonly serial: string;
}

export interface FirmwareVolumeId {
  readonly kind: BootloaderDeviceKind;
  readonly volumeIdentity: string;
}

export type FirmwareUpdateKind = "application" | "bootloader";

export type FirmwareMethod =
  | "esbOta"
  | "espArduinoOta"
  | "uf2Single"
  | "uf2Batch"
  | "openDfu"
  | "espSerial";

export type FirmwareTarget =
  | { readonly tracker: FrozenTrackerTarget }
  | { readonly receiver: FirmwareReceiverId }
  | { readonly bootloaderVolume: FirmwareVolumeId };

export interface FirmwareCandidateSnapshot {
  readonly target: FirmwareTarget;
  readonly method: FirmwareMethod;
  readonly kind: FirmwareUpdateKind;
  readonly boardId: string | null;
  readonly currentVersion: string | null;
  readonly firmwareDate?: string | null;
  readonly buildTime?: string | null;
  readonly bootloaderType?: string | null;
  readonly bootloaderVersion?: string | null;
  readonly firmwareSize?: number | null;
}

export type FirmwareJobState =
  | "preparing"
  | {
      readonly transferring: {
        readonly percent: number | null;
        readonly bytesWritten: number;
        readonly totalBytes: number | null;
      };
    }
  | "activating"
  | "activationUnconfirmed"
  | "uf2CopyUnconfirmed"
  | "complete"
  | { readonly failed: { readonly reason: string } }
  | "cancelled";

export interface UnifiedFirmwareJob {
  readonly id: number;
  readonly candidate: FirmwareCandidateSnapshot;
  readonly state: FirmwareJobState;
}

export type RemoteFirmwareChannel =
  | "release"
  | "trackerCi"
  | "receiverCi"
  | "bootloaderRelease"
  | "bootloaderCi";

export interface RemoteFirmwareVersion {
  readonly channel: RemoteFirmwareChannel;
  readonly id: number;
  readonly name: string;
  readonly publishedAt: string;
  readonly commit: string | null;
  readonly url: string;
}

export interface RemoteFirmwareArtifact {
  readonly version: RemoteFirmwareVersion;
  readonly kind: FirmwareUpdateKind;
  readonly name: string;
  readonly size: number;
  readonly url: string;
  readonly sha256: string | null;
  readonly matchedBoardTargets?: readonly string[];
}

export interface DownloadedFirmwareFile {
  readonly name: string;
  readonly path: string;
  readonly sha256: string;
  readonly provenance: string;
}

export interface LocalMatchResult {
  readonly path: string;
  readonly boardId: string | null;
  readonly boardTarget: string;
  readonly esbOtaKind: "tracker" | "receiver" | null;
}

export interface FirmwareSelection {
  readonly candidate: FirmwareCandidateSnapshot;
  readonly imageRef: string;
}

export interface Uf2BatchState {
  readonly active: boolean;
  readonly state: FirmwareJobState;
}

/** Firmware discovery, staging, and queue facade exposed on `host.devices.firmware` (API 2.0). */
export interface PluginHostFirmware {
  candidates(): readonly FirmwareCandidateSnapshot[];
  jobs(): readonly UnifiedFirmwareJob[];
  jobsStale(): boolean;
  hasActiveJobs(): boolean;
  discover(): Promise<readonly FirmwareCandidateSnapshot[]>;
  refresh(receiverSerial?: string | null): Promise<readonly FirmwareCandidateSnapshot[]>;
  listRemoteVersions(channel: RemoteFirmwareChannel): Promise<readonly RemoteFirmwareVersion[]>;
  listRemoteArtifacts(version: RemoteFirmwareVersion): Promise<readonly RemoteFirmwareArtifact[]>;
  downloadRemote(artifact: RemoteFirmwareArtifact): Promise<readonly DownloadedFirmwareFile[]>;
  stageLocal(candidate: FirmwareCandidateSnapshot, path: string): Promise<string>;
  discardImage(imageRef: string, options?: PluginDeviceCallOptions): Promise<boolean>;
  matchLocalBatch(
    paths: readonly string[],
    kind: FirmwareUpdateKind,
  ): Promise<readonly LocalMatchResult[]>;
  enqueue(
    selections: readonly FirmwareSelection[],
    options?: PluginDeviceCallOptions,
  ): Promise<readonly number[]>;
  cancelJob(jobId: number, options?: PluginDeviceCallOptions): Promise<void>;
  reconcileActivation(jobId: number): Promise<FirmwareJobState>;
  refreshJobs(): Promise<readonly UnifiedFirmwareJob[]>;
  startUf2Batch?(
    selection: FirmwareSelection,
    options?: PluginDeviceCallOptions,
  ): Promise<Uf2BatchState>;
  stopUf2Batch?(options?: PluginDeviceCallOptions): Promise<void>;
  uf2BatchStatus?(): Promise<Uf2BatchState | null>;
}

export interface PluginHostCalibration {
  readonly active: () => CalibrationSessionSnapshot | null;
  start(target: FrozenTrackerTarget, kind: SensorCalibrationKind): Promise<CalibrationSessionSnapshot>;
  poll(sessionId: number): Promise<CalibrationSessionSnapshot>;
  stopObservation(sessionId: number): Promise<CalibrationSessionSnapshot>;
}

/** Lease-protected device management facade exposed on `host.devices` (API 2.0). */
export interface PluginHostDevices {
  snapshot(): DeviceManagementSnapshot | undefined;
  /** Whether any device-management action or firmware transfer is currently in flight. */
  busy(): boolean;
  inspect(): Promise<DeviceManagementSnapshot>;
  executeReceiverAction(
    serial: string,
    action: ReceiverAction,
    opts?: PluginDeviceCallOptions,
  ): Promise<DeviceActionOutcome>;
  executeTrackerAction(
    target: FrozenTrackerTarget,
    action: TrackerAction,
    opts?: PluginDeviceCallOptions,
  ): Promise<DeviceActionOutcome>;
  executeBatchTrackerActions(
    targets: readonly FrozenTrackerTarget[],
    action: TrackerAction,
    opts?: PluginDeviceCallOptions,
  ): Promise<readonly DeviceActionResult[]>;
  invokeCustom(
    target: PluginCustomCommandTarget,
    req: PluginCustomCommandRequest,
    opts?: PluginDeviceCallOptions,
  ): Promise<DeviceActionOutcome>;
  readonly calibration: PluginHostCalibration;
  /** Firmware discovery, staging, and update queue facade when device management is available. */
  readonly firmware?: PluginHostFirmware;
  /** Reactive persistent ID of a tracker targeted via a host "Calibrate" shortcut, or `null`. */
  pendingCalibrationTarget(): string | null;
  /** Clears the pending calibration target after the calibration UI selects it. */
  consumePendingCalibrationTarget(): void;
  /** Navigates to the calibration workspace targeting `persistentId` when available. */
  openCalibrationFor?(persistentId: string): void;
  /** Navigates to the firmware workspace optionally pre-selecting `targetId`. */
  openFirmwareFor?(targetId?: string): void;
  /** Resolves a tracker's display name from host metadata and live summaries. */
  trackerDisplayName(persistentId: string): string;
  /** Resolves a receiver's display name from host metadata, falling back to `serial`. */
  receiverDisplayName?(serial: string): string;
  /** Read-only snapshot of live and persisted device metadata. */
  deviceMetadata?(): PluginDeviceMetadata | undefined;
  /** Read-only overview summary for a persistent tracker, or `undefined` when unknown. */
  trackerSummary?(persistentId: string): PluginTrackerOverviewSummary | undefined;
  /**
   * Resolves a verified, awake wireless command target bound to `receiverSerial` and
   * `persistentId` (matching online status, slot, receiver id, and radio address).
   */
  resolveWirelessTrackerTarget?(
    receiverSerial: string,
    persistentId: string,
  ): FrozenTrackerTarget | null;
  /** Reactive predicate returning whether `persistentId` is awake and reachable for device commands. */
  trackerOnlineForCommands?(persistentId: string): boolean;
  /** Resolves the live engine tracker key (`"<slot>:<generation>"`) for `persistentId`, or `null` when offline/unmapped. */
  trackerKey(persistentId: string): PluginTrackerKeyId | null;
  /** Reactive movement velocity in `[0, 1]` for shake-to-identify highlight glow. */
  trackerVelocity(persistentId: string): number;
  /** Optional hook to sync confirmed calibration poses with host workspace state. */
  onCalibrationPoseSnapshot?(session: CalibrationSessionSnapshot): void;
  /** Desktop-only: reads a wired tracker's thermal calibration dump when supported. */
  readDirectTcalDump?(target: FrozenTrackerTarget): Promise<string>;
  /**
   * Subscribes to device-management snapshots under `pluginId`'s activation scope.
   * Automatically unsubscribes when the plugin unloads or hot-upgrades.
   */
  onSnapshot(
    pluginId: string,
    listener: (snapshot: DeviceManagementSnapshot | undefined) => void,
  ): () => void;
}

// ---------------------------------------------------------------------------
// Desktop DevTools Facade (API 2.0, desktop only)
// ---------------------------------------------------------------------------

export type HidLogCategory =
  | "pose"
  | "info"
  | "status"
  | "registration"
  | "command"
  | "commandAck"
  | "trackerEvent"
  | "firmwareInfo"
  | "ota"
  | "console"
  | "other";

export interface HidLogEntry {
  readonly seq: number;
  readonly elapsedUs: number;
  readonly receiverSerial: string | null;
  readonly connectionId: number;
  readonly interface: "main" | "raw" | "console";
  readonly direction: "in" | "out";
  readonly hex: string;
  readonly decoded?: readonly string[];
  readonly error: string | null;
  readonly summaries: readonly { readonly category: HidLogCategory; readonly trackerSlot: number | null }[];
}

export interface HidLogSnapshot {
  readonly entries: readonly HidLogEntry[];
  readonly total: number;
  readonly dropped: number;
  readonly recording: boolean;
}

export interface HidLogFilter {
  readonly receiverSerial: string | null;
  readonly trackerSlot: number | null;
  readonly category: HidLogCategory | null;
  readonly direction: HidLogEntry["direction"] | null;
  readonly afterSeq: number;
  readonly limit: number;
}

export interface HidLogStats {
  readonly records: number;
  readonly reports: number;
  readonly bytes: number;
  readonly dropped: number;
  readonly sources: number;
}

export type RawCaptureTarget =
  | { readonly single: number }
  | { readonly allPaired: { readonly rateHz: number } };

export interface RawCaptureSource {
  readonly transport: "hid" | "cdc";
  readonly serial: string;
}

export type VectorTriple = readonly [number, number, number];

export interface RawPreviewPoint {
  readonly tSec: number;
  readonly gyro:
    | { readonly RatesDps: VectorTriple }
    | { readonly IntegratedQuat: readonly [number, number, number, number] };
  readonly accelG: VectorTriple | null;
  readonly magGauss: VectorTriple | null;
  readonly rawAccelMagG: number | null;
  readonly tempC: number | null;
}

export interface RawTrackPreview {
  readonly slot: number;
  readonly rfAddress: string;
  readonly sampleCount: number;
  readonly points: readonly RawPreviewPoint[];
}

export interface RawCapturePreview {
  readonly sampleCount: number;
  readonly tracks: readonly RawTrackPreview[];
  readonly warnings: readonly string[];
  readonly error: string | null;
}

export interface RawCaptureSummary {
  readonly path: string;
  readonly sampleCount: number;
  readonly trackCount: number;
  readonly warnings: readonly string[];
}

export type GyroMode = "none" | "bias" | "thermal";

export interface VqfParams {
  readonly tauAcc: number;
  readonly tauMag: number;
  readonly biasClip: number;
  readonly biasSigmaInit: number;
  readonly biasForgettingTime: number;
  readonly biasSigmaMotion: number;
  readonly biasSigmaRest: number;
  readonly biasVerticalForgettingFactor: number;
  readonly restMinT: number;
  readonly restFilterTau: number;
  readonly restThGyr: number;
  readonly restThAcc: number;
  readonly magCurrentTau: number;
  readonly magRefTau: number;
  readonly magNormTh: number;
  readonly magDipTh: number;
  readonly magNewTime: number;
  readonly magNewFirstTime: number;
  readonly magNewMinGyr: number;
  readonly magMinUndisturbedTime: number;
  readonly magMaxRejectionTime: number;
  readonly magRejectionFactor: number;
  readonly motionBiasEstEnabled: boolean;
  readonly restBiasEstEnabled: boolean;
  readonly magDistRejectionEnabled: boolean;
}

export interface VqfSettings {
  readonly preset: { readonly name: string; readonly params: VqfParams };
  readonly accel: boolean;
  readonly mag: boolean;
  readonly gyroMode: GyroMode;
  readonly useMag: boolean;
  readonly mode9d: boolean;
  readonly rawRateHz: number | null;
  readonly gyroRateHz: number | null;
  readonly accelRateHz: number | null;
  readonly magRateHz: number | null;
}

export interface VqfTrack {
  readonly receiver: string;
  readonly slot: number;
  readonly rfAddress: string | null;
  readonly samples: number;
  readonly rawRateHz: number | null;
  readonly accelRateHz: number | null;
  readonly magRateHz: number | null;
}

export interface VqfReplaySnapshot {
  readonly generation: number;
  readonly loading: boolean;
  readonly computing: boolean;
  readonly progressPermille: number;
  readonly error: string | null;
  readonly settings: VqfSettings;
  readonly tracks: readonly VqfTrack[];
  readonly activeTrack: number | null;
  readonly frames: number;
  readonly segments: number;
  readonly durationS: number;
  readonly profile: string | null;
  readonly warnings: readonly string[];
  readonly effectiveGyroMode: GyroMode | null;
  readonly effectiveAccel: boolean;
  readonly effectiveMag: boolean;
  readonly has9d: boolean;
  readonly autoAbError: string | null;
  readonly exporting: boolean;
  readonly exportError: string | null;
}

export interface VqfChartPoint {
  readonly frame: number;
  readonly segment: number;
  readonly timeS: number;
  readonly eulerDeg: VectorTriple | null;
  readonly biasDegS: VectorTriple;
  readonly temperatureC: number | null;
  readonly magneticNormGauss: number | null;
  readonly headingDifferenceDeg: number | null;
  readonly linearAccelMagnitudeG: number | null;
  readonly rest: boolean;
  readonly magDisturbed: boolean;
}

export interface VqfDrift {
  readonly a: number;
  readonly b: number;
  readonly durationS: number;
  readonly continuous: boolean;
  readonly drift6Deg: number | null;
  readonly drift9Deg: number | null;
  readonly rate6DegMin: number | null;
  readonly rate9DegMin: number | null;
}

/** Read/control facade over the host `DevToolsController` for Tier A extensions. */
export interface PluginDevToolsController {
  hidLog(): HidLogSnapshot | null;
  /** Whether a `startHidLogRecording` command is currently in flight. */
  hidRecordingPending?(): boolean;
  /** Whether HID packet log recording is currently active. */
  hidRecordingActive?(): boolean;
  rawCaptureSources(): readonly RawCaptureSource[];
  rawCapture(): RawCapturePreview | null;
  capturePending(): boolean;
  rawCaptureSummary(): RawCaptureSummary | null;
  vqfReplay(): VqfReplaySnapshot | null;
  vqfExporting(): boolean;
  chartPoints(): readonly VqfChartPoint[];
  drift(): VqfDrift | null;
  busy(): boolean;
  error(): string | null;
  /** Wall-clock ms when the current raw capture started, retained across extension hot-reloads. */
  rawCaptureStartedAtMs(): number | null;
  /** Wall-clock ms when the current raw capture stopped due to a terminal error, or `null` while running/idle. */
  rawCaptureEndedAtMs(): number | null;
  /** Whether a VQF recording load transaction is currently in flight (before settled completion or failure). */
  vqfLoadPending(): boolean;
  /** Original VQF settings snapshot captured when the current recording was loaded. */
  vqfInitialSettings(): VqfSettings | null;
  /** Unapplied VQF draft settings preserved across extension hot-reloads. */
  vqfDraft(): VqfSettings | null;
  setVqfDraft(draft: VqfSettings | null): void;
  vqfEmptyParam(): keyof VqfParams | null;
  setVqfEmptyParam(param: keyof VqfParams | null): void;
  queryHidLog(filter: HidLogFilter): Promise<HidLogSnapshot>;
  exportHidLogRecent(path: string): Promise<HidLogStats>;
  startHidLogRecording(path: string): Promise<void>;
  stopHidLogRecording(): Promise<HidLogStats>;
  listRawCaptureSources(): Promise<readonly RawCaptureSource[]>;
  startRawCapture(source: RawCaptureSource, target: RawCaptureTarget, path: string): Promise<RawCapturePreview>;
  pollRawCapture(): Promise<RawCapturePreview>;
  stopRawCapture(): Promise<RawCaptureSummary>;
  loadVqfRecording(path: string): Promise<VqfReplaySnapshot>;
  pollVqfReplay(): Promise<VqfReplaySnapshot>;
  selectVqfTrack(index: number): Promise<VqfReplaySnapshot>;
  updateVqfSettings(settings: VqfSettings): Promise<VqfReplaySnapshot>;
  vqfChartPoints(maxPoints: number): Promise<readonly VqfChartPoint[]>;
  vqfDrift(...interval: [] | [a: number, b: number]): Promise<VqfDrift>;
  importVqfPreset(path: string): Promise<VqfReplaySnapshot>;
  exportVqfPreset(path: string): Promise<void>;
  exportVqfZip(path: string): Promise<void>;
  /**
   * Awaits any in-flight HID recording or raw capture start promises and stops
   * all active captures once (deduplicated across concurrent callers).
   */
  stopActiveCaptures?(): Promise<void>;
}

/** Desktop-only developer diagnostics gateway exposed on `host.devtools` (API 2.0). */
export interface PluginHostDevTools {
  /** Reactive signal indicating whether Developer Mode is enabled in host settings. */
  developerMode(): boolean;
  /**
   * Acquires the DevTools read/control facade for an authorized Tier A official
   * extension (`dev.dangovr.dangofbt.*`). Throws if `pluginId` is not authorized.
   */
  acquire(pluginId: string): PluginDevToolsController;
}

// ---------------------------------------------------------------------------
// API 2.0 UI Extension Slots
// ---------------------------------------------------------------------------

/**
 * Tab registered in the Devices workspace tab bar (API 2.0).
 *
 * - `"overview"` and `"firmware"` are reserved by the host and throw if registered.
 * - Registering `"calibration"` or `"dev-tools"` replaces the built-in fallback tab
 *   while visible and restores the built-in tab when hidden or unregistered.
 * - Attempting to register a `value` already owned by another plugin throws an error.
 */
export interface PluginDevicesWorkspaceTab {
  readonly id: string;
  readonly pluginId: string;
  /**
   * Tab value slug (e.g. `"calibration"`, `"dev-tools"`, or a unique custom slug).
   * `"overview"` and `"firmware"` are reserved by the host.
   */
  readonly value: string;
  readonly label: string | (() => string);
  readonly order?: number;
  readonly testID?: string;
  readonly badgeActive?: () => boolean;
  readonly visible?: () => boolean;
  readonly render: () => JSX.Element;
}

/** Action entry added to receiver action menus and batch commands dialog (API 2.0). */
export interface PluginReceiverMenuAction {
  readonly id: string;
  readonly pluginId: string;
  readonly label: string | (() => string);
  readonly icon?: string;
  readonly tone?: "foreground" | "destructive";
  readonly order?: number;
  readonly testID?: string;
  /**
   * Styles the menu item as destructive. Does not trigger a menu-level confirmation
   * prompt on its own; `host.devices` enforces its own mandatory confirmation guard
   * for destructive commands invoked by non-official extensions.
   */
  readonly destructive?: boolean;
  /**
   * Optional menu-level confirmation message shown before calling `onRun`.
   * Use this for plugin-managed operations that do not already delegate to a
   * host-confirmed `host.devices` command (omit it when delegating to a guarded
   * `host.devices` action so the user is not prompted twice).
   */
  readonly confirmMessage?: (dongle: PluginDongleContext) => string;
  readonly matches?: (dongle: PluginDongleContext) => boolean;
  readonly disabled?: (dongle: PluginDongleContext) => boolean;
  readonly onRun: (dongle: PluginDongleContext) => void | Promise<void>;
}

/** Runtime context passed to a quick action's `onRun` callback (API 2.0). */
export interface PluginQuickActionRunContext {
  /** Returns `false` once the originating host view has unmounted. */
  readonly isActive: () => boolean;
}

/** Compact icon button contributed to a receiver header on Home (API 2.0). */
export interface PluginReceiverQuickAction {
  readonly id: string;
  readonly pluginId: string;
  readonly icon: PluginUiIconName | string;
  readonly iconTone?: "foreground" | "warning-text" | "destructive" | "primary";
  readonly tooltip: string | ((dongle: PluginDongleContext) => string);
  readonly order?: number;
  readonly testID?: string | ((dongle: PluginDongleContext) => string);
  readonly matches?: (dongle: PluginDongleContext) => boolean;
  readonly disabled?: (dongle: PluginDongleContext) => boolean;
  readonly busy?: (dongle: PluginDongleContext) => boolean;
  readonly onRun: (
    dongle: PluginDongleContext,
    context?: PluginQuickActionRunContext,
  ) => void | Promise<void>;
}

/** Action entry added to tracker action menus (API 2.0). */
export interface PluginTrackerMenuAction {
  readonly id: string;
  readonly pluginId: string;
  readonly label: string | (() => string);
  readonly icon?: string;
  readonly tone?: "foreground" | "destructive";
  readonly order?: number;
  readonly testID?: string;
  /**
   * Styles the menu item as destructive. Does not trigger a menu-level confirmation
   * prompt on its own; `host.devices` enforces its own mandatory confirmation guard
   * for destructive commands invoked by non-official extensions.
   */
  readonly destructive?: boolean;
  /**
   * Optional menu-level confirmation message shown before calling `onRun`.
   * Use this for plugin-managed operations that do not already delegate to a
   * host-confirmed `host.devices` command (omit it when delegating to a guarded
   * `host.devices` action so the user is not prompted twice).
   */
  readonly confirmMessage?: (tracker: PluginTrackerContext) => string;
  readonly matches?: (tracker: PluginTrackerContext) => boolean;
  readonly disabled?: (tracker: PluginTrackerContext) => boolean;
  readonly onRun: (tracker: PluginTrackerContext) => void | Promise<void>;
}

/** Command entry indexed in Quick Search (`Mod+K`) (API 2.0). */
export interface PluginQuickCommand {
  readonly id: string;
  readonly pluginId: string;
  readonly title: string | (() => string);
  readonly description?: string | (() => string);
  readonly keywords?: readonly string[] | (() => readonly string[]);
  readonly order?: number;
  readonly visible?: () => boolean;
  readonly onSelect: () => void | Promise<void>;
}

/** Context passed to firmware update panels registered via `host.registerFirmwarePanel()`. */
export interface PluginFirmwarePanelContext {
  readonly wirelessTrackers: ReadonlyMap<
    string,
    { readonly serial: string | null; readonly slot: number; readonly online: boolean }
  >;
  readonly refreshing: boolean;
  onRefreshReceiver(serial: string): void;
  onShowOpenDfu?: () => void;
  pickFirmwareFiles?: (multi: boolean) => Promise<readonly string[]>;
  readonly initialTargetId?: string | null;
  onInitialTargetConsumed?: () => void;
  labelFor(candidate: FirmwareCandidateSnapshot): string;
  labelForTracker(id: string): string;
  readonly metadata?: PluginDeviceMetadata;
  velocityFor?(persistentId: string): number;
  recordEnqueueBatch(jobIds: readonly number[]): void;
  readonly queueAtTop?: boolean;
}

/** Firmware update section contributed to Devices -> Firmware by a plugin. */
export interface PluginFirmwarePanel {
  readonly id: string;
  readonly pluginId: string;
  /** Firmware methods handled by this panel (e.g. `["esbOta"]`). */
  readonly protocols?: readonly string[];
  /** Ascending sort order (default `100`); ties break by `id`. */
  readonly order?: number;
  readonly render: (ctx: PluginFirmwarePanelContext) => JSX.Element;
}

/** Static string, reactive getter, or inline `localeTag -> text` map for plugin display text. */
export type PluginLocalizedText =
  | string
  | (() => string)
  | Readonly<Record<string, string>>;

/** Optional display metadata shown for an extension in Settings -> Plugins. */
export interface PluginMetadata {
  readonly pluginId: string;
  /** Optional human-readable display name (static string, reactive getter, or locale map). */
  readonly name?: PluginLocalizedText;
  /** Optional short description shown under the extension row (static string, reactive getter, or locale map). */
  readonly description?: PluginLocalizedText;
}

/** Host API handed to an extension's default export `activate(host)`. */
export interface DangoFbtPluginApi {
  readonly apiVersion: string;
  /** Frozen snapshot of host platform capabilities (API 2.0). */
  readonly platform: PluginHostPlatform;
  readonly store: PluginHostStore;
  /** Host-injected themed UI component kit (API 2.0). */
  readonly ui: PluginUiKit;
  /** Localized message resolver and plugin catalog registry (API 2.0). */
  readonly i18n: PluginHostI18n;
  /** Lease-protected device management & custom-command facade (API 2.0). */
  readonly devices: PluginHostDevices;
  /** Desktop-only developer diagnostics gateway (API 2.0; undefined on mobile). */
  readonly devtools?: PluginHostDevTools;
  /**
   * Reactive check returning `true` only while extension `id` is listed as
   * `"running"` or `"trial"`, has no failed runtime activation/uninstall state
   * (`ok: false`), and is not in the host's revoked installed extensions list.
   */
  isExtensionActive?(id: string): boolean;
  registerDonglePanel(panel: PluginDonglePanel): () => void;
  registerTrackerPanel(panel: PluginTrackerPanel): () => void;
  registerSettingsPanel(panel: PluginSettingsPanel): () => void;
  /** Added in host API `1.1`. */
  registerNavPage(page: PluginNavPage): () => void;
  /** Added in host API `2.0`. */
  registerDevicesWorkspaceTab(tab: PluginDevicesWorkspaceTab): () => void;
  /** Added in host API `2.0`. */
  registerFirmwarePanel?(panel: PluginFirmwarePanel): () => void;
  /** Added in host API `2.0`. */
  registerReceiverMenuAction(action: PluginReceiverMenuAction): () => void;
  /** Added in host API `2.0`. */
  registerReceiverQuickAction?(action: PluginReceiverQuickAction): () => void;
  /** Added in host API `2.0`. */
  registerTrackerMenuAction(action: PluginTrackerMenuAction): () => void;
  /** Added in host API `2.0`. */
  registerQuickCommand(command: PluginQuickCommand): () => void;
  /** Added in host API `2.0`. */
  registerPluginMetadata?(meta: PluginMetadata): () => void;
  /** Removes any panel, page, tab, action, quick action, or quick command registered under `id`. */
  unregister(id: string): void;
}

/** Expected default export signature of a DangoFBT extension entry module. */
export type DangoFbtPluginActivate = (
  host: DangoFbtPluginApi,
) => void | (() => void) | Promise<void | (() => void)>;
