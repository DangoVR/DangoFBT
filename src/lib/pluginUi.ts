import type { JSX } from "nsh";
import type {
  CalibrationPreview3DProps,
  CalibrationPreviewAxis,
  CalibrationPreviewCoverageEvent,
  CalibrationPreviewMode,
} from "../../sdk/dango-plugin-ui";
import {
  Accordion,
  AccordionItem,
  AlertDialog,
  Badge,
  Button,
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
  Checkbox,
  Collapsible,
  Dialog,
  Icon,
  IconButton,
  Input,
  MarkdownText,
  NumberInput,
  Popover,
  Progress,
  RadioGroup,
  Select,
  Sheet,
  Slider,
  StatusDot,
  Switch,
  Tabs,
  Toggle,
  Tooltip,
  type AlertDialogOptions,
} from "../ui";

export type {
  CalibrationPreview3DProps,
  CalibrationPreviewAxis,
  CalibrationPreviewCoverageEvent,
  CalibrationPreviewMode,
};

export interface PluginUiHostOptions {
  readonly renderCalibrationPreview3D?: (props: CalibrationPreview3DProps) => JSX.Element;
}

/**
 * Host-side themed UI kit passed to extensions.
 * Typed directly from `src/ui/` exports so drift against `sdk/dango-plugin-ui.d.ts`
 * fails compilation immediately.
 */
export interface PluginUiKit {
  readonly Button: typeof Button;
  readonly IconButton: typeof IconButton;
  readonly Card: typeof Card;
  readonly CardHeader: typeof CardHeader;
  readonly CardTitle: (props: Omit<Parameters<typeof CardTitle>[0], "role">) => JSX.Element;
  readonly CardDescription: typeof CardDescription;
  readonly CardContent: typeof CardContent;
  readonly CardFooter: typeof CardFooter;
  readonly Badge: typeof Badge;
  readonly StatusDot: typeof StatusDot;
  readonly Tabs: typeof Tabs;
  readonly Accordion: typeof Accordion;
  readonly AccordionItem: typeof AccordionItem;
  readonly Collapsible: typeof Collapsible;
  readonly Select: (props: Omit<Parameters<typeof Select>[0], "margin">) => JSX.Element;
  readonly Progress: typeof Progress;
  readonly Switch: typeof Switch;
  readonly Checkbox: typeof Checkbox;
  readonly RadioGroup: typeof RadioGroup;
  readonly Slider: typeof Slider;
  readonly Input: typeof Input;
  readonly NumberInput: typeof NumberInput;
  readonly Toggle: typeof Toggle;
  readonly AlertDialog: Readonly<typeof AlertDialog>;
  readonly Dialog: typeof Dialog;
  readonly Sheet: typeof Sheet;
  readonly Popover: typeof Popover;
  readonly Tooltip: typeof Tooltip;
  readonly Icon: typeof Icon;
  readonly MarkdownText: typeof MarkdownText;
  readonly CalibrationPreview3D: (props: CalibrationPreview3DProps) => JSX.Element;
}

const CALIBRATION_PREVIEW_FALLBACK_CLASS =
  "h-64 w-full gap-0 overflow-hidden rounded-lg border border-border bg-muted/40 p-0";

function freezeComponent<F extends Function>(fn: F): F {
  return Object.freeze(((props: unknown) => fn(props)) as unknown as F);
}

/**
 * Builds the frozen, zero-bundle themed UI kit shared between the host app and
 * loaded `.nshpkg` extensions without leaking `src/store` or native FFI modules.
 */
export function createPluginUiHost(options?: PluginUiHostOptions): PluginUiKit {
  const renderCalibrationPreview3D = options?.renderCalibrationPreview3D;

  const alertDialog = Object.freeze({
    show: Object.freeze((dialogOptions: AlertDialogOptions) => AlertDialog.show(dialogOptions)),
  });

  const CalibrationPreview3D = Object.freeze((props: CalibrationPreview3DProps): JSX.Element => {
    if (renderCalibrationPreview3D) {
      return renderCalibrationPreview3D(props);
    }
    return Card({
      get testID() {
        return props.testID;
      },
      get accessibilityLabel() {
        return props.accessibilityLabel;
      },
      get class() {
        return props.class
          ? `${CALIBRATION_PREVIEW_FALLBACK_CLASS} ${props.class}`
          : CALIBRATION_PREVIEW_FALLBACK_CLASS;
      },
      get style() {
        const heightStyle = props.height !== undefined ? { height: props.height } : undefined;
        if (heightStyle && props.style) {
          return [heightStyle, props.style];
        }
        return heightStyle ?? props.style;
      },
    });
  });

  return Object.freeze<PluginUiKit>({
    Button: freezeComponent(Button),
    IconButton: freezeComponent(IconButton),
    Card: freezeComponent(Card),
    CardHeader: freezeComponent(CardHeader),
    CardTitle: freezeComponent(CardTitle),
    CardDescription: freezeComponent(CardDescription),
    CardContent: freezeComponent(CardContent),
    CardFooter: freezeComponent(CardFooter),
    Badge: freezeComponent(Badge),
    StatusDot: freezeComponent(StatusDot),
    Tabs: freezeComponent(Tabs),
    Accordion: freezeComponent(Accordion),
    AccordionItem: freezeComponent(AccordionItem),
    Collapsible: freezeComponent(Collapsible),
    Select: freezeComponent(Select),
    Progress: freezeComponent(Progress),
    Switch: freezeComponent(Switch),
    Checkbox: freezeComponent(Checkbox),
    RadioGroup: freezeComponent(RadioGroup),
    Slider: freezeComponent(Slider),
    Input: freezeComponent(Input),
    NumberInput: freezeComponent(NumberInput),
    Toggle: freezeComponent(Toggle),
    AlertDialog: alertDialog,
    Dialog: freezeComponent(Dialog),
    Sheet: freezeComponent(Sheet),
    Popover: freezeComponent(Popover),
    Tooltip: freezeComponent(Tooltip),
    Icon: freezeComponent(Icon),
    MarkdownText: freezeComponent(MarkdownText),
    CalibrationPreview3D,
  });
}
