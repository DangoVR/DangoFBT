import { cleanup, computed, platform, split, Text, View, type JSX, type ViewRef } from "nsh";
import {
  Accordion as BaseAccordion,
  AccordionHeader as BaseAccordionHeader,
  AccordionItem as BaseAccordionItem,
  AccordionPanel as BaseAccordionPanel,
  AccordionTrigger as BaseAccordionTrigger,
  Button as BaseButton,
  Collapsible as BaseCollapsible,
  Progress as BaseProgress,
  Select as BaseSelect,
  Tab as BaseTab,
  Tabs as BaseTabs,
  type AccordionItemProps as BaseAccordionItemProps,
  type AccordionProps as BaseAccordionProps,
  type ProgressProps as BaseProgressProps,
  type SelectProps as BaseSelectProps,
  type TabsProps as BaseTabsProps,
} from "nsh/base";
import { notifyBlurredRef, notifyFocusedRef, registerFocusable } from "../lib/gamepadNav";
import { IconButton } from "./Button";
import { Tooltip } from "./Overlays";
import { Icon, type IconName } from "./Icon";
import { activeSansStyle, backdrop, controlMotion, controlSize, fieldSurface, focusRing, iconSize, popupEnter, popupExit, popupMotion, popupSurface, revealSpring, squareControlSize, type ControlSize } from "./styles";

export interface SidebarLinkProps {
  testID?: string;
  label: string;
  selected?: boolean;
  onPress: () => void;
}

/** A desktop navigation row: selection and hover share an immediate fill. */
export function SidebarLink(props: SidebarLinkProps) {
  let linkRef: ViewRef | undefined;
  cleanup(registerFocusable({ getRef: () => linkRef, activate: () => props.onPress() }));
  return (
    <BaseButton
      testID={props.testID}
      ref={(node) => { linkRef = node; }}
      role="link"
      selected={props.selected}
      onPress={props.onPress}
      class={`group w-full flex-row items-center justify-start rounded-lg font-medium ${controlSize.sm} px-2.5 hover:bg-accent selected:bg-accent focus-visible:outline-1 focus-visible:outline-offset-1 focus-visible:outline-ring`}
    >
      <Text class="truncate text-(length:--type-sm) text-muted-foreground group-selected:font-medium group-selected:text-foreground">{props.label}</Text>
    </BaseButton>
  );
}

export type TabOption<T extends string = string> = { value: T; label: string; disabled?: boolean; testID?: string };
export type TabsProps<T extends string = string> = Omit<BaseTabsProps, "children" | "indicatorClass" | "indicatorStyle"> & {
  options: readonly TabOption<T>[];
  value: T;
  onChange: (event: { value: T }) => void;
  size?: ControlSize;
};

/** A controlled tab list; the caller owns the content of the selected tab. */
export function Tabs<T extends string>(props: TabsProps<T>) {
  const [own, rest] = split(props, ["orientation"]);
  return (
    <If when={own.orientation === "vertical"} else={<TabsOnAxis {...rest} orientation="horizontal" />}>
      <TabsOnAxis {...rest} orientation="vertical" />
    </If>
  );
}

// The base tab list binds its arrow keys when it mounts.
function TabsOnAxis<T extends string>(props: TabsProps<T> & { orientation: "horizontal" | "vertical" }) {
  const [own, rest] = split(props, ["class", "options", "value", "onChange", "size", "orientation"]);
  const vertical = own.orientation === "vertical";
  return (
    <BaseTabs
      {...rest}
      orientation={own.orientation}
      class={`${vertical ? "flex-col" : "flex-row"} self-start gap-1 rounded-(--radius) bg-muted p-1 ${own.class ?? ""}`}
      indicatorClass={`${vertical ? "inset-x-1" : "inset-y-1"} rounded-(--radius) bg-popover`}
    >
      <Each of={own.options} key={(option) => option.value}>
        {(option) => {
          let tabRef: ViewRef | undefined;
          cleanup(registerFocusable({
            getRef: () => tabRef,
            activate: () => {
              if (!option().disabled) own.onChange({ value: option().value });
            },
            isDisabled: () => Boolean(option().disabled),
          }));
          return (
            <BaseTab
              testID={option().testID}
              ref={(node) => { tabRef = node; }}
              selected={own.value === option().value}
              disabled={option().disabled}
              accessibilityLabel={option().label}
              onPress={() => own.onChange({ value: option().value })}
              class={`group items-center justify-center rounded-(--radius) hover:bg-accent active:opacity-80 disabled:opacity-50 ${focusRing} ${controlMotion} ${controlSize[own.size ?? "md"]}`}
            >
              <Text class="font-medium text-muted-foreground group-selected:text-foreground">{option().label}</Text>
            </BaseTab>
          );
        }}
      </Each>
    </BaseTabs>
  );
}

const disclosureTrigger = `flex-row items-center justify-between gap-2 rounded-(--radius) font-medium text-foreground hover:bg-accent active:opacity-80 disabled:opacity-50 ${controlSize.md} ${focusRing} ${controlMotion}`;

export type AccordionProps = BaseAccordionProps;

/** Holds AccordionItem children and lets the base control own their disclosure behavior. */
export function Accordion(props: AccordionProps) {
  const [own, rest] = split(props, ["class", "children"]);
  return <BaseAccordion {...rest} class={`gap-1 ${own.class ?? ""}`}>{own.children}</BaseAccordion>;
}

export type AccordionItemProps = BaseAccordionItemProps & { label: string; headingLevel?: number; keepMounted?: boolean };

/** A labelled accordion section with a spring-revealed body. */
export function AccordionItem(props: AccordionItemProps) {
  const [own, rest] = split(props, ["class", "label", "headingLevel", "keepMounted", "children"]);
  return (
    <BaseAccordionItem {...rest} class={`border-b border-border ${own.class ?? ""}`}>
      <BaseAccordionHeader level={own.headingLevel}>
        <BaseAccordionTrigger accessibilityLabel={own.label} class={`group ${disclosureTrigger}`}>
          <Text class="flex-1">{own.label}</Text>
          <Icon name="chevron-down" tone="muted-foreground" class={`${controlMotion} group-aria-expanded:rotate-180`} />
        </BaseAccordionTrigger>
      </BaseAccordionHeader>
      <BaseAccordionPanel reveal revealSpring={revealSpring} keepMounted={own.keepMounted} accessibilityLabel={own.label}>
        <View class="gap-2 px-3 pb-3 pt-1 text-foreground">{own.children}</View>
      </BaseAccordionPanel>
    </BaseAccordionItem>
  );
}

export type CollapsibleProps = {
  testID?: string;
  summary?: JSX.Element;
  open: boolean;
  onOpenChange: (event: { open: boolean }) => void;
  label: string;
  disabled?: boolean;
  class?: string;
  children?: JSX.Element;
};

/** A standalone disclosure with an accessible expanded state on its trigger. */
export function Collapsible(props: CollapsibleProps) {
  let triggerRef: ViewRef | undefined;
  cleanup(registerFocusable({
    getRef: () => triggerRef,
    activate: () => {
      if (!props.disabled) props.onOpenChange({ open: !props.open });
    },
    isDisabled: () => Boolean(props.disabled),
  }));
  return (
    <BaseCollapsible
      open={props.open}
      reveal
      revealSpring={revealSpring}
      class={`gap-1 ${props.class ?? ""}`}
      content={<View class="gap-2 px-3 pb-3 pt-1 text-foreground">{props.children}</View>}
    >
      <View
        ref={(node) => { triggerRef = node; }}
        testID={props.testID}
        role="button"
        accessibilityLabel={props.label}
        accessibilityState={{ expanded: props.open }}
        disabled={props.disabled}
        focusable={!props.disabled}
        onFocus={() => notifyFocusedRef(triggerRef)}
        onBlur={() => notifyBlurredRef(triggerRef)}
        onPress={() => props.onOpenChange({ open: !props.open })}
        class={disclosureTrigger}
      >
        <Text class="min-w-0 flex-1">{props.label}</Text>
        {props.summary}
        <Icon name="chevron-down" tone="muted-foreground" class={`${controlMotion} ${props.open ? "rotate-180" : ""}`} />
      </View>
    </BaseCollapsible>
  );
}

export type SelectProps = Omit<BaseSelectProps,
  "value" | "defaultValue" | "trigger" | "popupClass" | "popupStyle" | "popupStartingClass" | "popupStartingStyle" |
  "popupEndingClass" | "popupEndingStyle" | "backdropClass" | "backdropStyle" | "listClass" | "listStyle" | "itemClass" |
  "itemStyle" | "groupClass" | "groupStyle" | "searchClass" | "searchStyle" | "clearButton" | "clearButtonClass" | "clearButtonStyle"> & {
    value: string | null;
    size?: ControlSize;
    triggerIcon?: IconName;
  };

/** A controlled select with a popup on desktops and a sheet on touch devices. */
export function Select(props: SelectProps) {
  const [own, rest] = split(props, ["class", "size", "triggerIcon", "cleanable", "clearButtonAccessibilityLabel"]);
  const selected = computed(() => rest.items?.find((item) => item.value === rest.value));
  return (
    <View class={`flex-row items-center gap-1 ${own.triggerIcon ? squareControlSize[own.size ?? "md"] : ""} ${own.class ?? ""}`}>
      <BaseSelect
        {...rest}
        class="min-w-0 flex-1"
        trigger={platform.idiom === "terminal" ? undefined : own.triggerIcon ? (
          <View
            class={`items-center justify-center rounded-(--radius) ${squareControlSize[own.size ?? "md"]} ${focusRing} ${controlMotion} hover:bg-accent active:opacity-75 aria-expanded:bg-accent disabled:opacity-50`}
            tooltip={rest.accessibilityLabel ? <Tooltip label={rest.accessibilityLabel} /> : undefined}
          >
            <Icon name={own.triggerIcon} size={iconSize[own.size ?? "md"]} />
          </View>
        ) : (
          <View class={`flex-row items-center gap-2 self-stretch ${fieldSurface} ${focusRing} ${controlMotion} ${controlSize[own.size ?? "md"]} hover:bg-accent active:opacity-80 aria-expanded:bg-accent disabled:opacity-50`}>
            <Text class={`min-w-0 flex-1 truncate ${selected() ? "text-foreground" : "text-muted-foreground"}`}>
              {selected()?.title ?? rest.placeholder}
            </Text>
            <Icon name="chevron-down" tone="muted-foreground" />
          </View>
        )}
        popupClass={`${popupSurface} ${popupMotion} ${own.triggerIcon ? "min-w-56" : ""} max-h-72 p-1 pb-[calc(env(safe-area-inset-bottom)+4px)]`}
        popupStyle={activeSansStyle()}
        margin={8}
        popupStartingClass={popupEnter}
        popupEndingClass={popupExit}
        backdropClass={backdrop}
        listClass="gap-1"
        itemClass="rounded-sm px-2 py-1.5 text-(length:--type-sm) text-popover-foreground pointer-coarse:min-h-10 pointer-coarse:text-(length:--type-sm) focus:bg-accent focus:text-accent-foreground selected:font-semibold active:opacity-80 disabled:opacity-50"
        groupClass="px-2 pb-1 pt-2 text-(length:--type-xs) text-muted-foreground"
        searchClass={`${fieldSurface} ${focusRing} ${controlSize[own.size ?? "md"]} mb-1 placeholder:text-muted-foreground`}
      />
      <If when={own.cleanable}>
        <IconButton
          icon="close"
          size={own.size}
          disabled={rest.disabled || rest.value === null}
          accessibilityLabel={own.clearButtonAccessibilityLabel ?? "Clear selection"}
          tooltip={own.clearButtonAccessibilityLabel ? <Tooltip label={own.clearButtonAccessibilityLabel} /> : undefined}
          onPress={() => rest.onChange?.({ value: null })}
        />
      </If>
    </View>
  );
}

export type ProgressProps = Omit<BaseProgressProps, "trackClass" | "trackStyle" | "indicatorClass" | "indicatorStyle">;

/** A native progress bar for percent complete or indeterminate work. */
export function Progress(props: ProgressProps) {
  const [own, rest] = split(props, ["class", "children", "indeterminate"]);
  const indeterminate = computed(() => own.indeterminate ?? rest.value === undefined);
  return (
    <BaseProgress
      {...rest}
      class={`gap-1 text-(length:--type-sm) text-foreground ${own.class ?? ""}`}
      trackClass="h-2 overflow-hidden rounded-full bg-muted"
      indeterminate={indeterminate()}
      indicatorClass={`h-full rounded-full bg-primary ${indeterminate() ? "w-1/3 motion-safe:animate-pulse" : ""}`}
    >
      {own.children}
    </BaseProgress>
  );
}
