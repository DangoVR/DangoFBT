import { cleanup, computed, effect, signal, Text, untracked, View } from "nsh";
import type { DeviceMetadata, Translate } from "../../store/types";
import type {
  DeviceManagementController, DfuTarget, FirmwareCandidateSnapshot, FirmwareJobState, Uf2BatchState,
} from "../../store/deviceManagement";
import { AlertDialog, Button, Card, CardDescription, CardTitle, Collapsible, Icon, Progress, StatusDot } from "../../ui";
import {
  discardImage, firmwareFailureMessage, firmwareFileName, firmwareMethodLabel, FirmwareReviewDialog, firmwareSize,
  firmwareTargetId, sameFirmwareRoute, type FirmwareReviewItem,
} from "./FirmwareReviewDialog";

export interface WiredFlashPanelProps {
  controller: DeviceManagementController;
  metadata?: DeviceMetadata;
  t: Translate;
  labelFor: (candidate: FirmwareCandidateSnapshot) => string;
  labelForTracker?: (id: string) => string;
  pickFirmwareFiles: (multi: boolean) => Promise<readonly string[]>;
  onOpenLegacySerialTool?: () => void;
}

type DfuAction = { id: string; label: string; target?: DfuTarget };
type DfuPort = { id: string; port?: string; boards: FirmwareCandidateSnapshot[] };

type Volume = {
  id: string;
  board: string | null;
  application?: FirmwareCandidateSnapshot;
  bootloader?: FirmwareCandidateSnapshot;
  batch?: FirmwareCandidateSnapshot;
};

function batchLabel(state: FirmwareJobState, t: Translate): string {
  if (typeof state === "object") {
    if ("failed" in state) return firmwareFailureMessage(state.failed.reason, t);
    const transfer = state.transferring;
    const progress = transfer.percent === null ? firmwareSize(transfer.bytesWritten) : `${transfer.percent}%`;
    return `${t("devices-fw-batch-writing")} ${progress}`;
  }
  switch (state) {
    case "preparing": return t("devices-fw-batch-preparing");
    case "activating": return t("devices-fw-batch-restarting");
    case "complete": return t("devices-fw-batch-complete");
    case "cancelled": return t("devices-fw-batch-stopped");
    case "activationUnconfirmed":
    case "uf2CopyUnconfirmed": return t("devices-fw-usb-unconfirmed");
  }
}

export function WiredFlashPanel(props: WiredFlashPanelProps) {
  const review = signal<readonly FirmwareReviewItem[] | null>(null);
  const submitting = signal(false);
  const dfuOpen = signal(false);
  const pending = signal(false);
  const error = signal("");
  const notice = signal("");
  const batch = signal<Uf2BatchState | null>(null);
  const batchImage = signal("");
  const controller = props.controller;
  const stopping = signal(false);
  const active = () => batch()?.active === true;
  const disabled = () => pending() || active() || stopping() || !!review();
  const message = (cause: unknown) => firmwareFailureMessage(cause instanceof Error ? cause.message : String(cause), props.t);
  let disposed = false;
  let polling = false;

  const devices = computed(() => {
    const snapshot = props.controller.snapshot();
    const actions: DfuAction[] = [];
    const volumes = new Map<string, Volume>();
    const ports = new Map<string, DfuPort>();
    const direct = new Map<string, DfuAction>();
    for (const receiver of snapshot?.receivers ?? []) {
      if (!receiver.online) continue;
      if (!receiver.capabilities.actions.enterDfu) continue;
      const serial = receiver.serial;
      actions.push({ id: serial, label: props.t("devices-fw-usb-receiver", { serial }), target: { receiver: { serial } } });
    }
    for (const row of snapshot?.trackers ?? []) {
      if (!row.online || !row.target) continue;
      const label = props.labelForTracker?.(row.persistentId) || props.t("devices-fw-usb-tracker", { id: row.persistentId });
      if ("directSerial" in row.target) {
        const usb = row.target.directSerial;
        direct.set(usb.identity, {
          id: row.persistentId, label: `${label} · ${usb.portId}`,
          target: row.capabilities.enterDfu.uf2 ? { tracker: row.target } : undefined,
        });
      } else if ("wireless" in row.target && row.capabilities.enterDfu.uf2) {
        actions.push({ id: row.persistentId, label, target: { tracker: row.target } });
      }
    }
    for (const row of snapshot?.untrackedDevices ?? []) {
      if ("uf2Volume" in row) {
        const id = row.uf2Volume.volumeIdentity;
        volumes.set(id, { id, board: row.uf2Volume.boardId });
      } else if ("openDfuBootloader" in row) {
        const id = row.openDfuBootloader.identity;
        ports.set(id, { id, port: row.openDfuBootloader.portId, boards: [] });
      } else {
        const usb = row.wiredUsbTracker;
        if (direct.has(usb.identity)) continue;
        const directSerial = { identity: usb.identity, portId: usb.portId, portGen: usb.portGen };
        direct.set(usb.identity, {
          id: usb.identity, label: `${props.t("devices-fw-usb-tracker", { id: usb.identity })} · ${usb.portId}`,
          target: usb.capabilities.enterDfu.uf2 ? { tracker: { directSerial } } : undefined,
        });
      }
    }
    const serial: FirmwareCandidateSnapshot[] = [];
    for (const candidate of props.controller.firmwareCandidates()) {
      const method = candidate.method;
      if (method === "openDfu") {
        const id = firmwareTargetId(candidate);
        const port = ports.get(id);
        if (port) port.boards.push(candidate);
        else ports.set(id, { id, boards: [candidate] });
      } else if (method === "espSerial") {
        const id = firmwareTargetId(candidate);
        if (!direct.get(id)?.target) direct.delete(id);
        serial.push(candidate);
      } else if ((method === "uf2Single" || method === "uf2Batch") && "bootloaderVolume" in candidate.target) {
        const id = candidate.target.bootloaderVolume.volumeIdentity;
        let volume = volumes.get(id);
        if (!volume) {
          volume = { id, board: candidate.boardId };
          volumes.set(id, volume);
        }
        if (volume.board && volume.board !== candidate.boardId) continue;
        volume.board = candidate.boardId;
        if (method === "uf2Single") volume[candidate.kind] = candidate;
        else if (candidate.kind === "application") volume.batch = candidate;
      }
    }
    return {
      actions, volumes: Array.from(volumes.values()), ports: Array.from(ports.values()), serial,
      direct: Array.from(direct.values()), empty: !volumes.size && !ports.size && !serial.length && !direct.size,
    };
  });

  async function stopBatch() {
    if (stopping()) return;
    stopping.set(true);
    try {
      await controller.stopUf2Batch();
      if (!disposed) {
        const status = await controller.uf2BatchStatus();
        if (!disposed) batch.set(status ?? { active: false, state: "cancelled" });
      }
    } catch (cause) {
      if (!disposed) error.set(message(cause));
    } finally {
      if (!disposed) stopping.set(false);
    }
  }

  function updateBatch(status: Uf2BatchState | null) {
    if (disposed) {
      if (status?.active) void controller.stopUf2Batch().catch(() => undefined);
      return;
    }
    batch.set(status);
    if (status?.active && typeof status.state === "object" && "failed" in status.state) {
      error.set(batchLabel(status.state, props.t));
      void stopBatch();
    }
  }

  async function pollBatch() {
    if (disposed || polling || stopping()) return;
    const previous = batch();
    polling = true;
    try {
      const status = await controller.uf2BatchStatus();
      if (disposed && previous?.active) return;
      if (previous === batch() && !stopping()) updateBatch(status);
    } catch (cause) {
      if (disposed || previous !== batch() || stopping()) return;
      error.set(message(cause));
      if (active()) void stopBatch();
    } finally {
      polling = false;
    }
  }

  const current = (candidate: FirmwareCandidateSnapshot) =>
    controller.firmwareCandidates().some(live => sameFirmwareRoute(candidate, live));

  function closeReview(accepted: boolean) {
    const item = review()?.[0];
    if (!accepted && item) discardImage(controller, item.imageRef);
    review.set(null);
    submitting.set(false);
  }

  effect(() => {
    const item = review()?.[0];
    if (item && !submitting() && !current(item.candidate)) untracked(() => closeReview(false));
  });

  void pollBatch();
  effect(() => {
    if (!active()) return;
    const timer = setInterval(() => void pollBatch(), 500);
    return () => clearInterval(timer);
  });
  cleanup(() => {
    disposed = true;
    if (!submitting()) closeReview(false);
    if (active() && !stopping()) void controller.stopUf2Batch().catch(() => undefined);
  });

  async function pick(candidate: FirmwareCandidateSnapshot) {
    if (disabled()) return;
    pending.set(true);
    error.set("");
    notice.set("");
    try {
      const [path] = await props.pickFirmwareFiles(false);
      if (disposed || !path || active() || !current(candidate)) return;
      if ((candidate.method === "uf2Batch" || candidate.method === "uf2Single") && !/\.uf2$/i.test(path)) {
        error.set(props.t("devices-fw-usb-uf2-only"));
        return;
      }
      const imageRef = await controller.stageLocalFirmware(candidate, path);
      if (disposed || active() || !current(candidate)) discardImage(controller, imageRef);
      else review.set([{ candidate, imageRef, source: "local", imageName: firmwareFileName(path) }]);
    } catch (cause) {
      if (!disposed) error.set(`${props.t("devices-fw-prepare-error")} ${message(cause)}`);
    } finally {
      if (!disposed) pending.set(false);
    }
  }

  async function reboot(action: DfuAction) {
    if (disabled()) return;
    pending.set(true);
    try {
      const choice = await AlertDialog.show({
        title: props.t(action.target ? "devices-fw-usb-enter" : "devices-fw-usb-exit"),
        description: `${action.label}\n${props.t("devices-fw-usb-reboot-warning")}`,
        actions: [
          { id: "cancel", label: props.t("devices-fw-cancel"), role: "cancel" },
          { id: "reboot", label: props.t("devices-fw-usb-reboot"), role: "default" },
        ],
        closeOnEscape: true,
      });
      if (disposed || choice.action !== "reboot" || active() || stopping()) return;
      error.set("");
      notice.set("");
      if (action.target) {
        await props.controller.enterDfu(action.target);
      } else {
        const result = await props.controller.exitUf2Dfu(action.id);
        if (result !== "complete") {
          if (!disposed) error.set(batchLabel(result, props.t));
          return;
        }
      }
      if (!disposed) notice.set(props.t("devices-fw-usb-sent", { device: action.label }));
    } catch (cause) {
      if (!disposed) error.set(message(cause));
    } finally {
      if (!disposed) pending.set(false);
    }
  }

  const transfer = computed(() => {
    const state = batch()?.state;
    return typeof state === "object" && "transferring" in state ? state.transferring : null;
  });
  const serialId = (row: FirmwareCandidateSnapshot) => row.method === "openDfu"
    ? `fw-opendfu-pick-${firmwareTargetId(row)}-${row.boardId}` : `fw-serial-pick-${firmwareTargetId(row)}`;
  function EnterDfu(row: { device: DfuAction }) {
    return (
      <Button testID={`fw-dfu-enter-${row.device.id}`} class="pointer-coarse:min-h-12" size="sm" variant="warning"
        label={props.t("devices-fw-usb-enter")} disabled={disabled()}
        accessibilityLabel={`${props.t("devices-fw-usb-enter")}: ${row.device.label}`} onPress={() => void reboot(row.device)} />
    );
  }

  return (
    <Card testID="fw-wired" class="gap-3">
      <View class="flex-row items-center gap-2">
        <Icon name="usb" tone="muted-foreground" size={18} />
        <CardTitle class="min-w-0 flex-1">{props.t("devices-fw-usb-title")}</CardTitle>
      </View>
      <If when={batch()}>
        {(status) => (
          <View class="gap-2" testID="fw-batch-status">
            <View class="flex-row flex-wrap items-center gap-2">
              <StatusDot status={status().active ? "info" : status().state === "cancelled" || status().state === "complete" ? "ok" : "warning"} />
              <Text class="min-w-0 flex-1 font-medium">{firmwareMethodLabel("uf2Batch", props.t)} · {batchLabel(status().state, props.t)}</Text>
              <If when={status().active}>
                <Button testID="fw-batch-stop" class="pointer-coarse:min-h-12" variant="destructive" label={props.t("devices-fw-batch-stop")}
                  busy={stopping()} onPress={() => void stopBatch()} />
              </If>
            </View>
            <If when={status().active && batchImage()}><CardDescription>{batchImage()}</CardDescription></If>
            <If when={transfer()}>
              {(progress) => <Progress value={progress().percent ?? 0} indeterminate={progress().percent === null} accessibilityLabel={props.t("devices-fw-batch-writing")} />}
            </If>
            <If when={status().active}><CardDescription>{props.t("devices-fw-batch-safety")}</CardDescription></If>
          </View>
        )}
      </If>
      <If when={error()}><Text testID="fw-wired-error" role="alert" class="text-(length:--type-sm) text-destructive">{error()}</Text></If>
      <If when={notice()}><CardDescription accessibilityLiveRegion="polite">{notice()}</CardDescription></If>
      <If when={!active()}>
        <If when={devices().empty}>
          <CardDescription testID="fw-usb-empty">{props.t("devices-fw-usb-empty")}</CardDescription>
        </If>
        <Each of={devices().volumes} key={(row) => row.id}>
          {(row) => (
            <View class="gap-2 border-t border-border pt-3">
              <Text class="font-medium">{firmwareMethodLabel("uf2Single", props.t)} · {row().board ?? props.t("devices-fw-unknown-board")}</Text>
              <CardDescription>{row().id}</CardDescription>
              <View class="flex-row flex-wrap gap-2">
                <If when={row().application}>{(item) => (
                  <Button testID={`fw-single-pick-${row().id}`} class="pointer-coarse:min-h-12" size="sm" icon="folder" label={props.t("devices-fw-usb-single")}
                    accessibilityLabel={`${props.t("devices-fw-usb-single")}: ${row().id}`} disabled={disabled()} onPress={() => void pick(item())} />
                )}</If>
                <If when={row().batch}>{(item) => (
                  <Button testID={`fw-batch-pick-${row().id}`} class="pointer-coarse:min-h-12" size="sm" icon="folder" label={props.t("devices-fw-usb-batch")}
                    accessibilityLabel={`${props.t("devices-fw-usb-batch")}: ${row().id}`} disabled={disabled()} onPress={() => void pick(item())} />
                )}</If>
                <If when={row().bootloader}>{(item) => (
                  <Button testID={`fw-bootloader-pick-${row().id}`} class="pointer-coarse:min-h-12" variant="card" size="sm" label={props.t("devices-fw-bootloader")}
                    accessibilityLabel={`${props.t("devices-fw-bootloader")}: ${row().id}`} disabled={disabled()} onPress={() => void pick(item())} />
                )}</If>
                <Button testID={`fw-dfu-exit-${row().id}`} class="pointer-coarse:min-h-12" size="sm" variant="warning" label={props.t("devices-fw-usb-exit")} disabled={disabled()}
                  accessibilityLabel={`${props.t("devices-fw-usb-exit")}: ${row().id}`} onPress={() => void reboot({ id: row().id, label: row().id })} />
              </View>
            </View>
          )}
        </Each>
        <Each of={devices().ports} key={port => port.id}>
          {(port) => (
            <View class="gap-2 border-t border-border pt-3">
              <Text class="font-medium">{firmwareMethodLabel("openDfu", props.t)} · {port().port ?? port().id}</Text>
              <If when={port().port && port().port !== port().id}><CardDescription>{port().id}</CardDescription></If>
              <Each of={port().boards} key={serialId}>
                {(row) => (
                  <View class="flex-row flex-wrap items-center gap-2">
                    <Text class="min-w-32 flex-1 text-(length:--type-sm)">{row().boardId ?? props.t("devices-fw-unknown-board")}</Text>
                    <Button testID={serialId(row())} class="pointer-coarse:min-h-12" size="sm" icon="folder" disabled={disabled()} onPress={() => void pick(row())}
                      label={props.t("devices-fw-usb-hex")}
                      accessibilityLabel={`${props.t("devices-fw-usb-hex")}: ${port().port ?? port().id} · ${row().boardId ?? props.t("devices-fw-unknown-board")}`} />
                  </View>
                )}
              </Each>
            </View>
          )}
        </Each>
        <If when={devices().ports.length > 0}><CardDescription>{props.t("devices-fw-usb-opendfu")}</CardDescription></If>
        <Each of={devices().serial} key={serialId}>
          {(row) => (
            <View class="gap-2 border-t border-border pt-3">
              <Text class="font-medium">{firmwareMethodLabel(row().method, props.t)} · {row().boardId ?? props.t("devices-fw-unknown-board")}</Text>
              <CardDescription>{props.labelFor(row())}</CardDescription>
              <Button testID={serialId(row())} class="self-start pointer-coarse:min-h-12" size="sm" icon="folder" disabled={disabled()} onPress={() => void pick(row())}
                label={props.t("firmware-update-local_file")} accessibilityLabel={`${props.t("firmware-update-local_file")}: ${props.labelFor(row())}`} />
            </View>
          )}
        </Each>
        <Each of={devices().direct} key={row => row.id}>
          {(row) => (
            <View class="flex-row flex-wrap items-center gap-2 border-t border-border pt-3">
              <View class="min-w-32 flex-1 gap-1">
                <Text class="font-medium">{props.t("devices-direct-usb")}</Text>
                <CardDescription>{row().label}</CardDescription>
              </View>
              <If when={row().target}><EnterDfu device={row()} /></If>
            </View>
          )}
        </Each>
        <If when={props.onOpenLegacySerialTool}>
          <Button testID="fw-serial-tool" size="sm" class="self-start pointer-coarse:min-h-12" variant="ghost" icon="usb" label={props.t("devices-fw-usb-tool")}
            disabled={disabled()} onPress={() => props.onOpenLegacySerialTool?.()} />
        </If>
        <If when={devices().actions.length > 0}>
          <Collapsible label={props.t("devices-fw-usb-dfu-section")} open={dfuOpen()} onOpenChange={event => dfuOpen.set(event.open)}
            class="border-t border-border pt-2">
            <If when={dfuOpen()}>
              <Each of={devices().actions} key={row => `${row.target && "receiver" in row.target ? "receiver" : "tracker"}:${row.id}`}>
                {(row) => (
                  <View class="flex-row flex-wrap items-center gap-2">
                    <Text class="min-w-32 flex-1 text-(length:--type-sm)">{row().label}</Text>
                    <EnterDfu device={row()} />
                  </View>
                )}
              </Each>
            </If>
          </Collapsible>
        </If>
      </If>
      <If when={review()}>
        {(items) => <FirmwareReviewDialog items={items()} controller={props.controller} metadata={props.metadata} t={props.t} labelFor={props.labelFor}
          onBatchStarted={(status) => {
            if (!disposed) {
              const image = items()[0];
              if (image) batchImage.set(`${image.candidate.boardId ?? props.t("devices-fw-unknown-board")} · ${image.imageName}`);
            }
            updateBatch(status);
          }}
          onSubmitting={value => {
            if (disposed && !value) closeReview(false);
            else submitting.set(value);
          }}
          onClose={closeReview} />}
      </If>
    </Card>
  );
}
