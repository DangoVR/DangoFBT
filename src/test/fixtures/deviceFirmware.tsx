import { cleanup, host, mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { NativeI18n } from "dangofbt-native";
import { createEngineStore, createRouter, type DeviceFirmware, type TrackerSummary } from "../../store";
import { DongleDetailPage, TrackerDetailPage, createLiveDongleDetailSource, createLiveTrackerDetailSource, type LiveDetailAdapter } from "../../pages/tracker";
import { applyDangoFbtTheme } from "../../themes/presets";

function DeviceFixture() {
  const themeId = host.params.theme === "hanami" ? "hanami" : "dango-dark";
  applyDangoFbtTheme(themeId);
  const dongle = signal(false);
  const router = createRouter("/tracker/1/1");
  const tracker: TrackerSummary = {
    key: { slot: 1, generation: 1 }, rowRevision: 1,
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadio", wirelessAddr: [1, 2, 3, 4, 5, 0xab] } },
    status: { kind: "Active", status: "Ok" }, tps: 100, dongleId: "rx-1",
  };
  const store = createEngineStore({
    onOverview(listener) {
      listener({ initial: true, profileEpoch: 1, updatedTrackers: [tracker], removedTrackers: [],
        dongles: [{ id: "rx-1", connected: true, pairedCount: 1 }] });
      return () => {};
    },
    onUiState(listener) {
      listener({ bvhRecording: false, themeId, locale: String(host.params.locale ?? "en"), fastMode: false });
      return () => {};
    },
    async dispatchCommand() { throw new Error("Unexpected global command"); },
    format: (locale, key, args) => NativeI18n.format(locale, key, args),
    formatRich: (locale, key, args) => [{ kind: "Text", text: NativeI18n.format(locale, key, args) }],
  });
  cleanup(store.dispose);
  const common = {
    firmwareDate: "2026-12-17", buildTime: "08:04:31", firmwareVersion: "1.2.3",
    board: "Generic nRF", protocolVersion: 2, otaProtocolVersion: 4,
    flashBase: "0x00027000", firmwareSize: 196608,
  };
  const devices: Record<string, DeviceFirmware> = {};
  const adapter: LiveDetailAdapter = {
    store,
    requestDeviceFirmware(kind, id, force) {
      if (kind === "tracker" ? id !== "hid:0102030405AB" : id !== "rx-1") throw new Error(`Unexpected device: ${kind} ${id}`);
      devices[id] ??= { ...common, firmwareQueryState: "idle", ...(kind === "tracker"
        ? { boardTarget: "xiao_ble/nrf54l15/cpuapp/sense_ext_ant_spi_imu", bootloaderType: "MCUboot" }
        : { boardTarget: "promicro_nrf52840/nrf52840/receiver_cdc_usb", bootloaderType: "UF2", bootloaderVersion: "0.11.0" }) };
      if (force) devices[id] = { ...devices[id], firmwareQueryState: "pending" };
    },
    getDeviceMetadata: () => ({ trackers: { "hid:0102030405AB": devices["hid:0102030405AB"] }, dongles: { "rx-1": devices["rx-1"] } }),
    renameDongle() {},
    setTrackerMagnetometer() {},
  };
  const trackerSource = createLiveTrackerDetailSource(adapter);
  const dongleSource = createLiveDongleDetailSource(adapter);
  host.on("dongle", () => dongle.set(true));
  host.on("result", (result) => {
    const id = dongle() ? "rx-1" : "hid:0102030405AB";
    devices[id] = result === "success"
      ? { ...devices[id], firmwareQueryState: "success", firmwareVersion: "1.2.4" }
      : { ...devices[id], firmwareQueryState: "failed" };
  });
  return (
    <View class="flex-1 bg-background">
      <If when={dongle()} else={<TrackerDetailPage store={store} router={router} trackerKey={tracker.key} source={trackerSource} charts={() => <View />} />}>
        <DongleDetailPage store={store} router={router} id="rx-1" source={dongleSource} charts={() => <View />} />
      </If>
    </View>
  );
}

mount(() => <Window id="main" title="Device firmware"><DeviceFixture /></Window>);
