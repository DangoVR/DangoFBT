import { computed, Scroll, signal, Text, View } from "nsh";
import { Collapsible, Icon, IconButton } from "../../ui";
import { ChecklistStepCard } from "./ChecklistStepCard";
import { readChecklist, type ChecklistProps } from "./checklist";

/** Lists the native checklist in order, including inactive and muted steps. */
export function ChecklistPage(props: ChecklistProps) {
  const report = computed(() => readChecklist(props));
  const mutedOpen = signal(false);

  return (
    <Scroll class="flex-1 bg-background" testID="checklist-page">
      <View class="gap-4 p-4">
        <View class="flex-row items-center gap-3">
          <If when={props.router.canGoBack()}>
            <IconButton
              size="sm"
              icon="arrow-left"
              accessibilityLabel={props.store.t("tracker-rotation-back")}
              onPress={() => props.router.goBack()}
            />
          </If>
          <Icon name="checklist" size={20} />
          <Text role="header" class="flex-1 text-(length:--type-xl) font-semibold text-foreground">{props.store.t("tracking_checklist")}</Text>
        </View>
        <Text class="text-(length:--type-sm) text-muted-foreground">
          {report().checking ? props.store.t("tracking_checklist-checking") : report().required
            ? props.store.t("tracking_checklist-status-incomplete") : report().remaining > 0
              ? props.store.t("tracking_checklist-status-partial", { count: report().remaining })
              : props.store.t("tracking_checklist-status-complete")}
        </Text>
        <If when={!props.persistentMutedSteps || !props.onSetPersistentMute}>
          <Text class="text-(length:--type-sm) text-muted-foreground">{props.store.t("tracking_checklist-permanent_unavailable")}</Text>
        </If>
        <View class="gap-2">
          <Each of={report().active} key={(row) => row.step.id}>
            {(row) => <ChecklistStepCard
              row={row()}
              store={props.store}
              router={props.router}
              persistentMutedSteps={props.persistentMutedSteps}
              onSetPersistentMute={props.onSetPersistentMute}
              details={props.details}
              onEnableSteamVrDriver={props.onEnableSteamVrDriver}
              onDisableSteamVrHands={props.onDisableSteamVrHands}
              onRequestAndroidNotificationPermission={props.onRequestAndroidNotificationPermission}
            />}
          </Each>
        </View>
        <Collapsible open={mutedOpen()} onOpenChange={(event) => mutedOpen.set(event.open)} label={props.store.t("tracking_checklist-muted_steps", { count: report().muted.length })}>
          <If when={report().muted.length > 0} else={<Text class="text-(length:--type-sm) text-muted-foreground">{props.store.t("tracking_checklist-muted_empty")}</Text>}>
            <Each of={report().muted} key={(row) => row.step.id}>
              {(row) => <ChecklistStepCard
                row={row()}
                store={props.store}
                router={props.router}
                persistentMutedSteps={props.persistentMutedSteps}
                onSetPersistentMute={props.onSetPersistentMute}
                details={props.details}
                onEnableSteamVrDriver={props.onEnableSteamVrDriver}
                onDisableSteamVrHands={props.onDisableSteamVrHands}
                onRequestAndroidNotificationPermission={props.onRequestAndroidNotificationPermission}
              />}
            </Each>
          </If>
        </Collapsible>
      </View>
    </Scroll>
  );
}
