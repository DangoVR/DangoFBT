import { batch, cleanup, computed, effect, keymap, List, platform, reduceMotion, signal, Text, View, type InputRef, type JSX, type ListRef } from "nsh";
import { SETTINGS_SECTIONS, type SettingsRoute, type Translate } from "../store/types";
import { Button, IconButton } from "../ui/Button";
import { Input } from "../ui/Controls";
import { Dialog, Tooltip } from "../ui/Overlays";

export interface SettingsSearchDestination {
  readonly route: SettingsRoute;
  readonly titleKey: string;
  readonly descriptionKey: string;
}

const messages = {
  "/settings/tracking": ["settings-sidebar-tracking", "settings-general-tracker_mechanics-filtering-smoothing-strength-description"],
  "/settings/trackers": ["settings-sidebar-trackers", "settings-general-tracker_mechanics-timeout_delay-description"],
  "/settings/resets": ["settings-sidebar-resets", "settings-general-mounting_method-description"],
  "/settings/stay-aligned": ["settings-sidebar-stay_aligned", "settings-stay_aligned-enabled-label-description"],
  "/settings/profiles": ["settings-sidebar-profiles", "settings-profiles-settings-description"],
  "/settings/appearance": ["settings-interface-appearance", "settings-general-interface-theme-description"],
  "/settings/behavior": ["settings-interface-behavior", "settings-general-interface-feedback_sound-description"],
  "/settings/home": ["settings-sidebar-home", "settings-home-list-layout-desc"],
  "/settings/checklist": ["settings-sidebar-checklist", "settings-tracking_checklist-active_steps-desc"],
  "/settings/keybinds": ["settings-sidebar-keybinds", "settings-keybinds-description"],
  "/settings/routing": ["settings-routing", "settings-routing-description"],
  "/settings/driver": ["settings-sidebar-driver", "settings-driver-enable-description"],
  "/settings/osc/vrchat": ["settings-sidebar-vrchat_osc", "settings-osc-vrchat-status-network-mode-description"],
  "/settings/osc/vmc": ["settings-sidebar-osc_vmc", "settings-osc-vmc-network-description"],
  "/settings/serial": ["settings-serial", "settings-serial-description"],
  "/settings/logs": ["settings-logs", "settings-logs-description"],
  "/settings/firmware-tool": ["settings-sidebar-firmware-tool", "firmware_tool-description"],
  "/settings/vrc-warnings": ["settings-sidebar-vrc_warnings", "vrc_config-page-big_menu-desc"],
  "/settings/advanced": ["settings-utils-advanced", "settings-utils-advanced-open_data-description-v1"],
} as const satisfies Record<SettingsRoute, readonly [string, string]>;

export const SETTINGS_SEARCH_DESTINATIONS: readonly SettingsSearchDestination[] = SETTINGS_SECTIONS.map((section) => {
  const route: SettingsRoute = `/settings/${section}`;
  const [titleKey, descriptionKey] = messages[route];
  return { route, titleKey, descriptionKey };
});

export interface QuickSearchDialogProps {
  t: Translate;
  navigate: (route: SettingsRoute) => void;
  /** Pass the routes available on the current platform if they differ from the default set. */
  destinations?: readonly SettingsSearchDestination[];
  /** Custom trigger element (defaults to a compact search icon button). */
  renderTrigger?: (openSearch: () => void, shortcutLabel: string) => JSX.Element;
  /** Whether to register the global `mod+k` shortcut (defaults to true). */
  bindShortcut?: boolean;
}

const shortcut = "mod+k";
const searchTitle = "settings-sidebar-search";

/** A modal settings route picker with localized search, pointer and keyboard activation. */
export function QuickSearchDialog(props: QuickSearchDialogProps) {
  const open = signal(false);
  const query = signal("");
  const selected = signal<SettingsRoute | null>(null);
  const inputFocused = signal(false);
  const composing = signal(false);
  let input: InputRef | undefined;
  let list: ListRef | undefined;

  const indexed = computed(() => (props.destinations ?? SETTINGS_SEARCH_DESTINATIONS).map((destination) => {
    const title = props.t(destination.titleKey);
    const description = props.t(destination.descriptionKey);
    return {
      route: destination.route,
      title,
      description,
      searchText: `${title} ${description}`.normalize("NFKC").toLowerCase(),
    };
  }));
  const results = computed(() => {
    const input = query().normalize("NFKC").toLowerCase().trim();
    const routes = indexed();
    if (!input) return routes;
    const terms = input.split(/\s+/);
    return routes.filter((result) => terms.every((term) => result.searchText.includes(term)));
  });
  const selectedIndex = computed(() => Math.max(0, results().findIndex((result) => result.route === selected())));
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

  function navigate(route: SettingsRoute) {
    closeSearch();
    props.navigate(route);
  }

  function moveSelection(direction: -1 | 1) {
    const matches = results();
    if (matches.length === 0) return;
    const index = (selectedIndex() + direction + matches.length) % matches.length;
    selected.set(matches[index]!.route);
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

  return (
    <>
      {props.renderTrigger ? props.renderTrigger(openSearch, shortcutLabel) : (
        <IconButton
          size="sm" icon="search" accessibilityLabel={props.t(searchTitle)}
          tooltip={<Tooltip label={shortcutLabel ? `${props.t(searchTitle)} · ${shortcutLabel}` : props.t(searchTitle)} />}
          onPress={openSearch}
        />
      )}
      <Dialog
        open={open()}
        onOpen={() => {
          input?.focus();
          list?.scrollToOffset({ offset: 0, animated: false });
        }}
        onOpenChange={(event) => { if (!event.open) closeSearch(); }}
        accessibilityLabel={props.t(searchTitle)}
        animation={reduceMotion() ? "none" : "fade"}
        class="max-w-lg"
      >
        <View class="flex-row items-center justify-between gap-2">
          <Text role="header" class="font-semibold">{props.t(searchTitle)}</Text>
          <IconButton icon="close" accessibilityLabel={props.t("settings-sidebar-search-close")} onPress={closeSearch} />
        </View>
        <Input
          ref={input}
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
            if (!composing() && result) navigate(result.route);
          }}
        />
        <List
          ref={list}
          class="h-64"
          contentClass="gap-1"
          each={results()}
          keyExtractor={(result) => result.route}
          estimatedItemSize={56}
          empty={<Text class="text-muted-foreground">{props.t("settings-sidebar-search-empty")}</Text>}
        >
          {(result) => (
            <Button
              variant={currentResult()?.route === result().route ? "secondary" : "ghost"}
              accessibilityLabel={`${result().title}: ${result().description}`}
              class="justify-start"
              onPress={() => navigate(result().route)}
            >
              <View class="flex-1 gap-1">
                <Text>{result().title}</Text>
                <Text class="text-muted-foreground">{result().description}</Text>
              </View>
            </Button>
          )}
        </List>
      </Dialog>
    </>
  );
}
