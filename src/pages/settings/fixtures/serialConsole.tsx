import { cleanup, mount, platform, windowSize } from "nsh";
import { NativeI18n } from "dangofbt-native";
import { createEngineStore, createRouter, type UiLocaleSpan } from "../../../store";
import { MainLayout } from "../../shell";
import { SettingsLayout } from "../SettingsLayout";
import { SerialSettings } from "../UtilitiesSettings";
import type { SerialPort, SerialState, SettingsBackend } from "../settingsBackend";

function SerialConsoleFixture() {
  const store = createEngineStore({
    onOverview: () => () => {},
    onUiState: () => () => {},
    dispatchCommand: async () => ({ kind: "Applied", acceptedRev: 1 }),
    format: (_locale, key, args) => NativeI18n.format("en", key, args ?? null),
    formatRich(_locale, key, args) {
      const spans = NativeI18n.formatRich("en", key, args ?? null);
      return Array.isArray(spans) ? (spans as readonly UiLocaleSpan[]) : [{ kind: "Text", text: key }];
    },
  });
  cleanup(() => store.dispose());

  const route = "/settings/serial";
  const router = createRouter(route, windowSize().width);
  const receiver: SerialPort = {
    id: "/dev/cu.usbmodemSLIMENRF00123456789",
    label: "SlimeNRF Receiver USB Serial Interface — /dev/cu.usbmodemSLIMENRF00123456789 (VID:1209 PID:7690)",
    commands: [],
  };
  const tracker: SerialPort = {
    id: "COM4",
    label: "COM4 — SlimeNRF Tracker ProMicro (VID:1209 PID:7692)",
    commands: ["reboot"],
  };
  let snapshot: SerialState = {
    ports: [receiver, tracker],
    selection: null,
    openedPort: platform.os === "macos" ? receiver : null,
    reconnecting: false,
    lines: [],
  };
  let notify: (state: SerialState) => void;
  function publish(change: Partial<SerialState>) {
    snapshot = { ...snapshot, ...change };
    notify(snapshot);
  }
  const settings: SettingsBackend = {
    observeSerial(listener) {
      notify = listener;
      notify(snapshot);
      return () => {};
    },
    async selectSerialPort(selection) {
      const openedPort = selection === null
        ? snapshot.ports.length === 1 ? snapshot.ports[0] : null
        : snapshot.ports.find((port) => port.id === selection);
      if (openedPort === undefined) throw new Error("Port unavailable");
      publish({ selection, openedPort, reconnecting: false });
    },
    async disconnectSerial() {
      publish({ selection: null, openedPort: null, reconnecting: false });
    },
    async sendSerialRawCommand(port, command) {
      if (port !== tracker.id || command !== "reboot") throw new Error("Unexpected command");
      publish({ ports: [receiver], openedPort: null, reconnecting: true, lines: [{ id: "1", text: "Rebooting nRF" }] });
      setTimeout(() => publish({
        ports: [receiver, tracker],
        openedPort: snapshot.reconnecting ? tracker : snapshot.openedPort,
        reconnecting: false,
      }), 2000);
    },
  };

  return (
    <MainLayout store={store} router={router}>
      <SettingsLayout router={router} route={route} t={store.t}>
        <SerialSettings store={store} settings={settings} />
      </SettingsLayout>
    </MainLayout>
  );
}

mount(() => <SerialConsoleFixture />);
