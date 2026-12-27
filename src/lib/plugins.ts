import { signal } from "nsh";
import { Extensions, type ExtensionInfo } from "nsh/extensions";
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

const donglePanelsSignal = signal<readonly PluginDonglePanel[]>([]);
const trackerPanelsSignal = signal<readonly PluginTrackerPanel[]>([]);
const settingsPanelsSignal = signal<readonly PluginSettingsPanel[]>([]);
const navPagesSignal = signal<readonly PluginNavPage[]>([]);
const loadedExtensionsSignal = signal<readonly ExtensionInfo[]>([]);
const activationResultsSignal = signal<readonly NshExtensionActivation[]>([]);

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

function upsertById<T extends { readonly id: string; readonly pluginId: string; readonly order?: number }>(
  list: readonly T[],
  item: T,
): readonly T[] {
  assertIdOwnedBy(item.id, item.pluginId);
  const next = [...list.filter((entry) => entry.id !== item.id), item];
  next.sort((a, b) => (a.order ?? 100) - (b.order ?? 100) || a.id.localeCompare(b.id));
  return next;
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
    locale: () => store.locale(),
    themeId: () => store.themeId(),
    t: (key: string, args?: PluginFluentArgs) => store.t(key, args),
    dongles: () => projectDongleSummaries(dongleCache, store.dongles()),
    trackerKeys: () => store.trackerKeys(),
    tracker: (key: PluginTrackerKey | PluginTrackerKeyId) => {
      const row = store.tracker(key);
      return row ? projectTrackerSummary(trackerCache, row) : undefined;
    },
    trackingPaused: () => store.trackingPaused(),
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

export function loadedNshExtensions(): readonly ExtensionInfo[] {
  return loadedExtensionsSignal();
}

export function nshExtensionActivations(): readonly NshExtensionActivation[] {
  return activationResultsSignal();
}

export function registerDonglePanel(panel: PluginDonglePanel): () => void {
  const stored: PluginDonglePanel = { ...panel };
  donglePanelsSignal.update((list) => upsertById(list, stored));
  return () => {
    donglePanelsSignal.update((list) => list.filter((entry) => entry !== stored));
  };
}

export function registerTrackerPanel(panel: PluginTrackerPanel): () => void {
  const stored: PluginTrackerPanel = { ...panel };
  trackerPanelsSignal.update((list) => upsertById(list, stored));
  return () => {
    trackerPanelsSignal.update((list) => list.filter((entry) => entry !== stored));
  };
}

export function registerSettingsPanel(panel: PluginSettingsPanel): () => void {
  const stored: PluginSettingsPanel = { ...panel };
  settingsPanelsSignal.update((list) => upsertById(list, stored));
  return () => {
    settingsPanelsSignal.update((list) => list.filter((entry) => entry !== stored));
  };
}

export function registerNavPage(page: PluginNavPage): () => void {
  const stored: PluginNavPage = { ...page };
  navPagesSignal.update((list) => upsertById(list, stored));
  return () => {
    navPagesSignal.update((list) => list.filter((entry) => entry !== stored));
  };
}

export function unregisterPluginPanel(id: string): void {
  donglePanelsSignal.update((list) => list.filter((entry) => entry.id !== id));
  trackerPanelsSignal.update((list) => list.filter((entry) => entry.id !== id));
  settingsPanelsSignal.update((list) => list.filter((entry) => entry.id !== id));
  navPagesSignal.update((list) => list.filter((entry) => entry.id !== id));
}

/** Removes every panel and page registered under `pluginId` (e.g. after activation fails). */
export function unregisterPluginByOwner(pluginId: string): void {
  donglePanelsSignal.update((list) => list.filter((entry) => entry.pluginId !== pluginId));
  trackerPanelsSignal.update((list) => list.filter((entry) => entry.pluginId !== pluginId));
  settingsPanelsSignal.update((list) => list.filter((entry) => entry.pluginId !== pluginId));
  navPagesSignal.update((list) => list.filter((entry) => entry.pluginId !== pluginId));
}

export function refreshLoadedNshExtensions(): readonly ExtensionInfo[] {
  try {
    const list = Extensions.list();
    loadedExtensionsSignal.set(list);
    return list;
  } catch {
    loadedExtensionsSignal.set([]);
    return [];
  }
}

let activationPromise: Promise<readonly NshExtensionActivation[]> | null = null;

/**
 * Activates any NSH extension packages loaded into the runtime and hands them
 * the DangoFBT host API (`1.1`). Safe to call repeatedly; shares one activation promise.
 */
export function activateHostExtensions(
  store: EngineStore,
): Promise<readonly NshExtensionActivation[]> {
  refreshLoadedNshExtensions();
  if (activationPromise) {
    return activationPromise;
  }
  const api: DangoFbtPluginApi = {
    apiVersion: PLUGIN_HOST_API_VERSION,
    store: createPluginHostStore(store),
    registerDonglePanel,
    registerTrackerPanel,
    registerSettingsPanel,
    registerNavPage,
    unregister: unregisterPluginPanel,
  };
  activationPromise = (async () => {
    try {
      const raw = await Extensions.activate(api);
      const normalized: NshExtensionActivation[] = raw.map((item) => ({
        id: item.id,
        ok: item.ok,
        error: item.ok ? undefined : String(item.error ?? ""),
      }));
      for (const entry of normalized) {
        if (!entry.ok) unregisterPluginByOwner(entry.id);
      }
      activationResultsSignal.set(normalized);
      refreshLoadedNshExtensions();
      return normalized;
    } catch (error) {
      const fallback: NshExtensionActivation[] = [
        { id: "nsh-extensions", ok: false, error: String(error) },
      ];
      activationResultsSignal.set(fallback);
      return fallback;
    }
  })();
  return activationPromise;
}
