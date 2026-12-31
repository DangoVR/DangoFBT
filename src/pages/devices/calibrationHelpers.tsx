import { computed, Text, View } from "nsh";
import type { CalibrationCoverageEvent, CalibrationGuideConfig } from "../../components/Viewport3D";
import type {
  CalibrationSessionSnapshot,
  CalibrationStage,
  FrozenTrackerTarget,
} from "../../store/deviceManagement";
import type { Translate } from "../../store/types";
import { CardDescription, StatusDot, type Status } from "../../ui";

export function runningStep(stage: CalibrationStage) {
  return typeof stage === "object" && "running" in stage ? stage.running : undefined;
}

export function completedPoses(session: CalibrationSessionSnapshot): number | undefined {
  if (session.kind !== "accel18Pose") return undefined;
  const step = runningStep(session.stage);
  if (!step) return undefined;
  const { phase, detail } = step;
  // WAIT_POSE and CAPTURE_POSE name the next pose, while POSE_DONE reports the count.
  if (phase === 5 || phase === 6) return Math.max(0, Math.min(18, detail - 1));
  if (phase === 7) return Math.min(18, detail);
  return undefined;
}

export type CalibrationFeedback = { label: string; status: Status };

export interface CalibrationViewportRenderProps {
  scene: "imu";
  trackerKey: string;
  calibrationGuide: CalibrationGuideConfig;
  resetCamera: number;
  onCalibrationCoverage: (event: CalibrationCoverageEvent) => void;
  t: Translate;
  class: string;
}

function receipt(session: CalibrationSessionSnapshot, t: Translate) {
  return "directSerial" in session.target ? t("devices-cal-usb-sent") : t("devices-cal-received");
}

export function sameTarget(a: FrozenTrackerTarget, b: FrozenTrackerTarget): boolean {
  if ("wireless" in a) {
    if (!("wireless" in b)) return false;
    const left = a.wireless;
    const right = b.wireless;
    return left.persistentId === right.persistentId && left.receiverSerial === right.receiverSerial
      && left.slot === right.slot && left.rfAddr.every((byte, i) => byte === right.rfAddr[i]);
  }
  if ("directSerial" in a) {
    return "directSerial" in b && a.directSerial.identity === b.directSerial.identity
      && a.directSerial.portGen === b.directSerial.portGen && a.directSerial.portId === b.directSerial.portId;
  }
  return "wifiUdp" in b && a.wifiUdp.deviceId === b.wifiUdp.deviceId && a.wifiUdp.host === b.wifiUdp.host;
}

export function calibrationStageActive(stage: CalibrationStage): boolean {
  return stage === "preparing" || stage === "dispatched" || stage === "accepted" || runningStep(stage) !== undefined;
}

export function isCalibrationObserving(session: CalibrationSessionSnapshot): boolean {
  return session.observing ?? calibrationStageActive(session.stage);
}

export function isCalibrationTerminal(stage: CalibrationStage): boolean {
  return stage === "applied" || stage === "appliedWithStorageWarning"
    || (typeof stage === "object" && ("failed" in stage || "rejected" in stage));
}

const phaseKeys: Partial<Record<number, string>> = {
  1: "devices-cal-phase-identify",
  2: "devices-cal-phase-wait-still",
  3: "devices-cal-phase-retrim",
  4: "devices-cal-phase-collect",
  5: "devices-cal-phase-wait-pose",
  6: "devices-cal-phase-capture-pose",
  7: "devices-cal-phase-pose-done",
  8: "devices-cal-phase-retry",
  9: "devices-cal-phase-wait-rotation",
  10: "devices-cal-phase-record-rotation",
  11: "devices-cal-phase-fit",
  12: "devices-cal-phase-freeze",
  13: "devices-cal-phase-validate",
  14: "devices-cal-phase-probation",
  15: "devices-cal-phase-apply-pending",
  16: "devices-cal-applied",
  17: "devices-cal-phase-confirm",
  18: "devices-cal-phase-storage",
  19: "devices-cal-phase-coverage",
};

export function calibrationStageStatus(session: CalibrationSessionSnapshot, t: Translate): CalibrationFeedback {
  const stage = session.stage;
  if (typeof stage === "object") {
    if ("rejected" in stage) return { label: t("devices-cal-rejected"), status: "error" };
    if ("failed" in stage) return { label: t("devices-cal-failed"), status: "error" };
    if ("uncertain" in stage) return { label: t("devices-cal-uncertain"), status: "warning" };
    const { phase, detail } = stage.running;
    const key = phaseKeys[phase];
    if (!key) return { label: t("devices-cal-phase", stage.running), status: "info" };
    const label = phase === 5 || phase === 6 ? t(key, { pose: Math.max(1, Math.min(18, detail)) })
      : phase === 7 ? t(key, { count: Math.min(18, detail) }) : t(key);
    return { label, status: "info" };
  }
  switch (stage) {
    case "idle": return { label: t("devices-cal-idle"), status: "info" };
    case "preparing": return { label: t("devices-cal-preparing"), status: "info" };
    case "dispatched": return { label: session.evidence.writeReceipt ? receipt(session, t) : t("devices-cal-sent"), status: "info" };
    case "accepted": return { label: t("devices-cal-accepted"), status: "info" };
    case "observingStopped": return { label: t("devices-cal-stopped"), status: "warning" };
    case "appliedWithStorageWarning":
    case "applied":
      if (stage === "appliedWithStorageWarning" || session.evidence.storageWarning) {
        return { label: t("devices-cal-storage-warning"), status: "warning" };
      }
      return { label: session.kind === "tcalHeated" ? t("devices-cal-heat-applied") : t("devices-cal-applied"), status: "ok" };
  }
}

export function CalibrationNotice(props: CalibrationFeedback) {
  return (
    <View class="flex-row items-center gap-2">
      <StatusDot status={props.status} />
      <Text class="min-w-0 flex-1 text-(length:--type-sm) text-foreground">{props.label}</Text>
    </View>
  );
}

export function CalibrationProgress(props: { session: CalibrationSessionSnapshot; poses?: number; t: Translate }) {
  const status = computed(() => calibrationStageStatus(props.session, props.t));
  const poses = computed(() => props.poses ?? completedPoses(props.session));
  return (
    <View class="gap-1">
      <CalibrationNotice status={status().status} label={status().label} />
      <If when={poses() !== undefined}>
        <Text class="font-mono tabular-nums">{props.t("devices-cal-poses", { count: poses()! })}</Text>
      </If>
      <If when={(props.session.evidence.writeReceipt && props.session.stage !== "dispatched")
        || (props.session.evidence.trackerAccepted && props.session.stage !== "accepted")}>
        <View class="flex-row flex-wrap gap-x-3 gap-y-1">
          <If when={props.session.evidence.writeReceipt && props.session.stage !== "dispatched"}>
            <CardDescription>{receipt(props.session, props.t)}</CardDescription>
          </If>
          <If when={props.session.evidence.trackerAccepted && props.session.stage !== "accepted"}>
            <CardDescription>{props.t("devices-cal-accepted")}</CardDescription>
          </If>
        </View>
      </If>
      <If when={props.session.evidence.storageWarning && props.session.stage !== "applied" && props.session.stage !== "appliedWithStorageWarning"}>
        <CalibrationNotice status="warning" label={props.t("devices-cal-save-failed")} />
      </If>
    </View>
  );
}
