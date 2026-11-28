import { computed, Image, openUrl, Scroll, signal, Text, View, type JSX, type ViewRef } from "nsh";
import { currentWindow, isAvailable } from "nsh/desktop";
import logo from "../../../assets/logo.svg";
import { QuickSearchDialog } from "../../components";
import type { AppRouter, EngineStore } from "../../store";
import { Badge, Button, Icon, IconButton, Popover, Sheet, Tooltip } from "../../ui";

const TITLEBAR_HEIGHT = 42;
const PROFILE_KINDS = ["settings", "user"] as const;
type ProfileKind = typeof PROFILE_KINDS[number];

type ProfileProps = Pick<TopBarProps, "store" | "router" | "compact" | "settingsProfiles" | "userProfiles">;

export interface TopBarProps {
  store: EngineStore;
  router: AppRouter;
  compact?: boolean;
  /** Host LAN IPv4 shown on `/settings/*` pages for mobile/network reference. */
  localIp?: string | null;
  /** Profile names in the active session, supplied by the profile catalogue owner. */
  settingsProfiles?: readonly string[];
  userProfiles?: readonly string[];
  updateBanner?: JSX.Element;
}

function ProfileChoices(props: ProfileProps & { onClose: () => void; focusRef?: (view: ViewRef) => void }) {
  const pending = signal(false);
  const error = signal<string | null>(null);
  const activeName = (kind: ProfileKind) => kind === "settings"
    ? props.store.activeSettingsProfile() : props.store.activeUserProfile();
  const names = (kind: ProfileKind) => {
    const active = activeName(kind);
    const available = (kind === "settings" ? props.settingsProfiles : props.userProfiles) ?? [];
    return active != null && !available.includes(active) ? [active, ...available] : available;
  };

  async function select(kind: ProfileKind, name: string) {
    if (pending()) return;
    if (name === activeName(kind)) {
      props.onClose();
      return;
    }
    pending.set(true);
    error.set(null);
    try {
      if (kind === "settings") await props.store.switchSettingsProfile(name);
      else await props.store.switchUserProfile(name);
      props.onClose();
    } catch (cause) {
      error.set(cause instanceof Error ? cause.message : String(cause));
    } finally {
      pending.set(false);
    }
  }

  return (
    <View class="gap-2" ref={(view) => props.focusRef?.(view)} focusable={props.focusRef !== undefined}>
      <Scroll class="max-h-64" contentClass="gap-2">
        <Each of={PROFILE_KINDS}>
          {(kind) => (
            <View class="gap-1">
              <Text role="header" class="px-2 font-semibold">{props.store.t(`titlebar-profiles-${kind()}`)}</Text>
              <Each of={names(kind())}>
                {(name) => (
                  <Button
                    variant={name() === activeName(kind()) ? "secondary" : "ghost"}
                    selected={name() === activeName(kind())}
                    icon={name() === activeName(kind()) ? "check" : undefined}
                    disabled={pending()}
                    class="justify-start"
                    label={name()}
                    onPress={() => { void select(kind(), name()); }}
                  />
                )}
              </Each>
            </View>
          )}
        </Each>
      </Scroll>
      <If when={error()}>
        {(message) => <Text class="text-destructive">{message()}</Text>}
      </If>
      <Button
        role="link"
        variant="ghost"
        icon="settings"
        label={props.store.t("titlebar-profiles-manage")}
        onPress={() => {
          props.onClose();
          props.router.navigate("/settings/profiles");
        }}
      />
    </View>
  );
}

function ProfileQuickSwitch(props: ProfileProps) {
  const open = signal(false);
  let choices: ViewRef | undefined;
  const title = () => props.store.t("titlebar-profiles");
  const active = computed(() => [props.store.activeSettingsProfile(), props.store.activeUserProfile()].filter(Boolean).join(" | ") || title());
  const close = () => open.set(false);

  return (
    <If when={props.compact} else={(
      <Popover
        align="end"
        offset={4}
        open={open()}
        onOpenChange={({ open: next }) => open.set(next)}
        onOpen={() => choices?.focus()}
        popupClass="w-64"
        trigger={(
          <Button variant="secondary" size="sm" selected={open()} accessibilityLabel={title()} accessibilityHint={active()} class="h-7 min-w-0 items-center justify-center gap-1.5 rounded-full px-3">
            <Icon name="sliders" size={13} tone="muted-foreground" />
            <Text class="max-w-40 truncate text-xs leading-none">{active()}</Text>
            <Icon name="chevron-down" size={13} tone="muted-foreground" />
          </Button>
        )}
      >
        <ProfileChoices {...props} onClose={close} focusRef={(view) => { choices = view; }} />
      </Popover>
    )}>
      <IconButton icon="sliders" accessibilityLabel={title()} selected={open()} onPress={() => open.set(true)} />
      <Sheet open={open()} onOpenChange={({ open: next }) => open.set(next)} accessibilityLabel={title()} closeOnSwipe>
        <Text role="header" class="font-semibold">{title()}</Text>
        <ProfileChoices {...props} onClose={close} />
      </Sheet>
    </If>
  );
}

/** Window caption and actions; native caption buttons keep their OS behavior. */
export function TopBar(props: TopBarProps) {
  const surface = currentWindow();
  if (isAvailable) surface.set({ titleBar: { style: "hidden", height: TITLEBAR_HEIGHT } });
  const needsCaptionButtons = () => isAvailable && surface.titleBar().left === 0 && surface.titleBar().right === 0;
  const maximized = () => surface.state()?.mode === "maximized";

  return (
    <View>
      <View
        testID="top-bar"
        desktop={{ windowDrag: true }}
        class="shrink-0 flex-row items-center gap-2 bg-background"
        style={{
          height: isAvailable ? TITLEBAR_HEIGHT : 48,
          paddingLeft: surface.titleBar().left + 8,
          paddingRight: surface.titleBar().right + 8,
        }}
      >
        <View class="min-w-0 flex-1 flex-row items-center gap-2">
          <View desktop={{ windowDrag: false }}>
            <Button
              variant="ghost" size="sm" role="link"
              class="h-8 shrink-0 items-center gap-2 px-1.5"
              accessibilityLabel={props.store.t("navbar-home")}
              onPress={() => props.router.navigate("/")}
            >
              <Image src={logo} class="size-7 shrink-0 rounded-md object-contain" accessible={false} />
              <Text class="truncate text-sm font-semibold leading-none">SlimeVR</Text>
            </Button>
          </View>
          <If when={!props.compact}>
            <Badge label="v0.1.0-rust" status="ok" class="h-6 self-center bg-success/15" />
            <If when={props.router.route().startsWith("/settings") && props.localIp}>
              {(ip) => (
                <View testID="topbar-local-ip" class="h-6 flex-row items-center justify-center rounded-full bg-primary px-2.5">
                  <Text class="text-xs font-medium leading-none tabular-nums text-primary-foreground">{ip()}</Text>
                </View>
              )}
            </If>
          </If>
        </View>
        <View desktop={{ windowDrag: false }} class="min-w-0 shrink flex-row items-center gap-1">
          <ProfileQuickSwitch
            store={props.store} router={props.router} compact={props.compact}
            settingsProfiles={props.settingsProfiles} userProfiles={props.userProfiles}
          />
          <QuickSearchDialog t={props.store.t} navigate={(route) => props.router.navigate(route)} />
          <If when={!props.compact}>
            <IconButton
              size="sm" icon="settings" accessibilityLabel={props.store.t("titlebar-settings")}
              tooltip={<Tooltip label={props.store.t("titlebar-settings")} />}
              onPress={() => props.router.navigate("/settings")}
            />
            <IconButton
              size="sm" icon="circle-help" accessibilityLabel={props.store.t("titlebar-docs")}
              tooltip={<Tooltip label={props.store.t("titlebar-docs")} />}
              onPress={() => { void openUrl("https://docs.slimevr.dev/"); }}
            />
          </If>
          <If when={needsCaptionButtons()}>
            <IconButton
              size="sm" icon="minus" accessibilityLabel={props.store.t("titlebar-minimize")}
              onPress={() => surface.minimize()}
            />
            <IconButton
              size="sm" icon="maximize" accessibilityLabel={props.store.t(maximized() ? "titlebar-restore" : "titlebar-maximize")}
              onPress={() => surface.setMode(maximized() ? "normal" : "maximized")}
            />
            <IconButton
              size="sm" icon="close" accessibilityLabel={props.store.t("titlebar-close")}
              onPress={() => surface.close()}
            />
          </If>
        </View>
      </View>
      {props.updateBanner}
    </View>
  );
}
