import { signal, type Signal } from "nsh";
import type { RoutingCell, SettingsBackend } from "../pages/settings";
import type { Bone, EngineStore, ProfileEpoch, Translate } from "../store";
import { supportsSteamVrOutputs, type PlatformCapabilities } from "./platformCapabilities";

export const gameOutputBones = [
  "Hip", "LeftFoot", "RightFoot", "LeftUpperLeg", "RightUpperLeg", "UpperChest", "LeftUpperArm", "RightUpperArm",
] as const satisfies readonly Bone[];

const routed = (cell: RoutingCell | undefined) => cell === "on" || cell === "required";

export function activeGameOutputs(props: {
  store: { t: Translate };
  settings?: SettingsBackend;
  capabilities?: PlatformCapabilities;
}): { checked: boolean; targets: string[] } {
  const { settings, store: { t } } = props;
  const matrix = settings?.routing?.();
  if (!matrix) return { checked: false, targets: [] };
  const values = settings?.values?.();
  const targets: string[] = [];
  if (supportsSteamVrOutputs(props.capabilities) && values?.driverEnabled !== false
    && values?.driverTrackerOutput !== false && gameOutputBones.some((bone) => routed(matrix[bone]?.driver))) {
    targets.push(t("settings-routing-output-driver"));
  }
  if (values?.vrcEnabled !== false && gameOutputBones.some((bone) => routed(matrix[bone]?.vrchat))) {
    targets.push(t("settings-routing-output-vrc_osc"));
  }
  return { checked: true, targets };
}

const reminders = new WeakMap<EngineStore, Signal<ProfileEpoch | null>>();

function reminder(store: EngineStore) {
  let epoch = reminders.get(store);
  if (!epoch) {
    epoch = signal<ProfileEpoch | null>(null);
    reminders.set(store, epoch);
  }
  return epoch;
}

export function markGameOutputChanged(store: EngineStore) {
  reminder(store).set(store.profileEpoch());
}

export function gameRecalibrationNeeded(store: EngineStore) {
  const epoch = reminder(store)();
  return epoch !== null && epoch === store.profileEpoch();
}

export function clearGameRecalibration(store: EngineStore) {
  reminders.get(store)?.set(null);
}
