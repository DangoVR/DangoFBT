import { computed, effect, linkedSignal, signal } from "nsh";
import { DOCS_LINKS } from "../../brand";
import type { AndroidNotificationPermission } from "../../lib/androidNotifications";
import { clearGameRecalibration, gameRecalibrationNeeded } from "../../lib/gameOutputs";
import { getPlatformCapabilities, supportsSteamVrOutputs, type PlatformCapabilities } from "../../lib/platformCapabilities";
import { findVisibleDevicesWorkspaceTab } from "../../lib/plugins";
import {
  CHECKLIST_STEPS,
  trackerKeyId,
  type AppRouter,
  type ChecklistDetails,
  type ChecklistStepId,
  type EngineStore,
  type FluentArgs,
  type ResetKind,
  type RouteId,
  type TrackerChecklistWarning,
  type TrackerKeyId,
} from "../../store";
import type { SettingsBackend } from "../settings";

export interface ChecklistProps {
  store: EngineStore;
  router: AppRouter;
  settings?: SettingsBackend;
  /** Mutes from the selected settings profile, expressed as native step IDs. */
  persistentMutedSteps?: () => ReadonlySet<ChecklistStepId>;
  onSetPersistentMute?: (step: ChecklistStepId, muted: boolean) => Promise<void>;
  /** Rich host evaluation details (enabled bits, public network adapters, SteamVR/Standable, affected trackers). */
  details?: () => ChecklistDetails | null;
  /** Unblocks and enables the DangoFBT OpenVR driver in SteamVR. */
  onEnableSteamVrDriver?: () => Promise<void>;
  /** Disables Driver output routing on LeftHand & RightHand (matches upstream SteamVRHandsEnabled). */
  onDisableSteamVrHands?: () => Promise<void>;
  /** Current Android notification permission state (used for background tracking visibility check). */
  androidNotificationPermission?: () => AndroidNotificationPermission;
  /** Requests Android notification permission or opens App Settings when denied. */
  onRequestAndroidNotificationPermission?: () => Promise<void>;
  /** Triggers the active mounting calibration workflow on Home. */
  onTriggerMountingCalibration?: () => void;
  /** Optional platform capabilities override for deterministic unit tests. */
  capabilities?: PlatformCapabilities;
}

export const ANDROID_NOTIFICATION_CHECKLIST_ID = "android-notification-permission" as const;
export const STEAMVR_OSC_TRACKERS_ID = "steamvr-osc-trackers" as const;
export const GAME_OFFSETS_MISCONFIGURED_ID = "game-offsets-misconfigured" as const;
export const GAME_OFFSETS_RECALIBRATE_NEEDED_ID = "game-offsets-recalibrate-needed" as const;
export type ChecklistEntryId = ChecklistStepId | typeof ANDROID_NOTIFICATION_CHECKLIST_ID | typeof STEAMVR_OSC_TRACKERS_ID
  | typeof GAME_OFFSETS_MISCONFIGURED_ID | typeof GAME_OFFSETS_RECALIBRATE_NEEDED_ID;

export type ChecklistFix = { label: string } & (
  | { kind: "route"; route: RouteId; alonePage?: true }
  | { kind: "reset"; reset: ResetKind }
  | { kind: "mounting-calibration" }
  | { kind: "system"; url: string }
  | { kind: "enable-steamvr-driver" }
  | { kind: "disable-steamvr-hands" }
  | { kind: "request-android-notifications" }
);

type StepVisibility = "always" | "when-invalid";

interface StepSpec {
  bit: number;
  visibility: StepVisibility;
  description?: string;
  instructions?: readonly string[];
  optional?: true;
  required?: true;
  fix?: ChecklistFix;
}

type StepName = Exclude<keyof typeof CHECKLIST_STEPS, "UNKNOWN" | "FIRMWARE_UPDATE">;

// Bits 0..11 and 15 match ChecklistStep::bit; bits 12..14 are desktop checks.
const STEAMVR_DISCONNECTED_BIT = 1 << 12;
const STANDABLE_INSTALLED_BIT = 1 << 13;
const openOscSettings: ChecklistFix = {
  kind: "route", label: "tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open", route: "/settings/osc/vrchat",
};
const steamVrOscTrackers: ChecklistStepDefinition = {
  id: STEAMVR_OSC_TRACKERS_ID,
  bit: 1 << 14,
  visibility: "when-invalid",
  title: "tracking_checklist-STEAMVR_OSC_TRACKERS",
  description: "tracking_checklist-STEAMVR_OSC_TRACKERS-desc",
  optional: true,
  ignorable: true,
  fix: openOscSettings,
};

const openGameOffsets: ChecklistFix = {
  kind: "route", label: "tracking_checklist-GAME_OFFSETS_MISCONFIGURED-open",
  route: "/onboarding/body-proportions/game-offsets", alonePage: true,
};
const gameOffsetsMisconfigured: ChecklistStepDefinition = {
  id: GAME_OFFSETS_MISCONFIGURED_ID,
  bit: 1 << 21,
  visibility: "when-invalid",
  title: "tracking_checklist-GAME_OFFSETS_MISCONFIGURED",
  description: "tracking_checklist-GAME_OFFSETS_MISCONFIGURED-desc",
  optional: true,
  ignorable: true,
  fix: openGameOffsets,
};
const gameRecalibration: ChecklistStepDefinition = {
  id: GAME_OFFSETS_RECALIBRATE_NEEDED_ID,
  bit: 1 << 22,
  visibility: "when-invalid",
  title: "tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED",
  description: "tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-desc",
  optional: true,
  ignorable: true,
  fix: openGameOffsets,
};

const orderedSteps = [
  ["NETWORK_PROFILE_PUBLIC", {
    bit: 1 << 0,
    visibility: "when-invalid",
    description: "tracking_checklist-NETWORK_PROFILE_PUBLIC-settings_desc",
    fix: { kind: "system", label: "tracking_checklist-NETWORK_PROFILE_PUBLIC-open", url: "ms-settings:network" },
  }],
  ["STEAMVR_DISCONNECTED", {
    bit: STEAMVR_DISCONNECTED_BIT,
    visibility: "always",
    fix: { kind: "system", label: "tracking_checklist-STEAMVR_DISCONNECTED-open", url: "steam://run/250820" },
  }],
  ["STANDABLE_INSTALLED", {
    bit: STANDABLE_INSTALLED_BIT,
    visibility: "when-invalid",
  }],
  ["STEAMVR_HANDS_ENABLED", {
    bit: 1 << 1,
    visibility: "when-invalid",
    fix: { kind: "disable-steamvr-hands", label: "tracking_checklist-STEAMVR_HANDS_ENABLED-go" },
  }],
  ["TRACKER_ERROR", {
    bit: 1 << 2,
    visibility: "when-invalid",
    required: true,
    fix: { kind: "route", label: "navbar-devices", route: "/devices" },
  }],
  ["TRACKERS_REST_CALIBRATION", {
    bit: 1 << 3,
    visibility: "always",
    fix: { kind: "route", label: "devices-tab-calibration", route: "/devices/calibration" },
  }],
  ["FULL_RESET", {
    bit: 1 << 4,
    visibility: "always",
    required: true,
    instructions: [
      "onboarding-automatic_mounting-preparation-v2-step-0",
      "onboarding-automatic_mounting-preparation-v2-step-1",
      "onboarding-automatic_mounting-preparation-v2-step-2",
    ],
    fix: { kind: "reset", label: "reset-full", reset: { kind: "Full" } },
  }],
  ["MOUNTING_METHOD", {
    bit: 1 << 5,
    visibility: "when-invalid",
    required: true,
    fix: { kind: "route", label: "mounting_method-select", route: "/onboarding/mounting/choose", alonePage: true },
  }],
  ["MOUNTING_CALIBRATION", {
    bit: 1 << 6,
    visibility: "always",
    description: "tracking_checklist-MOUNTING_CALIBRATION-settings_desc",
    fix: { kind: "mounting-calibration", label: "reset-mounting" },
  }],
  ["FEET_MOUNTING_CALIBRATION", {
    bit: 1 << 7,
    visibility: "always",
    description: "onboarding-automatic_mounting-mounting_reset-feet-step-0",
    instructions: ["onboarding-automatic_mounting-mounting_reset-feet-step-1"],
    fix: { kind: "reset", label: "reset-mounting-feet", reset: { kind: "MountingPose", parts: ["LeftFoot", "RightFoot"] } },
  }],
  ["BODY_PROPORTIONS_UNCONFIGURED", {
    bit: 1 << 15,
    visibility: "when-invalid",
    optional: true,
    fix: {
      kind: "route", label: "tracking_checklist-BODY_PROPORTIONS_UNCONFIGURED-open",
      route: "/onboarding/body-proportions/scaled", alonePage: true,
    },
  }],
  ["UNASSIGNED_HMD", {
    bit: 1 << 8,
    visibility: "when-invalid",
    fix: { kind: "route", label: "onboarding-assign_trackers-title", route: "/onboarding/trackers-assign", alonePage: true },
  }],
  ["VRCHAT_OSC_TRACKING_DISABLED", {
    bit: 1 << 10,
    visibility: "when-invalid",
    fix: openOscSettings,
  }],
  ["VRCHAT_SETTINGS", {
    bit: 1 << 11,
    visibility: "always",
    fix: { kind: "route", label: "tracking_checklist-VRCHAT_SETTINGS-open", route: "/settings/vrc-warnings" },
  }],
] satisfies readonly [StepName, StepSpec][];

export interface ChecklistStepDefinition {
  id: ChecklistEntryId;
  persistentId?: ChecklistStepId;
  bit: number;
  visibility: StepVisibility;
  title: string;
  description: string;
  descriptionArgs?: FluentArgs;
  instructions?: readonly string[];
  optional: boolean;
  ignorable: boolean;
  fix?: ChecklistFix;
}

const ANDROID_NOTIFICATION_PERMISSION_BIT = 1 << 20;

export const checklistSteps: readonly ChecklistStepDefinition[] = orderedSteps.map(
  ([name, spec]: [StepName, StepSpec]) => ({
    id: CHECKLIST_STEPS[name],
    persistentId: CHECKLIST_STEPS[name],
    bit: spec.bit,
    visibility: spec.visibility,
    title: `tracking_checklist-${name}`,
    description: spec.description ?? `tracking_checklist-${name}-desc`,
    instructions: spec.instructions,
    optional: spec.optional === true,
    ignorable: spec.required !== true,
    fix: spec.fix,
  }),
);

// Kept across page and sidebar mounts, but never across engine sessions.
const sessionMuteBits = signal(new WeakMap<EngineStore, number>(), { equals: false });

export function setSessionMute(store: EngineStore, step: ChecklistStepDefinition, muted: boolean) {
  if (!step.ignorable) return;
  if (step.id === GAME_OFFSETS_RECALIBRATE_NEEDED_ID) {
    if (muted) clearGameRecalibration(store);
    return;
  }
  sessionMuteBits.update((sessions) => {
    const current = sessions.get(store) ?? 0;
    const next = muted ? current | step.bit : current & ~step.bit;
    sessions.set(store, next);
    return sessions;
  });
}

export type ChecklistMute = "session" | "persistent";
export type ChecklistStatus = "checking" | "clear" | "required" | "blocked" | "warning";
export type ChecklistCompletion = "checking" | "complete" | "partial" | "review" | "incomplete";

export interface ChecklistStepView {
  step: ChecklistStepDefinition;
  status: ChecklistStatus;
  mute: ChecklistMute | null;
}

export function sessionMuteLabel(row: ChecklistStepView, sidebar = false) {
  if (row.step.id === GAME_OFFSETS_RECALIBRATE_NEEDED_ID) return "tracking_checklist-GAME_OFFSETS_RECALIBRATE_NEEDED-dismiss";
  if (row.mute === "session") return "vrc_config-unmute-btn";
  return sidebar ? "tracking_checklist-ignore" : "tracking_checklist-mute_session";
}

function resolveStepWithDetails(
  base: ChecklistStepDefinition,
  pending: boolean,
  details: ChecklistDetails | null | undefined,
): ChecklistStepDefinition {
  if (!details || !pending) return base;
  if (base.id === CHECKLIST_STEPS.NETWORK_PROFILE_PUBLIC && details.publicAdapters.length > 0) {
    return {
      ...base,
      description: "tracking_checklist-NETWORK_PROFILE_PUBLIC-desc",
      descriptionArgs: {
        count: details.publicAdapters.length,
        adapters: details.publicAdapters.join(", "),
      },
    };
  }
  if (base.id === CHECKLIST_STEPS.STEAMVR_DISCONNECTED) {
    const { driverInstalled, driverBlockedBySafeMode, driverEnabled } = details.steamVr;
    if (driverBlockedBySafeMode) {
      return {
        ...base,
        description: "tracking_checklist-STEAMVR_DISCONNECTED-driver_blocked-desc",
        fix: { kind: "enable-steamvr-driver", label: "tracking_checklist-STEAMVR_DISCONNECTED-enable" },
      };
    }
    if (!driverEnabled) {
      return {
        ...base,
        description: "tracking_checklist-STEAMVR_DISCONNECTED-driver_disabled-desc",
        fix: { kind: "enable-steamvr-driver", label: "tracking_checklist-STEAMVR_DISCONNECTED-enable" },
      };
    }
    if (!driverInstalled) {
      return {
        ...base,
        description: "tracking_checklist-STEAMVR_DISCONNECTED-driver_not_installed-desc",
        fix: undefined,
      };
    }
  }
  return base;
}

export function readChecklist(props: ChecklistProps) {
  const details = props.details?.() ?? null;
  const bits = props.store.checklistBits();
  const checking = bits === 0 && (
    props.store.acceptedRevision() === null
    || props.store.checklistChecking?.() === true
  );
  const session = sessionMuteBits().get(props.store) ?? 0;
  const persistent = props.persistentMutedSteps?.();
  const active: ChecklistStepView[] = [];
  const muted: ChecklistStepView[] = [];
  let required: ChecklistStepView | undefined;
  let warning: ChecklistStepView | undefined;
  let remaining = 0;

  const capabilities = props.capabilities ?? getPlatformCapabilities();
  const hasCalibrationTab = findVisibleDevicesWorkspaceTab("calibration") !== undefined;

  function addSessionWarning(step: ChecklistStepDefinition) {
    const mute = (session & step.bit) !== 0 ? "session" : null;
    const row: ChecklistStepView = { step, status: "warning", mute };
    if (mute) {
      muted.push(row);
    } else {
      active.push(row);
      remaining += 1;
      warning ??= row;
    }
  }

  if ((bits & steamVrOscTrackers.bit) !== 0 && supportsSteamVrOutputs(capabilities)) {
    addSessionWarning(steamVrOscTrackers);
  }

  if (capabilities.isAndroid && props.androidNotificationPermission) {
    const perm = props.androidNotificationPermission();
    if (perm === "default" || perm === "denied") {
      addSessionWarning({
        id: ANDROID_NOTIFICATION_CHECKLIST_ID,
        bit: ANDROID_NOTIFICATION_PERMISSION_BIT,
        visibility: "when-invalid",
        title: "android-notification-permission-title",
        description: "android-notification-permission-desc",
        optional: true,
        ignorable: true,
        fix: {
          kind: "request-android-notifications",
          label: perm === "denied"
            ? "android-notification-permission-open_settings"
            : "android-notification-permission-request",
        },
      });
    }
  }

  for (const baseStep of checklistSteps) {
    if (!capabilities.steamvr && (
      baseStep.id === CHECKLIST_STEPS.STEAMVR_DISCONNECTED
      || baseStep.id === CHECKLIST_STEPS.STANDABLE_INSTALLED
      || baseStep.id === CHECKLIST_STEPS.STEAMVR_HANDS_ENABLED
      || baseStep.id === CHECKLIST_STEPS.NETWORK_PROFILE_PUBLIC
      || baseStep.id === CHECKLIST_STEPS.VRCHAT_SETTINGS
    )) {
      continue;
    }
    const mute = !baseStep.ignorable ? null : (baseStep.persistentId !== undefined && persistent?.has(baseStep.persistentId)) ? "persistent" : session & baseStep.bit ? "session" : null;
    const pending = (bits & baseStep.bit) !== 0;
    const enabled = details
      ? (details.enabledBits & baseStep.bit) !== 0
      : pending || (baseStep.visibility === "always" && baseStep.id !== CHECKLIST_STEPS.STEAMVR_DISCONNECTED);

    if (!enabled && !mute) continue;

    let step = resolveStepWithDetails(baseStep, pending, details);
    if (step.id === CHECKLIST_STEPS.TRACKERS_REST_CALIBRATION && !hasCalibrationTab) {
      step = { ...step, fix: undefined };
    }
    const status = checking ? "checking" : !pending ? "clear" : step.optional ? "warning" : required ? "blocked" : "required";
    const row: ChecklistStepView = { step, status, mute };
    if (mute) {
      muted.push(row);
      continue;
    }
    if (!pending && step.visibility === "when-invalid" && (!checking || step.optional)) {
      continue;
    }
    active.push(row);
    if (!pending) continue;
    remaining += 1;
    if (step.optional) warning ??= row;
    else required ??= row;
  }

  const offsets = props.settings?.gameOffsets?.();
  if (offsets?.enabled && !offsets.proportionsEnabled && !offsets.pointsEnabled) {
    addSessionWarning(gameOffsetsMisconfigured);
  }
  if (gameRecalibrationNeeded(props.store)) addSessionWarning(gameRecalibration);

  const highlightedTrackers = new Map<TrackerKeyId, TrackerChecklistWarning>();
  if (required && details && required.step.persistentId !== undefined) {
    const keys = details.affectedTrackers[String(required.step.persistentId)];
    if (keys) {
      for (const k of keys) {
        highlightedTrackers.set(trackerKeyId(k), {
          stepId: required.step.persistentId,
          labelKey: required.step.title,
        });
      }
    }
  }

  const completion: ChecklistCompletion = checking
    ? "checking"
    : required !== undefined
      ? "incomplete"
      : warning?.step === steamVrOscTrackers
        ? "review"
        : remaining > 0 ? "partial" : "complete";

  return {
    active,
    muted,
    checking,
    remaining,
    next: required ?? warning,
    required: required !== undefined,
    completion,
    highlightedTrackers,
  };
}

/** Ordinary optional steps preserve the user's choice; a new output warning merits review. */
export function createChecklistCollapseState(
  completion: () => ChecklistCompletion,
  onAutoChange?: (next: boolean) => void,
) {
  const state = computed(completion);
  let current = false;
  let lastState: ChecklistCompletion | null = null;
  const collapsed = linkedSignal(() => {
    const next = state();
    return next === "partial" || next === "checking" ? current : next === "complete";
  });

  effect(() => {
    const nextState = state();
    if (nextState === lastState) return;
    const animate = lastState !== null && lastState !== "checking";
    lastState = nextState;
    const next = collapsed();
    if (animate && current !== next) onAutoChange?.(next);
    current = next;
  });

  return {
    collapsed: () => collapsed(),
    setCollapsed(next: boolean) {
      current = next;
      collapsed.set(next);
    },
  };
}

export const checklistLinks = {
  OscTrackingLink: DOCS_LINKS.oscTracking,
  PublicFixLink: DOCS_LINKS.networkProfilePublic,
};
