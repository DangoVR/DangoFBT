import { signal, Storage, type JSX } from "nsh";
import { Extensions, type ExtensionActivation, type ExtensionInfo } from "nsh/extensions";
import type {
  DangoFbtPluginActivate,
  DangoFbtPluginApi as SdkPluginApi,
  PluginCustomCommandRequest,
  PluginCustomCommandTarget,
  PluginDeviceCallOptions,
  PluginDevicesWorkspaceTab,
  PluginDevToolsController,
  PluginDongleContext,
  PluginDonglePanel,
  PluginDonglePanelOverviewToggle,
  PluginDonglePanelPlacement,
  PluginDongleSummary,
  PluginFluentArgs,
  PluginHostApiVersion,
  PluginHostCalibration,
  PluginHostDevTools,
  PluginHostDevices,
  PluginHostI18n,
  PluginHostPlatform,
  PluginHostStore,
  PluginI18nCatalog,
  PluginI18nMessages,
  PluginNavPage,
  PluginQuickCommand,
  PluginReceiverCapabilitiesSummary,
  PluginReceiverMenuAction,
  PluginSettingsPanel,
  PluginTrackerCapabilitiesSummary,
  PluginTrackerContext,
  PluginTrackerKey,
  PluginTrackerKeyId,
  PluginTrackerMenuAction,
  PluginTrackerPanel,
  PluginTrackerSummary,
} from "../../sdk/dango-plugin-api";
import {
  persistentTrackerId,
  trackerKeyId,
  type CalibrationSessionSnapshot,
  type CustomCommandLease,
  type DeviceActionOutcome,
  type DeviceActionResult,
  type DeviceManagementSnapshot,
  type DevToolsController,
  type DongleSummary,
  type EngineStore,
  type FrozenTrackerTarget,
  type ReceiverAction,
  type ReceiverCapabilities,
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
import { defaultTrackerName } from "./trackerDisplay";

export type {
  DangoFbtPluginActivate,
  PluginCustomCommandRequest,
  PluginCustomCommandTarget,
  PluginDeviceCallOptions,
  PluginDevicesWorkspaceTab,
  PluginDevToolsController,
  PluginDongleContext,
  PluginDonglePanel,
  PluginDonglePanelOverviewToggle,
  PluginDonglePanelPlacement,
  PluginDongleSummary,
  PluginFluentArgs,
  PluginHostApiVersion,
  PluginHostCalibration,
  PluginHostDevTools,
  PluginHostDevices,
  PluginHostI18n,
  PluginHostPlatform,
  PluginHostStore,
  PluginI18nCatalog,
  PluginI18nMessages,
  PluginNavPage,
  PluginQuickCommand,
  PluginReceiverCapabilitiesSummary,
  PluginReceiverMenuAction,
  PluginSettingsPanel,
  PluginTrackerCapabilitiesSummary,
  PluginTrackerContext,
  PluginTrackerKey,
  PluginTrackerKeyId,
  PluginTrackerMenuAction,
  PluginTrackerPanel,
  PluginTrackerSummary,
  PluginUiKit,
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
  readonly trackerDisplayName?: (persistentId: string) => string;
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
  readonly receiverMenuActionIds: ReadonlySet<string>;
  readonly trackerMenuActionIds: ReadonlySet<string>;
  readonly quickCommandIds: ReadonlySet<string>;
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
  readonly receiverMenuActionIds: Set<string>;
  readonly trackerMenuActionIds: Set<string>;
  readonly quickCommandIds: Set<string>;
  i18nCatalogCount: number;
  readonly cleanups: Map<() => void, RegistrationMeta>;
}

export const OFFICIAL_EXTENSION_IDS: readonly string[] = [
  "dev.dangovr.slimenrf",
  "dev.dangovr.slimenrf.devtools",
];

export const PREINSTALLED_EXTENSION_BUILDS_STORAGE_KEY = "dangofbt.preinstalledExtensionBuilds";
export const UNINSTALLED_OFFICIAL_EXTENSIONS_STORAGE_KEY = "dangofbt.uninstalledOfficialExtensions";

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
const receiverMenuActionsSignal = signal<readonly PluginReceiverMenuAction[]>([]);
const trackerMenuActionsSignal = signal<readonly PluginTrackerMenuAction[]>([]);
const quickCommandsSignal = signal<readonly PluginQuickCommand[]>([]);
const i18nCatalogsSignal = signal<readonly RegisteredI18nCatalog[]>([]);
const installedExtensionsSignal = signal<readonly ExtensionInfo[]>([]);
const activationResultsSignal = signal<readonly NshExtensionActivation[]>([]);
const inFlightLifecycleCountSignal = signal(0);

const pluginScopes = new Map<string, MutablePluginScope>();
const registrationMeta = new WeakMap<object, RegistrationMeta>();
const officialPluginIds = new Set<string>();
const vendorPluginNamespaces = new Map<string, Set<string>>();
const i18nOwnerOrder = new Map<string, number>();

interface ActiveHostContext {
  readonly store: EngineStore;
  readonly hostPlatform: PluginHostPlatform;
  readonly hostStore: PluginHostStore;
  readonly hostUi: PluginUiKit;
  readonly hostI18n: PluginHostI18n;
  readonly hostDevices: PluginHostDevices;
  readonly hostDevTools: PluginHostDevTools | undefined;
  readonly devToolsController: PluginDevToolsController | undefined;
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
      receiverMenuActionIds: new Set(),
      trackerMenuActionIds: new Set(),
      quickCommandIds: new Set(),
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
    && scope.receiverMenuActionIds.size === 0
    && scope.trackerMenuActionIds.size === 0
    && scope.quickCommandIds.size === 0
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
  const rxActionIds = receiverMenuActionsSignal().filter((entry) => entry.pluginId === pluginId).map((entry) => entry.id);
  const trkActionIds = trackerMenuActionsSignal().filter((entry) => entry.pluginId === pluginId).map((entry) => entry.id);
  const quickCmdIds = quickCommandsSignal().filter((entry) => entry.pluginId === pluginId).map((entry) => entry.id);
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
    && rxActionIds.length === 0
    && trkActionIds.length === 0
    && quickCmdIds.length === 0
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
  scope.receiverMenuActionIds.clear();
  for (const id of rxActionIds) scope.receiverMenuActionIds.add(id);
  scope.trackerMenuActionIds.clear();
  for (const id of trkActionIds) scope.trackerMenuActionIds.add(id);
  scope.quickCommandIds.clear();
  for (const id of quickCmdIds) scope.quickCommandIds.add(id);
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
    receiverMenuActionsSignal(),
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
    return [];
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
        id.startsWith("dev.dangovr.")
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
 * Reads persisted explicit-uninstall markers for official `dev.dangovr.*` extensions,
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
      if (typeof item === "string" && item.startsWith("dev.dangovr.") && !seen.has(item)) {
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
 * Returns official `dev.dangovr.*` extension IDs that the user explicitly uninstalled,
 * or `null` when storage is unreadable or corrupt (callers must fail closed).
 */
export async function getUninstalledOfficialExtensions(
  storage?: StorageLike,
): Promise<readonly string[] | null> {
  const result = await readUninstalledOfficialExtensionsResult(storage);
  return result.ok ? result.value : null;
}

/** Records an official `dev.dangovr.*` extension as explicitly uninstalled by the user. */
export async function markOfficialExtensionUninstalled(
  id: string,
  storage?: StorageLike,
): Promise<ExtensionStorageWriteResult> {
  if (!id.startsWith("dev.dangovr.")) return { ok: true };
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

/** Clears the explicit-uninstall marker for an official `dev.dangovr.*` extension (e.g. on manual install). */
export async function clearOfficialExtensionUninstalled(
  id: string,
  storage?: StorageLike,
): Promise<ExtensionStorageWriteResult> {
  if (!id.startsWith("dev.dangovr.")) return { ok: true };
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
 * official (`dev.dangovr.*`) vs. third-party IDs so unreadable or corrupt storage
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

    if (id.startsWith("dev.dangovr.")) {
      if (uninstalled.value.includes(id)) return false;
      if (isLiveInstalled) return true;
      if (deps.seenInstalledExtensionIds?.has(id)) return false;
      return officialIds.includes(id);
    }

    return isLiveInstalled;
  };
}

/** Registers an official `dev.dangovr.*` extension id for Tier A authorization. */
export function registerOfficialPluginId(pluginId: string): () => void {
  if (!pluginId.startsWith("dev.dangovr.")) {
    throw new Error(`Official plugin id must use the "dev.dangovr." prefix (got "${pluginId}").`);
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
 * - `"official"` (Tier A): `dev.dangovr.*` verified active in `Extensions.list()` or registered official id.
 * - `"vendor"` (Tier B): non-official plugin with at least one host-declared vendor namespace.
 * - `"community"` (Tier C): all other / unscoped extensions.
 */
export function classifyPluginTier(pluginId?: string): PluginCapabilityTier {
  if (!pluginId) return "community";
  if (
    pluginId.startsWith("dev.dangovr.")
    && (officialPluginIds.has(pluginId)
      || isRestoredInstallPhase(pluginId)
      || safeListExtensions().some(
        (ext) => ext.id === pluginId && (ext.state === "running" || ext.state === "trial"),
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

function localeFallbackChain(locale: string): readonly string[] {
  const normalized = locale.trim().replace(/_/g, "-").toLowerCase();
  const candidates: string[] = [];
  if (normalized) {
    const parts = normalized.split("-").filter(Boolean);
    for (let len = parts.length; len >= 1; len--) {
      const tag = parts.slice(0, len).join("-");
      if (!candidates.includes(tag)) candidates.push(tag);
    }
  }
  if (!candidates.includes("en")) candidates.push("en");
  return candidates;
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

/** Registers per-locale message catalogs owned by `pluginId` under its activation scope. */
export function registerPluginI18nCatalog(
  pluginId: string,
  bundles: PluginI18nCatalog,
): () => void {
  recordFailedPreActiveOwners();
  const normalized = new Map<string, ReadonlyMap<string, string>>();
  for (const [localeTag, entries] of Object.entries(bundles)) {
    const key = localeTag.trim().replace(/_/g, "-").toLowerCase();
    if (!key || !entries) continue;
    const map = new Map<string, string>();
    for (const [msgKey, value] of Object.entries(entries)) {
      if (typeof value === "string") map.set(msgKey, value);
    }
    normalized.set(key, map);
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
  const chain = localeFallbackChain(locale);
  for (const tag of chain) {
    for (let i = catalogs.length - 1; i >= 0; i--) {
      const template = catalogs[i]!.bundles.get(tag)?.get(key);
      if (template !== undefined) {
        return interpolatePluginMessage(template, args);
      }
    }
  }
  return undefined;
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

/** Builds the lease-protected `host.devices` facade with tier-gated confirmation checks. */
export function createPluginHostDevices(
  store: EngineStore,
  options?: PluginHostDevicesOptions,
): PluginHostDevices {
  const snapshotCache = new WeakMap<object, unknown>();
  const calibrationCache = new WeakMap<object, unknown>();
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
    pendingCalibrationTarget: () => {
      recordFailedPreActiveOwners();
      return options?.pendingCalibrationTarget?.() ?? null;
    },
    consumePendingCalibrationTarget: () => {
      recordFailedPreActiveOwners();
      options?.consumePendingCalibrationTarget?.();
    },
    trackerDisplayName: (persistentId: string) => {
      recordFailedPreActiveOwners();
      if (options?.trackerDisplayName) {
        return options.trackerDisplayName(persistentId);
      }
      return resolveDefaultTrackerDisplayName(store, persistentId);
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

export function receiverMenuPluginActions(): readonly PluginReceiverMenuAction[] {
  return receiverMenuActionsSignal();
}

export function trackerMenuPluginActions(): readonly PluginTrackerMenuAction[] {
  return trackerMenuActionsSignal();
}

export function quickCommandPluginEntries(): readonly PluginQuickCommand[] {
  return quickCommandsSignal();
}

/** Reactive snapshot of currently installed NSH extensions (`Extensions.list()`). */
export function installedExtensions(): readonly ExtensionInfo[] {
  return installedExtensionsSignal();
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
    receiverMenuActionIds: new Set(scope.receiverMenuActionIds),
    trackerMenuActionIds: new Set(scope.trackerMenuActionIds),
    quickCommandIds: new Set(scope.quickCommandIds),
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
  receiverMenuActionsSignal.update((list) => list.filter(shouldKeep));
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
  receiverMenuActionsSignal.update((list) => list.filter((entry) => entry.pluginId !== pluginId));
  trackerMenuActionsSignal.update((list) => list.filter((entry) => entry.pluginId !== pluginId));
  quickCommandsSignal.update((list) => list.filter((entry) => entry.pluginId !== pluginId));
  i18nCatalogsSignal.update((list) => list.filter((entry) => entry.pluginId !== pluginId));
  i18nOwnerOrder.delete(pluginId);
  pluginScopes.delete(pluginId);
}

export function refreshLoadedNshExtensions(): readonly ExtensionInfo[] {
  try {
    const list = activeExtensionsRuntime.list();
    installedExtensionsSignal.set(list);
    return list;
  } catch {
    installedExtensionsSignal.set([]);
    return [];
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
  receiverMenuActionsSignal.update((list) => list.filter(keepEntry));
  trackerMenuActionsSignal.update((list) => list.filter(keepEntry));
  quickCommandsSignal.update((list) => list.filter(keepEntry));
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
    pendingCalibrationTarget: () => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostDevices.pendingCalibrationTarget() ?? null;
    },
    consumePendingCalibrationTarget: () => {
      recordFailedPreActiveOwners();
      activeHostContext?.hostDevices.consumePendingCalibrationTarget();
    },
    trackerDisplayName: (persistentId: string) => {
      recordFailedPreActiveOwners();
      return activeHostContextSignal()?.hostDevices.trackerDisplayName(persistentId) ?? persistentId;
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
    registerDonglePanel: wrapExternalRegister(registerDonglePanel),
    registerTrackerPanel: wrapExternalRegister(registerTrackerPanel),
    registerSettingsPanel: wrapExternalRegister(registerSettingsPanel),
    registerNavPage: wrapExternalRegister(registerNavPage),
    registerDevicesWorkspaceTab: wrapExternalRegister(registerDevicesWorkspaceTab),
    registerReceiverMenuAction: wrapExternalRegister(registerReceiverMenuAction),
    registerTrackerMenuAction: wrapExternalRegister(registerTrackerMenuAction),
    registerQuickCommand: wrapExternalRegister(registerQuickCommand),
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
  receiverMenuActionsSignal.update((list) => list.filter(isNotExternal));
  trackerMenuActionsSignal.update((list) => list.filter(isNotExternal));
  quickCommandsSignal.update((list) => list.filter(isNotExternal));
  i18nCatalogsSignal.update((list) => list.filter(isNotExternal));

  for (const owner of touchedOwners) {
    syncScopeSlots(owner);
  }
}

function releaseHostExtensionsInternal(): void {
  runtimeEpoch += 1;
  setActiveHostContext(null);
  activationPromise = null;
  activatedStore = null;
  activeInstallPreSeq = null;
  activeInstallPreActiveIds = null;
  activeInstallRestoredIds = null;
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
    store,
    hostPlatform,
    hostStore,
    hostUi,
    hostI18n,
    hostDevices,
    hostDevTools,
    devToolsController,
  };
  setActiveHostContext(ctx);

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
  const preActiveIds = new Set(
    safeListExtensions()
      .filter((ext) => ext.state === "running" || ext.state === "trial")
      .map((ext) => ext.id),
  );
  const restoredIds = new Set<string>();
  activeInstallPreSeq = preInstallSeq;
  activeInstallPreActiveIds = preActiveIds;
  activeInstallRestoredIds = restoredIds;
  activeInstallRuntimeEpoch = opEpoch;
  let raw: ExtensionActivation;
  try {
    raw = await activeExtensionsRuntime.install(bytes);
  } catch (error) {
    assertLifecycleEpoch(opEpoch);
    refreshLoadedNshExtensions();
    throw error;
  } finally {
    if (activeInstallRuntimeEpoch === opEpoch) {
      activeInstallPreSeq = null;
      activeInstallPreActiveIds = null;
      activeInstallRestoredIds = null;
      activeInstallRuntimeEpoch = null;
    }
  }
  assertLifecycleEpoch(opEpoch);

  if (raw.ok) {
    // Retain only registrations from the newly activated generation (seq > preInstallSeq),
    // pruning any stale pre-upgrade slots/cleanups if the previous version omitted a disposer.
    filterOwnerSlotsByMeta(raw.id, (meta) => (meta?.seq ?? 0) > preInstallSeq);
    pruneOwnerCleanupsByMeta(raw.id, (meta) => meta.seq > preInstallSeq);
    syncScopeSlots(raw.id);
    const activation: NshExtensionActivation = { id: raw.id, ok: true };
    upsertActivationResult(activation);
    refreshLoadedNshExtensions();
    if (options.source === "manual" && raw.id.startsWith("dev.dangovr.")) {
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
 * explicit-uninstall marker for `dev.dangovr.*` extensions on manual install success,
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
export async function uninstallHostExtension(id: string): Promise<void> {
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
            removeActivationResult(id);
          }
          throw error;
        }

        assertLifecycleEpoch(opEpoch);
        unregisterPluginByOwner(id);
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
 * Preinstalls or upgrades official `dev.dangovr.*` bundled `.nshpkg` packages on launch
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
      || !entry.id.startsWith("dev.dangovr.")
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
        const nextBuild = Math.max(prevPreinstalledBuild, entry.build);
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
            const nextBuild = Math.max(livePrevBuild, entry.build);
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

/** Replaces the `nsh/extensions` runtime bridge and resets host activation state (unit tests only). */
export function setExtensionsRuntimeForTest(runtime: HostExtensionsRuntime | null): void {
  releaseHostExtensionsInternal();
  disposeAllExternalHostedRegistrations();
  activeExtensionsRuntime = runtime ?? Extensions;
  deviceActionConfirmHandler = null;
  lifecycleQueue = Promise.resolve();
  userLifecycleMutationSeq = 0;
  activeUserLifecycleMutations = 0;
  registrationSeq = 0;
  i18nOwnerSeq = 0;
  i18nOwnerOrder.clear();
  officialPluginIds.clear();
  vendorPluginNamespaces.clear();
  installedExtensionsSignal.set([]);
  activationResultsSignal.set([]);
}
