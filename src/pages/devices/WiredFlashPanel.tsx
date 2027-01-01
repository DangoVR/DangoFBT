import { cleanup, computed, effect, LayoutAnimation, reduceMotion, signal, Text, untracked, View } from "nsh";
import type { DeviceMetadata, Translate } from "../../store/types";
import type {
  DeviceManagementController,
  DfuTarget,
  FirmwareCandidateSnapshot,
  FirmwareJobState,
  RemoteFirmwareArtifact,
  RemoteFirmwareChannel,
  RemoteFirmwareVersion,
  Uf2BatchState,
} from "../../store/deviceManagement";
import { AlertDialog, Badge, Button, Card, CardDescription, CardTitle, Collapsible, Icon, IconButton, Progress, Select, StatusDot, Tabs, Tooltip } from "../../ui";
import {
  discardImage,
  firmwareFailureMessage,
  firmwareFileName,
  firmwareMethodLabel,
  FirmwareReviewDialog,
  firmwareSize,
  firmwareTargetId,
  sameFirmwareRoute,
  type FirmwareReviewItem,
} from "./FirmwareReviewDialog";
import { inferBoardFamilyFromTarget, matchWiredArtifacts } from "./wiredBoardMatching";
import { createDevicesWorkspaceState, type FirmwareWorkspaceState } from "./workspaceState";

export interface WiredFlashPanelProps {
  controller: DeviceManagementController;
  workspaceState?: FirmwareWorkspaceState;
  active?: boolean;
  metadata?: DeviceMetadata;
  initialTargetId?: string | null;
  onInitialTargetConsumed?: () => void;
  t: Translate;
  labelFor: (candidate: FirmwareCandidateSnapshot) => string;
  labelForTracker?: (id: string) => string;
  pickFirmwareFiles: (multi: boolean) => Promise<readonly string[]>;
  onOpenLegacySerialTool?: () => void;
}

type WiredFlowMode = "single" | "batch";
type DfuAction = {
  id: string;
  label: string;
  role: "receiver" | "tracker";
  exactBoardTarget: string | null;
  target?: DfuTarget;
};
type DfuPort = { id: string; port?: string; boards: FirmwareCandidateSnapshot[] };
type Volume = {
  id: string;
  board: string | null;
  application?: FirmwareCandidateSnapshot;
  bootloader?: FirmwareCandidateSnapshot;
  batch?: FirmwareCandidateSnapshot;
};
type ReadyDevice =
  | { readonly kind: "uf2"; readonly key: string; readonly title: string; readonly subtitle: string; readonly volume: Volume }
  | { readonly kind: "openDfu"; readonly key: string; readonly title: string; readonly subtitle: string; readonly port: DfuPort }
  | { readonly kind: "espSerial"; readonly key: string; readonly title: string; readonly subtitle: string; readonly candidate: FirmwareCandidateSnapshot };

const WIRED_CHANNELS: readonly RemoteFirmwareChannel[] = ["release", "trackerCi", "receiverCi"];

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
  const controller = props.controller;
  const workspaceState = props.workspaceState ?? createDevicesWorkspaceState().firmware;
  const flowMode = signal<WiredFlowMode>("single");
  const selectedKey = signal<string | null>(null);
  const selectedVariantUrl = signal<string | null>(null);
  const showAlternatives = signal(false);
  const advancedOpen = signal(false);
  const review = signal<readonly FirmwareReviewItem[] | null>(null);
  const submitting = signal(false);
  const pending = signal(false);
  const downloading = signal(false);
  const error = signal("");
  const notice = signal("");
  const waitingDfu = signal<string | null>(null);
  const batch = signal<Uf2BatchState | null>(null);
  const batchImage = signal("");
  const stopping = signal(false);

  const channel = signal<RemoteFirmwareChannel>("release");
  const versions = signal<readonly RemoteFirmwareVersion[] | null>(null);
  const version = signal<RemoteFirmwareVersion | null>(null);
  const artifacts = signal<readonly RemoteFirmwareArtifact[] | null>(null);
  const loadingRelease = signal(false);
  const releaseError = signal("");

  const active = () => batch()?.active === true;
  const disabled = () => pending() || downloading() || active() || stopping() || !!review();
  const message = (cause: unknown) => firmwareFailureMessage(cause instanceof Error ? cause.message : String(cause), props.t);
  let disposed = false;
  let polling = false;

  const knownBoardTargets = computed(() => {
    const map = new Map<string, string>();
    for (const candidate of controller.firmwareCandidates()) {
      if (candidate.boardId && candidate.method === "esbOta") {
        map.set(firmwareTargetId(candidate), candidate.boardId);
      }
    }
    return map;
  });

  const devices = computed(() => {
    const snapshot = props.controller.snapshot();
    const actions: DfuAction[] = [];
    const volumes = new Map<string, Volume>();
    const ports = new Map<string, DfuPort>();
    const direct = new Map<string, DfuAction>();
    const targetsMap = knownBoardTargets();

    for (const receiver of snapshot?.receivers ?? []) {
      if (!receiver.online || !receiver.capabilities.actions.enterDfu) continue;
      const serial = receiver.serial;
      const meta = (receiver.dongleId ? props.metadata?.dongles[receiver.dongleId] : undefined)
        ?? props.metadata?.dongles[serial];
      const exact = targetsMap.get(serial) ?? meta?.boardTarget?.trim() ?? null;
      actions.push({
        id: serial,
        label: props.t("devices-fw-usb-receiver", { serial }),
        role: "receiver",
        exactBoardTarget: exact,
        target: { receiver: { serial } },
      });
    }
    for (const row of snapshot?.trackers ?? []) {
      if (!row.online || !row.target) continue;
      const label = props.labelForTracker?.(row.persistentId) || props.t("devices-fw-usb-tracker", { id: row.persistentId });
      const meta = props.metadata?.trackers[row.persistentId];
      const exact = targetsMap.get(row.persistentId) ?? meta?.boardTarget?.trim() ?? null;
      if ("directSerial" in row.target) {
        const usb = row.target.directSerial;
        direct.set(usb.identity, {
          id: row.persistentId,
          label: `${label} · ${usb.portId}`,
          role: "tracker",
          exactBoardTarget: exact,
          target: row.capabilities.enterDfu.uf2 ? { tracker: row.target } : undefined,
        });
      } else if ("wireless" in row.target && row.capabilities.enterDfu.uf2) {
        actions.push({
          id: row.persistentId,
          label,
          role: "tracker",
          exactBoardTarget: exact,
          target: { tracker: row.target },
        });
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
          id: usb.identity,
          label: `${props.t("devices-fw-usb-tracker", { id: usb.identity })} · ${usb.portId}`,
          role: "tracker",
          exactBoardTarget: props.metadata?.trackers[usb.identity]?.boardTarget?.trim() ?? null,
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
      actions,
      volumes: Array.from(volumes.values()),
      ports: Array.from(ports.values()),
      serial,
      direct: Array.from(direct.values()),
      empty: !volumes.size && !ports.size && !serial.length && !direct.size,
    };
  });

  const readyDevices = computed<readonly ReadyDevice[]>(() => {
    const list: ReadyDevice[] = [];
    for (const volume of devices().volumes) {
      if (flowMode() === "batch" && !volume.batch) continue;
      list.push({
        kind: "uf2",
        key: `uf2:${volume.id}`,
        title: `${firmwareMethodLabel("uf2Single", props.t)} · ${volume.board ?? props.t("devices-fw-unknown-board")}`,
        subtitle: volume.id,
        volume,
      });
    }
    if (flowMode() === "single") {
      for (const port of devices().ports) {
        list.push({
          kind: "openDfu",
          key: `opendfu:${port.id}`,
          title: `${firmwareMethodLabel("openDfu", props.t)} · ${port.port ?? port.id}`,
          subtitle: port.port && port.port !== port.id ? port.id : (port.boards[0]?.boardId ?? ""),
          port,
        });
      }
      for (const row of devices().serial) {
        const id = firmwareTargetId(row);
        list.push({
          kind: "espSerial",
          key: `serial:${id}`,
          title: `${firmwareMethodLabel(row.method, props.t)} · ${row.boardId ?? props.t("devices-fw-unknown-board")}`,
          subtitle: props.labelFor(row),
          candidate: row,
        });
      }
    }
    return list;
  });

  let consumedInitialTarget: string | null = null;
  effect(() => {
    const id = props.initialTargetId;
    if (!id) {
      consumedInitialTarget = null;
      return;
    }
    if (id === consumedInitialTarget) return;
    const match = readyDevices().find((entry) =>
      entry.key === `uf2:${id}` || entry.key === `opendfu:${id}` || entry.key === `serial:${id}`,
    );
    if (!match) return;
    consumedInitialTarget = id;
    untracked(() => {
      selectedKey.set(match.key);
      selectedVariantUrl.set(null);
      showAlternatives.set(false);
      props.onInitialTargetConsumed?.();
    });
  });

  const selectedReady = computed<ReadyDevice | null>(() => {
    const list = readyDevices();
    if (!list.length) return null;
    const currentKey = selectedKey();
    return list.find((entry) => entry.key === currentKey) ?? list[0];
  });

  let prevReadyCount = readyDevices().length;
  effect(() => {
    const count = readyDevices().length;
    if (count > prevReadyCount && waitingDfu()) {
      waitingDfu.set(null);
    }
    prevReadyCount = count;
  });

  const selectedOnlineCandidate = computed<FirmwareCandidateSnapshot | null>(() => {
    const target = selectedReady();
    if (!target) return null;
    if (target.kind === "uf2") {
      return flowMode() === "batch"
        ? (target.volume.batch ?? null)
        : (target.volume.application ?? null);
    }
    if (target.kind === "openDfu") {
      return target.port.boards[0] ?? null;
    }
    return null;
  });

  const onlineMatch = computed(() => {
    const candidate = selectedOnlineCandidate();
    const list = artifacts();
    if (!candidate || !list?.length) return null;
    return matchWiredArtifacts(candidate, list, workspaceState.preDfuMemory());
  });

  async function loadOnlineRelease(targetChannel: RemoteFirmwareChannel, silentError: boolean) {
    if (loadingRelease()) return;
    loadingRelease.set(true);
    releaseError.set("");
    try {
      const list = await controller.listRemoteVersions(targetChannel);
      if (disposed) return;
      versions.set(list);
      if (list.length > 0) {
        const latest = list[0];
        version.set(latest);
        const files = await controller.listRemoteArtifacts(latest);
        if (!disposed) artifacts.set(files);
      } else {
        version.set(null);
        artifacts.set([]);
      }
    } catch (cause) {
      if (!disposed && !silentError) {
        releaseError.set(message(cause));
      }
    } finally {
      if (!disposed) loadingRelease.set(false);
    }
  }

  async function loadVersionArtifacts(next: RemoteFirmwareVersion) {
    if (loadingRelease()) return;
    loadingRelease.set(true);
    releaseError.set("");
    try {
      version.set(next);
      const files = await controller.listRemoteArtifacts(next);
      if (!disposed) artifacts.set(files);
    } catch (cause) {
      if (!disposed) releaseError.set(message(cause));
    } finally {
      if (!disposed) loadingRelease.set(false);
    }
  }

  let autoCheckedRelease = false;
  effect(() => {
    if (!(props.active ?? true) || autoCheckedRelease || versions() !== null || loadingRelease()) return;
    autoCheckedRelease = true;
    queueMicrotask(() => {
      if (!disposed) void loadOnlineRelease("release", true);
    });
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
    const prev = batch();
    if (!prev && !status?.active) return;
    if (status?.active && flowMode() !== "batch") {
      flowMode.set("batch");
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
    if (accepted) workspaceState.preDfuMemory.set(null);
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

  async function stageOnlineArtifact(candidate: FirmwareCandidateSnapshot, artifact: RemoteFirmwareArtifact) {
    if (disabled()) return;
    downloading.set(true);
    error.set("");
    notice.set("");
    try {
      const downloaded = await controller.downloadRemoteFirmware(artifact);
      if (disposed || active() || !current(candidate)) return;
      const expectedExt = candidate.method === "openDfu" ? ".hex" : ".uf2";
      const matchingExt = downloaded.filter((entry) => entry.name.toLowerCase().endsWith(expectedExt));
      const stem = artifact.name.replace(/\.(uf2|hex|bin|zip)$/i, "").toLowerCase();
      const file =
        matchingExt.find((entry) => entry.name.toLowerCase().includes(stem))
        ?? matchingExt[0]
        ?? downloaded[0];
      if (!file) {
        error.set(props.t("devices-fw-prepare-error"));
        return;
      }
      const imageRef = await controller.stageLocalFirmware(candidate, file.path);
      if (disposed || active() || !current(candidate)) {
        discardImage(controller, imageRef);
        return;
      }
      review.set([{
        candidate,
        imageRef,
        source: channel() === "release" ? "release" : "ci",
        imageName: file.name || artifact.name,
        provenance: file.provenance,
        sha256: file.sha256,
      }]);
    } catch (cause) {
      if (!disposed) error.set(`${props.t("devices-fw-prepare-error")} ${message(cause)}`);
    } finally {
      if (!disposed) downloading.set(false);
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
        const ignoredVolumeIds = devices().volumes.map((volume) => volume.id);
        await props.controller.enterDfu(action.target);
        if (!disposed) {
          workspaceState.preDfuMemory.set({
            recordedAtMs: Date.now(),
            boardFamilyHint: inferBoardFamilyFromTarget(action.exactBoardTarget),
            exactBoardTarget: action.exactBoardTarget,
            role: action.role,
            label: action.label,
            ignoredVolumeIds,
          });
          waitingDfu.set(action.label);
        }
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
      <Button
        testID={`fw-dfu-enter-${row.device.id}`}
        class="pointer-coarse:min-h-12"
        size="sm"
        variant="warning"
        label={props.t("devices-fw-usb-enter")}
        disabled={disabled()}
        accessibilityLabel={`${props.t("devices-fw-usb-enter")}: ${row.device.label}`}
        onPress={() => void reboot(row.device)}
      />
    );
  }

  const onlineActions = computed(() => [...devices().direct, ...devices().actions].filter((row) => Boolean(row.target)));

  return (
    <View testID="fw-wired" class="min-w-0 gap-4">
      <If when={error()}><Text testID="fw-wired-error" role="alert" class="text-(length:--type-sm) text-destructive">{error()}</Text></If>
      <If when={notice()}><CardDescription accessibilityLiveRegion="polite">{notice()}</CardDescription></If>

      {/* Step 3 promoted to top whenever UF2 batch pipeline is running or finished */}
      <If when={batch()}>
        {(status) => (
          <Card testID="fw-wired-step3" class="gap-3 border-primary/50">
            <View class="gap-2" testID="fw-batch-status">
              <View class="flex-row flex-wrap items-center justify-between gap-2">
                <View class="min-w-0 flex-1 flex-row items-center gap-2">
                  <StatusDot status={status().active ? "info" : status().state === "cancelled" || status().state === "complete" ? "ok" : "warning"} />
                  <CardTitle class="min-w-0 shrink">{props.t("devices-fw-wired-step3")}</CardTitle>
                </View>
                <If when={status().active} else={(
                  <IconButton
                    testID="fw-batch-dismiss"
                    size="sm"
                    icon="close"
                    class="pointer-coarse:min-h-12 pointer-coarse:min-w-12"
                    accessibilityLabel={props.t("devices-dismiss")}
                    tooltip={<Tooltip label={props.t("devices-dismiss")} />}
                    onPress={() => batch.set(null)}
                  />
                )}>
                  <Button testID="fw-batch-stop" class="pointer-coarse:min-h-12" variant="destructive" label={props.t("devices-fw-batch-stop")}
                    busy={stopping()} onPress={() => void stopBatch()} />
                </If>
              </View>
              <Text class="font-medium text-foreground">{firmwareMethodLabel("uf2Batch", props.t)} · {batchLabel(status().state, props.t)}</Text>
              <If when={status().active && batchImage()}><CardDescription>{batchImage()}</CardDescription></If>
              <If when={transfer()}>
                {(progress) => <Progress value={progress().percent ?? 0} indeterminate={progress().percent === null} accessibilityLabel={props.t("devices-fw-batch-writing")} />}
              </If>
              <If when={status().active}>
                <CardDescription>{props.t("devices-fw-wired-batch-next")}</CardDescription>
                <CardDescription>{props.t("devices-fw-batch-safety")}</CardDescription>
              </If>
            </View>
          </Card>
        )}
      </If>

      <If when={!active()}>
        {/* Step 1: Connect & enter update mode */}
        <Card testID="fw-wired-step1" class="gap-3">
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <View class="flex-row items-center gap-2">
              <Icon name="usb" tone="primary" size={18} />
              <CardTitle>{props.t("devices-fw-wired-step1")}</CardTitle>
            </View>
            <Tabs<WiredFlowMode>
              testID="fw-wired-flow-mode"
              size="sm"
              value={flowMode()}
              options={[
                { value: "single", label: props.t("devices-fw-wired-mode-single"), testID: "fw-wired-mode-single", disabled: disabled() },
                { value: "batch", label: props.t("devices-fw-wired-mode-batch"), testID: "fw-wired-mode-batch", disabled: disabled() },
              ]}
              onChange={({ value }) => {
                if (!reduceMotion()) LayoutAnimation.configureNext(LayoutAnimation.create(160, "easeInEaseOut", "opacity"));
                flowMode.set(value);
                if (value === "single" && !active()) batch.set(null);
                selectedVariantUrl.set(null);
              }}
            />
          </View>

          <If when={waitingDfu()}>
            {(deviceLabel) => (
              <View testID="fw-wired-waiting" class="flex-row items-start gap-2 rounded-lg bg-primary/10 p-3">
                <Icon name="usb" tone="primary" size={16} class="mt-0.5 shrink-0" />
                <Text accessibilityLiveRegion="polite" class="min-w-0 flex-1 text-(length:--type-sm) text-foreground">
                  {props.t("devices-fw-wired-waiting-dfu", { device: deviceLabel() })}
                </Text>
              </View>
            )}
          </If>

          <View class="gap-2">
            <Text class="text-(length:--type-sm) font-semibold text-foreground">{props.t("devices-fw-wired-ready-devices")}</Text>
            <If when={readyDevices().length > 0} else={(
              <View class="gap-1.5 rounded-lg border border-border bg-secondary/40 p-3">
                <CardDescription testID="fw-usb-empty">{props.t("devices-fw-usb-empty")}</CardDescription>
                <CardDescription>{props.t("devices-fw-wired-physical-hint")}</CardDescription>
              </View>
            )}>
              <View class="gap-2">
                <Each of={readyDevices()} key={(item) => item.key}>
                  {(item) => {
                    const isSelected = () => selectedReady()?.key === item().key;
                    return (
                      <Button
                        testID={`fw-wired-ready-${item().key}`}
                        variant={isSelected() ? "secondary" : "card"}
                        class={`h-auto w-full justify-start gap-2.5 rounded-lg border p-3 pointer-coarse:min-h-12 ${
                          isSelected() ? "border-primary bg-primary/10" : "border-border"
                        }`}
                        onPress={() => {
                          selectedKey.set(item().key);
                          selectedVariantUrl.set(null);
                          showAlternatives.set(false);
                        }}
                      >
                        <StatusDot status="ok" />
                        <View class="min-w-0 flex-1 gap-0.5">
                          <Text class="text-(length:--type-sm) font-semibold text-foreground">{item().title}</Text>
                          <If when={item().subtitle}>
                            <CardDescription>{item().subtitle}</CardDescription>
                          </If>
                        </View>
                        <If when={isSelected()}>
                          <Icon name="check" size={16} tone="primary" />
                        </If>
                      </Button>
                    );
                  }}
                </Each>
              </View>
            </If>
          </View>

          <If when={onlineActions().length > 0}>
            <View class="gap-2 border-t border-border pt-3">
              <Text class="text-(length:--type-sm) font-semibold text-foreground">{props.t("devices-fw-wired-online-devices")}</Text>
              <Each of={onlineActions()} key={(row) => `${row.role}:${row.id}:${row.label}`}>
                {(row) => (
                  <View class="flex-row flex-wrap items-center justify-between gap-2 rounded-md border border-border/70 bg-background/60 px-3 py-2">
                    <Text class="min-w-32 flex-1 text-(length:--type-sm) text-foreground">{row().label}</Text>
                    <If when={row().target}><EnterDfu device={row()} /></If>
                  </View>
                )}
              </Each>
            </View>
          </If>
        </Card>

        {/* Step 2: Choose firmware (Online auto-match + Local file + Advanced options) */}
        <Card testID="fw-wired-step2" class="gap-3">
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <CardTitle>{props.t("devices-fw-wired-step2")}</CardTitle>
            <If when={version()}>
              {(v) => <Badge status="info" label={props.t("devices-fw-latest-release", { version: v().name })} />}
            </If>
          </View>

          <If when={selectedReady()} else={(
            <CardDescription>{props.t("devices-fw-wired-no-target")}</CardDescription>
          )}>
            {(target) => (
              <View class="gap-3">
                <If when={target().kind === "openDfu"}>
                  <CardDescription>{props.t("devices-fw-usb-opendfu")}</CardDescription>
                </If>

                <If when={loadingRelease()}>
                  <CardDescription>{props.t("devices-fw-wired-release-loading")}</CardDescription>
                </If>
                <If when={releaseError()}>
                  <Text role="alert" class="text-(length:--type-sm) text-destructive">{releaseError()}</Text>
                </If>

                {/* Online release match block */}
                <If when={(() => {
                  const candidate = selectedOnlineCandidate();
                  const result = onlineMatch();
                  return candidate && result?.kind === "unique" ? { candidate, result } : null;
                })()}>
                  {(entry) => (
                    <View class="gap-2 rounded-lg border border-primary/40 bg-primary/5 p-3">
                      <View class="flex-row flex-wrap items-center justify-between gap-2">
                        <View class="min-w-0 flex-1 gap-0.5">
                          <Text class="font-semibold text-foreground">{entry().result.option.artifact.name}</Text>
                          <CardDescription>{entry().result.option.variantLabel} · {firmwareSize(entry().result.option.artifact.size)}</CardDescription>
                        </View>
                        <Button
                          testID="fw-wired-online-match"
                          variant="primary"
                          size="sm"
                          icon="download"
                          class="pointer-coarse:min-h-12"
                          label={props.t("devices-fw-wired-online-match")}
                          busy={downloading()}
                          disabled={disabled()}
                          onPress={() => void stageOnlineArtifact(entry().candidate, entry().result.option.artifact)}
                        />
                      </View>
                      <If when={entry().result.fromPreDfuMemory && entry().result.memoryDeviceLabel ? entry().result.memoryDeviceLabel : null}>
                        {(deviceLabel) => (
                          <Badge status="ok" label={props.t("devices-fw-wired-pre-dfu-matched", { device: deviceLabel() })} />
                        )}
                      </If>
                      <If when={entry().result.alternatives.length > 0}>
                        <Collapsible
                          open={showAlternatives()}
                          onOpenChange={(e) => showAlternatives.set(e.open)}
                          label={props.t("devices-fw-more-sources")}
                        >
                          <View class="gap-1.5">
                            <Each of={entry().result.alternatives} key={(opt) => opt.artifact.url}>
                              {(opt) => (
                                <View class="flex-row flex-wrap items-center justify-between gap-2 rounded-md border border-border bg-background/60 p-2">
                                  <View class="min-w-0 flex-1 gap-0.5">
                                    <Text class="text-(length:--type-sm) font-medium text-foreground">{opt().variantLabel}</Text>
                                    <CardDescription>{opt().artifact.name}</CardDescription>
                                  </View>
                                  <Button
                                    size="sm"
                                    variant="secondary"
                                    icon="download"
                                    class="pointer-coarse:min-h-12"
                                    label={props.t("devices-fw-download-use")}
                                    busy={downloading()}
                                    disabled={disabled()}
                                    onPress={() => void stageOnlineArtifact(entry().candidate, opt().artifact)}
                                  />
                                </View>
                              )}
                            </Each>
                          </View>
                        </Collapsible>
                      </If>
                    </View>
                  )}
                </If>
                <If when={(() => {
                  const candidate = selectedOnlineCandidate();
                  const result = onlineMatch();
                  return candidate && result?.kind === "variants" ? { candidate, result } : null;
                })()}>
                  {(entry) => {
                    const chosenOpt = () =>
                      entry().result.options.find((opt) => opt.artifact.url === selectedVariantUrl()) ?? null;
                    return (
                      <View testID="fw-wired-variant-list" class="gap-2 rounded-lg border border-warning/50 bg-warning/5 p-3">
                        <Text class="text-(length:--type-sm) font-medium text-foreground">
                          {props.t("devices-fw-wired-select-variant", { board: entry().result.boardFamily })}
                        </Text>
                        <View class="gap-1.5">
                          <Each of={entry().result.options} key={(opt) => opt.artifact.url}>
                            {(opt) => {
                              const picked = () => selectedVariantUrl() === opt().artifact.url;
                              return (
                                <Button
                                  variant={picked() ? "secondary" : "card"}
                                  class={`h-auto w-full justify-between gap-2 rounded-md border p-2.5 pointer-coarse:min-h-12 ${
                                    picked() ? "border-primary bg-primary/10" : "border-border"
                                  }`}
                                  onPress={() => selectedVariantUrl.set(opt().artifact.url)}
                                >
                                  <View class="min-w-0 flex-1 gap-0.5">
                                    <Text class="text-(length:--type-sm) font-semibold text-foreground">{opt().variantLabel}</Text>
                                    <CardDescription>{opt().artifact.name} · {firmwareSize(opt().artifact.size)}</CardDescription>
                                  </View>
                                  <If when={picked()}><Icon name="check" size={16} tone="primary" /></If>
                                </Button>
                              );
                            }}
                          </Each>
                        </View>
                        <Button
                          testID="fw-wired-online-match"
                          variant="primary"
                          size="sm"
                          icon="download"
                          class="self-start pointer-coarse:min-h-12"
                          label={props.t("devices-fw-wired-online-match")}
                          busy={downloading()}
                          disabled={disabled() || !chosenOpt()}
                          onPress={() => {
                            const picked = chosenOpt();
                            if (picked) void stageOnlineArtifact(entry().candidate, picked.artifact);
                          }}
                        />
                      </View>
                    );
                  }}
                </If>

                {/* Local file picker matching the selected device and mode */}
                <View class="flex-row flex-wrap items-center gap-2">
                  <If when={(() => {
                    const current = target();
                    return current.kind === "uf2" ? current.volume : null;
                  })()}>
                    {(row) => (
                      <>
                        <If when={flowMode() === "single" ? row().application : null}>
                          {(item) => (
                            <Button testID={`fw-single-pick-${row().id}`} class="pointer-coarse:min-h-12" size="sm" icon="folder"
                              label={props.t("devices-fw-usb-single")}
                              accessibilityLabel={`${props.t("devices-fw-usb-single")}: ${row().id}`}
                              disabled={disabled()} onPress={() => void pick(item())} />
                          )}
                        </If>
                        <If when={flowMode() === "single" && !row().application && row().bootloader ? row().bootloader : null}>
                          {(item) => (
                            <Button testID={`fw-bootloader-pick-${row().id}`} class="pointer-coarse:min-h-12" variant="primary" size="sm" icon="folder"
                              label={props.t("devices-fw-bootloader")}
                              accessibilityLabel={`${props.t("devices-fw-bootloader")}: ${row().id}`}
                              disabled={disabled()} onPress={() => void pick(item())} />
                          )}
                        </If>
                        <If when={flowMode() === "batch" ? row().batch : null}>
                          {(item) => (
                            <Button testID={`fw-batch-pick-${row().id}`} class="pointer-coarse:min-h-12" size="sm" variant="primary" icon="folder"
                              label={props.t("devices-fw-usb-batch")}
                              accessibilityLabel={`${props.t("devices-fw-usb-batch")}: ${row().id}`}
                              disabled={disabled()} onPress={() => void pick(item())} />
                          )}
                        </If>
                      </>
                    )}
                  </If>
                  <If when={(() => {
                    const current = target();
                    return current.kind === "openDfu" ? current.port : null;
                  })()}>
                    {(port) => (
                      <Each of={port().boards} key={serialId}>
                        {(row) => (
                          <Button
                            testID={serialId(row())}
                            class="pointer-coarse:min-h-12"
                            size="sm"
                            icon="folder"
                            disabled={disabled()}
                            label={`${props.t("devices-fw-usb-hex")} (${row().boardId ?? props.t("devices-fw-unknown-board")})`}
                            accessibilityLabel={`${props.t("devices-fw-usb-hex")}: ${port().port ?? port().id} · ${row().boardId ?? props.t("devices-fw-unknown-board")}`}
                            onPress={() => void pick(row())}
                          />
                        )}
                      </Each>
                    )}
                  </If>
                  <If when={(() => {
                    const current = target();
                    return current.kind === "espSerial" ? current.candidate : null;
                  })()}>
                    {(row) => (
                      <Button
                        testID={serialId(row())}
                        class="pointer-coarse:min-h-12"
                        size="sm"
                        icon="folder"
                        disabled={disabled()}
                        label={props.t("firmware-update-local_file")}
                        accessibilityLabel={`${props.t("firmware-update-local_file")}: ${props.labelFor(row())}`}
                        onPress={() => void pick(row())}
                      />
                    )}
                  </If>
                </View>
              </View>
            )}
          </If>

          {/* Layer 2 visible disclosure: Advanced options */}
          <Collapsible
            testID="fw-wired-advanced"
            open={advancedOpen()}
            onOpenChange={(event) => advancedOpen.set(event.open)}
            label={props.t("devices-fw-advanced-options")}
            class="border-t border-border pt-2"
          >
            <View class="gap-3">
              <View class="flex-row flex-wrap items-center gap-2">
                <Select
                  testID="fw-wired-channel"
                  class="min-w-40 flex-1"
                  accessibilityLabel={props.t("devices-fw-channel")}
                  value={channel()}
                  disabled={loadingRelease() || disabled()}
                  items={WIRED_CHANNELS.map((value) => ({ value, title: props.t(`devices-fw-channel-${value}`) }))}
                  onChange={({ value }) => {
                    const next = WIRED_CHANNELS.find((entry) => entry === value);
                    if (next && next !== channel()) {
                      channel.set(next);
                      selectedVariantUrl.set(null);
                      void loadOnlineRelease(next, false);
                    }
                  }}
                />
                <Button
                  size="sm"
                  class="pointer-coarse:min-h-12"
                  label={props.t("devices-fw-check")}
                  busy={loadingRelease()}
                  disabled={disabled()}
                  onPress={() => void loadOnlineRelease(channel(), false)}
                />
              </View>
              <If when={versions()?.length}>
                <Select
                  testID="fw-wired-version"
                  accessibilityLabel={props.t("devices-fw-version")}
                  value={String(version()?.id ?? "")}
                  disabled={loadingRelease() || disabled()}
                  items={(versions() ?? []).map((item, index) => ({
                    value: String(item.id),
                    title: [item.name, item.publishedAt?.slice(0, 10), index === 0 && props.t("firmware_tool-select_source-latest")]
                      .filter(Boolean)
                      .join(" · "),
                  }))}
                  onChange={({ value }) => {
                    const next = versions()?.find((item) => String(item.id) === value);
                    if (next) {
                      selectedVariantUrl.set(null);
                      void loadVersionArtifacts(next);
                    }
                  }}
                />
              </If>
              <View class="flex-row flex-wrap gap-2">
                <Each of={devices().volumes} key={(row) => row.id}>
                  {(row) => {
                    const multi = () => devices().volumes.length > 1;
                    const suffix = () => (multi() ? ` · ${row().id}` : "");
                    return (
                      <>
                        <If when={row().bootloader && (flowMode() !== "single" || Boolean(row().application) || selectedReady()?.key !== `uf2:${row().id}`) ? row().bootloader : null}>
                          {(item) => (
                            <Button testID={`fw-bootloader-pick-${row().id}`} class="pointer-coarse:min-h-12" variant="card" size="sm"
                              label={`${props.t("devices-fw-bootloader")}${suffix()}`}
                              accessibilityLabel={`${props.t("devices-fw-bootloader")}: ${row().id}`}
                              disabled={disabled()} onPress={() => void pick(item())} />
                          )}
                        </If>
                        <Button testID={`fw-dfu-exit-${row().id}`} class="pointer-coarse:min-h-12" size="sm" variant="warning"
                          label={`${props.t("devices-fw-usb-exit")}${suffix()}`} disabled={disabled()}
                          accessibilityLabel={`${props.t("devices-fw-usb-exit")}: ${row().id}`}
                          onPress={() => void reboot({ id: row().id, label: row().id, role: "tracker", exactBoardTarget: null })} />
                      </>
                    );
                  }}
                </Each>
                <If when={props.onOpenLegacySerialTool}>
                  <Button testID="fw-serial-tool" size="sm" class="pointer-coarse:min-h-12" variant="ghost" icon="usb"
                    label={props.t("devices-fw-usb-tool")} disabled={disabled()} onPress={() => props.onOpenLegacySerialTool?.()} />
                </If>
              </View>
            </View>
          </Collapsible>
        </Card>
      </If>

      <If when={review()}>
        {(items) => (
          <FirmwareReviewDialog
            items={items()}
            controller={props.controller}
            metadata={props.metadata}
            t={props.t}
            labelFor={props.labelFor}
            onBatchStarted={(status) => {
              if (!disposed) {
                workspaceState.preDfuMemory.set(null);
                const image = items()[0];
                if (image) batchImage.set(`${image.candidate.boardId ?? props.t("devices-fw-unknown-board")} · ${image.imageName}`);
              }
              updateBatch(status);
            }}
            onSubmitting={value => {
              if (disposed && !value) closeReview(false);
              else submitting.set(value);
            }}
            onClose={closeReview}
          />
        )}
      </If>
    </View>
  );
}
