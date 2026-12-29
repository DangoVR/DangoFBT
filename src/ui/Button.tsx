import { cleanup, split, Text, type ViewRef } from "nsh";
import { Button as BaseButton, type ButtonProps as BaseButtonProps } from "nsh/base";
import { forwardRef, registerFocusable } from "../lib/gamepadNav";
import { Icon, type IconName, type IconTone } from "./Icon";
import { controlMotion, controlSize, focusRing, iconSize, pressScale, squareControlSize, type ControlSize } from "./styles";

export type ButtonVariant = "primary" | "secondary" | "card" | "ghost" | "warning" | "destructive";

const variants = {
  primary: { class: "bg-primary text-primary-foreground hover:opacity-90 active:opacity-80", tone: "primary-foreground" },
  secondary: { class: "bg-secondary text-secondary-foreground hover:bg-accent hover:text-accent-foreground active:opacity-75", tone: "secondary-foreground" },
  card: { class: "border border-border bg-card text-card-foreground hover:bg-secondary hover:text-secondary-foreground active:opacity-75", tone: "foreground" },
  ghost: { class: "text-foreground hover:bg-accent hover:text-accent-foreground active:opacity-75", tone: "foreground" },
  warning: { class: "border border-warning/45 bg-warning/15 text-warning-text hover:bg-warning/25 hover:text-warning-text active:bg-warning/35", tone: "warning-text" },
  destructive: { class: "border border-destructive/45 bg-destructive/15 text-destructive hover:bg-destructive/25 hover:text-destructive active:bg-destructive/35", tone: "destructive" },
} satisfies Record<ButtonVariant, { class: string; tone: IconTone }>;

const buttonBase = `flex-row items-center justify-center gap-2 rounded-(--radius) font-medium ${focusRing} ${controlMotion} ${pressScale} disabled:opacity-50 aria-busy:opacity-75`;

export type ButtonProps = BaseButtonProps & {
  variant?: ButtonVariant;
  size?: ControlSize;
  label?: string;
  icon?: IconName;
  iconTone?: IconTone;
};

/** A labelled action, optionally with a leading icon or composed content. */
export function Button(props: ButtonProps) {
  const [own, rest] = split(props, ["variant", "size", "class", "label", "icon", "iconTone", "children", "disabled", "busy", "accessibilityLabel", "ref"]);
  let viewRef: ViewRef | undefined;
  cleanup(registerFocusable({
    getRef: () => viewRef,
    activate: () => {
      if (!own.disabled && !own.busy) rest.onPress?.();
    },
    isDisabled: () => Boolean(own.disabled || own.busy),
  }));
  return (
    <BaseButton
      {...rest}
      ref={(node) => {
        viewRef = node;
        forwardRef(own.ref, node);
      }}
      busy={own.busy}
      disabled={own.disabled || own.busy}
      accessibilityLabel={own.accessibilityLabel ?? own.label}
      class={`${buttonBase} ${controlSize[own.size ?? "md"]} ${variants[own.variant ?? "secondary"].class} ${own.class ?? ""}`}
    >
      <If when={own.busy || own.icon}>
        <Icon
          name={own.busy ? "loader" : own.icon!}
          size={iconSize[own.size ?? "md"]}
          tone={own.iconTone ?? variants[own.variant ?? "secondary"].tone}
          class={own.busy ? "motion-safe:animate-spin" : undefined}
        />
      </If>
      <If when={own.label !== undefined}>
        <Text style={{ textAlignVertical: "center" }} class="min-w-0 shrink leading-tight">{own.label}</Text>
      </If>
      {own.children}
    </BaseButton>
  );
}

export type IconButtonProps = Omit<ButtonProps, "children" | "label" | "icon" | "accessibilityLabel"> & {
  icon: IconName;
  accessibilityLabel: string;
};

/** A square action with a required accessible name. */
export function IconButton(props: IconButtonProps) {
  const [own, rest] = split(props, ["variant", "size", "class", "icon", "iconTone", "disabled", "busy", "ref"]);
  let viewRef: ViewRef | undefined;
  cleanup(registerFocusable({
    getRef: () => viewRef,
    activate: () => {
      if (!own.disabled && !own.busy) rest.onPress?.();
    },
    isDisabled: () => Boolean(own.disabled || own.busy),
  }));
  return (
    <BaseButton
      {...rest}
      ref={(node) => {
        viewRef = node;
        forwardRef(own.ref, node);
      }}
      busy={own.busy}
      disabled={own.disabled || own.busy}
      class={`${buttonBase} ${squareControlSize[own.size ?? "md"]} ${variants[own.variant ?? "ghost"].class} ${own.class ?? ""}`}
    >
      <Icon
        name={own.busy ? "loader" : own.icon}
        size={iconSize[own.size ?? "md"]}
        tone={own.iconTone ?? variants[own.variant ?? "ghost"].tone}
        class={own.busy ? "motion-safe:animate-spin" : undefined}
      />
    </BaseButton>
  );
}
