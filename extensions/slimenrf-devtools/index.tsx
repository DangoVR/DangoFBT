import { effect, signal, untracked } from "nsh";
import type { DangoFbtPluginApi, PluginDevToolsController, PluginFluentArgs } from "./host";
import {
  SLIMENRF_DEVTOOLS_I18N_CATALOG,
  SLIMENRF_DEVTOOLS_META_DESCRIPTION,
  SLIMENRF_DEVTOOLS_META_NAME,
} from "./i18n";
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
const REQUIRED_SLIMENRF_PLUGIN_ID = "dev.dangovr.dangofbt.slimenrf";

export {
  createDevToolsWorkspaceState,
  DevToolsTab,
  HidLogPanel,
  loadRecording,
  RawCapturePanel,
  SLIMENRF_DEVTOOLS_I18N_CATALOG,
  SLIMENRF_DEVTOOLS_META_DESCRIPTION,
  SLIMENRF_DEVTOOLS_META_NAME,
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
  if (typeof host.isExtensionActive !== "function") {
    throw new Error(`${PLUGIN_ID}: requires host.isExtensionActive() (DangoFBT plugin API >= 2.0)`);
  }

  const disposeCatalog = host.i18n.registerCatalog(PLUGIN_ID, SLIMENRF_DEVTOOLS_I18N_CATALOG);
  const disposeMetadata = host.registerPluginMetadata?.({
    pluginId: PLUGIN_ID,
    name: SLIMENRF_DEVTOOLS_META_NAME,
    description: SLIMENRF_DEVTOOLS_META_DESCRIPTION,
  });

  if (!host.platform.developerRawTools || !host.devtools) {
    return () => {
      disposeCatalog();
      disposeMetadata?.();
    };
  }

  const devtools = host.devtools;
  const workspaceState = createDevToolsWorkspaceState();
  const translate: DevToolsTranslate = (key: string, args?: PluginFluentArgs) => host.i18n.t(key, args);
  const slimenrfActive = () => host.isExtensionActive!(REQUIRED_SLIMENRF_PLUGIN_ID) === true;
  let controller: PluginDevToolsController | null = null;
  const getController = (): PluginDevToolsController => {
    if (!controller) {
      controller = devtools.acquire(PLUGIN_ID);
    }
    return controller;
  };

  const watcherActive = signal(true);
  let sawManagerActive = false;
  let shutdownPromise: Promise<void> | null = null;
  let stopHidPromise: Promise<unknown> | null = null;
  let stopRawPromise: Promise<unknown> | null = null;
  let shutdownFailedForOutage = false;

  effect(() => {
    if (!watcherActive()) return;
    const managerActive = slimenrfActive();
    if (managerActive) {
      sawManagerActive = true;
      shutdownFailedForOutage = false;
      return;
    }
    if (!controller && sawManagerActive) {
      try {
        controller = devtools.acquire(PLUGIN_ID);
      } catch (error) {
        console.error(`${PLUGIN_ID}: failed to acquire DevTools controller for capture shutdown:`, error);
        return;
      }
    }
    const activeController = controller;
    if (!activeController) return;

    const hidPending = activeController.hidRecordingPending?.() === true;
    const hidActive =
      activeController.hidRecordingActive?.() === true
      || activeController.hidLog()?.recording === true;
    const rawPending = activeController.capturePending();
    const rawActive =
      activeController.rawCapture() !== null
      || (activeController.rawCaptureStartedAtMs() !== null && activeController.rawCaptureEndedAtMs() === null);

    if (!hidPending && !hidActive && !rawPending && !rawActive) return;
    if (shutdownFailedForOutage) return;

    untracked(() => {
      if (typeof activeController.stopActiveCaptures === "function") {
        if (shutdownPromise) return;
        const run = activeController.stopActiveCaptures()
          .catch((error) => {
            shutdownFailedForOutage = true;
            console.error(`${PLUGIN_ID}: failed to stop active DevTools capture on dependency deactivation:`, error);
          })
          .finally(() => {
            if (shutdownPromise === run) shutdownPromise = null;
          });
        shutdownPromise = run;
        return;
      }

      if (!hidPending && hidActive && !stopHidPromise) {
        const run = activeController.stopHidLogRecording()
          .catch((error) => {
            shutdownFailedForOutage = true;
            console.error(`${PLUGIN_ID}: failed to stop HID log recording on dependency deactivation:`, error);
          })
          .finally(() => {
            if (stopHidPromise === run) stopHidPromise = null;
          });
        stopHidPromise = run;
      }
      if (!rawPending && rawActive && !stopRawPromise) {
        const run = activeController.stopRawCapture()
          .catch((error) => {
            shutdownFailedForOutage = true;
            console.error(`${PLUGIN_ID}: failed to stop raw capture on dependency deactivation:`, error);
          })
          .finally(() => {
            if (stopRawPromise === run) stopRawPromise = null;
          });
        stopRawPromise = run;
      }
    });
  });

  const disposeTab = host.registerDevicesWorkspaceTab({
    id: `${PLUGIN_ID}.tab`,
    pluginId: PLUGIN_ID,
    value: "dev-tools",
    label: () => host.i18n.t("devices-tab-dev-tools"),
    order: 30,
    testID: "devices-tab-dev-tools",
    visible: () => host.platform.developerRawTools && host.devtools?.developerMode() === true && slimenrfActive(),
    render: () => {
      if (!watcherActive() || !slimenrfActive()) return null;
      const activeController = getController();
      return (
        <If when={watcherActive() && slimenrfActive()}>
          {() => (
            <DevToolsTab
              ui={host.ui}
              controller={activeController}
              t={translate}
              developerRawTools={host.platform.developerRawTools}
              workspaceState={workspaceState}
              connectedReceivers={deriveConnectedReceivers(host)}
              connectedTrackers={deriveConnectedTrackers(host)}
            />
          )}
        </If>
      );
    },
  });

  return () => {
    watcherActive.set(false);
    controller = null;
    disposeTab();
    disposeCatalog();
    disposeMetadata?.();
  };
}
