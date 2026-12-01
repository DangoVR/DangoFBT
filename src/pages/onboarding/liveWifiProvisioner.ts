import type { EngineStore } from "../../store";
import type {
  WifiPortInfo,
  WifiPortProgress,
  WifiProvisioner,
  WifiProvisioningPhase,
  WifiScanNetwork,
  WifiScanResult,
  WifiScanStatus,
} from "./WifiProvisioningStep";

export interface ProvisioningAdapter {
  store: Pick<EngineStore, "trackersByKey">;
  serialPoll(): unknown;
  serialStart(port: string, baud: 115200): unknown;
  serialSetWifi(port: string, ssid: string, password: string): void;
  serialSendCommand?(port: string, command: string): void;
  serialClear?(): void;
  serialStop(): void;
  allowWifiDiscovery(macOrAny: string | null, durationSecs: number): void;
}

interface SerialPortSnapshot {
  readonly id: string;
  readonly label?: string;
  readonly commands: readonly string[];
}

interface SerialLineSnapshot {
  readonly id?: string;
  readonly text: string;
}

interface SerialWifiScanSnapshot {
  readonly status: "idle" | "scanning" | "results" | "failed";
  readonly networks: readonly WifiScanNetwork[];
}

interface SerialSnapshot {
  readonly ports: readonly SerialPortSnapshot[];
  readonly lines: readonly SerialLineSnapshot[];
  readonly wifiScan?: SerialWifiScanSnapshot;
}

function normalizeMac(value: string): string {
  return value.trim().replace(/-/g, ":").toUpperCase();
}

function extractMac(line: string): string | null {
  const tagged = line.match(/\bMAC\s*[:=]?\s*([0-9a-f]{2}(?:[:-][0-9a-f]{2}){5})\b/i);
  if (tagged?.[1]) return normalizeMac(tagged[1]);
  return null;
}

function activeUdpDevices(store: ProvisioningAdapter["store"]): Map<string, number> {
  const active = new Map<string, number>();
  for (const { identity, status, rowRevision } of store.trackersByKey().values()) {
    if (
      identity.kind === "Persistent"
      && identity.hardwareId.kind === "Udp"
      && (status.kind === "Occluded" || (status.kind === "Active" && status.status !== "TimedOut"))
    ) {
      const key = normalizeMac(identity.hardwareId.deviceMacOrHost);
      const prev = active.get(key) ?? -1;
      if (rowRevision > prev) active.set(key, rowRevision);
    }
  }
  return active;
}

function waitForPoll(delayMs: number, signal: AbortSignal): Promise<void> {
  signal.throwIfAborted();
  return new Promise((resolve, reject) => {
    const abort = () => { clearTimeout(timer); reject(signal.reason); };
    const timer = setTimeout(() => { signal.removeEventListener("abort", abort); resolve(); }, Math.max(0, delayMs));
    signal.addEventListener("abort", abort, { once: true });
  });
}

const WIFI_CREDS_ACK = /new\s+wi-?fi\s+credentials\s+set/i;
const WIFI_FAILED = /\b(?:wifi_failed|can't\s+connect\s+from\s+any\s+credentials)\b/i;
const WIFI_ONLINE = /\b(?:wifi_connected|wi-?fi\s+connected|connected(?:\s+successfully)?\s+to\s+(?:wi-?fi|ssid|network)|got\s+(?:an?\s+)?ip|(?:looking|searching)\s+for\s+(?:the\s+)?server)\b/i;

function listEspPortsFrom(adapter: ProvisioningAdapter): readonly WifiPortInfo[] {
  const snapshot = adapter.serialPoll() as SerialSnapshot;
  return snapshot.ports
    .filter((port) => port.commands.includes("wifi-scan"))
    .map((port) => ({ id: port.id, label: port.label ?? port.id }));
}

function linesSince(lines: readonly SerialLineSnapshot[], watermark: number): readonly SerialLineSnapshot[] {
  return watermark > 0 && watermark <= lines.length ? lines.slice(watermark) : lines;
}

/** Provisions an ESP console with MAC-matched fresh reconnection, credential ack, and [WSCAN] network discovery. */
export function createLiveWifiProvisioner(adapter: ProvisioningAdapter): WifiProvisioner {
  const provision: WifiProvisioner = async (credentials, session) => {
    const { signal, report, portId, reportPort } = session;
    // Release synchronously on navigation, before a Settings console can acquire the same native session.
    let released = false;
    const release = () => {
      if (!released) {
        released = true;
        adapter.serialStop();
      }
    };
    signal.addEventListener("abort", release, { once: true });

    let activePortId = portId ?? "";
    let activePortLabel: string | undefined;
    let obtainedMac: string | undefined;

    const emitPort = (
      status: WifiPortProgress["status"],
      phase?: WifiProvisioningPhase,
      error?: WifiPortProgress["error"],
    ) => {
      if (!activePortId || !reportPort) return;
      reportPort({
        port: activePortId,
        label: activePortLabel,
        mac: obtainedMac,
        phase,
        status,
        error,
      });
    };

    const enter = (phase: WifiProvisioningPhase) => {
      signal.throwIfAborted();
      report(phase);
      emitPort("pending", phase);
      signal.throwIfAborted();
    };

    try {
      enter("serial_init");
      const espPorts = (adapter.serialPoll() as SerialSnapshot).ports.filter((port) => port.commands.includes("wifi-scan"));
      const esp = portId ? espPorts.find((port) => port.id === portId) : espPorts[0];
      if (!esp) throw { code: "no_serial_device_found" };
      activePortId = esp.id;
      activePortLabel = esp.label ?? esp.id;
      emitPort("pending", "serial_init");

      enter("obtaining_mac_address");
      adapter.serialStart(esp.id, 115200);
      signal.throwIfAborted();

      let targetMac: string | null = null;
      if (adapter.serialSendCommand) {
        adapter.serialClear?.();
        adapter.serialSendCommand(esp.id, "get-info");
        const macDeadline = performance.now() + 5_000;
        while (performance.now() < macDeadline) {
          signal.throwIfAborted();
          const snap = adapter.serialPoll() as SerialSnapshot;
          for (const line of snap.lines) {
            const mac = extractMac(line.text);
            if (mac) {
              targetMac = mac;
              break;
            }
          }
          if (targetMac) break;
          await waitForPoll(Math.min(150, macDeadline - performance.now()), signal);
        }
        if (targetMac) {
          obtainedMac = targetMac;
          emitPort("pending", "obtaining_mac_address");
        }
      }

      const baselineActive = activeUdpDevices(adapter.store);
      const targetBaselineRevision = targetMac ? baselineActive.get(targetMac) : undefined;
      let sawTargetOffline = targetBaselineRevision === undefined;

      adapter.allowWifiDiscovery(targetMac, 5);
      let renewAt = performance.now() + 4000;

      enter("provisioning");
      const preWifiLines = adapter.serialSendCommand ? (adapter.serialPoll() as SerialSnapshot).lines.length : 0;
      adapter.serialSetWifi(esp.id, credentials.ssid, credentials.password);

      // When command-level serial interaction is available, wait for credential acknowledgement before connecting.
      let credsAcked = !adapter.serialSendCommand;
      if (!credsAcked) {
        const ackDeadline = performance.now() + 5_000;
        while (performance.now() < ackDeadline) {
          signal.throwIfAborted();
          const fresh = linesSince((adapter.serialPoll() as SerialSnapshot).lines, preWifiLines);
          if (fresh.some((line) => WIFI_CREDS_ACK.test(line.text) || WIFI_ONLINE.test(line.text))) {
            credsAcked = true;
            break;
          }
          if (fresh.some((line) => WIFI_FAILED.test(line.text))) {
            throw { code: "connection_error" };
          }
          await waitForPoll(Math.min(150, ackDeadline - performance.now()), signal);
        }
        if (!credsAcked) throw { code: "connection_error" };
      }

      enter("connecting");
      const deadline = performance.now() + 25_000;
      let searching = false;
      for (;;) {
        signal.throwIfAborted();
        const now = performance.now();
        if (now >= deadline) throw { code: "could_not_find_server" };

        const currentActive = activeUdpDevices(adapter.store);
        if (targetMac) {
          const rev = currentActive.get(targetMac);
          if (rev === undefined) {
            sawTargetOffline = true;
          } else if (
            sawTargetOffline
            || (searching && targetBaselineRevision !== undefined && rev > targetBaselineRevision)
          ) {
            if (!searching) enter("looking_for_server");
            emitPort("done", "looking_for_server");
            return;
          }
        } else {
          for (const id of currentActive.keys()) {
            if (!baselineActive.has(id)) {
              if (!searching) enter("looking_for_server");
              emitPort("done", "looking_for_server");
              return;
            }
          }
        }

        if (now >= renewAt) {
          adapter.allowWifiDiscovery(targetMac, 5);
          renewAt = now + 4000;
          signal.throwIfAborted();
        }

        const fresh = linesSince((adapter.serialPoll() as SerialSnapshot).lines, preWifiLines);
        if (fresh.some((line) => WIFI_FAILED.test(line.text))) {
          throw { code: "connection_error" };
        }
        if (!searching && fresh.some((line) => WIFI_ONLINE.test(line.text))) {
          searching = true;
          enter("looking_for_server");
        }
        await waitForPoll(Math.min(250, deadline - performance.now()), signal);
      }
    } catch (error) {
      if (!signal.aborted) {
        const code = typeof error === "object" && error !== null && "code" in error
          ? (error.code as WifiPortProgress["error"])
          : null;
        emitPort("error", undefined, code);
      }
      throw error;
    } finally {
      signal.removeEventListener("abort", release);
      release();
    }
  };

  provision.listEspPorts = () => listEspPortsFrom(adapter);

  provision.scanNetworks = async ({ signal, portId, onStatus }): Promise<WifiScanResult> => {
    let released = false;
    const release = () => {
      if (!released) {
        released = true;
        adapter.serialStop();
      }
    };
    signal.addEventListener("abort", release, { once: true });
    const notify = (status: WifiScanStatus) => {
      if (!signal.aborted) onStatus?.(status);
    };

    try {
      const espPorts = listEspPortsFrom(adapter);
      const esp = portId ? espPorts.find((port) => port.id === portId) : espPorts[0];
      if (!esp) {
        notify("no_serial_device_found");
        return { status: "no_serial_device_found", networks: [] };
      }
      if (!adapter.serialSendCommand) {
        notify("unsupported");
        return { status: "unsupported", networks: [], port: esp.id };
      }

      notify("scanning");
      adapter.serialStart(esp.id, 115200);
      signal.throwIfAborted();
      adapter.serialClear?.();
      adapter.serialSendCommand(esp.id, "wifi-scan");

      const ackDeadline = performance.now() + 3_000;
      const resultDeadline = performance.now() + 15_000;
      let sawWscan = false;

      for (;;) {
        signal.throwIfAborted();
        const now = performance.now();
        const snap = adapter.serialPoll() as SerialSnapshot;
        if (snap.lines.some((line) => line.text.includes("[WSCAN]"))) {
          sawWscan = true;
        }
        if (snap.wifiScan?.status === "results") {
          notify("results");
          return { status: "results", networks: snap.wifiScan.networks, port: esp.id };
        }
        if (snap.wifiScan?.status === "failed") {
          notify("failed");
          return { status: "failed", networks: [], port: esp.id };
        }
        if (!sawWscan && now >= ackDeadline) {
          const status: WifiScanStatus = snap.lines.length === 0 ? "no_serial_log" : "unsupported";
          notify(status);
          return { status, networks: [], port: esp.id };
        }
        if (now >= resultDeadline) {
          notify("failed");
          return { status: "failed", networks: [], port: esp.id };
        }
        await waitForPoll(Math.min(200, resultDeadline - now), signal);
      }
    } finally {
      signal.removeEventListener("abort", release);
      release();
    }
  };

  return provision;
}
