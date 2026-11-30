import { computed, Scroll, Text, View, type JSX } from "nsh";
import { QuickSearchDialog, SETTINGS_SEARCH_DESTINATIONS, type SettingsDestinationRoute } from "../../components/QuickSearchDialog";
import type { AppRouter, SettingsRoute, Translate } from "../../store";
import { Button, Icon, Select, type IconName } from "../../ui";

export interface SettingsLayoutProps {
  router: AppRouter;
  route: SettingsRoute;
  t: Translate;
  children?: JSX.Element;
}

interface SettingsNavGroup {
  readonly id: string;
  readonly labelKey: string;
  readonly items: readonly { readonly route: SettingsRoute; readonly titleKey: string; readonly icon: IconName }[];
}

const SIDEBAR_GROUPS: readonly SettingsNavGroup[] = [
  {
    id: "general",
    labelKey: "settings-sidebar-general",
    items: [
      { route: "/settings/tracking", titleKey: "settings-sidebar-tracking", icon: "activity" },
      { route: "/settings/resets", titleKey: "settings-sidebar-resets", icon: "reset" },
      { route: "/settings/stay-aligned", titleKey: "settings-sidebar-stay_aligned", icon: "lock" },
      { route: "/settings/trackers", titleKey: "settings-sidebar-trackers", icon: "wrench" },
      { route: "/settings/keybinds", titleKey: "settings-sidebar-keybinds", icon: "keyboard" },
      { route: "/settings/profiles", titleKey: "settings-sidebar-profiles", icon: "user" },
    ],
  },
  {
    id: "interface",
    labelKey: "settings-sidebar-interface",
    items: [
      { route: "/settings/appearance", titleKey: "settings-interface-appearance", icon: "layout-grid" },
      { route: "/settings/behavior", titleKey: "settings-interface-behavior", icon: "sliders" },
      { route: "/settings/home", titleKey: "settings-sidebar-home", icon: "home" },
      { route: "/settings/checklist", titleKey: "settings-sidebar-checklist", icon: "checklist" },
    ],
  },
  {
    id: "outputs",
    labelKey: "settings-sidebar-outputs",
    items: [
      { route: "/settings/routing", titleKey: "settings-routing", icon: "router" },
      { route: "/settings/driver", titleKey: "settings-sidebar-driver", icon: "headset" },
      { route: "/settings/osc/vrchat", titleKey: "settings-sidebar-vrchat_osc", icon: "wifi" },
      { route: "/settings/osc/vmc", titleKey: "settings-sidebar-osc_vmc", icon: "activity" },
    ],
  },
  {
    id: "utils",
    labelKey: "settings-sidebar-utils",
    items: [
      { route: "/settings/serial", titleKey: "settings-serial", icon: "usb" },
      { route: "/settings/logs", titleKey: "settings-logs", icon: "info" },
      { route: "/settings/firmware-tool", titleKey: "settings-sidebar-firmware-tool", icon: "wrench" },
      { route: "/settings/vrc-warnings", titleKey: "settings-sidebar-vrc_warnings", icon: "alert-triangle" },
      { route: "/settings/advanced", titleKey: "settings-utils-advanced", icon: "bug" },
    ],
  },
];

const ROUTE_META = new Map(
  SIDEBAR_GROUPS.flatMap((group) => group.items.map((item) => [item.route, item] as const)),
);

/** Keep the content mounted while the 900px shared breakpoint changes navigation. */
export function SettingsLayout(props: SettingsLayoutProps) {
  const wide = () => props.router.breakpoints().settingsTwoColumn;
  const destinations = computed(() => SETTINGS_SEARCH_DESTINATIONS.map((entry) => ({
    value: entry.route,
    title: props.t(entry.titleKey),
  })));
  const currentMeta = computed(() => ROUTE_META.get(props.route));
  const navigate = (route: SettingsDestinationRoute) => props.router.navigate(route);

  return (
    <View testID="settings-layout" class={wide() ? "min-h-0 flex-1 flex-row" : "min-h-0 flex-1"}>
      <If when={wide()} else={(
        <View class="shrink-0 border-b border-border p-3">
          <Select testID="settings-section-select" accessibilityLabel={props.t("settings-section-select")} items={destinations()} value={props.route}
            onChange={({ value }) => {
              const next = destinations().find((entry) => entry.value === value);
              if (next) navigate(next.value);
            }} />
        </View>
      )}>
        <View class="w-56 min-h-0 shrink-0 border-r border-border bg-background">
          <View class="shrink-0 p-3 pb-2">
            <QuickSearchDialog
              t={props.t}
              navigate={navigate}
              bindShortcut={false}
              renderTrigger={(openSearch, shortcutLabel) => (
                <Button
                  testID="settings-sidebar-search"
                  variant="secondary" size="sm"
                  class="w-full min-w-0 justify-between gap-2 overflow-hidden rounded-lg bg-secondary/70 px-2.5"
                  accessibilityLabel={props.t("settings-sidebar-search")}
                  onPress={openSearch}
                >
                  <View class="min-w-0 flex-1 flex-row items-center gap-2">
                    <Icon name="search" size={14} tone="muted-foreground" />
                    <Text class="min-w-0 flex-1 truncate text-(length:--type-xs) text-muted-foreground">{props.t("titlebar-search")}</Text>
                  </View>
                  <If when={shortcutLabel}>
                    <View class="shrink-0 rounded bg-background/70 px-1.5 py-0.5">
                      <Text class="font-mono text-(length:--type-xs) text-muted-foreground">{shortcutLabel}</Text>
                    </View>
                  </If>
                </Button>
              )}
            />
          </View>
          <Scroll class="min-h-0 flex-1" contentClass="gap-4 px-3 pb-3">
            <Each of={SIDEBAR_GROUPS} key={(group) => group.id}>
              {(group) => (
                <View class="gap-1">
                  <Text class="px-2 pt-1 text-(length:--type-xs) font-semibold text-foreground/85">{props.t(group().labelKey)}</Text>
                  <Each of={group().items} key={(item) => item.route}>
                    {(item) => {
                      const active = () => props.route === item().route;
                      return (
                        <Button
                          testID={`settings-nav-${item().route.replace(/\//g, "-")}`}
                          role="link"
                          variant={active() ? "secondary" : "ghost"}
                          size="sm"
                          selected={active()}
                          class={active()
                            ? "w-full justify-start rounded-lg bg-secondary px-2.5"
                            : "w-full justify-start rounded-lg px-2.5 text-muted-foreground"}
                          onPress={() => navigate(item().route)}
                        >
                          <Text class={active() ? "truncate text-(length:--type-sm) font-medium text-foreground" : "truncate text-(length:--type-sm) text-muted-foreground"}>
                            {props.t(item().titleKey)}
                          </Text>
                        </Button>
                      );
                    }}
                  </Each>
                  <If when={group().id === "utils"}>
                    <Button
                      testID="settings-nav--onboarding-home"
                      role="link"
                      variant="ghost"
                      size="sm"
                      class="w-full justify-start rounded-lg px-2.5 text-muted-foreground"
                      onPress={() => props.router.navigate("/onboarding/home", { alonePage: false })}
                    >
                      <Text class="truncate text-(length:--type-sm) text-muted-foreground">{props.t("navbar-onboarding")}</Text>
                    </Button>
                  </If>
                </View>
              )}
            </Each>
          </Scroll>
        </View>
      </If>
      <View class="min-h-0 min-w-0 flex-1 gap-3 p-4">
        <View class="flex-row items-center gap-3">
          <If when={currentMeta()}>
            {(meta) => (
              <View class="size-9 shrink-0 items-center justify-center rounded-full bg-primary">
                <Icon name={meta().icon} size={18} tone="primary-foreground" />
              </View>
            )}
          </If>
          <Text class="text-(length:--type-xl) font-semibold text-foreground" role="header">
            {destinations().find((entry) => entry.value === props.route)?.title}
          </Text>
        </View>
        {props.children}
      </View>
    </View>
  );
}
