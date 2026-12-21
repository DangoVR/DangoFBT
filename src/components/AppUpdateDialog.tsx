import { computed, Scroll, Text, View, windowSize } from "nsh";
import {
  formatByteCount,
  type ActivityBlockerKind,
  type AppUpdateController,
  type ManagedPackageFormat,
  type UpdateChannel,
} from "../desktop/updates";
import type { Translate } from "../store";
import { Badge, Button, Dialog, Icon, IconButton, MarkdownText, Progress } from "../ui";

export interface AppUpdateDialogProps {
  updates: AppUpdateController;
  t: Translate;
  /** Suppresses presenting the modal during exclusive flows such as onboarding. */
  suppressed?: boolean;
}

function managedFormatLabel(t: Translate, format: ManagedPackageFormat | null): string {
  switch (format) {
    case "flatpak": return "Flatpak";
    case "appimage": return "AppImage";
    default: return t("settings-about-updates-managed-system");
  }
}

function channelLabel(t: Translate, channel: UpdateChannel): string {
  switch (channel) {
    case "nightly": return t("settings-about-updates-channel-nightly");
    case "beta": return t("settings-about-updates-channel-beta");
    default: return t("settings-about-updates-channel-stable");
  }
}

function blockerLabel(t: Translate, kind: ActivityBlockerKind): string {
  switch (kind) {
    case "bvh": return t("settings-about-updates-blocker-bvh");
    case "motion": return t("settings-about-updates-blocker-motion");
    case "calibration": return t("settings-about-updates-blocker-calibration");
    case "firmware": return t("settings-about-updates-blocker-firmware");
    case "steamvr": return t("settings-about-updates-blocker-steamvr");
  }
}

/** Global interactive software update modal covering release notes, download progress, and restart handoff. */
export function AppUpdateDialog(props: AppUpdateDialogProps) {
  const phase = () => props.updates.phase();
  const offer = () => props.updates.offer();
  const env = () => props.updates.environment();
  const progress = () => props.updates.progress();
  const blockers = () => props.updates.blockers();

  const hasVisibleContent = computed(() => {
    const currentPhase = phase();
    return currentPhase === "checking"
      || currentPhase === "downloading"
      || currentPhase === "installing"
      || currentPhase === "failed"
      || offer() !== null;
  });

  const isOpen = computed(() => !props.suppressed && props.updates.promptOpen() && hasVisibleContent());
  const isReadyOrInstalling = computed(() => phase() === "ready-to-install" || phase() === "installing");

  const headerTitle = computed(() =>
    props.t(isReadyOrInstalling() ? "app_update-ready-title" : "app_update-title"),
  );

  const progressText = computed<string | null>(() => {
    const prog = progress();
    if (!prog) return null;
    if (prog.total !== null && prog.total > 0 && prog.percent !== null) {
      return props.t("settings-about-updates-progress_known", {
        received: formatByteCount(prog.received),
        total: formatByteCount(prog.total),
        percent: prog.percent,
      });
    }
    return props.t("settings-about-updates-progress_unknown", {
      received: formatByteCount(prog.received),
    });
  });

  const downloadTotalBytes = computed<number | null>(() => {
    const progTotal = progress()?.total ?? null;
    if (progTotal !== null && progTotal > 0) return progTotal;
    const offerSize = offer()?.size ?? null;
    return offerSize !== null && offerSize > 0 ? offerSize : null;
  });

  const manualGuidance = computed<string | null>(() => {
    const currentOffer = offer();
    if (!currentOffer || currentOffer.canAutoInstall) return null;
    const currentEnv = env();
    switch (currentEnv.distribution) {
      case "standalone-mixed":
        return props.t("settings-about-updates-manual_mixed", {
          files: currentEnv.extraUserEntries.join(", "),
          version: currentOffer.version,
        });
      case "standalone-readonly":
        return props.t("settings-about-updates-manual_readonly", { version: currentOffer.version });
      case "managed":
        return props.t("settings-about-updates-manual_managed", {
          format: managedFormatLabel(props.t, currentEnv.managedFormat),
        });
      default:
        return props.t("settings-about-updates-manual_unknown", { version: currentOffer.version });
    }
  });

  const blockerText = computed<string | null>(() => {
    const activeBlockers = blockers();
    if (activeBlockers.length === 0) return null;
    const reason = activeBlockers.map((kind) => blockerLabel(props.t, kind)).join(", ");
    return props.t("settings-about-updates-blocked", { reason });
  });

  const displayedTrackersCount = computed(() =>
    props.updates.confirmTrackersCount() ?? props.updates.connectedTrackersCount(),
  );

  const showTrackersNotice = computed(() =>
    displayedTrackersCount() > 0 && blockers().length === 0,
  );

  const showSteamVrDeferredNotice = computed(() =>
    phase() === "ready-to-install"
    && blockers().length === 0
    && props.updates.steamvrRunning()
    && props.updates.canDeferSteamVrDriver(),
  );

  const notesMaxHeight = () => Math.min(280, Math.max(140, Math.round(windowSize().height * 0.4)));

  return (
    <Dialog
      testID="app-update-dialog"
      open={isOpen()}
      closeOnEscape={phase() !== "installing"}
      closeOnBackdropPress={phase() !== "installing"}
      onOpenChange={({ open }) => {
        if (!open && phase() !== "installing") {
          props.updates.dismissPrompt();
        }
      }}
      accessibilityLabel={headerTitle()}
      class="w-[92%] max-w-lg gap-0 overflow-hidden p-0"
    >
      {/* Header */}
      <View class="flex-row items-center justify-between gap-3 border-b border-border bg-card px-5 py-3.5">
        <View class="min-w-0 flex-1 flex-row items-center gap-3">
          <View
            accessible={false}
            class={`size-8 shrink-0 items-center justify-center rounded-full ${
              phase() === "failed"
                ? "bg-destructive/15"
                : isReadyOrInstalling()
                  ? "bg-success/15"
                  : "bg-primary/15"
            }`}
          >
            <Icon
              name={
                phase() === "failed"
                  ? "alert-circle"
                  : isReadyOrInstalling()
                    ? "check"
                    : "download"
              }
              size={16}
              tone={
                phase() === "failed"
                  ? "destructive"
                  : isReadyOrInstalling()
                    ? "success"
                    : "primary"
              }
            />
          </View>
          <View class="min-w-0 flex-1 flex-row flex-wrap items-center gap-2">
            <Text
              role="header"
              style={{ numberOfLines: 1, textAlignVertical: "center" }}
              class="truncate text-(length:--type-base) font-semibold leading-tight text-popover-foreground"
            >
              {headerTitle()}
            </Text>
            <If when={offer()}>
              {(currentOffer) => (
                <Badge
                  label={channelLabel(props.t, currentOffer().channel)}
                  class="bg-primary/15"
                  textClass="text-primary font-semibold"
                />
              )}
            </If>
          </View>
        </View>
        <If when={phase() !== "installing"}>
          <IconButton
            testID="app-update-dialog-close"
            size="sm"
            icon="close"
            class="shrink-0"
            accessibilityLabel={props.t("version_update-close")}
            onPress={() => props.updates.dismissPrompt()}
          />
        </If>
      </View>

      {/* Body */}
      <View class="gap-3.5 bg-card px-5 py-4">
        <If when={phase() === "checking"}>
          <View testID="app-update-checking" class="flex-row items-center gap-2.5 py-2">
            <Icon name="loader" size={16} tone="primary" class="motion-safe:animate-spin" />
            <Text class="text-(length:--type-sm) text-foreground">
              {props.t("settings-about-updates-checking")}
            </Text>
          </View>
        </If>

        <If when={phase() === "available" && offer() ? offer() : null}>
          {(currentOffer) => (
            <View testID="app-update-available-view" class="gap-3">
              <View class="flex-row flex-wrap items-center gap-x-2.5 gap-y-1">
                <Text class="font-mono text-(length:--type-sm) font-semibold tabular-nums text-foreground">
                  {env().runningVersion
                    ? `v${env().runningVersion} → v${currentOffer().version}`
                    : props.t("app_update-target_version", { version: currentOffer().version })}
                </Text>
                <If when={currentOffer().size !== null && currentOffer().size! > 0}>
                  <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                    {props.t("app_update-download_size", { size: formatByteCount(currentOffer().size!) })}
                  </Text>
                </If>
              </View>

              <If when={manualGuidance()}>
                {(guidance) => (
                  <View
                    testID="app-update-manual-notice"
                    class="flex-row items-start gap-2 rounded-md border border-border/70 bg-muted/30 p-3"
                  >
                    <Icon name="info" size={15} tone="muted-foreground" class="mt-0.5 shrink-0" />
                    <Text class="min-w-0 flex-1 text-(length:--type-xs) leading-relaxed text-muted-foreground">
                      {guidance()}
                    </Text>
                  </View>
                )}
              </If>

              <If when={props.updates.error()}>
                {(reason) => (
                  <View
                    testID="app-update-open-error"
                    class="flex-row items-start gap-2 rounded-md border border-destructive/40 bg-destructive/10 p-3"
                  >
                    <Icon name="alert-circle" size={15} tone="destructive" class="mt-0.5 shrink-0" />
                    <Text
                      accessibilityLiveRegion="polite"
                      class="min-w-0 flex-1 text-(length:--type-xs) leading-relaxed text-destructive"
                    >
                      {props.t("settings-about-updates-status-failed", { reason: reason() })}
                    </Text>
                  </View>
                )}
              </If>

              <View testID="app-update-notes" class="gap-1.5 rounded-md border border-border/70 bg-muted/25 p-3">
                <Text class="text-(length:--type-xs) font-semibold text-foreground">
                  {props.t("settings-about-updates-notes_title")}
                </Text>
                <Scroll
                  class="rounded border border-border/60 bg-background/80"
                  style={{ maxHeight: notesMaxHeight() }}
                  contentClass="p-3"
                >
                  <If
                    when={currentOffer().notes}
                    else={(
                      <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
                        {props.t("settings-about-updates-notes_empty")}
                      </Text>
                    )}
                  >
                    {(notes) => <MarkdownText content={notes()} />}
                  </If>
                </Scroll>
              </View>

              <View class="flex-row flex-wrap items-center justify-end gap-2 pt-1">
                <Button
                  testID="app-update-later"
                  variant="ghost"
                  size="sm"
                  label={props.t("app_update-later")}
                  onPress={() => props.updates.dismissPrompt()}
                />
                <If when={currentOffer().canAutoInstall}>
                  <Button
                    testID="app-update-download"
                    variant="primary"
                    size="sm"
                    icon="download"
                    label={props.t("settings-about-updates-download")}
                    onPress={() => { void props.updates.downloadUpdate(); }}
                  />
                </If>
                <If when={!currentOffer().canAutoInstall && currentOffer().url !== null}>
                  <Button
                    testID="app-update-open-download"
                    variant="primary"
                    size="sm"
                    icon="external-link"
                    label={props.t("settings-about-updates-open_download")}
                    onPress={() => { void props.updates.openDownloadPage(); }}
                  />
                </If>
              </View>
            </View>
          )}
        </If>

        <If when={phase() === "downloading"}>
          <View testID="app-update-downloading-view" class="gap-3">
            <View class="gap-1">
              <Text class="text-(length:--type-sm) font-semibold text-foreground">
                {props.t("app_update-downloading-heading")}
              </Text>
              <View class="flex-row flex-wrap items-center gap-x-3 gap-y-0.5">
                <If when={offer()}>
                  {(currentOffer) => (
                    <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                      {props.t("app_update-target_version", { version: currentOffer().version })}
                    </Text>
                  )}
                </If>
                <If when={downloadTotalBytes() !== null}>
                  <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                    {props.t("app_update-download_size", { size: formatByteCount(downloadTotalBytes()!) })}
                  </Text>
                </If>
              </View>
            </View>

            <View class="gap-1.5">
              <Progress
                testID="app-update-progress"
                value={progress()?.percent ?? undefined}
                indeterminate={progress()?.percent === null || progress()?.percent === undefined}
                accessibilityLabel={progressText() ?? props.t("app_update-downloading-heading")}
              />
              <If when={progressText()}>
                {(label) => (
                  <Text
                    testID="app-update-progress-text"
                    class="font-mono text-(length:--type-xs) tabular-nums text-muted-foreground"
                  >
                    {label()}
                  </Text>
                )}
              </If>
            </View>

            <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
              {props.t("app_update-downloading-continue_running")}
            </Text>

            <View class="flex-row flex-wrap items-center justify-end gap-2 pt-1">
              <Button
                testID="app-update-background"
                variant="ghost"
                size="sm"
                label={props.t("app_update-download_background")}
                onPress={() => props.updates.dismissPrompt()}
              />
              <Button
                testID="app-update-cancel"
                variant="secondary"
                size="sm"
                label={props.t("settings-about-updates-cancel")}
                onPress={() => props.updates.cancelDownload()}
              />
            </View>
          </View>
        </If>

        <If when={isReadyOrInstalling()}>
          <View testID="app-update-ready-view" class="gap-3">
            <View class="gap-1">
              <Text class="text-(length:--type-sm) font-semibold text-foreground">
                {phase() === "installing"
                  ? props.t("settings-about-updates-status-installing", { version: offer()?.version ?? "" })
                  : props.t("app_update-ready-question")}
              </Text>
              <If when={offer()}>
                {(currentOffer) => (
                  <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                    {props.t("app_update-target_version", { version: currentOffer().version })}
                  </Text>
                )}
              </If>
            </View>

            <If when={phase() === "ready-to-install"}>
              <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
                {props.t("app_update-ready-later_hint")}
              </Text>
            </If>

            <If when={blockerText()}>
              {(message) => (
                <View
                  testID="app-update-blocker-banner"
                  class="flex-row items-start gap-2 rounded-md border border-warning/40 bg-warning/10 p-3"
                >
                  <Icon name="alert-triangle" size={16} tone="warning" class="mt-0.5 shrink-0" />
                  <Text
                    accessibilityLiveRegion="polite"
                    class="min-w-0 flex-1 text-(length:--type-xs) leading-relaxed text-warning-text"
                  >
                    {message()}
                  </Text>
                </View>
              )}
            </If>

            <If when={showSteamVrDeferredNotice()}>
              <View
                testID="app-update-steamvr-deferred"
                class="flex-row items-start gap-2 rounded-md border border-border/70 bg-muted/30 p-3"
              >
                <Icon name="info" size={15} tone="primary" class="mt-0.5 shrink-0" />
                <Text
                  accessibilityLiveRegion="polite"
                  class="min-w-0 flex-1 text-(length:--type-xs) leading-relaxed text-foreground"
                >
                  {props.t("app_update-steamvr_deferred_notice")}
                </Text>
              </View>
            </If>

            <If when={showTrackersNotice()}>
              <View
                testID="app-update-trackers-notice"
                class="flex-row items-start gap-2 rounded-md border border-warning/40 bg-warning/10 p-3"
              >
                <Icon name="alert-triangle" size={15} tone="warning" class="mt-0.5 shrink-0" />
                <Text
                  accessibilityLiveRegion="polite"
                  class="min-w-0 flex-1 text-(length:--type-xs) leading-relaxed text-warning-text"
                >
                  {props.t("settings-about-updates-confirm_trackers-body", {
                    count: displayedTrackersCount(),
                  })}
                </Text>
              </View>
            </If>

            <View class="flex-row flex-wrap items-center justify-end gap-2 pt-1">
              <Button
                testID="app-update-not-now"
                variant="ghost"
                size="sm"
                disabled={phase() === "installing"}
                label={props.t("app_update-ready-not_now")}
                onPress={() => props.updates.dismissPrompt()}
              />
              <Button
                testID="app-update-restart-now"
                variant="primary"
                size="sm"
                icon="reset"
                busy={phase() === "installing"}
                disabled={phase() === "installing"}
                label={props.t("app_update-ready-restart_now")}
                onPress={() => {
                  void props.updates.requestInstallAndRestart({
                    confirmedConnectedTrackers: showTrackersNotice(),
                  });
                }}
              />
            </View>
          </View>
        </If>

        <If when={phase() === "failed"}>
          <View testID="app-update-failed-view" class="gap-3">
            <View
              testID="app-update-failed-banner"
              class="flex-row items-start gap-2 rounded-md border border-destructive/40 bg-destructive/10 p-3"
            >
              <Icon name="alert-circle" size={16} tone="destructive" class="mt-0.5 shrink-0" />
              <Text
                accessibilityLiveRegion="polite"
                class="min-w-0 flex-1 text-(length:--type-xs) leading-relaxed text-destructive"
              >
                {props.t("settings-about-updates-status-failed", { reason: props.updates.error() ?? "" })}
              </Text>
            </View>

            <View class="flex-row flex-wrap items-center justify-end gap-2 pt-1">
              <Button
                testID="app-update-failed-close"
                variant="ghost"
                size="sm"
                label={props.t("version_update-close")}
                onPress={() => props.updates.dismissPrompt()}
              />
              <Button
                testID="app-update-retry"
                variant="primary"
                size="sm"
                label={props.t("settings-about-updates-retry")}
                onPress={() => { void props.updates.retry(); }}
              />
            </View>
          </View>
        </If>
      </View>
    </Dialog>
  );
}
