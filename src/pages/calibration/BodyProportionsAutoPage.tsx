import { Text, View } from "nsh";
import { Badge, Button, Card } from "../../ui";
import { CalibrationLayout, goBack, type CalibrationPageProps } from "./CalibrationLayout";

/** AutoBone is protocol-reserved but unavailable in the Phase 1 server. */
export function BodyProportionsAutoPage(props: CalibrationPageProps) {
  return (
    <CalibrationLayout title={props.store.t("onboarding-automatic_proportions-title")}>
      <Card>
        <Badge class="self-start" label="Unavailable" status="info" />
        <Text class="text-foreground">The Phase 1 server-rewrite compatibility layer can report AutoBone availability, but it does not run AutoBone. Pose recording and full multi-epoch optimization are planned for Phase 2.</Text>
        <Text class="text-muted-foreground">Scale the skeleton using your height, or adjust individual measurements manually.</Text>
        <View class="flex-row flex-wrap gap-2">
          <Button variant="primary" label="Scaled proportions" onPress={() => props.router.navigate("/onboarding/body-proportions/scaled")} />
          <Button label={props.store.t("onboarding-user_height-manual-proportions")} onPress={() => props.router.navigate("/onboarding/body-proportions/manual")} />
        </View>
      </Card>
      <If when={props.onBack}>
        <Button class="self-start" icon="arrow-left" label={props.store.t("onboarding-previous_step")} onPress={() => goBack(props, "/onboarding/body-proportions/manual")} />
      </If>
    </CalibrationLayout>
  );
}
