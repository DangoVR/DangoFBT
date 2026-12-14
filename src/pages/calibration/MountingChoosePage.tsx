import { Text, View } from "nsh";
import type { OnboardingRoute } from "../../store";
import { Button, Card, CardTitle, Icon, type IconName } from "../../ui";
import { CalibrationError, CalibrationLayout, createCalibrationAction, goBack, poseInstruction, poseMotion, type CalibrationPageProps } from "./CalibrationLayout";
import { StepMotionGuide } from "./StepMotionGuide";

export type MountingMethod = "Step" | "Pose" | "Manual";

export interface MountingChoosePageProps extends CalibrationPageProps {
  onSelectMethod?: (method: MountingMethod) => void | Promise<void>;
  armsPose?: "Back" | "Forward" | "Side";
  mountingFeet?: boolean;
}

const methods = [
  { id: "Step", label: "step", route: "/onboarding/mounting/step", icon: "activity" },
  { id: "Pose", label: "pose", route: "/onboarding/mounting/auto", icon: "tracker" },
  { id: "Manual", label: "manual", route: "/onboarding/mounting/manual", icon: "sliders" },
] as const satisfies readonly { id: MountingMethod; label: string; route: OnboardingRoute; icon: IconName }[];

export function MountingChoosePage(props: MountingChoosePageProps) {
  const t = props.store.t;
  const selection = createCalibrationAction();

  async function choose(method: typeof methods[number]) {
    if (props.onSelectMethod && !await selection.run(() => props.onSelectMethod?.(method.id), t("calibration-mounting-select_error"))) return;
    props.router.navigate(method.route);
  }

  function instruction(method: MountingMethod) {
    switch (method) {
      case "Step": return t("step_mounting-motion-Step-description");
      case "Pose": return poseInstruction(t, props.armsPose, props.mountingFeet);
      case "Manual": return t("onboarding-manual_mounting-description");
    }
  }

  return (
    <CalibrationLayout title={t("onboarding-choose_mounting")} description={t("mounting_method-preparation")}>
      <Card class="gap-0 p-0">
        <Each of={methods} key={(method) => method.id}>
          {(method) => (
            <View class={`min-w-0 gap-3 px-4 sm:flex-row sm:items-center sm:gap-4 ${method().id === "Step" ? "" : "border-t border-border"} ${method().id === "Manual" ? "py-4" : "py-2"}`}>
              <View class="min-w-0 gap-2 sm:flex-1">
                <View class="flex-row items-center gap-2">
                  <Icon name={method().icon} size={20} tone="primary" />
                  <CardTitle class="min-w-0 flex-1">{t(`mounting_method-${method().label}`)}</CardTitle>
                </View>
                <If when={method().id === "Step"}>
                  <View class="flex-row items-center gap-2" testID="step-headset-requirement">
                    <Icon name="headset" size={20} tone="foreground" />
                    <Text class="min-w-0 flex-1 font-medium text-foreground">{t("calibration-mounting-blocker-positional_head")}</Text>
                  </View>
                </If>
                <Text class="text-(length:--type-sm) leading-relaxed text-muted-foreground">{instruction(method().id)}</Text>
              </View>
              <If when={method().id !== "Manual"}>
                <View testID={`mounting-preview-${method().label}`} class="w-full sm:w-48 sm:shrink-0">
                  <StepMotionGuide
                    t={t}
                    motion={method().id === "Step" ? "Step" : poseMotion(props.armsPose, props.mountingFeet)}
                    label={instruction(method().id)}
                  />
                </View>
              </If>
              <Button
                testID={`mounting-choose-${method().label}`}
                variant={method().id === "Step" ? "primary" : "secondary"}
                label={t("mounting_method-select")}
                accessibilityLabel={t(`mounting_method-${method().label}`)}
                accessibilityHint={instruction(method().id)}
                disabled={selection.busy()}
                onPress={() => { void choose(method()); }}
              />
            </View>
          )}
        </Each>
      </Card>
      <CalibrationError message={selection.error()} />
      <If when={props.alonePage}>
        <Button class="self-start" icon="arrow-left" label={t("onboarding-previous_step")} onPress={() => goBack(props, "/")} />
      </If>
    </CalibrationLayout>
  );
}
