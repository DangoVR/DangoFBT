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
        title: props.store.t("settings-profiles-delete_confirm", { name }),
        actions: [
          { id: "cancel", label: props.store.t("settings-profiles-cancel"), role: "cancel" },
          { id: "delete", label: props.store.t("settings-profiles-delete_action"), role: "destructive" },
        ],
      });
      if (choice.action === "delete" && name !== active()) await command(props.kind, name);
    });
  }

  return (
    <SettingsGroup title={title()} description={props.store.t(`settings-profiles-${props.kind}-description`)}>
      <SettingsField label={props.store.t("settings-profiles-active")}>
        <Select class="w-48" items={options()} value={active()} accessibilityLabel={props.store.t("settings-profiles-active")}
          placeholder={props.store.t("settings-profiles-no_active")} disabled={action.pending() || names().length < 2} onChange={({ value }) => select(value)} />
      </SettingsField>
      <Each of={names()}>
        {(name) => (
          <View class="flex-row items-center justify-between gap-2 border-t border-border pt-2">
            <Text class="min-w-0 flex-1 text-foreground">{name()}</Text>
            <If when={name() === active()} else={(
              <Button size="sm" variant="ghost" label={`${props.store.t("settings-profiles-delete")}…`} accessibilityLabel={`Delete profile ${name()}`}
                disabled={!props.settings?.deleteProfile || action.pending()} onPress={() => remove(name())} />
            )}>
              <Text class="text-sm text-muted-foreground">{props.store.t("settings-profiles-active_badge")}</Text>
            </If>
          </View>
        )}
      </Each>
      <Button class="self-start" variant="secondary" label={`${props.store.t(`settings-profiles-new_${props.kind}`)}…`} disabled={!props.settings?.createProfile || action.pending()}
        onPress={() => batch(() => { action.clearError(); draft.set(""); createOpen.set(true); })} />
      <If when={!createOpen()}><SettingsError message={action.error()} /></If>
      <Dialog open={createOpen()} onOpenChange={({ open }) => createOpen.set(open)} accessibilityLabel={props.store.t(`settings-profiles-new_${props.kind}`)}>
        <Text role="header" class="font-semibold text-foreground">{props.store.t(`settings-profiles-new_${props.kind}`)}</Text>
        <Input value={draft()} accessibilityLabel={props.store.t("settings-profiles-name")} placeholder={props.store.t("settings-profiles-name")} autoFocus
          disabled={action.pending()} onChange={({ value }) => draft.set(value)} onSubmit={create} />
        <If when={duplicate()}><Text class="text-destructive">{props.store.t("settings-profiles-error-already_exists")}</Text></If>
        <SettingsError message={action.error()} />
        <View class="flex-row flex-wrap justify-end gap-2">
          <Button variant="ghost" label={props.store.t("settings-profiles-cancel")} onPress={() => createOpen.set(false)} disabled={action.pending()} />
          <Button label={props.store.t("settings-profiles-create")} onPress={create} disabled={!draft().trim() || duplicate()} busy={action.pending()} />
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
const localeNames: Readonly<Record<string, string>> = {
  "ach-UG": "Acholi", ar: "العربية", cs: "Čeština", da: "Dansk", de: "Deutsch", el: "Ελληνικά",
  en: "English", "en-x-owo": "OwO English", "es-419": "Español (Latinoamérica)", "es-ES": "Español (España)",
  et: "Eesti", fi: "Suomi", fr: "Français", he: "עברית", "hr-HR": "Hrvatski", it: "Italiano",
  ja: "日本語", ko: "한국어", lt: "Lietuvių", "nb-NO": "Norsk bokmål", nl: "Nederlands", pl: "Polski",
  "pt-BR": "Português (Brasil)", ru: "Русский", "sv-SE": "Svenska", th: "ไทย", tr: "Türkçe",
  uk: "Українська", vi: "Tiếng Việt", "zh-Hans": "简体中文", "zh-Hant": "繁體中文",
};

export function AppearanceSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  const localeOptions = computed(() => props.store.availableLocales().map((value) => ({ value, title: localeNames[value] ?? value })));
  const localFont = signal<SlimeFontId | undefined>(undefined);
  const fontOptions = computed(() => (Object.keys(SLIMEVR_FONTS) as SlimeFontId[]).map((value) => ({
    value,
    title: value === "ui-sans-serif" ? props.store.t("settings-interface-appearance-font-os_font") : value === "poppins" ? "Poppins" : value,
  })));
  effect(() => {
    const font = localFont();
    if (font !== undefined && !form.editable("font")) applySlimeTheme(props.store.themeId(), { font });
  });

  return (
    <View class="gap-4">
      <SettingsGroup title={props.store.t("settings-interface-appearance-language_group")}>
        <SettingsField label={props.store.t("settings-general-interface-lang")}>
          <Select class="w-48" items={localeOptions()} value={props.store.locale()}
            accessibilityLabel={props.store.t("settings-general-interface-lang")}
            placeholder={props.store.t("settings-general-interface-lang-placeholder")}
            disabled={form.pending()} onChange={({ value }) => {
              if (value === null) return;
              form.set("locale", value, () => props.store.setLocale(value));
            }} />
        </SettingsField>
      </SettingsGroup>
      <SettingsGroup title={props.store.t("settings-interface-appearance")}>
        <SettingsField label={props.store.t("settings-general-interface-theme")}>
          <Select class="w-48" items={themes} value={props.store.themeId()}
            accessibilityLabel={props.store.t("settings-general-interface-theme")} disabled={form.pending()}
            onChange={({ value }) => {
              const selected = themes.find((entry) => value === entry.value);
              if (selected) form.set("themeId", selected.value, () => props.store.setThemeId(selected.value));
            }} />
        </SettingsField>
      </SettingsGroup>
      <SettingsGroup title={props.store.t("settings-interface-appearance-text_group")}>
        <SettingsField label={props.store.t("settings-interface-appearance-font")}>
          <Select class="w-48" items={fontOptions()} value={localFont() ?? form.value("font") ?? "poppins"}
            accessibilityLabel={props.store.t("settings-interface-appearance-font")} disabled={form.pending()}
            onChange={({ value }) => {
              const selected = fontOptions().find((entry) => value === entry.value);
              if (!selected) return;
              if (form.editable("font")) form.set("font", selected.value);
              else localFont.set(selected.value);
            }} />
        </SettingsField>
        <SettingNumber form={form} name="uiScalePercent" label={props.store.t("settings-interface-appearance-font_size")} min={80} max={150} step={5} />
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}

export function BehaviorSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  return (
    <View class="gap-4">
      <SettingsGroup title={props.store.t("settings-interface-behavior-desktop_group")}>
        <SettingSwitch form={form} name="minimizeToTray" label={props.store.t("settings-general-interface-use_tray")} />
        <SettingSwitch form={form} name="startOnBoot" label={props.store.t("settings-interface-behavior-start_on_boot")} />
        <SettingSwitch form={form} name="discordPresence" label={props.store.t("settings-general-interface-discord_presence")} />
      </SettingsGroup>
      <SettingsGroup title={props.store.t("settings-interface-notifications")}>
        <SettingSwitch form={form} name="resetSounds" label={props.store.t("settings-general-interface-feedback_sound")} />
        <SettingNumber form={form} name="resetVolumePercent" label={props.store.t("settings-general-interface-feedback_sound-volume")} min={0} max={100}
          disabled={!form.value("resetSounds")} />
        <SettingSwitch form={form} name="connectedTrackersWarning" label={props.store.t("settings-general-interface-connected_trackers_warning")} />
      </SettingsGroup>
      <SettingsGroup title={props.store.t("settings-interface-behavior-performance")}
        description={props.store.t("settings-interface-behavior-fast_mode-description")}>
        <Switch label={props.store.t("settings-interface-behavior-fast_mode")} checked={props.store.fastMode()}
          disabled={form.pending()} onChange={({ checked }) => {
            form.set("fastMode", checked, () => props.store.setFastMode(checked));
          }} />
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}

const homeLayouts = [{ value: "cards", label: "settings-home-list-layout-grid" }, { value: "table", label: "settings-home-list-layout-table" }] as const;
const trackerDisplays = [{ value: "assigned", label: "settings-home-trackers-assigned" }, { value: "all", label: "settings-home-trackers-all" }] as const;

export function HomeSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  return (
    <View class="gap-4">
      <SettingsGroup title={props.store.t("settings-home-display_group")}>
        <SettingSelect form={form} name="homeLayout" label={props.store.t("settings-home-list-layout")}
          items={homeLayouts.map(({ value, label }) => ({ value, title: props.store.t(label) }))} />
        <SettingSelect form={form} name="trackerDisplay" label={props.store.t("settings-home-trackers")}
          items={trackerDisplays.map(({ value, label }) => ({ value, title: props.store.t(label) }))} />
      </SettingsGroup>
      <SettingsGroup title={props.store.t("settings-interface-behavior-skeleton_mesh")}>
        <SettingSwitch form={form} name="skeletonMesh" label={props.store.t("settings-interface-behavior-skeleton_mesh-label")} />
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
    <SettingsGroup title={props.store.t("settings-tracking_checklist-active_steps")} description={props.store.t("settings-tracking_checklist-active_steps-desc")}>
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

function ShortcutRecorder(props: Required<SettingsFormProps> & { shortcut: Shortcut; onClose: () => void }) {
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
      keyError.set(props.store.t("settings-keybinds-already-assigned", { name: duplicate.label }));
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
            keyError.set(props.store.t("settings-keybinds-error-unsupported-key"));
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
        <Text class="font-mono text-foreground">{keys().length ? keys().join(" + ") : props.store.t("settings-keybinds-unbound")}</Text>
        <If when={armed()}><Text class="text-sm text-muted-foreground">{props.store.t("settings-keybinds-recorder-hint-recording")}</Text></If>
      </View>
      <View class="flex-row flex-wrap gap-2">
        <Button variant="secondary" label={props.store.t("settings-keybinds-record")} disabled={action.pending()} onPress={() => {
          keyError.set(null);
          armed.set(true);
          keyTarget?.focus();
        }} />
        <Button variant="ghost" label={props.store.t("settings-keybinds-recorder-modal-unbind-button")} disabled={action.pending() || keys().length === 0}
          onPress={() => batch(() => { keys.set([]); keyError.set(null); })} />
      </View>
      <SettingsField label={props.store.t("settings-keybinds-delay_ms")}>
        <NumberInput accessibilityLabel={props.store.t("settings-keybinds-delay_ms")} value={delay()} min={0} max={60_000} step={100}
          disabled={action.pending()} onChange={({ value }) => delay.set(value)} />
      </SettingsField>
      <SettingsError message={keyError() ?? action.error()} />
      <View class="flex-row flex-wrap justify-end gap-2">
        <Button variant="ghost" label={props.store.t("settings-keybinds-recorder-modal-cancel-button")} disabled={action.pending()} onPress={() => props.onClose()} />
        <Button label={props.store.t("settings-keybinds-recorder-modal-done-button")} disabled={delay() === null} busy={action.pending()} onPress={save} />
      </View>
    </Dialog>
  );
}

export function KeybindSettings(props: SettingsFormProps) {
  const editing = signal<Shortcut | null>(null);
  const available = () => platform.desktop && !!props.settings?.shortcuts && !!props.settings.setShortcut;
  return (
    <SettingsGroup title={props.store.t("settings-sidebar-keybinds")} description={props.store.t("settings-keybinds-description")}>
      <If when={available()} else={<Text class="text-sm text-muted-foreground">{props.store.t("settings-keybinds-unsupported-description")}</Text>}>
        <If when={props.settings?.shortcuts?.().length === 0}>
          <Text class="text-sm text-muted-foreground">{props.store.t("settings-keybinds-empty")}</Text>
        </If>
        <Each of={props.settings?.shortcuts?.() ?? []} key={(shortcut) => shortcut.id}>
          {(shortcut) => (
            <View class="flex-row flex-wrap items-center justify-between gap-2 border-t border-border pt-2">
              <View class="gap-1">
                <Text class="text-foreground">{shortcut().label}</Text>
                <Text class="font-mono text-sm text-muted-foreground">{shortcut().keys.join(" + ") || props.store.t("settings-keybinds-unbound")}</Text>
              </View>
              <Button size="sm" variant="secondary" label={`${props.store.t("settings-keybinds-edit")}…`} accessibilityLabel={`Edit ${shortcut().label} shortcut`}
                onPress={() => editing.set(shortcut())} />
            </View>
          )}
        </Each>
        <If when={editing()}>
          {(shortcut) => <ShortcutRecorder store={props.store} shortcut={shortcut()} settings={props.settings!} onClose={() => editing.set(null)} />}
        </If>
      </If>
    </SettingsGroup>
  );
}
