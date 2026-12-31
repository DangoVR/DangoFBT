import { handSlotClass } from "../../lib/trackerDisplay";
import type { EngineStore, OnboardingRoute } from "../../store";

export const wizardStages = [
  { id: "connect", routes: ["/onboarding/quiz/slime-set", "/onboarding/add-trackers", "/onboarding/connect-trackers", "/onboarding/dongle", "/onboarding/firmware-tool"] },
  { id: "assign", routes: ["/onboarding/trackers-assign"] },
  { id: "mounting", routes: ["/onboarding/mounting/choose", "/onboarding/mounting/auto", "/onboarding/mounting/step", "/onboarding/mounting/manual"] },
  { id: "usage", routes: ["/onboarding/quiz/usage", "/onboarding/quiz/runtime", "/onboarding/quiz/mocap-pos"] },
  { id: "proportions", routes: ["/onboarding/body-proportions/scaled", "/onboarding/body-proportions/manual", "/onboarding/body-proportions/auto", "/onboarding/body-proportions/game-offsets"] },
] as const satisfies readonly { id: string; routes: readonly OnboardingRoute[] }[];

export type WizardStage = typeof wizardStages[number];
export type WizardStageId = WizardStage["id"];
export type StageReadiness = Readonly<Record<WizardStageId, boolean>>;

export function stageFor(route: OnboardingRoute | null) {
  return wizardStages.find((stage) => stage.routes.some((path) => path === route));
}

export interface TrackerSummaryCounts {
  online: number;
  assigned: number;
  configured: boolean;
}

export function trackerSummary(store: Pick<EngineStore, "trackerKeys" | "tracker">, previous?: TrackerSummaryCounts): TrackerSummaryCounts {
  let online = 0;
  let assigned = 0;
  let configured = false;
  for (const key of store.trackerKeys()) {
    const tracker = store.tracker(key);
    if (!tracker || handSlotClass(tracker) !== "physical") continue;
    if (tracker.assignedBone) configured = true;
    if (tracker.status.kind === "Disconnected") continue;
    online++;
    if (tracker.assignedBone) assigned++;
  }
  if (previous && previous.online === online && previous.assigned === assigned && previous.configured === configured) return previous;
  return { online, assigned, configured };
}

const pendingMounting = (1 << 5) | (1 << 6);

export function evaluateStageReadiness(state: {
  online: number;
  assigned: number;
  pairedReceiver: boolean;
  mountingMethod?: string;
  checklistBits: number;
  usageReady: boolean;
  proportionsReady?: boolean;
}): StageReadiness {
  return {
    connect: state.online > 0 || state.pairedReceiver,
    assign: state.online > 0 && state.online === state.assigned,
    mounting: !!state.mountingMethod && state.mountingMethod !== "unknown" && !(state.checklistBits & pendingMounting),
    usage: state.usageReady,
    proportions: !!state.proportionsReady,
  };
}

export function resolveSmartStartStage(ready: StageReadiness, after?: WizardStage) {
  const start = after ? wizardStages.indexOf(after) + 1 : 0;
  return wizardStages.find((stage, index) => index >= start && !ready[stage.id]) ?? wizardStages[4];
}
