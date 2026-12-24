import { expect, test } from "nsh/test";
import { trackerKeyId, type EngineCommand, type TrackerKeyId, type TrackerSummary } from "../store/types";
import { createLiveMountingAdapter } from "./calibration/liveMounting";
import { createLiveWifiProvisioner } from "./onboarding/liveWifiProvisioner";

function udpRow(slot: number, address: string, status: TrackerSummary["status"]): TrackerSummary {
  return {
    key: { slot, generation: 1 }, rowRevision: 1, tps: 0, status,
    identity: { kind: "Persistent", hardwareId: { kind: "Udp", deviceMacOrHost: address, sensorIndex: 0 } },
  };
}

test("mounting uses the selected persistent ID, captured epoch and signed Y-axis quaternion", async () => {
  let row = udpRow(6, "sensor", { kind: "Active", status: "Ok" });
  const commands: Extract<EngineCommand, { kind: "SetManualMounting" }>[] = [];
  let saved: number[] | null = null;
  const mounting = createLiveMountingAdapter({
    store: { tracker: () => row },
    getDeviceMetadata: () => ({ trackers: { "udp:sensor:0": { mountingOrientation: saved } } }),
    dispatchCommand: async (command) => { commands.push(command); },
  });
  expect(mounting.mountingYawDeg(row.key)).toBeNull();
  for (const yaw of [0, 90, -90, 135, -37.25]) {
    const fixed = yaw > 0;
    await mounting.onSetMountingYaw({ tracker: row.key, epoch: 7, yawDeg: yaw, fixed });
    const command = commands[commands.length - 1]!;
    const halfYaw = yaw * Math.PI / 360;
    expect(command).toEqual({
      kind: "SetManualMounting", tracker: row.key, epoch: 7, fixed,
      rotationXyzw: [0, Math.sin(halfYaw), 0, Math.cos(halfYaw)],
    });
    // q and -q describe the same orientation, including after native f32 storage.
    saved = command.rotationXyzw.map((n) => Math.fround(-n));
    const actual = mounting.mountingYawDeg(row.key);
    expect(actual).not.toBeNull();
    expect(Math.abs(actual! - yaw)).toBeLessThan(0.00001);
  }
  row = { ...row, mountingYawDeg: 0 };
  expect(mounting.mountingYawDeg(row.key)).toBe(0);
  await expect(mounting.onSetMountingYaw({ tracker: row.key, epoch: null, yawDeg: 0, fixed: true })).rejects.toThrow();
  expect(commands).toHaveLength(5);
});

test("mounting shows case bearings but stores sensor alignment for an inverted tracker", async () => {
  const sensor = udpRow(6, "sensor", { kind: "Active", status: "Ok" });
  let row: TrackerSummary = { ...sensor, mountingYawDeg: 173.375, mountingYawOffsetDeg: -179 };
  const commands: Extract<EngineCommand, { kind: "SetManualMounting" }>[] = [];
  const adapter = createLiveMountingAdapter({
    store: { tracker: () => row },
    getDeviceMetadata: () => ({ trackers: { "udp:sensor:0": { mountingOrientation: commands[0]?.rotationXyzw } } }),
    dispatchCommand: async (command) => { commands.push(command); },
  });
  expect(adapter.mountingYawDeg(row.key)).toBe(173.375);
  await adapter.onSetMountingYaw({ tracker: row.key, epoch: 7, fixed: true, yawDeg: 173.375 });
  const alignment = -7.625 * Math.PI / 360;
  expect(commands[0]?.rotationXyzw).toEqual([0, Math.sin(alignment), 0, Math.cos(alignment)]);
  row = { ...row, mountingYawDeg: null };
  expect(adapter.mountingYawDeg(row.key)).toBe(173.375);
  await adapter.onSetMountingYaw({ tracker: row.key, epoch: 7, fixed: true, yawDeg: -90 });
  const right = 89 * Math.PI / 360;
  expect(commands[1]?.rotationXyzw).toEqual([0, Math.sin(right), 0, Math.cos(right)]);
});

const nrf = { id: "nrf", commands: ["get-info", "reboot"] };
const esp = { id: "esp", commands: ["get-info", "wifi-scan"] };
const credentials = { ssid: "tracker-test", password: "" };

function serialFixture(ports: readonly typeof esp[]) {
  const calls: string[] = [];
  const rows = new Map<TrackerKeyId, TrackerSummary>();
  const adapter = {
    store: { trackersByKey: () => rows },
    serialPoll: () => { calls.push("poll"); return { ports, lines: [] as { text: string }[] }; },
    serialStart: (port: string, baud: number) => { calls.push(`open ${port} ${baud}`); },
    serialSetWifi: (port: string, ssid: string, password: string) => {
      expect([ssid, password]).toEqual([credentials.ssid, credentials.password]);
      calls.push(`wifi ${port}`);
    },
    allowWifiDiscovery: (mac: string | null, seconds: number) => { calls.push(`allow ${mac} ${seconds}`); },
    serialStop: () => { calls.push("stop"); },
  };
  return { calls, rows, adapter };
}

test("an nRF-only scan never opens a console or sends credentials", async () => {
  const { calls, adapter } = serialFixture([nrf]);
  const phases: string[] = [];
  await expect(createLiveWifiProvisioner(adapter)(credentials, {
    signal: new AbortController().signal, report: (phase) => phases.push(phase),
  })).rejects.toMatchObject({ code: "no_serial_device_found" });
  expect(calls).toEqual(["poll", "stop"]);
  expect(phases).toEqual(["serial_init"]);
});

test("ESP serial progress and already-online UDP devices alone cannot complete provisioning", async () => {
  const { adapter, rows, calls } = serialFixture([nrf, esp]);
  const old = udpRow(0, "already-on-wifi", { kind: "Active", status: "Ok" });
  const reconnecting = udpRow(1, "new-device", { kind: "Active", status: "TimedOut" });
  rows.set(trackerKeyId(old.key), old);
  rows.set(trackerKeyId(reconnecting.key), reconnecting);
  let reads = 0;
  adapter.store.trackersByKey = () => {
    if (++reads === 3) rows.set(trackerKeyId(reconnecting.key), { ...reconnecting, status: { kind: "Active", status: "Ok" } });
    return rows;
  };
  adapter.serialPoll = () => {
    calls.push("poll");
    return { ports: [nrf, esp], lines: [{ text: "[WiFiHandler] Connected successfully to SSID" }] };
  };
  const phases: string[] = [];
  await createLiveWifiProvisioner(adapter)(credentials, {
    signal: new AbortController().signal, report: (phase) => phases.push(phase),
  });
  expect(calls).toEqual(["poll", "open esp 115200", "allow null 5", "wifi esp", "poll", "stop"]);
  expect(phases).toEqual(["serial_init", "obtaining_mac_address", "provisioning", "connecting", "looking_for_server"]);
  expect(reads).toBe(3);
}, 2000);

test("cancelling before credentials or during server discovery releases the ESP session", async () => {
  for (const phaseToAbort of ["provisioning", "looking_for_server"]) {
    const { adapter, calls } = serialFixture([esp]);
    const controller = new AbortController();
    adapter.serialPoll = () => ({ ports: [esp], lines: [{ text: "Looking for server" }] });
    const request = createLiveWifiProvisioner(adapter)(credentials, {
      signal: controller.signal,
      report(phase) {
        if (phase !== phaseToAbort) return;
        if (phase === "provisioning") controller.abort(new Error("left page"));
        else setTimeout(() => controller.abort(new Error("left page")), 0);
      },
    });
    await expect(request).rejects.toThrow("left page");
    const write = phaseToAbort === "provisioning" ? [] : ["wifi esp"];
    expect(calls).toEqual(["open esp 115200", "allow null 5", ...write, "stop"]);
  }
}, 2000);

test("reprovisioning an already-online tracker waits for credential ack and fresh MAC-matched reconnect", async () => {
  const { adapter, rows, calls } = serialFixture([esp]);
  const targetMac = "AA:BB:CC:DD:EE:FF";
  const target = udpRow(0, targetMac, { kind: "Active", status: "Ok" });
  const bystander = udpRow(1, "11:22:33:44:55:66", { kind: "Active", status: "TimedOut" });
  rows.set(trackerKeyId(target.key), target);
  rows.set(trackerKeyId(bystander.key), bystander);

  const lines: { text: string }[] = [];
  let pollCount = 0;
  const fullAdapter = {
    ...adapter,
    serialClear: () => { lines.length = 0; calls.push("clear"); },
    serialSendCommand: (port: string, command: string) => {
      calls.push(`cmd ${port} ${command}`);
      if (command === "get-info") lines.push({ text: `[INFO] MAC: ${targetMac}` });
    },
    serialSetWifi: (port: string, ssid: string, password: string) => {
      adapter.serialSetWifi(port, ssid, password);
      lines.push({ text: "New WiFi credentials set" });
      lines.push({ text: "Looking for the server" });
    },
    serialPoll: () => {
      pollCount++;
      // Bystander comes online first, which must NOT satisfy targetMac's provisioning.
      if (pollCount === 4) {
        rows.set(trackerKeyId(bystander.key), { ...bystander, status: { kind: "Active", status: "Ok" } });
      }
      // Target tracker then reconnects with a fresh rowRevision.
      if (pollCount === 5) {
        rows.set(trackerKeyId(target.key), { ...target, rowRevision: 2, status: { kind: "Active", status: "Ok" } });
      }
      return { ports: [esp], lines: [...lines] };
    },
  };

  const portUpdates: string[] = [];
  const provisioner = createLiveWifiProvisioner(fullAdapter);
  await provisioner(credentials, {
    signal: new AbortController().signal,
    portId: esp.id,
    report: () => {},
    reportPort: (p) => portUpdates.push(`${p.port}:${p.mac ?? ""}:${p.status}:${p.phase ?? ""}`),
  });
  expect(calls).toContain(`cmd ${esp.id} get-info`);
  expect(calls).toContain(`allow ${targetMac} 5`);
  expect(portUpdates.some((u) => u.includes(`${esp.id}:${targetMac}:done:looking_for_server`))).toBe(true);
}, 2000);

test("scanNetworks streams structured [WSCAN] results from serialPoll", async () => {
  const { adapter, calls } = serialFixture([esp]);
  const networks = [{ ssid: "SlimeNet-2.4G", rssi: -48, authMode: "WPA2_PSK" }];
  const fullAdapter = {
    ...adapter,
    serialClear: () => { calls.push("clear"); },
    serialSendCommand: (port: string, command: string) => { calls.push(`cmd ${port} ${command}`); },
    serialPoll: () => ({
      ports: [esp],
      lines: [{ text: "[WSCAN] Found 1 networks:" }],
      wifiScan: { status: "results" as const, networks },
    }),
  };
  const provisioner = createLiveWifiProvisioner(fullAdapter);
  const result = await provisioner.scanNetworks!({ signal: new AbortController().signal });
  expect(result).toEqual({ status: "results", networks, port: esp.id });
  expect(calls).toEqual(["open esp 115200", "clear", "cmd esp wifi-scan", "stop"]);
}, 2000);

const fastProvisionOptions = {
  probeTimeoutMs: 60,
  multiPortProbeTimeoutMs: 40,
  probeRetryMs: 20,
  ackTimeoutMs: 60,
  scanAckTimeoutMs: 40,
  scanResultTimeoutMs: 120,
  connectTimeoutMs: 500,
  pollIntervalMs: 5,
} as const;

test("auto provisioning falls back past occupied and silent CH340 ports without leaking credentials", async () => {
  const occupied = { id: "COM3", label: "COM3 — CH340 (occupied)", commands: ["get-info", "wifi-scan"] };
  const silent = { id: "COM4", label: "COM4 — CH340 (non-tracker)", commands: ["get-info", "wifi-scan"] };
  const tracker = { id: "COM5", label: "COM5 — CH340 (tracker)", commands: ["get-info", "wifi-scan"] };
  const targetMac = "AA:BB:CC:DD:EE:05";
  const rows = new Map<TrackerKeyId, TrackerSummary>();
  const calls: string[] = [];
  let openedPort: string | null = null;
  let lines: { text: string; kind?: "device" | "command" | "system" }[] = [];

  const provisioner = createLiveWifiProvisioner({
    store: { trackersByKey: () => rows },
    serialPoll: () => ({ ports: [occupied, silent, tracker], lines: [...lines] }),
    serialStart: (port: string, baud: number) => {
      calls.push(`open ${port} ${baud}`);
      if (port === occupied.id) throw new Error("cannot open COM3: access denied");
      openedPort = port;
      lines = [];
    },
    serialClear: () => { lines = []; },
    serialSendCommand: (port: string, command: string) => {
      calls.push(`cmd ${port} ${command}`);
      // Mirror Rust SerialConsoleManager echoing sent commands into the console ring.
      lines.push({ text: `> ${command === "get-info" ? "GET INFO" : "GET WIFISCAN"}` });
      if (port === tracker.id && command === "get-info") {
        lines.push({ text: `[INFO] MAC: ${targetMac}` });
      }
    },
    serialSetWifi: (port: string, ssid: string, password: string) => {
      expect([ssid, password]).toEqual([credentials.ssid, credentials.password]);
      calls.push(`wifi ${port}`);
      lines.push({ text: "New WiFi credentials set" });
      lines.push({ text: "Looking for the server" });
      const row = udpRow(0, targetMac, { kind: "Active", status: "Ok" });
      rows.set(trackerKeyId(row.key), row);
    },
    allowWifiDiscovery: (mac: string | null, seconds: number) => { calls.push(`allow ${mac} ${seconds}`); },
    serialStop: () => {
      openedPort = null;
      calls.push("stop");
    },
  }, fastProvisionOptions);

  const portUpdates: string[] = [];
  await provisioner(credentials, {
    signal: new AbortController().signal,
    report: () => {},
    reportPort: (p) => portUpdates.push(`${p.port}:${p.mac ?? ""}:${p.status}`),
  });

  expect(openedPort).toBeNull();
  expect(calls).toContain("open COM3 115200");
  expect(calls).toContain("open COM4 115200");
  expect(calls).toContain("open COM5 115200");
  expect(calls.filter((c) => c.startsWith("wifi "))).toEqual(["wifi COM5"]);
  expect(portUpdates.some((u) => u === `COM5:${targetMac}:done`)).toBe(true);
}, 2000);

test("silent CH340 port echoing only > GET INFO fails with no_serial_log and never sends credentials", async () => {
  const silent = { id: "COM4", commands: ["get-info", "wifi-scan"] };
  const calls: string[] = [];
  let lines: { text: string; kind?: "device" | "command" | "system" }[] = [];

  const provisioner = createLiveWifiProvisioner({
    store: { trackersByKey: () => new Map() },
    serialPoll: () => ({ ports: [silent], lines: [...lines] }),
    serialStart: (port: string) => { calls.push(`open ${port}`); lines = [{ text: "Connected to COM4 (115200 baud)", kind: "system" }]; },
    serialClear: () => { lines = []; },
    serialSendCommand: (port: string, command: string) => {
      calls.push(`cmd ${port} ${command}`);
      lines.push({ text: "> GET INFO" });
    },
    serialSetWifi: (port: string) => { calls.push(`wifi ${port}`); },
    allowWifiDiscovery: () => {},
    serialStop: () => { calls.push("stop"); },
  }, fastProvisionOptions);

  await expect(provisioner(credentials, {
    signal: new AbortController().signal,
    report: () => {},
  })).rejects.toMatchObject({ code: "no_serial_log" });
  expect(calls.filter((c) => c.startsWith("wifi "))).toEqual([]);
}, 2000);

test("scanNetworks falls back past occupied/silent CH340 ports and distinguishes echoed commands from device logs", async () => {
  const occupied = { id: "COM3", commands: ["get-info", "wifi-scan"] };
  const silent = { id: "COM4", commands: ["get-info", "wifi-scan"] };
  const tracker = { id: "COM5", commands: ["get-info", "wifi-scan"] };
  const networks = [{ ssid: "SlimeNet-2.4G", rssi: -52, authMode: "WPA2_PSK" }];

  // 1. Auto scan skips occupied COM3 and silent COM4 (which only has echoed `> GET WIFISCAN`) and succeeds on COM5.
  let currentPort: string | null = null;
  let lines: { text: string; kind?: "device" | "command" | "system" }[] = [];
  const multiProvisioner = createLiveWifiProvisioner({
    store: { trackersByKey: () => new Map() },
    serialPoll: () => ({
      ports: [occupied, silent, tracker],
      lines: [...lines],
      wifiScan: currentPort === tracker.id
        ? { status: "results" as const, networks }
        : { status: "scanning" as const, networks: [] },
    }),
    serialStart: (port: string) => {
      if (port === occupied.id) throw new Error("busy");
      currentPort = port;
      lines = [];
    },
    serialClear: () => { lines = []; },
    serialSendCommand: (port: string, command: string) => {
      lines.push({ text: "> GET WIFISCAN" });
      if (port === tracker.id && command === "wifi-scan") {
        lines.push({ text: "[WSCAN] Found 1 networks:" });
      }
    },
    serialSetWifi: () => {},
    allowWifiDiscovery: () => {},
    serialStop: () => { currentPort = null; },
  }, fastProvisionOptions);

  const autoResult = await multiProvisioner.scanNetworks!({ signal: new AbortController().signal });
  expect(autoResult).toEqual({ status: "results", networks, port: "COM5" });

  // 2. Pinning silent COM4 explicitly reports no_serial_log (not unsupported) despite echoed `> GET WIFISCAN`.
  const pinnedResult = await multiProvisioner.scanNetworks!({
    signal: new AbortController().signal,
    portId: "COM4",
  });
  expect(pinnedResult).toEqual({ status: "no_serial_log", networks: [], port: "COM4" });
}, 2000);
