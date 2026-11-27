import { signal, Text, View, type JSX } from "nsh";
import type { EngineStore } from "../../store";
import { Card, CardDescription, CardTitle, Input, NumberInput, Select, Switch } from "../../ui";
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

interface SettingsForm extends SettingsAction {
  value: <K extends keyof SettingValues>(key: K) => SettingValues[K] | undefined;
  editable: <K extends keyof SettingValues>(key: K) => boolean;
  disabled: <K extends keyof SettingValues>(key: K) => boolean;
  unavailableLabel: () => string;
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
  return { ...action, value, editable, disabled, set, unavailableLabel: () => props.store.t("settings-driver-status-badge-unavailable") };
}

export function SettingsGroup(props: { title: string; description?: string; children?: JSX.Element }) {
  return (
    <Card class="gap-3">
      <CardTitle>{props.title}</CardTitle>
      <If when={props.description}><CardDescription>{props.description}</CardDescription></If>
      {props.children}
    </Card>
  );
}

export function SettingsField(props: { label: string; children?: JSX.Element }) {
  return (
    <View class="flex-row flex-wrap items-center justify-between gap-2">
      <Text class="text-sm text-foreground">{props.label}</Text>
      <View class="min-w-36 gap-1">{props.children}</View>
    </View>
  );
}

export function SettingsError(props: { message: string | null }) {
  return <If when={props.message}><Text class="text-sm text-destructive" accessibilityLiveRegion="polite">{props.message}</Text></If>;
}

export function SettingSwitch(props: { form: SettingsForm; name: SettingKey<boolean>; label: string; disabled?: boolean }) {
  return (
    <Switch label={props.label} checked={props.form.value(props.name) ?? false}
      disabled={props.disabled || props.form.disabled(props.name)} onChange={({ checked }) => props.form.set(props.name, checked)} />
  );
}

export function SettingNumber(props: {
  form: SettingsForm;
  name: SettingKey<number>;
  label: string;
  min: number;
  max: number;
  step?: number;
  disabled?: boolean;
  placeholder?: string;
}) {
  const draft = signal<number | null | undefined>(undefined);
  let editing = false;
  function commit(value: number | null | undefined) {
    const integerOnly = (props.step ?? 1) >= 1;
    if (value != null && value >= props.min && value <= props.max && (!integerOnly || Number.isInteger(value))) {
      props.form.set(props.name, value);
    }
    draft.set(undefined);
  }
  return (
    <SettingsField label={props.label}>
      <NumberInput class="w-40" accessibilityLabel={props.label}
        value={draft() === undefined ? props.form.value(props.name) ?? null : draft() ?? null}
        min={props.min} max={props.max} step={props.step ?? 1} placeholder={props.placeholder}
        disabled={props.disabled || props.form.disabled(props.name)}
        onFocus={() => { editing = true; }}
        onChange={({ value }) => { if (editing) draft.set(value); else commit(value); }}
        onSubmit={({ value }) => commit(value)}
        onBlur={() => { editing = false; commit(draft()); }} />
    </SettingsField>
  );
}

export function SettingSelect<K extends SettingKey<string>>(props: {
  form: SettingsForm;
  name: K;
  label: string;
  items: readonly { value: SettingValues[K]; title: string }[];
  disabled?: boolean;
}) {
  return (
    <SettingsField label={props.label}>
      <Select class="w-48" accessibilityLabel={props.label} value={props.form.value(props.name) ?? null} items={[...props.items]}
        placeholder={props.form.unavailableLabel()} disabled={props.disabled || props.form.disabled(props.name)}
        onChange={({ value }) => {
          const selected = props.items.find((item) => item.value === value);
          if (selected) props.form.set(props.name, selected.value);
        }} />
    </SettingsField>
  );
}

export function SettingAddress(props: { form: SettingsForm; name: "vrcHost" | "vmcHost"; label: string; disabled?: boolean }) {
  const draft = signal<string | null>(null);
  function commit() {
    const value = draft()?.trim();
    if (value) props.form.set(props.name, value);
    draft.set(null);
  }
  return (
    <SettingsField label={props.label}>
      <Input class="w-48" accessibilityLabel={props.label} value={draft() ?? props.form.value(props.name) ?? ""}
        autoCapitalize="none" autoCorrect={false} returnKeyType="done"
        disabled={props.disabled || props.form.disabled(props.name)} onChange={({ value }) => draft.set(value)}
        onSubmit={commit} onBlur={commit} />
    </SettingsField>
  );
}
