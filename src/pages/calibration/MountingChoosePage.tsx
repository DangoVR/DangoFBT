import { Text, View } from "nsh";
import type { OnboardingRoute } from "../../store";
import { Badge, Button, Card, CardHeader, type IconName } from "../../ui";
import { CalibrationError, CalibrationLayout, createCalibrationAction, goBack, type CalibrationPageProps } from "./CalibrationLayout";

export type MountingMethod = "Step" | "Pose" | "Manual";

export interface MountingChoosePageProps extends CalibrationPageProps {
  /** Persist the chosen mounting method before opening its instructions. */
  onSelectMethod?: (method: MountingMethod) => void | Promise<void>;
}

const methods = [
  { id: "Step", label: "step", route: "/onboarding/mounting/step", icon: "activity" },
  { id: "Pose", label: "pose", route: "/onboarding/mounting/auto", icon: "tracker" },
  { id: "Manual", label: "manual", route: "/onboarding/mounting/manual", icon: "sliders" },
] as const satisfies readonly { id: MountingMethod; label: string; route: OnboardingRoute; icon: IconName }[];

/** Choose a mounting method and navigate to its calibration workflow. */
export function MountingChoosePage(props: MountingChoosePageProps) {
  const t = (key: string) => props.store.t(key);
  const selection = createCalibrationAction();

  async function choose(method: typeof methods[number]) {
    if (props.onSelectMethod && !await selection.run(() => props.onSelectMethod?.(method.id), t("calibration-mounting-select_error"))) return;
    props.router.navigate(method.route);
  }

  return (
    <CalibrationLayout title={t("onboarding-choose_mounting")} description={t("onboarding-choose_mounting-description")}>
      <View class="gap-3">
        <Each of={methods} key={(method) => method.id}>
          {(method) => (
            <Card>
              <CardHeader>
                <If when={method().id === "Step"}>
                  <Badge class="self-start" label={t("mounting_method-recommended")} status="info" />
                </If>
                <Text class="text-muted-foreground">{t(`mounting_method-${method().label}-description`)}</Text>
                <If when={method().id === "Step"}>
                  <Text class="text-(length:--type-sm) text-muted-foreground">{t("mounting_method-step-needs_positional_head")}</Text>
                </If>
              </CardHeader>
              <Button
                testID={`mounting-choose-${method().label}`}
                class="self-start"
                variant={method().id === "Step" ? "primary" : "secondary"}
                icon={method().icon}
                label={t(`mounting_method-${method().label}`)}
                disabled={selection.busy()}
                onPress={() => { void choose(method()); }}
              />
            </Card>
          )}
        </Each>
      </View>
      <CalibrationError message={selection.error()} />
      <Button class="self-start" icon="arrow-left" label={t("onboarding-previous_step")} onPress={() => goBack(props, props.alonePage ? "/" : "/onboarding/trackers-assign")} />
    </CalibrationLayout>
  );
}
