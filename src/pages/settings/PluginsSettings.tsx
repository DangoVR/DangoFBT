import { cleanup, computed, effect, ErrorBoundary, Text, View } from "nsh";
import type { ExtensionInfo } from "nsh/extensions";
import {
  SLIMENRF_DEVTOOLS_EXTENSION_ID,
  SLIMENRF_EXTENSION_ID,
  clearDevToolsCaptureShutdownError,
  deleteCachedPluginMetadata,
  devToolsCaptureShutdownError,
  extensionListError,
  installedExtensions,
  isExtensionActive,
  isExtensionActiveInState,
  isOfficialExtensionId,
  nshExtensionActivations,
  refreshLoadedNshExtensions,
  resolvePluginMetadata,
  revokedInstalledExtensionIds,
  settingsPluginPanels,
  snapshotPluginMetadataBeforeDisable,
  withPreservedPluginMetadataCache,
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
import type { DisabledExtensionEntry } from "./settingsBackend";

const NO_DISABLED_EXTENSIONS: readonly DisabledExtensionEntry[] = [];

function isOfficialExtension(id: string): boolean {
  return isOfficialExtensionId(id);
}

function resolveDisplayName(
  id: string,
  locale: string,
  disabledEntry: DisabledExtensionEntry | undefined,
  includeCache: boolean,
): string | undefined {
  const registered = resolvePluginMetadata(id, locale, { includeCache }).name;
  if (registered && registered !== id) return registered;

  const backupName = disabledEntry?.name?.trim();
  if (backupName && backupName !== id) return backupName;

  return undefined;
}

function resolveDescription(
  id: string,
  locale: string,
  includeCache: boolean,
): string | undefined {
  return resolvePluginMetadata(id, locale, { includeCache }).description;
}

/** One extension package listed in Settings -> Plugins (active runtime or disabled backup). */
interface ExtensionRow {
  readonly id: string;
  readonly displayName: string | undefined;
  readonly description: string | undefined;
  readonly disabled: boolean;
  readonly revoked: boolean;
  readonly activationFailed: boolean;
  readonly pausedDependency: boolean;
  readonly version: string | undefined;
  readonly api: string | undefined;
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
  if (row.revoked || (row.loaded && row.activationFailed)) {
    return { tone: "destructive", labelKey: "settings-plugins-state-failed" };
  }
  if (row.pausedDependency) {
    return { tone: "warning", labelKey: "settings-plugins-state-paused" };
  }
  if (row.loaded) {
    return {
      tone: extensionStateTone(row.loaded.state),
      labelKey: extensionStateLabelKey(row.loaded.state),
    };
  }
  return { tone: "neutral", labelKey: "settings-plugins-state-disabled" };
}

export function PluginsSettings(props: SettingsFormProps) {
  const t = props.store.t;
  const action = createAction();
  const developerMode = () => props.settings?.values?.()?.developerMode === true;
  const runtimeExtensions = computed(() => props.settings?.loadedExtensions?.() ?? installedExtensions());
  const activations = computed(() => nshExtensionActivations());
  const extensionPanels = computed(() => settingsPluginPanels());
  const disabledExtensions = computed(() => props.settings?.disabledExtensions?.() ?? NO_DISABLED_EXTENSIONS);
  const disabledExtensionsError = computed(() => props.settings?.disabledExtensionsError?.() ?? null);
  const listError = computed(() => extensionListError());
  const captureShutdownError = computed(() => devToolsCaptureShutdownError());
  const revokedExtensionIds = computed<ReadonlySet<string>>(() => {
    const injected = props.settings?.revokedExtensions?.();
    if (injected !== undefined) return new Set(injected);
    return revokedInstalledExtensionIds();
  });

  // While any hot-installed extension is in its NSH trial window, poll the runtime
  // list lightly so the badge transitions from Trial to Running without manual refresh.
  if (props.settings?.loadedExtensions === undefined) {
    let trialTimer: ReturnType<typeof setInterval> | null = null;
    const stopTrialPoll = () => {
      if (trialTimer !== null) {
        clearInterval(trialTimer);
        trialTimer = null;
      }
    };
    effect(() => {
      const hasTrial = runtimeExtensions().some((ext) => ext.state === "trial");
      stopTrialPoll();
      if (hasTrial) {
        trialTimer = setInterval(() => {
          refreshLoadedNshExtensions();
        }, 2000);
      }
      return stopTrialPoll;
    });
    cleanup(stopTrialPoll);
  }

  const extensionRows = computed(() => {
    const locale = props.store.locale();
    const revoked = revokedExtensionIds();
    const currentActivations = activations();
    const currentLoaded = runtimeExtensions();
    const failedIds = new Set(
      currentActivations
        .filter((entry) => !entry.ok)
        .map((entry) => entry.id),
    );
    const usesHostSignals =
      props.settings?.loadedExtensions === undefined
      && props.settings?.revokedExtensions === undefined;
    const slimeNrfActive = usesHostSignals
      ? isExtensionActive(SLIMENRF_EXTENSION_ID)
      : isExtensionActiveInState(
          SLIMENRF_EXTENSION_ID,
          currentLoaded,
          currentActivations,
          revoked,
        );
    const rows = new Map<string, ExtensionRow>();
    for (const entry of disabledExtensions()) {
      rows.set(entry.id, {
        id: entry.id,
        displayName: resolveDisplayName(entry.id, locale, entry, true),
        description: resolveDescription(entry.id, locale, true),
        disabled: true,
        revoked: revoked.has(entry.id),
        activationFailed: false,
        pausedDependency: false,
        version: entry.version || undefined,
        api: entry.api ?? undefined,
        loaded: undefined,
      });
    }
    for (const ext of currentLoaded) {
      const isRevoked = revoked.has(ext.id);
      const isActivationFailed = failedIds.has(ext.id);
      const isEffectivelyActive = usesHostSignals
        ? isExtensionActive(ext.id)
        : isExtensionActiveInState(ext.id, currentLoaded, currentActivations, revoked);
      const includeCache = !isEffectivelyActive;
      rows.set(ext.id, {
        id: ext.id,
        displayName: resolveDisplayName(ext.id, locale, undefined, includeCache),
        description: resolveDescription(ext.id, locale, includeCache),
        disabled: false,
        revoked: isRevoked,
        activationFailed: isActivationFailed,
        pausedDependency:
          ext.id === SLIMENRF_DEVTOOLS_EXTENSION_ID
          && isEffectivelyActive
          && !slimeNrfActive,
        version: ext.version || undefined,
        api: ext.api || undefined,
        loaded: ext,
      });
    }
    return Array.from(rows.values()).sort((a, b) => a.id.localeCompare(b.id));
  });

  const activationError = (id: string) =>
    activations().find((entry) => entry.id === id && !entry.ok)?.error;

  const canInstall = () =>
    props.settings?.inspectExtensionBytes !== undefined
    && props.settings?.installExtensionBytes !== undefined;
  const canChoose = () => canInstall() && props.settings?.pickExtensionPackage !== undefined;
  const canManageExtensions = () =>
    props.settings?.setExtensionDisabled !== undefined
    && props.settings?.uninstallExtension !== undefined;

  const refreshExtensions = () => {
    refreshLoadedNshExtensions();
    void action.run(async () => {
      await props.settings?.refreshExtensions?.();
    });
  };

  /** Has NSH verify the package bytes, asks before installing them, then hot-installs the exact same bytes. */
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
    if (!set) return;
    void action.run(async () => {
      if (disabled) {
        snapshotPluginMetadataBeforeDisable(row.id, props.store.locale());
        await withPreservedPluginMetadataCache(row.id, () => set(row.id, true));
      } else {
        await set(row.id, false);
      }
    });
  };

  const uninstallExtension = (row: ExtensionRow) => {
    if (isOfficialExtension(row.id) && !developerMode()) return;
    const uninstall = props.settings?.uninstallExtension;
    if (!uninstall) return;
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
      await deleteCachedPluginMetadata(row.id);
    });
  };

  return (
    <View class="gap-4" testID="settings-plugins">
      <SettingsError message={action.error()} />
      <If when={captureShutdownError()}>
        {(err) => (
          <View
            testID="extensions-capture-shutdown-error"
            class="flex-row flex-wrap items-center justify-between gap-3 rounded-lg border border-destructive/40 bg-destructive/10 px-4 py-3"
          >
            <Text class="min-w-0 flex-1 text-(length:--type-sm) text-destructive" accessibilityLiveRegion="polite">
              {err()}
            </Text>
            <Button
              testID="extensions-capture-shutdown-dismiss"
              size="sm"
              variant="ghost"
              label={t("calibration-autobone-dismiss")}
              onPress={() => clearDevToolsCaptureShutdownError()}
            />
          </View>
        )}
      </If>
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
        <If when={disabledExtensionsError()}>
          {(err) => (
            <View class="border-b border-border px-4 py-3">
              <SettingsError message={err()} />
            </View>
          )}
        </If>
        <If when={listError()}>
          {(err) => (
            <View testID="extensions-list-error" class="border-b border-border px-4 py-3">
              <SettingsError message={err()} />
            </View>
          )}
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
                      <If
                        when={row().displayName}
                        else={(
                          <Text class="font-mono text-(length:--type-sm) font-medium text-foreground">
                            {row().id}
                          </Text>
                        )}
                      >
                        {(displayName) => (
                          <View class="flex-row flex-wrap items-baseline gap-2">
                            <Text class="text-(length:--type-sm) font-medium text-foreground">
                              {displayName()}
                            </Text>
                            <Text class="font-mono text-(length:--type-xs) text-muted-foreground">
                              {row().id}
                            </Text>
                          </View>
                        )}
                      </If>
                      <If when={row().version !== undefined}>
                        <Text class="text-(length:--type-xs) text-muted-foreground">
                          {t("settings-plugins-runtime-meta", {
                            version: row().version ?? "",
                            api: row().api ?? "",
                          })}
                        </Text>
                      </If>
                      <SettingsStatusPill
                        tone={extensionPill(row()).tone}
                        label={t(extensionPill(row()).labelKey)}
                      />
                    </View>
                    <If when={canManageExtensions()}>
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
                        <If when={!isOfficialExtension(row().id) || developerMode()}>
                          <Button
                            size="sm"
                            variant="ghost"
                            label={t("settings-plugins-uninstall")}
                            disabled={action.pending()}
                            onPress={() => uninstallExtension(row())}
                          />
                        </If>
                      </View>
                    </If>
                  </View>
                  <If when={row().description}>
                    {(description) => (
                      <Text
                        testID={`extension-description-${row().id}`}
                        class="text-(length:--type-xs) text-muted-foreground"
                      >
                        {description()}
                      </Text>
                    )}
                  </If>
                  <If when={row().pausedDependency}>
                    <Text class="text-(length:--type-xs) text-warning-text">
                      {t("settings-plugins-requires-extension", { id: SLIMENRF_EXTENSION_ID })}
                    </Text>
                  </If>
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
