import { signal, Text, View, type JSX } from "nsh";
import type { EngineStore } from "../../store";
import { Button, Card, CardDescription, CardTitle, IconButton, Input, NumberInput, Select, Switch, Tooltip } from "../../ui";
import type { SettingKey, SettingValues, SettingsBackend } from "./settingsBackend";

export interface SettingsFormProps {
  store: EngineStore;
  settings?: SettingsBackend;
}

interface SettingsAction {
  pending: () => boolean;
  error: () => string | null;
  clearError: () => void;
  run: (action: () => Promise<unknown>) => Promise<boolean>;
}

export interface SettingsForm extends SettingsAction {
  value: <K extends keyof SettingValues>(key: K) => SettingValues[K] | undefined;
  editable: <K extends keyof SettingValues>(key: K) => boolean;
  disabled: <K extends keyof SettingValues>(key: K) => boolean;
  unavailableLabel: () => string;
  resetLabel: () => string;
  set: <K extends keyof SettingValues>(key: K, value: SettingValues[K], apply?: () => void) => void;
}

export function createAction(): SettingsAction {
  const pending = signal(false);
  const error = signal<string | null>(null);
  const run = async (action: () => Promise<unknown>) => {
    if (pending()) return false;
    pending.set(true);
    error.set(null);
    try {
      await action();
      return true;
    } catch (cause) {
      error.set(cause instanceof Error ? cause.message : String(cause));
      return false;
    } finally {
      pending.set(false);
    }
  };
  return { pending, error, clearError: () => error.set(null), run };
}

export function createSettingsForm(props: SettingsFormProps): SettingsForm {
  const action = createAction();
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
    value,
    editable,
    disabled,
    set,
    unavailableLabel: () => props.store.t("settings-driver-status-badge-unavailable"),
    resetLabel: () => props.store.t("settings-reset_default"),
  };
}

export function SettingsGroup(props: { title: string; description?: string; children?: JSX.Element; class?: string }) {
  return (
    <Card class={`gap-3 ${props.class ?? ""}`}>
      <CardTitle>{props.title}</CardTitle>
      <If when={props.description}><CardDescription>{props.description}</CardDescription></If>
      {props.children}
    </Card>
  );
}

export function SettingsSectionDivider(props: { title: string }) {
  return (
    <View class="flex-row items-center gap-3 pt-1">
      <Text class="text-xs font-semibold uppercase text-muted-foreground">{props.title}</Text>
      <View class="h-px flex-1 bg-border" />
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
      class={props.modified ? "shrink-0 opacity-90" : "shrink-0 opacity-25"}
      accessibilityLabel={props.label}
      tooltip={<Tooltip label={props.label} />}
      disabled={props.disabled || !props.modified}
      onPress={props.onReset}
    />
  );
}

export function SettingsField(props: {
  label: string;
  description?: string;
  resetControl?: JSX.Element;
  children?: JSX.Element;
}) {
  return (
    <View class="flex-row flex-wrap items-center justify-between gap-3 border-t border-border/50 pt-3 first:border-t-0 first:pt-0">
      <View class="min-w-44 flex-1 flex-row items-start gap-2">
        {props.resetControl}
        <View class="min-w-0 flex-1 gap-0.5">
          <Text class="text-sm font-medium text-foreground">{props.label}</Text>
          <If when={props.description}>
            {(desc) => <Text class="text-xs text-muted-foreground">{desc()}</Text>}
          </If>
        </View>
      </View>
      <View class="shrink-0 gap-1">{props.children}</View>
    </View>
  );
}

export function SettingsError(props: { message: string | null }) {
  return <If when={props.message}><Text class="text-sm text-destructive" accessibilityLiveRegion="polite">{props.message}</Text></If>;
}

export function SettingSwitch(props: {
  form: SettingsForm;
  name: SettingKey<boolean>;
  label: string;
  description?: string;
  defaultValue?: boolean;
  disabled?: boolean;
}) {
  const checked = () => props.form.value(props.name) ?? false;
  const isDisabled = () => props.disabled || props.form.disabled(props.name);
  const modified = () => props.defaultValue !== undefined && props.form.value(props.name) !== undefined && checked() !== props.defaultValue;

  return (
    <If when={props.description !== undefined || props.defaultValue !== undefined} else={(
      <Switch
        label={props.label} checked={checked()} disabled={isDisabled()}
        onChange={({ checked: next }) => props.form.set(props.name, next)}
      />
    )}>
      <SettingsField
        label={props.label}
        description={props.description}
        resetControl={props.defaultValue !== undefined ? (
          <SettingResetButton
            modified={modified()} disabled={isDisabled()} label={props.form.resetLabel()}
            onReset={() => props.form.set(props.name, props.defaultValue!)}
          />
        ) : undefined}
      >
        <Switch
          accessibilityLabel={props.label} checked={checked()} disabled={isDisabled()}
          onChange={({ checked: next }) => props.form.set(props.name, next)}
        />
      </SettingsField>
    </If>
  );
}

function roundStep(value: number, step: number): number {
  const decimals = step < 1 ? Math.max(1, Math.ceil(-Math.log10(step))) : 0;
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
  format?: "number" | "percent" | "pt";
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
    return String(val);
  };

  return (
    <SettingsField
      label={props.label}
      description={props.description}
      resetControl={props.defaultValue !== undefined ? (
        <SettingResetButton
          modified={modified()} disabled={isDisabled()} label={props.form.resetLabel()}
          onReset={() => props.form.set(props.name, props.defaultValue!)}
        />
      ) : undefined}
    >
      <If when={props.format === "percent" || props.format === "pt"} else={(
        <NumberInput class="w-40" accessibilityLabel={props.label}
          value={draft() === undefined ? current() ?? null : draft() ?? null}
          min={props.min} max={props.max} step={step()} placeholder={props.placeholder}
          disabled={isDisabled()}
          onFocus={() => { editing = true; }}
          onChange={({ value }) => { if (editing) draft.set(value); else commit(value); }}
          onSubmit={({ value }) => commit(value)}
          onBlur={() => { editing = false; commit(draft()); }} />
      )}>
        <View class="w-44 flex-row items-center justify-between rounded-lg bg-secondary/80 px-1 py-1">
          <Button
            size="sm" variant="ghost" icon="minus" class="w-9"
            accessibilityLabel={`${props.label} -`}
            disabled={isDisabled() || (current() ?? props.min) <= props.min + 1e-6}
            onPress={() => nudge(-step())}
          />
          <Text class="flex-1 text-center text-sm font-medium tabular-nums text-foreground">{formattedDisplay()}</Text>
          <Button
            size="sm" variant="ghost" icon="plus" class="w-9"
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
}) {
  const isDisabled = () => props.disabled || props.form.disabled(props.name);
  const modified = () => props.defaultValue !== undefined && props.form.value(props.name) !== undefined
    && props.form.value(props.name) !== props.defaultValue;

  return (
    <SettingsField
      label={props.label}
      description={props.description}
      resetControl={props.defaultValue !== undefined ? (
        <SettingResetButton
          modified={modified()} disabled={isDisabled()} label={props.form.resetLabel()}
          onReset={() => props.form.set(props.name, props.defaultValue!)}
        />
      ) : undefined}
    >
      <Select class="w-48" accessibilityLabel={props.label} value={props.form.value(props.name) ?? null} items={[...props.items]}
        placeholder={props.form.unavailableLabel()} disabled={isDisabled()}
        onChange={({ value }) => {
          const selected = props.items.find((item) => item.value === value);
          if (selected) props.form.set(props.name, selected.value);
        }} />
    </SettingsField>
  );
}

export function SettingAddress(props: { form: SettingsForm; name: "vrcHost" | "vmcHost"; label: string; description?: string; disabled?: boolean }) {
  const draft = signal<string | null>(null);
  function commit() {
    const value = draft()?.trim();
    if (value) props.form.set(props.name, value);
    draft.set(null);
  }
  return (
    <SettingsField label={props.label} description={props.description}>
      <Input class="w-48" accessibilityLabel={props.label} value={draft() ?? props.form.value(props.name) ?? ""}
        autoCapitalize="none" autoCorrect={false} returnKeyType="done"
        disabled={props.disabled || props.form.disabled(props.name)} onChange={({ value }) => draft.set(value)}
        onSubmit={commit} onBlur={commit} />
    </SettingsField>
  );
}
