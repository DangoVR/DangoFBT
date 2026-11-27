import type { EngineStore } from "../../store";
import type { WifiProvisioner, WifiProvisioningPhase } from "./WifiProvisioningStep";

interface ProvisioningAdapter {
  store: Pick<EngineStore, "trackersByKey">;
  serialPoll(): unknown;
  serialStart(port: string, baud: 115200): unknown;
  serialSetWifi(port: string, ssid: string, password: string): void;
  serialStop(): void;
  allowWifiDiscovery(macOrAny: string | null, durationSecs: number): void;
}

interface SerialSnapshot {
  ports: readonly { id: string; commands: readonly string[] }[];
  lines: readonly { text: string }[];
}

function* connectedUdpDevices(store: ProvisioningAdapter["store"]) {
  for (const { identity, status } of store.trackersByKey().values()) {
    if (identity.kind === "Persistent" && identity.hardwareId.kind === "Udp"
      && (status.kind === "Occluded" || (status.kind === "Active" && status.status !== "TimedOut"))) {
      yield identity.hardwareId.deviceMacOrHost;
    }
  }
}

function waitForPoll(delayMs: number, signal: AbortSignal): Promise<void> {
  signal.throwIfAborted();
  return new Promise((resolve, reject) => {
    const abort = () => { clearTimeout(timer); reject(signal.reason); };
    const timer = setTimeout(() => { signal.removeEventListener("abort", abort); resolve(); }, delayMs);
    signal.addEventListener("abort", abort, { once: true });
  });
}

const WIFI_ONLINE = /\b(?:wi-?fi\s+connected|connected(?:\s+successfully)?\s+to\s+(?:wi-?fi|ssid|network)|got\s+(?:an?\s+)?ip|(?:looking|searching)\s+for\s+(?:the\s+)?server)\b/i;

/** Provisions an explicitly selected ESP console; only a new live UDP device completes the operation. */
export function createLiveWifiProvisioner(adapter: ProvisioningAdapter): WifiProvisioner {
  return async (credentials, { signal, report }) => {
    // Release synchronously on navigation, before a Settings console can acquire the same native session.
    let released = false;
    const release = () => {
      if (!released) {
        released = true;
        adapter.serialStop();
      }
    };
    signal.addEventListener("abort", release, { once: true });
    const enter = (phase: WifiProvisioningPhase) => {
      signal.throwIfAborted();
      report(phase);
      signal.throwIfAborted();
    };
    try {
      enter("serial_init");
      const esp = (adapter.serialPoll() as SerialSnapshot).ports.find((port) => port.commands.includes("wifi-scan"));
      if (!esp) throw { code: "no_serial_device_found" };
      const existing = new Set(connectedUdpDevices(adapter.store));

      enter("obtaining_mac_address");
      adapter.serialStart(esp.id, 115200);
      signal.throwIfAborted();
      adapter.allowWifiDiscovery(null, 5);
      let renewAt = performance.now() + 4000;
      enter("provisioning");
      adapter.serialSetWifi(esp.id, credentials.ssid, credentials.password);

      enter("connecting");
      const deadline = performance.now() + 25_000;
      let searching = false;
      for (;;) {
        signal.throwIfAborted();
        const now = performance.now();
        if (now >= deadline) throw { code: "could_not_find_server" };
        for (const id of connectedUdpDevices(adapter.store)) {
          if (!existing.has(id)) {
            if (!searching) enter("looking_for_server");
            return;
          }
        }
        if (now >= renewAt) {
          adapter.allowWifiDiscovery(null, 5);
          renewAt = now + 4000;
          signal.throwIfAborted();
        }
        if (!searching && (adapter.serialPoll() as SerialSnapshot).lines.some((line) => WIFI_ONLINE.test(line.text))) {
          searching = true;
          enter("looking_for_server");
        }
        await waitForPoll(Math.min(250, deadline - performance.now()), signal);
      }
    } finally {
      signal.removeEventListener("abort", release);
      release();
    }
  };
}
