import { computed, signal } from "nsh";
import type { EngineStore } from "../../store";
import { SLIMEVR_FONTS, type SlimeFontId } from "../../themes/fonts";
import type { SettingValues, SettingsBackend } from "./settingsBackend";

export interface NativeSettingsAdapter {
  store: EngineStore;
  getPreferences(): unknown;
  setPreference(key: string, value: string | number | boolean): unknown;
  openConfigDirectory(): void | Promise<void>;
  readRawConfig(): string | Promise<string>;
}

const defaults = {
  font: "poppins" as SlimeFontId,
  uiScalePercent: 100,
  minimizeToTray: false,
  startOnBoot: false,
  discordPresence: false,
  resetSounds: false,
  resetVolumePercent: 100,
  connectedTrackersWarning: true,
  homeLayout: "table" as SettingValues["homeLayout"],
  skeletonMesh: true,
  trackerDisplay: "all" as SettingValues["trackerDisplay"],
  developerMode: false,
} satisfies Partial<SettingValues>;

type UiPreferences = Pick<SettingValues, keyof typeof defaults>;

function readPreferences(json: unknown): UiPreferences {
  const stored = json !== null && typeof json === "object" ? json as Record<string, unknown> : {};
  const merged = { ...defaults };
  for (const key of Object.keys(defaults) as (keyof UiPreferences)[]) {
    const value = stored[key];
    if (key === "font") {
      if (typeof value === "string" && Object.hasOwn(SLIMEVR_FONTS, value)) merged.font = value as SlimeFontId;
    } else if (key === "homeLayout") {
      if (value === "cards" || value === "table") merged.homeLayout = value;
    } else if (key === "trackerDisplay") {
      if (value === "assigned" || value === "all") merged.trackerDisplay = value;
    } else if (key === "uiScalePercent" || key === "resetVolumePercent") {
      if (typeof value === "number") merged[key] = value;
    } else if (typeof value === "boolean") {
      (merged as Record<string, unknown>)[key] = value;
    }
  }
  return merged;
}

/** Mirrors native-owned UI preferences; unsupported engine settings remain absent. */
export function createNativeSettingsBackend(adapter: NativeSettingsAdapter): SettingsBackend {
  const preferences = signal(readPreferences(adapter.getPreferences()));
  const values = computed(() => ({
    ...preferences(),
    themeId: adapter.store.themeId(),
    locale: adapter.store.locale(),
    fastMode: adapter.store.fastMode(),
  }));
  const profiles = computed(() => {
    const settings = adapter.store.activeSettingsProfile();
    const user = adapter.store.activeUserProfile();
    return { settings: settings === null ? [] : [settings], user: user === null ? [] : [user] };
  });

  return {
    values,
    profiles,
    async set(key, value) {
      if (!Object.hasOwn(defaults, key) && key !== "themeId" && key !== "locale" && key !== "fastMode") {
        throw new Error(`Unsupported UI preference: ${key}`);
      }
      preferences.set(readPreferences(adapter.setPreference(key, value)));
    },
    async openConfigDirectory() {
      await adapter.openConfigDirectory();
    },
    async readRawConfig() {
      return adapter.readRawConfig();
    },
  };
}
