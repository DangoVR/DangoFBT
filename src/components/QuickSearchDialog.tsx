import { batch, cleanup, computed, effect, keymap, List, platform, reduceMotion, signal, Text, View, windowSize, type InputRef, type JSX, type ListRef } from "nsh";
import { getPlatformCapabilities, isDestinationRouteSupported, supportsSteamVrOutputs } from "../lib/platformCapabilities";
import { SETTINGS_SECTIONS, type RouteId, type SettingsRoute, type Translate } from "../store/types";
import { Button, IconButton } from "../ui/Button";
import { Input } from "../ui/Controls";
import { Dialog, Tooltip } from "../ui/Overlays";

export type SettingsDestinationRoute = RouteId;

export interface SettingsSearchDestination {
  readonly id?: string;
  readonly route: SettingsDestinationRoute;
  readonly titleKey: string;
  readonly descriptionKey: string;
  readonly keywordKeys?: readonly string[];
  /** When set, navigating highlights the setting whose localized label matches this key. */
  readonly highlightKey?: string;
}

interface IndexedDestination {
  readonly id: string;
  readonly route: SettingsDestinationRoute;
  readonly title: string;
  readonly description: string;
  readonly highlightLabel?: string;
  readonly searchText: string;
}

const messages = {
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
      "settings-general-fk_settings-leg_tweak-floor_clip",
      "settings-general-fk_settings-leg_tweak-foot_plant",
      "settings-general-fk_settings-leg_tweak-toe_snap",
      "settings-general-fk_settings-ik",
      "settings-general-fk_settings-self_localization-title",
      "settings-general-fk_settings-enforce_joint_constraints",
      "settings-general-fk_settings-knee_alignment",
      "settings-general-fk_settings-knee_alignment-standing_left",
      "settings-general-fk_settings-knee_alignment-bent_left",
    ],
  ],
  "/settings/trackers": [
    "settings-sidebar-trackers",
    "settings-general-tracker_mechanics-timeout_delay-description",
    [
      "settings-general-tracker_mechanics-magnetometer_group",
      "settings-general-tracker_mechanics-use_mag_on_all_trackers",
      "settings-general-tracker_mechanics-connection_group",
      "settings-general-tracker_mechanics-trackers_over_usb",
    ],
  ],
  "/settings/resets": [
    "settings-sidebar-resets",
    "settings-general-mounting_method-description",
    [
      "mounting_method-step",
      "mounting_method-pose",
      "mounting_method-manual",
      "settings-general-fk_settings-leg_fk-reset_mounting_feet-v1",
      "settings-general-fk_settings-leg_fk-mounting_foot_yaw",
      "settings-general-gesture_control-subtitle",
      "settings-general-tracker_mechanics-save_mounting_reset",
      "settings-general-fk_settings-reset_settings-auto_lying_yaw_reset",
    ],
  ],
  "/settings/continuous-calibration": [
    "settings-sidebar-continuous_calibration",
    "settings-continuous_calibration-enabled-label-description",
    [
      "settings-continuous_calibration-bypass-label",
      "settings-continuous_calibration-debug-label",
      "settings-continuous_calibration-debug-copy-label",
    ],
  ],
  "/settings/profiles": [
    "settings-sidebar-profiles",
    "settings-profiles-settings-description",
    [
      "settings-profiles-create",
      "settings-profiles-rename",
      "settings-profiles-duplicate",
    ],
  ],
  "/settings/appearance": [
    "settings-interface-appearance",
    "settings-general-interface-theme-description",
    [
      "settings-general-interface-theme",
      "settings-interface-appearance-font",
      "settings-interface-appearance-font_size",
      "settings-general-interface-lang",
    ],
  ],
  "/settings/behavior": [
    "settings-interface-behavior",
    "settings-general-interface-feedback_sound-description",
    [
      "settings-general-interface-feedback_sound",
      "settings-general-interface-connected_trackers_warning",
      "settings-interface-behavior-close_behavior",
      "settings-general-interface-use_tray",
      "settings-interface-behavior-start_on_boot",
      "settings-interface-behavior-start_with_steamvr",
      "settings-interface-behavior-close_with_steamvr",
      ...(supportsSteamVrOutputs() ? [
        "settings-interface-behavior-steamvr_overlay",
        "settings-interface-behavior-steamvr_calibration_guide",
      ] : []),
      "settings-general-interface-discord_presence",
      "settings-interface-behavior-bvh_directory",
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
      "settings-interface-behavior-skeleton_mesh",
      "settings-home-tracker_display",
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
  "/settings/game-offsets": [
    "game-offsets-title",
    "game-offsets-description",
    [
      "game-offsets-enabled",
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
      "game-offsets-torso",
      "game-offsets-chest-shift",
      "game-offsets-shoulder-width",
      "game-offsets-hip-width",
      "game-offsets-proportions-enabled",
      "game-offsets-points-enabled",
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
    ],
  ],
  "/settings/osc/vrchat": [
    "settings-sidebar-vrchat_osc",
    "settings-osc-vrchat-status-network-mode-description",
    [
      "settings-osc-vrchat-avatar",
      "settings-osc-vrchat-enable",
      "settings-osc-vrchat-status-title",
      "settings-osc-vrchat-send_toes",
      "settings-osc-vrchat-send_head",
      "settings-osc-vrchat-status-network-mode",
    ],
  ],
  "/settings/osc/vmc": [
    "settings-sidebar-osc_vmc",
    "settings-osc-vmc-network-description",
    [
      "settings-osc-vmc-enable",
      "settings-osc-vmc-vrm",
      "settings-osc-vmc-anchor_hip",
      "settings-osc-vmc-mirror_tracking",
    ],
  ],
  "/settings/serial": [
    "settings-serial",
    "settings-serial-description",
    [
      "settings-serial-reboot",
      "settings-serial-factory_reset",
    ],
  ],
  "/settings/logs": [
    "settings-logs",
    "settings-logs-description",
    [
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
      "settings-utils-advanced-danger_zone",
      "settings-utils-advanced-reset-gui",
      "settings-utils-advanced-reset-server",
      "settings-utils-advanced-reset-all",
    ],
  ],
  "/settings/maintenance": [
    "settings-sidebar-maintenance",
    "settings-maintenance-description",
    [
      "settings-maintenance-driver-title",
      ...(supportsSteamVrOutputs() ? ["settings-maintenance-bindings-title"] : []),
      "settings-maintenance-tools-title",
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
    "settings-sidebar-about",
    "settings-about-description",
    [
      "settings-about-project",
      "settings-about-build_time",
      "settings-about-git_sha",
      "settings-about-disclaimer-title",
      "settings-about-licenses-title",
    ],
  ],
} as const satisfies Record<SettingsRoute, readonly [string, string, readonly string[]]>;

const NON_SETTINGS_DESTINATIONS: readonly SettingsSearchDestination[] = [
  { route: "/", titleKey: "navbar-home", descriptionKey: "home-no_trackers-title" },
  { route: "/checklist", titleKey: "tracking_checklist", descriptionKey: "settings-tracking_checklist-active_steps-desc" },
  { route: "/onboarding/home", titleKey: "navbar-onboarding", descriptionKey: "settings-sidebar-utils" },
  { route: "/onboarding/trackers-assign", titleKey: "navbar-body_assignment", descriptionKey: "onboarding-assign_trackers-title" },
  { route: "/onboarding/mounting/choose", titleKey: "navbar-mounting", descriptionKey: "onboarding-choose_mounting-description" },
  { route: "/onboarding/body-proportions/scaled", titleKey: "navbar-body_proportions", descriptionKey: "onboarding-user_height-title" },
  { route: "/onboarding/body-proportions/manual", titleKey: "onboarding-user_height-manual-proportions", descriptionKey: "navbar-body_proportions" },
  { route: "/firmware-update", titleKey: "navbar-firmware_update", descriptionKey: "settings-sidebar-firmware-tool" },
];

export const SETTINGS_SEARCH_DESTINATIONS: readonly SettingsSearchDestination[] = [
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
      searchText: `${title} ${description} ${extra}`.normalize("NFKC").toLowerCase(),
    };
  });
}

export function filterIndexedDestinations(
  indexed: readonly IndexedDestination[],
  query: string,
): readonly IndexedDestination[] {
  const normalized = query.normalize("NFKC").toLowerCase().trim();
  if (!normalized) return indexed;
  const terms = normalized.split(/\s+/);
  return indexed.filter((result) => terms.every((term) => result.searchText.includes(term)));
}

export interface QuickSearchDialogProps {
  t: Translate;
  navigate: (route: SettingsDestinationRoute, options?: { highlight?: string }) => void;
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

  const defaultDestinations = computed(() => {
    const caps = getPlatformCapabilities();
    return SETTINGS_SEARCH_DESTINATIONS.filter((destination) => isDestinationRouteSupported(destination.route, caps));
  });
  const indexed = computed(() =>
    buildSearchDestinationsIndex(props.destinations ?? defaultDestinations(), props.t),
  );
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

  function navigate(result: IndexedDestination) {
    closeSearch();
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
        class="w-[92%] max-w-2xl max-h-[85%] p-5"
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
            if (!composing() && result) navigate(result);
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
              variant={currentResult()?.id === result().id ? "secondary" : "ghost"}
              selected={currentResult()?.id === result().id}
              accessibilityLabel={`${result().title}: ${result().description}`}
              class="w-full justify-start px-3 py-2"
              onPress={() => navigate(result())}
            >
              <View class="min-w-0 flex-1 gap-0.5">
                <Text class="text-(length:--type-sm) font-medium text-foreground">{result().title}</Text>
                <Text class="text-(length:--type-xs) text-muted-foreground">{result().description}</Text>
              </View>
            </Button>
          )}
        </List>
      </Dialog>
    </>
  );
}
