import { batch, cleanup, host, mount, Scroll, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n } from "dangofbt-native";
import { QuickSearchDialog } from "../../../components/QuickSearchDialog";
import { clearGameRecalibration, gameRecalibrationNeeded } from "../../../lib/gameOutputs";
import { createEngineStore, createRouter, type RouteId } from "../../../store";
import { GameOffsetsSettings } from "../GameOffsetsSettings";
import type { GameAvatar, GameOffsetEdit, GameOffsets, SettingsBackend } from "../settingsBackend";

mount(() => {
  const resets = signal<string[]>([]);
  const store = createEngineStore({
    onOverview: () => () => {},
    onUiState: () => () => {},
    dispatchCommand: async (command) => {
      if (command.kind === "Reset") {
        resets.set([...resets(), command.reset.kind]);
      }
      return { kind: "Applied", acceptedRev: 1 };
    },
    format: (_, key, args) => NativeI18n.format("en", key, args),
    formatRich: (_, key, args) => [{ kind: "Text", text: NativeI18n.format("en", key, args) }],
  });
  cleanup(() => store.dispose());
  const initial = Array.from({ length: 8 }, () => ({ up: 0, forward: 0 }));
  initial[3] = { up: 1, forward: 3 };
  initial[4] = { up: 2, forward: -3 };
  const neutral = {
    legPercent: 100, torsoPercent: 100, chestShiftCm: 0, shoulderPercent: 100, hipPercent: 100,
    ankleHeightCm: 0, ankleShiftCm: 0,
    hipAnchor: "legs" as const, chestAnchor: "center" as const, chestRotationPercent: 50, ankleMode: "skeleton" as const,
  };
  const avatar = signal<string | null>(null);
  const modesRead = signal(false);
  const developerMode = signal(true);
  const migrationNotice = signal(false);
  const skeletonMesh = signal(true);
  const avatars = signal<Record<string, GameAvatar>>({});
  const avatarNames = signal<Record<string, string>>({});
  host.on<string | null>("avatar", avatar.set);
  host.on<boolean>("developerMode", developerMode.set);
  host.on<boolean>("migrationNotice", migrationNotice.set);
  host.on<boolean>("skeletonMesh", skeletonMesh.set);
  const saved = signal<GameOffsets>({
    ...neutral, enabled: false, armPercent: 100, elbowShiftCm: 0, kneeShiftCm: 0,
    proportionsEnabled: true, pointsEnabled: true, footAnchor: "ankle", points: initial,
  });
  host.on("zeroPoints", () => saved.set({ ...saved(), points: initial.map(() => ({ up: 0, forward: 0 })) }));
  const writes = signal<string[]>([]);
  const preview = signal<GameOffsetEdit | null>(null);
  const active = signal(true);
  const mounted = signal(true);
  const embedded = signal(false);
  const mountingMethod = signal<"unknown" | "step" | "pose" | "manual">("step");
  const selectedMethods = signal<string[]>([]);
  const routing = signal<Record<string, { driver?: "on" | "off" | "required"; vrchat?: "on" | "off" | "required"; vmc?: "on" | "off" | "required" }>>({
    Hip: { driver: "on", vrchat: "off" },
    LeftUpperLeg: { vrchat: "on" },
    RightUpperLeg: { vmc: "required" },
  });
  const router = createRouter("/onboarding/body-proportions/manual");
  router.navigate("/onboarding/body-proportions/game-offsets", { alonePage: true });
  host.on<boolean>("active", active.set);
  host.on<boolean>("mounted", mounted.set);
  host.on<boolean>("embedded", embedded.set);
  host.on<"unknown" | "step" | "pose" | "manual">("mountingMethod", mountingMethod.set);
  host.on<typeof routing extends { (): infer T } ? T : never>("routing", routing.set);
  host.on<RouteId>("navigate", (to) => router.navigate(to));
  host.on("wizard", () => router.navigate("/onboarding/body-proportions/game-offsets", { alonePage: false }));
  host.on("goBack", () => { router.goBack(); });
  host.on("dismissRecalibration", () => clearGameRecalibration(store));
  host.on("returnToGameOffsets", () => router.navigate("/onboarding/body-proportions/game-offsets", { alonePage: true }));
  store.applyDelta({ initial: true, profileEpoch: 7, updatedTrackers: [], removedTrackers: [] });
  let reject = false;
  host.on<boolean>("reject", (value) => { reject = value; });
  host.on("profile", () => batch(() => {
    store.applyDelta({ initial: true, profileEpoch: 8, updatedTrackers: [], removedTrackers: [] });
    preview.set(null);
    avatars.set({});
    avatarNames.set({});
    saved.set({
      ...neutral, enabled: false, armPercent: 97, elbowShiftCm: -1.2, kneeShiftCm: 2.4,
      proportionsEnabled: false, pointsEnabled: true, footAnchor: "ankle", points: initial.map(() => ({ up: 4, forward: 0 })),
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
    values: () => ({
      mountingMethod: mountingMethod(),
      developerMode: developerMode(),
      gameOffsetsDevMigrationNotice: migrationNotice(),
      skeletonMesh: skeletonMesh(),
    }),
    async set(key, value) {
      if (key === "developerMode") developerMode.set(Boolean(value));
      else if (key === "gameOffsetsDevMigrationNotice") migrationNotice.set(Boolean(value));
      else if (key === "skeletonMesh") skeletonMesh.set(Boolean(value));
    },
    gameOffsets: saved,
    gameAvatarNames: () => avatarNames(),
    listGameAvatars: () => avatars(),
    async setGameAvatarName(id, name, epoch) {
      if (epoch !== store.profileEpoch()) throw new Error("Profile changed");
      const trimmed = name?.trim() ?? "";
      const next = { ...avatarNames() };
      if (trimmed) next[id] = trimmed;
      else delete next[id];
      avatarNames.set(next);
    },
    async clearGameAvatar(epoch) {
      if (epoch !== store.profileEpoch()) throw new Error("Profile changed");
      avatar.set(null);
    },
    vrcWarnings: () => modesRead() ? [
      { id: "avatarMeasurementTypeOk", label: "", current: "Arm Span", recommended: "Height", valid: false, muted: true },
      { id: "spineModeOk", label: "", current: "Lock Both", recommended: "Lock Hip", valid: false, muted: false },
    ] : null,
    refreshVrcWarnings: () => modesRead.set(true),
    gameAvatars: () => {
      const id = avatar();
      const body = id && avatars()[id];
      return id && body ? { [id]: body } : {};
    },
    vrcOscStatus: () => ({
      enabled: true, avatarId: avatar(), avatarEyeHeightM: null, headsetHeightM: null, wristDistanceM: null,
      inputState: "listening", inputPort: 9001, inputError: null, lastInputElapsedMs: 0,
      trackingDataState: "received", lastTrackingElapsedMs: 0, outputState: "ready", outputAddress: "127.0.0.1",
      outputPort: 9000, targetSource: "manual", lastFrameSentElapsedMs: 0, oscqueryState: "disabled", oscqueryPort: null,
    }),
    gameOffsetLimits: () => ({ cm: 15, shiftCm: 10, armMin: 80, armMax: 120, legMin: 75, legMax: 125, torsoMin: 75, torsoMax: 125 }),
    gameOffsetsActive: active,
    previewGameOffsets(offsets, epoch) {
      if (epoch !== store.profileEpoch() || (offsets && (reject || offsets.currentAvatarId !== avatar()))) {
        throw new Error("preview rejected");
      }
      preview.set(offsets);
    },
    async setGameOffsets(offsets, epoch) {
      if (reject) throw new Error("internal error");
      const { avatarId, avatarPoints, removeAvatar, currentAvatarId, enabled, proportionsEnabled, pointsEnabled, footAnchor, points, ...body } = offsets;
      if (avatarPoints && !avatarId) throw new Error("Missing avatar");
      if (currentAvatarId !== avatar()) throw new Error("Avatar changed");
      writes.set([...writes(), JSON.stringify({ epoch, ...offsets })]);
      preview.set(null);
      if (!avatarId) {
        saved.set({ ...body, enabled, proportionsEnabled, pointsEnabled, footAnchor, points });
        return;
      }
      const map = { ...avatars() };
      if (removeAvatar) delete map[avatarId];
      else map[avatarId] = avatarPoints ? { ...body, points } : body;
      batch(() => {
        avatars.set(map);
        saved.set({ ...saved(), enabled, proportionsEnabled, pointsEnabled, footAnchor, points: avatarPoints ? saved().points : points });
      });
    },
    routing,
    driverBindings: () => "connected",
  };
  return (
    <Window id="main" title="Game offsets">
      <QuickSearchDialog t={store.t} developerMode={developerMode()} navigate={router.navigate} renderTrigger={() => <></>} />
      <If when={embedded()} else={(
        <Scroll class="flex-1">
          <If when={mounted() && router.route() === "/onboarding/body-proportions/game-offsets"}>
            <GameOffsetsSettings
              store={store}
              settings={settings}
              router={router}
              resetDelaysMs={() => ({ full: 0, yaw: 0, mounting: 0 })}
              onSelectMountingMethod={async (method, algorithm) => {
                selectedMethods.set([...selectedMethods(), algorithm ? `${method}:${algorithm}` : method]);
                mountingMethod.set(method);
              }}
            />
          </If>
          <Text>{`preview:${JSON.stringify(preview())}`}</Text>
          <Text>{`recalibration:${gameRecalibrationNeeded(store)}`}</Text>
          <Text>{`resets:${resets().join(",")}`}</Text>
          <Text>{`route:${router.route()}`}</Text>
          <Text>{`skeletonMesh:${skeletonMesh()}`}</Text>
          <Text>{`migrationNotice:${migrationNotice()}`}</Text>
          <Text>{router.alonePage() ? "standalone" : "wizard"}</Text>
          <Text>{`methods:${selectedMethods().join(",")}`}</Text>
          <Each of={writes()}>{(write) => <Text>{write()}</Text>}</Each>
        </Scroll>
      )}>
        <View class="min-h-0 flex-1 flex-col">
          <If when={mounted() && router.route() === "/onboarding/body-proportions/game-offsets"}>
            <GameOffsetsSettings
              store={store}
              settings={settings}
              router={router}
              embeddedInWorkspace
              resetDelaysMs={() => ({ full: 0, yaw: 0, mounting: 0 })}
              onSelectMountingMethod={async (method, algorithm) => {
                selectedMethods.set([...selectedMethods(), algorithm ? `${method}:${algorithm}` : method]);
                mountingMethod.set(method);
              }}
            />
          </If>
        </View>
      </If>
    </Window>
  );
});
