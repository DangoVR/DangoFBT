import { Clipboard, signal, Text, View } from "nsh";
import type { AppUpdateController, ManagedPackageFormat, StagedPackage, UpdateChannel, UpdateOffer } from "../desktop/updates";
import { displayVersion } from "../brand";
import type { Translate } from "../store";
import { Button, Icon } from "../ui";

export function managedFormatLabel(t: Translate, format: ManagedPackageFormat | null): string {
  switch (format) {
    case "flatpak": return "Flatpak";
    case "appimage": return "AppImage";
    default: return t("settings-about-updates-managed-system");
  }
}

export function channelLabel(t: Translate, channel: UpdateChannel): string {
  switch (channel) {
    case "nightly": return t("settings-about-updates-channel-nightly");
    case "beta": return t("settings-about-updates-channel-beta");
    case "stable": return t("settings-about-updates-channel-stable");
  }
}

export function offerVersion(offer: UpdateOffer | null): string {
  return offer ? displayVersion(offer.version, offer.commitSha) : "";
}

export function releaseStatus(t: Translate, updates: AppUpdateController, current: string): string | null {
  const offer = updates.offer();
  const channel = channelLabel(t, offer?.channel ?? updates.checkedChannel() ?? updates.channel());
  if (updates.phase() === "unpublished") return t("settings-about-updates-status-unpublished", { channel });
  if (updates.phase() === "up-to-date") return t("settings-about-updates-status-up_to_date", { channel });
  if (!offer) return null;
  const version = offerVersion(offer);
  switch (updates.phase()) {
    case "older":
      return t("settings-about-updates-status-older", { channel, version, current });
    case "no-platform-asset":
      return t("settings-about-updates-status-no_platform", { channel, version });
    case "available":
      if (offer.isSwitch) return offer.canAutoInstall
        ? t("settings-about-updates-switch", { version })
        : t("settings-about-updates-status-older", { channel, version, current });
      return t("settings-about-updates-status-available", { channel, version });
    default: return null;
  }
}

export function hiddenStagedPackage(updates: AppUpdateController): StagedPackage | null {
  const staged = updates.stagedPackage();
  if (!staged) return null;
  const currentPhase = updates.phase();
  const currentOffer = updates.offer();
  if (
    currentOffer !== null
    && currentOffer.route === "package"
    && (currentPhase === "ready-to-install" || currentPhase === "installing")
    && currentOffer.version === staged.version
    && currentOffer.build === staged.build
    && currentOffer.channel === staged.channel
  ) {
    return null;
  }
  return staged;
}

export function StagedPackageNotice(props: { t: Translate; staged: StagedPackage }) {
  return (
    <View
      testID="about-updates-staged-package-notice"
      class="flex-row items-start gap-2 rounded-md border border-warning/40 bg-warning/10 p-3"
    >
      <Icon name="alert-triangle" size={15} tone="warning" class="mt-0.5 shrink-0" />
      <Text
        accessibilityLiveRegion="polite"
        class="min-w-0 flex-1 text-(length:--type-xs) leading-relaxed text-warning-text"
      >
        {props.t("settings-about-updates-staged_package_notice", {
          version: props.staged.version,
          channel: channelLabel(props.t, props.staged.channel),
        })}
      </Text>
    </View>
  );
}

export function SwitchNotice(props: { t: Translate; offer: UpdateOffer }) {
  return (
    <View testID="update-switch-notice" class="gap-1">
      <If when={props.offer.canAutoInstall && props.offer.route !== "package"}>
        <Text class="text-(length:--type-sm) leading-relaxed text-foreground">
          {props.t("settings-about-updates-switch_backup")}
        </Text>
      </If>
      <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
        {props.t("settings-about-updates-switch_hint", { channel: channelLabel(props.t, props.offer.channel) })}
      </Text>
    </View>
  );
}

export function manualUpdateGuidance(t: Translate, updates: AppUpdateController): string | null {
  const offer = updates.offer();
  if (!offer || offer.canAutoInstall) return null;
  const env = updates.environment();
  if (env.distribution === "managed") {
    return t("settings-about-updates-manual_managed", { format: managedFormatLabel(t, env.managedFormat) });
  }
  const switching = offer.isSwitch || updates.phase() === "older";
  if (switching && updates.isAndroid) return t("settings-about-updates-android_older");
  if (!offer.url) return null;
  const version = offerVersion(offer);
  switch (env.distribution) {
    case "standalone-mixed":
      return t("settings-about-updates-manual_mixed", { files: env.extraUserEntries.join(", "), version });
    case "standalone-readonly":
      return t("settings-about-updates-manual_readonly", { version });
    case "standalone":
      return switching ? t("settings-about-updates-portable_older") : null;
    case "unknown":
      return t("settings-about-updates-manual_unknown", { version });
    default: return null;
  }
}

export function LinkFailure(props: { t: Translate; url: string; testID: string }) {
  const copied = signal<string | null>(null);
  const failed = signal(false);
  async function copy() {
    const url = props.url;
    try {
      await Clipboard.writeText(url);
      copied.set(url);
      failed.set(false);
    } catch {
      copied.set(null);
      failed.set(true);
    }
  }
  return (
    <View testID={props.testID} class="gap-1.5">
      <Text accessibilityLiveRegion="polite" class="text-(length:--type-sm) text-destructive">
        {props.t(failed() ? "devices-dev-hid-copy-error" : "settings-about-link_failed")}
      </Text>
      <View selectable>
        <Text class="text-(length:--type-sm) text-foreground">{props.url}</Text>
      </View>
      <Button
        testID={`${props.testID}-copy`}
        class="max-w-full self-start pointer-coarse:min-h-12"
        size="sm"
        label={props.t(copied() === props.url ? "settings-about-licenses-copied" : "settings-about-licenses-copy")}
        onPress={copy}
      />
    </View>
  );
}

export function ManualUpdateActions(props: {
  updates: AppUpdateController;
  t: Translate;
  offer: UpdateOffer;
  dialog?: boolean;
  onWait: () => void;
}) {
  const prefix = props.dialog ? "app-update" : "about-updates";
  const switching = () => props.offer.isSwitch || props.updates.phase() === "older";
  const failedOffer = signal<UpdateOffer | null>(null);
  async function open() {
    const offer = props.offer;
    failedOffer.set(null);
    if (!await props.updates.openDownloadPage()) failedOffer.set(offer);
  }
  return (
    <View class="gap-2 pt-1">
      <If when={failedOffer() === props.offer && props.updates.error()}>
        <LinkFailure t={props.t} testID={`${prefix}-open-error`} url={props.offer.releasePage} />
      </If>
      <View class="flex-row flex-wrap items-center justify-end gap-2">
        <If when={props.dialog && !switching()}>
          <Button
            testID="app-update-later"
            variant="ghost" size="sm" class="max-w-full pointer-coarse:min-h-12"
            label={props.t("app_update-later")}
            onPress={props.onWait}
          />
        </If>
        <Button
          testID={props.dialog ? "app-update-open-download" : "about-updates-primary-action"}
          variant={switching() ? "secondary" : "primary"}
          role="link" size="sm" icon="external-link" class="max-w-full pointer-coarse:min-h-12"
          label={props.t("settings-about-updates-open_download")}
          onPress={open}
        />
        <If when={switching()}>
          <Button
            testID={`${prefix}-wait`}
            variant="primary" size="sm" class="max-w-full pointer-coarse:min-h-12"
            label={props.t(props.offer.isSwitch ? "settings-about-updates-keep" : "settings-about-updates-wait")}
            onPress={props.onWait}
          />
        </If>
      </View>
    </View>
  );
}
