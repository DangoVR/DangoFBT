import { signal, Text, View, type JSX, type ViewRef } from "nsh";
import type { EngineStore, ProfileEpoch } from "../../store";
import { activeSettingHighlight } from "../../store/router";
import { Button, Card, IconButton, Input, NumberInput, Select, Switch, Tooltip } from "../../ui";
import type { SettingKey, SettingValues, SettingsBackend } from "./settingsBackend";

export interface ScrollEdgeState {
  readonly atTop: boolean;
  readonly atBottom: boolean;
}

export interface SettingsFormProps {
  store: EngineStore;
  settings?: SettingsBackend;
}

export interface ScrollableSettingsFormProps extends SettingsFormProps {
  onScrollEdge?: (edge: ScrollEdgeState) => void;
}

interface SettingsAction {
  pending: () => boolean;
  error: () => string | null;
  clearError: () => void;
  run: (action: () => Promise<unknown>) => Promise<boolean>;
}

export interface SettingsForm extends SettingsAction {
  profileEpoch: EngineStore["profileEpoch"];
  value: <K extends keyof SettingValues>(key: K) => SettingValues[K] | undefined;
  editable: <K extends keyof SettingValues>(key: K) => boolean;
  disabled: <K extends keyof SettingValues>(key: K) => boolean;
  unavailableLabel: () => string;
  resetLabel: () => string;
  set: <K extends keyof SettingValues>(key: K, value: SettingValues[K], apply?: () => void) => void;
}

export function createAction(profileEpoch?: EngineStore["profileEpoch"]): SettingsAction {
  const pending = signal(false);
  const failure = signal<{ epoch: ProfileEpoch | null | undefined; message: string } | null>(null);
  const error = () => {
    const failed = failure();
    return failed && failed.epoch === profileEpoch?.() ? failed.message : null;
  };
  const run = async (action: () => Promise<unknown>) => {
    if (pending()) return false;
    const epoch = profileEpoch?.();
    pending.set(true);
    failure.set(null);
    try {
      await action();
      return true;
    } catch (cause) {
      failure.set({ epoch, message: cause instanceof Error ? cause.message : String(cause) });
      return false;
    } finally {
      pending.set(false);
    }
  };
  return { pending, error, clearError: () => failure.set(null), run };
}

export function createSettingsForm(props: SettingsFormProps): SettingsForm {
  const action = createAction(props.store.profileEpoch);
  const value = <K extends keyof SettingValues>(key: K) => props.settings?.values?.()?.[key];
  const editable = <K extends keyof SettingValues>(key: K) => !!props.settings?.set && value(key) !== undefined;
  const disabled = <K extends keyof SettingValues>(key: K) => !editable(key) || action.pending();
  const set = <K extends keyof SettingValues>(key: K, next: SettingValues[K], apply?: () => void) => {
    if (action.pending()) return;
    const save = props.settings?.set;
    const current = value(key);
    if (!apply && (!save || current === undefined || current === next)) return;
    const epoch = props.store.profileEpoch();
    void action.run(async () => {
      if (save && current !== undefined && current !== next) await save(key, next, epoch);
      apply?.();
    });
  };
  return {
    ...action,
    profileEpoch: props.store.profileEpoch,
    value,
    editable,
    disabled,
    set,
    unavailableLabel: () => props.store.t("settings-driver-status-badge-unavailable"),
    resetLabel: () => props.store.t("settings-reset_default"),
  };
}

export function SettingsSectionDivider(props: { title: string; badge?: JSX.Element }) {
  return (
    <View class="flex-row items-center gap-2 pt-1">
      <Text class="text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">{props.title}</Text>
      {props.badge}
      <View class="ms-1 h-px flex-1 bg-border" />
    </View>
  );
}

/**
 * Matches upstream `SettingsGroup` (`SettingRow.tsx`): uppercase section header + rule
 * and optional description sit ABOVE a clean divided rounded card of rows.
 */
export function SettingsGroup(props: {
  title?: string;
  badge?: JSX.Element;
  description?: string;
  details?: JSX.Element;
  children?: JSX.Element;
  class?: string;
}) {
  const highlighted = () => Boolean(props.title && activeSettingHighlight()?.label === props.title);
  return (
    <View class={`min-w-0 gap-2.5 ${highlighted() ? "rounded-xl bg-primary/10 p-2 ring-1 ring-primary" : ""} ${props.class ?? ""}`}>
      <If when={props.title || props.description || props.details}>
        <View class="min-w-0 gap-1.5 px-1">
          <If when={props.title}>
            {(title) => <SettingsSectionDivider title={title()} badge={props.badge} />}
          </If>
          <If when={props.description}>
            {(desc) => <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">{desc()}</Text>}
          </If>
          {props.details}
        </View>
      </If>
      <Card class="gap-0 overflow-hidden p-0">
        {props.children}
      </Card>
    </View>
  );
}

/** Matches upstream `SettingsAdvanced` bordered section container. */
export function SettingsAdvancedBox(props: { title: string; children?: JSX.Element }) {
  return (
    <View class="mt-2 min-w-0 gap-3.5 rounded-xl border border-border px-2.5 pb-3 pt-2.5 sm:gap-4 sm:px-4 sm:pb-4 sm:pt-3">
      <Text class="text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">{props.title}</Text>
      {props.children}
    </View>
  );
}

export type StatusPillTone = "success" | "warning" | "special" | "destructive" | "neutral";

/** Compact status pill (`[• Sending]`, `[• Nothing routed]`, `[• Off]`) matching upstream `StatusBadge`. */
export function SettingsStatusPill(props: { label: string; tone: StatusPillTone }) {
  const dotClass = () => {
    switch (props.tone) {
      case "success": return "bg-success";
      case "warning": return "bg-warning";
      case "special": return "bg-special";
      case "destructive": return "bg-destructive";
      case "neutral": return "bg-muted-foreground";
    }
  };
  const bgClass = () => {
    switch (props.tone) {
      case "success": return "bg-success/15";
      case "warning": return "bg-warning/15";
      case "special": return "bg-special/20";
      case "destructive": return "bg-destructive/20";
      case "neutral": return "bg-secondary";
    }
  };
  return (
    <View class={`min-h-6 shrink-0 flex-row items-center justify-center gap-1.5 rounded-full px-2.5 py-0.5 ${bgClass()}`}>
      <View class={`size-2 shrink-0 rounded-full ${dotClass()}`} />
      <Text style={{ numberOfLines: 1, textAlignVertical: "center" }} class="truncate text-(length:--type-xs) font-medium leading-tight text-foreground">
        {props.label}
      </Text>
    </View>
  );
}

export function SettingResetButton(props: {
  modified: boolean;
  disabled?: boolean;
  label: string;
  onReset: () => void;
}) {
  return (
    <IconButton
      size="sm"
      icon="rotate-ccw"
      hitSlop={6}
      class={`size-7 pointer-coarse:size-7 shrink-0 ${props.modified ? "opacity-90" : "opacity-25"}`}
      accessibilityLabel={props.label}
      tooltip={<Tooltip label={props.label} />}
      disabled={props.disabled || !props.modified}
      onPress={props.onReset}
    />
  );
}

export function SettingsField(props: {
  label: string;
  description?: JSX.Element;
  descriptionRef?: (node: ViewRef | undefined) => void;
  details?: JSX.Element;
  below?: JSX.Element;
  resetControl?: JSX.Element;
  /** Keep compact controls (such as a `Switch`) on the header row even on narrow screens. */
  inlineControl?: boolean;
  disabled?: boolean;
  children?: JSX.Element;
}) {
  const highlighted = () => activeSettingHighlight()?.label === props.label;
  return (
    <View class={`min-w-0 gap-1.5 border-t border-border/60 px-3 py-2.5 sm:gap-2 sm:px-4 sm:py-3 first:border-t-0 ${highlighted() ? "bg-primary/15 ring-1 ring-inset ring-primary" : ""} ${props.disabled ? "opacity-50" : ""}`}>
      <If when={props.inlineControl} else={(
        <View class="flex-col gap-2.5 sm:flex-row sm:items-center sm:justify-between sm:gap-4">
          <View class="min-w-0 flex-1 gap-1">
            <View class="flex-row items-center justify-between gap-2 sm:justify-start">
              <Text class="min-w-0 flex-1 sm:flex-initial text-(length:--type-sm) font-semibold text-foreground">{props.label}</Text>
              {props.resetControl}
            </View>
            <If when={props.description}>
              {(desc) => <Text ref={props.descriptionRef} class="text-(length:--type-xs) leading-relaxed text-muted-foreground">{desc()}</Text>}
            </If>
            {props.details}
          </View>
          <If when={props.children !== undefined}>
            <View class="w-full min-w-0 justify-center gap-1 sm:w-auto sm:max-w-full sm:shrink-0 sm:items-end">{props.children}</View>
          </If>
        </View>
      )}>
        <View class="min-w-0 gap-1">
          <View class="flex-row items-center justify-between gap-2.5 sm:gap-4">
            <View class="min-w-0 flex-1 flex-row items-center gap-1.5">
              <Text class="min-w-0 flex-1 sm:flex-initial text-(length:--type-sm) font-semibold text-foreground">{props.label}</Text>
              {props.resetControl}
            </View>
            <If when={props.children !== undefined}>
              <View class="shrink-0 items-end justify-center gap-1">{props.children}</View>
            </If>
          </View>
          <If when={props.description}>
            {(desc) => <Text ref={props.descriptionRef} class="text-(length:--type-xs) leading-relaxed text-muted-foreground">{desc()}</Text>}
          </If>
          {props.details}
        </View>
      </If>
      <If when={props.below !== undefined}>
        <View class="min-w-0">{props.below}</View>
      </If>
    </View>
  );
}

export function SettingsError(props: { message: string | null }) {
  return <If when={props.message}><Text class="px-1 text-(length:--type-sm) text-destructive" accessibilityLiveRegion="polite">{props.message}</Text></If>;
}

/**
 * Upstream toggle row convention: Title + Description (+ optional reset button) on the LEFT,
 * purple `Switch` on the RIGHT.
 */
export function SettingSwitch(props: {
  form: SettingsForm;
  name: SettingKey<boolean>;
  label: string;
  description?: JSX.Element;
  defaultValue?: boolean;
  disabled?: boolean;
  onChange?: (checked: boolean) => void;
}) {
  const change = (next: boolean) => props.onChange ? props.onChange(next) : props.form.set(props.name, next);
  const checked = () => props.form.value(props.name) ?? false;
  const isDisabled = () => props.disabled || props.form.disabled(props.name);
  const modified = () => props.defaultValue !== undefined && props.form.value(props.name) !== undefined && checked() !== props.defaultValue;
  const descriptionRef = signal<ViewRef | null>(null);

  return (
    <SettingsField
      inlineControl
      label={props.label}
      description={props.description}
      descriptionRef={(el) => descriptionRef.set(el ?? null)}
      resetControl={props.defaultValue !== undefined ? (
        <SettingResetButton
          modified={modified()} disabled={isDisabled()} label={props.form.resetLabel()}
          onReset={() => change(props.defaultValue!)}
        />
      ) : undefined}
    >
      <Switch
        accessibilityLabel={props.label} accessibilityDescribedBy={descriptionRef()} checked={checked()} disabled={isDisabled()}
        onChange={({ checked: next }) => change(next)}
      />
    </SettingsField>
  );
}

function roundStep(value: number, step: number): number {
  if (Number.isInteger(step)) return value;
  const decimals = Math.max(1, Math.ceil(-Math.log10(step)));
  return Number(value.toFixed(decimals));
}

export function SettingNumber(props: {
  form: SettingsForm;
  name: SettingKey<number>;
  label: string;
  description?: string;
  defaultValue?: number;
  min: number;
  max: number;
  step?: number;
  format?: "number" | "percent" | "pt" | "degrees" | "signedDegrees";
  disabled?: boolean;
  placeholder?: string;
}) {
  const draft = signal<number | null | undefined>(undefined);
  let editing = false;
  const step = () => props.step ?? 1;
  const current = () => props.form.value(props.name);
  const isDisabled = () => props.disabled || props.form.disabled(props.name);
  const modified = () => props.defaultValue !== undefined && current() !== undefined
    && Math.abs((current() ?? 0) - props.defaultValue) > 1e-4;

  function commit(value: number | null | undefined) {
    const integerOnly = step() >= 1;
    if (value != null && value >= props.min && value <= props.max && (!integerOnly || Number.isInteger(value))) {
      props.form.set(props.name, value);
    }
    draft.set(undefined);
  }

  function nudge(delta: number) {
    const cur = current();
    if (cur === undefined || isDisabled()) return;
    const next = Math.min(props.max, Math.max(props.min, roundStep(cur + delta, step())));
    props.form.set(props.name, next);
  }

  const formattedDisplay = () => {
    const val = current();
    if (val === undefined) return "—";
    if (props.format === "percent") return `${Math.round(val * 100)}%`;
    if (props.format === "pt") return `${Math.round(13 * val / 100)}pt (${Math.round(val)}%)`;
    if (props.format === "degrees") return `${Number(val.toFixed(1))}°`;
    if (props.format === "signedDegrees") {
      const rounded = Number(val.toFixed(1));
      if (Math.abs(rounded) < 1e-4) return "0°";
      return `${rounded > 0 ? "+" : ""}${rounded}°`;
    }
    return String(val);
  };

  const descriptionRef = signal<ViewRef | null>(null);

  return (
    <SettingsField
      label={props.label}
      description={props.description}
      descriptionRef={(el) => descriptionRef.set(el ?? null)}
      resetControl={props.defaultValue !== undefined ? (
        <SettingResetButton
          modified={modified()} disabled={isDisabled()} label={`${props.label}: ${props.form.resetLabel()}`}
          onReset={() => props.form.set(props.name, props.defaultValue!)}
        />
      ) : undefined}
    >
      <If when={props.format === "percent" || props.format === "pt" || props.format === "degrees" || props.format === "signedDegrees"} else={(
        <NumberInput class="w-full sm:w-40" accessibilityLabel={props.label} accessibilityDescribedBy={descriptionRef()}
          value={draft() === undefined ? current() ?? null : draft() ?? null}
          min={props.min} max={props.max} step={step()} placeholder={props.placeholder}
          disabled={isDisabled()}
          onFocus={() => { editing = true; }}
          onChange={({ value }) => { if (editing) draft.set(value); else commit(value); }}
          onSubmit={({ value }) => commit(value)}
          onBlur={() => { editing = false; commit(draft()); }} />
      )}>
        <View class="w-full sm:w-44 flex-row items-center justify-between rounded-lg bg-secondary/80 px-1.5 py-1 sm:px-1 sm:py-0.5">
          <Button
            size="sm" variant="ghost" icon="minus" hitSlop={4} class="size-8 min-h-0 min-w-0 p-0 sm:size-7"
            accessibilityLabel={`${props.label} -`}
            disabled={isDisabled() || (current() ?? props.min) <= props.min + 1e-6}
            onPress={() => nudge(-step())}
          />
          <Text class="flex-1 text-center text-(length:--type-sm) font-medium tabular-nums text-foreground">{formattedDisplay()}</Text>
          <Button
            size="sm" variant="ghost" icon="plus" hitSlop={4} class="size-8 min-h-0 min-w-0 p-0 sm:size-7"
            accessibilityLabel={`${props.label} +`}
            disabled={isDisabled() || (current() ?? props.max) >= props.max - 1e-6}
            onPress={() => nudge(step())}
          />
        </View>
      </If>
    </SettingsField>
  );
}

export function SettingSelect<K extends SettingKey<string>>(props: {
  form: SettingsForm;
  name: K;
  label: string;
  description?: string;
  defaultValue?: SettingValues[K];
  items: readonly { value: SettingValues[K]; title: string }[];
  disabled?: boolean;
  selectClass?: string;
}) {
  const isDisabled = () => props.disabled || props.form.disabled(props.name);
  const modified = () => props.defaultValue !== undefined && props.form.value(props.name) !== undefined
    && props.form.value(props.name) !== props.defaultValue;
  const descriptionRef = signal<ViewRef | null>(null);

  return (
    <SettingsField
      label={props.label}
      description={props.description}
      descriptionRef={(el) => descriptionRef.set(el ?? null)}
      resetControl={props.defaultValue !== undefined ? (
        <SettingResetButton
          modified={modified()} disabled={isDisabled()} label={props.form.resetLabel()}
          onReset={() => props.form.set(props.name, props.defaultValue!)}
        />
      ) : undefined}
    >
      <Select class={props.selectClass ?? "w-full max-w-full sm:w-48"} accessibilityLabel={props.label} accessibilityDescribedBy={descriptionRef()} value={props.form.value(props.name) ?? null} items={[...props.items]}
        placeholder={props.form.unavailableLabel()} disabled={isDisabled()}
        onChange={({ value }) => {
          const selected = props.items.find((item) => item.value === value);
          if (selected) props.form.set(props.name, selected.value);
        }} />
    </SettingsField>
  );
}

export function SettingAddress(props: {
  form: SettingsForm;
  name: "vrcHost" | "vmcHost";
  label: string;
  description?: string;
  defaultValue?: string;
  placeholder?: string;
  disabled?: boolean;
}) {
  type AddressDraft = { epoch: ProfileEpoch | null; value: string };
  const draft = signal<AddressDraft | null>(null);
  const activeDraft = () => {
    const edit = draft();
    return edit?.epoch === props.form.profileEpoch() ? edit : null;
  };
  const isDisabled = () => props.disabled || props.form.disabled(props.name);
  const current = () => props.form.value(props.name);
  const modified = () => {
    const stored = current();
    return stored !== undefined && (stored !== props.defaultValue || (activeDraft()?.value ?? stored) !== props.defaultValue);
  };
  let submitted: AddressDraft | null = null;
  function save(value: string) {
    const edit = activeDraft();
    submitted = edit;
    props.form.set(props.name, value, () => {
      if (draft() === edit) draft.set(null);
    });
  }
  function commit() {
    const value = activeDraft()?.value.trim();
    if (value) save(value);
    else draft.set(null);
  }
  const descriptionRef = signal<ViewRef | null>(null);
  return (
    <SettingsField
      label={props.label}
      description={props.description}
      descriptionRef={(el) => descriptionRef.set(el ?? null)}
      resetControl={props.defaultValue !== undefined ? (
        <SettingResetButton
          modified={modified()} disabled={isDisabled()} label={`${props.label}: ${props.form.resetLabel()}`}
          onReset={() => save(props.defaultValue!)}
        />
      ) : undefined}
    >
      <Input class="w-full max-w-full sm:w-48" accessibilityLabel={props.label} accessibilityDescribedBy={descriptionRef()} value={activeDraft()?.value ?? current() ?? ""}
        placeholder={props.placeholder}
        autoCapitalize="none" autoCorrect={false} returnKeyType="done"
        disabled={isDisabled()} onChange={({ value }) => draft.set({ epoch: props.form.profileEpoch(), value })}
        onSubmit={commit} onBlur={() => { if (activeDraft() !== submitted) commit(); }} />
    </SettingsField>
  );
}
