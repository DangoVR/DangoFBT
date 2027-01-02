import { signal } from "nsh";
import type { Stop } from "./types";

export type ProtocolFamily =
  | "slimeNrfCustom" | "slimeNrfV3" | "slimeNrfLegacy" | "slimeNrfUsbDirect"
  | "espWifi" | "uf2Bootloader" | "openDfuBootloader" | { readonly external: string };

export type BootloaderDeviceKind = "uf2" | "openDfu";

type RadioAddress = readonly [number, number, number, number, number, number];
type ReceiverId = { readonly family: ProtocolFamily; readonly serial: string };
type VolumeId = { readonly kind: BootloaderDeviceKind; readonly volumeIdentity: string };
type DirectSerial = { readonly portId: string; readonly portGen: number; readonly identity: string };

export type ManagedDeviceId =
  | { readonly receiver: ReceiverId }
  | { readonly tracker: { readonly persistentId: string } }
  | { readonly wiredUsbTracker: { readonly identity: string; readonly portGen: number } }
  | { readonly bootloaderVolume: VolumeId };

export type FrozenTrackerTarget =
  | { readonly wireless: PairedTrackerNotice & { readonly receiverSerial: string } }
  | { readonly directSerial: DirectSerial }
  | { readonly wifiUdp: { readonly deviceId: string; readonly host: string } };

type Reason = { readonly reason: string };
type ChannelRange = { readonly min: number; readonly max: number };

export type CapabilityAvailability =
  | "available" | "requiresWiredUsb" | "requiresDesktopConsole" | "unsupported"
  | { readonly blockedByPolicy: Reason };

export interface ChannelSupport {
  readonly mainHidOut: boolean;
  readonly hidConsole: boolean;
  readonly cdcSerial: boolean;
  readonly remoteForwarded: boolean;
}

export type PairingCapability =
  | "none" | "consoleOnly" | "clearOnlyV3" | "physicalButtonOnly"
  | { readonly fullBinary: { readonly maxSlots: number } };

export type ChannelCapability = "none" | { readonly localOnly: ChannelRange } | { readonly coordinatedAll: ChannelRange };

export interface RemoteTrackerCommands extends TrackerPower {
  readonly identify: boolean;
  readonly unpair: boolean;
  readonly scanImu: boolean;
  readonly fusionReset: boolean;
  readonly calZro: boolean;
  readonly calAccel: boolean;
  readonly calGyroSens: boolean;
  readonly magToggle: boolean;
  readonly magCal: boolean;
  readonly magAuto: boolean;
  readonly tcalSettings: boolean;
  readonly tcalHeat: boolean;
  readonly resetScopes: boolean;
  readonly enterDfuUf2: boolean;
  readonly enterDfuBle: boolean;
  readonly testMode: boolean;
  readonly tdma: boolean;
  readonly meow: boolean;
}

export type ReceiverUpdateSupport =
  | { readonly selfOta: { readonly app: boolean; readonly uf2Bootloader: boolean } }
  | { readonly wiredOnly: { readonly kind: BootloaderDeviceKind; readonly reason: string | null } }
  | "none";

export interface ReceiverActions {
  readonly reboot: boolean;
  readonly enterDfu: boolean;
  readonly clearAllPairings: boolean;
  readonly relayDiag: boolean;
}

export interface ReceiverCapabilities {
  readonly family: ProtocolFamily;
  readonly channels: ChannelSupport;
  readonly pairing: PairingCapability;
  readonly channel: ChannelCapability;
  readonly rssiScan: CapabilityAvailability;
  readonly autoChannel: CapabilityAvailability;
  readonly trackerEvents: boolean;
  readonly remoteTrackerCommands: RemoteTrackerCommands;
  readonly firmwareUpdate: ReceiverUpdateSupport;
  readonly actions: ReceiverActions;
  readonly extensions?: Readonly<Record<string, unknown>>;
}

export type TrackerLinkKind =
  | { readonly wirelessViaReceiver: { readonly receiverSerial: string; readonly slot: number } }
  | { readonly directUsb: { readonly portId: string } }
  | { readonly wifiUdp: { readonly host: string } }
  | "external";

export interface TrackerPower {
  readonly womSleep: boolean;
  readonly womTimeout: boolean;
  readonly shutdown: boolean;
  readonly reboot: boolean;
}

export interface TrackerCalibrations {
  readonly zro: CapabilityAvailability;
  readonly accel18pose: CapabilityAvailability;
  readonly gyroSensAuto: CapabilityAvailability;
  readonly gyroSensManual: CapabilityAvailability;
  readonly magCal: CapabilityAvailability;
  readonly magToggle: CapabilityAvailability;
  readonly magOnline: CapabilityAvailability;
  readonly tcalSettings: CapabilityAvailability;
  readonly tcalHeat: CapabilityAvailability;
  readonly tcalDumpChart: CapabilityAvailability;
}

export interface TrackerResets {
  readonly zro: boolean;
  readonly acc: boolean;
  readonly bat: boolean;
  readonly mag: boolean;
  readonly tcal: boolean;
  readonly fusion: boolean;
  readonly factoryReset: boolean;
}

export interface TrackerUpdateSupport {
  readonly esbApp: boolean;
  readonly esbBootloader: boolean;
  readonly uf2: CapabilityAvailability;
  readonly espArduinoOta: CapabilityAvailability;
  readonly espSerial: CapabilityAvailability;
}

export interface DfuSupport {
  readonly uf2: boolean;
  readonly ble: boolean;
}

export interface TrackerDebugSupport {
  readonly testMode: boolean;
  readonly tdma: boolean;
  readonly meow: boolean;
}

export interface TrackerCapabilities {
  readonly family: ProtocolFamily;
  readonly link: TrackerLinkKind;
  readonly identify: boolean;
  readonly power: TrackerPower;
  readonly scanImu: boolean;
  readonly unpair: boolean;
  readonly forget: boolean;
  readonly calibrations: TrackerCalibrations;
  readonly resets: TrackerResets;
  readonly firmwareUpdate: TrackerUpdateSupport;
  readonly enterDfu: DfuSupport;
  readonly debug: TrackerDebugSupport;
  readonly wifiProvisioning: boolean;
  readonly extensions?: Readonly<Record<string, unknown>>;
}

export interface DeviceManagementSnapshot {
  readonly receivers: readonly ReceiverManagementSnapshot[];
  readonly trackers: readonly TrackerManagementSnapshot[];
  readonly untrackedDevices: readonly UntrackedDeviceSnapshot[];
}

export interface ReceiverManagementSnapshot {
  readonly serial: string;
  readonly dongleId?: string | null;
  readonly pairedSlotCount?: number | null;
  readonly lastPaired?: readonly PairedTrackerNotice[];
  readonly online: boolean;
  readonly firmwareVersion: string | null;
  readonly capabilities: ReceiverCapabilities;
  readonly pairing: PairingSessionSnapshot;
  readonly channel: ChannelStateSnapshot;
  readonly rssiScan: RssiScanSnapshot;
}

export interface TrackerManagementSnapshot {
  readonly persistentId: string;
  readonly online: boolean;
  readonly firmwareVersion: string | null;
  readonly batteryPct: number | null;
  readonly rssiDbm: number | null;
  readonly magEnabled?: boolean | null;
  readonly capabilities: TrackerCapabilities;
  readonly target: FrozenTrackerTarget | null;
}

export type UntrackedDeviceSnapshot =
  | { readonly wiredUsbTracker: DirectSerial & { readonly capabilities: TrackerCapabilities } }
  | { readonly uf2Volume: { readonly volumeIdentity: string; readonly boardId: string | null } }
  | { readonly openDfuBootloader: { readonly identity: string; readonly portId: string } };

export interface PairedTrackerNotice {
  readonly persistentId: string;
  readonly slot: number;
  readonly rfAddr: RadioAddress;
}

export type PairingSessionSnapshot = "idle" | "completed" | "failed" | {
  readonly active: {
    readonly receiverSerial: string;
    readonly startedAtMs: number;
    readonly targetCount: number | null;
    readonly newlyPaired: readonly PairedTrackerNotice[];
  };
};

export interface ChannelStateSnapshot {
  readonly currentChannel: number | null;
  readonly autoChannel: boolean | null;
  readonly onlineTrackers: number;
}

export interface RssiChannelSample {
  readonly channel: number;
  readonly peakDbm: number;
}

interface RssiScanProgress {
  readonly channelRange: readonly [number, number] | null;
  readonly currentChannel: number | null;
  readonly samples: readonly RssiChannelSample[];
  readonly excludedChannels: readonly number[];
}

export type RssiScanSnapshot =
  | "idle"
  | { readonly scanning: RssiScanProgress }
  | { readonly complete: RssiScanProgress & { readonly recommendedChannel: number | null } }
  | { readonly failed: Reason };

export type DeviceAction =
  | { readonly receiver: { readonly receiverSerial: string; readonly action: ReceiverAction } }
  | { readonly tracker: { readonly target: FrozenTrackerTarget; readonly action: TrackerAction } };

export type CustomCommandLease = "sharedRead" | "exclusiveControl" | "exclusiveSession";

export interface CustomCommandAction {
  readonly namespace: string;
  readonly command: string;
  readonly lease: CustomCommandLease;
  readonly payload?: unknown;
}

export type CustomCommandTarget =
  | { readonly kind: "receiver"; readonly receiverSerial: string }
  | { readonly kind: "tracker"; readonly target: FrozenTrackerTarget };

export interface CustomCommandRequest {
  readonly namespace: string;
  readonly command: string;
  readonly lease?: CustomCommandLease;
  readonly payload?: unknown;
}

export type ChannelScope = "local" | "coordinatedAll";
type Toggle = { readonly enabled: boolean };
type WomTimeout = { readonly minutes: number };

export type ReceiverAction =
  | { readonly startPairing: { readonly targetCount: number | null } }
  | "stopPairing" | "clearAllPairings"
  | { readonly addPairing: { readonly rfAddr: RadioAddress } }
  | { readonly removePairing: { readonly slot: number; readonly rfAddr: RadioAddress } }
  | { readonly setChannel: { readonly scope: ChannelScope; readonly channel: number } }
  | { readonly clearChannel: { readonly scope: ChannelScope } }
  | "startRssiScan"
  | { readonly setAutoChannel: Toggle }
  | { readonly setAllTestMode: { readonly enabled: boolean; readonly tps?: number | null } }
  | "reboot" | "enterDfu" | "relayDiagnostics"
  | { readonly custom: CustomCommandAction };

export type CalibrationResetScope = "zro" | "acc" | "bat" | "mag" | "tcal";
export type TcalSetting = "compensation" | "autoSampling" | "onBoot";
export type TrackerDfuMode = "uf2" | "ble";

export type TrackerAction =
  | "identify" | "enterWomSleep" | "queryWomTimeout"
  | { readonly setWomTimeout: WomTimeout }
  | "resetWomTimeout" | "shutdown" | "reboot" | "unpair" | "forget"
  | { readonly setMagnetometer: Toggle }
  | { readonly setMagnetometerAuto: Toggle }
  | "clearMagnetometerCalibration"
  | { readonly setGyroSensitivity: { readonly xCdeg: number; readonly yCdeg: number; readonly zCdeg: number } }
  | "resetGyroSensitivity" | "scanImu" | "fusionReset"
  | { readonly resetCalibration: { readonly scopes: readonly CalibrationResetScope[] } }
  | "factoryReset"
  | { readonly setTcal: { readonly setting: TcalSetting; readonly enabled: boolean } }
  | { readonly enterDfu: { readonly mode: TrackerDfuMode } }
  | { readonly setTestMode: { readonly enabled: boolean; readonly tps?: number | null } }
  | { readonly setTdma: Toggle }
  | "meow"
  | { readonly custom: CustomCommandAction };

export type DeviceActionOutcome =
  | "dispatched"
  | "accepted"
  | "complete"
  | { readonly womTimeout: WomTimeout }
  | { readonly customPayload: { readonly namespace: string; readonly data: unknown } };

export type DeviceOperation =
  | "pairing" | "rssiScan" | "channelMigration" | "wirelessCalibration" | "wirelessOta"
  | "receiverSelfOta" | "rawCapture" | "wiredCalibration" | "deviceFirmwareUpdate" | "deviceAction"
  | "customSession";

export type DeviceActionError =
  | "notConnected" | "targetChanged" | "unsupported"
  | { readonly blockedByPolicy: Reason }
  | { readonly invalidArgument: Reason }
  | { readonly busy: { readonly operation: DeviceOperation } }
  | { readonly abortCooldown: { readonly remainingMs: number } }
  | { readonly rejected: Reason }
  | "timedOut"
  | { readonly transport: Reason };

export type DeviceActionResult = { readonly Ok: DeviceActionOutcome } | { readonly Err: DeviceActionError };

export type SensorAxis = "x" | "y" | "z";
export type SensorCalibrationKind =
  | "gyroZro" | "accel18Pose" | "magnetometerManual" | "tcalHeated"
  | { readonly gyroSensitivity: { readonly axis: SensorAxis; readonly revolutions: number } };

export type CalibrationStage =
  | "idle" | "preparing" | "dispatched" | "accepted"
  | { readonly running: { readonly phase: number; readonly detail: number } }
  | "applied" | "appliedWithStorageWarning"
  | { readonly rejected: Reason }
  | { readonly failed: Reason }
  | { readonly uncertain: Reason }
  | "observingStopped";

export interface CalibrationEvidence {
  readonly writeReceipt: boolean;
  readonly trackerAccepted: boolean;
  readonly applied: boolean;
  readonly storageWarning: boolean;
  readonly details: readonly string[];
}

export interface CalibrationSessionSnapshot {
  readonly sessionId: number;
  readonly target: FrozenTrackerTarget;
  readonly kind: SensorCalibrationKind;
  readonly stage: CalibrationStage;
  readonly observing?: boolean;
  readonly evidence: CalibrationEvidence;
}

export type FirmwareUpdateKind = "application" | "bootloader";
export type FirmwareMethod = "esbOta" | "espArduinoOta" | "uf2Single" | "uf2Batch" | "openDfu" | "espSerial";
export type FirmwareTarget =
  | { readonly tracker: FrozenTrackerTarget }
  | { readonly receiver: ReceiverId }
  | { readonly bootloaderVolume: VolumeId };

export interface FirmwareCandidateSnapshot {
  readonly target: FirmwareTarget;
  readonly method: FirmwareMethod;
  readonly kind: FirmwareUpdateKind;
  readonly boardId: string | null;
  readonly currentVersion: string | null;
  readonly firmwareDate?: string | null;
  readonly buildTime?: string | null;
  readonly bootloaderType?: string | null;
  readonly bootloaderVersion?: string | null;
  readonly firmwareSize?: number | null;
}

export type FirmwareJobState =
  | "preparing"
  | { readonly transferring: { readonly percent: number | null; readonly bytesWritten: number; readonly totalBytes: number | null } }
  | "activating" | "activationUnconfirmed" | "uf2CopyUnconfirmed" | "complete"
  | { readonly failed: Reason }
  | "cancelled";

export interface UnifiedFirmwareJob {
  readonly id: number;
  readonly candidate: FirmwareCandidateSnapshot;
  readonly state: FirmwareJobState;
}

export type RemoteFirmwareChannel = "release" | "trackerCi" | "receiverCi" | "bootloaderRelease" | "bootloaderCi";

export interface RemoteFirmwareVersion {
  readonly channel: RemoteFirmwareChannel;
  readonly id: number;
  readonly name: string;
  readonly publishedAt: string;
  readonly commit: string | null;
  readonly url: string;
}

export interface RemoteFirmwareArtifact {
  readonly version: RemoteFirmwareVersion;
  readonly kind: FirmwareUpdateKind;
  readonly name: string;
  readonly size: number;
  readonly url: string;
  readonly sha256: string | null;
  readonly matchedBoardTargets?: readonly string[];
}

export interface DownloadedFirmwareFile {
  readonly name: string;
  readonly path: string;
  readonly sha256: string;
  readonly provenance: string;
}

export interface LocalMatchResult {
  readonly path: string;
  readonly boardId: string | null;
  readonly boardTarget: string;
  readonly esbOtaKind: "tracker" | "receiver" | null;
}

export interface FirmwareSelection {
  readonly candidate: FirmwareCandidateSnapshot;
  readonly imageRef: string;
}

export interface Uf2BatchState {
  readonly active: boolean;
  readonly state: FirmwareJobState;
}

export type DfuTarget = { readonly receiver: { readonly serial: string } } | { readonly tracker: FrozenTrackerTarget };

type ThermalPair = readonly [number, number];

export interface ThermalAxisSnapshot {
  readonly raw: readonly ThermalPair[];
  readonly linear: readonly ThermalPair[];
  readonly mls: readonly ThermalPair[];
  readonly mlsBand: readonly (readonly [number, number, number])[];
  readonly extrapolationLow: readonly ThermalPair[];
  readonly extrapolationHigh: readonly ThermalPair[];
  readonly statistics: {
    readonly linearSlope: number | null;
    readonly linearResidualSumSquares: number | null;
    readonly mlsResidualSumSquares: number | null;
    readonly adjacentSlopeRange: ThermalPair | null;
    readonly biasRange: number;
  };
}

export interface ThermalDumpAnalysisSnapshot {
  readonly temperatureRangeC: ThermalPair | null;
  readonly slotIndices: readonly number[];
  readonly axes: readonly [ThermalAxisSnapshot, ThermalAxisSnapshot, ThermalAxisSnapshot];
}

export interface DeviceManagementBridge {
  inspect(): Promise<DeviceManagementSnapshot>;
  /** Delivers the current snapshot first, then subsequent changes. */
  onSnapshot(listener: (snapshot: DeviceManagementSnapshot) => void): Stop;
  executeAction(action: DeviceAction): Promise<DeviceActionOutcome>;
  executeBatchActions(targets: readonly FrozenTrackerTarget[], action: TrackerAction): Promise<readonly DeviceActionResult[]>;
  startCalibration(target: FrozenTrackerTarget, kind: SensorCalibrationKind): Promise<CalibrationSessionSnapshot>;
  pollCalibration(sessionId: number): Promise<CalibrationSessionSnapshot>;
  stopCalibrationObservation(sessionId: number): Promise<CalibrationSessionSnapshot>;
  readDirectTcalDump(target: FrozenTrackerTarget): Promise<string>;
  analyzeTcalDump(text: string): Promise<ThermalDumpAnalysisSnapshot>;
  exportTcalSvg(text: string, path: string): Promise<void>;
  discoverFirmware(): Promise<readonly FirmwareCandidateSnapshot[]>;
  refreshFirmware?(receiverSerial?: string | null): Promise<readonly FirmwareCandidateSnapshot[]>;
  listRemoteVersions(channel: RemoteFirmwareChannel): Promise<readonly RemoteFirmwareVersion[]>;
  listRemoteArtifacts(version: RemoteFirmwareVersion): Promise<readonly RemoteFirmwareArtifact[]>;
  downloadRemoteFirmware(artifact: RemoteFirmwareArtifact): Promise<readonly DownloadedFirmwareFile[]>;
  stageLocalFirmware(candidate: FirmwareCandidateSnapshot, path: string): Promise<string>;
  discardFirmwareImage?(imageRef: string): Promise<boolean>;
  matchLocalFirmwareBatch(paths: readonly string[], kind: FirmwareUpdateKind): Promise<readonly LocalMatchResult[]>;
  enqueueFirmware(selections: readonly FirmwareSelection[]): Promise<readonly number[]>;
  firmwareJobs(): Promise<readonly UnifiedFirmwareJob[]>;
  cancelFirmwareJob(jobId: number): Promise<void>;
  reconcileFirmwareActivation(jobId: number): Promise<FirmwareJobState>;
  enterDfu(target: DfuTarget): Promise<DeviceActionOutcome>;
  exitUf2Dfu(volumeIdentity: string): Promise<FirmwareJobState>;
  startUf2Batch(selection: FirmwareSelection): Promise<Uf2BatchState>;
  stopUf2Batch(): Promise<void>;
  uf2BatchStatus(): Promise<Uf2BatchState | null>;
  hasActiveFirmwareJobs(): Promise<boolean>;
}

const deepFrozenSnapshots = new WeakSet<object>();

function deepFreezeInPlace(node: unknown, seen: Set<object>): void {
  if (node === null || typeof node !== "object" || seen.has(node)) return;
  seen.add(node);
  if (Array.isArray(node)) {
    for (let i = 0; i < node.length; i++) {
      deepFreezeInPlace(node[i], seen);
    }
  } else {
    for (const key of Object.keys(node)) {
      deepFreezeInPlace((node as Record<string, unknown>)[key], seen);
    }
  }
  Object.freeze(node);
}

/**
 * Recursively freezes a freshly materialized native snapshot in place and marks it so
 * plugin facades can expose it read-only without deep-cloning the entire tree again.
 */
export function markDeepFrozen<T>(value: T): T {
  if (value !== null && typeof value === "object") {
    deepFreezeInPlace(value, new Set());
    deepFrozenSnapshots.add(value);
  }
  return value;
}

export function isDeepFrozen(value: unknown): boolean {
  return value !== null && typeof value === "object" && deepFrozenSnapshots.has(value);
}

export interface DeviceManagementController extends Omit<DeviceManagementBridge, "onSnapshot" | "firmwareJobs" | "hasActiveFirmwareJobs"> {
  snapshot(): DeviceManagementSnapshot | undefined;
  firmwareCandidates(): readonly FirmwareCandidateSnapshot[];
  discardFirmwareImage(imageRef: string): Promise<boolean>;
  refreshFirmware(receiverSerial?: string | null): Promise<readonly FirmwareCandidateSnapshot[]>;
  firmwareJobs(): readonly UnifiedFirmwareJob[];
  firmwareJobsStale(): boolean;
  activeCalibration(): CalibrationSessionSnapshot | undefined;
  busy(): boolean;
  error(): string | null;
  receiverBySerial(serial: string): ReceiverManagementSnapshot | undefined;
  trackerByPersistentId(id: string): TrackerManagementSnapshot | undefined;
  hasActiveFirmwareJobs(): boolean;
  refreshFirmwareJobs(): Promise<readonly UnifiedFirmwareJob[]>;
  invokeCustom(target: CustomCommandTarget, req: CustomCommandRequest): Promise<DeviceActionOutcome>;
  subscribeSnapshot(listener: (snapshot: DeviceManagementSnapshot | undefined) => void): Stop;
  setPollingPaused?(paused: boolean): void;
  dispose(): void;
}

export function createDeviceManagementController(bridge: DeviceManagementBridge): DeviceManagementController {
  const snapshot = signal<DeviceManagementSnapshot | undefined>(undefined);
  const candidates = signal<readonly FirmwareCandidateSnapshot[]>([]);
  const jobs = signal<readonly UnifiedFirmwareJob[]>([]);
  const jobsStale = signal(false);
  const activeJobs = signal(false);
  const calibration = signal<CalibrationSessionSnapshot | undefined>(undefined);
  const busy = signal(false);
  const error = signal<string | null>(null);
  let pending = 0;
  let disposed = false;
  let snapshotRevision = 0;
  let inspectRevision = 0;
  let discoveryRevision = 0;
  let jobsRevision = 0;
  let calibrationRevision = 0;

  const snapshotListeners = new Set<(value: DeviceManagementSnapshot | undefined) => void>();
  function publishSnapshot(value: DeviceManagementSnapshot) {
    snapshot.set(value);
    for (const listener of Array.from(snapshotListeners)) {
      try {
        listener(value);
      } catch {
        // One failing subscriber must not break remaining listeners or the controller.
      }
    }
  }

  let pollingPaused = false;
  let stop: Stop | null = null;
  function attachSnapshotStream() {
    if (disposed || stop) return;
    stop = bridge.onSnapshot((value) => {
      if (disposed) return;
      snapshotRevision++;
      publishSnapshot(value);
    });
  }
  attachSnapshotStream();

  async function request<T>(send: () => Promise<T>, receive?: (value: T) => void): Promise<T> {
    if (disposed) throw new Error("Device management controller disposed");
    if (pending++ === 0) busy.set(true);
    try {
      const value = await send();
      if (!disposed) receive?.(value);
      return value;
    } finally {
      if (--pending === 0 && !disposed) busy.set(false);
    }
  }

  function readCandidates(send: () => Promise<readonly FirmwareCandidateSnapshot[]>) {
    const revision = ++discoveryRevision;
    return request(send, (value) => {
      if (revision === discoveryRevision) candidates.set(value);
    }).catch(cause => {
      if (!disposed && revision === discoveryRevision) candidates.set([]);
      throw cause;
    });
  }

  function refreshFirmwareJobs() {
    const revision = ++jobsRevision;
    return request(async () => {
      const [rows, active] = await Promise.all([bridge.firmwareJobs(), bridge.hasActiveFirmwareJobs()]);
      if (!disposed && revision === jobsRevision) {
        jobs.set(rows);
        activeJobs.set(active);
        jobsStale.set(false);
      }
      return rows;
    }).catch(cause => {
      if (!disposed && revision === jobsRevision) jobsStale.set(true);
      throw cause;
    });
  }

  function firmwareCommand<T>(send: () => Promise<T>): Promise<T> {
    return request(async () => {
      const result = await send();
      // A failed queue refresh must not cause a retry of the accepted command.
      if (!disposed) await refreshFirmwareJobs().catch(() => undefined);
      return result;
    });
  }

  function observe(send: () => Promise<CalibrationSessionSnapshot>) {
    const revision = ++calibrationRevision;
    return request(send, (value) => {
      if (revision === calibrationRevision) calibration.set(value);
    });
  }

  return {
    snapshot: () => snapshot(),
    firmwareCandidates: () => candidates(),
    firmwareJobs: () => jobs(),
    firmwareJobsStale: () => jobsStale(),
    activeCalibration: () => calibration(),
    busy: () => busy(),
    error: () => error(),
    receiverBySerial: (serial) => snapshot()?.receivers.find((receiver) => receiver.serial === serial),
    trackerByPersistentId: (id) => snapshot()?.trackers.find((tracker) => tracker.persistentId === id),
    hasActiveFirmwareJobs: () => activeJobs(),
    inspect() {
      const revision = ++inspectRevision;
      const snapshotAtStart = snapshotRevision;
      return request(() => bridge.inspect(), (value) => {
        if (revision !== inspectRevision) return;
        if (snapshotAtStart === snapshotRevision) publishSnapshot(value);
        error.set(null);
      }).catch(cause => {
        if (!disposed && revision === inspectRevision) error.set(cause instanceof Error ? cause.message : String(cause));
        throw cause;
      });
    },
    executeAction: (action) => request(() => bridge.executeAction(action)),
    executeBatchActions: (targets, action) => request(() => bridge.executeBatchActions(targets, action)),
    invokeCustom(target, req) {
      const custom: CustomCommandAction = {
        namespace: req.namespace,
        command: req.command,
        lease: req.lease ?? "exclusiveControl",
        ...(req.payload !== undefined ? { payload: req.payload } : {}),
      };
      return request(() =>
        bridge.executeAction(
          target.kind === "receiver"
            ? { receiver: { receiverSerial: target.receiverSerial, action: { custom } } }
            : { tracker: { target: target.target, action: { custom } } },
        ),
      );
    },
    subscribeSnapshot(listener) {
      if (disposed) return () => {};
      snapshotListeners.add(listener);
      try {
        listener(snapshot());
      } catch {
        // Ignore synchronous error during initial snapshot delivery.
      }
      return () => {
        snapshotListeners.delete(listener);
      };
    },
    startCalibration: (target, kind) => observe(() => bridge.startCalibration(target, kind)),
    pollCalibration: (id) => observe(() => bridge.pollCalibration(id)),
    stopCalibrationObservation: (id) => observe(() => bridge.stopCalibrationObservation(id)),
    readDirectTcalDump: (target) => request(() => bridge.readDirectTcalDump(target)),
    analyzeTcalDump: (text) => request(() => bridge.analyzeTcalDump(text)),
    exportTcalSvg: (text, path) => request(() => bridge.exportTcalSvg(text, path)),
    discoverFirmware: () => readCandidates(() => bridge.discoverFirmware()),
    refreshFirmware: (receiverSerial) => readCandidates(() =>
      bridge.refreshFirmware ? bridge.refreshFirmware(receiverSerial ?? null) : bridge.discoverFirmware()),
    listRemoteVersions: (channel) => request(() => bridge.listRemoteVersions(channel)),
    listRemoteArtifacts: (version) => request(() => bridge.listRemoteArtifacts(version)),
    downloadRemoteFirmware: (artifact) => request(() => bridge.downloadRemoteFirmware(artifact)),
    stageLocalFirmware: (candidate, path) => request(() => bridge.stageLocalFirmware(candidate, path)),
    discardFirmwareImage: imageRef => bridge.discardFirmwareImage?.(imageRef) ?? Promise.resolve(false),
    matchLocalFirmwareBatch: (paths, kind) => request(() => bridge.matchLocalFirmwareBatch(paths, kind)),
    enqueueFirmware: (selections) => firmwareCommand(() => bridge.enqueueFirmware(selections)),
    refreshFirmwareJobs,
    cancelFirmwareJob: (id) => firmwareCommand(() => bridge.cancelFirmwareJob(id)),
    reconcileFirmwareActivation: (id) => firmwareCommand(() => bridge.reconcileFirmwareActivation(id)),
    enterDfu: (target) => request(() => bridge.enterDfu(target)),
    exitUf2Dfu: (identity) => request(() => bridge.exitUf2Dfu(identity)),
    startUf2Batch: (selection) => firmwareCommand(() => bridge.startUf2Batch(selection)),
    stopUf2Batch: () => firmwareCommand(() => bridge.stopUf2Batch()),
    uf2BatchStatus: () => request(() => bridge.uf2BatchStatus()),
    setPollingPaused(paused) {
      if (disposed || paused === pollingPaused) return;
      pollingPaused = paused;
      if (paused) {
        stop?.();
        stop = null;
      } else {
        attachSnapshotStream();
      }
    },
    dispose() {
      if (disposed) return;
      disposed = true;
      snapshotListeners.clear();
      stop?.();
      stop = null;
      busy.set(false);
    },
  };
}
