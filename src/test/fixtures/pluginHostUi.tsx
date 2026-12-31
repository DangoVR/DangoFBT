import { cleanup, host, mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n } from "dangofbt-native";
import {
  createEngineStore,
  createRouter,
  type DongleSummary,
  type OverviewDelta,
  type TrackerSummary,
} from "../../store";
import {
  DongleDetailPage,
  TrackerDetailPage,
  type DongleDetailSnapshot,
  type DongleDetailSource,
  type TrackerDetailSnapshot,
  type TrackerDetailSource,
} from "../../pages/tracker";
import { Navbar } from "../../pages/shell";
import { PluginsSettings } from "../../pages/settings/PluginsSettings";
import {
  registerDonglePanel,
  registerNavPage,
  registerSettingsPanel,
  registerTrackerPanel,
  unregisterPluginByOwner,
} from "../../lib/plugins";
import { Button } from "../../ui";
import { applyDangoFbtTheme } from "../../themes/presets";

function PluginHostUiFixture() {
  applyDangoFbtTheme("dango-dark");
  const mode = signal<"tracker" | "dongle" | "navbar" | "compact-navbar" | "settings">("tracker");
  const router = createRouter("/tracker/2/1");

  let publishOverview: ((delta: OverviewDelta) => void) | null = null;
  let publishTrackerDetails: ((snap: TrackerDetailSnapshot) => void) | null = null;
  let publishDongleDetails: ((snap: DongleDetailSnapshot) => void) | null = null;

  let currentTracker: TrackerSummary = {
    key: { slot: 2, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "AA:BB:CC:DD:EE:FF", sensorIndex: 2 } },
    status: { kind: "Active", status: "Ok" },
    tps: 100,
    dongleId: "rx-plugin-1",
  };
  let currentDongle: DongleSummary = {
    id: "rx-plugin-1",
    connected: true,
    pairedCount: 1,
  };

  const store = createEngineStore({
    onOverview(listener) {
      publishOverview = listener;
      listener({
        initial: true,
        profileEpoch: 1,
        updatedTrackers: [currentTracker],
        removedTrackers: [],
        dongles: [currentDongle],
      });
      return () => { publishOverview = null; };
    },
    onUiState(listener) {
      listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
      return () => {};
    },
    async dispatchCommand() { throw new Error("Unexpected command"); },
    format: (locale, key, args) => NativeI18n.format(locale, key, args),
    formatRich: (locale, key, args) => [{ kind: "Text", text: NativeI18n.format(locale, key, args) }],
  });

  const trackerSource: TrackerDetailSource<never> = {
    onDetails(_key, publish) {
      publishTrackerDetails = publish;
      publish({});
      return () => { publishTrackerDetails = null; };
    },
  };
  const dongleSource: DongleDetailSource<never> = {
    onDetails(_id, publish) {
      publishDongleDetails = publish;
      publish({});
      return () => { publishDongleDetails = null; };
    },
  };

  let trackerRenderCount = 0;
  let dongleRenderCount = 0;
  let shouldThrow = true;
  let shouldThrowReplace = true;

  const trackerLocalClicks = signal(0);
  const dongleLocalClicks = signal(0);

  registerTrackerPanel({
    id: "test.fixture.tracker.good",
    pluginId: "test.fixture",
    title: "Tracker Plugin",
    order: 10,
    render: (ctx) => {
      trackerRenderCount += 1;
      return (
        <View class="gap-1">
          <Text testID="tracker-plugin-summary">
            {`renders=${trackerRenderCount}|id=${ctx.persistentId ?? "none"}|conn=${ctx.connected}|mfr=${ctx.manufacturer ?? ""}|model=${ctx.model ?? ""}|clicks=${trackerLocalClicks()}`}
          </Text>
          <Button
            testID="tracker-plugin-inc"
            size="sm"
            label="IncTracker"
            onPress={() => trackerLocalClicks.set(trackerLocalClicks() + 1)}
          />
        </View>
      );
    },
  });

  registerTrackerPanel({
    id: "test.fixture.tracker.flaky",
    pluginId: "test.fixture",
    title: "Flaky Panel",
    order: 20,
    render: () => {
      if (shouldThrow) throw new Error("boom-once");
      return <Text testID="flaky-recovered">Flaky OK</Text>;
    },
  });

  registerTrackerPanel({
    id: "test.fixture.tracker.replace",
    pluginId: "test.fixture",
    title: "Replaceable Panel",
    order: 30,
    render: () => {
      if (shouldThrowReplace) throw new Error("boom-replace");
      return <Text>never</Text>;
    },
  });

  registerDonglePanel({
    id: "test.fixture.dongle.good",
    pluginId: "test.fixture",
    title: "Dongle Plugin",
    order: 10,
    render: (ctx) => {
      dongleRenderCount += 1;
      return (
        <View class="gap-1">
          <Text testID="dongle-plugin-summary">
            {`renders=${dongleRenderCount}|id=${ctx.id}|conn=${ctx.connected}|mfr=${ctx.manufacturer ?? ""}|model=${ctx.model ?? ""}|board=${ctx.board ?? ""}|clicks=${dongleLocalClicks()}`}
          </Text>
          <Button
            testID="dongle-plugin-inc"
            size="sm"
            label="IncDongle"
            onPress={() => dongleLocalClicks.set(dongleLocalClicks() + 1)}
          />
        </View>
      );
    },
  });

  registerNavPage({
    id: "test.fixture.nav",
    pluginId: "test.fixture",
    title: "Unknown Icon Page",
    icon: "definitely-not-a-valid-icon",
    render: () => <Text>Nav Content</Text>,
  });

  registerSettingsPanel({
    id: "test.fixture.settings",
    pluginId: "test.fixture",
    title: "Fixture Settings Card",
    render: () => <Text testID="fixture-settings-body">Fixture Settings Body</Text>,
  });

  cleanup(() => {
    unregisterPluginByOwner("test.fixture");
    store.dispose();
  });

  host.on("mode", (next) => {
    mode.set(next as "tracker" | "dongle" | "navbar" | "compact-navbar" | "settings");
  });
  host.on("trackerTelemetryTick", () => {
    currentTracker = {
      ...currentTracker,
      rowRevision: currentTracker.rowRevision + 1,
      tps: currentTracker.tps + 5,
      batteryPct: 0.75,
    };
    publishOverview?.({
      initial: false,
      profileEpoch: 1,
      updatedTrackers: [currentTracker],
      removedTrackers: [],
    });
  });
  host.on("trackerRepeatDetails", () => {
    publishTrackerDetails?.({ manufacturer: "DangoLab", model: "SmolV2" });
  });
  host.on("trackerTimeout", (timedOut) => {
    currentTracker = {
      ...currentTracker,
      rowRevision: currentTracker.rowRevision + 1,
      status: timedOut ? { kind: "Active", status: "TimedOut" } : { kind: "Active", status: "Ok" },
    };
    publishOverview?.({
      initial: false,
      profileEpoch: 1,
      updatedTrackers: [currentTracker],
      removedTrackers: [],
    });
  });
  host.on("clearFlaky", () => {
    shouldThrow = false;
  });
  host.on("replaceFlaky", () => {
    shouldThrowReplace = false;
    registerTrackerPanel({
      id: "test.fixture.tracker.replace",
      pluginId: "test.fixture",
      title: "Replaceable Panel",
      order: 30,
      render: () => <Text testID="flaky-replaced">Replaced OK</Text>,
    });
  });
  host.on("donglePairedTick", () => {
    currentDongle = { ...currentDongle, pairedCount: currentDongle.pairedCount + 1 };
    publishOverview?.({
      initial: false,
      profileEpoch: 1,
      updatedTrackers: [],
      removedTrackers: [],
      dongles: [currentDongle],
    });
  });
  host.on("dongleDetails", (payload) => {
    publishDongleDetails?.(payload as DongleDetailSnapshot);
  });
  host.on("dongleConnected", (connected) => {
    currentDongle = { ...currentDongle, connected: Boolean(connected) };
    publishOverview?.({
      initial: false,
      profileEpoch: 1,
      updatedTrackers: [],
      removedTrackers: [],
      dongles: [currentDongle],
    });
  });
  host.on("updateNavPage", () => {
    registerNavPage({
      id: "test.fixture.nav",
      pluginId: "test.fixture",
      title: "Updated Nav Page",
      icon: "plug",
      render: () => <Text>Nav Content</Text>,
    });
  });

  return (
    <View class="flex-1 bg-background p-2">
      <If when={mode() === "tracker"}>
        <TrackerDetailPage
          store={store}
          router={router}
          trackerKey={currentTracker.key}
          source={trackerSource}
          charts={() => <View />}
        />
      </If>
      <If when={mode() === "dongle"}>
        <DongleDetailPage
          store={store}
          router={router}
          id="rx-plugin-1"
          source={dongleSource}
          charts={() => <View />}
        />
      </If>
      <If when={mode() === "navbar"}>
        <View class="min-h-0 flex-1 flex-row">
          <Navbar router={router} t={store.t} />
        </View>
      </If>
      <If when={mode() === "compact-navbar"}>
        <Navbar router={router} t={store.t} compact />
      </If>
      <If when={mode() === "settings"}>
        <PluginsSettings store={store} />
      </If>
    </View>
  );
}

mount(() => (
  <Window id="main" title="Plugin Host UI Fixture">
    <PluginHostUiFixture />
  </Window>
));
