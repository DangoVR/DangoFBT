import { cleanup, computed, effect, ErrorBoundary, Scroll, signal, Text, View, type JSX } from "nsh";
import { getPlatformCapabilities, isSettingsRouteSupported } from "../../lib/platformCapabilities";
import {
  devicesWorkspacePluginTabs,
  hostExtensionsReady,
  isPluginTabVisible,
  SLIMENRF_EXTENSION_ID,
  type PluginDevicesWorkspaceTab,
} from "../../lib/plugins";
import type { CalibrationSessionSnapshot } from "../../store/deviceManagement";
import { Badge, Button, Card, Icon, IconButton, Popover, Tabs, Tooltip, type TabOption } from "../../ui";
import { DevicesOverviewTab, type DevicesOverviewTabProps } from "./DevicesOverviewTab";
import { formatActionError } from "./deviceHelpers";
import { isCalibrationObserving } from "./calibrationHelpers";
import type { DevicesReturnContext } from "./workspaceState";

export type BuiltinDevicesWorkspaceTab = "overview" | "firmware";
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
  returnContext?: DevicesReturnContext | null;
  onReturnToDetail?: (ctx: DevicesReturnContext) => void;
  onDismissReturnContext?: () => void;
  onOpenConsole?: () => void;
  onCalibrationPoseSnapshot?: (session: CalibrationSessionSnapshot) => void;
  renderFirmware?: () => JSX.Element;
}

function PluginTabErrorFallback(props: {
  tab: PluginDevicesWorkspaceTab;
  error: unknown;
  onReset: () => void;
  onErroredChange: (tab: PluginDevicesWorkspaceTab, errored: boolean) => void;
  t: DevicesOverviewTabProps["t"];
}) {
  const failedTab = props.tab;
  if (failedTab.value === "calibration") {
    props.onErroredChange(failedTab, true);
    cleanup(() => props.onErroredChange(failedTab, false));
  }
  return (
    <View class="w-full max-w-6xl self-center p-4" testID={`devices-plugin-tab-error-${failedTab.value}`}>
      <Card class="gap-2">
        <Text class="text-(length:--type-xs) text-destructive">
          {props.t("settings-plugins-panel_error", { error: String(props.error) })}
        </Text>
        <Button
          size="sm"
          variant="secondary"
          class="self-start"
          label={props.t("settings-plugins-panel_retry")}
          onPress={() => {
            if (failedTab.value === "calibration") {
              props.onErroredChange(failedTab, false);
            }
            props.onReset();
          }}
        />
      </Card>
    </View>
  );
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
      if (!map.has(tab.value)) {
        map.set(tab.value, tab);
      }
    }
    return map;
  });
  const activeTab = (): DevicesWorkspaceTab => {
    const current = props.activeTab;
    if (current === "overview" || current === "firmware") return current;
    if (current === "dev-tools" && !showDevTools()) return "overview";
    return pluginTabByValue().has(current) ? current : "overview";
  };
  const activePluginTab = computed<PluginDevicesWorkspaceTab | null>(() => {
    const current = activeTab();
    if (current === "overview" || current === "firmware") return null;
    return pluginTabByValue().get(current) ?? null;
  });
  const erroredPluginTab = signal<PluginDevicesWorkspaceTab | null>(null);
  const calibrationPluginErrored = computed(() => {
    const current = activePluginTab();
    return current !== null && current.value === "calibration" && erroredPluginTab() === current;
  });
  const setTabErrored = (failedTab: PluginDevicesWorkspaceTab, errored: boolean) => {
    if (errored) {
      erroredPluginTab.set(failedTab);
    } else if (erroredPluginTab() === failedTab) {
      erroredPluginTab.set(null);
    }
  };
  effect(() => {
    if (!hostExtensionsReady()) return;
    const requested = props.activeTab;
    const resolved = activeTab();
    if (requested === resolved) return;
    let cancelled = false;
    cleanup(() => { cancelled = true; });
    void Promise.resolve().then(() => {
      if (!cancelled && hostExtensionsReady() && props.activeTab === requested && activeTab() === resolved) {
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
    // SlimeNRF's own calibration tab polls at 350ms while mounted; avoid double-polling while
    // still keeping background polling alive off-tab, on render failure, and for third-party calibration overrides.
    const isSlimeNrfCalibrationTab = activePluginTab()?.pluginId === SLIMENRF_EXTENSION_ID;
    if (activeTab() === "calibration" && !calibrationPluginErrored() && isSlimeNrfCalibrationTab) return;
    const id = observingId();
    if (id === undefined) return;
    pollInBackground(500, async () => {
      const result = await props.controller.pollCalibration(id);
      if (result === props.controller.activeCalibration()) {
        props.onCalibrationPoseSnapshot?.(result);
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
    const fwLabel = props.t("devices-tab-firmware");
    const byValue = pluginTabByValue();
    const pluginCal = byValue.get("calibration");
    const pluginDevTools = showDevTools() ? byValue.get("dev-tools") : undefined;
    const tabs: TabOption<DevicesWorkspaceTab>[] = [
      { value: "overview", label: props.t("devices-tab-overview"), testID: "devices-tab-overview" },
    ];
    if (pluginCal) {
      tabs.push(buildPluginTabOption(pluginCal));
    }
    tabs.push({
      value: "firmware",
      label: firmwareActive() ? props.t("devices-tab-active", { label: fwLabel }) : fwLabel,
      testID: "devices-tab-firmware",
    });
    if (pluginDevTools) {
      tabs.push(buildPluginTabOption(pluginDevTools));
    }
    const usedValues = new Set<string>(tabs.map((tab) => tab.value));
    for (const pluginTab of visiblePluginTabs()) {
      if (usedValues.has(pluginTab.value)) continue;
      usedValues.add(pluginTab.value);
      tabs.push(buildPluginTabOption(byValue.get(pluginTab.value) ?? pluginTab));
    }
    return tabs;
  };
  const showOverviewActions = () => {
    if (activeTab() !== "overview") return false;
    const snapshot = props.controller.snapshot();
    return !(snapshot && !snapshot.receivers.length && !snapshot.trackers.length && !snapshot.untrackedDevices.length);
  };
  const showRemoteAction = () =>
    showOverviewActions() && isSettingsRouteSupported("/settings/remote-receivers", platform);
  const showConsoleAction = () =>
    platform.desktopSerialAndFlash && !!props.onOpenConsole && (activeTab() === "overview" || activeTab() === "dev-tools");
  const showMoreTools = () => showRemoteAction() || showConsoleAction();
  const moreToolsOpen = signal(false);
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
              <Text role="header" testID="devices-title" class="text-(length:--type-xl) font-semibold">{props.t("devices-title")}</Text>
              <Badge testID="devices-beta-badge" class="self-center" status="warning" label={props.t("devices-beta-badge")} />
            </View>
            <View class="min-w-0 max-w-full flex-row flex-wrap items-center gap-2">
              <If when={showOverviewActions()}>
                <Button size="sm" class="pointer-coarse:min-h-12" icon="refresh-cw" testID="devices-refresh"
                  label={props.t("devices-refresh")} busy={refreshing()} onPress={refresh} />
                <Button size="sm" class="pointer-coarse:min-h-12" icon="wifi" testID="devices-wifi-connect"
                  label={props.t("devices-wifi-connect")} onPress={() => props.onOpenWifiConnect()} />
              </If>
              <If when={showMoreTools()}>
                <Popover
                  open={moreToolsOpen()}
                  align="end"
                  onOpenChange={(event) => moreToolsOpen.set(event.open)}
                  popupClass="w-56 gap-0 p-1"
                  trigger={
                    <Button
                      size="sm"
                      variant="ghost"
                      class="pointer-coarse:min-h-12"
                      icon="more"
                      hasPopup
                      expanded={moreToolsOpen()}
                      testID="devices-more-tools"
                      label={props.t("devices-more-tools")}
                    />
                  }
                >
                  <If when={showRemoteAction()}>
                    <Button
                      size="sm"
                      variant="ghost"
                      class="w-full justify-start pointer-coarse:min-h-12"
                      icon="router"
                      testID="devices-remote"
                      label={props.t("devices-remote")}
                      onPress={() => {
                        moreToolsOpen.set(false);
                        props.onOpenRemoteReceivers();
                      }}
                    />
                  </If>
                  <If when={showConsoleAction()}>
                    <Button
                      size="sm"
                      variant="ghost"
                      class="w-full justify-start pointer-coarse:min-h-12"
                      icon="usb"
                      testID="devices-console"
                      label={props.t("devices-console")}
                      onPress={() => {
                        moreToolsOpen.set(false);
                        props.onOpenConsole?.();
                      }}
                    />
                  </If>
                </Popover>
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
      <If when={props.returnContext}>
        {(ctx) => (
          <View testID="devices-return-bar" class="w-full shrink-0 border-b border-border bg-secondary/40">
            <View class="w-full max-w-6xl self-center flex-row items-center justify-between gap-2 px-4 py-1.5">
              <Button
                testID="devices-return-detail"
                size="sm"
                variant="ghost"
                icon="arrow-left"
                class="min-w-0 shrink justify-start pointer-coarse:min-h-12"
                label={props.t("devices-return-to-detail", { name: ctx().label })}
                onPress={() => props.onReturnToDetail?.(ctx())}
              />
              <If when={props.onDismissReturnContext}>
                <IconButton
                  testID="devices-return-dismiss"
                  size="sm"
                  icon="close"
                  class="pointer-coarse:min-h-12 pointer-coarse:min-w-12"
                  accessibilityLabel={props.t("devices-dismiss")}
                  tooltip={<Tooltip label={props.t("devices-dismiss")} />}
                  onPress={() => props.onDismissReturnContext?.()}
                />
              </If>
            </View>
          </View>
        )}
      </If>
      <If when={activeTab() === "overview"}>
        <DevicesOverviewTab {...props} />
      </If>
      <If when={activeTab() === "firmware" ? props.renderFirmware : undefined}>{(render) => render()()}</If>
      <If when={activePluginTab()}>
        {(tab) => (
          <Each of={[tab()]}>
            {(entry) => (
              <ErrorBoundary
                fallback={(error, reset) => (
                  <PluginTabErrorFallback
                    tab={entry()}
                    error={error}
                    onReset={reset}
                    onErroredChange={setTabErrored}
                    t={props.t}
                  />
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
