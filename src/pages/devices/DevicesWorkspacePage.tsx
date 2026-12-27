import { cleanup, computed, effect, Scroll, signal, Text, View, type JSX } from "nsh";
import { getPlatformCapabilities, isSettingsRouteSupported } from "../../lib/platformCapabilities";
import { Badge, Button, Icon, Tabs, type TabOption } from "../../ui";
import { DevicesOverviewTab, type DevicesOverviewTabProps } from "./DevicesOverviewTab";
import { formatActionError } from "./deviceHelpers";
import { isCalibrationObserving } from "./SensorCalibrationGuides";
import { rememberCalibrationPoses, type CalibrationWorkspaceState } from "./workspaceState";

export type DevicesWorkspaceTab = "overview" | "calibration" | "firmware" | "dev-tools";

function pollInBackground(interval: number, refresh: () => Promise<unknown>) {
  let pending = false;
  const timer = setInterval(() => {
    if (pending) return;
    pending = true;
    void refresh().catch(() => undefined).finally(() => { pending = false; });
  }, interval);
  cleanup(() => clearInterval(timer));
}

export interface DevicesWorkspacePageProps extends DevicesOverviewTabProps {
  activeTab: DevicesWorkspaceTab;
  onTabChange: (tab: DevicesWorkspaceTab) => void;
  developerMode: boolean;
  onOpenConsole?: () => void;
  calibrationState?: CalibrationWorkspaceState;
  renderCalibration?: () => JSX.Element;
  renderFirmware?: () => JSX.Element;
  renderDevTools?: () => JSX.Element;
}

export function DevicesWorkspacePage(props: DevicesWorkspacePageProps) {
  const platform = getPlatformCapabilities();
  const showDevTools = () => props.developerMode && platform.developerRawTools;
  const activeTab = () => props.activeTab === "dev-tools" && !showDevTools() ? "overview" : props.activeTab;
  const observingId = computed(() => {
    const session = props.controller.activeCalibration();
    return session && isCalibrationObserving(session) ? session.sessionId : undefined;
  });
  const firmwareActive = () => props.controller.hasActiveFirmwareJobs();
  effect(() => {
    if (activeTab() !== "firmware" && (firmwareActive() || props.controller.firmwareJobsStale())) {
      pollInBackground(1000, () => props.controller.refreshFirmwareJobs());
    }
  });
  effect(() => {
    if (activeTab() === "calibration") return;
    const id = observingId();
    if (id === undefined) return;
    pollInBackground(500, async () => {
      const result = await props.controller.pollCalibration(id);
      if (props.calibrationState && result === props.controller.activeCalibration()) {
        rememberCalibrationPoses(props.calibrationState, result);
      }
    });
  });
  const options = () => {
    const calLabel = props.t("devices-tab-calibration");
    const fwLabel = props.t("devices-tab-firmware");
    const tabs: TabOption<DevicesWorkspaceTab>[] = [
      { value: "overview", label: props.t("devices-tab-overview"), testID: "devices-tab-overview" },
      {
        value: "calibration",
        label: observingId() !== undefined ? props.t("devices-tab-active", { label: calLabel }) : calLabel,
        testID: "devices-tab-calibration",
      },
      {
        value: "firmware",
        label: firmwareActive() ? props.t("devices-tab-active", { label: fwLabel }) : fwLabel,
        testID: "devices-tab-firmware",
      },
    ];
    if (showDevTools()) tabs.push({ value: "dev-tools", label: props.t("devices-tab-dev-tools"), testID: "devices-tab-dev-tools" });
    return tabs;
  };
  const showOverviewActions = () => {
    if (activeTab() !== "overview") return false;
    const snapshot = props.controller.snapshot();
    return !(snapshot && !snapshot.receivers.length && !snapshot.trackers.length && !snapshot.untrackedDevices.length);
  };
  const showConsoleAction = () =>
    platform.desktopSerialAndFlash && !!props.onOpenConsole && (activeTab() === "overview" || activeTab() === "dev-tools");
  const refreshing = signal(false);
  const refresh = () => {
    refreshing.set(true);
    void props.controller.inspect().catch(() => undefined).finally(() => refreshing.set(false));
  };
  if (!props.controller.snapshot()) refresh();

  return (
    <View class="min-h-0 flex-1 bg-background text-foreground" testID="devices-workspace">
      <View class="w-full shrink-0 border-b border-border">
        <View class="w-full max-w-6xl self-center gap-3 px-4 py-3">
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <View class="flex-row flex-wrap items-center gap-2">
              <Text role="header" class="text-(length:--type-xl) font-semibold">{props.t("devices-title")}</Text>
              <Badge testID="devices-beta-badge" status="warning" label={props.t("devices-beta-badge")} />
            </View>
            <View class="min-w-0 max-w-full flex-row flex-wrap items-center gap-2">
              <If when={showOverviewActions()}>
                <Button size="sm" class="pointer-coarse:min-h-12" icon="refresh-cw" testID="devices-refresh"
                  label={props.t("devices-refresh")} busy={refreshing()} onPress={refresh} />
                <Button size="sm" class="pointer-coarse:min-h-12" icon="wifi" testID="devices-wifi-connect"
                  label={props.t("devices-wifi-connect")} onPress={() => props.onOpenWifiConnect()} />
                <If when={isSettingsRouteSupported("/settings/remote-receivers", platform)}>
                  <Button size="sm" class="pointer-coarse:min-h-12" icon="router" testID="devices-remote"
                    label={props.t("devices-remote")} onPress={() => props.onOpenRemoteReceivers()} />
                </If>
              </If>
              <If when={showConsoleAction()}>
                <Button class="pointer-coarse:min-h-12" variant="ghost" size="sm" icon="usb" testID="devices-console"
                  label={props.t("devices-console")} onPress={() => props.onOpenConsole?.()} />
              </If>
            </View>
          </View>
          <Scroll horizontal class="min-w-0 max-w-full shrink-0" contentClass="items-center">
            <Tabs<DevicesWorkspaceTab> size={platform.isMobile ? "lg" : "md"} options={options()} value={activeTab()}
              onChange={(event) => props.onTabChange(event.value)} />
          </Scroll>
          <If when={props.controller.error()}>
            {(error) => (
              <View class="flex-row items-center gap-2" testID="devices-error">
                <Icon name="alert-circle" tone="destructive" />
                <Text role="alert" class="min-w-0 flex-1 text-(length:--type-sm) text-destructive">{formatActionError(error(), props.t)}</Text>
                <If when={activeTab() !== "overview"}>
                  <Button size="sm" class="pointer-coarse:min-h-12" icon="refresh-cw" testID="devices-refresh"
                    label={props.t("devices-refresh")} busy={refreshing()} onPress={refresh} />
                </If>
              </View>
            )}
          </If>
        </View>
      </View>
      <If when={activeTab() === "overview"}>
        <DevicesOverviewTab {...props} />
      </If>
      <If when={activeTab() === "calibration" ? props.renderCalibration : undefined}>{(render) => render()()}</If>
      <If when={activeTab() === "firmware" ? props.renderFirmware : undefined}>{(render) => render()()}</If>
      <If when={activeTab() === "dev-tools" ? props.renderDevTools : undefined}>{(render) => render()()}</If>
    </View>
  );
}
