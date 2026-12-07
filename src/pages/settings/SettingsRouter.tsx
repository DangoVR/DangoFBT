import { cleanup, computed, PanResponder, platform, Scroll, signal, Text, View, type JSX, type ScrollEvent, type WheelEvent } from "nsh";
import type { CustomSoundSlot } from "../../desktop/audio";
import type { AndroidNotificationPermission } from "../../lib/androidNotifications";
import { getPlatformCapabilities, isSettingsRouteSupported } from "../../lib/platformCapabilities";
import { SETTINGS_SECTIONS, type AppRouter, type EngineStore, type SettingsRoute } from "../../store";
import { Icon } from "../../ui";
import { AppearanceSettings, BehaviorSettings, ChecklistSettings, HomeSettings, KeybindSettings, ProfilesSettings } from "./AppAndProfilesSettings";
import { AboutSettings, AdvancedSettings, ConnectionDiagnosticsSettings, LogsSettings, type AppBuildInfo } from "./DiagnosticsSettings";
import { MaintenanceSettings } from "./MaintenanceSettings";
import { DriverSettings, RoutingSettings, VmcSettings, VrchatOscSettings, VrcWarningsSettings } from "./IntegrationsSettings";
import { getOrderedSettingsSections, SettingsLayout } from "./SettingsLayout";
import { ResetsSettings, TrackersSettings, TrackingSettings } from "./TrackingAndResetsSettings";
import { SerialSettings } from "./UtilitiesSettings";
import type { ScrollEdgeState } from "./SettingsControls";
import type { SettingsBackend } from "./settingsBackend";

export interface SettingsRouterProps {
  router: AppRouter;
  store: EngineStore;
  settings?: SettingsBackend;
  onPreviewResetSound?: () => void;
  onPreviewSoundSlot?: (slot: CustomSoundSlot) => void;
  androidNotificationPermission?: () => AndroidNotificationPermission;
  onRequestAndroidNotificationPermission?: () => Promise<void>;
  onOpenAndroidNotificationSettings?: () => Promise<void>;
  buildInfo?: AppBuildInfo;
  stayAlignedSlot?: () => JSX.Element;
  firmwareToolSlot?: () => JSX.Element;
}

type Section = (typeof SETTINGS_SECTIONS)[number];
const routes = new Map<string, Section>(SETTINGS_SECTIONS.map((section) => [`/settings/${section}`, section]));

function page(section: Section, props: SettingsRouterProps, onScrollEdge?: (edge: ScrollEdgeState) => void) {
  switch (section) {
    case "tracking": return <TrackingSettings store={props.store} settings={props.settings} />;
    case "trackers": return <TrackersSettings store={props.store} settings={props.settings} />;
    case "resets": return <ResetsSettings store={props.store} settings={props.settings} />;
    case "profiles": return <ProfilesSettings store={props.store} settings={props.settings} />;
    case "appearance": return <AppearanceSettings store={props.store} settings={props.settings} />;
    case "behavior": return (
      <BehaviorSettings
        store={props.store}
        settings={props.settings}
        onPreviewResetSound={props.onPreviewResetSound}
        onPreviewSoundSlot={props.onPreviewSoundSlot}
        androidNotificationPermission={props.androidNotificationPermission}
        onRequestAndroidNotificationPermission={props.onRequestAndroidNotificationPermission}
        onOpenAndroidNotificationSettings={props.onOpenAndroidNotificationSettings}
      />
    );
    case "home": return <HomeSettings store={props.store} settings={props.settings} />;
    case "checklist": return <ChecklistSettings store={props.store} settings={props.settings} />;
    case "keybinds": return <KeybindSettings store={props.store} settings={props.settings} />;
    case "routing": return <RoutingSettings store={props.store} settings={props.settings} />;
    case "driver": return <DriverSettings store={props.store} settings={props.settings} router={props.router} />;
    case "osc/vrchat": return <VrchatOscSettings store={props.store} settings={props.settings} router={props.router} />;
    case "osc/vmc": return <VmcSettings store={props.store} settings={props.settings} router={props.router} />;
    case "vrc-warnings": return <VrcWarningsSettings store={props.store} settings={props.settings} />;
    case "maintenance": return <MaintenanceSettings store={props.store} settings={props.settings} />;
    case "advanced": return <AdvancedSettings store={props.store} settings={props.settings} />;
    case "serial": return <SerialSettings store={props.store} settings={props.settings} onScrollEdge={onScrollEdge} />;
    case "logs": return <LogsSettings store={props.store} settings={props.settings} onScrollEdge={onScrollEdge} />;
    case "diagnostics": return <ConnectionDiagnosticsSettings store={props.store} settings={props.settings} />;
    case "about": return <AboutSettings store={props.store} settings={props.settings} buildInfo={props.buildInfo} />;
    case "stay-aligned": return props.stayAlignedSlot?.() ?? <Text class="text-muted-foreground">{props.store.t("settings-host-feature_unavailable", { feature: props.store.t("settings-sidebar-stay_aligned") })}</Text>;
    case "firmware-tool": return props.firmwareToolSlot?.() ?? <Text class="text-muted-foreground">{props.store.t("settings-host-feature_unavailable", { feature: props.store.t("settings-sidebar-firmware-tool") })}</Text>;
  }
}

const TOUCH_TRIGGER_PX = 92;
const WHEEL_TRIGGER_PX = 200;
const PULL_MAX_OFFSET_PX = 56;
const WHEEL_IDLE_RESET_MS = 380;
const MOUNT_WHEEL_COOLDOWN_MS = 320;
const EDGE_REACH_WHEEL_COOLDOWN_MS = 220;
const WHEEL_LINE_PX = 28;
const WHEEL_EVENT_CAP_PX = 75;

function dampedPullOffset(rawPx: number, triggerPx: number): number {
  if (rawPx <= 0) return 0;
  const normalized = rawPx / triggerPx;
  return Math.min(PULL_MAX_OFFSET_PX, (PULL_MAX_OFFSET_PX * normalized) / (0.65 + normalized));
}

function SettingsContent(props: SettingsRouterProps & { section: Section }) {
  const route = (): SettingsRoute => `/settings/${props.section}`;
  const capabilities = getPlatformCapabilities();
  const supported = () => isSettingsRouteSupported(route(), capabilities);
  const ownsScroll = () => supported() && (props.section === "serial" || props.section === "logs");

  const orderedSections = getOrderedSettingsSections(capabilities);
  const currentIndex = computed(() => orderedSections.findIndex((item) => item.route === route()));
  const prevSection = computed(() => {
    const idx = currentIndex();
    return idx > 0 ? orderedSections[idx - 1]! : null;
  });
  const nextSection = computed(() => {
    const idx = currentIndex();
    return idx >= 0 && idx + 1 < orderedSections.length ? orderedSections[idx + 1]! : null;
  });

  const mountedAt = Date.now();
  let atTop = true;
  let atBottom = true;
  let topReachedAt = 0;
  let bottomReachedAt = 0;
  let scrollY = 0;
  let viewportHeight = 0;
  let contentHeight = 0;
  let touchStartAtTop = false;
  let touchStartAtBottom = false;
  let activeDragDir: "prev" | "next" | null = null;
  let wheelResetTimer: ReturnType<typeof setTimeout> | null = null;

  const pullDir = signal<"prev" | "next" | null>(null);
  const pullMode = signal<"touch" | "wheel">("touch");
  const pullRaw = signal(0);
  const pullOffset = signal(0);
  const activeTriggerPx = () => (pullMode() === "wheel" ? WHEEL_TRIGGER_PX : TOUCH_TRIGGER_PX);
  const pullProgress = computed(() => Math.min(1, pullRaw() / activeTriggerPx()));
  const pullReady = computed(() => pullRaw() >= activeTriggerPx());
  const pullTranslateY = computed(() => {
    const dir = pullDir();
    const offset = pullOffset();
    if (dir === "prev") return offset;
    if (dir === "next") return -offset;
    return 0;
  });

  function clearWheelTimer() {
    if (wheelResetTimer !== null) {
      clearTimeout(wheelResetTimer);
      wheelResetTimer = null;
    }
  }

  function resetPull() {
    clearWheelTimer();
    activeDragDir = null;
    pullDir.set(null);
    pullRaw.set(0);
    pullOffset.set(0);
  }

  cleanup(() => {
    clearWheelTimer();
  });

  function setEdgeState(nextAtTop: boolean, nextAtBottom: boolean) {
    const now = Date.now();
    if (nextAtTop && !atTop) topReachedAt = now;
    if (nextAtBottom && !atBottom) bottomReachedAt = now;
    atTop = nextAtTop;
    atBottom = nextAtBottom;
    if ((pullDir() === "prev" && !atTop) || (pullDir() === "next" && !atBottom)) {
      resetPull();
    }
  }

  function recomputeScrollEdges() {
    if (viewportHeight <= 0 || contentHeight <= 0) return;
    const maxY = Math.max(0, contentHeight - viewportHeight);
    setEdgeState(scrollY <= 4, maxY <= 2 || scrollY >= maxY - 6);
  }

  function handleScroll(e: ScrollEvent) {
    scrollY = e.offset.y;
    viewportHeight = e.size.height;
    contentHeight = e.contentSize.height;
    recomputeScrollEdges();
  }

  function handleOwnScrollEdge(edge: ScrollEdgeState) {
    setEdgeState(edge.atTop, edge.atBottom);
  }

  function handleWheel(e: WheelEvent) {
    const rawDy = e.deltaMode === "lines" ? e.delta.y * WHEEL_LINE_PX : e.delta.y;
    if (Math.abs(rawDy) < 0.5) return;
    if (Math.abs(e.delta.x) > Math.abs(e.delta.y) * 1.4) return;
    const now = Date.now();
    if (now - mountedAt < MOUNT_WHEEL_COOLDOWN_MS) return;

    const dir: "prev" | "next" = rawDy < 0 ? "prev" : "next";
    const currentDir = pullDir();
    const step = Math.min(WHEEL_EVENT_CAP_PX, Math.abs(rawDy));

    // Scrolling opposite to an active overscroll pull smoothly unwinds it.
    if (currentDir !== null && currentDir !== dir) {
      const remaining = Math.max(0, pullRaw() - step * 1.5);
      if (remaining <= 1) {
        resetPull();
      } else {
        pullRaw.set(remaining);
        pullOffset.set(dampedPullOffset(remaining, WHEEL_TRIGGER_PX));
        clearWheelTimer();
        wheelResetTimer = setTimeout(() => {
          wheelResetTimer = null;
          resetPull();
        }, WHEEL_IDLE_RESET_MS);
      }
      return;
    }

    if (dir === "prev") {
      if (!atTop || prevSection() === null) return;
      if (now - topReachedAt < EDGE_REACH_WHEEL_COOLDOWN_MS) return;
    } else {
      if (!atBottom || nextSection() === null) return;
      if (now - bottomReachedAt < EDGE_REACH_WHEEL_COOLDOWN_MS) return;
    }

    const nextRaw = pullRaw() + step;
    pullMode.set("wheel");
    pullDir.set(dir);
    pullRaw.set(nextRaw);
    pullOffset.set(dampedPullOffset(nextRaw, WHEEL_TRIGGER_PX));

    if (nextRaw >= WHEEL_TRIGGER_PX) {
      const target = dir === "prev" ? prevSection() : nextSection();
      resetPull();
      if (target) props.router.navigate(target.route);
      return;
    }

    clearWheelTimer();
    wheelResetTimer = setTimeout(() => {
      wheelResetTimer = null;
      resetPull();
    }, WHEEL_IDLE_RESET_MS);
  }

  const panResponder = PanResponder.create({
    onStartShouldSetPanResponderCapture: () => {
      touchStartAtTop = atTop;
      touchStartAtBottom = atBottom;
      return false;
    },
    onStartShouldSetPanResponder: () => false,
    onMoveShouldSetPanResponderCapture: (_e, g) => {
      if (Math.abs(g.dy) < 10 || Math.abs(g.dy) <= Math.abs(g.dx) * 1.35) return false;
      if (g.dy > 10 && touchStartAtTop && atTop && prevSection() !== null) {
        activeDragDir = "prev";
        return true;
      }
      if (g.dy < -10 && touchStartAtBottom && atBottom && nextSection() !== null) {
        activeDragDir = "next";
        return true;
      }
      return false;
    },
    onPanResponderTerminationRequest: () => false,
    onPanResponderMove: (_e, g) => {
      if (activeDragDir === null) return;
      const raw = activeDragDir === "prev" ? Math.max(0, g.dy - 8) : Math.max(0, -g.dy - 8);
      pullMode.set("touch");
      if (raw <= 0) {
        pullDir.set(null);
        pullRaw.set(0);
        pullOffset.set(0);
        return;
      }
      pullDir.set(activeDragDir);
      pullRaw.set(raw);
      pullOffset.set(dampedPullOffset(raw, TOUCH_TRIGGER_PX));
    },
    onPanResponderRelease: () => {
      const dir = activeDragDir;
      const ready = pullRaw() >= TOUCH_TRIGGER_PX;
      const target = dir === "prev" ? prevSection() : dir === "next" ? nextSection() : null;
      resetPull();
      if (ready && target) {
        props.router.navigate(target.route);
      }
    },
    onPanResponderTerminate: () => {
      resetPull();
    },
  });

  function renderPullIndicator(direction: "prev" | "next", target: { titleKey: string }) {
    const sectionTitle = () => props.store.t(target.titleKey);
    const ready = () => pullReady();
    const isWheel = () => pullMode() === "wheel";
    const label = () => {
      if (!isWheel() && ready()) {
        return props.store.t("settings-pull_next-release", { section: sectionTitle() });
      }
      if (direction === "prev") {
        return props.store.t(isWheel() ? "settings-scroll_prev-hint" : "settings-pull_prev-hint", { section: sectionTitle() });
      }
      return props.store.t(isWheel() ? "settings-scroll_next-hint" : "settings-pull_next-hint", { section: sectionTitle() });
    };
    const iconName = () => {
      if (ready()) return direction === "prev" ? "arrow-left" : "arrow-right";
      return direction === "prev" ? "chevron-down" : "chevron-up";
    };
    return (
      <View
        testID={direction === "prev" ? "settings-pull-prev-indicator" : "settings-pull-next-indicator"}
        style={{ pointerEvents: "none" }}
        class={`absolute inset-x-0 z-10 items-center px-3 ${direction === "prev" ? "top-1.5" : "bottom-1.5"}`}
      >
        <View
          class={`w-full max-w-sm gap-1.5 rounded-xl border px-3 py-2 ${
            ready() ? "border-ring bg-card" : "border-border/80 bg-card/95"
          }`}
        >
          <View class="flex-row items-center justify-center gap-1.5">
            <Icon name={iconName()} size={14} tone={ready() ? "primary" : "muted-foreground"} />
            <Text class={`truncate text-(length:--type-xs) font-medium ${ready() ? "text-primary" : "text-muted-foreground"}`}>
              {label()}
            </Text>
          </View>
          <View class="h-1 w-full flex-row overflow-hidden rounded-full bg-secondary">
            <View
              class={`h-full rounded-full ${ready() ? "bg-primary" : "bg-primary/65"}`}
              style={{ flexGrow: pullProgress(), flexShrink: 0, flexBasis: 0 }}
            />
            <View style={{ flexGrow: Math.max(0, 1 - pullProgress()), flexShrink: 0, flexBasis: 0 }} />
          </View>
        </View>
      </View>
    );
  }

  return (
    <View
      testID="settings-overscroll-container"
      class="relative min-h-0 flex-1 overflow-hidden"
      {...(!platform.desktop ? panResponder.panHandlers : {})}
      onWheel={platform.desktop ? handleWheel : undefined}
    >
      <View
        class={`min-h-0 flex-1 ${pullOffset() === 0 ? "transition duration-150 ease-out motion-reduce:transition-none" : ""}`}
        style={{ transform: [{ translateY: pullTranslateY() }] }}
      >
        <If when={ownsScroll()} else={(
          <Scroll
            class="min-h-0 flex-1"
            contentClass="gap-3 pb-3"
            onLayout={({ bounds }) => {
              viewportHeight = bounds.size.height;
              recomputeScrollEdges();
            }}
            onScroll={handleScroll}
          >
            <View
              class="min-w-0 gap-3"
              onLayout={({ bounds }) => {
                contentHeight = bounds.size.height;
                recomputeScrollEdges();
              }}
            >
              <If when={!supported()} else={(
                <>
                  <If when={!props.settings}>
                    <Text class="text-(length:--type-sm) text-muted-foreground">{props.store.t("settings-host-service_unavailable")}</Text>
                  </If>
                  {page(props.section, props, handleOwnScrollEdge)}
                </>
              )}>
                <Text testID="settings-section-unavailable" class="text-(length:--type-sm) text-muted-foreground">
                  {props.store.t("settings-host-feature_unavailable", { feature: props.section })}
                </Text>
              </If>
            </View>
          </Scroll>
        )}>
          {page(props.section, props, handleOwnScrollEdge)}
        </If>
      </View>
      <If when={pullDir() === "prev" && pullRaw() > 0 ? prevSection() : null}>
        {(prev) => renderPullIndicator("prev", prev())}
      </If>
      <If when={pullDir() === "next" && pullRaw() > 0 ? nextSection() : null}>
        {(next) => renderPullIndicator("next", next())}
      </If>
    </View>
  );
}

/** Dispatches each settings route without importing a sibling page. */
export function SettingsRouter(props: SettingsRouterProps) {
  const section = () => routes.get(props.router.route()) ?? "tracking";
  const route = (): SettingsRoute => `/settings/${section()}`;
  return (
    <SettingsLayout router={props.router} route={route()} t={props.store.t}>
      <Each of={[section()]} key={(item) => item}>
        {(selected) => (
          <SettingsContent store={props.store} router={props.router} settings={props.settings}
            onPreviewResetSound={props.onPreviewResetSound}
            onPreviewSoundSlot={props.onPreviewSoundSlot}
            androidNotificationPermission={props.androidNotificationPermission}
            onRequestAndroidNotificationPermission={props.onRequestAndroidNotificationPermission}
            onOpenAndroidNotificationSettings={props.onOpenAndroidNotificationSettings}
            buildInfo={props.buildInfo}
            stayAlignedSlot={props.stayAlignedSlot} firmwareToolSlot={props.firmwareToolSlot} section={selected()} />
        )}
      </Each>
    </SettingsLayout>
  );
}
