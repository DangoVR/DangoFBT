import { cleanup, computed, effect, Scroll, signal, type Signal, Text, View } from "nsh";
import type { DeviceManagementController, PairedTrackerNotice, ReceiverManagementSnapshot } from "../../store/deviceManagement";
import type { DeviceMetadata, Translate } from "../../store/types";
import { Badge, Button, Dialog, Icon, Select } from "../../ui";
import { canStartPairing, formatActionError, formatRfAddr, receiverDisplayName } from "./deviceHelpers";

export interface PairingDialogProps {
  receiver: ReceiverManagementSnapshot;
  metadata?: DeviceMetadata;
  receiverName?: string;
  pairedCount?: number;
  controller: DeviceManagementController;
  t: Translate;
  onClose: () => void;
  onOpenTracker?: (persistentId: string) => void;
  canOpenTracker?: (persistentId: string) => boolean;
}

type SessionState = "inactive" | "running" | "stopRequested" | "stopped";
type Session = { phase: "offline" | "idle" | "failed" | "completed" | number; state: Signal<SessionState> };

export function PairingDialog(props: PairingDialogProps) {
  const receiverSerial = props.receiver.serial;
  const controller = props.controller;
  const active = computed(() => {
    const pairing = props.receiver.pairing;
    return typeof pairing === "object" ? pairing.active : null;
  });
  const capacity = computed(() => {
    const mode = props.receiver.capabilities.pairing;
    return typeof mode === "object" ? Math.min(20, mode.fullBinary.maxSlots) : 16;
  });
  const remaining = computed(() => typeof props.receiver.capabilities.pairing === "object"
    ? Math.max(0, capacity() - (props.pairedCount ?? 0)) : capacity());
  const available = () => props.receiver.online && canStartPairing(props.receiver.capabilities) && remaining() > 0;
  const count = signal<number | null>(null);
  const target = computed(() => {
    const selected = count();
    return selected === null ? null : Math.min(selected, remaining());
  });
  const options = computed(() => [
    { value: "all", title: props.t("devices-pair-unlimited") },
    ...Array.from({ length: remaining() }, (_, index) => ({ value: String(index + 1), title: String(index + 1) })),
  ]);
  const pendingStart = signal<Promise<void> | null>(null);
  const pendingStop = signal<Promise<boolean> | null>(null);
  const starting = () => pendingStart() !== null;
  const stopping = () => pendingStop() !== null;
  const closing = signal(false);
  const error = signal<string | null>(null);
  const identifying = signal<readonly string[]>([]);
  let closed = false;

  // Keep the last observed session available to cleanup after the receiver row unmounts.
  const session = computed<Session>((previous) => {
    const pairing = props.receiver.pairing;
    const phase = !props.receiver.online ? "offline" : typeof pairing === "object" ? pairing.active.startedAtMs : pairing;
    if (previous?.phase === phase) return previous;
    if (phase === "idle" && previous?.state() === "stopRequested") return previous;
    if (typeof phase === "number" && typeof previous?.phase === "string" && previous.state() === "stopRequested") {
      return { phase, state: previous.state };
    }
    const stopped = phase === "idle" && previous?.state() === "stopped";
    return { phase, state: signal<SessionState>(typeof phase === "number" ? "running" : stopped ? "stopped" : "inactive") };
  });
  let latest = session();
  effect(() => { latest = session(); });
  const running = (current = session()) => current.state() === "running" || current.state() === "stopRequested";
  const results = computed<readonly PairedTrackerNotice[]>((previous) => {
    if (!props.receiver.online) return [];
    const current = session();
    const state = current.state();
    const live = active()?.newlyPaired;
    if (state === "running") return live ?? [];
    if (state === "stopRequested") return live ?? previous ?? [];
    const retained = previous ?? live ?? [];
    const final = current.phase === "completed" || state === "stopped" ? props.receiver.lastPaired : undefined;
    if (!final?.length) return retained;
    const rows = new Map<string, PairedTrackerNotice>();
    for (const row of retained) rows.set(row.persistentId, row);
    for (const row of final) rows.set(row.persistentId, row);
    return [...rows.values()];
  });
  const targetReached = computed(() => {
    const live = active();
    return live !== null && live.targetCount !== null && live.newlyPaired.length >= live.targetCount;
  });
  const locked = () => running() || starting() || stopping() || closing();
  const canIdentify = () => props.receiver.online && props.receiver.capabilities.remoteTrackerCommands.identify;

  function start() {
    if (!available() || locked() || active()) return;
    error.set(null);
    pendingStart.set(startPairing().finally(() => pendingStart.set(null)));
  }

  async function startPairing() {
    const before = session();
    try {
      await controller.executeAction({ receiver: { receiverSerial, action: { startPairing: { targetCount: target() } } } });
      if (before === latest) before.state.set("running");
    } catch (cause) {
      if (!closed) error.set(formatActionError(cause, props.t));
    }
  }

  function stop() {
    const pending = pendingStop();
    if (pending) return pending;
    const request = stopPairing().finally(() => pendingStop.set(null));
    pendingStop.set(request);
    return request;
  }

  async function stopPairing() {
    const startRequest = pendingStart();
    if (startRequest) await startRequest;
    if (!running(latest)) return true;
    const before = latest;
    before.state.set("stopRequested");
    error.set(null);
    try {
      const outcome = await controller.executeAction({ receiver: { receiverSerial, action: "stopPairing" } });
      if (outcome !== "complete" && outcome !== "dispatched") return false;
      before.state.set("stopped");
    } catch (cause) {
      if (!closed) error.set(formatActionError(cause, props.t));
      return false;
    }
    return true;
  }

  function dismiss() {
    closed = true;
    props.onClose();
  }

  async function close() {
    if (closed || closing()) return;
    closing.set(true);
    if (await stop() && !closed) dismiss();
    else closing.set(false);
  }
  cleanup(() => {
    if (closed) return;
    closed = true;
    void stop();
  });

  function trackerShortcut(id: string) {
    if (!locked() && props.canOpenTracker?.(id) !== false) return props.onOpenTracker;
  }

  function openTracker(id: string) {
    const open = trackerShortcut(id);
    if (!open) return;
    dismiss();
    open(id);
  }

  async function identify(row: PairedTrackerNotice) {
    const id = row.persistentId;
    if (locked() || !canIdentify() || identifying().includes(id)) return;
    identifying.set([...identifying(), id]);
    error.set(null);
    try {
      await controller.executeAction({ tracker: { target: { wireless: { receiverSerial, ...row } }, action: "identify" } });
    } catch (cause) {
      if (!closed) error.set(formatActionError(cause, props.t));
    } finally {
      identifying.set(identifying().filter((value) => value !== id));
    }
  }

  return (
    <Dialog
      open
      closeOnEscape={false}
      closeOnBackdropPress={false}
      backdropTestID="devices-pair-backdrop"
      onCancel={close}
      accessibilityLabel={props.t("devices-pair")}
      class="max-w-lg max-h-[90%]"
    >
      <View class="gap-1">
        <Text role="header" class="text-(length:--type-lg) font-semibold text-foreground">{props.t("devices-pair")}</Text>
        <View class="flex-row flex-wrap items-center gap-2">
          <Text testID="devices-pair-receiver" class="min-w-0 flex-1 truncate text-muted-foreground">
            {props.receiverName ?? receiverDisplayName(props.receiver, props.metadata)}
          </Text>
          <If when={typeof props.receiver.capabilities.pairing === "object" && props.pairedCount !== undefined}>
            <Badge class="tabular-nums" label={props.t("devices-pair-slots", { used: props.pairedCount!, max: capacity() })} />
          </If>
        </View>
      </View>
      <Scroll class="min-h-0 shrink">
        <View class="gap-3">
          <If when={!props.receiver.online}>
            <Text class="text-destructive">{props.t("devices-pair-offline")}</Text>
          </If>
          <If when={props.receiver.online && !running() && remaining() === 0}>
            <Text class="text-foreground">{props.t("devices-pair-full", { max: capacity() })}</Text>
          </If>
          <If when={props.receiver.online && !running() && remaining() > 0 && !available()}>
            <Text class="text-foreground">{props.t(props.receiver.capabilities.pairing === "physicalButtonOnly"
              ? "devices-pair-physical" : props.receiver.capabilities.pairing === "clearOnlyV3"
                ? "devices-pair-clear-only" : "devices-pair-unavailable")}</Text>
          </If>
          <If when={props.receiver.online && (running() || available() || props.receiver.capabilities.pairing === "physicalButtonOnly")}>
            <Text class="text-foreground">{props.t("devices-pair-guide")}</Text>
          </If>
          <If when={running()}>
            <View class="flex-row items-center gap-2">
              <Icon name="loader" tone="primary" class="motion-safe:animate-spin" />
              <Text class="min-w-0 flex-1 font-medium tabular-nums text-foreground">{props.t("devices-pair-active", {
                count: active()?.newlyPaired.length ?? results().length,
              })}</Text>
              <If when={active()?.targetCount}>
                {(limit) => <Text class="tabular-nums text-muted-foreground">{props.t("devices-pair-target", { count: limit() })}</Text>}
              </If>
            </View>
            <If when={targetReached()}>
              <Text accessibilityLiveRegion="polite" class="text-(length:--type-sm) font-medium text-foreground">
                {props.t("devices-pair-target-reached")}
              </Text>
            </If>
            <If when={!targetReached() && canIdentify() && results().length > 0}>
              <Text class="text-(length:--type-sm) text-muted-foreground">{props.t("devices-pair-identify-hint")}</Text>
            </If>
          </If>
          <If when={props.receiver.online && !locked() && props.receiver.pairing === "completed"}>
            <View class="flex-row items-center gap-2">
              <Icon name="check" tone="success" />
              <Text class="text-foreground">{props.t("devices-pair-completed")}</Text>
            </View>
          </If>
          <Each of={results()} key={(row) => row.persistentId}>
            {(row) => (
              <View class="flex-row flex-wrap items-center gap-2 border-t border-border pt-2">
                <View class="min-w-44 flex-1 gap-1">
                  <Text class="font-medium text-foreground">{props.t("devices-pair-slot", { slot: row().slot })}</Text>
                  <Text class="font-mono text-(length:--type-sm) text-foreground">{formatRfAddr(row().rfAddr)}</Text>
                  <Text class="text-(length:--type-sm) text-muted-foreground">{row().persistentId}</Text>
                </View>
                <If when={canIdentify()}>
                  <Button
                    testID={`devices-identify-${row().persistentId}`}
                    label={props.t("devices-identify")}
                    accessibilityLabel={props.t("devices-pair-identify-slot", { slot: row().slot })}
                    class="pointer-coarse:min-h-12"
                    disabled={locked()}
                    busy={identifying().includes(row().persistentId)}
                    onPress={() => void identify(row())}
                  />
                </If>
                <If when={!!trackerShortcut(row().persistentId)}>
                  <Button
                    testID={`devices-pair-details-${row().persistentId}`}
                    label={props.t("overlay-details")}
                    class="pointer-coarse:min-h-12"
                    variant="ghost"
                    onPress={() => openTracker(row().persistentId)}
                  />
                </If>
              </View>
            )}
          </Each>
          <If when={!running() && !active() && available()}>
            <View class="gap-1">
              <Text class="font-medium text-foreground">{props.t("devices-pair-count")}</Text>
              <Select
                testID="devices-pair-count"
                accessibilityLabel={props.t("devices-pair-count")}
                items={options()}
                value={String(target() ?? "all")}
                disabled={starting() || stopping()}
                class="pointer-coarse:min-h-12"
                onChange={({ value }) => count.set(value && value !== "all" ? Number(value) : null)}
              />
            </View>
          </If>
        </View>
      </Scroll>
      <If when={props.receiver.online && (error() || (!running() && !starting() && props.receiver.pairing === "failed"))}>
        <View class="flex-row items-center gap-2">
          <Icon name="alert-circle" tone="destructive" />
          <Text class="min-w-0 flex-1 text-destructive">{error() ?? props.t("devices-pair-failed")}</Text>
        </View>
      </If>
      <View class="flex-row flex-wrap justify-end gap-2">
        <Button testID="devices-pair-close" class="pointer-coarse:min-h-12" label={props.t("titlebar-close")} busy={closing()} onPress={close} />
        <If when={running()}>
          <Button testID="devices-pair-stop" class="pointer-coarse:min-h-12" variant="warning" label={props.t("devices-pair-stop")} busy={stopping()} disabled={starting()} onPress={stop} />
        </If>
        <If when={!running() && !active() && available()}>
          <Button testID="devices-pair-start" class="pointer-coarse:min-h-12" variant="primary" label={props.t("devices-pair-start")} busy={starting()} disabled={stopping()} onPress={() => void start()} />
        </If>
      </View>
    </Dialog>
  );
}
