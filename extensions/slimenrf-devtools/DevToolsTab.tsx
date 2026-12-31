import { platform, Scroll, Text, View } from "nsh";
import { FileDialog } from "nsh/desktop";
import type { DangoFbtPluginUi } from "./dango-plugin-ui";
import type { PluginDevToolsController, PluginFluentArgs } from "./host";
import { HidLogPanel } from "./HidLogPanel";
import { RawCapturePanel } from "./RawCapturePanel";
import { createDevToolsWorkspaceState, typeSmStyle, type DevToolsSubTab, type DevToolsWorkspaceState } from "./state";
import { loadRecording, VqfReplayPanel } from "./VqfReplayPanel";

export type DevToolsTranslate = (key: string, args?: PluginFluentArgs) => string;
export type DevToolsFileFilters = readonly { readonly name: string; readonly extensions: readonly string[] }[];

export interface DevToolsConnectedReceiver {
  readonly serial: string;
  readonly online: boolean;
}

export interface DevToolsConnectedTracker {
  readonly persistentId: string;
  readonly name: string;
  readonly receiverSerial: string;
  readonly slot: number;
  readonly online: boolean;
}

export interface DevToolsTabProps {
  ui: DangoFbtPluginUi;
  controller: PluginDevToolsController;
  t: DevToolsTranslate;
  developerRawTools?: boolean;
  connectedReceivers?: readonly DevToolsConnectedReceiver[];
  connectedTrackers?: readonly DevToolsConnectedTracker[];
  workspaceState?: DevToolsWorkspaceState;
  pickOpenFile?: (title: string, filters: DevToolsFileFilters) => Promise<string | null>;
  pickSaveFile?: (title: string, defaultName: string, filters: DevToolsFileFilters) => Promise<string | null>;
}

export type DevToolPanelProps = DevToolsTabProps & Required<Pick<DevToolsTabProps, "pickOpenFile" | "pickSaveFile">>;

function defaultDeveloperRawTools(): boolean {
  const isMobile = platform.os === "android" || (platform.os === "ios" && platform.idiom === "pad");
  return !isMobile;
}

function dialogFilters(filters: DevToolsFileFilters) {
  return filters.map(filter => ({ name: filter.name, extensions: [...filter.extensions] }));
}

export function DevToolsTab(props: DevToolsTabProps) {
  const { Card, Icon, Tabs } = props.ui;
  if (!(props.developerRawTools ?? defaultDeveloperRawTools())) {
    return (
      <View class="w-full max-w-6xl self-center p-4">
        <Card class="flex-row items-center gap-2">
          <Icon name="info" tone="muted-foreground" />
          <Text class="min-w-0 flex-1 text-foreground" style={typeSmStyle()}>{props.t("devices-dev-desktop-only")}</Text>
        </Card>
      </View>
    );
  }

  const workspace = props.workspaceState ?? createDevToolsWorkspaceState();
  const tab = workspace.subTab;
  const pickOpenFile: DevToolPanelProps["pickOpenFile"] = (title, filters) => props.pickOpenFile
    ? props.pickOpenFile(title, filters)
    : FileDialog.openFile({ title, filters: dialogFilters(filters) });
  const pickSaveFile: DevToolPanelProps["pickSaveFile"] = (title, fileName, filters) => props.pickSaveFile
    ? props.pickSaveFile(title, fileName, filters)
    : FileDialog.saveFile({ title, fileName, filters: dialogFilters(filters) });

  async function openInVqf(path: string, mounted: () => boolean) {
    const loaded = await loadRecording(props.controller, workspace, props.ui, props.t, path, mounted);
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
                <HidLogPanel ui={props.ui} controller={props.controller} t={props.t} pickSaveFile={pickSaveFile} workspaceState={workspace} />
              </If>
              <If when={tool() === "capture"}>
                <RawCapturePanel ui={props.ui} controller={props.controller} t={props.t} connectedReceivers={props.connectedReceivers}
                  connectedTrackers={props.connectedTrackers} workspaceState={workspace} pickSaveFile={pickSaveFile} onOpenInVqf={openInVqf} />
              </If>
              <If when={tool() === "vqf"}>
                <VqfReplayPanel ui={props.ui} controller={props.controller} t={props.t} workspaceState={workspace} pickOpenFile={pickOpenFile} pickSaveFile={pickSaveFile} />
              </If>
            </View>
          </Scroll>
        )}
      </Each>
    </View>
  );
}
