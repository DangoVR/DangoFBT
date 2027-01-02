import { cleanup, host, mount, nativeModule, signal, Storage, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import type * as Test from "nsh/test";
import activateSlimeNrf, { PLUGIN_ID as SLIMENRF_MANIFEST_PLUGIN_ID } from "../../../extensions/slimenrf-manager/index";
import { registerSlimeNrfWirelessFirmwarePanel } from "../../../extensions/slimenrf-manager/firmware/registerFirmware";
import {
  classifyPluginTier,
  createPluginHostDevices,
  createPluginHostI18n,
  createPluginHostPlatform,
  createPluginHostStore,
  devicesWorkspacePluginTabs,
  donglePluginPanels,
  firmwarePluginPanels,
  getPluginActivationScope,
  PLUGIN_HOST_API_VERSION,
  pluginMetadata,
  quickCommandPluginEntries,
  receiverMenuPluginActions,
  receiverQuickPluginActions,
  registerDevicesWorkspaceTab,
  registerDonglePanel,
  registerFirmwarePanel,
  registerNavPage,
  registerOfficialPluginId,
  registerPluginMetadata,
  registerQuickCommand,
  registerReceiverMenuAction,
  registerReceiverQuickAction,
  registerSettingsPanel,
  registerTrackerMenuAction,
  registerTrackerPanel,
  trackerMenuPluginActions,
  trackerPluginPanels,
  unregisterPluginByOwner,
  unregisterPluginPanel,
  type DangoFbtPluginApi,
  type PluginFirmwarePanelContext,
} from "../../lib/plugins";
import { createPluginUiHost } from "../../lib/pluginUi";
import {
  createDeviceManagementController, type DeviceManagementBridge, type FirmwareCandidateSnapshot,
  type ReceiverManagementSnapshot, type TrackerCapabilities, type TrackerManagementSnapshot, type Uf2BatchState, type UnifiedFirmwareJob,
} from "../../store/deviceManagement";
import type { EngineStore } from "../../store";
import type { DeviceMetadata, TrackerStatus, TrackerSummary, Translate } from "../../store/types";
import { createTestStore } from "../../test/fixtures/engineStore";
import { applyDangoFbtTheme } from "../../themes/presets";
import { Card } from "../../ui";
import { firmwareSize } from "./FirmwareReviewDialog";
import { FirmwareTab } from "./FirmwareTab";
import { createDevicesWorkspaceState } from "./workspaceState";

const SLIMENRF_PLUGIN_ID = "dev.dangovr.dangofbt.slimenrf";

const board = "promicro_uf2/nrf52840/spi";
const image = "SlimeNRF_ProMicro_StackedSmol_Tracker_SPI.uf2";
const otherImage = "promicro_uf2_tracker_i2c.uf2";
const catalog = [
  { name: otherImage, target: "promicro_uf2/nrf52840/i2c" },
  { name: "dongle.uf2", target: "dongle" },
  { name: image, target: board },
  { name: "Custom-Tracker.uf2", target: null },
];
const receiver: FirmwareCandidateSnapshot = {
  target: { receiver: { family: "slimeNrfCustom", serial: "RX1" } },
  boardId: "dongle", kind: "application", method: "esbOta", currentVersion: null,
};
const secondReceiver: FirmwareCandidateSnapshot = {
  ...receiver, target: { receiver: { family: "slimeNrfCustom", serial: "RX2" } },
};
const left = { wireless: { persistentId: "left", receiverSerial: "RX1", slot: 0, rfAddr: [1, 2, 3, 4, 5, 6] } } as const;
const tracker: FirmwareCandidateSnapshot = {
  ...receiver, boardId: board, currentVersion: "1.2", target: { tracker: left },
};
const right: FirmwareCandidateSnapshot = {
  ...tracker, currentVersion: "0.0.0", firmwareDate: "2026-12-23", buildTime: "13:57",
  bootloaderType: "UF2", bootloaderVersion: "0.11.0", firmwareSize: 421 * 1024,
  target: { tracker: { wireless: { persistentId: "right", receiverSerial: "RX1", slot: 1, rfAddr: [1, 2, 3, 4, 5, 7] } } },
};
const custom: FirmwareCandidateSnapshot = {
  ...tracker, boardId: "custom_uf2/nrf52840", currentVersion: "1.3",
  target: { tracker: { wireless: { persistentId: "hip", receiverSerial: "RX2", slot: 0, rfAddr: [1, 2, 3, 4, 5, 8] } } },
};
const volume: FirmwareCandidateSnapshot = {
  method: "uf2Single", kind: "application", currentVersion: null, boardId: "Pro-v2",
  target: { bootloaderVolume: { kind: "uf2", volumeIdentity: "USB1" } },
};
const paired = { persistentId: "hid:01020304050D", receiverSerial: "RX1", slot: 3, rfAddr: [1, 2, 3, 4, 5, 13] } as const;
const awakened: FirmwareCandidateSnapshot = {
  ...right, target: { tracker: { wireless: paired } }, buildTime: "16:42",
};
const bootloader: FirmwareCandidateSnapshot = { ...tracker, kind: "bootloader" };
const bootloaderOnlyCandidate: FirmwareCandidateSnapshot = {
  ...tracker,
  kind: "bootloader",
  target: { tracker: { wireless: { persistentId: "boot-only", receiverSerial: "RX1", slot: 2, rfAddr: [1, 2, 3, 4, 5, 19] } } },
};
const batch: FirmwareCandidateSnapshot = { ...volume, method: "uf2Batch" };
const wifi: FirmwareCandidateSnapshot = {
  ...tracker, method: "espArduinoOta", boardId: "esp32", target: { tracker: { wifiUdp: { host: "192.0.2.1", deviceId: "ESP1" } } },
};
const candidates: readonly FirmwareCandidateSnapshot[] = [
  receiver, tracker, right, custom, wifi, bootloader, { ...receiver, kind: "bootloader" }, volume, batch,
  { ...volume, method: "openDfu", boardId: "Holyiot", target: { bootloaderVolume: { kind: "openDfu", volumeIdentity: "DFU1" } } },
  { ...wifi, method: "espSerial", target: { tracker: { directSerial: { portId: "COM4", identity: "ESP2", portGen: 2 } } } },
];
const sha256 = "ab12".repeat(16);
const t: Translate = (key, args) => [key, ...Object.values(args ?? {})].join(" ");

function Fixture() {
  applyDangoFbtTheme(host.params.light ? "hanami" : "dango-dark", { locale: "en" });
  const calls: Record<string, unknown[]> = {};
  function record(name: string, payload?: unknown) {
    const entries = calls[name] ??= [];
    entries.push(payload);
    return Storage.setItem(name, JSON.stringify(entries));
  }
  function waitForHost(event: string) {
    return new Promise<void>(resolve => {
      const stop = host.on(event, () => { stop(); resolve(); });
    });
  }
  let currentBatch: Uf2BatchState | null = null;
  const visible = signal(true);
  const workspaceState = host.params.workspace ? createDevicesWorkspaceState().firmware : undefined;
  const initialTarget = signal<string | null>(
    typeof host.params.initialTarget === "string"
      ? host.params.initialTarget
      : host.params.preselectSleeping
        ? paired.persistentId
        : host.params.preselect
          ? "left"
          : null,
  );
  const statuses: TrackerStatus[] = [{ kind: "Active", status: "Ok" }, { kind: "Active", status: "TimedOut" }, { kind: "Disconnected" }];
  const rows: TrackerSummary[] = statuses.map((status, slot) => ({
    key: { slot, generation: 1 }, rowRevision: 1, status, tps: 0,
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadio", wirelessAddr: [1, 2, 3, 4, 5, 10 + slot] } },
  }));
  if (host.params.sleeping) rows.push({
    key: { slot: paired.slot, generation: 1 }, rowRevision: 1, dongleId: paired.receiverSerial,
    status: { kind: "Active", status: "Sleeping" }, tps: 0,
    identity: { kind: "Persistent", hardwareId: { kind: "HidRadio", wirelessAddr: paired.rfAddr } },
  });
  if (host.params.sleepingWifi) rows.push({
    key: { slot: 5, generation: 1 }, rowRevision: 1,
    status: { kind: "Active", status: "Sleeping" }, tps: 0,
    identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "ESP_SLEEP", sensorIndex: 0 } },
  });
  if (host.params.sleepingNonWireless) {
    rows.push(
      {
        key: { slot: 6, generation: 1 }, rowRevision: 1,
        status: { kind: "Active", status: "Sleeping" }, tps: 0,
        identity: { kind: "Persistent", hardwareId: { kind: "Driver", hardwareId: "steamvr-tracker-1" } },
      },
      {
        key: { slot: 7, generation: 1 }, rowRevision: 1,
        status: { kind: "Active", status: "Sleeping" }, tps: 0,
        identity: { kind: "Ephemeral", origin: "VrChatOsc", name: "osc-hip" },
      },
    );
  }
  let batteryFraction = host.params.liveBattery ? 0.196 : undefined;
  if (batteryFraction != null) rows.push({
    key: { slot: 4, generation: 1 }, rowRevision: 1, status: { kind: "Active", status: "Ok" }, tps: 0,
    identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: "ESP1", sensorIndex: 0 } },
    batteryPct: batteryFraction,
  });
  const trackers = signal(rows);
  const velocities = signal<Record<string, number>>({});
  cleanup(host.on<Record<string, number>>("velocities", (next) => velocities.set(next)));
  let awake = false;
  let receiverOnline = !host.params.reconnect;
  let rightDevice: FirmwareCandidateSnapshot | null = right;
  let wifiStatus: { host: string; batteryPct: number | null; online?: boolean; otaBlocked?: boolean } = {
    host: "192.0.2.1",
    batteryPct: batteryFraction == null ? null : Math.round(batteryFraction * 100),
    online: host.params.wifiOffline ? false : true,
    otaBlocked: Boolean(host.params.wifiIneligible),
  };
  host.on<number>("battery", value => {
    batteryFraction = value;
    trackers.update(items => items.map(row => row.key.slot === 4
      ? { ...row, rowRevision: row.rowRevision + 1, batteryPct: value } : row));
  });
  let volumeDevice = volume;
  host.on<FirmwareCandidateSnapshot>("volume", value => { volumeDevice = value; });
  host.on<FirmwareCandidateSnapshot | null>("right", value => { rightDevice = value; });
  host.on<string>("initial", value => initialTarget.set(value));
  const usb = { uf2: !host.params.noUsb, openDfu: !host.params.noUsb };
  type SerialPort = { identity: string; portId: string; portGen: number };
  let direct: SerialPort | null = null;
  function inventory() {
    const result = candidates.filter(item => {
      if ("bootloaderVolume" in item.target) return usb[item.target.bootloaderVolume.kind];
      if (item.method === "espSerial") return !host.params.noUsb;
      return !host.params.openDfuOnly || !("receiver" in item.target);
    });
    const index = result.indexOf(right);
    if (rightDevice) result[index] = rightDevice;
    else result.splice(index, 1);
    if (awake) result.push(awakened);
    if (host.params.bootloaderOnly) result.push(bootloaderOnlyCandidate);
    if (direct) result.push({ ...wifi, method: "espSerial", target: { tracker: { directSerial: direct } } });
    if (host.params.wifi) {
      const index = result.indexOf(wifi);
      if (!host.params.keepStaleWifiCandidate && (batteryFraction ?? (wifiStatus.batteryPct ?? 100) / 100) < 0.2) {
        result.splice(index, 1);
      } else {
        result[index] = { ...wifi, target: { tracker: { wifiUdp: { host: wifiStatus.host, deviceId: "ESP1" } } } };
      }
    }
    return result.map(item => {
      if (item === receiver && host.params.sameBuildReceiver) {
        return { ...item, currentVersion: "0.6.9", firmwareDate: "2027-01-01", buildTime: "11:19:14" };
      }
      if (item === volume) return { ...volumeDevice };
      if (item === batch) return { ...volumeDevice, method: "uf2Batch" as const };
      return { ...item };
    });
  }
  const receiverJobCandidate = host.params.sameBuildReceiver
    ? { ...receiver, currentVersion: "0.6.9", firmwareDate: "2027-01-01", buildTime: "11:19:14" }
    : receiver;
  const jobs: UnifiedFirmwareJob[] = host.params.jobs ? [
    { id: 1, candidate: receiverJobCandidate, state: "activationUnconfirmed" },
    { id: 2, candidate: volume, state: "uf2CopyUnconfirmed" },
    { id: 3, candidate: tracker, state: { failed: { reason: "DirectRequired" } } },
    { id: 4, candidate: secondReceiver, state: { failed: { reason: "abortCooldown" } } },
    { id: 5, candidate: tracker, state: { transferring: { bytesWritten: 128, totalBytes: 512, percent: 25 } } },
  ] : [];
  if (host.params.finished) jobs.push(
    { id: 6, candidate: right, state: "complete" },
    { id: 7, candidate: custom, state: "cancelled" },
  );
  if (host.params.largeTransfers) jobs.push(
    { id: 8, candidate: right, state: { transferring: { bytesWritten: 180 * 1024, totalBytes: 256 * 1024, percent: null } } },
    { id: 9, candidate: wifi, state: { transferring: { bytesWritten: 1536 * 1024, totalBytes: 2 * 1024 * 1024, percent: 75 } } },
  );
  if (host.params.usbWarnings) jobs.push(
    { id: 11, candidate: volume, state: "uf2CopyUnconfirmed" },
    { id: 12, candidate: candidates.find(item => item.method === "openDfu")!, state: "activationUnconfirmed" },
  );
  if (host.params.superseded) jobs.push(
    { id: 13, candidate: receiver, state: "activationUnconfirmed" },
    { id: 14, candidate: receiver, state: "activationUnconfirmed" },
    { id: 15, candidate: secondReceiver, state: "activationUnconfirmed" },
    { id: 16, candidate: secondReceiver, state: "complete" },
  );
  if (host.params.radioBatch) jobs.push(
    { id: 17, candidate: receiver, state: "preparing" },
    { id: 18, candidate: custom, state: "preparing" },
  );
  if (host.params.reconnect) jobs.push({ id: 1, candidate: receiver, state: "activationUnconfirmed" });
  let nextJobId = Math.max(9, ...jobs.map(job => job.id)) + 1;
  const bridge: Partial<DeviceManagementBridge> = {
    onSnapshot(listener) {
      function publish() {
        const devices = [{
          persistentId: "left", online: true, target: left, capabilities: { enterDfu: { uf2: true, ble: false } },
        } as TrackerManagementSnapshot];
        if (host.params.sleeping) devices.push({
          persistentId: paired.persistentId, online: awake, target: { wireless: paired },
          capabilities: { link: { wirelessViaReceiver: { receiverSerial: paired.receiverSerial, slot: paired.slot } },
            firmwareUpdate: { esbApp: true }, enterDfu: { uf2: true, ble: false } },
        } as TrackerManagementSnapshot);
        const capabilities = { enterDfu: { uf2: false, ble: false } } as TrackerCapabilities;
        if (host.params.wifi) {
          const wifiOnline = wifiStatus.online !== false;
          const wifiEligible = wifiOnline
            && !wifiStatus.otaBlocked
            && (batteryFraction ?? (wifiStatus.batteryPct ?? 100) / 100) >= 0.2;
          devices.push({
            persistentId: "udp:ESP1:0",
            online: wifiOnline,
            target: { wifiUdp: { deviceId: "ESP1", host: wifiStatus.host } },
            capabilities: {
              ...capabilities,
              link: { wifiUdp: { host: wifiStatus.host } },
              firmwareUpdate: {
                esbApp: false,
                esbBootloader: false,
                uf2: "unsupported",
                espSerial: "requiresWiredUsb",
                espArduinoOta: wifiEligible ? "available" : { blockedByPolicy: { reason: "Unavailable" } },
              },
            } as TrackerCapabilities,
            firmwareVersion: null,
            batteryPct: wifiStatus.batteryPct,
            rssiDbm: null,
          });
        }
        if (host.params.usbTracker) devices.push({
          persistentId: "usb-left",
          online: true,
          target: { directSerial: { identity: "usb-left", portId: "COM9", portGen: 1 } },
          capabilities: { enterDfu: { uf2: true, ble: false } },
          firmwareVersion: null,
          batteryPct: null,
          rssiDbm: null,
        } as TrackerManagementSnapshot);
        if (direct && !host.params.untracked) devices.push({
          persistentId: direct.identity, online: true, target: { directSerial: direct }, capabilities,
          firmwareVersion: null, batteryPct: null, rssiDbm: null,
        });
        const receivers: ReceiverManagementSnapshot[] = [{
          serial: "RX1", online: receiverOnline, capabilities: { actions: { enterDfu: true }, firmwareUpdate: host.params.openDfuOnly
            ? { wiredOnly: { kind: "openDfu", reason: null } } : { selfOta: { app: true, uf2Bootloader: true } } },
        } as ReceiverManagementSnapshot];
        if (host.params.remoteReceiver) {
          receivers.push({
            serial: "RX-REMOTE",
            online: true,
            capabilities: {
              actions: { enterDfu: true },
              channels: { mainHidOut: true, hidConsole: true, cdcSerial: false, remoteForwarded: true },
              firmwareUpdate: { selfOta: { app: true, uf2Bootloader: true } },
            },
          } as ReceiverManagementSnapshot);
        }
        if (host.params.wiredOnlyReceiver) {
          receivers.push({
            serial: "RX-OPEN-DFU",
            online: true,
            capabilities: {
              family: "slimeNrfLegacy",
              actions: { enterDfu: true },
              firmwareUpdate: { wiredOnly: { kind: "openDfu", reason: null } },
            },
          } as ReceiverManagementSnapshot);
        }
        listener({ trackers: devices, receivers, untrackedDevices: [
          ...(usb.uf2 ? [{ uf2Volume: { volumeIdentity: "USB1", boardId: volumeDevice.boardId } }] : []),
          ...(usb.openDfu ? [{ openDfuBootloader: { identity: "DFU1", portId: "COM5" } }] : []),
          ...(direct && host.params.untracked ? [{ wiredUsbTracker: { ...direct, capabilities } }] : []),
        ] });
      }
      publish();
      const stopTracker = host.on<boolean>("awake", value => {
        awake = value;
        trackers.update(items => items.map(row => row.key.slot !== paired.slot ? row : {
          ...row, rowRevision: row.rowRevision + 1, status: awake ? { kind: "Active", status: "Ok" } : { kind: "Disconnected" },
        }));
        publish();
      });
      const stopUsb = host.on<keyof typeof usb>("attach", kind => { usb[kind] = true; publish(); });
      const stopSerial = host.on<SerialPort | null>("serial", port => { direct = port; publish(); });
      const stopWifi = host.on<typeof wifiStatus>("wifi", status => { wifiStatus = status; publish(); });
      const stopReceiver = host.on("reconnect", () => { receiverOnline = true; publish(); });
      const stopReceiverOnline = host.on<boolean>("receiverOnline", (online) => { receiverOnline = online; publish(); });
      const stopLeftOnline = host.on<boolean>("leftOnline", (online) => {
        trackers.update(items => items.map(row => row.key.slot !== 0 ? row : {
          ...row, rowRevision: row.rowRevision + 1, status: online ? { kind: "Active", status: "Ok" } : { kind: "Disconnected" },
        }));
        publish();
      });
      return () => { stopTracker(); stopUsb(); stopSerial(); stopWifi(); stopReceiver(); stopReceiverOnline(); stopLeftOnline(); };
    },
    async discoverFirmware() {
      await record("discover");
      if (host.params.failFirst && calls.discover.length === 1) {
        await waitForHost("fail");
        throw new Error("Discovery failed");
      }
      if (host.params.failRediscovery && calls.discover.length === 2) throw new Error("Discovery failed");
      if (host.params.holdWake && calls.discover.length === 2) await waitForHost("release");
      if (host.params.reconnect && receiverOnline) jobs[0] = { ...jobs[0], state: "complete" };
      return inventory();
    },
    refreshFirmware: host.params.force ? async serial => {
      await record("probe", { serial });
      if (host.params.holdProbe) await waitForHost("probeReady");
      if (host.params.failProbe && calls.probe.length === 1) throw new Error("Refresh failed");
      return inventory();
    } : undefined,
    async listRemoteVersions(channel) {
      await record("versions", channel);
      if (host.params.holdVersions) await waitForHost("versionsReady");
      return [{ id: 10, name: "2.0", channel, publishedAt: "2026-01-01", url: "release", commit: null }];
    },
    async listRemoteArtifacts(version) {
      await record("artifacts", version.id);
      if (host.params.holdArtifacts) await waitForHost("artifactsReady");
      const kind = version.channel === "bootloaderCi" ? "bootloader" : "application";
      const rows = [
        ...catalog,
        ...(host.params.withDataCollect ? [{ name: "dongle_DataCollect_CDC.uf2", target: "dongle" }] : []),
        ...(host.params.ambiguousRemote ? [{ name: "SlimeNRF_ProMicro_StackedSmol_Tracker_SPI_Alt.uf2", target: board }] : []),
      ];
      return rows.map(file => ({
        name: file.name, version, url: file.name, kind, size: 512, sha256, matchedBoardTargets: file.target ? [file.target] : [],
      }));
    },
    async downloadRemoteFirmware(file) {
      await record("download", file.name);
      if (host.params.holdDownload && calls.download.length === 1) await waitForHost("downloadReady");
      if (host.params.failDownload && calls.download.length === 1) throw new Error("Download failed");
      const provenance = file.version.channel === "bootloaderCi" ? "Build 42" : "Release 2.0";
      return [{ path: `/cache/${file.name}`, name: file.name, provenance, sha256 }];
    },
    async matchLocalFirmwareBatch(paths) {
      return paths.map(path => {
        const name = path.split("/").pop();
        const file = catalog.find(item => item.name === name);
        const boardTarget = file ? file.target ?? custom.boardId! : "other";
        return { path, boardId: null, boardTarget, esbOtaKind: name === "dongle.uf2" ? "receiver" : "tracker" };
      });
    },
    async stageLocalFirmware(candidate, path) {
      await record("stage", { candidate, path });
      const index = calls.stage.length;
      if (host.params.holdStage && index === 1) await waitForHost("stageReady");
      if (host.params.failStage && index === 2) throw new Error("Staging failed");
      return host.params.uniqueRefs ? `ref:${index}` : `image:${candidate.boardId}`;
    },
    async discardFirmwareImage(imageRef) {
      await record("discard", imageRef);
      return true;
    },
    async enqueueFirmware(selections) {
      await record("enqueue", selections);
      if (host.params.hold) await waitForHost("continue");
      if (host.params.rejectQueue) throw new Error("Queue unavailable");
      const queued = selections.map(item => ({ id: nextJobId++, candidate: item.candidate, state: "preparing" as const }));
      jobs.push(...queued);
      return queued.map(job => job.id);
    },
    async firmwareJobs() {
      await record("refresh");
      if (host.params.failQueue && (calls.enqueue || calls.start) && calls.refresh.length <= 3) throw new Error("Queue unavailable");
      return [...jobs];
    },
    async hasActiveFirmwareJobs() {
      return jobs.some(({ state }) => state === "preparing" || state === "activating" || (typeof state === "object" && "transferring" in state));
    },
    async reconcileFirmwareActivation(id) {
      await record("reconcile", id);
      if (host.params.keepUnconfirmed) {
        return "activationUnconfirmed";
      }
      const index = jobs.findIndex(job => job.id === id);
      jobs[index] = { ...jobs[index], state: "complete" };
      return "complete";
    },
    async cancelFirmwareJob(id) {
      await record("cancel", id);
      if (host.params.failCancelOnce && calls.cancel.length === 1) {
        throw new Error("DirectRequired");
      }
      const index = jobs.findIndex(job => job.id === id);
      jobs[index] = { ...jobs[index], state: "cancelled" };
    },
    async enterDfu(target) { await record("enter", target); return "accepted"; },
    async exitUf2Dfu(id) { await record("exit", id); return "complete"; },
    async startUf2Batch(selection) {
      await record("start", selection);
      currentBatch = { active: true, state: "preparing" };
      return currentBatch;
    },
    async uf2BatchStatus() { await record("status"); return currentBatch; },
    async stopUf2Batch() { await record("stop"); currentBatch = null; },
  };
  const controller = createDeviceManagementController(bridge as DeviceManagementBridge);
  cleanup(controller.dispose);
  cleanup(host.on("finishJobs", () => {
    for (let i = 0; i < jobs.length; i++) {
      const state = jobs[i]!.state;
      if (state === "preparing" || state === "activating" || state === "activationUnconfirmed" || (typeof state === "object" && "transferring" in state)) {
        jobs[i] = { ...jobs[i]!, state: "complete" };
      }
    }
    void controller.refreshFirmwareJobs().catch(() => undefined);
  }));
  const metadata = signal<DeviceMetadata>({
    trackers: {
      [paired.persistentId]: { customName: "Right knee" },
      left: { customName: "Left foot", firmwareDate: "2026-12-20", buildTime: "09:10", bootloaderVersion: "0.10.0", firmwareSize: 410 * 1024 },
      "usb-left": { customName: "USB Left foot", boardTarget: board },
      right: { firmwareVersion: "1.1", firmwareDate: "2025-01-01", firmwareSize: 100 * 1024 },
    },
    dongles: {
      RX1: {
        customName: host.params.named ? "Studio receiver" : undefined,
        firmwareVersion: "1.5",
        firmwareDate: "2026-10-08",
        buildTime: "20:12",
        bootloaderType: "UF2",
        bootloaderVersion: "0.9.0",
        firmwareSize: 95 * 1024,
      },
    },
  });
  cleanup(host.on<DeviceMetadata>("metadata", (next) => metadata.set(next)));
  const testStore = createTestStore();
  cleanup(() => testStore.store.dispose());
  const engineStore: EngineStore = {
    ...testStore.store,
    t,
    deviceMgmt: controller,
  };
  const pluginHost: DangoFbtPluginApi = {
    apiVersion: PLUGIN_HOST_API_VERSION,
    platform: createPluginHostPlatform(),
    store: createPluginHostStore(engineStore),
    ui: createPluginUiHost(),
    i18n: createPluginHostI18n(engineStore),
    devices: createPluginHostDevices(engineStore, {
      deviceMetadata: () => metadata(),
      trackerVelocity: (id) => velocities()[id] ?? 0,
    }),
    registerDonglePanel,
    registerTrackerPanel,
    registerSettingsPanel,
    registerNavPage,
    registerDevicesWorkspaceTab,
    registerFirmwarePanel,
    registerReceiverMenuAction,
    registerReceiverQuickAction,
    registerTrackerMenuAction,
    registerQuickCommand,
    registerPluginMetadata,
    unregister: unregisterPluginPanel,
  };
  let disposeOfficialAuth: (() => void) | null = null;
  let disposeSlimeNrfFirmware: (() => void) | null = null;
  function recordContributions() {
    const scope = getPluginActivationScope(SLIMENRF_PLUGIN_ID);
    const snapshot = {
      tier: classifyPluginTier(SLIMENRF_PLUGIN_ID),
      scopePresent: scope !== null,
      i18nCatalogCount: scope?.i18nCatalogCount ?? 0,
      hasMetadata: pluginMetadata(SLIMENRF_PLUGIN_ID) !== undefined,
      donglePanels: donglePluginPanels().filter((entry) => entry.pluginId === SLIMENRF_PLUGIN_ID).length,
      trackerPanels: trackerPluginPanels().filter((entry) => entry.pluginId === SLIMENRF_PLUGIN_ID).length,
      devicesTabs: devicesWorkspacePluginTabs().filter((entry) => entry.pluginId === SLIMENRF_PLUGIN_ID).length,
      firmwarePanels: firmwarePluginPanels().filter((entry) => entry.pluginId === SLIMENRF_PLUGIN_ID).length,
      receiverMenuActions: receiverMenuPluginActions().filter((entry) => entry.pluginId === SLIMENRF_PLUGIN_ID).length,
      receiverQuickActions: receiverQuickPluginActions().filter((entry) => entry.pluginId === SLIMENRF_PLUGIN_ID).length,
      trackerMenuActions: trackerMenuPluginActions().filter((entry) => entry.pluginId === SLIMENRF_PLUGIN_ID).length,
      quickCommands: quickCommandPluginEntries().filter((entry) => entry.pluginId === SLIMENRF_PLUGIN_ID).length,
    };
    void Storage.setItem("slimeNrfContributions", JSON.stringify(snapshot));
  }
  function setSlimeNrfActive(active: boolean) {
    if (active) {
      if (!disposeOfficialAuth) {
        disposeOfficialAuth = registerOfficialPluginId(SLIMENRF_PLUGIN_ID);
      }
      if (!disposeSlimeNrfFirmware) {
        disposeSlimeNrfFirmware = host.params.fullExtension
          ? activateSlimeNrf(pluginHost)
          : registerSlimeNrfWirelessFirmwarePanel(pluginHost, SLIMENRF_PLUGIN_ID);
      }
    } else {
      if (disposeOfficialAuth) {
        const revoke = disposeOfficialAuth;
        disposeOfficialAuth = null;
        revoke();
      }
      if (disposeSlimeNrfFirmware) {
        const dispose = disposeSlimeNrfFirmware;
        disposeSlimeNrfFirmware = null;
        dispose();
      }
    }
    recordContributions();
  }
  if (!host.params.noSlimeNrf) setSlimeNrfActive(true);
  else recordContributions();
  if (host.params.throwingThirdPartyPlugin) {
    const disposeBroken = registerFirmwarePanel({
      id: "com.example.broken.ota",
      pluginId: "com.example.broken",
      protocols: ["customOta"],
      order: 0,
      render: () => {
        throw new Error("Broken plugin boom");
      },
    });
    cleanup(() => {
      disposeBroken();
      unregisterPluginByOwner("com.example.broken");
    });
  }
  if (host.params.thirdPartyPlugin) {
    const disposeThirdParty = registerFirmwarePanel({
      id: "com.example.thirdparty.ota",
      pluginId: "com.example.thirdparty",
      protocols: ["customOta"],
      order: 1,
      render: (ctx: PluginFirmwarePanelContext) => {
        void record("thirdPartyRender");
        return (
          <Card testID="fw-third-party" class="gap-1">
            <Text testID="fw-third-party-meta">
              {ctx.metadata?.dongles.RX1?.customName ?? "unnamed"}
            </Text>
            <Text testID="fw-third-party-topology">
              {`trackers:${ctx.wirelessTrackers.size};awake:${[...ctx.wirelessTrackers.values()].filter((row) => row.online).length}`}
            </Text>
            <Text testID="fw-third-party-refreshing">
              {`refreshing:${ctx.refreshing}`}
            </Text>
          </Card>
        );
      },
    });
    cleanup(() => {
      disposeThirdParty();
      unregisterPluginByOwner("com.example.thirdparty");
    });
  }
  cleanup(host.on<boolean>("slimeNrf", (active) => setSlimeNrfActive(active)));
  cleanup(host.on("hotReloadSlimeNrf", () => {
    const previous = disposeSlimeNrfFirmware;
    if (!disposeOfficialAuth) {
      disposeOfficialAuth = registerOfficialPluginId(SLIMENRF_PLUGIN_ID);
    }
    disposeSlimeNrfFirmware = host.params.fullExtension
      ? activateSlimeNrf(pluginHost)
      : registerSlimeNrfWirelessFirmwarePanel(pluginHost, SLIMENRF_PLUGIN_ID);
    previous?.();
    recordContributions();
  }));
  cleanup(() => {
    setSlimeNrfActive(false);
    unregisterPluginByOwner(SLIMENRF_PLUGIN_ID);
  });
  host.on("leave", () => visible.set(false));
  host.on("return", () => visible.set(true));
  const picks = host.params.wired ? ["dongle.zip", "esp.bin", "update.uf2"] : host.params.wifi ? ["esp.bin", "bootloader.uf2"] : [];
  const pick = async (multi: boolean) => multi ? [`/fw/${image}`, "/fw/dongle.uf2", "/fw/other.uf2"] : [`D:\\images\\${picks.shift() ?? "update.uf2"}`];
  return (
    <View class="flex-1 bg-background">
      <If when={visible()}>
        <FirmwareTab controller={controller} trackers={trackers()} t={t}
          velocityFor={(id) => velocities()[id] ?? 0}
          metadata={metadata()}
          workspaceState={workspaceState} initialTargetId={initialTarget()}
          onInitialTargetConsumed={workspaceState ? () => { initialTarget.set(null); void record("consumed"); } : undefined}
          pickFirmwareFiles={host.params.mobile ? undefined : pick} />
      </If>
    </View>
  );
}

// Use this module as the fixture entry as well as the test runner.
if (host.params.fixture) {
  mount(() => <Window id="main" title="Firmware updates"><Fixture /></Window>);
} else {
  const { expect, open, test } = nativeModule<typeof Test>("nsh/test");
  const launch = (params: Record<string, unknown> = {}) => open("./FirmwareTab.test.tsx", {
    platform: params.mobile ? "android" : "linux",
    width: params.mobile ? 360 : params.wide ? 1360 : 860,
    height: typeof params.height === "number" ? params.height : 2250,
    clock: {}, reducedMotion: true, host: { params: { fixture: true, ...params } },
  });
  const sent = (app: Test.App, name: string): unknown[] => JSON.parse(app.storage()[name] ?? "[]");
  const contributions = (app: Test.App) => JSON.parse(app.storage().slimeNrfContributions ?? "{}");

  function expectSummary(text: string, fields: string[]) {
    for (const field of fields) expect(text).toContain(field);
  }
  const leftSummary = ["Left foot", "v1.2", "2026-12-20 09:10", "UF2 0.10.0", "410 KB", board];
  const rightSummary = ["v0.0.0", "2026-12-23 13:57", "UF2 0.11.0", "421 KB", board];
  const receiverSummary = ["v1.5", "2026-10-08 20:12", "UF2 0.9.0", "95 KB", "dongle"];

  async function openMoreSources(app: Test.App) {
    if (!app.shows("id:fw-wireless-more-sources-content")) await app.press("devices-fw-more-sources");
  }
  async function openWired(app: Test.App) {
    if (!app.shows("id:fw-wired")) await app.press("id:fw-mode-wired");
    await app.waitFor("id:fw-wired");
  }
  async function openWiredAdvanced(app: Test.App) {
    await openWired(app);
    if (!app.shows("id:fw-wired-channel")) await app.press("devices-fw-advanced-options");
  }
  async function startUf2BatchPick(app: Test.App, volumeId = "USB1") {
    await openWired(app);
    await app.press("id:fw-wired-mode-batch");
    await app.press(`id:fw-batch-pick-${volumeId}`);
  }

  test("wide desktop places source beside grouped devices and separates wired mode cleanly", async () => {
    const app = await launch({ wide: true, light: true, finished: true });
    await app.waitFor("id:fw-target-left");
    const devices = app.layout("id:fw-target-left")!;
    const source = app.layout("id:fw-source")!;
    expect(devices.x + devices.width).toBeLessThanOrEqual(source.x);
    expect(app.shows("id:fw-wired")).toBe(false);
    expect(app.shows("id:fw-mode-tabs")).toBe(true);
    expect(app.shows("id:fw-show-queue")).toBe(true);
    expect(app.shows("id:fw-queue")).toBe(false);
    await app.press("id:fw-show-queue");
    expect(app.texts("id:fw-queue")[0]).toContain("firmware-update-queue_title");
    expect(app.shows("id:fw-sleeping")).toBe(false);
    for (const [serial, count] of [["RX1", 2], ["RX2", 1]]) {
      const group = `id:fw-group-${serial}`;
      expect(app.count(group)).toBe(1);
      expect(app.texts(group)[0]).toContain(`devices-fw-receiver-group ${serial} ${count}`);
    }
    const leftCard = app.texts("id:fw-target-left")[0];
    const rightCard = app.texts("id:fw-target-right")[0];
    expectSummary(leftCard, ["Left foot", "09:10", "UF2 0.10.0", "410 KB", board]);
    expectSummary(rightCard, ["13:57", "UF2 0.11.0", "421 KB", board]);
    expect(leftCard).not.toContain("v1.2");
    expect(leftCard).not.toContain("2026-12-20");
    expect(rightCard).not.toContain("v0.0.0");
    expect(rightCard).not.toContain("2026-12-23");
    expectSummary(app.texts("id:fw-target-RX1")[0], receiverSummary);
    expect(app.texts("id:fw-group-RX2")[0]).toContain("v1.3 (1)");
    expect(app.texts("id:fw-target-hip")[0]).not.toContain("v1.3");
    expect(app.shows("id:fw-target-ESP1")).toBe(true);
    await app.press("id:fw-target-right");
    const selection = app.texts("id:fw-wireless")[0];
    expect(selection).not.toContain("devices-fw-via");
    expect(app.texts("id:fw-target-right")[0]).toContain("devices-fw-missing");
    expect(app.texts("id:fw-target-left")[0]).not.toContain("devices-fw-missing");
    expect(selection).not.toContain("devices-fw-matched");
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 0 1");
    await openMoreSources(app);
    await app.press("id:fw-local-single");
    expect(app.texts("id:fw-target-right")[0]).toContain("devices-fw-matched update.uf2");
    expect(app.texts("id:fw-target-right")[0]).not.toContain("devices-fw-missing");
    expect(app.texts("id:fw-target-left")[0]).not.toContain("devices-fw-matched");
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 1 1");
    await app.press("id:fw-wireless-review");
    await app.waitFor("id:fw-review-confirm");
    expectSummary(app.texts("id:fw-review-items")[0], [...rightSummary, "update.uf2"]);
    await app.press("id:fw-review-cancel");

    await openWired(app);
    expect(app.shows("id:fw-wireless")).toBe(false);
    expect(app.shows("id:fw-single-pick-USB1")).toBe(true);
    expect(app.texts("id:fw-wired")[0]).toContain("COM5");
    await app.press("id:fw-wired-ready-opendfu:DFU1");
    expect(app.shows("id:fw-opendfu-pick-DFU1-Holyiot")).toBe(true);
    await app.press("id:fw-wired-ready-serial:ESP2");
    expect(app.shows("id:fw-serial-pick-ESP2")).toBe(true);
  });

  test("receiver sections group trackers by version and date, newest build first", async () => {
    const app = await launch({ wide: true, sleeping: true, named: true });
    await app.waitFor("id:fw-target-right");
    const group = app.texts("id:fw-group-RX1")[0];
    const newest = "v0.0.0 · 2026-12-23 (1)";
    const older = "v1.2 · 2026-12-20 (1)";
    expectSummary(group, ["Studio receiver", "RX1 · devices-fw-group-trackers 3", newest, older, "devices-fw-offline (1)", "Right knee"]);
    expect(group).not.toContain("devices-fw-receiver-group");
    expect(group.indexOf(newest)).toBeLessThan(group.indexOf(older));
    expect(group).not.toContain("v0.0.0 · 2026-12-23 13:57");
    expectSummary(group, receiverSummary);
    expect(app.layout("id:fw-target-right")!.y).toBeLessThan(app.layout("id:fw-target-left")!.y);
  });

  test("receiver selection and forced refresh stay scoped to their receiver", async () => {
    const app = await launch({ sleeping: true, force: true });
    await app.waitFor("id:fw-select-all-RX1");
    const checked = (id: string) => app.accessibility(`id:fw-target-${id}`)?.checked;
    await app.press("id:fw-target-hip");
    expect(app.enabled("id:fw-clear-RX1")).toBe(false);
    await app.press("id:fw-select-all-RX1");
    expect(checked("left")).toBe("true");
    expect(checked("right")).toBe("true");
    expect(checked("RX1")).toBe("false");
    expect(checked("hip")).toBe("true");
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 0 3");
    expect(app.texts("id:fw-group-RX1")[0]).toContain("devices-fw-online-selected 2 2");
    expect(app.texts("id:fw-group-RX1")[0]).not.toContain("devices-fw-receiver-selected");
    await app.press("id:fw-target-RX1");
    expect(app.texts("id:fw-group-RX1")[0]).toContain("devices-fw-online-selected 2 2 · devices-fw-receiver-selected");
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 0 4");
    expect(app.enabled("id:fw-select-all-RX1")).toBe(false);
    await app.press("id:fw-clear-RX1");
    expect(app.enabled("id:fw-clear-RX1")).toBe(false);
    expect(checked("left")).toBe("false");
    expect(checked("right")).toBe("false");
    expect(checked("RX1")).toBe("false");
    expect(checked("hip")).toBe("true");
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 0 1");
    await app.press("id:fw-target-RX1");
    expect(app.enabled("id:fw-clear-RX1")).toBe(true);
    expect(app.texts("id:fw-group-RX1")[0]).toContain("devices-fw-online-selected 2 0");
    await app.press("id:fw-clear-RX1");
    expect(checked("RX1")).toBe("false");
    expect(checked("hip")).toBe("true");
    await app.press("id:fw-refresh-RX1");
    expect(sent(app, "probe")).toEqual([{ serial: "RX1" }]);
    await app.press("id:fw-refresh");
    expect(sent(app, "probe")).toEqual([{ serial: "RX1" }, { serial: null }]);
    expect(sent(app, "discover").length).toBe(1);
    await openMoreSources(app);
    await app.press("id:fw-kind-bootloader");
    expect(app.shows("id:fw-select-all-RX1")).toBe(false);
  });

  test("waking a tracker updates the group before discovery and preserves staged firmware across fresh results", async () => {
    const app = await launch({ sleeping: true, holdWake: true, force: true, wide: true });
    const group = () => app.texts("id:fw-group-RX1")[0];
    const knee = `id:fw-target-${paired.persistentId}`;
    await app.waitFor("id:fw-target-left");
    await app.press("id:fw-target-left");
    await openMoreSources(app);
    await app.press("id:fw-local-single");
    expectSummary(group(), ["Right knee", "devices-fw-offline (1)"]);
    await app.host.send("awake", true);
    expect(app.shows("id:fw-sleeping")).toBe(false);
    expectSummary(group(), ["Right knee", "devices-fw-unavailable (1)"]);
    expect(group()).not.toContain("devices-fw-offline");
    await app.clock!.runFor(590);
    expect(sent(app, "discover").length).toBe(1);
    await app.clock!.runFor(20);
    expect(sent(app, "discover").length).toBe(2);
    expectSummary(group(), ["Right knee", "devices-fw-reading (1)"]);
    await app.host.send("release");
    await app.waitFor(knee);
    await app.clock!.runFor(650);
    expect(sent(app, "discover").length).toBe(2);
    expect(sent(app, "probe")).toEqual([]);
    expect(group()).toContain("v0.0.0 · 2026-12-23 (2)");
    expect(app.accessibility("id:fw-target-left")?.checked).toBe("true");
    expect(app.texts("id:fw-target-left")[0]).toContain("devices-fw-matched update.uf2");
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 1 1");
    await app.press("id:fw-wireless-review");
    expectSummary(app.texts("id:fw-review-items")[0], ["Left foot", "update.uf2"]);
    await app.press("id:fw-review-cancel");
    await app.press("id:fw-kind-bootloader");
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 0 0");
    await app.press("id:fw-kind-application");
    expect(app.accessibility("id:fw-target-left")?.checked).toBe("false");
    expect(group()).not.toContain("devices-fw-matched update.uf2");
    await app.press(knee);
    await app.press("id:fw-local-single");
    expect(app.texts(knee)[0]).toContain("devices-fw-matched update.uf2");
    await app.host.send("awake", false);
    await app.clock!.runFor(610);
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 0 0");
    await app.host.send("awake", true);
    await app.clock!.runFor(610);
    expect(app.accessibility(knee)?.checked).toBe("false");
    expect(app.texts(knee)[0]).not.toContain("devices-fw-matched update.uf2");
  });

  test("Wi-Fi rediscovery follows host changes and the 20% cutoff, not battery drift", async () => {
    const app = await launch({ wifi: true });
    await app.waitFor("id:fw-target-ESP1");
    await app.press("id:fw-target-ESP1");
    await app.press("id:fw-wifi-local-single");
    const host = "192.0.2.2";
    await app.host.send("wifi", { host, batteryPct: null });
    await app.clock!.runFor(610);
    expect(sent(app, "discover").length).toBe(2);
    expect(sent(app, "discard")).toEqual(["image:esp32"]);
    expect(app.enabled("id:fw-wifi-review")).toBe(false);
    for (const [batteryPct, discoveries, eligible] of [
      [65, 2, true], [20, 2, true], [19, 3, false], [10, 3, false], [20, 4, true],
    ] as const) {
      await app.host.send("wifi", { host, batteryPct });
      await app.clock!.runFor(610);
      expect(sent(app, "discover").length).toBe(discoveries);
      expect(app.shows("id:fw-target-ESP1")).toBe(eligible);
    }
  });

  test("Wi-Fi OTA rediscovers a tracker charging from 19.6% to 20.4% while both snapshots show 20%", async () => {
    const app = await launch({ wifi: true, liveBattery: true });
    await app.waitFor("id:fw-target-left");
    expect(app.shows("id:fw-target-ESP1")).toBe(false);
    await app.host.send("battery", 0.204);
    await app.clock!.runFor(610);
    expect(sent(app, "discover").length).toBe(2);
    expect(app.shows("id:fw-target-ESP1")).toBe(true);
    await app.host.send("battery", 0.2);
    await app.clock!.runFor(610);
    expect(sent(app, "discover").length).toBe(2);
  });

  test("rediscovering a reconnected receiver refreshes its unconfirmed job without active transfers", async () => {
    const app = await launch({ reconnect: true });
    await app.waitFor("id:fw-reconcile-1");
    const before = sent(app, "refresh").length;
    await app.host.send("reconnect");
    await app.clock!.runFor(610);
    expect(sent(app, "discover").length).toBe(2);
    expect(sent(app, "refresh").length).toBe(before + 1);
    expect(app.shows("id:fw-reconcile-1")).toBe(false);
    expect(app.texts("id:fw-job-1")[0]).toContain("firmware-stage-complete");
    expect(sent(app, "reconcile")).toEqual([]);
  });

  test("a tracker that disconnects before settling cancels pending discovery", async () => {
    const app = await launch({ sleeping: true, force: true });
    await app.waitFor("id:fw-target-left");
    await app.host.send("awake", true);
    await app.clock!.runFor(300);
    await app.host.send("awake", false);
    await app.clock!.runFor(650);
    expect(sent(app, "discover").length).toBe(1);
    expect(sent(app, "probe")).toEqual([]);
    expect(app.texts("id:fw-group-RX1")[0]).toContain("devices-fw-offline (1)");
  });

  test("a sleeping initial target is consumed only when discovered and stays cleared on refresh", async () => {
    const app = await launch({ workspace: true, sleeping: true, preselectSleeping: true });
    const knee = `id:fw-target-${paired.persistentId}`;
    await app.waitFor("id:fw-target-left");
    await app.host.send("awake", true);
    expect(sent(app, "consumed")).toEqual([]);
    await app.clock!.runFor(610);
    expect(app.accessibility(knee)?.checked).toBe("true");
    expect(sent(app, "consumed").length).toBe(1);
    await app.press("id:fw-clear-RX1");
    await app.press("id:fw-refresh");
    expect(app.accessibility(knee)?.checked).toBe("false");
    expect(sent(app, "consumed").length).toBe(1);
  });

  for (const untracked of [false, true]) {
    test(`${untracked ? "untracked" : "tracked"} serial USB changes rediscover the exact port and retire stale review`, async () => {
      const app = await launch({ noUsb: true, untracked });
      await openWired(app);
      await app.waitFor("id:fw-usb-empty");
      const port = { identity: "ESP3", portId: "COM6", portGen: 1 };
      await app.host.send("serial", port);
      await app.clock!.runFor(610);
      await app.press("id:fw-serial-pick-ESP3");
      await app.waitFor("id:fw-review-dialog");
      await app.host.send("serial", { ...port, portGen: 2 });
      await app.clock!.runFor(610);
      expect(app.shows("id:fw-review-dialog")).toBe(false);
      expect(sent(app, "discard")).toEqual(["image:esp32"]);
      await app.host.send("serial", { ...port, portId: "COM7", portGen: 2 });
      await app.clock!.runFor(610);
      expect(app.texts("id:fw-wired")[0]).toContain("COM7");
      await app.host.send("serial", { ...port, identity: "ESP4", portId: "COM7", portGen: 2 });
      await app.clock!.runFor(610);
      expect(app.shows("id:fw-serial-pick-ESP4")).toBe(true);
      expect(app.shows("id:fw-serial-pick-ESP3")).toBe(false);
      expect(sent(app, "discover").length).toBe(5);
      expect(sent(app, "enqueue")).toEqual([]);
    });
  }

  test("a late wired image is discarded when its port disappears during staging", async () => {
    const app = await launch({ noUsb: true, holdStage: true });
    await openWired(app);
    await app.host.send("serial", { identity: "ESP3", portId: "COM6", portGen: 1 });
    await app.clock!.runFor(610);
    await app.press("id:fw-serial-pick-ESP3");
    await app.host.send("serial", null);
    await app.clock!.runFor(610);
    await app.host.send("stageReady");
    expect(sent(app, "discard")).toEqual(["image:esp32"]);
    expect(app.shows("id:fw-review-dialog")).toBe(false);
  });

  test("attaching only a UF2 drive discovers its flash target without OpenDFU", async () => {
    const app = await launch({ noUsb: true, force: true });
    await openWired(app);
    await app.waitFor("id:fw-usb-empty");
    await app.host.send("attach", "uf2");
    await app.clock!.runFor(610);
    expect(sent(app, "discover").length).toBe(2);
    expect(sent(app, "probe")).toEqual([]);
    expect(app.shows("id:fw-single-pick-USB1")).toBe(true);
    expect(app.shows("id:fw-opendfu-pick-DFU1-Holyiot")).toBe(false);
  });

  test("an OpenDFU-only receiver keeps wireless trackers and discovers USB recovery on attach", async () => {
    const app = await launch({ openDfuOnly: true, noUsb: true, force: true });
    await app.waitFor("id:fw-group-RX1");
    expectSummary(app.texts("id:fw-group-RX1")[0], ["devices-fw-wired-only", "Left foot"]);
    expect(app.shows("id:fw-target-RX1")).toBe(false);
    await app.press("id:fw-select-all-RX1");
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 0 2");
    await app.press("id:fw-show-opendfu");
    await app.waitFor("id:fw-usb-empty");
    await app.host.send("attach", "openDfu");
    await app.clock!.runFor(610);
    expect(sent(app, "discover").length).toBe(2);
    expect(sent(app, "probe")).toEqual([]);
    expect(app.shows("id:fw-opendfu-pick-DFU1-Holyiot")).toBe(true);
    expect(app.shows("id:fw-single-pick-USB1")).toBe(false);
    await app.host.send("attach", "openDfu");
    await app.clock!.runFor(610);
    expect(sent(app, "discover").length).toBe(2);
  });

  test("active transfers defer a completed job's forced discovery until the queue is idle", async () => {
    const app = await launch({ jobs: true, force: true });
    await app.waitFor("id:fw-reconcile-1");
    await app.press("id:fw-reconcile-1");
    await app.clock!.runFor(650);
    expect(sent(app, "probe")).toEqual([]);
    await app.press("id:fw-cancel-5");
    await app.clock!.runFor(650);
    expect(sent(app, "probe")).toEqual([{ serial: null }]);
    expect(sent(app, "discover").length).toBe(1);
  });

  test("only inspection can set or clear the workspace error, even when device commands fail", async () => {
    let offline = true;
    const fail = async () => { throw new Error("Command failed"); };
    const bridge: Partial<DeviceManagementBridge> = {
      onSnapshot: () => () => {},
      async inspect() {
        if (offline) throw new Error("Inspection failed");
        return { receivers: [], trackers: [], untrackedDevices: [] };
      },
      executeAction: fail, executeBatchActions: fail, startCalibration: fail,
      stageLocalFirmware: fail, discoverFirmware: async () => [tracker],
    };
    const controller = createDeviceManagementController(bridge as DeviceManagementBridge);
    await expect(controller.inspect()).rejects.toThrow("Inspection failed");
    await controller.discoverFirmware();
    expect(controller.error()).toBe("Inspection failed");
    await expect(controller.executeAction({ tracker: { target: left, action: "identify" } })).rejects.toThrow("Command failed");
    await expect(controller.executeBatchActions([left], "identify")).rejects.toThrow("Command failed");
    await expect(controller.startCalibration(left, "gyroZro")).rejects.toThrow("Command failed");
    expect(controller.error()).toBe("Inspection failed");
    offline = false;
    await controller.inspect();
    expect(controller.error()).toBe(null);
    await expect(controller.stageLocalFirmware(tracker, image)).rejects.toThrow("Command failed");
    expect(controller.error()).toBe(null);
    expect(await controller.discardFirmwareImage("unavailable")).toBe(false);
    controller.dispose();
  });

  test("failed forced refresh disables stale USB and wireless staging until discovery succeeds", async () => {
    const app = await launch({ force: true, failProbe: true, preselect: true });
    await app.waitFor("id:fw-target-left");
    await openMoreSources(app);
    await app.press("id:fw-local-single");
    await app.press("id:fw-refresh");
    await app.waitFor("text:devices-fw-refresh-error");
    expect(app.shows("id:fw-target-left")).toBe(false);
    expect(sent(app, "discard")).toEqual([`image:${board}`]);
    await openWired(app);
    expect(app.shows("id:fw-single-pick-USB1")).toBe(false);
    expect(app.shows("id:fw-serial-pick-ESP2")).toBe(false);
    await app.press("id:fw-refresh");
    await app.waitFor("id:fw-single-pick-USB1");
    await app.press("id:fw-mode-wireless");
    await app.waitFor("id:fw-target-left");
    expect(app.enabled("id:fw-wireless-review")).toBe(false);
  });

  test("only active sleeping trackers count, and failed discovery releases refresh for retry", async () => {
    const app = await launch({ sleeping: true, failFirst: true });
    await app.waitFor("id:fw-sleeping");
    expect(app.texts("id:fw-sleeping")[0]).toContain("devices-fw-sleeping 1");
    expect(app.enabled("id:fw-refresh")).toBe(false);
    expect(sent(app, "discover").length).toBe(1);
    await app.host.send("fail");
    await app.waitFor("text:devices-fw-refresh-error");
    expect(app.enabled("id:fw-refresh")).toBe(true);
    await app.press("id:fw-refresh");
    await app.waitFor("id:fw-target-left");
    expect(sent(app, "discover").length).toBe(2);
    expect(app.shows("text:devices-fw-refresh-error")).toBe(false);
    await app.press("id:fw-refresh-RX1");
    expect(sent(app, "discover").length).toBe(3);
  });

  test("mobile keeps wireless updates without exposing desktop recovery or file dialogs", async () => {
    const app = await launch({ mobile: true });
    await app.waitFor("id:fw-desktop-note");
    expect(app.shows("id:fw-mode-tabs")).toBe(false);
    expect(app.shows("id:fw-queue")).toBe(false);
    await openMoreSources(app);
    expect(app.shows("id:fw-versions-check")).toBe(true);
    const target = app.layout("id:fw-target-left")!;
    expect(app.layout("id:fw-source")!.y).toBeGreaterThanOrEqual(target.y + target.height);
    expect(app.shows("id:fw-local-single")).toBe(false);
    expect(app.shows("id:fw-wired")).toBe(false);
    expect(sent(app, "status")).toEqual([]);
  });

  test("remote release auto-checks on mount and only the matching board is downloaded for review", async () => {
    const app = await launch({ preselect: true });
    await app.waitFor("id:fw-target-left");
    await app.waitFor("id:fw-auto-download");
    expect(sent(app, "versions")).toEqual(["release"]);
    expect(sent(app, "artifacts")).toEqual([10]);
    expect(sent(app, "download")).toEqual([]);
    expect(app.texts("id:fw-source")[0]).toContain("devices-fw-latest-release 2.0");
    await openMoreSources(app);
    expect(app.texts("id:fw-source")[0]).toContain(board);
    expect(app.texts("id:fw-version")[0]).toContain("2.0 · 2026-01-01 · firmware_tool-select_source-latest");
    expectSummary(app.texts("id:fw-artifact")[0], [image, `${board} · 512 B`]);
    const files = app.layout("id:fw-artifact")!;
    expect(app.layout("id:fw-ready")!.y).toBeGreaterThanOrEqual(files.y + files.height);
    await app.type("id:fw-search", "i2c");
    expect(app.shows("id:fw-download")).toBe(false);
    await app.press("id:fw-matching");
    expect(app.shows("id:fw-download")).toBe(true);
    await app.press("id:fw-matching");
    await app.clear("id:fw-search");
    await app.press("id:fw-download");
    expect(sent(app, "download")).toEqual([image]);
    expect(sent(app, "stage")).toEqual([{ candidate: tracker, path: `/cache/${image}` }]);
    expect(app.texts("id:fw-download")[0]).toContain("devices-fw-matched-label");
    expect(app.enabled("id:fw-download")).toBe(false);
    await app.press("id:fw-wireless-review");
    await app.waitFor("id:fw-review-dialog");
    const review = app.texts("id:fw-review-items")[0];
    expectSummary(review, [...leftSummary, image]);
    expect(review).toContain("Release 2.0");
    expect(review).toContain(sha256);
    expect(sent(app, "enqueue")).toEqual([]);
  });

  test("the workspace consumes the initial target once and restores the user's selection, catalog and staged image", async () => {
    const app = await launch({ workspace: true, preselect: true, wide: true, finished: true });
    await app.waitFor("id:fw-target-left");
    await app.press("id:fw-show-queue");
    await app.press("id:fw-queue-clear");
    expect(app.shows("id:fw-queue")).toBe(false);
    expect(app.accessibility("id:fw-target-left")?.checked).toBe("true");
    await app.press("id:fw-target-left");
    await openMoreSources(app);
    expect(app.texts("id:fw-source")[0]).toContain("devices-fw-select-first");
    expect(app.enabled("id:fw-download")).toBe(false);
    await app.press("id:fw-target-right");
    expect(app.texts("id:fw-source")[0]).not.toContain("devices-fw-select-first");
    await app.press("id:fw-download");
    await app.press("id:fw-matching");
    await app.type("id:fw-search", "i2c");
    await app.host.send("leave");
    expect(app.shows("id:fw-tab")).toBe(false);
    await app.host.send("return");
    await app.waitFor("id:fw-target-right");
    expect(sent(app, "consumed").length).toBe(1);
    expect(app.shows("id:fw-queue")).toBe(false);
    expect(app.accessibility("id:fw-target-left")?.checked).toBe("false");
    expect(app.accessibility("id:fw-target-right")?.checked).toBe("true");
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 1 1");
    await openMoreSources(app);
    expect(app.texts("id:fw-version")[0]).toContain("2.0 · 2026-01-01");
    expect(app.texts("id:fw-artifact")[0]).toContain(otherImage);
    expect(app.texts("id:fw-artifact")[0]).not.toContain(image);
    expect(sent(app, "versions")).toEqual(["release"]);
    expect(sent(app, "artifacts")).toEqual([10]);
    await app.press("id:fw-wireless-review");
    expectSummary(app.texts("id:fw-review-items")[0], [...rightSummary, image, "Release 2.0"]);
    await app.press("id:fw-review-confirm");
    expect(sent(app, "enqueue")).toEqual([[{ candidate: right, imageRef: `image:${board}` }]]);
    expect(sent(app, "stage")).toEqual([{ candidate: right, path: `/cache/${image}` }]);
  });

  test("auto-match downloads each selected board once and queues only after review", async () => {
    const app = await launch({ preselect: true });
    await app.press("id:fw-target-right");
    await app.press("id:fw-target-RX1");
    await app.waitFor("id:fw-auto-download");
    expect(sent(app, "download")).toEqual([]);
    await app.press("id:fw-auto-download");
    expect(sent(app, "download").sort()).toEqual([image, "dongle.uf2"].sort());
    const staged = sent(app, "stage") as { candidate: FirmwareCandidateSnapshot; path: string }[];
    expect(staged.map(item => item.path).sort()).toEqual([`/cache/${image}`, `/cache/${image}`, "/cache/dongle.uf2"].sort());
    for (const item of staged) {
      expect(item.path).toBe("receiver" in item.candidate.target ? "/cache/dongle.uf2" : `/cache/${image}`);
    }
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 3 3");
    expect(app.texts("id:fw-target-hip")[0]).not.toContain("devices-fw-matched");
    expect(sent(app, "enqueue")).toEqual([]);
    await app.press("id:fw-wireless-review");
    const review = app.texts("id:fw-review-items")[0];
    expectSummary(review, [...rightSummary, ...leftSummary, ...receiverSummary, image, "dongle.uf2"]);
    expect(review).not.toContain(otherImage);
    expect(sent(app, "enqueue")).toEqual([]);
    await app.press("id:fw-review-confirm");
    expect(sent(app, "enqueue")).toEqual([[
      { candidate: tracker, imageRef: `image:${board}` }, { candidate: right, imageRef: `image:${board}` },
      { candidate: receiver, imageRef: "image:dongle" },
    ]]);
  });

  async function refreshRight(app: Test.App, device: FirmwareCandidateSnapshot | null) {
    await app.host.send("right", device);
    await app.press("id:fw-refresh");
  }

  test("equivalent routes keep both images; a new radio, version or board invalidates only its own image", async () => {
    const app = await launch({ uniqueRefs: true, force: true });
    await app.press("id:fw-select-all-RX1");
    await openMoreSources(app);
    await app.press("id:fw-local-single");
    await refreshRight(app, right);
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 2 2");
    expect(sent(app, "discard")).toEqual([]);
    const moved = { ...right, target: { tracker: { wireless: { ...left.wireless, persistentId: "right", slot: 4 } } } };
    await refreshRight(app, moved);
    expect(sent(app, "discard")).toEqual(["ref:2"]);
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 1 2");
    expect(app.texts("id:fw-target-left")[0]).toContain("devices-fw-matched update.uf2");
    await app.press("id:fw-local-single");
    const upgraded = { ...moved, currentVersion: "1.8" };
    await refreshRight(app, upgraded);
    expect(sent(app, "discard")).toEqual(["ref:2", "ref:1", "ref:4"]);
    await app.press("id:fw-local-single");
    await refreshRight(app, { ...upgraded, boardId: "replacement" });
    expect(sent(app, "discard")).toEqual(["ref:2", "ref:1", "ref:4", "ref:3", "ref:6"]);
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 1 2");
    expect(app.enabled("id:fw-wireless-review")).toBe(false);
  });

  test("each same-version build or bootloader change retires the staged wireless image", async () => {
    const app = await launch({ uniqueRefs: true });
    await app.press("id:fw-target-right");
    await openMoreSources(app);
    let device = right;
    const discarded: string[] = [];
    for (const change of [
      { firmwareDate: "2026-12-24" }, { buildTime: "16:22" }, { firmwareSize: 422 * 1024 },
      { bootloaderType: "Custom" }, { bootloaderVersion: "0.12.0" },
    ]) {
      await app.press("id:fw-local-single");
      expect(app.enabled("id:fw-wireless-review")).toBe(true);
      device = { ...device, ...change };
      await refreshRight(app, device);
      discarded.push(`ref:${discarded.length + 1}`);
      expect(sent(app, "discard")).toEqual(discarded);
      expect(app.enabled("id:fw-wireless-review")).toBe(false);
      expect(app.accessibility("id:fw-target-right")?.checked).toBe("true");
    }
  });

  test("a new build on the same UF2 volume closes review and releases the old image", async () => {
    const app = await launch();
    await openWired(app);
    await app.host.send("volume", { ...volume, currentVersion: "1.2", buildTime: "10:11" });
    await app.press("id:fw-refresh");
    await app.press("id:fw-single-pick-USB1");
    await app.waitFor("id:fw-review-dialog");
    await app.host.send("volume", { ...volume, currentVersion: "1.2", buildTime: "10:12" });
    await app.host.send("serial", { identity: "ESP3", portId: "COM6", portGen: 1 });
    await app.clock!.runFor(610);
    expect(app.shows("id:fw-review-dialog")).toBe(false);
    expect(sent(app, "discard")).toEqual(["image:Pro-v2"]);
    expect(sent(app, "enqueue")).toEqual([]);
  });

  test("failed rediscovery clears stale staged firmware and retry does not reselect it", async () => {
    const app = await launch({ preselect: true, failRediscovery: true });
    await openMoreSources(app);
    await app.press("id:fw-local-single");
    await app.press("id:fw-refresh");
    expect(app.shows("id:fw-target-left")).toBe(false);
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 0 0");
    expect(sent(app, "discard")).toEqual([`image:${board}`]);
    await app.press("id:fw-refresh");
    expect(app.accessibility("id:fw-target-left")?.checked).toBe("false");
  });

  test("a local batch retains an unmatched board and a failed replacement until each succeeds", async () => {
    const app = await launch({ uniqueRefs: true, failStage: true });
    await app.press("id:fw-target-hip");
    await openMoreSources(app);
    await app.press("id:fw-local-single");
    await app.press("id:fw-target-left");
    await app.press("id:fw-local-batch");
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 1 2");
    expect(app.texts("id:fw-target-hip")[0]).toContain("devices-fw-matched update.uf2");
    expect(sent(app, "discard")).toEqual([]);
    await app.press("id:fw-local-batch");
    await app.press("id:fw-wireless-review");
    await app.press("id:fw-review-confirm");
    expect(sent(app, "enqueue")).toEqual([[
      { candidate: tracker, imageRef: "ref:3" }, { candidate: custom, imageRef: "ref:1" },
    ]]);
    expect(sent(app, "discard")).toEqual([]);
  });

  test("failed replacement keeps the original image through download and staging retries", async () => {
    const app = await launch({ preselect: true, uniqueRefs: true, failDownload: true, failStage: true });
    await openMoreSources(app);
    await app.press("id:fw-local-single");
    await app.press("id:fw-download");
    expect(app.texts("id:fw-wireless-error")[0]).toContain("devices-fw-network-error");
    expect(app.enabled("id:fw-wireless-review")).toBe(true);
    await app.press("id:fw-download");
    expect(app.texts("id:fw-wireless-warnings")[0]).toContain("Left foot");
    expect(app.texts("id:fw-target-left")[0]).toContain("devices-fw-matched update.uf2");
    expect(sent(app, "discard")).toEqual([]);
    await app.press("id:fw-download");
    expect(sent(app, "discard")).toEqual(["ref:1"]);
    await app.press("id:fw-wireless-review");
    await app.press("id:fw-review-confirm");
    expect(sent(app, "enqueue")).toEqual([[{ candidate: tracker, imageRef: "ref:3" }]]);
    expect(sent(app, "discard")).toEqual(["ref:1"]);
  });

  test("auto-match stages successful downloads without erasing the failed board's image", async () => {
    const app = await launch({ preselect: true, uniqueRefs: true, failDownload: true });
    await app.press("id:fw-target-RX1");
    await openMoreSources(app);
    await app.press("id:fw-local-batch");
    await app.press("id:fw-auto-download");
    expect(app.texts("id:fw-wireless-warnings")[0]).toContain("dongle.uf2");
    expect(sent(app, "discard")).toEqual(["ref:1"]);
    await app.press("id:fw-wireless-review");
    await app.press("id:fw-review-confirm");
    expect(sent(app, "enqueue")).toEqual([[
      { candidate: tracker, imageRef: "ref:3" }, { candidate: receiver, imageRef: "ref:2" },
    ]]);
  });

  test("catalog requests survive selection changes and an initial target arriving during artifact lookup", async () => {
    const app = await launch({ holdVersions: true, holdArtifacts: true, workspace: true });
    await app.press("id:fw-target-hip");
    await app.host.send("versionsReady");
    expect(sent(app, "artifacts")).toEqual([10]);
    await app.host.send("initial", "left");
    await app.host.send("artifactsReady");
    expect(app.accessibility("id:fw-target-hip")?.checked).toBe("false");
    await app.press("id:fw-auto-download");
    expect(sent(app, "download")).toEqual([image]);
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 1 1");
  });

  test("a tracker reconnecting during download stays unchecked while its peers finish staging", async () => {
    const app = await launch({ holdDownload: true, force: true });
    await app.press("id:fw-select-all-RX1");
    await app.waitFor("id:fw-auto-download");
    await app.press("id:fw-auto-download");
    await refreshRight(app, null);
    await refreshRight(app, right);
    await app.host.send("downloadReady");
    expect(sent(app, "stage")).toEqual([{ candidate: tracker, path: `/cache/${image}` }]);
    expect(app.accessibility("id:fw-target-right")?.checked).toBe("false");
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 1 1");
  });

  test("late staging for a removed tracker is discarded and the receiver still stages", async () => {
    const app = await launch({ holdStage: true, uniqueRefs: true, force: true });
    await app.press("id:fw-target-right");
    await app.press("id:fw-target-RX1");
    await openMoreSources(app);
    await app.press("id:fw-local-batch");
    await refreshRight(app, null);
    await refreshRight(app, right);
    await app.host.send("stageReady");
    expect(sent(app, "discard")).toEqual(["ref:1"]);
    expect(app.accessibility("id:fw-target-right")?.checked).toBe("false");
    await app.press("id:fw-wireless-review");
    await app.press("id:fw-review-confirm");
    expect(sent(app, "enqueue")).toEqual([[{ candidate: receiver, imageRef: "ref:2" }]]);
  });

  test("a late stage cannot overwrite a retry on the same reconnected route", async () => {
    const app = await launch({ holdStage: true, uniqueRefs: true, force: true });
    await app.press("id:fw-target-right");
    await openMoreSources(app);
    await app.press("id:fw-local-single");
    await refreshRight(app, null);
    await refreshRight(app, right);
    await app.press("id:fw-target-right");
    await app.press("id:fw-local-single");
    await app.host.send("stageReady");
    expect(sent(app, "discard")).toEqual(["ref:1"]);
    await app.press("id:fw-wireless-review");
    await app.press("id:fw-review-confirm");
    expect(sent(app, "enqueue")).toEqual([[{ candidate: right, imageRef: "ref:2" }]]);
  });

  test("deselection, group clearing, initial targets and exclusive modes release exactly their old refs", async () => {
    const app = await launch({ uniqueRefs: true, workspace: true });
    await app.press("id:fw-select-all-RX1");
    await openMoreSources(app);
    await app.press("id:fw-local-single");
    await app.press("id:fw-target-left");
    expect(sent(app, "discard")).toEqual(["ref:1"]);
    await app.press("id:fw-clear-RX1");
    expect(sent(app, "discard")).toEqual(["ref:1", "ref:2"]);
    await app.press("id:fw-select-all-RX1");
    await app.press("id:fw-local-single");
    await app.host.send("initial", "right");
    expect(sent(app, "discard")).toEqual(["ref:1", "ref:2", "ref:3"]);
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 1 1");
    await app.press("id:fw-kind-bootloader");
    expect(sent(app, "discard")).toEqual(["ref:1", "ref:2", "ref:3", "ref:4"]);
    await app.press("id:fw-target-RX1");
    await app.press("id:fw-local-single");
    await app.press("id:fw-target-left");
    expect(sent(app, "discard")).toEqual(["ref:1", "ref:2", "ref:3", "ref:4", "ref:5"]);
  });

  test("leaving and changing targets during submission never discards a queued ref", async () => {
    const app = await launch({ preselect: true, workspace: true, hold: true });
    await openMoreSources(app);
    await app.press("id:fw-local-single");
    await app.press("id:fw-wireless-review");
    await app.press("id:fw-review-confirm");
    await app.host.send("leave");
    await app.host.send("initial", "right");
    await app.host.send("return");
    await app.waitFor("id:fw-target-right");
    await openMoreSources(app);
    expect(app.enabled("id:fw-local-single")).toBe(false);
    await app.host.send("continue");
    expect(sent(app, "discard")).toEqual([]);
    expect(app.enabled("id:fw-local-single")).toBe(true);
    expect(app.accessibility("id:fw-target-right")?.checked).toBe("true");
    expect(app.shows("id:fw-job-10")).toBe(true);
  });

  test("a failed submission releases removed refs but keeps the surviving target ready", async () => {
    const app = await launch({ hold: true, rejectQueue: true, uniqueRefs: true, workspace: true });
    await app.press("id:fw-select-all-RX1");
    await openMoreSources(app);
    await app.press("id:fw-local-single");
    await app.press("id:fw-wireless-review");
    await app.press("id:fw-review-confirm");
    await app.host.send("initial", "left");
    expect(sent(app, "discard")).toEqual([]);
    await app.host.send("continue");
    expect(sent(app, "discard")).toEqual(["ref:2"]);
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 1 1");
    expect(app.enabled("id:fw-wireless-review")).toBe(true);
  });

  test("a custom board without a catalog entry can match by its filename stem", async () => {
    const app = await launch();
    await app.press("id:fw-target-hip");
    await openMoreSources(app);
    await app.press("id:fw-download");
    expect(sent(app, "download")).toEqual(["Custom-Tracker.uf2"]);
    expect(sent(app, "stage")).toEqual([{ candidate: custom, path: "/cache/Custom-Tracker.uf2" }]);
  });

  test("bootloader CI requires a manual image choice and locks review during submission", async () => {
    const app = await launch({ hold: true, workspace: true });
    await openMoreSources(app);
    await app.press("id:fw-kind-bootloader");
    await app.press("id:fw-target-left");
    await app.press("id:fw-channel");
    await app.press("text:devices-fw-channel-bootloaderCi");
    expect(sent(app, "versions")).toEqual(["release"]);
    await app.press("id:fw-versions-check");
    expect(sent(app, "versions")).toEqual(["release", "bootloaderCi"]);
    expect(app.shows("id:fw-auto-download")).toBe(false);
    await app.type("id:fw-search", "dongle");
    expect(app.shows("id:fw-download")).toBe(false);
    await app.clear("id:fw-search");
    await app.press("id:fw-download");
    expect(sent(app, "stage")).toEqual([]);
    await app.press(`id:fw-use-${image}`);
    await app.host.send("leave");
    await app.host.send("return");
    await app.waitFor("id:fw-target-left");
    await openMoreSources(app);
    expect(app.texts("id:fw-channel")[0]).toContain("devices-fw-channel-bootloaderCi");
    expect(app.shows("id:fw-select-all-RX1")).toBe(false);
    await app.press("id:fw-wireless-review");
    const review = app.texts("id:fw-review-items")[0];
    expect(review).toContain("devices-fw-source-ci");
    expect(review).toContain("Build 42");
    await app.press("id:fw-review-confirm");
    expect(app.enabled("id:fw-review-confirm")).toBe(false);
    expect(app.enabled("id:fw-review-cancel")).toBe(false);
    await app.host.send("continue");
    expect(app.shows("id:fw-review-dialog")).toBe(false);
    expect(sent(app, "enqueue")).toEqual([[{ candidate: bootloader, imageRef: `image:${board}` }]]);
  });

  test("batch matching excludes unmatched files, reviews trackers first, and permits cancelling before enqueue", async () => {
    const app = await launch();
    await app.press("id:fw-target-RX1");
    await app.press("id:fw-target-left");
    await openMoreSources(app);
    await app.press("id:fw-local-batch");
    expect(app.texts("id:fw-wireless-warnings")[0]).toContain("other.uf2");
    const trackerCard = app.layout("id:fw-target-left")!;
    const matched = app.layout(`text:devices-fw-matched ${image}`)!;
    expect(matched.x + matched.width).toBeLessThanOrEqual(trackerCard.x + trackerCard.width);
    await app.press("id:fw-wireless-review");
    await app.waitFor("id:fw-review-dialog");
    const content = app.texts("id:fw-review-items")[0];
    expectSummary(content, [...leftSummary, ...receiverSummary, image, "dongle.uf2"]);
    expect(content.indexOf(image)).toBeLessThan(content.indexOf("dongle.uf2"));
    expect(content).toContain("devices-fw-order");
    expect(sent(app, "enqueue")).toEqual([]);
    await app.press("id:fw-review-cancel");
    expect(sent(app, "enqueue")).toEqual([]);
    expect(sent(app, "discard").sort()).toEqual([`image:${board}`, "image:dongle"].sort());
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 0 2");
    expect(app.enabled("id:fw-wireless-review")).toBe(false);
    await app.press("id:fw-local-batch");
    await app.press("id:fw-wireless-review");
    await app.press("id:fw-review-confirm");
    expect(sent(app, "enqueue")).toEqual([[
      { candidate: tracker, imageRef: `image:${board}` }, { candidate: receiver, imageRef: "image:dongle" },
    ]]);
    expect(app.shows("id:fw-job-10")).toBe(true);
    expectPromotedQueue(app);
    expect(app.shows("id:fw-queue-clear")).toBe(false);
  });

  test("Wi-Fi and bootloader selections replace other targets and show the safety warning", async () => {
    const app = await launch({ preselect: true, wifi: true });
    await app.press("id:fw-target-ESP1");
    await app.press("id:fw-wifi-local-single");
    expect(sent(app, "stage")).toEqual([{ candidate: wifi, path: "D:\\images\\esp.bin" }]);
    await app.press("id:fw-wifi-review");
    expect(app.texts("id:fw-review-warning")).toEqual(["devices-fw-esp-warning"]);
    await app.press("id:fw-review-cancel");
    await openMoreSources(app);
    await app.press("id:fw-kind-bootloader");
    expect(app.enabled("id:fw-wireless-review")).toBe(false);
    await app.press("id:fw-target-RX1");
    await app.press("id:fw-target-left");
    await app.press("id:fw-local-single");
    await app.press("id:fw-wireless-review");
    expect(app.texts("id:fw-review-warning")).toEqual(["devices-fw-boot-warning"]);
    await app.press("id:fw-review-confirm");
    expect(sent(app, "enqueue")).toEqual([[{ candidate: bootloader, imageRef: `image:${board}` }]]);
  });

  test("firmware sizes change units at exact binary boundaries", () => {
    expect(firmwareSize(1023)).toBe("1023 B");
    expect(firmwareSize(1024)).toBe("1 KB");
    expect(firmwareSize(1024 * 1024)).toBe("1.0 MB");
  });

  function expectPromotedQueue(app: Test.App) {
    const queue = app.layout("id:fw-queue")!;
    expect(queue.y + queue.height).toBeLessThanOrEqual(app.layout("id:fw-source")!.y);
    expect(app.texts("id:fw-queue")[0]).toContain("devices-fw-active-title");
    expect(app.shows("id:fw-show-queue")).toBe(false);
  }

  test("a phone shows live progress before the stacked device list", async () => {
    const app = await launch({ mobile: true, jobs: true });
    await app.setViewport(360, 760);
    await app.waitFor("id:fw-job-5");
    const queue = app.layout("id:fw-queue")!;
    const transfer = app.layout("id:fw-job-5")!;
    expect(queue.y + queue.height).toBeLessThanOrEqual(app.layout("id:fw-wireless")!.y);
    expect(transfer.y).toBeGreaterThanOrEqual(0);
    expect(transfer.y + transfer.height).toBeLessThanOrEqual(760);
    expect(app.shows("id:fw-show-queue")).toBe(false);
  });

  test("clearing finished jobs dismisses UF2 warnings but retains active transfers and receiver activation", async () => {
    const app = await launch({ wide: true, jobs: true, finished: true, largeTransfers: true });
    await app.waitFor("id:fw-queue-clear");
    expectPromotedQueue(app);
    expect(app.texts("id:fw-job-6")[0]).toContain("firmware-stage-complete");
    expect(app.texts("id:fw-job-7")[0]).toContain("devices-fw-cancelled");
    expect(app.texts("id:fw-job-8")[0]).toContain("180 KB / 256 KB · 70%");
    expect(app.texts("id:fw-job-9")[0]).toContain("1.5 MB / 2.0 MB · 75%");
    expect(app.shows("id:fw-cancel-8")).toBe(true);
    expect(app.shows("id:fw-cancel-9")).toBe(false);
    const beforeClear = sent(app, "refresh").length;
    await app.press("id:fw-queue-clear");
    await app.clock!.runFor(510);
    expect(sent(app, "refresh").length).toBe(beforeClear + 1);
    for (const id of [2, 3, 4, 6, 7]) expect(app.shows(`id:fw-job-${id}`)).toBe(false);
    for (const id of [1, 5, 8, 9]) expect(app.shows(`id:fw-job-${id}`)).toBe(true);
    expect(app.shows("id:fw-queue-clear")).toBe(false);
    expect(sent(app, "cancel")).toEqual([]);
    expect(sent(app, "reconcile")).toEqual([]);
  });

  test("only the latest job per receiver can reconcile; superseded warnings are finished", async () => {
    const app = await launch({ superseded: true, wide: true });
    await app.waitFor("id:fw-reconcile-14");
    expectPromotedQueue(app);
    for (const id of [13, 15]) {
      expect(app.texts(`id:fw-job-${id}`)[0]).toContain("devices-fw-activation");
      expect(app.shows(`id:fw-reconcile-${id}`)).toBe(false);
      expect(app.shows(`id:fw-cancel-${id}`)).toBe(false);
    }
    await app.press("id:fw-reconcile-14");
    expect(sent(app, "reconcile")).toEqual([14]);
    expect(app.texts("id:fw-queue")[0]).toContain("firmware-update-queue_title");
    await app.press("id:fw-queue-clear");
    expect(app.shows("id:fw-queue")).toBe(false);
  });

  test("one enqueue across two receivers shows Cancel batch until only one ESB job remains", async () => {
    const app = await launch({ workspace: true });
    await app.press("id:fw-target-hip");
    await openMoreSources(app);
    await app.press("id:fw-local-single");
    await app.press("id:fw-target-left");
    await app.press("id:fw-local-batch");
    await app.press("id:fw-wireless-review");
    await app.press("id:fw-review-confirm");
    await app.host.send("leave");
    await app.host.send("return");
    await app.waitFor("id:fw-cancel-11");
    for (const id of [10, 11]) {
      expect(app.texts(`id:fw-cancel-${id}`)).toEqual(["devices-fw-cancel-batch"]);
      expect(app.accessibility(`id:fw-cancel-${id}`)?.label).toContain("devices-fw-cancel-batch:");
    }
    await app.press("id:fw-cancel-10");
    expect(sent(app, "cancel")).toEqual([10]);
    expect(app.texts("id:fw-cancel-11")).toEqual(["devices-fw-cancel"]);
  });

  test("separate single-tracker enqueues on the same receiver keep individual Cancel actions", async () => {
    const app = await launch({ workspace: true });
    await openMoreSources(app);
    for (const target of ["left", "right"]) {
      await app.press(`id:fw-target-${target}`);
      await app.press("id:fw-local-single");
      await app.press("id:fw-wireless-review");
      await app.press("id:fw-review-confirm");
      await app.press(`id:fw-target-${target}`);
    }
    await app.host.send("leave");
    await app.host.send("return");
    await app.waitFor("id:fw-cancel-11");
    for (const id of [10, 11]) {
      expect(app.texts(`id:fw-cancel-${id}`)).toEqual(["devices-fw-cancel"]);
      expect(app.accessibility(`id:fw-cancel-${id}`)?.label).toContain("devices-fw-cancel:");
    }
  });

  test("pre-existing ESB jobs without enqueue metadata fall back to receiver grouping", async () => {
    const app = await launch({ jobs: true, radioBatch: true });
    await app.waitFor("id:fw-cancel-17");
    for (const id of [5, 17]) {
      expect(app.texts(`id:fw-cancel-${id}`)[0]).toContain("devices-fw-cancel-batch");
      expect(app.accessibility(`id:fw-cancel-${id}`)?.label).toContain("devices-fw-cancel-batch:");
    }
    expect(app.accessibility("id:fw-cancel-18")?.label).toContain("devices-fw-cancel:");
    await app.press("id:fw-cancel-17");
    expect(sent(app, "cancel")).toEqual([17]);
    expect(app.accessibility("id:fw-cancel-5")?.label).toContain("devices-fw-cancel:");
  });

  test("USB warnings are finished and cannot be cancelled or reconciled as radio jobs", async () => {
    const app = await launch({ usbWarnings: true, wide: true });
    await app.waitFor("id:fw-show-queue");
    expect(app.shows("id:fw-queue")).toBe(false);
    await app.press("id:fw-show-queue");
    await app.waitFor("id:fw-job-11");
    expect(app.texts("id:fw-queue")[0]).toContain("firmware-update-queue_title");
    expect(app.texts("id:fw-job-11")[0]).toContain("devices-fw-uf2-unverified");
    expect(app.texts("id:fw-job-12")[0]).toContain("devices-fw-activation");
    expect(app.shows("id:fw-reconcile-12")).toBe(false);
    expect(app.shows("id:fw-cancel-11")).toBe(false);
    await app.clock!.runFor(1100);
    expect(sent(app, "refresh").length).toBe(1);
    await app.press("id:fw-queue-clear");
    expect(app.shows("id:fw-queue")).toBe(false);
  });

  test("unconfirmed receiver activation stays above the source without active transfers or polling", async () => {
    const app = await launch({ jobs: true, wide: true });
    await app.waitFor("id:fw-cancel-5");
    await app.press("id:fw-cancel-5");
    await app.press("id:fw-queue-clear");
    expectPromotedQueue(app);
    expect(app.shows("id:fw-reconcile-1")).toBe(true);
    expect(app.shows("id:fw-job-2")).toBe(false);
    expect(app.shows("id:fw-job-5")).toBe(false);
    expect(app.shows("id:fw-queue-clear")).toBe(false);
    const count = sent(app, "refresh").length;
    await app.clock!.runFor(1100);
    expect(sent(app, "refresh").length).toBe(count);
  });

  test("active jobs poll until cancelled, unconfirmed activation reconciles without reflashing", async () => {
    const app = await launch({ jobs: true });
    await app.waitFor("id:fw-reconcile-1");
    expect(app.texts("id:fw-job-2")[0]).toContain("devices-fw-uf2-unverified");
    expect(app.texts("id:fw-job-3")[0]).toContain("devices-fw-direct");
    expect(app.texts("id:fw-job-4")[0]).toContain("devices-fw-cooldown");
    expect(app.texts("id:fw-job-5")[0]).toContain("128 B / 512 B · 25%");
    const beforePoll = sent(app, "refresh").length;
    await app.clock!.runFor(510);
    expect(sent(app, "refresh").length).toBe(beforePoll + 1);
    await app.press("id:fw-reconcile-1");
    expect(sent(app, "reconcile")).toEqual([1]);
    expect(app.shows("id:fw-reconcile-1")).toBe(false);
    expect(sent(app, "enqueue")).toEqual([]);
    await app.press("id:fw-cancel-5");
    expect(sent(app, "cancel")).toEqual([5]);
    const count = sent(app, "refresh").length;
    await app.clock!.runFor(1100);
    expect(sent(app, "refresh").length).toBe(count);
  });

  test("wired Step 1 DFU list shows only local USB devices, hides wireless trackers and remote receivers, and requires confirmation", async () => {
    const app = await launch({ noUsb: true, usbTracker: true, remoteReceiver: true });
    await openWired(app);
    await app.waitFor("id:fw-usb-empty");
    expect(app.texts("id:fw-usb-empty")[0]).toContain("devices-fw-usb-empty");
    await app.waitFor("id:fw-dfu-enter-usb-left");
    expect(app.shows("id:fw-dfu-enter-RX1")).toBe(true);
    expect(app.shows("id:fw-dfu-enter-left")).toBe(false);
    expect(app.shows("id:fw-dfu-enter-RX-REMOTE")).toBe(false);
    expect(app.texts("id:fw-wired")[0]).toContain("USB Left foot");
    expect(app.texts("id:fw-wired")[0]).not.toContain("RX-REMOTE");
    app.onDialog(() => "devices-fw-cancel");
    await app.press("id:fw-dfu-enter-usb-left");
    expect(app.dialogs()[0].message).toContain("USB Left foot");
    expect(app.dialogs()[0].message).toContain("devices-fw-usb-reboot-warning");
    expect(sent(app, "enter")).toEqual([]);
    app.onDialog(() => "devices-fw-usb-reboot");
    await app.press("id:fw-dfu-enter-RX1");
    expect(sent(app, "enter")).toEqual([{ receiver: { serial: "RX1" } }]);
    await app.press("id:fw-dfu-enter-usb-left");
    expect(sent(app, "enter")).toEqual([
      { receiver: { serial: "RX1" } },
      { tracker: { directSerial: { identity: "usb-left", portId: "COM9", portGen: 1 } } },
    ]);
    expect(app.shows("id:fw-wired-waiting")).toBe(true);
  });

  test("wired selections cannot flash before review", async () => {
    const app = await launch({ wired: true });
    await openWiredAdvanced(app);
    await app.waitFor("id:fw-dfu-exit-USB1");
    expect(app.shows("id:fw-usb-empty")).toBe(false);
    app.onDialog(() => "devices-fw-cancel");
    await app.press("id:fw-dfu-exit-USB1");
    expect(app.dialogs()[0].message).toContain("USB1");
    expect(sent(app, "exit")).toEqual([]);
    app.onDialog(() => "devices-fw-usb-reboot");
    await app.press("id:fw-dfu-exit-USB1");
    expect(sent(app, "exit")).toEqual(["USB1"]);
    for (const [deviceKey, pickId] of [
      ["opendfu:DFU1", "fw-opendfu-pick-DFU1-Holyiot"],
      ["serial:ESP2", "fw-serial-pick-ESP2"],
      ["uf2:USB1", "fw-single-pick-USB1"],
    ] as const) {
      await app.press(`id:fw-wired-ready-${deviceKey}`);
      await app.press(`id:${pickId}`);
      await app.waitFor("id:fw-review-dialog");
      expect(sent(app, "enqueue")).toEqual([]);
      await app.press(pickId === "fw-single-pick-USB1" ? "id:fw-review-confirm" : "id:fw-review-cancel");
    }
    expect(sent(app, "enqueue")).toEqual([[{ candidate: volume, imageRef: "image:Pro-v2" }]]);
    expect(sent(app, "discard")).toEqual(["image:Holyiot", "image:esp32"]);
  });

  test("refresh retries only the stale queue while an accepted update is missing", async () => {
    const app = await launch({ preselect: true, failQueue: true, force: true });
    await openMoreSources(app);
    await app.press("id:fw-local-single");
    await app.press("id:fw-wireless-review");
    await app.press("id:fw-review-confirm");
    await app.waitFor("text:devices-fw-refresh-error");
    await app.press("id:fw-refresh");
    expect(app.shows("text:devices-fw-refresh-error")).toBe(true);
    await app.press("id:fw-refresh");
    await app.waitFor("id:fw-job-10");
    expect(app.shows("text:devices-fw-refresh-error")).toBe(false);
    expect(sent(app, "probe")).toEqual([]);
    expect(sent(app, "enqueue").length).toBe(1);
  });

  for (const command of ["enqueue", "start"] as const) {
    test(`accepted ${command} recovers a stale queue automatically without resubmission`, async () => {
      const app = await launch({ preselect: true, failQueue: true });
      if (command === "enqueue") {
        await openMoreSources(app);
        await app.press("id:fw-local-single");
        await app.press("id:fw-wireless-review");
      } else {
        await startUf2BatchPick(app);
      }
      await app.press("id:fw-review-confirm");
      await app.waitFor("text:devices-fw-refresh-error");
      expect(app.shows("id:fw-review-dialog")).toBe(false);
      expect(app.enabled("id:fw-refresh")).toBe(true);
      await app.host.send("serial", { identity: "ESP3", portId: "COM6", portGen: 1 });
      await app.clock!.runFor(650);
      expect(app.shows("text:devices-fw-refresh-error")).toBe(true);
      expect(sent(app, "discover").length).toBe(1);
      await app.clock!.runFor(400);
      expect(sent(app, "refresh").length).toBe(4);
      expect(app.shows("text:devices-fw-refresh-error")).toBe(false);
      expect(app.shows(command === "enqueue" ? "id:fw-job-10" : "id:fw-batch-stop")).toBe(true);
      expect(sent(app, command).length).toBe(1);
      expect(sent(app, "discard")).toEqual([]);
    });
  }

  test("continuous UF2 starts after confirmation, polls live status and stops explicitly or on leaving", async () => {
    const app = await launch({ jobs: true });
    await startUf2BatchPick(app);
    expect(sent(app, "start")).toEqual([]);
    expect(app.texts("id:fw-review-warning")).toEqual(["devices-fw-batch-warning"]);
    await app.press("id:fw-review-confirm");
    expect(sent(app, "start")).toEqual([{ candidate: batch, imageRef: "image:Pro-v2" }]);
    expect(sent(app, "enqueue")).toEqual([]);
    await app.clock!.runFor(510);
    expect(sent(app, "status").length).toBe(2);
    await app.press("id:fw-batch-stop");
    expect(sent(app, "stop").length).toBe(1);
    await app.press("id:fw-batch-pick-USB1");
    await app.press("id:fw-review-confirm");
    await app.host.send("leave");
    expect(sent(app, "stop").length).toBe(2);
    const count = sent(app, "refresh").length;
    await app.clock!.runFor(1100);
    expect(sent(app, "refresh").length).toBe(count);
  });

  test("wireless tracker cards highlight on movement while idle trackers and receivers stay unhighlighted", async () => {
    const app = await launch({ wifi: true });
    await app.waitFor("id:fw-target-left");
    await app.waitFor("id:fw-target-ESP1");

    for (const id of ["id:fw-target-left", "id:fw-target-right", "id:fw-target-RX1", "id:fw-target-ESP1"]) {
      expect(app.viewStyle(id)?.boxShadow).toBeFalsy();
    }

    await app.host.send("velocities", { left: 0.8, RX1: 0.9, "udp:ESP1:0": 0.7 });
    const leftStyle = app.viewStyle("id:fw-target-left");
    expect(leftStyle?.boxShadow?.length).toBe(1);
    expect(leftStyle?.boxShadow?.[0]?.blur).toBe(0);
    expect(leftStyle?.boxShadow?.[0]?.spread).toBe(2);

    const wifiStyle = app.viewStyle("id:fw-target-ESP1");
    expect(wifiStyle?.boxShadow?.length).toBe(1);
    expect(wifiStyle?.boxShadow?.[0]?.blur).toBe(0);
    expect(wifiStyle?.boxShadow?.[0]?.spread).toBe(2);

    expect(app.viewStyle("id:fw-target-right")?.boxShadow).toBeFalsy();
    expect(app.viewStyle("id:fw-target-RX1")?.boxShadow).toBeFalsy();

    await app.host.send("velocities", {});
    expect(app.viewStyle("id:fw-target-left")?.boxShadow).toBeFalsy();
    expect(app.viewStyle("id:fw-target-ESP1")?.boxShadow).toBeFalsy();

    // Multi-sensor Wi-Fi hosts aggregate movement under udp:<deviceId> when secondary sensors move.
    await app.host.send("velocities", { "udp:ESP1": 0.65 });
    const hostWifiStyle = app.viewStyle("id:fw-target-ESP1");
    expect(hostWifiStyle?.boxShadow?.length).toBe(1);
    expect(hostWifiStyle?.boxShadow?.[0]?.blur).toBe(0);
    expect(hostWifiStyle?.boxShadow?.[0]?.spread).toBe(2);

    await app.host.send("velocities", {});
    expect(app.viewStyle("id:fw-target-ESP1")?.boxShadow).toBeFalsy();
  });

  test("without SlimeNRF extension active, FirmwareTab hides ESB OTA and sleeping banner while keeping USB and Wi-Fi OTA working", async () => {
    const app = await launch({ noSlimeNrf: true, sleeping: true, wifi: true, wide: true });
    await app.waitFor("id:fw-target-ESP1");
    for (const id of [
      "id:fw-wireless",
      "id:fw-source",
      "id:fw-group-RX1",
      "id:fw-group-RX2",
      "id:fw-target-left",
      "id:fw-target-right",
      "id:fw-target-RX1",
      "id:fw-kind-application",
      "id:fw-kind-bootloader",
      "id:fw-sleeping",
    ]) {
      expect(app.shows(id)).toBe(false);
    }
    expect(app.shows("id:fw-wifi")).toBe(true);

    await app.press("id:fw-target-ESP1");
    await app.press("id:fw-wifi-local-single");
    expect(app.texts("id:fw-wifi-ready")[0]).toContain("devices-fw-ready 1 1");
    await app.press("id:fw-wifi-review");
    await app.waitFor("id:fw-review-dialog");
    expect(app.texts("id:fw-review-warning")).toEqual(["devices-fw-esp-warning"]);
    await app.press("id:fw-review-confirm");
    expect(sent(app, "enqueue")).toEqual([[{ candidate: wifi, imageRef: "image:esp32" }]]);
    expect(app.shows("id:fw-job-10")).toBe(true);

    await openWired(app);
    expect(app.shows("id:fw-single-pick-USB1")).toBe(true);
    await app.press("id:fw-wired-ready-opendfu:DFU1");
    expect(app.shows("id:fw-opendfu-pick-DFU1-Holyiot")).toBe(true);
    await app.press("id:fw-wired-ready-serial:ESP2");
    expect(app.shows("id:fw-serial-pick-ESP2")).toBe(true);
  });

  test("without SlimeNRF extension and without Wi-Fi candidates, FirmwareTab opens USB flashing directly without empty wireless cards", async () => {
    const app = await launch({ noSlimeNrf: true, sleeping: true, wifi: true, liveBattery: true });
    await app.waitFor("id:fw-wired");
    expect(app.shows("id:fw-single-pick-USB1")).toBe(true);
    expect(app.shows("id:fw-wifi")).toBe(false);
    expect(app.shows("id:fw-wireless")).toBe(false);
    expect(app.shows("id:fw-source")).toBe(false);
    expect(app.shows("id:fw-sleeping")).toBe(false);
  });

  test("sleeping Wi-Fi tracker still shows the sleeping banner when SlimeNRF extension is inactive", async () => {
    const app = await launch({ noSlimeNrf: true, sleeping: true, sleepingWifi: true });
    await app.waitFor("id:fw-sleeping");
    expect(app.texts("id:fw-sleeping")[0]).toContain("devices-fw-sleeping 1");
    expect(app.shows("id:fw-wireless")).toBe(false);
  });

  test("toggling SlimeNRF extension off keeps pre-existing ESB jobs actionable and re-enabling restores ESB OTA end-to-end", async () => {
    const app = await launch({ jobs: true, wide: true });
    await app.waitFor("id:fw-target-left");
    await app.waitFor("id:fw-reconcile-1");
    await app.host.send("slimeNrf", false);
    expect(app.shows("id:fw-wireless")).toBe(false);
    expect(app.shows("id:fw-group-RX1")).toBe(false);
    expect(app.shows("id:fw-source")).toBe(false);
    expect(app.shows("id:fw-queue")).toBe(true);
    expect(app.shows("id:fw-reconcile-1")).toBe(true);
    expect(app.shows("id:fw-cancel-5")).toBe(true);
    await app.press("id:fw-reconcile-1");
    expect(sent(app, "reconcile")).toEqual([1]);
    await app.press("id:fw-cancel-5");
    expect(sent(app, "cancel")).toEqual([5]);

    await app.host.send("slimeNrf", true);
    await app.waitFor("id:fw-target-left");
    await app.press("id:fw-target-RX1");
    await app.press("id:fw-target-left");
    await openMoreSources(app);
    await app.press("id:fw-local-batch");
    await app.press("id:fw-wireless-review");
    await app.waitFor("id:fw-review-dialog");
    await app.press("id:fw-review-confirm");
    expect(sent(app, "enqueue")).toEqual([[
      { candidate: tracker, imageRef: `image:${board}` },
      { candidate: receiver, imageRef: "image:dongle" },
    ]]);
  });

  test("sleeping non-wireless trackers do not inflate the sleeping banner count", async () => {
    const app = await launch({ sleeping: true, sleepingWifi: true, sleepingNonWireless: true });
    await app.waitFor("id:fw-sleeping");
    expect(app.texts("id:fw-sleeping")[0]).toContain("devices-fw-sleeping 2");
    await app.host.send("slimeNrf", false);
    expect(app.texts("id:fw-sleeping")[0]).toContain("devices-fw-sleeping 1");
  });

  test("disabling SlimeNRF with staged ESB images discards each unsubmitted reference exactly once", async () => {
    const app = await launch({ uniqueRefs: true });
    await app.waitFor("id:fw-select-all-RX1");
    await app.press("id:fw-select-all-RX1");
    await openMoreSources(app);
    await app.press("id:fw-local-single");
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 2 2");
    await app.host.send("slimeNrf", false);
    expect(app.shows("id:fw-wireless")).toBe(false);
    expect(sent(app, "discard")).toEqual(["ref:1", "ref:2"]);
    await app.host.send("slimeNrf", true);
    await app.waitFor("id:fw-target-left");
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 0 0");
    expect(sent(app, "discard")).toEqual(["ref:1", "ref:2"]);
  });

  test("disabling SlimeNRF during an in-flight successful ESB enqueue does not discard the submitting reference", async () => {
    const app = await launch({ preselect: true, hold: true, uniqueRefs: true });
    await openMoreSources(app);
    await app.waitFor("id:fw-local-single");
    await app.press("id:fw-local-single");
    await app.press("id:fw-wireless-review");
    await app.press("id:fw-review-confirm");
    await app.host.send("slimeNrf", false);
    expect(app.shows("id:fw-wireless")).toBe(false);
    expect(sent(app, "discard")).toEqual([]);
    await app.host.send("continue");
    await app.waitFor("id:fw-job-10");
    expect(sent(app, "discard")).toEqual([]);
    expect(app.shows("id:fw-job-10")).toBe(true);
  });

  test("disabling SlimeNRF during an in-flight rejected ESB enqueue discards references after revoking official auth without prompting", async () => {
    const app = await launch({ hold: true, rejectQueue: true, uniqueRefs: true });
    await app.waitFor("id:fw-select-all-RX1");
    await app.press("id:fw-select-all-RX1");
    await openMoreSources(app);
    await app.press("id:fw-local-single");
    await app.press("id:fw-wireless-review");
    await app.press("id:fw-review-confirm");
    await app.host.send("slimeNrf", false);
    expect(app.shows("id:fw-wireless")).toBe(false);
    expect(contributions(app).tier).toBe("community");
    expect(sent(app, "discard")).toEqual([]);
    await app.host.send("continue");
    expect(sent(app, "discard")).toEqual(["ref:1", "ref:2"]);
    expect(app.dialogs()).toEqual([]);
  });

  test("disabling SlimeNRF while ESB staging is pending discards the late image after revoking official auth without prompting", async () => {
    const app = await launch({ holdStage: true, uniqueRefs: true });
    await app.waitFor("id:fw-target-left");
    await app.press("id:fw-target-left");
    await openMoreSources(app);
    await app.press("id:fw-local-single");
    await app.host.send("slimeNrf", false);
    expect(app.shows("id:fw-wireless")).toBe(false);
    expect(contributions(app).tier).toBe("community");
    expect(sent(app, "discard")).toEqual([]);
    await app.host.send("stageReady");
    expect(sent(app, "discard")).toEqual(["ref:1"]);
    expect(app.dialogs()).toEqual([]);
    await app.host.send("slimeNrf", true);
    await app.waitFor("id:fw-target-left");
    expect(app.accessibility("id:fw-target-left")?.checked).toBe("false");
    expect(app.texts("id:fw-target-left")[0]).not.toContain("devices-fw-matched");
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 0 0");
  });

  test("leaving FirmwareTab during a rejected Wi-Fi enqueue discards the staged Wi-Fi image exactly once", async () => {
    const app = await launch({ wifi: true, hold: true, rejectQueue: true, uniqueRefs: true });
    await app.waitFor("id:fw-target-ESP1");
    await app.press("id:fw-target-ESP1");
    await app.press("id:fw-wifi-local-single");
    await app.press("id:fw-wifi-review");
    await app.press("id:fw-review-confirm");
    await app.host.send("leave");
    expect(app.shows("id:fw-tab")).toBe(false);
    expect(sent(app, "discard")).toEqual([]);
    await app.host.send("continue");
    expect(sent(app, "discard")).toEqual(["ref:1"]);
  });

  test("disabling SlimeNRF during an active continuous UF2 batch keeps WiredFlashPanel mounted with zero stopUf2Batch calls", async () => {
    const app = await launch({ wide: true });
    await startUf2BatchPick(app);
    await app.press("id:fw-review-confirm");
    await app.waitFor("id:fw-batch-stop");
    expect(sent(app, "start").length).toBe(1);
    expect(sent(app, "stop")).toEqual([]);
    await app.host.send("slimeNrf", false);
    expect(app.shows("id:fw-wireless")).toBe(false);
    expect(app.shows("id:fw-wired")).toBe(true);
    expect(app.shows("id:fw-batch-stop")).toBe(true);
    expect(sent(app, "stop")).toEqual([]);
    await app.host.send("slimeNrf", true);
    expect(app.shows("id:fw-batch-stop")).toBe(true);
    expect(sent(app, "stop")).toEqual([]);
    await app.press("id:fw-batch-stop");
    expect(sent(app, "stop").length).toBe(1);
  });

  test("a first-order third-party firmware plugin keeps host WiredFlashPanel and shared job queue rendered exactly once", async () => {
    const app = await launch({ thirdPartyPlugin: true, jobs: true, wide: true });
    await app.waitFor("id:fw-third-party");
    await app.waitFor("id:fw-target-left");
    expect(app.count("id:fw-third-party")).toBe(1);
    expect(app.count("id:fw-wireless")).toBe(1);
    expect(app.count("id:fw-queue")).toBe(1);
    await openWired(app);
    expect(app.count("id:fw-wired")).toBe(1);
    expect(app.count("id:fw-queue")).toBe(1);
  });

  test("focusing an esbApp-only target from bootloader mode switches to application mode, selects it, and consumes focus once", async () => {
    const app = await launch({ workspace: true, sleeping: true });
    await openMoreSources(app);
    await app.waitFor("id:fw-kind-bootloader");
    await app.press("id:fw-kind-bootloader");
    expect(app.shows("id:fw-select-all-RX1")).toBe(false);
    expect(app.shows("id:fw-target-right")).toBe(false);
    await app.host.send("initial", paired.persistentId);
    expect(sent(app, "consumed")).toEqual([]);
    expect(app.shows("id:fw-select-all-RX1")).toBe(false);
    await app.host.send("initial", "right");
    await app.waitFor("id:fw-target-right");
    expect(app.shows("id:fw-select-all-RX1")).toBe(true);
    expect(app.accessibility("id:fw-target-right")?.checked).toBe("true");
    expect(sent(app, "consumed").length).toBe(1);
  });

  test("focusing a bootloader-only target from application mode switches to bootloader mode, selects it, and consumes focus once", async () => {
    const app = await launch({ workspace: true, bootloaderOnly: true });
    await app.waitFor("id:fw-select-all-RX1");
    expect(app.shows("id:fw-target-boot-only")).toBe(false);
    await app.host.send("initial", "boot-only");
    await app.waitFor("id:fw-target-boot-only");
    expect(app.shows("id:fw-select-all-RX1")).toBe(false);
    expect(app.accessibility("id:fw-target-boot-only")?.checked).toBe("true");
    expect(sent(app, "consumed").length).toBe(1);
    await app.press("id:fw-refresh");
    expect(sent(app, "consumed").length).toBe(1);
  });

  test("stale offline or ineligible Wi-Fi candidates do not consume initial focus until online and eligible", async () => {
    const app = await launch({
      wifi: true,
      workspace: true,
      wifiOffline: true,
      keepStaleWifiCandidate: true,
      initialTarget: "udp:ESP1:0",
    });
    await app.waitFor("id:fw-target-ESP1");
    expect(app.accessibility("id:fw-target-ESP1")?.checked).toBe("false");
    expect(sent(app, "consumed")).toEqual([]);

    // Online but blocked by policy (e.g. battery < 20% / ineligible) still must not consume focus.
    await app.host.send("wifi", { host: "192.0.2.1", batteryPct: 80, online: true, otaBlocked: true });
    expect(app.accessibility("id:fw-target-ESP1")?.checked).toBe("false");
    expect(sent(app, "consumed")).toEqual([]);

    // Once online and espArduinoOta === "available", Wi-Fi target is selected and consumed once.
    await app.host.send("wifi", { host: "192.0.2.1", batteryPct: 80, online: true, otaBlocked: false });
    expect(app.accessibility("id:fw-target-ESP1")?.checked).toBe("true");
    expect(sent(app, "consumed").length).toBe(1);
  });

  test("opening FirmwareTab with a wiredOnly OpenDFU receiver serial switches to Wired mode and consumes focus even when Manager is disabled", async () => {
    const app = await launch({
      noSlimeNrf: true,
      wifi: true,
      jobs: true,
      workspace: true,
      wiredOnlyReceiver: true,
      height: 360,
    });
    await app.waitFor("id:fw-target-ESP1");
    expect(app.shows("id:fw-wired")).toBe(false);
    expect(sent(app, "consumed")).toEqual([]);

    await app.host.send("initial", "RX-OPEN-DFU");
    await app.waitFor("id:fw-wired");
    expect(sent(app, "consumed").length).toBe(1);

    // Also verify passing initialTargetId="RX-OPEN-DFU" immediately on initial mount.
    const initialApp = await launch({
      noSlimeNrf: true,
      wifi: true,
      jobs: true,
      workspace: true,
      wiredOnlyReceiver: true,
      initialTarget: "RX-OPEN-DFU",
      height: 360,
    });
    await initialApp.waitFor("id:fw-wired");
    expect(sent(initialApp, "consumed").length).toBe(1);
  });

  test("throwing third-party plugin and same-ID SlimeNRF hot-reload during continuous UF2 keep WiredFlashPanel and JobRow state stable across queue transitions", async () => {
    const app = await launch({
      throwingThirdPartyPlugin: true,
      jobs: true,
      failCancelOnce: true,
      wide: true,
    });
    await app.waitFor("id:fw-plugin-error-com.example.broken.ota");
    await app.waitFor("id:fw-cancel-5");

    // Start continuous UF2 batch on Wired tab and create row-local JobRow error state on job 5 while queue is at top.
    await startUf2BatchPick(app);
    await app.press("id:fw-review-confirm");
    await app.waitFor("id:fw-batch-stop");
    await app.press("id:fw-cancel-5");
    expect(app.texts("id:fw-job-5")[0]).toContain("devices-fw-direct");
    expect(sent(app, "stop")).toEqual([]);

    // Hot-replace SlimeNRF Manager with the same ID: continuous UF2 and JobRow error state must survive untouched.
    await app.host.send("hotReloadSlimeNrf");
    expect(app.count("id:fw-wired")).toBe(1);
    expect(app.count("id:fw-queue")).toBe(1);
    expect(app.shows("id:fw-batch-stop")).toBe(true);
    expect(sent(app, "stop")).toEqual([]);
    expect(app.texts("id:fw-job-5")[0]).toContain("devices-fw-direct");

    // Transition queue from active (top) to finished (bottom):
    // single stable fw-queue mount must preserve JobRow 5's row-local error state and keep UF2 running.
    await app.host.send("finishJobs");
    await app.waitFor("id:fw-show-queue");
    expect(app.count("id:fw-queue")).toBe(1);
    expect(app.texts("id:fw-queue")[0]).toContain("firmware-update-queue_title");
    expect(app.texts("id:fw-job-5")[0]).toContain("devices-fw-direct");
    expect(app.shows("id:fw-batch-stop")).toBe(true);
    expect(sent(app, "stop")).toEqual([]);
  });

  test("focusing ESB and Wi-Fi targets below the fold selects and reveals each target into view", async () => {
    const app = await launch({ wifi: true, workspace: true });
    await app.setViewport(860, 320);
    await app.waitFor("id:fw-target-ESP1");
    const beforeWifi = app.layout("id:fw-target-ESP1")!;
    expect(beforeWifi.y + beforeWifi.height).toBeGreaterThan(320);
    await app.host.send("initial", "ESP1");
    expect(app.accessibility("id:fw-target-ESP1")?.checked).toBe("true");
    expect(sent(app, "consumed").length).toBe(1);
    const afterWifi = app.layout("id:fw-target-ESP1")!;
    expect(afterWifi.clipped).toBe(false);
    expect(afterWifi.y).toBeGreaterThanOrEqual(0);
    expect(afterWifi.y + afterWifi.height).toBeLessThanOrEqual(320);

    const beforeEsb = app.layout("id:fw-target-left")!;
    expect(beforeEsb.y < 0 || beforeEsb.y + beforeEsb.height > 320).toBe(true);
    expect(beforeEsb.clipped).toBe(true);
    await app.host.send("initial", "left");
    expect(app.accessibility("id:fw-target-left")?.checked).toBe("true");
    expect(sent(app, "consumed").length).toBe(2);
    const afterEsb = app.layout("id:fw-target-left")!;
    expect(afterEsb.clipped).toBe(false);
    expect(afterEsb.y).toBeGreaterThanOrEqual(0);
    expect(afterEsb.y + afterEsb.height).toBeLessThanOrEqual(320);
  });

  test("live context updates for metadata, topology, and refreshing flow to mounted plugin panels without remounting", async () => {
    const app = await launch({ thirdPartyPlugin: true, sleeping: true, force: true, holdProbe: true });
    await app.waitFor("id:fw-third-party");
    await app.waitFor("id:fw-target-left");
    expect(sent(app, "thirdPartyRender").length).toBe(1);
    expect(app.texts("id:fw-third-party-meta")[0]).toBe("unnamed");
    expect(app.texts("id:fw-third-party-refreshing")[0]).toBe("refreshing:false");

    await app.host.send("metadata", {
      trackers: {
        [paired.persistentId]: { customName: "Right knee" },
        left: { customName: "Renamed Left", firmwareDate: "2026-12-20", buildTime: "09:10", bootloaderVersion: "0.10.0", firmwareSize: 410 * 1024 },
        right: { firmwareVersion: "1.1", firmwareDate: "2025-01-01", firmwareSize: 100 * 1024 },
      },
      dongles: {
        RX1: { customName: "Lab Receiver", firmwareVersion: "1.5" },
      },
    });
    expect(app.texts("id:fw-third-party-meta")[0]).toBe("Lab Receiver");
    expect(app.texts("id:fw-group-RX1")[0]).toContain("Lab Receiver");
    expect(app.texts("id:fw-target-left")[0]).toContain("Renamed Left");

    const beforeTopology = app.texts("id:fw-third-party-topology")[0];
    await app.host.send("awake", true);
    expect(app.texts("id:fw-third-party-topology")[0]).not.toBe(beforeTopology);
    expect(app.texts("id:fw-group-RX1")[0]).toContain("devices-fw-unavailable (1)");

    await app.press("id:fw-refresh-RX1");
    expect(app.texts("id:fw-third-party-refreshing")[0]).toBe("refreshing:true");
    await app.host.send("probeReady");
    expect(app.texts("id:fw-third-party-refreshing")[0]).toBe("refreshing:false");
    expect(sent(app, "thirdPartyRender").length).toBe(1);
  });

  test("full slimenrf-manager index.tsx activation and disposal lifecycle enforces Tier A calls and clean teardown", async () => {
    expect(SLIMENRF_MANIFEST_PLUGIN_ID).toBe("dev.dangovr.dangofbt.slimenrf");
    const app = await launch({ fullExtension: true, uniqueRefs: true, wide: true });
    await app.waitFor("id:fw-target-left");

    const activeState = contributions(app);
    expect(activeState.tier).toBe("official");
    expect(activeState.scopePresent).toBe(true);
    expect(activeState.hasMetadata).toBe(true);
    expect(activeState.i18nCatalogCount).toBe(1);
    expect(activeState.firmwarePanels).toBe(1);
    expect(activeState.devicesTabs).toBe(1);
    expect(activeState.donglePanels).toBeGreaterThanOrEqual(2);
    expect(activeState.trackerPanels).toBeGreaterThanOrEqual(1);
    expect(activeState.receiverMenuActions).toBeGreaterThanOrEqual(4);
    expect(activeState.receiverQuickActions).toBeGreaterThanOrEqual(2);
    expect(activeState.trackerMenuActions).toBeGreaterThanOrEqual(6);

    await app.press("id:fw-target-left");
    await openMoreSources(app);
    await app.press("id:fw-local-single");
    await app.press("id:fw-wireless-review");
    await app.waitFor("id:fw-review-confirm");
    await app.press("id:fw-review-confirm");
    await app.waitFor("id:fw-job-10");
    expect(app.dialogs()).toEqual([]);
    expect(sent(app, "enqueue")).toEqual([[{ candidate: tracker, imageRef: "ref:1" }]]);

    await app.press("id:fw-target-left");
    await app.press("id:fw-target-right");
    await app.press("id:fw-local-single");
    await app.host.send("slimeNrf", false);
    expect(app.shows("id:fw-wireless")).toBe(false);
    expect(app.shows("id:fw-queue")).toBe(true);
    expect(app.dialogs()).toEqual([]);
    expect(sent(app, "discard")).toEqual(["ref:2"]);

    const disposedState = contributions(app);
    expect(disposedState.tier).toBe("community");
    expect(disposedState.scopePresent).toBe(false);
    expect(disposedState.hasMetadata).toBe(false);
    expect(disposedState.i18nCatalogCount).toBe(0);
    expect(disposedState.firmwarePanels).toBe(0);
    expect(disposedState.devicesTabs).toBe(0);
    expect(disposedState.donglePanels).toBe(0);
    expect(disposedState.trackerPanels).toBe(0);
    expect(disposedState.receiverMenuActions).toBe(0);
    expect(disposedState.receiverQuickActions).toBe(0);
    expect(disposedState.trackerMenuActions).toBe(0);
    expect(disposedState.quickCommands).toBe(0);

    await app.host.send("slimeNrf", true);
    await app.waitFor("id:fw-target-left");
    const restoredState = contributions(app);
    expect(restoredState.tier).toBe("official");
    expect(restoredState.hasMetadata).toBe(true);
    expect(restoredState.i18nCatalogCount).toBe(1);
    expect(restoredState.firmwarePanels).toBe(1);
    expect(restoredState.devicesTabs).toBe(1);
    expect(app.accessibility("id:fw-target-right")?.checked).toBe("false");
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 0 0");
  });

  test("wired Step 2 remembers pre-DFU tracker target for ProMicro UF2 and requires explicit variant choice without memory", async () => {
    const proMicroVolume: FirmwareCandidateSnapshot = {
      ...volume,
      boardId: "nRF52840-SlimeNRFTracker-ProMicro",
    };

    // Case 1: Directly plugged ProMicro UF2 without pre-DFU memory requires explicit variant selection.
    const direct = await launch({ noUsb: true });
    await openWired(direct);
    await direct.host.send("volume", proMicroVolume);
    await direct.host.send("attach", "uf2");
    await direct.clock!.runFor(610);
    await direct.waitFor("id:fw-wired-variant-list");
    expect(direct.enabled("id:fw-wired-online-match")).toBe(false);
    await direct.press("Tracker · StackedSmol SPI");
    expect(direct.enabled("id:fw-wired-online-match")).toBe(true);

    // Case 2: Entering DFU from Step 1 records exact board target and auto-matches ProMicro UF2 after reboot.
    const remembered = await launch({ noUsb: true, usbTracker: true });
    await openWired(remembered);
    remembered.onDialog(() => "devices-fw-usb-reboot");
    await remembered.press("id:fw-dfu-enter-usb-left");
    await remembered.waitFor("id:fw-wired-waiting");
    await remembered.host.send("volume", proMicroVolume);
    await remembered.host.send("attach", "uf2");
    await remembered.clock!.runFor(610);
    await remembered.waitFor("id:fw-wired-online-match");
    expect(remembered.shows("id:fw-wired-variant-list")).toBe(false);
    expect(remembered.enabled("id:fw-wired-online-match")).toBe(true);
    expect(remembered.texts("id:fw-wired-step2")[0]).toContain("devices-fw-wired-pre-dfu-matched USB Left foot");

    // Confirming the flash clears preDfuMemory so a second ProMicro drive requires explicit selection.
    await remembered.press("id:fw-wired-online-match");
    await remembered.waitFor("id:fw-review-confirm");
    await remembered.press("id:fw-review-confirm");
    await remembered.waitFor("id:fw-wired-variant-list");
    expect(remembered.enabled("id:fw-wired-online-match")).toBe(false);
  });

  test("Wi-Fi udp:<id>:0 initialTargetId switches back from Wired to Wireless and selects the Wi-Fi tracker", async () => {
    const app = await launch({ wifi: true, workspace: true });
    await app.waitFor("id:fw-target-ESP1");
    await openWired(app);
    expect(app.shows("id:fw-wired")).toBe(true);
    await app.host.send("initial", "udp:ESP1:0");
    await app.waitFor("id:fw-target-ESP1");
    expect(app.accessibility("id:fw-target-ESP1")?.checked).toBe("true");
  });

  test("wireless auto-match prefers standard receiver firmware over DataCollect_CDC without ambiguity", async () => {
    const app = await launch({ withDataCollect: true });
    await app.waitFor("id:fw-target-RX1");
    await app.press("id:fw-target-RX1");
    await app.waitFor("id:fw-auto-download");
    await app.press("id:fw-auto-download");
    expect(sent(app, "download")).toEqual(["dongle.uf2"]);
    expect(app.shows("id:fw-wireless-warnings")).toBe(false);
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 1 1");
    expect(app.enabled("id:fw-wireless-review")).toBe(true);
  });

  test("genuinely ambiguous remote firmware variants surface an inline chooser without opening advanced options", async () => {
    const app = await launch({ ambiguousRemote: true });
    await app.waitFor("id:fw-target-left");
    await app.press("id:fw-target-left");
    await app.waitFor("id:fw-ambiguous-left");
    expect(app.shows("id:fw-auto-download")).toBe(false);
    expect(app.shows(`id:fw-choose-remote-${image}`)).toBe(true);
    expect(app.shows("id:fw-choose-remote-SlimeNRF_ProMicro_StackedSmol_Tracker_SPI_Alt.uf2")).toBe(true);
    await app.press(`id:fw-choose-remote-${image}`);
    expect(sent(app, "download")).toEqual([image]);
    expect(app.shows("id:fw-ambiguous-left")).toBe(false);
    expect(app.texts("id:fw-ready")[0]).toContain("devices-fw-ready 1 1");
    expect(app.enabled("id:fw-wireless-review")).toBe(true);
  });

  test("online device list stays stable while an ESB OTA job is active on that receiver", async () => {
    const app = await launch({ jobs: true, force: true });
    await app.waitFor("id:fw-target-left");
    expect(app.shows("id:fw-target-RX1")).toBe(true);
    // Simulate transient tracker and receiver drops while job 5 is actively transferring on RX1.
    await app.host.send("leftOnline", false);
    await app.host.send("receiverOnline", false);
    expect(app.shows("id:fw-group-RX1")).toBe(true);
    expect(app.shows("id:fw-target-RX1")).toBe(true);
    expect(app.shows("id:fw-target-left")).toBe(true);
    // Once active jobs finish, receiver list reflects live state again.
    await app.press("id:fw-cancel-5");
    await app.waitUntil(() => !app.shows("id:fw-target-RX1"));
    await app.host.send("receiverOnline", true);
    await app.host.send("leftOnline", true);
    await app.waitFor("id:fw-target-RX1");
  });

  test("rechecking an unconfirmed receiver shows offline, same-build, and generic feedback and allows dismissing", async () => {
    const offlineApp = await launch({ reconnect: true, keepUnconfirmed: true });
    await offlineApp.waitFor("id:fw-reconcile-1");
    await offlineApp.press("id:fw-reconcile-1");
    await offlineApp.waitFor("id:fw-reconcile-feedback-1");
    expect(offlineApp.texts("id:fw-reconcile-feedback-1")[0]).toContain("devices-fw-reconcile-offline");
    expect(offlineApp.shows("id:fw-reconcile-dismiss-1")).toBe(false);

    const sameBuildApp = await launch({ jobs: true, keepUnconfirmed: true, sameBuildReceiver: true });
    await sameBuildApp.waitFor("id:fw-reconcile-1");
    await sameBuildApp.press("id:fw-reconcile-1");
    await sameBuildApp.waitFor("id:fw-reconcile-feedback-1");
    expect(sameBuildApp.texts("id:fw-reconcile-feedback-1")[0]).toContain("devices-fw-reconcile-same-build");
    expect(sameBuildApp.texts("id:fw-reconcile-feedback-1")[0]).toContain("0.6.9");
    await sameBuildApp.waitFor("id:fw-reconcile-dismiss-1");
    await sameBuildApp.press("id:fw-reconcile-dismiss-1");
    await sameBuildApp.waitUntil(() => !sameBuildApp.shows("id:fw-job-1"));

    const genericApp = await launch({ jobs: true, keepUnconfirmed: true });
    await genericApp.waitFor("id:fw-reconcile-1");
    await genericApp.press("id:fw-reconcile-1");
    await genericApp.waitFor("id:fw-reconcile-feedback-1");
    expect(genericApp.texts("id:fw-reconcile-feedback-1")[0]).toContain("devices-fw-reconcile-unconfirmed");
    await genericApp.waitFor("id:fw-reconcile-dismiss-1");
    await genericApp.press("id:fw-reconcile-dismiss-1");
    await genericApp.waitUntil(() => !genericApp.shows("id:fw-job-1"));
  });
}
