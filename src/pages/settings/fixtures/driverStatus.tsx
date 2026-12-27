import { cleanup, host, mount, Scroll, signal } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n } from "dangofbt-native";
import { createEngineStore, createRouter } from "../../../store";
import { DriverSettings, RoutingSettings } from "../IntegrationsSettings";
import type { DriverFallbackStatus, RoutingMatrix, SettingsBackend, SettingValues } from "../settingsBackend";

interface DriverFixtureState {
  view?: "driver" | "routing";
  binding?: "connected" | "waiting" | "disabled" | "unavailable";
  values?: Partial<SettingValues>;
  routing?: RoutingMatrix | null;
  fallbackStatus?: DriverFallbackStatus | null;
}

mount(() => {
  const store = createEngineStore({
    onOverview: () => () => {},
    onUiState: () => () => {},
    dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
    format: (_, key, args) => NativeI18n.format("en", key, args),
    formatRich: (_, key, args) => [{ kind: "Text", text: NativeI18n.format("en", key, args) }],
  });
  cleanup(() => store.dispose());
  store.applyDelta({ initial: true, profileEpoch: 1, updatedTrackers: [], removedTrackers: [] });

  const view = signal<"driver" | "routing">("driver");
  const binding = signal<"connected" | "waiting" | "disabled" | "unavailable">("connected");
  const values = signal<Partial<SettingValues>>({
    driverEnabled: true,
    driverTrackerOutput: true,
    automaticRouting: true,
    driverControllerTrackingFallback: false,
  });
  const routing = signal<RoutingMatrix | null>({});
  const fallbackStatus = signal<DriverFallbackStatus | null>(null);

  host.on<DriverFixtureState>("state", (patch) => {
    if (patch.view !== undefined) view.set(patch.view);
    if (patch.binding !== undefined) binding.set(patch.binding);
    if (patch.values !== undefined) values.set({ ...values(), ...patch.values });
    if (patch.routing !== undefined) routing.set(patch.routing);
    if (patch.fallbackStatus !== undefined) fallbackStatus.set(patch.fallbackStatus);
  });

  const router = createRouter("/settings/driver");
  const settings: SettingsBackend = {
    values,
    routing,
    driverBindings: binding,
    driverFallbackStatus: fallbackStatus,
    async set(key, value) {
      values.set({ ...values(), [key]: value });
    },
  };

  return (
    <Window id="main" title="Driver status">
      <Scroll class="flex-1 p-4">
        <If when={view() === "driver"} else={<RoutingSettings store={store} settings={settings} router={router} />}>
          <DriverSettings store={store} settings={settings} router={router} />
        </If>
      </Scroll>
    </Window>
  );
});
