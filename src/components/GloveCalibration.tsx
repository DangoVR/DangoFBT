import { cleanup, computed, effect, Scroll, signal, Text, View } from "nsh";
import { createResetCountdown, type ResetCountdownAudio } from "../lib/resetCountdown";
import { mountingParts } from "../lib/trackerDisplay";
import type { EngineStore, GlovePhase, ProfileEpoch } from "../store";
import { Button, Dialog } from "../ui";

interface GloveCalibrationProps {
  store: EngineStore;
  audio?: ResetCountdownAudio;
  delayMs?: number;
  disabled: boolean;
}

export function GloveCalibration(props: GloveCalibrationProps) {
  const { store } = props;
  const t = store.t;
  const epoch = signal<ProfileEpoch | null>(null);
  const phase = signal<GlovePhase>("open");
  const done = signal(false);
  const error = signal<string | null>(null);
  const busy = signal(false);
  const countdown = createResetCountdown<GlovePhase>();
  const ready = computed(() => {
    if (epoch() === null) return false;
    let wrists = 0;
    let fingers = 0;
    for (const key of store.trackerKeys()) {
      const tracker = store.tracker(key);
      const bone = tracker?.assignedBone;
      if (!bone || tracker.status.kind !== "Active" || tracker.status.status !== "Ok") continue;
      const side = bone.startsWith("Left") ? 1 : 2;
      if (bone === "LeftHand" || bone === "RightHand") wrists |= side;
      else if (mountingParts.fingers.includes(bone)) fingers |= side;
      if (wrists & fingers) return true;
    }
    return false;
  });

  function close() {
    countdown.cancel();
    epoch.set(null);
  }
  cleanup(close);
  effect(() => {
    if (epoch() !== null && store.profileEpoch() !== epoch()) close();
    else if (!ready()) countdown.cancel();
  });

  async function submit(request: GlovePhase, profile: ProfileEpoch) {
    if (profile !== epoch() || (request !== "clear" && !ready())) return;
    busy.set(true);
    try {
      await store.calibrateGlove(request, profile);
      if (profile !== epoch()) return;
      if (request === "open") phase.set("fist");
      else done.set(true);
    } catch (cause) {
      if (profile !== epoch()) return;
      const message = cause instanceof Error ? cause.message : String(cause);
      if (message.includes("open hand capture required") || message.includes("glove trackers changed")) {
        phase.set("open");
        error.set(t("glove_calibration-recapture"));
      } else if (message.includes("fresh wrist and finger rotations required")) {
        error.set(t("glove_calibration-trackers"));
      } else if (message.includes("finger bend too small")) {
        error.set(t("glove_calibration-bend"));
      } else {
        error.set(message.includes("full reset required") ? t("reset-error-mounting-need_full_reset") : message);
      }
    } finally {
      busy.set(false);
    }
  }

  function start() {
    const profile = epoch();
    if (profile === null || busy() || countdown.counting()) return;
    const request = phase();
    error.set(null);
    if (request === "clear") void submit(request, profile);
    else countdown.start(request, props.delayMs ?? 3_000, () => { void submit(request, profile); },
      { audio: props.audio, soundType: "mounting" });
  }

  return (
    <View class="min-w-36 flex-1">
      <Button testID="glove-calibration" class="min-h-12" icon="body-hand-left" label={t("glove_calibration-title")}
        disabled={props.disabled || busy() || store.profileEpoch() === null}
        onPress={() => {
          phase.set("open");
          error.set(null);
          done.set(false);
          epoch.set(store.profileEpoch());
        }} />
      <Dialog open={epoch() !== null} accessibilityLabel={t("glove_calibration-title")} class="max-w-md max-h-[90%]"
        closeOnEscape={!busy()} closeOnBackdropPress={!busy()} closeOnSwipe={!busy()}
        onOpenChange={({ open }) => { if (!open) close(); }}>
        <Text role="header" class="text-(length:--type-lg) font-semibold text-foreground">{t("glove_calibration-title")}</Text>
        <Scroll class="min-h-0 shrink" contentClass="gap-3">
          <If when={done()} else={
            <View class="gap-3">
              <If when={phase() === "open"}>
                <Text class="text-muted-foreground">{t("glove_calibration-prepare")}</Text>
              </If>
              <Text class="font-medium text-foreground" accessibilityLiveRegion="polite">{t(`glove_calibration-${phase()}-hint`)}</Text>
              <If when={phase() !== "clear" && !ready() && !error()}>
                <Text testID="glove-missing-trackers" class="text-destructive" accessibilityLiveRegion="polite">{t("glove_calibration-trackers")}</Text>
              </If>
              <If when={error()}>{(message) => <Text testID="glove-error" class="text-destructive" accessibilityLiveRegion="polite">{message()}</Text>}</If>
              <If when={countdown.counting()} else={
                <Button testID={`glove-${phase()}`} class="min-h-12" variant={phase() === "clear" ? "destructive" : "primary"}
                  label={t(error() && phase() !== "clear" ? "step_mounting-retry" : `glove_calibration-${phase()}`)}
                  disabled={phase() !== "clear" && !ready()} busy={busy()} onPress={start} />
              }>
                {(active) => (
                  <View testID="glove-countdown" class="min-h-12 justify-center">
                    <Text class="text-center text-(length:--type-lg) tabular-nums font-semibold text-foreground"
                      accessibilityLiveRegion="polite">{`${active().secondsLeft} s`}</Text>
                  </View>
                )}
              </If>
            </View>
          }>
            <Text testID="glove-complete" class="text-success" accessibilityLiveRegion="polite">{t(phase() === "clear" ? "glove_calibration-cleared" : "glove_calibration-saved")}</Text>
          </If>
          <View class="flex-row flex-wrap justify-end gap-2">
            <If when={!done() && phase() === "open" && !countdown.counting()}>
              <Button testID="glove-clear-confirm" class="min-h-12" variant="ghost" label={t("glove_calibration-clear")} disabled={busy()}
                onPress={() => { error.set(null); phase.set("clear"); }} />
            </If>
            <Button testID="glove-close" class="min-h-12" label={t(done() ? "step_mounting-close" : "step_mounting-cancel")} disabled={busy()} onPress={close} />
          </View>
        </Scroll>
      </Dialog>
    </View>
  );
}
