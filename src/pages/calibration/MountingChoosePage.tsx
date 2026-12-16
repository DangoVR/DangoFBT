import { computed, linkedSignal, reduceMotion, signal, Text, View, type JSX } from "nsh";
import { Viewport3D, type GuideMotion } from "../../components/Viewport3D";
import type { OnboardingRoute, Translate } from "../../store";
import { Button, Card, CardTitle, Dialog, Icon, type IconName } from "../../ui";
import { StepAlgorithmSelector, type StepAlgorithmChoice } from "./StepAlgorithmChoice";
import { CalibrationError, CalibrationLayout, createCalibrationAction, createGuideArms, goBack, poseInstruction, poseMotion, type MountingPoseProps } from "./CalibrationLayout";

export type MountingMethod = "Step" | "Pose" | "Manual";

export interface MountingChoosePageProps extends MountingPoseProps {
  onSelectMethod?: (method: Lowercase<MountingMethod>, algorithm?: StepAlgorithmChoice) => void | Promise<void>;
}

const stepMethod = { id: "Step", label: "step", route: "/onboarding/mounting/step", icon: "activity" } as const;
const methods = [
  stepMethod,
  { id: "Pose", label: "pose", route: "/onboarding/mounting/auto", icon: "tracker" },
  { id: "Manual", label: "manual", route: "/onboarding/mounting/manual", icon: "sliders" },
] as const satisfies readonly { id: MountingMethod; label: string; route: OnboardingRoute; icon: IconName }[];

function MethodPreview(props: {
  t: Translate;
  method: typeof methods[number];
  motion?: GuideMotion;
  instruction: string;
  narrow: boolean;
  children: JSX.Element;
}) {
  const pauseCount = computed<number>((previous: number = 0) => reduceMotion() ? previous + 1 : previous);
  const playing = linkedSignal(() => pauseCount() === 0);
  const toggle = () => props.t(playing() ? "widget-skeleton_visualizer-pause" : "widget-skeleton_visualizer-resume");

  return (
    <View class={props.narrow ? "gap-2" : "shrink-0 flex-row items-center justify-end gap-4"}>
      <If when={props.motion}>
        {(motion) => (
          <View
            testID={`mounting-preview-${props.method.label}`}
            class={`overflow-hidden rounded-lg border border-border bg-viewport ${props.narrow ? "h-56 w-full" : "h-56 w-60"}`}
            accessible role="image" accessibilityLabel={props.instruction}
          >
            <Viewport3D t={props.t} class="h-full w-full" scene="skeleton" guideMotion={motion()} guideLoop guidePlaying={playing()} />
          </View>
        )}
      </If>
      <View class={props.narrow ? "gap-2" : "w-36 gap-2"}>
        {props.children}
        <If when={props.motion}>
          <Button
            testID={`mounting-${playing() ? "pause" : "resume"}-${props.method.label}`}
            size="lg"
            variant="ghost"
            icon={playing() ? "pause" : "play"}
            label={toggle()}
            accessibilityLabel={`${props.t(`mounting_method-${props.method.label}`)}: ${toggle()}`}
            onPress={() => playing.update((value) => !value)}
          />
        </If>
      </View>
    </View>
  );
}

export function MountingChoosePage(props: MountingChoosePageProps) {
  const t = props.store.t;
  const selection = createCalibrationAction();
  const arms = createGuideArms(props);
  const width = signal(0);
  const stacked = () => width() < 740;

  const choosingStep = signal(false);

  function showMethods() {
    selection.error.set(null);
    choosingStep.set(false);
  }

  async function choose(method: typeof methods[number], algorithm?: StepAlgorithmChoice) {
    if (method.id === "Step" && !algorithm) {
      selection.error.set(null);
      choosingStep.set(true);
      return;
    }
    const saved = await selection.run(
      () => props.onSelectMethod?.(method.label, algorithm),
      t("calibration-mounting-select_error"),
    );
    if (!saved) return;
    choosingStep.set(false);
    props.router.navigate(method.route);
  }

  function instruction(method: MountingMethod) {
    switch (method) {
      case "Step": return t("step_mounting-motion-Step-description");
      case "Pose": return poseInstruction(t, arms(), props.mountingFeet);
      case "Manual": return t("onboarding-manual_mounting-description");
    }
  }

  return (
    <CalibrationLayout wide title={t("onboarding-choose_mounting")} description={t("mounting_method-preparation")}>
      <Card class="gap-0 p-0" onLayout={({ bounds }) => width.set(bounds.size.width)}>
        <Each of={methods} key={(method) => method.id}>
          {(method) => (
            <View class={`min-w-0 gap-4 px-4 ${stacked() ? "" : "flex-row items-center"} ${method().id === "Step" ? "" : "border-t border-border"} ${stacked() || method().id === "Manual" ? "py-4" : "py-1"}`}>
              <View class={stacked() ? "gap-2" : "min-w-0 flex-1 gap-2"}>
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
              <MethodPreview
                t={t}
                method={method()}
                motion={method().id === "Pose" ? poseMotion(arms(), props.mountingFeet) : method().id === "Step" ? "Step" : undefined}
                instruction={instruction(method().id)}
                narrow={width() < 464}
              >
                <Button
                  testID={`mounting-choose-${method().label}`}
                  variant={method().id === "Step" ? "primary" : "secondary"}
                  size="lg"
                  class="min-h-12 font-semibold"
                  label={t("mounting_method-select")}
                  accessibilityLabel={t(`mounting_method-${method().label}`)}
                  accessibilityHint={instruction(method().id)}
                  disabled={selection.busy()}
                  onPress={() => { void choose(method()); }}
                />
              </MethodPreview>
            </View>
          )}
        </Each>
      </Card>
      <CalibrationError message={choosingStep() ? null : selection.error()} />
      <Dialog
        class="w-[92%] max-w-lg max-h-[90%]"
        animation="fade"
        open={choosingStep()}
        closeOnEscape={!selection.busy()}
        closeOnBackdropPress={!selection.busy()}
        onOpenChange={({ open }) => { if (!open) showMethods(); }}
        accessibilityLabel={t("settings-general-step_mounting_algorithm")}
      >
        <StepAlgorithmSelector t={t} busy={selection.busy()} error={selection.error()}
          onChoose={(algorithm) => { void choose(stepMethod, algorithm); }} onBack={showMethods} />
      </Dialog>
      <If when={props.alonePage}>
        <Button class="self-start" icon="arrow-left" label={t("onboarding-previous_step")} onPress={() => goBack(props, "/")} />
      </If>
    </CalibrationLayout>
  );
}
