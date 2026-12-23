import { cleanup, host, mount, signal, Text, View } from "nsh";
import { Tray, Window, type MenuItem, type TrayOptions, type WindowRef } from "nsh/desktop";
import { NativeI18n } from "dangofbt-native";
import { createEngineStore, type TrackerKeyId, type TrackerSummary, type UiLocaleSpan } from "../../store";
import { createAudioController } from "../audio";
import { CloseConfirmDialog } from "../CloseConfirmDialog";
import { setupDesktopIntegrations, type DesktopIntegrationHandle } from "../trayAndLifecycle";
import { Button } from "../../ui";

function ConnectedWarningFixture() {
  let mainWindow: WindowRef | null = null;
  let latestTrayQuit: (() => void) | null = null;
  const closeBehavior = signal<"ask" | "minimize" | "quit">("quit");
  const connectedTrackersWarning = signal(true);
  const chooseCalls = signal<string[]>([]);
  const disableWarningCalls = signal(0);
  const quitCalls = signal(0);
  const rememberAttempted = signal(false);

  const originalTraySet = Tray.set;
  Tray.set = ((options: TrayOptions | null) => {
    const quitLabel = NativeI18n.format("en", "tray_menu-quit");
    const quitItem = (options?.menu ?? []).find(
      (item): item is Extract<MenuItem, { onSelect?: () => void }> =>
        Boolean(item && "label" in item && item.label === quitLabel && "onSelect" in item),
    );
    latestTrayQuit = typeof quitItem?.onSelect === "function" ? quitItem.onSelect : null;
    originalTraySet(options);
  }) as typeof Tray.set;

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
      listener({ bvhRecording: false, steamvrRunning: false, steamvrExitSeq: 0, themeId: "dango-dark", locale: "en", fastMode: false });
      return () => {};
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

  const createDesktop = (): DesktopIntegrationHandle => {
    const audio = createAudioController({ enabled: () => false, volumePercent: () => 0 });
    return setupDesktopIntegrations({
      store,
      audio,
      getWindow: () => mainWindow,
      minimizeToTray: () => closeBehavior() === "minimize",
      closeBehavior: () => closeBehavior(),
      onChooseMinimizeToTray: async (minimize) => {
        const next = minimize ? "minimize" : "quit";
        closeBehavior.set(next);
        chooseCalls.update((list) => [...list, next]);
      },
      onDisableConnectedTrackersWarning: async () => {
        connectedTrackersWarning.set(false);
        disableWarningCalls.set(disableWarningCalls() + 1);
      },
      connectedTrackersWarning: () => connectedTrackersWarning(),
      shortcuts: () => [],
      shortcutRecording: () => false,
      resetDelaysMs: () => ({ full: 0, yaw: 0, mounting: 0 }),
      quitApp: () => {
        quitCalls.set(quitCalls() + 1);
      },
    });
  };

  const desktop = signal<DesktopIntegrationHandle>(createDesktop());
  const stopHostRemember = host.on("try-set-remember", () => {
    desktop().setClosePromptRemember(true);
    rememberAttempted.set(desktop().closePromptRemember());
  });
  cleanup(() => {
    stopHostRemember();
    desktop().dispose();
    Tray.set = originalTraySet;
    store.dispose();
  });

  return (
    <Window
      id="main"
      title="Connected Warning Fixture"
      closeOnPress={false}
      ref={(ref) => {
        mainWindow = ref;
        ref?.on("closePress", () => desktop().handleWindowCloseRequest());
      }}
    >
      <View testID="connected-warning-fixture" class="flex-1 gap-2 p-4">
        <View class="flex-row flex-wrap gap-2">
          <Button testID="mode-ask" label="mode-ask" onPress={() => closeBehavior.set("ask")} />
          <Button testID="mode-minimize" label="mode-minimize" onPress={() => closeBehavior.set("minimize")} />
          <Button testID="mode-quit" label="mode-quit" onPress={() => closeBehavior.set("quit")} />
          <Button testID="enable-warning" label="enable-warning" onPress={() => connectedTrackersWarning.set(true)} />
          <Button testID="trigger-tray-quit" label="trigger-tray-quit" onPress={() => latestTrayQuit?.()} />
          <Button
            testID="restart-session"
            label="restart-session"
            onPress={() => {
              desktop().dispose();
              desktop.set(createDesktop());
            }}
          />
        </View>
        <View testID="state-close-behavior"><Text>{closeBehavior()}</Text></View>
        <View testID="state-warning-enabled"><Text>{String(connectedTrackersWarning())}</Text></View>
        <View testID="state-choose-calls"><Text>{chooseCalls().join(",")}</Text></View>
        <View testID="state-choose-count"><Text>{String(chooseCalls().length)}</Text></View>
        <View testID="state-disable-calls"><Text>{String(disableWarningCalls())}</Text></View>
        <View testID="state-quit-calls"><Text>{String(quitCalls())}</Text></View>
        <View testID="state-remember-value"><Text>{String(rememberAttempted())}</Text></View>
        <CloseConfirmDialog
          t={store.t}
          prompt={() => desktop().closePrompt()}
          remember={() => desktop().closePromptRemember()}
          onRememberChange={(remember) => desktop().setClosePromptRemember(remember)}
          disableWarning={() => desktop().closePromptDisableWarning()}
          onDisableWarningChange={(disable) => desktop().setClosePromptDisableWarning(disable)}
          onResolve={(action) => desktop().resolveClosePrompt(action)}
        />
      </View>
    </Window>
  );
}

mount(ConnectedWarningFixture);
