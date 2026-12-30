/**
 * Minimal DangoFBT extension template (Host API 1.2).
 *
 * Copy this folder, update `id` / `name` in `nsh.json`, then test live with:
 *   nsh run . --extension /path/to/your-plugin
 *
 * NSH component functions run once (SolidJS-style reactivity): always read
 * signals and `host.store.*()` getters inside JSX expressions or getter
 * functions, never capture them once in a top-level `const`.
 * Return a cleanup function from `activate(host)` so hot-upgrade, disable,
 * and uninstall tear down every registered page and panel cleanly.
 */
import { Storage, Text, View, signal } from "nsh";
import { Button as BaseButton } from "nsh/base";
import type { DangoFbtPluginApi, PluginDongleContext, PluginTrackerContext } from "./host";
import manifest from "./nsh.json";

const PLUGIN_ID = manifest.id;
const PLUGIN_NAME = manifest.name;
const ENABLED_KEY = `${PLUGIN_ID}.enabled`;

function isSupportedApi(version: string): boolean {
  const [major = 0, minor = 0] = version.split(".").map((part) => Number.parseInt(part, 10));
  return major === 1 && minor >= 1;
}

function ActionButton(props: { readonly label: string; readonly onPress: () => void }) {
  return (
    <BaseButton
      onPress={props.onPress}
      class="items-center justify-center rounded-md bg-primary px-3 py-1.5 hover:opacity-90 active:opacity-80"
    >
      <Text class="text-sm font-medium text-primary-foreground">{props.label}</Text>
    </BaseButton>
  );
}

export default function activate(host: DangoFbtPluginApi) {
  if (!isSupportedApi(host.apiVersion)) {
    throw new Error(`${PLUGIN_ID}: requires DangoFBT plugin API >= 1.1 (got ${host.apiVersion})`);
  }

  const enabled = signal(true);
  const label = (en: string, zh: string) => () =>
    host.store.locale().toLowerCase().startsWith("zh") ? zh : en;

  void Storage.getItem(ENABLED_KEY).then((raw) => {
    if (raw === "false") enabled.set(false);
  }).catch(() => {});

  const toggle = () => {
    const next = !enabled();
    enabled.set(next);
    void Storage.setItem(ENABLED_KEY, String(next)).catch(() => {});
  };

  const disposers = [
    host.registerNavPage({
      id: `${PLUGIN_ID}.main`,
      pluginId: PLUGIN_ID,
      title: PLUGIN_NAME,
      shortTitle: PLUGIN_NAME,
      icon: "sliders",
      render: () => (
        <View class="flex-col gap-3">
          <Text class="text-sm text-foreground">
            {label("Trackers", "追踪器数")()}: {host.store.trackerKeys().length}
          </Text>
          <Text class="text-sm text-muted-foreground">
            {label("Receivers", "接收器数")()}: {host.store.dongles().length}
          </Text>
          <Text class="text-sm text-muted-foreground">
            {enabled() ? label("Enabled", "已启用")() : label("Disabled", "已禁用")()}
          </Text>
          <View class="flex-row">
            <ActionButton label={label("Toggle state", "切换状态")()} onPress={toggle} />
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
            {label("Stored state", "保存的状态")()}: {enabled() ? "on" : "off"}
          </Text>
          <View class="flex-row">
            <ActionButton label={label("Toggle state", "切换状态")()} onPress={toggle} />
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
          {tracker.persistentId ?? `${tracker.key.slot}:${tracker.key.generation}`} (
          {tracker.connected ? "connected" : "disconnected"})
        </Text>
      ),
    }),
  ];

  return () => {
    for (const dispose of disposers) {
      dispose();
    }
  };
}
