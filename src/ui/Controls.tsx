import { cleanup, computed, platform, split, Text, View, type ViewRef } from "nsh";
import {
  Checkbox as BaseCheckbox,
  Input as BaseInput,
  NumberInput as BaseNumberInput,
  Radio as BaseRadio,
  RadioGroup as BaseRadioGroup,
  Slider as BaseSlider,
  Switch as BaseSwitch,
  Toggle as BaseToggle,
  type CheckboxProps as BaseCheckboxProps,
  type InputProps as BaseInputProps,
  type NumberInputProps as BaseNumberInputProps,
  type RadioGroupProps as BaseRadioGroupProps,
  type SliderProps as BaseSliderProps,
  type SwitchProps as BaseSwitchProps,
  type ToggleProps as BaseToggleProps,
} from "nsh/base";
import { forwardRef, registerFocusable } from "../lib/gamepadNav";
import { Icon } from "./Icon";
import { controlMotion, controlSize, fieldSurface, focusRing, iconSize, pressScale, type ControlSize } from "./styles";

const choiceClass = `flex-row items-center gap-2 self-start rounded-(--radius) text-foreground hover:bg-accent active:opacity-80 disabled:opacity-50 ${focusRing} ${controlMotion}`;

type ChoiceLabel = { label?: string; size?: ControlSize };

export type SwitchProps = Omit<BaseSwitchProps, "trackClass" | "trackStyle" | "thumbClass" | "thumbStyle"> & ChoiceLabel;

/** A setting that takes effect as soon as the caller accepts its checked value. */
export function Switch(props: SwitchProps) {
  const [own, rest] = split(props, ["class", "label", "size", "children", "accessibilityLabel", "ref"]);
  let viewRef: ViewRef | undefined;
  cleanup(registerFocusable({
    getRef: () => viewRef,
    activate: () => {
      if (!rest.disabled) rest.onChange?.({ checked: !rest.checked });
    },
    isDisabled: () => Boolean(rest.disabled),
  }));
  return (
    <BaseSwitch
      {...rest}
      ref={(node) => {
        viewRef = node;
        forwardRef(own.ref, node);
      }}
      accessibilityLabel={own.accessibilityLabel ?? own.label}
      class={`${choiceClass} ${controlSize[own.size ?? "md"]} ${own.class ?? ""}`}
      trackClass={`w-11 shrink-0 rounded-full border border-input bg-muted p-0.5 ${controlMotion} checked:border-primary checked:bg-primary active:opacity-75`}
      thumbClass={`size-5 self-start rounded-full bg-muted-foreground checked:bg-primary-foreground checked:translate-x-4.5 rtl:checked:-translate-x-4.5 ${controlMotion}`}
    >
      <If when={own.label !== undefined}><Text class="min-w-0 shrink">{own.label}</Text></If>
      {own.children}
    </BaseSwitch>
  );
}

export type CheckboxProps = Omit<BaseCheckboxProps, "indicator" | "indicatorClass" | "indicatorStyle"> & ChoiceLabel;

/** A three-state checkbox with a check or mixed mark. */
export function Checkbox(props: CheckboxProps) {
  const [own, rest] = split(props, ["class", "label", "size", "children", "accessibilityLabel", "ref"]);
  let viewRef: ViewRef | undefined;
  cleanup(registerFocusable({
    getRef: () => viewRef,
    activate: () => {
      if (!rest.disabled) rest.onChange?.({ checked: rest.indeterminate ? true : !rest.checked });
    },
    isDisabled: () => Boolean(rest.disabled),
  }));
  return (
    <BaseCheckbox
      {...rest}
      ref={(node) => {
        viewRef = node;
        forwardRef(own.ref, node);
      }}
      accessibilityLabel={own.accessibilityLabel ?? own.label}
      class={`${choiceClass} ${controlSize[own.size ?? "md"]} ${own.class ?? ""}`}
      indicatorClass={`size-5 shrink-0 items-center justify-center rounded-sm border border-input bg-muted checked:border-primary checked:bg-primary indeterminate:border-primary indeterminate:bg-primary ${rest.invalid ? "border-destructive" : ""} ${controlMotion}`}
      indicator={
        <If when={rest.checked || rest.indeterminate}>
          <Icon name={rest.indeterminate ? "minus" : "check"} size={14} tone="primary-foreground" />
        </If>
      }
    >
      <If when={own.label !== undefined}><Text class="min-w-0 shrink">{own.label}</Text></If>
      {own.children}
    </BaseCheckbox>
  );
}

export type RadioOption = { value: string; label: string; disabled?: boolean };
export type RadioGroupProps = Omit<BaseRadioGroupProps, "children"> & {
  options: readonly RadioOption[];
  value: string | null;
  onChange: (event: { value: string }) => void;
  disabled?: boolean;
  size?: ControlSize;
};

/** A controlled choice of one option; NSH owns arrow-key navigation. */
export function RadioGroup(props: RadioGroupProps) {
  const [own, rest] = split(props, ["options", "value", "onChange", "disabled", "size", "class"]);
  return (
    <BaseRadioGroup {...rest} class={`gap-1 ${own.class ?? ""}`}>
      <Each of={own.options} key={(option) => option.value}>
        {(option) => (
          <BaseRadio
            class={`group ${choiceClass} ${controlSize[own.size ?? "md"]}`}
            accessibilityLabel={option().label}
            checked={own.value === option().value}
            disabled={own.disabled || option().disabled}
            onChange={() => own.onChange({ value: option().value })}
          >
            <View class="size-5 shrink-0 items-center justify-center rounded-full border border-input bg-muted group-checked:border-ring">
              <If when={own.value === option().value}>
                <View class="size-2.5 rounded-full bg-ring" />
              </If>
            </View>
            <Text class="min-w-0 shrink">{option().label}</Text>
          </BaseRadio>
        )}
      </Each>
    </BaseRadioGroup>
  );
}

export type SliderProps = Omit<BaseSliderProps,
  "trackClass" | "trackStyle" | "indicatorClass" | "indicatorStyle" | "rangeClass" | "rangeStyle" | "thumbClass" | "thumbStyle">;

/** Styles the native slider, including its keyboard-focusable thumb(s). */
export function Slider(props: SliderProps) {
  const [own, rest] = split(props, ["axis", "children", "defaultValue", "onChange"]);
  // An axis remount must not reset an uncontrolled slider to its initial value.
  let lastValue: SliderProps["defaultValue"];
  const onChange: NonNullable<SliderProps["onChange"]> = (event) => {
    if (rest.value == null) lastValue = event.value;
    own.onChange?.(event);
  };
  return (
    <If
      when={own.axis === "vertical"}
      else={
        <SliderOnAxis {...rest} axis="horizontal" defaultValue={lastValue ?? own.defaultValue} onChange={onChange}>
          {own.children}
        </SliderOnAxis>
      }
    >
      <SliderOnAxis {...rest} axis="vertical" defaultValue={lastValue ?? own.defaultValue} onChange={onChange}>
        {own.children}
      </SliderOnAxis>
    </If>
  );
}

// The base slider binds its gesture and keyboard directions when it mounts.
function SliderOnAxis(props: SliderProps & { axis: NonNullable<SliderProps["axis"]> }) {
  const [own, rest] = split(props, ["class", "axis", "children"]);
  const vertical = own.axis === "vertical";
  return (
    <BaseSlider
      {...rest}
      axis={own.axis}
      class={`${vertical ? "items-center gap-2 min-w-7 pointer-coarse:min-w-10" : "flex-row items-center gap-2 min-h-7 pointer-coarse:min-h-10"} disabled:opacity-50 ${own.class ?? ""}`}
      trackClass={vertical ? "flex-1 w-7 items-center py-2 pointer-coarse:w-10" : "flex-1 h-7 justify-center px-2 pointer-coarse:h-10"}
      indicatorClass={vertical ? "h-full w-1.5 rounded-full bg-input" : "w-full h-1.5 rounded-full bg-input"}
      rangeClass="rounded-full bg-primary"
      thumbClass={`size-4 rounded-full border border-ring bg-primary-foreground hover:bg-ring active:opacity-75 data-dragging:scale-110 data-dragging:bg-ring ${focusRing} ${controlMotion}`}
    >
      {own.children}
    </BaseSlider>
  );
}

export type InputProps = BaseInputProps & { size?: ControlSize };

/** NSH's native input, with the same dimensions and focus treatment as other fields. */
export function Input(props: InputProps) {
  const [own, rest] = split(props, ["class", "size", "autoCorrect"]);
  return (
    <BaseInput
      {...rest}
      autoCorrect={own.autoCorrect ?? false}
      class={`${fieldSurface} ${controlSize[own.size ?? "md"]} ${focusRing} disabled:opacity-50 placeholder:text-muted-foreground caret-ring ${own.class ?? ""}`}
    />
  );
}

export type NumberInputProps = Omit<BaseNumberInputProps,
  "inputClass" | "inputStyle" | "decrementButton" | "decrementButtonClass" | "decrementButtonStyle" | "incrementButton" | "incrementButtonClass" | "incrementButtonStyle" | "controlsRight" | "controlsClass" | "controlsStyle"> & { size?: ControlSize };

const stepButton = `items-center justify-center self-stretch rounded-sm ${focusRing} hover:bg-accent active:opacity-75 disabled:opacity-40 ${controlMotion}`;
const stepWidths = { sm: "w-7", md: "w-8", lg: "w-10" } satisfies Record<ControlSize, string>;

/** Numeric entry with native parsing, keyboard interaction and stepper actions. */
export function NumberInput(props: NumberInputProps) {
  const [own, rest] = split(props, ["class", "size"]);
  const stepClass = computed(() => `${stepButton} ${stepWidths[own.size ?? "md"]} pointer-coarse:min-w-10`);
  return (
    <BaseNumberInput
      {...rest}
      class={`flex-row items-center ${fieldSurface} focus-within:ring-2 focus-within:ring-ring disabled:opacity-50 ${own.class ?? ""}`}
      inputClass={`min-w-0 flex-1 text-center font-mono tabular-nums placeholder:text-muted-foreground ${controlSize[own.size ?? "md"]}`}
      decrementButtonClass={stepClass()}
      incrementButtonClass={stepClass()}
      decrementButton={platform.idiom === "terminal" ? undefined : <Icon name="minus" size={iconSize[own.size ?? "md"]} />}
      incrementButton={platform.idiom === "terminal" ? undefined : <Icon name="plus" size={iconSize[own.size ?? "md"]} />}
    />
  );
}

export type ToggleProps = BaseToggleProps & ChoiceLabel;

/** A persistent pressed state, separate from a button's momentary press. */
export function Toggle(props: ToggleProps) {
  const [own, rest] = split(props, ["class", "label", "size", "children", "accessibilityLabel", "ref"]);
  let viewRef: ViewRef | undefined;
  cleanup(registerFocusable({
    getRef: () => viewRef,
    activate: () => {
      if (!rest.disabled) rest.onChange?.({ pressed: !rest.pressed });
    },
    isDisabled: () => Boolean(rest.disabled),
  }));
  return (
    <BaseToggle
      {...rest}
      ref={(node) => {
        viewRef = node;
        forwardRef(own.ref, node);
      }}
      accessibilityLabel={own.accessibilityLabel ?? own.label}
      class={`${choiceClass} ${pressScale} ${controlSize[own.size ?? "md"]} border border-border aria-pressed:border-ring aria-pressed:bg-accent aria-pressed:text-accent-foreground ${own.class ?? ""}`}
    >
      <If when={own.label !== undefined}><Text>{own.label}</Text></If>
      {own.children}
    </BaseToggle>
  );
}
