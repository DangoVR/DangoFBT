import { computed, reduceMotion, split, Text } from "nsh";
import {
  Dialog as BaseDialog,
  Popover as BasePopover,
  Sheet as BaseSheet,
  Toast as BaseToast,
  ToastStack as BaseToastStack,
  Tooltip as BaseTooltip,
  type DialogProps as BaseDialogProps,
  type PopoverProps as BasePopoverProps,
  type SheetProps as BaseSheetProps,
  type ToastProps as BaseToastProps,
  type ToastStackProps as BaseToastStackProps,
  type TooltipProps as BaseTooltipProps,
} from "nsh/base";
import { activeSansStyle, backdrop, popupEnter, popupExit, popupMotion, popupSurface } from "./styles";

// Alerts deliberately keep the platform's confirmation UI and action roles.
export { AlertDialog, ToastManager } from "nsh/base";
export type { AlertDialogAction, AlertDialogOptions, AlertDialogResult } from "nsh/base";

export type DialogProps = Omit<BaseDialogProps, "backdropClass" | "backdropStyle">;

/** A centred modal with NSH's native focus, dismissal and presentation. */
export function Dialog(props: DialogProps) {
  const [own, rest] = split(props, ["open", "class", "style", "animation", "children"]);
  const isOpen = computed(() => own.open !== false);
  const hasWidth = /(?:^|\s)(?:[a-z0-9_-]+:)*w-/.test(own.class ?? "");
  const hasMaxWidth = /(?:^|\s)(?:[a-z0-9_-]+:)*max-w-/.test(own.class ?? "");
  return (
    <BaseDialog
      {...rest}
      open={isOpen()}
      class={`m-auto ${hasWidth ? "" : "w-[90%] "}${hasMaxWidth ? "" : "max-w-sm "}gap-3 p-4 ${popupSurface} ${own.class ?? ""}`}
      style={[activeSansStyle(), own.style]}
      backdropClass={backdrop}
      animation={reduceMotion() && own.animation !== "none" ? "fade" : own.animation ?? "slide"}
    >
      {own.children}
    </BaseDialog>
  );
}

export type SheetProps = Omit<BaseSheetProps, "popupStyle" | "backdropClass" | "backdropStyle" |
  "grabberClass" | "grabberStyle" | "footerClass" | "footerStyle">;

/** Edge-attached overlay with native drag, detents and back handling. */
export function Sheet(props: SheetProps) {
  const [own, rest] = split(props, ["popupClass", "children"]);
  return (
    <BaseSheet
      {...rest}
      popupClass={`gap-3 p-4 pb-[calc(env(safe-area-inset-bottom)+16px)] ${popupSurface} ${own.popupClass ?? ""}`}
      popupStyle={activeSansStyle()}
      backdropClass={backdrop}
      grabberClass="h-1 w-9 self-center rounded-full bg-muted-foreground"
      footerClass="flex-row flex-wrap items-center justify-end gap-2 border-t border-border pt-3"
    >
      {own.children}
    </BaseSheet>
  );
}

export type PopoverProps = Omit<BasePopoverProps, "popupStyle" | "popupStartingClass" | "popupStartingStyle" |
  "popupEndingClass" | "popupEndingStyle">;

/** Anchors contextual controls to the caller's trigger. */
export function Popover(props: PopoverProps) {
  const [own, rest] = split(props, ["popupClass", "children"]);
  return (
    <BasePopover
      {...rest}
      popupClass={`${popupSurface} ${popupMotion} gap-2 p-3 ${own.popupClass ?? ""}`}
      popupStyle={activeSansStyle()}
      popupStartingClass={popupEnter}
      popupEndingClass={popupExit}
    >
      {own.children}
    </BasePopover>
  );
}

export type TooltipProps = Omit<BaseTooltipProps, "startingClass" | "startingStyle" | "endingClass" | "endingStyle"> & {
  label?: string;
};

/** Supply as a control's tooltip slot; NSH manages hover and keyboard focus. */
export function Tooltip(props: TooltipProps) {
  const [own, rest] = split(props, ["class", "style", "label", "children"]);
  return (
    <BaseTooltip
      {...rest}
      class={`${popupSurface} ${popupMotion} max-w-xs px-2 py-1 ${own.class ?? ""}`}
      style={[activeSansStyle(), own.style]}
      startingClass="opacity-0"
      endingClass="opacity-0 duration-140 ease-in motion-reduce:duration-100"
    >
      <If when={own.label !== undefined}><Text class="text-(length:--type-xs) text-popover-foreground">{own.label}</Text></If>
      {own.children}
    </BaseTooltip>
  );
}

export type ToastStackProps = BaseToastStackProps;

/** Arranges caller-managed toasts, keeping the native stack's swipe and focus behavior. */
export function ToastStack(props: ToastStackProps) {
  const [own, rest] = split(props, ["class", "placement", "children"]);
  return (
    <BaseToastStack
      {...rest}
      placement={own.placement ?? "bottomRight"}
      class={`w-full max-w-xs ${own.class ?? ""}`}
    >
      {own.children}
    </BaseToastStack>
  );
}

export type ToastProps = Omit<BaseToastProps, "startingClass" | "endingClass" | "swipingClass"> & {
  title: string;
  description?: string;
};

/** One announcement for a ToastStack, with an optional action in its children. */
export function Toast(props: ToastProps) {
  const [own, rest] = split(props, ["class", "style", "title", "description", "accessibilityLabel", "children"]);
  return (
    <BaseToast
      {...rest}
      accessibilityLabel={own.accessibilityLabel ?? (own.description ? `${own.title}. ${own.description}` : own.title)}
      class={`${popupSurface} ${popupMotion} gap-1 px-4 py-3 ${own.class ?? ""}`}
      style={[activeSansStyle(), own.style]}
      startingClass="opacity-0 motion-safe:translate-y-2"
      endingClass={popupExit}
      swipingClass="transition-none"
    >
      <Text class="text-(length:--type-sm) font-semibold text-popover-foreground">{own.title}</Text>
      <If when={own.description !== undefined}><Text class="text-(length:--type-sm) text-muted-foreground">{own.description}</Text></If>
      {own.children}
    </BaseToast>
  );
}
