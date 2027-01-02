import { batch, cleanup, computed, effect, keymap, List, platform, reduceMotion, signal, Text, View, windowSize, type InputRef, type JSX, type ListRef } from "nsh";
import {
  getPlatformCapabilities,
  hasDesktopMaintenanceFeatures,
  isDestinationRouteSupported,
  supportsSteamVrOutputs,
  type PlatformCapabilities,
} from "../lib/platformCapabilities";
import {
  findVisibleDevicesWorkspaceTab,
  quickCommandPluginEntries,
  type PluginQuickCommand,
} from "../lib/plugins";
import { SETTINGS_SECTIONS, type RouteId, type SettingsRoute, type Translate } from "../store/types";
import { Button, IconButton } from "../ui/Button";
import { Input } from "../ui/Controls";
import { Dialog, Tooltip } from "../ui/Overlays";

export interface SettingsSearchDestination {
  readonly id?: string;
  readonly route: RouteId;
  readonly titleKey: string;
  readonly descriptionKey: string;
  readonly keywordKeys?: readonly string[];
  readonly aliases?: string;
  /** When set, navigating highlights the setting whose localized label matches this key. */
  readonly highlightKey?: string;
}

interface IndexedDestination {
  readonly id: string;
  readonly route: RouteId;
  readonly title: string;
  readonly description: string;
  readonly highlightLabel?: string;
  readonly searchText: string;
}

interface IndexedPluginCommand {
  readonly id: string;
  readonly pluginCommandId: string;
  readonly title: string;
  readonly description: string;
  readonly searchText: string;
  readonly onSelect: () => void | Promise<void>;
}

type QuickSearchItem = IndexedDestination | IndexedPluginCommand;

function buildSettingsMessages(
  caps: PlatformCapabilities,
): Record<SettingsRoute, readonly [string, string, readonly string[]]> {
  const steamVrOutputs = supportsSteamVrOutputs(caps);
  return {
    "/settings/tracking": [
      "settings-sidebar-tracking",
      "settings-general-tracker_mechanics-filtering-smoothing-strength-description",
      [
        "settings-general-tracker_mechanics-filtering",
        "settings-general-tracker_mechanics-filtering-smoothing-strength",
        "settings-general-tracker_mechanics-filtering-adaptive_smoothing",
        "settings-general-tracker_mechanics-filtering-prediction-strength",
        "settings-general-fk_settings-leg_fk",
        "settings-general-fk_settings-knee_separation",
        "settings-general-fk_settings-leg_tweak-skating_correction",
        "settings-general-fk_settings-leg_tweak-skating_correction-amount",
        "settings-general-fk_settings-leg_tweak-floor_clip",
        "settings-general-fk_settings-leg_tweak-foot_plant",
        "settings-general-fk_settings-leg_tweak-toe_snap",
        "settings-general-fk_settings-position_group",
        "settings-general-fk_settings-ik",
        "settings-general-fk_settings-constraints_group",
        "settings-general-fk_settings-enforce_joint_constraints",
        "settings-general-fk_settings-constraint_mode",
        "settings-general-fk_settings-constraint_mode-anatomical",
        "settings-general-fk_settings-constraint_mode-classic",
        "settings-general-fk_settings-skeleton_settings-ratios",
        "settings-general-fk_settings-skeleton_settings-impute_spine_from_upper_to_lower",
        "settings-general-fk_settings-skeleton_settings-spine_curvature",
        "settings-general-fk_settings-skeleton_settings-interpolate_upper_legs_twist_with_lower_legs",
        "settings-general-fk_settings-knee_alignment",
        "settings-general-fk_settings-knee_alignment-standing_left",
        "settings-general-fk_settings-knee_alignment-standing_right",
        "settings-general-fk_settings-knee_alignment-bent_left",
        "settings-general-fk_settings-knee_alignment-bent_right",
      ],
    ],
    "/settings/trackers": [
      "settings-sidebar-trackers",
      "settings-general-tracker_mechanics-timeout_delay-description",
      [
        ...(caps.os === "ios" ? ["settings-ipad-hid-title"] : []),
        "settings-general-tracker_mechanics-magnetometer_group",
        "settings-general-tracker_mechanics-use_mag_on_all_trackers",
        "settings-general-tracker_mechanics-connection_group",
        "settings-general-tracker_mechanics-timeout_delay",
        "settings-general-tracker_mechanics-trackers_over_usb",
      ],
    ],
    "/settings/remote-receivers": [
      "hid-forward-title",
      "hid-forward-description",
      [
        "hid-forward-host",
        "hid-forward-relay",
        "hid-forward-name",
        "hid-forward-port",
        "hid-forward-target",
        "hid-forward-redundancy-mode",
        "hid-forward-trusted",
        ...(caps.isAndroid ? [
          "hid-forward-battery",
          "hid-forward-awake",
        ] : []),
      ],
    ],
    "/settings/resets": [
      "settings-sidebar-resets",
      "settings-general-mounting_method-description",
      [
        "settings-general-mounting_method",
        "mounting_method-step",
        "mounting_method-pose",
        "mounting_method-manual",
        "settings-general-step_mounting_algorithm",
        "settings-general-step_mounting_algorithm-enhanced",
        "settings-general-step_mounting_algorithm-quick",
        "settings-general-step_mounting_algorithm-classic",
        "settings-general-fk_settings-arms_mounting_reset_mode",
        "settings-general-fk_settings-leg_fk-reset_mounting_feet-v1",
        "settings-general-fk_settings-leg_fk-mounting_foot_yaw",
        "settings-general-gesture_control-subtitle",
        "settings-general-gesture_control-yawReset-name",
        "settings-general-gesture_control-fullReset-name",
        "settings-general-gesture_control-mountingReset-name",
        "settings-general-gesture_control-tapsTrackersOverThreshold",
        "settings-general-fk_settings-reset_behaviour_group",
        "settings-general-tracker_mechanics-yaw-reset-smooth-time",
        "settings-general-fk_settings-reset_settings-reset_reliable_reference_attitude",
        "settings-general-tracker_mechanics-save_mounting_reset",
        "settings-general-fk_settings-reset_settings-auto_lying_yaw_reset",
      ],
    ],
    "/settings/continuous-calibration": [
      "settings-sidebar-continuous_calibration",
      "settings-continuous_calibration-enabled-label-description",
      [
        "settings-continuous_calibration-enabled-label",
        "settings-continuous_calibration-bypass-label",
        "settings-continuous_calibration-status_group",
        "settings-continuous_calibration-trackers_group",
        "settings-continuous_calibration-debug-label",
        "settings-continuous_calibration-debug-copy-label",
      ],
    ],
    "/settings/profiles": [
      "settings-sidebar-profiles",
      "settings-profiles-settings-description",
      [
        "settings-profiles-settings",
        "settings-profiles-user",
        "settings-profiles-create",
        "settings-profiles-rename",
        "settings-profiles-duplicate",
        "settings-profiles-delete",
        "official-import-title",
      ],
    ],
    "/settings/appearance": [
      "settings-interface-appearance",
      "settings-general-interface-theme-description",
      [
        "settings-general-interface-theme",
        "settings-interface-appearance-font",
        "settings-interface-appearance-fallback_font",
        "settings-interface-appearance-font_size",
        "settings-general-interface-lang",
        "settings-interface-appearance-date_format",
      ],
    ],
    "/settings/behavior": [
      "settings-interface-behavior",
      "settings-general-interface-feedback_sound-description",
      [
        ...(caps.isAndroid ? ["android-notification-permission-title"] : []),
        "settings-general-interface-feedback_sound",
        "settings-general-interface-feedback_sound-volume",
        "settings-general-interface-connected_trackers_warning",
        ...(caps.desktopFileDialogs ? ["settings-interface-sounds-custom_title"] : []),
        ...(caps.desktopLifecycle ? [
          "settings-interface-behavior-close_behavior",
          "settings-interface-behavior-gamepad_navigation",
          "settings-interface-behavior-start_on_boot",
          "settings-interface-behavior-start_with_steamvr",
          "settings-interface-behavior-close_with_steamvr",
          ...(steamVrOutputs ? [
            "settings-interface-behavior-steamvr_overlay",
            "settings-interface-behavior-steamvr_tracker_alerts",
            "settings-interface-behavior-steamvr_hid_tracker_alerts",
            "settings-interface-behavior-steamvr_low_battery_alerts",
            "settings-interface-behavior-steamvr_calibration_guide",
          ] : []),
          "settings-general-interface-discord_presence",
        ] : []),
        "settings-interface-behavior-performance",
        "settings-interface-behavior-fast_mode",
        "settings-interface-behavior-privacy_group",
        "settings-interface-behavior-error_tracking-label",
      ],
    ],
    "/settings/home": [
      "settings-sidebar-home",
      "settings-home-list-layout-desc",
      [
        "settings-home-list-layout",
        "settings-home-table_columns",
        ...(!caps.isMobile ? [
          "settings-home-sidebar",
          "settings-home-sidebar_layout",
          "settings-home-preview_height",
        ] : []),
        "settings-interface-behavior-skeleton_mesh",
        "settings-home-trackers",
        "settings-home-tracker_display",
        "settings-home-tracker_display-battery_voltage",
        "settings-home-tracker_display-numeric_signal",
        "tracker-mounting-angle",
        "settings-home-tracker_display-status_details",
        "tracker-table-column-type",
        "tracker-table-column-battery",
        "tracker-table-column-ping",
        "tracker-table-column-tps",
        "tracker-table-column-rotation",
        "tracker-table-column-temperature",
        "tracker-table-column-linear-acceleration",
        "tracker-table-column-position",
        "tracker-table-column-continuous_calibration",
        "tracker-table-column-url",
        "tracker-table-column-pairing_id",
      ],
    ],
    "/settings/checklist": [
      "settings-sidebar-checklist",
      "settings-tracking_checklist-active_steps-desc",
      ["settings-tracking_checklist-active_steps"],
    ],
    "/settings/keybinds": [
      "settings-sidebar-keybinds",
      "settings-keybinds-description",
      [
        "settings-keybinds_full-reset",
        "settings-keybinds_yaw-reset",
        "settings-keybinds_mounting-reset",
        "settings-keybinds_feet-mounting-reset",
        "settings-keybinds_pause-tracking",
      ],
    ],
    "/settings/routing": [
      "settings-routing",
      "settings-routing-description",
      [
        "settings-routing-mode",
        "settings-routing-automatic-label",
        "settings-routing-fallback-label",
        "settings-routing-outputs",
        "settings-routing-bones",
      ],
    ],
    "/settings/driver": [
      "settings-sidebar-driver",
      "settings-driver-enable-description",
      [
        "settings-driver-enable",
        "settings-driver-tracker-output",
        "settings-driver-status-title",
        "settings-driver-velocity",
        "settings-driver-keep_output_on_exit",
        "settings-driver-controller_fallback-group",
        "settings-driver-controller_fallback-enable",
        "settings-driver-controller_fallback-deadzone",
        "settings-driver-controller_fallback-interpolation",
        "settings-driver-controller_fallback-interpolation_range",
      ],
    ],
    "/settings/osc/vrchat": [
      "settings-sidebar-vrchat_osc",
      "settings-osc-vrchat-status-network-mode-description",
      [
        "settings-osc-vrchat-avatar",
        "settings-osc-vrchat-enable",
        "settings-osc-vrchat-status-title",
        "settings-osc-vrchat-status-oscquery",
        "settings-osc-vrchat-send_toes",
        "settings-osc-vrchat-send_head",
        "settings-osc-vrchat-status-network-mode",
        "settings-osc-vrchat-network-port_in.label",
        "settings-osc-vrchat-network-port_out.label",
        "settings-osc-vrchat-network-address",
      ],
    ],
    "/settings/osc/vmc": [
      "settings-sidebar-osc_vmc",
      "settings-osc-vmc-description",
      [
        "settings-mocap-position_group",
        "settings-general-fk_settings-self_localization-title",
        "preview-recenter_mocap",
        "settings-mocap-bvh_group",
        "settings-interface-behavior-bvh_directory",
        "settings-osc-vmc-enable",
        "settings-osc-vmc-status-title",
        "settings-osc-vmc-vrm",
        "settings-osc-vmc-anchor_hip",
        "settings-osc-vmc-mirror_tracking",
        "settings-osc-vmc-network_group",
        "settings-osc-vmc-network-port_in.label",
        "settings-osc-vmc-network-port_out.label",
        "settings-osc-vmc-network-address",
      ],
    ],
    "/settings/serial": [
      "settings-serial",
      "settings-serial-description",
      [
        "settings-serial-reboot",
        "settings-serial-factory_reset",
        "settings-serial-clear_pairing",
        "settings-serial-calibrate",
        "settings-serial-six_side_calibrate",
        "settings-serial-enter_pairing",
        "settings-serial-dfu",
        "settings-serial-device_info",
        "settings-serial-get_wifi_scan",
        "settings-serial-keep_open",
        "settings-serial-save_logs",
      ],
    ],
    "/settings/logs": [
      "settings-logs",
      "settings-logs-description",
      [
        "settings-logs-tab-live",
        "settings-logs-export-all",
        "settings-logs-level",
        "settings-logs-sources",
        "settings-logs-clear",
        "settings-logs-export-title",
        "settings-logs-open_folder",
        "settings-logs-search",
      ],
    ],
    "/settings/diagnostics": [
      "settings-sidebar-diagnostics",
      "settings-diagnostics-description",
      [
        "settings-diagnostics-summary-title",
        "settings-diagnostics-trackers-title",
        "settings-diagnostics-events-title",
      ],
    ],
    "/settings/firmware-tool": [
      "settings-sidebar-firmware-tool",
      "firmware_tool-description",
      [],
    ],
    "/settings/vrc-warnings": [
      "settings-sidebar-vrc_warnings",
      "vrc_config-page-big_menu-desc",
      [
        "vrc_config-legacy_mode",
        "vrc_config-disable_shoulder_tracking",
        "vrc_config-user_height",
        "vrc_config-calibration_visuals",
        "vrc_config-tracker_model",
        "vrc_config-spine_mode",
        "vrc_config-avatar_measurement_type",
      ],
    ],
    "/settings/advanced": [
      "settings-utils-advanced",
      "settings-utils-advanced-open_data-description-v1",
      [
        "settings-utils-advanced-developer_group",
        "settings-general-interface-dev_mode",
        "settings-general-interface-dev_mode-description",
        "widget-developer_mode-high_contrast",
        "widget-developer_mode-precise_rotation",
        "widget-developer_mode-raw_slime_rotation",
        "settings-utils-advanced-open_data-v1",
        "settings-utils-advanced-open_logs",
        "settings-config-title",
        "official-import-title",
        "settings-utils-advanced-danger_zone",
        "settings-utils-advanced-reset-gui",
        "settings-utils-advanced-reset-server",
        "settings-utils-advanced-reset-all",
      ],
    ],
    "/settings/maintenance": hasDesktopMaintenanceFeatures(caps)
      ? [
          "settings-sidebar-maintenance",
          "settings-maintenance-description",
          [
            "settings-maintenance-backup-title",
            ...(caps.configBackupExport ? ["settings-maintenance-backup-export"] : []),
            "settings-maintenance-backup-import",
            ...(caps.steamvr ? [
              "settings-maintenance-driver-title",
              "settings-maintenance-driver-register",
              "settings-maintenance-driver-switch_rust",
              "settings-maintenance-driver-switch_official",
            ] : []),
            ...(steamVrOutputs ? [
              "settings-maintenance-bindings-title",
              "settings-maintenance-bindings-autostart",
            ] : []),
            ...(caps.desktopFileDialogs ? [
              "settings-maintenance-tools-title",
              "settings-maintenance-tools-open_script",
              "settings-maintenance-tools-open_app_dir",
            ] : []),
            ...(caps.desktopLifecycle ? [
              "settings-maintenance-unregister_all-title",
              "settings-maintenance-unregister_all-action",
            ] : []),
          ],
        ]
      : [
          caps.configBackupExport
            ? "settings-maintenance-backup-title"
            : "settings-maintenance-backup-mobile_title",
          caps.configBackupExport
            ? "settings-maintenance-backup-description"
            : "settings-maintenance-backup-mobile_description",
          [
            ...(caps.configBackupExport ? ["settings-maintenance-backup-export"] : []),
            "settings-maintenance-backup-import",
          ],
        ],
    "/settings/plugins": [
      "settings-sidebar-plugins",
      "settings-plugins-panels_description",
      [
        "settings-plugins-runtime-title",
        "settings-plugins-install-title",
      ],
    ],
    "/settings/about": [
      caps.appUpdateCheck ? "settings-sidebar-about_updates" : "settings-sidebar-about",
      "settings-about-description",
      [
        ...(caps.appUpdateCheck ? ["settings-sidebar-about"] : []),
        "settings-about-project",
        "settings-about-source",
        "settings-about-releases",
        "settings-about-firmware",
        "settings-about-tracker_source",
        "settings-about-receiver_source",
        "settings-about-firmware_releases",
        "settings-about-build_number",
        "settings-about-build_time",
        "settings-about-git_sha",
        ...(caps.appUpdateCheck ? [
          "settings-about-updates-title",
          "settings-about-updates-check",
          "settings-about-updates-channel",
          "settings-about-updates-auto_check",
          "settings-about-updates-distribution",
        ] : []),
        "settings-about-disclaimer-title",
        "settings-about-licenses-title",
      ],
    ],
  };
}

const GAME_OFFSETS_ROUTE: RouteId = "/onboarding/body-proportions/game-offsets";
const DEV_ONLY_GAME_OFFSETS_KEYWORDS: ReadonlySet<string> = new Set([
  "game-offsets-hip",
  "game-offsets-chest",
  "game-offsets-knee",
  "game-offsets-foot",
  "game-offsets-elbow",
  "game-offsets-leg-length",
  "game-offsets-shoulder-width",
  "game-offsets-hip-width",
  "game-offsets-hip-anchor",
  "game-offsets-hip-position",
  "game-offsets-avatar-points",
  "game-offsets-points-enabled",
]);
const GAME_OFFSETS_KEYWORDS: readonly string[] = [
  "game-offsets-enabled",
  "game-offsets-foot-anchor",
  "game-offsets-hip",
  "game-offsets-chest",
  "game-offsets-knee",
  "game-offsets-foot",
  "game-offsets-elbow",
  "game-offsets-arm",
  "game-offsets-arm-length",
  "game-offsets-elbow-shift",
  "game-offsets-leg",
  "game-offsets-leg-length",
  "game-offsets-knee-shift",
  "game-offsets-ankle-mode",
  "game-offsets-ankle-height",
  "game-offsets-ankle-shift",
  "game-offsets-torso",
  "game-offsets-torso-length",
  "game-offsets-chest-shift",
  "game-offsets-chest-anchor",
  "game-offsets-chest-rotation",
  "game-offsets-shoulder-width",
  "game-offsets-hip-width",
  "game-offsets-hip-anchor",
  "game-offsets-hip-position",
  "game-offsets-avatar-points",
  "game-offsets-proportions-enabled",
  "game-offsets-points-enabled",
  "game-offsets-profiles",
  "game-offsets-modes",
];

const NON_SETTINGS_DESTINATIONS: readonly SettingsSearchDestination[] = [
  { route: "/", titleKey: "navbar-home", descriptionKey: "home-no_trackers-title" },
  { route: "/checklist", titleKey: "tracking_checklist", descriptionKey: "settings-tracking_checklist-active_steps-desc" },
  {
    route: "/devices",
    titleKey: "devices-title",
    descriptionKey: "devices-tab-overview",
    keywordKeys: ["devices-pair", "devices-receivers", "devices-channel-manage", "devices-scan-title"],
    aliases: "pairing receiver channel RSSI scan",
  },
  {
    route: "/devices/calibration",
    titleKey: "devices-tab-calibration",
    descriptionKey: "devices-title",
    keywordKeys: ["devices-cal-zro", "devices-cal-accel", "devices-cal-gyro", "devices-cal-mag", "devices-cal-tcal"],
    aliases: "ZRO accelerometer gyro sensitivity magnetometer T-Cal",
  },
  {
    route: "/devices/firmware",
    titleKey: "devices-tab-firmware",
    descriptionKey: "devices-title",
    keywordKeys: ["devices-fw-bootloader"],
    aliases: "ESB OTA UF2 OpenDFU bootloader",
  },
  {
    route: "/devices/dev-tools",
    titleKey: "devices-tab-dev-tools",
    descriptionKey: "devices-title",
    keywordKeys: ["devices-dev-tab-hidlog", "devices-dev-tab-capture", "devices-dev-tab-vqf"],
    aliases: ".hidlog .slimecap VQF replay",
  },
  { route: "/recordings", titleKey: "navbar-recordings", descriptionKey: "motion-record-description" },
  { route: "/vr-mode", titleKey: "navbar-vr_mode", descriptionKey: "preview-tracking" },
  { route: "/onboarding/home", titleKey: "navbar-onboarding", descriptionKey: "settings-utils-advanced" },
  { route: "/onboarding/trackers-assign", titleKey: "navbar-trackers_assign", descriptionKey: "onboarding-assign_trackers-title" },
  { route: "/onboarding/mounting/choose", titleKey: "navbar-mounting", descriptionKey: "onboarding-choose_mounting-description" },
  { route: "/onboarding/body-proportions/scaled", titleKey: "navbar-body_proportions", descriptionKey: "onboarding-user_height-title" },
  { route: "/onboarding/body-proportions/auto", titleKey: "onboarding-automatic_proportions-title", descriptionKey: "navbar-body_proportions" },
  { route: "/onboarding/body-proportions/manual", titleKey: "onboarding-user_height-manual-proportions", descriptionKey: "navbar-body_proportions" },
  {
    route: GAME_OFFSETS_ROUTE,
    titleKey: "game-offsets-title",
    descriptionKey: "game-offsets-description",
    keywordKeys: GAME_OFFSETS_KEYWORDS,
  },
  ...GAME_OFFSETS_KEYWORDS.map((keywordKey) => ({
    id: `${GAME_OFFSETS_ROUTE}#${keywordKey}`,
    route: GAME_OFFSETS_ROUTE,
    titleKey: keywordKey,
    descriptionKey: "game-offsets-title",
    highlightKey: keywordKey,
  })),
  { route: "/firmware-update", titleKey: "firmware-update-title", descriptionKey: "firmware-update-description" },
];

function buildAllDestinations(caps: PlatformCapabilities): readonly SettingsSearchDestination[] {
  const messages = buildSettingsMessages(caps);
  return [
    ...SETTINGS_SECTIONS.map((section) => {
      const route: SettingsRoute = `/settings/${section}`;
      const [titleKey, descriptionKey, keywordKeys] = messages[route];
      return { route, titleKey, descriptionKey, keywordKeys };
    }),
    ...SETTINGS_SECTIONS.flatMap((section) => {
      const route: SettingsRoute = `/settings/${section}`;
      const [sectionTitleKey, , keywordKeys] = messages[route];
      return keywordKeys.map((keywordKey) => ({
        id: `${route}#${keywordKey}`,
        route,
        titleKey: keywordKey,
        descriptionKey: sectionTitleKey,
        highlightKey: keywordKey,
      }));
    }),
    ...NON_SETTINGS_DESTINATIONS,
  ];
}

export const SETTINGS_SEARCH_DESTINATIONS: readonly SettingsSearchDestination[] = buildAllDestinations(
  getPlatformCapabilities(),
)
  .filter((destination) =>
    destination.route !== "/devices/dev-tools"
    && destination.route !== "/devices/calibration"
    && destination.route !== "/onboarding/body-proportions/auto"
    && !(destination.route === GAME_OFFSETS_ROUTE
      && destination.highlightKey !== undefined
      && DEV_ONLY_GAME_OFFSETS_KEYWORDS.has(destination.highlightKey)),
  )
  .map((destination) => (
    destination.route === GAME_OFFSETS_ROUTE && !destination.highlightKey && destination.keywordKeys
      ? { ...destination, keywordKeys: destination.keywordKeys.filter((key) => !DEV_ONLY_GAME_OFFSETS_KEYWORDS.has(key)) }
      : destination
  ));

/** Returns the quick-search destinations supported on the given platform. */
export function getSettingsSearchDestinations(
  caps: PlatformCapabilities = getPlatformCapabilities(),
  developerMode = false,
  destinations?: readonly SettingsSearchDestination[],
): readonly SettingsSearchDestination[] {
  const hasCalibrationTab = findVisibleDevicesWorkspaceTab("calibration") !== undefined;
  const showDevTools = developerMode && caps.developerRawTools;
  const hasDevToolsTab = showDevTools
    && findVisibleDevicesWorkspaceTab("dev-tools", { showDevTools }) !== undefined;
  const filtered = (destinations ?? buildAllDestinations(caps)).filter((destination) => {
    if (destination.route === "/devices/calibration") {
      return hasCalibrationTab && (destinations !== undefined || isDestinationRouteSupported(destination.route, caps));
    }
    if (destination.route === "/devices/dev-tools") return hasDevToolsTab;
    if (!developerMode && destination.route === "/onboarding/body-proportions/auto") return false;
    if (
      !developerMode
      && destination.route === GAME_OFFSETS_ROUTE
      && destination.highlightKey !== undefined
      && DEV_ONLY_GAME_OFFSETS_KEYWORDS.has(destination.highlightKey)
    ) {
      return false;
    }
    return destinations !== undefined || isDestinationRouteSupported(destination.route, caps);
  });
  if (developerMode) return filtered;
  return filtered.map((destination) => (
    destination.route === GAME_OFFSETS_ROUTE && !destination.highlightKey && destination.keywordKeys
      ? { ...destination, keywordKeys: destination.keywordKeys.filter((key) => !DEV_ONLY_GAME_OFFSETS_KEYWORDS.has(key)) }
      : destination
  ));
}

export function buildSearchDestinationsIndex(
  destinations: readonly SettingsSearchDestination[],
  t: Translate,
): readonly IndexedDestination[] {
  return destinations.map((destination) => {
    const title = t(destination.titleKey);
    const description = t(destination.descriptionKey);
    const extra = destination.keywordKeys?.map((key) => t(key)).join(" ") ?? "";
    return {
      id: destination.id ?? destination.route,
      route: destination.route,
      title,
      description,
      highlightLabel: destination.highlightKey ? t(destination.highlightKey) : undefined,
      searchText: `${title} ${description} ${extra} ${destination.aliases ?? ""}`.normalize("NFKC").toLowerCase(),
    };
  });
}

export function buildPluginQuickCommandIndex(
  commands: readonly PluginQuickCommand[],
): readonly IndexedPluginCommand[] {
  const entries: IndexedPluginCommand[] = [];
  for (const command of commands) {
    if (command.visible) {
      try {
        if (!command.visible()) continue;
      } catch {
        continue;
      }
    }
    let title = "";
    try {
      title = typeof command.title === "function" ? command.title() : command.title;
    } catch {
      continue;
    }
    if (!title.trim()) continue;
    let description = "";
    if (command.description) {
      try {
        description = typeof command.description === "function" ? command.description() : command.description;
      } catch {
        description = "";
      }
    }
    let keywords: readonly string[] = [];
    if (command.keywords) {
      try {
        keywords = typeof command.keywords === "function" ? command.keywords() : command.keywords;
      } catch {
        keywords = [];
      }
    }
    entries.push({
      id: `plugin-cmd:${command.id}`,
      pluginCommandId: command.id,
      title,
      description,
      searchText: `${title} ${description} ${keywords.join(" ")}`.normalize("NFKC").toLowerCase(),
      onSelect: command.onSelect,
    });
  }
  return entries;
}

export function filterIndexedDestinations<T extends { readonly title: string; readonly searchText: string }>(
  indexed: readonly T[],
  query: string,
): readonly T[] {
  const normalized = query.normalize("NFKC").toLowerCase().trim();
  if (!normalized) return indexed;
  const terms = normalized.split(/\s+/);
  const matches = indexed.filter((result) => terms.every((term) => result.searchText.includes(term)));
  const titleMatch = matches.findIndex((result) => result.title.normalize("NFKC").toLowerCase().includes(normalized));
  if (titleMatch > 0) matches.unshift(...matches.splice(titleMatch, 1));
  return matches;
}

export interface QuickSearchDialogProps {
  t: Translate;
  navigate: (route: RouteId, options?: { highlight?: string }) => void;
  developerMode?: boolean;
  /** Pass the routes available on the current platform if they differ from the default set. */
  destinations?: readonly SettingsSearchDestination[];
  /** Custom trigger element (defaults to a compact search icon button). */
  renderTrigger?: (openSearch: () => void, shortcutLabel: string) => JSX.Element;
  /** Whether to register the global `mod+k` shortcut (defaults to true). */
  bindShortcut?: boolean;
}

const shortcut = "mod+k";
const searchTitle = "settings-sidebar-search";

/** A modal settings and destination picker with localized search, pointer and keyboard activation. */
export function QuickSearchDialog(props: QuickSearchDialogProps) {
  const open = signal(false);
  const query = signal("");
  const selected = signal<string | null>(null);
  const inputFocused = signal(false);
  const composing = signal(false);
  let input: InputRef | undefined;
  let list: ListRef | undefined;

  const destinations = computed(() =>
    getSettingsSearchDestinations(getPlatformCapabilities(), props.developerMode, props.destinations),
  );
  const pluginCommands = computed(() => buildPluginQuickCommandIndex(quickCommandPluginEntries()));
  const indexed = computed<readonly QuickSearchItem[]>(() => [
    ...buildSearchDestinationsIndex(destinations(), props.t),
    ...pluginCommands(),
  ]);
  const results = computed(() => filterIndexedDestinations(indexed(), query()));
  const selectedIndex = computed(() => Math.max(0, results().findIndex((result) => result.id === selected())));
  const currentResult = computed(() => results()[selectedIndex()]);

  function openSearch() {
    batch(() => {
      query.set("");
      selected.set(null);
      open.set(true);
    });
  }

  function closeSearch() {
    batch(() => {
      open.set(false);
      inputFocused.set(false);
      composing.set(false);
    });
  }

  function activateResult(result: QuickSearchItem) {
    closeSearch();
    if ("onSelect" in result) {
      try {
        const pending = result.onSelect();
        if (pending && typeof pending.catch === "function") {
          void pending.catch(() => undefined);
        }
      } catch {
        // Isolate plugin quick-command errors from Quick Search.
      }
      return;
    }
    props.navigate(result.route, result.highlightLabel ? { highlight: result.highlightLabel } : undefined);
  }

  function moveSelection(direction: -1 | 1) {
    const matches = results();
    if (matches.length === 0) return;
    const index = (selectedIndex() + direction + matches.length) % matches.length;
    selected.set(matches[index]!.id);
    list?.scrollToIndex({ index, viewPosition: 0.5, animated: !reduceMotion() });
  }

  if (props.bindShortcut !== false) {
    keymap.bind(shortcut, () => open() ? closeSearch() : openSearch());
  }
  effect(() => {
    if (!open() || !inputFocused() || composing()) return;
    cleanup(keymap.bind({ up: () => moveSelection(-1), down: () => moveSelection(1) }, {
      when: "always", overFocused: true, repeat: true,
    }));
  });

  function itemTestId(item: QuickSearchItem): string | undefined {
    return "pluginCommandId" in item ? `quick-search-plugin-${item.pluginCommandId}` : undefined;
  }

  const shortcutLabel = platform.desktop ? (platform.os === "macos" ? "⌘ K" : "Ctrl K") : "";
  const listHeight = () => Math.min(420, Math.max(220, Math.round(windowSize().height * 0.52)));

  return (
    <>
      {props.renderTrigger ? props.renderTrigger(openSearch, shortcutLabel) : (
        <IconButton
          size="sm" icon="search" hasPopup expanded={open()} accessibilityLabel={props.t(searchTitle)}
          tooltip={<Tooltip label={shortcutLabel ? `${props.t(searchTitle)} · ${shortcutLabel}` : props.t(searchTitle)} />}
          onPress={openSearch}
        />
      )}
      <Dialog
        testID="quick-search-dialog"
        open={open()}
        onOpen={() => {
          input?.focus();
          list?.scrollToOffset({ offset: 0, animated: false });
        }}
        onOpenChange={(event) => { if (!event.open) closeSearch(); }}
        accessibilityLabel={props.t(searchTitle)}
        animation={reduceMotion() ? "none" : "fade"}
        class="w-[92%] max-w-3xl max-h-[85%] p-5"
      >
        <View class="flex-row items-center justify-between gap-2">
          <Text role="header" class="text-(length:--type-base) font-semibold text-foreground">{props.t(searchTitle)}</Text>
          <IconButton size="sm" icon="close" accessibilityLabel={props.t("settings-sidebar-search-close")} onPress={closeSearch} />
        </View>
        <Input
          testID="quick-search-input"
          ref={input}
          size="lg"
          class="w-full"
          value={query()}
          accessibilityLabel={props.t(searchTitle)}
          placeholder={props.t("settings-sidebar-search-hint")}
          autoCapitalize="none"
          autoCorrect={false}
          returnKeyType="search"
          submitBehavior="submit"
          onFocus={() => inputFocused.set(true)}
          onBlur={() => inputFocused.set(false)}
          onCompositionChange={(event) => composing.set(event.composing)}
          onChange={({ value }) => {
            batch(() => {
              query.set(value);
              selected.set(null);
            });
            list?.scrollToOffset({ offset: 0, animated: false });
          }}
          onSubmit={() => {
            const result = currentResult();
            if (!composing() && result) activateResult(result);
          }}
        />
        <List
          testID="quick-search-list"
          ref={list}
          class="min-h-0 w-full shrink"
          style={{ height: listHeight() }}
          contentClass="gap-1"
          each={results()}
          keyExtractor={(result) => result.id}
          estimatedItemSize={56}
          empty={<Text class="py-4 text-center text-(length:--type-sm) text-muted-foreground">{props.t("settings-sidebar-search-empty")}</Text>}
        >
          {(result) => (
            <Button
              testID={itemTestId(result())}
              variant={currentResult()?.id === result().id ? "secondary" : "ghost"}
              selected={currentResult()?.id === result().id}
              accessibilityLabel={result().description ? `${result().title}: ${result().description}` : result().title}
              class="w-full justify-start px-3 py-2"
              onPress={() => activateResult(result())}
            >
              <View class="min-w-0 flex-1 gap-0.5">
                <Text class="text-(length:--type-sm) font-medium text-foreground">{result().title}</Text>
                <If when={result().description}>
                  <Text class="text-(length:--type-xs) text-muted-foreground">{result().description}</Text>
                </If>
              </View>
            </Button>
          )}
        </List>
      </Dialog>
    </>
  );
}
