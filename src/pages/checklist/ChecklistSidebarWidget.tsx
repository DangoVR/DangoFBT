import { computed, Text, View } from "nsh";
import { Badge, Button, Progress, RichLocalizedText } from "../../ui";
import { ChecklistFixButton } from "./ChecklistStepCard";
import { readChecklist, type ChecklistProps } from "./checklist";

/** Shows the actionable count and the first unblocked recommendation. */
export function ChecklistSidebarWidget(props: ChecklistProps) {
  const report = computed(() => readChecklist(props));

  return (
    <View testID="checklist-sidebar" class="gap-3">
      <Text role="header" class="font-semibold text-foreground">{props.store.t("tracking_checklist")}</Text>
      <If when={!report().checking} else={<Text class="text-sm text-muted-foreground">Checking tracking setup…</Text>}>
        <Badge
          label={`${report().remaining} ${report().remaining === 1 ? "step" : "steps"} remaining`}
          status={report().required ? "error" : report().remaining > 0 ? "warning" : "ok"}
        />
        <Progress
          value={report().active.length ? 100 * (report().active.length - report().remaining) / report().active.length : 100}
          accessibilityLabel={props.store.t("tracking_checklist")}
        />
        <If when={report().next} else={<Text class="text-sm text-muted-foreground">{props.store.t("tracking_checklist-status-complete")}</Text>}>
          {(next) => (
            <View class="gap-2">
              <Text class="text-sm text-muted-foreground">{report().required ? "Next required step" : "Recommended next step"}</Text>
              <RichLocalizedText class="font-semibold" spans={props.store.tRich(next().step.title)} />
              <ChecklistFixButton store={props.store} router={props.router} step={next().step} primary={report().required} />
            </View>
          )}
        </If>
      </If>
      <Button
        testID="checklist-open-page"
        class="self-start"
        size="sm"
        variant="ghost"
        label={props.store.t("tracking_checklist-expand")}
        icon="arrow-right"
        onPress={() => props.router.navigate("/checklist")}
      />
    </View>
  );
}
