import { batch, cleanup, computed, effect, platform, signal, Text, View, type ViewRef } from "nsh";
import { CHECKLIST_STEPS } from "../../store";
import { SLIMEVR_FONTS, type SlimeFontId } from "../../themes/fonts";
import { applySlimeTheme, SLIMEVR_THEMES, THEME_SWATCH_GRADIENTS, type SlimeThemeId } from "../../themes/presets";
import { AlertDialog, Button, Card, Dialog, Input, NumberInput, Select, Switch, Tooltip } from "../../ui";
import {
  createAction,
  createSettingsForm,
  SettingNumber,
  SettingResetButton,
  SettingSelect,
  SettingSwitch,
  SettingsError,
  SettingsField,
  SettingsGroup,
  SettingsSectionDivider,
  type SettingsFormProps,
} from "./SettingsControls";
import type { ProfileKind, SettingKey, Shortcut } from "./settingsBackend";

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
              <Button size="sm" variant="ghost" label={`${props.store.t("settings-profiles-delete")}…`}
                accessibilityLabel={`${props.store.t("settings-profiles-delete")}: ${name()}`}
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
const themeList = (Object.keys(SLIMEVR_THEMES) as SlimeThemeId[]).map((id) => ({
  id,
  title: themeTitles[id],
  gradient: THEME_SWATCH_GRADIENTS[id],
}));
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
  const t = props.store.t;
  const localeOptions = computed(() => props.store.availableLocales().map((value) => ({ value, title: localeNames[value] ?? value })));
  const localFont = signal<SlimeFontId | undefined>(undefined);
  const fontOptions = computed(() => (Object.keys(SLIMEVR_FONTS) as SlimeFontId[]).map((value) => ({
    value,
    title: value === "ui-sans-serif"
      ? t("settings-interface-appearance-font-os_font")
      : value === "poppins"
        ? t("settings-interface-appearance-font-slime_font")
        : value,
  })));
  effect(() => {
    const font = localFont();
    if (font !== undefined && !form.editable("font")) applySlimeTheme(props.store.themeId(), { font });
  });

  function selectTheme(id: SlimeThemeId) {
    form.set("themeId", id, () => props.store.setThemeId(id));
  }

  return (
    <View class="gap-4">
      <Card class="gap-3">
        <View class="flex-row items-start gap-2">
          <SettingResetButton
            modified={props.store.themeId() !== "slime"}
            disabled={form.pending()}
            label={form.resetLabel()}
            onReset={() => selectTheme("slime")}
          />
          <View class="min-w-0 flex-1 gap-0.5">
            <Text class="text-sm font-semibold text-foreground">{t("settings-general-interface-theme")}</Text>
            <Text class="text-xs text-muted-foreground">{t("settings-general-interface-theme-description")}</Text>
          </View>
        </View>
        <View testID="theme-swatches" class="flex-row flex-wrap items-center gap-3 pl-8">
          <Each of={themeList} key={(item) => item.id}>
            {(item) => {
              const selected = () => props.store.themeId() === item().id;
              return (
                <Button
                  testID={`theme-swatch-${item().id}`}
                  variant="ghost"
                  selected={selected()}
                  disabled={form.pending()}
                  accessibilityLabel={item().title}
                  tooltip={<Tooltip label={item().title} />}
                  class={selected()
                    ? "size-14 rounded-full border-2 border-ring p-0"
                    : "size-14 rounded-full border border-border/70 p-0 hover:opacity-90"}
                  style={{ backgroundImage: item().gradient }}
                  onPress={() => selectTheme(item().id)}
                />
              );
            }}
          </Each>
        </View>
      </Card>
      <SettingsSectionDivider title={t("settings-interface-appearance-text_group")} />
      <Card class="gap-3">
        <SettingsField
          label={t("settings-interface-appearance-font")}
          description={t("settings-interface-appearance-font-description")}
          resetControl={(
            <SettingResetButton
              modified={(localFont() ?? form.value("font") ?? "poppins") !== "poppins"}
              disabled={form.pending()}
              label={form.resetLabel()}
              onReset={() => {
                if (form.editable("font")) form.set("font", "poppins");
                else localFont.set("poppins");
              }}
            />
          )}
        >
          <Select class="w-48" items={fontOptions()} value={localFont() ?? form.value("font") ?? "poppins"}
            accessibilityLabel={t("settings-interface-appearance-font")} disabled={form.pending()}
            onChange={({ value }) => {
              const selected = fontOptions().find((entry) => value === entry.value);
              if (!selected) return;
              if (form.editable("font")) form.set("font", selected.value);
              else localFont.set(selected.value);
            }} />
        </SettingsField>
        <SettingNumber
          form={form} name="uiScalePercent" format="pt" defaultValue={100}
          label={t("settings-interface-appearance-font_size")}
          description={t("settings-interface-appearance-font_size-description")}
          min={80} max={150} step={5}
        />
      </Card>
      <SettingsSectionDivider title={t("settings-interface-appearance-language_group")} />
      <Card class="gap-3">
        <SettingsField label={t("settings-general-interface-lang")} description={t("settings-general-interface-lang-description")}>
          <Select class="w-48" items={localeOptions()} value={props.store.locale()}
            accessibilityLabel={t("settings-general-interface-lang")}
            placeholder={t("settings-general-interface-lang-placeholder")}
            disabled={form.pending()} onChange={({ value }) => {
              if (value === null) return;
              form.set("locale", value, () => props.store.setLocale(value));
            }} />
        </SettingsField>
      </Card>
      <SettingsError message={form.error()} />
    </View>
  );
}

export function BehaviorSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  return (
    <View class="gap-4">
      <SettingsGroup title={props.store.t("settings-interface-behavior-desktop_group")}>
        <SettingSwitch form={form} name="minimizeToTray" defaultValue={false} label={props.store.t("settings-general-interface-use_tray")} />
        <SettingSwitch form={form} name="startOnBoot" defaultValue={false} label={props.store.t("settings-interface-behavior-start_on_boot")} />
        <SettingSwitch form={form} name="discordPresence" defaultValue={false} label={props.store.t("settings-general-interface-discord_presence")} />
      </SettingsGroup>
      <SettingsGroup title={props.store.t("settings-interface-notifications")}>
        <SettingSwitch form={form} name="resetSounds" defaultValue={false} label={props.store.t("settings-general-interface-feedback_sound")} />
        <SettingNumber form={form} name="resetVolumePercent" defaultValue={100} label={props.store.t("settings-general-interface-feedback_sound-volume")} min={0} max={100}
          disabled={!form.value("resetSounds")} />
        <SettingSwitch form={form} name="connectedTrackersWarning" defaultValue={true} label={props.store.t("settings-general-interface-connected_trackers_warning")} />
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

const trackerDisplays = [{ value: "assigned", label: "settings-home-trackers-assigned" }, { value: "all", label: "settings-home-trackers-all" }] as const;
const TABLE_COLUMN_SETTINGS: readonly { readonly key: SettingKey<boolean>; readonly labelKey: string; readonly defaultValue: boolean }[] = [
  { key: "colType", labelKey: "tracker-table-column-type", defaultValue: false },
  { key: "colBattery", labelKey: "tracker-table-column-battery", defaultValue: true },
  { key: "colPing", labelKey: "tracker-table-column-ping", defaultValue: true },
  { key: "colTps", labelKey: "tracker-table-column-tps", defaultValue: true },
  { key: "colRotation", labelKey: "tracker-table-column-rotation", defaultValue: true },
  { key: "colTemperature", labelKey: "tracker-table-column-temperature", defaultValue: true },
  { key: "colLinearAcceleration", labelKey: "tracker-table-column-linear-acceleration", defaultValue: true },
  { key: "colPosition", labelKey: "tracker-table-column-position", defaultValue: false },
  { key: "colStayAligned", labelKey: "tracker-table-column-stay_aligned", defaultValue: true },
  { key: "colUrl", labelKey: "tracker-table-column-url", defaultValue: false },
];

export function HomeSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  const t = props.store.t;
  const layout = () => form.value("homeLayout") ?? "table";
  const skeletonModeItems = computed(() => [
    { value: "mesh", title: t("settings-interface-behavior-skeleton_mesh-mesh") },
    { value: "lines", title: t("settings-interface-behavior-skeleton_mesh-lines") },
  ]);
  const columnsModified = computed(() =>
    TABLE_COLUMN_SETTINGS.some(({ key, defaultValue }) => {
      const val = form.value(key);
      return val !== undefined && val !== defaultValue;
    }),
  );
  const trackerInfoModified = computed(() =>
    form.value("showBatteryVoltage") === false || form.value("showNumericSignal") === false,
  );

  function resetAllColumns() {
    const save = props.settings?.set;
    if (!save) return;
    const epoch = props.store.profileEpoch();
    void form.run(async () => {
      for (const { key, defaultValue } of TABLE_COLUMN_SETTINGS) {
        if (form.value(key) !== defaultValue) await save(key, defaultValue, epoch);
      }
    });
  }

  function resetTrackerInfo() {
    const save = props.settings?.set;
    if (!save) return;
    const epoch = props.store.profileEpoch();
    void form.run(async () => {
      if (form.value("showBatteryVoltage") !== true) await save("showBatteryVoltage", true, epoch);
      if (form.value("showNumericSignal") !== true) await save("showNumericSignal", true, epoch);
    });
  }

  return (
    <View class="gap-4">
      <Card class="gap-3">
        <View class="flex-row items-start gap-2">
          <SettingResetButton
            modified={layout() !== "table"} disabled={form.disabled("homeLayout")}
            label={form.resetLabel()} onReset={() => form.set("homeLayout", "table")}
          />
          <View class="min-w-0 flex-1 gap-0.5">
            <Text class="text-sm font-semibold text-foreground">{t("settings-home-list-layout")}</Text>
            <Text class="text-xs text-muted-foreground">{t("settings-home-list-layout-desc")}</Text>
          </View>
        </View>
        <View class="flex-row flex-wrap gap-3 pl-8">
          <Button
            testID="home-layout-cards"
            variant="ghost"
            selected={layout() === "cards"}
            disabled={form.disabled("homeLayout")}
            accessibilityLabel={t("settings-home-list-layout-grid")}
            class={layout() === "cards"
              ? "w-44 flex-col items-stretch gap-2 rounded-xl border-2 border-ring bg-accent/25 p-3"
              : "w-44 flex-col items-stretch gap-2 rounded-xl border border-border bg-background/40 p-3"}
            onPress={() => form.set("homeLayout", "cards")}
          >
            <Text class="text-sm font-medium text-foreground">{t("settings-home-list-layout-grid")}</Text>
            <View class="h-px bg-border" />
            <View class="gap-1.5 py-1">
              <View class="flex-row gap-1.5">
                <View class="h-3 flex-1 rounded bg-secondary" />
                <View class="h-3 flex-1 rounded bg-secondary" />
              </View>
              <View class="flex-row gap-1.5">
                <View class="h-3 flex-1 rounded bg-secondary" />
                <View class="h-3 flex-1 rounded bg-secondary" />
              </View>
            </View>
          </Button>
          <Button
            testID="home-layout-table"
            variant="ghost"
            selected={layout() === "table"}
            disabled={form.disabled("homeLayout")}
            accessibilityLabel={t("settings-home-list-layout-table")}
            class={layout() === "table"
              ? "w-44 flex-col items-stretch gap-2 rounded-xl border-2 border-ring bg-accent/25 p-3"
              : "w-44 flex-col items-stretch gap-2 rounded-xl border border-border bg-background/40 p-3"}
            onPress={() => form.set("homeLayout", "table")}
          >
            <Text class="text-sm font-medium text-foreground">{t("settings-home-list-layout-table")}</Text>
            <View class="h-px bg-border" />
            <View class="gap-1.5 py-1">
              <View class="h-2.5 rounded bg-secondary" />
              <View class="h-2.5 rounded bg-secondary" />
              <View class="h-2.5 rounded bg-secondary" />
              <View class="h-2.5 rounded bg-secondary" />
            </View>
          </Button>
        </View>
      </Card>
      <Card class="gap-3">
        <View class="flex-row items-start gap-2">
          <SettingResetButton
            modified={columnsModified()} disabled={form.pending()}
            label={form.resetLabel()} onReset={resetAllColumns}
          />
          <View class="min-w-0 flex-1 gap-0.5">
            <Text class="text-sm font-semibold text-foreground">{t("settings-home-table_columns")}</Text>
            <Text class="text-xs text-muted-foreground">{t("settings-home-table_columns-desc")}</Text>
          </View>
        </View>
        <View class="grid grid-cols-1 gap-2 pl-8 sm:grid-cols-2 lg:grid-cols-3">
          <Each of={TABLE_COLUMN_SETTINGS} key={(col) => col.key}>
            {(col) => (
              <View class="rounded-lg bg-secondary/45 px-2.5 py-1">
                <Switch
                  size="sm"
                  label={t(col().labelKey)}
                  checked={form.value(col().key) ?? col().defaultValue}
                  disabled={form.disabled(col().key)}
                  onChange={({ checked }) => form.set(col().key, checked)}
                />
              </View>
            )}
          </Each>
        </View>
      </Card>
      <SettingsSectionDivider title={t("settings-home-display_group")} />
      <Card class="gap-3">
        <SettingsField
          label={t("settings-interface-behavior-skeleton_mesh")}
          description={t("settings-interface-behavior-skeleton_mesh-description")}
          resetControl={(
            <SettingResetButton
              modified={form.value("skeletonMesh") === false}
              disabled={form.disabled("skeletonMesh")}
              label={form.resetLabel()}
              onReset={() => form.set("skeletonMesh", true)}
            />
          )}
        >
          <Select
            class="w-48"
            accessibilityLabel={t("settings-interface-behavior-skeleton_mesh")}
            items={skeletonModeItems()}
            value={form.value("skeletonMesh") === false ? "lines" : "mesh"}
            disabled={form.disabled("skeletonMesh")}
            onChange={({ value }) => {
              if (value === "mesh" || value === "lines") form.set("skeletonMesh", value === "mesh");
            }}
          />
        </SettingsField>
        <SettingSelect
          form={form} name="trackerDisplay" defaultValue="all"
          label={t("settings-home-trackers")}
          items={trackerDisplays.map(({ value, label }) => ({ value, title: t(label) }))}
        />
        <View class="gap-2 border-t border-border/50 pt-3">
          <View class="flex-row items-start gap-2">
            <SettingResetButton
              modified={trackerInfoModified()} disabled={form.pending()}
              label={form.resetLabel()}
              onReset={resetTrackerInfo}
            />
            <View class="min-w-0 flex-1 gap-0.5">
              <Text class="text-sm font-medium text-foreground">{t("settings-home-tracker_display")}</Text>
              <Text class="text-xs text-muted-foreground">{t("settings-home-tracker_display-desc")}</Text>
            </View>
          </View>
          <View class="grid grid-cols-1 gap-2 pl-8 sm:grid-cols-2">
            <View class="rounded-lg bg-secondary/45 px-2.5 py-1">
              <Switch
                size="sm"
                label={t("settings-home-tracker_display-battery_voltage")}
                checked={form.value("showBatteryVoltage") !== false}
                disabled={form.disabled("showBatteryVoltage")}
                onChange={({ checked }) => form.set("showBatteryVoltage", checked)}
              />
            </View>
            <View class="rounded-lg bg-secondary/45 px-2.5 py-1">
              <Switch
                size="sm"
                label={t("settings-home-tracker_display-numeric_signal")}
                checked={form.value("showNumericSignal") !== false}
                disabled={form.disabled("showNumericSignal")}
                onChange={({ checked }) => form.set("showNumericSignal", checked)}
              />
            </View>
          </View>
        </View>
      </Card>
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
    <Dialog accessibilityLabel={`${props.store.t("settings-keybinds-edit")}: ${props.shortcut.label}`} onOpenChange={({ open }) => { if (!open) props.onClose(); }}>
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
              <Button size="sm" variant="secondary" label={`${props.store.t("settings-keybinds-edit")}…`}
                accessibilityLabel={`${props.store.t("settings-keybinds-edit")}: ${shortcut().label}`}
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
