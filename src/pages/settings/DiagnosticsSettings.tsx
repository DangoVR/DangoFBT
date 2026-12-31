import { Clipboard, cleanup, computed, effect, List, openUrl, Scroll, signal, Text, untracked, View, type ListRef, type ScrollEvent } from "nsh";
import { formatLocalTimestamp, type DateFormatPreference } from "../../lib/dateFormat";
import { APP_NAME, APP_VERSION, displayVersion, FIRMWARE_RELEASES_URL, RECEIVER_FIRMWARE_URL, RELEASES_URL, REPO_URL, TRACKER_FIRMWARE_URL } from "../../brand";
import {
  channelLabel,
  hiddenStagedPackage,
  LinkFailure,
  managedFormatLabel,
  ManualUpdateActions,
  manualUpdateGuidance,
  offerVersion,
  releaseStatus,
  StagedPackageNotice,
  SwitchNotice,
} from "../../components/AppUpdateActions";
import { trackerKeyId, type AppRouter, type TrackerSummary } from "../../store";
import { Badge, Button, Card, CardDescription, CardTitle, Dialog, Icon, Input, MarkdownText, Progress, RichLocalizedText, Select, Switch, Tabs, type Status } from "../../ui";
import {
  formatByteCount,
  readShellInfo,
  activityBlockerLabel,
  type AppUpdateController,
  type ManagedPackageFormat,
  type UpdateOffer,
  type UpdateDistribution,
} from "../../desktop/updates";
import {
  formatDeveloperFirmwareSummary,
  trackerBoneLabel,
  trackerName,
  trackerPrimaryStatusInfo,
} from "../../lib/trackerDisplay";
import { OfficialConfigImportCard } from "./OfficialConfigImportCard";
import { OPEN_SOURCE_LICENSES, PROJECT_LICENSE_SPDX } from "./licenses";
import { createAction, createSettingsForm, SettingSwitch, SettingsError, SettingsField, SettingsGroup, type ScrollableSettingsFormProps, type SettingsFormProps } from "./SettingsControls";
import {
  LOG_LEVELS,
  type ConnectionEventReason,
  type LogEntry,
  type LogFileItem,
  type LogLevel,
  type LogOrigin,
  type LogSortOrder,
  type LogsViewState,
  type SettingsBackend,
  type TrackerConnectionHealth,
} from "./settingsBackend";

export { SerialSettings } from "./UtilitiesSettings";

const emptyLogs: readonly LogEntry[] = [];
const emptyLogFiles: readonly LogFileItem[] = [];
const LOG_ORIGINS: readonly LogOrigin[] = ["dangofbt_server", "openvr_driver", "bindings_provider"];
const FOLLOW_EDGE_THRESHOLD = 72;

function formatFileSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KiB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MiB`;
}

function pad2(n: number): string {
  return n < 10 ? `0${n}` : String(n);
}

function pad3(n: number): string {
  return n < 10 ? `00${n}` : n < 100 ? `0${n}` : String(n);
}

/**
 * Formats an explicit-timezone UTC/offset timestamp (ISO-8601 `...Z` or `YYYY-MM-DD HH:MM:SS...+0000`)
 * into local time using the configured date format. Timezone-less or unparseable timestamps are returned unchanged.
 */
export function formatLocalLogTimestamp(
  raw: string,
  includeMs = true,
  dateFormat: DateFormatPreference = "YYYY-MM-DD",
  locale = "en",
): string {
  return formatLocalTimestamp(raw, dateFormat, locale, includeMs);
}

export interface AppBuildInfo {
  readonly name: string;
  readonly version: string;
  readonly build?: number;
  readonly gitSha: string;
  readonly buildTime: string;
}

export interface AboutSettingsProps {
  store: SettingsFormProps["store"];
  settings?: SettingsBackend;
  buildInfo?: AppBuildInfo;
  updates?: AppUpdateController;
}

function distributionLabel(
  t: SettingsFormProps["store"]["t"],
  distribution: UpdateDistribution,
  managedFormat: ManagedPackageFormat | null,
): string {
  switch (distribution) {
    case "windows-installed": return t("settings-about-updates-distribution-windows_installed");
    case "standalone": return t("settings-about-updates-distribution-standalone");
    case "standalone-mixed": return t("settings-about-updates-distribution-standalone_mixed");
    case "standalone-readonly": return t("settings-about-updates-distribution-standalone_readonly");
    case "managed": return t("settings-about-updates-distribution-managed", { format: managedFormatLabel(t, managedFormat) });
    case "mobile": return t("settings-about-updates-distribution-mobile");
    case "development": return t("settings-about-updates-distribution-development");
    case "unknown": return t("settings-about-updates-distribution-unknown");
  }
}

function AboutUpdatesSection(props: { store: SettingsFormProps["store"]; updates: AppUpdateController; gitSha: string }) {
  const t = props.store.t;
  const previousErrorExpanded = signal(false);
  const waitingForNext = signal<UpdateOffer | null>(null);

  const env = () => props.updates.environment();
  const phase = () => props.updates.phase();
  const offer = () => props.updates.offer();
  const runningPkg = () => props.updates.runningPackage();
  const running = computed(() => displayVersion(env().runningVersion, runningPkg() ? undefined : props.gitSha));
  const target = computed(() => offerVersion(offer()));
  const installLabel = computed(() => t(offer()?.isSwitch ? "settings-about-updates-switch_install" : "settings-about-updates-install_restart"));
  const progress = () => props.updates.progress();
  const blockers = () => props.updates.blockers();
  const hiddenStaged = computed(() => hiddenStagedPackage(props.updates));
  const isBusy = () => phase() === "checking" || phase() === "downloading" || phase() === "installing";

  const channelItems = computed(() =>
    props.updates.availableChannels().map((ch) => ({
      value: ch,
      title: channelLabel(t, ch),
    })),
  );
  const selectedChannel = () => props.updates.pendingChannel() ?? props.updates.channel();

  const statusText = computed<string | null>(() => {
    const currentPhase = phase();
    const currentOffer = offer();
    if (currentOffer?.isSwitch && currentOffer === waitingForNext()) return null;
    switch (currentPhase) {
      case "unavailable":
        return t("settings-about-updates-status-unavailable");
      case "idle":
        return null;
      case "checking":
        return t("settings-about-updates-checking");
      case "up-to-date":
      case "unpublished":
      case "older":
      case "no-platform-asset":
      case "available":
        return releaseStatus(t, props.updates, running());
      case "downloading":
        return currentOffer
          ? t("settings-about-updates-status-downloading", { version: target() })
          : null;
      case "ready-to-install":
        if (props.updates.packageRestartDeferred()) {
          return t("settings-about-updates-package_next_launch");
        }
        return currentOffer
          ? t("settings-about-updates-status-ready", { version: target() })
          : null;
      case "installing":
        return currentOffer
          ? t("settings-about-updates-status-installing", { version: target() })
          : null;
      case "failed":
        return t("settings-about-updates-status-failed", { reason: props.updates.error() ?? "" });
    }
  });

  const progressText = computed<string | null>(() => {
    const prog = progress();
    if (!prog) return null;
    if (prog.total !== null && prog.total > 0 && prog.percent !== null) {
      return t("settings-about-updates-progress_known", {
        received: formatByteCount(prog.received),
        total: formatByteCount(prog.total),
        percent: prog.percent,
      });
    }
    return t("settings-about-updates-progress_unknown", {
      received: formatByteCount(prog.received),
    });
  });

  const manualOffer = computed(() => {
    const current = offer();
    if (!current || current.canAutoInstall || current === waitingForNext()) return null;
    switch (phase()) {
      case "available":
      case "older":
      case "no-platform-asset": return current;
      default: return null;
    }
  });
  const manualGuidance = computed(() => manualOffer() ? manualUpdateGuidance(t, props.updates) : null);

  const blockerText = computed<string | null>(() => {
    const activeBlockers = blockers();
    if (activeBlockers.length === 0) return null;
    const reason = activeBlockers.map((kind) => activityBlockerLabel(t, kind)).join(", ");
    return t("settings-about-updates-blocked", { reason });
  });

  const primaryActionKind = computed<"download" | "install" | "installing" | null>(() => {
    const currentOffer = offer();
    const currentPhase = phase();
    if (!currentOffer || currentOffer === waitingForNext()) return null;
    if (currentPhase === "installing") return "installing";
    if (!currentOffer.canAutoInstall) return null;
    if (currentPhase === "available") return "download";
    if (currentPhase === "ready-to-install") {
      return props.updates.packageRestartDeferred() ? null : "install";
    }
    return null;
  });

  const switchOffer = computed(() => {
    const current = offer();
    if (!current?.isSwitch) return null;
    if (current.route === "package" && phase() === "ready-to-install") return null;
    const action = primaryActionKind();
    return action === "download" || action === "install" ? current : manualOffer();
  });
  function keepCurrent() {
    waitingForNext.set(offer());
    if (offer()?.isSwitch) props.updates.dismissPrompt();
  }

  return (
    <Card testID="about-updates-card" class="gap-3">
      <View class="flex-row flex-wrap items-start justify-between gap-3">
        <View class="min-w-0 grow w-52 max-w-full gap-0.5">
          <Text role="header" class="text-(length:--type-sm) font-semibold text-foreground">
            {t("settings-about-updates-title")}
          </Text>
          <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
            {t("settings-about-updates-description")}
          </Text>
        </View>
        <Button
          testID="about-updates-check"
          class="max-w-full pointer-coarse:min-h-12"
          variant="secondary"
          size="sm"
          busy={phase() === "checking"}
          disabled={!props.updates.isAvailable() || isBusy()}
          label={t(phase() === "checking" ? "settings-about-updates-checking" : "settings-about-updates-check")}
          onPress={() => { void props.updates.checkForUpdates(); }}
        />
      </View>

      <If when={props.updates.failureLog()}>
        {(log) => (
          <View
            testID="about-updates-previous-error"
            class="gap-2 rounded-md border border-destructive/40 bg-destructive/10 p-3"
          >
            <View class="flex-row flex-wrap items-center justify-between gap-2">
              <View class="min-w-0 flex-1 flex-row items-center gap-2">
                <Icon name="alert-circle" size={16} tone="destructive" />
                <Text class="min-w-0 flex-1 text-(length:--type-xs) font-semibold text-destructive">
                  {t("settings-about-updates-previous_error-title")}
                </Text>
              </View>
              <View class="flex-row items-center gap-1.5">
                <Button
                  testID="about-updates-previous-error-toggle"
                  variant="ghost"
                  size="sm"
                  icon={previousErrorExpanded() ? "chevron-up" : "chevron-down"}
                  accessibilityLabel={t("settings-about-updates-previous_error-title")}
                  onPress={() => previousErrorExpanded.set(!previousErrorExpanded())}
                />
                <Button
                  testID="about-updates-previous-error-dismiss"
                  variant="secondary"
                  size="sm"
                  label={t("settings-about-updates-previous_error-dismiss")}
                  onPress={() => {
                    previousErrorExpanded.set(false);
                    props.updates.dismissFailureLog();
                  }}
                />
              </View>
            </View>
            <If when={previousErrorExpanded()}>
              <Scroll
                testID="about-updates-previous-error-log"
                class="max-h-36 rounded border border-border/60 bg-background/80"
                contentClass="p-2"
              >
                <View selectable>
                  <Text class="font-mono text-(length:--type-xs) leading-relaxed text-foreground">
                    {log()}
                  </Text>
                </View>
              </Scroll>
            </If>
          </View>
        )}
      </If>

      <View class="gap-2.5 border-t border-border pt-3">
        <If when={props.updates.environmentLoaded()}>
          <If when={env().runningVersion}>
            <Text testID="about-updates-running" class="text-(length:--type-sm) font-medium text-foreground">
              {t("settings-about-updates-running", { version: running() })}
            </Text>
          </If>
          <If when={runningPkg()}>
            {(pkg) => (
              <Text
                testID="about-updates-package-status"
                class="font-mono text-(length:--type-xs) tabular-nums text-muted-foreground"
              >
                {t("settings-about-updates-package_status", {
                  shellVersion: props.updates.shellVersion() || env().runningVersion,
                  shellBuild: props.updates.shellBuild() ?? env().runningBuild,
                  packageVersion: pkg().version,
                  packageBuild: pkg().build,
                })}
              </Text>
            )}
          </If>
          <View testID="about-updates-distribution" class="flex-row flex-wrap items-center justify-between gap-2">
            <Text class="text-(length:--type-sm) text-muted-foreground">
              {t("settings-about-updates-distribution")}
            </Text>
            <Badge label={distributionLabel(t, env().distribution, env().managedFormat)} />
          </View>
        </If>

        <If when={props.updates.isAvailable()}>
          <View class="gap-1">
            <View class="flex-row flex-wrap items-center justify-between gap-2">
              <Text class="text-(length:--type-sm) text-muted-foreground">
                {t("settings-about-updates-channel")}
              </Text>
              <Select
                testID="about-updates-channel"
                size="sm"
                class="w-60 max-w-full"
                items={channelItems()}
                value={selectedChannel()}
                disabled={phase() === "installing" || channelItems().length <= 1}
                accessibilityLabel={t("settings-about-updates-channel")}
                onChange={({ value }) => {
                  if (value === "stable" || value === "beta" || value === "nightly") {
                    void props.updates.selectChannel(value);
                  }
                }}
              />
            </View>
            <If when={props.updates.pendingChannel() !== null}>
              <Text
                testID="about-updates-channel-deferred"
                accessibilityLiveRegion="polite"
                class="text-(length:--type-xs) text-muted-foreground"
              >
                {t("settings-about-updates-channel-deferred")}
              </Text>
            </If>
          </View>

          <View class="flex-row flex-wrap items-center justify-between gap-3">
            <View class="min-w-0 flex-1 gap-0.5">
              <Text class="text-(length:--type-sm) text-foreground">
                {t("settings-about-updates-auto_check")}
              </Text>
              <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
                {t("settings-about-updates-auto_check-description")}
              </Text>
            </View>
            <Switch
              testID="about-updates-auto-check"
              size="sm"
              checked={props.updates.autoCheckUpdates()}
              accessibilityLabel={t("settings-about-updates-auto_check")}
              onChange={({ checked }) => { void props.updates.setAutoCheckUpdates(checked); }}
            />
          </View>
        </If>
      </View>

      <If when={statusText()}>
        {(status) => (
          <View class="gap-2 border-t border-border pt-3">
            <View class="flex-row items-start gap-2">
              <Icon
                name={
                  phase() === "failed"
                    ? "alert-circle"
                    : phase() === "up-to-date" || phase() === "ready-to-install"
                      ? "check"
                      : phase() === "checking" || phase() === "installing"
                        ? "loader"
                        : phase() === "downloading" || phase() === "available"
                          ? "download"
                          : "info"
                }
                size={15}
                tone={
                  phase() === "failed"
                    ? "destructive"
                    : phase() === "up-to-date" || phase() === "ready-to-install"
                      ? "success"
                      : phase() === "available" || phase() === "downloading"
                        ? "primary"
                        : "muted-foreground"
                }
                class={phase() === "checking" || phase() === "installing" ? "mt-0.5 motion-safe:animate-spin" : "mt-0.5"}
              />
              <View class="min-w-0 flex-1 flex-row flex-wrap items-center gap-2">
                <Text
                  testID="about-updates-status"
                  accessibilityLiveRegion="polite"
                  class={`min-w-0 text-(length:--type-xs) leading-relaxed ${
                    phase() === "failed" ? "text-destructive" : "text-foreground"
                  }`}
                >
                  {status()}
                </Text>
                <If when={offer()?.route === "package" && offer() !== waitingForNext()}>
                  <Badge
                    testID="about-updates-fast-ota-badge"
                    label={t("settings-about-updates-fast_ota_badge")}
                    class="bg-success/15"
                    textClass="text-success font-semibold"
                  />
                </If>
              </View>
            </View>
            <If when={offer()?.route === "package" && phase() === "available" && offer() !== waitingForNext()}>
              <Text testID="about-updates-fast-ota-notice" class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
                {t("settings-about-updates-fast_ota_notice")}
              </Text>
            </If>
            <If when={offer()?.route === "package" && phase() === "ready-to-install" && !props.updates.packageRestartDeferred()}>
              <Text testID="about-updates-package-ready-notice" class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
                {t("settings-about-updates-package_ready_notice")}
              </Text>
            </If>
          </View>
        )}
      </If>

      <If when={hiddenStaged()}>
        {(staged) => <StagedPackageNotice t={t} staged={staged()} />}
      </If>

      <If when={props.updates.stagedExtensionIds().length > 0}>
        <View
          testID="about-updates-extensions-staged"
          class="flex-row items-start gap-2 rounded-md border border-border/70 bg-muted/30 p-3"
        >
          <Icon name="check" size={15} tone="success" class="mt-0.5 shrink-0" />
          <Text
            accessibilityLiveRegion="polite"
            class="min-w-0 flex-1 text-(length:--type-xs) leading-relaxed text-foreground"
          >
            {t("settings-about-updates-extensions_staged", {
              count: props.updates.stagedExtensionIds().length,
            })}
          </Text>
        </View>
      </If>

      <If when={phase() === "downloading"}>
        <View testID="about-updates-progress" class="gap-1.5">
          <Progress
            value={progress()?.percent ?? undefined}
            indeterminate={progress()?.percent === null || progress()?.percent === undefined}
            accessibilityLabel={progressText() ?? statusText() ?? t("settings-about-updates-title")}
          />
          <If when={progressText()}>
            {(label) => (
              <Text
                testID="about-updates-progress-text"
                class="font-mono text-(length:--type-xs) tabular-nums text-muted-foreground"
              >
                {label()}
              </Text>
            )}
          </If>
        </View>
      </If>

      <If when={switchOffer()}>
        {(currentOffer) => <SwitchNotice t={t} offer={currentOffer()} />}
      </If>

      <If when={manualGuidance()}>
        {(guidance) => (
          <View
            testID="about-updates-manual-notice"
            class="flex-row items-start gap-2 rounded-md border border-border/70 bg-muted/30 p-3"
          >
            <Icon name="info" size={15} tone="muted-foreground" class="mt-0.5" />
            <Text class="min-w-0 flex-1 text-(length:--type-xs) leading-relaxed text-muted-foreground">
              {guidance()}
            </Text>
          </View>
        )}
      </If>

      <If when={blockerText()}>
        {(message) => (
          <View
            testID="about-updates-blocker-banner"
            class="flex-row items-start gap-2 rounded-md border border-warning/40 bg-warning/10 p-3"
          >
            <Icon name="alert-triangle" size={16} tone="warning" class="mt-0.5" />
            <Text
              accessibilityLiveRegion="polite"
              class="min-w-0 flex-1 text-(length:--type-xs) leading-relaxed text-warning-text"
            >
              {message()}
            </Text>
          </View>
        )}
      </If>

      <If when={phase() === "ready-to-install" && blockers().length === 0 && props.updates.steamvrRunning() && props.updates.canDeferSteamVrDriver()}>
        <View
          testID="about-updates-steamvr-deferred"
          class="flex-row items-start gap-2 rounded-md border border-border/70 bg-muted/30 p-3"
        >
          <Icon name="info" size={15} tone="primary" class="mt-0.5 shrink-0" />
          <Text
            accessibilityLiveRegion="polite"
            class="min-w-0 flex-1 text-(length:--type-xs) leading-relaxed text-foreground"
          >
            {t("app_update-steamvr_deferred_notice")}
          </Text>
        </View>
      </If>

      <If when={offer() !== waitingForNext() ? offer() : null}>
        {(currentOffer) => (
          <View testID="about-updates-notes" class="gap-1.5 rounded-md border border-border/70 bg-muted/30 p-3">
            <Text class="text-(length:--type-xs) font-semibold text-foreground">
              {t("settings-about-updates-notes_title")}
            </Text>
            <Scroll class="max-h-40 rounded border border-border/60 bg-background/80" contentClass="p-2.5">
              <If
                when={currentOffer().notes}
                else={(
                  <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
                    {t("settings-about-updates-notes_empty")}
                  </Text>
                )}
              >
                {(notes) => <MarkdownText content={notes()} />}
              </If>
            </Scroll>
          </View>
        )}
      </If>

      <If when={manualOffer()}>
        {(currentOffer) => (
          <ManualUpdateActions
            t={t}
            updates={props.updates}
            offer={currentOffer()}
            onWait={keepCurrent}
          />
        )}
      </If>
      <If when={primaryActionKind() !== null || (phase() === "downloading" && offer()?.route !== "package") || phase() === "failed"}>
        <View class="flex-row flex-wrap items-center justify-end gap-2 pt-1">
          <If when={phase() === "downloading" && offer()?.route !== "package"}>
            <Button
              testID="about-updates-cancel"
              variant="secondary"
              size="sm"
              label={t("settings-about-updates-cancel")}
              onPress={() => props.updates.cancelDownload()}
            />
          </If>
          <If when={phase() === "failed"}>
            <Button
              testID="about-updates-retry"
              variant="primary"
              size="sm"
              label={t("settings-about-updates-retry")}
              onPress={() => { void props.updates.retry(); }}
            />
          </If>
          <If when={switchOffer()}>
            <Button
              testID="about-updates-keep"
              variant="ghost" size="sm" class="max-w-full pointer-coarse:min-h-12"
              label={t("settings-about-updates-keep")}
              onPress={keepCurrent}
            />
          </If>
          <If when={primaryActionKind() === "download"}>
            <Button
              testID="about-updates-primary-action"
              variant="primary"
              size="sm"
              icon="download"
              class="max-w-full pointer-coarse:min-h-12"
              label={t(offer()?.isSwitch ? "settings-about-updates-switch_download" : "settings-about-updates-download")}
              onPress={() => { void props.updates.downloadUpdate(); }}
            />
          </If>
          <If when={primaryActionKind() === "install"}>
            <Button
              testID="about-updates-primary-action"
              variant="primary"
              size="sm"
              icon="reset"
              label={t("settings-about-updates-install_restart")}
              onPress={() => { void props.updates.requestInstallAndRestart(); }}
            />
          </If>
          <If when={primaryActionKind() === "installing"}>
            <Button
              testID="about-updates-primary-action"
              variant="primary"
              size="sm"
              busy
              label={t("settings-about-updates-install_restart")}
              onPress={() => {}}
            />
          </If>
        </View>
      </If>

      <Dialog
        testID="about-updates-confirm-dialog"
        role="alertdialog"
        open={props.updates.confirmTrackersCount() !== null && !props.updates.promptOpen()}
        onOpenChange={({ open }) => {
          if (!open && props.updates.confirmTrackersCount() !== null) {
            props.updates.dismissTrackerConfirm();
          }
        }}
        accessibilityLabel={t("settings-about-updates-confirm_trackers-title", { version: target() })}
        accessibilityDescription={t("settings-about-updates-confirm_trackers-body", {
          count: props.updates.confirmTrackersCount() ?? 0,
        })}
        class="max-w-md"
      >
        <Text class="text-(length:--type-base) font-semibold text-popover-foreground">
          {t("settings-about-updates-confirm_trackers-title", { version: target() })}
        </Text>
        <Text class="text-(length:--type-sm) text-muted-foreground">
          {t("settings-about-updates-confirm_trackers-body", {
            count: props.updates.confirmTrackersCount() ?? 0,
          })}
        </Text>
        <View class="flex-row flex-wrap items-center justify-end gap-2 pt-1">
          <Button
            testID="about-updates-confirm-cancel"
            variant="ghost"
            size="sm"
            label={t("settings-about-updates-confirm_trackers-cancel")}
            onPress={() => props.updates.dismissTrackerConfirm()}
          />
          <Button
            testID="about-updates-confirm-proceed"
            variant="primary"
            size="sm"
            label={offer()?.isSwitch ? installLabel() : t("settings-about-updates-confirm_trackers-confirm")}
            onPress={() => { void props.updates.confirmInstallAndRestart(); }}
          />
        </View>
      </Dialog>
    </Card>
  );
}

const projectLinks = [
  { id: "source", url: REPO_URL },
  { id: "releases", url: RELEASES_URL },
];
const firmwareLinks = [
  { id: "tracker_source", url: TRACKER_FIRMWARE_URL },
  { id: "receiver_source", url: RECEIVER_FIRMWARE_URL },
  { id: "firmware_releases", url: FIRMWARE_RELEASES_URL },
];

function AboutLinks(props: { t: SettingsFormProps["store"]["t"]; links: { id: string; url: string; label?: string }[]; testID: string }) {
  const failedUrl = signal<string | null>(null);
  async function open(url: string) {
    failedUrl.set(null);
    const opened = await openUrl(url).then((result) => result.opened, () => false);
    if (!opened) failedUrl.set(url);
  }
  return (
    <View class="gap-2">
      <View class="flex-row flex-wrap items-center gap-2">
        <Each of={props.links} key={(link) => link.id}>
          {(link) => (
            <Button
              testID={`about-${link().id}`}
              variant="secondary" size="sm" role="link" icon="external-link" class="max-w-full pointer-coarse:min-h-12"
              label={link().label ?? props.t(`settings-about-${link().id}`)}
              onPress={() => open(link().url)}
            />
          )}
        </Each>
      </View>
      <If when={failedUrl()}>
        {(url) => <LinkFailure t={props.t} testID={`${props.testID}-error`} url={url()} />}
      </If>
    </View>
  );
}

export function AboutSettings(props: AboutSettingsProps) {
  const t = props.store.t;
  const licensesOpen = signal(false);
  const selectedLicenseId = signal<string>(OPEN_SOURCE_LICENSES[0]!.id);
  const copiedLicense = signal(false);
  let copyTimer: ReturnType<typeof setTimeout> | null = null;
  cleanup(() => {
    if (copyTimer !== null) clearTimeout(copyTimer);
  });

  const projectLicenses = OPEN_SOURCE_LICENSES.filter((item) => item.category === "project");
  const upstreamLicenses = OPEN_SOURCE_LICENSES.filter((item) => item.category === "upstream");
  const activeLicense = computed(() =>
    OPEN_SOURCE_LICENSES.find((item) => item.id === selectedLicenseId()) ?? OPEN_SOURCE_LICENSES[0]!
  );

  function selectLicense(id: string) {
    selectedLicenseId.set(id);
    copiedLicense.set(false);
  }

  async function copyActiveLicense() {
    await Clipboard.writeText(activeLicense().body);
    copiedLicense.set(true);
    if (copyTimer !== null) clearTimeout(copyTimer);
    copyTimer = setTimeout(() => {
      copiedLicense.set(false);
      copyTimer = null;
    }, 1500);
  }

  const info = () => props.buildInfo ?? {
    name: APP_NAME,
    version: APP_VERSION,
    gitSha: "unknown",
    buildTime: "",
  };
  const shellBuild = readShellInfo()?.build ?? 0;
  const buildNumber = computed(() => {
    const explicit = info().build;
    if (typeof explicit === "number" && Number.isFinite(explicit) && explicit > 0) {
      return Math.trunc(explicit);
    }
    const fromUpdater = props.updates?.shellBuild() ?? props.updates?.environment().runningBuild ?? 0;
    if (fromUpdater > 0) return fromUpdater;
    return typeof shellBuild === "number" && Number.isFinite(shellBuild) && shellBuild > 0
      ? Math.trunc(shellBuild)
      : 0;
  });
  const formattedBuildTime = computed(() => {
    const raw = info().buildTime;
    const fmt = props.settings?.values?.()?.dateFormat ?? "auto";
    return raw ? formatLocalLogTimestamp(raw, false, fmt, props.store.locale()) : "—";
  });

  return (
    <View testID="about-settings-page" class="gap-4 pb-4">
      <Card class="gap-3">
        <View class="gap-0.5">
          <Text class="text-(length:--type-base) font-semibold text-foreground">{info().name}</Text>
          <Text testID="about-version" class="font-mono text-(length:--type-xs) text-muted-foreground">
            {displayVersion(info().version, info().gitSha)}
          </Text>
        </View>
        <AboutLinks t={t} links={projectLinks} testID="about-project" />
        <View class="gap-2 border-t border-border pt-3">
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <Text class="text-(length:--type-sm) text-muted-foreground">{t("settings-about-project")}</Text>
            <Text class="text-(length:--type-sm) font-medium text-foreground">{info().name}</Text>
          </View>
          <If when={buildNumber() > 0}>
            <View testID="about-build-number-row" class="flex-row flex-wrap items-center justify-between gap-2">
              <Text class="text-(length:--type-sm) text-muted-foreground">{t("settings-about-build_number")}</Text>
              <Text class="font-mono text-(length:--type-sm) tabular-nums text-foreground">{String(buildNumber())}</Text>
            </View>
          </If>
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <Text class="text-(length:--type-sm) text-muted-foreground">{t("settings-about-build_time")}</Text>
            <Text class="font-mono text-(length:--type-sm) text-foreground">{formattedBuildTime()}</Text>
          </View>
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <Text class="text-(length:--type-sm) text-muted-foreground">{t("settings-about-git_sha")}</Text>
            <If when={/^[a-f0-9]{8,40}$/i.test(info().gitSha)} else={(
              <Text class="font-mono text-(length:--type-sm) text-foreground">{info().gitSha}</Text>
            )}>
              <AboutLinks t={t} testID="about-commit" links={[
                { id: "commit", label: info().gitSha.slice(0, 8).toLowerCase(), url: `${REPO_URL}/commit/${info().gitSha}` },
              ]} />
            </If>
          </View>
        </View>
      </Card>
      <If when={props.updates}>
        {(updates) => <AboutUpdatesSection store={props.store} updates={updates()} gitSha={info().gitSha} />}
      </If>
      <Card class="gap-3">
        <Text role="header" class="text-(length:--type-sm) font-semibold text-foreground">{t("settings-about-firmware")}</Text>
        <AboutLinks t={t} links={firmwareLinks} testID="about-firmware" />
      </Card>
      <Card class="gap-1.5">
        <Text class="text-(length:--type-sm) font-semibold text-foreground">{t("settings-about-disclaimer-title")}</Text>
        <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">{t("settings-about-disclaimer-body")}</Text>
      </Card>
      <Card testID="about-licenses-card" class="gap-3">
        <View class="flex-row flex-wrap items-center justify-between gap-3">
          <View class="min-w-0 flex-1 gap-1">
            <View class="flex-row flex-wrap items-center gap-2">
              <Text class="text-(length:--type-sm) font-semibold text-foreground">{t("settings-about-licenses-title")}</Text>
              <Badge label={PROJECT_LICENSE_SPDX} />
            </View>
            <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">{t("settings-about-licenses-description")}</Text>
          </View>
          <Button
            testID="about-licenses-open"
            variant="secondary"
            size="sm"
            label={t("settings-about-licenses-show")}
            onPress={() => {
              copiedLicense.set(false);
              licensesOpen.set(true);
            }}
          />
        </View>
      </Card>
      <Dialog
        testID="about-licenses-dialog"
        open={licensesOpen()}
        onOpenChange={({ open }) => {
          licensesOpen.set(open);
          if (!open) copiedLicense.set(false);
        }}
        accessibilityLabel={t("settings-about-licenses-title")}
        class="w-[92%] max-w-2xl gap-3"
      >
        <View class="gap-1">
          <Text class="text-(length:--type-base) font-semibold text-foreground">{t("settings-about-licenses-title")}</Text>
          <Text class="text-(length:--type-xs) text-muted-foreground">{t("settings-about-licenses-description")}</Text>
        </View>
        <View class="gap-2 border-t border-border pt-3">
          <Text class="text-(length:--type-xs) font-semibold text-muted-foreground">{t("settings-about-licenses-group-project")}</Text>
          <View class="flex-row flex-wrap gap-1.5">
            {projectLicenses.map((item) => (
              <Button
                testID={`about-license-tab-${item.id}`}
                variant={selectedLicenseId() === item.id ? "primary" : "secondary"}
                size="sm"
                selected={selectedLicenseId() === item.id}
                accessibilityLabel={item.name}
                label={item.shortName}
                onPress={() => selectLicense(item.id)}
              />
            ))}
          </View>
          <Text class="pt-1 text-(length:--type-xs) font-semibold text-muted-foreground">{t("settings-about-licenses-group-upstream")}</Text>
          <View class="min-w-0 max-w-full flex-row flex-wrap gap-1.5">
            {upstreamLicenses.map((item) => (
              <Button
                testID={`about-license-tab-${item.id}`}
                variant={selectedLicenseId() === item.id ? "primary" : "secondary"}
                size="sm"
                selected={selectedLicenseId() === item.id}
                accessibilityLabel={item.name}
                label={item.shortName}
                onPress={() => selectLicense(item.id)}
              />
            ))}
          </View>
        </View>
        <View testID="about-license-detail" class="min-w-0 gap-1.5 rounded-md border border-border/70 bg-muted/30 p-3">
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <Text class="min-w-0 flex-1 text-(length:--type-sm) font-semibold text-foreground">{activeLicense().name}</Text>
            <Badge label={activeLicense().spdx} />
          </View>
          <Text class="text-(length:--type-xs) text-muted-foreground">{activeLicense().copyright}</Text>
          <Scroll testID="about-license-scroll" class="mt-1 max-h-56 sm:max-h-72 rounded border border-border/60 bg-background/80" contentClass="p-3">
            <View selectable>
              <Text class="font-mono text-(length:--type-xs) leading-relaxed text-foreground">{activeLicense().body}</Text>
            </View>
          </Scroll>
        </View>
        <View class="flex-row flex-wrap items-center justify-end gap-2 pt-1">
          <Button
            testID="about-license-copy"
            variant="secondary"
            size="sm"
            label={t(copiedLicense() ? "settings-about-licenses-copied" : "settings-about-licenses-copy")}
            onPress={() => { void copyActiveLicense(); }}
          />
          <Button
            testID="about-license-close"
            variant="primary"
            size="sm"
            label={t("settings-about-licenses-close")}
            onPress={() => {
              licensesOpen.set(false);
              copiedLicense.set(false);
            }}
          />
        </View>
      </Dialog>
    </View>
  );
}

export function LogsSettings(props: ScrollableSettingsFormProps) {
  const action = createAction();
  const t = props.store.t;
  const activeTab = signal<"live" | "files">("live");
  const minimum = signal<LogLevel | null>(null);
  const sourceFilter = signal<"all" | LogOrigin>("all");
  const moduleFilter = signal<string>("all");
  const searchQuery = signal("");
  const pausedSnapshot = signal<readonly LogEntry[] | null>(null);
  const viewingFile = signal<{ file: LogFileItem; entries: readonly LogEntry[] } | null>(null);
  const exportedPath = signal<string | null>(null);
  const localSortOrder = signal<LogSortOrder>(props.settings?.values?.()?.logSortOrder ?? "asc");
  const sortOrder = computed<LogSortOrder>(() => props.settings?.values?.()?.logSortOrder ?? localSortOrder());
  const followLatest = signal(true);
  let listRef: ListRef | undefined;
  let lastLatestId: string | null = null;
  let lastLength = 0;
  let autoScrollLockUntil = 0;
  let deferredFollowTimer: ReturnType<typeof setTimeout> | null = null;

  const isLiveStreaming = () => activeTab() === "live" && viewingFile() === null && pausedSnapshot() === null;
  const files = () => props.settings?.logFiles?.() ?? emptyLogFiles;
  const tabs = computed(() => [
    { value: "live" as const, label: t("settings-logs-tab-live") },
    { value: "files" as const, label: t("settings-logs-tab-files", { count: files().length }) },
  ]);
  const levels = computed(() => [
    { value: "all", title: t("settings-logs-level-all") },
    ...LOG_LEVELS.map((value) => ({ value, title: t(`settings-logs-level-${value}`) })),
  ]);
  const sources = computed(() => [
    { value: "all", title: t("settings-logs-source-all") },
    ...LOG_ORIGINS.map((origin) => ({ value: origin, title: t(`settings-logs-source-${origin}`) })),
  ]);

  const baseEntries = computed(() => {
    if (activeTab() === "files") {
      return viewingFile()?.entries ?? emptyLogs;
    }
    return pausedSnapshot() ?? props.settings?.logs?.() ?? emptyLogs;
  });

  const availableModules = computed(() => {
    const src = sourceFilter();
    const seen = new Set<string>();
    for (const entry of baseEntries()) {
      if (src !== "all" && (entry.origin ?? "dangofbt_server") !== src) continue;
      const mod = entry.source.trim();
      if (mod.length > 0) seen.add(mod);
    }
    return [...seen].sort();
  });

  const moduleItems = computed(() => [
    { value: "all", title: t("settings-logs-module-all") },
    ...availableModules().map((mod) => ({ value: mod, title: mod })),
  ]);

  const activeModule = computed(() => {
    const selected = moduleFilter();
    if (selected === "all") return "all";
    return availableModules().includes(selected) ? selected : "all";
  });

  const filteredEntries = computed(() => {
    const logs = baseEntries();
    const level = minimum();
    const src = sourceFilter();
    const mod = activeModule();
    const needle = searchQuery().trim().toLowerCase();
    return logs.filter((entry) => {
      if (level !== null && LOG_LEVELS.indexOf(entry.level) < LOG_LEVELS.indexOf(level)) return false;
      if (src !== "all" && (entry.origin ?? "dangofbt_server") !== src) return false;
      if (mod !== "all" && entry.source.trim() !== mod) return false;
      if (needle.length > 0) {
        const hay = `${entry.source} ${entry.message}`.toLowerCase();
        if (!hay.includes(needle)) return false;
      }
      return true;
    });
  });

  const entries = computed(() => (sortOrder() === "asc" ? filteredEntries() : [...filteredEntries()].reverse()));

  function scrollToLatest(order: LogSortOrder) {
    autoScrollLockUntil = Date.now() + 100;
    if (order === "asc") {
      listRef?.scrollToEnd({ animated: false });
    } else {
      listRef?.scrollToOffset({ offset: 0, animated: false });
    }
  }

  function renderLogList(order: LogSortOrder) {
    let viewportHeight = 0;
    let contentHeight = 0;
    let scrollY: number | undefined;
    let lastAtBottom = false;
    let disposed = false;
    const startsAtEnd = () => order === "asc" && activeTab() === "live";
    if (untracked(isLiveStreaming)) followLatest.set(true);

    // Queued layout and scroll events can outlive the list that sent them.
    cleanup(() => {
      disposed = true;
      listRef = undefined;
    });

    function reportEdges(endExtended = false) {
      if (disposed || viewportHeight <= 0 || contentHeight <= 0) return;
      const maxY = Math.max(0, contentHeight - viewportHeight);
      // NSH measures the new end before it sends the automatic scroll to it.
      if (endExtended && lastAtBottom && order === "asc" && isLiveStreaming() && untracked(followLatest)) {
        scrollY = maxY;
      }
      scrollY = Math.min(scrollY ?? (startsAtEnd() ? maxY : 0), maxY);
      lastAtBottom = maxY <= 2 || scrollY >= maxY - 6;
      props.onScrollEdge?.({ atTop: scrollY <= 4, atBottom: lastAtBottom });
    }

    function handleScroll(e: ScrollEvent) {
      if (disposed) return;
      // Throttled events can carry dimensions from before the latest layout.
      viewportHeight ||= e.size.height;
      contentHeight ||= e.contentSize.height;
      scrollY = e.offset.y;
      reportEdges();
      const distance = order === "asc" ? contentHeight - viewportHeight - scrollY : scrollY;
      if (distance <= FOLLOW_EDGE_THRESHOLD) {
        followLatest.set(true);
      } else if (Date.now() >= autoScrollLockUntil) {
        followLatest.set(false);
      }
    }

    return (
      <List
        testID="logs-list"
        ref={(node) => { listRef = node; }}
        each={entries()}
        keyExtractor={(entry) => entry.id}
        estimatedItemSize={58}
        class="min-h-0 flex-1 border border-border"
        contentClass="px-2"
        initialScrollAtEnd={startsAtEnd()}
        maintainVisibleContentPosition={startsAtEnd() ? { autoscrollToBottomThreshold: FOLLOW_EDGE_THRESHOLD } : undefined}
        scrollEventThrottle={50}
        onLayout={({ bounds }) => {
          const shrank = bounds.size.height < viewportHeight;
          viewportHeight = bounds.size.height;
          reportEdges(shrank);
        }}
        onContentSizeChange={({ size }) => {
          const grew = size.height > contentHeight;
          contentHeight = size.height;
          reportEdges(grew);
        }}
        onScroll={handleScroll}
      >
        {(entry) => renderLogRow(entry)}
      </List>
    );
  }

  function renderFilesList() {
    let scrollY = 0;
    let viewportHeight = 0;
    let contentHeight = 0;

    let disposed = false;
    cleanup(() => { disposed = true; });

    function reportFilesEdges() {
      if (disposed || viewportHeight <= 0 || contentHeight <= 0) return;
      const maxY = Math.max(0, contentHeight - viewportHeight);
      scrollY = Math.min(scrollY, maxY);
      props.onScrollEdge?.({ atTop: scrollY <= 4, atBottom: maxY <= 2 || scrollY >= maxY - 6 });
    }

    return (
      <Scroll
        testID="logs-files-list"
        class="min-h-0 flex-1"
        onLayout={({ bounds }) => {
          viewportHeight = bounds.size.height;
          reportFilesEdges();
        }}
        onScroll={(e) => {
          scrollY = e.offset.y;
          viewportHeight ||= e.size.height;
          contentHeight ||= e.contentSize.height;
          reportFilesEdges();
        }}
      >
        <View
          class="gap-2 pb-2"
          onLayout={({ bounds }) => {
            contentHeight = bounds.size.height;
            reportFilesEdges();
          }}
        >
          <Each of={files()} key={(file) => file.id}>
            {(file) => (
              <Card class="flex-row flex-wrap items-center justify-between gap-2 py-2.5">
                <View class="min-w-0 flex-1 gap-0.5">
                  <Text class="truncate font-mono text-(length:--type-sm) font-medium text-foreground">{file().name}</Text>
                  <Text class="text-(length:--type-xs) text-muted-foreground">
                    {t(`settings-logs-source-${file().source}`)} · {formatFileSize(file().sizeBytes)}
                  </Text>
                </View>
                <View class="flex-row items-center gap-2">
                  <Button
                    testID={`logs-file-view-${file().id}`}
                    size="sm"
                    variant="secondary"
                    label={t("settings-logs-files-view")}
                    disabled={!props.settings?.readLogFile || action.pending()}
                    onPress={() => openLogFile(file())}
                  />
                  <If when={props.settings?.exportLogs !== undefined}>
                    <Button
                      size="sm"
                      variant="ghost"
                      label={t("settings-logs-export-title")}
                      disabled={action.pending()}
                      onPress={() => {
                        const command = props.settings?.exportLogs;
                        const targetId = file().id;
                        if (command) {
                          void action.run(async () => {
                            const saved = await command(null, { fileId: targetId });
                            if (typeof saved === "string" && saved.trim()) exportedPath.set(saved);
                          });
                        }
                      }}
                    />
                  </If>
                </View>
              </Card>
            )}
          </Each>
        </View>
      </Scroll>
    );
  }

  effect(() => {
    const showingFiles = activeTab() === "files" && viewingFile() === null;
    if (showingFiles ? files().length === 0 : entries().length === 0) {
      props.onScrollEdge?.({ atTop: true, atBottom: true });
    }
  });

  effect(() => {
    const state: LogsViewState = activeTab() === "files"
      ? (viewingFile() !== null ? "files-view" : "files-list")
      : (pausedSnapshot() !== null ? "live-paused" : "live");
    const setView = props.settings?.setLogsViewState;
    if (setView) untracked(() => setView(state));
  });

  effect(() => {
    const list = entries();
    const order = sortOrder();
    const latestId = list.length === 0 ? null : (order === "asc" ? list[list.length - 1]!.id : list[0]!.id);
    const changed = latestId !== lastLatestId || list.length !== lastLength;
    lastLatestId = latestId;
    lastLength = list.length;

    if (isLiveStreaming() && changed && list.length > 0 && untracked(followLatest)) {
      autoScrollLockUntil = Date.now() + 100;
      scrollToLatest(order);
      if (deferredFollowTimer !== null) clearTimeout(deferredFollowTimer);
      deferredFollowTimer = setTimeout(() => {
        deferredFollowTimer = null;
        if (followLatest() && isLiveStreaming()) {
          scrollToLatest(sortOrder());
        }
      }, 0);
    }
  });

  cleanup(() => {
    if (deferredFollowTimer !== null) {
      clearTimeout(deferredFollowTimer);
      deferredFollowTimer = null;
    }
    props.settings?.setLogsViewState?.("inactive");
  });

  function toggleSortOrder() {
    const next: LogSortOrder = sortOrder() === "asc" ? "desc" : "asc";
    localSortOrder.set(next);
    followLatest.set(true);
    void props.settings?.set?.("logSortOrder", next, null)?.catch(() => {});
  }

  function renderLogRow(entry: () => LogEntry) {
    return (
      <View class="gap-1 border-b border-border py-2">
        <View class="flex-row flex-wrap items-center gap-2">
          <Badge label={t(`settings-logs-level-${entry().level}`)} status={entry().level === "error" ? "error" : entry().level === "warn" ? "warning" : undefined} />
          <Text class="font-mono text-(length:--type-xs) text-muted-foreground">
            {formatLocalLogTimestamp(entry().timestamp, true, props.settings?.values?.()?.dateFormat ?? "auto", props.store.locale())}
          </Text>
          <Text class="text-(length:--type-xs) font-medium text-muted-foreground">
            {entry().origin && entry().origin !== "dangofbt_server"
              ? t(`settings-logs-source-${entry().origin}`)
              : entry().source}
          </Text>
        </View>
        <Text style={{ userSelect: "text" }} class="font-mono text-(length:--type-sm) text-foreground">{entry().message}</Text>
      </View>
    );
  }

  function togglePause() {
    if (pausedSnapshot() !== null) {
      pausedSnapshot.set(null);
    } else {
      pausedSnapshot.set(props.settings?.logs?.() ?? emptyLogs);
    }
  }

  function openLogFile(file: LogFileItem) {
    const read = props.settings?.readLogFile;
    if (!read) return;
    void action.run(async () => {
      const loaded = await read(file.id);
      viewingFile.set({ file, entries: loaded });
    });
  }

  return (
    <View class="min-h-0 flex-1 gap-3">
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <If when={props.settings?.logFiles !== undefined}>
          <Tabs
            size="sm"
            options={tabs()}
            value={activeTab()}
            onChange={({ value }) => {
              activeTab.set(value);
              if (value === "live") {
                viewingFile.set(null);
                followLatest.set(true);
              } else {
                pausedSnapshot.set(null);
              }
            }}
          />
        </If>
        <View class="flex-row flex-wrap items-center gap-2">
          <If when={props.settings?.openLogsDirectory !== undefined}>
            <Button
              size="sm"
              variant="secondary"
              label={t("settings-logs-open_folder")}
              disabled={action.pending()}
              onPress={() => {
                const open = props.settings?.openLogsDirectory;
                if (open) void action.run(open);
              }}
            />
          </If>
          <Button
            size="sm"
            variant="secondary"
            label={`${t("settings-logs-export-title")}…`}
            disabled={!props.settings?.exportLogs}
            busy={action.pending()}
            onPress={() => {
              const command = props.settings?.exportLogs;
              const level = minimum();
              const source = sourceFilter();
              const fileId = viewingFile()?.file.id ?? null;
              if (command) {
                void action.run(async () => {
                  const saved = await command(level, { source, fileId });
                  if (typeof saved === "string" && saved.trim()) exportedPath.set(saved);
                });
              }
            }}
          />
        </View>
      </View>

      <If when={activeTab() === "live" || viewingFile() !== null}>
        <View class="flex-row flex-wrap items-center gap-2">
          <If when={viewingFile()}>
            {(opened) => (
              <Button
                size="sm"
                variant="ghost"
                icon="arrow-left"
                label={t("settings-logs-back")}
                onPress={() => viewingFile.set(null)}
              />
            )}
          </If>
          <Select
            size="sm"
            class="min-w-[46%] flex-1 sm:flex-none sm:w-40"
            items={sources()}
            value={sourceFilter()}
            accessibilityLabel={t("settings-logs-sources")}
            onChange={({ value }) => {
              sourceFilter.set((LOG_ORIGINS.find((o) => o === value) ?? "all"));
              moduleFilter.set("all");
            }}
          />
          <If when={availableModules().length > 0}>
            <Select
              size="sm"
              class="min-w-[46%] flex-1 sm:flex-none sm:w-36"
              items={moduleItems()}
              value={activeModule()}
              accessibilityLabel={t("settings-logs-module")}
              onChange={({ value }) => moduleFilter.set(value ?? "all")}
            />
          </If>
          <Select
            size="sm"
            class="min-w-[46%] flex-1 sm:flex-none sm:w-36"
            items={levels()}
            value={minimum() ?? "all"}
            accessibilityLabel={t("settings-logs-level")}
            onChange={({ value }) => minimum.set(LOG_LEVELS.find((level) => level === value) ?? null)}
          />
          <Input
            size="sm"
            class="min-w-[46%] flex-1 sm:min-w-44"
            value={searchQuery()}
            placeholder={t("settings-logs-search")}
            accessibilityLabel={t("settings-logs-search")}
            onChange={({ value }) => searchQuery.set(value)}
          />
          <Button
            testID="logs-sort-order"
            size="sm"
            variant="secondary"
            icon={sortOrder() === "asc" ? "arrow-down" : "arrow-up"}
            label={t(sortOrder() === "asc" ? "settings-logs-order-oldest_first" : "settings-logs-order-newest_first")}
            onPress={toggleSortOrder}
          />
          <If when={activeTab() === "live"}>
            <Button
              size="sm"
              variant="secondary"
              icon={pausedSnapshot() !== null ? "play" : "pause"}
              label={t(pausedSnapshot() !== null ? "settings-logs-resume" : "settings-logs-pause")}
              onPress={togglePause}
            />
            <If when={props.settings?.clearLogs !== undefined}>
              <Button
                size="sm"
                variant="ghost"
                label={t("settings-logs-clear")}
                disabled={action.pending()}
                onPress={() => {
                  pausedSnapshot.set(null);
                  followLatest.set(true);
                  const clear = props.settings?.clearLogs;
                  if (clear) void action.run(async () => { await clear(); });
                }}
              />
            </If>
          </If>
        </View>

        <View class="flex-row items-center justify-between gap-2">
          <View class="flex-row items-center gap-2">
            <Badge
              label={viewingFile()
                ? t("settings-logs-viewing", { name: viewingFile()!.file.name })
                : t(pausedSnapshot() !== null ? "settings-logs-status-paused" : "settings-logs-status-live")}
              status={pausedSnapshot() !== null ? "warning" : "ok"}
            />
            <If when={isLiveStreaming() && !followLatest() && entries().length > 0}>
              <Button
                testID="logs-jump-latest"
                size="sm"
                variant="ghost"
                icon={sortOrder() === "asc" ? "arrow-down" : "arrow-up"}
                label={t("settings-logs-jump_latest")}
                onPress={() => {
                  followLatest.set(true);
                  scrollToLatest(sortOrder());
                }}
              />
            </If>
          </View>
          <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
            {entries().length === baseEntries().length
              ? t("settings-logs-lines", { total: entries().length })
              : t("settings-logs-lines-filtered", { shown: entries().length, total: baseEntries().length })}
          </Text>
        </View>

        <If when={entries().length > 0} else={(
          <Text class="text-(length:--type-sm) text-muted-foreground">{t(props.settings?.logs ? "settings-logs-matches_empty" : "settings-logs-unavailable")}</Text>
        )}>
          <If when={sortOrder() === "asc"} else={renderLogList("desc")}>
            {renderLogList("asc")}
          </If>
        </If>
      </If>

      <If when={activeTab() === "files" && viewingFile() === null}>
        <If when={files().length > 0} else={(
          <Text class="text-(length:--type-sm) text-muted-foreground">{t("settings-logs-files-empty")}</Text>
        )}>
          {renderFilesList()}
        </If>
      </If>

      <If when={exportedPath()}>
        {(path) => (
          <Card class="flex-row flex-wrap items-center justify-between gap-2 py-2">
            <View class="min-w-0 flex-1 gap-0.5">
              <Badge label={t("settings-logs-export-title")} status="ok" />
              <Text style={{ userSelect: "text" }} class="truncate font-mono text-(length:--type-xs) text-muted-foreground">{path()}</Text>
            </View>
          </Card>
        )}
      </If>

      <SettingsError message={action.error()} />
    </View>
  );
}

export function AdvancedSettings(props: SettingsFormProps & { router: AppRouter }) {
  const form = createSettingsForm(props);
  const t = props.store.t;
  const files = createAction();
  const json = signal<string | null>(null);
  const confirmReset = signal<"gui" | "server" | "all" | null>(null);
  return (
    <View class="gap-5 pb-6">
      <SettingsGroup>
        <SettingsField label={t("navbar-onboarding")}>
          <Button
            testID="settings-advanced-open-wizard"
            variant="secondary"
            size="sm"
            label={t("settings-sidebar-search-open")}
            accessibilityLabel={t("navbar-onboarding")}
            onPress={() => props.router.navigate("/onboarding/home")}
          />
        </SettingsField>
      </SettingsGroup>
      <SettingsGroup title={t("settings-utils-advanced-developer_group")}>
        <SettingSwitch
          form={form}
          name="developerMode"
          defaultValue={false}
          label={t("settings-general-interface-dev_mode")}
          description={t("settings-general-interface-dev_mode-description")}
        />
        <SettingSwitch
          form={form}
          name="highContrast"
          defaultValue={false}
          label={t("widget-developer_mode-high_contrast")}
          disabled={!form.value("developerMode")}
        />
        <SettingSwitch
          form={form}
          name="preciseRotation"
          defaultValue={false}
          label={t("widget-developer_mode-precise_rotation")}
          disabled={!form.value("developerMode")}
        />
        <SettingSwitch
          form={form}
          name="rawSlimeRotation"
          defaultValue={false}
          label={t("widget-developer_mode-raw_slime_rotation")}
          disabled={!form.value("developerMode")}
        />
      </SettingsGroup>
      <SettingsError message={form.error()} />
      <SettingsGroup title={t("settings-utils-advanced-folders_group")}>
        <SettingsField
          label={t("settings-utils-advanced-open_data-v1")}
          description={t("settings-utils-advanced-open_data-description-v1")}
        >
          <Button
            variant="secondary"
            size="sm"
            label={t("settings-utils-advanced-open_data-label")}
            disabled={!props.settings?.openConfigDirectory || files.pending()}
            onPress={() => {
              const open = props.settings?.openConfigDirectory;
              if (open) void files.run(open);
            }}
          />
        </SettingsField>
        <If when={props.settings?.openLogsDirectory !== undefined}>
          <SettingsField
            label={t("settings-utils-advanced-open_logs")}
            description={t("settings-utils-advanced-open_logs-description")}
          >
            <Button
              variant="secondary"
              size="sm"
              label={t("settings-utils-advanced-open_logs-label")}
              disabled={files.pending()}
              onPress={() => {
                const open = props.settings?.openLogsDirectory;
                if (open) void files.run(open);
              }}
            />
          </SettingsField>
        </If>
      </SettingsGroup>
      <SettingsGroup title={t("settings-config-title")} description={t("settings-config-description")}>
        <SettingsField
          label={t("settings-config-title")}
          below={json() !== null ? (
            <View class="rounded-lg border border-border bg-muted p-3">
              <Text class="font-mono text-(length:--type-xs) text-foreground" style={{ userSelect: "text" }}>{json()}</Text>
            </View>
          ) : undefined}
        >
          <View class="flex-row flex-wrap items-center gap-2">
            <Button
              variant="secondary"
              size="sm"
              label={t(json() === null ? "settings-config-inspect" : "settings-config-refresh")}
              disabled={!props.settings?.readRawConfig || files.pending()}
              onPress={() => {
                const read = props.settings?.readRawConfig;
                if (read) void files.run(async () => json.set(await read()));
              }}
            />
            <If when={json() !== null}>
              <Button variant="ghost" size="sm" label={t("settings-config-hide")} disabled={files.pending()} onPress={() => json.set(null)} />
            </If>
          </View>
        </SettingsField>
      </SettingsGroup>
      <OfficialConfigImportCard store={props.store} />
      <SettingsGroup
        title={t("settings-utils-advanced-danger_zone")}
        description={t("settings-utils-advanced-danger_zone-description")}
      >
        <SettingsField
          label={t("settings-utils-advanced-reset-gui")}
          description={t("settings-utils-advanced-reset-gui-description")}
        >
          <Button
            testID="danger-reset-gui"
            variant="destructive"
            size="sm"
            label={t("settings-utils-advanced-reset-gui-label")}
            disabled={!props.settings?.resetSettings || files.pending()}
            onPress={() => confirmReset.set("gui")}
          />
        </SettingsField>
        <SettingsField
          label={t("settings-utils-advanced-reset-server")}
          description={t("settings-utils-advanced-reset-server-description")}
        >
          <Button
            testID="danger-reset-server"
            variant="destructive"
            size="sm"
            label={t("settings-utils-advanced-reset-server-label")}
            disabled={!props.settings?.resetSettings || files.pending()}
            onPress={() => confirmReset.set("server")}
          />
        </SettingsField>
        <SettingsField
          label={t("settings-utils-advanced-reset-all")}
          description={t("settings-utils-advanced-reset-all-description")}
        >
          <Button
            testID="danger-reset-all"
            variant="destructive"
            size="sm"
            label={t("settings-utils-advanced-reset-all-label")}
            disabled={!props.settings?.resetSettings || files.pending()}
            onPress={() => confirmReset.set("all")}
          />
        </SettingsField>
      </SettingsGroup>
      <Dialog
        open={confirmReset() !== null}
        onOpenChange={({ open }) => {
          if (!open) confirmReset.set(null);
        }}
        accessibilityLabel={t("settings-utils-advanced-reset_warning-reset")}
        class="max-w-md"
      >
        <RichLocalizedText
          class="text-(length:--type-sm) leading-relaxed text-foreground"
          spans={props.store.tRich("settings-utils-advanced-reset_warning", { type: confirmReset() ?? "all" })}
        />
        <View class="flex-row flex-wrap justify-end gap-2 pt-2">
          <Button
            testID="danger-reset-cancel"
            variant="ghost"
            size="sm"
            label={t("settings-utils-advanced-reset_warning-cancel")}
            onPress={() => confirmReset.set(null)}
          />
          <Button
            testID="danger-reset-confirm"
            variant="destructive"
            size="sm"
            label={t("settings-utils-advanced-reset_warning-reset")}
            disabled={files.pending()}
            onPress={() => {
              const scope = confirmReset();
              const reset = props.settings?.resetSettings;
              confirmReset.set(null);
              if (scope && reset) void files.run(() => reset(scope));
            }}
          />
        </View>
      </Dialog>
      <SettingsError message={files.error()} />
    </View>
  );
}

function formatSessionDuration(ms: number): string {
  const totalSec = Math.max(0, Math.floor(ms / 1000));
  const hours = Math.floor(totalSec / 3600);
  const mins = Math.floor((totalSec % 3600) / 60);
  const secs = totalSec % 60;
  return `${pad2(hours)}:${pad2(mins)}:${pad2(secs)}`;
}

function formatEventClock(unixMs: number): string {
  if (!Number.isFinite(unixMs) || unixMs <= 0) return "--";
  const date = new Date(unixMs);
  return `${pad2(date.getHours())}:${pad2(date.getMinutes())}:${pad2(date.getSeconds())}`;
}

function trackerStatusBadge(tracker: TrackerSummary): { status: Status; labelKey: string } {
  const status = tracker.status;
  const labelKey = trackerPrimaryStatusInfo(tracker).labelKey;
  switch (status.kind) {
    case "Active":
      if (status.status === "Ok") {
        return {
          status: tracker.firmwareState?.calibration?.active ? "info" : "ok",
          labelKey,
        };
      }
      if (status.status === "Sleeping") return { status: "sleeping", labelKey };
      return { status: "timed-out", labelKey };
    case "Disconnected":
      return { status: "disconnected", labelKey };
    case "Occluded":
      return { status: "occluded", labelKey };
    case "Busy":
      return { status: "info", labelKey };
    case "Error":
      return { status: "error", labelKey };
  }
}

function reasonBadgeStatus(reason: ConnectionEventReason): Status {
  switch (reason) {
    case "reconnected":
      return "ok";
    case "frozen":
    case "error":
      return "error";
    case "timed_out":
      return "timed-out";
    case "occluded":
      return "occluded";
    case "disconnected":
      return "disconnected";
  }
}

export function ConnectionDiagnosticsSettings(props: SettingsFormProps) {
  const t = props.store.t;
  const clearAction = createAction();
  const developerMode = () => props.settings?.values?.()?.developerMode === true;
  const health = () => props.settings?.connectionHealth?.() ?? null;
  const trackers = computed(() =>
    props.store
      .trackerKeys()
      .map((key) => props.store.tracker(key))
      .filter((row): row is TrackerSummary => row !== undefined),
  );
  const healthByKey = computed(() => {
    const map = new Map<string, TrackerConnectionHealth>();
    const snap = health();
    if (!snap) return map;
    for (const item of snap.trackerHealth) {
      map.set(trackerKeyId(item.key), item);
    }
    return map;
  });
  const activeCount = computed(() =>
    trackers().filter((row) => row.status.kind === "Active" && (row.status.status === "Ok" || row.status.status === "Sleeping")).length,
  );
  const fallbackCount = computed(() => trackers().filter((row) => row.fallbackActive).length);
  const issueCount = computed(() => {
    const map = healthByKey();
    return trackers().filter((row) => {
      const h = map.get(trackerKeyId(row.key));
      if (h?.isFrozen) return true;
      return !(row.status.kind === "Active" && (row.status.status === "Ok" || row.status.status === "Sleeping"));
    }).length;
  });
  const totalDrops = computed(() => {
    const snap = health();
    if (!snap) return 0;
    return snap.trackerHealth.reduce((acc, item) => acc + item.dropCount, 0);
  });
  const eventsNewestFirst = computed(() => {
    const snap = health();
    return snap ? [...snap.events].reverse() : [];
  });

  return (
    <View testID="connection-diagnostics-page" class="gap-5 pb-6">
      <Text class="max-w-3xl text-(length:--type-sm) leading-relaxed text-muted-foreground">
        {t("settings-diagnostics-description")}
      </Text>

      <SettingsGroup title={t("settings-diagnostics-summary-title")}>
        <View class="flex-row flex-wrap gap-3 p-4">
          <View class="min-w-36 flex-1 gap-1 rounded-lg border border-border bg-muted/40 p-3">
            <Text class="text-(length:--type-xs) text-muted-foreground">{t("settings-diagnostics-uptime")}</Text>
            <Text testID="diagnostics-uptime" class="text-(length:--type-lg) font-bold tabular-nums text-foreground">
              {formatSessionDuration(health()?.sessionDurationMs ?? 0)}
            </Text>
          </View>
          <View class="min-w-36 flex-1 gap-1 rounded-lg border border-border bg-muted/40 p-3">
            <Text class="text-(length:--type-xs) text-muted-foreground">{t("settings-diagnostics-active")}</Text>
            <Text testID="diagnostics-active-count" class="text-(length:--type-lg) font-bold tabular-nums text-foreground">
              {`${activeCount()} / ${trackers().length}`}
            </Text>
          </View>
          <View class="min-w-36 flex-1 gap-1 rounded-lg border border-border bg-muted/40 p-3">
            <Text class="text-(length:--type-xs) text-muted-foreground">{t("settings-diagnostics-fallback")}</Text>
            <Text testID="diagnostics-fallback-count" class="text-(length:--type-lg) font-bold tabular-nums text-foreground">
              {String(fallbackCount())}
            </Text>
          </View>
          <View class="min-w-36 flex-1 gap-1 rounded-lg border border-border bg-muted/40 p-3">
            <Text class="text-(length:--type-xs) text-muted-foreground">{t("settings-diagnostics-drops")}</Text>
            <Text testID="diagnostics-drop-count" class="text-(length:--type-lg) font-bold tabular-nums text-foreground">
              {`${totalDrops()}${issueCount() > 0 ? ` (${issueCount()})` : ""}`}
            </Text>
          </View>
        </View>
      </SettingsGroup>

      <SettingsGroup title={t("settings-diagnostics-trackers-title")}>
        <If
          when={trackers().length > 0}
          else={(
            <Text class="px-4 py-3 text-(length:--type-sm) text-muted-foreground">
              {t(props.settings?.connectionHealth ? "settings-diagnostics-trackers-empty" : "settings-diagnostics-unavailable")}
            </Text>
          )}
        >
          <View>
            <Each of={trackers()} key={(row) => trackerKeyId(row.key)}>
              {(row, idx) => {
                const keyId = () => trackerKeyId(row().key);
                const itemHealth = () => healthByKey().get(keyId());
                const badge = () => trackerStatusBadge(row());
                const devFirmwareLine = () =>
                  developerMode() ? formatDeveloperFirmwareSummary(row().firmwareState, t, row().status) : null;
                const displayName = () => row().assignedBone
                  ? trackerBoneLabel(t, row().assignedBone)
                  : trackerName(row(), undefined, t);
                const metricsLine = () => {
                  const r = row();
                  return [
                    t("settings-diagnostics-metric-rssi", { value: r.rssiDbm != null ? `${r.rssiDbm} dBm` : "--" }),
                    t("settings-diagnostics-metric-ping", { value: r.pingMs != null ? `${r.pingMs} ms` : "--" }),
                    t("settings-diagnostics-metric-tps", { value: r.tps }),
                    t("settings-diagnostics-metric-loss", { value: r.packetLossPct != null ? `${(r.packetLossPct * 100).toFixed(1)}%` : "--" }),
                    r.tempC != null ? `${r.tempC.toFixed(1)} °C` : null,
                    r.batteryPct != null ? `${Math.round(r.batteryPct * 100)}%` : null,
                    r.driftRateDegPerMin != null
                      ? `${r.driftRateDegPerMin >= 0 ? "+" : ""}${r.driftRateDegPerMin.toFixed(2)} °/min`
                      : null,
                    t("settings-diagnostics-tracker-drops", { count: itemHealth()?.dropCount ?? 0 }),
                  ].filter(Boolean).join(" · ");
                };
                return (
                  <View testID={`diagnostics-tracker-${keyId()}`} class={`gap-1.5 px-4 py-3 ${idx() > 0 ? "border-t border-border" : ""}`}>
                    <View class="flex-row flex-wrap items-center justify-between gap-2">
                      <View class="min-w-0 flex-1 flex-row items-center gap-2">
                        <Text class="truncate text-(length:--type-sm) font-semibold text-foreground">{displayName()}</Text>
                        <If when={row().assignedBone}>
                          <Text class="truncate text-(length:--type-xs) text-muted-foreground">{trackerName(row(), undefined, t)}</Text>
                        </If>
                      </View>
                      <View class="flex-row flex-wrap items-center gap-1.5">
                        <Badge status={badge().status} label={t(badge().labelKey)} />
                        <If when={itemHealth()?.isFrozen}>
                          <Badge status="error" label={t("settings-diagnostics-frozen")} />
                        </If>
                        <If when={row().fallbackActive}>
                          <Badge status="warning" label={t("tracker-status-fallback")} />
                        </If>
                      </View>
                    </View>
                    <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">{metricsLine()}</Text>
                    <If when={devFirmwareLine()}>
                      {(line) => (
                        <Text class="font-mono text-(length:--type-xs) text-muted-foreground">{line()}</Text>
                      )}
                    </If>
                  </View>
                );
              }}
            </Each>
          </View>
        </If>
      </SettingsGroup>

      <Card class="gap-3">
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <View class="min-w-0 flex-1 gap-0.5">
            <CardTitle class="text-(length:--type-sm) font-semibold">{t("settings-diagnostics-events-title")}</CardTitle>
            <CardDescription>{t("settings-diagnostics-events-count", { count: eventsNewestFirst().length })}</CardDescription>
          </View>
          <Button
            testID="diagnostics-clear-events"
            size="sm"
            variant="secondary"
            label={t("settings-diagnostics-clear_events")}
            disabled={!props.settings?.clearConnectionEvents || eventsNewestFirst().length === 0 || clearAction.pending()}
            onPress={() => {
              const clear = props.settings?.clearConnectionEvents;
              if (clear) void clearAction.run(async () => { await clear(); });
            }}
          />
        </View>
        <If
          when={eventsNewestFirst().length > 0}
          else={(
            <Text class="text-(length:--type-sm) text-muted-foreground">
              {t(props.settings?.connectionHealth ? "settings-diagnostics-events-empty" : "settings-diagnostics-unavailable")}
            </Text>
          )}
        >
          <View class="rounded-lg border border-border">
            <Each of={eventsNewestFirst()} key={(event) => event.seq}>
              {(event, idx) => (
                <View testID={`diagnostics-event-${event().seq}`} class={`flex-row flex-wrap items-center justify-between gap-2 px-3 py-2 ${idx() > 0 ? "border-t border-border" : ""}`}>
                  <View class="min-w-0 flex-1 flex-row items-center gap-3">
                    <Text class="shrink-0 font-mono text-(length:--type-xs) tabular-nums text-muted-foreground">
                      {formatEventClock(event().unixMs)}
                    </Text>
                    <Text class="truncate text-(length:--type-sm) text-foreground">{event().trackerName}</Text>
                  </View>
                  <Badge status={reasonBadgeStatus(event().reason)} label={t(`settings-diagnostics-reason-${event().reason}`)} />
                </View>
              )}
            </Each>
          </View>
        </If>
        <SettingsError message={clearAction.error()} />
      </Card>
    </View>
  );
}
