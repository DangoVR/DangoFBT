import { computed, PanResponder, Scroll, signal, Text, View, type JSX, type ScrollEvent } from "nsh";
import type { CustomSoundSlot } from "../../desktop/audio";
import { getPlatformCapabilities, isSettingsRouteSupported } from "../../lib/platformCapabilities";
import { SETTINGS_SECTIONS, type AppRouter, type EngineStore, type SettingsRoute } from "../../store";
import { Button, Icon } from "../../ui";
import { AppearanceSettings, BehaviorSettings, ChecklistSettings, HomeSettings, KeybindSettings, ProfilesSettings } from "./AppAndProfilesSettings";
import { AboutSettings, AdvancedSettings, ConnectionDiagnosticsSettings, LogsSettings, type AppBuildInfo } from "./DiagnosticsSettings";
import { MaintenanceSettings } from "./MaintenanceSettings";
import { DriverSettings, RoutingSettings, VmcSettings, VrchatOscSettings, VrcWarningsSettings } from "./IntegrationsSettings";
import { getOrderedSettingsSections, SettingsLayout } from "./SettingsLayout";
import { ResetsSettings, TrackersSettings, TrackingSettings } from "./TrackingAndResetsSettings";
import { SerialSettings } from "./UtilitiesSettings";
import type { SettingsBackend } from "./settingsBackend";

export interface SettingsRouterProps {
  router: AppRouter;
  store: EngineStore;
  settings?: SettingsBackend;
  onPreviewResetSound?: () => void;
  onPreviewSoundSlot?: (slot: CustomSoundSlot) => void;
  buildInfo?: AppBuildInfo;
  stayAlignedSlot?: () => JSX.Element;
  firmwareToolSlot?: () => JSX.Element;
}

type Section = (typeof SETTINGS_SECTIONS)[number];
const routes = new Map<string, Section>(SETTINGS_SECTIONS.map((section) => [`/settings/${section}`, section]));

function page(section: Section, props: SettingsRouterProps) {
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
    case "serial": return <SerialSettings store={props.store} settings={props.settings} />;
    case "logs": return <LogsSettings store={props.store} settings={props.settings} />;
    case "diagnostics": return <ConnectionDiagnosticsSettings store={props.store} settings={props.settings} />;
    case "about": return <AboutSettings store={props.store} settings={props.settings} buildInfo={props.buildInfo} />;
    case "stay-aligned": return props.stayAlignedSlot?.() ?? <Text class="text-muted-foreground">{props.store.t("settings-host-feature_unavailable", { feature: props.store.t("settings-sidebar-stay_aligned") })}</Text>;
    case "firmware-tool": return props.firmwareToolSlot?.() ?? <Text class="text-muted-foreground">{props.store.t("settings-host-feature_unavailable", { feature: props.store.t("settings-sidebar-firmware-tool") })}</Text>;
  }
}

const PULL_NEXT_TRIGGER_PX = 100;
const PULL_NEXT_MAX_OFFSET_PX = 68;

function dampedPullOffset(rawPx: number): number {
  if (rawPx <= 0) return 0;
  return Math.min(PULL_NEXT_MAX_OFFSET_PX, (rawPx * 0.45) / (1 + rawPx / 240));
}

function SettingsContent(props: SettingsRouterProps & { section: Section }) {
  const route = (): SettingsRoute => `/settings/${props.section}`;
  const capabilities = getPlatformCapabilities();
  const supported = () => isSettingsRouteSupported(route(), capabilities);
  const compact = () => props.router.breakpoints().compactShell;
  const ownsScroll = () => supported() && (props.section === "serial" || props.section === "logs" || props.section === "stay-aligned" || props.section === "firmware-tool");

  const orderedSections = getOrderedSettingsSections(capabilities);
  const nextSection = computed(() => {
    const idx = orderedSections.findIndex((item) => item.route === route());
    return idx >= 0 && idx + 1 < orderedSections.length ? orderedSections[idx + 1]! : null;
  });

  // Start true so short sections that do not overflow can immediately pull up to advance.
  let atBottom = true;
  const pullRaw = signal(0);
  const pullOffset = signal(0);
  const pullProgress = computed(() => Math.min(1, pullRaw() / PULL_NEXT_TRIGGER_PX));
  const pullReady = computed(() => pullRaw() >= PULL_NEXT_TRIGGER_PX);

  function resetPull() {
    pullRaw.set(0);
    pullOffset.set(0);
  }

  function handleScroll(e: ScrollEvent) {
    const maxY = Math.max(0, e.contentSize.height - e.size.height);
    atBottom = maxY <= 2 || e.offset.y >= maxY - 6;
  }

  const panResponder = PanResponder.create({
    onStartShouldSetPanResponder: () => false,
    onMoveShouldSetPanResponderCapture: (_e, g) =>
      compact()
      && nextSection() !== null
      && atBottom
      && g.dy < -10
      && Math.abs(g.dy) > Math.abs(g.dx) * 1.4,
    onPanResponderTerminationRequest: () => false,
    onPanResponderMove: (_e, g) => {
      const raw = Math.max(0, -g.dy);
      pullRaw.set(raw);
      pullOffset.set(dampedPullOffset(raw));
    },
    onPanResponderRelease: () => {
      const ready = pullRaw() >= PULL_NEXT_TRIGGER_PX;
      const target = nextSection();
      resetPull();
      if (ready && target) {
        props.router.navigate(target.route);
      }
    },
    onPanResponderTerminate: () => {
      resetPull();
    },
  });

  return (
    <If when={ownsScroll()} else={(
      <View class="min-h-0 flex-1 overflow-hidden" {...panResponder.panHandlers}>
        <View
          class={`min-h-0 flex-1 ${pullOffset() === 0 ? "transition duration-150 ease-out motion-reduce:transition-none" : ""}`}
          style={{ transform: [{ translateY: -pullOffset() }] }}
        >
          <Scroll class="min-h-0 flex-1" contentClass="gap-3 pb-3" onScroll={handleScroll}>
            <If when={!supported()} else={(
              <>
                <If when={!props.settings}>
                  <Text class="text-(length:--type-sm) text-muted-foreground">{props.store.t("settings-host-service_unavailable")}</Text>
                </If>
                {page(props.section, props)}
              </>
            )}>
              <Text testID="settings-section-unavailable" class="text-(length:--type-sm) text-muted-foreground">
                {props.store.t("settings-host-feature_unavailable", { feature: props.section })}
              </Text>
            </If>
            <If when={compact() ? nextSection() : null}>
              {(next) => {
                const nextTitle = () => props.store.t(next().titleKey);
                return (
                  <View class="pt-1 pb-2">
                    <Button
                      testID="settings-pull-next"
                      variant="ghost"
                      size="sm"
                      class={`h-auto w-full flex-col items-stretch gap-1.5 rounded-xl border px-3 py-2.5 ${
                        pullReady() ? "border-ring bg-primary/15" : "border-border/60 bg-card/60"
                      }`}
                      accessibilityLabel={props.store.t(
                        pullReady() ? "settings-pull_next-release" : "settings-pull_next-hint",
                        { section: nextTitle() },
                      )}
                      onPress={() => props.router.navigate(next().route)}
                    >
                      <View class="flex-row items-center justify-center gap-1.5">
                        <Icon
                          name={pullReady() ? "arrow-right" : "chevron-up"}
                          size={14}
                          tone={pullReady() ? "primary" : "muted-foreground"}
                        />
                        <Text class={`text-(length:--type-xs) font-medium ${pullReady() ? "text-primary" : "text-muted-foreground"}`}>
                          {props.store.t(
                            pullReady() ? "settings-pull_next-release" : "settings-pull_next-hint",
                            { section: nextTitle() },
                          )}
                        </Text>
                      </View>
                      <View class="h-1 w-full flex-row overflow-hidden rounded-full bg-secondary">
                        <View
                          class={`h-full rounded-full ${pullReady() ? "bg-primary" : "bg-primary/60"}`}
                          style={{ flexGrow: pullProgress(), flexShrink: 0, flexBasis: 0 }}
                        />
                        <View style={{ flexGrow: Math.max(0, 1 - pullProgress()), flexShrink: 0, flexBasis: 0 }} />
                      </View>
                    </Button>
                  </View>
                );
              }}
            </If>
          </Scroll>
        </View>
      </View>
    )}>
      {page(props.section, props)}
    </If>
  );
}

/** Dispatches each settings route without importing a sibling page. */
export function SettingsRouter(props: SettingsRouterProps) {
  const section = () => routes.get(props.router.route()) ?? "tracking";
  const route = (): SettingsRoute => `/settings/${section()}`;
  return (
    <SettingsLayout router={props.router} route={route()} t={props.store.t}>
      <Each of={[section()]}>
        {(selected) => (
          <SettingsContent store={props.store} router={props.router} settings={props.settings}
            onPreviewResetSound={props.onPreviewResetSound}
            onPreviewSoundSlot={props.onPreviewSoundSlot}
            buildInfo={props.buildInfo}
            stayAlignedSlot={props.stayAlignedSlot} firmwareToolSlot={props.firmwareToolSlot} section={selected()} />
        )}
      </Each>
    </SettingsLayout>
  );
}
