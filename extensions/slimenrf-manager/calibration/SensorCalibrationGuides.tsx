import { cleanup, computed, effect, linkedSignal, signal, Text, View, type JSX } from "nsh";
import { invokeSlimeNrfTcal } from "../commands/batchActions";
import {
  calibrationReceiptLabel,
  calibrationStageActive,
  calibrationStageStatus,
  DEFAULT_SLIMENRF_PLUGIN_ID,
  isCalibrationObserving,
  isCalibrationTerminal,
  sameTarget,
  typeSmStyle,
  warningSmStyle,
  type CalibrationFeedback,
  type PluginTranslate,
} from "../helpers";
import type {
  CalibrationPreview3DProps,
  CalibrationPreviewCoverageEvent,
  CalibrationPreviewMode,
  CalibrationResetScope,
  CalibrationSessionSnapshot,
  DangoFbtPluginUi,
  FrozenTrackerTarget,
  PluginHostDevices,
  SensorAxis,
  SensorCalibrationKind,
  TcalSetting,
  TrackerAction,
  TrackerCapabilities,
} from "../host";
import {
  analyzeThermalDump,
  exportThermalDumpSvg,
  ThermalCurveChart,
  type ThermalDumpAnalysisSnapshot,
} from "./ThermalCurveChart";
import {
  completedPoses,
  createCalibrationWorkspaceState,
  rememberCalibrationPoses,
  runningStep,
  type CalibrationGuideSection as Guide,
  type CalibrationWorkspaceState,
} from "./workspaceState";

export {
  calibrationStageActive,
  calibrationStageStatus,
  isCalibrationObserving,
  isCalibrationTerminal,
  sameTarget,
};

type Feedback = CalibrationFeedback;
type RetryKind = Exclude<SensorCalibrationKind, object> | "gyro";

function accelCaptureFinished(phase: number | undefined) {
  return phase === 11 || phase === 13 || phase === 15 || phase === 16;
}

export function CalibrationNotice(props: CalibrationFeedback & { ui: DangoFbtPluginUi }) {
  const { StatusDot } = props.ui;
  return (
    <View class="flex-row items-center gap-2">
      <StatusDot status={props.status} />
      <Text class="min-w-0 flex-1 text-foreground" style={typeSmStyle()}>{props.label}</Text>
    </View>
  );
}

export function CalibrationProgress(props: {
  session: CalibrationSessionSnapshot;
  poses?: number;
  ui: DangoFbtPluginUi;
  t: PluginTranslate;
}) {
  const { CardDescription } = props.ui;
  const status = computed(() => calibrationStageStatus(props.session, props.t));
  const poses = computed(() => props.poses ?? completedPoses(props.session));
  return (
    <View class="gap-1">
      <CalibrationNotice ui={props.ui} status={status().status} label={status().label} />
      <If when={poses() !== undefined}>
        <Text class="font-mono tabular-nums">{props.t("devices-cal-poses", { count: poses()! })}</Text>
      </If>
      <If
        when={
          (props.session.evidence.writeReceipt && props.session.stage !== "dispatched")
          || (props.session.evidence.trackerAccepted && props.session.stage !== "accepted")
        }
      >
        <View class="flex-row flex-wrap gap-x-3 gap-y-1">
          <If when={props.session.evidence.writeReceipt && props.session.stage !== "dispatched"}>
            <CardDescription>{calibrationReceiptLabel(props.session, props.t)}</CardDescription>
          </If>
          <If when={props.session.evidence.trackerAccepted && props.session.stage !== "accepted"}>
            <CardDescription>{props.t("devices-cal-accepted")}</CardDescription>
          </If>
        </View>
      </If>
      <If
        when={
          props.session.evidence.storageWarning
          && props.session.stage !== "applied"
          && props.session.stage !== "appliedWithStorageWarning"
        }
      >
        <CalibrationNotice ui={props.ui} status="warning" label={props.t("devices-cal-save-failed")} />
      </If>
    </View>
  );
}

export interface SensorCalibrationGuidesProps {
  workspaceState?: CalibrationWorkspaceState;
  devices: Pick<
    PluginHostDevices,
    | "calibration"
    | "executeTrackerAction"
    | "invokeCustom"
    | "readDirectTcalDump"
  >;
  ui: DangoFbtPluginUi;
  target: FrozenTrackerTarget;
  capabilities: TrackerCapabilities;
  name: string;
  magEnabled?: boolean | null;
  trackerKey?: string | null;
  desktopSerialAndFlash?: boolean;
  pluginId?: string;
  renderCalibrationPreview3D?: (props: CalibrationPreview3DProps) => JSX.Element;
  busy: boolean;
  t: PluginTranslate;
  saveSvgPath?: (defaultName: string) => Promise<string | null>;
  analyzeTcalDump?: (text: string) => Promise<ThermalDumpAnalysisSnapshot>;
  exportTcalSvg?: (text: string, path: string) => Promise<void>;
}

const axes = ["x", "y", "z"] as const;
const defaultTurns = 10;
const legendKeys: Record<CalibrationPreviewMode, string> = {
  accel18: "devices-cal-3d-accel-legend",
  magSphere: "devices-cal-3d-mag-legend",
  gyroAxis: "devices-cal-3d-gyro-legend",
};
const scopes: readonly CalibrationResetScope[] = ["zro", "acc", "bat", "mag", "tcal"];
const scopeKeys: Record<CalibrationResetScope, string> = {
  zro: "devices-cal-zro",
  acc: "devices-cal-accel",
  bat: "devices-cal-battery",
  mag: "devices-cal-mag",
  tcal: "devices-cal-tcal",
};
const settings: readonly TcalSetting[] = ["compensation", "autoSampling", "onBoot"];
const settingKeys: Record<TcalSetting, string> = {
  compensation: "devices-cal-compensation",
  autoSampling: "devices-cal-auto-sampling",
  onBoot: "devices-cal-on-boot",
};

type Confirmation = {
  readonly id: string;
  readonly label: string;
  readonly description: string;
  readonly available: () => boolean;
};

type PreviewGuideSpec = {
  readonly mode: CalibrationPreviewMode;
  readonly sessionKey: string;
  readonly active: boolean;
  readonly axis?: SensorAxis;
  readonly targetTurns?: number;
  readonly firmwareCompletedCount?: number;
  readonly resetToken: number;
};

function integer(value: number | null, min: number, max: number): value is number {
  return value !== null && Number.isInteger(value) && value >= min && value <= max;
}

function guideMode(kind: SensorCalibrationKind): CalibrationPreviewMode | undefined {
  if (kind === "accel18Pose") return "accel18";
  if (kind === "magnetometerManual") return "magSphere";
  if (typeof kind === "object") return "gyroAxis";
  return undefined;
}

function outcomeNotice(result: unknown, t: PluginTranslate): Feedback {
  if (result === "complete") return { label: t("devices-cal-complete"), status: "ok" };
  return {
    label: result === "accepted" ? t("devices-cal-accepted") : t("devices-cal-sent"),
    status: "info",
  };
}

let nextGuideOwnerId = 0;

function targetOwnerKey(target: FrozenTrackerTarget): string {
  if ("wireless" in target) {
    return `wireless:${target.wireless.receiverSerial}:${target.wireless.slot}:${target.wireless.persistentId}`;
  }
  if ("directSerial" in target) {
    return `direct:${target.directSerial.portId}:${target.directSerial.portGen}:${target.directSerial.identity}`;
  }
  return `wifi:${target.wifiUdp.deviceId}:${target.wifiUdp.host}`;
}

export function SensorCalibrationGuides(props: SensorCalibrationGuidesProps) {
  const {
    AlertDialog,
    Badge,
    Button,
    CardDescription,
    Checkbox,
    Collapsible,
    Icon,
    NumberInput,
    Progress,
    Switch,
    Tabs,
  } = props.ui;

  const caps = () => props.capabilities.calibrations;
  const workspace = props.workspaceState ?? createCalibrationWorkspaceState();
  const mountId = ++nextGuideOwnerId;
  const open = workspace.openSection;
  const advancedCalOpen = signal(false);
  effect(() => {
    const section = open();
    if (section === "gyro" || section === "tcal" || section === "reset") {
      advancedCalOpen.set(true);
    }
    const active = props.devices.calibration.active();
    if (
      active
      && sameTarget(active.target, props.target)
      && (active.kind === "tcalHeated" || typeof active.kind === "object")
    ) {
      advancedCalOpen.set(true);
    }
  });
  const hasAdvancedTools = computed(() =>
    caps().gyroSensAuto === "available"
    || caps().gyroSensManual === "available"
    || caps().tcalSettings === "available"
    || caps().tcalHeat === "available"
    || canRead()
    || resettable().length > 0,
  );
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
  const offsets = {
    x: signal<number | null>(0),
    y: signal<number | null>(0),
    z: signal<number | null>(0),
  };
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
    cleanup(() => clearTimeout(timer));
  });
  const magChecked = () => {
    const request = pendingMag();
    const live = liveMag();
    return request && live === request.baseline ? request.desired : live ?? false;
  };
  const curve = signal<{ text: string; analysis: ThermalDumpAnalysisSnapshot } | null>(null);
  const desktop = () => props.desktopSerialAndFlash ?? Boolean(props.devices.readDirectTcalDump);
  const canRead = () =>
    desktop()
    && Boolean(props.devices.readDirectTcalDump)
    && "directSerial" in props.target
    && caps().tcalDumpChart === "available";
  let disposed = false;
  cleanup(() => { disposed = true; });

  const targetKey = computed(() => {
    const target = props.target;
    if ("wireless" in target) return target.wireless.persistentId;
    return "wifiUdp" in target ? target.wifiUdp.deviceId : target.directSerial.identity;
  });
  const targetSession = computed(() => {
    const session = props.devices.calibration.active();
    return session && sameTarget(session.target, props.target) ? session : undefined;
  });
  const observing = computed(() => {
    const session = props.devices.calibration.active();
    return session && isCalibrationObserving(session) ? session : undefined;
  });
  const pluginId = () => props.pluginId ?? DEFAULT_SLIMENRF_PLUGIN_ID;
  const currentOwner = () => `guide:${mountId}:${targetOwnerKey(props.target)}`;
  const otherOwnerActive = () => {
    const holder = workspace.guideInFlightOwner();
    return holder !== null && holder !== currentOwner();
  };
  const isGuideBusy = () => props.busy || otherOwnerActive();

  function startLabel(kind: RetryKind) {
    const session = targetSession();
    if (
      session
      && typeof session.stage === "object"
      && ("failed" in session.stage || "rejected" in session.stage)
      && (typeof session.kind === "object"
        ? kind === "gyro" && session.kind.gyroSensitivity.axis === axis()
        : kind === session.kind)
    ) {
      return props.t("devices-cal-retry");
    }
    return props.t(kind === "tcalHeated" ? "devices-cal-heat" : "devices-cal-start");
  }

  function disabled(retry?: RetryKind) {
    if (isGuideBusy() || pending()) return true;
    const session = observing();
    if (!session) return false;
    if (session !== targetSession() || !isCalibrationTerminal(session.stage)) return true;
    return typeof session.kind === "object" ? retry !== "gyro" : retry !== session.kind;
  }

  function guideSession(mode: CalibrationPreviewMode) {
    const session = targetSession();
    if (!session || guideMode(session.kind) !== mode) return;
    if (typeof session.kind === "object" && session.kind.gyroSensitivity.axis !== axis()) return;
    return session;
  }

  const nextAxis = computed<SensorAxis | undefined>(() => {
    const session = targetSession();
    if (
      !session
      || typeof session.kind !== "object"
      || session.kind.gyroSensitivity.axis !== axis()
      || (session.stage !== "applied" && session.stage !== "appliedWithStorageWarning")
    ) {
      return undefined;
    }
    return axis() === "x" ? "y" : axis() === "y" ? "z" : undefined;
  });

  async function run(
    work: (target: FrozenTrackerTarget) => Promise<Feedback | void>,
    confirm?: Confirmation,
    retry?: RetryKind,
  ) {
    if (disposed || disabled(retry) || workspace.guideInFlightOwner() !== null) return;
    const owner = currentOwner();
    const tail = observing();
    const target = props.target;
    const guide = open();
    pending.set(true);
    workspace.guideInFlightOwner.set(owner);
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
        const active = observing();
        if (
          result.action !== confirm.id
          || disposed
          || isGuideBusy()
          || (active && active.sessionId !== tail?.sessionId)
          || !confirm.available()
          || !sameTarget(target, props.target)
          || workspace.guideInFlightOwner() !== owner
        ) {
          return;
        }
      }
      feedback.set(null);
      if (tail && observing()?.sessionId === tail.sessionId) {
        await props.devices.calibration.stopObservation(tail.sessionId);
        if (disposed || !sameTarget(target, props.target)) return;
      }
      const notice = await work(target);
      if (!disposed && notice && sameTarget(target, props.target)) {
        feedback.set({ ...notice, guide });
      }
    } catch {
      if (!disposed && sameTarget(target, props.target)) {
        feedback.set({ guide, status: "error", label: props.t("devices-cal-request-failed") });
      }
    } finally {
      if (workspace.guideInFlightOwner() === owner) {
        workspace.guideInFlightOwner.set(null);
      }
      if (!disposed) pending.set(false);
    }
  }

  function resetProgress(mode: CalibrationPreviewMode) {
    const sessionId = guideSession(mode)?.sessionId;
    if (sessionId !== undefined) {
      if (savedCoverage()?.sessionId === sessionId) savedCoverage.set(null);
      const poses = workspace.confirmedPoses();
      if (mode === "accel18" && poses?.sessionId === sessionId) {
        workspace.confirmedPoses.set({ ...poses, baseline: poses.count });
      }
    }
    const key = targetKey();
    workspace.guideResets.update((resets) => {
      const current = resets.get(key);
      const token = (current?.[mode]?.token ?? 0) + 1;
      return new Map(resets).set(key, { ...current, [mode]: { token, sessionId } });
    });
  }

  function start(kind: SensorCalibrationKind, confirm?: Confirmation) {
    void run(
      async (target) => {
        const mode = guideMode(kind);
        if (mode) resetProgress(mode);
        const started = await props.devices.calibration.start(target, kind);
        rememberCalibrationPoses(workspace, started);
      },
      confirm,
      typeof kind === "object" ? "gyro" : kind,
    );
  }

  function action(command: TrackerAction, confirm?: Confirmation, sent?: () => void) {
    void run(async (target) => {
      const result = await props.devices.executeTrackerAction(target, command, {
        pluginId: pluginId(),
      });
      if (disposed || !sameTarget(target, props.target)) return;
      sent?.();
      return outcomeNotice(result, props.t);
    }, confirm);
  }

  function setTcal(setting: TcalSetting, enabled: boolean, sent?: () => void) {
    void run(async (target) => {
      const result = await invokeSlimeNrfTcal(props.devices, target, setting, enabled, pluginId());
      if (disposed || !sameTarget(target, props.target)) return;
      sent?.();
      return outcomeNotice(result, props.t);
    });
  }

  function toggleMag(desired: boolean) {
    const baseline = liveMag();
    action({ setMagnetometer: { enabled: desired } }, undefined, () =>
      pendingMag.set({ desired, baseline }),
    );
  }

  function reset() {
    const choices = selected().filter((scope) => props.capabilities.resets[scope]);
    if (!choices.length) return;
    action(
      { resetCalibration: { scopes: choices } },
      {
        id: "reset",
        label: props.t("devices-cal-reset-confirm"),
        description: props.t("devices-cal-reset-warning", {
          scopes: choices.map((scope) => props.t(scopeKeys[scope])).join(", "),
        }),
        available: () => choices.every((scope) => props.capabilities.resets[scope]),
      },
      () => selected.set([]),
    );
  }

  function readCurve() {
    void run(async (target) => {
      if (!props.devices.readDirectTcalDump) throw new Error("unsupported");
      const text = await props.devices.readDirectTcalDump(target);
      if (disposed) return;
      const analysis = props.analyzeTcalDump
        ? await props.analyzeTcalDump(text)
        : analyzeThermalDump(text);
      if (!disposed) curve.set({ text, analysis });
    });
  }

  async function exportSvg() {
    const dump = curve();
    if (!dump || !props.saveSvgPath || disposed || disabled() || workspace.guideInFlightOwner() !== null) return;
    const owner = currentOwner();
    pending.set(true);
    workspace.guideInFlightOwner.set(owner);
    feedback.set(null);
    try {
      const path = await props.saveSvgPath("DangoFBT-TCal.svg");
      if (!path || disposed) return;
      if (props.exportTcalSvg) {
        await props.exportTcalSvg(dump.text, path);
      } else {
        await exportThermalDumpSvg(dump.analysis, path);
      }
      if (!disposed) feedback.set({ guide: "tcal", label: props.t("devices-cal-exported"), status: "ok" });
    } finally {
      if (workspace.guideInFlightOwner() === owner) {
        workspace.guideInFlightOwner.set(null);
      }
      if (!disposed) pending.set(false);
    }
  }

  function Calibration3DStage(stage: { mode: CalibrationPreviewMode; trackerKey: string }) {
    const Preview3D = props.renderCalibrationPreview3D ?? props.ui.CalibrationPreview3D;
    const resetCam = signal(0);
    const activeRun = computed(() => guideSession(stage.mode));
    const coverage = computed(() => {
      const saved = savedCoverage();
      if (saved && saved.sessionId === activeRun()?.sessionId && saved.event.mode === stage.mode) {
        return saved.event;
      }
      return undefined;
    });
    function recordCoverage(event: CalibrationPreviewCoverageEvent) {
      const session = activeRun();
      if (session && event.mode === stage.mode) {
        savedCoverage.set({ sessionId: session.sessionId, event });
      }
    }
    const isActive = computed(() => {
      const session = activeRun();
      if (!session || !isCalibrationObserving(session) || !calibrationStageActive(session.stage)) {
        return false;
      }
      const phase = runningStep(session.stage)?.phase;
      if (session.kind === "accel18Pose") return !accelCaptureFinished(phase);
      if (session.kind === "magnetometerManual") return phase !== 11 && phase !== 15 && phase !== 16;
      return phase !== 2 && phase !== 4 && phase !== 13 && phase !== 15 && phase !== 16;
    });
    const guide = computed<PreviewGuideSpec>(() => {
      const mode = stage.mode;
      const session = activeRun();
      const sessionKey = session ? String(session.sessionId) : `manual:${targetKey()}`;
      const resetState = workspace.guideResets().get(targetKey())?.[mode];
      const resetToken = resetState?.token ?? 0;
      const active = isActive();
      if (mode === "gyroAxis") {
        const phase = session && runningStep(session.stage)?.phase;
        const goal = session && typeof session.kind === "object" && resetState?.sessionId !== session.sessionId
          ? session.kind.gyroSensitivity.revolutions
          : targetTurns();
        return {
          mode,
          sessionKey,
          active,
          axis: axis(),
          targetTurns: goal,
          resetToken: phase === 2 || phase === 4 ? resetToken + 1 : resetToken,
        };
      }
      if (mode === "accel18" && session) {
        const poses = workspace.confirmedPoses();
        const count = poses?.sessionId === session.sessionId
          ? poses.count - poses.baseline
          : completedPoses(session);
        return { mode, sessionKey, active, firmwareCompletedCount: count, resetToken };
      }
      return { mode, sessionKey, active, resetToken };
    });
    const covered = () => coverage()?.covered ?? 0;
    const total = () => coverage()?.total ?? (stage.mode === "accel18" ? 18 : 32);
    const recordedTarget = computed(() => guide().targetTurns ?? targetTurns());
    const percent = () =>
      stage.mode === "gyroAxis"
        ? (100 * (coverage()?.turns ?? 0)) / recordedTarget()
        : (100 * covered()) / total();
    const done = computed(() => percent() >= 100);
    const readout = computed(() => {
      switch (stage.mode) {
        case "accel18":
          return props.t("devices-cal-3d-poses", { covered: covered() });
        case "magSphere":
          return props.t("devices-cal-3d-patches", {
            percent: Math.round(percent()),
            covered: covered(),
            total: total(),
          });
        case "gyroAxis":
          return props.t("devices-cal-3d-turns", {
            turns: (coverage()?.turns ?? 0).toFixed(1),
            target: recordedTarget(),
          });
      }
    });

    return (
      <View class="min-w-0 gap-2">
        <Preview3D
          trackerKey={stage.trackerKey}
          mode={guide().mode}
          sessionKey={guide().sessionKey}
          axis={guide().axis}
          targetTurns={guide().targetTurns}
          firmwareCompletedCount={guide().firmwareCompletedCount}
          active={guide().active}
          resetToken={guide().resetToken}
          resetCamera={resetCam()}
          onCalibrationCoverage={recordCoverage}
          class="h-64 w-full overflow-hidden rounded-lg border border-border bg-muted/40"
        />
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <Badge label={readout()} textClass="tabular-nums" />
          <Badge
            class="max-w-full"
            status={done() ? "ok" : isActive() ? "info" : undefined}
            label={props.t(done() ? "devices-cal-3d-done" : isActive() ? "devices-cal-3d-recording" : "devices-cal-3d-idle")}
          />
          <If when={stage.mode === "gyroAxis"}>
            <Text class="tabular-nums" style={typeSmStyle()}>
              {props.t("devices-cal-3d-rate", { rate: Math.round(coverage()?.rateDps ?? 0) })}
            </Text>
          </If>
        </View>
        <Progress value={percent()} accessibilityLabel={readout()} />
        <CardDescription>{props.t(legendKeys[stage.mode])}</CardDescription>
        <View class="flex-row flex-wrap gap-2">
          <Button
            size="sm"
            class="pointer-coarse:min-h-12"
            icon="rotate-ccw"
            testID="cal-3d-reset"
            label={props.t("devices-cal-3d-reset")}
            onPress={() => resetProgress(stage.mode)}
          />
          <Button
            size="sm"
            class="pointer-coarse:min-h-12"
            icon="camera"
            testID="cal-3d-camera"
            label={props.t("preview-reset_camera")}
            onPress={() => resetCam.update((value) => value + 1)}
          />
        </View>
      </View>
    );
  }

  function Section(section: {
    id: Guide;
    label: string;
    mode?: CalibrationPreviewMode;
    children?: JSX.Element;
  }) {
    return (
      <Collapsible
        class="border-b border-border"
        label={section.label}
        open={open() === section.id}
        onOpenChange={(event) => open.set(event.open ? section.id : null)}
      >
        <View
          class={
            section.mode && props.trackerKey
              ? "grid grid-cols-1 items-start gap-4 lg:grid-cols-[minmax(0,1fr)_minmax(340px,420px)]"
              : "gap-2"
          }
        >
          <View class="min-w-0 gap-2">
            {section.children}
            <If when={feedback()?.guide === section.id ? feedback() : null}>
              {(notice) => <CalibrationNotice ui={props.ui} status={notice().status} label={notice().label} />}
            </If>
          </View>
          <If when={open() === section.id ? section.mode : undefined}>
            {(mode) => (
              <If
                when={props.trackerKey}
                else={<CardDescription>{props.t("devices-cal-3d-wireless")}</CardDescription>}
              >
                {(key) => <Calibration3DStage mode={mode()} trackerKey={key()} />}
              </If>
            )}
          </If>
        </View>
      </Collapsible>
    );
  }

  function ManualOffsets() {
    return (
      <View class="gap-2">
        <CardDescription>{props.t("devices-cal-offsets")}</CardDescription>
        <View class="flex-row flex-wrap gap-3">
          <Each of={axes} key={(key) => key}>
            {(key) => (
              <View class="flex-row items-center gap-1">
                <Text>{axisLabel(key())}</Text>
                <NumberInput
                  class="w-44 pointer-coarse:min-h-12"
                  testID={`cal-manual-${key()}`}
                  accessibilityLabel={axisLabel(key())}
                  min={-32768}
                  max={32767}
                  step={1}
                  value={offsets[key()]()}
                  disabled={disabled()}
                  onChange={(event) => offsets[key()].set(event.value)}
                />
              </View>
            )}
          </Each>
        </View>
        <View class="flex-row flex-wrap gap-2">
          <Button
            class="pointer-coarse:min-h-12"
            testID="cal-manual-apply"
            label={props.t("devices-cal-gyro-apply")}
            disabled={disabled() || !validOffsets()}
            onPress={() =>
              action({
                setGyroSensitivity: { xCdeg: offsets.x()!, yCdeg: offsets.y()!, zCdeg: offsets.z()! },
              })
            }
          />
          <Button
            class="pointer-coarse:min-h-12"
            testID="cal-manual-reset"
            variant="destructive"
            label={props.t("devices-cal-gyro-reset")}
            disabled={disabled()}
            onPress={() =>
              action(
                "resetGyroSensitivity",
                {
                  id: "resetGyro",
                  label: props.t("devices-cal-gyro-reset"),
                  description: props.t("devices-cal-gyro-reset-warning"),
                  available: () => caps().gyroSensManual === "available",
                },
                () => axes.forEach((key) => offsets[key].set(0)),
              )
            }
          />
        </View>
      </View>
    );
  }

  function Setting(setting: { id: TcalSetting | "auto"; label: string; testID: string }) {
    function change(enabled: boolean) {
      const id = setting.id;
      const markSent = () => requested.set({ ...requested(), [id]: enabled });
      if (id === "auto") {
        action({ setMagnetometerAuto: { enabled } }, undefined, markSent);
      } else {
        setTcal(id, enabled, markSent);
      }
    }
    return (
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <Text class="min-w-0 grow basis-40" style={typeSmStyle()}>{setting.label}</Text>
        <View class="flex-row gap-1">
          <Each of={[true, false]}>
            {(enabled) => (
              <Button
                size="sm"
                class="pointer-coarse:min-h-12"
                testID={`${setting.testID}-${enabled() ? "on" : "off"}`}
                label={props.t(enabled() ? "devices-cal-send-on" : "devices-cal-send-off")}
                accessibilityHint={setting.label}
                selected={requested()[setting.id] === enabled()}
                variant={requested()[setting.id] === enabled() ? "primary" : "secondary"}
                disabled={disabled()}
                onPress={() => change(enabled())}
              />
            )}
          </Each>
        </View>
      </View>
    );
  }

  return (
    <View class="gap-2">
      <If when={caps().zro === "available" || caps().accel18pose === "available" || caps().magToggle === "available" || caps().magOnline === "available" || caps().magCal === "available"}>
        <Text role="header" class="text-xs font-semibold text-muted-foreground">
          {props.t("devices-cal-recommended-section")}
        </Text>
      </If>
      <If when={caps().zro === "available"}>
        <Section id="zro" label={props.t("devices-cal-zro")}>
          <CardDescription>{props.t("devices-cal-still")}</CardDescription>
          <Button
            class="self-start pointer-coarse:min-h-12"
            testID="cal-zro-start"
            variant="primary"
            label={startLabel("gyroZro")}
            disabled={disabled("gyroZro")}
            onPress={() => start("gyroZro")}
          />
        </Section>
      </If>
      <If when={caps().accel18pose === "available"}>
        <Section id="accel" label={props.t("devices-cal-accel")} mode="accel18">
          <CardDescription>{props.t("devices-cal-accel-guide")}</CardDescription>
          <Button
            class="self-start pointer-coarse:min-h-12"
            testID="cal-accel-start"
            variant="primary"
            label={startLabel("accel18Pose")}
            disabled={disabled("accel18Pose")}
            onPress={() => start("accel18Pose")}
          />
        </Section>
      </If>
      <If
        when={
          caps().magToggle === "available"
          || caps().magOnline === "available"
          || caps().magCal === "available"
        }
      >
        <Section
          id="mag"
          label={props.t("devices-cal-mag")}
          mode={caps().magCal === "available" ? "magSphere" : undefined}
        >
          <If when={caps().magToggle === "available"}>
            <Switch
              class="pointer-coarse:min-h-12"
              testID="cal-mag-toggle"
              label={props.t("devices-cal-mag-toggle")}
              disabled={disabled()}
              checked={magChecked()}
              onChange={(event) => toggleMag(event.checked)}
            />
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
                <Text class="min-w-0 flex-1" style={warningSmStyle()}>
                  {props.t("devices-cal-mag-disabled-hint")}
                </Text>
              </View>
            </If>
            <View class="flex-row flex-wrap gap-2">
              <Button
                class="pointer-coarse:min-h-12"
                testID="cal-mag-start"
                variant="primary"
                label={startLabel("magnetometerManual")}
                disabled={disabled("magnetometerManual")}
                onPress={() => start("magnetometerManual")}
              />
              <Button
                class="pointer-coarse:min-h-12"
                testID="cal-mag-clear"
                variant="destructive"
                label={props.t("devices-cal-mag-clear")}
                disabled={disabled()}
                onPress={() =>
                  action("clearMagnetometerCalibration", {
                    id: "clear",
                    label: props.t("devices-cal-clear-confirm"),
                    description: props.t("devices-cal-clear-warning"),
                    available: () => caps().magCal === "available",
                  })
                }
              />
            </View>
          </If>
        </Section>
      </If>
      <If when={hasAdvancedTools()}>
        <Collapsible
          open={advancedCalOpen()}
          onOpenChange={(event) => advancedCalOpen.set(event.open)}
          label={props.t("devices-cal-advanced-section")}
          class="mt-2 rounded-lg border border-border/80 bg-secondary/20 px-3 py-1"
        >
          <View testID="devices-cal-advanced-content" class="gap-1">
            <If when={caps().gyroSensAuto === "available" || caps().gyroSensManual === "available"}>
              <Section
                id="gyro"
                label={props.t("devices-cal-gyro")}
                mode={caps().gyroSensAuto === "available" ? "gyroAxis" : undefined}
              >
                <CardDescription>{props.t("devices-cal-board-axis")}</CardDescription>
                <If when={caps().gyroSensAuto === "available"}>
                  <View class="flex-row flex-wrap items-center gap-2">
                    <Tabs<SensorAxis>
                      value={axis()}
                      onChange={(event) => axis.set(event.value)}
                      options={axes.map((key) => ({
                        value: key,
                        label: axisLabel(key),
                        testID: `cal-gyro-${key}`,
                        disabled: disabled(),
                      }))}
                    />
                    <Text>{props.t("devices-cal-revolutions")}</Text>
                    <NumberInput
                      testID="cal-revolutions"
                      class="w-36 pointer-coarse:min-h-12"
                      accessibilityLabel={props.t("devices-cal-revolutions")}
                      min={1}
                      max={100}
                      step={1}
                      value={turns()}
                      disabled={disabled()}
                      onChange={(event) => turns.set(event.value)}
                    />
                  </View>
                  <CardDescription>
                    {integer(turns(), 1, 100)
                      ? props.t("devices-cal-spin", { axis: axis().toUpperCase(), count: turns()! })
                      : props.t("devices-cal-turn-range")}
                  </CardDescription>
                  <View class="flex-row flex-wrap gap-2">
                    <Button
                      class="pointer-coarse:min-h-12"
                      testID="cal-gyro-start"
                      variant="primary"
                      label={startLabel("gyro")}
                      disabled={disabled("gyro") || !integer(turns(), 1, 100)}
                      onPress={() => start({ gyroSensitivity: { axis: axis(), revolutions: turns()! } })}
                    />
                    <If when={nextAxis()}>
                      {(next) => (
                        <Button
                          class="pointer-coarse:min-h-12"
                          testID="cal-next-axis"
                          label={props.t("devices-cal-next-axis", { axis: next().toUpperCase() })}
                          disabled={disabled("gyro")}
                          onPress={() =>
                            run(async () => {
                              axis.set(next());
                            }, undefined, "gyro")
                          }
                        />
                      )}
                    </If>
                  </View>
                </If>
                <If when={caps().gyroSensManual === "available"}>
                  <If when={caps().gyroSensAuto === "available"} else={<ManualOffsets />}>
                    <View class="gap-2 border-t border-border pt-2">
                      <Text class="font-medium text-foreground" style={typeSmStyle()}>
                        {props.t("devices-cal-manual-section")}
                      </Text>
                      <ManualOffsets />
                    </View>
                  </If>
                </If>
              </Section>
            </If>
            <If when={caps().tcalSettings === "available" || caps().tcalHeat === "available" || canRead()}>
              <Section id="tcal" label={props.t("devices-cal-tcal")}>
                <If when={caps().tcalSettings === "available"}>
                  <Each of={settings} key={(setting) => setting}>
                    {(setting) => (
                      <Setting
                        id={setting()}
                        label={props.t(settingKeys[setting()])}
                        testID={`cal-tcal-${setting()}`}
                      />
                    )}
                  </Each>
                  <CardDescription>{props.t("devices-cal-write-only")}</CardDescription>
                </If>
                <View class="flex-row flex-wrap gap-2">
                  <If when={canRead()}>
                    <Button
                      class="pointer-coarse:min-h-12"
                      testID="cal-read-curve"
                      label={props.t("devices-cal-read-curve")}
                      disabled={disabled()}
                      onPress={readCurve}
                    />
                  </If>
                  <If when={caps().tcalHeat === "available"}>
                    <Button
                      class="pointer-coarse:min-h-12"
                      testID="cal-heat"
                      variant="warning"
                      label={startLabel("tcalHeated")}
                      disabled={disabled("tcalHeated")}
                      onPress={() =>
                        start("tcalHeated", {
                          id: "heat",
                          label: props.t("devices-cal-heat-confirm"),
                          description: props.t("devices-cal-heat-warning"),
                          available: () => caps().tcalHeat === "available",
                        })
                      }
                    />
                  </If>
                </View>
                <If when={canRead() ? curve() : null}>
                  {(dump) => (
                    <ThermalCurveChart
                      ui={props.ui}
                      t={props.t}
                      analysis={dump().analysis}
                      disabled={disabled()}
                      onExportSvg={props.saveSvgPath ? exportSvg : undefined}
                    />
                  )}
                </If>
              </Section>
            </If>
            <If when={resettable().length > 0}>
              <Section id="reset" label={props.t("devices-cal-reset")}>
                <View class="flex-row flex-wrap gap-1">
                  <Each of={resettable()} key={(scope) => scope}>
                    {(scope) => (
                      <Checkbox
                        class="pointer-coarse:min-h-12"
                        testID={`cal-reset-${scope()}`}
                        label={props.t(scopeKeys[scope()])}
                        checked={selected().includes(scope())}
                        disabled={disabled()}
                        onChange={(event) =>
                          selected.set(
                            event.checked
                              ? [...selected(), scope()]
                              : selected().filter((item) => item !== scope()),
                          )
                        }
                      />
                    )}
                  </Each>
                </View>
                <Button
                  class="self-start pointer-coarse:min-h-12"
                  variant="destructive"
                  testID="cal-reset-confirm"
                  label={props.t("devices-cal-reset-confirm")}
                  disabled={disabled() || !resettable().some((scope) => selected().includes(scope))}
                  onPress={reset}
                />
              </Section>
            </If>
          </View>
        </Collapsible>
      </If>
    </View>
  );
}
