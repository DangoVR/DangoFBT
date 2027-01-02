import { effect, signal, Storage, untracked, type JSX } from "nsh";
import { Extensions, type ExtensionActivation, type ExtensionInfo } from "nsh/extensions";
import type {
  DangoFbtPluginActivate,
  DangoFbtPluginApi as SdkPluginApi,
  DownloadedFirmwareFile,
  FirmwareCandidateSnapshot,
  FirmwareJobState,
  FirmwareMethod,
  FirmwareReceiverId,
  FirmwareSelection,
  FirmwareTarget,
  FirmwareUpdateKind,
  FirmwareVolumeId,
  LocalMatchResult,
  PluginCustomCommandRequest,
  PluginCustomCommandTarget,
  PluginDeviceCallOptions,
  PluginDeviceFirmwareInfo,
  PluginDeviceInfo,
  PluginDeviceMetadata,
  PluginDevicesWorkspaceTab,
  PluginDevToolsController,
  PluginDongleContext,
  PluginDongleMetaEntry,
  PluginDonglePanel,
  PluginDonglePanelOverviewToggle,
  PluginDonglePanelPlacement,
  PluginDongleSummary,
  PluginFirmwarePanel,
  PluginFirmwarePanelContext,
  PluginFluentArgs,
  PluginHostApiVersion,
  PluginHostCalibration,
  PluginHostDevTools,
  PluginHostDevices,
  PluginHostFirmware,
  PluginHostI18n,
  PluginHostPlatform,
  PluginHostStore,
  PluginI18nCatalog,
  PluginI18nMessages,
  PluginLocalizedText,
  PluginMetadata,
  PluginNavPage,
  PluginQuickActionRunContext,
  PluginQuickCommand,
  PluginReceiverCapabilitiesSummary,
  PluginReceiverMenuAction,
  PluginReceiverQuickAction,
  PluginSettingsPanel,
  PluginTrackerCapabilitiesSummary,
  PluginTrackerContext,
  PluginTrackerKey,
  PluginTrackerKeyId,
  PluginTrackerMagnetometerState,
  PluginTrackerMenuAction,
  PluginTrackerMetaEntry,
  PluginTrackerOverviewSummary,
  PluginTrackerPanel,
  PluginTrackerSummary,
  RadioAddress,
  RemoteFirmwareArtifact,
  RemoteFirmwareChannel,
  RemoteFirmwareVersion,
  Uf2BatchState,
  UnifiedFirmwareJob,
} from "../../sdk/dango-plugin-api";
import {
  isDeepFrozen,
  persistentTrackerId,
  trackerKeyId,
  type CalibrationSessionSnapshot,
  type CustomCommandLease,
  type DeviceActionOutcome,
  type DeviceActionResult,
  type DeviceManagementSnapshot,
  type DeviceMetadata,
  type DevToolsController,
  type DongleSummary,
  type EngineStore,
  type FrozenTrackerTarget,
  type ReceiverAction,
  type ReceiverCapabilities,
  type ReceiverManagementSnapshot,
  type SensorCalibrationKind,
  type TrackerAction,
  type TrackerCapabilities,
  type TrackerSummary,
} from "../store";
import { AlertDialog } from "../ui";
import { getPlatformCapabilities, type PlatformCapabilities } from "./platformCapabilities";
import {
  createPluginUiHost,
  type CalibrationPreview3DProps,
  type PluginUiKit,
} from "./pluginUi";
import {
  findManagedReceiver,
  receiverMatchesDongleId,
  resolveWirelessCommandTarget,
} from "./receiverCommands";
import { defaultTrackerName } from "./trackerDisplay";

export type {
  DangoFbtPluginActivate,
  DownloadedFirmwareFile,
  FirmwareCandidateSnapshot,
  FirmwareJobState,
  FirmwareMethod,
  FirmwareReceiverId,
  FirmwareSelection,
  FirmwareTarget,
  FirmwareUpdateKind,
  FirmwareVolumeId,
  LocalMatchResult,
  PluginCustomCommandRequest,
  PluginCustomCommandTarget,
  PluginDeviceCallOptions,
  PluginDeviceFirmwareInfo,
  PluginDeviceInfo,
  PluginDeviceMetadata,
  PluginDevicesWorkspaceTab,
  PluginDevToolsController,
  PluginDongleContext,
  PluginDongleMetaEntry,
  PluginDonglePanel,
  PluginDonglePanelOverviewToggle,
  PluginDonglePanelPlacement,
  PluginDongleSummary,
  PluginFirmwarePanel,
  PluginFirmwarePanelContext,
  PluginFluentArgs,
  PluginHostApiVersion,
  PluginHostCalibration,
  PluginHostDevTools,
  PluginHostDevices,
  PluginHostFirmware,
  PluginHostI18n,
  PluginHostPlatform,
  PluginHostStore,
  PluginI18nCatalog,
  PluginI18nMessages,
  PluginLocalizedText,
  PluginMetadata,
  PluginNavPage,
  PluginQuickActionRunContext,
  PluginQuickCommand,
  PluginReceiverCapabilitiesSummary,
  PluginReceiverMenuAction,
  PluginReceiverQuickAction,
  PluginSettingsPanel,
  PluginTrackerCapabilitiesSummary,
  PluginTrackerContext,
  PluginTrackerKey,
  PluginTrackerKeyId,
  PluginTrackerMagnetometerState,
  PluginTrackerMenuAction,
  PluginTrackerMetaEntry,
  PluginTrackerOverviewSummary,
  PluginTrackerPanel,
  PluginTrackerSummary,
  PluginUiKit,
  RadioAddress,
  RemoteFirmwareArtifact,
  RemoteFirmwareChannel,
  RemoteFirmwareVersion,
  Uf2BatchState,
  UnifiedFirmwareJob,
};

export const PLUGIN_HOST_API_VERSION: PluginHostApiVersion = "2.0";

export type PluginCapabilityTier = "official" | "vendor" | "community";

export interface PluginDeviceConfirmRequest {
  readonly pluginId?: string;
  readonly tier: PluginCapabilityTier;
  readonly actionLabel: string;
  readonly targetLabel: string;
  readonly reason?: string;
}

export type PluginDeviceConfirmHandler = (request: PluginDeviceConfirmRequest) => Promise<boolean>;

export interface PluginHostDevicesOptions {
  readonly pendingCalibrationTarget?: () => string | null;
  readonly consumePendingCalibrationTarget?: () => void;
  readonly openCalibrationFor?: (persistentId: string) => void;
  readonly openFirmwareFor?: (targetId?: string) => void;
  readonly trackerDisplayName?: (persistentId: string) => string;
  readonly receiverDisplayName?: (serial: string) => string;
  readonly deviceMetadata?: () => DeviceMetadata | null | undefined;
  readonly trackerKey?: (persistentId: string) => PluginTrackerKeyId | null;
  readonly trackerVelocity?: (persistentId: string) => number;
  readonly onCalibrationPoseSnapshot?: (session: CalibrationSessionSnapshot) => void;
}

export interface ActivateHostExtensionsOptions extends PluginHostDevicesOptions {
  readonly ui?: PluginUiKit;
  readonly renderCalibrationPreview3D?: (props: CalibrationPreview3DProps) => JSX.Element;
  readonly developerMode?: () => boolean;
  readonly skipExternal?: boolean;
}

export interface DangoFbtPluginApi extends SdkPluginApi {
  readonly apiVersion: PluginHostApiVersion;
}

export interface NshExtensionActivation {
  readonly id: string;
  readonly ok: boolean;
  readonly error?: string;
}

/** Runtime surface matching `nsh/extensions` (injectable for isolated unit tests). */
export interface HostExtensionsRuntime {
  list(): ExtensionInfo[];
  activate(api: unknown): Promise<ExtensionActivation[]>;
  install(source: Uint8Array | ArrayBuffer | string): Promise<ExtensionActivation>;
  uninstall(id: string): Promise<void>;
}

/** Per-plugin slot, i18n catalog, and cleanup tracker maintained by the host runtime. */
export interface PluginActivationScope {
  readonly pluginId: string;
  readonly donglePanelIds: ReadonlySet<string>;
  readonly trackerPanelIds: ReadonlySet<string>;
  readonly settingsPanelIds: ReadonlySet<string>;
  readonly navPageIds: ReadonlySet<string>;
  readonly devicesWorkspaceTabIds: ReadonlySet<string>;
  readonly firmwarePanelIds: ReadonlySet<string>;
  readonly receiverMenuActionIds: ReadonlySet<string>;
  readonly receiverQuickActionIds: ReadonlySet<string>;
  readonly trackerMenuActionIds: ReadonlySet<string>;
  readonly quickCommandIds: ReadonlySet<string>;
  readonly hasMetadata: boolean;
  readonly i18nCatalogCount: number;
  readonly cleanupCount: number;
  onCleanup(callback: () => void): () => void;
  dispose(): void;
}

interface RegistrationMeta {
  readonly seq: number;
  readonly restoredPhase: boolean;
  readonly externalHosted: boolean;
  readonly runtimeEpoch: number;
}

interface RegisteredI18nCatalog {
  readonly pluginId: string;
  readonly ownerOrder: number;
  readonly seq: number;
  readonly bundles: ReadonlyMap<string, ReadonlyMap<string, string>>;
}

interface MutablePluginScope {
  readonly pluginId: string;
  readonly donglePanelIds: Set<string>;
  readonly trackerPanelIds: Set<string>;
  readonly settingsPanelIds: Set<string>;
  readonly navPageIds: Set<string>;
  readonly devicesWorkspaceTabIds: Set<string>;
  readonly firmwarePanelIds: Set<string>;
  readonly receiverMenuActionIds: Set<string>;
  readonly receiverQuickActionIds: Set<string>;
  readonly trackerMenuActionIds: Set<string>;
  readonly quickCommandIds: Set<string>;
  hasMetadata: boolean;
  i18nCatalogCount: number;
  readonly cleanups: Map<() => void, RegistrationMeta>;
}

export const OFFICIAL_EXTENSION_PREFIX = "dev.dangovr.dangofbt.";
export const SLIMENRF_EXTENSION_ID = "dev.dangovr.dangofbt.slimenrf";
export const SLIMENRF_DEVTOOLS_EXTENSION_ID = "dev.dangovr.dangofbt.slimenrf.devtools";

export const OFFICIAL_EXTENSION_IDS: readonly string[] = [
  SLIMENRF_EXTENSION_ID,
  SLIMENRF_DEVTOOLS_EXTENSION_ID,
];

/** Returns whether `id` belongs to the official `dev.dangovr.dangofbt.*` extension namespace. */
export function isOfficialExtensionId(id: string): boolean {
  return id.startsWith(OFFICIAL_EXTENSION_PREFIX);
}

export const PREINSTALLED_EXTENSION_BUILDS_STORAGE_KEY = "dangofbt.preinstalledExtensionBuilds";
export const UNINSTALLED_OFFICIAL_EXTENSIONS_STORAGE_KEY = "dangofbt.uninstalledOfficialExtensions";
export const PLUGIN_METADATA_CACHE_STORAGE_KEY = "dangofbt.pluginMetadataCache.v1";

export type CachedPluginLocalizedText = string | Readonly<Record<string, string>>;

export interface CachedPluginMetadataEntry {
  readonly name?: CachedPluginLocalizedText;
  readonly description?: CachedPluginLocalizedText;
}

export interface ResolvePluginMetadataOptions {
  /** Whether to fall back to the persisted metadata cache when no live registration exists (default `true`). */
  readonly includeCache?: boolean;
}

export interface ResolvedPluginMetadata {
  readonly name?: string;
  readonly description?: string;
}

export interface UninstallHostExtensionOptions {
  /** Keep the cached display metadata entry (used when uninstalling an extension to disable it). */
  readonly preserveMetadataCache?: boolean;
  readonly storage?: StorageLike;
}

export interface StorageLike {
  getItem(key: string): string | null | Promise<string | null>;
  setItem(key: string, value: string): void | Promise<void>;
  removeItem?(key: string): void | Promise<void>;
}

export type ExtensionStorageReadResult<T> =
  | { readonly ok: true; readonly value: T }
  | { readonly ok: false; readonly error: string };

export type ExtensionStorageWriteResult =
  | { readonly ok: true }
  | { readonly ok: false; readonly error: string };

export type InstallHostExtensionSource = "manual" | "bundled";

export interface InstallHostExtensionOptions {
  readonly source?: InstallHostExtensionSource;
  readonly storage?: StorageLike;
}

export interface BundledExtensionEntry {
  readonly id: string;
  readonly name: string;
  readonly version: string;
  readonly build: number;
  readonly api?: string | null;
  readonly signer: string;
}

export interface PreinstallBundledExtensionsDeps {
  readonly listBundledExtensions: () => Promise<readonly BundledExtensionEntry[]>;
  readonly readBundledExtensionBytes: (id: string) => Promise<Uint8Array>;
  readonly listDisabledExtensions?: () => Promise<readonly { readonly id: string }[]>;
  readonly storage?: StorageLike;
}

export interface PreinstallBundledExtensionsResult {
  readonly installedIds: string[];
  readonly skippedIds: string[];
  readonly failed: Array<{ id: string; error: string }>;
}

const donglePanelsSignal = signal<readonly PluginDonglePanel[]>([]);
const trackerPanelsSignal = signal<readonly PluginTrackerPanel[]>([]);
const settingsPanelsSignal = signal<readonly PluginSettingsPanel[]>([]);
const navPagesSignal = signal<readonly PluginNavPage[]>([]);
const devicesWorkspaceTabsSignal = signal<readonly PluginDevicesWorkspaceTab[]>([]);
const firmwarePanelsSignal = signal<readonly PluginFirmwarePanel[]>([]);
const receiverMenuActionsSignal = signal<readonly PluginReceiverMenuAction[]>([]);
const receiverQuickActionsSignal = signal<readonly PluginReceiverQuickAction[]>([]);
const trackerMenuActionsSignal = signal<readonly PluginTrackerMenuAction[]>([]);
const quickCommandsSignal = signal<readonly PluginQuickCommand[]>([]);
const pluginMetadataMapSignal = signal<ReadonlyMap<string, PluginMetadata>>(new Map());
const cachedPluginMetadataSignal = signal<ReadonlyMap<string, CachedPluginMetadataEntry>>(new Map());
const i18nCatalogsSignal = signal<readonly RegisteredI18nCatalog[]>([]);
const installedExtensionsSignal = signal<readonly ExtensionInfo[]>([]);
const extensionListErrorSignal = signal<string | null>(null);
const activationResultsSignal = signal<readonly NshExtensionActivation[]>([]);
const revokedExtensionIdsSignal = signal<ReadonlySet<string>>(new Set());
const devToolsCaptureShutdownErrorSignal = signal<string | null>(null);
const inFlightLifecycleCountSignal = signal(0);

const pluginScopes = new Map<string, MutablePluginScope>();
const registrationMeta = new WeakMap<object, RegistrationMeta>();
const officialPluginIds = new Set<string>();
const vendorPluginNamespaces = new Map<string, Set<string>>();
const i18nOwnerOrder = new Map<string, number>();

interface ActiveHostContext {
  readonly epoch: number;
  readonly store: EngineStore;
  readonly hostPlatform: PluginHostPlatform;
  readonly hostStore: PluginHostStore;
  readonly hostUi: PluginUiKit;
  readonly hostI18n: PluginHostI18n;
  readonly hostDevices: PluginHostDevices;
  readonly hostDevTools: PluginHostDevTools | undefined;
  readonly devToolsController: PluginDevToolsController | undefined;
  readonly rawDevTools: DevToolsController | undefined;
}

interface LiveSnapshotSubscription {
  readonly pluginId: string;
  readonly listener: (snapshot: DeviceManagementSnapshot | undefined) => void;
  readonly snapshotCache: WeakMap<object, unknown>;
  active: boolean;
  currentUnsubscribe: (() => void) | null;
}

const liveSnapshotSubscriptions = new Set<LiveSnapshotSubscription>();

const RESERVED_DEVICES_WORKSPACE_TABS = new Set<string>(["overview", "firmware"]);
const STALE_LIFECYCLE_ERROR = "Host extension runtime was replaced during lifecycle operation.";

let activeExtensionsRuntime: HostExtensionsRuntime = Extensions;
let deviceActionConfirmHandler: PluginDeviceConfirmHandler | null = null;
let activationPromise: Promise<readonly NshExtensionActivation[]> | null = null;
let activatedStore: EngineStore | null = null;
let activeHostContext: ActiveHostContext | null = null;
const activeHostContextSignal = signal<ActiveHostContext | null>(null);
let runtimeEpoch = 0;
let devToolsAcquiredEpoch: number | null = null;
let hostDevToolsShutdownFailedForOutage = false;
let devToolsDependencyWatcherInstalled = false;
let syncStampContext: {
  readonly externalHosted: boolean;
  readonly runtimeEpoch: number;
} | null = null;
let lifecycleQueue: Promise<void> = Promise.resolve();
let userLifecycleMutationSeq = 0;
let activeUserLifecycleMutations = 0;
let registrationSeq = 0;
let i18nOwnerSeq = 0;
let activeInstallPreSeq: number | null = null;

const MAX_CACHED_PLUGIN_METADATA_ENTRIES = 128;
const MAX_PLUGIN_METADATA_LOCALES = 64;
const MAX_PLUGIN_METADATA_LOCALE_KEY_LEN = 32;
const MAX_PLUGIN_METADATA_TEXT_LEN = 1024;
const FORBIDDEN_RECORD_KEYS = new Set(["__proto__", "constructor", "prototype"]);

let testMetadataCacheStorage: StorageLike | null = null;
let metadataCacheHydrated = false;
let metadataCacheHydrationFailed = false;
let metadataCachePersistDirty = false;
let metadataCacheHydrationPromise: Promise<ReadonlyMap<string, CachedPluginMetadataEntry>> | null = null;
let metadataCacheWriteQueue: Promise<void> = Promise.resolve();
let metadataCacheGeneration = 0;
const metadataCacheMutatedIds = new Set<string>();
const preservingMetadataCacheCounts = new Map<string, number>();

/**
 * Records the start of a user-initiated extension lifecycle mutation (install, uninstall,
 * disable, enable) and returns a disposer invoked when the operation finishes.
 * Prevents concurrent startup bundled preinstalls from racing user actions.
 */
export function beginUserExtensionLifecycleMutation(): () => void {
  userLifecycleMutationSeq += 1;
  activeUserLifecycleMutations += 1;
  let ended = false;
  return () => {
    if (ended) return;
    ended = true;
    activeUserLifecycleMutations = Math.max(0, activeUserLifecycleMutations - 1);
  };
}
let activeInstallPreActiveIds: ReadonlySet<string> | null = null;
let activeInstallRestoredIds: Set<string> | null = null;
let activeInstallTouchedMetadataIds: Set<string> | null = null;
let activeInstallRuntimeEpoch: number | null = null;

interface CloneState {
  cacheable: boolean;
}

function cloneAndFreezeInner(
  value: unknown,
  seen: Map<object, unknown>,
  state: CloneState,
): unknown {
  if (value === null || typeof value !== "object") {
    return value;
  }
  if (seen.has(value)) {
    return seen.get(value);
  }
  if (value instanceof Date) {
    state.cacheable = false;
    return new Date(value.getTime());
  }
  if (value instanceof ArrayBuffer) {
    state.cacheable = false;
    return value.slice(0);
  }
  if (ArrayBuffer.isView(value)) {
    state.cacheable = false;
    if (value instanceof DataView) {
      return new DataView(value.buffer.slice(value.byteOffset, value.byteOffset + value.byteLength));
    }
    const TypedArrayCtor = value.constructor as new (src: ArrayBufferView) => ArrayBufferView;
    return new TypedArrayCtor(value);
  }
  if (Array.isArray(value)) {
    const copy: unknown[] = [];
    seen.set(value, copy);
    for (let i = 0; i < value.length; i++) {
      copy[i] = cloneAndFreezeInner(value[i], seen, state);
    }
    return Object.freeze(copy);
  }
  if (value instanceof Map) {
    state.cacheable = false;
    const copy = new Map<unknown, unknown>();
    seen.set(value, copy);
    for (const [k, v] of value.entries()) {
      copy.set(cloneAndFreezeInner(k, seen, state), cloneAndFreezeInner(v, seen, state));
    }
    return copy;
  }
  if (value instanceof Set) {
    state.cacheable = false;
    const copy = new Set<unknown>();
    seen.set(value, copy);
    for (const v of value.values()) {
      copy.add(cloneAndFreezeInner(v, seen, state));
    }
    return copy;
  }
  const copy: Record<string, unknown> = {};
  seen.set(value, copy);
  for (const key of Object.keys(value)) {
    copy[key] = cloneAndFreezeInner((value as Record<string, unknown>)[key], seen, state);
  }
  return Object.freeze(copy);
}

function cloneAndFreezeWithMeta<T>(value: T): { readonly clone: T; readonly cacheable: boolean } {
  if (value === null || typeof value !== "object") {
    return { clone: value, cacheable: true };
  }
  const state: CloneState = { cacheable: true };
  const clone = cloneAndFreezeInner(value, new Map(), state) as T;
  return { clone, cacheable: state.cacheable };
}

function cloneAndFreeze<T>(value: T): T {
  return cloneAndFreezeWithMeta(value).clone;
}

function cachedCloneAndFreeze<T>(cache: WeakMap<object, unknown>, value: T): T {
  if (value === null || typeof value !== "object") {
    return value;
  }
  if (isDeepFrozen(value)) {
    return value;
  }
  if (cache.has(value)) {
    return cache.get(value) as T;
  }
  const { clone, cacheable } = cloneAndFreezeWithMeta(value);
  if (cacheable) {
    cache.set(value, clone);
  }
  return clone;
}

function recordFailedPreActiveOwners(): void {
  if (!activeInstallPreActiveIds || !activeInstallRestoredIds) {
    return;
  }
  try {
    // NSH 0.11.1 flips `list()` state to `"failed"` right before calling
    // `prev.module.default(prev.api)` on rollback, then restores it once re-activation
    // finishes. Any host API access during that window proves the prior generation ran.
    for (const ext of activeExtensionsRuntime.list()) {
      if (activeInstallPreActiveIds.has(ext.id) && ext.state === "failed") {
        activeInstallRestoredIds.add(ext.id);
      }
    }
  } catch {
    // Ignore runtime listing errors during probe.
  }
}

function isRestoredInstallPhase(pluginId: string): boolean {
  if (!activeInstallPreActiveIds || !activeInstallPreActiveIds.has(pluginId)) {
    return false;
  }
  try {
    // NSH 0.11.1 flips `list()` state for `pluginId` to `"failed"` right after a
    // replacement candidate throws and right before re-activating the prior working
    // generation, then calls `restored(id)` once re-activation completes.
    const inFailed = activeExtensionsRuntime
      .list()
      .some((ext) => ext.id === pluginId && ext.state === "failed");
    if (inFailed && activeInstallRestoredIds) {
      activeInstallRestoredIds.add(pluginId);
    }
    return inFailed;
  } catch {
    return false;
  }
}

function withStampContext<T>(
  externalHosted: boolean,
  stampRuntimeEpoch: number,
  run: () => T,
): T {
  const prev = syncStampContext;
  syncStampContext = {
    externalHosted,
    runtimeEpoch: stampRuntimeEpoch,
  };
  try {
    return run();
  } finally {
    syncStampContext = prev;
  }
}

function nextRegistrationMeta(pluginId: string): RegistrationMeta {
  return {
    seq: ++registrationSeq,
    restoredPhase: isRestoredInstallPhase(pluginId),
    externalHosted: syncStampContext?.externalHosted ?? false,
    runtimeEpoch: syncStampContext?.runtimeEpoch ?? runtimeEpoch,
  };
}

function stampRegistration(target: object, pluginId: string): RegistrationMeta {
  const meta = nextRegistrationMeta(pluginId);
  registrationMeta.set(target, meta);
  return meta;
}

function getOrCreateScope(pluginId: string): MutablePluginScope {
  let scope = pluginScopes.get(pluginId);
  if (!scope) {
    scope = {
      pluginId,
      donglePanelIds: new Set(),
      trackerPanelIds: new Set(),
      settingsPanelIds: new Set(),
      navPageIds: new Set(),
      devicesWorkspaceTabIds: new Set(),
      firmwarePanelIds: new Set(),
      receiverMenuActionIds: new Set(),
      receiverQuickActionIds: new Set(),
      trackerMenuActionIds: new Set(),
      quickCommandIds: new Set(),
      hasMetadata: false,
      i18nCatalogCount: 0,
      cleanups: new Map(),
    };
    pluginScopes.set(pluginId, scope);
  }
  return scope;
}

function pruneScopeIfEmpty(pluginId: string): void {
  const scope = pluginScopes.get(pluginId);
  if (!scope) return;
  if (
    scope.donglePanelIds.size === 0
    && scope.trackerPanelIds.size === 0
    && scope.settingsPanelIds.size === 0
    && scope.navPageIds.size === 0
    && scope.devicesWorkspaceTabIds.size === 0
    && scope.firmwarePanelIds.size === 0
    && scope.receiverMenuActionIds.size === 0
    && scope.receiverQuickActionIds.size === 0
    && scope.trackerMenuActionIds.size === 0
    && scope.quickCommandIds.size === 0
    && !scope.hasMetadata
    && scope.i18nCatalogCount === 0
    && scope.cleanups.size === 0
  ) {
    pluginScopes.delete(pluginId);
  }
}

function syncScopeSlots(pluginId: string): void {
  const existing = pluginScopes.get(pluginId);
  const dongleIds = donglePanelsSignal().filter((entry) => entry.pluginId === pluginId).map((entry) => entry.id);
  const trackerIds = trackerPanelsSignal().filter((entry) => entry.pluginId === pluginId).map((entry) => entry.id);
  const settingsIds = settingsPanelsSignal().filter((entry) => entry.pluginId === pluginId).map((entry) => entry.id);
  const navIds = navPagesSignal().filter((entry) => entry.pluginId === pluginId).map((entry) => entry.id);
  const devicesTabIds = devicesWorkspaceTabsSignal().filter((entry) => entry.pluginId === pluginId).map((entry) => entry.id);
  const firmwareIds = firmwarePanelsSignal().filter((entry) => entry.pluginId === pluginId).map((entry) => entry.id);
  const rxActionIds = receiverMenuActionsSignal().filter((entry) => entry.pluginId === pluginId).map((entry) => entry.id);
  const rxQuickActionIds = receiverQuickActionsSignal().filter((entry) => entry.pluginId === pluginId).map((entry) => entry.id);
  const trkActionIds = trackerMenuActionsSignal().filter((entry) => entry.pluginId === pluginId).map((entry) => entry.id);
  const quickCmdIds = quickCommandsSignal().filter((entry) => entry.pluginId === pluginId).map((entry) => entry.id);
  const hasMetadata = pluginMetadataMapSignal().has(pluginId);
  const i18nCount = i18nCatalogsSignal().filter((entry) => entry.pluginId === pluginId).length;
  if (i18nCount === 0 && !activeInstallPreActiveIds?.has(pluginId)) {
    i18nOwnerOrder.delete(pluginId);
  }
  if (
    !existing
    && dongleIds.length === 0
    && trackerIds.length === 0
    && settingsIds.length === 0
    && navIds.length === 0
    && devicesTabIds.length === 0
    && firmwareIds.length === 0
    && rxActionIds.length === 0
    && rxQuickActionIds.length === 0
    && trkActionIds.length === 0
    && quickCmdIds.length === 0
    && !hasMetadata
    && i18nCount === 0
  ) {
    return;
  }
  const scope = existing ?? getOrCreateScope(pluginId);
  scope.donglePanelIds.clear();
  for (const id of dongleIds) scope.donglePanelIds.add(id);
  scope.trackerPanelIds.clear();
  for (const id of trackerIds) scope.trackerPanelIds.add(id);
  scope.settingsPanelIds.clear();
  for (const id of settingsIds) scope.settingsPanelIds.add(id);
  scope.navPageIds.clear();
  for (const id of navIds) scope.navPageIds.add(id);
  scope.devicesWorkspaceTabIds.clear();
  for (const id of devicesTabIds) scope.devicesWorkspaceTabIds.add(id);
  scope.firmwarePanelIds.clear();
  for (const id of firmwareIds) scope.firmwarePanelIds.add(id);
  scope.receiverMenuActionIds.clear();
  for (const id of rxActionIds) scope.receiverMenuActionIds.add(id);
  scope.receiverQuickActionIds.clear();
  for (const id of rxQuickActionIds) scope.receiverQuickActionIds.add(id);
  scope.trackerMenuActionIds.clear();
  for (const id of trkActionIds) scope.trackerMenuActionIds.add(id);
  scope.quickCommandIds.clear();
  for (const id of quickCmdIds) scope.quickCommandIds.add(id);
  scope.hasMetadata = hasMetadata;
  scope.i18nCatalogCount = i18nCount;
  pruneScopeIfEmpty(pluginId);
}

function runCallbacksSafely(callbacks: Iterable<() => void>): void {
  for (const callback of callbacks) {
    try {
      callback();
    } catch {
      // One failing cleanup callback must not leak remaining slots or cleanups.
    }
  }
}

function allSlotLists(): readonly (readonly { readonly id: string; readonly pluginId: string }[])[] {
  return [
    donglePanelsSignal(),
    trackerPanelsSignal(),
    settingsPanelsSignal(),
    navPagesSignal(),
    devicesWorkspaceTabsSignal(),
    firmwarePanelsSignal(),
    receiverMenuActionsSignal(),
    receiverQuickActionsSignal(),
    trackerMenuActionsSignal(),
    quickCommandsSignal(),
  ];
}

function assertIdOwnedBy(id: string, pluginId: string): void {
  for (const list of allSlotLists()) {
    const existing = list.find((entry) => entry.id === id);
    if (existing && existing.pluginId !== pluginId) {
      throw new Error(
        `Plugin registration id "${id}" is already owned by "${existing.pluginId}" (cannot overwrite from "${pluginId}").`,
      );
    }
  }
}

function sortByOrderAndId<T extends { readonly id: string; readonly order?: number }>(list: T[]): T[] {
  list.sort((a, b) => (a.order ?? 100) - (b.order ?? 100) || a.id.localeCompare(b.id));
  return list;
}

function upsertById<T extends { readonly id: string; readonly pluginId: string; readonly order?: number }>(
  list: readonly T[],
  item: T,
): readonly T[] {
  assertIdOwnedBy(item.id, item.pluginId);
  return sortByOrderAndId([...list.filter((entry) => entry.id !== item.id), item]);
}

function safeListExtensions(): readonly ExtensionInfo[] {
  try {
    return activeExtensionsRuntime.list();
  } catch {
    return installedExtensionsSignal();
  }
}

function resolveExtensionStorage(storage?: StorageLike): StorageLike | null {
  if (storage) return storage;
  try {
    if (
      typeof Storage === "object"
      && Storage !== null
      && typeof Storage.getItem === "function"
      && typeof Storage.setItem === "function"
    ) {
      return Storage;
    }
  } catch {
    // Ignore unavailable Storage in isolated environments.
  }
  return null;
}

export async function readPreinstalledExtensionBuildsResult(
  storage?: StorageLike,
): Promise<ExtensionStorageReadResult<Record<string, number>>> {
  const backend = resolveExtensionStorage(storage);
  if (!backend) {
    return { ok: false, error: "Extension storage is unavailable." };
  }
  try {
    const raw = await backend.getItem(PREINSTALLED_EXTENSION_BUILDS_STORAGE_KEY);
    if (raw === null || raw === undefined) {
      return { ok: true, value: {} };
    }
    if (typeof raw !== "string") {
      return { ok: false, error: "Preinstalled extension builds state has an invalid type." };
    }
    const parsed: unknown = JSON.parse(raw);
    if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
      return { ok: false, error: "Preinstalled extension builds state must be a JSON object." };
    }
    const builds: Record<string, number> = {};
    for (const [id, value] of Object.entries(parsed as Record<string, unknown>)) {
      if (
        isOfficialExtensionId(id)
        && typeof value === "number"
        && Number.isInteger(value)
        && value >= 1
      ) {
        builds[id] = value;
      }
    }
    return { ok: true, value: builds };
  } catch (error) {
    return {
      ok: false,
      error: formatActivationError(error) || "Failed to read preinstalled extension builds state.",
    };
  }
}

async function writePreinstalledExtensionBuilds(
  builds: Readonly<Record<string, number>>,
  storage?: StorageLike,
): Promise<ExtensionStorageWriteResult> {
  const backend = resolveExtensionStorage(storage);
  if (!backend) {
    return { ok: false, error: "Extension storage is unavailable." };
  }
  try {
    await backend.setItem(PREINSTALLED_EXTENSION_BUILDS_STORAGE_KEY, JSON.stringify(builds));
    return { ok: true };
  } catch (error) {
    return {
      ok: false,
      error: formatActivationError(error) || "Failed to persist preinstalled extension builds state.",
    };
  }
}

/**
 * Reads persisted explicit-uninstall markers for official `dev.dangovr.dangofbt.*` extensions,
 * distinguishing an absent key (`{ ok: true, value: [] }`) from unreadable or corrupt storage.
 */
export async function readUninstalledOfficialExtensionsResult(
  storage?: StorageLike,
): Promise<ExtensionStorageReadResult<readonly string[]>> {
  const backend = resolveExtensionStorage(storage);
  if (!backend) {
    return { ok: false, error: "Extension storage is unavailable." };
  }
  try {
    const raw = await backend.getItem(UNINSTALLED_OFFICIAL_EXTENSIONS_STORAGE_KEY);
    if (raw === null || raw === undefined) {
      return { ok: true, value: [] };
    }
    if (typeof raw !== "string") {
      return { ok: false, error: "Uninstalled official extensions state has an invalid type." };
    }
    const parsed: unknown = JSON.parse(raw);
    if (!Array.isArray(parsed)) {
      return { ok: false, error: "Uninstalled official extensions state must be a JSON array." };
    }
    const seen = new Set<string>();
    const ids: string[] = [];
    for (const item of parsed) {
      if (typeof item === "string" && isOfficialExtensionId(item) && !seen.has(item)) {
        seen.add(item);
        ids.push(item);
      }
    }
    return { ok: true, value: ids };
  } catch (error) {
    return {
      ok: false,
      error: formatActivationError(error) || "Failed to read uninstalled official extensions state.",
    };
  }
}

/**
 * Returns official `dev.dangovr.dangofbt.*` extension IDs that the user explicitly uninstalled,
 * or `null` when storage is unreadable or corrupt (callers must fail closed).
 */
export async function getUninstalledOfficialExtensions(
  storage?: StorageLike,
): Promise<readonly string[] | null> {
  const result = await readUninstalledOfficialExtensionsResult(storage);
  return result.ok ? result.value : null;
}

/** Records an official `dev.dangovr.dangofbt.*` extension as explicitly uninstalled by the user. */
export async function markOfficialExtensionUninstalled(
  id: string,
  storage?: StorageLike,
): Promise<ExtensionStorageWriteResult> {
  if (!isOfficialExtensionId(id)) return { ok: true };
  const backend = resolveExtensionStorage(storage);
  if (!backend) {
    return { ok: false, error: "Extension storage is unavailable." };
  }
  const current = await readUninstalledOfficialExtensionsResult(backend);
  if (!current.ok) {
    return { ok: false, error: current.error };
  }
  if (current.value.includes(id)) return { ok: true };
  try {
    const next = [...current.value, id].sort();
    await backend.setItem(UNINSTALLED_OFFICIAL_EXTENSIONS_STORAGE_KEY, JSON.stringify(next));
    return { ok: true };
  } catch (error) {
    return {
      ok: false,
      error: formatActivationError(error) || "Failed to persist uninstalled official extension state.",
    };
  }
}

/** Clears the explicit-uninstall marker for an official `dev.dangovr.dangofbt.*` extension (e.g. on manual install). */
export async function clearOfficialExtensionUninstalled(
  id: string,
  storage?: StorageLike,
): Promise<ExtensionStorageWriteResult> {
  if (!isOfficialExtensionId(id)) return { ok: true };
  const backend = resolveExtensionStorage(storage);
  if (!backend) {
    return { ok: false, error: "Extension storage is unavailable." };
  }
  const current = await readUninstalledOfficialExtensionsResult(backend);
  if (!current.ok) {
    return { ok: false, error: current.error };
  }
  if (!current.value.includes(id)) return { ok: true };
  try {
    const next = current.value.filter((entry) => entry !== id);
    await backend.setItem(UNINSTALLED_OFFICIAL_EXTENSIONS_STORAGE_KEY, JSON.stringify(next));
    return { ok: true };
  } catch (error) {
    return {
      ok: false,
      error: formatActivationError(error) || "Failed to clear uninstalled official extension state.",
    };
  }
}

export interface ExtensionUpdateEligibilityDeps {
  readonly waitForHostActivation?: () => Promise<unknown> | void;
  readonly isPendingRemoval?: (id: string) => boolean;
  readonly readDisabledExtensionIds: () => Promise<ReadonlySet<string> | null>;
  readonly readLiveInstalledExtensions: () => readonly { readonly id: string }[];
  readonly seenInstalledExtensionIds?: ReadonlySet<string>;
  readonly officialExtensionIds?: readonly string[];
  readonly storage?: StorageLike;
}

/**
 * Creates the authoritative fail-closed OTA eligibility predicate for extensions.
 * Validates disabled backups and persistent uninstall storage before branching on
 * official (`dev.dangovr.dangofbt.*`) vs. third-party IDs so unreadable or corrupt storage
 * fails closed for every extension.
 */
export function createExtensionUpdateEligibilityCheck(
  deps: ExtensionUpdateEligibilityDeps,
): (id: string) => Promise<boolean> {
  const officialIds = deps.officialExtensionIds ?? OFFICIAL_EXTENSION_IDS;
  return async (id: string): Promise<boolean> => {
    if (deps.waitForHostActivation) {
      try {
        await deps.waitForHostActivation();
      } catch {
        // Host activation failure still leaves live runtime inspection authoritative below.
      }
    }
    if (deps.isPendingRemoval?.(id)) return false;

    let disabled: ReadonlySet<string> | null;
    try {
      disabled = await deps.readDisabledExtensionIds();
    } catch {
      return false;
    }
    if (!disabled || disabled.has(id)) return false;

    const uninstalled = await readUninstalledOfficialExtensionsResult(deps.storage);
    if (!uninstalled.ok) return false;

    if (deps.isPendingRemoval?.(id)) return false;

    let liveInstalled: readonly { readonly id: string }[];
    try {
      liveInstalled = deps.readLiveInstalledExtensions();
    } catch {
      return false;
    }
    const isLiveInstalled = liveInstalled.some((ext) => ext.id === id);

    if (isOfficialExtensionId(id)) {
      if (uninstalled.value.includes(id)) return false;
      if (isLiveInstalled) return true;
      if (deps.seenInstalledExtensionIds?.has(id)) return false;
      return officialIds.includes(id);
    }

    return isLiveInstalled;
  };
}

/** Registers an official `dev.dangovr.dangofbt.*` extension id for Tier A authorization. */
export function registerOfficialPluginId(pluginId: string): () => void {
  if (!isOfficialExtensionId(pluginId)) {
    throw new Error(`Official plugin id must use the "${OFFICIAL_EXTENSION_PREFIX}" prefix (got "${pluginId}").`);
  }
  officialPluginIds.add(pluginId);
  return () => {
    officialPluginIds.delete(pluginId);
  };
}

/** Declares a vendor protocol namespace owned by a Tier B extension. */
export function registerVendorPluginNamespace(pluginId: string, namespace: string): () => void {
  let set = vendorPluginNamespaces.get(pluginId);
  if (!set) {
    set = new Set();
    vendorPluginNamespaces.set(pluginId, set);
  }
  set.add(namespace);
  return () => {
    const existing = vendorPluginNamespaces.get(pluginId);
    if (!existing) return;
    existing.delete(namespace);
    if (existing.size === 0) vendorPluginNamespaces.delete(pluginId);
  };
}

/**
 * Classifies a plugin's capability tier:
 * - `"official"` (Tier A): `dev.dangovr.dangofbt.*` verified active in `Extensions.list()` or registered official id.
 * - `"vendor"` (Tier B): non-official plugin with at least one host-declared vendor namespace.
 * - `"community"` (Tier C): all other / unscoped extensions.
 */
export function classifyPluginTier(pluginId?: string): PluginCapabilityTier {
  if (!pluginId) return "community";
  if (
    isOfficialExtensionId(pluginId)
    && (officialPluginIds.has(pluginId)
      || isRestoredInstallPhase(pluginId)
      || isExtensionActiveInState(
        pluginId,
        safeListExtensions(),
        activationResultsSignal(),
        revokedExtensionIdsSignal(),
      ))
  ) {
    return "official";
  }
  const namespaces = vendorPluginNamespaces.get(pluginId);
  if (namespaces && namespaces.size > 0) {
    return "vendor";
  }
  return "community";
}

function isCustomNamespaceAllowedWithoutPrompt(pluginId: string | undefined, namespace: string): boolean {
  const tier = classifyPluginTier(pluginId);
  if (tier === "official") return true;
  if (tier === "vendor" && pluginId) {
    return vendorPluginNamespaces.get(pluginId)?.has(namespace) === true;
  }
  return false;
}

function describeDestructiveReceiverAction(action: ReceiverAction, pluginId?: string): string | null {
  if (typeof action === "string") {
    if (action === "reboot" || action === "clearAllPairings" || action === "enterDfu") {
      return action;
    }
    return null;
  }
  if ("removePairing" in action) {
    return `removePairing (slot ${action.removePairing.slot})`;
  }
  if ("custom" in action) {
    if (action.custom.lease === "sharedRead") return null;
    if (isCustomNamespaceAllowedWithoutPrompt(pluginId, action.custom.namespace)) return null;
    return `${action.custom.namespace}:${action.custom.command}`;
  }
  return null;
}

function describeDestructiveTrackerAction(action: TrackerAction, pluginId?: string): string | null {
  if (typeof action === "string") {
    if (
      action === "reboot"
      || action === "shutdown"
      || action === "factoryReset"
      || action === "unpair"
      || action === "forget"
      || action === "clearMagnetometerCalibration"
    ) {
      return action;
    }
    return null;
  }
  if ("enterDfu" in action) {
    return `enterDfu (${action.enterDfu.mode})`;
  }
  if ("resetCalibration" in action) {
    return `resetCalibration (${action.resetCalibration.scopes.join(", ")})`;
  }
  if ("custom" in action) {
    if (action.custom.lease === "sharedRead") return null;
    if (isCustomNamespaceAllowedWithoutPrompt(pluginId, action.custom.namespace)) return null;
    return `${action.custom.namespace}:${action.custom.command}`;
  }
  return null;
}

function describeFrozenTarget(target: FrozenTrackerTarget): string {
  if ("wireless" in target) return target.wireless.persistentId;
  if ("directSerial" in target) return target.directSerial.identity;
  return target.wifiUdp.deviceId;
}

function describeFirmwareTarget(target: FirmwareTarget): string {
  if ("tracker" in target) return `tracker ${describeFrozenTarget(target.tracker)}`;
  if ("receiver" in target) return `receiver ${target.receiver.serial}`;
  return `bootloader ${target.bootloaderVolume.volumeIdentity}`;
}

async function confirmPluginDeviceAction(
  request: PluginDeviceConfirmRequest,
  t: EngineStore["t"],
): Promise<boolean> {
  if (deviceActionConfirmHandler) {
    return deviceActionConfirmHandler(request);
  }
  const actor = request.pluginId ?? t("settings-plugins-device_action-unknown_actor");
  const baseDescription = t("settings-plugins-device_action-confirm_description", {
    actor,
    action: request.actionLabel,
    target: request.targetLabel,
  });
  const description = request.reason
    ? `${baseDescription}\n\n${request.reason}`
    : baseDescription;
  const choice = await AlertDialog.show({
    title: t("settings-plugins-device_action-confirm_title", { action: request.actionLabel }),
    description,
    actions: [
      { id: "cancel", label: t("settings-profiles-cancel"), role: "cancel" },
      { id: "confirm", label: t("settings-plugins-device_action-confirm_allow"), role: "destructive" },
    ],
    closeOnEscape: true,
  });
  return choice.action === "confirm";
}

async function enforceDeviceActionGuard(
  destructiveLabel: string | null,
  targetLabel: string,
  opts: PluginDeviceCallOptions | undefined,
  t: EngineStore["t"],
): Promise<void> {
  if (destructiveLabel === null) return;
  const tier = classifyPluginTier(opts?.pluginId);
  if (tier === "official") return;
  const approved = await confirmPluginDeviceAction(
    {
      pluginId: opts?.pluginId,
      tier,
      actionLabel: destructiveLabel,
      targetLabel,
      reason: opts?.reason,
    },
    t,
  );
  if (!approved) {
    throw new Error("Device action cancelled by user");
  }
}

/** Projects only the public SDK fields of a tracker summary, cached per source row reference. */
function projectTrackerSummary(
  cache: WeakMap<TrackerSummary, PluginTrackerSummary>,
  row: TrackerSummary,
): PluginTrackerSummary {
  const cached = cache.get(row);
  if (cached) return cached;
  const projected: PluginTrackerSummary = {
    key: { slot: row.key.slot, generation: row.key.generation },
    assignedBone: row.assignedBone,
    status: row.status,
    tps: row.tps,
    batteryPct: row.batteryPct,
    batteryVolts: row.batteryVolts,
    tempC: row.tempC,
    rssiDbm: row.rssiDbm,
    pingMs: row.pingMs,
    dongleId: row.dongleId,
  };
  cache.set(row, projected);
  return projected;
}

/** Projects only the public SDK fields of a receiver summary, cached per source list reference. */
function projectDongleSummaries(
  cache: WeakMap<readonly DongleSummary[], readonly PluginDongleSummary[]>,
  list: readonly DongleSummary[],
): readonly PluginDongleSummary[] {
  const cached = cache.get(list);
  if (cached) return cached;
  const projected: readonly PluginDongleSummary[] = list.map((row) => ({
    id: row.id,
    connected: row.connected,
    pairedCount: row.pairedCount,
  }));
  cache.set(list, projected);
  return projected;
}

/**
 * Wraps the internal `EngineStore` in the read-only `PluginHostStore` facade
 * declared by `sdk/dango-plugin-api.d.ts`, omitting internal mutators and
 * unexposed row fields.
 */
export function createPluginHostStore(store: EngineStore): PluginHostStore {
  const trackerCache = new WeakMap<TrackerSummary, PluginTrackerSummary>();
  const dongleCache = new WeakMap<readonly DongleSummary[], readonly PluginDongleSummary[]>();
  return {
    locale: () => {
      recordFailedPreActiveOwners();
      return store.locale();
    },
    themeId: () => {
      recordFailedPreActiveOwners();
      return store.themeId();
    },
    t: (key: string, args?: PluginFluentArgs) => {
      recordFailedPreActiveOwners();
      return store.t(key, args);
    },
    dongles: () => {
      recordFailedPreActiveOwners();
      return projectDongleSummaries(dongleCache, store.dongles());
    },
    trackerKeys: () => {
      recordFailedPreActiveOwners();
      return store.trackerKeys();
    },
    tracker: (key: PluginTrackerKey | PluginTrackerKeyId) => {
      recordFailedPreActiveOwners();
      const row = store.tracker(key);
      return row ? projectTrackerSummary(trackerCache, row) : undefined;
    },
    trackingPaused: () => {
      recordFailedPreActiveOwners();
      return store.trackingPaused();
    },
  };
}

const LOCALE_SCRIPT_REGION_ALIASES: Readonly<Record<string, readonly string[]>> = {
  "zh-cn": ["zh-hans"],
  "zh-sg": ["zh-hans"],
  "zh-my": ["zh-hans"],
  "zh-tw": ["zh-hant"],
  "zh-hk": ["zh-hant"],
  "zh-mo": ["zh-hant"],
  nb: ["nb-no"],
  no: ["nb-no", "nb"],
  pt: ["pt-br"],
  es: ["es-es", "es-419"],
  sv: ["sv-se"],
  hr: ["hr-hr"],
};

function normalizeLocaleTag(locale: string): string {
  return locale.trim().replace(/_/g, "-").toLowerCase();
}

function primaryLanguageSubtag(normalizedLocale: string): string {
  const dash = normalizedLocale.indexOf("-");
  return dash === -1 ? normalizedLocale : normalizedLocale.slice(0, dash);
}

function isPrivateUseSubtag(normalizedLocale: string): boolean {
  return normalizedLocale.includes("-x-") || normalizedLocale.startsWith("x-");
}

function compareLocaleSiblings(a: string, b: string): number {
  const aPriv = isPrivateUseSubtag(a);
  const bPriv = isPrivateUseSubtag(b);
  if (aPriv !== bPriv) return aPriv ? 1 : -1;
  return a < b ? -1 : a > b ? 1 : 0;
}

function isNonEmptyString(value: unknown): value is string {
  return typeof value === "string" && value.trim().length > 0;
}

function isPlainRecord(value: unknown): value is Readonly<Record<string, unknown>> {
  if (typeof value !== "object" || value === null || Array.isArray(value)) return false;
  const proto = Object.getPrototypeOf(value);
  return proto === Object.prototype || proto === null;
}

function resolveLocaleFromNormalizedMap(
  entries: ReadonlyMap<string, string>,
  locale: string,
): string | undefined {
  if (entries.size === 0) return undefined;
  const normalized = normalizeLocaleTag(locale);

  if (normalized) {
    // 1. Exact normalized locale tag.
    const exact = entries.get(normalized);
    if (exact !== undefined) return exact;

    // 2. Regional/script alias normalization.
    const directAliases = LOCALE_SCRIPT_REGION_ALIASES[normalized];
    if (directAliases) {
      for (const alias of directAliases) {
        const hit = entries.get(alias);
        if (hit !== undefined) return hit;
      }
    }

    // 3. BCP-47 parent prefixes (e.g. zh-hans-cn -> zh-hans -> zh, es-419 -> es, en-us -> en),
    //    then aliases for parent prefixes (e.g. no-no -> no -> nb-no).
    const parts = normalized.split("-").filter(Boolean);
    for (let len = parts.length - 1; len >= 1; len--) {
      const parent = parts.slice(0, len).join("-");
      const hit = entries.get(parent);
      if (hit !== undefined) return hit;
    }
    for (let len = parts.length - 1; len >= 1; len--) {
      const parent = parts.slice(0, len).join("-");
      const parentAliases = LOCALE_SCRIPT_REGION_ALIASES[parent];
      if (parentAliases) {
        for (const alias of parentAliases) {
          const hit = entries.get(alias);
          if (hit !== undefined) return hit;
        }
      }
    }

    // 4. Same primary-language sibling available in the map/catalog (deterministic order).
    const primary = primaryLanguageSubtag(normalized);
    if (primary) {
      const siblings: string[] = [];
      for (const tag of entries.keys()) {
        if (primaryLanguageSubtag(tag) === primary) {
          siblings.push(tag);
        }
      }
      if (siblings.length > 0) {
        siblings.sort(compareLocaleSiblings);
        return entries.get(siblings[0]!);
      }
    }
  }

  // 5. English fallback (`en`, or `en-*` sibling if only regional English exists).
  const enExact = entries.get("en");
  if (enExact !== undefined) return enExact;
  const enSiblings: string[] = [];
  for (const tag of entries.keys()) {
    if (primaryLanguageSubtag(tag) === "en") {
      enSiblings.push(tag);
    }
  }
  if (enSiblings.length > 0) {
    enSiblings.sort(compareLocaleSiblings);
    return entries.get(enSiblings[0]!);
  }

  // 6. First available non-empty locale in the map/catalog.
  for (const value of entries.values()) {
    return value;
  }
  return undefined;
}

function interpolatePluginMessage(template: string, args?: PluginFluentArgs): string {
  if (!args) return template;
  return template.replace(/\{\s*\$([A-Za-z0-9_-]+)\s*\}/g, (match, name: string) => {
    if (Object.prototype.hasOwnProperty.call(args, name)) {
      return String(args[name]);
    }
    return match;
  });
}

/**
 * Picks the best localized string from an inline `localeTag -> template` map for `locale`
 * using the full BCP-47 / alias / parent / sibling / English / available-locale fallback chain,
 * interpolating `{ $var }` placeholders when `args` is provided.
 */
export function pickPluginLocalizedText(
  localized: Readonly<Record<string, string>>,
  locale: string,
  args?: PluginFluentArgs,
): string | undefined {
  if (!isPlainRecord(localized)) return undefined;
  const entries = new Map<string, string>();
  for (const [rawTag, rawValue] of Object.entries(localized)) {
    if (FORBIDDEN_RECORD_KEYS.has(rawTag)) continue;
    const tag = normalizeLocaleTag(rawTag);
    if (!tag || !isNonEmptyString(rawValue)) continue;
    if (!entries.has(tag)) {
      entries.set(tag, rawValue);
    }
  }
  const template = resolveLocaleFromNormalizedMap(entries, locale);
  return template !== undefined ? interpolatePluginMessage(template, args) : undefined;
}

/** Resolves a `PluginLocalizedText` field (string, reactive getter, or locale map) for `locale`. */
export function resolvePluginMetadataText(
  value: PluginLocalizedText | undefined,
  locale: string,
): string | undefined {
  if (value === undefined || value === null) return undefined;
  if (typeof value === "function") {
    try {
      const raw = value();
      if (typeof raw !== "string") return undefined;
      const trimmed = raw.trim();
      return trimmed.length > 0 ? trimmed : undefined;
    } catch {
      return undefined;
    }
  }
  if (typeof value === "string") {
    const trimmed = value.trim();
    return trimmed.length > 0 ? trimmed : undefined;
  }
  if (isPlainRecord(value)) {
    const resolved = pickPluginLocalizedText(value as Readonly<Record<string, string>>, locale);
    if (resolved === undefined) return undefined;
    const trimmed = resolved.trim();
    return trimmed.length > 0 ? trimmed : undefined;
  }
  return undefined;
}

function resolveMetadataCacheStorage(storage?: StorageLike): StorageLike | null {
  if (storage) return storage;
  if (testMetadataCacheStorage) return testMetadataCacheStorage;
  const hostStorage = resolveExtensionStorage();
  if (hostStorage) return hostStorage;
  try {
    const ls = (globalThis as { localStorage?: StorageLike }).localStorage;
    if (ls && typeof ls.getItem === "function" && typeof ls.setItem === "function") {
      return ls;
    }
  } catch {
    // Ignore unavailable localStorage.
  }
  return null;
}

function sanitizeCachedLocalizedText(value: unknown): CachedPluginLocalizedText | undefined {
  if (typeof value === "string") {
    const trimmed = value.trim().slice(0, MAX_PLUGIN_METADATA_TEXT_LEN).trim();
    return trimmed.length > 0 ? trimmed : undefined;
  }
  if (isPlainRecord(value)) {
    const out: Record<string, string> = {};
    let count = 0;
    for (const [rawKey, rawVal] of Object.entries(value)) {
      if (count >= MAX_PLUGIN_METADATA_LOCALES) break;
      if (FORBIDDEN_RECORD_KEYS.has(rawKey)) continue;
      const key = rawKey.trim();
      if (!key || key.length > MAX_PLUGIN_METADATA_LOCALE_KEY_LEN) continue;
      if (typeof rawVal !== "string") continue;
      const trimmed = rawVal.trim().slice(0, MAX_PLUGIN_METADATA_TEXT_LEN).trim();
      if (!trimmed) continue;
      out[key] = trimmed;
      count += 1;
    }
    return count > 0 ? Object.freeze(out) : undefined;
  }
  return undefined;
}

function sanitizeCachedMetadataEntry(raw: unknown): CachedPluginMetadataEntry | undefined {
  if (!isPlainRecord(raw)) return undefined;
  const name = sanitizeCachedLocalizedText(raw.name);
  const description = sanitizeCachedLocalizedText(raw.description);
  if (name === undefined && description === undefined) return undefined;
  return Object.freeze<CachedPluginMetadataEntry>({
    ...(name !== undefined ? { name } : {}),
    ...(description !== undefined ? { description } : {}),
  });
}

function cachedLocalizedTextEqual(
  a: CachedPluginLocalizedText | undefined,
  b: CachedPluginLocalizedText | undefined,
): boolean {
  if (a === b) return true;
  if (typeof a !== typeof b || a === undefined || b === undefined) return false;
  if (typeof a === "string" || typeof b === "string") return a === b;
  const keysA = Object.keys(a);
  const keysB = Object.keys(b);
  if (keysA.length !== keysB.length) return false;
  for (const key of keysA) {
    if (a[key] !== b[key]) return false;
  }
  return true;
}

function cachedMetadataEntryEqual(
  a: CachedPluginMetadataEntry | undefined,
  b: CachedPluginMetadataEntry | undefined,
): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return (
    cachedLocalizedTextEqual(a.name, b.name)
    && cachedLocalizedTextEqual(a.description, b.description)
  );
}

function captureMetadataFieldForCache(
  value: PluginLocalizedText | undefined,
  existing: CachedPluginLocalizedText | undefined,
  activeLocale: string,
): CachedPluginLocalizedText | undefined {
  if (value === undefined) return undefined;
  if (typeof value === "string" || isPlainRecord(value)) {
    return sanitizeCachedLocalizedText(value);
  }
  if (typeof value === "function") {
    const resolved = untracked(() => resolvePluginMetadataText(value, activeLocale));
    if (!resolved) return undefined;
    const trimmed = resolved.slice(0, MAX_PLUGIN_METADATA_TEXT_LEN).trim();
    if (!trimmed) return undefined;
    const localeKey = activeLocale.trim();
    if (existing !== undefined && isPlainRecord(existing)) {
      if (!localeKey || localeKey.length > MAX_PLUGIN_METADATA_LOCALE_KEY_LEN) {
        return existing;
      }
      return sanitizeCachedLocalizedText({ ...existing, [localeKey]: trimmed });
    }
    if (localeKey && localeKey.length <= MAX_PLUGIN_METADATA_LOCALE_KEY_LEN) {
      return Object.freeze({ [localeKey]: trimmed });
    }
    return trimmed;
  }
  return undefined;
}

function buildCachedMetadataFromRegistration(
  meta: PluginMetadata,
  existing: CachedPluginMetadataEntry | undefined,
): CachedPluginMetadataEntry | undefined {
  const activeLocale = untracked(() => activeHostContext?.store.locale() ?? "");
  const name = captureMetadataFieldForCache(meta.name, existing?.name, activeLocale);
  const description = captureMetadataFieldForCache(
    meta.description,
    existing?.description,
    activeLocale,
  );
  if (name === undefined && description === undefined) return undefined;
  return Object.freeze<CachedPluginMetadataEntry>({
    ...(name !== undefined ? { name } : {}),
    ...(description !== undefined ? { description } : {}),
  });
}

function serializeCachedMetadataMap(
  map: ReadonlyMap<string, CachedPluginMetadataEntry>,
): Record<string, CachedPluginMetadataEntry> {
  const payload: Record<string, CachedPluginMetadataEntry> = {};
  let count = 0;
  for (const [id, entry] of map.entries()) {
    if (count >= MAX_CACHED_PLUGIN_METADATA_ENTRIES) break;
    if (!id || FORBIDDEN_RECORD_KEYS.has(id)) continue;
    payload[id] = entry;
    count += 1;
  }
  return payload;
}

function mergeGetterMetadataFieldForLocale(
  getter: () => string,
  existing: CachedPluginLocalizedText | undefined,
  locale: string,
): CachedPluginLocalizedText | undefined {
  const resolved = untracked(() => resolvePluginMetadataText(getter, locale));
  if (!resolved) return existing;
  const trimmed = resolved.slice(0, MAX_PLUGIN_METADATA_TEXT_LEN).trim();
  if (!trimmed) return existing;
  const localeKey = locale.trim();
  if (existing !== undefined && isPlainRecord(existing)) {
    if (!localeKey || localeKey.length > MAX_PLUGIN_METADATA_LOCALE_KEY_LEN) {
      return existing;
    }
    const existingKeys = Object.keys(existing);
    if (existingKeys.length >= MAX_PLUGIN_METADATA_LOCALES && !Object.prototype.hasOwnProperty.call(existing, localeKey)) {
      const merged: Record<string, string> = { [localeKey]: trimmed };
      for (const [key, val] of Object.entries(existing)) {
        if (key !== localeKey) merged[key] = val;
      }
      return sanitizeCachedLocalizedText(merged) ?? existing;
    }
    return sanitizeCachedLocalizedText({ ...existing, [localeKey]: trimmed }) ?? existing;
  }
  if (localeKey && localeKey.length <= MAX_PLUGIN_METADATA_LOCALE_KEY_LEN) {
    return Object.freeze({ [localeKey]: trimmed });
  }
  return trimmed;
}

function resetPluginMetadataCacheState(): void {
  metadataCacheGeneration += 1;
  metadataCacheHydrated = false;
  metadataCacheHydrationFailed = false;
  metadataCachePersistDirty = false;
  metadataCacheHydrationPromise = null;
  metadataCacheWriteQueue = Promise.resolve();
  metadataCacheMutatedIds.clear();
  preservingMetadataCacheCounts.clear();
  cachedPluginMetadataSignal.set(new Map());
}

async function hydratePluginMetadataCacheInternal(
  storage?: StorageLike,
  fromPersist = false,
): Promise<ReadonlyMap<string, CachedPluginMetadataEntry>> {
  if (!storage) {
    if (metadataCacheHydrated) return untracked(() => cachedPluginMetadataSignal());
    if (metadataCacheHydrationPromise) return metadataCacheHydrationPromise;
  }

  const gen = metadataCacheGeneration;
  let settled = false;
  let run: Promise<ReadonlyMap<string, CachedPluginMetadataEntry>> | null = null;
  const task = (async (): Promise<ReadonlyMap<string, CachedPluginMetadataEntry>> => {
    const backend = resolveMetadataCacheStorage(storage);
    if (!backend) {
      if (gen === metadataCacheGeneration) {
        metadataCacheHydrated = true;
        metadataCacheHydrationFailed = false;
      }
      settled = true;
      return untracked(() => cachedPluginMetadataSignal());
    }
    try {
      let raw: string | null;
      try {
        raw = await backend.getItem(PLUGIN_METADATA_CACHE_STORAGE_KEY);
      } catch {
        // Storage read failed transiently; keep hydration pending so writes don't clobber existing data.
        if (gen === metadataCacheGeneration) {
          metadataCacheHydrationFailed = true;
        }
        return untracked(() => cachedPluginMetadataSignal());
      }
      if (gen !== metadataCacheGeneration) {
        return untracked(() => cachedPluginMetadataSignal());
      }
      if (typeof raw === "string" && raw.trim().length > 0) {
        try {
          const parsed: unknown = JSON.parse(raw);
          if (isPlainRecord(parsed)) {
            const loaded = new Map<string, CachedPluginMetadataEntry>();
            let count = 0;
            for (const [rawId, rawEntry] of Object.entries(parsed)) {
              if (count >= MAX_CACHED_PLUGIN_METADATA_ENTRIES) break;
              if (FORBIDDEN_RECORD_KEYS.has(rawId)) continue;
              const id = rawId.trim();
              if (!id || id !== rawId) continue;
              const sanitized = sanitizeCachedMetadataEntry(rawEntry);
              if (!sanitized) continue;
              loaded.set(id, sanitized);
              count += 1;
            }
            if (loaded.size > 0) {
              cachedPluginMetadataSignal.update((current) => {
                let changed = false;
                const next = new Map(current);
                for (const [id, entry] of loaded.entries()) {
                  if (metadataCacheMutatedIds.has(id)) continue;
                  if (!cachedMetadataEntryEqual(next.get(id), entry)) {
                    next.set(id, entry);
                    changed = true;
                  }
                }
                return changed ? next : current;
              });
            }
          }
        } catch {
          // Storage read succeeded, but the stored JSON is malformed; allow writes to repair it.
        }
      }
      if (gen === metadataCacheGeneration) {
        metadataCacheHydrated = true;
        metadataCacheHydrationFailed = false;
        if (!fromPersist && metadataCachePersistDirty) {
          metadataCachePersistDirty = false;
          void enqueuePluginMetadataCachePersist(storage);
        }
      }
    } finally {
      settled = true;
      if (gen === metadataCacheGeneration && run !== null && metadataCacheHydrationPromise === run) {
        metadataCacheHydrationPromise = null;
      }
    }
    return untracked(() => cachedPluginMetadataSignal());
  })();
  run = task;

  if (!storage && !settled) {
    metadataCacheHydrationPromise = task;
  }
  return task;
}

/**
 * Hydrates the reactive disabled-extension metadata cache from host storage.
 * Safe to call repeatedly; concurrent in-memory updates take precedence over stale storage entries.
 */
export function hydratePluginMetadataCache(
  storage?: StorageLike,
): Promise<ReadonlyMap<string, CachedPluginMetadataEntry>> {
  return hydratePluginMetadataCacheInternal(storage, false);
}

function enqueuePluginMetadataCachePersist(storage?: StorageLike): Promise<void> {
  const gen = metadataCacheGeneration;
  const write = metadataCacheWriteQueue.then(async () => {
    if (gen !== metadataCacheGeneration) return;
    const backend = resolveMetadataCacheStorage(storage);
    if (!backend) return;
    if (!metadataCacheHydrated) {
      await hydratePluginMetadataCacheInternal(storage, true).catch(() => {});
    }
    if (gen !== metadataCacheGeneration) return;
    if (!metadataCacheHydrated) {
      metadataCachePersistDirty = true;
      return;
    }
    try {
      const snapshot = untracked(() => cachedPluginMetadataSignal());
      const payload = serializeCachedMetadataMap(snapshot);
      await backend.setItem(PLUGIN_METADATA_CACHE_STORAGE_KEY, JSON.stringify(payload));
      if (gen === metadataCacheGeneration) {
        metadataCachePersistDirty = false;
      }
    } catch {
      if (gen === metadataCacheGeneration) {
        metadataCachePersistDirty = true;
      }
      // Ignore storage persistence failures; in-memory cache remains reactive.
    }
  });
  metadataCacheWriteQueue = write.then(
    () => {},
    () => {},
  );
  return write;
}

/**
 * Evaluates getter-based live plugin metadata in `locale` while the plugin and its i18n
 * catalogs are still active, merging non-empty results into the persisted cache before disable.
 */
export function snapshotPluginMetadataBeforeDisable(
  pluginId: string,
  locale: string,
): void {
  if (!pluginId) return;
  const live = untracked(() => pluginMetadataMapSignal().get(pluginId));
  if (!live) return;
  const hasNameGetter = typeof live.name === "function";
  const hasDescGetter = typeof live.description === "function";
  if (!hasNameGetter && !hasDescGetter) return;

  const currentMap = untracked(() => cachedPluginMetadataSignal());
  const prev = currentMap.get(pluginId);
  const name = hasNameGetter
    ? mergeGetterMetadataFieldForLocale(live.name as () => string, prev?.name, locale)
    : prev?.name ?? sanitizeCachedLocalizedText(live.name);
  const description = hasDescGetter
    ? mergeGetterMetadataFieldForLocale(live.description as () => string, prev?.description, locale)
    : prev?.description ?? sanitizeCachedLocalizedText(live.description);
  if (name === undefined && description === undefined) return;

  const next = Object.freeze<CachedPluginMetadataEntry>({
    ...(name !== undefined ? { name } : {}),
    ...(description !== undefined ? { description } : {}),
  });
  activeInstallTouchedMetadataIds?.add(pluginId);
  metadataCacheMutatedIds.add(pluginId);
  if (cachedMetadataEntryEqual(prev, next)) return;

  cachedPluginMetadataSignal.update((map) => {
    const updated = new Map(map);
    updated.delete(pluginId);
    updated.set(pluginId, next);
    while (updated.size > MAX_CACHED_PLUGIN_METADATA_ENTRIES) {
      const oldestKey = updated.keys().next().value;
      if (oldestKey === undefined) break;
      updated.delete(oldestKey);
    }
    return updated;
  });
  void enqueuePluginMetadataCachePersist();
}

function updateCachedPluginMetadataForRegistration(meta: PluginMetadata): void {
  const currentMap = untracked(() => cachedPluginMetadataSignal());
  const prev = currentMap.get(meta.pluginId);
  const next = buildCachedMetadataFromRegistration(meta, prev);
  metadataCacheMutatedIds.add(meta.pluginId);
  if (cachedMetadataEntryEqual(prev, next)) return;

  cachedPluginMetadataSignal.update((map) => {
    const updated = new Map(map);
    if (next) {
      updated.delete(meta.pluginId);
      updated.set(meta.pluginId, next);
      while (updated.size > MAX_CACHED_PLUGIN_METADATA_ENTRIES) {
        const oldestKey = updated.keys().next().value;
        if (oldestKey === undefined) break;
        updated.delete(oldestKey);
      }
    } else {
      updated.delete(meta.pluginId);
    }
    return updated;
  });
  void enqueuePluginMetadataCachePersist();
}

/** Deletes a plugin's entry from the persisted disabled-extension metadata cache (e.g. on uninstall). */
export async function deleteCachedPluginMetadata(
  pluginId: string,
  storage?: StorageLike,
): Promise<void> {
  if (!pluginId) return;
  activeInstallTouchedMetadataIds?.add(pluginId);
  metadataCacheMutatedIds.add(pluginId);
  cachedPluginMetadataSignal.update((map) => {
    if (!map.has(pluginId)) return map;
    const next = new Map(map);
    next.delete(pluginId);
    return next;
  });
  await enqueuePluginMetadataCachePersist(storage);
}

/** Waits for any queued persisted metadata cache writes to settle. */
export function flushPluginMetadataCacheWrites(): Promise<void> {
  return metadataCacheWriteQueue;
}

/**
 * Marks `pluginId` as undergoing a disable transition so nested `uninstallHostExtension`
 * calls preserve its cached localized metadata for display while disabled.
 */
export async function withPreservedPluginMetadataCache<T>(
  pluginId: string,
  run: () => Promise<T>,
): Promise<T> {
  const prev = preservingMetadataCacheCounts.get(pluginId) ?? 0;
  preservingMetadataCacheCounts.set(pluginId, prev + 1);
  try {
    return await run();
  } finally {
    const next = (preservingMetadataCacheCounts.get(pluginId) ?? 1) - 1;
    if (next <= 0) {
      preservingMetadataCacheCounts.delete(pluginId);
    } else {
      preservingMetadataCacheCounts.set(pluginId, next);
    }
  }
}

/** Registers per-locale message catalogs owned by `pluginId` under its activation scope. */
export function registerPluginI18nCatalog(
  pluginId: string,
  bundles: PluginI18nCatalog,
): () => void {
  recordFailedPreActiveOwners();
  const normalized = new Map<string, Map<string, string>>();
  for (const [localeTag, entries] of Object.entries(bundles)) {
    const key = normalizeLocaleTag(localeTag);
    if (!key || !entries) continue;
    let map = normalized.get(key);
    if (!map) {
      map = new Map<string, string>();
      normalized.set(key, map);
    }
    for (const [msgKey, value] of Object.entries(entries)) {
      if (isNonEmptyString(value)) map.set(msgKey, value);
    }
  }
  let ownerOrder = i18nOwnerOrder.get(pluginId);
  if (ownerOrder === undefined) {
    ownerOrder = ++i18nOwnerSeq;
    i18nOwnerOrder.set(pluginId, ownerOrder);
  }
  const meta = nextRegistrationMeta(pluginId);
  const stored: RegisteredI18nCatalog = {
    pluginId,
    ownerOrder,
    seq: meta.seq,
    bundles: normalized,
  };
  registrationMeta.set(stored, meta);
  i18nCatalogsSignal.update((list) =>
    [...list, stored].sort((a, b) => a.ownerOrder - b.ownerOrder || a.seq - b.seq),
  );
  syncScopeSlots(pluginId);
  return () => {
    i18nCatalogsSignal.update((list) => list.filter((entry) => entry !== stored));
    syncScopeSlots(pluginId);
  };
}

function translateFromPluginCatalogs(
  locale: string,
  key: string,
  args?: PluginFluentArgs,
): string | undefined {
  const catalogs = i18nCatalogsSignal();
  if (catalogs.length === 0) return undefined;
  const byLocale = new Map<string, string>();
  for (let i = catalogs.length - 1; i >= 0; i--) {
    const bundles = catalogs[i]!.bundles;
    for (const [tag, messages] of bundles.entries()) {
      if (byLocale.has(tag)) continue;
      const template = messages.get(key);
      if (isNonEmptyString(template)) {
        byLocale.set(tag, template);
      }
    }
  }
  if (byLocale.size === 0) return undefined;
  const template = resolveLocaleFromNormalizedMap(byLocale, locale);
  return template !== undefined ? interpolatePluginMessage(template, args) : undefined;
}

/** Builds the `host.i18n` facade resolving registered plugin catalogs before host Fluent strings. */
export function createPluginHostI18n(store: EngineStore): PluginHostI18n {
  return Object.freeze<PluginHostI18n>({
    locale: () => {
      recordFailedPreActiveOwners();
      return store.locale();
    },
    t: (key: string, args?: PluginFluentArgs) => {
      recordFailedPreActiveOwners();
      const fromCatalog = translateFromPluginCatalogs(store.locale(), key, args);
      if (fromCatalog !== undefined) return fromCatalog;
      return store.t(key, args);
    },
    pick: (localized: Readonly<Record<string, string>>, args?: PluginFluentArgs) => {
      recordFailedPreActiveOwners();
      return pickPluginLocalizedText(localized, store.locale(), args) ?? "";
    },
    registerCatalog: registerPluginI18nCatalog,
  });
}

/** Builds the frozen `host.platform` capabilities snapshot exposed to extensions. */
export function createPluginHostPlatform(
  capabilities: PlatformCapabilities = getPlatformCapabilities(),
): PluginHostPlatform {
  return Object.freeze<PluginHostPlatform>({
    os: capabilities.os,
    isMobile: capabilities.isMobile,
    desktopFileDialogs: capabilities.desktopFileDialogs,
    desktopSerialAndFlash: capabilities.desktopSerialAndFlash,
    developerRawTools: capabilities.developerRawTools,
  });
}

function resolveDefaultTrackerDisplayName(store: EngineStore, persistentId: string): string {
  for (const key of store.trackerKeys()) {
    const row = store.tracker(key);
    if (row && persistentTrackerId(row) === persistentId) {
      return defaultTrackerName(row);
    }
  }
  return persistentId;
}

/** Returns whether a tracker status represents a live connected (non-offline, non-timed-out) tracker. */
export function isConnectedTrackerStatus(status: TrackerSummary["status"]): boolean {
  if (status.kind === "Active") return status.status !== "TimedOut";
  return status.kind === "Occluded" || status.kind === "Busy";
}

function resolveDefaultTrackerKey(store: EngineStore, persistentId: string): PluginTrackerKeyId | null {
  for (const key of store.trackerKeys()) {
    const row = store.tracker(key);
    if (row && persistentTrackerId(row) === persistentId && isConnectedTrackerStatus(row.status)) {
      return trackerKeyId(row.key);
    }
  }
  return null;
}

function findTrackerSummaryFor(
  store: EngineStore,
  persistentId: string,
  rx?: ReceiverManagementSnapshot,
): TrackerSummary | undefined {
  let fallback: TrackerSummary | undefined;
  for (const key of store.trackerKeys()) {
    const row = store.tracker(key);
    if (!row || persistentTrackerId(row) !== persistentId) continue;
    if (rx && row.dongleId != null && !receiverMatchesDongleId(rx, row.dongleId)) {
      continue;
    }
    if (row.status.kind === "Active" && row.status.status === "Ok") {
      return row;
    }
    fallback ??= row;
  }
  return fallback;
}

function projectTrackerOverviewSummary(
  cache: WeakMap<TrackerSummary, PluginTrackerOverviewSummary>,
  persistentId: string,
  row: TrackerSummary,
): PluginTrackerOverviewSummary {
  const cached = cache.get(row);
  if (cached && cached.persistentId === persistentId) return cached;
  const hw = row.identity.kind === "Persistent" ? row.identity.hardwareId : null;
  const wirelessAddr: RadioAddress | null =
    hw && hw.kind === "HidRadio"
      ? (Object.freeze([...hw.wirelessAddr]) as unknown as RadioAddress)
      : null;
  const projected = Object.freeze<PluginTrackerOverviewSummary>({
    persistentId,
    key: Object.freeze({ slot: row.key.slot, generation: row.key.generation }),
    dongleId: row.dongleId ?? null,
    status: cloneAndFreeze(row.status),
    batteryPct: row.batteryPct ?? null,
    rssiDbm: row.rssiDbm ?? null,
    wirelessAddr,
  });
  cache.set(row, projected);
  return projected;
}

/** Builds the lease-protected `host.devices` facade with tier-gated confirmation checks. */
export function createPluginHostDevices(
  store: EngineStore,
  options?: PluginHostDevicesOptions,
): PluginHostDevices {
  const snapshotCache = new WeakMap<object, unknown>();
  const calibrationCache = new WeakMap<object, unknown>();
  const metadataCache = new WeakMap<object, unknown>();
  const trackerOverviewCache = new WeakMap<TrackerSummary, PluginTrackerOverviewSummary>();
  const firmwareCandidatesCache = new WeakMap<object, unknown>();
  const firmwareJobsCache = new WeakMap<object, unknown>();
  const stagedFirmwareRefs = new Set<string>();
  const requireController = () => {
    const ctrl = store.deviceMgmt;
    if (!ctrl) {
      throw new Error("Device management is unavailable in this session.");
    }
    return ctrl;
  };

  const calibration: PluginHostCalibration = Object.freeze({
    active: (): CalibrationSessionSnapshot | null => {
      recordFailedPreActiveOwners();
      return cachedCloneAndFreeze(calibrationCache, store.deviceMgmt?.activeCalibration() ?? null);
    },
    start: async (target: FrozenTrackerTarget, kind: SensorCalibrationKind) => {
      recordFailedPreActiveOwners();
      const ctrl = requireController();
      const frozenTarget = cloneAndFreeze(target);
      const frozenKind = cloneAndFreeze(kind);
      const started = await ctrl.startCalibration(frozenTarget, frozenKind);
      const accepted = started === ctrl.activeCalibration();
      const frozen = cloneAndFreeze(started);
      if (accepted) {
        options?.onCalibrationPoseSnapshot?.(frozen);
      }
      return frozen;
    },
    poll: async (sessionId: number) => {
      recordFailedPreActiveOwners();
      const ctrl = requireController();
      const polled = await ctrl.pollCalibration(sessionId);
      const accepted = polled === ctrl.activeCalibration();
      const frozen = cloneAndFreeze(polled);
      if (accepted) {
        options?.onCalibrationPoseSnapshot?.(frozen);
      }
      return frozen;
    },
    stopObservation: async (sessionId: number) => {
      recordFailedPreActiveOwners();
      return cloneAndFreeze(await requireController().stopCalibrationObservation(sessionId));
    },
  });

  const firmware: PluginHostFirmware | undefined = store.deviceMgmt
    ? Object.freeze<PluginHostFirmware>({
        candidates: () => {
          recordFailedPreActiveOwners();
          return cachedCloneAndFreeze(
            firmwareCandidatesCache,
            store.deviceMgmt?.firmwareCandidates() ?? [],
          );
        },
        jobs: () => {
          recordFailedPreActiveOwners();
          return cachedCloneAndFreeze(firmwareJobsCache, store.deviceMgmt?.firmwareJobs() ?? []);
        },
        jobsStale: () => {
          recordFailedPreActiveOwners();
          return store.deviceMgmt?.firmwareJobsStale() ?? false;
        },
        hasActiveJobs: () => {
          recordFailedPreActiveOwners();
          return store.deviceMgmt?.hasActiveFirmwareJobs() ?? false;
        },
        discover: async () => {
          recordFailedPreActiveOwners();
          return cloneAndFreeze(await requireController().discoverFirmware());
        },
        refresh: async (receiverSerial?: string | null) => {
          recordFailedPreActiveOwners();
          return cloneAndFreeze(await requireController().refreshFirmware(receiverSerial));
        },
        listRemoteVersions: async (channel: RemoteFirmwareChannel) => {
          recordFailedPreActiveOwners();
          return cloneAndFreeze(await requireController().listRemoteVersions(channel));
        },
        listRemoteArtifacts: async (version: RemoteFirmwareVersion) => {
          recordFailedPreActiveOwners();
          return cloneAndFreeze(
            await requireController().listRemoteArtifacts(cloneAndFreeze(version)),
          );
        },
        downloadRemote: async (artifact: RemoteFirmwareArtifact) => {
          recordFailedPreActiveOwners();
          const downloaded = cloneAndFreeze(
            await requireController().downloadRemoteFirmware(cloneAndFreeze(artifact)),
          );
          for (const file of downloaded) {
            if (typeof file.path === "string" && file.path.length > 0) {
              stagedFirmwareRefs.add(file.path);
            }
          }
          return downloaded;
        },
        stageLocal: async (candidate: FirmwareCandidateSnapshot, path: string) => {
          recordFailedPreActiveOwners();
          const imageRef = await requireController().stageLocalFirmware(
            cloneAndFreeze(candidate),
            path,
          );
          if (typeof imageRef === "string" && imageRef.length > 0) {
            stagedFirmwareRefs.add(imageRef);
          }
          return imageRef;
        },
        discardImage: async (imageRef: string, opts?: PluginDeviceCallOptions) => {
          recordFailedPreActiveOwners();
          const ctrl = requireController();
          if (stagedFirmwareRefs.has(imageRef)) {
            stagedFirmwareRefs.delete(imageRef);
            return await ctrl.discardFirmwareImage(imageRef);
          }
          const frozenOpts = opts ? cloneAndFreeze(opts) : undefined;
          await enforceDeviceActionGuard(
            "discardFirmwareImage",
            `staged image ${imageRef}`,
            frozenOpts,
            store.t,
          );
          return await ctrl.discardFirmwareImage(imageRef);
        },
        matchLocalBatch: async (paths: readonly string[], kind: FirmwareUpdateKind) => {
          recordFailedPreActiveOwners();
          return cloneAndFreeze(
            await requireController().matchLocalFirmwareBatch(Array.from(paths), kind),
          );
        },
        enqueue: async (
          selections: readonly FirmwareSelection[],
          opts?: PluginDeviceCallOptions,
        ) => {
          recordFailedPreActiveOwners();
          const ctrl = requireController();
          const frozenSelections = cloneAndFreeze(Array.from(selections));
          const frozenOpts = opts ? cloneAndFreeze(opts) : undefined;
          const targetLabel = frozenSelections.length === 1
            ? describeFirmwareTarget(frozenSelections[0]!.candidate.target)
            : `${frozenSelections.length} firmware target(s)`;
          await enforceDeviceActionGuard("enqueueFirmware", targetLabel, frozenOpts, store.t);
          const result = cloneAndFreeze(await ctrl.enqueueFirmware(frozenSelections));
          for (const selection of frozenSelections) {
            stagedFirmwareRefs.delete(selection.imageRef);
          }
          return result;
        },
        cancelJob: async (jobId: number, opts?: PluginDeviceCallOptions) => {
          recordFailedPreActiveOwners();
          const ctrl = requireController();
          const frozenOpts = opts ? cloneAndFreeze(opts) : undefined;
          await enforceDeviceActionGuard(
            "cancelFirmwareJob",
            `firmware job #${jobId}`,
            frozenOpts,
            store.t,
          );
          await ctrl.cancelFirmwareJob(jobId);
        },
        reconcileActivation: async (jobId: number) => {
          recordFailedPreActiveOwners();
          return cloneAndFreeze(await requireController().reconcileFirmwareActivation(jobId));
        },
        refreshJobs: async () => {
          recordFailedPreActiveOwners();
          return cloneAndFreeze(await requireController().refreshFirmwareJobs());
        },
        startUf2Batch: async (selection: FirmwareSelection, opts?: PluginDeviceCallOptions) => {
          recordFailedPreActiveOwners();
          const ctrl = requireController();
          const frozenSelection = cloneAndFreeze(selection);
          const frozenOpts = opts ? cloneAndFreeze(opts) : undefined;
          await enforceDeviceActionGuard(
            "startUf2Batch",
            describeFirmwareTarget(frozenSelection.candidate.target),
            frozenOpts,
            store.t,
          );
          const result = cloneAndFreeze(await ctrl.startUf2Batch(frozenSelection));
          stagedFirmwareRefs.delete(frozenSelection.imageRef);
          return result;
        },
        stopUf2Batch: async (opts?: PluginDeviceCallOptions) => {
          recordFailedPreActiveOwners();
          const ctrl = requireController();
          const frozenOpts = opts ? cloneAndFreeze(opts) : undefined;
          await enforceDeviceActionGuard("stopUf2Batch", "UF2 batch session", frozenOpts, store.t);
          await ctrl.stopUf2Batch();
        },
        uf2BatchStatus: async () => {
          recordFailedPreActiveOwners();
          return cloneAndFreeze(await requireController().uf2BatchStatus());
        },
      })
    : undefined;

  const resolveWirelessTarget = (
    receiverSerial: string,
    persistentId: string,
  ): FrozenTrackerTarget | null => {
    const snapshot = store.deviceMgmt?.snapshot();
    if (!snapshot) return null;
    const rx = findManagedReceiver(snapshot, receiverSerial);
    if (!rx) return null;
    const tracker = snapshot.trackers.find((row) => row.persistentId === persistentId);
    const summary = findTrackerSummaryFor(store, persistentId, rx);
    const resolved = resolveWirelessCommandTarget(rx, tracker, summary);
    return resolved ? cloneAndFreeze(resolved) : null;
  };

  const supportsDirectTcal = getPlatformCapabilities().desktopSerialAndFlash && store.deviceMgmt !== undefined;

  const facade: PluginHostDevices = {
    snapshot: () => {
      recordFailedPreActiveOwners();
      return cachedCloneAndFreeze(snapshotCache, store.deviceMgmt?.snapshot());
    },
    busy: () => {
      recordFailedPreActiveOwners();
      return store.deviceMgmt?.busy() ?? false;
    },
    inspect: async () => {
      recordFailedPreActiveOwners();
      return cloneAndFreeze(await requireController().inspect());
    },
    executeReceiverAction: async (
      serial: string,
      action: ReceiverAction,
      opts?: PluginDeviceCallOptions,
    ): Promise<DeviceActionOutcome> => {
      recordFailedPreActiveOwners();
      const ctrl = requireController();
      const frozenAction = cloneAndFreeze(action);
      const frozenOpts = opts ? cloneAndFreeze(opts) : undefined;
      await enforceDeviceActionGuard(
        describeDestructiveReceiverAction(frozenAction, frozenOpts?.pluginId),
        `receiver ${serial}`,
        frozenOpts,
        store.t,
      );
      return cloneAndFreeze(await ctrl.executeAction({ receiver: { receiverSerial: serial, action: frozenAction } }));
    },
    executeTrackerAction: async (
      target: FrozenTrackerTarget,
      action: TrackerAction,
      opts?: PluginDeviceCallOptions,
    ): Promise<DeviceActionOutcome> => {
      recordFailedPreActiveOwners();
      const ctrl = requireController();
      const frozenTarget = cloneAndFreeze(target);
      const frozenAction = cloneAndFreeze(action);
      const frozenOpts = opts ? cloneAndFreeze(opts) : undefined;
      await enforceDeviceActionGuard(
        describeDestructiveTrackerAction(frozenAction, frozenOpts?.pluginId),
        `tracker ${describeFrozenTarget(frozenTarget)}`,
        frozenOpts,
        store.t,
      );
      return cloneAndFreeze(await ctrl.executeAction({ tracker: { target: frozenTarget, action: frozenAction } }));
    },
    executeBatchTrackerActions: async (
      targets: readonly FrozenTrackerTarget[],
      action: TrackerAction,
      opts?: PluginDeviceCallOptions,
    ): Promise<readonly DeviceActionResult[]> => {
      recordFailedPreActiveOwners();
      const ctrl = requireController();
      const frozenTargets = cloneAndFreeze(Array.from(targets));
      const frozenAction = cloneAndFreeze(action);
      const frozenOpts = opts ? cloneAndFreeze(opts) : undefined;
      await enforceDeviceActionGuard(
        describeDestructiveTrackerAction(frozenAction, frozenOpts?.pluginId),
        `${frozenTargets.length} tracker(s)`,
        frozenOpts,
        store.t,
      );
      return cloneAndFreeze(await ctrl.executeBatchActions(frozenTargets, frozenAction));
    },
    invokeCustom: async (
      target: PluginCustomCommandTarget,
      req: PluginCustomCommandRequest,
      opts?: PluginDeviceCallOptions,
    ): Promise<DeviceActionOutcome> => {
      recordFailedPreActiveOwners();
      const ctrl = requireController();
      const frozenTarget = cloneAndFreeze(target);
      const frozenReq = cloneAndFreeze(req);
      const frozenOpts = opts ? cloneAndFreeze(opts) : undefined;
      const lease: CustomCommandLease = frozenReq.lease ?? "exclusiveControl";
      const normalizedReq = Object.freeze({
        namespace: frozenReq.namespace,
        command: frozenReq.command,
        lease,
        ...(frozenReq.payload !== undefined ? { payload: frozenReq.payload } : {}),
      });
      const customAction = Object.freeze({ custom: normalizedReq });
      const destructiveLabel = frozenTarget.kind === "receiver"
        ? describeDestructiveReceiverAction(customAction, frozenOpts?.pluginId)
        : describeDestructiveTrackerAction(customAction, frozenOpts?.pluginId);
      const targetLabel = frozenTarget.kind === "receiver"
        ? `receiver ${frozenTarget.receiverSerial}`
        : `tracker ${describeFrozenTarget(frozenTarget.target)}`;
      await enforceDeviceActionGuard(destructiveLabel, targetLabel, frozenOpts, store.t);
      return cloneAndFreeze(await ctrl.invokeCustom(frozenTarget, normalizedReq));
    },
    calibration,
    ...(firmware ? { firmware } : {}),
    pendingCalibrationTarget: () => {
      recordFailedPreActiveOwners();
      return options?.pendingCalibrationTarget?.() ?? null;
    },
    consumePendingCalibrationTarget: () => {
      recordFailedPreActiveOwners();
      options?.consumePendingCalibrationTarget?.();
    },
    ...(options?.openCalibrationFor
      ? {
          openCalibrationFor: (persistentId: string) => {
            recordFailedPreActiveOwners();
            options.openCalibrationFor!(persistentId);
          },
        }
      : {}),
    ...(options?.openFirmwareFor
      ? {
          openFirmwareFor: (targetId?: string) => {
            recordFailedPreActiveOwners();
            options.openFirmwareFor!(targetId);
          },
        }
      : {}),
    trackerDisplayName: (persistentId: string) => {
      recordFailedPreActiveOwners();
      if (options?.trackerDisplayName) {
        return options.trackerDisplayName(persistentId);
      }
      return resolveDefaultTrackerDisplayName(store, persistentId);
    },
    receiverDisplayName: (serial: string) => {
      recordFailedPreActiveOwners();
      if (options?.receiverDisplayName) {
        return options.receiverDisplayName(serial);
      }
      const rx = findManagedReceiver(store.deviceMgmt?.snapshot(), serial);
      const meta = options?.deviceMetadata?.() ?? undefined;
      const info = (rx?.dongleId ? meta?.dongles[rx.dongleId] : undefined)
        ?? meta?.dongles[rx?.serial ?? serial]
        ?? meta?.dongles[serial];
      return info?.customName?.trim()
        || info?.model?.trim()
        || info?.board?.trim()
        || rx?.serial
        || serial;
    },
    deviceMetadata: () => {
      recordFailedPreActiveOwners();
      const raw = options?.deviceMetadata?.();
      return raw ? cachedCloneAndFreeze(metadataCache, raw) : undefined;
    },
    trackerSummary: (persistentId: string) => {
      recordFailedPreActiveOwners();
      const row = findTrackerSummaryFor(store, persistentId);
      return row ? projectTrackerOverviewSummary(trackerOverviewCache, persistentId, row) : undefined;
    },
    resolveWirelessTrackerTarget: (receiverSerial: string, persistentId: string) => {
      recordFailedPreActiveOwners();
      return resolveWirelessTarget(receiverSerial, persistentId);
    },
    trackerOnlineForCommands: (persistentId: string) => {
      recordFailedPreActiveOwners();
      const snapshot = store.deviceMgmt?.snapshot();
      const managed = snapshot?.trackers.find((row) => row.persistentId === persistentId);
      if (managed) {
        if (!managed.online || !managed.target) return false;
        const link = managed.capabilities.link;
        if ("wireless" in managed.target) {
          return resolveWirelessTarget(managed.target.wireless.receiverSerial, persistentId) !== null;
        }
        if (link !== "external" && "wirelessViaReceiver" in link) {
          return resolveWirelessTarget(link.wirelessViaReceiver.receiverSerial, persistentId) !== null;
        }
        if ("directSerial" in managed.target) {
          return getPlatformCapabilities().desktopSerialAndFlash;
        }
        return true;
      }
      if (snapshot && getPlatformCapabilities().desktopSerialAndFlash) {
        const needle = persistentId.toLowerCase();
        const hasWired = snapshot.untrackedDevices.some(
          (item) => "wiredUsbTracker" in item && item.wiredUsbTracker.identity.toLowerCase() === needle,
        );
        if (hasWired) return true;
      }
      const summary = findTrackerSummaryFor(store, persistentId);
      return summary?.status.kind === "Active" && summary.status.status === "Ok";
    },
    trackerKey: (persistentId: string) => {
      recordFailedPreActiveOwners();
      if (options?.trackerKey) {
        return options.trackerKey(persistentId);
      }
      return resolveDefaultTrackerKey(store, persistentId);
    },
    trackerVelocity: (persistentId: string) => {
      recordFailedPreActiveOwners();
      const raw = options?.trackerVelocity?.(persistentId) ?? 0;
      return Number.isFinite(raw) ? Math.min(1, Math.max(0, raw)) : 0;
    },
    ...(options?.onCalibrationPoseSnapshot
      ? {
          onCalibrationPoseSnapshot: (session: CalibrationSessionSnapshot) => {
            recordFailedPreActiveOwners();
            options.onCalibrationPoseSnapshot!(cloneAndFreeze(session));
          },
        }
      : {}),
    ...(supportsDirectTcal
      ? {
          readDirectTcalDump: async (target: FrozenTrackerTarget) => {
            recordFailedPreActiveOwners();
            return await requireController().readDirectTcalDump(cloneAndFreeze(target));
          },
        }
      : {}),
    onSnapshot: (
      pluginId: string,
      listener: (snapshot: DeviceManagementSnapshot | undefined) => void,
    ): (() => void) => {
      recordFailedPreActiveOwners();
      const ctrl = store.deviceMgmt;
      if (!ctrl) {
        try {
          listener(undefined);
        } catch {
          // Ignore listener error when device management is unavailable.
        }
        return () => {};
      }
      let active = true;
      const unsubscribe = ctrl.subscribeSnapshot((snap) => {
        if (!active) return;
        listener(cachedCloneAndFreeze(snapshotCache, snap));
      });
      let unregisterCleanup: (() => void) | null = null;
      const teardown = () => {
        if (!active) return;
        active = false;
        unsubscribe();
        unregisterCleanup?.();
        unregisterCleanup = null;
      };
      unregisterCleanup = registerPluginCleanup(pluginId, teardown);
      return teardown;
    },
  };

  return Object.freeze(facade);
}

function createFrozenDevToolsController(
  devTools: DevToolsController,
): PluginDevToolsController {
  const devToolsCache = new WeakMap<object, unknown>();
  return Object.freeze<PluginDevToolsController>({
    hidLog: () => cachedCloneAndFreeze(devToolsCache, devTools.hidLog()),
    ...(devTools.hidRecordingPending ? { hidRecordingPending: () => devTools.hidRecordingPending!() } : {}),
    ...(devTools.hidRecordingActive ? { hidRecordingActive: () => devTools.hidRecordingActive!() } : {}),
    rawCaptureSources: () => cachedCloneAndFreeze(devToolsCache, devTools.rawCaptureSources()),
    rawCapture: () => cachedCloneAndFreeze(devToolsCache, devTools.rawCapture()),
    capturePending: () => devTools.capturePending(),
    rawCaptureSummary: () => cachedCloneAndFreeze(devToolsCache, devTools.rawCaptureSummary()),
    vqfReplay: () => cachedCloneAndFreeze(devToolsCache, devTools.vqfReplay()),
    vqfLoadPending: () => devTools.vqfLoadPending(),
    vqfExporting: () => devTools.vqfExporting(),
    chartPoints: () => cachedCloneAndFreeze(devToolsCache, devTools.chartPoints()),
    drift: () => cachedCloneAndFreeze(devToolsCache, devTools.drift()),
    busy: () => devTools.busy(),
    error: () => devTools.error(),
    rawCaptureStartedAtMs: () => devTools.rawCaptureStartedAtMs(),
    rawCaptureEndedAtMs: () => devTools.rawCaptureEndedAtMs(),
    vqfInitialSettings: () => cachedCloneAndFreeze(devToolsCache, devTools.vqfInitialSettings()),
    vqfDraft: () => cachedCloneAndFreeze(devToolsCache, devTools.vqfDraft()),
    setVqfDraft: (draft) => devTools.setVqfDraft(cloneAndFreeze(draft)),
    vqfEmptyParam: () => devTools.vqfEmptyParam(),
    setVqfEmptyParam: (param) => devTools.setVqfEmptyParam(param),
    queryHidLog: async (filter) => cloneAndFreeze(await devTools.queryHidLog(cloneAndFreeze(filter))),
    exportHidLogRecent: async (path) => cloneAndFreeze(await devTools.exportHidLogRecent(path)),
    startHidLogRecording: (path) => devTools.startHidLogRecording(path),
    stopHidLogRecording: async () => cloneAndFreeze(await devTools.stopHidLogRecording()),
    listRawCaptureSources: async () => cloneAndFreeze(await devTools.listRawCaptureSources()),
    startRawCapture: async (source, target, path) =>
      cloneAndFreeze(await devTools.startRawCapture(cloneAndFreeze(source), cloneAndFreeze(target), path)),
    pollRawCapture: async () => cloneAndFreeze(await devTools.pollRawCapture()),
    stopRawCapture: async () => cloneAndFreeze(await devTools.stopRawCapture()),
    loadVqfRecording: async (path) => cloneAndFreeze(await devTools.loadVqfRecording(path)),
    pollVqfReplay: async () => cloneAndFreeze(await devTools.pollVqfReplay()),
    selectVqfTrack: async (index) => cloneAndFreeze(await devTools.selectVqfTrack(index)),
    updateVqfSettings: async (settings) => cloneAndFreeze(await devTools.updateVqfSettings(cloneAndFreeze(settings))),
    vqfChartPoints: async (maxPoints) => cloneAndFreeze(await devTools.vqfChartPoints(maxPoints)),
    vqfDrift: async (...interval) => cloneAndFreeze(await devTools.vqfDrift(...interval)),
    importVqfPreset: async (path) => cloneAndFreeze(await devTools.importVqfPreset(path)),
    exportVqfPreset: (path) => devTools.exportVqfPreset(path),
    exportVqfZip: (path) => devTools.exportVqfZip(path),
    ...(devTools.stopActiveCaptures
      ? {
          stopActiveCaptures: async () => {
            try {
              await devTools.stopActiveCaptures!();
              devToolsCaptureShutdownErrorSignal.set(null);
            } catch (error) {
              const message = formatActivationError(error) || "Failed to stop active DevTools captures.";
              devToolsCaptureShutdownErrorSignal.set(message);
              throw error;
            }
          },
        }
      : {}),
  });
}

/** Builds the desktop-only `host.devtools` gateway gated to Tier A official extensions. */
export function createPluginHostDevTools(
  devTools: DevToolsController,
  developerMode: () => boolean,
): PluginHostDevTools {
  const frozenController = createFrozenDevToolsController(devTools);

  return Object.freeze<PluginHostDevTools>({
    developerMode: () => {
      recordFailedPreActiveOwners();
      return developerMode();
    },
    acquire: (pluginId: string): PluginDevToolsController => {
      recordFailedPreActiveOwners();
      if (classifyPluginTier(pluginId) !== "official") {
        throw new Error(
          `DevTools access denied for "${pluginId}": requires an active official DangoVR extension.`,
        );
      }
      if (activeHostContext && activeHostContext.rawDevTools === devTools) {
        devToolsAcquiredEpoch = activeHostContext.epoch;
      }
      return frozenController;
    },
  });
}

/** Projects `ReceiverCapabilities` into the read-only SDK summary shape. */
export function summarizeReceiverCapabilities(
  caps: ReceiverCapabilities,
): PluginReceiverCapabilitiesSummary {
  return {
    family: typeof caps.family === "string" ? caps.family : caps.family.external,
    remoteForwarded: caps.channels.remoteForwarded,
    pairing: caps.pairing === "consoleOnly"
      || (typeof caps.pairing === "object" && caps.pairing.fullBinary.maxSlots > 0),
    channelControl: caps.channel !== "none",
    rssiScan: caps.rssiScan === "available",
    firmwareUpdate: caps.firmwareUpdate !== "none",
  };
}

/** Projects `TrackerCapabilities` into the read-only SDK summary shape. */
export function summarizeTrackerCapabilities(
  caps: TrackerCapabilities,
): PluginTrackerCapabilitiesSummary {
  return {
    family: typeof caps.family === "string" ? caps.family : caps.family.external,
    link: caps.link === "external"
      ? "external"
      : "wirelessViaReceiver" in caps.link
        ? "wireless"
        : "directUsb" in caps.link
          ? "directUsb"
          : "wifiUdp",
    identify: caps.identify,
    powerControl: caps.power.womSleep || caps.power.shutdown || caps.power.reboot,
    calibration: Object.values(caps.calibrations).some((status) => status === "available"),
    firmwareUpdate: caps.firmwareUpdate.esbApp
      || caps.firmwareUpdate.esbBootloader
      || caps.firmwareUpdate.uf2 === "available"
      || caps.firmwareUpdate.espArduinoOta === "available"
      || caps.firmwareUpdate.espSerial === "available",
  };
}

/** Runs a plugin menu action, prompting only when `confirmMessage` is explicitly provided. */
export async function executePluginMenuAction<T>(
  action: {
    readonly label: string | (() => string);
    readonly tone?: "foreground" | "destructive";
    readonly destructive?: boolean;
    readonly confirmMessage?: (ctx: T) => string;
    readonly onRun: (ctx: T) => void | Promise<void>;
  },
  ctx: T,
  cancelLabel: string,
): Promise<{ readonly executed: boolean }> {
  if (action.confirmMessage) {
    const label = typeof action.label === "function" ? action.label() : action.label;
    const description = action.confirmMessage(ctx);
    const isDestructive = action.destructive === true || action.tone === "destructive";
    const choice = await AlertDialog.show({
      title: label,
      description,
      actions: [
        { id: "cancel", label: cancelLabel, role: "cancel" },
        { id: "confirm", label, role: isDestructive ? "destructive" : "default" },
      ],
      closeOnEscape: true,
    });
    if (choice.action !== "confirm") {
      return { executed: false };
    }
  }
  await action.onRun(ctx);
  return { executed: true };
}

export function donglePluginPanels(): readonly PluginDonglePanel[] {
  return donglePanelsSignal();
}

export function trackerPluginPanels(): readonly PluginTrackerPanel[] {
  return trackerPanelsSignal();
}

export function settingsPluginPanels(): readonly PluginSettingsPanel[] {
  return settingsPanelsSignal();
}

export function navPluginPages(): readonly PluginNavPage[] {
  return navPagesSignal();
}

export function devicesWorkspacePluginTabs(): readonly PluginDevicesWorkspaceTab[] {
  return devicesWorkspaceTabsSignal();
}

export function firmwarePluginPanels(): readonly PluginFirmwarePanel[] {
  return firmwarePanelsSignal();
}

export function hasFirmwarePluginForMethod(method: string): boolean {
  return firmwarePanelsSignal().some((panel) => panel.protocols?.includes(method) === true);
}

export function receiverMenuPluginActions(): readonly PluginReceiverMenuAction[] {
  return receiverMenuActionsSignal();
}

export function receiverQuickPluginActions(): readonly PluginReceiverQuickAction[] {
  return receiverQuickActionsSignal();
}

export function trackerMenuPluginActions(): readonly PluginTrackerMenuAction[] {
  return trackerMenuActionsSignal();
}

export function quickCommandPluginEntries(): readonly PluginQuickCommand[] {
  return quickCommandsSignal();
}

/** Reactive map of all live registered plugin metadata entries. */
export function pluginMetadataMap(): ReadonlyMap<string, PluginMetadata> {
  return pluginMetadataMapSignal();
}

/** Reactive lookup of optional display metadata registered for `pluginId`. */
export function pluginMetadata(pluginId: string): PluginMetadata | undefined {
  return pluginMetadataMapSignal().get(pluginId);
}

/** Reactive map of persisted display metadata cached for disabled extensions. */
export function cachedPluginMetadataMap(): ReadonlyMap<string, CachedPluginMetadataEntry> {
  if (!metadataCacheHydrated && !metadataCacheHydrationFailed && !metadataCacheHydrationPromise) {
    void hydratePluginMetadataCache();
  }
  return cachedPluginMetadataSignal();
}

/**
 * Resolves localized display metadata for `pluginId` in `locale`, reading live
 * `pluginMetadataMap()` first and falling back to `cachedPluginMetadataMap()` when disabled.
 */
export function resolvePluginMetadata(
  pluginId: string,
  locale: string,
  options?: ResolvePluginMetadataOptions,
): ResolvedPluginMetadata {
  const live = pluginMetadataMapSignal().get(pluginId);
  if (live) {
    const name = resolvePluginMetadataText(live.name, locale);
    const description = resolvePluginMetadataText(live.description, locale);
    return {
      ...(name !== undefined ? { name } : {}),
      ...(description !== undefined ? { description } : {}),
    };
  }
  if (options?.includeCache === false) {
    return {};
  }
  const cached = cachedPluginMetadataMap().get(pluginId);
  if (!cached) return {};
  const name = resolvePluginMetadataText(cached.name, locale);
  const description = resolvePluginMetadataText(cached.description, locale);
  return {
    ...(name !== undefined ? { name } : {}),
    ...(description !== undefined ? { description } : {}),
  };
}

/** Reactive snapshot of currently installed NSH extensions (`Extensions.list()`). */
export function installedExtensions(): readonly ExtensionInfo[] {
  return installedExtensionsSignal();
}

/** Reactive error string from the last failed `Extensions.list()` refresh, or `null` when healthy. */
export function extensionListError(): string | null {
  return extensionListErrorSignal();
}

/** Reactive set of revoked installed extension IDs synced from the host revocation controller. */
export function revokedInstalledExtensionIds(): ReadonlySet<string> {
  return revokedExtensionIdsSignal();
}

/** Updates the reactive set of revoked installed extension IDs. */
export function setRevokedInstalledExtensionIds(ids: readonly string[]): void {
  const next = new Set(ids.filter((id) => typeof id === "string" && id.length > 0));
  const prev = revokedExtensionIdsSignal();
  if (next.size === prev.size) {
    let same = true;
    for (const id of next) {
      if (!prev.has(id)) {
        same = false;
        break;
      }
    }
    if (same) return;
  }
  revokedExtensionIdsSignal.set(next);
}

/**
 * Shared predicate evaluating whether `id` is effectively active given an extension list,
 * runtime activation results, and revoked extension IDs.
 */
export function isExtensionActiveInState(
  id: string,
  extensions: readonly ExtensionInfo[],
  activations: readonly NshExtensionActivation[],
  revokedIds: ReadonlySet<string>,
): boolean {
  if (revokedIds.has(id)) return false;
  if (activations.some((entry) => entry.id === id && !entry.ok)) return false;
  return extensions.some(
    (ext) => ext.id === id && (ext.state === "running" || ext.state === "trial"),
  );
}

/**
 * Reactive check returning `true` only when extension `id` is listed as `"running"` or `"trial"`,
 * has no failed runtime activation/uninstall result (`ok: false`), and is not revoked.
 */
export function isExtensionActive(id: string): boolean {
  return isExtensionActiveInState(
    id,
    installedExtensionsSignal(),
    activationResultsSignal(),
    revokedExtensionIdsSignal(),
  );
}

/** Reactive error surfaced when a dependency-triggered DevTools capture stop failed. */
export function devToolsCaptureShutdownError(): string | null {
  return devToolsCaptureShutdownErrorSignal();
}

/** Dismisses any visible DevTools capture shutdown error banner. */
export function clearDevToolsCaptureShutdownError(): void {
  devToolsCaptureShutdownErrorSignal.set(null);
}

export function loadedNshExtensions(): readonly ExtensionInfo[] {
  return installedExtensionsSignal();
}

export function nshExtensionActivations(): readonly NshExtensionActivation[] {
  return activationResultsSignal();
}

/** Reactive flag indicating whether no host extension lifecycle transition is in flight. */
export function hostExtensionsReady(): boolean {
  return inFlightLifecycleCountSignal() === 0;
}

/** Resolves the first visible Devices workspace tab for `value`. */
export function findVisibleDevicesWorkspaceTab(
  value: string,
  opts?: { readonly showDevTools?: boolean },
): PluginDevicesWorkspaceTab | undefined {
  return devicesWorkspaceTabsSignal().find(
    (tab) => tab.value === value && isPluginTabVisible(tab, opts),
  );
}

/** Returns the active slot/cleanup scope for `pluginId`, or `null` if none is tracked. */
export function getPluginActivationScope(pluginId: string): PluginActivationScope | null {
  const scope = pluginScopes.get(pluginId);
  if (!scope) return null;
  return {
    pluginId: scope.pluginId,
    donglePanelIds: new Set(scope.donglePanelIds),
    trackerPanelIds: new Set(scope.trackerPanelIds),
    settingsPanelIds: new Set(scope.settingsPanelIds),
    navPageIds: new Set(scope.navPageIds),
    devicesWorkspaceTabIds: new Set(scope.devicesWorkspaceTabIds),
    firmwarePanelIds: new Set(scope.firmwarePanelIds),
    receiverMenuActionIds: new Set(scope.receiverMenuActionIds),
    receiverQuickActionIds: new Set(scope.receiverQuickActionIds),
    trackerMenuActionIds: new Set(scope.trackerMenuActionIds),
    quickCommandIds: new Set(scope.quickCommandIds),
    get hasMetadata() {
      return pluginScopes.get(pluginId)?.hasMetadata ?? false;
    },
    get i18nCatalogCount() {
      return pluginScopes.get(pluginId)?.i18nCatalogCount ?? 0;
    },
    get cleanupCount() {
      return pluginScopes.get(pluginId)?.cleanups.size ?? 0;
    },
    onCleanup(callback) {
      return registerPluginCleanup(pluginId, callback);
    },
    dispose() {
      unregisterPluginByOwner(pluginId);
    },
  };
}

/** Registers a teardown callback owned by `pluginId`, invoked when the plugin is disposed or uninstalled. */
export function registerPluginCleanup(pluginId: string, callback: () => void): () => void {
  const scope = getOrCreateScope(pluginId);
  scope.cleanups.set(callback, nextRegistrationMeta(pluginId));
  return () => {
    scope.cleanups.delete(callback);
    pruneScopeIfEmpty(pluginId);
  };
}

export function registerDonglePanel(panel: PluginDonglePanel): () => void {
  const stored: PluginDonglePanel = { ...panel };
  stampRegistration(stored, stored.pluginId);
  donglePanelsSignal.update((list) => upsertById(list, stored));
  getOrCreateScope(stored.pluginId).donglePanelIds.add(stored.id);
  return () => {
    donglePanelsSignal.update((list) => list.filter((entry) => entry !== stored));
    syncScopeSlots(stored.pluginId);
  };
}

export function registerTrackerPanel(panel: PluginTrackerPanel): () => void {
  const stored: PluginTrackerPanel = { ...panel };
  stampRegistration(stored, stored.pluginId);
  trackerPanelsSignal.update((list) => upsertById(list, stored));
  getOrCreateScope(stored.pluginId).trackerPanelIds.add(stored.id);
  return () => {
    trackerPanelsSignal.update((list) => list.filter((entry) => entry !== stored));
    syncScopeSlots(stored.pluginId);
  };
}

export function registerSettingsPanel(panel: PluginSettingsPanel): () => void {
  const stored: PluginSettingsPanel = { ...panel };
  stampRegistration(stored, stored.pluginId);
  settingsPanelsSignal.update((list) => upsertById(list, stored));
  getOrCreateScope(stored.pluginId).settingsPanelIds.add(stored.id);
  return () => {
    settingsPanelsSignal.update((list) => list.filter((entry) => entry !== stored));
    syncScopeSlots(stored.pluginId);
  };
}

export function registerNavPage(page: PluginNavPage): () => void {
  const stored: PluginNavPage = { ...page };
  stampRegistration(stored, stored.pluginId);
  navPagesSignal.update((list) => upsertById(list, stored));
  getOrCreateScope(stored.pluginId).navPageIds.add(stored.id);
  return () => {
    navPagesSignal.update((list) => list.filter((entry) => entry !== stored));
    syncScopeSlots(stored.pluginId);
  };
}

/** Evaluates whether a plugin-registered Devices workspace tab is currently visible. */
export function isPluginTabVisible(
  tab: PluginDevicesWorkspaceTab,
  opts?: { readonly showDevTools?: boolean },
): boolean {
  if (RESERVED_DEVICES_WORKSPACE_TABS.has(tab.value)) return false;
  if (tab.value === "dev-tools" && opts?.showDevTools === false) return false;
  if (!tab.visible) return true;
  try {
    return Boolean(tab.visible());
  } catch {
    return false;
  }
}

export function registerDevicesWorkspaceTab(tab: PluginDevicesWorkspaceTab): () => void {
  const stored: PluginDevicesWorkspaceTab = { ...tab };
  if (!Object.prototype.hasOwnProperty.call(stored, "id")) {
    (stored as { id: string }).id = tab.id;
  }
  if (!Object.prototype.hasOwnProperty.call(stored, "pluginId")) {
    (stored as { pluginId: string }).pluginId = tab.pluginId;
  }
  if (!Object.prototype.hasOwnProperty.call(stored, "value")) {
    (stored as { value: string }).value = tab.value;
  }
  if (RESERVED_DEVICES_WORKSPACE_TABS.has(stored.value)) {
    throw new Error(
      `Devices workspace tab value "${stored.value}" is reserved by the host (cannot register from "${stored.pluginId}").`,
    );
  }
  const nextRestoredPhase = isRestoredInstallPhase(stored.pluginId);
  for (const existing of devicesWorkspaceTabsSignal()) {
    if (existing.value !== stored.value) continue;
    const existingMeta = registrationMeta.get(existing);
    if (existing.pluginId !== stored.pluginId) {
      throw new Error(
        `Devices workspace tab value "${stored.value}" is already owned by "${existing.pluginId}" (cannot register from "${stored.pluginId}").`,
      );
    }
    if (existing.id === stored.id) continue;
    const sameActiveGeneration = activeInstallPreSeq === null
      || (existingMeta !== undefined
        && existingMeta.seq > activeInstallPreSeq
        && existingMeta.restoredPhase === nextRestoredPhase);
    if (sameActiveGeneration) {
      throw new Error(
        `Devices workspace tab value "${stored.value}" is already registered by "${stored.pluginId}" under id "${existing.id}" (cannot register duplicate id "${stored.id}").`,
      );
    }
  }
  assertIdOwnedBy(stored.id, stored.pluginId);
  registrationMeta.set(stored, {
    seq: ++registrationSeq,
    restoredPhase: nextRestoredPhase,
    externalHosted: syncStampContext?.externalHosted === true,
    runtimeEpoch: syncStampContext?.runtimeEpoch ?? runtimeEpoch,
  });
  devicesWorkspaceTabsSignal.update((list) => upsertById(list, stored));
  getOrCreateScope(stored.pluginId).devicesWorkspaceTabIds.add(stored.id);
  return () => {
    devicesWorkspaceTabsSignal.update((list) => list.filter((entry) => entry !== stored));
    syncScopeSlots(stored.pluginId);
  };
}

export function registerFirmwarePanel(panel: PluginFirmwarePanel): () => void {
  const stored: PluginFirmwarePanel = {
    ...panel,
    ...(panel.protocols ? { protocols: Object.freeze([...panel.protocols]) } : {}),
  };
  stampRegistration(stored, stored.pluginId);
  firmwarePanelsSignal.update((list) => upsertById(list, stored));
  getOrCreateScope(stored.pluginId).firmwarePanelIds.add(stored.id);
  return () => {
    firmwarePanelsSignal.update((list) => list.filter((entry) => entry !== stored));
    syncScopeSlots(stored.pluginId);
  };
}

export function registerReceiverMenuAction(action: PluginReceiverMenuAction): () => void {
  const stored: PluginReceiverMenuAction = { ...action };
  stampRegistration(stored, stored.pluginId);
  receiverMenuActionsSignal.update((list) => upsertById(list, stored));
  getOrCreateScope(stored.pluginId).receiverMenuActionIds.add(stored.id);
  return () => {
    receiverMenuActionsSignal.update((list) => list.filter((entry) => entry !== stored));
    syncScopeSlots(stored.pluginId);
  };
}

export function registerReceiverQuickAction(action: PluginReceiverQuickAction): () => void {
  const stored: PluginReceiverQuickAction = { ...action };
  stampRegistration(stored, stored.pluginId);
  receiverQuickActionsSignal.update((list) => upsertById(list, stored));
  getOrCreateScope(stored.pluginId).receiverQuickActionIds.add(stored.id);
  return () => {
    receiverQuickActionsSignal.update((list) => list.filter((entry) => entry !== stored));
    syncScopeSlots(stored.pluginId);
  };
}

export function registerTrackerMenuAction(action: PluginTrackerMenuAction): () => void {
  const stored: PluginTrackerMenuAction = { ...action };
  stampRegistration(stored, stored.pluginId);
  trackerMenuActionsSignal.update((list) => upsertById(list, stored));
  getOrCreateScope(stored.pluginId).trackerMenuActionIds.add(stored.id);
  return () => {
    trackerMenuActionsSignal.update((list) => list.filter((entry) => entry !== stored));
    syncScopeSlots(stored.pluginId);
  };
}

export function registerQuickCommand(command: PluginQuickCommand): () => void {
  const stored: PluginQuickCommand = { ...command };
  stampRegistration(stored, stored.pluginId);
  quickCommandsSignal.update((list) => upsertById(list, stored));
  getOrCreateScope(stored.pluginId).quickCommandIds.add(stored.id);
  return () => {
    quickCommandsSignal.update((list) => list.filter((entry) => entry !== stored));
    syncScopeSlots(stored.pluginId);
  };
}

/** Registers optional display name and description metadata for `meta.pluginId` under its activation scope. */
export function registerPluginMetadata(meta: PluginMetadata): () => void {
  if (
    !meta
    || typeof meta.pluginId !== "string"
    || meta.pluginId.trim().length === 0
    || meta.pluginId !== meta.pluginId.trim()
  ) {
    throw new Error("Plugin metadata requires a non-empty trimmed pluginId.");
  }
  const stored: PluginMetadata = {
    pluginId: meta.pluginId,
    ...(meta.name !== undefined ? { name: meta.name } : {}),
    ...(meta.description !== undefined ? { description: meta.description } : {}),
  };
  stampRegistration(stored, stored.pluginId);
  activeInstallTouchedMetadataIds?.add(stored.pluginId);
  pluginMetadataMapSignal.update((map) => {
    const next = new Map(map);
    next.set(stored.pluginId, stored);
    return next;
  });
  updateCachedPluginMetadataForRegistration(stored);
  getOrCreateScope(stored.pluginId).hasMetadata = true;
  return () => {
    activeInstallTouchedMetadataIds?.add(stored.pluginId);
    pluginMetadataMapSignal.update((map) => {
      if (map.get(stored.pluginId) !== stored) return map;
      const next = new Map(map);
      next.delete(stored.pluginId);
      return next;
    });
    syncScopeSlots(stored.pluginId);
  };
}

export function unregisterPluginPanel(id: string): void {
  recordFailedPreActiveOwners();
  const shouldKeep = <T extends { readonly id: string; readonly pluginId: string }>(entry: T) =>
    entry.id !== id;
  const touchedOwners = new Set<string>();
  for (const list of allSlotLists()) {
    for (const entry of list) {
      if (!shouldKeep(entry)) touchedOwners.add(entry.pluginId);
    }
  }

  donglePanelsSignal.update((list) => list.filter(shouldKeep));
  trackerPanelsSignal.update((list) => list.filter(shouldKeep));
  settingsPanelsSignal.update((list) => list.filter(shouldKeep));
  navPagesSignal.update((list) => list.filter(shouldKeep));
  devicesWorkspaceTabsSignal.update((list) => list.filter(shouldKeep));
  firmwarePanelsSignal.update((list) => list.filter(shouldKeep));
  receiverMenuActionsSignal.update((list) => list.filter(shouldKeep));
  receiverQuickActionsSignal.update((list) => list.filter(shouldKeep));
  trackerMenuActionsSignal.update((list) => list.filter(shouldKeep));
  quickCommandsSignal.update((list) => list.filter(shouldKeep));

  for (const owner of touchedOwners) {
    syncScopeSlots(owner);
  }
}

/**
 * Runs every tracked cleanup callback and removes every panel, nav page, tab,
 * menu action, quick command, and i18n catalog registered under `pluginId`.
 */
export function unregisterPluginByOwner(pluginId: string): void {
  const scope = pluginScopes.get(pluginId);
  if (scope) {
    const callbacks = Array.from(scope.cleanups.keys());
    scope.cleanups.clear();
    runCallbacksSafely(callbacks);
  }
  donglePanelsSignal.update((list) => list.filter((entry) => entry.pluginId !== pluginId));
  trackerPanelsSignal.update((list) => list.filter((entry) => entry.pluginId !== pluginId));
  settingsPanelsSignal.update((list) => list.filter((entry) => entry.pluginId !== pluginId));
  navPagesSignal.update((list) => list.filter((entry) => entry.pluginId !== pluginId));
  devicesWorkspaceTabsSignal.update((list) => list.filter((entry) => entry.pluginId !== pluginId));
  firmwarePanelsSignal.update((list) => list.filter((entry) => entry.pluginId !== pluginId));
  receiverMenuActionsSignal.update((list) => list.filter((entry) => entry.pluginId !== pluginId));
  receiverQuickActionsSignal.update((list) => list.filter((entry) => entry.pluginId !== pluginId));
  trackerMenuActionsSignal.update((list) => list.filter((entry) => entry.pluginId !== pluginId));
  quickCommandsSignal.update((list) => list.filter((entry) => entry.pluginId !== pluginId));
  if (pluginMetadataMapSignal().has(pluginId)) {
    activeInstallTouchedMetadataIds?.add(pluginId);
  }
  pluginMetadataMapSignal.update((map) => {
    if (!map.has(pluginId)) return map;
    const next = new Map(map);
    next.delete(pluginId);
    return next;
  });
  i18nCatalogsSignal.update((list) => list.filter((entry) => entry.pluginId !== pluginId));
  i18nOwnerOrder.delete(pluginId);
  pluginScopes.delete(pluginId);
}

export function refreshLoadedNshExtensions(): readonly ExtensionInfo[] {
  try {
    const list = activeExtensionsRuntime.list();
    installedExtensionsSignal.set(list);
    extensionListErrorSignal.set(null);
    return list;
  } catch (error) {
    extensionListErrorSignal.set(
      formatActivationError(error) || "Failed to list loaded NSH extensions.",
    );
    return installedExtensionsSignal();
  }
}

function formatActivationError(error: unknown): string {
  if (error instanceof Error) return error.message || String(error);
  return String(error ?? "");
}

function toActivationError(error: unknown, id: string): Error {
  if (error instanceof Error) return error;
  const detail = formatActivationError(error);
  return new Error(detail || `Extension "${id}" failed to activate.`);
}

function upsertActivationResult(entry: NshExtensionActivation): void {
  activationResultsSignal.update((list) => {
    const next = list.filter((item) => item.id !== entry.id);
    next.push(entry);
    next.sort((a, b) => a.id.localeCompare(b.id));
    return next;
  });
}

function removeActivationResult(id: string): void {
  activationResultsSignal.update((list) => list.filter((item) => item.id !== id));
}

function enqueueLifecycle<T>(task: () => Promise<T>): Promise<T> {
  const run = lifecycleQueue.then(task, task);
  lifecycleQueue = run.then(
    () => {},
    () => {},
  );
  return run;
}

interface OwnerRefsSnapshot {
  readonly slots: ReadonlyMap<string, ReadonlySet<object>>;
  readonly cleanups: ReadonlyMap<string, ReadonlySet<() => void>>;
}

/** Captures object/callback identities solely to detect whether a disposer ran during install. */
function captureOwnerRefsSnapshot(): OwnerRefsSnapshot {
  const slots = new Map<string, Set<object>>();
  const record = (entry: { readonly pluginId: string }) => {
    let set = slots.get(entry.pluginId);
    if (!set) {
      set = new Set();
      slots.set(entry.pluginId, set);
    }
    set.add(entry);
  };
  for (const list of allSlotLists()) {
    for (const entry of list) record(entry);
  }
  for (const entry of pluginMetadataMapSignal().values()) record(entry);
  for (const entry of i18nCatalogsSignal()) record(entry);

  const cleanups = new Map<string, ReadonlySet<() => void>>();
  for (const [owner, scope] of pluginScopes.entries()) {
    if (scope.cleanups.size > 0) {
      cleanups.set(owner, new Set(scope.cleanups.keys()));
    }
  }
  return { slots, cleanups };
}

function ownerHasActivitySince(
  pluginId: string,
  preInstallSeq: number,
  preRefs: OwnerRefsSnapshot,
): boolean {
  const currentSlotRefs = new Set<object>();
  const lists: readonly (readonly { readonly pluginId: string }[])[] = [
    ...allSlotLists(),
    i18nCatalogsSignal(),
  ];
  for (const list of lists) {
    for (const entry of list) {
      if (entry.pluginId !== pluginId) continue;
      if ((registrationMeta.get(entry)?.seq ?? 0) > preInstallSeq) {
        return true;
      }
      currentSlotRefs.add(entry);
    }
  }
  const metaEntry = pluginMetadataMapSignal().get(pluginId);
  if (metaEntry) {
    if ((registrationMeta.get(metaEntry)?.seq ?? 0) > preInstallSeq) {
      return true;
    }
    currentSlotRefs.add(metaEntry);
  }
  const prevSlots = preRefs.slots.get(pluginId);
  if (prevSlots) {
    for (const ref of prevSlots) {
      if (!currentSlotRefs.has(ref)) return true;
    }
  }
  const scope = pluginScopes.get(pluginId);
  if (scope) {
    for (const meta of scope.cleanups.values()) {
      if (meta.seq > preInstallSeq) return true;
    }
  }
  const prevCleanups = preRefs.cleanups.get(pluginId);
  if (prevCleanups) {
    for (const fn of prevCleanups) {
      if (!scope?.cleanups.has(fn)) return true;
    }
  }
  return false;
}

function filterOwnerSlotsByMeta(
  pluginId: string,
  keep: (meta: RegistrationMeta | undefined) => boolean,
): void {
  const keepEntry = <T extends { readonly pluginId: string }>(entry: T) =>
    entry.pluginId !== pluginId || keep(registrationMeta.get(entry));
  donglePanelsSignal.update((list) => list.filter(keepEntry));
  trackerPanelsSignal.update((list) => list.filter(keepEntry));
  settingsPanelsSignal.update((list) => list.filter(keepEntry));
  navPagesSignal.update((list) => list.filter(keepEntry));
  devicesWorkspaceTabsSignal.update((list) => list.filter(keepEntry));
  firmwarePanelsSignal.update((list) => list.filter(keepEntry));
  receiverMenuActionsSignal.update((list) => list.filter(keepEntry));
  receiverQuickActionsSignal.update((list) => list.filter(keepEntry));
  trackerMenuActionsSignal.update((list) => list.filter(keepEntry));
  quickCommandsSignal.update((list) => list.filter(keepEntry));
  pluginMetadataMapSignal.update((map) => {
    const entry = map.get(pluginId);
    if (!entry || keep(registrationMeta.get(entry))) return map;
    const next = new Map(map);
    next.delete(pluginId);
    return next;
  });
  i18nCatalogsSignal.update((list) => list.filter(keepEntry));
}

function pruneOwnerCleanupsByMeta(
  pluginId: string,
  keep: (meta: RegistrationMeta) => boolean,
): void {
  const scope = pluginScopes.get(pluginId);
  if (!scope) return;
  const toRun: (() => void)[] = [];
  for (const [fn, meta] of Array.from(scope.cleanups.entries())) {
    if (!keep(meta)) {
      scope.cleanups.delete(fn);
      toRun.push(fn);
    }
  }
  runCallbacksSafely(toRun);
}

function beginLifecycleTransition(expectedEpoch: number): () => void {
  if (expectedEpoch !== runtimeEpoch) {
    return () => {};
  }
  inFlightLifecycleCountSignal.update((count) => count + 1);
  let ended = false;
  return () => {
    if (ended) return;
    ended = true;
    if (expectedEpoch === runtimeEpoch) {
      inFlightLifecycleCountSignal.update((count) => Math.max(0, count - 1));
    }
  };
}

function assertLifecycleEpoch(opEpoch: number): void {
  if (runtimeEpoch !== opEpoch) {
    throw new Error(STALE_LIFECYCLE_ERROR);
  }
}

function attachLiveSnapshotSubscription(
  sub: LiveSnapshotSubscription,
  store: EngineStore | null,
): void {
  sub.currentUnsubscribe?.();
  sub.currentUnsubscribe = null;
  if (!sub.active || !store) return;
  const ctrl = store.deviceMgmt;
  if (!ctrl) {
    try {
      sub.listener(undefined);
    } catch {
      // Ignore listener error when device management is unavailable.
    }
    return;
  }
  sub.currentUnsubscribe = ctrl.subscribeSnapshot((snap) => {
    if (!sub.active) return;
    sub.listener(cachedCloneAndFreeze(sub.snapshotCache, snap));
  });
}

function setActiveHostContext(next: ActiveHostContext | null): void {
  activeHostContext = next;
  activeHostContextSignal.set(next);
  for (const sub of Array.from(liveSnapshotSubscriptions)) {
    attachLiveSnapshotSubscription(sub, next?.store ?? null);
  }
}

function isExternalRegistrationAllowed(expectedEpoch: number): boolean {
  if (activeHostContext === null) return false;
  if (expectedEpoch === runtimeEpoch) return true;
  return activeInstallRuntimeEpoch !== null && activeInstallRuntimeEpoch === runtimeEpoch;
}

function createExternalHostApi(
  expectedEpoch: number,
  fallbackPlatform: PluginHostPlatform,
  fallbackUi: PluginUiKit,
): DangoFbtPluginApi {
  const requireActiveDevices = (): PluginHostDevices => {
    const ctx = activeHostContext;
    if (!ctx) {
      throw new Error("Host extension runtime is not active.");
    }
    return ctx.hostDevices;
  };

  const requireActiveFirmware = (): PluginHostFirmware => {
    const fw = activeHostContext?.hostDevices.firmware;
    if (!fw) {
      throw new Error("Firmware management is unavailable in this session.");
    }
    return fw;
  };

  const requireActiveDevToolsController = (): PluginDevToolsController => {
    const ctrl = activeHostContext?.devToolsController;
    if (!ctrl) {
      throw new Error("DevTools controller is unavailable in this session.");
    }
    return ctrl;
  };

  const liveStore: PluginHostStore = Object.freeze({
    locale: () => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostStore.locale() ?? "";
    },
    themeId: () => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostStore.themeId() ?? "";
    },
    t: (key: string, args?: PluginFluentArgs) => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostStore.t(key, args) ?? key;
    },
    dongles: () => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostStore.dongles() ?? [];
    },
    trackerKeys: () => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostStore.trackerKeys() ?? [];
    },
    tracker: (key: PluginTrackerKey | PluginTrackerKeyId) => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostStore.tracker(key);
    },
    trackingPaused: () => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostStore.trackingPaused() ?? false;
    },
  });

  const liveI18n: PluginHostI18n = Object.freeze({
    locale: () => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostI18n.locale() ?? "";
    },
    t: (key: string, args?: PluginFluentArgs) => {
      recordFailedPreActiveOwners();
      const ctx = activeHostContextSignal();
      if (ctx) return ctx.hostI18n.t(key, args);
      return translateFromPluginCatalogs("en", key, args) ?? key;
    },
    pick: (localized: Readonly<Record<string, string>>, args?: PluginFluentArgs) => {
      recordFailedPreActiveOwners();
      const ctx = activeHostContextSignal();
      if (ctx) return ctx.hostI18n.pick(localized, args);
      return pickPluginLocalizedText(localized, "en", args) ?? "";
    },
    registerCatalog: (pluginId: string, bundles: PluginI18nCatalog) => {
      recordFailedPreActiveOwners();
      if (!isExternalRegistrationAllowed(expectedEpoch)) return () => {};
      return withStampContext(true, runtimeEpoch, () =>
        registerPluginI18nCatalog(pluginId, bundles),
      );
    },
  });

  const liveCalibration: PluginHostCalibration = Object.freeze({
    active: () => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostDevices.calibration.active() ?? null;
    },
    start: (target: FrozenTrackerTarget, kind: SensorCalibrationKind) => {
      recordFailedPreActiveOwners();
      return requireActiveDevices().calibration.start(target, kind);
    },
    poll: (sessionId: number) => {
      recordFailedPreActiveOwners();
      return requireActiveDevices().calibration.poll(sessionId);
    },
    stopObservation: (sessionId: number) => {
      recordFailedPreActiveOwners();
      return requireActiveDevices().calibration.stopObservation(sessionId);
    },
  });

  const liveFirmware: PluginHostFirmware = Object.freeze<PluginHostFirmware>({
    candidates: () => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostDevices.firmware?.candidates() ?? [];
    },
    jobs: () => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostDevices.firmware?.jobs() ?? [];
    },
    jobsStale: () => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostDevices.firmware?.jobsStale() ?? false;
    },
    hasActiveJobs: () => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostDevices.firmware?.hasActiveJobs() ?? false;
    },
    discover: () => {
      recordFailedPreActiveOwners();
      return requireActiveFirmware().discover();
    },
    refresh: (receiverSerial?: string | null) => {
      recordFailedPreActiveOwners();
      return requireActiveFirmware().refresh(receiverSerial);
    },
    listRemoteVersions: (channel: RemoteFirmwareChannel) => {
      recordFailedPreActiveOwners();
      return requireActiveFirmware().listRemoteVersions(channel);
    },
    listRemoteArtifacts: (version: RemoteFirmwareVersion) => {
      recordFailedPreActiveOwners();
      return requireActiveFirmware().listRemoteArtifacts(version);
    },
    downloadRemote: (artifact: RemoteFirmwareArtifact) => {
      recordFailedPreActiveOwners();
      return requireActiveFirmware().downloadRemote(artifact);
    },
    stageLocal: (candidate: FirmwareCandidateSnapshot, path: string) => {
      recordFailedPreActiveOwners();
      return requireActiveFirmware().stageLocal(candidate, path);
    },
    discardImage: (imageRef: string, opts?: PluginDeviceCallOptions) => {
      recordFailedPreActiveOwners();
      return requireActiveFirmware().discardImage(imageRef, opts);
    },
    matchLocalBatch: (paths: readonly string[], kind: FirmwareUpdateKind) => {
      recordFailedPreActiveOwners();
      return requireActiveFirmware().matchLocalBatch(paths, kind);
    },
    enqueue: (selections: readonly FirmwareSelection[], opts?: PluginDeviceCallOptions) => {
      recordFailedPreActiveOwners();
      return requireActiveFirmware().enqueue(selections, opts);
    },
    cancelJob: (jobId: number, opts?: PluginDeviceCallOptions) => {
      recordFailedPreActiveOwners();
      return requireActiveFirmware().cancelJob(jobId, opts);
    },
    reconcileActivation: (jobId: number) => {
      recordFailedPreActiveOwners();
      return requireActiveFirmware().reconcileActivation(jobId);
    },
    refreshJobs: () => {
      recordFailedPreActiveOwners();
      return requireActiveFirmware().refreshJobs();
    },
    startUf2Batch: (selection: FirmwareSelection, opts?: PluginDeviceCallOptions) => {
      recordFailedPreActiveOwners();
      const fn = requireActiveFirmware().startUf2Batch;
      if (!fn) throw new Error("UF2 batch flashing is unavailable in this session.");
      return fn(selection, opts);
    },
    stopUf2Batch: (opts?: PluginDeviceCallOptions) => {
      recordFailedPreActiveOwners();
      const fn = requireActiveFirmware().stopUf2Batch;
      if (!fn) throw new Error("UF2 batch flashing is unavailable in this session.");
      return fn(opts);
    },
    uf2BatchStatus: () => {
      recordFailedPreActiveOwners();
      const fn = requireActiveFirmware().uf2BatchStatus;
      if (!fn) throw new Error("UF2 batch flashing is unavailable in this session.");
      return fn();
    },
  });

  const liveDevices: PluginHostDevices = Object.freeze({
    snapshot: () => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostDevices.snapshot();
    },
    busy: () => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostDevices.busy() ?? false;
    },
    inspect: () => {
      recordFailedPreActiveOwners();
      return requireActiveDevices().inspect();
    },
    executeReceiverAction: (
      serial: string,
      action: ReceiverAction,
      opts?: PluginDeviceCallOptions,
    ) => {
      recordFailedPreActiveOwners();
      return requireActiveDevices().executeReceiverAction(serial, action, opts);
    },
    executeTrackerAction: (
      target: FrozenTrackerTarget,
      action: TrackerAction,
      opts?: PluginDeviceCallOptions,
    ) => {
      recordFailedPreActiveOwners();
      return requireActiveDevices().executeTrackerAction(target, action, opts);
    },
    executeBatchTrackerActions: (
      targets: readonly FrozenTrackerTarget[],
      action: TrackerAction,
      opts?: PluginDeviceCallOptions,
    ) => {
      recordFailedPreActiveOwners();
      return requireActiveDevices().executeBatchTrackerActions(targets, action, opts);
    },
    invokeCustom: (
      target: PluginCustomCommandTarget,
      req: PluginCustomCommandRequest,
      opts?: PluginDeviceCallOptions,
    ) => {
      recordFailedPreActiveOwners();
      return requireActiveDevices().invokeCustom(target, req, opts);
    },
    calibration: liveCalibration,
    get firmware() {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostDevices.firmware ? liveFirmware : undefined;
    },
    pendingCalibrationTarget: () => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostDevices.pendingCalibrationTarget() ?? null;
    },
    consumePendingCalibrationTarget: () => {
      recordFailedPreActiveOwners();
      activeHostContext?.hostDevices.consumePendingCalibrationTarget();
    },
    get openCalibrationFor() {
      const ctx = activeHostContextSignal();
      if (!ctx?.hostDevices.openCalibrationFor) return undefined;
      return (persistentId: string) => {
        recordFailedPreActiveOwners();
        activeHostContext?.hostDevices.openCalibrationFor?.(persistentId);
      };
    },
    get openFirmwareFor() {
      const ctx = activeHostContextSignal();
      if (!ctx?.hostDevices.openFirmwareFor) return undefined;
      return (targetId?: string) => {
        recordFailedPreActiveOwners();
        activeHostContext?.hostDevices.openFirmwareFor?.(targetId);
      };
    },
    trackerDisplayName: (persistentId: string) => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostDevices.trackerDisplayName(persistentId) ?? persistentId;
    },
    receiverDisplayName: (serial: string) => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostDevices.receiverDisplayName?.(serial) ?? serial;
    },
    deviceMetadata: () => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostDevices.deviceMetadata?.();
    },
    trackerSummary: (persistentId: string) => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostDevices.trackerSummary?.(persistentId);
    },
    resolveWirelessTrackerTarget: (receiverSerial: string, persistentId: string) => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostDevices.resolveWirelessTrackerTarget?.(receiverSerial, persistentId) ?? null;
    },
    trackerOnlineForCommands: (persistentId: string) => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostDevices.trackerOnlineForCommands?.(persistentId) ?? false;
    },
    trackerKey: (persistentId: string) => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostDevices.trackerKey(persistentId) ?? null;
    },
    trackerVelocity: (persistentId: string) => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostDevices.trackerVelocity(persistentId) ?? 0;
    },
    get onCalibrationPoseSnapshot() {
      const ctx = activeHostContextSignal();
      if (!ctx?.hostDevices.onCalibrationPoseSnapshot) return undefined;
      return (session: CalibrationSessionSnapshot) => {
        recordFailedPreActiveOwners();
        activeHostContext?.hostDevices.onCalibrationPoseSnapshot?.(session);
      };
    },
    get readDirectTcalDump() {
      const ctx = activeHostContextSignal();
      if (!ctx?.hostDevices.readDirectTcalDump) return undefined;
      return async (target: FrozenTrackerTarget) => {
        recordFailedPreActiveOwners();
        const fn = activeHostContext?.hostDevices.readDirectTcalDump;
        if (!fn) {
          throw new Error("Direct T-Cal dump is unavailable in this session.");
        }
        return await fn(target);
      };
    },
    onSnapshot: (
      pluginId: string,
      listener: (snapshot: DeviceManagementSnapshot | undefined) => void,
    ): (() => void) => {
      recordFailedPreActiveOwners();
      if (!isExternalRegistrationAllowed(expectedEpoch)) return () => {};
      const sub: LiveSnapshotSubscription = {
        pluginId,
        listener,
        snapshotCache: new WeakMap(),
        active: true,
        currentUnsubscribe: null,
      };
      liveSnapshotSubscriptions.add(sub);
      let unregisterCleanup: (() => void) | null = null;
      const teardown = () => {
        if (!sub.active) return;
        sub.active = false;
        sub.currentUnsubscribe?.();
        sub.currentUnsubscribe = null;
        liveSnapshotSubscriptions.delete(sub);
        unregisterCleanup?.();
        unregisterCleanup = null;
      };
      unregisterCleanup = withStampContext(true, runtimeEpoch, () =>
        registerPluginCleanup(pluginId, teardown),
      );
      attachLiveSnapshotSubscription(sub, activeHostContext?.store ?? null);
      return teardown;
    },
  });

  const liveDevToolsController: PluginDevToolsController = Object.freeze<PluginDevToolsController>({
    hidLog: () => activeHostContextSignal()?.devToolsController?.hidLog() ?? null,
    hidRecordingPending: () => activeHostContextSignal()?.devToolsController?.hidRecordingPending?.() ?? false,
    hidRecordingActive: () => activeHostContextSignal()?.devToolsController?.hidRecordingActive?.() ?? false,
    rawCaptureSources: () => activeHostContextSignal()?.devToolsController?.rawCaptureSources() ?? [],
    rawCapture: () => activeHostContextSignal()?.devToolsController?.rawCapture() ?? null,
    capturePending: () => activeHostContextSignal()?.devToolsController?.capturePending() ?? false,
    rawCaptureSummary: () => activeHostContextSignal()?.devToolsController?.rawCaptureSummary() ?? null,
    vqfReplay: () => activeHostContextSignal()?.devToolsController?.vqfReplay() ?? null,
    vqfLoadPending: () => activeHostContextSignal()?.devToolsController?.vqfLoadPending() ?? false,
    vqfExporting: () => activeHostContextSignal()?.devToolsController?.vqfExporting() ?? false,
    chartPoints: () => activeHostContextSignal()?.devToolsController?.chartPoints() ?? [],
    drift: () => activeHostContextSignal()?.devToolsController?.drift() ?? null,
    busy: () => activeHostContextSignal()?.devToolsController?.busy() ?? false,
    error: () => activeHostContextSignal()?.devToolsController?.error() ?? null,
    rawCaptureStartedAtMs: () => activeHostContextSignal()?.devToolsController?.rawCaptureStartedAtMs() ?? null,
    rawCaptureEndedAtMs: () => activeHostContextSignal()?.devToolsController?.rawCaptureEndedAtMs() ?? null,
    vqfInitialSettings: () => activeHostContextSignal()?.devToolsController?.vqfInitialSettings() ?? null,
    vqfDraft: () => activeHostContextSignal()?.devToolsController?.vqfDraft() ?? null,
    setVqfDraft: (draft) => activeHostContext?.devToolsController?.setVqfDraft(draft),
    vqfEmptyParam: () => activeHostContextSignal()?.devToolsController?.vqfEmptyParam() ?? null,
    setVqfEmptyParam: (param) => activeHostContext?.devToolsController?.setVqfEmptyParam(param),
    queryHidLog: (filter) => requireActiveDevToolsController().queryHidLog(filter),
    exportHidLogRecent: (path) => requireActiveDevToolsController().exportHidLogRecent(path),
    startHidLogRecording: (path) => requireActiveDevToolsController().startHidLogRecording(path),
    stopHidLogRecording: () => requireActiveDevToolsController().stopHidLogRecording(),
    listRawCaptureSources: () => requireActiveDevToolsController().listRawCaptureSources(),
    startRawCapture: (source, target, path) =>
      requireActiveDevToolsController().startRawCapture(source, target, path),
    pollRawCapture: () => requireActiveDevToolsController().pollRawCapture(),
    stopRawCapture: () => requireActiveDevToolsController().stopRawCapture(),
    loadVqfRecording: (path) => requireActiveDevToolsController().loadVqfRecording(path),
    pollVqfReplay: () => requireActiveDevToolsController().pollVqfReplay(),
    selectVqfTrack: (index) => requireActiveDevToolsController().selectVqfTrack(index),
    updateVqfSettings: (settings) => requireActiveDevToolsController().updateVqfSettings(settings),
    vqfChartPoints: (maxPoints) => requireActiveDevToolsController().vqfChartPoints(maxPoints),
    vqfDrift: (...interval) => requireActiveDevToolsController().vqfDrift(...interval),
    importVqfPreset: (path) => requireActiveDevToolsController().importVqfPreset(path),
    exportVqfPreset: (path) => requireActiveDevToolsController().exportVqfPreset(path),
    exportVqfZip: (path) => requireActiveDevToolsController().exportVqfZip(path),
    stopActiveCaptures: () => {
      const ctrl = requireActiveDevToolsController();
      return ctrl.stopActiveCaptures ? ctrl.stopActiveCaptures() : Promise.resolve();
    },
  });

  const liveDevTools: PluginHostDevTools = Object.freeze({
    developerMode: () => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostDevTools?.developerMode() ?? false;
    },
    acquire: (pluginId: string): PluginDevToolsController => {
      recordFailedPreActiveOwners();
      if (classifyPluginTier(pluginId) !== "official") {
        throw new Error(
          `DevTools access denied for "${pluginId}": requires an active official DangoVR extension.`,
        );
      }
      if (activeHostContext) {
        devToolsAcquiredEpoch = activeHostContext.epoch;
      }
      return liveDevToolsController;
    },
  });

  const wrapExternalRegister = <T>(register: (item: T) => () => void) => (item: T): (() => void) => {
    recordFailedPreActiveOwners();
    if (!isExternalRegistrationAllowed(expectedEpoch)) return () => {};
    return withStampContext(true, runtimeEpoch, () => register(item));
  };

  return {
    get apiVersion() {
      recordFailedPreActiveOwners();
      return PLUGIN_HOST_API_VERSION;
    },
    get platform() {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostPlatform ?? fallbackPlatform;
    },
    get store() {
      recordFailedPreActiveOwners();
      return liveStore;
    },
    get ui() {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostUi ?? fallbackUi;
    },
    get i18n() {
      recordFailedPreActiveOwners();
      return liveI18n;
    },
    get devices() {
      recordFailedPreActiveOwners();
      return liveDevices;
    },
    get devtools() {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostDevTools ? liveDevTools : undefined;
    },
    isExtensionActive: (id: string) => {
      recordFailedPreActiveOwners();
      return isExtensionActive(id);
    },
    registerDonglePanel: wrapExternalRegister(registerDonglePanel),
    registerTrackerPanel: wrapExternalRegister(registerTrackerPanel),
    registerSettingsPanel: wrapExternalRegister(registerSettingsPanel),
    registerNavPage: wrapExternalRegister(registerNavPage),
    registerDevicesWorkspaceTab: wrapExternalRegister(registerDevicesWorkspaceTab),
    registerFirmwarePanel: wrapExternalRegister(registerFirmwarePanel),
    registerReceiverMenuAction: wrapExternalRegister(registerReceiverMenuAction),
    registerReceiverQuickAction: wrapExternalRegister(registerReceiverQuickAction),
    registerTrackerMenuAction: wrapExternalRegister(registerTrackerMenuAction),
    registerQuickCommand: wrapExternalRegister(registerQuickCommand),
    registerPluginMetadata: (meta: PluginMetadata): (() => void) => {
      recordFailedPreActiveOwners();
      if (!isExternalRegistrationAllowed(expectedEpoch)) return () => {};
      const pluginId = typeof meta?.pluginId === "string" ? meta.pluginId.trim() : "";
      if (!pluginId || pluginId !== meta.pluginId) {
        throw new Error("Plugin metadata requires a non-empty trimmed pluginId.");
      }
      if (activeInstallRuntimeEpoch === null) {
        const listed = safeListExtensions();
        if (
          !listed.some(
            (ext) => ext.id === pluginId && (ext.state === "running" || ext.state === "trial"),
          )
        ) {
          throw new Error(
            `Plugin metadata pluginId "${pluginId}" does not match any active loaded extension.`,
          );
        }
      }
      const existing = pluginMetadataMapSignal().get(pluginId);
      if (existing) {
        const existingMeta = registrationMeta.get(existing);
        const nextRestoredPhase = isRestoredInstallPhase(pluginId);
        const allowedUpgradeReplacement =
          activeInstallRuntimeEpoch !== null
          && activeInstallPreSeq !== null
          && (existingMeta === undefined
            || existingMeta.seq <= activeInstallPreSeq
            || existingMeta.restoredPhase !== nextRestoredPhase);
        if (!allowedUpgradeReplacement) {
          throw new Error(
            `Plugin metadata for "${pluginId}" is already owned by an active registration (cannot overwrite until disposed).`,
          );
        }
      }
      return withStampContext(true, runtimeEpoch, () => registerPluginMetadata(meta));
    },
    unregister: (id: string) => {
      recordFailedPreActiveOwners();
      if (!isExternalRegistrationAllowed(expectedEpoch)) return;
      unregisterPluginPanel(id);
    },
  };
}

function disposeAllExternalHostedRegistrations(): void {
  const touchedOwners = new Set<string>();
  const isNotExternal = (entry: object): boolean => registrationMeta.get(entry)?.externalHosted !== true;
  const collectExternal = <T extends { readonly pluginId: string }>(list: readonly T[]) => {
    for (const entry of list) {
      if (!isNotExternal(entry)) touchedOwners.add(entry.pluginId);
    }
  };
  for (const list of allSlotLists()) collectExternal(list);
  for (const entry of pluginMetadataMapSignal().values()) {
    if (!isNotExternal(entry)) touchedOwners.add(entry.pluginId);
  }
  collectExternal(i18nCatalogsSignal());

  for (const [owner, scope] of Array.from(pluginScopes.entries())) {
    const callbacks: (() => void)[] = [];
    for (const [fn, meta] of Array.from(scope.cleanups.entries())) {
      if (meta.externalHosted) {
        scope.cleanups.delete(fn);
        callbacks.push(fn);
        touchedOwners.add(owner);
      }
    }
    runCallbacksSafely(callbacks);
  }

  donglePanelsSignal.update((list) => list.filter(isNotExternal));
  trackerPanelsSignal.update((list) => list.filter(isNotExternal));
  settingsPanelsSignal.update((list) => list.filter(isNotExternal));
  navPagesSignal.update((list) => list.filter(isNotExternal));
  devicesWorkspaceTabsSignal.update((list) => list.filter(isNotExternal));
  firmwarePanelsSignal.update((list) => list.filter(isNotExternal));
  receiverMenuActionsSignal.update((list) => list.filter(isNotExternal));
  receiverQuickActionsSignal.update((list) => list.filter(isNotExternal));
  trackerMenuActionsSignal.update((list) => list.filter(isNotExternal));
  quickCommandsSignal.update((list) => list.filter(isNotExternal));
  pluginMetadataMapSignal.update((map) => {
    let changed = false;
    for (const entry of map.values()) {
      if (!isNotExternal(entry)) {
        changed = true;
        break;
      }
    }
    if (!changed) return map;
    const next = new Map<string, PluginMetadata>();
    for (const [id, entry] of map.entries()) {
      if (isNotExternal(entry)) next.set(id, entry);
    }
    return next;
  });
  i18nCatalogsSignal.update((list) => list.filter(isNotExternal));

  for (const owner of touchedOwners) {
    syncScopeSlots(owner);
  }
}

function triggerDevToolsCaptureShutdown(
  rawDevTools: DevToolsController,
  opEpoch: number,
): Promise<void> {
  const stopFn = rawDevTools.stopActiveCaptures;
  if (!stopFn) return Promise.resolve();
  return stopFn().then(
    () => {
      if (runtimeEpoch === opEpoch) {
        devToolsCaptureShutdownErrorSignal.set(null);
      }
    },
    (error) => {
      if (runtimeEpoch === opEpoch) {
        hostDevToolsShutdownFailedForOutage = true;
        const message = formatActivationError(error) || "Failed to stop active DevTools captures.";
        devToolsCaptureShutdownErrorSignal.set(message);
      }
      console.error(
        "Failed to stop active DevTools captures when SlimeNRF Manager became inactive:",
        error,
      );
    },
  );
}

function ensureDevToolsDependencyWatcher(): void {
  if (devToolsDependencyWatcherInstalled) return;
  devToolsDependencyWatcherInstalled = true;
  effect(() => {
    const ctx = activeHostContextSignal();
    const rawDevTools = ctx?.rawDevTools;
    if (!ctx || !rawDevTools) return;

    const managerActive = isExtensionActive(SLIMENRF_EXTENSION_ID);
    if (managerActive) {
      hostDevToolsShutdownFailedForOutage = false;
      return;
    }

    const hidPending = rawDevTools.hidRecordingPending?.() === true;
    const hidActive =
      rawDevTools.hidRecordingActive?.() === true
      || rawDevTools.hidLog()?.recording === true;
    const rawPending = rawDevTools.capturePending();
    const rawActive =
      rawDevTools.rawCapture() !== null
      || (rawDevTools.rawCaptureStartedAtMs() !== null && rawDevTools.rawCaptureEndedAtMs() === null);

    if (devToolsAcquiredEpoch !== ctx.epoch) return;
    if (!hidPending && !hidActive && !rawPending && !rawActive) return;
    if (hostDevToolsShutdownFailedForOutage) return;

    const opEpoch = ctx.epoch;
    void untracked(() => triggerDevToolsCaptureShutdown(rawDevTools, opEpoch));
  });
}

function releaseHostExtensionsInternal(): void {
  runtimeEpoch += 1;
  devToolsAcquiredEpoch = null;
  hostDevToolsShutdownFailedForOutage = false;
  devToolsCaptureShutdownErrorSignal.set(null);
  setActiveHostContext(null);
  activationPromise = null;
  activatedStore = null;
  activeInstallPreSeq = null;
  activeInstallPreActiveIds = null;
  activeInstallRestoredIds = null;
  activeInstallTouchedMetadataIds = null;
  activeInstallRuntimeEpoch = null;
  lifecycleQueue = Promise.resolve();
  inFlightLifecycleCountSignal.set(0);
}

/**
 * Activates any NSH extension packages loaded into the runtime and hands them
 * the DangoFBT host API (`2.0`). Safe to call repeatedly; shares one activation
 * promise per active `store` instance.
 */
export function activateHostExtensions(
  store: EngineStore,
  options?: ActivateHostExtensionsOptions,
): Promise<readonly NshExtensionActivation[]> {
  const skipExternal = options?.skipExternal === true && activeExtensionsRuntime === Extensions;
  if (activationPromise && activatedStore === store) {
    if (!skipExternal) {
      refreshLoadedNshExtensions();
    }
    return activationPromise;
  }
  if (activatedStore !== null && activatedStore !== store) {
    releaseHostExtensionsInternal();
  }
  activatedStore = store;
  if (!skipExternal) {
    refreshLoadedNshExtensions();
  }
  runtimeEpoch += 1;
  const myEpoch = runtimeEpoch;
  const endLifecycle = beginLifecycleTransition(myEpoch);
  const capabilities = getPlatformCapabilities();
  const hostPlatform = createPluginHostPlatform(capabilities);
  const hostStore = createPluginHostStore(store);
  const hostUi = options?.ui ?? createPluginUiHost({
    renderCalibrationPreview3D: options?.renderCalibrationPreview3D,
  });
  const hostI18n = createPluginHostI18n(store);
  const hostDevices = createPluginHostDevices(store, options);
  const devToolsController = capabilities.developerRawTools && store.devTools
    ? createFrozenDevToolsController(store.devTools)
    : undefined;
  const hostDevTools = capabilities.developerRawTools && store.devTools
    ? createPluginHostDevTools(store.devTools, options?.developerMode ?? (() => false))
    : undefined;

  const ctx: ActiveHostContext = {
    epoch: myEpoch,
    store,
    hostPlatform,
    hostStore,
    hostUi,
    hostI18n,
    hostDevices,
    hostDevTools,
    devToolsController,
    rawDevTools: capabilities.developerRawTools ? store.devTools : undefined,
  };
  setActiveHostContext(ctx);
  ensureDevToolsDependencyWatcher();
  void hydratePluginMetadataCache();

  const externalApi = createExternalHostApi(myEpoch, hostPlatform, hostUi);
  activationPromise = (async () => {
    try {
      let externalResults: NshExtensionActivation[] = [];
      if (!skipExternal) {
        try {
          const raw = await activeExtensionsRuntime.activate(externalApi);
          if (myEpoch !== runtimeEpoch) return [];
          externalResults = raw.map((item) => ({
            id: item.id,
            ok: item.ok,
            error: item.ok ? undefined : formatActivationError(item.error),
          }));
          for (const entry of externalResults) {
            if (!entry.ok) unregisterPluginByOwner(entry.id);
          }
          activationResultsSignal.set(externalResults);
        } catch (error) {
          if (myEpoch !== runtimeEpoch) return [];
          externalResults = [
            { id: "nsh-extensions", ok: false, error: formatActivationError(error) },
          ];
          activationResultsSignal.set(externalResults);
        }
      }

      if (myEpoch !== runtimeEpoch) return [];
      if (!skipExternal) {
        refreshLoadedNshExtensions();
      }
      return externalResults;
    } finally {
      endLifecycle();
    }
  })();
  return activationPromise;
}

/**
 * Releases host extension activation state when the matching `store` unmounts
 * (used by test harnesses that inject a mock `AppProps.bridge`).
 */
export function releaseHostExtensionsForStore(store: EngineStore): void {
  if (activatedStore !== store) return;
  releaseHostExtensionsInternal();
}

async function installHostExtensionLocked(
  bytes: Uint8Array,
  opEpoch: number,
  options: { readonly source: InstallHostExtensionSource; readonly storage?: StorageLike },
): Promise<NshExtensionActivation> {
  assertLifecycleEpoch(opEpoch);
  const preInstallSeq = registrationSeq;
  const preRefs = captureOwnerRefsSnapshot();
  const preMetadataMap = new Map(pluginMetadataMapSignal());
  const preCachedMetadataMap = new Map(untracked(() => cachedPluginMetadataSignal()));
  const preMutatedMetadataIds = new Set(metadataCacheMutatedIds);
  const preActiveIds = new Set(
    safeListExtensions()
      .filter((ext) => ext.state === "running" || ext.state === "trial")
      .map((ext) => ext.id),
  );
  const restoredIds = new Set<string>();
  const touchedMetadataIds = new Set<string>();
  activeInstallPreSeq = preInstallSeq;
  activeInstallPreActiveIds = preActiveIds;
  activeInstallRestoredIds = restoredIds;
  activeInstallTouchedMetadataIds = touchedMetadataIds;
  activeInstallRuntimeEpoch = opEpoch;

  let installedTargetId: string | null = null;
  const restoreForeignMetadata = () => {
    if (opEpoch !== runtimeEpoch) return;
    const foreignOwners = new Set<string>();
    for (const id of touchedMetadataIds) {
      if (id !== installedTargetId) foreignOwners.add(id);
    }
    const currentLive = untracked(() => pluginMetadataMapSignal());
    for (const [id, entry] of currentLive.entries()) {
      if (id === installedTargetId) continue;
      if ((registrationMeta.get(entry)?.seq ?? 0) > preInstallSeq) {
        foreignOwners.add(id);
      }
    }
    for (const [id, prevEntry] of preMetadataMap.entries()) {
      if (id === installedTargetId) continue;
      if (currentLive.get(id) !== prevEntry) {
        foreignOwners.add(id);
      }
    }
    if (foreignOwners.size === 0) return;

    pluginMetadataMapSignal.update((map) => {
      let changed = false;
      const next = new Map(map);
      for (const owner of foreignOwners) {
        const prevEntry = preMetadataMap.get(owner);
        const curEntry = next.get(owner);
        if (prevEntry !== undefined) {
          if (curEntry !== prevEntry) {
            next.set(owner, prevEntry);
            changed = true;
          }
        } else if (curEntry !== undefined) {
          next.delete(owner);
          changed = true;
        }
      }
      return changed ? next : map;
    });
    for (const owner of foreignOwners) {
      syncScopeSlots(owner);
      if (!preMutatedMetadataIds.has(owner)) {
        metadataCacheMutatedIds.delete(owner);
      }
    }

    let cacheChanged = false;
    cachedPluginMetadataSignal.update((map) => {
      const next = new Map(map);
      for (const owner of foreignOwners) {
        const prevCached = preCachedMetadataMap.get(owner);
        const curCached = next.get(owner);
        if (prevCached !== undefined) {
          if (!cachedMetadataEntryEqual(curCached, prevCached)) {
            next.set(owner, prevCached);
            cacheChanged = true;
          }
        } else if (curCached !== undefined) {
          next.delete(owner);
          cacheChanged = true;
        }
      }
      return cacheChanged ? next : map;
    });
    if (cacheChanged) {
      void enqueuePluginMetadataCachePersist(options.storage);
    }
  };

  let raw: ExtensionActivation;
  try {
    try {
      raw = await activeExtensionsRuntime.install(bytes);
      installedTargetId = raw.id;
    } catch (error) {
      assertLifecycleEpoch(opEpoch);
      refreshLoadedNshExtensions();
      throw error;
    }
  } finally {
    if (activeInstallRuntimeEpoch === opEpoch) {
      activeInstallPreSeq = null;
      activeInstallPreActiveIds = null;
      activeInstallRestoredIds = null;
      activeInstallTouchedMetadataIds = null;
      activeInstallRuntimeEpoch = null;
    }
    restoreForeignMetadata();
  }
  assertLifecycleEpoch(opEpoch);

  if (raw.ok) {
    // Retain only registrations from the newly activated generation (seq > preInstallSeq),
    // pruning any stale pre-upgrade slots/cleanups if the previous version omitted a disposer.
    filterOwnerSlotsByMeta(raw.id, (meta) => (meta?.seq ?? 0) > preInstallSeq);
    pruneOwnerCleanupsByMeta(raw.id, (meta) => meta.seq > preInstallSeq);
    syncScopeSlots(raw.id);
    if (!pluginMetadataMapSignal().has(raw.id)) {
      await deleteCachedPluginMetadata(raw.id, options.storage);
    }
    const activation: NshExtensionActivation = { id: raw.id, ok: true };
    upsertActivationResult(activation);
    refreshLoadedNshExtensions();
    if (options.source === "manual" && isOfficialExtensionId(raw.id)) {
      await clearOfficialExtensionUninstalled(raw.id, options.storage);
    }
    return activation;
  }

  const afterList = refreshLoadedNshExtensions();
  const stillActive = afterList.some(
    (ext) => ext.id === raw.id && (ext.state === "running" || ext.state === "trial"),
  );
  const sawRestoredInvocation = restoredIds.has(raw.id);

  if (!stillActive) {
    unregisterPluginByOwner(raw.id);
    const prevCached = preCachedMetadataMap.get(raw.id);
    if (prevCached) {
      cachedPluginMetadataSignal.update((map) => {
        const next = new Map(map);
        next.set(raw.id, prevCached);
        return next;
      });
      void enqueuePluginMetadataCachePersist(options.storage);
    } else {
      await deleteCachedPluginMetadata(raw.id, options.storage);
    }
    upsertActivationResult({
      id: raw.id,
      ok: false,
      error: formatActivationError(raw.error),
    });
  } else if (sawRestoredInvocation || ownerHasActivitySince(raw.id, preInstallSeq, preRefs)) {
    // Failed upgrade where NSH disposed the prior generation, ran the failing candidate,
    // and then re-activated the previous generation (`restoredPhase === true`).
    // Retain ONLY the live restored generation — never resurrect disposed pre-install
    // closures, never let a failing candidate's slots survive, and prune obsolete
    // pre-upgrade slots even when the restored run registered zero panels.
    filterOwnerSlotsByMeta(
      raw.id,
      (meta) => meta !== undefined && meta.seq > preInstallSeq && meta.restoredPhase,
    );
    pruneOwnerCleanupsByMeta(raw.id, (meta) => meta.seq > preInstallSeq && meta.restoredPhase);
    syncScopeSlots(raw.id);
    if (!pluginMetadataMapSignal().has(raw.id)) {
      const prevCached = preCachedMetadataMap.get(raw.id);
      if (prevCached) {
        cachedPluginMetadataSignal.update((map) => {
          const next = new Map(map);
          next.set(raw.id, prevCached);
          return next;
        });
        void enqueuePluginMetadataCachePersist(options.storage);
      } else {
        await deleteCachedPluginMetadata(raw.id, options.storage);
      }
    }
    // The previous generation is confirmed restored and active again; clear any
    // earlier failed activation status (e.g. from a prior failed uninstall).
    upsertActivationResult({ id: raw.id, ok: true });
  }
  // Otherwise NSH rejected the replacement before disposing or running anything (e.g.
  // module import/export validation failed with `kept_previous = true`): leave the
  // untouched working generation intact.

  throw toActivationError(raw.error, raw.id);
}

/**
 * Hot-installs or hot-upgrades a signed `.nshpkg` extension package via NSH `0.11.1`
 * without restarting the app. Ensures `activateHostExtensions()` has run first,
 * prunes stale pre-upgrade slots if an old version omitted cleanup, clears any
 * explicit-uninstall marker for `dev.dangovr.dangofbt.*` extensions on manual install success,
 * and cleans up or preserves restored generations when activation fails.
 */
export async function installHostExtension(
  bytes: Uint8Array,
  store?: EngineStore,
  options?: InstallHostExtensionOptions,
): Promise<NshExtensionActivation> {
  const source: InstallHostExtensionSource = options?.source ?? "manual";
  const endUserMutation = source !== "bundled" ? beginUserExtensionLifecycleMutation() : null;
  try {
    let opEpoch: number;
    let initPromise: Promise<readonly NshExtensionActivation[]>;
    if (!activationPromise) {
      const resolvedStore = store ?? activatedStore;
      if (!resolvedStore) {
        throw new Error("Host extensions must be activated before installing an extension.");
      }
      initPromise = activateHostExtensions(resolvedStore);
      opEpoch = runtimeEpoch;
    } else {
      opEpoch = runtimeEpoch;
      initPromise = activationPromise;
    }

    const endLifecycle = beginLifecycleTransition(opEpoch);
    try {
      await initPromise;
      assertLifecycleEpoch(opEpoch);

      return await enqueueLifecycle(() =>
        installHostExtensionLocked(bytes, opEpoch, { source, storage: options?.storage }),
      );
    } finally {
      endLifecycle();
    }
  } finally {
    endUserMutation?.();
  }
}

/**
 * Hot-uninstalls an extension via NSH `0.11.1` without restarting the app.
 * Always runs `unregisterPluginByOwner(id)` afterward so even extensions that
 * omit a cleanup disposer leave zero orphan nav pages, panels, or callbacks.
 *
 * NSH `0.11.1` runs the plugin's disposer before attempting filesystem removal
 * and does not reactivate the plugin if filesystem removal fails; when `id`
 * remains in `Extensions.list()` after a rejection, we tear down any half-disposed
 * host slots and record a failed runtime activation state so the UI truthfully
 * marks the extension as Failed rather than Running with missing UI.
 */
export async function uninstallHostExtension(
  id: string,
  options?: UninstallHostExtensionOptions,
): Promise<void> {
  const preserveCache =
    options?.preserveMetadataCache === true || (preservingMetadataCacheCounts.get(id) ?? 0) > 0;
  const endUserMutation = beginUserExtensionLifecycleMutation();
  try {
    const opEpoch = runtimeEpoch;
    const pendingActivation = activationPromise;
    const endLifecycle = beginLifecycleTransition(opEpoch);
    try {
      if (pendingActivation) {
        await pendingActivation;
        assertLifecycleEpoch(opEpoch);
      }

      await enqueueLifecycle(async () => {
        assertLifecycleEpoch(opEpoch);
        try {
          await activeExtensionsRuntime.uninstall(id);
        } catch (error) {
          assertLifecycleEpoch(opEpoch);
          const after = refreshLoadedNshExtensions();
          unregisterPluginByOwner(id);
          if (after.some((ext) => ext.id === id)) {
            upsertActivationResult({
              id,
              ok: false,
              error: formatActivationError(error) || `Failed to uninstall extension "${id}".`,
            });
          } else {
            if (!preserveCache) {
              await deleteCachedPluginMetadata(id, options?.storage);
            }
            removeActivationResult(id);
          }
          throw error;
        }

        assertLifecycleEpoch(opEpoch);
        installedExtensionsSignal.update((list) => list.filter((e) => e.id !== id));
        unregisterPluginByOwner(id);
        if (!preserveCache) {
          await deleteCachedPluginMetadata(id, options?.storage);
        }
        removeActivationResult(id);
        refreshLoadedNshExtensions();
      });
    } finally {
      endLifecycle();
    }
  } finally {
    endUserMutation();
  }
}

async function readDisabledIdSet(
  listDisabledExtensions?: () => Promise<readonly { readonly id: string }[]>,
): Promise<ReadonlySet<string> | null> {
  const disabledIds = new Set<string>();
  if (!listDisabledExtensions) return disabledIds;
  try {
    const disabled = await listDisabledExtensions();
    if (Array.isArray(disabled)) {
      for (const entry of disabled) {
        if (entry && typeof entry.id === "string" && entry.id.length > 0) {
          disabledIds.add(entry.id);
        }
      }
    }
    return disabledIds;
  } catch (error) {
    console.warn(
      "Bundled extension preinstall aborted: failed to list disabled extensions:",
      error,
    );
    return null;
  }
}

/**
 * Preinstalls or upgrades official `dev.dangovr.dangofbt.*` bundled `.nshpkg` packages on launch
 * while honoring disabled extensions, explicit user uninstalls, previously preinstalled
 * builds, and concurrent user lifecycle mutations.
 */
export async function preinstallBundledExtensions(
  store: EngineStore,
  deps: PreinstallBundledExtensionsDeps,
): Promise<PreinstallBundledExtensionsResult> {
  const installedIds: string[] = [];
  const skippedIds: string[] = [];
  const failed: Array<{ id: string; error: string }> = [];

  let opEpoch: number;
  try {
    if (!activationPromise || activatedStore !== store) {
      const init = activateHostExtensions(store);
      opEpoch = runtimeEpoch;
      await init;
    } else {
      opEpoch = runtimeEpoch;
      await activationPromise;
    }
  } catch (error) {
    console.warn("Bundled extension preinstall skipped: host activation failed:", error);
    return { installedIds, skippedIds, failed };
  }
  if (opEpoch !== runtimeEpoch) {
    return { installedIds, skippedIds, failed };
  }

  let bundled: readonly BundledExtensionEntry[];
  try {
    bundled = await deps.listBundledExtensions();
  } catch (error) {
    console.warn("Bundled extension preinstall aborted: failed to list bundled extensions:", error);
    return { installedIds, skippedIds, failed };
  }
  if (opEpoch !== runtimeEpoch) {
    return { installedIds, skippedIds, failed };
  }

  const disabledIds = await readDisabledIdSet(deps.listDisabledExtensions);
  if (!disabledIds || opEpoch !== runtimeEpoch) {
    return { installedIds, skippedIds, failed };
  }

  refreshLoadedNshExtensions();
  const preinstalledBuildsRes = await readPreinstalledExtensionBuildsResult(deps.storage);
  if (!preinstalledBuildsRes.ok) {
    console.warn(
      "Bundled extension preinstall aborted: failed to read preinstalled extension builds:",
      preinstalledBuildsRes.error,
    );
    return { installedIds, skippedIds, failed };
  }
  const uninstalledOfficialRes = await readUninstalledOfficialExtensionsResult(deps.storage);
  if (!uninstalledOfficialRes.ok) {
    console.warn(
      "Bundled extension preinstall aborted: failed to read uninstalled official extensions:",
      uninstalledOfficialRes.error,
    );
    return { installedIds, skippedIds, failed };
  }
  if (opEpoch !== runtimeEpoch) {
    return { installedIds, skippedIds, failed };
  }

  const preinstalledBuilds = { ...preinstalledBuildsRes.value };
  const uninstalledOfficial = new Set(uninstalledOfficialRes.value);

  if (!Array.isArray(bundled) || bundled.length === 0) {
    return { installedIds, skippedIds, failed };
  }

  for (const entry of bundled) {
    if (opEpoch !== runtimeEpoch) break;
    if (
      !entry
      || typeof entry.id !== "string"
      || !isOfficialExtensionId(entry.id)
      || typeof entry.build !== "number"
      || !Number.isInteger(entry.build)
      || entry.build < 1
    ) {
      if (entry && typeof entry.id === "string" && entry.id.length > 0) {
        skippedIds.push(entry.id);
      }
      continue;
    }

    if (disabledIds.has(entry.id)) {
      skippedIds.push(entry.id);
      continue;
    }

    const installed = installedExtensions().find((ext) => ext.id === entry.id);
    const prevPreinstalledBuild = preinstalledBuilds[entry.id] ?? 0;

    if (installed && installed.build >= entry.build) {
      if (installed.state === "running") {
        const nextBuild = prevPreinstalledBuild > installed.build
          ? installed.build
          : Math.max(prevPreinstalledBuild, entry.build);
        if (nextBuild !== prevPreinstalledBuild) {
          preinstalledBuilds[entry.id] = nextBuild;
          const writeRes = await writePreinstalledExtensionBuilds(preinstalledBuilds, deps.storage);
          if (!writeRes.ok) {
            console.warn(
              `Failed to persist preinstalled build for "${entry.id}":`,
              writeRes.error,
            );
          }
        }
      }
      skippedIds.push(entry.id);
      continue;
    }

    if (!installed && (uninstalledOfficial.has(entry.id) || prevPreinstalledBuild >= entry.build)) {
      skippedIds.push(entry.id);
      continue;
    }

    if (activeUserLifecycleMutations > 0) {
      skippedIds.push(entry.id);
      continue;
    }
    const preReadMutationSeq = userLifecycleMutationSeq;

    let bytes: Uint8Array;
    try {
      bytes = await deps.readBundledExtensionBytes(entry.id);
    } catch (error) {
      if (opEpoch !== runtimeEpoch) break;
      const message = formatActivationError(error);
      console.warn(`Failed to preinstall bundled extension "${entry.id}":`, error);
      failed.push({ id: entry.id, error: message });
      continue;
    }
    if (opEpoch !== runtimeEpoch) break;

    const endLifecycle = beginLifecycleTransition(opEpoch);
    let outcome: "installed" | "skipped" | "aborted" | "failed" = "skipped";
    try {
      outcome = await enqueueLifecycle(async (): Promise<"installed" | "skipped" | "aborted" | "failed"> => {
        if (opEpoch !== runtimeEpoch) return "aborted";
        if (userLifecycleMutationSeq !== preReadMutationSeq || activeUserLifecycleMutations > 0) {
          return "skipped";
        }

        const liveDisabledIds = await readDisabledIdSet(deps.listDisabledExtensions);
        if (!liveDisabledIds || opEpoch !== runtimeEpoch) return "aborted";
        if (userLifecycleMutationSeq !== preReadMutationSeq || activeUserLifecycleMutations > 0) {
          return "skipped";
        }
        if (liveDisabledIds.has(entry.id)) {
          return "skipped";
        }

        const liveBuildsRes = await readPreinstalledExtensionBuildsResult(deps.storage);
        if (!liveBuildsRes.ok) {
          console.warn(
            "Bundled extension preinstall aborted before install: failed to read preinstalled extension builds:",
            liveBuildsRes.error,
          );
          return "aborted";
        }
        const liveUninstalledRes = await readUninstalledOfficialExtensionsResult(deps.storage);
        if (!liveUninstalledRes.ok) {
          console.warn(
            "Bundled extension preinstall aborted before install: failed to read uninstalled official extensions:",
            liveUninstalledRes.error,
          );
          return "aborted";
        }
        if (opEpoch !== runtimeEpoch) return "aborted";
        if (userLifecycleMutationSeq !== preReadMutationSeq || activeUserLifecycleMutations > 0) {
          return "skipped";
        }

        const liveInstalled = refreshLoadedNshExtensions().find((ext) => ext.id === entry.id);
        const liveBuilds = { ...liveBuildsRes.value };
        const livePrevBuild = liveBuilds[entry.id] ?? 0;
        if (liveInstalled && liveInstalled.build >= entry.build) {
          if (liveInstalled.state === "running") {
            const nextBuild = livePrevBuild > liveInstalled.build
              ? liveInstalled.build
              : Math.max(livePrevBuild, entry.build);
            if (nextBuild !== livePrevBuild) {
              liveBuilds[entry.id] = nextBuild;
              preinstalledBuilds[entry.id] = nextBuild;
              const writeRes = await writePreinstalledExtensionBuilds(liveBuilds, deps.storage);
              if (!writeRes.ok) {
                console.warn(
                  `Failed to persist preinstalled build for "${entry.id}":`,
                  writeRes.error,
                );
              }
            }
          }
          return "skipped";
        }
        if (
          !liveInstalled
          && (liveUninstalledRes.value.includes(entry.id) || livePrevBuild >= entry.build)
        ) {
          return "skipped";
        }

        try {
          const res = await installHostExtensionLocked(bytes, opEpoch, {
            source: "bundled",
            storage: deps.storage,
          });
          if (opEpoch !== runtimeEpoch) return "aborted";
          if (!res.ok) {
            const message = res.error || `Extension "${entry.id}" failed to activate.`;
            console.warn(`Failed to preinstall bundled extension "${entry.id}": ${message}`);
            failed.push({ id: entry.id, error: message });
            return "failed";
          }
          const nextBuild = Math.max(livePrevBuild, entry.build);
          liveBuilds[entry.id] = nextBuild;
          preinstalledBuilds[entry.id] = nextBuild;
          const writeRes = await writePreinstalledExtensionBuilds(liveBuilds, deps.storage);
          if (!writeRes.ok) {
            console.warn(
              `Failed to persist preinstalled build for "${entry.id}":`,
              writeRes.error,
            );
          }
          return "installed";
        } catch (error) {
          if (opEpoch !== runtimeEpoch) return "aborted";
          const message = formatActivationError(error);
          console.warn(`Failed to preinstall bundled extension "${entry.id}":`, error);
          failed.push({ id: entry.id, error: message });
          return "failed";
        }
      });
    } finally {
      endLifecycle();
    }

    if (outcome === "aborted") break;
    if (outcome === "installed") {
      installedIds.push(entry.id);
    } else if (outcome === "skipped") {
      skippedIds.push(entry.id);
    }
  }

  return { installedIds, skippedIds, failed };
}

/** Injects a custom confirmation handler for Tier B/C destructive device actions (unit tests only). */
export function setDeviceActionConfirmForTest(handler: PluginDeviceConfirmHandler | null): void {
  deviceActionConfirmHandler = handler;
}

/** Overrides the persisted metadata cache storage backend and resets in-memory cache (unit tests only). */
export function setPluginMetadataStorageForTest(storage: StorageLike | null): void {
  testMetadataCacheStorage = storage;
  resetPluginMetadataCacheState();
}

/** Replaces the `nsh/extensions` runtime bridge and resets host activation state (unit tests only). */
export function setExtensionsRuntimeForTest(runtime: HostExtensionsRuntime | null): void {
  releaseHostExtensionsInternal();
  disposeAllExternalHostedRegistrations();
  activeExtensionsRuntime = runtime ?? Extensions;
  deviceActionConfirmHandler = null;
  testMetadataCacheStorage = null;
  resetPluginMetadataCacheState();
  lifecycleQueue = Promise.resolve();
  userLifecycleMutationSeq = 0;
  activeUserLifecycleMutations = 0;
  registrationSeq = 0;
  i18nOwnerSeq = 0;
  i18nOwnerOrder.clear();
  officialPluginIds.clear();
  vendorPluginNamespaces.clear();
  installedExtensionsSignal.set([]);
  extensionListErrorSignal.set(null);
  activationResultsSignal.set([]);
  revokedExtensionIdsSignal.set(new Set());
  devToolsCaptureShutdownErrorSignal.set(null);
}
