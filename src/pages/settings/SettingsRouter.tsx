import { Scroll, Text, type JSX } from "nsh";
import type { CustomSoundSlot } from "../../desktop/audio";
import { getPlatformCapabilities, isSettingsRouteSupported } from "../../lib/platformCapabilities";
import { SETTINGS_SECTIONS, type AppRouter, type EngineStore, type SettingsRoute } from "../../store";
import { AppearanceSettings, BehaviorSettings, ChecklistSettings, HomeSettings, KeybindSettings, ProfilesSettings } from "./AppAndProfilesSettings";
import { AboutSettings, AdvancedSettings, ConnectionDiagnosticsSettings, LogsSettings, type AppBuildInfo } from "./DiagnosticsSettings";
import { MaintenanceSettings } from "./MaintenanceSettings";
import { DriverSettings, RoutingSettings, VmcSettings, VrchatOscSettings, VrcWarningsSettings } from "./IntegrationsSettings";
import { SettingsLayout } from "./SettingsLayout";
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

function SettingsContent(props: SettingsRouterProps & { section: Section }) {
  const route = (): SettingsRoute => `/settings/${props.section}`;
  const supported = () => isSettingsRouteSupported(route(), getPlatformCapabilities());
  const ownsScroll = () => supported() && (props.section === "serial" || props.section === "logs" || props.section === "stay-aligned" || props.section === "firmware-tool");
  return (
    <If when={ownsScroll()} else={(
      <Scroll class="min-h-0 flex-1" contentClass="gap-3 pb-3">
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
      </Scroll>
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
