import { computed, ErrorBoundary, linkedSignal, Scroll, signal, Text, View, type JSX } from "nsh";
import { TrackerStatusBadge } from "../../components";
import { matchingMountingDirection, MountingEditor, type ManualMountingPageProps } from "../calibration";
import type { DateFormatPreference } from "../../lib/dateFormat";
import { trackerPluginPanels, type PluginTrackerContext } from "../../lib/plugins";
import { persistentTrackerId, trackerKeyId, type AppRouter, type Bone, type DeviceFirmware, type EngineStore, type ProfileEpoch, type Stop, type TrackerKey, type Translate } from "../../store";
import { FirmwareDetails, HardwareHeader } from "./FirmwareDetails";
import { AlertDialog, Badge, Button, Card, CardDescription, CardTitle, Icon, Input, NumberInput, Select, Switch } from "../../ui";
import {
  conflictsOnBone,
  formatFirmwareCalibration,
  formatFirmwareFusionRest,
  formatFirmwareTrackerRest,
  formatHeadingDegrees,
  formatTrackerVector,
  warmupBadgeInfo,
} from "../../lib/trackerDisplay";
import { boneLabel, detailAction, DetailMetric, hardwareIdentifier, measurement, observeDetail, percentage, trackerDisplayName, type DetailWindow, type DiagnosticSlotProps } from "./detailState";

export interface TrackerOffset {
  readonly x: number;
  readonly y: number;
  readonly z: number;
}

function sameTrackerPluginContext(a: PluginTrackerContext | null, b: PluginTrackerContext | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.key.slot === b.key.slot
    && a.key.generation === b.key.generation
    && a.persistentId === b.persistentId
    && a.connected === b.connected
    && a.manufacturer === b.manufacturer
    && a.model === b.model;
}

function formatDriftRate(
  rate: number | null | undefined,
  stability: number | null | undefined,
): string {
  if (rate == null || !Number.isFinite(rate)) return "--";
  const sign = rate >= 0 ? "+" : "";
  const stab = stability != null && Number.isFinite(stability) ? ` (±${stability.toFixed(2)})` : "";
  return `${sign}${rate.toFixed(2)} °/min${stab}`;
}

export interface TrackerDetailSnapshot extends DeviceFirmware {
  readonly displayName?: string;
  readonly customName?: string | null;
  readonly manufacturer?: string;
  readonly model?: string;
  readonly board?: string;
  readonly imu?: string;
  readonly mcu?: string;
  readonly address?: string;
  readonly macAddress?: string;
  readonly pairingId?: number;
  readonly packetsLost?: number;
  readonly packetsReceived?: number;
  /** Packet loss ratio (0–1). */
  readonly packetLoss?: number;
  readonly manualMountingAvailable?: boolean;
  readonly magnetometer?: {
    readonly supported?: boolean | null;
    readonly enabled: boolean;
    readonly control: "firmware" | "allowed" | "blocked";
  };
  /** Only positional trackers report a bone offset. Values are in meters. */
  readonly offset?: TrackerOffset;
}

/** Native tracker capabilities that are not part of the overview stream. */
export interface TrackerDetailSource<T> {
  onDetails?: (key: TrackerKey, publish: (snapshot: TrackerDetailSnapshot) => void) => Stop;
  refreshFirmware?: (key: TrackerKey) => void;
  onTelemetry?: (key: TrackerKey, windowSec: DetailWindow | (() => DetailWindow), publish: (frame: T) => void) => Stop;
  /** Null restores the default tracker name. */
  rename?: (key: TrackerKey, name: string | null) => Promise<void>;
  setMagnetometer?: (key: TrackerKey, enabled: boolean) => Promise<void>;
  setOffset?: (key: TrackerKey, epoch: ProfileEpoch, bone: Bone, offset: TrackerOffset) => Promise<void>;
  /** Removes the Wi-Fi device and its saved settings, not just the displayed sensor. */
  forgetWifiDevice?: (deviceMacOrHost: string) => Promise<void>;
}

export interface TrackerDiagnosticSlotProps<T> extends DiagnosticSlotProps<T> {
  radioWindowSec?: number;
  onRadioWindowChange?: (seconds: number) => void;
  onRadioWindowCommit?: (seconds: number) => void;
}

export type TrackerDiagnosticSlot<T> = (props: TrackerDiagnosticSlotProps<T>) => JSX.Element;

export interface TrackerDetailPageProps<T> {
  trackerKey: TrackerKey;
  store: EngineStore;
  router: AppRouter;
  source?: TrackerDetailSource<T>;
  charts: TrackerDiagnosticSlot<T>;
  imuViewportSlot?: JSX.Element | (() => JSX.Element);
  mounting?: Pick<ManualMountingPageProps, "mountingYawDeg" | "onSetMountingYaw">;
  dateFormat?: () => DateFormatPreference | undefined;
  developerMode?: () => boolean | undefined;
  radioWindowSec?: () => number | undefined;
  onRadioWindowChange?: (seconds: number) => void;
}

function clampRadioWindowSec(value: number | undefined): number {
  if (value == null || !Number.isFinite(value)) return 60;
  const snapped = Math.round(value / 5) * 5;
  return Math.max(5, Math.min(300, snapped));
}

const SIDES = ["Left", "Right"] as const;
const FINGERS = ["Index", "Middle", "Ring", "Little"] as const;
const BONES: readonly Bone[] = [
  "Head", "Neck", "UpperChest", "LowerChest", "UpperWaist", "LowerWaist", "Hip",
  ...SIDES.flatMap((side) => [
    `${side}Shoulder`, `${side}UpperArm`, `${side}LowerArm`, `${side}Hand`,
    `${side}UpperLeg`, `${side}LowerLeg`, `${side}Foot`,
    `${side}ThumbMetacarpal`, `${side}ThumbProximal`, `${side}ThumbDistal`,
    ...FINGERS.flatMap((finger) => [
      `${side}${finger}Proximal`, `${side}${finger}Intermediate`, `${side}${finger}Distal`,
    ] as const),
    ...(["Big", ...FINGERS] as const).map((toe) => `${side}${toe}Toe` as const),
  ] as const),
];
const OFFSET_AXES = ["x", "y", "z"] as const;
type OffsetAxis = typeof OFFSET_AXES[number];
type OffsetDraft = {
  epoch: ProfileEpoch;
  bone: Bone;
  values: Record<OffsetAxis, number | null>;
};

export function roundBoneOffset(value: number): number {
  const rounded = Math.round(value * 10000) / 10000;
  return Object.is(rounded, -0) ? 0 : rounded;
}

function normalizeTrackerOffset(offset: TrackerOffset | undefined): TrackerOffset | undefined {
  if (!offset) return undefined;
  return {
    x: roundBoneOffset(offset.x),
    y: roundBoneOffset(offset.y),
    z: roundBoneOffset(offset.z),
  };
}

/** The route is keyed by slot and generation; reusing a slot resets all detail state. */
export function TrackerDetailPage<T>(props: TrackerDetailPageProps<T>) {
  return (
    <Each of={[trackerKeyId(props.trackerKey)]}>
      {() => (
        <TrackerDetails
          trackerKey={props.trackerKey} store={props.store} router={props.router}
          source={props.source} charts={props.charts} imuViewportSlot={props.imuViewportSlot}
          mounting={props.mounting}
          dateFormat={props.dateFormat}
          developerMode={props.developerMode}
          radioWindowSec={props.radioWindowSec}
          onRadioWindowChange={props.onRadioWindowChange}
        />
      )}
    </Each>
  );
}

function TrackerDetails<T>(props: TrackerDetailPageProps<T>) {
  const tracker = computed(() => props.store.tracker(props.trackerKey));
  const angle = (value: number | null | undefined) => value == null ? "--" : formatHeadingDegrees(value, props.store.locale());
  const present = computed(() => tracker() !== undefined);
  const target = computed(() => present() ? { source: props.source, key: props.trackerKey } : undefined);
  const details = observeDetail(target, ({ source, key }, publish: (snapshot: TrackerDetailSnapshot) => void) =>
    source?.onDetails?.(key, publish));
  const windowSec = signal<DetailWindow>(10);
  const savedRadioWindow = computed<number>((previous: number | undefined) => {
    const saved = props.radioWindowSec?.();
    return saved != null && Number.isFinite(saved) ? clampRadioWindowSec(saved) : previous ?? 60;
  });
  const radioWindowSec = linkedSignal(savedRadioWindow);
  const showModelPreview = signal(true);
  const telemetry = observeDetail(target, ({ source, key }, publish: (frame: T) => void) =>
    source?.onTelemetry?.(key, windowSec, publish));
  const draft = signal<OffsetDraft | null>(null);
  const action = detailAction();
  const t: Translate = (key, args) => props.store.t(key, args);
  const nameDraft = signal<string | null>(null);
  const currentName = () => details.value()?.customName ?? "";
  const renameReady = () => tracker()?.identity.kind === "Persistent" && details.value() !== null && !!props.source?.rename;
  const rename = (submitted?: string) => {
    const source = props.source;
    const commitName = source?.rename;
    const name = (submitted ?? nameDraft() ?? currentName()).trim();
    if (!commitName || !renameReady() || name === currentName()) return;
    void action.run(t("tracker-settings-name_section-save_error"), async (isMounted) => {
      await commitName.call(source, props.trackerKey, name || null);
      if (isMounted()) nameDraft.set(null);
    });
  };
  const wifiId = computed(() => {
    const identity = tracker()?.identity;
    return identity?.kind === "Persistent" && identity.hardwareId.kind === "Udp" ? identity.hardwareId.deviceMacOrHost : null;
  });
  const hasAssignment = computed(() => !!tracker()?.assignedBone);
  const mountingEpoch = linkedSignal<ProfileEpoch | null>(() => {
    props.store.profileEpoch();
    hasAssignment();
    return null;
  });
  const mountable = computed(() => {
    const explicit = details.value()?.manualMountingAvailable;
    const identity = tracker()?.identity;
    if (explicit !== undefined) return explicit;
    return identity?.kind === "Persistent" && identity.hardwareId.kind !== "Driver";
  });
  const effectiveMountingYaw = computed<number | null>(() => {
    const live = tracker()?.mountingYawDeg;
    if (live != null && Number.isFinite(live)) return live;
    const fallback = props.mounting?.mountingYawDeg?.(props.trackerKey);
    return fallback != null && Number.isFinite(fallback) ? fallback : null;
  });
  const mountingSummary = computed(() => {
    const yaw = effectiveMountingYaw();
    if (yaw === null) return t("calibration-mounting-manual-no_orientation");
    const preset = matchingMountingDirection(yaw);
    const direction = preset ? t(`tracker-rotation-${preset.id}`) : t("tracker-rotation-custom");
    return `${direction} · ${angle(yaw)}`;
  });
  const toggleMountingFixed = () => {
    const onSetMountingYaw = props.mounting?.onSetMountingYaw;
    const current = tracker();
    const epoch = props.store.profileEpoch();
    const rawYaw = props.mounting?.mountingYawDeg?.(props.trackerKey) ?? current?.mountingYawDeg ?? null;
    if (!onSetMountingYaw || !current?.assignedBone || epoch === null || rawYaw == null || !Number.isFinite(rawYaw)) return;
    const nextFixed = current.mountingFixed !== true;
    void action.run(t("calibration-mounting-manual-save_error"), async () => {
      await onSetMountingYaw({
        tracker: props.trackerKey,
        epoch,
        yawDeg: rawYaw,
        fixed: nextFixed,
      });
    });
  };
  const items = computed(() => [
    { value: "unassigned", title: boneLabel(t, null) },
    ...BONES.map((bone) => ({ value: bone, title: boneLabel(t, bone) })),
  ]);
  const savedOffset = () => normalizeTrackerOffset(details.value()?.offset);
  const offsetValues = computed(() => {
    const actual = savedOffset();
    const pending = draft();
    return pending && pending.epoch === props.store.profileEpoch() && pending.bone === tracker()?.assignedBone
      ? pending.values : actual;
  });
  const offsetToSave = computed<TrackerOffset | null>(() => {
    const actual = savedOffset();
    const values = offsetValues();
    if (!actual || !values || !props.source?.setOffset || !tracker()?.assignedBone || props.store.profileEpoch() === null) return null;
    if (values.x === null || values.y === null || values.z === null || !OFFSET_AXES.every((axis) => Number.isFinite(values[axis]))) return null;
    const rounded: TrackerOffset = {
      x: roundBoneOffset(values.x),
      y: roundBoneOffset(values.y),
      z: roundBoneOffset(values.z),
    };
    return OFFSET_AXES.every((axis) => Math.abs(rounded[axis] - actual[axis]) < 1e-6) ? null : rounded;
  });
  const offsetDisabled = () => !props.source?.setOffset || !tracker()?.assignedBone || props.store.profileEpoch() === null || action.busy();
  const back = () => props.router.navigate("/");
  let neckAcknowledged = false;

  const assign = (value: string | null) => {
    const key = props.trackerKey;
    const epoch = props.store.profileEpoch();
    const bone = value === "unassigned" ? null : BONES.find((valid) => valid === value);
    if (epoch === null || bone === undefined || bone === (tracker()?.assignedBone ?? null)) return;
    void action.run(t("tracker-detail-assign_error"), async (isMounted) => {
      if (bone === "Neck" && !neckAcknowledged) {
        const prompt = await AlertDialog.show({
          title: boneLabel(t, "Neck"),
          description: props.store.tRich("tracker_selection_menu-neck_warning").map((span) => "text" in span ? span.text : span.label).join(""),
          actions: [
            { id: "cancel", label: t("tracker_selection_menu-neck_warning-cancel"), role: "cancel" },
            { id: "accept", label: t("tracker_selection_menu-neck_warning-done") },
          ],
          closeOnEscape: true,
        });
        if (prompt.action !== "accept" || !isMounted()) return;
        neckAcknowledged = true;
      }
      if (bone) {
        const keyId = trackerKeyId(key);
        const currentTracker = tracker();
        let other;
        for (const entry of props.store.trackersByKey().values()) {
          if (
            entry.assignedBone === bone
            && trackerKeyId(entry.key) !== keyId
            && (!currentTracker || conflictsOnBone(currentTracker, entry, bone))
          ) {
            other = entry;
            break;
          }
        }
        if (other) {
          const prompt = await AlertDialog.show({
            title: t("onboarding-assign_trackers-replace_title", { part: boneLabel(t, bone) }),
            description: t("onboarding-assign_trackers-replace_desc", { tracker: trackerDisplayName(other, t) }),
            actions: [
              { id: "cancel", label: t("tracker-settings-forget-modal-cancel"), role: "cancel" },
              { id: "replace", label: t("onboarding-assign_trackers-replace_confirm"), role: "destructive" },
            ],
            closeOnEscape: true,
          });
          if (prompt.action !== "replace" || !isMounted()) return;
          for (const entry of props.store.trackersByKey().values()) {
            if (entry.assignedBone !== bone) continue;
            if (currentTracker && !conflictsOnBone(currentTracker, entry, bone)) continue;
            const occupant = trackerKeyId(entry.key);
            if (occupant !== trackerKeyId(other.key) && occupant !== keyId) throw new Error("Assignment changed");
          }
        }
      }
      if (isMounted() && present()) await props.store.assignTracker(key, bone, epoch);
    });
  };
  const magnetometerStatus = () => {
    const mag = details.value()?.magnetometer;
    if (!mag) return undefined;
    const status = mag.supported === false ? "NOT_SUPPORTED"
      : mag.enabled && mag.control !== "blocked" ? "ENABLED" : "DISABLED";
    return t("tracker-infos-magnetometer-status-v1", { status });
  };
  const magnetometerLabel = () => t(details.value()?.magnetometer?.control === "firmware"
    ? "tracker-infos-magnetometer" : "tracker-settings-use_mag-label");
  const setMagnetometer = (enabled: boolean) => {
    const source = props.source;
    const change = source?.setMagnetometer;
    const mag = details.value()?.magnetometer;
    if (!change || mag?.control !== "allowed" || mag.supported === false) return;
    void action.run(t("tracker-detail-mag_error"), () => change.call(source, props.trackerKey, enabled));
  };
  const editOffset = (axis: OffsetAxis, value: number | null) => {
    const values = offsetValues();
    const bone = tracker()?.assignedBone;
    const epoch = props.store.profileEpoch();
    if (!values || !bone || epoch === null) return;
    const nextValue = value !== null && Number.isFinite(value) ? roundBoneOffset(value) : value;
    draft.set({ epoch, bone, values: { ...values, [axis]: nextValue } });
  };
  const saveOffset = () => {
    const source = props.source;
    const setOffset = source?.setOffset;
    const bone = tracker()?.assignedBone;
    const epoch = props.store.profileEpoch();
    const offset = offsetToSave();
    if (!setOffset || !bone || epoch === null || !offset) return;
    void action.run(t("tracker-detail-offset_error"), async (isMounted) => {
      await setOffset.call(source, props.trackerKey, epoch, bone, offset);
      if (isMounted()) draft.set(null);
    });
  };
  const forget = () => {
    const source = props.source;
    const device = wifiId();
    const forgetDevice = source?.forgetWifiDevice;
    if (!forgetDevice || device === null) return;
    void action.run(t("tracker-detail-forget_error"), async (isMounted) => {
      const answer = await AlertDialog.show({
        title: t("tracker-settings-forget-modal-title"),
        description: t("tracker-settings-forget-description"),
        actions: [
          { id: "cancel", label: t("tracker-settings-forget-modal-cancel"), role: "cancel" },
          { id: "forget", label: t("tracker-settings-forget-modal-confirm"), role: "destructive" },
        ],
        closeOnEscape: true,
      });
      if (!isMounted() || answer.action !== "forget" || props.source !== source || wifiId() !== device) return;
      await forgetDevice.call(source, device);
      if (isMounted()) back();
    });
  };
  const Scopes = (scopeProps: TrackerDiagnosticSlotProps<T>) => props.charts(scopeProps);
  const pluginContext = computed<PluginTrackerContext | null>(() => {
    const entry = tracker();
    if (!entry) return null;
    const info = details.value();
    const connected = entry.status.kind !== "Disconnected"
      && !(entry.status.kind === "Active" && entry.status.status === "TimedOut");
    return {
      key: entry.key,
      persistentId: persistentTrackerId(entry),
      connected,
      manufacturer: info?.manufacturer,
      model: info?.model,
    };
  }, { equals: sameTrackerPluginContext });
  const matchedPluginPanels = computed(() => {
    const ctx = pluginContext();
    if (!ctx) return [];
    return trackerPluginPanels().filter((panel) => {
      if (!panel.matches) return true;
      try {
        return panel.matches(ctx);
      } catch {
        return false;
      }
    });
  });

  return (
    <Scroll class="min-h-0 flex-1" testID="tracker-detail">
      <View class="gap-4 p-4">
        <Button class="self-start" variant="ghost" label={t("tracker-settings-back")} onPress={back} />
        <If when={tracker()} else={<Text class="text-muted-foreground">{t("tracker-detail-unavailable")}</Text>}>
          {(entry) => (
            <>
              <View class="flex-row flex-wrap items-center justify-between gap-2">
                <Text role="header" class="text-(length:--type-xl) font-semibold text-foreground">
                  {details.value()?.customName || details.value()?.displayName || trackerDisplayName(entry(), t)}
                </Text>
                <TrackerStatusBadge tracker={entry()} t={t} showTelemetry={false} />
              </View>
              <View class="flex-col gap-4 lg:flex-row lg:items-start">
                <View class="w-full shrink-0 gap-3 lg:w-80">
                  <Card class="min-w-0 gap-2" testID="device-hardware">
                    <If when={props.source?.refreshFirmware && details.value()?.firmwareQueryState}>
                      <HardwareHeader t={t} state={details.value()?.firmwareQueryState} onRefresh={() => props.source?.refreshFirmware?.(props.trackerKey)} />
                    </If>
                    <View class="gap-1">
                      <DetailMetric label={t("tracker-infos-manufacturer")} value={details.value()?.manufacturer} />
                      <DetailMetric label={t("tracker-infos-display_name")} value={details.value()?.displayName} />
                      <DetailMetric label={t("tracker-infos-custom_name")} value={details.value()?.customName ?? "--"} />
                      <DetailMetric label={t("tracker-infos-url")} value={details.value()?.address ?? "--"} />
                      <DetailMetric label={t("tracker-infos-mac_address")} value={details.value()?.macAddress ?? "--"} />
                      <DetailMetric label={t("tracker-infos-hardware_identifier")} value={hardwareIdentifier(entry())} />
                      <DetailMetric label={t("tracker-infos-imu")} value={details.value()?.imu} />
                      <DetailMetric label={t("tracker-infos-board_type")} value={details.value()?.board} />
                      <DetailMetric label={t("tracker-detail-mcu")} value={details.value()?.mcu} />
                      <DetailMetric label={t("tracker-infos-magnetometer")} value={magnetometerStatus()} />
                      <FirmwareDetails device={details.value()} kind="tracker" store={props.store} dateFormat={props.dateFormat} />
                      <DetailMetric
                        label={t("tracker-infos-pairing_id")}
                        value={details.value()?.pairingId != null ? `#${details.value()!.pairingId}` : undefined}
                      />
                      <DetailMetric label={t("tracker-table-column-battery")} value={percentage(entry().batteryPct)} />
                      <DetailMetric label={t("tracker-detail-voltage")} value={measurement(entry().batteryVolts, " V", 2)} />
                      <DetailMetric label={t("tracker-table-column-temperature")} value={measurement(entry().tempC, " °C", 1)} />
                      <If when={warmupBadgeInfo(entry().warmupState, t)}>
                        {(info) => (
                          <View testID="tracker-detail-warmup" class="gap-1 pt-0.5">
                            <View class="flex-row flex-wrap items-center justify-between gap-2">
                              <Text class="text-(length:--type-xs) text-muted-foreground">{t("tracker-warmup-label")}</Text>
                              <Badge label={info().short} status={info().tone === "destructive" ? "error" : info().tone === "warning" ? "warning" : info().tone === "success" ? "ok" : undefined} />
                            </View>
                            <Text class={`text-(length:--type-xs) ${info().tone === "destructive" ? "text-destructive" : "text-muted-foreground"}`}>
                              {info().detail}
                            </Text>
                          </View>
                        )}
                      </If>
                      <DetailMetric label={t("tracker-detail-rssi")} value={measurement(entry().rssiDbm, " dBm")} />
                      <DetailMetric label={t("tracker-table-column-tps")} value={entry().tps} />
                      <DetailMetric label={t("tracker-table-column-ping")} value={measurement(entry().pingMs, " ms")} />
                      <DetailMetric label={t("tracker-infos-packet_loss")} value={percentage(details.value()?.packetLoss ?? entry().packetLossPct, 1)} />
                      <DetailMetric label={t("tracker-infos-packets_lost")} value={details.value()?.packetsLost ?? entry().packetsLost} />
                      <DetailMetric label={t("tracker-infos-packets_received")} value={details.value()?.packetsReceived ?? entry().packetsReceived} />
                    </View>
                    <If when={details.failed()}><CardDescription>{t("tracker-detail-info_error")}</CardDescription></If>
                  </Card>
                  <Card class="gap-2">
                    <CardTitle class="text-(length:--type-sm) font-semibold">{t("tracker-table-column-rotation")}</CardTitle>
                    <View class="gap-1">
                      <DetailMetric
                        label={`${t("tracker-rotation-raw")} (°)`}
                        value={formatTrackerVector(entry().rawRotationDeg, 2)}
                      />
                      <DetailMetric
                        label={`${t("tracker-rotation-output")} (°)`}
                        value={formatTrackerVector(entry().rotationDeg, 2)}
                      />
                      <DetailMetric
                        label={`${t("tracker-table-column-position")} (m)`}
                        value={formatTrackerVector(entry().positionM, 3)}
                      />
                      <DetailMetric
                        label={t("tracker-table-column-linear-acceleration")}
                        value={formatTrackerVector(entry().accelMps2, 1) ?? "--"}
                      />
                      <DetailMetric label={t("tracker-mounting-angle")} value={angle(entry().mountingYawDeg)} />
                      <DetailMetric
                        label={t("tracker-heading-correction")}
                        icon={props.store.continuousCalibrationBypassed?.() ? (
                          <View
                            class="size-2 shrink-0 rounded-full bg-warning"
                            accessibilityLabel={t("tracker-continuous_calibration-bypassed")}
                          />
                        ) : entry().continuousCalibrationLocked ? (
                          <Icon name="lock" size={13} tone="lock" accessibilityLabel={t("tracker-continuous_calibration-locked")} />
                        ) : undefined}
                        value={entry().continuousCalibrationSigmaDeg != null
                          ? `${angle(entry().continuousCalibrationYawDeg)} (±${angle(entry().continuousCalibrationSigmaDeg)})`
                          : angle(entry().continuousCalibrationYawDeg)}
                      />
                      <DetailMetric
                        label={t("tracker-detail-drift_rate")}
                        value={formatDriftRate(entry().driftRateDegPerMin, entry().driftStabilityDegPerMin)}
                      />
                      <DetailMetric
                        label={t("tracker-detail-mounting_axis_offset")}
                        value={angle(entry().mountingMismatchDeg)}
                      />
                    </View>
                    <If
                      when={
                        typeof entry().accelCalibrationAnomalyMps2 === "number"
                          && Number.isFinite(entry().accelCalibrationAnomalyMps2)
                          ? entry().accelCalibrationAnomalyMps2
                          : null
                      }
                    >
                      {(anomaly) => (
                        <View
                          testID="tracker-detail-accel-anomaly"
                          class="gap-1 rounded-md border border-warning/40 bg-warning/10 p-2.5"
                        >
                          <View class="flex-row flex-wrap items-center justify-between gap-2">
                            <Text class="text-(length:--type-xs) font-medium text-foreground">
                              {t("tracker-detail-accel_calibration_anomaly")}
                            </Text>
                            <Badge
                              label={measurement(anomaly(), " m/s²", 2) ?? ""}
                              status="warning"
                            />
                          </View>
                          <Text class="text-(length:--type-xs) text-muted-foreground">
                            {t("tracker-detail-accel_calibration_anomaly_hint")}
                          </Text>
                        </View>
                      )}
                    </If>
                    <If when={props.imuViewportSlot}>
                      <Button
                        size="sm"
                        variant="secondary"
                        class="w-full"
                        label={t(showModelPreview() ? "tracker-settings-model_preview-hide" : "tracker-settings-model_preview-show")}
                        onPress={() => showModelPreview.set(!showModelPreview())}
                      />
                      <If when={showModelPreview()}>
                        <View class="h-52 w-full overflow-hidden rounded-lg bg-muted/60">
                          {typeof props.imuViewportSlot === "function" ? props.imuViewportSlot() : props.imuViewportSlot}
                        </View>
                      </If>
                    </If>
                  </Card>
                  <If when={props.developerMode?.() ? entry().firmwareState : undefined}>
                    {(fw) => (
                      <Card testID="tracker-detail-firmware" class="gap-2">
                        <CardTitle class="text-(length:--type-sm) font-semibold">
                          {t("tracker-firmware-section-title")}
                        </CardTitle>
                        <View class="gap-1">
                          <If when={fw().trackerRest}>
                            {(rest) => (
                              <DetailMetric
                                label={t("tracker-firmware-tracker_rest")}
                                value={formatFirmwareTrackerRest(rest(), t)}
                              />
                            )}
                          </If>
                          <If when={fw().fusionRest}>
                            {(fusion) => (
                              <DetailMetric
                                label={t("tracker-firmware-fusion_rest")}
                                value={formatFirmwareFusionRest(fusion(), t)}
                              />
                            )}
                          </If>
                          <If when={fw().calibration}>
                            {(cal) => (
                              <DetailMetric
                                label={t("tracker-firmware-calibration")}
                                value={formatFirmwareCalibration(cal(), t)}
                              />
                            )}
                          </If>
                          <If when={fw().powerPhase}>
                            {(phase) => (
                              <DetailMetric
                                label={t("tracker-firmware-power")}
                                value={t(`tracker-firmware-power-${phase()}`)}
                              />
                            )}
                          </If>
                        </View>
                      </Card>
                    )}
                  </If>
                </View>

                <View class="min-w-0 flex-1 gap-4">
                  <Card class="gap-3">
                    <View class="gap-1.5">
                      <Text class="text-(length:--type-sm) font-medium text-card-foreground">{t("tracker-settings-assignment_section")}</Text>
                      <Select
                        items={items()} value={entry().assignedBone ?? "unassigned"} searchable
                        accessibilityLabel={t("tracker-settings-assignment_section")}
                        disabled={action.busy() || props.store.profileEpoch() === null}
                        onChange={(event) => assign(event.value)}
                      />
                    </View>
                    <If when={mountable()}>
                      <View testID="tracker-mounting-section" class="gap-2 border-t border-border pt-3">
                        <View class="flex-row flex-wrap items-center justify-between gap-2">
                          <Text class="text-(length:--type-sm) font-medium text-card-foreground">{t("tracker-settings-mounting_section")}</Text>
                          <Badge
                            testID="tracker-mounting-status"
                            label={t(entry().mountingFixed ? "calibration-mounting-manual-fixed" : "calibration-mounting-manual-unfixed")}
                            textClass={entry().mountingFixed ? undefined : "text-muted-foreground"}
                          />
                        </View>
                        <View class="gap-0.5">
                          <Text testID="tracker-mounting-summary" class="text-(length:--type-sm) font-medium tabular-nums text-foreground">
                            {mountingSummary()}
                          </Text>
                          <CardDescription class="text-(length:--type-xs)">
                            {t(
                              !entry().assignedBone
                                ? "calibration-mounting-manual-assign_first"
                                : entry().mountingFixed
                                  ? "calibration-mounting-manual-fixed_hint"
                                  : "calibration-mounting-manual-unfixed_hint",
                            )}
                          </CardDescription>
                        </View>
                        <View class="flex-row flex-wrap items-center gap-2">
                          <Button
                            testID="edit-tracker-mounting"
                            variant="secondary"
                            label={t("tracker-settings-mounting_section-edit")}
                            disabled={action.busy() || !entry().assignedBone || !props.mounting?.onSetMountingYaw || props.store.profileEpoch() === null}
                            onPress={() => mountingEpoch.set(props.store.profileEpoch())}
                          />
                          <If when={entry().assignedBone && effectiveMountingYaw() !== null && !!props.mounting?.onSetMountingYaw}>
                            <Button
                              testID="toggle-tracker-mounting-fixed"
                              variant="ghost"
                              label={t(entry().mountingFixed ? "calibration-mounting-manual-unlock" : "calibration-mounting-manual-lock_current")}
                              disabled={action.busy() || props.store.profileEpoch() === null}
                              onPress={toggleMountingFixed}
                            />
                          </If>
                        </View>
                        <If when={mountingEpoch() !== null}>
                          <MountingEditor
                            individual
                            target={{ tracker: props.trackerKey, epoch: mountingEpoch() }}
                            label={details.value()?.customName || details.value()?.displayName || trackerDisplayName(entry(), t)}
                            yaw={props.mounting?.mountingYawDeg?.(props.trackerKey)}
                            fixed={entry().mountingFixed === true}
                            t={t}
                            onApply={props.mounting?.onSetMountingYaw}
                            onClose={() => mountingEpoch.set(null)}
                          />
                        </If>
                      </View>
                    </If>
                    <If when={entry().identity.kind === "Persistent" && !!props.source?.rename}>
                      <View class="gap-1.5 border-t border-border pt-3">
                        <Text class="text-(length:--type-sm) font-medium text-card-foreground">{t("tracker-settings-name_section")}</Text>
                        <View class="flex-row flex-wrap items-end gap-2">
                          <Input
                            class="min-w-40 flex-1" value={nameDraft() ?? currentName()}
                            accessibilityLabel={t("tracker-settings-name_section-label")} placeholder={t("tracker-settings-name_section-placeholder")}
                            disabled={!renameReady() || action.busy()} autoCorrect={false} autoComplete="off"
                            onChange={(event) => nameDraft.set(event.value)} onSubmit={(event) => rename(event.text)}
                          />
                          <Button
                            label={t("settings-profiles-save")}
                            disabled={!renameReady() || action.busy() || (nameDraft() ?? currentName()).trim() === currentName()}
                            onPress={() => rename()}
                          />
                        </View>
                      </View>
                    </If>
                    <If when={details.value()?.magnetometer}>
                      {(mag) => (
                        <View class="flex-row items-center justify-between gap-3 border-t border-border pt-3">
                          <View class="min-w-0 flex-1 gap-0.5">
                            <Text class="text-(length:--type-sm) font-medium text-card-foreground">{magnetometerLabel()}</Text>
                            <If when={mag().supported === false} else={(
                              <If when={mag().control === "blocked"}>
                                <CardDescription class="text-(length:--type-xs)">{t("tracker-detail-enable_mag_first")}</CardDescription>
                              </If>
                            )}>
                              <CardDescription class="text-(length:--type-xs)">{t("tracker-infos-magnetometer-status-v1", { status: "NOT_SUPPORTED" })}</CardDescription>
                            </If>
                          </View>
                          <Switch
                            testID="tracker-magnetometer"
                            accessibilityLabel={magnetometerLabel()}
                            checked={mag().supported !== false && mag().enabled}
                            disabled={mag().supported === false || mag().control !== "allowed" || !props.source?.setMagnetometer || action.busy()}
                            onChange={(event) => setMagnetometer(event.checked)}
                          />
                        </View>
                      )}
                    </If>
                    <If when={savedOffset()}>
                      <View class="gap-2 border-t border-border pt-3">
                        <Text class="font-medium text-card-foreground">{t("tracker-settings-bone_offset_section")}</Text>
                        <CardDescription>{t("tracker-settings-bone_offset_section-description")}</CardDescription>
                        <View class="flex-row flex-wrap gap-2">
                          <Each of={OFFSET_AXES}>
                            {(axis) => (
                              <View class="min-w-36 flex-1 gap-1 pointer-coarse:min-w-44">
                                <Text class="text-(length:--type-sm) text-muted-foreground">{axis().toUpperCase()}</Text>
                                <NumberInput
                                  accessibilityLabel={`${t("tracker-settings-bone_offset_section")} ${axis().toUpperCase()}`}
                                  value={offsetValues()?.[axis()] ?? null}
                                  step={0.001} disabled={offsetDisabled()}
                                  onChange={(event) => editOffset(axis(), event.value)}
                                  onSubmit={saveOffset}
                                />
                              </View>
                            )}
                          </Each>
                        </View>
                        <Button class="self-start" label={t("tracker-detail-save_offset")} disabled={!offsetToSave() || action.busy()} onPress={saveOffset} />
                      </View>
                    </If>
                    <If when={wifiId() !== null}>
                      <View class="gap-2 border-t border-border pt-3">
                        <Button
                          class="self-start" variant="destructive" label={`${t("tracker-settings-forget-label")}…`}
                          disabled={!props.source?.forgetWifiDevice || action.busy()} onPress={forget}
                        />
                        <If when={!props.source?.forgetWifiDevice}>
                          <CardDescription>{t("tracker-detail-forget_unavailable")}</CardDescription>
                        </If>
                      </View>
                    </If>
                    <If when={!props.source?.onDetails}>
                      <CardDescription>{t("tracker-detail-extra_unavailable")}</CardDescription>
                    </If>
                    <If when={action.error()}>
                      {(message) => <Text class="text-destructive">{message()}</Text>}
                    </If>
                  </Card>
                  <If when={matchedPluginPanels().length > 0 && pluginContext() !== null}>
                    <View class="gap-3" testID="tracker-plugin-panels">
                      <Each of={matchedPluginPanels()}>
                        {(panel) => (
                          <Card class="gap-2">
                            <CardTitle>{panel().title}</CardTitle>
                            <ErrorBoundary
                              fallback={(error, reset) => (
                                <View class="gap-2">
                                  <Text class="text-(length:--type-xs) text-destructive">
                                    {t("settings-plugins-panel_error", { error: String(error) })}
                                  </Text>
                                  <Button
                                    size="sm"
                                    variant="secondary"
                                    class="self-start"
                                    label={t("settings-plugins-panel_retry")}
                                    onPress={reset}
                                  />
                                </View>
                              )}
                            >
                              {() => panel().render(pluginContext()!)}
                            </ErrorBoundary>
                          </Card>
                        )}
                      </Each>
                    </View>
                  </If>
                  <If when={telemetry.failed()}><Text class="text-destructive">{t("tracker-detail-telemetry_error")}</Text></If>
                  <Scopes
                    frame={telemetry.value()} windowSec={windowSec()} onWindowChange={windowSec.set}
                    radioWindowSec={radioWindowSec()}
                    onRadioWindowChange={(next) => radioWindowSec.set(clampRadioWindowSec(next))}
                    onRadioWindowCommit={(next) => {
                      const clamped = clampRadioWindowSec(next);
                      radioWindowSec.set(clamped);
                      props.onRadioWindowChange?.(clamped);
                    }}
                    available={props.source?.onTelemetry !== undefined && !telemetry.failed()} t={t}
                  />
                </View>
              </View>
            </>
          )}
        </If>
      </View>
    </Scroll>
  );
}
