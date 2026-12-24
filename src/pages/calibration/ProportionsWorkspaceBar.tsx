import { Scroll, View, type JSX } from "nsh";
import type { AppRouter, RouteId, Translate } from "../../store";
import { Tabs, type TabOption } from "../../ui";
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
  bodyCheck?: BodyCheckController;
  onBeforeLayoutChange?: () => void;
  trailing?: () => JSX.Element;
}

/** Shared top mode bar for standalone Body Proportions views (Height & legs / Manual / AutoBone / Game offsets). */
export function ProportionsWorkspaceBar(props: ProportionsWorkspaceBarProps) {
  const options = (): TabOption<ProportionsWorkspaceTab>[] => {
    const list: TabOption<ProportionsWorkspaceTab>[] = [
      { value: "scaled", label: props.t("calibration-proportions-tab_scaled"), testID: "proportions-tab-scaled", disabled: props.disabled },
      { value: "manual", label: props.t("calibration-proportions-tab_manual"), testID: "proportions-tab-manual", disabled: props.disabled },
      { value: "auto", label: props.t("calibration-proportions-tab_auto"), testID: "proportions-tab-auto", disabled: props.disabled },
    ];
    if (props.includeGameOffsets !== false) {
      list.push({
        value: "game-offsets",
        label: props.t("game-offsets-title"),
        testID: "proportions-tab-game-offsets",
        disabled: props.disabled,
      });
    }
    return list;
  };

  function selectTab(next: ProportionsWorkspaceTab) {
    if (props.disabled || next === props.active) return;
    props.router.navigate(ROUTES[next], { alonePage: true });
  }

  return (
    <View testID="proportions-workspace-bar" class="shrink-0 flex-row flex-wrap items-center justify-between gap-2 border-b border-border bg-background px-3 py-2 sm:px-4">
      <Scroll horizontal class="min-w-0 max-w-full shrink" contentClass="items-center">
        <Tabs<ProportionsWorkspaceTab>
          testID="proportions-workspace-tabs"
          size="sm"
          options={options()}
          value={props.active}
          onChange={({ value }) => selectTab(value)}
        />
      </Scroll>
      <View class="shrink-0 flex-row flex-wrap items-center gap-2">
        <If when={props.trailing}>{(render) => render()()}</If>
        <If when={props.bodyCheck}>
          {(ctrl) => <BodyCheckHeaderAction controller={ctrl()} onBeforeLayoutChange={props.onBeforeLayoutChange} />}
        </If>
      </View>
    </View>
  );
}
