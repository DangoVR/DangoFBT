import { Text, View } from "nsh";
import type { Translate } from "../store";
import type { RemoteReceiver } from "../store/hidForward";
import { Badge } from "../ui";

const ms = (us: number | null) => us == null ? "—" : `${(us / 1000).toFixed(1)} ms`;
const percent = (permille: number | null) => permille == null ? "—" : `${(permille / 10).toFixed(1)}%`;

/** Keep network delivery and ESB packet loss separate, even when the values coincide. */
export function RemoteHidLink(props: { device: RemoteReceiver; t: Translate; detailed?: boolean; relay?: boolean }) {
  return (
    <View class="min-w-0 gap-1.5" testID="hid-link">
      <View class="min-w-0 flex-row flex-wrap items-center gap-2">
        <Badge status="ok" label={props.t(props.relay ? "hid-forward-relay" : "hid-forward-remote")} />
        <Text class="min-w-0 shrink text-(length:--type-xs) font-medium text-foreground">{props.device.peer}</Text>
        <Text class="font-mono text-(length:--type-xs) text-muted-foreground">{`RTT ${ms(props.device.rttUs)}`}</Text>
        <Text class="text-(length:--type-xs) text-muted-foreground">{props.t("hid-forward-network", { loss: percent(props.device.lossPermille) })}</Text>
      </View>
      <If when={props.detailed}>
        <View class="min-w-0 flex-row flex-wrap gap-x-4 gap-y-1">
          <If when={!props.relay}>
            <Text class="font-mono text-(length:--type-xs) text-muted-foreground">{`OWD ${ms(props.device.owdUs)}`}</Text>
            <Text class="text-(length:--type-xs) text-muted-foreground">{props.t("hid-forward-radio", { loss: percent(props.device.esbLossPermille) })}</Text>
          </If>
          <Text class="text-(length:--type-xs) text-muted-foreground">{props.t("hid-forward-jitter", { time: ms(props.device.jitterUs) })}</Text>
          <Text class="text-(length:--type-xs) text-muted-foreground">{props.t("hid-forward-redundancy", {
            mode: props.device.redundancy ? `Copy-${props.device.redundancy}` : props.t("settings-driver-status-badge-disabled"),
          })}</Text>
        </View>
      </If>
    </View>
  );
}
