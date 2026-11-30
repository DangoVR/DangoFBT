import { cleanup, mount, windowSize } from "nsh";
import { NativeI18n } from "slimevr-native";
import { createEngineStore, createRouter, type UiLocaleSpan } from "../../../store";
import { MainLayout } from "../../shell";
import { SettingsLayout } from "../SettingsLayout";
import { SerialSettings } from "../UtilitiesSettings";
import type { SerialPort, SettingsBackend } from "../settingsBackend";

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
    label: "/dev/cu.usbmodemSLIMENRF00123456789 — SlimeNRF Receiver USB Serial Interface (VID:1209 PID:7690)",
    commands: [],
  };
  const settings: SettingsBackend = {
    observeSerial(listener) {
      listener({ ports: [receiver], selection: null, openedPort: receiver, lines: [] });
      return () => {};
    },
    selectSerialPort: async () => {},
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
