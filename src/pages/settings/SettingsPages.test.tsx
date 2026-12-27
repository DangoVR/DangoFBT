import { host, mount, nativeModule, Storage } from "nsh";
import { Window } from "nsh/desktop";
import type * as Testing from "nsh/test";
import { mockStore } from "../../test/fixtures/engineStore";
import { applyDangoFbtTheme } from "../../themes/presets";
import type { SerialPort, SerialState, SettingsBackend } from "./settingsBackend";
import { SerialSettings } from "./UtilitiesSettings";

const cdc: SerialPort = { id: "A", label: "Bridge", transport: "cdc", commands: ["wifi-scan", "reboot"] };
const hid: SerialPort = {
  id: "B", label: "Receiver", kind: "slimenrf-receiver", transport: "hidConsole",
  commands: ["get-info", "reboot", "pair", "dfu", "meow", "clear-pairing"],
};
const snapshot: SerialState = { ports: [cdc, hid], selection: cdc.id, openedPort: cdc, reconnecting: false, lines: [] };

if (host.params.serialFixture) {
  applyDangoFbtTheme("dango-dark");
  const settings: SettingsBackend = {
    observeSerial(listener) {
      listener(snapshot);
      return host.on<SerialState>("snapshot", listener);
    },
    sendSerialWifi: (id) => Storage.setItem("wifi", id),
    sendSerialRawCommand: (_, command) => Storage.setItem("raw", command),
    sendSerialCommand: (_, command) => Storage.setItem("command", command),
  };
  mount(() => <Window id="main" title="Console"><SerialSettings store={mockStore()} settings={settings} /></Window>);
} else {
  const { expect, open, test } = nativeModule<typeof Testing>("nsh/test");
  test("switching from CDC to an automatic HID console closes Wi-Fi and keeps receiver commands", async () => {
    const app = await open("./SettingsPages.test.tsx", {
      platform: "linux", width: 1200, height: 800, host: { params: { serialFixture: true } },
    });
    const menu = "id:serial-console-commands-menu";
    const toolbar = "id:serial-console-toolbar >> text:";
    expect(app.shows(toolbar + "Bridge · settings-serial-transport-cdc")).toBe(true);
    expect(app.shows(toolbar + "settings-serial-transport-cdc")).toBe(true);
    expect(app.shows(toolbar + "settings-serial-baud")).toBe(true);
    await app.press(menu);
    expect(app.shows("text:settings-serial-get_wifi_scan")).toBe(true);
    await app.press("text:official-import-serial-set_wifi");
    await app.waitFor("text:official-import-serial-wifi_title");
    await app.host.send("snapshot", { ...snapshot, ports: [hid], selection: null, openedPort: hid });
    await app.waitFor(toolbar + "settings-serial-transport-hid");
    expect(app.shows(toolbar + "settings-serial-baud")).toBe(false);
    expect(app.shows("text:official-import-serial-wifi_title")).toBe(false);
    expect(app.enabled("id:serial-console-command-input")).toBe(true);
    await app.press(menu);
    for (const label of ["device_info", "reboot", "enter_pairing", "dfu", "meow", "clear_pairing…"]) {
      expect(app.shows(`text:settings-serial-${label}`)).toBe(true);
    }
    expect(app.shows("text:settings-serial-get_wifi_scan")).toBe(false);
    expect(app.shows("text:official-import-serial-set_wifi")).toBe(false);
    await app.press("text:settings-serial-device_info");
    expect(app.storage().command).toBe("get-info");
    await app.type("id:serial-console-command-input", "status");
    await app.press("id:serial-console-command-send");
    expect(app.storage().raw).toBe("status");
  });
}
