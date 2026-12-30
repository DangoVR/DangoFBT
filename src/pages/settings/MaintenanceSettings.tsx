import { cleanup, effect, signal, Text, View } from "nsh";
import { formatLocalTimestamp } from "../../lib/dateFormat";
import { hasDesktopMaintenanceFeatures } from "../../lib/platformCapabilities";
import { AlertDialog, Button, Card, Collapsible, Switch } from "../../ui";
import { createAction, createSettingsForm, SettingSwitch, SettingsError, SettingsField, SettingsGroup, SettingsStatusPill, type SettingsFormProps, type StatusPillTone } from "./SettingsControls";
import type {
  BindingsProviderAction,
  BindingsProviderLifecycleState,
  MaintenanceStatus,
  SteamVrDriverAction,
  UnregisterAllIntegrationsResult,
} from "./settingsBackend";

const BP_TONES: Record<BindingsProviderLifecycleState, StatusPillTone> = {
  running: "success",
  waiting_for_steamvr: "special",
  stopped: "neutral",
  disabled: "neutral",
  failed: "destructive",
};

export interface BundledDriverVersionDisplay {
  readonly text: string;
  readonly mismatch: boolean;
}

export function formatBundledDriverVersion(
  t: SettingsFormProps["store"]["t"],
  steamvr: Pick<MaintenanceStatus["steamvr"], "bundledRegistered" | "bundledVersion" | "registeredVersion"> | null | undefined,
): BundledDriverVersionDisplay | null {
  if (!steamvr) return null;
  const bundled = steamvr.bundledVersion?.trim() || null;
  const registered = steamvr.registeredVersion?.trim() || null;
  if (registered && bundled && registered !== bundled) {
    return {
      text: t("settings-maintenance-driver-version_mismatch", { registered, bundled }),
      mismatch: true,
    };
  }
  if (registered) {
    return { text: `v${registered}`, mismatch: false };
  }
  if (bundled) {
    return {
      text: steamvr.bundledRegistered
        ? t("settings-maintenance-driver-version_bundled", { version: bundled })
        : `v${bundled}`,
      mismatch: false,
    };
  }
  return null;
}

export function formatUnregisterAllFeedback(
  t: SettingsFormProps["store"]["t"],
  result: UnregisterAllIntegrationsResult,
): { readonly message: string; readonly tone: "neutral" | "warning" } {
  if (result.allSucceeded) {
    return {
      message: t("settings-maintenance-unregister_all-success"),
      tone: "neutral",
    };
  }
  const failures: string[] = [];
  const pushFailure = (labelKey: string, step: UnregisterAllIntegrationsResult["steamvrDriver"]) => {
    if (step.status !== "failed") return;
    const label = t(labelKey);
    failures.push(step.detail ? `${label}: ${step.detail}` : label);
  };
  pushFailure("settings-maintenance-unregister_all-step-driver", result.steamvrDriver);
  pushFailure("settings-maintenance-unregister_all-step-steamvr_autolaunch", result.steamvrAutolaunch);
  pushFailure("settings-maintenance-unregister_all-step-launch_at_login", result.launchAtLogin);
  const anySucceeded =
    result.steamvrDriver.status === "ok"
    || result.steamvrAutolaunch.status === "ok"
    || result.launchAtLogin.status === "ok";
  return {
    message: t(
      anySucceeded
        ? "settings-maintenance-unregister_all-partial"
        : "settings-maintenance-unregister_all-failed",
      { details: failures.join("; ") },
    ),
    tone: "warning",
  };
}

function driverStateLabel(
  t: SettingsFormProps["store"]["t"],
  installed: boolean,
  enabled: boolean | null,
  blocked: boolean,
  registrationOnly: boolean,
): { label: string; tone: StatusPillTone } {
  if (!installed) return { label: t("settings-maintenance-state-not_installed"), tone: "neutral" };
  if (blocked) return { label: t("settings-maintenance-state-blocked"), tone: "destructive" };
  if (enabled === false) return { label: t("settings-maintenance-state-disabled"), tone: "neutral" };
  if (registrationOnly && enabled === null) return { label: t("settings-maintenance-driver-registered"), tone: "neutral" };
  return { label: t("settings-maintenance-state-enabled"), tone: "success" };
}

export function MaintenanceSettings(props: SettingsFormProps) {
  const t = props.store.t;
  const form = createSettingsForm(props);
  const status = signal<MaintenanceStatus | null>(null);
  const feedback = signal<{ readonly text: string; readonly tone: "neutral" | "warning" } | null>(null);
  const includeMedia = signal(false);
  const diagnosticsOpen = signal(false);
  const showSteamVrHint = signal(false);
  const busy = createAction();

  let disposed = false;
  let refreshing = false;
  let autoStartFollowUpTimer: ReturnType<typeof setTimeout> | null = null;
  let lastAutoStart: boolean | undefined;

  async function refresh() {
    const fetchStatus = props.settings?.maintenanceStatus;
    if (!fetchStatus) return;
    const next = await fetchStatus();
    if (!disposed) status.set(next);
  }

  async function refreshQuiet() {
    if (disposed || refreshing) return;
    refreshing = true;
    try {
      await refresh();
    } catch {
      // Keep the last snapshot when a background poll fails transiently.
    } finally {
      refreshing = false;
    }
  }

  if (props.settings?.maintenanceStatus) {
    void busy.run(refresh);
  }

  effect(() => {
    props.store.steamvrRunning?.();
    props.store.steamvrExitSeq?.();
    const autoStart = form.value("bindingsProviderAutoStart");
    void refreshQuiet();
    if (lastAutoStart !== undefined && autoStart !== lastAutoStart) {
      if (autoStartFollowUpTimer !== null) clearTimeout(autoStartFollowUpTimer);
      autoStartFollowUpTimer = setTimeout(() => {
        autoStartFollowUpTimer = null;
        void refreshQuiet();
      }, 150);
    }
    lastAutoStart = autoStart;
  });

  const pollTimer = props.settings?.maintenanceStatus
    ? setInterval(() => {
        void refreshQuiet();
      }, 2000)
    : null;

  cleanup(() => {
    disposed = true;
    if (pollTimer !== null) clearInterval(pollTimer);
    if (autoStartFollowUpTimer !== null) {
      clearTimeout(autoStartFollowUpTimer);
      autoStartFollowUpTimer = null;
    }
  });

  const runDriver = (action: SteamVrDriverAction) => {
    const fn = props.settings?.steamvrDriverAction;
    if (!fn) return;
    feedback.set(null);
    void busy.run(async () => {
      const result = await fn(action);
      if (!disposed && result) feedback.set({ text: result, tone: "neutral" });
      await refresh();
    });
  };

  const runBindings = (action: BindingsProviderAction) => {
    const fn = props.settings?.bindingsProviderAction;
    if (!fn) return;
    showSteamVrHint.set(false);
    void busy.run(async () => {
      await fn(action);
      await refresh();
      if (!disposed && (action === "start" || action === "restart") && !snap()?.steamvr.running) {
        showSteamVrHint.set(true);
      }
    });
  };

  const runExportBackup = () => {
    const exportFn = props.settings?.exportConfigBackup;
    if (!exportFn) return;
    feedback.set(null);
    void busy.run(async () => {
      const result = await exportFn({ includeMedia: includeMedia() });
      if (!result || disposed) return;
      const text = result.path
        ? t("settings-maintenance-backup-exported", { files: String(result.fileCount), path: result.path })
        : t("settings-maintenance-backup-exported_count", { files: String(result.fileCount) });
      feedback.set({ text, tone: "neutral" });
    });
  };

  const runImportBackup = () => {
    const pick = props.settings?.pickConfigBackup;
    const inspect = props.settings?.inspectConfigBackup;
    const restore = props.settings?.importConfigBackup;
    if (!pick || !inspect || !restore) return;
    feedback.set(null);
    void busy.run(async () => {
      const picked = await pick();
      if (!picked || disposed) return;
      const preview = await inspect(picked);
      if (disposed) return;
      const iso = preview.createdAtMs > 0 ? new Date(preview.createdAtMs).toISOString() : "";
      const date = iso
        ? formatLocalTimestamp(iso, form.value("dateFormat") ?? "auto", props.store.locale(), false)
        : "—";
      const choice = await AlertDialog.show({
        title: t("settings-maintenance-backup-import-confirm_title"),
        description: t("settings-maintenance-backup-import-confirm_body", {
          date,
          version: preview.appVersion || "—",
          files: String(preview.fileCount),
          media: String(preview.mediaFileCount),
        }),
        actions: [
          { id: "cancel", label: t("settings-maintenance-backup-import-cancel"), role: "cancel" },
          { id: "import", label: t("settings-maintenance-backup-import-confirm_action"), role: "destructive" },
        ],
        closeOnEscape: true,
      });
      if (choice.action !== "import" || disposed) return;
      const result = await restore(picked);
      if (!disposed) {
        if (result.storageWarning) {
          feedback.set({
            text: t("settings-maintenance-backup-imported_partial", {
              files: String(result.fileCount),
              error: result.storageWarning,
            }),
            tone: "warning",
          });
        } else {
          feedback.set({
            text: t("settings-maintenance-backup-imported", { files: String(result.fileCount) }),
            tone: "neutral",
          });
        }
      }
      await refreshQuiet();
    });
  };

  const steamvrLifecycleSupported = () => props.settings?.steamvrLifecycleSupported?.() !== false;

  const runUnregisterAll = () => {
    const cleanupFn = props.settings?.unregisterAllIntegrations;
    if (!cleanupFn) return;
    feedback.set(null);
    void busy.run(async () => {
      const choice = await AlertDialog.show({
        title: t("settings-maintenance-unregister_all-confirm_title"),
        description: t(
          steamvrLifecycleSupported()
            ? "settings-maintenance-unregister_all-confirm_body"
            : "settings-maintenance-unregister_all-confirm_body_login_only",
        ),
        actions: [
          { id: "cancel", label: t("settings-maintenance-backup-import-cancel"), role: "cancel" },
          { id: "unregister", label: t("settings-maintenance-unregister_all-confirm_action"), role: "destructive" },
        ],
        closeOnEscape: true,
      });
      if (choice.action !== "unregister" || disposed) return;
      const result = await cleanupFn();
      if (!disposed) {
        const formatted = formatUnregisterAllFeedback(t, result);
        feedback.set({ text: formatted.message, tone: formatted.tone });
      }
      await refreshQuiet();
    });
  };

  const snap = () => status();
  const rustState = () => {
    const s = snap()?.steamvr;
    return driverStateLabel(t, Boolean(s?.bundledRegistered), s?.bundledEnabled ?? null, Boolean(s?.bundledBlocked), !!s?.flatpak);
  };
  const rustVersion = () => formatBundledDriverVersion(t, snap()?.steamvr);
  const officialState = () => {
    const s = snap()?.steamvr;
    return driverStateLabel(t, Boolean(s?.officialDetected), s?.officialEnabled ?? null, Boolean(s?.officialBlocked), !!s?.flatpak);
  };
  const officialVersion = () => snap()?.steamvr.officialVersion?.trim() || null;
  const bpState = (): BindingsProviderLifecycleState => snap()?.bindingsProvider.state ?? "disabled";
  const bpLabel = () => t(`settings-maintenance-bindings-state-${bpState()}`);
  const retry = () => snap()?.bindingsProvider.retry;
  const canExportBackup = () => !!props.settings?.exportConfigBackup;
  const canImportBackup = () =>
    !!props.settings?.pickConfigBackup
    && !!props.settings?.inspectConfigBackup
    && !!props.settings?.importConfigBackup;
  const showBackupSection = () => canExportBackup() || canImportBackup();
  const showSteamVrSection = () => !!props.settings?.maintenanceStatus || !!props.settings?.steamvrDriverAction;
  const showToolsSection = () => !!props.settings?.openAppDirectory || !!props.settings?.openMaintenanceTools;
  const hasDesktopMaintenance = () =>
    hasDesktopMaintenanceFeatures()
    && (showSteamVrSection() || !!props.settings?.bindingsProviderAction || showToolsSection() || !!props.settings?.unregisterAllIntegrations);

  return (
    <View testID="maintenance-settings-page" class="gap-5 pb-6">
      <View class="flex-row flex-wrap items-center justify-between gap-3">
        <Text testID="maintenance-description" class="text-(length:--type-sm) leading-relaxed text-muted-foreground">
          {t(hasDesktopMaintenance()
            ? "settings-maintenance-description"
            : (canExportBackup()
                ? "settings-maintenance-backup-description"
                : "settings-maintenance-backup-mobile_description"))}
        </Text>
        <If when={!!props.settings?.maintenanceStatus}>
          <Button
            testID="maintenance-refresh"
            variant="secondary"
            size="sm"
            label={t("settings-config-refresh")}
            disabled={busy.pending()}
            onPress={() => {
              feedback.set(null);
              void busy.run(refresh);
            }}
          />
        </If>
      </View>

      <If when={showBackupSection()}>
        <View testID="maintenance-backup-section">
          <SettingsGroup
            title={t(canExportBackup() ? "settings-maintenance-backup-title" : "settings-maintenance-backup-mobile_title")}
            description={hasDesktopMaintenance()
              ? t(canExportBackup() ? "settings-maintenance-backup-description" : "settings-maintenance-backup-mobile_description")
              : undefined}
          >
            <If when={canExportBackup()}>
              <SettingsField
                inlineControl
                label={t("settings-maintenance-backup-include_media")}
                description={t("settings-maintenance-backup-include_media-description")}
              >
                <Switch
                  testID="maintenance-backup-include-media"
                  accessibilityLabel={t("settings-maintenance-backup-include_media")}
                  checked={includeMedia()}
                  disabled={busy.pending()}
                  onChange={({ checked }) => includeMedia.set(checked)}
                />
              </SettingsField>
            </If>
            <SettingsField
              label={t("settings-maintenance-backup-actions")}
              description={t("settings-maintenance-backup-actions-description")}
            >
              <View class="flex-row flex-wrap items-center gap-2">
                <If when={canExportBackup()}>
                  <Button
                    testID="maintenance-backup-export"
                    variant="secondary"
                    size="sm"
                    icon="download"
                    label={t("settings-maintenance-backup-export")}
                    disabled={busy.pending()}
                    onPress={runExportBackup}
                  />
                </If>
                <If when={canImportBackup()}>
                  <Button
                    testID="maintenance-backup-import"
                    variant="secondary"
                    size="sm"
                    icon="upload"
                    label={t("settings-maintenance-backup-import")}
                    disabled={busy.pending()}
                    onPress={runImportBackup}
                  />
                </If>
              </View>
            </SettingsField>
          </SettingsGroup>
        </View>
      </If>

      <If when={showSteamVrSection()}>
        <SettingsGroup
          title={t("settings-maintenance-driver-title")}
          description={t(snap()?.steamvr.flatpak ? "settings-maintenance-driver-flatpak" : "settings-maintenance-driver-description")}
        >
          <View class="gap-2 px-4 py-3">
            <View class="flex-row flex-wrap items-center justify-between gap-2">
              <Text class="text-(length:--type-sm) font-medium text-foreground">{t("settings-maintenance-steamvr-runtime")}</Text>
              <SettingsStatusPill
                label={t(snap()?.steamvr.running ? "settings-maintenance-state-running" : "settings-maintenance-state-not_running")}
                tone={snap()?.steamvr.running ? "success" : "neutral"}
              />
            </View>
            <View class="flex-row flex-wrap items-center justify-between gap-2">
              <Text class="text-(length:--type-sm) font-medium text-foreground">{t("settings-maintenance-driver-rust")}</Text>
              <View class="flex-row flex-wrap items-center gap-2">
                <If when={rustVersion()}>
                  {(version) => (
                    <Text
                      testID="maintenance-driver-rust-version"
                      class={`font-mono text-(length:--type-xs) tabular-nums ${version().mismatch ? "text-warning-text" : "text-muted-foreground"}`}
                    >
                      {version().text}
                    </Text>
                  )}
                </If>
                <SettingsStatusPill label={rustState().label} tone={rustState().tone} />
              </View>
            </View>
            <View class="flex-row flex-wrap items-center justify-between gap-2">
              <Text class="text-(length:--type-sm) font-medium text-foreground">{t("settings-maintenance-driver-official")}</Text>
              <View class="flex-row flex-wrap items-center gap-2">
                <If when={officialVersion()}>
                  {(version) => (
                    <Text
                      testID="maintenance-driver-official-version"
                      class="font-mono text-(length:--type-xs) tabular-nums text-muted-foreground"
                    >
                      {`v${version()}`}
                    </Text>
                  )}
                </If>
                <SettingsStatusPill label={officialState().label} tone={officialState().tone} />
              </View>
            </View>
            <If when={snap()?.steamvr.flatpak?.possibleConflict && !snap()?.steamvr.running}>
              <Text class="text-(length:--type-xs) text-warning">
                {t("settings-maintenance-driver-possible_conflict")}
              </Text>
            </If>
            <SettingsError message={snap()?.steamvr.flatpak?.error ?? null} />
            <SettingsError message={snap()?.bindingsProvider.autoLaunchError
              ? `${t("settings-interface-behavior-start_with_steamvr")}: ${snap()?.bindingsProvider.autoLaunchError}`
              : null} />
            <If when={snap()?.steamvr.conflictBothEnabled}>
              <Text class="text-(length:--type-xs) text-warning">
                {t("settings-maintenance-driver-conflict")}
              </Text>
            </If>
          </View>
          <SettingsField
            label={t("settings-maintenance-driver-actions")}
            description={t("settings-maintenance-driver-actions-description")}
          >
            <View class="flex-row flex-wrap items-center gap-2">
              <Button
                testID="maintenance-driver-register"
                variant="secondary"
                size="sm"
                label={t(snap()?.steamvr.flatpak ? "settings-maintenance-driver-register_only" : "settings-maintenance-driver-register")}
                disabled={busy.pending() || !props.settings?.steamvrDriverAction}
                onPress={() => runDriver("register")}
              />
              <Button
                testID="maintenance-driver-switch-rust"
                variant="secondary"
                size="sm"
                label={t("settings-maintenance-driver-switch_rust")}
                disabled={busy.pending() || !props.settings?.steamvrDriverAction || (!!snap()?.steamvr.flatpak && !snap()?.steamvr.running)}
                onPress={() => runDriver("switch_rust")}
              />
              <Button
                testID="maintenance-driver-switch-official"
                variant="secondary"
                size="sm"
                label={t("settings-maintenance-driver-switch_official")}
                disabled={busy.pending() || !props.settings?.steamvrDriverAction || (!!snap()?.steamvr.flatpak && !snap()?.steamvr.running)}
                onPress={() => runDriver("switch_official")}
              />
              <Button
                testID="maintenance-driver-unregister"
                variant="ghost"
                size="sm"
                label={t("settings-maintenance-driver-unregister")}
                disabled={busy.pending() || !props.settings?.steamvrDriverAction}
                onPress={() => runDriver("unregister")}
              />
            </View>
          </SettingsField>
        </SettingsGroup>
      </If>

      <If when={!!props.settings?.bindingsProviderAction}>
        <SettingsGroup title={t("settings-maintenance-bindings-title")}>
          <SettingSwitch
            form={form}
            name="bindingsProviderAutoStart"
            defaultValue={true}
            label={t("settings-maintenance-bindings-autostart")}
            description={t("settings-maintenance-bindings-autostart-description")}
          />
          <View class="border-t border-border/60 px-1 py-1.5">
            <If when={!diagnosticsOpen() && bpState() === "failed"}>
              <View class="items-start px-3 pt-1">
                <SettingsStatusPill label={bpLabel()} tone={BP_TONES[bpState()]} />
              </View>
            </If>
            <Collapsible
              open={diagnosticsOpen()}
              onOpenChange={({ open }) => diagnosticsOpen.set(open)}
              label={t("settings-maintenance-bindings-actions")}
            >
              <View class="flex-row flex-wrap items-center justify-between gap-2">
                <Text class="min-w-0 text-(length:--type-xs) text-muted-foreground">{t("settings-maintenance-bindings-status")}</Text>
                <SettingsStatusPill label={bpLabel()} tone={BP_TONES[bpState()]} />
              </View>
              <SettingsError message={snap()?.bindingsProvider.lastError ?? null} />
              <If when={retry() === "paused" || retry() === "blocked"}>
                <Text class="text-(length:--type-sm) text-foreground">
                  {t(retry() === "blocked"
                    ? "settings-maintenance-bindings-unresponsive"
                    : "settings-maintenance-bindings-retry-paused")}
                </Text>
              </If>
              <View class="flex-row flex-wrap items-center gap-2">
                <Button
                  testID="maintenance-bindings-start"
                  variant="secondary"
                  size="sm"
                  label={t("settings-maintenance-bindings-start")}
                  disabled={busy.pending() || bpState() === "running" || retry() === "blocked"}
                  onPress={() => runBindings("start")}
                />
                <Button
                  testID="maintenance-bindings-stop"
                  variant="secondary"
                  size="sm"
                  label={t("settings-maintenance-bindings-stop")}
                  disabled={busy.pending() || bpState() !== "running"}
                  onPress={() => runBindings("stop")}
                />
                <Button
                  testID="maintenance-bindings-restart"
                  variant="secondary"
                  size="sm"
                  label={t("settings-maintenance-bindings-restart")}
                  disabled={busy.pending() || retry() === "blocked"}
                  onPress={() => runBindings("restart")}
                />
                <Button
                  testID="maintenance-bindings-disable"
                  variant="ghost"
                  size="sm"
                  label={t("settings-maintenance-bindings-disable")}
                  disabled={busy.pending() || (bpState() === "disabled" && form.value("bindingsProviderAutoStart") === false)}
                  onPress={() => runBindings("disable")}
                />
              </View>
              <If when={showSteamVrHint() && !snap()?.steamvr.running && bpState() !== "failed"}>
                <Text class="text-(length:--type-xs) text-muted-foreground">
                  {t(snap()?.bindingsProvider.autoStart
                    ? "settings-maintenance-bindings-feedback-waiting_steamvr"
                    : "settings-maintenance-bindings-feedback-steamvr_required")}
                </Text>
              </If>
            </Collapsible>
          </View>
        </SettingsGroup>
      </If>

      <If when={showToolsSection()}>
        <SettingsGroup
          title={t("settings-maintenance-tools-title")}
          description={t("settings-maintenance-tools-description")}
        >
          <SettingsField
            label={t("settings-maintenance-tools-external")}
            description={t("settings-maintenance-tools-external-description")}
          >
            <View class="flex-row flex-wrap items-center gap-2">
              <Button
                testID="maintenance-open-tools"
                variant="secondary"
                size="sm"
                label={t("settings-maintenance-tools-open_script")}
                disabled={busy.pending() || !props.settings?.openMaintenanceTools || !snap()?.tools.toolsLauncherFound}
                onPress={() => {
                  const open = props.settings?.openMaintenanceTools;
                  if (open) void busy.run(open);
                }}
              />
              <Button
                testID="maintenance-open-app-dir"
                variant="ghost"
                size="sm"
                label={t("settings-maintenance-tools-open_app_dir")}
                disabled={busy.pending() || !props.settings?.openAppDirectory}
                onPress={() => {
                  const open = props.settings?.openAppDirectory;
                  if (open) void busy.run(open);
                }}
              />
            </View>
          </SettingsField>
        </SettingsGroup>
      </If>

      <If when={!!props.settings?.unregisterAllIntegrations}>
        <View testID="maintenance-unregister-all-section">
          <SettingsGroup
            title={t("settings-maintenance-unregister_all-title")}
            description={t(
              steamvrLifecycleSupported()
                ? "settings-maintenance-unregister_all-description"
                : "settings-maintenance-unregister_all-description_login_only",
            )}
          >
            <SettingsField
              label={t("settings-maintenance-unregister_all-field")}
              description={
                steamvrLifecycleSupported()
                  ? t("settings-maintenance-unregister_all-field-description")
                  : undefined
              }
            >
              <Button
                testID="maintenance-unregister-all"
                variant="destructive"
                size="sm"
                label={t("settings-maintenance-unregister_all-action")}
                disabled={busy.pending()}
                onPress={runUnregisterAll}
              />
            </SettingsField>
          </SettingsGroup>
        </View>
      </If>

      <If when={feedback()}>
        {(msg) => (
          <Card
            testID="maintenance-feedback"
            class={`px-4 py-3 ${msg().tone === "warning" ? "border-warning/60" : ""}`}
          >
            <Text
              accessibilityLiveRegion="polite"
              class={`text-(length:--type-xs) leading-relaxed ${msg().tone === "warning" ? "text-warning-text" : "text-foreground"}`}
            >
              {msg().text}
            </Text>
          </Card>
        )}
      </If>

      <SettingsError message={busy.error() ?? form.error()} />
    </View>
  );
}
