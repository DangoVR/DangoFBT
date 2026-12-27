import { computed, context, Scroll, signal, Text, View } from "nsh";
import { formatCalendarDate } from "../../lib/dateFormat";
import type {
  DeviceManagementController, FirmwareCandidateSnapshot, FirmwareMethod, FirmwareSelection, Uf2BatchState,
} from "../../store/deviceManagement";
import type { DeviceMetadata, Translate } from "../../store/types";
import { Badge, Button, CardDescription, Dialog, Icon } from "../../ui";
import { formatActionError } from "./deviceHelpers";
import { sameTarget } from "./SensorCalibrationGuides";
import type { FirmwareWorkspaceState } from "./workspaceState";

export const FirmwareEnqueueBatches = context<FirmwareWorkspaceState["enqueueBatches"] | null>(null);

export interface FirmwareReviewItem extends FirmwareSelection {
  imageName: string;
  source: "local" | "release" | "ci";
  provenance?: string;
  sha256?: string;
}

export interface FirmwareReviewDialogProps {
  controller: DeviceManagementController;
  items: readonly FirmwareReviewItem[];
  metadata?: DeviceMetadata;
  t: Translate;
  labelFor: (candidate: FirmwareCandidateSnapshot) => string;
  onClose: (accepted: boolean) => void;
  onSubmitting?: (submitting: boolean) => void;
  onBatchStarted?: (status: Uf2BatchState) => void;
}

export function firmwareFileName(path: string): string {
  return path.slice(Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\")) + 1);
}

export function firmwareTargetId(candidate: FirmwareCandidateSnapshot): string {
  const target = candidate.target;
  if ("receiver" in target) return target.receiver.serial;
  if ("bootloaderVolume" in target) return target.bootloaderVolume.volumeIdentity;
  const tracker = target.tracker;
  if ("wireless" in tracker) return tracker.wireless.persistentId;
  if ("wifiUdp" in tracker) return tracker.wifiUdp.deviceId;
  return tracker.directSerial.identity;
}

export function firmwareTargetKey(candidate: FirmwareCandidateSnapshot): string {
  return `${candidate.method}:${candidate.kind}:${firmwareTargetId(candidate)}`;
}

export function sameFirmwareRoute(a: FirmwareCandidateSnapshot, b: FirmwareCandidateSnapshot): boolean {
  if (a.method !== b.method || a.kind !== b.kind || a.boardId !== b.boardId || a.currentVersion !== b.currentVersion
    || a.firmwareDate !== b.firmwareDate || a.buildTime !== b.buildTime || a.firmwareSize !== b.firmwareSize
    || a.bootloaderType !== b.bootloaderType || a.bootloaderVersion !== b.bootloaderVersion) return false;
  const left = a.target;
  const right = b.target;
  if ("tracker" in left) return "tracker" in right && sameTarget(left.tracker, right.tracker);
  if ("receiver" in left) {
    if (!("receiver" in right) || left.receiver.serial !== right.receiver.serial) return false;
    const x = left.receiver.family;
    const y = right.receiver.family;
    return x === y || (typeof x === "object" && typeof y === "object" && x.external === y.external);
  }
  return "bootloaderVolume" in right && left.bootloaderVolume.kind === right.bootloaderVolume.kind
    && left.bootloaderVolume.volumeIdentity === right.bootloaderVolume.volumeIdentity;
}

export function discardImage(controller: DeviceManagementController, imageRef: string) {
  void controller.discardFirmwareImage(imageRef).catch(cause => console.warn("Firmware image discard failed", cause));
}

export function firmwareSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export function firmwareInfo(candidate: FirmwareCandidateSnapshot, metadata?: DeviceMetadata) {
  const id = firmwareTargetId(candidate);
  const saved = "receiver" in candidate.target ? metadata?.dongles[id]
    : "tracker" in candidate.target ? metadata?.trackers[id] ?? metadata?.trackers[`udp:${id}:0`] : undefined;
  const date = candidate.firmwareDate?.trim() || saved?.firmwareDate?.trim();
  const buildDate = date ? formatCalendarDate(date) : "";
  const time = candidate.buildTime?.trim() || saved?.buildTime?.trim();
  const bytes = candidate.firmwareSize ?? saved?.firmwareSize;
  // Bootloader candidates report the loader's version in currentVersion, not the running application.
  const loader = candidate.kind === "bootloader";
  const current = candidate.currentVersion?.trim();
  const version = (!loader && current) || saved?.firmwareVersion?.trim();
  const type = candidate.bootloaderType?.trim() || saved?.bootloaderType?.trim();
  const boot = candidate.bootloaderVersion?.trim() || (loader && current) || saved?.bootloaderVersion?.trim();
  return {
    version: version ? `v${version.replace(/^v/i, "")}` : "",
    buildDate,
    time,
    build: buildDate ? `${buildDate}${time ? ` ${time}` : ""}` : time,
    bootloader: boot ? `${type || "UF2"} ${boot}` : type,
    size: bytes ? firmwareSize(bytes) : "",
    board: candidate.boardId?.trim() || saved?.boardTarget?.trim(),
  };
}

export function FirmwareSummary(props: { candidate: FirmwareCandidateSnapshot; metadata?: DeviceMetadata; t: Translate; omitVersionDate?: boolean }) {
  const info = computed(() => firmwareInfo(props.candidate, props.metadata));
  const build = () => props.omitVersionDate ? info().time : info().build;
  return (
    <View class="gap-1">
      <If when={!props.omitVersionDate || build() || info().bootloader || info().size}>
        <View class="flex-row flex-wrap items-center gap-1.5">
          <If when={build()}>
            <Text class="tabular-nums text-(length:--type-sm) font-medium text-foreground">{build()}</Text>
          </If>
          <If when={!props.omitVersionDate && info().version}><Badge label={info().version} /></If>
          <If when={info().bootloader}>{name => <Badge label={name()} />}</If>
          <If when={info().size}><CardDescription class="tabular-nums">{info().size}</CardDescription></If>
          <If when={!props.omitVersionDate && !info().version && !info().build && !info().bootloader}>
            <CardDescription>{props.t("firmware-update-unknown_version")}</CardDescription>
          </If>
        </View>
      </If>
      <CardDescription>{info().board || props.t("devices-fw-unknown-board")}</CardDescription>
    </View>
  );
}

export function firmwareMethodLabel(method: FirmwareMethod, t: Translate): string {
  switch (method) {
    case "esbOta": return t("devices-fw-esb-ota");
    case "espArduinoOta": return t("devices-fw-wifi-ota");
    case "uf2Single": case "uf2Batch": return t("devices-fw-uf2");
    case "openDfu": return t("devices-fw-opendfu-open");
    case "espSerial": return t("devices-fw-esp-serial");
  }
}

export function firmwareFailureMessage(reason: string, t: Translate): string {
  if (/directRequired|direct link/i.test(reason)) return t("devices-fw-direct");
  if (/abortCooldown/i.test(reason)) return t("devices-fw-cooldown");
  if (/network|download|http|github/i.test(reason)) return t("devices-fw-network-error");
  const message = formatActionError(reason, t);
  return message !== reason.trim() ? message : t("devices-fw-retry");
}

export function FirmwareReviewDialog(props: FirmwareReviewDialogProps) {
  const enqueueBatches = FirmwareEnqueueBatches();
  const busy = signal(false);
  const failure = signal("");
  const bootloader = computed(() => props.items.some(item => item.candidate.kind === "bootloader"));
  const batch = computed(() => props.items.some(item => item.candidate.method === "uf2Batch"));
  const mixed = computed(() => props.items.some(item => "tracker" in item.candidate.target)
    && props.items.some(item => "receiver" in item.candidate.target));
  const esp = computed(() => props.items.some(item => item.candidate.method === "espArduinoOta" || item.candidate.method === "espSerial"));
  const warning = computed(() => bootloader() ? props.t("devices-fw-boot-warning")
    : batch() ? props.t("devices-fw-batch-warning") : esp() ? props.t("devices-fw-esp-warning") : "");

  async function confirm() {
    if (busy() || !props.items.length) return;
    const selections = props.items.map(item => ({ candidate: item.candidate, imageRef: item.imageRef }));
    const started = props.onBatchStarted;
    const onSubmitting = props.onSubmitting;
    const onClose = props.onClose;
    busy.set(true);
    onSubmitting?.(true);
    failure.set("");
    try {
      if (batch()) {
        const status = await props.controller.startUf2Batch(selections[0]);
        started?.(status);
      } else {
        const ids = await props.controller.enqueueFirmware(selections);
        if (ids.length > 1 && selections.some(item => item.candidate.method === "esbOta")) {
          enqueueBatches?.update(batches => [...batches, ids]);
        }
      }
    } catch (cause) {
      failure.set(firmwareFailureMessage(cause instanceof Error ? cause.message : String(cause), props.t));
      busy.set(false);
      onSubmitting?.(false);
      return;
    }
    onClose(true);
  }

  return (
    <Dialog open role="alertdialog" accessibilityLabel={props.t("devices-fw-review-title")} class="max-w-xl max-h-[90%]"
      closeOnEscape={!busy()} closeOnBackdropPress={!busy()} closeOnSwipe={!busy()}
      onOpenChange={event => { if (!event.open && !busy()) props.onClose(false); }}>
      <Text testID="fw-review-dialog" role="header" class="text-(length:--type-lg) font-semibold text-foreground">{props.t("devices-fw-review-title")}</Text>
      <Scroll testID="fw-review-items" class="min-h-0 shrink" contentClass="gap-3">
        <If when={warning()}>
          <View class="flex-row items-start gap-2 rounded-lg bg-warning/10 p-3">
            <Icon name="alert-triangle" tone="warning-text" size={18} />
            <Text testID="fw-review-warning" role="alert" class="min-w-0 flex-1 font-medium text-warning-text">{warning()}</Text>
          </View>
        </If>
        <If when={mixed()}><Text class="text-foreground">{props.t("devices-fw-order")}</Text></If>
        <Each of={props.items} key={item => firmwareTargetKey(item.candidate)}>
          {(item) => (
            <View class="min-w-0 gap-1.5 rounded-md border border-border bg-background/60 p-3">
              <View class="flex-row flex-wrap items-center gap-2">
                <Text class="min-w-0 shrink font-semibold text-foreground">{props.labelFor(item().candidate)}</Text>
                <Badge label={firmwareMethodLabel(item().candidate.method, props.t)} />
                <CardDescription>{props.t(item().candidate.kind === "bootloader" ? "devices-fw-bootloader" : "devices-fw-application")}</CardDescription>
              </View>
              <FirmwareSummary candidate={item().candidate} metadata={props.metadata} t={props.t} />
              <Text class="border-t border-border pt-2 font-medium text-foreground">{props.t("firmware-update-local_selected", { name: item().imageName })}</Text>
              <CardDescription>{props.t(`devices-fw-source-${item().source}`)}{item().provenance ? ` · ${item().provenance}` : ""}</CardDescription>
              <If when={item().sha256}>
                {hash => (
                  <Text class="font-mono text-(length:--type-xs) text-muted-foreground" style={{ userSelect: "text", writingDirection: "ltr" }}>
                    {props.t("devices-fw-sha256", { hash: hash() })}
                  </Text>
                )}
              </If>
            </View>
          )}
        </Each>
      </Scroll>
      <If when={failure()}><Text role="alert" class="text-destructive">{failure()}</Text></If>
      <View class="flex-row flex-wrap justify-end gap-2">
        <Button testID="fw-review-cancel" class="pointer-coarse:min-h-12" label={props.t("devices-fw-cancel")} disabled={busy()} onPress={() => props.onClose(false)} />
        <Button testID="fw-review-confirm" class="pointer-coarse:min-h-12" variant={bootloader() ? "destructive" : "primary"}
          label={props.t(batch() ? "devices-fw-batch-confirm" : "devices-fw-confirm")} busy={busy()} disabled={!props.items.length} onPress={() => void confirm()} />
      </View>
    </Dialog>
  );
}
