export type ControlSize = "sm" | "md" | "lg";

export const controlSize = {
  sm: "min-h-7 px-2 py-1 text-(length:--type-xs) pointer-coarse:min-h-12 pointer-coarse:min-w-12 pointer-coarse:text-(length:--type-base)",
  md: "min-h-8 px-3 py-1.5 text-(length:--type-sm) pointer-coarse:min-h-12 pointer-coarse:min-w-12 pointer-coarse:text-(length:--type-base)",
  lg: "min-h-10 px-4 py-2 text-(length:--type-base) pointer-coarse:min-h-12 pointer-coarse:min-w-12",
} satisfies Record<ControlSize, string>;

export const squareControlSize = {
  sm: "size-7 pointer-coarse:size-12",
  md: "size-8 pointer-coarse:size-12",
  lg: "size-10 pointer-coarse:size-12",
} satisfies Record<ControlSize, string>;

export const iconSize = { sm: 14, md: 16, lg: 20 } satisfies Record<ControlSize, number>;
export const focusRing = "focus-visible:ring-2 focus-visible:ring-ring";
export const controlMotion = "transition duration-120 ease-out motion-reduce:transition-none";
export const pressScale = "motion-safe:active:scale-(--press-scale)";
export const revealSpring = { damping: 22, stiffness: 260 };

export const fieldSurface = "rounded-(--radius) border border-input bg-muted text-foreground aria-invalid:border-destructive";
export const popupSurface = "rounded-(--radius) border border-border bg-popover font-sans text-popover-foreground shadow-md";
export const backdrop = "bg-scrim/60";
export const popupMotion = "transition duration-180 ease-out motion-reduce:duration-100";
export const popupEnter = "opacity-0 motion-safe:scale-95";
export const popupExit = "opacity-0 motion-safe:scale-95 duration-140 ease-in motion-reduce:duration-100";
