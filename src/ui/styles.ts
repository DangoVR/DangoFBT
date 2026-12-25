import { signal, type TextStyle } from "nsh";

// Explicit font-family style propagated across root surfaces and portals.
export const activeSansStyle = signal<TextStyle | undefined>(undefined);

export type ControlSize = "sm" | "md" | "lg";

export const controlSize = {
  sm: "min-h-7 px-2 py-1 text-(length:--type-xs) pointer-coarse:min-h-9 pointer-coarse:px-2.5 pointer-coarse:text-(length:--type-xs)",
  md: "min-h-8 px-3 py-1.5 text-(length:--type-sm) pointer-coarse:min-h-10 pointer-coarse:px-3 pointer-coarse:text-(length:--type-sm)",
  lg: "min-h-10 px-4 py-2 text-(length:--type-base) pointer-coarse:min-h-11",
} satisfies Record<ControlSize, string>;

export const squareControlSize = {
  sm: "size-7 pointer-coarse:size-9",
  md: "size-8 pointer-coarse:size-10",
  lg: "size-10 pointer-coarse:size-11",
} satisfies Record<ControlSize, string>;

export const iconSize = { sm: 14, md: 16, lg: 20 } satisfies Record<ControlSize, number>;
export const focusRing = "focus-visible:ring-2 focus-visible:ring-ring";
// Interpolating tracker shadows would create a new blur bitmap between each pair of glow levels.
export const controlMotion = "transition-[color,opacity,transform,filter] duration-120 ease-out motion-reduce:transition-none";
export const trackerGlowMotion = "transition-[opacity,transform,filter] motion-reduce:transition-none";
export const pressScale = "motion-safe:active:scale-(--press-scale)";
export const revealSpring = { damping: 22, stiffness: 260 };

export const fieldSurface = "rounded-(--radius) border border-input bg-muted text-foreground aria-invalid:border-destructive";
export const popupSurface = "rounded-(--radius) border border-border bg-popover font-sans text-popover-foreground shadow-md";
export const backdrop = "bg-scrim/60";
export const popupMotion = "transition duration-180 ease-out motion-reduce:duration-100";
export const popupEnter = "opacity-0 motion-safe:scale-95";
export const popupExit = "opacity-0 motion-safe:scale-95 duration-140 ease-in motion-reduce:duration-100";
