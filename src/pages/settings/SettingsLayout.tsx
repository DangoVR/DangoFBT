import { computed, Scroll, Text, View, type JSX } from "nsh";
import { QuickSearchDialog, type SettingsDestinationRoute } from "../../components/QuickSearchDialog";
import {
  getPlatformCapabilities,
  hasDesktopMaintenanceFeatures,
  isSettingsRouteSupported,
  type PlatformCapabilities,
} from "../../lib/platformCapabilities";
import type { AppRouter, SettingsRoute, Translate } from "../../store";
import {
  Button,
  createResizablePaneWidth,
  Icon,
  IconButton,
  PaneResizeHandle,
  Select,
  SETTINGS_SIDEBAR_CONTENT_RESERVE_PX,
  SETTINGS_SIDEBAR_DEFAULT_WIDTH,
  SETTINGS_SIDEBAR_MAX_WIDTH,
  SETTINGS_SIDEBAR_MIN_WIDTH,
  SidebarLink,
  type IconName,
} from "../../ui";

export interface SettingsLayoutProps {
  router: AppRouter;
  route: SettingsRoute;
  t: Translate;
  developerMode?: boolean;
  sidebarWidth?: number;
  onSidebarWidthChange?: (width: number) => void;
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
      { route: "/settings/continuous-calibration", titleKey: "settings-sidebar-continuous_calibration", icon: "lock" },
      { route: "/settings/trackers", titleKey: "settings-sidebar-trackers", icon: "wrench" },
      { route: "/settings/remote-receivers", titleKey: "hid-forward-title", icon: "radio" },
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
      { route: "/settings/diagnostics", titleKey: "settings-sidebar-diagnostics", icon: "activity" },
      { route: "/settings/firmware-tool", titleKey: "settings-sidebar-firmware-tool", icon: "wrench" },
      { route: "/settings/vrc-warnings", titleKey: "settings-sidebar-vrc_warnings", icon: "alert-triangle" },
      { route: "/settings/maintenance", titleKey: "settings-sidebar-maintenance", icon: "wrench" },
      { route: "/settings/plugins", titleKey: "settings-sidebar-plugins", icon: "plug" },
      { route: "/settings/advanced", titleKey: "settings-utils-advanced", icon: "bug" },
    ],
  },
];

export interface SettingsNavItem {
  readonly route: SettingsRoute;
  readonly titleKey: string;
  readonly icon: IconName;
}

function aboutItemFor(capabilities: PlatformCapabilities): SettingsNavItem {
  return {
    route: "/settings/about",
    titleKey: capabilities.appUpdateCheck ? "settings-sidebar-about_updates" : "settings-sidebar-about",
    icon: "info",
  };
}

function maintenanceItemFor(capabilities: PlatformCapabilities): SettingsNavItem {
  return {
    route: "/settings/maintenance",
    titleKey: hasDesktopMaintenanceFeatures(capabilities)
      ? "settings-sidebar-maintenance"
      : (capabilities.configBackupExport
          ? "settings-maintenance-backup-title"
          : "settings-maintenance-backup-mobile_title"),
    icon: "wrench",
  };
}

function resolveNavItem(item: SettingsNavItem, capabilities: PlatformCapabilities): SettingsNavItem {
  return item.route === "/settings/maintenance" ? maintenanceItemFor(capabilities) : item;
}

/** Returns the ordered settings sections supported on the active platform. */
export function getOrderedSettingsSections(
  capabilities: PlatformCapabilities = getPlatformCapabilities(),
): readonly SettingsNavItem[] {
  return [
    ...SIDEBAR_GROUPS.flatMap((group) =>
      group.items
        .filter((item) => isSettingsRouteSupported(item.route, capabilities))
        .map((item) => resolveNavItem(item, capabilities)),
    ),
    aboutItemFor(capabilities),
  ];
}

const ROUTE_META = new Map<SettingsRoute, SettingsNavItem>(
  SIDEBAR_GROUPS.flatMap((group) => group.items.map((item) => [item.route, item] as const)),
);

/** Keep the content mounted while the 800px desktopShell breakpoint switches between dropdown and sidebar. */
export function SettingsLayout(props: SettingsLayoutProps) {
  const wide = () => !props.router.breakpoints().compactShell;
  const capabilities = getPlatformCapabilities();
  const aboutItem = aboutItemFor(capabilities);
  const visibleGroups = SIDEBAR_GROUPS
    .map((group) => ({
      ...group,
      items: group.items
        .filter((item) => isSettingsRouteSupported(item.route, capabilities))
        .map((item) => resolveNavItem(item, capabilities)),
    }))
    .filter((group) => group.items.length > 0);
  const sectionItems = computed(() => [
    ...visibleGroups.flatMap((group) => group.items.map((item) => ({
      value: item.route as SettingsDestinationRoute,
      title: props.t(item.titleKey),
    }))),
    { value: "/onboarding/home" as SettingsDestinationRoute, title: props.t("navbar-onboarding") },
    { value: aboutItem.route as SettingsDestinationRoute, title: props.t(aboutItem.titleKey) },
  ]);
  const currentMeta = computed(() =>
    props.route === aboutItem.route ? aboutItem : ROUTE_META.get(props.route),
  );
  const orderedSections = getOrderedSettingsSections(capabilities);
  const currentIndex = computed(() => orderedSections.findIndex((item) => item.route === props.route));
  const prevSection = computed(() => {
    const idx = currentIndex();
    return idx > 0 ? orderedSections[idx - 1] : null;
  });
  const nextSection = computed(() => {
    const idx = currentIndex();
    return idx >= 0 && idx + 1 < orderedSections.length ? orderedSections[idx + 1] : null;
  });
  const navigate = (route: SettingsDestinationRoute, options?: { highlight?: string }) =>
    props.router.navigate(route, options);
  let sidebarOnRight = false;
  const sidebarPane = createResizablePaneWidth({
    controlledWidth: () => props.sidebarWidth,
    bounds: {
      defaultWidth: SETTINGS_SIDEBAR_DEFAULT_WIDTH,
      minWidth: SETTINGS_SIDEBAR_MIN_WIDTH,
      maxWidth: SETTINGS_SIDEBAR_MAX_WIDTH,
      reservePx: SETTINGS_SIDEBAR_CONTENT_RESERVE_PX,
    },
    onCommit: (width) => props.onSidebarWidthChange?.(width),
  });

  return (
    <View
      testID="settings-layout"
      class={wide() ? "min-h-0 flex-1 flex-row" : "min-h-0 flex-1"}
      onLayout={({ bounds }) => sidebarPane.setContainerWidth(bounds.size.width)}
    >
      <If when={wide()} else={(
        <View class="shrink-0 flex-row items-center gap-1.5 border-b border-border px-2.5 py-1.5">
          <IconButton
            testID="settings-section-prev"
            size="sm"
            icon="chevron-left"
            disabled={!prevSection()}
            accessibilityLabel={props.t("settings-section-prev")}
            onPress={() => {
              const target = prevSection();
              if (target) navigate(target.route);
            }}
          />
          <Select
            testID="settings-section-select"
            size="sm"
            class="min-w-0 flex-1"
            accessibilityLabel={props.t("settings-section-select")}
            items={sectionItems()}
            value={props.route}
            onChange={({ value }) => {
              const next = sectionItems().find((entry) => entry.value === value);
              if (next) navigate(next.value);
            }}
          />
          <IconButton
            testID="settings-section-next"
            size="sm"
            icon="chevron-right"
            disabled={!nextSection()}
            accessibilityLabel={props.t("settings-section-next")}
            onPress={() => {
              const target = nextSection();
              if (target) navigate(target.route);
            }}
          />
        </View>
      )}>
        <View
          testID="settings-sidebar"
          style={{ width: sidebarPane.width() }}
          class="min-h-0 shrink-0 bg-background"
          onLayout={({ bounds }) => {
            sidebarOnRight = bounds.origin.x > 0;
          }}
        >
          <View class="shrink-0 p-3 pb-2">
            <QuickSearchDialog
              t={props.t}
              developerMode={props.developerMode}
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
            <Each of={visibleGroups} key={(group) => group.id}>
              {(group) => (
                <View class="gap-1">
                  <Text class="px-2 pt-1 text-(length:--type-xs) font-semibold text-foreground/85">{props.t(group().labelKey)}</Text>
                  <Each of={group().items} key={(item) => item.route}>
                    {(item) => (
                      <SidebarLink
                        testID={`settings-nav-${item().route.replace(/\//g, "-")}`}
                        label={props.t(item().titleKey)}
                        selected={props.route === item().route}
                        onPress={() => navigate(item().route)}
                      />
                    )}
                  </Each>
                  <If when={group().id === "utils"}>
                    <SidebarLink
                      testID="settings-nav--onboarding-home"
                      label={props.t("navbar-onboarding")}
                      onPress={() => props.router.navigate("/onboarding/home", { alonePage: false })}
                    />
                  </If>
                </View>
              )}
            </Each>
            <View class="border-t border-border pt-2">
              <SidebarLink
                testID="settings-nav--settings-about"
                label={props.t(aboutItem.titleKey)}
                selected={props.route === aboutItem.route}
                onPress={() => navigate(aboutItem.route)}
              />
            </View>
          </Scroll>
        </View>
        <PaneResizeHandle
          testID="settings-sidebar-resize-handle"
          label={props.t("settings-sidebar-resize")}
          class="border-e border-border bg-background"
          getStartWidth={sidebarPane.width}
          clampWidth={sidebarPane.clamp}
          widthDelta={(dx) => (sidebarOnRight ? -dx : dx)}
          onDrag={sidebarPane.onDrag}
          onCommit={sidebarPane.onCommit}
          onCancel={sidebarPane.onCancel}
          onReset={sidebarPane.onReset}
        />
      </If>
      <View class={wide() ? "min-h-0 min-w-0 flex-1 gap-3 p-4" : "min-h-0 min-w-0 flex-1 gap-2 px-2.5 pt-2 pb-1"}>
        <If when={wide()}>
          <View class="flex-row items-center gap-3">
            <If when={currentMeta()}>
              {(meta) => (
                <View class="size-9 shrink-0 items-center justify-center rounded-full bg-primary">
                  <Icon name={meta().icon} size={18} tone="primary-foreground" />
                </View>
              )}
            </If>
            <Text testID="settings-section-heading" class="text-(length:--type-xl) font-semibold text-foreground" role="header">
              {sectionItems().find((entry) => entry.value === props.route)?.title}
            </Text>
          </View>
        </If>
        {props.children}
      </View>
    </View>
  );
}
