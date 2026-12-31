/**
 * Minimal DangoFBT extension template (Host API 2.0).
 *
 * Copy this folder, update `id` / `name` in `nsh.json`, then test live with:
 *   nsh run . --extension /path/to/your-plugin
 *
 * NSH component functions run once (SolidJS-style reactivity): always read
 * signals and `host.store.*()` / `host.i18n.t(...)` getters inside JSX
 * expressions or getter functions, never capture them once in a top-level `const`.
 * Return a cleanup function from `activate(host)` so hot-upgrade, disable,
 * and uninstall tear down every registered slot and catalog cleanly.
 */
import { Storage, Text, View, signal } from "nsh";
import type {
  DangoFbtPluginApi,
  PluginDongleContext,
  PluginI18nCatalog,
  PluginTrackerContext,
} from "./host";
import manifest from "./nsh.json";

const PLUGIN_ID = manifest.id;
const PLUGIN_NAME = manifest.name;
const ENABLED_KEY = `${PLUGIN_ID}.enabled`;

/**
 * Partial locale maps are safe for third-party extensions: DangoFBT resolves
 * exact locale -> regional/script aliases -> BCP-47 parents -> same-language
 * sibling -> English -> first available locale, and caches these maps so the
 * extension keeps its localized name and description even while disabled.
 */
const PLUGIN_META_NAME: Readonly<Record<string, string>> = {
  en: PLUGIN_NAME,
  "zh-Hans": "示例插件",
};

const PLUGIN_META_DESCRIPTION: Readonly<Record<string, string>> = {
  en: "Sample extension demonstrating navigation pages, panels, quick commands, and extension-owned localization.",
  "zh-Hans": "演示导航页面、面板、快捷指令与扩展自有本地化的示例扩展。",
};

const I18N_CATALOG: PluginI18nCatalog = {
  en: {
    "example.trackers": "Trackers: { $count }",
    "example.receivers": "Receivers: { $count }",
    "example.enabled": "Enabled",
    "example.disabled": "Disabled",
    "example.stored_state": "Stored state: { $state }",
    "example.toggle": "Toggle state",
    "example.quick_title": "Example Plugin: Toggle state",
    "example.quick_desc": "Switch the Example Plugin enabled state",
  },
  "zh-Hans": {
    "example.trackers": "追踪器数：{ $count }",
    "example.receivers": "接收器数：{ $count }",
    "example.enabled": "已启用",
    "example.disabled": "已禁用",
    "example.stored_state": "保存的状态：{ $state }",
    "example.toggle": "切换状态",
    "example.quick_title": "示例插件：切换状态",
    "example.quick_desc": "切换示例插件的启用状态",
  },
};

const FALLBACK_HINT: Readonly<Record<string, string>> = {
  en: "Active locale: { $locale } (missing locales fall back automatically via host.i18n)",
  "zh-Hans": "当前语言：{ $locale }（缺失语言会由 host.i18n 自动回退）",
};

function isSupportedApi(version: string): boolean {
  const [major = 0, minor = 0] = version.split(".").map((part) => Number.parseInt(part, 10));
  return major === 2 && minor >= 0;
}

export default function activate(host: DangoFbtPluginApi) {
  if (!isSupportedApi(host.apiVersion)) {
    throw new Error(`${PLUGIN_ID}: requires DangoFBT plugin API >= 2.0 (got ${host.apiVersion})`);
  }

  const { Button } = host.ui;
  const enabled = signal(true);

  const disposeCatalog = host.i18n.registerCatalog(PLUGIN_ID, I18N_CATALOG);

  void Storage.getItem(ENABLED_KEY).then((raw) => {
    if (raw === "false") enabled.set(false);
  }).catch(() => {});

  const toggle = () => {
    const next = !enabled();
    enabled.set(next);
    void Storage.setItem(ENABLED_KEY, String(next)).catch(() => {});
  };

  const disposeMetadata = host.registerPluginMetadata?.({
    pluginId: PLUGIN_ID,
    name: PLUGIN_META_NAME,
    description: PLUGIN_META_DESCRIPTION,
  });

  const disposers = [
    ...(disposeMetadata ? [disposeMetadata] : []),
    disposeCatalog,
    host.registerNavPage({
      id: `${PLUGIN_ID}.main`,
      pluginId: PLUGIN_ID,
      title: PLUGIN_NAME,
      shortTitle: PLUGIN_NAME,
      icon: "sliders",
      render: () => (
        <View class="flex-col gap-3">
          <Text class="text-sm text-foreground">
            {host.i18n.t("example.trackers", { count: host.store.trackerKeys().length })}
          </Text>
          <Text class="text-sm text-muted-foreground">
            {host.i18n.t("example.receivers", { count: host.store.dongles().length })}
          </Text>
          <Text class="text-sm text-muted-foreground">
            {host.i18n.t(enabled() ? "example.enabled" : "example.disabled")}
          </Text>
          <Text class="text-xs text-muted-foreground">
            {host.i18n.pick(FALLBACK_HINT, { locale: host.i18n.locale() })}
          </Text>
          <View class="flex-row">
            <Button variant="primary" size="sm" label={host.i18n.t("example.toggle")} onPress={toggle} />
          </View>
        </View>
      ),
    }),
    host.registerSettingsPanel({
      id: `${PLUGIN_ID}.settings`,
      pluginId: PLUGIN_ID,
      title: PLUGIN_NAME,
      render: () => (
        <View class="flex-col gap-2">
          <Text class="text-sm text-muted-foreground">
            {host.i18n.t("example.stored_state", { state: enabled() ? "on" : "off" })}
          </Text>
          <View class="flex-row">
            <Button variant="primary" size="sm" label={host.i18n.t("example.toggle")} onPress={toggle} />
          </View>
        </View>
      ),
    }),
    host.registerDonglePanel({
      id: `${PLUGIN_ID}.dongle`,
      pluginId: PLUGIN_ID,
      title: PLUGIN_NAME,
      render: (dongle: PluginDongleContext) => (
        <Text class="text-sm text-muted-foreground">
          {dongle.id} ({dongle.connected ? "connected" : "disconnected"})
        </Text>
      ),
    }),
    host.registerTrackerPanel({
      id: `${PLUGIN_ID}.tracker`,
      pluginId: PLUGIN_ID,
      title: PLUGIN_NAME,
      render: (tracker: PluginTrackerContext) => (
        <Text class="text-sm text-muted-foreground">
          {tracker.persistentId ?? (tracker.key ? `${tracker.key.slot}:${tracker.key.generation}` : "standalone")} (
          {tracker.connected ? "connected" : "disconnected"})
        </Text>
      ),
    }),
    host.registerQuickCommand({
      id: `${PLUGIN_ID}.toggle`,
      pluginId: PLUGIN_ID,
      title: () => host.i18n.t("example.quick_title"),
      description: () => host.i18n.t("example.quick_desc"),
      keywords: ["example", "plugin", "toggle"],
      onSelect: toggle,
    }),
  ];

  return () => {
    for (const dispose of disposers) {
      dispose();
    }
  };
}
