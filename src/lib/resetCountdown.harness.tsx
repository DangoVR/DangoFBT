import { mount, signal, Text, View } from "nsh";
import {
  createAudioController,
  createResetFeedbackObserver,
  resetSoundTypeOf,
  SOUND_CUE_KEYS,
  synthesizeSoundCue,
  type ResetSoundType,
  type SoundCueKey,
} from "../desktop/audio";
import { BodyProportionsManualPage } from "../pages/calibration/BodyProportionsManualPage";
import { HomePage } from "../pages/home/HomePage";
import { createEngineStore, createRouter, type OverviewDelta, type DangoFbtNativeBridge } from "../store";
import { Button } from "../ui";
import { createResetCountdown, type ResetCountdownAudio } from "./resetCountdown";

const overviewRef: { current: ((delta: OverviewDelta) => void) | null } = { current: null };
const resetCount = signal(0);
const homeAudioEvents = signal<string[]>([]);
let homeAudioStartAt: number | null = null;
let resetSeq = 0;

function identifyCue(source: string | Uint8Array): SoundCueKey | null {
  for (const key of SOUND_CUE_KEYS) {
    if (source === synthesizeSoundCue(key)) return key;
  }
  return null;
}

const homeAudio = createAudioController({
  enabled: () => true,
  volumePercent: () => 80,
  soundApi: {
    available: async () => true,
    load: async (source) => ({
      play: (opts) => {
        if ((opts?.volume ?? 1) <= 0) return;
        const cue = identifyCue(source);
        if (!cue) return;
        const now = performance.now();
        if (homeAudioStartAt === null) homeAudioStartAt = now;
        const offset = Math.round(now - homeAudioStartAt);
        homeAudioEvents.update((list) => [...list, `${cue}@${offset}`]);
      },
      dispose: () => {},
    }),
  },
});
homeAudio.preload();
const observeResetEnd = createResetFeedbackObserver(homeAudio);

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
      const soundType = resetSoundTypeOf(command.reset);
      if (soundType) {
        resetSeq += 1;
        observeResetEnd({ initial: false, lastReset: { seq: resetSeq, kind: soundType } });
      }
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

const screen = signal<"home" | "manual" | "cadence">("home");

function CadenceProbe() {
  const events = signal<string[]>([]);
  const mounted = signal(true);
  let startAt = 0;
  const elapsed = () => Math.round(performance.now() - startAt);
  const record = (entry: string) => events.update((list) => [...list, `${entry}@${elapsed()}`]);
  const audio: ResetCountdownAudio = {
    playResetInit: (kind) => record(`init:${kind}`),
    playResetTick: (kind, sec) => record(`tick:${kind}:${sec}`),
  };

  function Runner() {
    const countdown = createResetCountdown<"full" | "fractional" | "yaw">();
    const startRun = (kind: "full" | "fractional" | "yaw", ms: number, soundType: ResetSoundType) => {
      events.set([]);
      startAt = performance.now();
      countdown.start(kind, ms, () => record(`done:${kind}`), { audio, soundType });
    };
    return (
      <View class="flex-row gap-2">
        <Button testID="cadence-3000" label="3000ms" onPress={() => startRun("full", 3_000, "full")} />
        <Button testID="cadence-1400" label="1400ms" onPress={() => startRun("fractional", 1_400, "full")} />
        <Button testID="cadence-2500" label="2500ms" onPress={() => startRun("yaw", 2_500, "yaw")} />
        <Button testID="cadence-cancel" label="cancel" onPress={() => countdown.cancel()} />
        <Text testID="cadence-seconds">{`sec:${countdown.counting()?.secondsLeft ?? "none"}`}</Text>
      </View>
    );
  }

  return (
    <View class="gap-2 p-2">
      <If when={mounted()}>
        {() => <Runner />}
      </If>
      <Button testID="cadence-unmount" label="unmount" onPress={() => mounted.set(false)} />
      <Text testID="cadence-log">{`log:${events().join(",")}`}</Text>
    </View>
  );
}

mount(() => (
  <View class="flex-1">
    <View class="flex-row gap-2 p-2">
      <Button testID="tab-home" label="home" onPress={() => screen.set("home")} />
      <Button testID="tab-manual" label="manual" onPress={() => screen.set("manual")} />
      <Button testID="tab-cadence" label="cadence" onPress={() => screen.set("cadence")} />
      <Button testID="clear-home-audio" label="clear-audio" onPress={() => { homeAudioStartAt = null; homeAudioEvents.set([]); }} />
      <Text testID="reset-dispatch-count">{`resets:${resetCount()}`}</Text>
      <Text testID="home-audio-log">{`audio:${homeAudioEvents().join(",")}`}</Text>
    </View>
    <If when={screen() === "home"}>
      <HomePage
        store={store}
        router={router}
        mountingMethod="pose"
        audio={homeAudio}
        resetDelaysMs={() => ({ full: 3_000, mounting: 2_000 })}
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
    <If when={screen() === "cadence"}>
      <CadenceProbe />
    </If>
  </View>
));
