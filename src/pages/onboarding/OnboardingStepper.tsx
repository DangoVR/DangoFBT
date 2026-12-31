import { computed, Scroll, signal, Text, View, type JSX } from "nsh";
import type { Translate } from "../../store";
import { Button, Icon, Sheet, Tooltip } from "../../ui";
import { wizardStages, type StageReadiness, type WizardStage } from "./wizardStages";

interface OnboardingStepperProps {
  t: Translate;
  alonePage?: boolean;
  compact: boolean;
  stage?: WizardStage;
  ready: StageReadiness;
  skipped: readonly WizardStage[];
  canVisit: (stage: WizardStage) => boolean;
  visit: (stage: WizardStage) => void;
  pickerOpen: boolean;
  setPickerOpen: (open: boolean) => void;
  back?: () => void;
  next?: () => void;
  nextLabel?: string;
  nextDisabled?: boolean;
  addType?: () => void;
  skip?: () => void;
  busy?: boolean;
  children?: JSX.Element;
}

function StageBar(props: OnboardingStepperProps) {
  const blocked = signal<{ from?: WizardStage; target: WizardStage }>();
  const hint = computed(() => props.t("onboarding-wizard-locked"));
  const label = (stage: WizardStage) => props.t(`onboarding-stage-${stage.id}`);
  const currentLabel = computed(() => props.stage ? props.t("onboarding-wizard-position", {
    current: wizardStages.indexOf(props.stage) + 1, total: wizardStages.length, stage: label(props.stage),
  }) : "");
  const select = (stage: WizardStage) => {
    if (!props.canVisit(stage)) {
      blocked.set({ from: props.stage, target: stage });
      return;
    }
    blocked.set(undefined);
    props.setPickerOpen(false);
    props.visit(stage);
  };
  const choices = () => (
    <Each of={wizardStages} key={(stage) => stage.id}>
      {(stage, index) => (
        <Button testID={`onboarding-stage-${stage().id}`}
          class={`pointer-coarse:min-h-12 ${props.compact ? "min-h-12 justify-start" : "min-w-0 flex-1 px-2"} ${props.stage === stage() ? "ring-1 ring-primary" : ""}`}
          variant={props.stage === stage() ? "secondary" : "ghost"}
          selected={props.stage === stage()} disabled={props.busy}
          accessibilityLabel={props.ready[stage().id] ? props.t("onboarding-wizard-ready", { stage: label(stage()) }) : label(stage())}
          tooltip={!props.canVisit(stage()) ? <Tooltip label={hint()} /> : undefined}
          onPress={() => select(stage())}>
          <If when={props.ready[stage().id]} else={<Text class="font-semibold tabular-nums">{index() + 1}</Text>}>
            <Icon name="check" size={16} tone={props.skipped.includes(stage()) ? "muted-foreground" : "success"} />
          </If>
          <Text class={`min-w-0 shrink ${props.canVisit(stage()) ? "text-foreground" : "text-muted-foreground"}`}>{label(stage())}</Text>
        </Button>
      )}
    </Each>
  );
  const lockNotice = () => (
    <If when={blocked() && blocked()?.from === props.stage && !props.canVisit(blocked()!.target)}>
      <Text testID="onboarding-stage-locked" accessibilityLiveRegion="polite" class="text-center text-(length:--type-xs) text-muted-foreground">{hint()}</Text>
    </If>
  );
  return (
    <View class="shrink-0 gap-1.5 border-b border-border px-3 py-2">
      <If when={props.compact} else={(
        <>
          <View class="flex-row items-stretch gap-2">{choices()}</View>
          {lockNotice()}
        </>
      )}>
        <Button testID="onboarding-stage-picker" class="min-h-12 pointer-coarse:min-h-12" icon="chevron-down"
          label={currentLabel()} disabled={props.busy} onPress={() => { blocked.set(undefined); props.setPickerOpen(true); }} />
        <View class="flex-row gap-1" accessible={false}>
          <Each of={wizardStages} key={(stage) => stage.id}>
            {(stage) => <View class={`h-1 flex-1 rounded-full ${props.stage === stage() ? "bg-primary" : props.ready[stage().id] ? "bg-success" : "bg-muted"}`} />}
          </Each>
        </View>
        <Sheet open={props.pickerOpen} onOpenChange={({ open }) => props.setPickerOpen(open)}
          accessibilityLabel={currentLabel()} closeOnSwipe detents={["medium", "large"]} grabber grabberAccessibilityLabel={currentLabel()}>
          <Text role="header" class="font-semibold">{currentLabel()}</Text>
          {lockNotice()}
          <Scroll class="min-h-0 flex-1" contentClass="gap-1">{choices()}</Scroll>
        </Sheet>
      </If>
      <If when={props.skipped[0]}>
        {(first) => (
          <Button testID="onboarding-review-skipped" size="sm" variant="ghost" class="pointer-coarse:min-h-12 self-center max-w-full"
            label={props.t("onboarding-wizard-skipped", { count: props.skipped.length, stage: label(first()) })}
            disabled={props.busy} onPress={() => select(first())} />
        )}
      </If>
    </View>
  );
}

export function OnboardingStepper(props: OnboardingStepperProps) {
  return (
    <View testID="onboarding-stepper" class="flex-1 min-h-0 bg-background">
      <If when={!props.alonePage && props.stage}><StageBar {...props} /></If>
      <View class="flex-1 min-h-0">{props.children}</View>
      <If when={!props.alonePage}>
        <View class="shrink-0 flex-row flex-wrap items-center gap-2 border-t border-border px-4 py-3">
          <If when={props.back !== undefined}>
            <Button testID="onboarding-back" class="pointer-coarse:min-h-12" variant="secondary" icon="arrow-left"
              label={props.t("onboarding-quiz_back")} onPress={props.back} disabled={props.busy} />
          </If>
          <If when={props.addType !== undefined}>
            <Button testID="onboarding-add-type" class="pointer-coarse:min-h-12" variant="secondary"
              label={props.t("onboarding-wizard-add-type")} onPress={props.addType} disabled={props.busy} />
          </If>
          <View class="flex-1" />
          <If when={props.skip !== undefined}>
            <Button testID="onboarding-skip" class="pointer-coarse:min-h-12" variant="ghost" label={props.t("onboarding-skip")} onPress={props.skip} disabled={props.busy} />
          </If>
          <If when={props.next !== undefined}>
            <Button testID="onboarding-next" class="max-w-full pointer-coarse:min-h-12" variant="primary"
              label={props.nextLabel ?? props.t("onboarding-continue")} onPress={props.next}
              disabled={props.nextDisabled} busy={props.busy} />
          </If>
        </View>
      </If>
    </View>
  );
}
