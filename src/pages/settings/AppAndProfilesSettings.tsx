import { batch, cleanup, computed, effect, platform, signal, Text, View, type ViewRef } from "nsh";
import { CHECKLIST_STEPS } from "../../store";
import { SLIMEVR_FONTS, type SlimeFontId } from "../../themes/fonts";
import { applySlimeTheme, SLIMEVR_THEMES, type SlimeThemeId } from "../../themes/presets";
import { AlertDialog, Button, Dialog, Input, NumberInput, Select, Switch } from "../../ui";
import { createAction, createSettingsForm, SettingNumber, SettingSelect, SettingSwitch, SettingsError, SettingsField, SettingsGroup, type SettingsFormProps } from "./SettingsControls";
import type { ProfileKind, Shortcut } from "./settingsBackend";

function ProfilePicker(props: SettingsFormProps & { kind: ProfileKind }) {
  const action = createAction();
  const createOpen = signal(false);
  const draft = signal("");
  const active = () => props.kind === "settings" ? props.store.activeSettingsProfile() : props.store.activeUserProfile();
  const names = computed(() => {
    const list = props.settings?.profiles?.()[props.kind] ?? [];
    const current = active();
    return current && !list.includes(current) ? [current, ...list] : list;
  });
  const options = computed(() => names().map((name) => ({ value: name, title: name })));
  const duplicate = () => names().includes(draft().trim());
  const title = () => props.store.t(`settings-profiles-${props.kind}`);

  function select(name: string | null) {
    if (!name || name === active() || !names().includes(name)) return;
    void action.run(() => props.kind === "settings" ? props.store.switchSettingsProfile(name) : props.store.switchUserProfile(name));
  }

  async function create() {
    const command = props.settings?.createProfile;
    const name = draft().trim();
    if (!command || !name || duplicate()) return;
    if (await action.run(() => command(props.kind, name))) createOpen.set(false);
  }

  function remove(name: string) {
    const command = props.settings?.deleteProfile;
    if (!command || name === active()) return;
    void action.run(async () => {
      const choice = await AlertDialog.show({
        title: `Delete “${name}”?`,
        description: "This removes the saved profile from this installation.",
        actions: [{ id: "cancel", label: "Cancel", role: "cancel" }, { id: "delete", label: "Delete", role: "destructive" }],
      });
      if (choice.action === "delete" && name !== active()) await command(props.kind, name);
    });
  }

  return (
    <SettingsGroup title={title()} description={props.store.t(`settings-profiles-${props.kind}-description`)}>
      <SettingsField label="Active profile">
        <Select class="w-48" items={options()} value={active()} accessibilityLabel={`Active ${props.kind} profile`}
          placeholder="No active profile" disabled={action.pending() || names().length < 2} onChange={({ value }) => select(value)} />
      </SettingsField>
      <Each of={names()}>
        {(name) => (
          <View class="flex-row items-center justify-between gap-2 border-t border-border pt-2">
            <Text class="min-w-0 flex-1 text-foreground">{name()}</Text>
            <If when={name() === active()} else={(
              <Button size="sm" variant="ghost" label="Delete…" accessibilityLabel={`Delete profile ${name()}`}
                disabled={!props.settings?.deleteProfile || action.pending()} onPress={() => remove(name())} />
            )}>
              <Text class="text-sm text-muted-foreground">Active</Text>
            </If>
          </View>
        )}
      </Each>
      <Button class="self-start" variant="secondary" label="Create profile…" disabled={!props.settings?.createProfile || action.pending()}
        onPress={() => batch(() => { action.clearError(); draft.set(""); createOpen.set(true); })} />
      <If when={!createOpen()}><SettingsError message={action.error()} /></If>
      <Dialog open={createOpen()} onOpenChange={({ open }) => createOpen.set(open)} accessibilityLabel={`Create ${props.kind} profile`}>
        <Text role="header" class="font-semibold text-foreground">Create {props.kind} profile</Text>
        <Input value={draft()} accessibilityLabel="Profile name" placeholder="Profile name" autoFocus
          disabled={action.pending()} onChange={({ value }) => draft.set(value)} onSubmit={create} />
        <If when={duplicate()}><Text class="text-destructive">A profile with this name already exists.</Text></If>
        <SettingsError message={action.error()} />
        <View class="flex-row flex-wrap justify-end gap-2">
          <Button variant="ghost" label="Cancel" onPress={() => createOpen.set(false)} disabled={action.pending()} />
          <Button label="Create" onPress={create} disabled={!draft().trim() || duplicate()} busy={action.pending()} />
        </View>
      </Dialog>
    </SettingsGroup>
  );
}

export function ProfilesSettings(props: SettingsFormProps) {
  return (
    <View class="gap-4">
      <ProfilePicker store={props.store} settings={props.settings} kind="settings" />
      <ProfilePicker store={props.store} settings={props.settings} kind="user" />
    </View>
  );
}

const themeTitles: Record<SlimeThemeId, string> = {
  slime: "Slime", space: "Space", oled: "OLED", light: "Light", fire: "Fire", citrus: "Citrus",
  trans: "Trans", asexual: "Asexual", snep: "Snow leopard", fox: "Fox",
};
const themes = (Object.keys(SLIMEVR_THEMES) as SlimeThemeId[]).map((value) => ({ value, title: themeTitles[value] }));
const fontTitles: Record<SlimeFontId, string> = {
  poppins: "Poppins", OpenDyslexic: "OpenDyslexic", Lexend: "Lexend", Ubuntu: "Ubuntu", "Noto Sans": "Noto Sans", "ui-sans-serif": "System sans",
};
const fonts = (Object.keys(SLIMEVR_FONTS) as SlimeFontId[]).map((value) => ({ value, title: fontTitles[value] }));

export function AppearanceSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  const theme = computed(() => form.value("themeId") ?? props.store.themeId());
  const font = computed(() => form.value("font") ?? "poppins");
  effect(() => applySlimeTheme(theme(), { font: font() }));

  return (
    <View class="gap-4">
      <SettingsGroup title="Appearance">
        <SettingsField label="Theme">
          <Select class="w-48" items={themes} value={theme()} accessibilityLabel="Theme" disabled={form.disabled("themeId")}
            onChange={({ value }) => {
              const selected = themes.find((entry) => value === entry.value);
              if (selected) form.set("themeId", selected.value);
            }} />
        </SettingsField>
      </SettingsGroup>
      <SettingsGroup title="Text">
        <SettingsField label="Interface font">
          <Select class="w-48" items={fonts} value={font()} accessibilityLabel="Interface font" disabled={form.disabled("font")}
            onChange={({ value }) => {
              const selected = fonts.find((entry) => value === entry.value);
              if (selected) form.set("font", selected.value);
            }} />
        </SettingsField>
        <SettingNumber form={form} name="uiScalePercent" label="UI scale (%)" min={80} max={150} step={5} />
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}

export function BehaviorSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  return (
    <View class="gap-4">
      <SettingsGroup title="Desktop">
        <SettingSwitch form={form} name="minimizeToTray" label="Minimize to system tray" />
        <SettingSwitch form={form} name="startOnBoot" label="Start when I sign in" />
        <SettingSwitch form={form} name="discordPresence" label="Show activity on Discord" />
      </SettingsGroup>
      <SettingsGroup title="Notifications">
        <SettingSwitch form={form} name="resetSounds" label="Play sounds for resets" />
        <SettingNumber form={form} name="resetVolumePercent" label="Reset sound volume (%)" min={0} max={100}
          disabled={!form.value("resetSounds")} />
        <SettingSwitch form={form} name="connectedTrackersWarning" label="Warn before closing with trackers connected" />
      </SettingsGroup>
      <SettingsGroup title="Performance" description="Fast mode updates the live interface at 90 Hz instead of 10 Hz.">
        <Switch label="Fast mode (90 Hz)" checked={form.value("fastMode") ?? props.store.fastMode()}
          disabled={form.disabled("fastMode")} onChange={({ checked }) => form.set("fastMode", checked)} />
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}

const homeLayouts = [{ value: "cards", title: "Cards" }, { value: "table", title: "Table" }] as const;
const trackerDisplays = [{ value: "assigned", title: "Assigned trackers" }, { value: "all", title: "All trackers" }] as const;

export function HomeSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  return (
    <View class="gap-4">
      <SettingsGroup title="Tracker list">
        <SettingSelect form={form} name="homeLayout" label="Default layout" items={homeLayouts} />
        <SettingSelect form={form} name="trackerDisplay" label="Show trackers" items={trackerDisplays} />
      </SettingsGroup>
      <SettingsGroup title="Skeleton preview">
        <SettingSwitch form={form} name="skeletonMesh" label="Show mesh instead of lines" />
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}

const checklistItems = Object.entries(CHECKLIST_STEPS).filter(([, id]) => id !== CHECKLIST_STEPS.UNKNOWN);

export function ChecklistSettings(props: SettingsFormProps) {
  const action = createAction();
  const muted = computed(() => new Set(props.settings?.mutedChecklist?.()));
  return (
    <SettingsGroup title="Checklist reminders" description="Turn off reminders you do not want to see. Changes apply to future sessions.">
      <Each of={checklistItems} key={(entry) => entry[1]}>
        {(entry) => (
          <Switch label={props.store.t(`tracking_checklist-${entry()[0]}`)} checked={!muted().has(entry()[1])}
            disabled={!props.settings?.setChecklistMuted || !props.settings.mutedChecklist || action.pending()}
            onChange={({ checked }) => {
              const command = props.settings?.setChecklistMuted;
              const step = entry()[1];
              if (command) void action.run(() => command(step, !checked));
            }} />
        )}
      </Each>
      <SettingsError message={action.error()} />
    </SettingsGroup>
  );
}

function ShortcutRecorder(props: { shortcut: Shortcut; settings: NonNullable<SettingsFormProps["settings"]>; onClose: () => void }) {
  const action = createAction();
  const keys = signal(props.shortcut.keys);
  const delay = signal<number | null>(props.shortcut.delayMs);
  const armed = signal(false);
  const keyError = signal<string | null>(null);
  let keyTarget: ViewRef | undefined;
  const onRecording = props.settings.setShortcutRecording;
  onRecording?.(true);
  if (onRecording) cleanup(() => onRecording(false));

  function save() {
    const set = props.settings.setShortcut;
    const ms = delay();
    if (!set || ms === null || !Number.isInteger(ms) || ms < 0 || ms > 60_000) return;
    const signature = [...keys()].sort().join("+");
    const duplicate = signature && props.settings.shortcuts?.().find((shortcut) =>
      shortcut.id !== props.shortcut.id && [...shortcut.keys].sort().join("+") === signature);
    if (duplicate) {
      keyError.set(`Already assigned to ${duplicate.label}.`);
      return;
    }
    const next = { ...props.shortcut, keys: keys(), delayMs: ms };
    void action.run(() => set(next)).then((ok) => { if (ok) props.onClose(); });
  }

  return (
    <Dialog accessibilityLabel={`Edit shortcut for ${props.shortcut.label}`} onOpenChange={({ open }) => { if (!open) props.onClose(); }}>
      <Text role="header" class="font-semibold text-foreground">{props.shortcut.label}</Text>
      <View ref={keyTarget} focusable captureKeys={armed() ? "all" : "none"}
        class="gap-1 border border-border p-2 focus-visible:ring-2 focus-visible:ring-ring"
        onBlur={() => armed.set(false)} onKeyDown={(event) => {
          if (!armed() || event.repeat) return;
          if (event.key === "Escape" || event.key === "Tab") { armed.set(false); return; }
          if (["Control", "Alt", "Shift", "Meta", "AltGraph"].includes(event.key)) return;
          const main = /^(?:Key|Digit|Numpad)([A-Z0-9])$/.exec(event.code)?.[1]
            ?? (/^[a-zA-Z0-9]$/.test(event.key) ? event.key.toUpperCase() : null);
          if (!main || event.modifiers.altGraph) {
            keyError.set("Use a letter or digit, optionally with modifier keys.");
            return;
          }
          const modifiers = event.modifiers;
          batch(() => {
            keys.set([...(modifiers.control ? ["CTRL"] : []), ...(modifiers.alt ? ["ALT"] : []),
              ...(modifiers.shift ? ["SHIFT"] : []), ...(modifiers.platform ? ["SUPER"] : []), main]);
            armed.set(false);
            keyError.set(null);
          });
        }}>
        <Text class="font-mono text-foreground">{keys().length ? keys().join(" + ") : "Unbound"}</Text>
        <If when={armed()}><Text class="text-sm text-muted-foreground">Press a shortcut. Escape exits recording.</Text></If>
      </View>
      <View class="flex-row flex-wrap gap-2">
        <Button variant="secondary" label="Record shortcut" disabled={action.pending()} onPress={() => {
          keyError.set(null);
          armed.set(true);
          keyTarget?.focus();
        }} />
        <Button variant="ghost" label="Clear shortcut" disabled={action.pending() || keys().length === 0}
          onPress={() => batch(() => { keys.set([]); keyError.set(null); })} />
      </View>
      <SettingsField label="Delay (milliseconds)">
        <NumberInput accessibilityLabel="Shortcut delay (milliseconds)" value={delay()} min={0} max={60_000} step={100}
          disabled={action.pending()} onChange={({ value }) => delay.set(value)} />
      </SettingsField>
      <SettingsError message={keyError() ?? action.error()} />
      <View class="flex-row flex-wrap justify-end gap-2">
        <Button variant="ghost" label="Cancel" disabled={action.pending()} onPress={() => props.onClose()} />
        <Button label="Save shortcut" disabled={delay() === null} busy={action.pending()} onPress={save} />
      </View>
    </Dialog>
  );
}

export function KeybindSettings(props: SettingsFormProps) {
  const editing = signal<Shortcut | null>(null);
  const available = () => platform.desktop && !!props.settings?.shortcuts && !!props.settings.setShortcut;
  return (
    <SettingsGroup title="Global shortcuts" description="Choose which keys trigger SlimeVR actions while another app has focus.">
      <If when={available()} else={<Text class="text-sm text-muted-foreground">Global shortcuts are unavailable on this host.</Text>}>
        <If when={props.settings?.shortcuts?.().length === 0}><Text class="text-sm text-muted-foreground">No shortcut actions are registered.</Text></If>
        <Each of={props.settings?.shortcuts?.() ?? []} key={(shortcut) => shortcut.id}>
          {(shortcut) => (
            <View class="flex-row flex-wrap items-center justify-between gap-2 border-t border-border pt-2">
              <View class="gap-1">
                <Text class="text-foreground">{shortcut().label}</Text>
                <Text class="font-mono text-sm text-muted-foreground">{shortcut().keys.join(" + ") || "Unbound"}</Text>
              </View>
              <Button size="sm" variant="secondary" label="Edit…" accessibilityLabel={`Edit ${shortcut().label} shortcut`}
                onPress={() => editing.set(shortcut())} />
            </View>
          )}
        </Each>
        <If when={editing()}>
          {(shortcut) => <ShortcutRecorder shortcut={shortcut()} settings={props.settings!} onClose={() => editing.set(null)} />}
        </If>
      </If>
    </SettingsGroup>
  );
}
