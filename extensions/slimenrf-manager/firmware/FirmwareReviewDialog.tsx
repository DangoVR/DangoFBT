import { computed, Scroll, signal, Text, token, View, type TextStyle } from "nsh";
import {
  formatActionError,
  sameTarget,
  typeSmStyle,
  typeXsStyle,
  warningTextStyle,
  type PluginTranslate,
} from "../helpers";
import type {
  DangoFbtPluginUi,
  FirmwareCandidateSnapshot,
  FirmwareMethod,
  FirmwareSelection,
  PluginDeviceMetadata,
  PluginHostFirmware,
} from "../host";

declare module "nsh" {
  interface Tokens {
    "type-lg": number;
  }
}

const typeLgStyle = (): TextStyle => ({ fontSize: token("type-lg") });

export interface FirmwareReviewItem extends FirmwareSelection {
  imageName: string;
  source: "local" | "release" | "ci";
  provenance?: string;
  sha256?: string;
}

export interface FirmwareReviewDialogProps {
  firmware: PluginHostFirmware;
  pluginId?: string;
  ui: DangoFbtPluginUi;
  items: readonly FirmwareReviewItem[];
  metadata?: PluginDeviceMetadata;
  t: PluginTranslate;
  labelFor: (candidate: FirmwareCandidateSnapshot) => string;
  onClose: (accepted: boolean) => void;
  onSubmitting?: (submitting: boolean) => void;
  onEnqueued?: (jobIds: readonly number[]) => void;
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
  if (
    a.method !== b.method
    || a.kind !== b.kind
    || a.boardId !== b.boardId
    || a.currentVersion !== b.currentVersion
    || a.firmwareDate !== b.firmwareDate
    || a.buildTime !== b.buildTime
    || a.firmwareSize !== b.firmwareSize
    || a.bootloaderType !== b.bootloaderType
    || a.bootloaderVersion !== b.bootloaderVersion
  ) {
    return false;
  }
  const left = a.target;
  const right = b.target;
  if ("tracker" in left) return "tracker" in right && sameTarget(left.tracker, right.tracker);
  if ("receiver" in left) {
    if (!("receiver" in right) || left.receiver.serial !== right.receiver.serial) return false;
    const x = left.receiver.family;
    const y = right.receiver.family;
    return x === y || (typeof x === "object" && typeof y === "object" && x.external === y.external);
  }
  return (
    "bootloaderVolume" in right
    && left.bootloaderVolume.kind === right.bootloaderVolume.kind
    && left.bootloaderVolume.volumeIdentity === right.bootloaderVolume.volumeIdentity
  );
}

export function discardImage(
  firmware: PluginHostFirmware,
  imageRef: string,
  pluginId?: string,
) {
  const options = pluginId ? { pluginId } : undefined;
  void firmware.discardImage(imageRef, options).catch((cause) => console.warn("Firmware image discard failed", cause));
}

export function firmwareSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function formatCalendarDate(raw: string): string {
  const trimmed = raw.trim();
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(trimmed);
  if (!match) return raw;
  const month = Number(match[2]);
  const day = Number(match[3]);
  if (month < 1 || month > 12 || day < 1 || day > 31) return raw;
  return `${match[1]}-${match[2]}-${match[3]}`;
}

export function firmwareInfo(candidate: FirmwareCandidateSnapshot, metadata?: PluginDeviceMetadata) {
  const id = firmwareTargetId(candidate);
  const saved = "receiver" in candidate.target
    ? metadata?.dongles[id]
    : "tracker" in candidate.target
      ? metadata?.trackers[id] ?? metadata?.trackers[`udp:${id}:0`]
      : undefined;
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

export function FirmwareSummary(props: {
  candidate: FirmwareCandidateSnapshot;
  metadata?: PluginDeviceMetadata;
  ui: DangoFbtPluginUi;
  t: PluginTranslate;
  omitVersionDate?: boolean;
}) {
  const { Badge, CardDescription } = props.ui;
  const info = computed(() => firmwareInfo(props.candidate, props.metadata));
  const build = () => (props.omitVersionDate ? info().time : info().build);
  return (
    <View class="gap-1">
      <If when={!props.omitVersionDate || build() || info().bootloader || info().size}>
        <View class="flex-row flex-wrap items-center gap-1.5">
          <If when={build()}>
            <Text class="tabular-nums font-medium text-foreground" style={typeSmStyle()}>{build()}</Text>
          </If>
          <If when={!props.omitVersionDate && info().version}><Badge label={info().version} /></If>
          <If when={info().bootloader}>{(name) => <Badge label={name()} />}</If>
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

export function firmwareMethodLabel(method: FirmwareMethod, t: PluginTranslate): string {
  switch (method) {
    case "esbOta": return t("devices-fw-esb-ota");
    case "espArduinoOta": return t("devices-fw-wifi-ota");
    case "uf2Single":
    case "uf2Batch": return t("devices-fw-uf2");
    case "openDfu": return t("devices-fw-opendfu-open");
    case "espSerial": return t("devices-fw-esp-serial");
  }
}

export function firmwareFailureMessage(reason: string, t: PluginTranslate): string {
  if (/directRequired|direct link/i.test(reason)) return t("devices-fw-direct");
  if (/abortCooldown/i.test(reason)) return t("devices-fw-cooldown");
  if (/network|download|http|github/i.test(reason)) return t("devices-fw-network-error");
  const message = formatActionError(reason, t);
  return message !== reason.trim() ? message : t("devices-fw-retry");
}

export function FirmwareReviewDialog(props: FirmwareReviewDialogProps) {
  const { Badge, Button, CardDescription, Dialog, Icon } = props.ui;
  const busy = signal(false);
  const failure = signal("");
  const bootloader = computed(() => props.items.some((item) => item.candidate.kind === "bootloader"));
  const mixed = computed(
    () => props.items.some((item) => "tracker" in item.candidate.target)
      && props.items.some((item) => "receiver" in item.candidate.target),
  );
  const warning = computed(() => (bootloader() ? props.t("devices-fw-boot-warning") : ""));

  async function confirm() {
    if (busy() || !props.items.length) return;
    const selections = props.items.map((item) => ({ candidate: item.candidate, imageRef: item.imageRef }));
    const onSubmitting = props.onSubmitting;
    const onEnqueued = props.onEnqueued;
    const onClose = props.onClose;
    busy.set(true);
    onSubmitting?.(true);
    failure.set("");
    try {
      const options = props.pluginId ? { pluginId: props.pluginId } : undefined;
      const ids = await props.firmware.enqueue(selections, options);
      if (ids.length > 1) {
        onEnqueued?.(ids);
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
    <Dialog
      open
      role="alertdialog"
      accessibilityLabel={props.t("devices-fw-review-title")}
      class="max-w-xl max-h-[90%]"
      closeOnEscape={!busy()}
      closeOnBackdropPress={!busy()}
      closeOnSwipe={!busy()}
      onOpenChange={(event) => {
        if (!event.open && !busy()) props.onClose(false);
      }}
    >
      <Text testID="fw-review-dialog" role="header" class="font-semibold text-foreground" style={typeLgStyle()}>
        {props.t("devices-fw-review-title")}
      </Text>
      <Scroll testID="fw-review-items" class="min-h-0 shrink" contentClass="gap-3">
        <If when={warning()}>
          <View class="flex-row items-start gap-2 rounded-lg border border-border bg-muted p-3">
            <Icon name="alert-triangle" tone="warning-text" size={18} />
            <Text testID="fw-review-warning" role="alert" class="min-w-0 flex-1 font-medium" style={warningTextStyle()}>
              {warning()}
            </Text>
          </View>
        </If>
        <If when={mixed()}><Text class="text-foreground">{props.t("devices-fw-order")}</Text></If>
        <Each of={props.items} key={(item) => firmwareTargetKey(item.candidate)}>
          {(item) => (
            <View class="min-w-0 gap-1.5 rounded-md border border-border bg-background/60 p-3">
              <View class="flex-row flex-wrap items-center gap-2">
                <Text class="min-w-0 shrink font-semibold text-foreground">{props.labelFor(item().candidate)}</Text>
                <Badge label={firmwareMethodLabel(item().candidate.method, props.t)} />
                <CardDescription>
                  {props.t(item().candidate.kind === "bootloader" ? "devices-fw-bootloader" : "devices-fw-application")}
                </CardDescription>
              </View>
              <FirmwareSummary candidate={item().candidate} metadata={props.metadata} ui={props.ui} t={props.t} />
              <Text class="border-t border-border pt-2 font-medium text-foreground">
                {props.t("firmware-update-local_selected", { name: item().imageName })}
              </Text>
              <CardDescription>
                {props.t(`devices-fw-source-${item().source}`)}
                {item().provenance ? ` · ${item().provenance}` : ""}
              </CardDescription>
              <If when={item().sha256}>
                {(hash) => (
                  <Text
                    class="font-mono text-muted-foreground"
                    style={{ ...typeXsStyle(), userSelect: "text", writingDirection: "ltr" }}
                  >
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
        <Button
          testID="fw-review-cancel"
          class="pointer-coarse:min-h-12"
          label={props.t("devices-fw-cancel")}
          disabled={busy()}
          onPress={() => props.onClose(false)}
        />
        <Button
          testID="fw-review-confirm"
          class="pointer-coarse:min-h-12"
          variant={bootloader() ? "destructive" : "primary"}
          label={props.t("devices-fw-confirm")}
          busy={busy()}
          disabled={!props.items.length}
          onPress={() => void confirm()}
        />
      </View>
    </Dialog>
  );
}
