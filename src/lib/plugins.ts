import { signal } from "nsh";
import { Extensions, type ExtensionActivation, type ExtensionInfo } from "nsh/extensions";
import type {
  DangoFbtPluginApi as SdkPluginApi,
  PluginDongleContext,
  PluginDonglePanel,
  PluginDongleSummary,
  PluginFluentArgs,
  PluginHostApiVersion,
  PluginHostStore,
  PluginNavPage,
  PluginReceiverCapabilitiesSummary,
  PluginSettingsPanel,
  PluginTrackerCapabilitiesSummary,
  PluginTrackerContext,
  PluginTrackerKey,
  PluginTrackerKeyId,
  PluginTrackerPanel,
  PluginTrackerSummary,
} from "../../sdk/dango-plugin-api";
import type { DongleSummary, EngineStore, TrackerSummary } from "../store";

export type {
  PluginDongleContext,
  PluginDonglePanel,
  PluginDongleSummary,
  PluginFluentArgs,
  PluginHostApiVersion,
  PluginHostStore,
  PluginNavPage,
  PluginReceiverCapabilitiesSummary,
  PluginSettingsPanel,
  PluginTrackerCapabilitiesSummary,
  PluginTrackerContext,
  PluginTrackerKey,
  PluginTrackerKeyId,
  PluginTrackerPanel,
  PluginTrackerSummary,
};

export const PLUGIN_HOST_API_VERSION: PluginHostApiVersion = "1.2";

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

/** Per-plugin slot and cleanup tracker maintained by the host runtime. */
export interface PluginActivationScope {
  readonly pluginId: string;
  readonly donglePanelIds: ReadonlySet<string>;
  readonly trackerPanelIds: ReadonlySet<string>;
  readonly settingsPanelIds: ReadonlySet<string>;
  readonly navPageIds: ReadonlySet<string>;
  readonly cleanupCount: number;
  onCleanup(callback: () => void): () => void;
  dispose(): void;
}

interface RegistrationMeta {
  readonly seq: number;
  readonly restoredPhase: boolean;
}

interface MutablePluginScope {
  readonly pluginId: string;
  readonly donglePanelIds: Set<string>;
  readonly trackerPanelIds: Set<string>;
  readonly settingsPanelIds: Set<string>;
  readonly navPageIds: Set<string>;
  readonly cleanups: Map<() => void, RegistrationMeta>;
}

const donglePanelsSignal = signal<readonly PluginDonglePanel[]>([]);
const trackerPanelsSignal = signal<readonly PluginTrackerPanel[]>([]);
const settingsPanelsSignal = signal<readonly PluginSettingsPanel[]>([]);
const navPagesSignal = signal<readonly PluginNavPage[]>([]);
const installedExtensionsSignal = signal<readonly ExtensionInfo[]>([]);
const activationResultsSignal = signal<readonly NshExtensionActivation[]>([]);

const pluginScopes = new Map<string, MutablePluginScope>();
const registrationMeta = new WeakMap<object, RegistrationMeta>();

let activeExtensionsRuntime: HostExtensionsRuntime = Extensions;
let activationPromise: Promise<readonly NshExtensionActivation[]> | null = null;
let activatedStore: EngineStore | null = null;
let lifecycleQueue: Promise<void> = Promise.resolve();
let registrationSeq = 0;
let activeInstallPreActiveIds: ReadonlySet<string> | null = null;
let activeInstallRestoredIds: Set<string> | null = null;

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

function nextRegistrationMeta(pluginId: string): RegistrationMeta {
  return {
    seq: ++registrationSeq,
    restoredPhase: isRestoredInstallPhase(pluginId),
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
  if (
    !existing
    && dongleIds.length === 0
    && trackerIds.length === 0
    && settingsIds.length === 0
    && navIds.length === 0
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

function assertIdOwnedBy(id: string, pluginId: string): void {
  const all: readonly (readonly { readonly id: string; readonly pluginId: string }[])[] = [
    donglePanelsSignal(),
    trackerPanelsSignal(),
    settingsPanelsSignal(),
    navPagesSignal(),
  ];
  for (const list of all) {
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

export function unregisterPluginPanel(id: string): void {
  recordFailedPreActiveOwners();
  const touchedOwners = new Set<string>();
  for (const entry of donglePanelsSignal()) if (entry.id === id) touchedOwners.add(entry.pluginId);
  for (const entry of trackerPanelsSignal()) if (entry.id === id) touchedOwners.add(entry.pluginId);
  for (const entry of settingsPanelsSignal()) if (entry.id === id) touchedOwners.add(entry.pluginId);
  for (const entry of navPagesSignal()) if (entry.id === id) touchedOwners.add(entry.pluginId);

  donglePanelsSignal.update((list) => list.filter((entry) => entry.id !== id));
  trackerPanelsSignal.update((list) => list.filter((entry) => entry.id !== id));
  settingsPanelsSignal.update((list) => list.filter((entry) => entry.id !== id));
  navPagesSignal.update((list) => list.filter((entry) => entry.id !== id));

  for (const owner of touchedOwners) {
    syncScopeSlots(owner);
  }
}

/**
 * Runs every tracked cleanup callback and removes every panel and nav page
 * registered under `pluginId` (e.g. on uninstall, disable, or failed activation).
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

function safeListExtensions(): readonly ExtensionInfo[] {
  try {
    return activeExtensionsRuntime.list();
  } catch {
    return [];
  }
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
  for (const entry of donglePanelsSignal()) record(entry);
  for (const entry of trackerPanelsSignal()) record(entry);
  for (const entry of settingsPanelsSignal()) record(entry);
  for (const entry of navPagesSignal()) record(entry);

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
    donglePanelsSignal(),
    trackerPanelsSignal(),
    settingsPanelsSignal(),
    navPagesSignal(),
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

/**
 * Activates any NSH extension packages loaded into the runtime and hands them
 * the DangoFBT host API (`1.2`). Safe to call repeatedly; shares one activation promise.
 */
export function activateHostExtensions(
  store: EngineStore,
): Promise<readonly NshExtensionActivation[]> {
  activatedStore = store;
  refreshLoadedNshExtensions();
  if (activationPromise) {
    return activationPromise;
  }
  const hostStore = createPluginHostStore(store);
  const api: DangoFbtPluginApi = {
    get apiVersion() {
      recordFailedPreActiveOwners();
      return PLUGIN_HOST_API_VERSION;
    },
    get store() {
      recordFailedPreActiveOwners();
      return hostStore;
    },
    get registerDonglePanel() {
      recordFailedPreActiveOwners();
      return registerDonglePanel;
    },
    get registerTrackerPanel() {
      recordFailedPreActiveOwners();
      return registerTrackerPanel;
    },
    get registerSettingsPanel() {
      recordFailedPreActiveOwners();
      return registerSettingsPanel;
    },
    get registerNavPage() {
      recordFailedPreActiveOwners();
      return registerNavPage;
    },
    get unregister() {
      recordFailedPreActiveOwners();
      return unregisterPluginPanel;
    },
  };
  activationPromise = (async () => {
    try {
      const raw = await activeExtensionsRuntime.activate(api);
      const normalized: NshExtensionActivation[] = raw.map((item) => ({
        id: item.id,
        ok: item.ok,
        error: item.ok ? undefined : formatActivationError(item.error),
      }));
      for (const entry of normalized) {
        if (!entry.ok) unregisterPluginByOwner(entry.id);
      }
      activationResultsSignal.set(normalized);
      refreshLoadedNshExtensions();
      return normalized;
    } catch (error) {
      const fallback: NshExtensionActivation[] = [
        { id: "nsh-extensions", ok: false, error: formatActivationError(error) },
      ];
      activationResultsSignal.set(fallback);
      return fallback;
    }
  })();
  return activationPromise;
}

/**
 * Hot-installs or hot-upgrades a signed `.nshpkg` extension package via NSH `0.11.1`
 * without restarting the app. Ensures `activateHostExtensions()` has run first,
 * prunes stale pre-upgrade slots if an old version omitted cleanup, and rolls back
 * partial registrations when activation fails.
 */
export async function installHostExtension(
  bytes: Uint8Array,
  store?: EngineStore,
): Promise<NshExtensionActivation> {
  if (!activationPromise) {
    const resolvedStore = store ?? activatedStore;
    if (!resolvedStore) {
      throw new Error("Host extensions must be activated before installing an extension.");
    }
    await activateHostExtensions(resolvedStore);
  } else {
    await activationPromise;
  }

  return enqueueLifecycle(async () => {
    const preInstallSeq = registrationSeq;
    const preRefs = captureOwnerRefsSnapshot();
    const preActiveIds = new Set(
      safeListExtensions()
        .filter((ext) => ext.state === "running" || ext.state === "trial")
        .map((ext) => ext.id),
    );
    const restoredIds = new Set<string>();
    activeInstallPreActiveIds = preActiveIds;
    activeInstallRestoredIds = restoredIds;
    let raw: ExtensionActivation;
    try {
      raw = await activeExtensionsRuntime.install(bytes);
    } catch (error) {
      refreshLoadedNshExtensions();
      throw error;
    } finally {
      activeInstallPreActiveIds = null;
      activeInstallRestoredIds = null;
    }

    if (raw.ok) {
      // Retain only registrations from the newly activated generation (seq > preInstallSeq),
      // pruning any stale pre-upgrade slots/cleanups if the previous version omitted a disposer.
      filterOwnerSlotsByMeta(raw.id, (meta) => (meta?.seq ?? 0) > preInstallSeq);
      pruneOwnerCleanupsByMeta(raw.id, (meta) => meta.seq > preInstallSeq);
      syncScopeSlots(raw.id);
      const activation: NshExtensionActivation = { id: raw.id, ok: true };
      upsertActivationResult(activation);
      refreshLoadedNshExtensions();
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
  });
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
  if (activationPromise) {
    await activationPromise;
  }

  return enqueueLifecycle(async () => {
    try {
      await activeExtensionsRuntime.uninstall(id);
    } catch (error) {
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

    unregisterPluginByOwner(id);
    removeActivationResult(id);
    refreshLoadedNshExtensions();
  });
}

/** Replaces the `nsh/extensions` runtime bridge and resets host activation state (unit tests only). */
export function setExtensionsRuntimeForTest(runtime: HostExtensionsRuntime | null): void {
  activeExtensionsRuntime = runtime ?? Extensions;
  activationPromise = null;
  activatedStore = null;
  lifecycleQueue = Promise.resolve();
  registrationSeq = 0;
  activeInstallPreActiveIds = null;
  activeInstallRestoredIds = null;
  installedExtensionsSignal.set([]);
  activationResultsSignal.set([]);
}
