import { cleanup, computed, PanResponder, platform, Scroll, signal, Text, untracked, View, type JSX, type ScrollEvent, type WheelEvent } from "nsh";
import type { QuickMountingMethod, QuickStepAlgorithm } from "../../components/QuickCalibrationBar";
import type { CustomSoundSlot } from "../../desktop/audio";
import type { ResetCountdownAudio, ResetDelaysMs } from "../../lib/resetCountdown";
import type { AppUpdateController } from "../../desktop/updates";
import type { AndroidNotificationPermission } from "../../lib/androidNotifications";
import { getPlatformCapabilities, isSettingsRouteSupported } from "../../lib/platformCapabilities";
import { SETTINGS_SECTIONS, type AppRouter, type EngineStore, type SettingsRoute } from "../../store";
import { Icon, SETTINGS_SIDEBAR_DEFAULT_WIDTH } from "../../ui";
import { AppearanceSettings, BehaviorSettings, ChecklistSettings, HomeSettings, KeybindSettings, ProfilesSettings } from "./AppAndProfilesSettings";
import { AboutSettings, AdvancedSettings, ConnectionDiagnosticsSettings, LogsSettings, type AppBuildInfo } from "./DiagnosticsSettings";
import { GameOffsetsSettings } from "./GameOffsetsSettings";
import { MaintenanceSettings } from "./MaintenanceSettings";
import { PluginsSettings } from "./PluginsSettings";
import { RemoteReceiversSettings } from "./RemoteReceivers";
import { DriverSettings, RoutingSettings, VmcSettings, VrchatOscSettings, VrcWarningsSettings } from "./IntegrationsSettings";
import { getOrderedSettingsSections, SettingsLayout } from "./SettingsLayout";
import {
  createWheelOverscrollState,
  dampedPullOffset,
  pullProgressRatio,
  resetWheelOverscrollState,
  stepWheelOverscroll,
  TOUCH_CAPTURE_PX,
  TOUCH_DEADZONE_PX,
  TOUCH_TRIGGER_PX,
  WHEEL_DEADZONE_PX,
  WHEEL_TRIGGER_PX,
  wheelIdleResetDelayMs,
  type OverscrollDirection,
} from "./settingsOverscroll";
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
  updates?: AppUpdateController;
  continuousCalibrationSlot?: () => JSX.Element;
  firmwareToolSlot?: () => JSX.Element;
  audio?: ResetCountdownAudio;
  resetDelaysMs?: () => Partial<ResetDelaysMs>;
  onSelectMountingMethod?: (method: Exclude<QuickMountingMethod, "unknown">, algorithm?: QuickStepAlgorithm) => Promise<unknown> | void;
}

type Section = (typeof SETTINGS_SECTIONS)[number];
const routes = new Map<string, Section>(SETTINGS_SECTIONS.map((section) => [`/settings/${section}`, section]));

function page(section: Section, props: SettingsRouterProps, onScrollEdge?: (edge: ScrollEdgeState) => void) {
  switch (section) {
    case "tracking": return <TrackingSettings store={props.store} settings={props.settings} />;
    case "trackers": return <TrackersSettings store={props.store} settings={props.settings} />;
    case "remote-receivers": return <RemoteReceiversSettings store={props.store} />;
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
    case "routing": return <RoutingSettings store={props.store} settings={props.settings} router={props.router} />;
    case "game-offsets": return (
      <GameOffsetsSettings
        store={props.store}
        settings={props.settings}
        router={props.router}
        audio={props.audio}
        resetDelaysMs={props.resetDelaysMs}
        onSelectMountingMethod={props.onSelectMountingMethod}
      />
    );
    case "driver": return <DriverSettings store={props.store} settings={props.settings} router={props.router} />;
    case "osc/vrchat": return <VrchatOscSettings store={props.store} settings={props.settings} router={props.router} />;
    case "osc/vmc": return <VmcSettings store={props.store} settings={props.settings} router={props.router} />;
    case "vrc-warnings": return <VrcWarningsSettings store={props.store} settings={props.settings} />;
    case "maintenance": return <MaintenanceSettings store={props.store} settings={props.settings} />;
    case "plugins": return <PluginsSettings store={props.store} settings={props.settings} />;
    case "advanced": return <AdvancedSettings store={props.store} settings={props.settings} />;
    case "serial": return <SerialSettings store={props.store} settings={props.settings} onScrollEdge={onScrollEdge} />;
    case "logs": return <LogsSettings store={props.store} settings={props.settings} onScrollEdge={onScrollEdge} />;
    case "diagnostics": return <ConnectionDiagnosticsSettings store={props.store} settings={props.settings} />;
    case "about": return <AboutSettings store={props.store} settings={props.settings} buildInfo={props.buildInfo} updates={props.updates} />;
    case "continuous-calibration": return props.continuousCalibrationSlot?.() ?? <Text class="text-muted-foreground">{props.store.t("settings-host-feature_unavailable", { feature: props.store.t("settings-sidebar-continuous_calibration") })}</Text>;
    case "firmware-tool": return props.firmwareToolSlot?.() ?? <Text class="text-muted-foreground">{props.store.t("settings-host-feature_unavailable", { feature: props.store.t("settings-sidebar-firmware-tool") })}</Text>;
  }
}

function SettingsContent(
  props: SettingsRouterProps & {
    section: Section;
    awaitingIdleAfterSwitch: boolean;
    onWheelSectionSwitch: () => void;
    onWheelIdleCleared: () => void;
  },
) {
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

  const wheelState = createWheelOverscrollState(Date.now(), props.awaitingIdleAfterSwitch);
  let atTop = true;
  let atBottom = true;
  let scrollY = 0;
  let viewportHeight = 0;
  let contentHeight = 0;
  let touchStartAtTop = false;
  let touchStartAtBottom = false;
  let activeDragDir: OverscrollDirection | null = null;
  let wheelResetTimer: ReturnType<typeof setTimeout> | null = null;

  const pullDir = signal<OverscrollDirection | null>(null);
  const pullMode = signal<"touch" | "wheel">("touch");
  const pullRaw = signal(0);
  const pullOffset = signal(0);
  const activeTriggerPx = () => (pullMode() === "wheel" ? WHEEL_TRIGGER_PX : TOUCH_TRIGGER_PX);
  const activeDeadzonePx = () => (pullMode() === "wheel" ? WHEEL_DEADZONE_PX : TOUCH_DEADZONE_PX);
  const pullProgress = computed(() => pullProgressRatio(pullRaw(), activeTriggerPx(), activeDeadzonePx()));
  const pullReady = computed(() => pullRaw() >= activeTriggerPx());
  const pullVisible = computed(() => pullRaw() > activeDeadzonePx());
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

  function scheduleWheelIdleReset(rawPx: number) {
    clearWheelTimer();
    wheelResetTimer = setTimeout(() => {
      wheelResetTimer = null;
      resetPull();
    }, wheelIdleResetDelayMs(rawPx));
  }

  function resetPull() {
    clearWheelTimer();
    resetWheelOverscrollState(wheelState);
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
    if (nextAtTop && !atTop) wheelState.topReachedAt = now;
    if (nextAtBottom && !atBottom) wheelState.bottomReachedAt = now;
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
    untracked(() => setEdgeState(edge.atTop, edge.atBottom));
  }

  function handleWheel(e: WheelEvent) {
    const wasAwaitingIdle = wheelState.awaitingIdleAfterSwitch;
    const result = stepWheelOverscroll(wheelState, {
      deltaX: e.delta.x,
      deltaY: e.delta.y,
      deltaMode: e.deltaMode,
      nowMs: Date.now(),
      atTop,
      atBottom,
      hasPrev: prevSection() !== null,
      hasNext: nextSection() !== null,
    });
    if (wasAwaitingIdle && !wheelState.awaitingIdleAfterSwitch) {
      props.onWheelIdleCleared();
    }
    switch (result.action) {
      case "noop":
        if (result.scheduleIdleReset) scheduleWheelIdleReset(wheelState.raw);
        return;
      case "reset":
        resetPull();
        return;
      case "navigate": {
        const target = result.dir === "prev" ? prevSection() : nextSection();
        resetPull();
        if (target) {
          props.onWheelSectionSwitch();
          props.router.navigate(target.route);
        }
        return;
      }
      case "update":
        pullMode.set("wheel");
        pullDir.set(result.dir);
        pullRaw.set(result.raw);
        pullOffset.set(result.offset);
        if (result.scheduleIdleReset) scheduleWheelIdleReset(result.raw);
        return;
    }
  }

  const panResponder = PanResponder.create({
    onStartShouldSetPanResponderCapture: () => {
      touchStartAtTop = atTop;
      touchStartAtBottom = atBottom;
      return false;
    },
    onStartShouldSetPanResponder: () => false,
    onMoveShouldSetPanResponderCapture: (_e, g) => {
      if (Math.abs(g.dy) < TOUCH_CAPTURE_PX || Math.abs(g.dy) <= Math.abs(g.dx) * 1.35) return false;
      if (g.dy > TOUCH_CAPTURE_PX && touchStartAtTop && atTop && prevSection() !== null) {
        activeDragDir = "prev";
        return true;
      }
      if (g.dy < -TOUCH_CAPTURE_PX && touchStartAtBottom && atBottom && nextSection() !== null) {
        activeDragDir = "next";
        return true;
      }
      return false;
    },
    onPanResponderTerminationRequest: () => false,
    onPanResponderMove: (_e, g) => {
      if (activeDragDir === null) return;
      const raw = activeDragDir === "prev" ? Math.max(0, g.dy) : Math.max(0, -g.dy);
      pullMode.set("touch");
      if (raw <= TOUCH_DEADZONE_PX) {
        pullDir.set(null);
        pullRaw.set(raw);
        pullOffset.set(0);
        return;
      }
      pullDir.set(activeDragDir);
      pullRaw.set(raw);
      pullOffset.set(dampedPullOffset(raw, TOUCH_TRIGGER_PX, TOUCH_DEADZONE_PX));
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
          <View class="h-1.5 w-full flex-row overflow-hidden rounded-full bg-secondary">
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
      {...(!platform.desktop && props.section !== "game-offsets" ? panResponder.panHandlers : {})}
      onWheel={platform.desktop && props.section !== "game-offsets" ? handleWheel : undefined}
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
      <If when={pullDir() === "prev" && pullVisible() ? prevSection() : null}>
        {(prev) => renderPullIndicator("prev", prev())}
      </If>
      <If when={pullDir() === "next" && pullVisible() ? nextSection() : null}>
        {(next) => renderPullIndicator("next", next())}
      </If>
    </View>
  );
}

/** Dispatches each settings route without importing a sibling page. */
export function SettingsRouter(props: SettingsRouterProps) {
  const section = () => routes.get(props.router.route()) ?? "tracking";
  const route = (): SettingsRoute => `/settings/${section()}`;
  let pendingWheelIdleAfterSwitch = false;
  return (
    <SettingsLayout
      router={props.router}
      route={route()}
      t={props.store.t}
      sidebarWidth={props.settings?.values?.()?.settingsSidebarWidth ?? SETTINGS_SIDEBAR_DEFAULT_WIDTH}
      onSidebarWidthChange={props.settings?.set
        ? (width) => { void props.settings!.set!("settingsSidebarWidth", width, props.store.profileEpoch()); }
        : undefined}
    >
      <Each of={[section()]} key={(item) => item}>
        {(selected) => {
          const awaitingIdle = pendingWheelIdleAfterSwitch;
          pendingWheelIdleAfterSwitch = false;
          return (
            <SettingsContent store={props.store} router={props.router} settings={props.settings}
              audio={props.audio}
              resetDelaysMs={props.resetDelaysMs}
              onSelectMountingMethod={props.onSelectMountingMethod}
              onPreviewResetSound={props.onPreviewResetSound}
              onPreviewSoundSlot={props.onPreviewSoundSlot}
              androidNotificationPermission={props.androidNotificationPermission}
              onRequestAndroidNotificationPermission={props.onRequestAndroidNotificationPermission}
              onOpenAndroidNotificationSettings={props.onOpenAndroidNotificationSettings}
              buildInfo={props.buildInfo}
              updates={props.updates}
              continuousCalibrationSlot={props.continuousCalibrationSlot} firmwareToolSlot={props.firmwareToolSlot}
              section={selected()}
              awaitingIdleAfterSwitch={awaitingIdle}
              onWheelSectionSwitch={() => { pendingWheelIdleAfterSwitch = true; }}
              onWheelIdleCleared={() => { pendingWheelIdleAfterSwitch = false; }}
            />
          );
        }}
      </Each>
    </SettingsLayout>
  );
}
