import { cleanup, mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n } from "dangofbt-native";
import { createEngineStore, type TrackerKeyId, type TrackerSummary, type UiLocaleSpan, type UiState } from "../../store";
import { createAudioController } from "../audio";
import { setupDesktopIntegrations } from "../trayAndLifecycle";
import { BehaviorSettings } from "../../pages/settings/AppAndProfilesSettings";
import type { SettingsBackend, SettingValues } from "../../pages/settings/settingsBackend";
import { Button } from "../../ui";

function SteamVrLifecycleFixture() {
  let pushUiState: ((state: UiState) => void) | null = null;
  let exitSeq = 0;
  let resolveDriverSync: (() => void) | null = null;
  const events = signal<string[]>([]);
  const beforeQuitCount = signal(0);
  const closeWithSteamVr = signal(false);
  const steamvrSupported = signal(true);
  const prefValues = signal<Partial<SettingValues>>({
    resetSounds: false,
    resetVolumePercent: 50,
    connectedTrackersWarning: true,
    closeBehavior: "minimize",
    gamepadNavigation: true,
    startOnBoot: false,
    startWithSteamVr: false,
    closeWithSteamVr: false,
    steamVrOverlay: true,
    steamVrTrackerAlerts: true,
    steamVrHidTrackerAlerts: false,
    steamVrLowBatteryAlerts: true,
    steamVrCalibrationGuide: true,
    discordPresence: false,
    bvhDirectory: "",
  });

  const activeTracker: TrackerSummary = {
    key: { slot: 0, generation: 1 },
    rowRevision: 1,
    tps: 100,
    identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "AA:BB:CC:DD:EE:FF", sensorIndex: 0 } },
    status: { kind: "Active", status: "Ok" },
  };
  const trackers = new Map<TrackerKeyId, TrackerSummary>([["0:1", activeTracker]]);

  const store = createEngineStore({
    onOverview(listener) {
      listener({
        initial: true,
        revisions: { accepted: 1, applied: 1, durable: 1 },
        profileEpoch: 1,
        activeSettingsProfile: "default",
        activeUserProfile: "default",
        updatedTrackers: [activeTracker],
        removedTrackers: [],
        dongles: [],
        checklistBits: 0,
        trackingPaused: false,
      });
      return () => {};
    },
    onUiState(listener) {
      pushUiState = listener;
      listener({ bvhRecording: false, steamvrRunning: false, steamvrExitSeq: 0, themeId: "dango-dark", locale: "en", fastMode: false });
      return () => { pushUiState = null; };
    },
    dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
    format: (_locale, key, args) => NativeI18n.format("en", key, args ?? null),
    formatRich(_locale, key, args) {
      const spans = NativeI18n.formatRich("en", key, args ?? null);
      return Array.isArray(spans) ? (spans as readonly UiLocaleSpan[]) : [{ kind: "Text", text: key }];
    },
  });
  store.trackerKeys = () => [...trackers.keys()];
  store.tracker = (key) => trackers.get(typeof key === "string" ? key : `${key.slot}:${key.generation}`);

  const audio = createAudioController({ enabled: () => false, volumePercent: () => 0 });
  const desktop = setupDesktopIntegrations({
    store,
    audio,
    getWindow: () => null,
    minimizeToTray: () => true,
    closeBehavior: () => "minimize",
    closeWithSteamVr: () => closeWithSteamVr(),
    beforeSteamVrClose: async () => {
      events.update((list) => [...list, "driver-start"]);
      await new Promise<void>((resolve) => {
        resolveDriverSync = () => {
          events.update((list) => [...list, "driver-done"]);
          resolve();
        };
      });
    },
    connectedTrackersWarning: () => true,
    shortcuts: () => [],
    shortcutRecording: () => false,
    resetDelaysMs: () => ({ full: 0, yaw: 0, mounting: 0 }),
    beforeQuit: async () => {
      events.update((list) => [...list, "before-quit"]);
      beforeQuitCount.set(beforeQuitCount() + 1);
    },
  });
  cleanup(() => {
    desktop.dispose();
    store.dispose();
  });

  const settings: SettingsBackend = {
    values: () => prefValues(),
    steamvrLifecycleSupported: () => steamvrSupported(),
    set: async (key, value) => {
      prefValues.update((prev) => ({ ...prev, [key]: value }));
      if (key === "closeWithSteamVr") closeWithSteamVr.set(Boolean(value));
    },
  };

  return (
    <Window id="main" title="SteamVR Lifecycle Fixture">
      <View testID="behavior-settings-fixture" class="flex-1 gap-3 p-4">
        <View class="flex-row items-center gap-2">
          <Button
            testID="emit-steamvr-exit"
            label="emit-steamvr-exit"
            onPress={() => {
              exitSeq += 1;
              pushUiState?.({ bvhRecording: false, steamvrRunning: false, steamvrExitSeq: exitSeq, themeId: "dango-dark", locale: "en", fastMode: false });
            }}
          />
          <Button
            testID="toggle-close-with-steamvr"
            label="toggle-close-with-steamvr"
            onPress={() => {
              const next = !closeWithSteamVr();
              closeWithSteamVr.set(next);
              prefValues.update((prev) => ({ ...prev, closeWithSteamVr: next }));
            }}
          />
          <Button
            testID="toggle-steamvr-supported"
            label="toggle-steamvr-supported"
            onPress={() => steamvrSupported.set(!steamvrSupported())}
          />
          <Button
            testID="finish-driver-sync"
            label="finish-driver-sync"
            onPress={() => {
              const done = resolveDriverSync;
              resolveDriverSync = null;
              done?.();
            }}
          />
          <View testID="lifecycle-events">
            <Text>{events().join(",")}</Text>
          </View>
          <View testID="before-quit-count">
            <Text>{String(beforeQuitCount())}</Text>
          </View>
        </View>
        <BehaviorSettings store={store} settings={settings} />
      </View>
    </Window>
  );
}

mount(() => <SteamVrLifecycleFixture />);
