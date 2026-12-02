import { cleanup, computed, effect, Picker, signal } from "nsh";
import type { EngineStore, ProfileEpoch } from "../../store";
import type {
  ProportionBone,
  ProportionGroup,
  ProportionMeasurement,
  ProportionsFileOptions,
  ProportionsUpdate,
} from "./BodyProportionsManualPage";
import type { HeightCalibrationState } from "./BodyProportionsScaledPage";
import type { StepMountingState } from "./StepMountingPage";

export interface UserProportionsSnapshot {
  readonly eyeHeightMetres: number | null;
  readonly standingHeightMetres: number | null;
  readonly customProportions: boolean;
  readonly measurements: readonly ProportionMeasurement[];
  readonly heightCalibration: HeightCalibrationState | null;
  readonly stepMounting: StepMountingState | null;
}

export interface NativeProportionsAdapter {
  store: Pick<EngineStore, "profileEpoch">;
  /** Reactive predicate; when true (or while a calibration job runs), polls status. */
  active?: () => boolean;
  getUserProportions(): unknown;
  setUserHeight(standingHeightMetres: number, epoch: number): unknown;
  setBoneProportions(updates: Readonly<Record<string, number>>, resetToDefaults: boolean, epoch: number): unknown;
  cancelHeightCalibration(): unknown;
  cancelStepMounting(): unknown;
  exportProportions?(json: string): string | Promise<string>;
  pickImportFile?(): Promise<string | null>;
}

export interface LiveProportionsHandle {
  standingHeightMetres: () => number | null;
  customProportions: () => boolean;
  measurements: () => readonly ProportionMeasurement[] | null;
  heightCalibration: () => HeightCalibrationState | null;
  stepMounting: () => StepMountingState | null;
  onApplyHeight: (event: { heightMetres: number; epoch?: ProfileEpoch | null }) => Promise<void>;
  onCancelHeightCalibration: () => Promise<void>;
  onCancelStepMounting: () => Promise<void>;
  onChangeProportions: (event: { update: ProportionsUpdate; epoch: ProfileEpoch | null }) => Promise<void>;
  onResetDefaults: (event: { epoch: ProfileEpoch | null }) => Promise<void>;
  onExport: (options: ProportionsFileOptions) => Promise<void>;
  onImport: (options: ProportionsFileOptions) => Promise<void>;
  refresh: () => void;
  dispose: () => void;
}

const GROUP_BONES: Readonly<Record<ProportionGroup, readonly ProportionBone[]>> = {
  torso: ["UPPER_CHEST", "LOWER_CHEST", "UPPER_WAIST", "LOWER_WAIST", "HIP"],
  legs: ["UPPER_LEG", "LOWER_LEG"],
  arms: ["UPPER_ARM", "LOWER_ARM"],
};

const VALID_HEIGHT_STATUSES = new Set<HeightCalibrationState["status"]>([
  "None", "RecordingFloor", "WaitingForControllerPitch", "WaitingForRise",
  "WaitingForForwardLook", "RecordingHeight", "Done", "ErrorTimeout", "ErrorTooSmall", "ErrorTooHigh",
]);

const VALID_STEP_STATUSES = new Set<StepMountingState["status"]>([
  "None", "WaitingForMovement", "Recording", "NeedMoreMovement", "Processing", "Done", "Canceled",
  "ErrorNoData", "ErrorThresholdExceeded", "ErrorTimeout",
]);

function isHeightRunning(state: HeightCalibrationState | null): boolean {
  if (!state) return false;
  return state.status === "RecordingFloor"
    || state.status === "WaitingForControllerPitch"
    || state.status === "WaitingForRise"
    || state.status === "WaitingForForwardLook"
    || state.status === "RecordingHeight";
}

function isStepRunning(state: StepMountingState | null): boolean {
  if (!state) return false;
  return state.status === "WaitingForMovement"
    || state.status === "Recording"
    || state.status === "NeedMoreMovement"
    || state.status === "Processing";
}

export function parseUserProportionsSnapshot(raw: unknown): UserProportionsSnapshot | null {
  if (!raw || typeof raw !== "object") return null;
  const obj = raw as Record<string, unknown>;
  const eyeHeightMetres = typeof obj.eyeHeightMetres === "number" && Number.isFinite(obj.eyeHeightMetres)
    ? obj.eyeHeightMetres
    : null;
  const standingHeightMetres = typeof obj.standingHeightMetres === "number" && Number.isFinite(obj.standingHeightMetres)
    ? obj.standingHeightMetres
    : null;
  const customProportions = obj.customProportions === true;

  const measurements: ProportionMeasurement[] = [];
  if (Array.isArray(obj.measurements)) {
    for (const item of obj.measurements) {
      if (!item || typeof item !== "object") continue;
      const m = item as Record<string, unknown>;
      if (
        typeof m.bone === "string"
        && typeof m.metres === "number"
        && typeof m.minMetres === "number"
        && typeof m.maxMetres === "number"
      ) {
        measurements.push({
          bone: m.bone as ProportionBone,
          metres: m.metres,
          minMetres: m.minMetres,
          maxMetres: m.maxMetres,
        });
      }
    }
  }

  let heightCalibration: HeightCalibrationState | null = null;
  if (obj.heightCalibration && typeof obj.heightCalibration === "object") {
    const hc = obj.heightCalibration as Record<string, unknown>;
    if (typeof hc.status === "string" && VALID_HEIGHT_STATUSES.has(hc.status as HeightCalibrationState["status"])) {
      heightCalibration = {
        status: hc.status as HeightCalibrationState["status"],
        eyeHeightMetres: typeof hc.eyeHeightMetres === "number" ? hc.eyeHeightMetres : undefined,
      };
    }
  }

  let stepMounting: StepMountingState | null = null;
  if (obj.stepMounting && typeof obj.stepMounting === "object") {
    const sm = obj.stepMounting as Record<string, unknown>;
    if (typeof sm.status === "string" && VALID_STEP_STATUSES.has(sm.status as StepMountingState["status"])) {
      stepMounting = {
        status: sm.status as StepMountingState["status"],
        attemptId: typeof sm.attemptId === "number" ? sm.attemptId : undefined,
      };
    }
  }

  return {
    eyeHeightMetres,
    standingHeightMetres,
    customProportions,
    measurements,
    heightCalibration,
    stepMounting,
  };
}

/** Resolves a length, group-total, or group-ratio edit into per-bone metre updates. */
export function resolveProportionUpdate(
  measurements: readonly ProportionMeasurement[],
  update: ProportionsUpdate,
): Record<string, number> {
  const byBone = new Map(measurements.map((row) => [row.bone, row] as const));
  const clamp = (row: ProportionMeasurement, value: number) =>
    Math.max(row.minMetres, Math.min(row.maxMetres, value));

  if (update.kind === "length") {
    const row = byBone.get(update.bone);
    return { [update.bone]: row ? clamp(row, update.metres) : update.metres };
  }

  const groupBones = GROUP_BONES[update.group];
  const rows = groupBones.flatMap((bone) => {
    const row = byBone.get(bone);
    return row ? [row] : [];
  });
  if (rows.length === 0) return {};

  const currentTotal = rows.reduce((sum, row) => sum + row.metres, 0);
  const updates: Record<string, number> = {};

  if (update.kind === "groupLength") {
    const targetTotal = Math.max(0, update.metres);
    for (const row of rows) {
      const share = currentTotal > 0 ? row.metres / currentTotal : 1 / rows.length;
      updates[row.bone] = clamp(row, targetTotal * share);
    }
    return updates;
  }

  // groupRatio: adjust the selected bone to ratio * currentTotal and rebalance siblings.
  const clampedRatio = Math.max(0, Math.min(1, update.ratio));
  const targetRow = byBone.get(update.bone);
  if (!targetRow || currentTotal <= 0) return {};
  const nextTarget = clamp(targetRow, currentTotal * clampedRatio);
  updates[targetRow.bone] = nextTarget;
  const remainder = Math.max(0, currentTotal - nextTarget);
  const others = rows.filter((row) => row.bone !== targetRow.bone);
  const otherSum = others.reduce((sum, row) => sum + row.metres, 0);
  for (const row of others) {
    const share = otherSum > 0 ? row.metres / otherSum : 1 / Math.max(1, others.length);
    updates[row.bone] = clamp(row, remainder * share);
  }
  return updates;
}

const SKELETON_BONE_BY_ID: Readonly<Record<number, ProportionBone>> = {
  1: "NECK",
  2: "UPPER_CHEST",
  3: "LOWER_CHEST",
  4: "UPPER_WAIST",
  5: "LOWER_WAIST",
  6: "HIP",
  7: "HIPS_WIDTH",
  8: "UPPER_LEG",
  9: "LOWER_LEG",
  10: "FOOT_LENGTH",
  11: "FOOT_SHIFT",
  12: "SHOULDERS_DISTANCE",
  13: "SHOULDERS_WIDTH",
  14: "UPPER_ARM",
  15: "LOWER_ARM",
  16: "HAND",
};

/** Parses an exported proportions JSON payload into validated bone lengths. */
export function parseImportedProportions(
  rawJson: string,
  measurements: readonly ProportionMeasurement[],
): Record<string, number> {
  const parsed: unknown = JSON.parse(rawJson);
  if (!parsed || typeof parsed !== "object") {
    throw new Error("Invalid body proportions JSON file.");
  }
  const obj = parsed as Record<string, unknown>;
  const byBone = new Map(measurements.map((row) => [row.bone, row] as const));
  const updates: Record<string, number> = {};

  if ("skeletonParts" in obj) {
    if (!Array.isArray(obj.skeletonParts) || obj.skeletonParts.length === 0) {
      throw new Error("Invalid body proportions JSON file: skeletonParts must be a non-empty array.");
    }
    for (const entry of obj.skeletonParts) {
      if (!entry || typeof entry !== "object") {
        throw new Error("Invalid entry in skeletonParts.");
      }
      const part = entry as Record<string, unknown>;
      let boneName: ProportionBone | undefined;
      if (typeof part.bone === "string") {
        if (part.bone === "NONE") continue;
        if (byBone.has(part.bone as ProportionBone)) {
          boneName = part.bone as ProportionBone;
        } else {
          throw new Error(`Unrecognized skeleton bone: ${part.bone}.`);
        }
      } else if (typeof part.bone === "number" && Number.isInteger(part.bone)) {
        if (part.bone === 0) continue;
        boneName = SKELETON_BONE_BY_ID[part.bone];
        if (!boneName) {
          throw new Error(`Unrecognized skeleton bone ID: ${part.bone}.`);
        }
      } else {
        throw new Error("Invalid skeletonParts bone identifier.");
      }
      const row = byBone.get(boneName);
      if (!row) continue;
      if (typeof part.value !== "number" || !Number.isFinite(part.value)) {
        throw new Error(`Invalid measurement for ${boneName}.`);
      }
      updates[boneName] = Math.max(row.minMetres, Math.min(row.maxMetres, part.value));
    }
    if (Object.keys(updates).length === 0) {
      throw new Error("The selected file does not contain any recognized body proportions.");
    }
    return updates;
  }

  const source = obj.bones && typeof obj.bones === "object"
    ? obj.bones as Record<string, unknown>
    : obj;
  for (const [bone, value] of Object.entries(source)) {
    const row = byBone.get(bone as ProportionBone);
    if (!row) continue;
    if (typeof value !== "number" || !Number.isFinite(value)) {
      throw new Error(`Invalid measurement for ${bone}.`);
    }
    updates[bone] = Math.max(row.minMetres, Math.min(row.maxMetres, value));
  }
  if (Object.keys(updates).length === 0) {
    throw new Error("The selected file does not contain any recognized body proportions.");
  }
  return updates;
}

async function defaultPickImportFile(): Promise<string | null> {
  const picked = await Picker.pickFiles({
    filters: [{ name: "JSON", extensions: [".json"] }],
    multiple: false,
  });
  const first = picked[0];
  if (!first || first.status !== "read" || !first.file) return null;
  return first.file.text();
}

function sameStepMounting(a: StepMountingState | null, b: StepMountingState | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.status === b.status && a.attemptId === b.attemptId;
}

function sameHeightCalibration(a: HeightCalibrationState | null, b: HeightCalibrationState | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.status === b.status && a.eyeHeightMetres === b.eyeHeightMetres;
}

function sameMeasurements(a: readonly ProportionMeasurement[], b: readonly ProportionMeasurement[]): boolean {
  if (a === b) return true;
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i++) {
    if (
      a[i].bone !== b[i].bone
      || a[i].metres !== b[i].metres
      || a[i].minMetres !== b[i].minMetres
      || a[i].maxMetres !== b[i].maxMetres
    ) {
      return false;
    }
  }
  return true;
}

function sameSnapshot(a: UserProportionsSnapshot | null, b: UserProportionsSnapshot | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.eyeHeightMetres === b.eyeHeightMetres
    && a.standingHeightMetres === b.standingHeightMetres
    && a.customProportions === b.customProportions
    && sameHeightCalibration(a.heightCalibration, b.heightCalibration)
    && sameStepMounting(a.stepMounting, b.stepMounting)
    && sameMeasurements(a.measurements, b.measurements);
}

/** Reactive height, body proportions, and calibration progress backed by the native session. */
export function createLiveProportionsAdapter(adapter: NativeProportionsAdapter): LiveProportionsHandle {
  const cached = signal<{ epoch: ProfileEpoch | null; snapshot: UserProportionsSnapshot | null } | null>(null);
  let disposed = false;

  const commitSnapshot = (epoch: ProfileEpoch | null, next: UserProportionsSnapshot | null) => {
    if (disposed) return;
    const current = cached();
    if (current && current.epoch === epoch && sameSnapshot(current.snapshot, next)) return;
    cached.set({ epoch, snapshot: next });
  };

  const refresh = () => {
    if (disposed) return;
    const epoch = adapter.store.profileEpoch();
    commitSnapshot(epoch, parseUserProportionsSnapshot(adapter.getUserProportions()));
  };

  const snapshot = computed(() => {
    const epoch = adapter.store.profileEpoch();
    const current = cached();
    return current && current.epoch === epoch
      ? current.snapshot
      : parseUserProportionsSnapshot(adapter.getUserProportions());
  });

  let timer: ReturnType<typeof setInterval> | null = null;
  const stopTimer = () => {
    if (timer !== null) {
      clearInterval(timer);
      timer = null;
    }
  };

  const dispose = () => {
    disposed = true;
    stopTimer();
  };

  if (adapter.active) {
    effect(() => {
      const current = snapshot();
      const shouldPoll = !disposed && (
        adapter.active!()
        || isHeightRunning(current?.heightCalibration ?? null)
        || isStepRunning(current?.stepMounting ?? null)
      );
      stopTimer();
      if (!shouldPoll) return;
      timer = setInterval(refresh, 200);
    });
    cleanup(dispose);
  }

  const requireEpoch = (epoch: ProfileEpoch | null): number => {
    if (epoch === null) throw new Error("No active profile loaded.");
    if (epoch !== adapter.store.profileEpoch()) throw new Error("The active profile changed.");
    return epoch;
  };

  return {
    standingHeightMetres: () => snapshot()?.standingHeightMetres ?? null,
    customProportions: () => snapshot()?.customProportions ?? false,
    measurements: () => snapshot()?.measurements ?? null,
    heightCalibration: () => snapshot()?.heightCalibration ?? null,
    stepMounting: () => snapshot()?.stepMounting ?? null,

    async onApplyHeight({ heightMetres, epoch }) {
      const activeEpoch = requireEpoch(epoch !== undefined ? epoch : adapter.store.profileEpoch());
      const result = await adapter.setUserHeight(heightMetres, activeEpoch);
      commitSnapshot(activeEpoch, parseUserProportionsSnapshot(result));
    },

    async onCancelHeightCalibration() {
      const epoch = adapter.store.profileEpoch();
      const result = await adapter.cancelHeightCalibration();
      commitSnapshot(epoch, parseUserProportionsSnapshot(result));
    },

    async onCancelStepMounting() {
      const epoch = adapter.store.profileEpoch();
      const result = await adapter.cancelStepMounting();
      commitSnapshot(epoch, parseUserProportionsSnapshot(result));
    },

    async onChangeProportions({ update, epoch }) {
      const activeEpoch = requireEpoch(epoch);
      const current = snapshot();
      if (!current) throw new Error("Body proportions are unavailable.");
      const updates = resolveProportionUpdate(current.measurements, update);
      if (Object.keys(updates).length === 0) return;
      const result = await adapter.setBoneProportions(updates, false, activeEpoch);
      commitSnapshot(activeEpoch, parseUserProportionsSnapshot(result));
    },

    async onResetDefaults({ epoch }) {
      const activeEpoch = requireEpoch(epoch);
      const result = await adapter.setBoneProportions({}, true, activeEpoch);
      commitSnapshot(activeEpoch, parseUserProportionsSnapshot(result));
    },

    async onExport({ epoch }) {
      requireEpoch(epoch);
      const current = snapshot();
      if (!current) throw new Error("Body proportions are unavailable.");
      if (!adapter.exportProportions) throw new Error("Exporting body proportions is unavailable.");
      const bones: Record<string, number> = {};
      for (const row of current.measurements) bones[row.bone] = row.metres;
      const payload = JSON.stringify(
        { version: 1, eyeHeightMetres: current.eyeHeightMetres, bones },
        null,
        2,
      );
      await adapter.exportProportions(payload);
    },

    async onImport({ epoch }) {
      const activeEpoch = requireEpoch(epoch);
      const current = snapshot();
      if (!current) throw new Error("Body proportions are unavailable.");
      const raw = await (adapter.pickImportFile ?? defaultPickImportFile)();
      if (raw === null) return;
      // Re-check epoch after file picker closes.
      requireEpoch(activeEpoch);
      const updates = parseImportedProportions(raw, current.measurements);
      const result = await adapter.setBoneProportions(updates, false, activeEpoch);
      commitSnapshot(activeEpoch, parseUserProportionsSnapshot(result));
    },

    refresh,
    dispose,
  };
}
