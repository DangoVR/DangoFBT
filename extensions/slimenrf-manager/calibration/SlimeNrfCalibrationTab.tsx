import { cleanup, computed, effect, linkedSignal, Scroll, Text, untracked, View, type JSX } from "nsh";
import { FileDialog } from "nsh/desktop";
import {
  calibrationStageStatus,
  DEFAULT_SLIMENRF_PLUGIN_ID,
  isCalibrationObserving,
  isCalibrationTerminal,
  sameTarget,
  trackerGlowMotion,
  trackerGlowStyle,
  warningTextStyle,
  type PluginTranslate,
} from "../helpers";
import type {
  CalibrationPreview3DProps,
  CalibrationSessionSnapshot,
  DangoFbtPluginApi,
  FrozenTrackerTarget,
  PluginTrackerKeyId,
  PluginUiStatus,
  TrackerCalibrations,
  TrackerLinkKind,
} from "../host";
import { CalibrationProgress, SensorCalibrationGuides } from "./SensorCalibrationGuides";
import type { ThermalDumpAnalysisSnapshot } from "./ThermalCurveChart";
import {
  createCalibrationWorkspaceState,
  rememberCalibrationPoses,
  type CalibrationBatchDevice,
  type CalibrationBatchResult,
  type CalibrationBatchRow,
  type CalibrationWorkspaceState,
} from "./workspaceState";

export interface SlimeNrfCalibrationTabProps {
  host: DangoFbtPluginApi;
  workspaceState?: CalibrationWorkspaceState;
  pluginId?: string;
  saveSvgPath?: (defaultName: string) => Promise<string | null>;
  renderCalibrationPreview3D?: (props: CalibrationPreview3DProps) => JSX.Element;
  resolveTrackerKey?: (persistentId: string) => string | null;
  analyzeTcalDump?: (text: string) => Promise<ThermalDumpAnalysisSnapshot>;
  exportTcalSvg?: (text: string, path: string) => Promise<void>;
  isBusy?: () => boolean;
}

type Device = Omit<CalibrationBatchDevice, "target"> & { target: FrozenTrackerTarget | null };

const features = [
  ["zro", "devices-cal-bias"],
  ["accel18pose", "devices-cal-accelerometer"],
  ["gyroSensAuto", "devices-cal-rotation"],
  ["gyroSensManual", "devices-cal-manual"],
  ["magToggle", "devices-cal-mag-switch"],
  ["magOnline", "devices-cal-auto-mag"],
  ["magCal", "devices-cal-manual-mag"],
  ["tcalSettings", "devices-cal-temperature"],
  ["tcalHeat", "devices-cal-heating"],
  ["tcalDumpChart", "devices-cal-curves"],
] as const satisfies readonly [keyof TrackerCalibrations, string][];

function linkKey(link: TrackerLinkKind) {
  if (link === "external") return "devices-cal-external";
  if ("directUsb" in link) return "devices-cal-usb";
  return "wifiUdp" in link ? "devices-cal-wifi" : "devices-cal-wireless";
}

function assignedBoneLabel(bone: string | null | undefined, t: PluginTranslate): string | null {
  if (!bone) return null;
  const name = bone.replace(/([a-z])([A-Z])/g, "$1_$2").toUpperCase();
  return t(`body_part-${name}`);
}

function sessionTitle(
  session: CalibrationSessionSnapshot,
  devices: readonly Device[],
  t: PluginTranslate,
) {
  const target = session.target;
  const name = devices.find((row) => row.target && sameTarget(row.target, target))?.name
    ?? ("wireless" in target
      ? target.wireless.persistentId
      : "directSerial" in target
        ? target.directSerial.identity
        : target.wifiUdp.deviceId);
  const kind = session.kind;
  const label = typeof kind === "object"
    ? t("devices-cal-gyro-axis", { axis: kind.gyroSensitivity.axis.toUpperCase() })
    : t({
      gyroZro: "devices-cal-zro",
      accel18Pose: "devices-cal-accel",
      magnetometerManual: "devices-cal-mag",
      tcalHeated: "devices-cal-heat",
    }[kind]);
  return `${name} · ${label}`;
}

export function SlimeNrfCalibrationTab(props: SlimeNrfCalibrationTabProps) {
  const {
    Badge,
    Button,
    Card,
    CardDescription,
    CardHeader,
    CardTitle,
    Checkbox,
    Progress,
    Select,
    StatusDot,
  } = props.host.ui;

  const t: PluginTranslate = (key, args) => props.host.i18n.t(key, args);
  const platform = () => props.host.platform;
  const defaultSaveSvgPath = () =>
    platform().desktopFileDialogs
      ? (fileName: string) =>
          FileDialog.saveFile({
            title: t("devices-cal-export-svg"),
            fileName,
            filters: [{ name: "SVG", extensions: ["svg"] }],
          })
      : undefined;

  const resolveKey = (id: string) =>
    props.resolveTrackerKey ? props.resolveTrackerKey(id) : props.host.devices.trackerKey(id);
  const trackerAssignedPart = (id: string) => {
    const key = resolveKey(id);
    const bone = key && /^\d+:\d+$/.test(key)
      ? props.host.store.tracker(key as PluginTrackerKeyId)?.assignedBone
      : undefined;
    return assignedBoneLabel(bone, t);
  };

  const devices = computed(() => {
    const snapshot = props.host.devices.snapshot();
    const rows: Device[] = [];
    if (!snapshot) return rows;
    const desktopSerial = platform().desktopSerialAndFlash;
    for (const tracker of snapshot.trackers) {
      const link = tracker.capabilities.link;
      if (!desktopSerial && link !== "external" && "directUsb" in link) continue;
      rows.push({
        id: tracker.persistentId,
        name: props.host.devices.trackerDisplayName(tracker.persistentId),
        assignedPart: trackerAssignedPart(tracker.persistentId),
        capabilities: tracker.capabilities,
        online: tracker.online,
        target: tracker.target,
        magEnabled: tracker.magEnabled,
      });
    }
    if (desktopSerial) {
      for (const item of snapshot.untrackedDevices) {
        if (!("wiredUsbTracker" in item)) continue;
        const { identity, portId, portGen, capabilities } = item.wiredUsbTracker;
        if (
          rows.some(
            (row) =>
              row.target
              && "directSerial" in row.target
              && row.target.directSerial.identity.toLowerCase() === identity.toLowerCase(),
          )
        ) {
          continue;
        }
        const id = rows.some((row) => row.id === identity) ? `usb:${identity}` : identity;
        rows.push({
          id,
          name: props.host.devices.trackerDisplayName(identity) || identity,
          assignedPart: trackerAssignedPart(identity),
          capabilities,
          online: true,
          target: { directSerial: { identity, portId, portGen } },
        });
      }
    }
    return rows;
  });

  const options = computed(() =>
    devices().map((row) => ({
      value: row.id,
      title: row.assignedPart
        ? `${row.name} · ${row.assignedPart} · ${t(linkKey(row.capabilities.link))}`
        : `${row.name} · ${t(linkKey(row.capabilities.link))}`,
    })),
  );

  const workspace = props.workspaceState ?? createCalibrationWorkspaceState();
  const selectedId = workspace.selectedId;

  effect(() => {
    const initial = props.host.devices.pendingCalibrationTarget();
    if (initial == null && selectedId() !== null) return;
    const id = initial ?? devices().find((row) => row.online && row.target)?.id ?? devices()[0]?.id;
    if (id == null) return;
    const timer = setTimeout(() => {
      selectedId.set(id);
      if (initial != null) props.host.devices.consumePendingCalibrationTarget();
    }, 0);
    cleanup(() => clearTimeout(timer));
  });

  const selected = computed(() => devices().find((row) => row.id === selectedId()));
  const trackerKey = computed(() => {
    const device = selected();
    if (!device) return null;
    if (props.resolveTrackerKey) return props.resolveTrackerKey(device.id);
    return props.host.devices.trackerKey(device.id);
  });

  const session = () => props.host.devices.calibration.active();
  const initialSession = untracked(session);
  if (initialSession) rememberCalibrationPoses(workspace, initialSession);

  const poseCount = computed(() => {
    const poses = workspace.confirmedPoses();
    return poses && poses.sessionId === session()?.sessionId ? poses.count : undefined;
  });
  const observing = computed(() => {
    const value = session();
    return value && isCalibrationObserving(value) ? value.sessionId : undefined;
  });
  const stopping = workspace.stopInFlight;
  const dismissed = workspace.dismissedSessionId;
  const observationError = linkedSignal<string | null>(() => {
    observing();
    return null;
  });

  const deviceBusy = () => (props.isBusy ? props.isBusy() : props.host.devices.busy());
  const externalBusy = () => workspace.guideInFlightOwner() !== null || deviceBusy();
  const eligible = computed(() =>
    devices().filter(
      (row): row is CalibrationBatchDevice =>
        row.online
        && !!row.target
        && row.capabilities.link !== "external"
        && row.capabilities.calibrations.zro === "available",
    ),
  );
  const included = workspace.batchIncluded;
  const checked = (id: string) => included()?.has(id) ?? true;
  const chosen = computed(() => eligible().filter((row) => checked(row.id)));
  const batch = workspace.batchRows;
  const batchIndex = computed(() =>
    batch().findIndex(
      (row) => !row.result || (typeof row.result === "object" && isCalibrationObserving(row.result)),
    ),
  );
  const current = () => batch()[batchIndex()];
  const guideBusy = () =>
    !!current() || workspace.batchAdvancing() || stopping() || workspace.pollInFlight() || deviceBusy();
  const busy = () => guideBusy() || externalBusy() || observing() !== undefined;
  const batchLabel = computed(() =>
    current()
      ? t("devices-cal-batch-progress", { current: batchIndex() + 1, total: batch().length })
      : undefined,
  );

  let disposed = false;
  cleanup(() => { disposed = true; });

  effect(() => {
    const id = observing();
    if (id === undefined) return;
    const timer = setInterval(async () => {
      if (
        workspace.pollInFlight()
        || stopping()
        || workspace.batchAdvancing()
        || (current() && externalBusy())
      ) {
        return;
      }
      workspace.pollInFlight.set(true);
      try {
        const result = await props.host.devices.calibration.poll(id);
        if (result.sessionId === session()?.sessionId) {
          rememberCalibrationPoses(workspace, result);
        }
        if (disposed) return;
        if (observationError() === "devices-cal-poll-error") observationError.set(null);
        if (!stopping()) await advanceBatch();
      } catch {
        if (!disposed && observing() === id) observationError.set("devices-cal-poll-error");
      } finally {
        workspace.pollInFlight.set(false);
      }
    }, 350);
    cleanup(() => clearInterval(timer));
  });

  async function stop(cancelBatch = true) {
    const id = observing();
    if (id === undefined || stopping()) return;
    const job = current();
    const batchJob = job && typeof job.result === "object" && job.result.sessionId === id ? job : undefined;
    if (cancelBatch && batchJob) workspace.batchSkipRemaining.set(true);
    stopping.set(true);
    try {
      const stopped = await props.host.devices.calibration.stopObservation(id);
      if (batchJob) settle(batchJob, stopped);
      return true;
    } catch {
      if (!disposed) observationError.set("devices-cal-stop-error");
    } finally {
      stopping.set(false);
    }
  }

  function progress() {
    if (current()) return (100 * batchIndex()) / batch().length;
    const poses = poseCount();
    return poses === undefined ? undefined : (100 * poses) / 18;
  }

  function settle(job: CalibrationBatchRow, result: CalibrationBatchResult) {
    const stopped = workspace.batchSkipRemaining()
      || (typeof result === "object" && result.stage === "observingStopped");
    batch.update((rows) =>
      rows.map((row) => {
        if (row === job) return { device: row.device, result };
        return stopped && !row.result ? { device: row.device, result: "skipped" } : row;
      }),
    );
  }

  async function advanceBatch() {
    if (disposed || workspace.batchAdvancing() || !current()) return;
    workspace.batchAdvancing.set(true);
    try {
      while (!disposed && !externalBusy() && !stopping()) {
        const job = current();
        if (!job) return;
        if (job.result) {
          const observed = session();
          if (typeof job.result !== "object" || observed?.sessionId !== job.result.sessionId) return;
          if (isCalibrationObserving(observed)) {
            if (!isCalibrationTerminal(observed.stage) || !(await stop(false))) return;
          } else {
            settle(job, observed);
          }
        } else if (observing() !== undefined) {
          return;
        } else if (
          workspace.batchSkipRemaining()
          || !eligible().some((row) => sameTarget(row.target, job.device.target))
        ) {
          settle(job, "skipped");
        } else {
          try {
            const started = await props.host.devices.calibration.start(job.device.target, "gyroZro");
            rememberCalibrationPoses(workspace, started);
            settle(job, started);
            if (isCalibrationObserving(started) && !isCalibrationTerminal(started.stage)) return;
          } catch {
            settle(job, "failed");
          }
        }
      }
    } finally {
      workspace.batchAdvancing.set(false);
    }
  }

  effect(() => {
    const job = current();
    if (
      !job
      || workspace.batchAdvancing()
      || workspace.pollInFlight()
      || externalBusy()
      || stopping()
      || observing() !== undefined
    ) {
      return;
    }
    if (job.result && (typeof job.result !== "object" || session()?.sessionId !== job.result.sessionId)) {
      return;
    }
    const timer = setTimeout(() => void advanceBatch(), 0);
    cleanup(() => clearTimeout(timer));
  });

  effect(() => {
    const currentSession = session();
    if (
      !currentSession
      || dismissed() === currentSession.sessionId
      || observing() !== undefined
      || current()
      || !isCalibrationTerminal(currentSession.stage)
    ) {
      return;
    }
    const delayMs = currentSession.stage === "applied" && !currentSession.evidence.storageWarning
      ? 4000
      : 6000;
    const timer = setTimeout(() => {
      if (!disposed && session()?.sessionId === currentSession.sessionId) {
        dismissed.set(currentSession.sessionId);
      }
    }, delayMs);
    cleanup(() => clearTimeout(timer));
  });

  const batchRows = computed(() => {
    const rows = eligible();
    const absent = batch().filter((job) => !rows.some((row) => row.id === job.device.id));
    return absent.length ? [...rows, ...absent.map((job) => job.device)] : rows;
  });

  function batchStatus(
    row: CalibrationBatchDevice,
  ): { status: PluginUiStatus; label: string } | undefined {
    const job = batch().find((item) => sameTarget(item.device.target, row.target));
    if (!job) return undefined;
    if (!job.result) {
      return { status: "info", label: t(job === current() ? "devices-cal-preparing" : "devices-cal-queued") };
    }
    if (job.result === "failed") return { status: "error", label: t("devices-cal-request-failed") };
    if (job.result === "skipped") return { status: "disconnected", label: t("devices-cal-idle") };
    const latest = session();
    return calibrationStageStatus(latest?.sessionId === job.result.sessionId ? latest : job.result, t);
  }

  function toggle(id: string, isChecked: boolean) {
    const next = new Set(included() ?? eligible().map((row) => row.id));
    if (isChecked) next.add(id);
    else next.delete(id);
    included.set(next);
  }

  return (
    <View class="min-h-0 flex-1 text-foreground">
      <If when={session()?.sessionId !== dismissed() ? session() : undefined}>
        {(attempt) => (
          <View class="w-full shrink-0 border-b border-border bg-card" testID="cal-session">
            <View class="w-full max-w-6xl self-center gap-1 px-4 py-3">
              <View class="flex-row flex-wrap items-center justify-between gap-2">
                <CardTitle class="min-w-0 shrink">{sessionTitle(attempt(), devices(), t)}</CardTitle>
                <If when={batchLabel()}>
                  {(label) => <Badge status="info" textClass="tabular-nums" label={label()} />}
                </If>
                <If
                  when={observing() !== undefined}
                  else={
                    <Button
                      testID="cal-dismiss"
                      size="sm"
                      variant="ghost"
                      class="pointer-coarse:min-h-12"
                      label={t("devices-cal-dismiss")}
                      onPress={() => dismissed.set(attempt().sessionId)}
                    />
                  }
                >
                  <Button
                    testID="cal-stop"
                    busy={stopping()}
                    onPress={() => void stop()}
                    class="pointer-coarse:min-h-12"
                    label={t(current() ? "devices-cal-stop-batch" : "devices-cal-stop")}
                  />
                </If>
              </View>
              <CalibrationProgress session={attempt()} poses={poseCount()} ui={props.host.ui} t={t} />
              <If when={observing() !== undefined && !isCalibrationTerminal(attempt().stage)}>
                <Progress
                  testID="cal-session-progress"
                  value={progress()}
                  accessibilityLabel={batchLabel() ?? sessionTitle(attempt(), devices(), t)}
                />
              </If>
              <If when={observationError()}>
                {(key) => <Text style={warningTextStyle()}>{t(key())}</Text>}
              </If>
            </View>
          </View>
        )}
      </If>
      <Scroll class="min-h-0 flex-1" testID="devices-calibration" keyboardShouldPersistTaps="handled">
        <View class="w-full max-w-6xl self-center gap-4 p-4">
          <CardDescription>{t("devices-cal-intro")}</CardDescription>
          <If when={batchRows().length > 0}>
            <Card class="gap-2">
              <CardHeader>
                <CardTitle>{t("devices-cal-batch")}</CardTitle>
                <CardDescription>{t("devices-cal-batch-still")}</CardDescription>
              </CardHeader>
              <If when={eligible().length > 1}>
                <View class="flex-row flex-wrap gap-2">
                  <Button
                    size="sm"
                    variant="ghost"
                    class="pointer-coarse:min-h-12"
                    testID="cal-batch-select-all"
                    label={t("devices-cal-batch-select-all")}
                    disabled={busy() || included() === null}
                    onPress={() => included.set(null)}
                  />
                  <Button
                    size="sm"
                    variant="ghost"
                    class="pointer-coarse:min-h-12"
                    testID="cal-batch-clear"
                    label={t("devices-cal-batch-clear")}
                    disabled={busy() || !chosen().length}
                    onPress={() => included.set(new Set())}
                  />
                </View>
              </If>
              <View class="grid grid-cols-1 gap-2 sm:grid-cols-2 lg:grid-cols-3">
                <Each of={batchRows()} key={(row) => row.id}>
                  {(row) => {
                    const glow = computed(() =>
                      trackerGlowStyle(props.host.devices.trackerVelocity(row().id)),
                    );
                    return (
                      <View
                        testID={`cal-batch-card-${row().id}`}
                        class={`min-w-0 gap-1 rounded-md border border-border bg-background/60 p-1.5 ${trackerGlowMotion}`}
                        style={glow()}
                      >
                        <Checkbox
                          testID={`cal-batch-${row().id}`}
                          class="max-w-full self-stretch pointer-coarse:min-h-12"
                          label={row().name}
                          accessibilityLabel={row().assignedPart ? `${row().name} · ${row().assignedPart}` : row().name}
                          checked={checked(row().id)}
                          disabled={busy() || !eligible().includes(row())}
                          onChange={(event) => toggle(row().id, event.checked)}
                        >
                          <If when={row().assignedPart}>
                            {(part) => (
                              <Badge
                                testID={`cal-batch-part-${row().id}`}
                                class="ms-auto shrink-0 self-center"
                                label={part()}
                              />
                            )}
                          </If>
                        </Checkbox>
                        <If when={batchStatus(row())}>
                          {(result) => (
                            <View class="max-w-full flex-row items-center gap-1 px-2 pb-0.5">
                              <StatusDot status={result().status} />
                              <CardDescription class="min-w-0 shrink">{result().label}</CardDescription>
                            </View>
                          )}
                        </If>
                      </View>
                    );
                  }}
                </Each>
              </View>
              <Button
                variant="primary"
                class="max-w-full self-start pointer-coarse:min-h-12"
                testID="cal-batch-start"
                disabled={busy() || !chosen().length}
                onPress={() => {
                  if (busy()) return;
                  workspace.batchSkipRemaining.set(false);
                  batch.set(chosen().map((device) => ({ device })));
                  void advanceBatch();
                }}
                label={
                  chosen().length === eligible().length
                    ? t("devices-cal-batch-all")
                    : t("devices-cal-batch-selected", { count: chosen().length })
                }
              />
            </Card>
          </If>
          <If
            when={devices().length > 0}
            else={
              <CardDescription>
                {t(props.host.devices.snapshot() ? "devices-cal-empty" : "devices-loading")}
              </CardDescription>
            }
          >
            <Card testID="cal-target-card" class="gap-3">
              <View class="flex-row flex-wrap items-center gap-2">
                <CardTitle>{t("devices-cal-target")}</CardTitle>
                <If when={selected()}>
                  {(row) => (
                    <View class="flex-row flex-wrap items-center gap-2">
                      <If when={row().assignedPart}>
                        {(part) => <Badge testID="cal-target-part" class="self-center" label={part()} />}
                      </If>
                      <Badge class="self-center" label={t(linkKey(row().capabilities.link))} />
                      <Badge
                        class="self-center"
                        status={row().online ? "ok" : "disconnected"}
                        label={t(row().online ? "devices-cal-online" : "devices-cal-offline")}
                      />
                    </View>
                  )}
                </If>
              </View>
              <Select
                class="w-full pointer-coarse:min-h-12"
                testID="cal-target"
                items={options()}
                value={selectedId()}
                placeholder={t("devices-cal-choose")}
                accessibilityLabel={t("devices-cal-target")}
                onChange={(event) => selectedId.set(event.value)}
              />
              <If when={selected()} else={<CardDescription>{t("devices-cal-missing")}</CardDescription>}>
                {(row) => (
                  <DeviceGuides
                    host={props.host}
                    device={row()}
                    t={t}
                    busy={guideBusy()}
                    workspaceState={workspace}
                    trackerKey={trackerKey()}
                    pluginId={props.pluginId ?? DEFAULT_SLIMENRF_PLUGIN_ID}
                    renderCalibrationPreview3D={props.renderCalibrationPreview3D}
                    magEnabled={row().magEnabled}
                    saveSvgPath={props.saveSvgPath ?? defaultSaveSvgPath()}
                    analyzeTcalDump={props.analyzeTcalDump}
                    exportTcalSvg={props.exportTcalSvg}
                  />
                )}
              </If>
            </Card>
          </If>
        </View>
      </Scroll>
    </View>
  );
}

function DeviceGuides(props: {
  host: DangoFbtPluginApi;
  device: Device;
  trackerKey: string | null;
  busy: boolean;
  magEnabled?: boolean | null;
  workspaceState: CalibrationWorkspaceState;
  pluginId: string;
  t: PluginTranslate;
  saveSvgPath?: (defaultName: string) => Promise<string | null>;
  renderCalibrationPreview3D?: (props: CalibrationPreview3DProps) => JSX.Element;
  analyzeTcalDump?: (text: string) => Promise<ThermalDumpAnalysisSnapshot>;
  exportTcalSvg?: (text: string, path: string) => Promise<void>;
}) {
  const { Badge, CardDescription } = props.host.ui;
  const desktop = () => props.host.platform.desktopSerialAndFlash;
  const caps = () => props.device.capabilities;
  const ready = computed(() =>
    features.some(
      ([key]) =>
        caps().calibrations[key] === "available"
        && (key !== "tcalDumpChart"
          || (desktop() && props.device.target && "directSerial" in props.device.target)),
    ),
  );
  const wired = computed(() =>
    features.filter(
      ([key]) =>
        caps().calibrations[key] === "requiresWiredUsb" && (desktop() || key !== "tcalDumpChart"),
    ),
  );
  const target = computed(
    () => {
      const reset = caps().resets;
      return props.device.online
        && caps().link !== "external"
        && (ready() || reset.zro || reset.acc || reset.bat || reset.mag || reset.tcal)
        ? props.device.target
        : null;
    },
    { equals: (a, b) => a === b || (!!a && !!b && sameTarget(a, b)) },
  );
  const hint = computed(() => {
    if (caps().link === "external") return "devices-cal-managed-elsewhere";
    if (!props.device.online) return "devices-cal-reconnect";
    if (Object.values(caps().calibrations).includes("requiresDesktopConsole")) {
      return "devices-cal-desktop";
    }
    if (!target() && !wired().length) return "devices-cal-unavailable";
    return undefined;
  });
  return (
    <View class="gap-2">
      <If when={hint()}>{(key) => <CardDescription>{props.t(key())}</CardDescription>}</If>
      <If when={caps().link !== "external" && wired().length > 0}>
        <View class="flex-row flex-wrap items-center gap-1">
          <CardDescription>{props.t("devices-cal-requires-usb")}</CardDescription>
          <Each of={wired()} key={(item) => item[0]}>
            {(item) => <Badge class="max-w-full" status="info" label={props.t(item()[1])} />}
          </Each>
        </View>
      </If>
      <Each of={target() ? [target()!] : []}>
        {(route) => (
          <SensorCalibrationGuides
            target={route()}
            name={props.device.name}
            capabilities={caps()}
            magEnabled={props.magEnabled}
            workspaceState={props.workspaceState}
            trackerKey={props.trackerKey}
            desktopSerialAndFlash={desktop()}
            pluginId={props.pluginId}
            renderCalibrationPreview3D={props.renderCalibrationPreview3D}
            devices={props.host.devices}
            ui={props.host.ui}
            busy={props.busy}
            t={props.t}
            saveSvgPath={props.saveSvgPath}
            analyzeTcalDump={props.analyzeTcalDump}
            exportTcalSvg={props.exportTcalSvg}
          />
        )}
      </Each>
    </View>
  );
}
