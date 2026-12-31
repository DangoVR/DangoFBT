import type { DangoFbtPluginApi, PluginDevToolsController, PluginFluentArgs } from "./host";
import manifest from "./nsh.json";
import {
  DevToolsTab,
  type DevToolPanelProps,
  type DevToolsConnectedReceiver,
  type DevToolsConnectedTracker,
  type DevToolsFileFilters,
  type DevToolsTabProps,
  type DevToolsTranslate,
} from "./DevToolsTab";
import { HidLogPanel } from "./HidLogPanel";
import { RawCapturePanel } from "./RawCapturePanel";
import { createDevToolsWorkspaceState, type DevToolsSubTab, type DevToolsWorkspaceState } from "./state";
import { loadRecording, VqfReplayPanel } from "./VqfReplayPanel";

export const PLUGIN_ID = manifest.id;

export {
  createDevToolsWorkspaceState,
  DevToolsTab,
  HidLogPanel,
  loadRecording,
  RawCapturePanel,
  VqfReplayPanel,
  type DevToolPanelProps,
  type DevToolsConnectedReceiver,
  type DevToolsConnectedTracker,
  type DevToolsFileFilters,
  type DevToolsSubTab,
  type DevToolsTabProps,
  type DevToolsTranslate,
  type DevToolsWorkspaceState,
};

function isSupportedApi(version: string): boolean {
  const [major = 0, minor = 0] = version.split(".").map((part) => Number.parseInt(part, 10));
  return major === 2 && minor >= 0;
}

function deriveConnectedReceivers(host: DangoFbtPluginApi): readonly DevToolsConnectedReceiver[] | undefined {
  return host.devices.snapshot()?.receivers;
}

function deriveConnectedTrackers(host: DangoFbtPluginApi): readonly DevToolsConnectedTracker[] {
  const rows = host.devices.snapshot()?.trackers ?? [];
  const trackers: DevToolsConnectedTracker[] = [];
  for (const row of rows) {
    const link = row.capabilities.link;
    if (link === "external" || !("wirelessViaReceiver" in link)) continue;
    trackers.push({
      persistentId: row.persistentId,
      name: host.devices.trackerDisplayName(row.persistentId),
      receiverSerial: link.wirelessViaReceiver.receiverSerial,
      slot: link.wirelessViaReceiver.slot,
      online: row.online,
    });
  }
  return trackers;
}

export default function activate(host: DangoFbtPluginApi): () => void {
  if (!isSupportedApi(host.apiVersion)) {
    throw new Error(`${PLUGIN_ID}: requires DangoFBT plugin API >= 2.0 (got ${host.apiVersion})`);
  }

  if (!host.platform.developerRawTools || !host.devtools) {
    return () => {};
  }

  const devtools = host.devtools;
  const workspaceState = createDevToolsWorkspaceState();
  const translate: DevToolsTranslate = (key: string, args?: PluginFluentArgs) => host.store.t(key, args);
  let controller: PluginDevToolsController | null = null;
  const getController = (): PluginDevToolsController => {
    if (!controller) {
      controller = devtools.acquire(PLUGIN_ID);
    }
    return controller;
  };

  const disposeTab = host.registerDevicesWorkspaceTab({
    id: `${PLUGIN_ID}.tab`,
    pluginId: PLUGIN_ID,
    value: "dev-tools",
    label: () => host.store.t("devices-tab-dev-tools"),
    order: 30,
    testID: "devices-tab-dev-tools",
    visible: () => host.platform.developerRawTools && host.devtools?.developerMode() === true,
    render: () => (
      <DevToolsTab
        ui={host.ui}
        controller={getController()}
        t={translate}
        developerRawTools={host.platform.developerRawTools}
        workspaceState={workspaceState}
        connectedReceivers={deriveConnectedReceivers(host)}
        connectedTrackers={deriveConnectedTrackers(host)}
      />
    ),
  });

  return () => {
    disposeTab();
  };
}
