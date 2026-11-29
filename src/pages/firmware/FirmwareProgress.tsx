import { Text, View } from "nsh";
import type { Translate } from "../../store";
import { Badge, Progress } from "../../ui";
import type { FirmwareTarget, TransferProgress } from "./firmwareBackend";

const stages: Record<TransferProgress["stage"], string> = {
  queued: "Queued", downloading: "Downloading firmware", connecting: "Connecting", authenticating: "Authenticating",
  "waiting-for-bootloader": "Waiting for bootloader", uploading: "Uploading", verifying: "Verifying firmware",
  rebooting: "Rebooting tracker", provisioning: "Setting up Wi-Fi", complete: "Complete", failed: "Failed",
};

export function firmwareTransportLabel(target: FirmwareTarget, t?: Translate) {
  if (target.method === "ota") {
    return t ? t("firmware-transport-ota", { port: target.port }) : `ESP OTA (TCP port ${target.port})`;
  }
  return t ? t("firmware-transport-serial", { port: target.port }) : `Serial (${target.port})`;
}

export function FirmwareProgress(props: { targetLabel: string; progress: TransferProgress; t?: Translate }) {
  const percent = () => props.progress.stage === "complete" ? 100 : props.progress.percent;
  const indeterminate = () => props.progress.stage !== "failed" && props.progress.stage !== "queued" && percent() === undefined;
  const stageLabel = () => props.t ? props.t(`firmware-stage-${props.progress.stage}`) : stages[props.progress.stage];
  const message = () => {
    const progress = props.progress;
    if (progress.stage === "failed") return progress.error;
    return progress.stage === "complete" ? null : progress.detail;
  };
  return (
    <View class="gap-2">
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <Badge label={stageLabel()} status={props.progress.stage === "complete" ? "ok" : props.progress.stage === "failed" ? "error" : "info"} />
        <If when={percent() !== undefined}>
          <Text class="text-(length:--type-sm) tabular-nums text-muted-foreground">{Math.round(percent() ?? 0)}%</Text>
        </If>
      </View>
      <Progress accessibilityLabel={`${props.targetLabel}: ${stageLabel()}`} value={percent() ?? 0} indeterminate={indeterminate()} />
      <If when={message()}>
        <Text class={props.progress.stage === "failed" ? "text-(length:--type-sm) text-destructive" : "text-(length:--type-sm) text-muted-foreground"}>{message()}</Text>
      </If>
    </View>
  );
}
