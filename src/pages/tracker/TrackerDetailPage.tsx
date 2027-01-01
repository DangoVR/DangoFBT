import { cleanup, computed, ErrorBoundary, linkedSignal, Scroll, signal, Text, untracked, View, type JSX } from "nsh";
import { getPlatformCapabilities } from "../../lib/platformCapabilities";
import type {
  CalibrationResetScope, DeviceManagementController, FrozenTrackerTarget, RemoteTrackerCommands, TcalSetting, TrackerAction, TrackerCapabilities,
} from "../../store/deviceManagement";
import { formatActionError, sameTarget, supportsWirelessCommand, wirelessCommandTarget } from "../devices";
import { TrackerStatusBadge } from "../../components";
import { matchingMountingDirection, MountingEditor, type ManualMountingPageProps } from "../calibration";
import type { DateFormatPreference } from "../../lib/dateFormat";
import {
  executePluginMenuAction,
  findVisibleDevicesWorkspaceTab,
  hasFirmwarePluginForMethod,
  SLIMENRF_EXTENSION_ID,
  summarizeTrackerCapabilities,
  trackerMenuPluginActions,
  trackerPluginPanels,
  type PluginTrackerCapabilitiesSummary,
  type PluginTrackerContext,
  type PluginTrackerMagnetometerState,
  type PluginTrackerMenuAction,
} from "../../lib/plugins";
import { persistentTrackerId, trackerKeyId, type AppRouter, type Bone, type DeviceFirmware, type EngineStore, type ProfileEpoch, type Stop, type TrackerKey, type Translate } from "../../store";
import { FirmwareDetails, HardwareHeader } from "./FirmwareDetails";
import { AlertDialog, Badge, Button, Card, CardDescription, CardTitle, Checkbox, Collapsible, Icon, IconButton, Input, isIconName, NumberInput, Popover, Select, Switch, Tooltip } from "../../ui";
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

function isSlimeNrfFamily(family: TrackerCapabilities["family"]): boolean {
  return family === "slimeNrfCustom"
    || family === "slimeNrfV3"
    || family === "slimeNrfLegacy"
    || family === "slimeNrfUsbDirect";
}

export interface TrackerOffset {
  readonly x: number;
  readonly y: number;
  readonly z: number;
}

function sameTrackerCaps(
  a: PluginTrackerCapabilitiesSummary | undefined,
  b: PluginTrackerCapabilitiesSummary | undefined,
): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.family === b.family
    && a.link === b.link
    && a.identify === b.identify
    && a.powerControl === b.powerControl
    && a.calibration === b.calibration
    && a.firmwareUpdate === b.firmwareUpdate;
}

function sameTrackerMagnetometer(
  a: PluginTrackerMagnetometerState | undefined,
  b: PluginTrackerMagnetometerState | undefined,
): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return a.control === b.control
    && a.enabled === b.enabled
    && a.supported === b.supported;
}

function sameTrackerPluginContext(a: PluginTrackerContext | null, b: PluginTrackerContext | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return (a.key === null) === (b.key === null)
    && a.key?.slot === b.key?.slot
    && a.key?.generation === b.key?.generation
    && a.persistentId === b.persistentId
    && a.connected === b.connected
    && a.manufacturer === b.manufacturer
    && a.model === b.model
    && sameTrackerCaps(a.capabilities, b.capabilities)
    && sameTrackerMagnetometer(a.magnetometer, b.magnetometer);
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
  deviceMgmt?: DeviceManagementController;
  onOpenCalibration?: (persistentId: string) => void;
  onOpenFirmware?: (targetId?: string) => void;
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
          deviceMgmt={props.deviceMgmt}
          onOpenCalibration={props.onOpenCalibration}
          onOpenFirmware={props.onOpenFirmware}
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
  const advancedOpen = signal(false);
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
  const persistentId = computed(() => {
    const row = tracker();
    return row && persistentTrackerId(row);
  });
  const managedTracker = computed(() => {
    const id = persistentId();
    const device = id ? props.deviceMgmt?.trackerByPersistentId(id) : undefined;
    return device?.capabilities.link === "external" ? undefined : device;
  });
  const receiver = computed(() => {
    const link = managedTracker()?.capabilities.link;
    if (link && link !== "external" && "wirelessViaReceiver" in link) {
      return props.deviceMgmt?.receiverBySerial(link.wirelessViaReceiver.receiverSerial);
    }
  });
  const controlTarget = computed(() => {
    const device = managedTracker();
    if (!device?.online || !device.target) return null;
    const link = device.capabilities.link;
    if ("wireless" in device.target || (link !== "external" && "wirelessViaReceiver" in link)) {
      return wirelessCommandTarget(receiver(), device, tracker()) ?? null;
    }
    if ("directSerial" in device.target && !getPlatformCapabilities().desktopSerialAndFlash) return null;
    return device.target;
  }, {
    equals: (a, b) => a === b || (!!a && !!b && sameTarget(a, b)),
  });
  function canSend(command?: keyof RemoteTrackerCommands) {
    const target = controlTarget();
    if (!target || !("wireless" in target)) return !!target;
    const rx = receiver();
    const device = managedTracker();
    return !!command && !!rx && !!device && supportsWirelessCommand(rx, device, command);
  }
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
    ...BONES.map((bone) => ({ value: bone, title: boneLabel(t, bone), keywords: [bone] })),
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
  const back = () => {
    if (!props.router.goBack()) props.router.navigate("/");
  };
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
  const isSlimeNrfTracker = computed(() => {
    const device = managedTracker();
    if (device) return isSlimeNrfFamily(device.capabilities.family);
    const id = tracker()?.identity;
    return id?.kind === "Persistent"
      && (id.hardwareId.kind === "HidRadio" || id.hardwareId.kind === "HidRadioV3");
  });
  const hostMagnetometer = computed(() => {
    const mag = details.value()?.magnetometer;
    if (!mag) return undefined;
    if (mag.control === "firmware" && isSlimeNrfTracker()) return undefined;
    return mag;
  });
  const magnetometerStatus = () => {
    const mag = details.value()?.magnetometer;
    if (!mag) return undefined;
    const status = mag.supported === false ? "NOT_SUPPORTED"
      : mag.enabled && mag.control !== "blocked" ? "ENABLED" : "DISABLED";
    return t("tracker-infos-magnetometer-status-v1", { status });
  };
  const magnetometerLabel = () => t(details.value()?.magnetometer?.control === "firmware"
    ? "tracker-infos-magnetometer" : "tracker-settings-use_mag-label");
  const magnetometerAction = detailAction();
  const magnetometerControl = computed(() => {
    const mag = details.value()?.magnetometer;
    if (!mag || mag.supported === false) return;
    if (mag.control === "allowed" && props.source?.setMagnetometer) return "allowed";
    if (mag.control === "firmware" && !isSlimeNrfTracker() && canSend("magToggle") && !props.deviceMgmt?.busy()
      && managedTracker()?.capabilities.calibrations.magToggle === "available") return "firmware";
  });
  const setMagnetometer = (enabled: boolean) => {
    const control = magnetometerControl();
    if (!control) return;
    void magnetometerAction.run(t("tracker-detail-mag_error"), async () => {
      if (control === "allowed") {
        await props.source!.setMagnetometer!(props.trackerKey, enabled);
      } else {
        await props.deviceMgmt!.executeAction({ tracker: { target: controlTarget()!, action: { setMagnetometer: { enabled } } } });
      }
    });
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
  const forgetWarning = () => {
    const link = managedTracker()?.capabilities.link;
    return wifiId() !== null || (link && link !== "external" && "wifiUdp" in link)
      ? t("devices-wifi-forget-warning") : t("tracker-settings-forget-description");
  };
  const forget = () => {
    const source = props.source;
    const device = wifiId();
    const forgetDevice = source?.forgetWifiDevice;
    if (!forgetDevice || device === null) return;
    void action.run(t("tracker-detail-forget_error"), async (isMounted) => {
      const answer = await AlertDialog.show({
        title: t("tracker-settings-forget-modal-title"),
        description: forgetWarning(),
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
    const pid = persistentTrackerId(entry);
    const rawManaged = pid ? props.deviceMgmt?.trackerByPersistentId(pid) : undefined;
    const capabilities: PluginTrackerCapabilitiesSummary | undefined = rawManaged
      ? summarizeTrackerCapabilities(rawManaged.capabilities)
      : undefined;
    const rawMag = info?.magnetometer;
    const magnetometer: PluginTrackerMagnetometerState | undefined = rawMag
      ? {
          control: rawMag.control,
          enabled: rawMag.enabled,
          ...(rawMag.supported !== undefined ? { supported: rawMag.supported } : {}),
        }
      : undefined;
    return {
      key: entry.key,
      persistentId: pid,
      connected,
      manufacturer: info?.manufacturer,
      model: info?.model,
      capabilities,
      ...(magnetometer ? { magnetometer } : {}),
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
  const createLiveTrackerPluginContext = (): PluginTrackerContext => ({
    get key() { return pluginContext()?.key ?? null; },
    get persistentId() { return pluginContext()?.persistentId; },
    get connected() { return pluginContext()?.connected ?? false; },
    get manufacturer() { return pluginContext()?.manufacturer; },
    get model() { return pluginContext()?.model; },
    get capabilities() { return pluginContext()?.capabilities; },
    get magnetometer() { return pluginContext()?.magnetometer; },
  });
  const matchedPluginTrackerActions = computed(() => {
    const ctx = pluginContext();
    if (!ctx) return [];
    return trackerMenuPluginActions().filter((item) => {
      if (!item.matches) return true;
      try {
        return item.matches(ctx);
      } catch {
        return false;
      }
    });
  });
  const hasSlimeNrfControlsPanel = computed(() =>
    matchedPluginPanels().some((panel) => panel.id === `${SLIMENRF_EXTENSION_ID}.tracker-controls`),
  );
  const hostPluginTrackerActions = computed(() => {
    const device = managedTracker();
    const actions = matchedPluginTrackerActions();
    return device && isSlimeNrfFamily(device.capabilities.family)
      ? actions.filter((item) => item.pluginId !== SLIMENRF_EXTENSION_ID)
      : actions;
  });
  const standalonePluginActionBusy = signal(false);
  const standalonePluginActionError = signal<string | null>(null);
  async function runStandalonePluginTrackerAction(item: PluginTrackerMenuAction) {
    const ctx = pluginContext();
    if (!ctx || standalonePluginActionBusy()) return;
    standalonePluginActionBusy.set(true);
    standalonePluginActionError.set(null);
    try {
      await executePluginMenuAction(item, ctx, t("settings-profiles-cancel"));
    } catch (cause) {
      standalonePluginActionError.set(formatActionError(cause, t));
    } finally {
      standalonePluginActionBusy.set(false);
    }
  }

  return (
    <Scroll class="min-h-0 flex-1" testID="tracker-detail">
      <View class="gap-4 p-4">
        <Button class={`self-start ${touch}`} variant="ghost" label={t("tracker-settings-back")} onPress={back} />
        <If when={tracker()} else={<Text class="text-muted-foreground">{t("tracker-detail-unavailable")}</Text>}>
          {(entry) => (
            <>
              <View class="flex-row flex-wrap items-center justify-between gap-2">
                <Text role="header" class="text-(length:--type-xl) font-semibold text-foreground">
                  {details.value()?.customName || details.value()?.displayName || trackerDisplayName(entry(), t)}
                </Text>
                <TrackerStatusBadge tracker={entry()} t={t} showTelemetry={false} />
              </View>
              <If when={managedTracker()} else={(
                <If when={matchedPluginTrackerActions().length > 0 && pluginContext() !== null}>
                  <Card testID="tracker-plugin-actions" class="gap-2">
                    <CardTitle>{t("devices-tracker-controls")}</CardTitle>
                    <View class={controlRow}>
                      <Each of={matchedPluginTrackerActions()} key={(item) => item.id}>
                        {(item) => (
                          <View>
                            <ErrorBoundary
                              fallback={(error) => (
                                <Text class="text-(length:--type-xs) text-destructive">
                                  {t("settings-plugins-panel_error", { error: String(error) })}
                                </Text>
                              )}
                            >
                              {() => {
                                try {
                                  const entry = item();
                                  const ctx = pluginContext()!;
                                  const label = typeof entry.label === "function" ? entry.label() : entry.label;
                                  const isDisabled = standalonePluginActionBusy() || Boolean(entry.disabled?.(ctx));
                                  const icon = entry.icon && isIconName(entry.icon) ? entry.icon : undefined;
                                  const destructive = entry.tone === "destructive" || entry.destructive === true;
                                  return (
                                    <Button
                                      class={touch}
                                      size="sm"
                                      variant={destructive ? "destructive" : "secondary"}
                                      icon={icon}
                                      testID={entry.testID ?? `tracker-plugin-action-${entry.id}`}
                                      label={label}
                                      disabled={isDisabled}
                                      onPress={() => { void runStandalonePluginTrackerAction(entry); }}
                                    />
                                  );
                                } catch (error) {
                                  return (
                                    <Text class="text-(length:--type-xs) text-destructive">
                                      {t("settings-plugins-panel_error", { error: String(error) })}
                                    </Text>
                                  );
                                }
                              }}
                            </ErrorBoundary>
                          </View>
                        )}
                      </Each>
                    </View>
                    <If when={standalonePluginActionError()}>
                      {(message) => <Text class="text-(length:--type-sm) text-destructive">{message()}</Text>}
                    </If>
                  </Card>
                </If>
              )}>
                {(device) => (
                  <Each of={[controlTarget()]}>
                    {() => (
                      <TrackerControls
                        controller={props.deviceMgmt!} target={controlTarget()} capabilities={device().capabilities} canSend={canSend}
                        name={details.value()?.customName || details.value()?.displayName || trackerDisplayName(entry(), t)}
                        persistentId={device().persistentId} t={t}
                        onOpenCalibration={props.onOpenCalibration} onOpenFirmware={props.onOpenFirmware}
                        forgetWarning={forgetWarning} onForgotten={back}
                        pluginContext={pluginContext()}
                        pluginActions={hostPluginTrackerActions()}
                        hasSlimeNrfPanel={hasSlimeNrfControlsPanel()}
                      />
                    )}
                  </Each>
                )}
              </If>
              <If when={matchedPluginPanels().length > 0 && pluginContext() !== null}>
                <View class="gap-3" testID="tracker-plugin-panels">
                  <Each of={matchedPluginPanels()}>
                    {(panel) => (
                      <If
                        when={panel().selfTitled === true}
                        else={(
                          <Card class="gap-2">
                            <CardTitle>
                              {(() => {
                                const item = panel();
                                if (typeof item.title !== "function") return item.title;
                                try {
                                  return item.title();
                                } catch {
                                  return item.id;
                                }
                              })()}
                            </CardTitle>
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
                              {() => {
                                const item = panel();
                                return item.id === `${SLIMENRF_EXTENSION_ID}.tracker-controls`
                                  ? untracked(() => item.render(createLiveTrackerPluginContext()))
                                  : item.render(pluginContext()!);
                              }}
                            </ErrorBoundary>
                          </Card>
                        )}
                      >
                        <ErrorBoundary
                          fallback={(error, reset) => (
                            <Card class="gap-2">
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
                            </Card>
                          )}
                        >
                          {() => {
                            const item = panel();
                            return item.id === `${SLIMENRF_EXTENSION_ID}.tracker-controls`
                              ? untracked(() => item.render(createLiveTrackerPluginContext()))
                              : item.render(pluginContext()!);
                          }}
                        </ErrorBoundary>
                      </If>
                    )}
                  </Each>
                </View>
              </If>
              <View class="flex-col gap-4 lg:flex-row lg:items-start">
                <View class="min-w-0 flex-1 gap-4">
                  <Card testID="tracker-core-config" class="gap-3">
                    <CardTitle>{t("tracker-detail-core-config")}</CardTitle>
                    <View class="gap-1.5">
                      <Text class="text-(length:--type-sm) font-medium text-card-foreground">{t("tracker-settings-assignment_section")}</Text>
                      <Select
                        items={items()} value={entry().assignedBone ?? "unassigned"} searchable
                        testID="tracker-assignment" searchTestID="tracker-assignment-search"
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
                    <If when={hostMagnetometer()}>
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
                            <If when={magnetometerAction.error()}>
                              {(message) => <Text role="alert" class="text-(length:--type-sm) text-destructive">{message()}</Text>}
                            </If>
                          </View>
                          <View class="shrink-0 flex-row items-center gap-2">
                            <If when={magnetometerAction.busy()}>
                              <Badge class="self-center" testID="tracker-magnetometer-busy" label={t("tracker-status-busy")} />
                            </If>
                            <Switch
                              class={`self-center ${touch}`} testID="tracker-magnetometer"
                              accessibilityLabel={magnetometerLabel()}
                              checked={mag().supported !== false && mag().enabled}
                              disabled={!magnetometerControl() || magnetometerAction.busy() || action.busy()}
                              onChange={(event) => setMagnetometer(event.checked)}
                            />
                          </View>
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
                    <If when={wifiId() !== null && !(controlTarget() && managedTracker()?.capabilities.forget)}>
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
                </View>

                <View class="w-full shrink-0 gap-3 lg:w-80">
                  <Card class="min-w-0 gap-2" testID="tracker-health-summary">
                    <If when={props.source?.refreshFirmware && details.value()?.firmwareQueryState} else={(
                      <CardTitle>{t("tracker-detail-health-summary")}</CardTitle>
                    )}>
                      <HardwareHeader
                        t={t}
                        title={t("tracker-detail-health-summary")}
                        state={details.value()?.firmwareQueryState}
                        onRefresh={() => props.source?.refreshFirmware?.(props.trackerKey)}
                      />
                    </If>
                    <View class="gap-1">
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
                      <DetailMetric label={t("tracker-settings-update-title")} value={details.value()?.firmwareVersion} />
                      <DetailMetric label={t("tracker-infos-board_type")} value={details.value()?.board} />
                      <DetailMetric label={t("tracker-infos-imu")} value={details.value()?.imu} />
                      <DetailMetric label={t("tracker-infos-magnetometer")} value={magnetometerStatus()} />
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
                          class="gap-2 rounded-md border border-warning/40 bg-warning/10 p-2.5"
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
                          <If when={
                            props.onOpenCalibration
                            && managedTracker()?.online
                            && managedTracker()?.capabilities.calibrations.accel18pose === "available"
                              ? persistentId()
                              : null
                          }>
                            {(pid) => (
                              <Button
                                testID="tracker-anomaly-calibrate"
                                size="sm"
                                variant="secondary"
                                icon="sliders"
                                class={`self-start ${touch}`}
                                label={t("tracker-detail-calibrate-accel-cta")}
                                onPress={() => props.onOpenCalibration?.(pid())}
                              />
                            )}
                          </If>
                        </View>
                      )}
                    </If>
                    <If when={details.failed()}><CardDescription>{t("tracker-detail-info_error")}</CardDescription></If>
                  </Card>
                </View>
              </View>

              <Collapsible
                testID="tracker-advanced-diagnostics"
                open={advancedOpen()}
                onOpenChange={(event) => advancedOpen.set(event.open)}
                label={t("tracker-detail-advanced-diagnostics")}
                class="rounded-xl border border-border bg-card/60 px-4 py-1"
              >
                <If when={advancedOpen()}>
                  <View testID="tracker-advanced-diagnostics-content" class="gap-4 pb-3">
                    <View class="flex-col gap-4 lg:flex-row lg:items-start">
                      <View class="w-full shrink-0 gap-3 lg:w-80">
                        <Card class="min-w-0 gap-2" testID="device-hardware">
                          <CardTitle class="text-(length:--type-sm) font-semibold">{t("tracker-detail-hardware_radio")}</CardTitle>
                          <View class="gap-1">
                            <DetailMetric label={t("tracker-infos-manufacturer")} value={details.value()?.manufacturer} />
                            <DetailMetric label={t("tracker-infos-display_name")} value={details.value()?.displayName} />
                            <DetailMetric label={t("tracker-infos-custom_name")} value={details.value()?.customName ?? "--"} />
                            <DetailMetric label={t("tracker-infos-url")} value={details.value()?.address ?? "--"} />
                            <DetailMetric label={t("tracker-infos-mac_address")} value={details.value()?.macAddress ?? "--"} />
                            <DetailMetric label={t("tracker-infos-hardware_identifier")} value={hardwareIdentifier(entry())} />
                            <DetailMetric label={t("tracker-detail-mcu")} value={details.value()?.mcu} />
                            <FirmwareDetails device={details.value()} kind="tracker" store={props.store} dateFormat={props.dateFormat} />
                            <DetailMetric
                              label={t("tracker-infos-pairing_id")}
                              value={details.value()?.pairingId != null ? `#${details.value()!.pairingId}` : undefined}
                            />
                            <DetailMetric label={t("tracker-infos-packets_lost")} value={details.value()?.packetsLost ?? entry().packetsLost} />
                            <DetailMetric label={t("tracker-infos-packets_received")} value={details.value()?.packetsReceived ?? entry().packetsReceived} />
                          </View>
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
                      <View class="min-w-0 flex-1 gap-3">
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
                  </View>
                </If>
              </Collapsible>
            </>
          )}
        </If>
      </View>
    </Scroll>
  );
}

const touch = "pointer-coarse:min-h-12";
const controlRow = "flex-row flex-wrap items-center gap-2";
const TEST_MODE_PRESETS = [0, 50, 100, 200, 500] as const;
const resetScopes: readonly CalibrationResetScope[] = ["zro", "acc", "mag", "tcal", "bat"];
const scopeLabels = {
  zro: "devices-cal-zro", acc: "devices-cal-accel", mag: "devices-cal-mag", tcal: "devices-cal-tcal", bat: "devices-cal-battery",
};
const settingLabels = {
  mag: "devices-cal-mag-auto", compensation: "devices-cal-compensation",
  autoSampling: "devices-cal-auto-sampling", onBoot: "devices-cal-on-boot",
};

interface TrackerControlsProps {
  controller: DeviceManagementController;
  target: FrozenTrackerTarget | null;
  capabilities: TrackerCapabilities;
  canSend: (command?: keyof RemoteTrackerCommands) => boolean;
  persistentId: string;
  name: string;
  t: Translate;
  onOpenCalibration?: (persistentId: string) => void;
  onOpenFirmware?: (targetId?: string) => void;
  forgetWarning: () => string;
  onForgotten: () => void;
  pluginContext?: PluginTrackerContext | null;
  pluginActions?: readonly PluginTrackerMenuAction[];
  hasSlimeNrfPanel?: boolean;
}

function TrackerControls(props: TrackerControlsProps) {
  const t = props.t;
  const platform = getPlatformCapabilities();
  const caps = () => props.capabilities;
  const isSlimeNrf = () => isSlimeNrfFamily(caps().family);
  const cal = () => caps().calibrations;
  const canCalibrate = computed(() =>
    !isSlimeNrf()
    && !!props.onOpenCalibration
    && findVisibleDevicesWorkspaceTab("calibration") !== undefined
    && Object.values(cal()).includes("available"),
  );
  const canUpdate = computed(() => {
    const fw = caps().firmwareUpdate;
    if (!props.onOpenFirmware) return false;
    if (isSlimeNrf()) {
      if (props.hasSlimeNrfPanel) return false;
      return fw.espArduinoOta === "available"
        || (platform.desktopSerialAndFlash && fw.espSerial === "available")
        || (platform.wiredUf2AndOpenDfu && fw.uf2 === "available");
    }
    return ((fw.esbApp || fw.esbBootloader) && hasFirmwarePluginForMethod("esbOta"))
      || fw.espArduinoOta === "available"
      || (platform.desktopSerialAndFlash && fw.espSerial === "available")
      || (platform.wiredUf2AndOpenDfu && fw.uf2 === "available");
  });
  const canIdentify = () => !isSlimeNrf() && caps().identify && props.canSend("identify");
  const canSleep = () => !isSlimeNrf() && caps().power.womSleep && props.canSend("womSleep");
  const canShutdown = () => !isSlimeNrf() && caps().power.shutdown && props.canSend("shutdown");
  const quick = computed(() => canCalibrate() || canUpdate() || canIdentify());
  const magAuto = () => !isSlimeNrf() && cal().magOnline === "available" && props.canSend("magAuto");
  const tcalSettings = () => !isSlimeNrf() && cal().tcalSettings === "available" && props.canSend("tcalSettings");
  const canTestMode = () => !isSlimeNrf() && caps().debug.testMode && props.canSend("testMode");
  const canTdma = () => !isSlimeNrf() && caps().debug.tdma && props.canSend("tdma");
  const hasTimeout = computed(() => !isSlimeNrf() && caps().power.womTimeout && props.canSend("womTimeout"));
  const hasWriteOnly = computed(() => magAuto() || tcalSettings());
  const hasSettings = computed(() => hasTimeout() || hasWriteOnly() || canTestMode() || canTdma());
  const trackerId = computed(() => props.persistentId);
  const settingsOpen = linkedSignal(() => {
    trackerId();
    return false;
  });
  const isWirelessTarget = () => !!props.target && "wireless" in props.target;
  const testTps = linkedSignal<number | null>(() => {
    trackerId();
    return 0;
  });
  const validTestTps = () => {
    if (!isWirelessTarget()) return true;
    const value = testTps();
    return value !== null && Number.isInteger(value) && value >= 0 && value <= 1000;
  };
  const tdmaLastSent = linkedSignal<boolean | null>(() => {
    trackerId();
    return null;
  });
  const more = signal(false);
  const choosingScopes = signal(false);
  const selected = signal<readonly CalibrationResetScope[]>([]);
  const scopes = computed(() => !isSlimeNrf() && props.canSend("resetScopes") ? resetScopes.filter((scope) => caps().resets[scope]) : []);
  const minutes = signal<number | null>(null);
  const validMinutes = () => {
    const value = minutes();
    return value !== null && Number.isInteger(value) && value >= 1 && value <= 35791;
  };
  const pending = signal(false);
  const disabled = () => pending() || props.controller.busy();
  const error = signal<string | null>(null);
  const receipt = signal<string | null>(null);
  let disposed = false;
  cleanup(() => { disposed = true; });

  async function send(action: TrackerAction, confirmation?: { label: string; warning: string; available: () => boolean }) {
    if (disposed || disabled()) return false;
    const controller = props.controller;
    const target = props.target;
    if (!target) return false;
    const id = props.persistentId;
    pending.set(true);
    error.set(null);
    receipt.set(null);
    try {
      if (confirmation) {
        const answer = await AlertDialog.show({
          title: t("devices-cal-confirm-target", { name: props.name, action: confirmation.label }),
          description: confirmation.warning,
          actions: [
            { id: "cancel", label: t("devices-cal-cancel"), role: "cancel" },
            { id: "confirm", label: confirmation.label, role: action === "enterWomSleep" || action === "reboot"
              || (typeof action === "object" && "enterDfu" in action) ? "default" : "destructive" },
          ],
          closeOnEscape: true,
        });
        if (answer.action !== "confirm" || disposed) return false;
        if (controller !== props.controller || id !== props.persistentId || !props.target || !sameTarget(target, props.target)
          || !confirmation.available()) {
          error.set(t("devices-error-changed"));
          return false;
        }
        if (controller.busy()) {
          error.set(t("devices-error-busy"));
          return false;
        }
      }
      const result = await controller.executeAction({ tracker: { target, action } });
      if (disposed) return false;
      if (typeof result === "object" && "womTimeout" in result) minutes.set(result.womTimeout.minutes);
      else {
        if (action === "resetWomTimeout") minutes.set(null);
        receipt.set(result === "complete" || typeof result === "object" ? "devices-cal-complete" : result === "accepted" ? "devices-cal-accepted" : "devices-cal-sent");
        if (action === "forget" && result === "complete") props.onForgotten();
      }
      return true;
    } catch (cause) {
      if (!disposed) error.set(formatActionError(cause, t));
      return false;
    } finally {
      if (!disposed) pending.set(false);
    }
  }

  const maintenance = [
    { id: "sleep", icon: "moon", tone: "warning-text", label: "devices-sleep", warning: "devices-sleep-warning", available: () => canSleep() },
    { id: "shutdown", icon: "power", tone: "destructive", label: "devices-shutdown", warning: "devices-shutdown-warning", available: () => canShutdown() },
    { id: "reboot", icon: "rotate-ccw", tone: "warning-text", label: "devices-reboot", warning: "devices-tracker-reboot-warning", available: () => !isSlimeNrf() && caps().power.reboot && props.canSend("reboot") },
    { id: "scanImu", icon: "search", tone: "foreground", label: "devices-scan-imu", available: () => !isSlimeNrf() && caps().scanImu && props.canSend("scanImu") },
    { id: "meow", icon: "bell", tone: "foreground", label: "devices-meow", available: () => !isSlimeNrf() && caps().debug.meow && props.canSend("meow") },
    { id: "fusionReset", icon: "crosshair", tone: "warning-text", label: "devices-fusion-reset", warning: "devices-fusion-reset-warning", available: () => !isSlimeNrf() && caps().resets.fusion && props.canSend("fusionReset") },
    { id: "dfu-uf2", icon: "usb", tone: "warning-text", label: "settings-serial-dfu", warning: "devices-tracker-dfu-warning", available: () => !isSlimeNrf() && caps().enterDfu.uf2 && props.canSend("enterDfuUf2") },
    { id: "dfu-ble", icon: "radio", tone: "warning-text", label: "settings-serial-dfu", warning: "devices-tracker-dfu-warning", available: () => !isSlimeNrf() && caps().enterDfu.ble && props.canSend("enterDfuBle") },
    { id: "clearMagnetometerCalibration", icon: "rotate-ccw", tone: "destructive", label: "devices-cal-mag-clear", warning: "devices-cal-clear-warning", available: () => !isSlimeNrf() && cal().magCal === "available" && props.canSend("magCal") },
    { id: "resetCalibration", icon: "reset", tone: "destructive", label: "devices-cal-reset", available: () => !isSlimeNrf() && scopes().length > 0 },
    { id: "unpair", icon: "wifi-off", tone: "destructive", label: "devices-unpair", warning: "devices-unpair-warning", available: () => !isSlimeNrf() && caps().unpair && props.canSend("unpair") },
    { id: "forget", icon: "trash", tone: "destructive", label: "tracker-settings-forget-modal-confirm", available: () => caps().forget && props.canSend() },
    { id: "factoryReset", icon: "alert-triangle", tone: "destructive", label: "settings-serial-factory_reset", warning: "devices-tracker-factory-warning", available: () => !isSlimeNrf() && caps().resets.factoryReset && props.canSend() },
  ] as const;
  type Item = typeof maintenance[number];
  const supported = computed(() => props.target ? maintenance.filter((item) => item.available()) : []);
  const pluginActions = () => props.pluginActions ?? [];
  const label = (item: Item) => t(item.label) + (item.id === "dfu-uf2" ? " UF2" : item.id === "dfu-ble" ? " BLE" : "");

  async function runPluginTrackerAction(entry: PluginTrackerMenuAction) {
    more.set(false);
    const ctx = props.pluginContext;
    if (disposed || disabled() || !ctx) return;
    pending.set(true);
    error.set(null);
    receipt.set(null);
    try {
      await executePluginMenuAction(entry, ctx, t("settings-profiles-cancel"));
    } catch (cause) {
      if (!disposed) error.set(formatActionError(cause, t));
    } finally {
      if (!disposed) pending.set(false);
    }
  }
  function maintain(item: Item) {
    more.set(false);
    if (disabled() || !item.available()) return;
    if (item.id === "resetCalibration") {
      choosingScopes.set(true);
      return;
    }
    if (item.id === "scanImu" || item.id === "meow") {
      void send(item.id);
      return;
    }
    const command: TrackerAction = item.id === "dfu-uf2" || item.id === "dfu-ble"
      ? { enterDfu: { mode: item.id === "dfu-uf2" ? "uf2" : "ble" } }
      : item.id === "sleep"
        ? "enterWomSleep"
        : item.id;
    void send(command, {
      label: item.id === "clearMagnetometerCalibration" ? t("devices-cal-clear-confirm") : label(item),
      warning: item.id === "forget" ? props.forgetWarning() : item.id === "shutdown" ? t(item.warning) : t(item.warning, { name: props.name }), available: item.available,
    });
  }
  function closeScopes() {
    selected.set([]);
    choosingScopes.set(false);
  }
  const choices = computed(() => scopes().filter((scope) => selected().includes(scope)));
  async function reset() {
    const requested = choices();
    if (!requested.length) return;
    if (await send({ resetCalibration: { scopes: requested } }, {
      label: t("devices-cal-reset-confirm"),
      warning: t("devices-cal-reset-warning", { scopes: requested.map((scope) => t(scopeLabels[scope])).join(", ") }),
      available: () => requested.every((scope) => scopes().includes(scope)),
    })) closeScopes();
  }

  function Setting(setting: { id: TcalSetting | "mag" }) {
    const lastSent = signal<boolean | null>(null);
    const testID = () => setting.id === "mag" ? "tracker-mag-auto" : `tracker-tcal-${setting.id}`;
    async function change(enabled: boolean) {
      const id = setting.id;
      if (await send(id === "mag" ? { setMagnetometerAuto: { enabled } } : { setTcal: { setting: id, enabled } })) {
        lastSent.set(enabled);
      }
    }
    return (
      <View class={controlRow}>
        <Text class="min-w-40 flex-1 text-(length:--type-sm) font-medium text-card-foreground">{t(settingLabels[setting.id])}</Text>
        <View class="flex-row gap-1">
          <Each of={[true, false]}>
            {(enabled) => (
              <Button class={`min-w-24 ${touch}`} size="sm" testID={`${testID()}-${enabled() ? "on" : "off"}`}
                label={t(enabled() ? "devices-cal-send-on" : "devices-cal-send-off")}
                accessibilityLabel={`${t(settingLabels[setting.id])} · ${t(enabled() ? "devices-cal-send-on" : "devices-cal-send-off")}`}
                variant={lastSent() === enabled() ? "primary" : "secondary"} selected={lastSent() === enabled()}
                disabled={disabled()} onPress={() => void change(enabled())} />
            )}
          </Each>
        </View>
      </View>
    );
  }

  const hasHostItems = () => quick() || supported().length > 0 || hasSettings() || hasTimeout();
  const inlinePluginOnly = () => Boolean(props.hasSlimeNrfPanel && !hasHostItems() && pluginActions().length > 0);
  const cardTitle = () =>
    !props.hasSlimeNrfPanel
      ? t("devices-tracker-controls")
      : t(hasHostItems() ? "navbar-more" : "settings-sidebar-plugins");

  return (
    <If when={hasHostItems() || pluginActions().length > 0}>
      <Card testID={props.hasSlimeNrfPanel ? "tracker-host-controls" : "tracker-device-controls"} class="gap-3">
        <View class={controlRow}>
          <CardTitle class="min-w-32 flex-1">{cardTitle()}</CardTitle>
          <If when={disabled()}><Badge class="self-center" label={t("tracker-status-busy")} /></If>
          <If when={!inlinePluginOnly() && (supported().length > 0 || pluginActions().length > 0)}>
            <Popover open={more()} align="end" onOpenChange={(event) => more.set(event.open)} popupClass="w-64 p-1"
              trigger={<IconButton testID={props.hasSlimeNrfPanel ? "tracker-host-maintenance-menu" : "tracker-maintenance-menu"} icon="more" accessibilityLabel={t("navbar-more")}
                tooltip={<Tooltip label={t("navbar-more")} />}
                hasPopup expanded={more()} disabled={disabled()} class="self-center pointer-coarse:min-h-12 pointer-coarse:min-w-12" />}>
              <Scroll class="max-h-80">
                <View>
                  <Each of={supported()} key={(item) => item.id}>
                    {(item, index) => (
                      <View class={index() > 0 && item().tone === "destructive" && supported()[index() - 1]?.tone !== "destructive"
                        ? "border-t border-border mt-1 pt-1" : undefined}>
                        <Button class={`${touch} w-full justify-start${item().tone === "destructive" ? " text-destructive hover:text-destructive" : ""}`}
                          testID={`tracker-${item().id}`} label={label(item())} disabled={disabled()}
                          variant="ghost" icon={item().icon} iconTone={item().tone} onPress={() => maintain(item())} />
                      </View>
                    )}
                  </Each>
                  <If when={pluginActions().length > 0 && props.pluginContext}>
                    <View class={supported().length > 0 ? "border-t border-border mt-1 pt-1" : undefined}>
                      <Each of={pluginActions()} key={(item) => item.id}>
                        {(item) => (
                          <View>
                            <ErrorBoundary
                              fallback={(err) => (
                                <Text class="px-2 py-1 text-(length:--type-xs) text-destructive">
                                  {t("settings-plugins-panel_error", { error: String(err) })}
                                </Text>
                              )}
                            >
                              {() => {
                                try {
                                  const entry = item();
                                  const ctx = props.pluginContext!;
                                  const text = typeof entry.label === "function" ? entry.label() : entry.label;
                                  const isDisabled = disabled() || Boolean(entry.disabled?.(ctx));
                                  const icon = entry.icon && isIconName(entry.icon) ? entry.icon : undefined;
                                  const destructive = entry.tone === "destructive" || entry.destructive === true;
                                  return (
                                    <Button
                                      class={`${touch} w-full justify-start${destructive ? " text-destructive hover:text-destructive" : ""}`}
                                      testID={entry.testID ?? `tracker-plugin-action-${entry.id}`}
                                      label={text}
                                      disabled={isDisabled}
                                      variant="ghost"
                                      icon={icon}
                                      iconTone={destructive ? "destructive" : "foreground"}
                                      onPress={() => { void runPluginTrackerAction(entry); }}
                                    />
                                  );
                                } catch (err) {
                                  return (
                                    <Text class="px-2 py-1 text-(length:--type-xs) text-destructive">
                                      {t("settings-plugins-panel_error", { error: String(err) })}
                                    </Text>
                                  );
                                }
                              }}
                            </ErrorBoundary>
                          </View>
                        )}
                      </Each>
                    </View>
                  </If>
                </View>
              </Scroll>
            </Popover>
          </If>
        </View>
        <If when={inlinePluginOnly() && props.pluginContext}>
          <View class={controlRow}>
            <Each of={pluginActions()} key={(item) => item.id}>
              {(item) => (
                <View>
                  <ErrorBoundary
                    fallback={(err) => (
                      <Text class="text-(length:--type-xs) text-destructive">
                        {t("settings-plugins-panel_error", { error: String(err) })}
                      </Text>
                    )}
                  >
                    {() => {
                      try {
                        const entry = item();
                        const ctx = props.pluginContext!;
                        const text = typeof entry.label === "function" ? entry.label() : entry.label;
                        const isDisabled = disabled() || Boolean(entry.disabled?.(ctx));
                        const icon = entry.icon && isIconName(entry.icon) ? entry.icon : undefined;
                        const destructive = entry.tone === "destructive" || entry.destructive === true;
                        return (
                          <Button
                            class={touch}
                            size="sm"
                            variant={destructive ? "destructive" : "secondary"}
                            testID={entry.testID ?? `tracker-plugin-action-${entry.id}`}
                            label={text}
                            disabled={isDisabled}
                            icon={icon}
                            onPress={() => { void runPluginTrackerAction(entry); }}
                          />
                        );
                      } catch (err) {
                        return (
                          <Text class="text-(length:--type-xs) text-destructive">
                            {t("settings-plugins-panel_error", { error: String(err) })}
                          </Text>
                        );
                      }
                    }}
                  </ErrorBoundary>
                </View>
              )}
            </Each>
          </View>
        </If>
        <If when={quick()}>
          <View class={controlRow}>
            <If when={canIdentify()}>
              <Button class={touch} icon="zap" testID="tracker-identify" label={t("devices-identify")} disabled={disabled()} onPress={() => void send("identify")} />
            </If>
            <If when={canCalibrate()}>
              <Button class={touch} icon="sliders" testID="tracker-calibrate" label={t("settings-serial-calibrate")} disabled={disabled()}
                onPress={() => props.onOpenCalibration?.(props.persistentId)} />
            </If>
            <If when={canUpdate()}>
              <Button class={touch} icon="download" testID="tracker-firmware" label={t("firmware-update-title")} disabled={disabled()}
                onPress={() => props.onOpenFirmware?.(props.persistentId)} />
            </If>
          </View>
        </If>
        <If when={choosingScopes() && scopes().length > 0}>
          <View class="gap-2 border-t border-border pt-3">
            <Text class="font-medium text-card-foreground">{t("devices-cal-reset")}</Text>
            <View class={controlRow}>
              <Each of={scopes()}>
                {(scope) => (
                  <Checkbox class={touch} testID={`tracker-reset-${scope()}`} label={t(scopeLabels[scope()])}
                    checked={selected().includes(scope())} disabled={disabled()} onChange={(event) => selected.set(event.checked
                      ? [...selected(), scope()] : selected().filter((item) => item !== scope()))} />
                )}
              </Each>
            </View>
            <View class={controlRow}>
              <Button class={touch} testID="tracker-reset-cancel" label={t("devices-cal-cancel")} disabled={disabled()} onPress={closeScopes} />
              <Button class={touch} testID="tracker-reset-confirm" label={t("devices-cal-reset-confirm")} variant="destructive"
                disabled={disabled() || !choices().length} onPress={() => void reset()} />
            </View>
          </View>
        </If>
        <If when={hasSettings()}>
          <View class="border-t border-border pt-2" testID="tracker-write-only-settings">
            <Collapsible
              open={settingsOpen()}
              onOpenChange={(event) => settingsOpen.set(event.open)}
              label={t("devices-tracker-write-only-settings")}
            >
              <View class="gap-3">
                <If when={hasTimeout()}>
                  <View class={controlRow}>
                    <Text class="text-(length:--type-sm) font-medium text-card-foreground">{t("devices-wom-minutes")}</Text>
                    <NumberInput testID="tracker-wom-minutes" class="w-40 pointer-coarse:min-h-12" accessibilityLabel={t("devices-wom-minutes")}
                      value={minutes()} min={1} max={35791} step={1} disabled={disabled()} onChange={(event) => minutes.set(event.value)} />
                    <Button class={touch} testID="tracker-wom-query" label={t("devices-wom-query")} disabled={disabled()} onPress={() => void send("queryWomTimeout")} />
                    <Button class={touch} testID="tracker-wom-set" label={t("devices-wom-set")} disabled={disabled() || !validMinutes()}
                      onPress={() => void send({ setWomTimeout: { minutes: minutes()! } })} />
                    <Button class={touch} testID="tracker-wom-reset" variant="ghost" label={t("devices-wom-reset")} disabled={disabled()}
                      onPress={() => void send("resetWomTimeout", { label: t("devices-wom-reset"), warning: t("devices-wom-reset-warning"), available: hasTimeout })} />
                  </View>
                </If>
                <If when={hasWriteOnly()}>
                  <View class={hasTimeout() ? "gap-2 border-t border-border pt-2" : "gap-2"}>
                    <CardDescription>{t("devices-cal-write-only-note")}</CardDescription>
                    <If when={magAuto()}><Setting id="mag" /></If>
                    <If when={tcalSettings()}>
                      <Setting id="compensation" />
                      <Setting id="autoSampling" />
                      <Setting id="onBoot" />
                    </If>
                  </View>
                </If>
                <If when={canTestMode()}>
                  <View class={`gap-2${hasTimeout() || hasWriteOnly() ? " border-t border-border pt-2" : ""}`}>
                  <View class="gap-0.5">
                    <Text class="text-(length:--type-sm) font-medium text-card-foreground">{t("devices-test-mode")}</Text>
                    <If when={isWirelessTarget()}>
                      <CardDescription>{t("devices-test-mode-hint")}</CardDescription>
                    </If>
                  </View>
                  <If when={isWirelessTarget()}>
                    <View class="gap-1.5">
                      <Text class="text-(length:--type-xs) text-muted-foreground">{t("devices-test-mode-tps")}</Text>
                      <View class={controlRow}>
                        <NumberInput
                          testID="tracker-test-mode-tps"
                          class="w-36 pointer-coarse:min-h-12"
                          accessibilityLabel={t("devices-test-mode-tps")}
                          value={testTps()}
                          min={0}
                          max={1000}
                          step={10}
                          disabled={disabled()}
                          onChange={(event) => testTps.set(event.value)}
                        />
                        <Each of={TEST_MODE_PRESETS}>
                          {(preset) => (
                            <Button
                              class={touch}
                              size="sm"
                              testID={`tracker-test-mode-tps-${preset()}`}
                              variant={testTps() === preset() ? "primary" : "secondary"}
                              selected={testTps() === preset()}
                              label={preset() === 0
                                ? t("devices-test-mode-tps-default")
                                : t("devices-test-mode-tps-preset", { tps: preset() })}
                              disabled={disabled()}
                              onPress={() => testTps.set(preset())}
                            />
                          )}
                        </Each>
                      </View>
                    </View>
                  </If>
                  <View class={controlRow}>
                    <Button
                      class={touch}
                      size="sm"
                      variant="primary"
                      testID="tracker-test-mode-enable"
                      label={t("devices-test-mode-enable")}
                      disabled={disabled() || !validTestTps()}
                      onPress={() => {
                        const raw = testTps() ?? 0;
                        const tps = isWirelessTarget() && raw > 0 ? raw : null;
                        void send({ setTestMode: { enabled: true, tps } });
                      }}
                    />
                    <Button
                      class={touch}
                      size="sm"
                      variant="secondary"
                      testID="tracker-test-mode-disable"
                      label={t("devices-test-mode-disable")}
                      disabled={disabled()}
                      onPress={() => void send({ setTestMode: { enabled: false, tps: null } })}
                    />
                  </View>
                </View>
              </If>
              <If when={canTdma()}>
                <View class={`${controlRow}${hasTimeout() || hasWriteOnly() || canTestMode() ? " border-t border-border pt-2" : ""}`}>
                  <Text class="min-w-40 flex-1 text-(length:--type-sm) font-medium text-card-foreground">{t("devices-tdma")}</Text>
                  <View class="flex-row gap-1">
                    <Button
                      class={`min-w-24 ${touch}`}
                      size="sm"
                      testID="tracker-tdma-on"
                      label={t("devices-cal-send-on")}
                      accessibilityLabel={`${t("devices-tdma")} · ${t("devices-cal-send-on")}`}
                      variant={tdmaLastSent() === true ? "primary" : "secondary"}
                      selected={tdmaLastSent() === true}
                      disabled={disabled()}
                      onPress={() => {
                        void send({ setTdma: { enabled: true } }).then((ok) => {
                          if (ok) tdmaLastSent.set(true);
                        });
                      }}
                    />
                    <Button
                      class={`min-w-24 ${touch}`}
                      size="sm"
                      testID="tracker-tdma-off"
                      label={t("devices-cal-send-off")}
                      accessibilityLabel={`${t("devices-tdma")} · ${t("devices-cal-send-off")}`}
                      variant={tdmaLastSent() === false ? "primary" : "secondary"}
                      selected={tdmaLastSent() === false}
                      disabled={disabled()}
                      onPress={() => {
                        void send({ setTdma: { enabled: false } }, {
                          label: t("devices-cal-send-off"),
                          warning: t("devices-tdma-off-warning"),
                          available: canTdma,
                        }).then((ok) => {
                          if (ok) tdmaLastSent.set(false);
                        });
                      }}
                    />
                  </View>
                </View>
              </If>
              </View>
            </Collapsible>
          </View>
        </If>
        <If when={error()}>{(message) => <Text class="text-destructive">{message()}</Text>}</If>
        <If when={receipt()}>{(key) => <CardDescription>{t(key())}</CardDescription>}</If>
      </Card>
    </If>
  );
}
