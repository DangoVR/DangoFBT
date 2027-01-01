import { computed, LayoutAnimation, reduceMotion, Scroll, signal, Text, View } from "nsh";
import { Button, Icon, IconButton, Progress, RichLocalizedText, Tooltip } from "../../ui";
import { ChecklistFixButton } from "./ChecklistStepCard";
import { checklistLinks, readChecklist, sessionMuteLabel, setSessionMute, type ChecklistProps } from "./checklist";

export interface ChecklistSidebarWidgetProps extends ChecklistProps {
  collapsed?: boolean;
  onCollapsedChange?: (collapsed: boolean) => void;
}

/** Shows the setup timeline, the next available action, and overall readiness. */
export function ChecklistSidebarWidget(props: ChecklistSidebarWidgetProps) {
  const report = computed(() => readChecklist(props));
  const localCollapsed = signal(false);
  const collapsed = () => props.collapsed ?? localCollapsed();
  const collapseLabel = () => props.store.t(collapsed() ? "tracking_checklist-expand" : "tracking_checklist-collapse");
  const summary = computed(() => {
    const current = report();
    if (current.checking) return props.store.t("tracking_checklist-checking");
    const key = current.required ? "tracking_checklist-status-incomplete"
      : current.remaining ? "tracking_checklist-status-partial" : "tracking_checklist-status-complete";
    return props.store.t(key, { count: current.remaining });
  });

  function animateTimeline() {
    if (!reduceMotion()) LayoutAnimation.configureNext(LayoutAnimation.create(120, "easeOut", "opacity"));
  }

  function toggleCollapsed() {
    animateTimeline();
    const next = !collapsed();
    if (props.onCollapsedChange) props.onCollapsedChange(next);
    else localCollapsed.set(next);
  }

  return (
    <View testID="checklist-sidebar" class={collapsed() ? "shrink-0 gap-2" : "min-h-0 flex-1 gap-2"}>
      <View class="shrink-0 flex-row items-center gap-1.5 pb-1">
        <Text role="header" class="min-w-0 flex-1 font-semibold text-foreground">{props.store.t("tracking_checklist")}</Text>
        <IconButton
          size="sm" icon="wrench" accessibilityLabel={props.store.t("tracking_checklist-settings")}
          tooltip={<Tooltip label={props.store.t("tracking_checklist-settings")} />}
          onPress={() => props.router.navigate("/settings/checklist")}
        />
        <IconButton
          testID="checklist-toggle"
          size="sm" icon={collapsed() ? "chevron-down" : "close"} accessibilityLabel={collapseLabel()}
          tooltip={<Tooltip label={collapseLabel()} />}
          onPress={toggleCollapsed}
        />
      </View>
      <If when={!collapsed() && !report().checking}>
        <Scroll class="min-h-0 flex-1">
          <View class="relative">
            <View class="absolute start-[9.5px] top-3 bottom-3 border-l border-dashed border-border" />
            <Each of={report().active} key={(row) => row.step.id}>
              {(row) => {
                const done = () => row().status === "clear";
                const next = () => row().step.id === report().next?.step.id;
                const outputWarning = () => row().status === "warning";
                return (
                  <View class="flex-row items-start gap-2.5 py-2">
                    <View class={`size-5 shrink-0 items-center justify-center rounded-full border ${
                      outputWarning() ? "border-warning bg-card" : done() ? "border-primary bg-primary" : next() ? "border-primary bg-card" : "border-border bg-card"
                    }`}>
                      <If when={done()} else={(
                        <If when={outputWarning()} else={<If when={next()}><View class="size-2 rounded-full bg-primary" /></If>}>
                          <Icon name="alert-triangle" size={13} tone="warning" />
                        </If>
                      )}>
                        <Icon name="check" size={12} tone="primary-foreground" />
                      </If>
                    </View>
                    <View class="min-w-0 flex-1 gap-2">
                      <RichLocalizedText
                        class={next() || outputWarning() ? "text-(length:--type-sm) font-semibold text-foreground" : done() ? "text-(length:--type-sm) text-foreground" : "text-(length:--type-sm) text-muted-foreground"}
                        spans={props.store.tRich(row().step.title)}
                      />
                      <If when={next() || outputWarning()}>
                        <RichLocalizedText
                          class="text-(length:--type-sm) text-muted-foreground"
                          spans={props.store.tRich(row().step.description, row().step.descriptionArgs)}
                          externalLinks={checklistLinks}
                        />
                        <View class="flex-row flex-wrap items-start gap-1">
                          <ChecklistFixButton
                            store={props.store}
                            router={props.router}
                            step={row().step}
                            onEnableSteamVrDriver={props.onEnableSteamVrDriver}
                            onDisableSteamVrHands={props.onDisableSteamVrHands}
                            onRequestAndroidNotificationPermission={props.onRequestAndroidNotificationPermission}
                            onTriggerMountingCalibration={props.onTriggerMountingCalibration}
                            primary={!outputWarning()}
                          />
                          <If when={row().step.ignorable}>
                            <Button
                              testID={`checklist-sidebar-ignore-${row().step.id}`}
                              variant="secondary" size="sm" label={props.store.t(sessionMuteLabel(row(), true))}
                              accessibilityLabel={`${props.store.t(sessionMuteLabel(row(), true))}: ${props.store.t(row().step.title)}`}
                              onPress={() => {
                                animateTimeline();
                                setSessionMute(props.store, row().step, true);
                              }}
                            />
                          </If>
                        </View>
                      </If>
                    </View>
                  </View>
                );
              }}
            </Each>
          </View>
        </Scroll>
      </If>
      <View class="mt-auto shrink-0 gap-3 border-t border-border/60 pt-3">
        <View class="flex-row items-center gap-2.5">
          <View class="size-5 shrink-0 items-center justify-center rounded-full bg-secondary">
            <View class={`size-2.5 rounded-full ${report().checking ? "bg-muted-foreground"
              : report().required ? "bg-destructive" : report().remaining ? "bg-warning" : "bg-success"}`} />
          </View>
          <Text class="min-w-0 flex-1 text-(length:--type-sm) font-semibold leading-snug text-foreground">{summary()}</Text>
          <IconButton
            testID="checklist-open-page"
            size="sm" icon="arrow-right" accessibilityLabel={props.store.t("tracking_checklist")}
            tooltip={<Tooltip label={props.store.t("tracking_checklist")} />}
            onPress={() => props.router.navigate("/checklist")}
          />
        </View>
        <Progress
          value={report().checking ? 0 : report().active.length ? 100 * (1 - report().remaining / report().active.length) : 100}
          accessibilityLabel={props.store.t("tracking_checklist")}
        />
      </View>
    </View>
  );
}
