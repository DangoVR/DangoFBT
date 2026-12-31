import { DEFAULT_SLIMENRF_PLUGIN_ID } from "../helpers";
import type { DangoFbtPluginApi, PluginFirmwarePanelContext } from "../host";
import { discardImage } from "./FirmwareReviewDialog";
import { createSlimeNrfFirmwareWorkspaceState, SlimeNrfWirelessOtaPanel } from "./SlimeNrfWirelessOtaPanel";

export function registerSlimeNrfWirelessFirmwarePanel(
  host: DangoFbtPluginApi,
  pluginId: string = DEFAULT_SLIMENRF_PLUGIN_ID,
): () => void {
  if (!host.registerFirmwarePanel || !host.devices.firmware) {
    return () => {};
  }
  const state = createSlimeNrfFirmwareWorkspaceState();
  const disposePanel = host.registerFirmwarePanel({
    id: `${pluginId}.wireless-ota`,
    pluginId,
    protocols: ["esbOta"],
    order: 10,
    render: (ctx: PluginFirmwarePanelContext) => (
      <SlimeNrfWirelessOtaPanel
        host={host}
        ctx={ctx}
        pluginId={pluginId}
        workspaceState={state}
      />
    ),
  });
  let disposed = false;
  return () => {
    if (disposed) return;
    disposed = true;
    disposePanel();
    const firmware = host.devices.firmware;
    if (firmware) {
      const activeSubmitting = state.submitting();
      for (const item of state.selection().values()) {
        if (item && !activeSubmitting?.includes(item)) {
          discardImage(firmware, item.imageRef, pluginId);
        }
      }
    }
    state.selection.set(new Map());
  };
}
