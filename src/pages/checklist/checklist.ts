import { signal } from "nsh";
import { CHECKLIST_STEPS, type AppRouter, type ChecklistStepId, type EngineStore, type ResetKind, type RouteId } from "../../store";

export interface ChecklistProps {
  store: EngineStore;
  router: AppRouter;
  /** Mutes from the selected settings profile, expressed as protocol step IDs. */
  persistentMutedSteps?: () => ReadonlySet<ChecklistStepId>;
  onSetPersistentMute?: (step: ChecklistStepId, muted: boolean) => Promise<void>;
}

type Fix = { label: string } & (
  | { kind: "route"; route: RouteId }
  | { kind: "reset"; reset: ResetKind }
  | { kind: "system"; url: string }
);

interface StepSpec {
  description?: string;
  instructions?: readonly string[];
  optional?: true;
  required?: true;
  fix: Fix;
}

type StepName = Exclude<keyof typeof CHECKLIST_STEPS, "UNKNOWN" | "STEAMVR_DISCONNECTED" | "STANDABLE_INSTALLED" | "FIRMWARE_UPDATE">;

// Bits are positions in slimevr_state::ChecklistStep::ALL, not protocol IDs.
const orderedSteps = [
  ["NETWORK_PROFILE_PUBLIC", {
    description: "tracking_checklist-NETWORK_PROFILE_PUBLIC-settings_desc",
    fix: { kind: "system", label: "tracking_checklist-NETWORK_PROFILE_PUBLIC-open", url: "ms-settings:network" },
  }],
  ["STEAMVR_HANDS_ENABLED", {
    fix: { kind: "route", label: "settings-sidebar-routing", route: "/settings/routing" },
  }],
  ["TRACKER_ERROR", {
    required: true,
    fix: { kind: "route", label: "settings-sidebar-trackers", route: "/settings/trackers" },
  }],
  ["TRACKERS_REST_CALIBRATION", {
    fix: { kind: "route", label: "settings-sidebar-trackers", route: "/settings/trackers" },
  }],
  ["FULL_RESET", {
    required: true,
    instructions: [
      "onboarding-automatic_mounting-preparation-v2-step-0",
      "onboarding-automatic_mounting-preparation-v2-step-1",
      "onboarding-automatic_mounting-preparation-v2-step-2",
    ],
    fix: { kind: "reset", label: "reset-full", reset: { kind: "Full" } },
  }],
  ["MOUNTING_METHOD", {
    required: true,
    fix: { kind: "route", label: "mounting_method-select", route: "/onboarding/mounting/choose" },
  }],
  ["MOUNTING_CALIBRATION", {
    description: "tracking_checklist-MOUNTING_CALIBRATION-settings_desc",
    fix: { kind: "route", label: "reset-mounting", route: "/" },
  }],
  ["FEET_MOUNTING_CALIBRATION", {
    description: "onboarding-automatic_mounting-mounting_reset-feet-step-0",
    instructions: ["onboarding-automatic_mounting-mounting_reset-feet-step-1"],
    fix: { kind: "reset", label: "reset-mounting-feet", reset: { kind: "MountingPose", parts: ["LeftFoot", "RightFoot"] } },
  }],
  ["UNASSIGNED_HMD", {
    fix: { kind: "route", label: "onboarding-assign_trackers-title", route: "/onboarding/trackers-assign" },
  }],
  ["STAY_ALIGNED_CONFIGURED", {
    optional: true,
    fix: { kind: "route", label: "tracking_checklist-STAY_ALIGNED_CONFIGURED-open", route: "/settings/stay-aligned" },
  }],
  ["VRCHAT_OSC_TRACKING_DISABLED", {
    fix: { kind: "route", label: "tracking_checklist-VRCHAT_OSC_TRACKING_DISABLED-open", route: "/settings/osc/vrchat" },
  }],
  ["VRCHAT_SETTINGS", {
    fix: { kind: "route", label: "tracking_checklist-VRCHAT_SETTINGS-open", route: "/settings/vrc-warnings" },
  }],
] satisfies readonly [StepName, StepSpec][];

export interface ChecklistStepDefinition {
  id: ChecklistStepId;
  bit: number;
  title: string;
  description: string;
  instructions?: readonly string[];
  optional: boolean;
  ignorable: boolean;
  fix: Fix;
}

export const checklistSteps: readonly ChecklistStepDefinition[] = orderedSteps.map(
  ([name, spec]: [StepName, StepSpec], index) => ({
    id: CHECKLIST_STEPS[name],
    bit: 1 << index,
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
  sessionMuteBits.update((sessions) => {
    const current = sessions.get(store) ?? 0;
    const next = muted ? current | step.bit : current & ~step.bit;
    sessions.set(store, next);
    return sessions;
  });
}

export type ChecklistMute = "session" | "persistent";
export type ChecklistStatus = "checking" | "clear" | "required" | "blocked" | "warning";

export interface ChecklistStepView {
  step: ChecklistStepDefinition;
  status: ChecklistStatus;
  mute: ChecklistMute | null;
}

export function readChecklist(props: ChecklistProps) {
  const bits = props.store.checklistBits();
  const checking = bits === 0 && props.store.acceptedRevision() === null;
  const session = sessionMuteBits().get(props.store) ?? 0;
  const persistent = props.persistentMutedSteps?.();
  const active: ChecklistStepView[] = [];
  const muted: ChecklistStepView[] = [];
  let required: ChecklistStepView | undefined;
  let warning: ChecklistStepView | undefined;
  let remaining = 0;

  for (const step of checklistSteps) {
    const mute = !step.ignorable ? null : persistent?.has(step.id) ? "persistent" : session & step.bit ? "session" : null;
    const pending = (bits & step.bit) !== 0;
    const status = checking ? "checking" : !pending ? "clear" : step.optional ? "warning" : required ? "blocked" : "required";
    const row: ChecklistStepView = { step, status, mute };
    if (mute) {
      muted.push(row);
      continue;
    }
    active.push(row);
    if (!pending) continue;
    remaining += 1;
    if (step.optional) warning ??= row;
    else required ??= row;
  }

  return { active, muted, checking, remaining, next: required ?? warning, required: required !== undefined };
}

export const checklistLinks = {
  OscTrackingLink: "https://docs.slimevr.dev/server/osc-information.html",
};
