import { computed, Image, openUrl, Scroll, signal, Text, View, windowSize, type JSX, type ViewRef } from "nsh";
import { currentWindow, isAvailable } from "nsh/desktop";
import logo from "../../../assets/logo.svg";
import { AnnouncementCenterButton, QuickSearchDialog } from "../../components";
import { LocaleSelect } from "../../components/LocaleSelect";
import type { AnnouncementsController } from "../../desktop";
import type { DateFormatPreference } from "../../lib/dateFormat";
import type { SerialBackgroundStatus } from "../settings";
import type { AppRouter, EngineStore } from "../../store";
import { AlertDialog, Button, Icon, IconButton, Popover, Sheet, Tooltip, type IconName } from "../../ui";
import { APP_NAME, APP_VERSION, displayVersion, DOCS_LINKS } from "../../brand";

const TITLEBAR_HEIGHT = 42;
const PROFILE_KINDS = ["settings", "user"] as const;
type ProfileKind = typeof PROFILE_KINDS[number];
const PROFILE_ICONS: Record<ProfileKind, IconName> = {
  settings: "sliders",
  user: "user",
};

type ProfileProps = Pick<TopBarProps, "store" | "router" | "compact" | "settingsProfiles" | "userProfiles">;

export interface TopBarProps {
  store: EngineStore;
  router: AppRouter;
  compact?: boolean;
  wizardMode?: boolean;
  /** Records bypassing the full wizard via the desktop logo. */
  onWizardHome?: () => void;
  onLocaleChange?: (locale: string) => void | Promise<void>;
  /** Host LAN IPv4 shown on `/settings/*` pages for mobile/network reference. */
  localIp?: string | null;
  /** Profile names in the active session, supplied by the profile catalogue owner. */
  settingsProfiles?: readonly string[];
  userProfiles?: readonly string[];
  /** Non-null when an app update is available, downloading, or ready to install. */
  availableUpdateVersion?: () => string | null;
  buildInfo?: { version: string; gitSha: string };
  updateIsSwitch?: () => boolean;
  /** Opens the interactive update modal when supplied; otherwise navigates to About settings. */
  onOpenUpdatePrompt?: () => void;
  announcements?: AnnouncementsController;
  dateFormat?: () => DateFormatPreference | undefined;
  /** Active background serial console state shown when navigating away from `/settings/serial`. */
  serialBackground?: () => SerialBackgroundStatus;
  onDisconnectSerial?: () => void | Promise<void>;
  developerMode?: () => boolean;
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
    const list = active != null && !available.includes(active) ? [active, ...available] : available;
    return list.length > 0 ? list : ["default"];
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
    <View class="min-w-0 gap-0" ref={(view) => props.focusRef?.(view)} focusable={props.focusRef !== undefined}>
      <Scroll class="max-h-72" contentClass="gap-0">
        <Each of={PROFILE_KINDS}>
          {(kind, index) => (
            <View class="min-w-0">
              <If when={index() > 0}>
                <View class="h-px bg-border" />
              </If>
              <View class="py-1">
                <View class="flex-row items-center gap-2 px-3 py-1.5">
                  <Icon name={PROFILE_ICONS[kind()]} size={13} tone="muted-foreground" />
                  <Text role="header" class="min-w-0 flex-1 text-(length:--type-xs) font-semibold leading-tight text-muted-foreground">
                    {props.store.t(`titlebar-profiles-${kind()}`)}
                  </Text>
                </View>
                <View class="px-1">
                  <Each of={names(kind())}>
                    {(name) => {
                      const active = () => name() === activeName(kind());
                      return (
                        <Button
                          variant="ghost"
                          size="sm"
                          selected={active()}
                          disabled={pending()}
                          accessibilityLabel={name()}
                          class="min-h-0 h-8 w-full justify-start gap-2 rounded-md px-2.5 py-0 hover:bg-secondary"
                          onPress={() => { void select(kind(), name()); }}
                        >
                          <View class="w-3.5 shrink-0 items-center justify-center">
                            <If when={active()}>
                              <Icon name="check" size={12} tone="ring" />
                            </If>
                          </View>
                          <Text
                            style={{ numberOfLines: 1, textAlignVertical: "center" }}
                            class={`min-w-0 flex-1 truncate text-(length:--type-xs) leading-tight ${active() ? "font-semibold text-foreground" : "text-foreground"}`}
                          >
                            {name()}
                          </Text>
                        </Button>
                      );
                    }}
                  </Each>
                </View>
              </View>
            </View>
          )}
        </Each>
      </Scroll>
      <If when={error()}>
        {(message) => <Text class="px-3 py-1 text-(length:--type-xs) text-destructive">{message()}</Text>}
      </If>
      <View class="h-px bg-border" />
      <View class="p-1">
        <Button
          role="link"
          variant="ghost"
          size="sm"
          accessibilityLabel={props.store.t("titlebar-profiles-manage")}
          class="min-h-0 h-8 w-full justify-start rounded-md px-3 py-0 hover:bg-secondary"
          onPress={() => {
            props.onClose();
            props.router.navigate("/settings/profiles");
          }}
        >
          <Text
            style={{ numberOfLines: 1, textAlignVertical: "center" }}
            class="min-w-0 flex-1 truncate text-(length:--type-xs) leading-tight text-foreground"
          >
            {props.store.t("titlebar-profiles-manage")}
          </Text>
        </Button>
      </View>
    </View>
  );
}

function ProfileQuickSwitch(props: ProfileProps) {
  const open = signal(false);
  let choices: ViewRef | undefined;
  const title = () => props.store.t("titlebar-profiles");
  const settingsName = () => props.store.activeSettingsProfile() ?? "default";
  const userName = () => props.store.activeUserProfile() ?? "default";
  const summary = computed(() => `${settingsName()} | ${userName()}`);
  const close = () => open.set(false);

  return (
    <If when={props.compact} else={(
      <Popover
        align="end"
        offset={4}
        open={open()}
        onOpenChange={({ open: next }) => open.set(next)}
        onOpen={() => choices?.focus()}
        popupClass="w-56 gap-0 overflow-hidden p-0"
        trigger={(
          <Button
            testID="topbar-profile-switch"
            variant="secondary"
            size="sm"
            selected={open()}
            hasPopup
            expanded={open()}
            accessibilityLabel={title()}
            accessibilityHint={summary()}
            tooltip={!open() ? <Tooltip label={props.store.t("titlebar-profiles-tooltip")} /> : undefined}
            class={`min-h-0 h-7 min-w-0 shrink items-center justify-center gap-2 rounded-lg ps-2.5 pe-2 py-0 ${open() ? "bg-secondary" : "bg-card hover:bg-secondary"}`}
          >
            <Icon name="sliders" size={13} tone="foreground" />
            <Text
              style={{ numberOfLines: 1, textAlignVertical: "center" }}
              class="max-w-32 shrink self-stretch truncate text-(length:--type-xs) leading-tight text-foreground"
            >
              {settingsName()}
            </Text>
            <View class="h-3.5 w-px shrink-0 bg-border" />
            <Icon name="user" size={13} tone="foreground" />
            <Text
              style={{ numberOfLines: 1, textAlignVertical: "center" }}
              class="max-w-32 shrink self-stretch truncate text-(length:--type-xs) leading-tight text-foreground"
            >
              {userName()}
            </Text>
            <Icon
              name="chevron-down"
              size={12}
              tone="muted-foreground"
              class={open() ? "rotate-180" : undefined}
            />
          </Button>
        )}
      >
        <ProfileChoices {...props} onClose={close} focusRef={(view) => { choices = view; }} />
      </Popover>
    )}>
      <IconButton icon="sliders" accessibilityLabel={title()} selected={open()} hasPopup expanded={open()} onPress={() => open.set(true)} />
      <Sheet open={open()} onOpenChange={({ open: next }) => open.set(next)} accessibilityLabel={title()} closeOnSwipe>
        <Text role="header" class="font-semibold">{title()}</Text>
        <ProfileChoices {...props} onClose={close} />
      </Sheet>
    </If>
  );
}

/** Window caption and actions; native caption buttons keep their OS behavior. */
export function TopBar(props: TopBarProps) {
  const installedVersion = computed(() => displayVersion(props.buildInfo?.version ?? APP_VERSION, props.buildInfo?.gitSha));
  const offerLabel = computed(() => {
    const version = props.wizardMode ? null : props.availableUpdateVersion?.();
    return version ? props.store.t(
      props.updateIsSwitch?.() ? "settings-about-updates-switch" : "topbar-update-available", { version },
    ) : null;
  });
  let surface: ReturnType<typeof currentWindow> | null = null;
  if (isAvailable) {
    try {
      surface = currentWindow();
      surface.set({ titleBar: { style: "hidden", height: TITLEBAR_HEIGHT } });
    } catch {
      surface = null;
    }
  }
  const titleBarInsets = () => surface?.titleBar() ?? { left: 0, right: 0 };
  const needsCaptionButtons = () => isAvailable && surface !== null && titleBarInsets().left === 0 && titleBarInsets().right === 0;
  const maximized = () => surface?.state()?.mode === "maximized";
  const savingLocale = signal(false);
  const reconnectNotice = computed(() => {
    switch (props.store.nativeHandMissing?.()) {
      case 1: return props.store.t("steamvr-fingers-reconnect-left");
      case 2: return props.store.t("steamvr-fingers-reconnect-right");
      case 3: return props.store.t("steamvr-fingers-reconnect-both");
      default: return "";
    }
  });
  const showSaveError = () => AlertDialog.show({
    title: props.store.t("onboarding-save_error"),
    actions: [{ id: "continue", label: props.store.t("onboarding-setup_warning-cancel"), role: "cancel" }],
    closeOnEscape: true,
  });
  const changeLocale = async (locale: string) => {
    if (savingLocale() || locale === props.store.locale()) return;
    savingLocale.set(true);
    try {
      await (props.onLocaleChange ?? props.store.setLocale)(locale);
    } catch {
      await showSaveError();
    } finally {
      savingLocale.set(false);
    }
  };
  const goHome = async () => {
    if (!props.wizardMode) {
      props.router.navigate("/");
      return;
    }
    if (props.router.route() === "/onboarding/body-proportions/game-offsets") {
      props.router.navigate("/onboarding/done", { replace: true });
      return;
    }
    try {
      props.onWizardHome?.();
    } catch {
      await showSaveError();
      return;
    }
    props.router.navigate("/", { replace: true });
  };

  return (
    <View>
      <View
        testID="top-bar"
        desktop={isAvailable ? { windowDrag: true } : undefined}
        class="shrink-0 flex-row items-center gap-2 bg-background"
        style={{
          height: isAvailable ? TITLEBAR_HEIGHT : 48,
          paddingLeft: titleBarInsets().left + 8,
          paddingRight: titleBarInsets().right + 8,
        }}
      >
        <View class="min-w-0 flex-1 flex-row items-center gap-2">
          <If when={!props.wizardMode || !props.compact}>
            <View desktop={{ windowDrag: false }}>
              <Button
                testID="topbar-home"
                variant="ghost" size="sm" role="link"
                class="min-h-0 h-8 shrink-0 items-center justify-center gap-2 px-1.5 py-0"
                accessibilityLabel={props.store.t("navbar-home")}
                onPress={goHome}
              >
                <Image src={logo} class="size-6 shrink-0 object-contain" accessible={false} />
                <If when={windowSize().width >= 400 || (!isAvailable && !props.availableUpdateVersion?.())}>
                  <Text
                    style={{ numberOfLines: 1, textAlignVertical: "center" }}
                    class="self-stretch truncate text-(length:--type-sm) font-semibold leading-tight text-foreground"
                  >
                    {APP_NAME}
                  </Text>
                </If>
              </Button>
            </View>
          </If>
          <If when={!props.compact && !props.wizardMode}>
            <View desktop={{ windowDrag: false }} class="min-w-0 max-w-48 shrink">
              <Button
                testID="topbar-version-pill"
                role="link"
                variant="ghost"
                size="sm"
                accessibilityLabel={installedVersion()}
                class="min-h-0 min-h-[22px] shrink-0 items-center justify-center rounded-md bg-success/20 px-2.5 py-0.5 hover:bg-success/25"
                onPress={() => { props.router.navigate("/settings/about"); }}
              >
                <Text
                  style={{ numberOfLines: 1, textAlignVertical: "center" }}
                  class="min-w-0 shrink self-stretch truncate text-(length:--type-xs) font-semibold leading-tight text-success"
                >
                  {installedVersion()}
                </Text>
              </Button>
            </View>
            <If when={props.router.route().startsWith("/settings") && props.localIp}>
              {(ip) => (
                <View testID="topbar-local-ip" class="min-h-[22px] shrink-0 flex-row items-center justify-center rounded-md bg-special/20 px-2.5 py-0.5">
                  <Text
                    style={{ numberOfLines: 1, textAlignVertical: "center", userSelect: "text" }}
                    class="self-stretch text-(length:--type-xs) font-semibold leading-tight tabular-nums text-special"
                  >
                    {ip()}
                  </Text>
                </View>
              )}
            </If>
          </If>
          <If when={!props.wizardMode && props.router.route() !== "/settings/serial" && props.serialBackground?.().active}>
            {() => {
              const status = () => props.serialBackground!();
              const reconnecting = () => status().reconnecting;
              const pillLabel = () => props.store.t(
                reconnecting() ? "settings-serial-topbar-reconnecting" : "settings-serial-topbar-active",
                { port: status().label ?? status().portId ?? "" },
              );
              const toneBg = () => reconnecting() ? "bg-warning/15" : "bg-success/15";
              const toneText = () => reconnecting() ? "text-warning-text" : "text-success";
              const toneHover = () => reconnecting() ? "hover:bg-warning/25" : "hover:bg-success/25";
              const iconTone = () => reconnecting() ? "warning-text" : "success";
              return (
                <View
                  testID="topbar-serial-pill"
                  desktop={{ windowDrag: false }}
                  class={`min-h-[22px] shrink-0 flex-row items-center overflow-hidden rounded-md ${toneBg()}`}
                >
                  <Button
                    testID="topbar-serial-open"
                    role="link"
                    variant="ghost"
                    size="sm"
                    accessibilityLabel={pillLabel()}
                    tooltip={<Tooltip label={pillLabel()} />}
                    class={`min-h-0 h-[22px] shrink-0 items-center justify-center gap-1 rounded-none px-2 py-0 ${toneHover()}`}
                    onPress={() => { props.router.navigate("/settings/serial"); }}
                  >
                    <Icon name={reconnecting() ? "clock" : "usb"} size={12} tone={iconTone()} />
                    <Text
                      style={{ numberOfLines: 1, textAlignVertical: "center" }}
                      class={`max-w-36 shrink self-stretch truncate text-(length:--type-xs) font-semibold leading-tight ${toneText()}`}
                    >
                      {pillLabel()}
                    </Text>
                  </Button>
                  <If when={props.onDisconnectSerial}>
                    <View class="h-3 w-px shrink-0 bg-border/60" />
                    <Button
                      testID="topbar-serial-disconnect"
                      variant="ghost"
                      size="sm"
                      accessibilityLabel={props.store.t("settings-serial-topbar-disconnect")}
                      tooltip={<Tooltip label={props.store.t("settings-serial-topbar-disconnect")} />}
                      class={`min-h-0 h-[22px] w-[22px] shrink-0 items-center justify-center rounded-none p-0 ${toneHover()}`}
                      onPress={() => { void props.onDisconnectSerial?.(); }}
                    >
                      <Icon name="close" size={11} tone={iconTone()} />
                    </Button>
                  </If>
                </View>
              );
            }}
          </If>
          <If when={offerLabel()}>
            {(label) => (
              <View desktop={{ windowDrag: false }}>
                <Button
                  testID="topbar-update-pill"
                  role={props.onOpenUpdatePrompt ? "button" : "link"}
                  variant="ghost"
                  size="sm"
                  accessibilityLabel={label()}
                  class={`${isAvailable ? "min-h-0 min-h-[28px]" : "min-h-12 min-w-12"} max-w-full items-center justify-center gap-1 rounded-md bg-primary/15 px-2.5 py-0.5 hover:bg-primary/25`}
                  onPress={() => {
                    if (props.onOpenUpdatePrompt) props.onOpenUpdatePrompt();
                    else props.router.navigate("/settings/about");
                  }}
                >
                  <Icon name="info" size={props.compact ? 16 : 12} tone="primary" />
                  <If when={!props.compact}>
                    <Text
                      style={{ numberOfLines: 1, textAlignVertical: "center" }}
                      class="min-w-0 shrink self-stretch truncate text-(length:--type-xs) font-semibold leading-tight text-primary"
                    >
                      {label()}
                    </Text>
                  </If>
                </Button>
              </View>
            )}
          </If>
        </View>
        <View desktop={{ windowDrag: false }} class="min-w-0 shrink flex-row items-center gap-1">
          <If when={!props.wizardMode}>
            <ProfileQuickSwitch
              store={props.store} router={props.router} compact={props.compact}
              settingsProfiles={props.settingsProfiles} userProfiles={props.userProfiles}
            />
            <QuickSearchDialog
              t={props.store.t}
              developerMode={props.developerMode?.() === true}
              navigate={(route, options) => props.router.navigate(route, options)}
            />
            <LocaleSelect
              testID="topbar-language"
              iconOnly
              store={props.store}
              disabled={savingLocale()}
              onSelect={changeLocale}
            />
            <If when={props.announcements}>
              {(ctrl) => (
                <AnnouncementCenterButton
                  announcements={ctrl()}
                  store={props.store}
                  compact={props.compact}
                  dateFormat={props.dateFormat}
                />
              )}
            </If>
            <If when={!props.compact}>
              <IconButton
                size="sm" icon="settings" accessibilityLabel={props.store.t("titlebar-settings")}
                tooltip={<Tooltip label={props.store.t("titlebar-settings")} />}
                onPress={() => props.router.navigate("/settings")}
              />
              <IconButton
                size="sm" icon="circle-help" accessibilityLabel={props.store.t("titlebar-docs")}
                tooltip={<Tooltip label={props.store.t("titlebar-docs")} />}
                onPress={() => { void openUrl(DOCS_LINKS.home); }}
              />
            </If>
          </If>
          <If when={needsCaptionButtons()}>
            <IconButton
              size="sm" icon="minus" accessibilityLabel={props.store.t("titlebar-minimize")}
              onPress={() => surface?.minimize()}
            />
            <IconButton
              size="sm" icon="maximize" accessibilityLabel={props.store.t(maximized() ? "titlebar-restore" : "titlebar-maximize")}
              onPress={() => surface?.setMode(maximized() ? "normal" : "maximized")}
            />
            <IconButton
              size="sm" icon="close" accessibilityLabel={props.store.t("titlebar-close")}
              onPress={() => surface?.close()}
            />
          </If>
        </View>
      </View>
      <If when={reconnectNotice() !== ""}>
        <View testID="steamvr-fingers-reconnect" class="flex-row items-center gap-2 border-t border-warning/40 bg-warning/10 px-3 py-2">
          <Icon name="alert-triangle" size={16} tone="warning" />
          <Text class="min-w-0 flex-1 text-(length:--type-sm) text-warning-text">{reconnectNotice()}</Text>
        </View>
      </If>
      {props.updateBanner}
    </View>
  );
}
