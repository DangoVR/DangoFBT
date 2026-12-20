import { batch, cleanup, host, mount, Scroll, signal, Text } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n } from "dangofbt-native";
import { createEngineStore } from "../../../store";
import { GameOffsetsSettings } from "../GameOffsetsSettings";
import type { GameOffsets, SettingsBackend } from "../settingsBackend";

mount(() => {
  const store = createEngineStore({
    onOverview: () => () => {},
    onUiState: () => () => {},
    dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
    format: (_, key, args) => NativeI18n.format("en", key, args),
    formatRich: (_, key, args) => [{ kind: "Text", text: NativeI18n.format("en", key, args) }],
  });
  cleanup(() => store.dispose());
  const initial = Array.from({ length: 8 }, () => ({ up: 0, forward: 0 }));
  initial[3] = { up: 1, forward: 3 };
  initial[4] = { up: 2, forward: -3 };
  const saved = signal<GameOffsets>({
    enabled: false, armPercent: 100, elbowShiftCm: 0, kneeShiftCm: 0,
    proportionsEnabled: true, pointsEnabled: true, points: initial,
  });
  const writes = signal<string[]>([]);
  const preview = signal<GameOffsets | null>(null);
  const active = signal(true);
  const mounted = signal(true);
  host.on<boolean>("active", active.set);
  host.on<boolean>("mounted", mounted.set);
  store.applyDelta({ initial: true, profileEpoch: 7, updatedTrackers: [], removedTrackers: [] });
  let reject = false;
  host.on<boolean>("reject", (value) => { reject = value; });
  host.on("profile", () => batch(() => {
    store.applyDelta({ initial: true, profileEpoch: 8, updatedTrackers: [], removedTrackers: [] });
    preview.set(null);
    saved.set({
      enabled: false, armPercent: 97, elbowShiftCm: -1.2, kneeShiftCm: 2.4,
      proportionsEnabled: false, pointsEnabled: true, points: initial.map(() => ({ up: 4, forward: 0 })),
    });
  }));
  host.on("tracker", () => store.applyDelta({
    initial: false, removedTrackers: [], updatedTrackers: [{
      key: { slot: 0, generation: 1 }, rowRevision: 1, assignedBone: "Hip", tps: 60,
      identity: { kind: "Ephemeral", origin: "SessionOnlyHardware", name: "Hip" },
      status: { kind: "Active", status: "Ok" },
    }],
  }));
  const settings: SettingsBackend = {
    gameOffsets: saved,
    gameOffsetLimits: () => ({ cm: 10, shiftCm: 5, armMin: 80, armMax: 120 }),
    gameOffsetsActive: active,
    previewGameOffsets(offsets, epoch) {
      if (epoch !== store.profileEpoch() || (reject && offsets)) throw new Error("preview rejected");
      preview.set(offsets);
    },
    async setGameOffsets(offsets, epoch) {
      if (reject) throw new Error("internal error");
      writes.set([...writes(), JSON.stringify({ epoch, ...offsets })]);
      preview.set(null);
      saved.set(offsets);
    },
    routing: () => ({ Hip: { driver: "on", vrchat: "off" }, LeftUpperLeg: { vrchat: "on" }, RightUpperLeg: { vmc: "required" } }),
    driverBindings: () => "connected",
  };
  return (
    <Window id="main" title="Game offsets">
      <Scroll class="flex-1">
        <If when={mounted()}>
          <GameOffsetsSettings store={store} settings={settings} />
        </If>
        <Text>{`preview:${JSON.stringify(preview())}`}</Text>
        <Each of={writes()}>{(write) => <Text>{write()}</Text>}</Each>
      </Scroll>
    </Window>
  );
});
