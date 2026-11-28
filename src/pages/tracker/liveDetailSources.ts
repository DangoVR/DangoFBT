import { untracked } from "nsh";
import { persistentTrackerId, trackerKeyId, type DeviceMetadata, type EngineStore, type Stop, type TrackerKey, type TrackerSummary } from "../../store";
import type { ChartSample, DongleTelemetry, GapEvent, GapLane, TrackerTelemetry } from "../../store/telemetry";
import type { DongleDetailSnapshot, DongleDetailSource } from "./DongleDetailPage";
import type { TrackerDetailSnapshot, TrackerDetailSource } from "./TrackerDetailPage";
import { hardwareIdentifier, trackerDisplayName } from "./detailState";

/** The overview supplies live readings; the native session owns saved device preferences. */
export interface LiveDetailAdapter {
  store: EngineStore;
  getDeviceMetadata(): unknown;
  renameDongle(dongleId: string, name: string | null): void | Promise<void>;
  renameTracker?(persistentId: string, name: string | null): void | Promise<void>;
  setTrackerMagnetometer(persistentId: string, enabled: boolean): void | Promise<void>;
  magnetometerAllowed?(): boolean;
  forgetWifiDevice?(macOrHost: string): void | Promise<void>;
}

const SAMPLE_MS = 250;

function poll(update: () => void, intervalMs: number): Stop {
  // Don't subscribe the enclosing route effect to a row while taking the first sample:
  // a row update would recreate the interval and discard its plot history.
  untracked(update);
  const timer = setInterval(update, intervalMs);
  return () => clearInterval(timer);
}

function detailFeed<K, S>(adapter: LiveDetailAdapter, snapshot: (key: K, metadata: DeviceMetadata) => S) {
  const subscribers = new Set<(metadata: DeviceMetadata) => void>();
  const readMetadata = () => adapter.getDeviceMetadata() as DeviceMetadata;
  return {
    onDetails(key: K, publish: (value: S) => void): Stop {
      const update = (metadata: DeviceMetadata) => publish(snapshot(key, metadata));
      const stop = poll(() => update(readMetadata()), 1000);
      subscribers.add(update);
      return () => { stop(); subscribers.delete(update); };
    },
    refresh() {
      if (!subscribers.size) return;
      const metadata = readMetadata();
      for (const publish of subscribers) publish(metadata);
    },
  };
}

function trace(spanMs: number) {
  const limit = Math.ceil(spanMs / SAMPLE_MS) + 1;
  let samples: ChartSample[] = [];
  return (time: number, value: number | null | undefined): readonly ChartSample[] => {
    let first = Math.max(0, samples.length + 1 - limit);
    while (first < samples.length && samples[first][0] < time - spanMs) first++;
    samples = samples.slice(first);
    samples.push([time, value ?? null]);
    return samples;
  };
}

function vectorTrace(spanMs: number) {
  const x = trace(spanMs), y = trace(spanMs), z = trace(spanMs);
  return (time: number, data: readonly [number, number, number] | null | undefined) => ({
    x: x(time, data?.[0]), y: y(time, data?.[1]), z: z(time, data?.[2]),
  });
}

function live(row: TrackerSummary): boolean {
  return row.status.kind === "Active" && row.status.status === "Ok" || row.status.kind === "Occluded";
}

function percent(fraction: number | null | undefined): number | null {
  return fraction == null ? null : fraction * 100;
}

/** Samples the selected generation only. Missing readings break the line rather than drawing zeros. */
export function createLiveTrackerDetailSource(adapter: LiveDetailAdapter): TrackerDetailSource<TrackerTelemetry> {
  const feed = detailFeed<TrackerKey, TrackerDetailSnapshot>(adapter, (key, metadata) => {
    const row = adapter.store.tracker(key);
    if (!row) return {};
    const id = persistentTrackerId(row);
    const saved = id === undefined ? undefined : metadata.trackers[id];
    const allowedGlobally = adapter.magnetometerAllowed?.() ?? false;
    return {
      displayName: trackerDisplayName(row, adapter.store.t),
      customName: saved?.customName,
      board: saved?.customBoard?.trim() || saved?.board?.trim() || undefined,
      imu: saved?.imu?.trim() || undefined,
      mcu: saved?.mcu?.trim() || undefined,
      manufacturer: saved?.manufacturer?.trim() || undefined,
      model: saved?.model?.trim() || undefined,
      firmwareVersion: saved?.firmwareVersion?.trim() || undefined,
      firmwareDate: saved?.firmwareDate?.trim() || undefined,
      protocolVersion: saved?.protocolVersion ?? undefined,
      address: saved?.ipAddress?.trim() || hardwareIdentifier(row) || undefined,
      macAddress: saved?.macAddress?.trim() || undefined,
      packetLoss: row.packetLossPct ?? undefined,
      packetsLost: row.packetsLost ?? undefined,
      packetsReceived: row.packetsReceived ?? undefined,
      manualMountingAvailable: row.identity.kind === "Persistent" && row.identity.hardwareId.kind !== "Driver",
      magnetometer: id === undefined
        ? undefined
        : {
            supported: saved?.hasMag ?? null,
            enabled: saved?.allowMag ?? allowedGlobally,
            allowedGlobally,
          },
    };
  });
  return {
    onDetails: feed.onDetails,
    onTelemetry(key, windowSec, publish) {
      const span = windowSec * 1000;
      const rssi = trace(span), loss = trace(span), rotation = vectorTrace(span), acceleration = vectorTrace(span);
      return poll(() => {
        const endMs = performance.now();
        const row = adapter.store.tracker(key);
        const sample = row && live(row) ? row : undefined;
        publish({
          endMs,
          rssiDbm: rssi(endMs, sample?.rssiDbm), lossPct: loss(endMs, percent(sample?.packetLossPct)),
          rotationDeg: rotation(endMs, sample?.rotationDeg), accelerationMps2: acceleration(endMs, sample?.accelMps2),
        });
      }, SAMPLE_MS);
    },
    rename: adapter.renameTracker && (async (key, name) => {
      const row = adapter.store.tracker(key);
      const id = row && persistentTrackerId(row);
      if (id === undefined) throw new Error("The tracker has no persistent hardware ID.");
      await adapter.renameTracker!(id, name);
      feed.refresh();
    }),
    async setMagnetometer(key, enabled) {
      const row = adapter.store.tracker(key);
      const id = row && persistentTrackerId(row);
      if (id === undefined) throw new Error("The tracker has no persistent hardware ID.");
      await adapter.setTrackerMagnetometer(id, enabled);
      feed.refresh();
    },
    async forgetWifiDevice(macOrHost) {
      if (!adapter.forgetWifiDevice) throw new Error("Forgetting Wi-Fi devices is unavailable.");
      await adapter.forgetWifiDevice(macOrHost);
      feed.refresh();
    },
  };
}

function receiverLinks(store: EngineStore, id: string) {
  const rows: TrackerSummary[] = [];
  let rssiSum = 0, rssiCount = 0, lossSum = 0, lossCount = 0;
  let packetsLost = 0, packetsReceived = 0, hasCounts = false;
  for (const row of store.trackersByKey().values()) {
    if (row.dongleId !== id) continue;
    rows.push(row);
    if (row.packetsLost != null) { packetsLost += row.packetsLost; hasCounts = true; }
    if (row.packetsReceived != null) { packetsReceived += row.packetsReceived; hasCounts = true; }
    if (!live(row)) continue;
    if (row.rssiDbm != null) { rssiSum += row.rssiDbm; rssiCount++; }
    if (row.packetLossPct != null) { lossSum += row.packetLossPct; lossCount++; }
  }
  return {
    rows,
    rssiDbm: rssiCount ? rssiSum / rssiCount : undefined,
    packetLoss: lossCount ? lossSum / lossCount : undefined,
    packetsLost: hasCounts ? packetsLost : undefined,
    packetsReceived: hasCounts ? packetsReceived : undefined,
  };
}

interface LinkOutageHistory {
  start: number | null;
  events: GapEvent[];
  label: string;
  lastSeen: number;
}

/** Observed timeout/disconnect intervals. A loss ratio cannot identify individual dropped packets. */
function outageLanes(spanMs: number, outageLabel: () => string) {
  const history = new Map<string, LinkOutageHistory>();
  return (time: number, rows: readonly TrackerSummary[]): GapLane[] => {
    const lanes: GapLane[] = [];
    for (const row of rows) {
      const key = trackerKeyId(row.key);
      let link = history.get(key);
      if (!link) {
        link = { start: null, events: [], label: `${hardwareIdentifier(row) ?? key} · ${outageLabel()}`, lastSeen: time };
        history.set(key, link);
      }
      link.lastSeen = time;
      const down = row.status.kind === "Disconnected" || row.status.kind === "Active" && row.status.status === "TimedOut";
      if (down) link.start ??= time;
      else if (link.start !== null) {
        link.events.push({ endMs: time, durationMs: time - link.start, packetsLost: 0 });
        link.start = null;
      }
      while (link.events.length && link.events[0].endMs < time - spanMs) link.events.shift();
      const events = link.events.slice();
      if (link.start !== null) events.push({ endMs: time, durationMs: time - link.start, packetsLost: 0 });
      lanes.push({ id: key, label: link.label, events });
    }
    for (const [key, link] of history) if (link.lastSeen !== time) history.delete(key);
    return lanes;
  };
}

/** Receiver metrics are the mean of reporting links, excluding unavailable or sleeping trackers. */
export function createLiveDongleDetailSource(adapter: LiveDetailAdapter): DongleDetailSource<DongleTelemetry> {
  const feed = detailFeed<string, DongleDetailSnapshot>(adapter, (id, metadata) => {
    const { rows, rssiDbm, packetLoss, packetsLost, packetsReceived } = receiverLinks(adapter.store, id);
    const device = metadata.dongles[id];
    return {
      displayName: id,
      customName: device?.customName,
      board: device?.board?.trim() || undefined,
      manufacturer: device?.manufacturer?.trim() || undefined,
      model: device?.model?.trim() || undefined,
      firmwareVersion: device?.firmwareVersion?.trim() || undefined,
      firmwareDate: device?.firmwareDate?.trim() || undefined,
      hardwareRevision: device?.hardwareRevision?.trim() || undefined,
      rssiDbm, packetLoss, packetsLost, packetsReceived,
      pairedTrackers: rows.map((row) => {
        const persistent = persistentTrackerId(row);
        return {
          id: persistent ?? trackerKeyId(row.key), key: row.key,
          name: (persistent && metadata.trackers[persistent]?.customName) || trackerDisplayName(row, adapter.store.t),
          rssiDbm: row.rssiDbm ?? undefined, packetLoss: row.packetLossPct ?? undefined,
        };
      }),
    };
  });
  return {
    onDetails: feed.onDetails,
    onTelemetry(id, windowSec, publish) {
      const span = windowSec * 1000;
      const rssi = trace(span), loss = trace(span), gaps = outageLanes(span, () => adapter.store.t("charts-observed_outage"));
      return poll(() => {
        const endMs = performance.now();
        const { rows, rssiDbm, packetLoss } = receiverLinks(adapter.store, id);
        publish({ endMs, rssiDbm: rssi(endMs, rssiDbm), lossPct: loss(endMs, percent(packetLoss)), gapLanes: gaps(endMs, rows) });
      }, SAMPLE_MS);
    },
    async rename(id, name) {
      await adapter.renameDongle(id, name);
      feed.refresh();
    },
  };
}
