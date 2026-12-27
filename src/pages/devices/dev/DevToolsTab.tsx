import { Scroll, Text, View } from "nsh";
import { FileDialog } from "nsh/desktop";
import { getPlatformCapabilities } from "../../../lib/platformCapabilities";
import type { DevToolsController } from "../../../store/devTools";
import type { Translate } from "../../../store/types";
import { Card, Icon, Tabs } from "../../../ui";
import { createDevicesWorkspaceState, type DevToolsSubTab, type DevToolsWorkspaceState } from "../workspaceState";
import { HidLogPanel } from "./HidLogPanel";
import { RawCapturePanel } from "./RawCapturePanel";
import { loadRecording, VqfReplayPanel } from "./VqfReplayPanel";

type Filters = readonly { name: string; extensions: readonly string[] }[];

export interface DevToolsTabProps {
  controller: DevToolsController;
  t: Translate;
  connectedReceivers?: readonly { readonly serial: string; readonly online: boolean }[];
  connectedTrackers?: readonly {
    readonly persistentId: string;
    readonly name: string;
    readonly receiverSerial: string;
    readonly slot: number;
    readonly online: boolean;
  }[];
  workspaceState?: DevToolsWorkspaceState;
  pickOpenFile?: (title: string, filters: Filters) => Promise<string | null>;
  pickSaveFile?: (title: string, defaultName: string, filters: Filters) => Promise<string | null>;
}

export type DevToolPanelProps = DevToolsTabProps & Required<Pick<DevToolsTabProps, "pickOpenFile" | "pickSaveFile">>;

function dialogFilters(filters: Filters) {
  return filters.map(filter => ({ name: filter.name, extensions: [...filter.extensions] }));
}

export function DevToolsTab(props: DevToolsTabProps) {
  if (!getPlatformCapabilities().developerRawTools) {
    return (
      <View class="w-full max-w-6xl self-center p-4">
        <Card class="flex-row items-center gap-2">
          <Icon name="info" tone="muted-foreground" />
          <Text class="min-w-0 flex-1 text-(length:--type-sm) text-foreground">{props.t("devices-dev-desktop-only")}</Text>
        </Card>
      </View>
    );
  }

  const workspace = props.workspaceState ?? createDevicesWorkspaceState().devTools;
  const tab = workspace.subTab;
  const pickOpenFile: DevToolPanelProps["pickOpenFile"] = (title, filters) => props.pickOpenFile
    ? props.pickOpenFile(title, filters)
    : FileDialog.openFile({ title, filters: dialogFilters(filters) });
  const pickSaveFile: DevToolPanelProps["pickSaveFile"] = (title, fileName, filters) => props.pickSaveFile
    ? props.pickSaveFile(title, fileName, filters)
    : FileDialog.saveFile({ title, fileName, filters: dialogFilters(filters) });

  async function openInVqf(path: string, mounted: () => boolean) {
    const loaded = await loadRecording(props.controller, workspace, props.t, path, mounted);
    if (loaded && mounted()) tab.set("vqf");
  }

  return (
    <View class="min-h-0 min-w-0 flex-1 gap-3">
      <Scroll horizontal class="w-full max-w-6xl shrink-0 self-center" contentClass="items-center px-4 pt-3">
        <Tabs<DevToolsSubTab>
          size="sm"
          value={tab()}
          onChange={({ value }) => tab.set(value)}
          options={[
            { value: "hidlog", label: props.t("devices-dev-tab-hidlog"), testID: "dev-tab-hidlog" },
            { value: "capture", label: props.t("devices-dev-tab-capture"), testID: "dev-tab-capture" },
            { value: "vqf", label: props.t("devices-dev-tab-vqf"), testID: "dev-tab-vqf" },
          ]}
        />
      </Scroll>
      <Each of={[tab()]}>
        {(tool) => (
          <Scroll class="min-h-0 flex-1" testID="dev-tools-content">
            <View class="w-full max-w-6xl self-center px-4 pb-6">
              <If when={tool() === "hidlog"}>
                <HidLogPanel controller={props.controller} t={props.t} pickSaveFile={pickSaveFile} workspaceState={workspace} />
              </If>
              <If when={tool() === "capture"}>
                <RawCapturePanel controller={props.controller} t={props.t} connectedReceivers={props.connectedReceivers}
                  connectedTrackers={props.connectedTrackers} workspaceState={workspace} pickSaveFile={pickSaveFile} onOpenInVqf={openInVqf} />
              </If>
              <If when={tool() === "vqf"}>
                <VqfReplayPanel controller={props.controller} t={props.t} workspaceState={workspace} pickOpenFile={pickOpenFile} pickSaveFile={pickSaveFile} />
              </If>
            </View>
          </Scroll>
        )}
      </Each>
    </View>
  );
}
