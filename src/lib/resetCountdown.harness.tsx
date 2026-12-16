import { mount, signal, Text, View } from "nsh";
import { BodyProportionsManualPage } from "../pages/calibration/BodyProportionsManualPage";
import { HomePage } from "../pages/home/HomePage";
import { createEngineStore, createRouter, type OverviewDelta, type DangoFbtNativeBridge } from "../store";
import { Button } from "../ui";

const overviewRef: { current: ((delta: OverviewDelta) => void) | null } = { current: null };
const resetCount = signal(0);

const bridge: DangoFbtNativeBridge = {
  onOverview(listener) {
    overviewRef.current = listener;
    return () => { overviewRef.current = null; };
  },
  onUiState(listener) {
    listener({ bvhRecording: false, themeId: "dango-dark", locale: "en", fastMode: false });
    return () => {};
  },
  async dispatchCommand(command) {
    if (command.kind === "Reset") {
      resetCount.update((c) => c + 1);
    }
    return { kind: "Applied", acceptedRev: 1 };
  },
  format: (_locale, key) => key,
  formatRich: (_locale, key) => [{ kind: "Text", text: key }],
};

const store = createEngineStore(bridge);
const router = createRouter("/");
overviewRef.current?.({
  initial: true,
  profileEpoch: 1,
  updatedTrackers: [{
    key: { slot: 0, generation: 1 },
    rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "AA:01", sensorIndex: 0 } },
    status: { kind: "Active", status: "Ok" },
    assignedBone: "UpperChest",
    tps: 100,
  }],
  removedTrackers: [],
});

const screen = signal<"home" | "manual">("home");

mount(() => (
  <View class="flex-1">
    <View class="flex-row gap-2 p-2">
      <Button testID="tab-home" label="home" onPress={() => screen.set("home")} />
      <Button testID="tab-manual" label="manual" onPress={() => screen.set("manual")} />
      <Text testID="reset-dispatch-count">{`resets:${resetCount()}`}</Text>
    </View>
    <If when={screen() === "home"}>
      <HomePage
        store={store}
        router={router}
        mountingMethod="pose"
        resetDelaysMs={() => ({ full: 3_000, yaw: 0, mounting: 2_000 })}
      />
    </If>
    <If when={screen() === "manual"}>
      <BodyProportionsManualPage
        store={store}
        router={router}
        proportions={[{ bone: "NECK", metres: 0.1, minMetres: 0.02, maxMetres: 0.3 }]}
        heightMetres={1.7}
        skeletonSlot={() => <View class="flex-1" />}
        fullResetDelayMs={2_000}
      />
    </If>
  </View>
));
