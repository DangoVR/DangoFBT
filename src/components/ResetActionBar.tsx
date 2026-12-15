import { computed, Text, View } from "nsh";
import { mountingParts, type MountingGroup } from "../lib/trackerDisplay";
import type { ResetKind, Translate } from "../store/types";
import { Button } from "../ui/Button";
import { Icon, type IconName } from "../ui/Icon";
import { Progress } from "../ui/Navigation";

export type ResetActionId = "full" | "yaw" | "mounting" | MountingGroup;

/** The native reset's reported countdown, not a timer started by this view. */
export interface ResetCountdown {
  readonly action: ResetActionId;
  readonly durationMs: number;
  readonly elapsedMs: number;
}

export interface ResetActionBarProps {
  t: Translate;
  onReset: (reset: ResetKind, action: ResetActionId) => void;
  groups: readonly MountingGroup[];
  countdown?: ResetCountdown | null;
  disabled?: boolean;
  disabledActions?: readonly ResetActionId[];
  /** Use the active mounting method for the all-parts action. */
  mountingKind?: "MountingPose" | "MountingStep";
  /** Enlarge button targets for VR / touch layouts (`>= 48dp`). */
  largeTargets?: boolean;
}

const actions = {
  full: { label: "reset-full", icon: "reset", reset: { kind: "Full" } },
  yaw: { label: "reset-yaw", icon: "reset", reset: { kind: "Yaw" } },
  mounting: { label: "reset-mounting", icon: "tracker", reset: { kind: "MountingPose" } },
  feet: { label: "reset-mounting-feet", icon: "bone", reset: { kind: "MountingPose", parts: mountingParts.feet } },
  fingers: { label: "reset-mounting-fingers", icon: "body-fingers-left", reset: { kind: "MountingPose", parts: mountingParts.fingers } },
  toes: { label: "reset-mounting-toes", icon: "body-toe-left", reset: { kind: "MountingPose", parts: mountingParts.toes } },
} as const satisfies Record<ResetActionId, { label: string; icon: IconName; reset: ResetKind }>;
const stepMounting: ResetKind = { kind: "MountingStep" };

/** Full, yaw and mounting actions, with numeric and progress feedback while a reset is pending. */
export function ResetActionBar(props: ResetActionBarProps) {
  const progress = computed(() => {
    const countdown = props.countdown;
    if (!countdown) return null;
    const duration = Math.max(0, countdown.durationMs);
    const elapsed = Math.max(0, Math.min(duration, countdown.elapsedMs));
    return {
      action: countdown.action,
      percent: duration > 0 ? (100 * elapsed) / duration : 100,
      seconds: Math.ceil((duration - elapsed) / 1_000),
    };
  });

  return (
    <View class="gap-2">
      <View class="flex-row flex-wrap items-center gap-2">
        <Each of={["full", "yaw", "mounting", ...props.groups] as ResetActionId[]} key={(id) => id}>
          {(id) => {
            const isCounting = () => props.countdown?.action === id();
            const label = () => {
              const active = progress();
              return active && active.action === id()
                ? `${active.seconds}s`
                : props.t(actions[id()].label);
            };
            return (
              <Button
                testID={`reset-${id()}`}
                size={props.largeTargets ? "lg" : "sm"}
                class={`${props.largeTargets ? "min-h-12 min-w-12" : ""} ${isCounting() ? "border-2 border-ring" : ""}`.trim() || undefined}
                variant={id() === "full" ? "primary" : "secondary"}
                accessibilityLabel={props.t(actions[id()].label)}
                label={label()}
                icon={isCounting() ? undefined : actions[id()].icon}
                disabled={props.disabled || (props.countdown != null && !isCounting()) || props.disabledActions?.includes(id())}
                onPress={() => props.onReset(id() === "mounting" && props.mountingKind === "MountingStep"
                  ? stepMounting : actions[id()].reset, id())}
              />
            );
          }}
        </Each>
      </View>
      <If when={progress()}>
        {(current) => (
          <Progress value={current().percent} accessibilityLabel={props.t(actions[current().action].label)}>
            <View class="flex-row items-center gap-2">
              <Icon name="clock" tone="muted-foreground" />
              <Text>{props.t(actions[current().action].label)}</Text>
              <Text class="tabular-nums text-muted-foreground">{current().seconds} s</Text>
            </View>
          </Progress>
        )}
      </If>
    </View>
  );
}
