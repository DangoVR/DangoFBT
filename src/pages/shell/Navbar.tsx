import { computed, Scroll, signal, Text, View } from "nsh";
import type { AppRouter, RouteId, Translate } from "../../store";
import { Button, Icon, Sheet, Tooltip, type IconName } from "../../ui";

interface Destination {
  route: RouteId;
  label: string;
  icon: IconName;
  shortLabel?: string;
  match?: string;
}

const home: Destination = { route: "/", label: "navbar-home", icon: "home" };
const checklist: Destination = { route: "/checklist", label: "tracking_checklist", shortLabel: "Checklist", icon: "checklist" };
const settings: Destination = { route: "/settings", label: "navbar-settings", icon: "settings", match: "/settings/" };
const vrMode: Destination = { route: "/vr-mode", label: "VR Mode", icon: "activity" };
const setup: readonly Destination[] = [
  { route: "/onboarding/trackers-assign", label: "navbar-trackers_assign", icon: "tracker" },
  { route: "/onboarding/mounting/choose", label: "navbar-mounting", icon: "reset", match: "/onboarding/mounting/" },
  { route: "/onboarding/body-proportions/scaled", label: "navbar-body_proportions", icon: "bone", match: "/onboarding/body-proportions/" },
];
const desktopLinks = [home, checklist, ...setup, settings, vrMode];
const compactLinks = [home, checklist, vrMode, settings];

function isActive(route: RouteId, item: Destination) {
  return route === item.route || (item.match !== undefined && route.startsWith(item.match))
    || (item === home && (route.startsWith("/tracker/") || route.startsWith("/dongle/")));
}

export interface NavbarProps {
  router: AppRouter;
  t: Translate;
  compact?: boolean;
}

/** Persistent route links, with setup pages gathered into a bottom sheet on narrow surfaces. */
export function Navbar(props: NavbarProps) {
  const more = signal(false);
  const route = () => props.router.route();
  const label = (item: Destination) => item === vrMode ? item.label : props.t(item.label);
  const setupActive = computed(() => setup.some((item) => isActive(route(), item)));

  return (
    <If when={props.compact} else={(
      <Scroll testID="desktop-navbar" class="w-40 shrink-0" contentClass="gap-1 px-2">
        <Each of={desktopLinks} key={(item) => item.route}>
          {(item) => (
            <Button
              testID={`nav-${item().route}`}
              role="link"
              variant={isActive(route(), item()) ? "secondary" : "ghost"}
              selected={isActive(route(), item())}
              disabled={item() === vrMode}
              accessibilityHint={item() === vrMode ? "Available when the window is narrower than 800 points" : undefined}
              tooltip={item() === vrMode ? <Tooltip label="Available when the window is narrower than 800 points" /> : undefined}
              class="justify-start"
              size="sm"
              icon={item().icon}
              label={label(item())}
              onPress={() => props.router.navigate(item().route)}
            />
          )}
        </Each>
      </Scroll>
    )}>
      <View testID="compact-navbar" class="flex-row items-center border-t border-border bg-background px-1 pb-[env(safe-area-inset-bottom)]">
        <Each of={compactLinks} key={(item) => item.route}>
          {(item) => (
            <Button
              testID={`nav-${item().route}`}
              role="link"
              variant={isActive(route(), item()) ? "secondary" : "ghost"}
              selected={isActive(route(), item())}
              accessibilityLabel={label(item())}
              class="min-h-12 min-w-12 flex-1 flex-col gap-1 px-1"
              size="sm"
              onPress={() => props.router.navigate(item().route)}
            >
              <Icon name={item().icon} />
              <Text class="max-w-full truncate text-center text-xs">{item().shortLabel ?? label(item())}</Text>
            </Button>
          )}
        </Each>
        <Button
          variant={setupActive() ? "secondary" : "ghost"}
          selected={setupActive() || more()}
          accessibilityLabel="More navigation options"
          class="min-h-12 min-w-12 flex-1 flex-col gap-1 px-1"
          size="sm"
          onPress={() => more.set(true)}
        >
          <Icon name="more" />
          <Text class="text-xs">More</Text>
        </Button>
      </View>
      <Sheet open={more()} onOpenChange={({ open }) => more.set(open)} accessibilityLabel={props.t("navbar-onboarding")} closeOnSwipe>
        <Text role="header" class="font-semibold">{props.t("navbar-onboarding")}</Text>
        <Each of={setup} key={(item) => item.route}>
          {(item) => (
            <Button
              testID={`nav-${item().route}`}
              role="link"
              selected={isActive(route(), item())}
              variant={isActive(route(), item()) ? "secondary" : "ghost"}
              class="min-h-12 justify-start"
              label={label(item())}
              icon={item().icon}
              onPress={() => {
                more.set(false);
                props.router.navigate(item().route);
              }}
            />
          )}
        </Each>
      </Sheet>
    </If>
  );
}
