import { cleanup, computed, effect, linkedSignal, signal, Text, View, type JSX } from "nsh";
import { Viewport3D, type CalibrationCoverageEvent, type CalibrationGuideConfig } from "../../components/Viewport3D";
import { getPlatformCapabilities } from "../../lib/platformCapabilities";
import type {
  CalibrationResetScope, CalibrationSessionSnapshot, CalibrationStage, DeviceManagementController, FrozenTrackerTarget,
  SensorAxis, SensorCalibrationKind, TcalSetting, ThermalDumpAnalysisSnapshot, TrackerAction, TrackerCapabilities,
} from "../../store/deviceManagement";
import type { Translate } from "../../store/types";
import { AlertDialog, Badge, Button, CardDescription, Checkbox, Collapsible, Icon, NumberInput, Progress, StatusDot, Switch, Tabs, type Status } from "../../ui";
import { ThermalCurveChart } from "./ThermalCurveChart";
import {
  completedPoses, createDevicesWorkspaceState, rememberCalibrationPoses, runningStep,
  type CalibrationGuideSection as Guide, type CalibrationWorkspaceState,
} from "./workspaceState";

type Feedback = { label: string; status: Status };
type RetryKind = Exclude<SensorCalibrationKind, object> | "gyro";

function receipt(session: CalibrationSessionSnapshot, t: Translate) {
  return "directSerial" in session.target ? t("devices-cal-usb-sent") : t("devices-cal-received");
}

export function calibrationStageActive(stage: CalibrationStage) {
  return stage === "preparing" || stage === "dispatched" || stage === "accepted" || runningStep(stage) !== undefined;
}

export function isCalibrationObserving(session: CalibrationSessionSnapshot) {
  return session.observing ?? calibrationStageActive(session.stage);
}

export function isCalibrationTerminal(stage: CalibrationStage) {
  return stage === "applied" || stage === "appliedWithStorageWarning"
    || (typeof stage === "object" && ("failed" in stage || "rejected" in stage));
}

function accelCaptureFinished(phase: number | undefined) {
  return phase === 11 || phase === 13 || phase === 15 || phase === 16;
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

export function calibrationStageStatus(session: CalibrationSessionSnapshot, t: Translate): Feedback {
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

function Notice(props: Feedback) {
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
      <Notice status={status().status} label={status().label} />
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
        <Notice status="warning" label={props.t("devices-cal-save-failed")} />
      </If>
    </View>
  );
}

export interface CalibrationViewportRenderProps {
  scene: "imu";
  trackerKey: string;
  calibrationGuide: CalibrationGuideConfig;
  resetCamera: number;
  onCalibrationCoverage: (event: CalibrationCoverageEvent) => void;
  t: Translate;
  class: string;
}

interface GuideProps {
  workspaceState?: CalibrationWorkspaceState;
  controller: DeviceManagementController;
  target: FrozenTrackerTarget;
  capabilities: TrackerCapabilities;
  name: string;
  magEnabled?: boolean | null;
  trackerKey?: string | null;
  renderCalibrationViewport?: (props: CalibrationViewportRenderProps) => JSX.Element;
  busy: boolean;
  t: Translate;
  saveSvgPath?: (defaultName: string) => Promise<string | null>;
}

const axes = ["x", "y", "z"] as const;
const defaultTurns = 10;
const legendKeys = {
  accel18: "devices-cal-3d-accel-legend",
  magSphere: "devices-cal-3d-mag-legend",
  gyroAxis: "devices-cal-3d-gyro-legend",
};
const scopes: readonly CalibrationResetScope[] = ["zro", "acc", "bat", "mag", "tcal"];
const scopeKeys = {
  zro: "devices-cal-zro", acc: "devices-cal-accel", bat: "devices-cal-battery", mag: "devices-cal-mag", tcal: "devices-cal-tcal",
};
const settings: readonly TcalSetting[] = ["compensation", "autoSampling", "onBoot"];
const settingKeys = {
  compensation: "devices-cal-compensation", autoSampling: "devices-cal-auto-sampling", onBoot: "devices-cal-on-boot",
};

type Confirmation = { id: string; label: string; description: string; available: () => boolean };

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

function integer(value: number | null, min: number, max: number): value is number {
  return value !== null && Number.isInteger(value) && value >= min && value <= max;
}

function guideMode(kind: SensorCalibrationKind): CalibrationGuideConfig["mode"] | undefined {
  if (kind === "accel18Pose") return "accel18";
  if (kind === "magnetometerManual") return "magSphere";
  if (typeof kind === "object") return "gyroAxis";
}

export function SensorCalibrationGuides(props: GuideProps) {
  const caps = () => props.capabilities.calibrations;
  const workspace = props.workspaceState ?? createDevicesWorkspaceState().calibration;
  const open = workspace.openSection;
  const pending = signal(false);
  const savedCoverage = workspace.coverage;
  const feedback = signal<(Feedback & { guide: Guide | null }) | null>(null);
  const axis = workspace.gyroAxis;
  const turns = workspace.gyroTurns;
  const targetTurns = computed<number>((previous) => {
    const value = turns();
    return integer(value, 1, 100) ? value : previous ?? defaultTurns;
  });
  const axisLabel = (key: SensorAxis) => props.t("devices-cal-curve-axis", { axis: key.toUpperCase() });
  const manualOpen = signal(false);
  const offsets = { x: signal<number | null>(0), y: signal<number | null>(0), z: signal<number | null>(0) };
  const validOffsets = () => axes.every((key) => integer(offsets[key](), -32768, 32767));
  const selected = signal<readonly CalibrationResetScope[]>([]);
  const resettable = computed(() => scopes.filter((scope) => props.capabilities.resets[scope]));
  const requested = signal<Partial<Record<TcalSetting | "auto", boolean>>>({});
  const liveMag = computed(() => props.magEnabled);
  const pendingMag = linkedSignal<{ desired: boolean; baseline: boolean | null | undefined } | null>(() => {
    props.target;
    liveMag();
    return null;
  });
  effect(() => {
    const request = pendingMag();
    if (!request || liveMag() !== request.baseline || liveMag() === request.desired) return;
    const timer = setTimeout(() => {
      pendingMag.set(null);
      feedback.set({ guide: "mag", status: "warning", label: props.t("devices-cal-mag-unconfirmed") });
    }, 5000);
    return () => clearTimeout(timer);
  });
  const magChecked = () => {
    const request = pendingMag();
    const live = liveMag();
    return request && live === request.baseline ? request.desired : live ?? false;
  };
  const curve = signal<{ text: string; analysis: ThermalDumpAnalysisSnapshot } | null>(null);
  const desktop = getPlatformCapabilities().desktopSerialAndFlash;
  const canRead = () => desktop && "directSerial" in props.target && caps().tcalDumpChart === "available";
  let disposed = false;
  cleanup(() => { disposed = true; });

  const targetKey = computed(() => {
    const target = props.target;
    if ("wireless" in target) return target.wireless.persistentId;
    return "wifiUdp" in target ? target.wifiUdp.deviceId : target.directSerial.identity;
  });
  const targetSession = computed(() => {
    const session = props.controller.activeCalibration();
    return session && sameTarget(session.target, props.target) ? session : undefined;
  });
  const observing = computed(() => {
    const session = props.controller.activeCalibration();
    return session && isCalibrationObserving(session) ? session : undefined;
  });
  function startLabel(kind: RetryKind) {
    const session = targetSession();
    if (session && typeof session.stage === "object" && ("failed" in session.stage || "rejected" in session.stage)
      && (typeof session.kind === "object" ? kind === "gyro" && session.kind.gyroSensitivity.axis === axis() : kind === session.kind)) {
      return props.t("devices-cal-retry");
    }
    return props.t(kind === "tcalHeated" ? "devices-cal-heat" : "devices-cal-start");
  }
  function disabled(retry?: RetryKind) {
    if (props.busy || pending()) return true;
    const session = observing();
    if (!session) return false;
    if (session !== targetSession() || !isCalibrationTerminal(session.stage)) return true;
    return typeof session.kind === "object" ? retry !== "gyro" : retry !== session.kind;
  }
  function guideSession(mode: CalibrationGuideConfig["mode"]) {
    const session = targetSession();
    if (!session || guideMode(session.kind) !== mode) return;
    if (typeof session.kind === "object" && session.kind.gyroSensitivity.axis !== axis()) return;
    return session;
  }
  const nextAxis = computed<SensorAxis | undefined>(() => {
    const session = targetSession();
    if (!session || typeof session.kind !== "object" || session.kind.gyroSensitivity.axis !== axis()
      || (session.stage !== "applied" && session.stage !== "appliedWithStorageWarning")) return undefined;
    return axis() === "x" ? "y" : axis() === "y" ? "z" : undefined;
  });

  async function run(work: (target: FrozenTrackerTarget) => Promise<Feedback | void>, confirm?: Confirmation,
    retry?: RetryKind) {
    if (disposed || disabled(retry)) return;
    const tail = observing();
    const target = props.target;
    const guide = open();
    pending.set(true);
    try {
      if (confirm) {
        const result = await AlertDialog.show({
          closeOnEscape: true,
          title: props.t("devices-cal-confirm-target", { name: props.name, action: confirm.label }),
          description: confirm.description,
          actions: [
            { id: "cancel", label: props.t("devices-cal-cancel"), role: "cancel" },
            { id: confirm.id, label: confirm.label, role: "destructive" },
          ],
        });
        if (result.action !== confirm.id || disposed || props.busy || !confirm.available()
          || !sameTarget(target, props.target)) return;
      }
      feedback.set(null);
      if (tail && observing()?.sessionId === tail.sessionId) {
        await props.controller.stopCalibrationObservation(tail.sessionId);
        if (disposed || !sameTarget(target, props.target)) return;
      }
      const notice = await work(target);
      if (!disposed && notice) feedback.set({ ...notice, guide });
    } catch {
      if (!disposed) feedback.set({ guide, status: "error", label: props.t("devices-cal-request-failed") });
    } finally {
      if (!disposed) pending.set(false);
    }
  }

  function resetProgress(mode: CalibrationGuideConfig["mode"]) {
    const sessionId = guideSession(mode)?.sessionId;
    if (sessionId !== undefined) {
      if (savedCoverage()?.sessionId === sessionId) savedCoverage.set(null);
      const poses = workspace.confirmedPoses();
      if (mode === "accel18" && poses?.sessionId === sessionId) {
        workspace.confirmedPoses.set({ ...poses, baseline: poses.count });
      }
    }
    const key = targetKey();
    workspace.guideResets.update(resets => {
      const current = resets.get(key);
      const token = (current?.[mode]?.token ?? 0) + 1;
      return new Map(resets).set(key, { ...current, [mode]: { token, sessionId } });
    });
  }

  function start(kind: SensorCalibrationKind, confirm?: Confirmation) {
    void run(async (target) => {
      const mode = guideMode(kind);
      if (mode) resetProgress(mode);
      const started = await props.controller.startCalibration(target, kind);
      rememberCalibrationPoses(workspace, started);
    }, confirm, typeof kind === "object" ? "gyro" : kind);
  }

  function action(command: TrackerAction, confirm?: Confirmation, sent?: () => void) {
    void run(async (target) => {
      const result = await props.controller.executeAction({ tracker: { target, action: command } });
      if (disposed || !sameTarget(target, props.target)) return;
      sent?.();
      if (result === "complete") return { label: props.t("devices-cal-complete"), status: "ok" };
      return { label: result === "accepted" ? props.t("devices-cal-accepted") : props.t("devices-cal-sent"), status: "info" };
    }, confirm);
  }

  function toggleMag(desired: boolean) {
    const baseline = liveMag();
    action({ setMagnetometer: { enabled: desired } }, undefined, () => pendingMag.set({ desired, baseline }));
  }

  function reset() {
    const choices = selected().filter((scope) => props.capabilities.resets[scope]);
    if (!choices.length) return;
    action({ resetCalibration: { scopes: choices } }, {
      id: "reset", label: props.t("devices-cal-reset-confirm"),
      description: props.t("devices-cal-reset-warning", { scopes: choices.map((scope) => props.t(scopeKeys[scope])).join(", ") }),
      available: () => choices.every((scope) => props.capabilities.resets[scope]),
    }, () => selected.set([]));
  }

  function readCurve() {
    void run(async (target) => {
      const text = await props.controller.readDirectTcalDump(target);
      if (disposed) return;
      const analysis = await props.controller.analyzeTcalDump(text);
      if (!disposed) curve.set({ text, analysis });
    });
  }

  async function exportSvg() {
    const dump = curve();
    if (!dump || !props.saveSvgPath || disposed || disabled()) return;
    pending.set(true);
    feedback.set(null);
    try {
      const path = await props.saveSvgPath("DangoFBT-TCal.svg");
      if (!path || disposed) return;
      await props.controller.exportTcalSvg(dump.text, path);
      if (!disposed) feedback.set({ guide: "tcal", label: props.t("devices-cal-exported"), status: "ok" });
    } finally {
      if (!disposed) pending.set(false);
    }
  }

  function Calibration3DStage(stage: { mode: CalibrationGuideConfig["mode"]; trackerKey: string }) {
    const Viewport = props.renderCalibrationViewport ?? Viewport3D;
    const resetCam = signal(0);
    const run = computed(() => guideSession(stage.mode));
    const coverage = computed(() => {
      const saved = savedCoverage();
      if (saved && saved.sessionId === run()?.sessionId && saved.event.mode === stage.mode) return saved.event;
    });
    function recordCoverage(event: CalibrationCoverageEvent) {
      const session = run();
      if (session && event.mode === stage.mode) savedCoverage.set({ sessionId: session.sessionId, event });
    }
    const isActive = computed(() => {
      const session = run();
      if (!session || !isCalibrationObserving(session) || !calibrationStageActive(session.stage)) return false;
      const phase = runningStep(session.stage)?.phase;
      if (session.kind === "accel18Pose") return !accelCaptureFinished(phase);
      if (session.kind === "magnetometerManual") return phase !== 11 && phase !== 15 && phase !== 16;
      return phase !== 2 && phase !== 4 && phase !== 13 && phase !== 15 && phase !== 16;
    });
    const guide = computed<CalibrationGuideConfig>(() => {
      const mode = stage.mode;
      const session = run();
      const sessionKey = session ? String(session.sessionId) : `manual:${targetKey()}`;
      const reset = workspace.guideResets().get(targetKey())?.[mode];
      const resetToken = reset?.token ?? 0;
      const active = isActive();
      if (mode === "gyroAxis") {
        const phase = session && runningStep(session.stage)?.phase;
        const goal = session && typeof session.kind === "object" && reset?.sessionId !== session.sessionId
          ? session.kind.gyroSensitivity.revolutions : targetTurns();
        return { mode, sessionKey, active, axis: axis(), targetTurns: goal,
          resetToken: phase === 2 || phase === 4 ? resetToken + 1 : resetToken };
      }
      if (mode === "accel18" && session) {
        const poses = workspace.confirmedPoses();
        const count = poses?.sessionId === session.sessionId ? poses.count - poses.baseline : completedPoses(session);
        return { mode, sessionKey, active, firmwareCompletedCount: count, resetToken };
      }
      return { mode, sessionKey, active, resetToken };
    });
    const covered = () => coverage()?.covered ?? 0;
    const total = () => coverage()?.total ?? (stage.mode === "accel18" ? 18 : 32);
    const recordedTarget = computed(() => guide().targetTurns ?? targetTurns());
    const percent = () => stage.mode === "gyroAxis"
      ? 100 * (coverage()?.turns ?? 0) / recordedTarget() : 100 * covered() / total();
    const done = computed(() => percent() >= 100);
    const readout = computed(() => {
      switch (stage.mode) {
        case "accel18": return props.t("devices-cal-3d-poses", { covered: covered() });
        case "magSphere": return props.t("devices-cal-3d-patches", {
          percent: Math.round(percent()), covered: covered(), total: total(),
        });
        case "gyroAxis": return props.t("devices-cal-3d-turns", { turns: (coverage()?.turns ?? 0).toFixed(1), target: recordedTarget() });
      }
    });

    return (
      <View class="min-w-0 gap-2">
        <Viewport scene="imu" trackerKey={stage.trackerKey} calibrationGuide={guide()} resetCamera={resetCam()}
          onCalibrationCoverage={recordCoverage}
          t={props.t} class="h-64 w-full overflow-hidden rounded-lg border border-border bg-muted/40" />
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <Badge label={readout()} textClass="tabular-nums" />
          <Badge class="max-w-full" status={done() ? "ok" : isActive() ? "info" : undefined}
            label={props.t(done() ? "devices-cal-3d-done" : isActive() ? "devices-cal-3d-recording" : "devices-cal-3d-idle")} />
          <If when={stage.mode === "gyroAxis"}>
            <Text class="text-(length:--type-sm) tabular-nums">{props.t("devices-cal-3d-rate", { rate: Math.round(coverage()?.rateDps ?? 0) })}</Text>
          </If>
        </View>
        <Progress value={percent()} accessibilityLabel={readout()} />
        <CardDescription>{props.t(legendKeys[stage.mode])}</CardDescription>
        <View class="flex-row flex-wrap gap-2">
          <Button size="sm" class="pointer-coarse:min-h-12" icon="rotate-ccw" testID="cal-3d-reset"
            label={props.t("devices-cal-3d-reset")} onPress={() => resetProgress(stage.mode)} />
          <Button size="sm" class="pointer-coarse:min-h-12" icon="camera" testID="cal-3d-camera"
            label={props.t("preview-reset_camera")} onPress={() => resetCam.update((value) => value + 1)} />
        </View>
      </View>
    );
  }

  function Section(section: { id: Guide; label: string; mode?: CalibrationGuideConfig["mode"]; children?: JSX.Element }) {
    return (
      <Collapsible class="border-b border-border" label={section.label} open={open() === section.id}
        onOpenChange={(event) => open.set(event.open ? section.id : null)}>
        <View class={section.mode && props.trackerKey
          ? "grid grid-cols-1 items-start gap-4 lg:grid-cols-[minmax(0,1fr)_minmax(340px,420px)]" : "gap-2"}>
          <View class="min-w-0 gap-2">
            {section.children}
            <If when={feedback()?.guide === section.id ? feedback() : null}>
              {(notice) => <Notice status={notice().status} label={notice().label} />}
            </If>
          </View>
          <If when={open() === section.id ? section.mode : undefined}>{(mode) => (
            <If when={props.trackerKey} else={<CardDescription>{props.t("devices-cal-3d-wireless")}</CardDescription>}>
              {(key) => <Calibration3DStage mode={mode()} trackerKey={key()} />}
            </If>
          )}</If>
        </View>
      </Collapsible>
    );
  }

  function ManualOffsets() {
    return (
      <View class="gap-2">
        <CardDescription>{props.t("devices-cal-offsets")}</CardDescription>
        <View class="flex-row flex-wrap gap-3">
          <Each of={axes} key={(key) => key}>{(key) => (
            <View class="flex-row items-center gap-1">
              <Text>{axisLabel(key())}</Text>
              <NumberInput class="w-44 pointer-coarse:min-h-12" testID={`cal-manual-${key()}`} accessibilityLabel={axisLabel(key())}
                min={-32768} max={32767} step={1} value={offsets[key()]()} disabled={disabled()}
                onChange={(event) => offsets[key()].set(event.value)} />
            </View>
          )}</Each>
        </View>
        <View class="flex-row flex-wrap gap-2">
          <Button class="pointer-coarse:min-h-12" testID="cal-manual-apply" label={props.t("devices-cal-gyro-apply")}
            disabled={disabled() || !validOffsets()}
            onPress={() => action({ setGyroSensitivity: { xCdeg: offsets.x()!, yCdeg: offsets.y()!, zCdeg: offsets.z()! } })} />
          <Button class="pointer-coarse:min-h-12" testID="cal-manual-reset" variant="destructive"
            label={props.t("devices-cal-gyro-reset")} disabled={disabled()}
            onPress={() => action("resetGyroSensitivity", {
              id: "resetGyro", label: props.t("devices-cal-gyro-reset"), description: props.t("devices-cal-gyro-reset-warning"),
              available: () => caps().gyroSensManual === "available",
            }, () => axes.forEach((key) => offsets[key].set(0)))} />
        </View>
      </View>
    );
  }

  function Setting(setting: { id: TcalSetting | "auto"; label: string; testID: string }) {
    function change(enabled: boolean) {
      const id = setting.id;
      const command = id === "auto" ? { setMagnetometerAuto: { enabled } } : { setTcal: { setting: id, enabled } };
      action(command, undefined, () => requested.set({ ...requested(), [id]: enabled }));
    }
    return (
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <Text class="min-w-0 grow basis-40 text-(length:--type-sm)">{setting.label}</Text>
        <View class="flex-row gap-1">
          <Each of={[true, false]}>{(enabled) => (
            <Button size="sm" class="pointer-coarse:min-h-12" testID={`${setting.testID}-${enabled() ? "on" : "off"}`}
              label={props.t(enabled() ? "devices-cal-send-on" : "devices-cal-send-off")} accessibilityHint={setting.label}
              selected={requested()[setting.id] === enabled()} variant={requested()[setting.id] === enabled() ? "primary" : "secondary"}
              disabled={disabled()} onPress={() => change(enabled())} />
          )}</Each>
        </View>
      </View>
    );
  }

  return (
    <View class="gap-1">
      <If when={caps().zro === "available"}>
        <Section id="zro" label={props.t("devices-cal-zro")}>
          <CardDescription>{props.t("devices-cal-still")}</CardDescription>
          <Button class="self-start pointer-coarse:min-h-12" testID="cal-zro-start" variant="primary" label={startLabel("gyroZro")}
            disabled={disabled("gyroZro")} onPress={() => start("gyroZro")} />
        </Section>
      </If>
      <If when={caps().accel18pose === "available"}>
        <Section id="accel" label={props.t("devices-cal-accel")} mode="accel18">
          <CardDescription>{props.t("devices-cal-accel-guide")}</CardDescription>
          <Button class="self-start pointer-coarse:min-h-12" testID="cal-accel-start" variant="primary" label={startLabel("accel18Pose")}
            disabled={disabled("accel18Pose")} onPress={() => start("accel18Pose")} />
        </Section>
      </If>
      <If when={caps().gyroSensAuto === "available" || caps().gyroSensManual === "available"}>
        <Section id="gyro" label={props.t("devices-cal-gyro")} mode={caps().gyroSensAuto === "available" ? "gyroAxis" : undefined}>
          <CardDescription>{props.t("devices-cal-board-axis")}</CardDescription>
          <If when={caps().gyroSensAuto === "available"}>
            <View class="flex-row flex-wrap items-center gap-2">
              <Tabs<SensorAxis> value={axis()} onChange={(event) => axis.set(event.value)}
                options={axes.map((key) => ({ value: key, label: axisLabel(key), testID: `cal-gyro-${key}`, disabled: disabled() }))} />
              <Text>{props.t("devices-cal-revolutions")}</Text>
              <NumberInput testID="cal-revolutions" class="w-36 pointer-coarse:min-h-12" accessibilityLabel={props.t("devices-cal-revolutions")}
                min={1} max={100} step={1} value={turns()} disabled={disabled()} onChange={(event) => turns.set(event.value)} />
            </View>
            <CardDescription>{integer(turns(), 1, 100)
              ? props.t("devices-cal-spin", { axis: axis().toUpperCase(), count: turns()! }) : props.t("devices-cal-turn-range")}</CardDescription>
            <View class="flex-row flex-wrap gap-2">
              <Button class="pointer-coarse:min-h-12" testID="cal-gyro-start" variant="primary" label={startLabel("gyro")}
                disabled={disabled("gyro") || !integer(turns(), 1, 100)} onPress={() => start({ gyroSensitivity: { axis: axis(), revolutions: turns()! } })} />
              <If when={nextAxis()}>{(next) => (
                <Button class="pointer-coarse:min-h-12" testID="cal-next-axis" label={props.t("devices-cal-next-axis", { axis: next().toUpperCase() })}
                  disabled={disabled("gyro")} onPress={() => run(async () => { axis.set(next()); }, undefined, "gyro")} />
              )}</If>
            </View>
          </If>
          <If when={caps().gyroSensManual === "available"}>
            <If when={caps().gyroSensAuto === "available"} else={<ManualOffsets />}>
              <Collapsible label={props.t("devices-cal-manual-section")} class="border-t border-border pt-2"
                open={manualOpen()} onOpenChange={(event) => manualOpen.set(event.open)}>
                <ManualOffsets />
              </Collapsible>
            </If>
          </If>
        </Section>
      </If>
      <If when={caps().magToggle === "available" || caps().magOnline === "available" || caps().magCal === "available"}>
        <Section id="mag" label={props.t("devices-cal-mag")} mode={caps().magCal === "available" ? "magSphere" : undefined}>
          <If when={caps().magToggle === "available"}>
            <Switch class="pointer-coarse:min-h-12" testID="cal-mag-toggle" label={props.t("devices-cal-mag-toggle")} disabled={disabled()}
              checked={magChecked()} onChange={(event) => toggleMag(event.checked)} />
          </If>
          <If when={caps().magOnline === "available"}>
            <Setting id="auto" label={props.t("devices-cal-mag-auto")} testID="cal-mag-auto" />
            <CardDescription>{props.t("devices-cal-write-only")}</CardDescription>
          </If>
          <If when={caps().magCal === "available"}>
            <CardDescription>{props.t("devices-cal-mag-guide")}</CardDescription>
            <If when={caps().magToggle === "available" && !magChecked()}>
              <View class="flex-row items-start gap-2">
                <Icon name="alert-triangle" size={16} tone="warning-text" class="mt-0.5 shrink-0" />
                <Text class="min-w-0 flex-1 text-(length:--type-sm) text-warning-text">{props.t("devices-cal-mag-disabled-hint")}</Text>
              </View>
            </If>
            <View class="flex-row flex-wrap gap-2">
              <Button class="pointer-coarse:min-h-12" testID="cal-mag-start" variant="primary" label={startLabel("magnetometerManual")} disabled={disabled("magnetometerManual")}
                onPress={() => start("magnetometerManual")} />
              <Button class="pointer-coarse:min-h-12" testID="cal-mag-clear" variant="destructive" label={props.t("devices-cal-mag-clear")} disabled={disabled()}
                onPress={() => action("clearMagnetometerCalibration", {
                  id: "clear", label: props.t("devices-cal-clear-confirm"), description: props.t("devices-cal-clear-warning"),
                  available: () => caps().magCal === "available",
                })} />
            </View>
          </If>
        </Section>
      </If>
      <If when={caps().tcalSettings === "available" || caps().tcalHeat === "available" || canRead()}>
        <Section id="tcal" label={props.t("devices-cal-tcal")}>
          <If when={caps().tcalSettings === "available"}>
            <Each of={settings} key={(setting) => setting}>{(setting) => (
              <Setting id={setting()} label={props.t(settingKeys[setting()])} testID={`cal-tcal-${setting()}`} />
            )}</Each>
            <CardDescription>{props.t("devices-cal-write-only")}</CardDescription>
          </If>
          <View class="flex-row flex-wrap gap-2">
            <If when={canRead()}>
              <Button class="pointer-coarse:min-h-12" testID="cal-read-curve" label={props.t("devices-cal-read-curve")} disabled={disabled()} onPress={readCurve} />
            </If>
            <If when={caps().tcalHeat === "available"}>
              <Button class="pointer-coarse:min-h-12" testID="cal-heat" variant="warning" label={startLabel("tcalHeated")} disabled={disabled("tcalHeated")}
                onPress={() => start("tcalHeated", {
                  id: "heat", label: props.t("devices-cal-heat-confirm"), description: props.t("devices-cal-heat-warning"),
                  available: () => caps().tcalHeat === "available",
                })} />
            </If>
          </View>
          <If when={canRead() ? curve() : null}>{(dump) => (
            <ThermalCurveChart t={props.t} analysis={dump().analysis} disabled={disabled()} onExportSvg={props.saveSvgPath ? exportSvg : undefined} />
          )}</If>
        </Section>
      </If>
      <If when={resettable().length > 0}>
        <Section id="reset" label={props.t("devices-cal-reset")}>
          <View class="flex-row flex-wrap gap-1">
            <Each of={resettable()} key={(scope) => scope}>{(scope) => (
              <Checkbox class="pointer-coarse:min-h-12" testID={`cal-reset-${scope()}`} label={props.t(scopeKeys[scope()])} checked={selected().includes(scope())}
                disabled={disabled()} onChange={(event) => selected.set(event.checked
                  ? [...selected(), scope()] : selected().filter((item) => item !== scope()))} />
            )}</Each>
          </View>
          <Button class="self-start pointer-coarse:min-h-12" variant="destructive" testID="cal-reset-confirm" label={props.t("devices-cal-reset-confirm")}
            disabled={disabled() || !resettable().some((scope) => selected().includes(scope))} onPress={reset} />
        </Section>
      </If>
    </View>
  );
}
