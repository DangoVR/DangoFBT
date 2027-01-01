import { computed, LayoutAnimation, reduceMotion, View, windowSize } from "nsh";
import type { QuickMountingMethod, QuickStepAlgorithm } from "../../components/QuickCalibrationBar";
import type { ResetCountdownAudio, ResetDelaysMs } from "../../lib/resetCountdown";
import type { AppRouter, EngineStore } from "../../store";
import { Tabs } from "../../ui";
import { GameOffsetsSettings, type SettingsBackend } from "../settings";
import { BodyCheckActiveBar, BodyCheckDialog, BodyCheckPanel, type BodyCheckController } from "./BodyCheck";
import { ProportionsWorkspaceBar } from "./ProportionsWorkspaceBar";

export interface BodyProportionsGameOffsetsPageProps {
  alonePage?: boolean;
  showGameOffsets?: boolean;
  gameOffsetsActive?: boolean;
  developerMode?: boolean;
  skeletonMesh?: boolean;
  onToggleSkeletonMesh?: () => void;
  store: EngineStore;
  router: AppRouter;
  settings?: SettingsBackend;
  audio?: ResetCountdownAudio;
  resetDelaysMs?: () => Partial<ResetDelaysMs>;
  onSelectMountingMethod?: (method: Exclude<QuickMountingMethod, "unknown">, algorithm?: QuickStepAlgorithm) => Promise<unknown> | void;
  bodyCheckController?: BodyCheckController;
  previewWidth?: number;
  onPreviewWidthChange?: (width: number) => void;
}

/** Hosts Game Offsets directly inside the Body Proportions workspace with shared VR BodyCheck continuity. */
export function BodyProportionsGameOffsetsPage(props: BodyProportionsGameOffsetsPageProps) {
  const dockedBodyCheck = computed(() => windowSize().width >= 1024);
  props.bodyCheckController?.registerDockedHost(() => dockedBodyCheck());
  const showDockedBodyCheck = computed(() =>
    Boolean(props.bodyCheckController?.available() && dockedBodyCheck()
      && props.bodyCheckController.state() !== "off" && props.bodyCheckController.panelOpen()),
  );
  const showBodyCheckTabs = computed(() =>
    Boolean(props.bodyCheckController?.available() && dockedBodyCheck() && props.bodyCheckController.active()),
  );
  const showActiveBodyCheckBar = computed(() =>
    Boolean(props.bodyCheckController?.available() && props.bodyCheckController.active()
      && !props.bodyCheckController.panelOpen()),
  );
  const animatePane = () => {
    if (!reduceMotion()) {
      LayoutAnimation.configureNext(LayoutAnimation.create(160, "easeInEaseOut", "opacity"));
    }
  };

  return (
    <View testID="body-proportions-game-offsets" class="min-h-0 flex-1 flex-col bg-background">
      <ProportionsWorkspaceBar
        active="game-offsets"
        wizard={props.alonePage === false}
        includeGameOffsets={props.showGameOffsets ?? true}
        gameOffsetsActive={props.gameOffsetsActive}
        developerMode={props.developerMode}
        router={props.router}
        t={props.store.t}
        bodyCheck={props.bodyCheckController}
        onBeforeLayoutChange={animatePane}
      />
      <If when={!props.bodyCheckController?.globalHosted && showActiveBodyCheckBar() ? props.bodyCheckController ?? null : null}>
        {(ctrl) => (
          <View class="shrink-0 border-b border-border px-3 py-2 sm:px-4">
            <BodyCheckActiveBar
              controller={ctrl()}
              showQuickLayers={dockedBodyCheck()}
              onBeforeLayoutChange={animatePane}
            />
          </View>
        )}
      </If>
      <GameOffsetsSettings
        store={props.store}
        settings={props.settings}
        router={props.router}
        audio={props.audio}
        resetDelaysMs={props.resetDelaysMs}
        onSelectMountingMethod={props.onSelectMountingMethod}
        developerMode={props.developerMode}
        skeletonMesh={props.skeletonMesh}
        onToggleSkeletonMesh={props.onToggleSkeletonMesh}
        embeddedInWorkspace
        previewWidth={props.previewWidth}
        onPreviewWidthChange={props.onPreviewWidthChange}
        onBeforeLayoutChange={animatePane}
        showAsideTabs={() => showBodyCheckTabs()}
        renderAsideTabs={() => (
          <View class="shrink-0 border-t border-border px-3 py-2">
            <Tabs
              testID="body-check-pane-tabs"
              size="sm"
              options={[
                { value: "vr", label: props.store.t("body-check-panel-tab") },
                { value: "preview", label: props.store.t("body-check-preview-tab") },
              ]}
              value={props.bodyCheckController?.panelOpen() ? "vr" : "preview"}
              onChange={({ value }) => {
                animatePane();
                if (value === "vr") props.bodyCheckController?.openPanel();
                else props.bodyCheckController?.hidePanel();
              }}
            />
          </View>
        )}
        showAsideOverride={() => showDockedBodyCheck()}
        renderAsideOverride={() => (
          <BodyCheckPanel
            controller={props.bodyCheckController!}
            showHeader={!showBodyCheckTabs()}
            showHide={false}
            topBorder
            onBeforeLayoutChange={animatePane}
          />
        )}
      />
      <If when={!props.bodyCheckController?.globalHosted && props.bodyCheckController?.available() && !dockedBodyCheck() ? props.bodyCheckController : null}>
        {(ctrl) => <BodyCheckDialog controller={ctrl()} onBeforeLayoutChange={animatePane} />}
      </If>
    </View>
  );
}
