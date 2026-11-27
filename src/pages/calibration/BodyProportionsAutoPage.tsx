import { Text, View } from "nsh";
import { Badge, Button, Card } from "../../ui";
import { CalibrationLayout, goBack, type CalibrationPageProps } from "./CalibrationLayout";

/** AutoBone is protocol-reserved but unavailable in the Phase 1 server. */
export function BodyProportionsAutoPage(props: CalibrationPageProps) {
  return (
    <CalibrationLayout title={props.store.t("onboarding-automatic_proportions-title")}>
      <Card>
        <Badge class="self-start" label={props.store.t("settings-stay_aligned-unavailable")} status="info" />
        <Text class="text-foreground">{props.store.t("calibration-autobone-unavailable_desc")}</Text>
        <Text class="text-muted-foreground">{props.store.t("calibration-autobone-alternative")}</Text>
        <View class="flex-row flex-wrap gap-2">
          <Button variant="primary" label={props.store.t("calibration-autobone-scaled")} onPress={() => props.router.navigate("/onboarding/body-proportions/scaled")} />
          <Button label={props.store.t("onboarding-user_height-manual-proportions")} onPress={() => props.router.navigate("/onboarding/body-proportions/manual")} />
        </View>
      </Card>
      <If when={props.onBack}>
        <Button class="self-start" icon="arrow-left" label={props.store.t("onboarding-previous_step")} onPress={() => goBack(props, "/onboarding/body-proportions/manual")} />
      </If>
    </CalibrationLayout>
  );
}
