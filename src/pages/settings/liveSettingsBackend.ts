import { computed, signal } from "nsh";
import type { ChecklistStepId, EngineStore, ProfileEpoch } from "../../store";
import { SLIMEVR_FONTS, type SlimeFontId } from "../../themes/fonts";
import type { ProfileKind, SerialCommand, SerialState, SettingValues, SettingsBackend } from "./settingsBackend";

export interface NativeSettingsAdapter {
  store: EngineStore;
  getPreferences(): unknown;
  setPreference(key: string, value: string | number | boolean): unknown;
  getEngineSettings(): unknown;
  setEngineSetting(key: string, value: string | number | boolean): unknown;
  createProfile(kind: ProfileKind, name: string): unknown;
  deleteProfile(kind: ProfileKind, name: string): unknown;
  setChecklistMuted(step: ChecklistStepId, muted: boolean): unknown;
  serialStart(selection: string | null, baud: number): unknown;
  serialPoll(): unknown;
  serialSendCommand(port: string, command: SerialCommand): void | Promise<void>;
  serialSetWifi?(port: string, ssid: string, password: string): void | Promise<void>;
  serialStop(): void;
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

interface EngineSettingsSnapshot {
  values: Readonly<Partial<SettingValues>>;
  profiles: Readonly<Record<ProfileKind, readonly string[]>>;
  mutedChecklist: readonly ChecklistStepId[];
}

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

/** Settings, profile lists and console output are snapshots of the native session. */
export function createNativeSettingsBackend(adapter: NativeSettingsAdapter): SettingsBackend {
  const preferences = signal(readPreferences(adapter.getPreferences()));
  const updated = signal<{ epoch: ProfileEpoch | null; snapshot: EngineSettingsSnapshot } | null>(null);
  // Switching either profile increments the epoch. Never use a write receipt from the old one.
  const engine = computed(() => {
    const epoch = adapter.store.profileEpoch();
    const latest = updated();
    return latest && latest.epoch === epoch ? latest.snapshot : adapter.getEngineSettings() as EngineSettingsSnapshot;
  });
  const applySnapshot = (result: unknown, epoch: ProfileEpoch | null) => {
    updated.set({ epoch, snapshot: result as EngineSettingsSnapshot });
  };
  let serialListener: ((state: SerialState) => void) | null = null;
  const values = computed(() => ({
    ...engine().values,
    ...preferences(),
    themeId: adapter.store.themeId(),
    locale: adapter.store.locale(),
    fastMode: adapter.store.fastMode(),
  }));

  return {
    values,
    profiles: () => engine().profiles,
    mutedChecklist: () => engine().mutedChecklist,
    async set(key, value, epoch) {
      if (Object.hasOwn(defaults, key) || key === "themeId" || key === "locale" || key === "fastMode") {
        preferences.set(readPreferences(adapter.setPreference(key, value)));
        return;
      }
      if (epoch !== adapter.store.profileEpoch()) throw new Error("The active profile changed.");
      if (!Object.hasOwn(engine().values, key)) throw new Error(`Unsupported engine setting: ${key}`);
      applySnapshot(await adapter.setEngineSetting(key, value), epoch);
    },
    async createProfile(kind, name) {
      const epoch = adapter.store.profileEpoch();
      applySnapshot(await adapter.createProfile(kind, name), epoch);
    },
    async deleteProfile(kind, name) {
      const epoch = adapter.store.profileEpoch();
      applySnapshot(await adapter.deleteProfile(kind, name), epoch);
    },
    async setChecklistMuted(step, muted) {
      const epoch = adapter.store.profileEpoch();
      applySnapshot(await adapter.setChecklistMuted(step, muted), epoch);
    },
    observeSerial(listener, baud) {
      if (serialListener) throw new Error("The serial console is already open.");
      const initial = adapter.serialStart(null, baud) as SerialState;
      listener(initial);
      serialListener = listener;
      const timer = setInterval(() => listener(adapter.serialPoll() as SerialState), 250);
      return () => {
        if (serialListener !== listener) return;
        clearInterval(timer);
        serialListener = null;
        adapter.serialStop();
      };
    },
    async selectSerialPort(port) {
      if (!serialListener) throw new Error("The serial console is not open.");
      serialListener(adapter.serialStart(port, 115200) as SerialState);
    },
    async sendSerialCommand(port, command) {
      await adapter.serialSendCommand(port, command);
    },
    sendSerialWifi: adapter.serialSetWifi && (async (port, ssid, password) => {
      await adapter.serialSetWifi!(port, ssid, password);
    }),
    async openConfigDirectory() {
      await adapter.openConfigDirectory();
    },
    async readRawConfig() {
      return adapter.readRawConfig();
    },
  };
}
