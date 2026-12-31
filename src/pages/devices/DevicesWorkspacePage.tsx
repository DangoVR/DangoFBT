import { cleanup, computed, effect, ErrorBoundary, Scroll, signal, Text, View, type JSX } from "nsh";
import { getPlatformCapabilities, isSettingsRouteSupported } from "../../lib/platformCapabilities";
import { devicesWorkspacePluginTabs, isPluginTabVisible, type PluginDevicesWorkspaceTab } from "../../lib/plugins";
import { Badge, Button, Card, Icon, Tabs, type TabOption } from "../../ui";
import { DevicesOverviewTab, type DevicesOverviewTabProps } from "./DevicesOverviewTab";
import { formatActionError } from "./deviceHelpers";
import { isCalibrationObserving } from "./SensorCalibrationGuides";
import { rememberCalibrationPoses, type CalibrationWorkspaceState } from "./workspaceState";

export type BuiltinDevicesWorkspaceTab = "overview" | "calibration" | "firmware" | "dev-tools";
export type DevicesWorkspaceTab = BuiltinDevicesWorkspaceTab | (string & {});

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
  const visiblePluginTabs = computed(() =>
    devicesWorkspacePluginTabs().filter((tab) =>
      isPluginTabVisible(tab, { showDevTools: showDevTools() }),
    ),
  );
  const pluginTabByValue = computed(() => {
    const map = new Map<string, PluginDevicesWorkspaceTab>();
    for (const tab of visiblePluginTabs()) {
      if (!map.has(tab.value)) map.set(tab.value, tab);
    }
    return map;
  });
  const activeTab = (): DevicesWorkspaceTab => {
    const current = props.activeTab;
    if (current === "overview" || current === "firmware") return current;
    if (current === "calibration") {
      return pluginTabByValue().has("calibration") || props.renderCalibration ? current : "overview";
    }
    if (current === "dev-tools") {
      return showDevTools() && (pluginTabByValue().has("dev-tools") || props.renderDevTools) ? current : "overview";
    }
    return pluginTabByValue().has(current) ? current : "overview";
  };
  const activePluginTab = computed<PluginDevicesWorkspaceTab | null>(() => {
    const current = activeTab();
    if (current === "overview" || current === "firmware") return null;
    return pluginTabByValue().get(current) ?? null;
  });
  effect(() => {
    const requested = props.activeTab;
    const resolved = activeTab();
    if (requested === resolved) return;
    let cancelled = false;
    cleanup(() => { cancelled = true; });
    void Promise.resolve().then(() => {
      if (!cancelled && props.activeTab === requested && activeTab() === resolved) {
        props.onTabChange(resolved);
      }
    });
  });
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
    if (activeTab() === "calibration" && !activePluginTab()) return;
    const id = observingId();
    if (id === undefined) return;
    pollInBackground(500, async () => {
      const result = await props.controller.pollCalibration(id);
      if (props.calibrationState && result === props.controller.activeCalibration()) {
        rememberCalibrationPoses(props.calibrationState, result);
      }
    });
  });
  function buildPluginTabOption(pluginTab: PluginDevicesWorkspaceTab): TabOption<DevicesWorkspaceTab> {
    let rawLabel = pluginTab.id;
    try {
      rawLabel = typeof pluginTab.label === "function" ? pluginTab.label() : pluginTab.label;
    } catch {
      rawLabel = pluginTab.id;
    }
    let badgeActive = false;
    if (pluginTab.badgeActive) {
      try {
        badgeActive = pluginTab.badgeActive();
      } catch {
        badgeActive = false;
      }
    }
    return {
      value: pluginTab.value,
      label: badgeActive ? props.t("devices-tab-active", { label: rawLabel }) : rawLabel,
      testID: pluginTab.testID ?? `devices-tab-plugin-${pluginTab.value}`,
    };
  }
  const options = () => {
    const calLabel = props.t("devices-tab-calibration");
    const fwLabel = props.t("devices-tab-firmware");
    const byValue = pluginTabByValue();
    const pluginCal = byValue.get("calibration");
    const pluginDevTools = showDevTools() ? byValue.get("dev-tools") : undefined;
    const tabs: TabOption<DevicesWorkspaceTab>[] = [
      { value: "overview", label: props.t("devices-tab-overview"), testID: "devices-tab-overview" },
    ];
    if (pluginCal) {
      tabs.push(buildPluginTabOption(pluginCal));
    } else if (props.renderCalibration) {
      tabs.push({
        value: "calibration",
        label: observingId() !== undefined ? props.t("devices-tab-active", { label: calLabel }) : calLabel,
        testID: "devices-tab-calibration",
      });
    }
    tabs.push({
      value: "firmware",
      label: firmwareActive() ? props.t("devices-tab-active", { label: fwLabel }) : fwLabel,
      testID: "devices-tab-firmware",
    });
    if (pluginDevTools) {
      tabs.push(buildPluginTabOption(pluginDevTools));
    } else if (showDevTools() && props.renderDevTools) {
      tabs.push({ value: "dev-tools", label: props.t("devices-tab-dev-tools"), testID: "devices-tab-dev-tools" });
    }
    const usedValues = new Set<string>(tabs.map((tab) => tab.value));
    for (const pluginTab of visiblePluginTabs()) {
      if (usedValues.has(pluginTab.value)) continue;
      usedValues.add(pluginTab.value);
      tabs.push(buildPluginTabOption(pluginTab));
    }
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
      <If when={activeTab() === "calibration" && !activePluginTab() ? props.renderCalibration : undefined}>{(render) => render()()}</If>
      <If when={activeTab() === "firmware" ? props.renderFirmware : undefined}>{(render) => render()()}</If>
      <If when={activeTab() === "dev-tools" && !activePluginTab() ? props.renderDevTools : undefined}>{(render) => render()()}</If>
      <If when={activePluginTab()}>
        {(tab) => (
          <Each of={[tab()]}>
            {(entry) => (
              <ErrorBoundary
                fallback={(error, reset) => (
                  <View class="w-full max-w-6xl self-center p-4" testID={`devices-plugin-tab-error-${entry().value}`}>
                    <Card class="gap-2">
                      <Text class="text-(length:--type-xs) text-destructive">
                        {props.t("settings-plugins-panel_error", { error: String(error) })}
                      </Text>
                      <Button
                        size="sm"
                        variant="secondary"
                        class="self-start"
                        label={props.t("settings-plugins-panel_retry")}
                        onPress={reset}
                      />
                    </Card>
                  </View>
                )}
              >
                {() => entry().render()}
              </ErrorBoundary>
            )}
          </Each>
        )}
      </If>
    </View>
  );
}
