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
  onSerialToolSuspend?(): void;
  onSerialToolResume?(): void;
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
  readonly kind?: "device" | "command" | "system";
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

export interface WifiProvisionerOptions {
  readonly probeTimeoutMs?: number;
  readonly multiPortProbeTimeoutMs?: number;
  readonly probeRetryMs?: number;
  readonly ackTimeoutMs?: number;
  readonly scanAckTimeoutMs?: number;
  readonly scanResultTimeoutMs?: number;
  readonly connectTimeoutMs?: number;
  readonly pollIntervalMs?: number;
}

const WIFI_CREDS_ACK = /new\s+wi-?fi\s+credentials\s+set/i;
const WIFI_FAILED = /\b(?:wifi_failed|can't\s+connect\s+from\s+any\s+credentials)\b/i;
const WIFI_ONLINE = /\b(?:wifi_connected|wi-?fi\s+connected|connected(?:\s+successfully)?\s+to\s+(?:wi-?fi|ssid|network)|got\s+(?:an?\s+)?ip|(?:looking|searching)\s+for\s+(?:the\s+)?server)\b/i;
const ECHOED_PROBE_CMD = /^>\s*(?:GET\s+INFO|GET\s+WIFISCAN)\b/i;
const SLIMEVR_LOG_HINT = /\b(?:slimevr|wifihandler|firmware|board|imu|cmd\s+get\s+info)\b|\[(?:info|warn|err|wscan)\]/i;

function isDeviceOutputLine(line: SerialLineSnapshot): boolean {
  if (line.kind === "system" || line.kind === "command") return false;
  const trimmed = line.text.trim();
  return trimmed.length > 0 && !ECHOED_PROBE_CMD.test(trimmed);
}

function listEspPortsFrom(adapter: ProvisioningAdapter): readonly WifiPortInfo[] {
  const snapshot = adapter.serialPoll() as SerialSnapshot;
  return snapshot.ports
    .filter((port) => port.commands.includes("wifi-scan"))
    .map((port) => ({ id: port.id, label: port.label ?? port.id }));
}

function linesSince(lines: readonly SerialLineSnapshot[], watermark: number): readonly SerialLineSnapshot[] {
  return watermark > 0 && watermark <= lines.length ? lines.slice(watermark) : lines;
}

/** Provisions an ESP console with multi-port fallback, MAC-matched fresh reconnection, credential ack, and [WSCAN] network discovery. */
export function createLiveWifiProvisioner(
  adapter: ProvisioningAdapter,
  options?: WifiProvisionerOptions,
): WifiProvisioner {
  const probeTimeoutMs = options?.probeTimeoutMs ?? 5_000;
  const multiPortProbeTimeoutMs = options?.multiPortProbeTimeoutMs ?? 2_500;
  const probeRetryMs = options?.probeRetryMs ?? 1_200;
  const ackTimeoutMs = options?.ackTimeoutMs ?? 5_000;
  const scanAckTimeoutMs = options?.scanAckTimeoutMs ?? 3_000;
  const scanResultTimeoutMs = options?.scanResultTimeoutMs ?? 15_000;
  const connectTimeoutMs = options?.connectTimeoutMs ?? 25_000;
  const pollIntervalMs = options?.pollIntervalMs ?? 150;

  const provision: WifiProvisioner = async (credentials, session) => {
    const { signal, report, portId, reportPort } = session;
    adapter.onSerialToolSuspend?.();
    // Release synchronously on navigation, before a Settings console can acquire the same native session.
    let released = false;
    const release = () => {
      if (!released) {
        released = true;
        adapter.serialStop();
        adapter.onSerialToolResume?.();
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
      const candidates = portId
        ? espPorts.filter((port) => port.id === portId)
        : espPorts;
      if (candidates.length === 0) throw { code: "no_serial_device_found" };

      if (candidates.length === 1) {
        activePortId = candidates[0]!.id;
        activePortLabel = candidates[0]!.label ?? candidates[0]!.id;
        emitPort("pending", "serial_init");
      }

      enter("obtaining_mac_address");

      let selectedPort: SerialPortSnapshot | null = null;
      let targetMac: string | null = null;
      let fallbackSlimePort: SerialPortSnapshot | null = null;
      let sawSilentPort = false;
      let lastOpenError: unknown;

      for (let i = 0; i < candidates.length; i++) {
        const candidate = candidates[i]!;
        const hasMoreCandidates = i + 1 < candidates.length;
        try {
          adapter.serialStart(candidate.id, 115200);
        } catch (openErr) {
          lastOpenError = openErr;
          if (hasMoreCandidates) adapter.serialStop();
          continue;
        }
        signal.throwIfAborted();

        if (!adapter.serialSendCommand) {
          selectedPort = candidate;
          break;
        }

        adapter.serialClear?.();
        adapter.serialSendCommand(candidate.id, "get-info");
        const probeStart = performance.now();
        const timeoutMs = candidates.length > 1 && hasMoreCandidates
          ? multiPortProbeTimeoutMs
          : probeTimeoutMs;
        const macDeadline = probeStart + timeoutMs;
        const retryAt = probeStart + probeRetryMs;
        let retried = false;
        let hasDeviceOutput = false;
        let hasSlimeHint = false;

        while (performance.now() < macDeadline) {
          signal.throwIfAborted();
          const snap = adapter.serialPoll() as SerialSnapshot;
          for (const line of snap.lines) {
            if (!isDeviceOutputLine(line)) continue;
            hasDeviceOutput = true;
            if (SLIMEVR_LOG_HINT.test(line.text)) hasSlimeHint = true;
            const mac = extractMac(line.text);
            if (mac) {
              targetMac = mac;
              break;
            }
          }
          if (targetMac) break;
          const now = performance.now();
          if (!retried && !hasDeviceOutput && now >= retryAt && now < macDeadline) {
            retried = true;
            adapter.serialSendCommand(candidate.id, "get-info");
          }
          await waitForPoll(Math.min(pollIntervalMs, macDeadline - performance.now()), signal);
        }

        if (targetMac) {
          selectedPort = candidate;
          break;
        }
        if (candidates.length === 1) {
          if (!hasDeviceOutput) throw { code: "no_serial_log" };
          selectedPort = candidate;
          break;
        }
        if (!hasDeviceOutput) {
          sawSilentPort = true;
        } else if (hasSlimeHint && !fallbackSlimePort) {
          fallbackSlimePort = candidate;
        }
        if (hasMoreCandidates || fallbackSlimePort) {
          adapter.serialStop();
        }
      }

      if (!selectedPort && fallbackSlimePort) {
        adapter.serialStart(fallbackSlimePort.id, 115200);
        signal.throwIfAborted();
        selectedPort = fallbackSlimePort;
      }

      if (!selectedPort) {
        activePortId = candidates[0]!.id;
        activePortLabel = candidates[0]!.label ?? candidates[0]!.id;
        if (sawSilentPort) throw { code: "no_serial_log" };
        if (lastOpenError !== undefined) throw lastOpenError;
        throw { code: "no_serial_log" };
      }

      const esp = selectedPort;
      activePortId = esp.id;
      activePortLabel = esp.label ?? esp.id;
      if (targetMac) {
        obtainedMac = targetMac;
        emitPort("pending", "obtaining_mac_address");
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
        const ackDeadline = performance.now() + ackTimeoutMs;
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
          await waitForPoll(Math.min(pollIntervalMs, ackDeadline - performance.now()), signal);
        }
        if (!credsAcked) throw { code: "connection_error" };
      }

      enter("connecting");
      const deadline = performance.now() + connectTimeoutMs;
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
    adapter.onSerialToolSuspend?.();
    let released = false;
    const release = () => {
      if (!released) {
        released = true;
        adapter.serialStop();
        adapter.onSerialToolResume?.();
      }
    };
    signal.addEventListener("abort", release, { once: true });
    const notify = (status: WifiScanStatus) => {
      if (!signal.aborted) onStatus?.(status);
    };

    try {
      const espPorts = listEspPortsFrom(adapter);
      const candidates = portId
        ? espPorts.filter((port) => port.id === portId)
        : espPorts;
      if (candidates.length === 0) {
        notify("no_serial_device_found");
        return { status: "no_serial_device_found", networks: [] };
      }
      if (!adapter.serialSendCommand) {
        notify("unsupported");
        return { status: "unsupported", networks: [], port: candidates[0]!.id };
      }

      notify("scanning");

      let fallbackResult: WifiScanResult | null = null;
      const rank = (status: WifiScanStatus) => {
        switch (status) {
          case "unsupported": return 3;
          case "failed": return 2;
          case "no_serial_log": return 1;
          default: return 0;
        }
      };
      const recordFallback = (candidateResult: WifiScanResult) => {
        if (!fallbackResult || rank(candidateResult.status) > rank(fallbackResult.status)) {
          fallbackResult = candidateResult;
        }
      };

      for (let i = 0; i < candidates.length; i++) {
        const esp = candidates[i]!;
        const hasMoreCandidates = i + 1 < candidates.length;
        try {
          adapter.serialStart(esp.id, 115200);
        } catch {
          recordFallback({ status: "failed", networks: [], port: esp.id });
          if (hasMoreCandidates) adapter.serialStop();
          continue;
        }
        signal.throwIfAborted();
        adapter.serialClear?.();
        adapter.serialSendCommand(esp.id, "wifi-scan");

        const scanStart = performance.now();
        const ackDeadline = scanStart + scanAckTimeoutMs;
        const retryAt = scanStart + probeRetryMs;
        const resultDeadline = scanStart + scanResultTimeoutMs;
        let sawWscan = false;
        let retried = false;

        for (;;) {
          signal.throwIfAborted();
          const now = performance.now();
          const snap = adapter.serialPoll() as SerialSnapshot;
          let hasDeviceOutput = false;
          for (const line of snap.lines) {
            if (isDeviceOutputLine(line)) hasDeviceOutput = true;
            if (line.text.includes("[WSCAN]")) sawWscan = true;
          }
          if (snap.wifiScan?.status === "results") {
            notify("results");
            return { status: "results", networks: snap.wifiScan.networks, port: esp.id };
          }
          if (snap.wifiScan?.status === "failed") {
            recordFallback({ status: "failed", networks: [], port: esp.id });
            break;
          }
          if (!sawWscan && now >= ackDeadline) {
            const status: WifiScanStatus = hasDeviceOutput ? "unsupported" : "no_serial_log";
            recordFallback({ status, networks: [], port: esp.id });
            break;
          }
          if (now >= resultDeadline) {
            recordFallback({ status: "failed", networks: [], port: esp.id });
            break;
          }
          if (!sawWscan && !retried && !hasDeviceOutput && now >= retryAt && now < ackDeadline) {
            retried = true;
            adapter.serialSendCommand(esp.id, "wifi-scan");
          }
          await waitForPoll(Math.min(pollIntervalMs, resultDeadline - now), signal);
        }

        if (hasMoreCandidates) {
          adapter.serialStop();
        }
      }

      const finalResult: WifiScanResult = fallbackResult ?? {
        status: "failed",
        networks: [],
        port: candidates[0]!.id,
      };
      notify(finalResult.status);
      return finalResult;
    } finally {
      signal.removeEventListener("abort", release);
      release();
    }
  };

  return provision;
}
