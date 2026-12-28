import { untracked } from "nsh";
import { formatDongleDefaultName } from "../../lib/trackerDisplay";
import { persistentTrackerId, trackerKeyId, type Bone, type DeviceFirmware, type DeviceMetadata, type EngineStore, type ProfileEpoch, type Stop, type TrackerKey, type TrackerSummary } from "../../store";
import type { ChartSample, DongleTelemetry, GapEvent, GapLane, TrackerTelemetry } from "../../store/telemetry";
import type { DongleDetailSnapshot, DongleDetailSource } from "./DongleDetailPage";
import type { TrackerDetailSnapshot, TrackerDetailSource } from "./TrackerDetailPage";
import { hardwareIdentifier, trackerDisplayName } from "./detailState";

export interface TrackerImuSample {
  readonly tMs: number;
  readonly rawAccelMps2?: readonly [number, number, number] | null;
  readonly linearAccelMps2?: readonly [number, number, number] | null;
  readonly rawRotationDeg?: readonly [number, number, number] | null;
  readonly adjustedRotationDeg?: readonly [number, number, number] | null;
}

export interface TrackerImuBatch {
  readonly cursor: number;
  readonly nowMs: number;
  readonly dropped: number;
  readonly samples: readonly TrackerImuSample[];
}

export interface TrackerRadioSample {
  readonly timestampMs: number;
  readonly rssiDbm: number | null;
  readonly lossPct: number | null;
  readonly totalPacketsReceived: number;
  readonly totalPacketsLost: number;
}

export interface TrackerRadioBatch {
  readonly nextCursor: number;
  readonly dropped: number;
  readonly nowMs?: number;
  readonly samples: readonly TrackerRadioSample[];
}

interface RadioPacketCounterPoint {
  readonly timeMs: number;
  readonly totalReceived: number | null;
  readonly totalLost: number | null;
}

/** The overview supplies live readings; the native session owns saved device preferences. */
export interface LiveDetailAdapter {
  store: EngineStore;
  active?(): boolean;
  getDeviceMetadata(): unknown;
  requestDeviceFirmware?(kind: "tracker" | "dongle", id: string, force: boolean): void;
  readTrackerImu?(key: TrackerKey, cursor: number, minIntervalMs: number): TrackerImuBatch;
  readTrackerRadio?(key: TrackerKey, cursor: number): TrackerRadioBatch;
  renameDongle(dongleId: string, name: string | null): void | Promise<void>;
  renameTracker?(persistentId: string, name: string | null): void | Promise<void>;
  setTrackerMagnetometer(persistentId: string, enabled: boolean): void | Promise<void>;
  setTrackerBoneOffset?(key: TrackerKey, epoch: ProfileEpoch, bone: Bone, offset: { x: number; y: number; z: number }): void | Promise<void>;
  magnetometerAllowed?(): boolean;
  forgetWifiDevice?(macOrHost: string): void | Promise<void>;
}

const TRACKER_DISPLAY_MS = 16;
const TRACKER_IMU_DECIMATE_MS = 16;
const TRACKER_RADIO_SAMPLE_MS = 250;
const TRACKER_RADIO_HISTORY_MS = 310_000;
const TRACKER_RADIO_TRACE_STEP_MS = 100;
const DONGLE_SAMPLE_MS = 100;
const DONGLE_HISTORY_MS = 300_000;
const RSSI_MINMAX_WINDOW_MS = 1000;
const TRACE_COMPACT_THRESHOLD = 256;

function poll(update: () => void, intervalMs: number, active?: () => boolean): Stop {
  // Don't subscribe the enclosing route effect to a row while taking the first sample:
  // a row update would recreate the interval and discard its plot history.
  untracked(update);
  const timer = setInterval(() => {
    if (active && !active()) return;
    update();
  }, intervalMs);
  return () => clearInterval(timer);
}

function firmwareFields(device?: DeviceFirmware): DeviceFirmware {
  return {
    firmwareVersion: device?.firmwareVersion?.trim() || undefined,
    firmwareDate: device?.firmwareDate?.trim() || undefined,
    buildTime: device?.buildTime?.trim() || undefined,
    boardTarget: device?.boardTarget?.trim() || undefined,
    bootloaderType: device?.bootloaderType?.trim() || undefined,
    bootloaderVersion: device?.bootloaderVersion?.trim() || undefined,
    firmwareSize: device?.firmwareSize ?? undefined,
    otaProtocolVersion: device?.otaProtocolVersion ?? undefined,
    flashBase: device?.flashBase?.trim() || undefined,
    firmwareQueryState: device?.firmwareQueryState ?? undefined,
    protocolVersion: device?.protocolVersion ?? undefined,
  };
}

function detailFeed<K, S>(
  adapter: LiveDetailAdapter,
  request: (key: K, force: boolean) => void,
  snapshot: (key: K, metadata: DeviceMetadata) => S,
) {
  const subscribers = new Set<(metadata: DeviceMetadata) => void>();
  const readMetadata = () => adapter.getDeviceMetadata() as DeviceMetadata;
  return {
    onDetails(key: K, publish: (value: S) => void): Stop {
      const update = (metadata: DeviceMetadata) => publish(snapshot(key, metadata));
      const stop = poll(() => {
        if (adapter.active && !adapter.active()) return;
        request(key, false);
        update(readMetadata());
      }, 1000);
      subscribers.add(update);
      return () => { stop(); subscribers.delete(update); };
    },
    refreshFirmware(key: K) {
      if (!subscribers.size || (adapter.active && !adapter.active())) return;
      request(key, true);
      this.refresh();
    },
    refresh() {
      if (!subscribers.size) return;
      const metadata = readMetadata();
      for (const publish of subscribers) publish(metadata);
    },
  };
}

function trace(spanMs: number, intervalMs: number) {
  const limit = Math.ceil(spanMs / intervalMs) + 2;
  const samples: ChartSample[] = [];
  return (time: number, value: number | null | undefined): readonly ChartSample[] => {
    samples.push([time, value ?? null]);
    const cutoff = time - spanMs;
    let drop = Math.max(0, samples.length - limit);
    while (drop < samples.length && samples[drop][0] < cutoff) drop++;
    if (drop >= TRACE_COMPACT_THRESHOLD || samples.length > limit + TRACE_COMPACT_THRESHOLD) {
      samples.splice(0, drop);
    }
    return samples;
  };
}

function vectorTrace(spanMs: number, intervalMs: number) {
  const x = trace(spanMs, intervalMs), y = trace(spanMs, intervalMs), z = trace(spanMs, intervalMs);
  let stable: { x: readonly ChartSample[]; y: readonly ChartSample[]; z: readonly ChartSample[] } | undefined;
  return (time: number, data: readonly [number, number, number] | null | undefined) => {
    const nx = x(time, data?.[0]);
    const ny = y(time, data?.[1]);
    const nz = z(time, data?.[2]);
    if (!stable) stable = { x: nx, y: ny, z: nz };
    return stable;
  };
}

function packetCounterTrace(spanMs: number, intervalMs: number) {
  const limit = Math.ceil(spanMs / intervalMs) + 2;
  const samples: RadioPacketCounterPoint[] = [];
  return (
    timeMs: number,
    totalReceived: number | null,
    totalLost: number | null,
  ): readonly RadioPacketCounterPoint[] => {
    samples.push({ timeMs, totalReceived, totalLost });
    const cutoff = timeMs - spanMs;
    let drop = Math.max(0, samples.length - limit);
    while (drop < samples.length && samples[drop].timeMs < cutoff) drop++;
    if (drop >= TRACE_COMPACT_THRESHOLD || samples.length > limit + TRACE_COMPACT_THRESHOLD) {
      samples.splice(0, drop);
    }
    return samples;
  };
}

function live(row: TrackerSummary): boolean {
  return row.status.kind === "Active" && row.status.status === "Ok" || row.status.kind === "Occluded";
}

function percent(fraction: number | null | undefined): number | null {
  return fraction == null ? null : fraction * 100;
}

/** Samples the selected generation only. Missing readings break the line rather than drawing zeros. */
export function createLiveTrackerDetailSource(adapter: LiveDetailAdapter): TrackerDetailSource<TrackerTelemetry> {
  const request = (key: TrackerKey, force: boolean) => {
    const row = adapter.store.tracker(key);
    if (row?.identity.kind !== "Persistent" || row.identity.hardwareId.kind !== "HidRadio") return;
    const id = persistentTrackerId(row);
    if (id) adapter.requestDeviceFirmware?.("tracker", id, force);
  };
  const feed = detailFeed<TrackerKey, TrackerDetailSnapshot>(adapter, request, (key, metadata) => {
    const row = adapter.store.tracker(key);
    if (!row) return {};
    const id = persistentTrackerId(row);
    const saved = id === undefined ? undefined : metadata.trackers[id];
    const protocol = row.identity.kind === "Persistent" ? row.identity.hardwareId.kind : undefined;
    let magnetometer: TrackerDetailSnapshot["magnetometer"];
    if (protocol === "HidRadio" || protocol === "HidRadioV3") {
      if (saved?.magEnabled != null) {
        magnetometer = { supported: saved.hasMag, enabled: saved.magEnabled, control: "firmware" };
      }
    } else if (protocol === "Udp") {
      const allowed = adapter.magnetometerAllowed?.() ?? false;
      magnetometer = { supported: saved?.hasMag, enabled: saved?.allowMag ?? allowed, control: allowed ? "allowed" : "blocked" };
    }
    const isDriver = row.identity.kind === "Persistent" && row.identity.hardwareId.kind === "Driver";
    const isVrcHead = row.identity.kind === "Ephemeral" && row.identity.origin === "VrChatOsc" && row.assignedBone === "Head";
    const isPositional = row.positionM != null
      || isDriver
      || (row.identity.kind === "Ephemeral" && (row.identity.origin === "VrChatOsc" || row.identity.origin === "Vmc"));
    const savedOffset = isPositional
      ? ((row.assignedBone && saved?.boneOffsets?.[row.assignedBone])
        ?? (isVrcHead ? { x: 0, y: 0, z: 0.1 } : { x: 0, y: 0, z: 0 }))
      : undefined;
    return {
      displayName: trackerDisplayName(row, adapter.store.t, saved?.model, saved?.pairingId),
      customName: saved?.customName,
      board: saved?.customBoard?.trim() || saved?.board?.trim() || undefined,
      imu: saved?.imu?.trim() || undefined,
      mcu: saved?.mcu?.trim() || undefined,
      manufacturer: saved?.manufacturer?.trim() || undefined,
      model: saved?.model?.trim() || undefined,
      ...firmwareFields(saved),
      pairingId: saved?.pairingId ?? undefined,
      address: saved?.ipAddress?.trim() || undefined,
      macAddress: saved?.macAddress?.trim() || undefined,
      packetLoss: row.packetLossPct ?? undefined,
      packetsLost: row.packetsLost ?? undefined,
      packetsReceived: row.packetsReceived ?? undefined,
      manualMountingAvailable: row.identity.kind === "Persistent" && row.identity.hardwareId.kind !== "Driver",
      magnetometer,
      offset: savedOffset,
    };
  });
  return {
    onDetails: feed.onDetails,
    refreshFirmware: adapter.requestDeviceFirmware ? (key) => feed.refreshFirmware(key) : undefined,
    onTelemetry(key, windowSec, publish) {
      const initialWindowSec = typeof windowSec === "function" ? untracked(windowSec) : windowSec;
      const imuSpan = Math.max(initialWindowSec, 60) * 1000;
      const rssi = trace(TRACKER_RADIO_HISTORY_MS, TRACKER_RADIO_TRACE_STEP_MS);
      const loss = trace(TRACKER_RADIO_HISTORY_MS, TRACKER_RADIO_TRACE_STEP_MS);
      const packetCounters = packetCounterTrace(TRACKER_RADIO_HISTORY_MS, TRACKER_RADIO_TRACE_STEP_MS);
      const rawRotation = vectorTrace(imuSpan, TRACKER_IMU_DECIMATE_MS);
      const adjustedRotation = vectorTrace(imuSpan, TRACKER_IMU_DECIMATE_MS);
      const rawAcceleration = vectorTrace(imuSpan, TRACKER_IMU_DECIMATE_MS);
      const linearAcceleration = vectorTrace(imuSpan, TRACKER_IMU_DECIMATE_MS);
      let imuCursor = 0;
      let radioCursor = 0;
      let lastRadioPollWallMs = -Infinity;
      let lastRadioEngineNowMs = 0;
      let lastRssiVal: number | null | undefined;
      let lastLossVal: number | null | undefined;
      let lastRssi: readonly ChartSample[] | undefined;
      let lastLoss: readonly ChartSample[] | undefined;
      let lastPacketCounters: readonly RadioPacketCounterPoint[] | undefined = adapter.readTrackerRadio ? [] : undefined;
      let lastRawRot: ReturnType<typeof rawRotation> | undefined;
      let lastAdjRot: ReturnType<typeof adjustedRotation> | undefined;
      let lastRawAcc: ReturnType<typeof rawAcceleration> | undefined;
      let lastLinAcc: ReturnType<typeof linearAcceleration> | undefined;
      return poll(() => {
        const row = adapter.store.tracker(key);
        const sample = row && live(row) ? row : undefined;
        const wallMs = performance.now();
        let endMs = wallMs;
        let hasEngineClock = false;
        if (adapter.readTrackerImu) {
          const batch = adapter.readTrackerImu(key, imuCursor, TRACKER_IMU_DECIMATE_MS);
          imuCursor = batch.cursor;
          if (batch.nowMs > 0) {
            endMs = batch.nowMs;
            hasEngineClock = true;
          }
          for (const item of batch.samples) {
            if (item.rawRotationDeg != null) lastRawRot = rawRotation(item.tMs, item.rawRotationDeg);
            if (item.adjustedRotationDeg != null) lastAdjRot = adjustedRotation(item.tMs, item.adjustedRotationDeg);
            if (item.rawAccelMps2 != null) lastRawAcc = rawAcceleration(item.tMs, item.rawAccelMps2);
            if (item.linearAccelMps2 != null) lastLinAcc = linearAcceleration(item.tMs, item.linearAccelMps2);
          }
          if (!sample) {
            lastRawRot = rawRotation(endMs, null);
            lastAdjRot = adjustedRotation(endMs, null);
            lastRawAcc = rawAcceleration(endMs, null);
            lastLinAcc = linearAcceleration(endMs, null);
          }
        }
        if (adapter.readTrackerRadio) {
          if (lastRadioPollWallMs === -Infinity || wallMs - lastRadioPollWallMs >= TRACKER_RADIO_SAMPLE_MS) {
            const batch = adapter.readTrackerRadio(key, radioCursor);
            radioCursor = batch.nextCursor;
            lastRadioPollWallMs = wallMs;
            if (batch.nowMs != null && batch.nowMs > 0) {
              lastRadioEngineNowMs = batch.nowMs;
            } else if (batch.samples.length > 0) {
              lastRadioEngineNowMs = batch.samples[batch.samples.length - 1]!.timestampMs;
            }
            for (const item of batch.samples) {
              const isGap = item.rssiDbm === null && item.lossPct === null;
              lastRssi = rssi(item.timestampMs, item.rssiDbm);
              lastLoss = loss(item.timestampMs, percent(item.lossPct));
              lastPacketCounters = packetCounters(
                item.timestampMs,
                isGap ? null : item.totalPacketsReceived,
                isGap ? null : item.totalPacketsLost,
              );
            }
          }
          if (!hasEngineClock && lastRadioEngineNowMs > 0) {
            endMs = lastRadioEngineNowMs + Math.max(0, wallMs - lastRadioPollWallMs);
            hasEngineClock = true;
          }
        } else {
          const curRssi = sample?.rssiDbm;
          const curLoss = percent(sample?.packetLossPct);
          if (
            lastRssi === undefined
            || wallMs - lastRadioPollWallMs >= TRACKER_RADIO_SAMPLE_MS
            || curRssi !== lastRssiVal
            || curLoss !== lastLossVal
          ) {
            lastRadioPollWallMs = wallMs;
            lastRssiVal = curRssi;
            lastLossVal = curLoss;
            lastRssi = rssi(endMs, curRssi);
            lastLoss = loss(endMs, curLoss);
            if (!sample) {
              if (lastPacketCounters !== undefined) {
                lastPacketCounters = packetCounters(endMs, null, null);
              }
            } else if (row?.totalPacketsReceived != null && row?.totalPacketsLost != null) {
              lastPacketCounters = packetCounters(
                endMs,
                row.totalPacketsReceived,
                row.totalPacketsLost,
              );
            }
          }
        }
        const frame: TrackerTelemetry & { readonly radioPacketCounters?: readonly RadioPacketCounterPoint[] } = {
          endMs,
          rssiDbm: lastRssi,
          lossPct: lastLoss,
          ...(lastPacketCounters !== undefined ? { radioPacketCounters: lastPacketCounters } : {}),
          rawRotationDeg: lastRawRot,
          adjustedRotationDeg: lastAdjRot,
          rawAccelerationMps2: lastRawAcc,
          linearAccelerationMps2: lastLinAcc,
        };
        publish(frame);
      }, TRACKER_DISPLAY_MS, adapter.active);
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
    setOffset: adapter.setTrackerBoneOffset && (async (key, epoch, bone, offset) => {
      await adapter.setTrackerBoneOffset!(key, epoch, bone, offset);
      feed.refresh();
    }),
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

interface PerTrackerRadioHistory {
  colorIndex: number;
  rssiWindow: { t: number; v: number }[];
  rssiAvg: ReturnType<typeof trace>;
  rssiMin: ReturnType<typeof trace>;
  rssiMax: ReturnType<typeof trace>;
  lossPct: ReturnType<typeof trace>;
  outageStart: number | null;
  lastLossChangeMs: number;
  lastLost: number;
  lastRecv: number;
  gapEvents: GapEvent[];
  lastSeen: number;
}

const METADATA_REFRESH_MS = 1000;
const MAX_CHART_POINTS = 240;

/**
 * Slices a retained time-series ring to `[startMs, endMs]` and decimates to display density
 * while preserving `null` gap sentinels, endpoints, and leaving the underlying history intact.
 */
export function sampleVisibleSeries(
  points: readonly (readonly [number, number | null])[],
  startMs: number,
  endMs: number,
  maxPoints = MAX_CHART_POINTS,
): (readonly [number, number | null])[] {
  if (points.length === 0) return [];
  let first = 0;
  while (first < points.length && points[first][0] < startMs) first++;
  let last = points.length - 1;
  while (last >= first && points[last][0] > endMs) last--;
  const visibleCount = last - first + 1;
  if (visibleCount <= 0) return [];
  if (visibleCount <= maxPoints) return points.slice(first, last + 1);
  const out: (readonly [number, number | null])[] = [];
  const stride = (visibleCount - 1) / (maxPoints - 1);
  let lastIdx = -1;
  for (let i = 0; i < maxPoints; i++) {
    const idx = first + Math.round(i * stride);
    if (idx === lastIdx) continue;
    // Preserve any null gap sentinel crossed between the previous kept index and `idx`.
    if (lastIdx >= first && idx > lastIdx + 1) {
      for (let g = lastIdx + 1; g < idx; g++) {
        if (points[g][1] === null) {
          out.push(points[g]);
          break;
        }
      }
    }
    out.push(points[idx]);
    lastIdx = idx;
  }
  return out;
}

/** Receiver metrics and per-tracker multi-series radio + gap-event telemetry. */
export function createLiveDongleDetailSource(adapter: LiveDetailAdapter): DongleDetailSource<DongleTelemetry> {
  const request = (id: string, force: boolean) => adapter.requestDeviceFirmware?.("dongle", id, force);
  const feed = detailFeed<string, DongleDetailSnapshot>(adapter, request, (id, metadata) => {
    const { rows, rssiDbm, packetLoss, packetsLost, packetsReceived } = receiverLinks(adapter.store, id);
    const device = metadata.dongles[id];
    return {
      displayName: formatDongleDefaultName(id, device) ?? id,
      customName: device?.customName,
      board: device?.board?.trim() || undefined,
      manufacturer: device?.manufacturer?.trim() || undefined,
      model: device?.model?.trim() || undefined,
      ...firmwareFields(device),
      hardwareRevision: device?.hardwareRevision?.trim() || undefined,
      rssiDbm, packetLoss, packetsLost, packetsReceived,
      pairedTrackers: rows.map((row) => {
        const persistent = persistentTrackerId(row);
        const meta = persistent ? metadata.trackers[persistent] : undefined;
        return {
          id: persistent ?? trackerKeyId(row.key), key: row.key,
          name: meta?.customName
            || trackerDisplayName(row, adapter.store.t, meta?.model, meta?.pairingId),
          rssiDbm: row.rssiDbm ?? undefined, packetLoss: row.packetLossPct ?? undefined,
        };
      }),
    };
  });
  return {
    onDetails: feed.onDetails,
    refreshFirmware: adapter.requestDeviceFirmware ? (key) => feed.refreshFirmware(key) : undefined,
    onTelemetry(id, windowSec, publish) {
      const readWindowSec = () => (typeof windowSec === "function" ? untracked(windowSec) : windowSec);
      const span = Math.max(readWindowSec() * 1000, DONGLE_HISTORY_MS);
      const rssi = trace(span, DONGLE_SAMPLE_MS);
      const loss = trace(span, DONGLE_SAMPLE_MS);
      const perTracker = new Map<string, PerTrackerRadioHistory>();
      let nextColor = 0;
      let cachedMetadata = adapter.getDeviceMetadata() as DeviceMetadata;
      let lastMetaMs = performance.now();
      return poll(() => {
        const endMs = performance.now();
        const { rows, rssiDbm, packetLoss } = receiverLinks(adapter.store, id);
        let needsMetaRefresh = endMs - lastMetaMs >= METADATA_REFRESH_MS;
        if (!needsMetaRefresh) {
          for (const row of rows) {
            if (!perTracker.has(trackerKeyId(row.key))) {
              needsMetaRefresh = true;
              break;
            }
          }
        }
        if (needsMetaRefresh) {
          cachedMetadata = adapter.getDeviceMetadata() as DeviceMetadata;
          lastMetaMs = endMs;
        }
        const metadata = cachedMetadata;
        const trackers = [];
        const gapLanes: GapLane[] = [];
        for (const row of rows) {
          const key = trackerKeyId(row.key);
          let entry = perTracker.get(key);
          if (!entry) {
            entry = {
              colorIndex: nextColor++,
              rssiWindow: [],
              rssiAvg: trace(span, DONGLE_SAMPLE_MS),
              rssiMin: trace(span, DONGLE_SAMPLE_MS),
              rssiMax: trace(span, DONGLE_SAMPLE_MS),
              lossPct: trace(span, DONGLE_SAMPLE_MS),
              outageStart: null,
              lastLossChangeMs: endMs,
              lastLost: row.totalPacketsLost ?? row.packetsLost ?? 0,
              lastRecv: row.totalPacketsReceived ?? row.packetsReceived ?? 0,
              gapEvents: [],
              lastSeen: endMs,
            };
            perTracker.set(key, entry);
          }
          entry.lastSeen = endMs;
          const persistent = persistentTrackerId(row);
          const meta = persistent ? metadata.trackers[persistent] : undefined;
          const label = meta?.customName || trackerDisplayName(row, adapter.store.t, meta?.model, meta?.pairingId);
          const active = live(row);
          const curRssi = active ? (row.rssiDbm ?? null) : null;
          if (curRssi !== null) {
            entry.rssiWindow.push({ t: endMs, v: curRssi });
          }
          while (entry.rssiWindow.length && entry.rssiWindow[0].t < endMs - RSSI_MINMAX_WINDOW_MS) {
            entry.rssiWindow.shift();
          }
          let minRssi: number | null = null;
          let maxRssi: number | null = null;
          for (const item of entry.rssiWindow) {
            minRssi = minRssi === null ? item.v : Math.min(minRssi, item.v);
            maxRssi = maxRssi === null ? item.v : Math.max(maxRssi, item.v);
          }
          const curLoss = active ? percent(row.packetLossPct) : null;
          // Detect TPS-relative packet loss spikes (upstream: lost >= 3 && lossRatio >= 0.25) and outages.
          const curLost = row.totalPacketsLost ?? row.packetsLost ?? entry.lastLost;
          const curRecv = row.totalPacketsReceived ?? row.packetsReceived ?? entry.lastRecv;
          const deltaLost = curLost >= entry.lastLost ? curLost - entry.lastLost : curLost;
          const deltaRecv = curRecv >= entry.lastRecv ? curRecv - entry.lastRecv : curRecv;
          entry.lastLost = curLost;
          entry.lastRecv = curRecv;
          const deltaTotal = deltaLost + deltaRecv;
          if (deltaTotal > 0 || deltaLost > 0) {
            if (deltaLost >= 3 && deltaTotal > 0 && deltaLost / deltaTotal >= 0.25) {
              entry.gapEvents.push({
                endMs,
                durationMs: Math.max(DONGLE_SAMPLE_MS, Math.min(span, endMs - entry.lastLossChangeMs)),
                packetsLost: deltaLost,
              });
            }
            entry.lastLossChangeMs = endMs;
          }
          const down = row.status.kind === "Disconnected" || (row.status.kind === "Active" && row.status.status === "TimedOut");
          if (down) entry.outageStart ??= endMs;
          else if (entry.outageStart !== null) {
            entry.gapEvents.push({ endMs, durationMs: endMs - entry.outageStart, packetsLost: 0 });
            entry.outageStart = null;
          }
          while (entry.gapEvents.length && entry.gapEvents[0].endMs < endMs - span) {
            entry.gapEvents.shift();
          }
          const events = entry.outageStart !== null
            ? [...entry.gapEvents, { endMs, durationMs: endMs - entry.outageStart, packetsLost: 0 }]
            : entry.gapEvents.slice();
          trackers.push({
            id: key,
            label,
            colorIndex: entry.colorIndex,
            rssiAvg: entry.rssiAvg(endMs, curRssi),
            rssiMin: entry.rssiMin(endMs, curRssi === null ? null : minRssi),
            rssiMax: entry.rssiMax(endMs, curRssi === null ? null : maxRssi),
            lossPct: entry.lossPct(endMs, curLoss),
            latestRssi: curRssi,
            latestLoss: curLoss,
          });
          gapLanes.push({ id: key, label, colorIndex: entry.colorIndex, events });
        }
        for (const [key, entry] of perTracker) {
          if (entry.lastSeen !== endMs) perTracker.delete(key);
        }
        publish({
          endMs,
          rssiDbm: rssi(endMs, rssiDbm),
          lossPct: loss(endMs, percent(packetLoss)),
          gapLanes,
          trackers,
        });
      }, DONGLE_SAMPLE_MS, adapter.active);
    },
    async rename(id, name) {
      await adapter.renameDongle(id, name);
      feed.refresh();
    },
  };
}
