/**
 * DangoFBT Plugin Host API declaration (API 1.2).
 *
 * Copy this file into your standalone NSH extension project (for example as
 * `host.d.ts`) so TypeScript can type-check your `activate(host)` entry point
 * without importing DangoFBT internals.
 *
 * Compatibility: DangoFBT declares its host API version in `nsh.json` under
 * `extensions.api` (`"1.2"`). NSH accepts an extension when `host.major === ext.major`
 * and `host.minor >= ext.minor`. Extensions should still inspect `host.apiVersion`
 * inside `activate(host)` before calling optional APIs added in later minor versions.
 */
import type { JSX } from "nsh";

export type PluginHostApiVersion = "1.2";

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

/** Context passed to panels rendered on a receiver detail page. */
export interface PluginDongleContext {
  readonly id: string;
  readonly connected: boolean;
  readonly manufacturer?: string;
  readonly model?: string;
  readonly board?: string;
  /** Read-only device-management capability summary (API 1.2). */
  readonly capabilities?: PluginReceiverCapabilitiesSummary;
}

/** Context passed to panels rendered on a tracker detail page. */
export interface PluginTrackerContext {
  readonly key: PluginTrackerKey;
  /** Hardware identifier when the tracker has a persistent identity. */
  readonly persistentId?: string;
  readonly connected: boolean;
  readonly manufacturer?: string;
  readonly model?: string;
  /** Read-only device-management capability summary (API 1.2). */
  readonly capabilities?: PluginTrackerCapabilitiesSummary;
}

/** Card rendered on matching receiver detail pages. */
export interface PluginDonglePanel {
  /** Globally unique panel id (convention: `"<pluginId>.<panelName>"`). */
  readonly id: string;
  /** Owning extension id from `nsh.json`. */
  readonly pluginId: string;
  readonly title: string;
  /** Ascending sort order (default `100`); ties break by `id`. */
  readonly order?: number;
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
  readonly title: string;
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

/** Host API handed to an extension's default export `activate(host)`. */
export interface DangoFbtPluginApi {
  readonly apiVersion: string;
  readonly store: PluginHostStore;
  registerDonglePanel(panel: PluginDonglePanel): () => void;
  registerTrackerPanel(panel: PluginTrackerPanel): () => void;
  registerSettingsPanel(panel: PluginSettingsPanel): () => void;
  /** Added in host API `1.1`. */
  registerNavPage(page: PluginNavPage): () => void;
  /** Removes any panel or page registered under `id`. */
  unregister(id: string): void;
}

/** Expected default export signature of a DangoFBT extension entry module. */
export type DangoFbtPluginActivate = (
  host: DangoFbtPluginApi,
) => void | (() => void) | Promise<void | (() => void)>;
