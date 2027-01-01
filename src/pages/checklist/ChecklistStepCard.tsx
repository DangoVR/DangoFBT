import { LayoutAnimation, openUrl, reduceMotion, signal, Text, View } from "nsh";
import { createResetCountdown, MOUNTING_COUNTDOWN_MS } from "../../lib/resetCountdown";
import type { AppRouter, EngineStore } from "../../store";
import { AlertDialog, Badge, Button, Card, RichLocalizedText, type Status } from "../../ui";
import { checklistLinks, sessionMuteLabel, setSessionMute, type ChecklistFix, type ChecklistProps, type ChecklistStepDefinition, type ChecklistStepView, type ChecklistStatus } from "./checklist";

const statusLabels = {
  checking: ["tracking_checklist-status-checking", "info"],
  clear: ["tracking_checklist-status-clear", "ok"],
  required: ["tracking_checklist-status-required", "error"],
  blocked: ["tracking_checklist-status-blocked", "info"],
  warning: ["tracking_checklist-status-warning", "warning"],
} as const satisfies Record<ChecklistStatus, readonly [string, Status]>;

/** Executes the same recommendation from a full checklist row and the sidebar. */
export function ChecklistFixButton(props: {
  store: EngineStore;
  router: AppRouter;
  step: ChecklistStepDefinition;
  onEnableSteamVrDriver?: () => Promise<void>;
  onDisableSteamVrHands?: () => Promise<void>;
  onRequestAndroidNotificationPermission?: () => Promise<void>;
  onTriggerMountingCalibration?: () => void;
  primary?: boolean;
}) {
  const busy = signal(false);
  const error = signal<string | null>(null);
  const countdown = createResetCountdown<"MountingPose">();

  function fix() {
    const action = props.step.fix;
    if (busy() || !action) return;
    error.set(null);
    if (action.kind === "reset" && action.reset.kind === "MountingPose") {
      countdown.start("MountingPose", MOUNTING_COUNTDOWN_MS, () => { void execute(action); });
      return;
    }
    if (action.kind === "mounting-calibration" && !props.onTriggerMountingCalibration) {
      countdown.start("MountingPose", MOUNTING_COUNTDOWN_MS, () => {
        void execute({ kind: "reset", label: action.label, reset: { kind: "MountingPose" } });
      });
      return;
    }
    void execute(action);
  }

  async function execute(action: ChecklistFix) {
    if (action.kind === "route") {
      props.router.navigate(action.route, { alonePage: action.alonePage });
      return;
    }
    if (action.kind === "mounting-calibration") {
      props.onTriggerMountingCalibration?.();
      return;
    }
    busy.set(true);
    try {
      if (action.kind === "reset") await props.store.requestReset(action.reset);
      else if (action.kind === "enable-steamvr-driver") {
        if (!props.onEnableSteamVrDriver) throw new Error(props.store.t("tracking_checklist-error-run_action"));
        await props.onEnableSteamVrDriver();
        const opened = await openUrl("vrmonitor://restartsystem").then((result) => result.opened, () => false);
        if (!opened) {
          await AlertDialog.show({
            title: props.store.t("settings-maintenance-driver-title"),
            description: props.store.t("tracking_checklist-STEAMVR_DISCONNECTED-restart_manually"),
            actions: [{ id: "close", label: props.store.t("tracking_checklist-settings-close"), role: "cancel" }],
            closeOnEscape: true,
          });
        }
      } else if (action.kind === "disable-steamvr-hands") {
        if (props.onDisableSteamVrHands) {
          await props.onDisableSteamVrHands();
        } else {
          props.router.navigate("/settings/routing");
        }
      } else if (action.kind === "request-android-notifications") {
        if (!props.onRequestAndroidNotificationPermission) {
          throw new Error(props.store.t("tracking_checklist-error-run_action"));
        }
        await props.onRequestAndroidNotificationPermission();
      } else if (!(await openUrl(action.url)).opened) {
        error.set(props.store.t(action.url === "ms-settings:network"
          ? "tracking_checklist-error-open_network"
          : "tracking_checklist-error-run_action"));
      }
    } catch (cause) {
      error.set(cause instanceof Error ? cause.message : props.store.t("tracking_checklist-error-run_action"));
    } finally {
      busy.set(false);
    }
  }

  return (
    <If when={props.step.fix}>
      {(fixAction) => (
        <View class="gap-1 self-start">
          <Button
            testID={`checklist-fix-${props.step.id}`}
            class="self-start"
            size="sm"
            variant={props.primary ? "primary" : "secondary"}
            label={countdown.counting() ? `${countdown.counting()!.secondsLeft}s` : props.store.t(fixAction().label)}
            icon={(fixAction().kind === "reset" || fixAction().kind === "mounting-calibration") ? "reset" : fixAction().kind === "system" ? "external-link" : (fixAction().kind === "enable-steamvr-driver" || fixAction().kind === "disable-steamvr-hands" || fixAction().kind === "request-android-notifications") ? "wrench" : "arrow-right"}
            busy={busy()}
            onPress={fix}
          />
          <If when={error()}>{(message) => <Text class="text-(length:--type-sm) text-destructive">{message()}</Text>}</If>
        </View>
      )}
    </If>
  );
}

export type ChecklistStepCardProps = ChecklistProps & { row: ChecklistStepView };

/** An ordered checklist row with progress, a remedy, and per-step mute controls. */
export function ChecklistStepCard(props: ChecklistStepCardProps) {
  const saving = signal(false);
  const error = signal<string | null>(null);
  const title = () => props.store.t(props.row.step.title);
  const actionable = () => props.row.mute === null && (props.row.status === "required" || props.row.status === "warning");

  function changeSessionMute(muted: boolean) {
    if (!reduceMotion()) LayoutAnimation.configureNext(LayoutAnimation.create(120, "easeOut", "opacity"));
    setSessionMute(props.store, props.row.step, muted);
  }

  async function changePersistentMute(muted: boolean) {
    const update = props.onSetPersistentMute;
    const persistentId = props.row.step.persistentId;
    if (!update || persistentId === undefined || saving()) return;
    const step = props.row.step;
    const store = props.store;
    const wasSessionMuted = props.row.mute === "session";
    error.set(null);
    saving.set(true);
    try {
      await update(persistentId, muted);
      if (muted && wasSessionMuted) setSessionMute(store, step, false);
    } catch (cause) {
      error.set(cause instanceof Error ? cause.message : props.store.t("tracking_checklist-error-save_mute"));
    } finally {
      saving.set(false);
    }
  }

  return (
    <Card testID={`checklist-step-${props.row.step.id}`} class="gap-2">
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <RichLocalizedText class="font-semibold" spans={props.store.tRich(props.row.step.title)} />
        <Badge
          label={props.store.t(props.row.mute === "session" ? "tracking_checklist-muted_session"
            : props.row.mute === "persistent" ? "tracking_checklist-muted_permanent" : statusLabels[props.row.status][0])}
          status={props.row.mute ? "occluded" : statusLabels[props.row.status][1]}
        />
      </View>
      <RichLocalizedText
        class="text-(length:--type-sm) text-muted-foreground"
        spans={props.store.tRich(props.row.step.description, props.row.step.descriptionArgs)}
        externalLinks={checklistLinks}
      />
      <If when={actionable()}>
        <Each of={props.row.step.instructions ?? []}>
          {(key) => <RichLocalizedText class="text-(length:--type-sm) text-muted-foreground" spans={props.store.tRich(key())} />}
        </Each>
      </If>
      <If when={actionable() || props.row.step.ignorable}>
        <View class="flex-row flex-wrap items-start gap-2">
          <If when={actionable() && props.row.step.fix !== undefined}>
            <ChecklistFixButton
              store={props.store}
              router={props.router}
              step={props.row.step}
              onEnableSteamVrDriver={props.onEnableSteamVrDriver}
              onDisableSteamVrHands={props.onDisableSteamVrHands}
              onRequestAndroidNotificationPermission={props.onRequestAndroidNotificationPermission}
              onTriggerMountingCalibration={props.onTriggerMountingCalibration}
              primary={props.row.status === "required"}
            />
          </If>
          <If when={props.row.step.ignorable && props.row.mute !== "persistent"}>
            <Button
              testID={`checklist-session-mute-${props.row.step.id}`}
              size="sm"
              variant="ghost"
              label={props.store.t(sessionMuteLabel(props.row))}
              accessibilityLabel={`${props.store.t(sessionMuteLabel(props.row))}: ${title()}`}
              disabled={saving()}
              onPress={() => changeSessionMute(props.row.mute !== "session")}
            />
          </If>
          <If when={props.row.step.ignorable && props.row.step.persistentId !== undefined && props.persistentMutedSteps !== undefined && props.onSetPersistentMute !== undefined}>
            <Button
              testID={`checklist-persistent-mute-${props.row.step.id}`}
              size="sm"
              variant="ghost"
              label={props.store.t(props.row.mute === "persistent" ? "vrc_config-unmute-btn" : "tracking_checklist-mute_permanent")}
              accessibilityLabel={`${props.store.t(props.row.mute === "persistent" ? "vrc_config-unmute-btn" : "tracking_checklist-mute_permanent")}: ${title()}`}
              busy={saving()}
              onPress={() => changePersistentMute(props.row.mute !== "persistent")}
            />
          </If>
        </View>
      </If>
      <If when={error()}>{(message) => <Text class="text-(length:--type-sm) text-destructive">{message()}</Text>}</If>
    </Card>
  );
}
