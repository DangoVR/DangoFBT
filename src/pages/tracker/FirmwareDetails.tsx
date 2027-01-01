import { computed, Text, View } from "nsh";
import { formatCalendarDate, type DateFormatPreference } from "../../lib/dateFormat";
import type { DeviceFirmware, EngineStore, Translate } from "../../store";
import { CardTitle, IconButton, Tooltip } from "../../ui";
import { DetailMetric } from "./detailState";

export function HardwareHeader(props: {
  t: Translate;
  title?: string;
  state: DeviceFirmware["firmwareQueryState"];
  onRefresh: () => void;
}) {
  return (
    <View class="gap-1">
      <View class="flex-row items-center justify-between gap-2">
        <CardTitle class="min-w-0 shrink">{props.title ?? props.t("tracker-detail-hardware_radio")}</CardTitle>
        <If when={props.state}>
          <IconButton
            testID="firmware-refresh" icon="rotate-ccw" size="sm" class="pointer-coarse:min-h-12 pointer-coarse:min-w-12"
            accessibilityLabel={props.t("device-firmware-refresh")}
            tooltip={<Tooltip label={props.t("device-firmware-refresh")} />}
            busy={props.state === "pending"} onPress={props.onRefresh}
          />
        </If>
      </View>
      <If when={props.state && props.state !== "idle"}>
        <Text class={props.state === "failed" ? "text-(length:--type-xs) text-destructive" : "text-(length:--type-xs) text-muted-foreground"}>
          {props.t(props.state === "failed" ? "device-firmware-failed"
            : props.state === "pending" ? "device-firmware-pending" : "device-firmware-success")}
        </Text>
      </If>
    </View>
  );
}

export function FirmwareDetails(props: {
  device: DeviceFirmware | null;
  kind: "tracker" | "dongle";
  store: EngineStore;
  dateFormat?: () => DateFormatPreference | undefined;
}) {
  const t: Translate = (key, args) => props.store.t(key, args);
  const build = computed(() => {
    const date = props.device?.firmwareDate;
    const time = props.device?.buildTime;
    if (!date) return time;
    const formatted = formatCalendarDate(date, props.dateFormat?.() ?? "auto", props.store.locale());
    return time ? `${formatted} ${time}` : formatted;
  });
  const bootloader = computed(() => {
    const type = props.device?.bootloaderType;
    const version = props.device?.bootloaderVersion;
    return version ? `${type || "UF2"} ${version}` : type;
  });
  return (
    <>
      <DetailMetric label={t(props.kind === "tracker" ? "tracker-settings-update-title" : "dongle-settings-update-title")} value={props.device?.firmwareVersion} />
      <DetailMetric label={t("tracker-settings-build-date")} value={build()} />
      <If when={bootloader()}>
        <DetailMetric label={t("tracker-settings-bootloader")} value={bootloader()} />
      </If>
      <If when={props.kind === "tracker" || props.device?.protocolVersion != null}>
        <DetailMetric label={t("tracker-infos-network_version")} value={props.device?.protocolVersion} />
      </If>
      <If when={props.device?.otaProtocolVersion != null}>
        <DetailMetric label={t("device-firmware-ota")} value={props.device?.otaProtocolVersion} />
      </If>
      <If when={props.device?.firmwareSize != null}>
        <DetailMetric label={t("device-firmware-size")} value={`${props.device?.firmwareSize} B`} />
      </If>
      <If when={props.device?.flashBase}>
        <DetailMetric label={t("device-firmware-flash-base")} value={props.device?.flashBase} />
      </If>
      <If when={props.device?.boardTarget}>
        <View class="min-w-0 gap-1 overflow-hidden py-0.5" style={{ gridColumn: "1 / -1" }}>
          <Text class="text-(length:--type-xs) text-muted-foreground">{t("device-firmware-target")}</Text>
          <View selectable class="w-full min-w-0">
            <Text testID="firmware-target" class="w-full font-mono text-(length:--type-xs) text-card-foreground">{props.device?.boardTarget}</Text>
          </View>
        </View>
      </If>
    </>
  );
}
