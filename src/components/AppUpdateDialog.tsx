import { computed, Scroll, Text, View, windowSize } from "nsh";
import {
  activityBlockerLabel,
  formatByteCount,
  type AppUpdateController,
} from "../desktop/updates";
import { displayVersion } from "../brand";
import {
  channelLabel,
  hiddenStagedPackage,
  ManualUpdateActions,
  manualUpdateGuidance,
  offerVersion,
  releaseStatus,
  StagedPackageNotice,
  SwitchNotice,
} from "./AppUpdateActions";
import type { Translate } from "../store";
import { Badge, Button, Dialog, Icon, IconButton, MarkdownText, Progress } from "../ui";

export interface AppUpdateDialogProps {
  updates: AppUpdateController;
  buildInfo?: { version: string; gitSha: string };
  t: Translate;
  /** Suppresses presenting the modal during exclusive flows such as onboarding. */
  suppressed?: boolean;
}

export function AppUpdateDialog(props: AppUpdateDialogProps) {
  const phase = () => props.updates.phase();
  const offer = () => props.updates.offer();
  const env = () => props.updates.environment();
  const progress = () => props.updates.progress();
  const blockers = () => props.updates.blockers();

  const hiddenStaged = computed(() => hiddenStagedPackage(props.updates));

  const hasVisibleContent = computed(() => {
    const currentPhase = phase();
    return currentPhase === "checking"
      || currentPhase === "unpublished"
      || currentPhase === "up-to-date"
      || currentPhase === "downloading"
      || currentPhase === "installing"
      || currentPhase === "failed"
      || offer() !== null
      || hiddenStaged() !== null;
  });

  const isOpen = computed(() => !props.suppressed && props.updates.promptOpen() && hasVisibleContent());
  const isReadyOrInstalling = computed(() => phase() === "ready-to-install" || phase() === "installing");
  const isPackageDeferred = computed(() => phase() === "ready-to-install" && props.updates.packageRestartDeferred());

  const running = computed(() => displayVersion(
    env().runningVersion || props.buildInfo?.version || "",
    props.updates.runningPackage() ? undefined : props.buildInfo?.gitSha,
  ));
  const target = computed(() => offerVersion(offer()));
  const headerTitle = computed(() => offer()?.isSwitch
    ? props.t("settings-about-updates-switch", { version: target() })
    : props.t(isReadyOrInstalling() ? "app_update-ready-title" : "app_update-title"));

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

  const status = computed(() => releaseStatus(props.t, props.updates, running()));
  const manualGuidance = computed(() => manualUpdateGuidance(props.t, props.updates));

  const blockerText = computed<string | null>(() => {
    const activeBlockers = blockers();
    if (activeBlockers.length === 0) return null;
    const reason = activeBlockers.map((kind) => activityBlockerLabel(props.t, kind)).join(", ");
    return props.t("settings-about-updates-blocked", { reason });
  });

  const displayedTrackersCount = computed(() =>
    props.updates.confirmTrackersCount() ?? props.updates.connectedTrackersCount(),
  );

  const showTrackersNotice = computed(() =>
    displayedTrackersCount() > 0 && blockers().length === 0 && !isPackageDeferred(),
  );

  const showSteamVrDeferredNotice = computed(() =>
    phase() === "ready-to-install"
    && blockers().length === 0
    && props.updates.steamvrRunning()
    && props.updates.canDeferSteamVrDriver(),
  );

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
      accessibilityDescription={offer()?.isSwitch ? props.t("settings-about-updates-running", { version: running() }) : undefined}
      class="w-[92%] max-w-2xl gap-0 overflow-hidden p-0"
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
                    : offer()?.canAutoInstall ? "download" : "info"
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
              class="max-w-full text-(length:--type-base) font-semibold leading-tight text-popover-foreground"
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
            <If when={offer()?.route === "package"}>
              <Badge
                testID="app-update-fast-ota-badge"
                label={props.t("settings-about-updates-fast_ota_badge")}
                class="bg-success/15"
                textClass="text-success font-semibold"
              />
            </If>
          </View>
        </View>
        <If when={phase() !== "installing"}>
          <IconButton
            testID="app-update-dialog-close"
            size="sm"
            icon="close"
            class="shrink-0 pointer-coarse:min-h-12 pointer-coarse:min-w-12"
            accessibilityLabel={props.t("version_update-close")}
            onPress={() => props.updates.dismissPrompt()}
          />
        </If>
      </View>

      {/* Body */}
      <Scroll
        class="min-h-0 shrink bg-card"
        style={{ maxHeight: Math.max(120, windowSize().height - 136) }}
        contentClass="gap-3.5 px-5 py-4"
      >
        <If when={hiddenStaged()}>
          {(staged) => <StagedPackageNotice t={props.t} staged={staged()} />}
        </If>

        <If when={phase() === "checking"}>
          <View testID="app-update-checking" class="flex-row items-center gap-2.5 py-2">
            <Icon name="loader" size={16} tone="primary" class="motion-safe:animate-spin" />
            <Text class="text-(length:--type-sm) text-foreground">
              {props.t("settings-about-updates-checking")}
            </Text>
          </View>
        </If>

        <If when={phase() === "unpublished" || phase() === "up-to-date"}>
          <Text accessibilityLiveRegion="polite" class="text-(length:--type-sm) text-foreground">{status()}</Text>
        </If>
        <If when={status() ? offer() : null}>
          {(currentOffer) => (
            <View testID="app-update-available-view" class="gap-3">
              <View class="flex-row flex-wrap items-center gap-x-2.5 gap-y-1">
                <If when={currentOffer().canAutoInstall} else={(
                  <View class="max-w-full gap-1">
                    <If when={phase() !== "older" && !(currentOffer().isSwitch && phase() === "available")}>
                      <Text class="text-(length:--type-xs) text-muted-foreground">
                        {props.t("settings-about-updates-running", { version: running() })}
                      </Text>
                    </If>
                    <Text testID="app-update-status" class="text-(length:--type-sm) font-medium text-foreground">
                      {status()}
                    </Text>
                  </View>
                )}>
                  <Text class="max-w-full font-mono text-(length:--type-sm) font-semibold tabular-nums text-foreground">
                    {running()
                      ? `${running()} → ${target()}`
                      : props.t("app_update-target_version", { version: target() })}
                  </Text>
                </If>
                <If when={currentOffer().canAutoInstall && currentOffer().size !== null && currentOffer().size! > 0}>
                  <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                    {props.t("app_update-download_size", { size: formatByteCount(currentOffer().size!) })}
                  </Text>
                </If>
              </View>

              <If when={currentOffer().route === "package"}>
                <View
                  testID="app-update-fast-ota-notice"
                  class="flex-row items-start gap-2 rounded-md border border-border/70 bg-muted/30 p-3"
                >
                  <Icon name="zap" size={15} tone="primary" class="mt-0.5 shrink-0" />
                  <Text class="min-w-0 flex-1 text-(length:--type-xs) leading-relaxed text-muted-foreground">
                    {props.t("settings-about-updates-fast_ota_notice")}
                  </Text>
                </View>
              </If>
              <If when={currentOffer().isSwitch}>
                <SwitchNotice t={props.t} offer={currentOffer()} />
              </If>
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

              <View testID="app-update-notes" class="gap-1.5 rounded-md border border-border/70 bg-muted/25 p-3">
                <Text class="text-(length:--type-xs) font-semibold text-foreground">
                  {props.t("settings-about-updates-notes_title")}
                </Text>
                <View class="rounded border border-border/60 bg-background/80 p-3">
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
                </View>
              </View>

              <If when={currentOffer().canAutoInstall} else={(
                <ManualUpdateActions
                  dialog
                  t={props.t}
                  updates={props.updates}
                  offer={currentOffer()}
                  onWait={() => props.updates.dismissPrompt()}
                />
              )}>
                <View class="flex-row flex-wrap items-center justify-end gap-2 pt-1">
                  <Button
                    testID="app-update-later"
                    variant="ghost"
                    size="sm"
                    class="max-w-full pointer-coarse:min-h-12"
                    label={props.t(currentOffer().isSwitch ? "settings-about-updates-keep" : "app_update-later")}
                    onPress={() => props.updates.dismissPrompt()}
                  />
                  <Button
                    testID="app-update-download"
                    variant="primary"
                    size="sm"
                    icon="download"
                    class="max-w-full pointer-coarse:min-h-12"
                    label={props.t(currentOffer().isSwitch ? "settings-about-updates-switch_download" : "settings-about-updates-download")}
                    onPress={() => { void props.updates.downloadUpdate(); }}
                  />
                </View>
              </If>
            </View>
          )}
        </If>

        <If when={phase() === "downloading"}>
          <View testID="app-update-downloading-view" class="gap-3">
            <View class="gap-1">
              <Text class="text-(length:--type-sm) font-semibold text-foreground">
                {offer()?.isSwitch
                  ? props.t("settings-about-updates-status-downloading", { version: target() })
                  : props.t("app_update-downloading-heading")}
              </Text>
              <View class="flex-row flex-wrap items-center gap-x-3 gap-y-0.5">
                <If when={offer() && !offer()?.isSwitch}>
                  <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                    {props.t("app_update-target_version", { version: target() })}
                  </Text>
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
              <If when={offer()?.route !== "package"}>
                <Button
                  testID="app-update-cancel"
                  variant="secondary"
                  size="sm"
                  label={props.t("settings-about-updates-cancel")}
                  onPress={() => props.updates.cancelDownload()}
                />
              </If>
            </View>
          </View>
        </If>

        <If when={isReadyOrInstalling()}>
          <View testID="app-update-ready-view" class="gap-3">
            <View class="gap-1">
              <Text class="text-(length:--type-sm) font-semibold text-foreground">
                {phase() === "installing"
                  ? props.t("settings-about-updates-status-installing", { version: target() })
                  : isPackageDeferred()
                    ? props.t("settings-about-updates-package_next_launch")
                    : offer()?.isSwitch
                      ? props.t("settings-about-updates-confirm_trackers-title", { version: target() })
                      : props.t("app_update-ready-question")}
              </Text>
              <If when={offer()}>
                <Text class="text-(length:--type-xs) tabular-nums text-muted-foreground">
                  {offer()?.isSwitch
                    ? props.t("settings-about-updates-running", { version: running() })
                    : props.t("app_update-target_version", { version: target() })}
                </Text>
              </If>
            </View>

            <If when={phase() === "ready-to-install" && !isPackageDeferred()}>
              <If when={offer()?.route === "package"} else={(
                <If when={offer()?.isSwitch ? offer() : null} else={(
                  <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
                    {props.t("app_update-ready-later_hint")}
                  </Text>
                )}>
                  {(currentOffer) => <SwitchNotice t={props.t} offer={currentOffer()} />}
                </If>
              )}>
                <Text
                  testID="app-update-package-ready-notice"
                  class="text-(length:--type-xs) leading-relaxed text-muted-foreground"
                >
                  {props.t("settings-about-updates-package_ready_notice")}
                </Text>
              </If>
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
              <If
                when={isPackageDeferred()}
                else={(
                  <>
                    <Button
                      testID="app-update-not-now"
                      variant="ghost"
                      size="sm"
                      disabled={phase() === "installing"}
                      class="max-w-full pointer-coarse:min-h-12"
                      label={props.t(
                        offer()?.route === "package"
                          ? "app_update-restart_later"
                          : offer()?.isSwitch
                            ? "settings-about-updates-keep"
                            : "app_update-ready-not_now",
                      )}
                      onPress={() => props.updates.dismissPrompt()}
                    />
                    <Button
                      testID="app-update-restart-now"
                      variant="primary"
                      size="sm"
                      icon="reset"
                      busy={phase() === "installing"}
                      disabled={phase() === "installing"}
                      class="max-w-full pointer-coarse:min-h-12"
                      label={props.t(offer()?.isSwitch ? "settings-about-updates-switch_install" : "app_update-ready-restart_now")}
                      onPress={() => {
                        void props.updates.requestInstallAndRestart({
                          confirmedConnectedTrackers: showTrackersNotice(),
                        });
                      }}
                    />
                  </>
                )}
              >
                <Button
                  testID="app-update-deferred-close"
                  variant="primary"
                  size="sm"
                  class="max-w-full pointer-coarse:min-h-12"
                  label={props.t("version_update-close")}
                  onPress={() => props.updates.dismissPrompt()}
                />
              </If>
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
      </Scroll>
    </Dialog>
  );
}
