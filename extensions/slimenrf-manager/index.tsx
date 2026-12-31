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
import type { DangoFbtPluginApi, PluginDongleContext, PluginI18nCatalog } from "./host";
import manifest from "./nsh.json";
import { ChannelPanel, type ChannelPanelProps } from "./rf/ChannelPanel";
import { RssiScanChart, type RssiScanChartProps } from "./rf/RssiScanChart";

export const PLUGIN_ID = manifest.id;

const I18N_CATALOG: PluginI18nCatalog = {
  en: {
    "slimenrf.capabilities.action": "Inspect SlimeNRF capabilities",
    "slimenrf.capabilities.title": "SlimeNRF capabilities · { $target }",
    "slimenrf.capabilities.empty": "No SlimeNRF extension capabilities reported.",
    "slimenrf.capabilities.close": "Close",
  },
  "zh-Hans": {
    "slimenrf.capabilities.action": "查看 SlimeNRF 能力",
    "slimenrf.capabilities.title": "SlimeNRF 能力 · { $target }",
    "slimenrf.capabilities.empty": "未报告 SlimeNRF 扩展能力。",
    "slimenrf.capabilities.close": "关闭",
  },
};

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

  const disposers: (() => void)[] = [
    host.i18n.registerCatalog(PLUGIN_ID, I18N_CATALOG),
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
    registerSlimeNrfCommands(host, PLUGIN_ID),
  ];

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
  exportThermalDumpSvg,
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
  registerSlimeNrfCommands,
  rememberCalibrationPoses,
  renderThermalAxisPreviewSvg,
  renderThermalDumpSvg,
  RssiScanChart,
  runningStep,
  sameTarget,
  SensorCalibrationGuides,
  SLIMENRF_NAMESPACE,
  SlimeNrfCalibrationTab,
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
  type PluginTranslate,
  type RssiScanChartProps,
  type SensorCalibrationGuidesProps,
  type SlimeNrfCalibrationTabProps,
  type SlimeNrfReceiverCustomCommand,
  type SlimeNrfTrackerCustomCommand,
  type ThermalAxisSnapshot,
  type ThermalAxisStatistics,
  type ThermalCurveChartProps,
  type ThermalDump,
  type ThermalDumpAnalysisSnapshot,
  type ThermalDumpPoint,
};
