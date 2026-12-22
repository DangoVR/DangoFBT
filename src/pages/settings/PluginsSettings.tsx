import { computed, ErrorBoundary, Text, View } from "nsh";
import { settingsPluginPanels } from "../../lib/plugins";
import { Button, Card, CardDescription, CardTitle } from "../../ui";
import type { SettingsFormProps } from "./SettingsControls";

/** Renders settings panels registered by active plugins (`registerSettingsPanel`). */
export function PluginsSettings(props: SettingsFormProps) {
  const t = props.store.t;
  const extensionPanels = computed(() => settingsPluginPanels());

  return (
    <View testID="settings-plugins" class="gap-4">
      <If
        when={extensionPanels().length > 0}
        else={(
          <Card class="gap-1.5">
            <CardTitle>{t("settings-sidebar-plugins")}</CardTitle>
            <CardDescription>{t("settings-plugins-panels_empty")}</CardDescription>
          </Card>
        )}
      >
        <Each of={extensionPanels()}>
          {(panel) => (
            <Card class="gap-3">
              <CardTitle>{panel().title}</CardTitle>
              <ErrorBoundary
                fallback={(error, reset) => (
                  <View class="gap-2">
                    <Text class="text-(length:--type-xs) text-destructive">
                      {t("settings-plugins-panel_error", { error: String(error) })}
                    </Text>
                    <Button
                      size="sm"
                      variant="secondary"
                      class="self-start"
                      label={t("settings-plugins-panel_retry")}
                      onPress={reset}
                    />
                  </View>
                )}
              >
                {() => panel().render()}
              </ErrorBoundary>
            </Card>
          )}
        </Each>
      </If>
    </View>
  );
}
