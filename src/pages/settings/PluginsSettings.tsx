import { computed, ErrorBoundary, signal, Text, View } from "nsh";
import type { ExtensionInfo } from "nsh/extensions";
import {
  loadedNshExtensions,
  nshExtensionActivations,
  refreshLoadedNshExtensions,
  settingsPluginPanels,
} from "../../lib/plugins";
import { droppedFilePath } from "../../lib/fileDropPath";
import { AlertDialog, Button, Card, CardTitle, Switch } from "../../ui";
import {
  createAction,
  SettingsError,
  SettingsGroup,
  SettingsStatusPill,
  type SettingsFormProps,
  type StatusPillTone,
} from "./SettingsControls";
import type { ExtensionStoreEntry } from "./settingsBackend";

const NO_EXTENSIONS: readonly ExtensionStoreEntry[] = [];

/** Extension IDs uninstalled during this app session; persists across settings navigation. */
const sessionUninstalledIds = signal<ReadonlySet<string>>(new Set());

/** One extension package as the page lists it: its state in the store, and what the runtime made of it this session. */
interface ExtensionRow {
  readonly id: string;
  readonly inStore: boolean;
  readonly disabled: boolean;
  readonly uninstalled: boolean;
  readonly revoked: boolean;
  readonly pendingBuild: number | undefined;
  readonly loaded: ExtensionInfo | undefined;
}

function extensionStateTone(state: string): StatusPillTone {
  switch (state) {
    case "running": return "success";
    case "trial": return "special";
    case "incompatible": return "warning";
    case "failed": return "destructive";
    default: return "neutral";
  }
}

function extensionStateLabelKey(state: string): string {
  switch (state) {
    case "running": return "settings-plugins-state-running";
    case "trial": return "settings-plugins-state-trial";
    case "incompatible": return "settings-plugins-state-incompatible";
    case "failed": return "settings-plugins-state-failed";
    default: return "settings-plugins-state-unknown";
  }
}

function extensionPill(row: ExtensionRow): { tone: StatusPillTone; labelKey: string } {
  if (row.revoked) {
    return { tone: "destructive", labelKey: "settings-plugins-state-uninstalling" };
  }
  if (row.uninstalled) {
    return { tone: "warning", labelKey: "settings-plugins-state-uninstalling" };
  }
  if (row.inStore && row.disabled && row.loaded !== undefined) {
    return { tone: "warning", labelKey: "settings-plugins-state-disabling" };
  }
  if (
    row.inStore
    && !row.disabled
    && row.loaded !== undefined
    && row.pendingBuild !== undefined
  ) {
    return row.loaded.state === "failed"
      ? { tone: "neutral", labelKey: "settings-plugins-state-pending" }
      : { tone: "special", labelKey: "settings-plugins-state-updating" };
  }
  if (row.loaded) {
    return {
      tone: extensionStateTone(row.loaded.state),
      labelKey: extensionStateLabelKey(row.loaded.state),
    };
  }
  return row.disabled
    ? { tone: "neutral", labelKey: "settings-plugins-state-disabled" }
    : { tone: "neutral", labelKey: "settings-plugins-state-pending" };
}

/** Whether the store differs from what this session loaded: the change waits for a restart. */
function waitsForRestart(row: ExtensionRow): boolean {
  if (row.revoked) return row.loaded !== undefined || row.inStore;
  if (row.uninstalled) return row.loaded !== undefined;
  if (!row.inStore) return false;
  if (row.disabled) return row.loaded !== undefined;
  if (row.loaded === undefined) return true;
  return row.pendingBuild !== undefined;
}

export function PluginsSettings(props: SettingsFormProps) {
  const t = props.store.t;
  const action = createAction();
  const runtimeExtensions = computed(() => props.settings?.loadedExtensions?.() ?? loadedNshExtensions());
  const activations = computed(() => nshExtensionActivations());
  const extensionPanels = computed(() => settingsPluginPanels());
  const extensionStore = computed(() => props.settings?.extensionStore?.() ?? NO_EXTENSIONS);
  const extensionStoreError = computed(() => props.settings?.extensionStoreError?.() ?? null);
  const revokedExtensionIds = computed(() => new Set(props.settings?.revokedExtensions?.() ?? []));
  const extensionRows = computed(() => {
    const removed = sessionUninstalledIds();
    const revoked = revokedExtensionIds();
    const rows = new Map<string, ExtensionRow>();
    for (const entry of extensionStore()) {
      rows.set(entry.id, {
        id: entry.id,
        inStore: true,
        disabled: entry.disabled,
        uninstalled: false,
        revoked: revoked.has(entry.id),
        pendingBuild: entry.pendingBuild,
        loaded: undefined,
      });
    }
    for (const ext of runtimeExtensions()) {
      const existing = rows.get(ext.id);
      const uninstalled = existing === undefined && removed.has(ext.id);
      rows.set(ext.id, {
        id: ext.id,
        inStore: existing !== undefined,
        disabled: existing?.disabled ?? uninstalled,
        uninstalled,
        revoked: revoked.has(ext.id),
        pendingBuild: existing?.pendingBuild,
        loaded: ext,
      });
    }
    return Array.from(rows.values()).sort((a, b) => a.id.localeCompare(b.id));
  });
  const extensionRestartPending = computed(() => extensionRows().some(waitsForRestart));
  const activationError = (id: string) =>
    activations().find((entry) => entry.id === id && !entry.ok)?.error;

  const canInstall = () =>
    props.settings?.inspectExtensionBytes !== undefined
    && props.settings?.installExtensionBytes !== undefined;
  const canChoose = () => canInstall() && props.settings?.pickExtensionPackage !== undefined;
  const canManageExtensions = () => props.settings?.setExtensionDisabled !== undefined;
  const canRestart = () => props.settings?.restartApp !== undefined;

  const refreshExtensions = () => {
    refreshLoadedNshExtensions();
    void action.run(async () => {
      await props.settings?.refreshExtensionStore?.();
    });
  };

  /** Has NSH verify the package bytes, asks before installing them, then installs the exact same bytes. */
  const installPackage = async (bytes: Uint8Array) => {
    const settings = props.settings;
    if (!settings) return;
    const info = await settings.inspectExtensionBytes?.(bytes);
    if (!info) return;
    const choice = await AlertDialog.show({
      title: t("settings-plugins-install-confirm", { name: info.name }),
      description: t("settings-plugins-install-confirm_detail", {
        id: info.id,
        version: info.version,
        build: String(info.build),
        signer: info.signer,
      }),
      actions: [
        { id: "cancel", label: t("settings-plugins-uninstall-cancel"), role: "cancel" },
        { id: "install", label: t("settings-plugins-install") },
      ],
    });
    if (choice.action !== "install") return;
    await settings.installExtensionBytes?.(bytes);
    if (sessionUninstalledIds().has(info.id)) {
      const next = new Set(sessionUninstalledIds());
      next.delete(info.id);
      sessionUninstalledIds.set(next);
    }
  };

  const installDropped = (uris: readonly string[]) => {
    if (!canInstall()) return;
    const read = props.settings?.readExtensionFile;
    const path = uris
      .map(droppedFilePath)
      .find((candidate): candidate is string => candidate !== null);
    if (read && path !== undefined && !action.pending()) {
      void action.run(async () => {
        const bytes = await read(path);
        if (bytes) await installPackage(bytes);
      });
    }
  };

  const choosePackage = () => {
    const pick = props.settings?.pickExtensionPackage;
    if (!canChoose() || !pick || action.pending()) return;
    void action.run(async () => {
      const bytes = await pick();
      if (bytes) await installPackage(bytes);
    });
  };

  const setExtensionDisabled = (row: ExtensionRow, disabled: boolean) => {
    const set = props.settings?.setExtensionDisabled;
    if (!set || !row.inStore) return;
    void action.run(async () => {
      await set(row.id, disabled);
    });
  };

  const uninstallExtension = (row: ExtensionRow) => {
    const uninstall = props.settings?.uninstallExtension;
    if (!uninstall || !row.inStore) return;
    void action.run(async () => {
      const choice = await AlertDialog.show({
        title: t("settings-plugins-uninstall-confirm", { id: row.id }),
        actions: [
          { id: "cancel", label: t("settings-plugins-uninstall-cancel"), role: "cancel" },
          { id: "uninstall", label: t("settings-plugins-uninstall"), role: "destructive" },
        ],
      });
      if (choice.action !== "uninstall") return;
      await uninstall(row.id);
      const next = new Set(sessionUninstalledIds());
      next.add(row.id);
      sessionUninstalledIds.set(next);
    });
  };

  const restartForExtensions = () => {
    const restart = props.settings?.restartApp;
    if (!restart || action.pending()) return;
    void action.run(async () => {
      await restart();
    });
  };

  return (
    <View class="gap-4" testID="settings-plugins">
      <SettingsError message={action.error()} />
      <If when={canInstall()}>
        <SettingsGroup
          title={t("settings-plugins-install-title")}
          description={t("settings-plugins-install-description")}
        >
          <View
            testID="extensions-install-zone"
            class="m-3 flex-row flex-wrap items-center justify-between gap-3 rounded-lg border-2 border-dashed border-border p-4"
            onFileDrop={(event) => installDropped(event.uris)}
          >
            <Text class="flex-1 text-(length:--type-sm) text-muted-foreground">
              {t("settings-plugins-install-drop_hint")}
            </Text>
            <Button
              testID="extensions-choose-button"
              variant="secondary"
              label={t("settings-plugins-install-choose")}
              disabled={!canChoose() || action.pending()}
              onPress={choosePackage}
            />
          </View>
        </SettingsGroup>
      </If>

      <SettingsGroup title={t("settings-plugins-runtime-title")}>
        <If when={extensionStoreError()}>
          {(err) => (
            <View class="border-b border-border px-4 py-3">
              <SettingsError message={err()} />
            </View>
          )}
        </If>
        <If when={extensionRestartPending()}>
          <View class="flex-row flex-wrap items-center justify-between gap-3 border-b border-border px-4 py-3">
            <Text class="flex-1 text-(length:--type-sm) text-muted-foreground">
              {t(canRestart() ? "settings-plugins-runtime-restart_hint" : "settings-plugins-runtime-dev_restart_hint")}
            </Text>
            <If when={canRestart()}>
              <Button
                testID="extensions-restart-button"
                size="sm"
                variant="secondary"
                disabled={action.pending()}
                label={t("settings-plugins-runtime-restart")}
                onPress={restartForExtensions}
              />
            </If>
          </View>
        </If>
        <If
          when={extensionRows().length > 0}
          else={(
            <View class="flex-row flex-wrap items-center justify-between gap-3 px-4 py-4">
              <Text class="flex-1 text-(length:--type-sm) text-muted-foreground">
                {t("settings-plugins-runtime-empty")}
              </Text>
              <Button
                size="sm"
                variant="ghost"
                label={t("settings-plugins-refresh")}
                disabled={action.pending()}
                onPress={refreshExtensions}
              />
            </View>
          )}
        >
          <View>
            <Each of={extensionRows()} key={(row) => row.id}>
              {(row, index) => (
                <View
                  class={`gap-2 px-4 py-3 ${index() > 0 ? "border-t border-border" : ""}`}
                  testID={`extension-row-${row().id}`}
                >
                  <View class="flex-row flex-wrap items-center justify-between gap-3">
                    <View class="min-w-0 flex-1 flex-row flex-wrap items-center gap-2">
                      <Text class="font-mono text-(length:--type-sm) font-medium text-foreground">
                        {row().id}
                      </Text>
                      <If when={row().loaded !== undefined}>
                        <Text class="text-(length:--type-xs) text-muted-foreground">
                          {t("settings-plugins-runtime-meta", {
                            version: row().loaded?.version ?? "",
                            api: row().loaded?.api ?? "",
                          })}
                        </Text>
                      </If>
                      <SettingsStatusPill
                        tone={extensionPill(row()).tone}
                        label={t(extensionPill(row()).labelKey)}
                      />
                    </View>
                    <If when={canManageExtensions() && row().inStore && !row().uninstalled}>
                      <View class="flex-row items-center gap-3">
                        <View class="flex-row items-center gap-2">
                          <Text class="text-(length:--type-sm) text-foreground">
                            {t("settings-plugins-enabled")}
                          </Text>
                          <Switch
                            checked={!row().disabled}
                            disabled={action.pending()}
                            accessibilityLabel={t("settings-plugins-enabled")}
                            onChange={(event) => setExtensionDisabled(row(), !event.checked)}
                          />
                        </View>
                        <Button
                          size="sm"
                          variant="ghost"
                          label={t("settings-plugins-uninstall")}
                          disabled={action.pending()}
                          onPress={() => uninstallExtension(row())}
                        />
                      </View>
                    </If>
                  </View>
                  <If when={activationError(row().id)}>
                    {(err) => (
                      <Text class="text-(length:--type-xs) text-destructive">{err()}</Text>
                    )}
                  </If>
                </View>
              )}
            </Each>
            <View class="flex-row justify-end border-t border-border px-4 py-2">
              <Button
                size="sm"
                variant="ghost"
                label={t("settings-plugins-refresh")}
                disabled={action.pending()}
                onPress={refreshExtensions}
              />
            </View>
          </View>
        </If>
      </SettingsGroup>

      <If when={extensionPanels().length > 0}>
        <View class="gap-3">
          <Each of={extensionPanels()}>
            {(panel) => (
              <Card class="gap-2">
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
        </View>
      </If>
    </View>
  );
}
