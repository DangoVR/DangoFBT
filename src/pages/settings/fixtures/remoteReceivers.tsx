import { cleanup, host, mount, Scroll, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n } from "dangofbt-native";
import { createEngineStore, type DangoFbtNativeBridge } from "../../../store";
import { initial, device, peer } from "./remoteStatus";
import type { HidForwardStatus } from "../../../store/hidForward";
import { applyDangoFbtTheme } from "../../../themes/presets";
import { RemoteReceiversSettings } from "../RemoteReceivers";

mount(() => {
  const locale = String(host.params.locale ?? "en");
  applyDangoFbtTheme(host.params.light ? "hanami" : "dango-dark", { locale });
  let state: HidForwardStatus = {
    ...initial,
    networkGranted: !host.params.denied,
    batteryUnrestricted: !host.params.denied,
  };
  const update = (patch: Partial<HidForwardStatus>) => {
    state = { ...state, ...patch };
    publish(state);
  };
  let publish: (next: HidForwardStatus) => void = () => {};
  const lastAction = signal("");
  const lastDetail = signal("");
  const hostAddresses = (port: number) => [
    { interface: "Wi-Fi", address: `192.0.2.3:${port}` },
    { interface: "Tailscale", address: `100.64.0.9:${port}` },
  ];
  const resolveRedundancy = (mode: HidForwardStatus["redundancy"]) =>
    mode === "off" ? 0 : mode === "copy1" ? 1 : mode === "copy2" ? 2 : device.redundancy;
  const store = createEngineStore({
    onOverview: () => () => {},
    onUiState: () => () => {},
    hidForward: {
      subscribe(listener) {
        publish = listener;
        listener(state);
        return () => { publish = () => {}; };
      },
      async run(command) {
        lastAction.set(command.kind);
        switch (command.kind) {
          case "host": {
            const addresses = hostAddresses(command.port);
            update({
              mode: "host",
              listening: true,
              name: command.name,
              port: command.port,
              localAddress: addresses[0].address,
              localAddresses: addresses,
            });
            break;
          }
          case "disable":
            update({
              mode: "off",
              connected: false,
              listening: false,
              localAddress: null,
              localAddresses: [],
              pending: [],
              devices: [],
              pairingAvailable: false,
            });
            break;
          case "permission": update({ networkGranted: true }); break;
          case "batteryOptimization": update({ batteryUnrestricted: true }); break;
          case "keepAwake": update({ keepAwake: command.enabled }); break;
          case "redundancy":
            lastDetail.set(`redundancy:${command.mode}`);
            update({
              redundancy: command.mode,
              devices: state.devices.map((row) => ({ ...row, redundancy: resolveRedundancy(command.mode) })),
            });
            break;
          case "browse":
            update({ browsing: command.enabled, discovered: command.enabled ? [{ ...peer, address: "192.0.2.42:21120" }] : [] });
            break;
          case "relay":
            if (command.target === "bad") throw new Error("hid-forward-invalid-target");
            update({ mode: "relay", target: command.target, browsing: false, discovered: [] });
            break;
          case "confirm":
            update({ pending: command.approved ? state.pending.map((row) => ({ ...row, confirmed: true })) : [] });
            break;
          case "revoke": update({ peers: [], connected: false, devices: [] }); break;
          case "createLink":
            lastDetail.set(`createLink:${command.address}`);
            update({ pairingAvailable: true });
            return `dhid://${command.address}?fp=demo&k=example`;
          case "cancelLink": update({ pairingAvailable: false }); break;
        }
        return null;
      },
    },
    dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
    format: (_, key, args) => NativeI18n.format(locale, key, args),
    formatRich: (_, key, args) => NativeI18n.formatRich(locale, key, args ?? null) as ReturnType<DangoFbtNativeBridge["formatRich"]>,
  });
  cleanup(store.dispose);
  host.on("pending", () => update({ pending: [{ ...peer, id: "test", sas: "08AF5612", confirmed: false }] }));
  host.on("error", (value) => update({ error: String(value) }));
  host.on("expired", () => update({ pairingAvailable: false }));
  host.on("paired", () => update({
    connected: true, pending: [], peers: [peer], pairingAvailable: false,
    devices: [device],
  }));
  return (
    <Window id="main" title="Trackers">
      <View class="min-h-0 flex-1 bg-background">
        <Scroll class="flex-1" testID="hid-scroll">
          <View class="gap-5 p-4">
            <RemoteReceiversSettings store={store} />
          </View>
        </Scroll>
        <Text testID="hid-action" class="text-muted-foreground">{lastAction()}</Text>
        <Text testID="hid-detail" class="text-muted-foreground">{lastDetail()}</Text>
      </View>
    </Window>
  );
});
