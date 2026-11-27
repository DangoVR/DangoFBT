import { computed, Scroll, Text, View, type JSX } from "nsh";
import { SETTINGS_SEARCH_DESTINATIONS } from "../../components/QuickSearchDialog";
import type { AppRouter, SettingsRoute, Translate } from "../../store";
import { Select, Tabs } from "../../ui";

export interface SettingsLayoutProps {
  router: AppRouter;
  route: SettingsRoute;
  t: Translate;
  children?: JSX.Element;
}

/** Keep the content mounted while the 900px shared breakpoint changes navigation. */
export function SettingsLayout(props: SettingsLayoutProps) {
  const wide = () => props.router.breakpoints().settingsTwoColumn;
  const destinations = computed(() => SETTINGS_SEARCH_DESTINATIONS.map((entry) => ({
    value: entry.route,
    title: props.t(entry.titleKey),
  })));
  const tabs = computed(() => destinations().map((entry) => ({ value: entry.value, label: entry.title })));
  const navigate = (route: SettingsRoute) => props.router.navigate(route);

  return (
    <View testID="settings-layout" class={wide() ? "min-h-0 flex-1 flex-row" : "min-h-0 flex-1"}>
      <If when={wide()} else={(
        <View class="shrink-0 border-b border-border p-3">
          <Select accessibilityLabel={props.t("settings-section-select")} items={destinations()} value={props.route}
            onChange={({ value }) => {
              const next = destinations().find((entry) => entry.value === value);
              if (next) navigate(next.value);
            }} />
        </View>
      )}>
        <Scroll class="w-48 shrink-0 border-r border-border" contentClass="p-2">
          <Tabs class="w-full" accessibilityLabel={props.t("settings-section-select")} orientation="vertical" size="sm"
            options={tabs()} value={props.route} onChange={({ value }) => navigate(value)} />
        </Scroll>
      </If>
      <View class="min-h-0 min-w-0 flex-1 gap-3 p-3">
        <Text class="text-xl font-semibold text-foreground" role="header">
          {destinations().find((entry) => entry.value === props.route)?.title}
        </Text>
        {props.children}
      </View>
    </View>
  );
}
