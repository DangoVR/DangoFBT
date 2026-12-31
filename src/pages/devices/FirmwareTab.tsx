import { cleanup, computed, effect, ErrorBoundary, Scroll, signal, Text, untracked, View, windowSize, type ScrollRef, type ViewRef, type ViewStyle } from "nsh";
import { FileDialog } from "nsh/desktop";
import { getPlatformCapabilities } from "../../lib/platformCapabilities";
import {
  firmwarePluginPanels,
  hasFirmwarePluginForMethod,
  type PluginFirmwarePanelContext,
} from "../../lib/plugins";
import { defaultTrackerName, hidTrackerShortId } from "../../lib/trackerDisplay";
import type {
  DeviceManagementController,
  FirmwareCandidateSnapshot,
  FirmwareJobState,
  FirmwareMethod,
  UnifiedFirmwareJob,
} from "../../store/deviceManagement";
import { persistentTrackerId, type DeviceMetadata, type TrackerSummary, type Translate } from "../../store/types";
import { Badge, Button, Card, CardDescription, CardTitle, Icon, Progress } from "../../ui";
import { firmwareFailureMessage, firmwareMethodLabel, firmwareSize, firmwareTargetId } from "./FirmwareReviewDialog";
import { WiredFlashPanel } from "./WiredFlashPanel";
import { WirelessOtaPanel } from "./WirelessOtaPanel";
import { createDevicesWorkspaceState, type FirmwareWorkspaceState } from "./workspaceState";

export interface FirmwareTabProps {
  controller: DeviceManagementController;
  trackers: readonly TrackerSummary[];
  metadata?: DeviceMetadata;
  velocityFor?: (persistentId: string) => number;
  workspaceState?: FirmwareWorkspaceState;
  initialTargetId?: string | null;
  onInitialTargetConsumed?: () => void;
  t: Translate;
  onOpenLegacySerialTool?: () => void;
  pickFirmwareFiles?: (multi: boolean) => Promise<readonly string[]>;
}

const stageKeys = {
  preparing: "devices-fw-batch-preparing",
  activating: "devices-fw-batch-restarting",
  activationUnconfirmed: "devices-fw-activation",
  uf2CopyUnconfirmed: "devices-fw-uf2-unverified",
  complete: "firmware-stage-complete",
  cancelled: "devices-fw-cancelled",
};

function active(state: FirmwareJobState) {
  return state === "preparing" || state === "activating" || (typeof state === "object" && "transferring" in state);
}

function isWiredMethod(method: FirmwareMethod) {
  return method === "uf2Single" || method === "uf2Batch" || method === "openDfu" || method === "espSerial";
}

function radioSerial({ target }: FirmwareCandidateSnapshot) {
  if ("receiver" in target) return target.receiver.serial;
  if ("tracker" in target && "wireless" in target.tracker) return target.tracker.wireless.receiverSerial;
}

function unconfirmed(state: FirmwareJobState) {
  return state === "activationUnconfirmed" || state === "uf2CopyUnconfirmed";
}

function jobProgress(state: FirmwareJobState) {
  if (typeof state === "object" && "transferring" in state) {
    const transfer = state.transferring;
    const total = transfer.totalBytes;
    const percent = transfer.percent ?? (total ? Math.floor(100 * transfer.bytesWritten / total) : null);
    const written = firmwareSize(transfer.bytesWritten);
    const bytes = total === null ? written : `${written} / ${firmwareSize(total)}`;
    return { percent, detail: percent === null ? bytes : `${bytes} · ${percent}%` };
  }
  const percent = state === "preparing" ? null : state === "cancelled" || typeof state === "object" ? 0 : 100;
  return { percent, detail: "" };
}

function JobRow(props: {
  job: UnifiedFirmwareJob; label: string; controller: DeviceManagementController; t: Translate;
  canReconcile: boolean; sharedBatch: boolean;
}) {
  const state = () => props.job.state;
  const warning = () => unconfirmed(state());
  const cancellable = () => active(state()) && props.job.candidate.method !== "espArduinoOta";
  const cancelLabel = () => props.t(props.sharedBatch ? "devices-fw-cancel-batch" : "devices-fw-cancel");
  const stage = computed(() => {
    const value = state();
    return typeof value === "string" ? stageKeys[value] : "failed" in value ? "firmware-stage-failed" : "firmware-stage-uploading";
  });
  const progress = computed(() => jobProgress(state()));
  const pending = signal(false);
  const error = signal("");
  const reason = computed(() => {
    const value = state();
    return typeof value === "object" && "failed" in value ? firmwareFailureMessage(value.failed.reason, props.t) : "";
  });

  async function act() {
    if (pending()) return;
    pending.set(true);
    error.set("");
    try {
      if (props.canReconcile) await props.controller.reconcileFirmwareActivation(props.job.id);
      else if (cancellable()) await props.controller.cancelFirmwareJob(props.job.id);
    } catch (cause) {
      error.set(firmwareFailureMessage(cause instanceof Error ? cause.message : String(cause), props.t));
    } finally {
      pending.set(false);
    }
  }

  return (
    <View testID={`fw-job-${props.job.id}`} class="gap-2 border-t border-border pt-3">
      <View class="flex-row flex-wrap items-center gap-2">
        <Text class="min-w-0 shrink font-medium text-foreground">{props.label}</Text>
        <Badge label={firmwareMethodLabel(props.job.candidate.method, props.t)} />
        <If when={cancellable()}>
          <Button testID={`fw-cancel-${props.job.id}`} class="ml-auto pointer-coarse:min-h-12" size="sm" variant="ghost"
            busy={pending()} label={cancelLabel()} accessibilityLabel={`${cancelLabel()}: ${props.label}`} onPress={() => void act()} />
        </If>
      </View>
      <Progress value={progress().percent ?? 0} indeterminate={progress().percent === null} accessibilityLabel={props.label} />
      <View class="flex-row flex-wrap items-center gap-2">
        <If when={warning()}><Icon name="alert-triangle" size={18} tone="warning-text" /></If>
        <Text class={`min-w-0 shrink text-(length:--type-sm) ${warning() ? "text-warning-text" : reason() ? "text-destructive" : "text-muted-foreground"}`}
          accessibilityLiveRegion="polite">{props.t(stage())}</Text>
        <If when={progress().detail}><CardDescription class="tabular-nums">{progress().detail}</CardDescription></If>
        <If when={props.canReconcile}>
          <Button testID={`fw-reconcile-${props.job.id}`} class="pointer-coarse:min-h-12" size="sm" icon="refresh-cw"
            label={props.t("devices-fw-reconcile")} busy={pending()} onPress={() => void act()} />
        </If>
      </View>
      <If when={reason() || error()}><Text class="text-(length:--type-sm) text-destructive">{error() || reason()}</Text></If>
    </View>
  );
}

type WirelessTracker = { serial: string | null; slot: number; online: boolean };

function awake(row: TrackerSummary) {
  return row.status.kind === "Active" && row.status.status === "Ok";
}

function wifiBatteryEligible(summary?: TrackerSummary) {
  return summary?.batteryPct == null ? undefined : summary.batteryPct >= 0.2;
}

function PluginFirmwarePanelErrorFallback(props: {
  panelId: string;
  error: unknown;
  onReset: () => void;
  t: Translate;
}) {
  return (
    <Card testID={`fw-plugin-error-${props.panelId}`} class="gap-2">
      <Text class="text-(length:--type-xs) text-destructive">
        {props.t("settings-plugins-panel_error", { error: String(props.error) })}
      </Text>
      <Button
        size="sm"
        variant="secondary"
        class="self-start pointer-coarse:min-h-12"
        label={props.t("settings-plugins-panel_retry")}
        onPress={props.onReset}
      />
    </Card>
  );
}

export function FirmwareTab(props: FirmwareTabProps) {
  const capabilities = getPlatformCapabilities();
  const wide = computed(() => windowSize().width >= 1024);
  const controller = props.controller;
  const workspaceState = props.workspaceState ?? createDevicesWorkspaceState().firmware;
  const refreshing = signal(false);
  const discoveryError = signal(false);
  const needsPolling = () => controller.firmwareJobsStale() || controller.hasActiveFirmwareJobs();
  let polling = false;
  let tab: ScrollRef | undefined;
  let queue: ViewRef | undefined;
  let wired: ViewRef | undefined;
  let pendingWiredReveal = false;
  function revealWired() {
    if (wired) {
      pendingWiredReveal = false;
      wired.reveal({ animated: false });
    } else {
      pendingWiredReveal = true;
    }
  }
  const hasEsbPlugin = computed(() => hasFirmwarePluginForMethod("esbOta"));
  const summaries = computed<ReadonlyMap<string, TrackerSummary>>((previous) => {
    const rows = new Map<string, TrackerSummary>();
    let changed = false;
    for (const row of props.trackers) {
      const id = persistentTrackerId(row);
      if (!id || !(id.startsWith("hid:") || id.startsWith("udp:"))) continue;
      const old = previous?.get(id);
      if (!old || old.key.slot !== row.key.slot || old.dongleId !== row.dongleId || awake(old) !== awake(row)
        || (id.startsWith("udp:") && wifiBatteryEligible(old) !== wifiBatteryEligible(row))) changed = true;
      rows.set(id, row);
    }
    return !changed && previous?.size === rows.size ? previous : rows;
  });
  const wirelessTrackers = computed<ReadonlyMap<string, WirelessTracker>>((previous) => {
    const rows = new Map<string, WirelessTracker>();
    for (const [id, row] of summaries()) {
      if (id.startsWith("hid:")) rows.set(id, { serial: row.dongleId ?? null, slot: -1, online: awake(row) });
    }
    for (const row of controller.snapshot()?.trackers ?? []) {
      const id = row.persistentId;
      const link = row.capabilities?.link;
      const wireless = row.target && "wireless" in row.target ? row.target.wireless
        : link && typeof link === "object" && "wirelessViaReceiver" in link ? link.wirelessViaReceiver : null;
      if (!wireless && (row.target || link || !id.startsWith("hid:"))) {
        rows.delete(id);
        continue;
      }
      const summary = rows.get(id);
      rows.set(id, {
        serial: wireless?.receiverSerial ?? summary?.serial ?? null,
        slot: wireless?.slot ?? -1,
        online: row.online && (summary?.online ?? true),
      });
    }
    if (previous?.size !== rows.size) return rows;
    for (const [id, row] of rows) {
      const old = previous.get(id);
      if (!old || old.serial !== row.serial || old.slot !== row.slot || old.online !== row.online) return rows;
    }
    return previous;
  });
  const sleepingCount = computed(() => {
    if (!capabilities.wirelessDeviceManagement) return 0;
    const includeEsb = hasEsbPlugin();
    const snapshotTrackers = new Map(
      (controller.snapshot()?.trackers ?? []).map((row) => [row.persistentId, row]),
    );
    const managedWireless = wirelessTrackers();
    let count = 0;
    for (const row of props.trackers) {
      if (row.status.kind !== "Active" || row.status.status !== "Sleeping") continue;
      if (row.identity.kind !== "Persistent") continue;
      const hw = row.identity.hardwareId;
      if (hw.kind === "Udp") {
        count++;
        continue;
      }
      if (!includeEsb) continue;
      if (hw.kind !== "HidRadio" && hw.kind !== "HidRadioV3") continue;
      const id = persistentTrackerId(row);
      const managed = id ? snapshotTrackers.get(id) : undefined;
      if (managed) {
        const fw = managed.capabilities?.firmwareUpdate;
        if (fw && !fw.esbApp && !fw.esbBootloader) continue;
        if (!id || !managedWireless.has(id)) continue;
      } else if (hw.kind === "HidRadioV3") {
        continue;
      }
      count++;
    }
    return count;
  });
  const topology = computed(() => {
    const snapshot = controller.snapshot();
    const devices: string[] = [];
    for (const receiver of snapshot?.receivers ?? []) {
      if (receiver.online) devices.push(`rx:${receiver.serial}`);
    }
    for (const [id, tracker] of wirelessTrackers()) {
      if (tracker.online) devices.push(`${id}:${tracker.serial ?? ""}:${tracker.slot}:${summaries().get(id)?.key.slot ?? -1}`);
    }
    for (const [id, row] of summaries()) {
      if (id.startsWith("udp:") && awake(row)) devices.push(id);
    }
    for (const row of snapshot?.trackers ?? []) {
      if (!row.online) continue;
      const link = row.capabilities?.link;
      if (row.target && "directSerial" in row.target) {
        const { identity, portId, portGen } = row.target.directSerial;
        devices.push(`serial:${identity}:${portId}:${portGen}`);
      }
      const wifi = row.target && "wifiUdp" in row.target ? row.target.wifiUdp
        : link && typeof link === "object" && "wifiUdp" in link ? link.wifiUdp : null;
      if (wifi || row.persistentId.startsWith("udp:")) {
        const eligible = wifiBatteryEligible(summaries().get(row.persistentId)) ?? ((row.batteryPct ?? 100) >= 20);
        devices.push(`wifi:${row.persistentId}:${wifi?.host ?? ""}:${eligible}`);
      }
    }
    for (const device of snapshot?.untrackedDevices ?? []) {
      if ("uf2Volume" in device) devices.push(`uf2:${device.uf2Volume.volumeIdentity}`);
      if ("openDfuBootloader" in device) devices.push(`dfu:${device.openDfuBootloader.identity}`);
      if ("wiredUsbTracker" in device) {
        const { identity, portId, portGen } = device.wiredUsbTracker;
        devices.push(`usb:${identity}:${portId}:${portGen}`);
      }
    }
    return JSON.stringify(devices.sort());
  });
  function withId(name: string | undefined, id: string, short: string) {
    if (!name || name === id) return short;
    return name.includes(short) ? name : `${name} · ${short}`;
  }
  const trackerNames = computed(() => {
    const names = new Map<string, string>();
    for (const [id, row] of summaries()) {
      if (row.identity.kind !== "Persistent") continue;
      const hardware = row.identity.hardwareId;
      const info = props.metadata?.trackers[id];
      const name = info?.customName?.trim() || defaultTrackerName(row, {
        model: info?.model ?? undefined, pairingId: info?.pairingId ?? undefined,
      }, props.t);
      if (hardware.kind === "HidRadio" || hardware.kind === "HidRadioV3") {
        names.set(id, withId(name, id, hidTrackerShortId(hardware)));
      } else if (hardware.kind === "Udp") {
        const device = hardware.deviceMacOrHost;
        if (!names.has(device)) names.set(device, withId(name, device, device));
      }
    }
    return names;
  });
  function labelFor(candidate: FirmwareCandidateSnapshot) {
    const id = firmwareTargetId(candidate);
    const target = candidate.target;
    if ("bootloaderVolume" in target) return id;
    if ("receiver" in target) {
      const info = props.metadata?.dongles[id];
      return withId(info?.customName?.trim() || info?.model?.trim(), id, id.slice(-6));
    }
    if ("directSerial" in target.tracker) return withId(target.tracker.directSerial.portId, id, id);
    return labelForTracker(id);
  }
  function labelForTracker(id: string) {
    const label = trackerNames().get(id);
    if (label) return label;
    const info = props.metadata?.trackers[id];
    return withId(info?.customName?.trim() || info?.model?.trim(), id, id.startsWith("hid:") ? id.slice(-5) : id);
  }

  async function pickFiles(multi: boolean) {
    if (props.pickFirmwareFiles) return props.pickFirmwareFiles(multi);
    const filters = [{ name: props.t("devices-fw-files"), extensions: ["uf2", "bin", "hex", "zip"] }];
    if (multi) return FileDialog.openFiles({ filters });
    const file = await FileDialog.openFile({ filters });
    return file ? [file] : [];
  }

  async function refreshJobs() {
    if (polling) return;
    polling = true;
    try {
      const jobs = await controller.refreshFirmwareJobs().catch(() => undefined);
      if (jobs && !workspaceState.initialActiveJobIds()) workspaceState.initialActiveJobIds.set(queueState().activeIds);
    } finally {
      polling = false;
    }
  }

  const queueState = computed(() => {
    const latestByReceiver = new Map<string, number>();
    const activeIds = new Set<number>();
    const initial = workspaceState.initialActiveJobIds();
    const legacyReceiverCounts = new Map<string, number>();
    for (const job of controller.firmwareJobs()) {
      const { target } = job.candidate;
      if ("receiver" in target) {
        const serial = target.receiver.serial;
        latestByReceiver.set(serial, Math.max(latestByReceiver.get(serial) ?? job.id, job.id));
      }
      if (!active(job.state)) continue;
      activeIds.add(job.id);
      if (isWiredMethod(job.candidate.method) || !initial?.has(job.id)) continue;
      const serial = radioSerial(job.candidate);
      if (serial) legacyReceiverCounts.set(serial, (legacyReceiverCounts.get(serial) ?? 0) + 1);
    }
    return { latestByReceiver, activeIds, legacyReceiverCounts };
  });
  function canReconcile(job: UnifiedFirmwareJob) {
    const { method, target } = job.candidate;
    return job.state === "activationUnconfirmed" && !isWiredMethod(method) && "receiver" in target
      && queueState().latestByReceiver.get(target.receiver.serial) === job.id;
  }
  function sharedBatch(job: UnifiedFirmwareJob) {
    const { activeIds, legacyReceiverCounts } = queueState();
    if (!activeIds.has(job.id)) return false;
    const batch = workspaceState.enqueueBatches().find(ids => ids.includes(job.id));
    if (batch) return batch.some(id => id !== job.id && activeIds.has(id));
    if (isWiredMethod(job.candidate.method) || !workspaceState.initialActiveJobIds()?.has(job.id)) return false;
    const serial = radioSerial(job.candidate);
    return !!serial && (legacyReceiverCounts.get(serial) ?? 0) > 1;
  }
  function finished(job: UnifiedFirmwareJob) {
    return !active(job.state) && !canReconcile(job);
  }
  function queuePriority(job: UnifiedFirmwareJob) {
    if (finished(job)) return 3;
    if (unconfirmed(job.state)) return 2;
    return job.state === "preparing" ? 1 : 0;
  }
  const visibleJobs = computed(() => {
    const dismissed = workspaceState.dismissedJobIds();
    return controller.firmwareJobs()
      .filter(job => !dismissed.has(job.id) || !finished(job))
      .reverse().sort((a, b) => queuePriority(a) - queuePriority(b));
  });
  const queueAtTop = computed(() => visibleJobs().some(job => !finished(job)));
  const hasFinished = computed(() => visibleJobs().some(finished));

  function clearFinished() {
    const dismissed = new Set(workspaceState.dismissedJobIds());
    for (const job of visibleJobs()) {
      if (finished(job)) dismissed.add(job.id);
    }
    workspaceState.dismissedJobIds.set(dismissed);
  }

  const completed = computed(() => controller.firmwareJobs().reduce((count, job) => count + Number(job.state === "complete"), 0));
  const queueLoaded = signal(false);
  let discovered = controller.firmwareJobsStale() ? null : topology();
  let completedAtDiscovery = completed();

  async function refresh(receiverSerial?: string | null) {
    if (refreshing()) return;
    if (receiverSerial == null) {
      discovered = topology();
      completedAtDiscovery = completed();
    }
    refreshing.set(true);
    try {
      if (receiverSerial === undefined) await controller.discoverFirmware();
      else await controller.refreshFirmware(receiverSerial);
      discoveryError.set(false);
      if (controller.firmwareJobs().some(job => job.state === "activationUnconfirmed" && "receiver" in job.candidate.target)) {
        void controller.refreshFirmwareJobs().catch(() => undefined);
      }
    } catch {
      discoveryError.set(true);
    } finally {
      refreshing.set(false);
    }
  }

  function manualRefresh(receiverSerial: string | null) {
    if (refreshing()) return;
    void refreshJobs();
    if (!controller.firmwareJobsStale()) void refresh(receiverSerial);
  }

  const emptyQueue = controller.firmwareJobs().length === 0;
  void refreshJobs().then(() => {
    if (emptyQueue) completedAtDiscovery = completed();
    queueLoaded.set(true);
  });
  if (discovered !== null) void refresh();
  effect(() => {
    if (!queueLoaded() || controller.firmwareJobsStale()) return;
    const { activeIds } = queueState();
    untracked(() => {
      const batches = workspaceState.enqueueBatches();
      const pending = (ids: readonly number[]) => ids.some(id => activeIds.has(id));
      if (!batches.every(pending)) workspaceState.enqueueBatches.set(batches.filter(pending));
    });
  });
  effect(() => {
    if (!queueLoaded() || refreshing() || needsPolling()) return;
    const force = completed() > completedAtDiscovery;
    if (topology() === discovered && !force) return;
    const timer = setTimeout(() => void refresh(force ? null : undefined), 600);
    cleanup(() => clearTimeout(timer));
  });
  effect(() => {
    if (!needsPolling()) return;
    const timer = setInterval(() => void refreshJobs(), 500);
    cleanup(() => clearInterval(timer));
  });
  let previousId = controller.firmwareJobs().at(-1)?.id;
  effect(() => {
    const newest = controller.firmwareJobs().at(-1);
    if (newest && newest.id !== previousId && !finished(newest)) {
      if (newest.candidate.method === "uf2Batch" && !unconfirmed(newest.state)) revealWired();
      else tab?.scrollTo({ y: 0, animated: false });
    }
    previousId = newest?.id;
  });
  let revealed: string | null = null;
  effect(() => {
    const id = props.initialTargetId;
    if (!id) {
      revealed = null;
      return;
    }
    if (id === revealed || !capabilities.wiredUf2AndOpenDfu || !queueLoaded() || refreshing()) return;
    const snapshot = controller.snapshot();
    const connected = controller.firmwareCandidates().some(device =>
      isWiredMethod(device.method) && firmwareTargetId(device) === id);
    const directTracker = snapshot?.trackers.some(row =>
      row.persistentId === id && row.target && "directSerial" in row.target);
    const untrackedWired = snapshot?.untrackedDevices.some(row =>
      "wiredUsbTracker" in row && row.wiredUsbTracker.identity === id);
    const wiredOnlyReceiver = snapshot?.receivers.some(rx =>
      (rx.serial === id || (Boolean(rx.dongleId) && rx.dongleId === id))
      && typeof rx.capabilities?.firmwareUpdate === "object"
      && "wiredOnly" in rx.capabilities.firmwareUpdate);
    if (connected || directTracker || untrackedWired || wiredOnlyReceiver) {
      revealWired();
      revealed = id;
      untracked(() => props.onInitialTargetConsumed?.());
    }
  });

  const pluginPanels = computed(() =>
    capabilities.wirelessDeviceManagement ? firmwarePluginPanels() : [],
  );
  const showBottomQueue = computed(() => !queueAtTop() && visibleJobs().length > 0);
  const hasWireless = computed(() =>
    capabilities.wirelessDeviceManagement
    && (pluginPanels().length > 0
      || controller.firmwareCandidates().some((device) => device.method === "espArduinoOta")),
  );
  const wirelessRow = computed(() => (queueAtTop() ? 2 : 1));
  const wiredRow = computed(() => (queueAtTop() ? 1 : 0) + (hasWireless() ? 1 : 0) + 1);
  const queueStyle = computed<ViewStyle>(() => {
    if (queueAtTop()) return { gridColumn: 1, gridRow: 1 };
    if (wide()) return { gridColumn: 2, gridRow: wiredRow() };
    return { gridColumn: 1, gridRow: wiredRow() + 1 };
  });
  const wirelessStyle = computed<ViewStyle>(() => ({
    gridColumn: wide() && showBottomQueue() ? "1 / 3" : 1,
    gridRow: wirelessRow(),
  }));
  const wiredStyle = computed<ViewStyle>(() => ({
    gridColumn: 1,
    gridRow: wiredRow(),
  }));

  function renderWired() {
    if (!capabilities.wiredUf2AndOpenDfu) return (
      <View testID="fw-desktop-note" class="min-w-0 flex-row items-start gap-2" style={wiredStyle()}>
        <Icon name="info" tone="muted-foreground" size={18} />
        <CardDescription class="min-w-0 flex-1">{props.t("devices-fw-desktop")}</CardDescription>
      </View>
    );
    return (
      <View
        class="min-w-0"
        style={wiredStyle()}
        ref={node => {
          wired = node;
          if (node && pendingWiredReveal) {
            pendingWiredReveal = false;
            node.reveal({ animated: false });
          }
        }}
      >
        <WiredFlashPanel controller={controller} t={props.t} labelFor={labelFor} labelForTracker={labelForTracker} metadata={props.metadata}
          pickFirmwareFiles={pickFiles} onOpenLegacySerialTool={props.onOpenLegacySerialTool} />
      </View>
    );
  }

  function createPluginPanelContext(): PluginFirmwarePanelContext {
    return {
      get wirelessTrackers() { return wirelessTrackers(); },
      get refreshing() { return refreshing(); },
      onRefreshReceiver: manualRefresh,
      get onShowOpenDfu() {
        return capabilities.wiredUf2AndOpenDfu ? () => revealWired() : undefined;
      },
      get pickFirmwareFiles() {
        return capabilities.desktopFileDialogs || props.pickFirmwareFiles ? pickFiles : undefined;
      },
      get initialTargetId() { return props.initialTargetId; },
      get onInitialTargetConsumed() { return props.onInitialTargetConsumed; },
      labelFor,
      labelForTracker,
      get metadata() { return props.metadata; },
      get velocityFor() { return props.velocityFor; },
      recordEnqueueBatch: (jobIds: readonly number[]) => {
        const uniqueIds = [...new Set(jobIds)];
        if (uniqueIds.length > 1) {
          workspaceState.enqueueBatches.update((batches) => [...batches, uniqueIds]);
        }
      },
      get queueAtTop() { return queueAtTop(); },
    };
  }

  return (
    <Scroll testID="fw-tab" class="min-h-0 flex-1" ref={node => { tab = node; }}>
      <View class="w-full max-w-6xl self-center gap-4 p-4">
        <View class="flex-row flex-wrap items-center justify-end gap-2">
          <If when={!queueAtTop() && hasFinished()}>
            <Button testID="fw-show-queue" size="sm" class="pointer-coarse:min-h-12" label={props.t("firmware-update-queue_title")}
              onPress={() => queue?.reveal({ animated: false })} />
          </If>
          <Button testID="fw-refresh" size="sm" class="pointer-coarse:min-h-12" variant="ghost" icon="refresh-cw"
            label={props.t("device-firmware-refresh")} busy={refreshing()} onPress={() => manualRefresh(null)} />
        </View>
        <If when={sleepingCount() > 0}>
          <View class="flex-row items-start gap-2 rounded-lg bg-primary/10 p-3">
            <Icon name="moon" tone="primary" size={18} />
            <Text testID="fw-sleeping" accessibilityLiveRegion="polite" class="min-w-0 flex-1 text-(length:--type-sm) text-foreground">
              {props.t("devices-fw-sleeping", { count: sleepingCount() })}
            </Text>
          </View>
        </If>
        <If when={discoveryError() || controller.firmwareJobsStale()}><Text role="alert" class="text-destructive">{props.t("devices-fw-refresh-error")}</Text></If>
        <View class={`grid items-start gap-4 ${wide() && showBottomQueue() ? "grid-cols-[minmax(0,1.25fr)_minmax(0,1fr)]" : "grid-cols-1"}`}>
          <If when={visibleJobs().length > 0}>
            <Card testID="fw-queue" class="min-w-0 gap-3" style={queueStyle()} ref={node => { queue = node; }}>
              <View class="flex-row flex-wrap items-center justify-between gap-2">
                <CardTitle class="min-w-0 shrink">{props.t(queueAtTop() ? "devices-fw-active-title" : "firmware-update-queue_title")}</CardTitle>
                <If when={hasFinished()}>
                  <Button testID="fw-queue-clear" size="sm" variant="ghost" class="pointer-coarse:min-h-12"
                    label={props.t("devices-fw-clear-finished")} onPress={clearFinished} />
                </If>
              </View>
              <Each of={visibleJobs()} key={job => job.id}>
                {(job) => <JobRow job={job()} label={labelFor(job().candidate)} controller={controller} t={props.t}
                  canReconcile={canReconcile(job())} sharedBatch={sharedBatch(job())} />}
              </Each>
            </Card>
          </If>
          <If when={capabilities.wirelessDeviceManagement}>
            <View class={hasWireless() ? "min-w-0 gap-4" : "hidden"} style={hasWireless() ? wirelessStyle() : undefined}>
              <If when={pluginPanels().length > 0}>
                <Each of={pluginPanels()} key={panel => panel.id}>
                  {(panel) => (
                    <ErrorBoundary
                      fallback={(error, reset) => (
                        <PluginFirmwarePanelErrorFallback
                          panelId={panel().id}
                          error={error}
                          onReset={reset}
                          t={props.t}
                        />
                      )}
                    >
                      {() => panel().render(createPluginPanelContext())}
                    </ErrorBoundary>
                  )}
                </Each>
              </If>
              <WirelessOtaPanel
                controller={controller}
                t={props.t}
                labelFor={labelFor}
                metadata={props.metadata}
                velocityFor={props.velocityFor}
                initialTargetId={props.initialTargetId}
                onInitialTargetConsumed={props.onInitialTargetConsumed}
                pickFirmwareFiles={capabilities.desktopFileDialogs || props.pickFirmwareFiles ? pickFiles : undefined}
              />
            </View>
          </If>
          {renderWired()}
        </View>
      </View>
    </Scroll>
  );
}
