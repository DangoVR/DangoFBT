import { Text, View, type JSX } from "nsh";
import type { Translate } from "../../store";
import { Button, Progress } from "../../ui";

interface OnboardingStepperProps {
  title: string;
  progress: number;
  t: Translate;
  alonePage?: boolean;
  back?: () => void;
  next?: () => void;
  nextLabel?: string;
  nextDisabled?: boolean;
  skip?: () => void;
  busy?: boolean;
  children?: JSX.Element;
}

/** Wizard chrome. Standalone pages retain their own back/next actions without setup progress or skip. */
export function OnboardingStepper(props: OnboardingStepperProps) {
  return (
    <View class="flex-1 min-h-0 bg-background">
      <If when={!props.alonePage}>
        <View class="shrink-0 gap-2 border-b border-border px-4 py-3">
          <Text role="header" class="font-semibold text-foreground">{props.title}</Text>
          <Progress value={props.progress} accessibilityLabel={props.title} />
        </View>
      </If>
      <View class="flex-1 min-h-0">{props.children}</View>
      <If when={props.back !== undefined || props.next !== undefined || (!props.alonePage && props.skip !== undefined)}>
        <View class="shrink-0 flex-row flex-wrap items-center gap-2 border-t border-border px-4 py-3">
          <If when={props.back !== undefined}>
            <Button variant="secondary" icon="arrow-left" label={props.t("onboarding-quiz_back")} onPress={props.back} disabled={props.busy} />
          </If>
          <View class="flex-1" />
          <If when={!props.alonePage && props.skip !== undefined}>
            <Button variant="ghost" label={props.t("onboarding-skip")} onPress={props.skip} disabled={props.busy} />
          </If>
          <If when={props.next !== undefined}>
            <Button
              variant="primary"
              label={props.nextLabel ?? props.t("onboarding-continue")}
              onPress={props.next}
              disabled={props.nextDisabled}
              busy={props.busy}
            />
          </If>
        </View>
      </If>
    </View>
  );
}
