import { cleanup, host, mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { markGameOutputChanged } from "../../../lib/gameOutputs";
import { createRouter, type ChecklistStepId } from "../../../store";
import { createTestStore } from "../../../test/fixtures/engineStore";
import { SettingsRouter, type GameOffsets, type SettingsBackend } from "../../settings";
import { VrModePage } from "../../vr-mode";
import { ChecklistPage, ChecklistSidebarWidget } from "../index";

mount(() => {
  const { store, pushOverview } = createTestStore();
  cleanup(() => store.dispose());
  pushOverview({
    initial: true, profileEpoch: 1, revisions: { accepted: 1, applied: 1, durable: 1 },
    checklistBits: 1 << 15, updatedTrackers: [], removedTrackers: [],
  });
  const surface = host.params.surface;
  const router = createRouter(surface === "settings" ? "/settings/checklist" : "/onboarding/home", 1100);
  const offsets = signal<GameOffsets | null>(null);
  const muted = signal(new Set<ChecklistStepId>());
  const settings: SettingsBackend = {
    gameOffsets: offsets,
    routing: () => ({}),
    mutedChecklist: () => [...muted()],
    setChecklistMuted: async (id, mute) => {
      const next = new Set(muted());
      if (mute) next.add(id);
      else next.delete(id);
      muted.set(next);
    },
  };
  host.on<GameOffsets>("offsets", offsets.set);
  host.on("changed", () => markGameOutputChanged(store));
  host.on<ChecklistStepId>("mute", (id) => muted.set(new Set([id])));
  return (
    <Window id="main" title="Checklist">
      <View class="flex-1">
        <Text>{`${router.route()} alone=${router.alonePage()} muted=${[...muted()].join(",")}`}</Text>
        <If when={surface === "settings"}>
          <SettingsRouter store={store} router={router} settings={settings} />
        </If>
        <If when={surface === "sidebar"}>
          <ChecklistSidebarWidget store={store} router={router} settings={settings} />
        </If>
        <If when={surface === "vr"}>
          <VrModePage store={store} router={router} settings={settings} persistentMutedSteps={muted} />
        </If>
        <If when={surface === "page"}>
          <ChecklistPage store={store} router={router} settings={settings}
            persistentMutedSteps={muted} onSetPersistentMute={settings.setChecklistMuted} />
        </If>
      </View>
    </Window>
  );
});
