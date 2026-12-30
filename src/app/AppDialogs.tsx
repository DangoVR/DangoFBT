import { Clipboard, cleanup, platform, signal, Text, View } from "nsh";
import { AppUpdateDialog } from "../components";
import { CloseConfirmDialog } from "../desktop";
import { DriverUpdateDialog } from "../desktop/DriverUpdateDialog";
import { supportsSteamVrOutputs } from "../lib/platformCapabilities";
import { BodyCheckDialog, StepMountingProgressModal } from "../pages/calibration";
import type { EngineStore } from "../store";
import { Button } from "../ui";
import type { AppRuntime } from "./AppControllers";

const UDEV_INSTALL_COMMAND =
  `echo 'KERNEL=="hidraw*", ATTRS{idVendor}=="1209", ATTRS{idProduct}=="769[0-3]", MODE="0666"' | sudo tee /etc/udev/rules.d/99-dangofbt.rules && sudo udevadm control --reload-rules && sudo udevadm trigger`;

export interface LinuxUdevBannerProps {
  store: EngineStore;
}

export function LinuxUdevBanner(props: LinuxUdevBannerProps) {
  const udevBannerDismissed = signal(false);
  const udevDetailsExpanded = signal(false);
  const udevCommandCopied = signal(false);
  let udevCopyTimer: ReturnType<typeof setTimeout> | null = null;
  cleanup(() => {
    if (udevCopyTimer !== null) clearTimeout(udevCopyTimer);
  });

  async function copyUdevInstallCommand() {
    await Clipboard.writeText(UDEV_INSTALL_COMMAND);
    udevCommandCopied.set(true);
    if (udevCopyTimer !== null) clearTimeout(udevCopyTimer);
    udevCopyTimer = setTimeout(() => {
      udevCommandCopied.set(false);
      udevCopyTimer = null;
    }, 1500);
  }

  return (
    <If when={platform.os === "linux" && props.store.linuxUdevRulesMissing?.() === true && !udevBannerDismissed()}>
      <View testID="linux-udev-banner" class="gap-2 border-t border-warning/40 bg-warning/10 px-3 py-2">
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <View class="min-w-0 flex-1 gap-0.5">
            <Text class="text-(length:--type-xs) font-semibold text-warning-text">{props.store.t("linux_udev-banner-title")}</Text>
            <Text class="text-(length:--type-xs) text-muted-foreground">{props.store.t("linux_udev-banner-description")}</Text>
          </View>
          <View class="flex-row items-center gap-1.5">
            <Button
              testID="linux-udev-banner-details"
              variant="secondary"
              size="sm"
              label={props.store.t(udevDetailsExpanded() ? "linux_udev-banner-hide_steps" : "linux_udev-banner-show_steps")}
              onPress={() => udevDetailsExpanded.set(!udevDetailsExpanded())}
            />
            <Button
              testID="linux-udev-banner-dismiss"
              variant="ghost"
              size="sm"
              label={props.store.t("linux_udev-banner-dismiss")}
              onPress={() => udevBannerDismissed.set(true)}
            />
          </View>
        </View>
        <If when={udevDetailsExpanded()}>
          <View testID="linux-udev-banner-command" class="gap-2 rounded bg-background/85 px-2.5 py-2">
            <View selectable>
              <Text class="font-mono text-(length:--type-xs) text-foreground">
                {UDEV_INSTALL_COMMAND}
              </Text>
            </View>
            <View class="flex-row justify-end">
              <Button
                testID="linux-udev-banner-copy"
                variant="secondary"
                size="sm"
                label={props.store.t(udevCommandCopied() ? "settings-about-licenses-copied" : "settings-about-licenses-copy")}
                onPress={() => { void copyUdevInstallCommand(); }}
              />
            </View>
          </View>
        </If>
      </View>
    </If>
  );
}

export interface AppDialogsProps {
  runtime: AppRuntime;
}

export function AppDialogs(props: AppDialogsProps) {
  return (
    <>
      <StepMountingProgressModal
        t={props.runtime.store.t}
        locale={props.runtime.store.locale()}
        state={props.runtime.proportions?.stepMounting() ?? null}
        suppressed={props.runtime.currentRoute() === "/onboarding/mounting/step"}
        onCancel={props.runtime.proportions?.onCancelStepMounting}
        onStepSwap={props.runtime.activeBridge.dispatchCommand}
        openLogsDirectory={props.runtime.settings?.openLogsDirectory}
        onRetry={async () => {
          await props.runtime.store.requestReset({ kind: "MountingStep" });
          props.runtime.proportions?.refresh();
        }}
      />
      <If when={props.runtime.sharedBodyCheck && props.runtime.sharedBodyCheck.available() && !props.runtime.sharedBodyCheck.hasDockedHost() ? props.runtime.sharedBodyCheck : null}>
        {(ctrl) => <BodyCheckDialog controller={ctrl()} onBeforeLayoutChange={props.runtime.animateBodyCheck} />}
      </If>
      <If when={props.runtime.nativeHandle !== null && supportsSteamVrOutputs(props.runtime.capabilities) && !props.runtime.startupError()}>
        <DriverUpdateDialog
          t={props.runtime.store.t}
          check={() => props.runtime.nativeHandle!.session.steamvrDriverAction("startup")}
          ignore={() => props.runtime.nativeHandle!.session.steamvrDriverAction("ignore")}
          steamvrExitSeq={props.runtime.store.steamvrExitSeq}
          onRegisterExitReconcile={props.runtime.registerDeferredDriverReconcile}
        />
      </If>
      <If when={props.runtime.updates !== undefined}>
        <AppUpdateDialog
          updates={props.runtime.updates!}
          buildInfo={props.runtime.buildInfo}
          t={props.runtime.store.t}
          suppressed={props.runtime.isWizardOnboarding() || !props.runtime.windowVisible()}
        />
      </If>
      <If when={props.runtime.desktop !== null}>
        <CloseConfirmDialog
          t={props.runtime.store.t}
          prompt={() => props.runtime.desktop?.closePrompt() ?? null}
          remember={() => props.runtime.desktop?.closePromptRemember() ?? false}
          onRememberChange={(remember) => props.runtime.desktop?.setClosePromptRemember(remember)}
          disableWarning={() => props.runtime.desktop?.closePromptDisableWarning() ?? false}
          onDisableWarningChange={(disable) => props.runtime.desktop?.setClosePromptDisableWarning(disable)}
          onResolve={(action) => props.runtime.desktop?.resolveClosePrompt(action)}
        />
      </If>
    </>
  );
}
