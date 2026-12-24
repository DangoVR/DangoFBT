import type { HidForwardStatus, RemoteReceiver } from "../../../store/hidForward";

export const peer = { name: "Laptop", fingerprint: "fixture" };
export const device: RemoteReceiver = {
  peer: peer.name, fingerprint: peer.fingerprint, generation: 1, dongleId: "rx",
  product: "DangoFBT Receiver BL702", rttUs: 2200, owdUs: 1350, jitterUs: 330,
  lossPermille: 16, esbLossPermille: 4, redundancy: 1, lost: 0, recovered: 12,
};

export const initial: HidForwardStatus = {
  mode: "off", networkGranted: true, batteryUnrestricted: true, serviceRunning: true,
  name: "Living room", port: 21120,
  localAddress: "192.0.2.3:21120",
  localAddresses: [
    { interface: "Wi-Fi", address: "192.0.2.3:21120" },
    { interface: "Tailscale", address: "100.64.0.9:21120" },
  ],
  keepAwake: false, redundancy: "auto", target: "", pairingAvailable: false,
  listening: false, connected: false, browsing: false, error: null, discoveryError: null,
  devices: [], discovered: [], peers: [], pending: [],
};
