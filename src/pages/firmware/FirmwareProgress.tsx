import { Text, View } from "nsh";
import { Badge, Progress } from "../../ui";
import type { FirmwareTarget, TransferProgress } from "./firmwareBackend";

const stages: Record<TransferProgress["stage"], string> = {
  queued: "Queued", downloading: "Downloading firmware", connecting: "Connecting", authenticating: "Authenticating",
  "waiting-for-bootloader": "Waiting for bootloader", uploading: "Uploading", verifying: "Verifying firmware",
  rebooting: "Rebooting tracker", provisioning: "Setting up Wi-Fi", complete: "Complete", failed: "Failed",
};

export function firmwareTransportLabel(target: FirmwareTarget) {
  return target.method === "ota" ? `ESP OTA (TCP port ${target.port})` : `Serial (${target.port})`;
}

export function FirmwareProgress(props: { targetLabel: string; progress: TransferProgress }) {
  const percent = () => props.progress.stage === "complete" ? 100 : props.progress.percent;
  const indeterminate = () => props.progress.stage !== "failed" && props.progress.stage !== "queued" && percent() === undefined;
  const message = () => {
    const progress = props.progress;
    if (progress.stage === "failed") return progress.error;
    return progress.stage === "complete" ? null : progress.detail;
  };
  return (
    <View class="gap-2">
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <Badge label={stages[props.progress.stage]} status={props.progress.stage === "complete" ? "ok" : props.progress.stage === "failed" ? "error" : "info"} />
        <If when={percent() !== undefined}>
          <Text class="text-sm tabular-nums text-muted-foreground">{Math.round(percent() ?? 0)}%</Text>
        </If>
      </View>
      <Progress accessibilityLabel={`${props.targetLabel}: ${stages[props.progress.stage]}`} value={percent() ?? 0} indeterminate={indeterminate()} />
      <If when={message()}>
        <Text class={props.progress.stage === "failed" ? "text-sm text-destructive" : "text-sm text-muted-foreground"}>{message()}</Text>
      </If>
    </View>
  );
}
