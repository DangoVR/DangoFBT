import { computed, untracked } from "nsh";
import {
  CalibrationNotice,
  CalibrationProgress,
  SensorCalibrationGuides,
  type SensorCalibrationGuidesProps,
} from "./calibration/SensorCalibrationGuides";
import {
  SlimeNrfCalibrationTab,
  type SlimeNrfCalibrationTabProps,
} from "./calibration/SlimeNrfCalibrationTab";
import {
  analyzeThermalDump,
  exportThermalDumpSvg,
  formatAxisBounds,
  parseThermalDumpText,
  renderThermalAxisPreviewSvg,
  renderThermalDumpSvg,
  ThermalCurveChart,
  type ThermalAxisSnapshot,
  type ThermalAxisStatistics,
  type ThermalCurveChartProps,
  type ThermalDump,
  type ThermalDumpAnalysisSnapshot,
  type ThermalDumpPoint,
} from "./calibration/ThermalCurveChart";
import {
  completedPoses,
  createCalibrationWorkspaceState,
  rememberCalibrationPoses,
  runningStep,
  type CalibrationBatchDevice,
  type CalibrationBatchResult,
  type CalibrationBatchRow,
  type CalibrationGuideSection,
  type CalibrationWorkspaceState,
} from "./calibration/workspaceState";
import {
  invokeSlimeNrfAllTestMode,
  invokeSlimeNrfMeow,
  invokeSlimeNrfTcal,
  invokeSlimeNrfTdma,
  invokeSlimeNrfTestMode,
  querySlimeNrfReceiverCapabilities,
  querySlimeNrfTrackerCapabilities,
  registerSlimeNrfCommands,
  supportsSlimeNrfReceiverCommand,
  supportsSlimeNrfTrackerCommand,
  type SlimeNrfReceiverCustomCommand,
  type SlimeNrfTrackerCustomCommand,
} from "./commands/batchActions";
import {
  ReceiverBatchCommandsDialog,
  type ReceiverBatchCommandsDialogProps,
} from "./commands/ReceiverBatchCommandsDialog";
import { registerSlimeNrfRemoteControlPanels } from "./commands/registerRemoteControls";
import {
  SlimeNrfReceiverControls,
  type SlimeNrfReceiverControlsProps,
} from "./commands/SlimeNrfReceiverControls";
import {
  SlimeNrfTrackerControls,
  type SlimeNrfTrackerControlsProps,
} from "./commands/SlimeNrfTrackerControls";
import {
  FirmwareReviewDialog,
  type FirmwareReviewDialogProps,
} from "./firmware/FirmwareReviewDialog";
import { registerSlimeNrfWirelessFirmwarePanel } from "./firmware/registerFirmware";
import {
  createSlimeNrfFirmwareWorkspaceState,
  SlimeNrfWirelessOtaPanel,
  type SlimeNrfFirmwareWorkspaceState,
  type SlimeNrfWirelessOtaPanelProps,
} from "./firmware/SlimeNrfWirelessOtaPanel";
import {
  calibrationStageActive,
  calibrationStageStatus,
  capabilityAvailabilityReasonKey,
  findManagedReceiver,
  formatActionError,
  hasChannelFeature,
  isCalibrationObserving,
  isCalibrationTerminal,
  isSlimeNrfFamily,
  sameTarget,
  SLIMENRF_NAMESPACE,
  trackerGlowMotion,
  trackerGlowStyle,
  type CalibrationFeedback,
  type PluginTranslate,
} from "./helpers";
import type { DangoFbtPluginApi, PluginDongleContext } from "./host";
import {
  SLIMENRF_I18N_CATALOG,
  SLIMENRF_META_DESCRIPTION,
  SLIMENRF_META_NAME,
} from "./i18n";
import manifest from "./nsh.json";
import { ChannelPanel, type ChannelPanelProps } from "./rf/ChannelPanel";
import { RssiScanChart, type RssiScanChartProps } from "./rf/RssiScanChart";

export const PLUGIN_ID = manifest.id;

function isSupportedApi(version: string): boolean {
  const [major = 0, minor = 0] = version.split(".").map((part) => Number.parseInt(part, 10));
  return major === 2 && minor >= 0;
}

function LiveChannelPanel(props: {
  host: DangoFbtPluginApi;
  dongleId: string;
  pluginId: string;
}) {
  const receiver = computed(() => findManagedReceiver(props.host.devices.snapshot(), props.dongleId));
  return (
    <If when={receiver()}>
      {(rx) => (
        <ChannelPanel
          receiver={rx()}
          devices={props.host.devices}
          ui={props.host.ui}
          t={props.host.i18n.t}
          pluginId={props.pluginId}
        />
      )}
    </If>
  );
}

export default function activate(host: DangoFbtPluginApi): () => void {
  if (!isSupportedApi(host.apiVersion)) {
    throw new Error(`${PLUGIN_ID}: requires DangoFBT plugin API >= 2.0 (got ${host.apiVersion})`);
  }

  const calibrationState = createCalibrationWorkspaceState();

  const disposers: (() => void)[] = [];
  const disposeMetadata = host.registerPluginMetadata?.({
    pluginId: PLUGIN_ID,
    name: SLIMENRF_META_NAME,
    description: SLIMENRF_META_DESCRIPTION,
  });
  if (disposeMetadata) disposers.push(disposeMetadata);
  disposers.push(
    host.i18n.registerCatalog(PLUGIN_ID, SLIMENRF_I18N_CATALOG),
    host.registerDonglePanel({
      id: `${PLUGIN_ID}.channel`,
      pluginId: PLUGIN_ID,
      title: () => host.i18n.t("devices-channel-manage"),
      selfTitled: true,
      order: 20,
      placement: "both",
      overviewToggle: {
        label: () => host.i18n.t("devices-channel-manage"),
        icon: "radio",
        testID: (dongle: PluginDongleContext) => `devices-channel-${dongle.id}`,
      },
      matches: (dongle: PluginDongleContext) => {
        if (!dongle.connected) return false;
        if (dongle.capabilities?.channelControl || dongle.capabilities?.rssiScan) return true;
        const rx = findManagedReceiver(host.devices.snapshot(), dongle.id);
        return Boolean(rx && hasChannelFeature(rx.capabilities));
      },
      render: (dongle: PluginDongleContext) => (
        <LiveChannelPanel host={host} dongleId={dongle.id} pluginId={PLUGIN_ID} />
      ),
    }),
    host.registerDevicesWorkspaceTab({
      id: `${PLUGIN_ID}.calibration`,
      pluginId: PLUGIN_ID,
      value: "calibration",
      order: 10,
      testID: "devices-tab-calibration",
      label: () => host.i18n.t("devices-tab-calibration"),
      badgeActive: () => {
        const active = host.devices.calibration.active();
        if (active) {
          untracked(() => rememberCalibrationPoses(calibrationState, active));
        }
        return Boolean(active && isCalibrationObserving(active));
      },
      render: () => (
        <SlimeNrfCalibrationTab
          host={host}
          workspaceState={calibrationState}
          pluginId={PLUGIN_ID}
          isBusy={() => host.devices.busy()}
        />
      ),
    }),
    registerSlimeNrfRemoteControlPanels(host, PLUGIN_ID),
    registerSlimeNrfWirelessFirmwarePanel(host, PLUGIN_ID),
    registerSlimeNrfCommands(host, PLUGIN_ID),
  );

  return () => {
    for (const dispose of disposers) {
      dispose();
    }
  };
}

export {
  analyzeThermalDump,
  CalibrationNotice,
  CalibrationProgress,
  calibrationStageActive,
  calibrationStageStatus,
  capabilityAvailabilityReasonKey,
  ChannelPanel,
  completedPoses,
  createCalibrationWorkspaceState,
  createSlimeNrfFirmwareWorkspaceState,
  exportThermalDumpSvg,
  FirmwareReviewDialog,
  formatActionError,
  formatAxisBounds,
  invokeSlimeNrfAllTestMode,
  invokeSlimeNrfMeow,
  invokeSlimeNrfTcal,
  invokeSlimeNrfTdma,
  invokeSlimeNrfTestMode,
  isCalibrationObserving,
  isCalibrationTerminal,
  isSlimeNrfFamily,
  parseThermalDumpText,
  querySlimeNrfReceiverCapabilities,
  querySlimeNrfTrackerCapabilities,
  ReceiverBatchCommandsDialog,
  registerSlimeNrfCommands,
  registerSlimeNrfRemoteControlPanels,
  registerSlimeNrfWirelessFirmwarePanel,
  rememberCalibrationPoses,
  renderThermalAxisPreviewSvg,
  renderThermalDumpSvg,
  RssiScanChart,
  runningStep,
  sameTarget,
  SensorCalibrationGuides,
  SLIMENRF_I18N_CATALOG,
  SLIMENRF_META_DESCRIPTION,
  SLIMENRF_META_NAME,
  SLIMENRF_NAMESPACE,
  SlimeNrfCalibrationTab,
  SlimeNrfReceiverControls,
  SlimeNrfTrackerControls,
  SlimeNrfWirelessOtaPanel,
  supportsSlimeNrfReceiverCommand,
  supportsSlimeNrfTrackerCommand,
  ThermalCurveChart,
  trackerGlowMotion,
  trackerGlowStyle,
  type CalibrationBatchDevice,
  type CalibrationBatchResult,
  type CalibrationBatchRow,
  type CalibrationFeedback,
  type CalibrationGuideSection,
  type CalibrationWorkspaceState,
  type ChannelPanelProps,
  type FirmwareReviewDialogProps,
  type PluginTranslate,
  type ReceiverBatchCommandsDialogProps,
  type RssiScanChartProps,
  type SensorCalibrationGuidesProps,
  type SlimeNrfCalibrationTabProps,
  type SlimeNrfFirmwareWorkspaceState,
  type SlimeNrfReceiverControlsProps,
  type SlimeNrfReceiverCustomCommand,
  type SlimeNrfTrackerControlsProps,
  type SlimeNrfTrackerCustomCommand,
  type SlimeNrfWirelessOtaPanelProps,
  type ThermalAxisSnapshot,
  type ThermalAxisStatistics,
  type ThermalCurveChartProps,
  type ThermalDump,
  type ThermalDumpAnalysisSnapshot,
  type ThermalDumpPoint,
};
