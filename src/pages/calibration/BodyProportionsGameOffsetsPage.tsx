import { computed, LayoutAnimation, reduceMotion, Scroll, View, windowSize } from "nsh";
import type { QuickMountingMethod, QuickStepAlgorithm } from "../../components/QuickCalibrationBar";
import type { ResetCountdownAudio, ResetDelaysMs } from "../../lib/resetCountdown";
import type { AppRouter, EngineStore } from "../../store";
import { GameOffsetsSettings, type SettingsBackend } from "../settings";
import { BodyCheckActiveBar, BodyCheckDialog, BodyCheckPanel, type BodyCheckController } from "./BodyCheck";
import { ProportionsWorkspaceBar } from "./ProportionsWorkspaceBar";

export interface BodyProportionsGameOffsetsPageProps {
  store: EngineStore;
  router: AppRouter;
  settings?: SettingsBackend;
  audio?: ResetCountdownAudio;
  resetDelaysMs?: () => Partial<ResetDelaysMs>;
  onSelectMountingMethod?: (method: Exclude<QuickMountingMethod, "unknown">, algorithm?: QuickStepAlgorithm) => Promise<unknown> | void;
  bodyCheckController?: BodyCheckController;
}

/** Hosts Game Offsets directly inside the Body Proportions workspace with shared VR BodyCheck continuity. */
export function BodyProportionsGameOffsetsPage(props: BodyProportionsGameOffsetsPageProps) {
  const dockedBodyCheck = computed(() => windowSize().width >= 1024);
  const showDockedBodyCheck = computed(() =>
    Boolean(props.bodyCheckController?.available() && dockedBodyCheck()
      && props.bodyCheckController.state() !== "off" && props.bodyCheckController.panelOpen()),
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
        router={props.router}
        t={props.store.t}
        bodyCheck={props.bodyCheckController}
        onBeforeLayoutChange={animatePane}
      />
      <If when={showActiveBodyCheckBar() ? props.bodyCheckController ?? null : null}>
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
      <View class="min-h-0 flex-1 flex-col lg:flex-row">
        <Scroll class="min-h-0 min-w-0 flex-1" contentClass="p-3 sm:p-4">
          <GameOffsetsSettings
            store={props.store}
            settings={props.settings}
            router={props.router}
            audio={props.audio}
            resetDelaysMs={props.resetDelaysMs}
            onSelectMountingMethod={props.onSelectMountingMethod}
            embeddedInWorkspace
          />
        </Scroll>
        <If when={showDockedBodyCheck() ? props.bodyCheckController ?? null : null}>
          {(ctrl) => (
            <View testID="body-check-docked-pane" class="min-h-0 w-96 shrink-0 flex-col border-s border-border bg-background">
              <BodyCheckPanel controller={ctrl()} showHeader showHide onBeforeLayoutChange={animatePane} />
            </View>
          )}
        </If>
      </View>
      <If when={props.bodyCheckController?.available() && !dockedBodyCheck() ? props.bodyCheckController : null}>
        {(ctrl) => <BodyCheckDialog controller={ctrl()} onBeforeLayoutChange={animatePane} />}
      </If>
    </View>
  );
}
