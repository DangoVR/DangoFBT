/**
 * DangoFBT Plugin UI Kit type declarations.
 *
 * Self-contained declaration of the host-injected themed UI components and
 * read-only 3D calibration preview wrapper exposed to NSH extensions.
 * Extensions import only this declaration (together with `nsh` / `nsh/base`
 * types from `.nsh/types`) without bundling duplicate UI primitives or
 * referencing internal host paths.
 */
import type { JSX, StyleProp, TextProps, ViewProps, ViewStyle } from "nsh";
import type {
  AccordionItemProps as BaseAccordionItemProps,
  AccordionProps as BaseAccordionProps,
  AlertDialogAction,
  AlertDialogInput,
  AlertDialogModule,
  AlertDialogOptions,
  AlertDialogPresentation,
  AlertDialogResult,
  AlertDialogRole,
  ButtonProps as BaseButtonProps,
  CheckboxProps as BaseCheckboxProps,
  DialogProps as BaseDialogProps,
  InputProps as BaseInputProps,
  NumberInputProps as BaseNumberInputProps,
  PopoverProps as BasePopoverProps,
  ProgressProps as BaseProgressProps,
  RadioGroupProps as BaseRadioGroupProps,
  SelectEntry,
  SelectGroup,
  SelectItem,
  SelectProps as BaseSelectProps,
  SheetProps as BaseSheetProps,
  SliderProps as BaseSliderProps,
  SwitchProps as BaseSwitchProps,
  TabsProps as BaseTabsProps,
  ToggleProps as BaseToggleProps,
  TooltipProps as BaseTooltipProps,
} from "nsh/base";

export type {
  AlertDialogAction,
  AlertDialogInput,
  AlertDialogModule,
  AlertDialogOptions,
  AlertDialogPresentation,
  AlertDialogResult,
  AlertDialogRole,
  SelectEntry,
  SelectGroup,
  SelectItem,
};

export type PluginUiControlSize = "sm" | "md" | "lg";

export type PluginUiStatus =
  | "ok"
  | "sleeping"
  | "timed-out"
  | "occluded"
  | "disconnected"
  | "error"
  | "warning"
  | "info";

export type PluginUiIconTone =
  | "foreground"
  | "muted-foreground"
  | "primary"
  | "primary-foreground"
  | "secondary-foreground"
  | "accent-foreground"
  | "ring"
  | "success"
  | "warning"
  | "warning-text"
  | "destructive"
  | "special"
  | "lock";

export type PluginUiIconName =
  | "activity"
  | "alert-circle"
  | "alert-triangle"
  | "arrow-down"
  | "arrow-left"
  | "arrow-right"
  | "arrow-up"
  | "bar-chart"
  | "battery"
  | "battery-0"
  | "battery-1"
  | "battery-2"
  | "battery-charging"
  | "bell"
  | "body"
  | "body-fingers-left"
  | "body-fingers-right"
  | "body-foot-left"
  | "body-foot-right"
  | "body-hand-left"
  | "body-hand-right"
  | "body-hip"
  | "body-lower-arm-left"
  | "body-lower-arm-right"
  | "body-lower-chest"
  | "body-lower-leg-left"
  | "body-lower-leg-right"
  | "body-lower-waist"
  | "body-neck"
  | "body-shoulder-left"
  | "body-shoulder-right"
  | "body-toe-left"
  | "body-toe-right"
  | "body-upper-arm-left"
  | "body-upper-arm-right"
  | "body-upper-chest"
  | "body-upper-leg-left"
  | "body-upper-leg-right"
  | "body-upper-waist"
  | "bone"
  | "bug"
  | "camera"
  | "check"
  | "checklist"
  | "chevron-down"
  | "chevron-left"
  | "chevron-right"
  | "chevron-up"
  | "circle"
  | "circle-help"
  | "clock"
  | "close"
  | "controller"
  | "copy"
  | "crosshair"
  | "cube"
  | "download"
  | "external-link"
  | "eye"
  | "eye-off"
  | "folder"
  | "footprints"
  | "globe"
  | "hand"
  | "headset"
  | "home"
  | "info"
  | "keyboard"
  | "layout-grid"
  | "loader"
  | "lock"
  | "maximize"
  | "menu"
  | "minus"
  | "moon"
  | "more"
  | "panel-right-close"
  | "panel-right-open"
  | "pause"
  | "pencil"
  | "play"
  | "plug"
  | "plus"
  | "power"
  | "radio"
  | "record"
  | "refresh-cw"
  | "reset"
  | "rotate-ccw"
  | "router"
  | "ruler"
  | "search"
  | "settings"
  | "sliders"
  | "table"
  | "terminal"
  | "tracker"
  | "trash"
  | "unlock"
  | "upload"
  | "usb"
  | "user"
  | "wifi"
  | "wifi-0"
  | "wifi-1"
  | "wifi-2"
  | "wifi-off"
  | "wrench"
  | "zap";

export interface PluginUiStatusDotProps {
  status: PluginUiStatus;
  accessibilityLabel?: string;
  class?: string;
}

export interface PluginUiBadgeProps {
  label: string;
  status?: PluginUiStatus;
  testID?: string;
  class?: string;
  textClass?: string;
}

export type PluginUiButtonVariant =
  | "primary"
  | "secondary"
  | "card"
  | "ghost"
  | "warning"
  | "destructive";

export type PluginUiButtonProps = BaseButtonProps & {
  variant?: PluginUiButtonVariant;
  size?: PluginUiControlSize;
  label?: string;
  icon?: PluginUiIconName;
  iconTone?: PluginUiIconTone;
};

export type PluginUiIconButtonProps = Omit<
  PluginUiButtonProps,
  "children" | "label" | "icon" | "accessibilityLabel"
> & {
  icon: PluginUiIconName;
  accessibilityLabel: string;
};

export type PluginUiCardTitleProps = Omit<TextProps, "role">;

export type PluginUiSwitchProps = Omit<
  BaseSwitchProps,
  "trackClass" | "trackStyle" | "thumbClass" | "thumbStyle"
> & {
  label?: string;
  size?: PluginUiControlSize;
};

export type PluginUiCheckboxProps = Omit<
  BaseCheckboxProps,
  "indicator" | "indicatorClass" | "indicatorStyle"
> & {
  label?: string;
  size?: PluginUiControlSize;
};

export type PluginUiRadioOption = {
  value: string;
  label: string;
  disabled?: boolean;
};

export type PluginUiRadioGroupProps = Omit<BaseRadioGroupProps, "children"> & {
  options: readonly PluginUiRadioOption[];
  value: string | null;
  onChange: (event: { value: string }) => void;
  disabled?: boolean;
  size?: PluginUiControlSize;
};

export type PluginUiSliderProps = Omit<
  BaseSliderProps,
  | "trackClass"
  | "trackStyle"
  | "indicatorClass"
  | "indicatorStyle"
  | "rangeClass"
  | "rangeStyle"
  | "thumbClass"
  | "thumbStyle"
>;

export type PluginUiInputProps = BaseInputProps & {
  size?: PluginUiControlSize;
};

export type PluginUiNumberInputProps = Omit<
  BaseNumberInputProps,
  | "inputClass"
  | "inputStyle"
  | "decrementButton"
  | "decrementButtonClass"
  | "decrementButtonStyle"
  | "incrementButton"
  | "incrementButtonClass"
  | "incrementButtonStyle"
  | "controlsRight"
  | "controlsClass"
  | "controlsStyle"
> & {
  size?: PluginUiControlSize;
};

export type PluginUiToggleProps = BaseToggleProps & {
  label?: string;
  size?: PluginUiControlSize;
};

export interface PluginUiIconProps {
  name: PluginUiIconName;
  size?: number;
  tone?: PluginUiIconTone;
  accessibilityLabel?: string;
  class?: string;
}

export interface PluginUiMarkdownTextProps {
  content: string;
  class?: string;
}

export type PluginUiTabOption<T extends string = string> = {
  value: T;
  label: string;
  disabled?: boolean;
  testID?: string;
};

export type PluginUiTabsProps<T extends string = string> = Omit<
  BaseTabsProps,
  "children" | "indicatorClass" | "indicatorStyle"
> & {
  options: readonly PluginUiTabOption<T>[];
  value: T;
  onChange: (event: { value: T }) => void;
  size?: PluginUiControlSize;
};

export type PluginUiAccordionProps = BaseAccordionProps;

export type PluginUiAccordionItemProps = BaseAccordionItemProps & {
  label: string;
  headingLevel?: number;
  keepMounted?: boolean;
};

export interface PluginUiCollapsibleProps {
  open: boolean;
  onOpenChange: (event: { open: boolean }) => void;
  label: string;
  disabled?: boolean;
  class?: string;
  children?: JSX.Element;
}

export type PluginUiSelectProps = Omit<
  BaseSelectProps,
  | "value"
  | "defaultValue"
  | "trigger"
  | "margin"
  | "popupClass"
  | "popupStyle"
  | "popupStartingClass"
  | "popupStartingStyle"
  | "popupEndingClass"
  | "popupEndingStyle"
  | "backdropClass"
  | "backdropStyle"
  | "listClass"
  | "listStyle"
  | "itemClass"
  | "itemStyle"
  | "groupClass"
  | "groupStyle"
  | "searchClass"
  | "searchStyle"
  | "clearButton"
  | "clearButtonClass"
  | "clearButtonStyle"
> & {
  value: string | null;
  size?: PluginUiControlSize;
  triggerIcon?: PluginUiIconName;
};

export type PluginUiProgressProps = Omit<
  BaseProgressProps,
  "trackClass" | "trackStyle" | "indicatorClass" | "indicatorStyle"
>;

export type PluginUiDialogProps = Omit<BaseDialogProps, "backdropClass" | "backdropStyle">;

export type PluginUiSheetProps = Omit<
  BaseSheetProps,
  | "popupStyle"
  | "backdropClass"
  | "backdropStyle"
  | "grabberClass"
  | "grabberStyle"
  | "footerClass"
  | "footerStyle"
>;

export type PluginUiPopoverProps = Omit<
  BasePopoverProps,
  | "popupStyle"
  | "popupStartingClass"
  | "popupStartingStyle"
  | "popupEndingClass"
  | "popupEndingStyle"
>;

export type PluginUiTooltipProps = Omit<
  BaseTooltipProps,
  "startingClass" | "startingStyle" | "endingClass" | "endingStyle"
> & {
  label?: string;
};

export type CalibrationPreviewMode = "accel18" | "magSphere" | "gyroAxis";

export type CalibrationPreviewAxis = "x" | "y" | "z";

/** Low-frequency calibration progress update emitted by the native 3D guide. */
export interface CalibrationPreviewCoverageEvent {
  readonly mode: CalibrationPreviewMode;
  readonly covered: number;
  readonly total: number;
  readonly turns: number;
  readonly targetTurns: number;
  readonly rateDps: number;
}

/**
 * Declarative configuration for the host-rendered 3D IMU calibration guide.
 * The host reads live tracker orientation natively from Rust by `trackerKey`
 * without streaming raw high-frequency poses across JS.
 */
export interface CalibrationPreview3DProps {
  /** Live tracker key (`"<slot>:<generation>"`) bound to the native 3D pose pool. */
  readonly trackerKey: string;
  /** Visualization mode matching the active calibration workflow. */
  readonly mode: CalibrationPreviewMode;
  /** Session identifier used to reset guide state between calibration runs. */
  readonly sessionKey?: string;
  /** Board rotation axis when `mode` is `"gyroAxis"`. */
  readonly axis?: CalibrationPreviewAxis;
  /** Target revolution count when `mode` is `"gyroAxis"`. */
  readonly targetTurns?: number;
  /** Firmware-confirmed pose count when `mode` is `"accel18"`. */
  readonly firmwareCompletedCount?: number;
  /** Whether the guide actively records coverage from live tracker motion. */
  readonly active?: boolean;
  /** Monotonic counter incremented to reset accumulated guide coverage. */
  readonly resetToken?: number;
  /** Monotonic counter incremented to reset the 3D viewport camera. */
  readonly resetCamera?: number;
  /** Callback receiving low-frequency calibration coverage updates. */
  readonly onCalibrationCoverage?: (event: CalibrationPreviewCoverageEvent) => void;
  /** Explicit preview height in points (defaults to `h-64` when omitted). */
  readonly height?: number;
  readonly testID?: string;
  readonly accessibilityLabel?: string;
  readonly class?: string;
  readonly style?: StyleProp<ViewStyle>;
}

/**
 * Frozen collection of DangoFBT's themed UI primitives injected into plugins
 * so extensions share the host's active theme, typography, focus, and motion
 * rules with zero duplicated component code.
 */
export interface DangoFbtPluginUi {
  readonly Button: (props: PluginUiButtonProps) => JSX.Element;
  readonly IconButton: (props: PluginUiIconButtonProps) => JSX.Element;
  readonly Card: (props: ViewProps) => JSX.Element;
  readonly CardHeader: (props: ViewProps) => JSX.Element;
  readonly CardTitle: (props: PluginUiCardTitleProps) => JSX.Element;
  readonly CardDescription: (props: TextProps) => JSX.Element;
  readonly CardContent: (props: ViewProps) => JSX.Element;
  readonly CardFooter: (props: ViewProps) => JSX.Element;
  readonly Badge: (props: PluginUiBadgeProps) => JSX.Element;
  readonly StatusDot: (props: PluginUiStatusDotProps) => JSX.Element;
  readonly Tabs: <T extends string>(props: PluginUiTabsProps<T>) => JSX.Element;
  readonly Accordion: (props: PluginUiAccordionProps) => JSX.Element;
  readonly AccordionItem: (props: PluginUiAccordionItemProps) => JSX.Element;
  readonly Collapsible: (props: PluginUiCollapsibleProps) => JSX.Element;
  readonly Select: (props: PluginUiSelectProps) => JSX.Element;
  readonly Progress: (props: PluginUiProgressProps) => JSX.Element;
  readonly Switch: (props: PluginUiSwitchProps) => JSX.Element;
  readonly Checkbox: (props: PluginUiCheckboxProps) => JSX.Element;
  readonly RadioGroup: (props: PluginUiRadioGroupProps) => JSX.Element;
  readonly Slider: (props: PluginUiSliderProps) => JSX.Element;
  readonly Input: (props: PluginUiInputProps) => JSX.Element;
  readonly NumberInput: (props: PluginUiNumberInputProps) => JSX.Element;
  readonly Toggle: (props: PluginUiToggleProps) => JSX.Element;
  readonly AlertDialog: Readonly<AlertDialogModule>;
  readonly Dialog: (props: PluginUiDialogProps) => JSX.Element;
  readonly Sheet: (props: PluginUiSheetProps) => JSX.Element;
  readonly Popover: (props: PluginUiPopoverProps) => JSX.Element;
  readonly Tooltip: (props: PluginUiTooltipProps) => JSX.Element;
  readonly Icon: (props: PluginUiIconProps) => JSX.Element;
  readonly MarkdownText: (props: PluginUiMarkdownTextProps) => JSX.Element;
  readonly CalibrationPreview3D: (props: CalibrationPreview3DProps) => JSX.Element;
}
