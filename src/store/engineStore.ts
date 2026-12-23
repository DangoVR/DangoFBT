import { batch, computed, signal, untracked, type Signal } from "nsh";
import type { HidForwardController, HidForwardStatus } from "./hidForward";
import { DEFAULT_THEME_ID, normalizeThemeId } from "../themes/presets";
import {
  trackerKeyId,
  type AssignmentSwap, type Bone, type CommandReceipt, type DongleSummary, type FluentArgs, type GlovePhase, type OverviewDelta,
  type OverviewRevisions, type ProfileEpoch, type ResetKind, type Revision, type DangoFbtNativeBridge,
  type Stop, type TrackerKey, type TrackerKeyId, type TrackerSummary,
  type ThemeId, type Translate, type UiLocaleSpan, type UiState,
} from "./types";

const EMPTY_DONGLES: readonly DongleSummary[] = [];
const FALLBACK_LOCALES: readonly string[] = ["en", "zh-Hans"];
type TrackerCell = Signal<TrackerSummary>;

export interface EngineStore {
  readonly hidForward?: HidForwardController;
  applyDelta: (delta: OverviewDelta) => void;
  tracker: (key: TrackerKey | TrackerKeyId) => TrackerSummary | undefined;
  trackerKeys: () => readonly TrackerKeyId[];
  trackersByKey: () => ReadonlyMap<TrackerKeyId, TrackerSummary>;
  dongles: () => readonly DongleSummary[];
  activeSettingsProfile: () => string | null;
  activeUserProfile: () => string | null;
  profileEpoch: () => ProfileEpoch | null;
  checklistBits: () => number;
  checklistChecking?: () => boolean;
  acceptedRevision: () => Revision | null;
  appliedRevision: () => Revision | null;
  durableRevision: () => Revision | null;
  revisions: () => OverviewRevisions | null;
  trackingPaused: () => boolean;
  continuousCalibrationBypassed?: () => boolean;
  bvhRecording: () => boolean;
  bvhError?: () => string | null;
  steamvrRunning?: () => boolean;
  steamvrExitSeq?: () => number;
  nativeHandMissing?: () => number;
  linuxUdevRulesMissing?: () => boolean;
  themeId: () => UiState["themeId"];
  locale: () => string;
  fastMode: () => boolean;
  availableLocales: () => readonly string[];
  setThemeId: (themeId: ThemeId) => void;
  setLocale: (locale: string) => void;
  setFastMode: (enabled: boolean) => void;
  t: Translate;
  tRich: (key: string, args?: FluentArgs) => readonly UiLocaleSpan[];
  requestReset: (reset: ResetKind) => Promise<CommandReceipt>;
  calibrateGlove: (phase: GlovePhase, epoch: ProfileEpoch) => Promise<CommandReceipt>;
  /** For a retained assignment draft, pass the epoch captured when the draft was opened. */
  assignTracker: (tracker: TrackerKey, bone: Bone | null, epoch?: ProfileEpoch | null) => Promise<CommandReceipt>;
  swapTrackerAssignments: (swap: AssignmentSwap) => Promise<CommandReceipt>;
  /** Unassigns all trackers and restores any hardware/driver intended roles. */
  resetTrackerAssignments?: (epoch?: ProfileEpoch | null) => Promise<CommandReceipt>;
  setPauseTracking: (paused: boolean) => Promise<CommandReceipt>;
  switchSettingsProfile: (profile: string) => Promise<CommandReceipt>;
  switchUserProfile: (profile: string) => Promise<CommandReceipt>;
  /** When starting, use the file path chosen by the caller. Stopping needs no path. */
  toggleBvhRecording: (path?: string) => Promise<CommandReceipt>;
  startHeightCalibration: () => Promise<CommandReceipt>;
  recenterMocap: () => Promise<CommandReceipt>;
  dispose: () => void;
}

/** Mirrors native events without optimistically mutating Rust-owned session state. */
export function createEngineStore(bridge: DangoFbtNativeBridge): EngineStore {
  const trackerIndex = signal<ReadonlyMap<TrackerKeyId, TrackerCell>>(new Map());
  const trackerKeys = computed<readonly TrackerKeyId[]>(() => [...trackerIndex().keys()]);
  const trackersByKey = computed<ReadonlyMap<TrackerKeyId, TrackerSummary>>(() => {
    const rows = new Map<TrackerKeyId, TrackerSummary>();
    for (const [key, row] of trackerIndex()) rows.set(key, row());
    return rows;
  });
  // Keyed rows can follow their own signal; a telemetry update need not invalidate siblings.
  const tracker = (key: TrackerKey | TrackerKeyId) =>
    trackerIndex().get(typeof key === "string" ? key : trackerKeyId(key))?.();

  const dongles = signal<readonly DongleSummary[]>(EMPTY_DONGLES);
  const activeSettingsProfile = signal<string | null>(null);
  const activeUserProfile = signal<string | null>(null);
  const profileEpoch = signal<ProfileEpoch | null>(null);
  const checklistBits = signal(0);
  const checklistChecking = signal(false);
  const acceptedRevision = signal<Revision | null>(null);
  const appliedRevision = signal<Revision | null>(null);
  const durableRevision = signal<Revision | null>(null);
  const revisions = computed<OverviewRevisions | null>(() => {
    const accepted = acceptedRevision();
    const applied = appliedRevision();
    const durable = durableRevision();
    return accepted === null || applied === null || durable === null ? null : { accepted, applied, durable };
  });

  const trackingPaused = signal(false);
  const continuousCalibrationBypassed = signal(false);
  const bvhRecording = signal(false);
  const bvhError = signal<string | null>(null);
  const steamvrRunning = signal(false);
  const steamvrExitSeq = signal(0);
  const nativeHandMissing = signal(0);
  const linuxUdevRulesMissing = signal(false);
  const themeId = signal<UiState["themeId"]>(DEFAULT_THEME_ID);
  const locale = signal("en");
  const fastMode = signal(true);
  let disposed = false;

  function applyDelta(delta: OverviewDelta) {
    if (disposed) return;
    untracked(() => batch(() => {
      if (delta.initial) {
        const next = new Map<TrackerKeyId, TrackerCell>();
        for (const row of delta.updatedTrackers) next.set(trackerKeyId(row.key), signal(row));
        trackerIndex.set(next);
      } else if (delta.updatedTrackers.length || delta.removedTrackers.length) {
        const current = trackerIndex();
        let next: Map<TrackerKeyId, TrackerCell> | undefined;
        for (const removed of delta.removedTrackers) {
          const key = trackerKeyId(removed);
          if ((next ?? current).has(key)) (next ??= new Map(current)).delete(key);
        }
        for (const row of delta.updatedTrackers) {
          const key = trackerKeyId(row.key);
          const cell = (next ?? current).get(key);
          if (cell === undefined) (next ??= new Map(current)).set(key, signal(row));
          else if (cell().rowRevision !== row.rowRevision) cell.set(row);
        }
        if (next !== undefined) trackerIndex.set(next);
      }

      if (delta.initial || delta.dongles != null) dongles.set(delta.dongles ?? EMPTY_DONGLES);
      if (delta.initial || delta.activeSettingsProfile != null) activeSettingsProfile.set(delta.activeSettingsProfile ?? null);
      if (delta.initial || delta.activeUserProfile != null) activeUserProfile.set(delta.activeUserProfile ?? null);
      if (delta.initial || delta.profileEpoch != null) profileEpoch.set(delta.profileEpoch ?? null);
      if (delta.initial || delta.checklistBits != null) checklistBits.set(delta.checklistBits ?? 0);
      if (delta.initial || delta.checklistChecking != null) checklistChecking.set(delta.checklistChecking === true);
      if (delta.initial || delta.trackingPaused != null) trackingPaused.set(delta.trackingPaused ?? false);
      if (delta.initial || delta.continuousCalibrationBypassed != null) {
        continuousCalibrationBypassed.set(delta.continuousCalibrationBypassed ?? false);
      }
      if (delta.initial || delta.revisions != null) {
        acceptedRevision.set(delta.revisions?.accepted ?? null);
        appliedRevision.set(delta.revisions?.applied ?? null);
        durableRevision.set(delta.revisions?.durable ?? null);
      }
    }));
  }

  function applyUiState(state: UiState) {
    if (disposed) return;
    batch(() => {
      bvhRecording.set(state.bvhRecording);
      bvhError.set(state.bvhError ?? null);
      if (typeof state.steamvrRunning === "boolean") steamvrRunning.set(state.steamvrRunning);
      if (typeof state.steamvrExitSeq === "number") steamvrExitSeq.set(state.steamvrExitSeq);
      if (typeof state.nativeHandMissing === "number") nativeHandMissing.set(state.nativeHandMissing);
      if (typeof state.linuxUdevRulesMissing === "boolean") linuxUdevRulesMissing.set(state.linuxUdevRulesMissing);
      themeId.set(normalizeThemeId(state.themeId));
      locale.set(state.locale);
      fastMode.set(state.fastMode);
    });
  }

  const hid = bridge.hidForward;
  const status = signal<HidForwardStatus | undefined>(undefined);
  let stopForwarding: Stop | undefined;
  const stopOverview = bridge.onOverview(applyDelta);
  let stopUiState: Stop;
  try {
    stopForwarding = hid?.subscribe((next) => { if (!disposed) status.set(next); });
    stopUiState = bridge.onUiState(applyUiState);
  } catch (error) {
    stopOverview();
    stopForwarding?.();
    throw error;
  }

  return {
    hidForward: hid && { status, run: (action) => hid.run(action) },
    applyDelta,
    tracker,
    trackerKeys,
    trackersByKey,
    dongles: () => dongles(),
    activeSettingsProfile: () => activeSettingsProfile(),
    activeUserProfile: () => activeUserProfile(),
    profileEpoch: () => profileEpoch(),
    checklistBits: () => checklistBits(),
    checklistChecking: () => checklistChecking(),
    acceptedRevision: () => acceptedRevision(),
    appliedRevision: () => appliedRevision(),
    durableRevision: () => durableRevision(),
    revisions,
    trackingPaused: () => trackingPaused(),
    continuousCalibrationBypassed: () => continuousCalibrationBypassed(),
    bvhRecording: () => bvhRecording(),
    bvhError: () => bvhError(),
    steamvrRunning: () => steamvrRunning(),
    steamvrExitSeq: () => steamvrExitSeq(),
    nativeHandMissing,
    linuxUdevRulesMissing: () => linuxUdevRulesMissing(),
    themeId: () => themeId(),
    locale: () => locale(),
    fastMode: () => fastMode(),
    availableLocales: () => bridge.availableLocales?.() ?? FALLBACK_LOCALES,
    setThemeId: (next) => bridge.setThemeId?.(next),
    setLocale: (next) => bridge.setLocale?.(next),
    setFastMode: (enabled) => bridge.setFastMode?.(enabled),
    t: (key: string, args?: FluentArgs) => bridge.format(locale(), key, args),
    tRich: (key: string, args?: FluentArgs) => bridge.formatRich(locale(), key, args),
    requestReset: (reset: ResetKind) => bridge.dispatchCommand({ kind: "Reset", reset }),
    calibrateGlove: (phase, epoch) => bridge.dispatchCommand({ kind: "CalibrateGlove", phase, epoch }),
    async assignTracker(tracker: TrackerKey, bone: Bone | null, epoch = profileEpoch()) {
      if (epoch === null) throw new Error("The active profile has not loaded.");
      return bridge.dispatchCommand({ kind: "AssignTracker", tracker, epoch, bone });
    },
    swapTrackerAssignments: (swap) => bridge.dispatchCommand({ kind: "SwapTrackerAssignments", ...swap }),
    async resetTrackerAssignments(epoch = profileEpoch()) {
      if (epoch === null) throw new Error("The active profile has not loaded.");
      return bridge.dispatchCommand({ kind: "ResetTrackerAssignments", epoch });
    },
    setPauseTracking: (paused: boolean) => bridge.dispatchCommand({ kind: "SetPauseTracking", paused }),
    switchSettingsProfile: (profile: string) => bridge.dispatchCommand({ kind: "SwitchSettingsProfile", profile }),
    switchUserProfile: (profile: string) => bridge.dispatchCommand({ kind: "SwitchUserProfile", profile }),
    async toggleBvhRecording(path?: string) {
      if (bvhRecording()) return bridge.dispatchCommand({ kind: "StopBvhRecording" });
      if (!path) throw new Error("A file path is required to start BVH recording.");
      return bridge.dispatchCommand({ kind: "StartBvhRecording", path });
    },
    startHeightCalibration: () => bridge.dispatchCommand({ kind: "StartHeightCalibration" }),
    recenterMocap: () => bridge.dispatchCommand({ kind: "RecenterMocap" }),

    dispose() {
      if (disposed) return;
      disposed = true;
      stopOverview();
      stopUiState();
      stopForwarding?.();
    },
  };
}
