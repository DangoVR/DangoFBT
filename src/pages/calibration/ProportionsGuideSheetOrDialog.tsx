import { Scroll, signal, Text, View, windowSize } from "nsh";
import type { Translate } from "../../store";
import { Button, Dialog, IconButton, Sheet, Tooltip } from "../../ui";

export type PhysicalTarget = "height" | "hip" | "knee";
export type SymptomTarget = PhysicalTarget | "game-offsets";

interface DiagnosisProps {
  t: Translate;
  showGameOffsets: boolean;
  developerMode?: boolean;
  disabled?: boolean;
  hasSliders?: boolean;
  onSelect: (target: SymptomTarget) => void;
}

export function ProportionsSymptoms(props: DiagnosisProps & { inGuide?: boolean }) {
  const symptom = (target: SymptomTarget, key: string) => (
    <Button
      testID={props.inGuide ? `guide-symptom-${target}` : target === "game-offsets" ? "scaled-game-offsets-link" : `scaled-symptom-${target}`}
      variant="secondary"
      size="sm"
      class="min-w-0 justify-start pointer-coarse:min-h-12"
      label={props.t(key)}
      disabled={props.disabled || (props.hasSliders === false && (target === "hip" || target === "knee"))}
      onPress={() => props.onSelect(target)}
    />
  );
  return (
    <View testID={props.inGuide ? "guide-symptoms-list" : "proportions-symptoms-list"} class="gap-1.5">
      {symptom("height", "calibration-height-symptom_1")}
      {symptom("hip", "calibration-height-symptom_2")}
      {symptom("knee", "calibration-height-symptom_3")}
      <If when={props.showGameOffsets}>{symptom("game-offsets", "calibration-height-symptom_4")}</If>
    </View>
  );
}

export function ProportionsGuideSheetOrDialog(props: DiagnosisProps) {
  const open = signal(false);
  const title = () => props.t("calibration-guide-title");
  const step = (number: number, key: string) => (
    <View class="flex-row items-start gap-3 rounded-lg bg-secondary/60 p-3">
      <Text class="text-(length:--type-sm) font-semibold tabular-nums text-primary">{number}</Text>
      <View class="min-w-0 flex-1 gap-1">
        <Text class="text-(length:--type-sm) font-semibold text-foreground">{props.t(`${key}-title`)}</Text>
        <Text class="text-(length:--type-xs) text-muted-foreground">{props.t(key)}</Text>
      </View>
    </View>
  );
  const content = () => (
    <>
      <View class="shrink-0 flex-row items-center gap-2">
        <Text role="header" class="min-w-0 flex-1 text-(length:--type-lg) font-semibold text-foreground">{title()}</Text>
        <IconButton testID="proportions-guide-close" icon="close" variant="ghost" class="pointer-coarse:size-12"
          accessibilityLabel={props.t("onboarding-connect_tracker-close")} onPress={() => open.set(false)} />
      </View>
      <Scroll class="min-h-0 shrink" contentClass="gap-2">
        <If when={props.showGameOffsets} else={(
          <>
            {step(1, "calibration-guide-height")}
            {step(2, "calibration-guide-legs")}
            {step(3, "calibration-guide-arms")}
          </>
        )}>
          {step(1, "calibration-guide-physical")}
          {step(2, "calibration-guide-game")}
          <If when={props.developerMode === true}>
            {step(3, "calibration-guide-points")}
          </If>
        </If>
        <Text class="pt-1 text-(length:--type-xs) text-muted-foreground">{props.t("calibration-guide-advanced")}</Text>
        <Text role="header" class="pt-2 text-(length:--type-sm) font-semibold text-foreground">{props.t("calibration-height-symptoms_title")}</Text>
        <ProportionsSymptoms
          inGuide t={props.t} showGameOffsets={props.showGameOffsets} hasSliders={props.hasSliders} disabled={props.disabled}
          onSelect={(target) => {
            open.set(false);
            props.onSelect(target);
          }}
        />
      </Scroll>
    </>
  );
  return (
    <>
      <Button
        testID="proportions-guide"
        size="sm"
        icon="circle-help"
        variant="ghost"
        class="pointer-coarse:min-h-12"
        label={props.t("calibration-proportions-symptoms-btn")}
        tooltip={<Tooltip label={title()} />}
        disabled={props.disabled}
        onPress={() => open.set(true)}
      />
      <If when={windowSize().width < 800} else={(
        <Dialog open={open()} onOpenChange={(event) => open.set(event.open)} accessibilityLabel={title()} class="max-h-[90%] max-w-lg">
          {content()}
        </Dialog>
      )}>
        <Sheet open={open()} onOpenChange={(event) => open.set(event.open)} accessibilityLabel={title()}
          detents={["large"]} grabber grabberAccessibilityLabel={title()}>
          {content()}
        </Sheet>
      </If>
    </>
  );
}
