import { Text, View } from "nsh";
import { Icon, type IconName, type IconTone } from "./Icon";

export type Status = "ok" | "sleeping" | "timed-out" | "occluded" | "disconnected" | "error" | "warning" | "info";

const statuses = {
  ok: { icon: "check", tone: "success" },
  sleeping: { icon: "moon", tone: "muted-foreground" },
  "timed-out": { icon: "clock", tone: "warning-text" },
  occluded: { icon: "eye-off", tone: "warning-text" },
  disconnected: { icon: "wifi-off", tone: "muted-foreground" },
  error: { icon: "alert-circle", tone: "destructive" },
  warning: { icon: "alert-triangle", tone: "warning-text" },
  info: { icon: "info", tone: "ring" },
} satisfies Record<Status, { icon: IconName; tone: IconTone }>;

/** A compact status mark. Give a stand-alone mark a localized accessible label. */
export function StatusDot(props: { status: Status; accessibilityLabel?: string; class?: string }) {
  return (
    <Icon
      name={statuses[props.status].icon}
      tone={statuses[props.status].tone}
      size={12}
      accessibilityLabel={props.accessibilityLabel}
      class={props.class}
    />
  );
}

/** A badge with a visible localized label and, optionally, a status mark. */
export function Badge(props: { label: string; status?: Status; testID?: string; class?: string; textClass?: string }) {
  return (
    <View testID={props.testID} class={`min-h-6 flex-row items-center justify-center gap-1.5 self-start rounded-full bg-muted px-2.5 py-0.5 ${props.class ?? ""}`}>
      <If when={props.status}>
        {(status) => <StatusDot status={status()} />}
      </If>
      <Text
        style={{ numberOfLines: 1, textAlignVertical: "center" }}
        class={`truncate text-(length:--type-xs) font-medium leading-tight text-foreground ${props.textClass ?? ""}`}
      >
        {props.label}
      </Text>
    </View>
  );
}
