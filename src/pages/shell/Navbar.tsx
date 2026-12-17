import { computed, Scroll, signal, Text, View } from "nsh";
import type { AppRouter, RouteId, Translate } from "../../store";
import { Button, Icon, Sheet, type IconName } from "../../ui";

interface Destination {
  route: RouteId;
  label: string;
  icon: IconName;
  shortLabelKey?: string;
  match?: string;
}

const home: Destination = { route: "/", label: "navbar-home", icon: "home" };
const checklist: Destination = { route: "/checklist", label: "tracking_checklist", shortLabelKey: "navbar-checklist", icon: "checklist" };
const settings: Destination = { route: "/settings", label: "navbar-settings", icon: "settings", match: "/settings/" };
const vrMode: Destination = { route: "/vr-mode", label: "navbar-vr_mode", icon: "activity" };
const setup: readonly Destination[] = [
  { route: "/onboarding/trackers-assign", label: "navbar-trackers_assign", icon: "tracker" },
  { route: "/onboarding/mounting/choose", label: "navbar-mounting", icon: "reset", match: "/onboarding/mounting/" },
  { route: "/onboarding/body-proportions/scaled", label: "navbar-body_proportions", icon: "ruler", match: "/onboarding/body-proportions/" },
  { route: "/onboarding/add-trackers", label: "navbar-connect_trackers", icon: "wifi", match: "/onboarding/connect-trackers" },
];
const desktopLinks = [home, ...setup];
const compactLinks = [home, checklist, vrMode, settings];

function isActive(route: RouteId, item: Destination) {
  return route === item.route || (item.match !== undefined && route.startsWith(item.match))
    || (item.route === "/onboarding/add-trackers" && route === "/onboarding/dongle")
    || (item === home && (route.startsWith("/tracker/") || route.startsWith("/dongle/")));
}

export interface NavbarProps {
  router: AppRouter;
  t: Translate;
  compact?: boolean;
  onMotionSession?: () => void;
}

const railButton = "h-auto min-h-16 w-full flex-col gap-1.5 px-1.5 py-2.5";
const railLabel = "w-full text-center text-(length:--type-xs) leading-tight";

function RailLink(props: Pick<NavbarProps, "router" | "t"> & { destination: Destination; alonePage?: boolean }) {
  const active = () => isActive(props.router.route(), props.destination);
  return (
    <Button
      testID={`nav-${props.destination.route}`}
      role="link" variant="ghost" selected={active()} size="sm"
      accessibilityLabel={props.t(props.destination.label)}
      class={`${railButton} ${active() ? "bg-primary/20" : ""}`}
      onPress={() => props.router.navigate(props.destination.route, props.alonePage ? { alonePage: true } : undefined)}
    >
      <Icon name={props.destination.icon} size={22} tone={active() ? "primary" : "muted-foreground"} />
      <Text class={`${railLabel} ${active() ? "font-semibold text-foreground" : "text-muted-foreground"}`}>
        {props.t(props.destination.label)}
      </Text>
    </Button>
  );
}

/** Persistent route links, with setup pages gathered into a bottom sheet on narrow surfaces. */
export function Navbar(props: NavbarProps) {
  const more = signal(false);
  const route = () => props.router.route();
  const setupActive = computed(() => setup.some((item) => isActive(route(), item)));

  return (
    <If when={props.compact} else={(
      <View testID="desktop-navbar" class="w-24 shrink-0 gap-2">
        <Scroll class="min-h-0 flex-1" contentClass="gap-2">
          <Each of={desktopLinks} key={(item) => item.route}>
            {(item) => <RailLink destination={item()} alonePage={item().route.startsWith("/onboarding/")} router={props.router} t={props.t} />}
          </Each>
          <If when={props.onMotionSession}>
            <Button
              testID="nav-recordings" variant="ghost" size="sm" class={railButton}
              accessibilityLabel={props.t("motion-title")} onPress={props.onMotionSession}
            >
              <Icon name="play" size={22} tone="muted-foreground" />
              <Text class={`${railLabel} text-muted-foreground`}>{props.t("navbar-recordings")}</Text>
            </Button>
          </If>
        </Scroll>
        <View class="mt-auto shrink-0">
          <RailLink destination={settings} router={props.router} t={props.t} />
        </View>
      </View>
    )}>
      <View testID="compact-navbar" class="flex-row items-center border-t border-border bg-background px-1 pt-1 pb-[env(safe-area-inset-bottom)]">
        <Each of={compactLinks} key={(item) => item.route}>
          {(item) => (
            <Button
              testID={`nav-${item().route}`}
              role="link"
              variant={isActive(route(), item()) ? "secondary" : "ghost"}
              selected={isActive(route(), item())}
              accessibilityLabel={props.t(item().label)}
              class="min-h-12 min-w-12 flex-1 flex-col gap-1 px-1"
              size="sm"
              onPress={() => props.router.navigate(item().route)}
            >
              <Icon name={item().icon} />
              <Text class="max-w-full truncate text-center text-(length:--type-xs)">{props.t(item().shortLabelKey ?? item().label)}</Text>
            </Button>
          )}
        </Each>
        <Button
          variant={setupActive() ? "secondary" : "ghost"}
          selected={setupActive() || more()}
          accessibilityLabel={props.t("navbar-more")}
          class="min-h-12 min-w-12 flex-1 flex-col gap-1 px-1"
          size="sm"
          onPress={() => more.set(true)}
        >
          <Icon name="more" />
          <Text class="text-(length:--type-xs)">{props.t("navbar-more")}</Text>
        </Button>
      </View>
      <Sheet open={more()} onOpenChange={({ open }) => more.set(open)} accessibilityLabel={props.t("navbar-more")} closeOnSwipe>
        <Text role="header" class="font-semibold">{props.t("navbar-more")}</Text>
        <Each of={setup} key={(item) => item.route}>
          {(item) => (
            <Button
              testID={`nav-${item().route}`}
              role="link"
              selected={isActive(route(), item())}
              variant={isActive(route(), item()) ? "secondary" : "ghost"}
              class="min-h-12 justify-start"
              label={props.t(item().label)}
              icon={item().icon}
              onPress={() => {
                more.set(false);
                props.router.navigate(item().route, { alonePage: true });
              }}
            />
          )}
        </Each>
        <If when={props.onMotionSession}>
          <Button
            testID="nav-recordings" variant="ghost" class="min-h-12 justify-start"
            label={props.t("motion-title")} icon="play"
            onPress={() => {
              more.set(false);
              props.onMotionSession?.();
            }}
          />
        </If>
      </Sheet>
    </If>
  );
}
