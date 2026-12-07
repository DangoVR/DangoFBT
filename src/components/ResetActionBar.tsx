import { computed, Text, View } from "nsh";
import type { Bone, ResetKind, Translate } from "../store/types";
import { Button } from "../ui/Button";
import { Icon, type IconName } from "../ui/Icon";
import { Progress } from "../ui/Navigation";

export type ResetActionId = "full" | "yaw" | "mounting" | "feet" | "fingers";

/** The native reset's reported countdown, not a timer started by this view. */
export interface ResetCountdown {
  readonly action: ResetActionId;
  readonly durationMs: number;
  readonly elapsedMs: number;
}

export interface ResetActionBarProps {
  t: Translate;
  onReset: (reset: ResetKind) => void;
  countdown?: ResetCountdown | null;
  disabled?: boolean;
  disabledActions?: readonly ResetActionId[];
  /** Use the active mounting method for the all-parts action. */
  mountingKind?: "MountingPose" | "MountingStep";
  /** Enlarge button targets for VR / touch layouts (`>= 48dp`). */
  largeTargets?: boolean;
}

const fingerBones = (["Left", "Right"] as const).flatMap<Bone>((side) => [
  `${side}ThumbMetacarpal`, `${side}ThumbProximal`, `${side}ThumbDistal`,
  ...(["Index", "Middle", "Ring", "Little"] as const).flatMap<Bone>((finger) => [
    `${side}${finger}Proximal`, `${side}${finger}Intermediate`, `${side}${finger}Distal`,
  ]),
]);

const actions = {
  full: { label: "reset-full", icon: "reset", reset: { kind: "Full" } },
  yaw: { label: "reset-yaw", icon: "reset", reset: { kind: "Yaw" } },
  mounting: { label: "reset-mounting", icon: "tracker", reset: { kind: "MountingPose" } },
  feet: { label: "reset-mounting-feet", icon: "bone", reset: { kind: "MountingPose", parts: ["LeftFoot", "RightFoot"] } },
  fingers: { label: "reset-mounting-fingers", icon: "bone", reset: { kind: "MountingPose", parts: fingerBones } },
} as const satisfies Record<ResetActionId, { label: string; icon: IconName; reset: ResetKind }>;
const actionIds: readonly ResetActionId[] = ["full", "yaw", "mounting", "feet", "fingers"];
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
        <Each of={actionIds}>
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
                  ? stepMounting : actions[id()].reset)}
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
