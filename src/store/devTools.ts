import { signal } from "nsh";

export type HidLogCategory = "pose" | "info" | "status" | "registration" | "command" | "commandAck"
  | "trackerEvent" | "firmwareInfo" | "ota" | "console" | "other";

export interface HidLogEntry {
  readonly seq: number;
  readonly elapsedUs: number;
  readonly receiverSerial: string | null;
  readonly connectionId: number;
  readonly interface: "main" | "raw" | "console";
  readonly direction: "in" | "out";
  readonly hex: string;
  readonly decoded?: readonly string[];
  readonly error: string | null;
  readonly summaries: readonly { readonly category: HidLogCategory; readonly trackerSlot: number | null }[];
}

export interface HidLogSnapshot {
  readonly entries: readonly HidLogEntry[];
  readonly total: number;
  readonly dropped: number;
  readonly recording: boolean;
}

export interface HidLogFilter {
  readonly receiverSerial: string | null;
  readonly trackerSlot: number | null;
  readonly category: HidLogCategory | null;
  readonly direction: HidLogEntry["direction"] | null;
  readonly afterSeq: number;
  readonly limit: number;
}

export interface HidLogStats {
  readonly records: number;
  readonly reports: number;
  readonly bytes: number;
  readonly dropped: number;
  readonly sources: number;
}

export type RawCaptureTarget =
  | { readonly single: number }
  | { readonly allPaired: { readonly rateHz: number } };

export interface RawCaptureSource {
  readonly transport: "hid" | "cdc";
  readonly serial: string;
}

type Triple = readonly [number, number, number];

export interface RawPreviewPoint {
  readonly tSec: number;
  readonly gyro: { readonly RatesDps: Triple } | { readonly IntegratedQuat: readonly [number, number, number, number] };
  readonly accelG: Triple | null;
  readonly magGauss: Triple | null;
  readonly rawAccelMagG: number | null;
  readonly tempC: number | null;
}

export interface RawTrackPreview {
  readonly slot: number;
  readonly rfAddress: string;
  readonly sampleCount: number;
  readonly points: readonly RawPreviewPoint[];
}

export interface RawCapturePreview {
  readonly sampleCount: number;
  readonly tracks: readonly RawTrackPreview[];
  readonly warnings: readonly string[];
  readonly error: string | null;
}

export interface RawCaptureSummary {
  readonly path: string;
  readonly sampleCount: number;
  readonly trackCount: number;
  readonly warnings: readonly string[];
}

export type GyroMode = "none" | "bias" | "thermal";

export interface VqfParams {
  readonly tauAcc: number;
  readonly tauMag: number;
  readonly biasClip: number;
  readonly biasSigmaInit: number;
  readonly biasForgettingTime: number;
  readonly biasSigmaMotion: number;
  readonly biasSigmaRest: number;
  readonly biasVerticalForgettingFactor: number;
  readonly restMinT: number;
  readonly restFilterTau: number;
  readonly restThGyr: number;
  readonly restThAcc: number;
  readonly magCurrentTau: number;
  readonly magRefTau: number;
  readonly magNormTh: number;
  readonly magDipTh: number;
  readonly magNewTime: number;
  readonly magNewFirstTime: number;
  readonly magNewMinGyr: number;
  readonly magMinUndisturbedTime: number;
  readonly magMaxRejectionTime: number;
  readonly magRejectionFactor: number;
  readonly motionBiasEstEnabled: boolean;
  readonly restBiasEstEnabled: boolean;
  readonly magDistRejectionEnabled: boolean;
}

export interface VqfSettings {
  readonly preset: { readonly name: string; readonly params: VqfParams };
  readonly accel: boolean;
  readonly mag: boolean;
  readonly gyroMode: GyroMode;
  readonly useMag: boolean;
  readonly mode9d: boolean;
  readonly rawRateHz: number | null;
  readonly gyroRateHz: number | null;
  readonly accelRateHz: number | null;
  readonly magRateHz: number | null;
}

export interface VqfTrack {
  readonly receiver: string;
  readonly slot: number;
  readonly rfAddress: string | null;
  readonly samples: number;
  readonly rawRateHz: number | null;
  readonly accelRateHz: number | null;
  readonly magRateHz: number | null;
}

export interface VqfReplaySnapshot {
  readonly generation: number;
  readonly loading: boolean;
  readonly computing: boolean;
  readonly progressPermille: number;
  readonly error: string | null;
  readonly settings: VqfSettings;
  readonly tracks: readonly VqfTrack[];
  readonly activeTrack: number | null;
  readonly frames: number;
  readonly segments: number;
  readonly durationS: number;
  readonly profile: string | null;
  readonly warnings: readonly string[];
  readonly effectiveGyroMode: GyroMode | null;
  readonly effectiveAccel: boolean;
  readonly effectiveMag: boolean;
  readonly has9d: boolean;
  readonly autoAbError: string | null;
  readonly exporting: boolean;
  readonly exportError: string | null;
}

export interface VqfChartPoint {
  readonly frame: number;
  readonly segment: number;
  readonly timeS: number;
  readonly eulerDeg: Triple | null;
  readonly biasDegS: Triple;
  readonly temperatureC: number | null;
  readonly magneticNormGauss: number | null;
  readonly headingDifferenceDeg: number | null;
  readonly linearAccelMagnitudeG: number | null;
  readonly rest: boolean;
  readonly magDisturbed: boolean;
}

export interface VqfDrift {
  readonly a: number;
  readonly b: number;
  readonly durationS: number;
  readonly continuous: boolean;
  readonly drift6Deg: number | null;
  readonly drift9Deg: number | null;
  readonly rate6DegMin: number | null;
  readonly rate9DegMin: number | null;
}

export interface DevToolsBridge {
  queryHidLog(filter: HidLogFilter): Promise<HidLogSnapshot>;
  exportHidLogRecent(path: string): Promise<HidLogStats>;
  startHidLogRecording(path: string): Promise<void>;
  stopHidLogRecording(): Promise<HidLogStats>;
  listRawCaptureSources(): Promise<readonly RawCaptureSource[]>;
  startRawCapture(source: RawCaptureSource, target: RawCaptureTarget, path: string): Promise<RawCapturePreview>;
  pollRawCapture(): Promise<RawCapturePreview>;
  stopRawCapture(): Promise<RawCaptureSummary>;
  loadVqfRecording(path: string): Promise<VqfReplaySnapshot>;
  pollVqfReplay(): Promise<VqfReplaySnapshot>;
  selectVqfTrack(index: number): Promise<VqfReplaySnapshot>;
  updateVqfSettings(settings: VqfSettings): Promise<VqfReplaySnapshot>;
  vqfChartPoints(maxPoints: number): Promise<readonly VqfChartPoint[]>;
  vqfDrift(...interval: [] | [a: number, b: number]): Promise<VqfDrift>;
  importVqfPreset(path: string): Promise<VqfReplaySnapshot>;
  exportVqfPreset(path: string): Promise<void>;
  exportVqfZip(path: string): Promise<void>;
}

export interface DevToolsController extends DevToolsBridge {
  hidLog(): HidLogSnapshot | null;
  hidRecordingPending?(): boolean;
  hidRecordingActive?(): boolean;
  rawCaptureSources(): readonly RawCaptureSource[];
  rawCapture(): RawCapturePreview | null;
  capturePending(): boolean;
  rawCaptureSummary(): RawCaptureSummary | null;
  rawCaptureStartedAtMs(): number | null;
  rawCaptureEndedAtMs(): number | null;
  vqfReplay(): VqfReplaySnapshot | null;
  vqfLoadPending(): boolean;
  vqfInitialSettings(): VqfSettings | null;
  vqfDraft(): VqfSettings | null;
  setVqfDraft(draft: VqfSettings | null): void;
  vqfEmptyParam(): keyof VqfParams | null;
  setVqfEmptyParam(param: keyof VqfParams | null): void;
  vqfExporting(): boolean;
  chartPoints(): readonly VqfChartPoint[];
  drift(): VqfDrift | null;
  busy(): boolean;
  error(): string | null;
  stopActiveCaptures?(): Promise<void>;
}

export function createDevToolsController(bridge: DevToolsBridge): DevToolsController {
  const hidLog = signal<HidLogSnapshot | null>(null);
  const hidRecordingActive = signal(false);
  const hidRecordingPending = signal(false);
  const sources = signal<readonly RawCaptureSource[]>([]);
  const capture = signal<RawCapturePreview | null>(null);
  const captureStartedAtMs = signal<number | null>(null);
  const captureEndedAtMs = signal<number | null>(null);
  const capturePending = signal(false);
  const exportPending = signal(false);
  const summary = signal<RawCaptureSummary | null>(null);
  const replay = signal<VqfReplaySnapshot | null>(null);
  const vqfLoadPending = signal(false);
  const vqfInitial = signal<VqfSettings | null>(null);
  const vqfDraft = signal<VqfSettings | null>(null);
  const vqfEmptyParam = signal<keyof VqfParams | null>(null);
  const chart = signal<readonly VqfChartPoint[]>([]);
  const drift = signal<VqfDrift | null>(null);
  const busy = signal(false);
  const error = signal<string | null>(null);
  let pending = 0;
  let vqfDraftRevision = 0;
  let pendingHidStart: Promise<void> | null = null;
  let pendingHidStop: Promise<HidLogStats> | null = null;
  let pendingRawStart: Promise<RawCapturePreview> | null = null;
  let pendingRawStop: Promise<RawCaptureSummary> | null = null;
  let activeShutdownPromise: Promise<void> | null = null;
  let pendingVqfLoad: {
    readonly draftRevisionAtStart: number;
    readonly draftAtStart: VqfSettings | null;
    readonly emptyParamAtStart: keyof VqfParams | null;
    active: boolean;
  } | null = null;
  const latest = { log: 0, hidRecord: 0, sources: 0, capture: 0, replay: 0, chart: 0, drift: 0, file: 0 };

  async function request<T>(key: keyof typeof latest, run: () => Promise<T>, apply?: (value: T) => void,
    failed?: () => void): Promise<T> {
    const id = ++latest[key];
    if (pending++ === 0) busy.set(true);
    error.set(null);
    try {
      const value = await run();
      if (id === latest[key]) apply?.(value);
      return value;
    } catch (cause) {
      if (id === latest[key]) {
        failed?.();
        error.set(cause instanceof Error ? cause.message : String(cause));
      }
      throw cause;
    } finally {
      if (--pending === 0) busy.set(false);
    }
  }

  async function captureCommand<T>(run: () => Promise<T>, apply: (value: T) => void) {
    if (capturePending()) throw new Error("Raw capture command in progress");
    capturePending.set(true);
    try {
      const value = await request("capture", run);
      apply(value);
      return value;
    } finally {
      capturePending.set(false);
    }
  }

  function recording(active: boolean) {
    const log = hidLog();
    if (log) hidLog.set({ ...log, recording: active });
  }

  function isRawCaptureActive(): boolean {
    return capture() !== null
      || (captureStartedAtMs() !== null && captureEndedAtMs() === null);
  }

  function stopHidLogRecordingImpl(): Promise<HidLogStats> {
    if (pendingHidStop) return pendingHidStop;
    const run = (async () => {
      try {
        return await request("hidRecord", () => bridge.stopHidLogRecording());
      } finally {
        latest.log++;
        hidRecordingActive.set(false);
        recording(false);
      }
    })();
    const tracked = run.finally(() => {
      if (pendingHidStop === tracked) pendingHidStop = null;
    });
    pendingHidStop = tracked;
    return tracked;
  }

  function stopRawCaptureImpl(): Promise<RawCaptureSummary> {
    if (capturePending()) return Promise.reject(new Error("Raw capture command in progress"));
    const run = captureCommand(async () => {
      try {
        return await bridge.stopRawCapture();
      } finally {
        capture.set(null);
        captureStartedAtMs.set(null);
        captureEndedAtMs.set(null);
      }
    }, value => summary.set(value));
    const tracked = run.finally(() => {
      if (pendingRawStop === tracked) pendingRawStop = null;
    });
    pendingRawStop = tracked;
    return tracked;
  }

  function stopActiveCaptures(): Promise<void> {
    if (activeShutdownPromise) return activeShutdownPromise;
    const run = (async () => {
      const failures: string[] = [];
      let hidStopAttempted = false;
      let rawStopAttempted = false;
      for (let pass = 0; pass < 4; pass++) {
        const hidStartToAwait = pendingHidStart;
        const rawStartToAwait = pendingRawStart;
        const needHid = !hidStopAttempted
          && (hidStartToAwait !== null || pendingHidStop !== null || hidRecordingActive() || hidLog()?.recording === true);
        const needRaw = !rawStopAttempted
          && (rawStartToAwait !== null || pendingRawStop !== null || isRawCaptureActive());
        if (!needHid && !needRaw) break;

        const tasks: Promise<void>[] = [];
        if (needHid) {
          tasks.push((async () => {
            if (hidStartToAwait) {
              try {
                await hidStartToAwait;
              } catch {
                // Failed start leaves no active HID recording to stop.
              }
            }
            if (pendingHidStop) {
              hidStopAttempted = true;
              await pendingHidStop;
              return;
            }
            if (hidRecordingActive() || hidLog()?.recording === true) {
              hidStopAttempted = true;
              await stopHidLogRecordingImpl();
            }
          })());
        }
        if (needRaw) {
          tasks.push((async () => {
            if (rawStartToAwait) {
              try {
                await rawStartToAwait;
              } catch {
                // Failed start leaves no active raw capture to stop.
              }
            }
            if (pendingRawStop) {
              rawStopAttempted = true;
              await pendingRawStop;
              return;
            }
            if (isRawCaptureActive()) {
              rawStopAttempted = true;
              await stopRawCaptureImpl();
            }
          })());
        }

        const results = await Promise.allSettled(tasks);
        for (const res of results) {
          if (res.status === "rejected") {
            failures.push(res.reason instanceof Error ? res.reason.message : String(res.reason));
          }
        }
      }
      if (failures.length > 0) {
        const combined = failures.join("; ");
        error.set(combined);
        throw new Error(combined);
      }
    })();
    const tracked = run.finally(() => {
      if (activeShutdownPromise === tracked) activeShutdownPromise = null;
    });
    activeShutdownPromise = tracked;
    return tracked;
  }

  function updateReplay(
    run: () => Promise<VqfReplaySnapshot>,
    opening = false,
    loadTxn?: {
      readonly draftRevisionAtStart: number;
      readonly draftAtStart: VqfSettings | null;
      readonly emptyParamAtStart: keyof VqfParams | null;
      active: boolean;
    },
  ) {
    return request(
      "replay",
      run,
      next => {
        const prev = replay();
        if (opening || prev?.generation !== next.generation || prev.activeTrack !== next.activeTrack
          || prev.settings.mode9d !== next.settings.mode9d) {
          latest.chart++;
          latest.drift++;
          chart.set([]);
          drift.set(null);
        }
        if (pendingVqfLoad?.active) {
          if (!next.loading && !next.error && next.frames > 0) {
            const txn = pendingVqfLoad;
            txn.active = false;
            pendingVqfLoad = null;
            vqfLoadPending.set(false);
            vqfInitial.set(next.settings);
            if (vqfDraftRevision === txn.draftRevisionAtStart) {
              vqfDraft.set(null);
              vqfEmptyParam.set(null);
            }
          } else if (!next.loading && (next.error !== null || !next.computing)) {
            pendingVqfLoad.active = false;
            pendingVqfLoad = null;
            vqfLoadPending.set(false);
          }
        } else if (vqfInitial() === null && !next.loading && !next.error && next.frames > 0) {
          vqfInitial.set(next.settings);
        }
        replay.set(next);
      },
      () => {
        if (loadTxn && pendingVqfLoad === loadTxn) {
          loadTxn.active = false;
          pendingVqfLoad = null;
          vqfLoadPending.set(false);
        }
      },
    );
  }

  return {
    hidLog: () => hidLog(),
    hidRecordingPending: () => hidRecordingPending(),
    hidRecordingActive: () => hidRecordingActive(),
    rawCaptureSources: () => sources(),
    rawCapture: () => capture(),
    capturePending: () => capturePending(),
    rawCaptureSummary: () => summary(),
    rawCaptureStartedAtMs: () => captureStartedAtMs(),
    rawCaptureEndedAtMs: () => captureEndedAtMs(),
    vqfReplay: () => replay(),
    vqfLoadPending: () => vqfLoadPending(),
    vqfInitialSettings: () => vqfInitial(),
    vqfDraft: () => vqfDraft(),
    setVqfDraft: draft => {
      vqfDraftRevision += 1;
      vqfDraft.set(draft);
    },
    vqfEmptyParam: () => vqfEmptyParam(),
    setVqfEmptyParam: param => vqfEmptyParam.set(param),
    vqfExporting: () => exportPending() || !!replay()?.exporting,
    chartPoints: () => chart(),
    drift: () => drift(),
    busy: () => busy(),
    error: () => error(),
    stopActiveCaptures,
    queryHidLog: filter => request("log", () => bridge.queryHidLog(filter), value => {
      hidLog.set(value);
      hidRecordingActive.set(value.recording);
    }),
    exportHidLogRecent: path => request("file", () => bridge.exportHidLogRecent(path)),
    startHidLogRecording: path => {
      hidRecordingPending.set(true);
      const run = request("hidRecord", () => bridge.startHidLogRecording(path), () => {
        hidRecordingActive.set(true);
        recording(true);
      });
      const tracked = run.finally(() => {
        if (pendingHidStart === tracked) {
          pendingHidStart = null;
          hidRecordingPending.set(false);
        }
      });
      pendingHidStart = tracked;
      return tracked;
    },
    stopHidLogRecording: stopHidLogRecordingImpl,
    listRawCaptureSources: () => request("sources", () => bridge.listRawCaptureSources(),
      value => sources.set(value), () => sources.set([])),
    startRawCapture: (source, target, path) => {
      if (capturePending()) return Promise.reject(new Error("Raw capture command in progress"));
      const run = captureCommand(() => bridge.startRawCapture(source, target, path), value => {
        summary.set(null);
        capture.set(value);
        captureStartedAtMs.set(value.error ? null : Date.now());
        captureEndedAtMs.set(null);
      });
      const tracked = run.finally(() => {
        if (pendingRawStart === tracked) pendingRawStart = null;
      });
      pendingRawStart = tracked;
      return tracked;
    },
    pollRawCapture: () => capturePending()
      ? Promise.reject(new Error("Raw capture command in progress"))
      : request("capture", () => bridge.pollRawCapture(), value => {
          capture.set(value);
          if (value.error) {
            if (captureStartedAtMs() !== null && captureEndedAtMs() === null) {
              captureEndedAtMs.set(Date.now());
            }
          } else if (captureStartedAtMs() === null) {
            captureStartedAtMs.set(Date.now());
            captureEndedAtMs.set(null);
          }
        }),
    stopRawCapture: stopRawCaptureImpl,
    loadVqfRecording: path => {
      const loadTxn = {
        draftRevisionAtStart: vqfDraftRevision,
        draftAtStart: vqfDraft(),
        emptyParamAtStart: vqfEmptyParam(),
        active: true,
      };
      pendingVqfLoad = loadTxn;
      vqfLoadPending.set(true);
      return updateReplay(() => bridge.loadVqfRecording(path), true, loadTxn);
    },
    pollVqfReplay: () => updateReplay(() => bridge.pollVqfReplay()),
    selectVqfTrack: index => updateReplay(() => bridge.selectVqfTrack(index)),
    updateVqfSettings: settings => updateReplay(() => bridge.updateVqfSettings(settings)),
    vqfChartPoints: max => request("chart", () => bridge.vqfChartPoints(max), value => chart.set(value)),
    vqfDrift: (...interval) => request("drift", () => bridge.vqfDrift(...interval), value => drift.set(value)),
    importVqfPreset: path => updateReplay(() => bridge.importVqfPreset(path)),
    exportVqfPreset: path => request("file", () => bridge.exportVqfPreset(path)),
    exportVqfZip: async path => {
      exportPending.set(true);
      try {
        await request("file", () => bridge.exportVqfZip(path));
        const snapshot = replay();
        if (snapshot) replay.set({ ...snapshot, exporting: true, exportError: null });
      } finally {
        exportPending.set(false);
      }
    },
  };
}
