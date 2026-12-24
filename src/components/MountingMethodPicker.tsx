import { Scroll, Text, View } from "nsh";
import type { Translate } from "../store";
import { Button, type IconName } from "../ui";

export type MountingMethodChoice = "step" | "pose" | "manual";
export type QuickMountingMethod = "unknown" | MountingMethodChoice;
export type StepAlgorithmChoice = "enhanced" | "quick";

export const MOUNTING_METHOD_CARDS: readonly {
  readonly id: MountingMethodChoice;
  readonly icon: IconName;
  readonly recommended?: boolean;
}[] = [
  { id: "step", icon: "activity", recommended: true },
  { id: "pose", icon: "tracker" },
  { id: "manual", icon: "sliders" },
];

export function StepAlgorithmSelector(props: {
  t: Translate;
  busy: boolean;
  error: string | null;
  onChoose: (algorithm: StepAlgorithmChoice) => void;
  onBack: () => void;
}) {
  const t = props.t;
  return (
    <View class="min-h-0 shrink gap-3">
      <Text role="header" class="text-(length:--type-lg) font-bold text-foreground">
        {t("settings-general-step_mounting_algorithm")}
      </Text>
      <Scroll class="min-h-0 shrink" contentClass="gap-4">
        <View class="gap-1.5">
          <Button
            testID="step-choice-enhanced"
            variant="primary"
            size="lg"
            class="min-h-12"
            label={`${t("settings-general-step_mounting_algorithm-enhanced")} · ${t("mounting_method-recommended")}`}
            accessibilityHint={t("settings-general-step_mounting_algorithm-enhanced-description")}
            disabled={props.busy}
            onPress={() => props.onChoose("enhanced")}
          />
          <Text class="text-(length:--type-sm) text-muted-foreground">
            {t("settings-general-step_mounting_algorithm-enhanced-description")}
          </Text>
        </View>
        <View class="gap-1.5">
          <Button
            testID="step-choice-quick"
            size="lg"
            class="min-h-12"
            label={t("settings-general-step_mounting_algorithm-quick")}
            accessibilityHint={t("settings-general-step_mounting_algorithm-quick-warning")}
            disabled={props.busy}
            onPress={() => props.onChoose("quick")}
          />
          <Text class="text-(length:--type-sm) text-warning-text">
            {t("settings-general-step_mounting_algorithm-quick-warning")}
          </Text>
          <Text class="text-(length:--type-sm) text-muted-foreground">
            {t("settings-general-step_mounting_algorithm-quick-description")}
          </Text>
        </View>
      </Scroll>
      <If when={props.error}>
        {(message) => (
          <Text accessibilityLiveRegion="polite" class="text-(length:--type-sm) text-destructive">
            {message()}
          </Text>
        )}
      </If>
      <Button
        testID="step-choice-back"
        icon="arrow-left"
        variant="ghost"
        class="self-start min-h-12"
        label={t("onboarding-previous_step")}
        disabled={props.busy}
        onPress={props.onBack}
      />
    </View>
  );
}
