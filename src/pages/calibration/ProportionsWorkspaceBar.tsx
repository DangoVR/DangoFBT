import { Scroll, View, type JSX, type ViewRef } from "nsh";
import type { AppRouter, RouteId, Translate } from "../../store";
import { Button, StatusDot, Tabs } from "../../ui";
import { ProportionsGuideSheetOrDialog, type SymptomTarget } from "./ProportionsGuideSheetOrDialog";
import { BodyCheckHeaderAction, type BodyCheckController } from "./BodyCheck";

export type ProportionsWorkspaceTab = "scaled" | "manual" | "auto" | "game-offsets";

const ROUTES: Readonly<Record<ProportionsWorkspaceTab, RouteId>> = {
  scaled: "/onboarding/body-proportions/scaled",
  manual: "/onboarding/body-proportions/manual",
  auto: "/onboarding/body-proportions/auto",
  "game-offsets": "/onboarding/body-proportions/game-offsets",
};

export interface ProportionsWorkspaceBarProps {
  active: ProportionsWorkspaceTab;
  router: AppRouter;
  t: Translate;
  disabled?: boolean;
  includeGameOffsets?: boolean;
  gameOffsetsActive?: boolean;
  wizard?: boolean;
  hasSliders?: boolean;
  onSymptom?: (target: SymptomTarget) => void;
  bodyCheck?: BodyCheckController;
  onBeforeLayoutChange?: () => void;
  trailing?: () => JSX.Element;
}

export function ProportionsWorkspaceBar(props: ProportionsWorkspaceBarProps) {
  const wizardScaled = () => props.wizard && props.active === "scaled";
  let gameTab: ViewRef | undefined;

  function selectTab(next: ProportionsWorkspaceTab) {
    if (props.disabled || next === props.active) return;
    props.router.navigate(ROUTES[next], { alonePage: !props.wizard });
  }

  return (
    <View testID="proportions-workspace-bar" class="shrink-0 flex-row flex-wrap items-center justify-between gap-2 border-b border-border bg-background px-3 py-2 sm:px-4">
      <Scroll
        horizontal
        class="min-w-0 flex-1"
        contentClass="flex-row items-center gap-2"
        onLayout={() => {
          if (props.active === "game-offsets") gameTab?.reveal({ horizontal: "end", animated: false });
        }}
      >
        <Tabs<ProportionsWorkspaceTab>
          testID="proportions-workspace-tabs"
          size="sm"
          options={[
            { value: "scaled", label: props.t("calibration-proportions-tab_scaled"), testID: "proportions-tab-scaled", disabled: props.disabled },
            { value: "manual", label: props.t("calibration-proportions-tab_manual"), testID: wizardScaled() ? "scaled-manual-proportions" : "proportions-tab-manual", disabled: props.disabled },
            { value: "auto", label: props.t("calibration-proportions-tab_auto"), testID: wizardScaled() ? "scaled-autobone" : "proportions-tab-auto", disabled: props.disabled },
          ]}
          value={props.active}
          onChange={({ value }) => selectTab(value)}
        />
        <If when={props.includeGameOffsets !== false}>
          <View class="h-5 w-px bg-border" />
          <Button
            testID="proportions-tab-game-offsets"
            role="tab"
            size="sm"
            ref={(node) => { gameTab = node; }}
            selected={props.active === "game-offsets"}
            variant={props.active === "game-offsets" ? "secondary" : "ghost"}
            class="rounded-full selected:ring-1 selected:ring-primary pointer-coarse:min-h-12"
            label={props.t("game-offsets-title")}
            accessibilityHint={props.gameOffsetsActive ? props.t("calibration-guide-output_active") : undefined}
            disabled={props.disabled}
            onPress={() => selectTab("game-offsets")}
          >
            <If when={props.gameOffsetsActive}><StatusDot status="ok" accessibilityLabel={props.t("calibration-guide-output_active")} /></If>
          </Button>
        </If>
      </Scroll>
      <View class="shrink-0 flex-row flex-wrap items-center gap-2">
        <If when={props.trailing}>{(render) => render()()}</If>
        <ProportionsGuideSheetOrDialog
          t={props.t}
          showGameOffsets={props.includeGameOffsets !== false}
          hasSliders={props.hasSliders}
          disabled={props.disabled}
          onSelect={(target) => {
            if (props.onSymptom) props.onSymptom(target);
            else if (target === "game-offsets") selectTab(target);
            else props.router.navigate(ROUTES.scaled, { alonePage: !props.wizard, highlight: target });
          }}
        />
        <If when={props.bodyCheck}>
          {(ctrl) => <BodyCheckHeaderAction controller={ctrl()} onBeforeLayoutChange={props.onBeforeLayoutChange} />}
        </If>
      </View>
    </View>
  );
}
