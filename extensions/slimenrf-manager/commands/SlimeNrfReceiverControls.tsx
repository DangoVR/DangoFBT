import { cleanup, computed, effect, linkedSignal, signal, Text, View } from "nsh";
import {
  DEFAULT_SLIMENRF_PLUGIN_ID,
  formatActionError,
  typeSmStyle,
  type PluginTranslate,
} from "../helpers";
import type {
  DangoFbtPluginApi,
  ReceiverManagementSnapshot,
  TrackerManagementSnapshot,
} from "../host";
import {
  confirmReceiverPowerAction,
  ReceiverBatchCommandsDialog,
  resolveLiveWirelessTarget,
  sameWirelessTarget,
  supportsWirelessTrackerCommand,
  type WirelessTarget,
} from "./ReceiverBatchCommandsDialog";

export interface SlimeNrfReceiverControlsProps {
  receiver: ReceiverManagementSnapshot;
  host: DangoFbtPluginApi;
  pluginId?: string;
  showBatchButton?: boolean;
  externalBatchOpen?: () => boolean;
  onExternalBatchClose?: () => void;
  isExtensionDisposed?: () => boolean;
}

const touch = "pointer-coarse:min-h-12";
const touchIcon = "pointer-coarse:min-h-12 pointer-coarse:min-w-12";
const rowWrap = "flex-row flex-wrap items-center gap-2";

type BatchCommand = "identify" | "enterWomSleep" | "shutdown";

const LABELS: Record<BatchCommand, string> = {
  identify: "devices-identify",
  enterWomSleep: "devices-sleep",
  shutdown: "devices-shutdown",
};

export function SlimeNrfReceiverControls(props: SlimeNrfReceiverControlsProps) {
  const {
    Button,
    Icon,
    IconButton,
    Tooltip,
  } = props.host.ui;

  const rx = () => props.receiver;
  const serial = computed(() => props.receiver.serial);
  const caps = () => rx().capabilities;
  const pluginId = () => props.pluginId ?? DEFAULT_SLIMENRF_PLUGIN_ID;
  const t: PluginTranslate = (key, args) => props.host.i18n.t(key, args);
  const receiverName = () => props.host.devices.receiverDisplayName?.(serial()) || serial();

  const batchOpen = linkedSignal(() => {
    serial();
    return false;
  });
  const effectiveBatchOpen = () => batchOpen() || Boolean(props.externalBatchOpen?.());
  const closeBatch = () => {
    batchOpen.set(false);
    props.onExternalBatchClose?.();
  };
  const pending = signal<string | null>(null);
  const feedback = signal<{ kind: "error" | "ok"; text: string } | null>(null);

  let mounted = true;
  cleanup(() => { mounted = false; });

  const isExtensionGone = () =>
    Boolean(props.isExtensionDisposed?.() || props.host.isExtensionActive?.(pluginId()) === false);

  effect(() => {
    if (feedback()?.kind !== "ok") return;
    const timer = setTimeout(() => feedback.set(null), 4000);
    cleanup(() => clearTimeout(timer));
  });

  const busy = () => pending() !== null || props.host.devices.busy();

  const pairedTrackers = computed<readonly TrackerManagementSnapshot[]>(() => {
    const currentSerial = serial();
    const trackers = props.host.devices.snapshot()?.trackers ?? [];
    return trackers.filter((tracker) => {
      const link = tracker.capabilities.link;
      return link !== "external"
        && "wirelessViaReceiver" in link
        && link.wirelessViaReceiver.receiverSerial === currentSerial;
    });
  });

  function supportsBatchOp(op: BatchCommand): boolean {
    const currentRx = rx();
    if (!currentRx.online) return false;
    const remote = currentRx.capabilities.remoteTrackerCommands;
    const rxSupports = op === "identify"
      ? remote.identify
      : op === "enterWomSleep"
        ? remote.womSleep
        : remote.shutdown;
    if (!rxSupports) return false;
    return pairedTrackers().some((tracker) => supportsWirelessTrackerCommand(currentRx, tracker, op));
  }

  function collectTargets(op: BatchCommand): WirelessTarget[] {
    const currentRx = rx();
    if (!currentRx.online) return [];
    const result: WirelessTarget[] = [];
    for (const tracker of pairedTrackers()) {
      const target = resolveLiveWirelessTarget(props.host, currentRx, tracker, op);
      if (target) result.push(target);
    }
    return result;
  }

  const showIdentifyAll = computed(() => supportsBatchOp("identify"));
  const showSleepAll = computed(() => supportsBatchOp("enterWomSleep"));
  const showShutdownAll = computed(() => supportsBatchOp("shutdown"));
  const identifyTargets = computed(() => collectTargets("identify"));
  const sleepTargets = computed(() => collectTargets("enterWomSleep"));
  const shutdownTargets = computed(() => collectTargets("shutdown"));

  const hasBatchCommands = () =>
    (props.showBatchButton !== false) && rx().online && Object.values(caps().remoteTrackerCommands).some(Boolean);
  const canUpdate = () => {
    const fw = caps().firmwareUpdate;
    return Boolean(props.host.devices.openFirmwareFor) && typeof fw === "object" && "selfOta" in fw;
  };

  const hasControls = () =>
    showIdentifyAll()
    || showSleepAll()
    || showShutdownAll()
    || hasBatchCommands()
    || canUpdate();

  function sent(op: BatchCommand, errors?: string[]) {
    feedback.set(
      errors?.length
        ? { kind: "error", text: errors.join("\n") }
        : { kind: "ok", text: t("devices-command-sent", { action: t(LABELS[op]) }) },
    );
  }

  async function run(id: string, execute: () => Promise<void>) {
    if (busy() || isExtensionGone()) return;
    pending.set(id);
    feedback.set(null);
    try {
      await execute();
    } catch (error) {
      if (mounted) feedback.set({ kind: "error", text: formatActionError(error, t) });
    } finally {
      if (mounted) pending.set(null);
    }
  }

  function runBatch(op: BatchCommand) {
    const frozen = op === "identify"
      ? identifyTargets()
      : op === "enterWomSleep"
        ? sleepTargets()
        : shutdownTargets();
    if (!frozen.length) return;
    const devices = props.host.devices;
    const receiverSerial = serial();
    void run(op, async () => {
      if (op === "enterWomSleep" || op === "shutdown") {
        const singleName = frozen.length === 1
          ? devices.trackerDisplayName(frozen[0]!.wireless.persistentId)
          : undefined;
        const confirmed = await confirmReceiverPowerAction({
          ui: props.host.ui,
          t,
          action: op,
          count: frozen.length,
          singleName,
        });
        if (!confirmed || !mounted || isExtensionGone()) return;
        const current = op === "enterWomSleep" ? sleepTargets() : shutdownTargets();
        if (
          devices !== props.host.devices
          || receiverSerial !== serial()
          || !frozen.every((target) => current.some((live) => sameWirelessTarget(target, live)))
        ) {
          throw new Error("targetChanged");
        }
      }
      if (isExtensionGone()) return;
      const results = await devices.executeBatchTrackerActions(frozen, op, {
        pluginId: pluginId(),
      });
      if (!mounted) return;
      const errors: string[] = [];
      results.forEach((result, index) => {
        const target = frozen[index];
        if ("Err" in result && target) {
          errors.push(`${target.wireless.persistentId}: ${formatActionError(result.Err, t)}`);
        }
      });
      sent(op, errors);
    });
  }

  return (
    <If when={hasControls() || feedback() !== null || effectiveBatchOpen()}>
      <View testID={`slimenrf-rx-controls-${serial()}`} class="min-w-0 gap-2">
        <If when={hasControls()}>
          <View class={rowWrap}>
            <If when={showIdentifyAll()}>
              <Button
                class={touch}
                size="sm"
                variant="secondary"
                icon="zap"
                testID={`devices-identify-all-${serial()}`}
                label={t("devices-identify-all", { count: identifyTargets().length })}
                busy={pending() === "identify"}
                disabled={busy() || !identifyTargets().length}
                onPress={() => runBatch("identify")}
              />
            </If>
            <If when={showSleepAll()}>
              <Button
                class={touch}
                size="sm"
                variant="warning"
                icon="moon"
                testID={`devices-sleep-all-${serial()}`}
                label={t("devices-sleep-all", { count: sleepTargets().length })}
                busy={pending() === "enterWomSleep"}
                disabled={busy() || !sleepTargets().length}
                onPress={() => runBatch("enterWomSleep")}
              />
            </If>
            <If when={showShutdownAll()}>
              <Button
                class={touch}
                size="sm"
                variant="destructive"
                icon="power"
                testID={`devices-shutdown-all-${serial()}`}
                label={t("devices-shutdown-all", { count: shutdownTargets().length })}
                busy={pending() === "shutdown"}
                disabled={busy() || !shutdownTargets().length}
                onPress={() => runBatch("shutdown")}
              />
            </If>
            <If when={hasBatchCommands()}>
              <Button
                class={touch}
                size="sm"
                icon="terminal"
                testID={`devices-batch-commands-${serial()}`}
                label={t("devices-batch-commands")}
                disabled={busy()}
                onPress={() => batchOpen.set(true)}
              />
            </If>
            <If when={canUpdate()}>
              <Button
                class={touch}
                size="sm"
                icon="download"
                testID={`devices-firmware-${serial()}`}
                label={t("firmware-update-title")}
                disabled={busy()}
                onPress={() => props.host.devices.openFirmwareFor?.(serial())}
              />
            </If>
          </View>
        </If>

        <If when={feedback()}>
          {(notice) => (
            <View class="flex-row items-center gap-2">
              <Icon
                name={notice().kind === "error" ? "alert-circle" : "check"}
                tone={notice().kind === "error" ? "destructive" : "success"}
              />
              <Text
                testID={`devices-feedback-${serial()}`}
                role={notice().kind === "error" ? "alert" : undefined}
                class={`min-w-0 flex-1 ${notice().kind === "error" ? "text-destructive" : "text-muted-foreground"}`}
                style={typeSmStyle()}
              >
                {notice().text}
              </Text>
              <If when={notice().kind === "error"}>
                <IconButton
                  class={touchIcon}
                  size="sm"
                  icon="close"
                  accessibilityLabel={t("devices-dismiss")}
                  tooltip={<Tooltip label={t("devices-dismiss")} />}
                  onPress={() => feedback.set(null)}
                />
              </If>
            </View>
          )}
        </If>

        <ReceiverBatchCommandsDialog
          open={effectiveBatchOpen()}
          onClose={closeBatch}
          receiver={rx()}
          receiverName={receiverName()}
          host={props.host}
          pluginId={pluginId()}
          isExtensionDisposed={props.isExtensionDisposed}
        />
      </View>
    </If>
  );
}
