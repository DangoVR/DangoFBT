import { batch, cleanup, computed, effect, platform, signal, Text, untracked, View, type ViewRef } from "nsh";
import { CUSTOM_SOUND_SLOTS, type CustomSoundSlot } from "../../desktop/audio";
import type { AndroidNotificationPermission } from "../../lib/androidNotifications";
import { DATE_FORMATS, formatCalendarParts, type DateFormatPreference } from "../../lib/dateFormat";
import { defaultHomeLayout, getPlatformCapabilities, supportsSteamVrOutputs, type PlatformCapabilities } from "../../lib/platformCapabilities";
import { LocaleSelect } from "../../components/LocaleSelect";
import { CHECKLIST_STEPS } from "../../store";
import { DANGOFBT_FONTS, type DangoFbtFontId } from "../../themes/fonts";
import { applyDangoFbtTheme, DEFAULT_THEME_ID, DANGOFBT_THEMES, THEME_SWATCH_GRADIENTS, type DangoFbtThemeId } from "../../themes/presets";
import { Button, Collapsible, Dialog, Icon, IconButton, Input, RichLocalizedText, Select, Switch, Tooltip } from "../../ui";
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
  SettingsStatusPill,
  type SettingsFormProps,
} from "./SettingsControls";
import { OfficialConfigImportCard } from "./OfficialConfigImportCard";
import type { ProfileKind, SettingKey, Shortcut } from "./settingsBackend";
import {
  parseHomeTableColumnOrder,
  serializeHomeTableColumnOrder,
  type HomeTableDataColumnId,
} from "../home";

function withoutFluentIsolates(text: string): string {
  return text.replace(/[\u2066-\u2069]/g, "");
}

function nextFreeProfileName(template: (n: number) => string, existing: readonly string[]): string {
  const taken = new Set(existing.map((n) => n.toLowerCase()));
  let idx = existing.length + 1;
  while (taken.has(withoutFluentIsolates(template(idx)).toLowerCase())) {
    idx += 1;
  }
  return withoutFluentIsolates(template(idx));
}

type ProfileRowMode = "idle" | "rename" | "duplicate" | "delete";

function ProfileRowItem(props: SettingsFormProps & {
  kind: ProfileKind;
  name: string;
  active: boolean;
  allNames: readonly string[];
  divider: boolean;
}) {
  const action = createAction();
  const mode = signal<ProfileRowMode>("idle");
  const draft = signal("");
  const t = props.store.t;
  const duplicateError = () => {
    const trimmed = draft().trim();
    if (!trimmed) return false;
    if (mode() === "rename" && trimmed.toLowerCase() === props.name.toLowerCase()) return false;
    return props.allNames.some((existing) => existing.toLowerCase() === trimmed.toLowerCase());
  };
  const canSubmit = () => {
    const trimmed = draft().trim();
    if (!trimmed || action.pending() || duplicateError()) return false;
    if (mode() === "rename" && trimmed === props.name) return false;
    return true;
  };

  function openRename() {
    batch(() => {
      action.clearError();
      draft.set(props.name);
      mode.set("rename");
    });
  }

  function openDuplicate() {
    const base = withoutFluentIsolates(t("settings-profiles-copy_name", { name: props.name }));
    const taken = new Set(props.allNames.map((n) => n.toLowerCase()));
    let candidate = base;
    let suffix = 2;
    while (taken.has(candidate.toLowerCase())) {
      candidate = `${base} ${suffix++}`;
    }
    batch(() => {
      action.clearError();
      draft.set(candidate);
      mode.set("duplicate");
    });
  }

  async function submitEdit() {
    if (!canSubmit()) return;
    const targetName = draft().trim();
    if (mode() === "rename") {
      const rename = props.settings?.renameProfile;
      if (!rename) return;
      if (await action.run(() => rename(props.kind, props.name, targetName))) {
        mode.set("idle");
      }
    } else if (mode() === "duplicate") {
      const dup = props.settings?.duplicateProfile ?? props.settings?.createProfile;
      if (!dup) return;
      const ok = await action.run(() =>
        props.settings?.duplicateProfile
          ? props.settings.duplicateProfile(props.kind, props.name, targetName)
          : props.settings!.createProfile!(props.kind, targetName),
      );
      if (ok) mode.set("idle");
    }
  }

  async function confirmDelete() {
    const del = props.settings?.deleteProfile;
    if (!del || props.active) return;
    if (await action.run(() => del(props.kind, props.name))) {
      mode.set("idle");
    }
  }

  function selectRow() {
    if (props.active || action.pending()) return;
    void action.run(() =>
      props.kind === "settings"
        ? props.store.switchSettingsProfile(props.name)
        : props.store.switchUserProfile(props.name),
    );
  }

  return (
    <View
      testID={`profile-row-${props.kind}-${props.name}`}
      class={`gap-2 px-3 py-2.5 sm:px-4 ${props.divider ? "border-t border-border/60" : ""}`}
    >
      <If when={mode() === "idle"}>
        <View class="flex-row items-center justify-between gap-2">
          <Button
            variant="ghost"
            size="sm"
            selected={props.active}
            disabled={action.pending()}
            accessibilityLabel={props.name}
            class="min-h-9 min-w-0 flex-1 justify-start gap-3 rounded-lg px-1.5 py-1 hover:bg-secondary/60"
            onPress={selectRow}
          >
            <View
              class={props.active
                ? "size-6 shrink-0 items-center justify-center rounded-full bg-primary"
                : "size-6 shrink-0 items-center justify-center rounded-full border-2 border-input"}
            >
              <If when={props.active}>
                <Icon name="check" size={12} tone="primary-foreground" />
              </If>
            </View>
            <Text
              style={{ numberOfLines: 1 }}
              class={`min-w-0 flex-1 truncate text-(length:--type-sm) ${props.active ? "font-semibold text-foreground" : "text-foreground"}`}
            >
              {props.name}
            </Text>
          </Button>
          <View class="shrink-0 flex-row items-center gap-1">
            <If when={props.settings?.renameProfile !== undefined}>
              <IconButton
                size="sm"
                icon="pencil"
                disabled={action.pending()}
                accessibilityLabel={`${t("settings-profiles-rename")}: ${props.name}`}
                tooltip={<Tooltip label={t("settings-profiles-rename")} />}
                onPress={openRename}
              />
            </If>
            <If when={(props.settings?.duplicateProfile ?? props.settings?.createProfile) !== undefined}>
              <IconButton
                size="sm"
                icon="copy"
                disabled={action.pending()}
                accessibilityLabel={`${t("settings-profiles-duplicate")}: ${props.name}`}
                tooltip={<Tooltip label={t("settings-profiles-duplicate")} />}
                onPress={openDuplicate}
              />
            </If>
            <IconButton
              size="sm"
              icon="trash"
              disabled={props.active || !props.settings?.deleteProfile || action.pending()}
              class={props.active ? "opacity-30" : "hover:bg-destructive/20"}
              accessibilityLabel={`${t(props.active ? "settings-profiles-delete-active" : "settings-profiles-delete")}: ${props.name}`}
              tooltip={<Tooltip label={t(props.active ? "settings-profiles-delete-active" : "settings-profiles-delete")} />}
              onPress={() => batch(() => { action.clearError(); mode.set("delete"); })}
            />
          </View>
        </View>
      </If>

      <If when={mode() === "rename" || mode() === "duplicate"}>
        <View class="gap-2 py-1 sm:ps-9">
          <View class="flex-row flex-wrap items-center gap-2">
            <Input
              class="min-w-44 flex-1"
              value={draft()}
              accessibilityLabel={t("settings-profiles-name")}
              placeholder={t("settings-profiles-name")}
              autoFocus
              disabled={action.pending()}
              onChange={({ value }) => { action.clearError(); draft.set(value); }}
              onSubmit={() => { void submitEdit(); }}
            />
            <Button
              variant="primary"
              size="sm"
              label={t(mode() === "rename" ? "settings-profiles-save" : "settings-profiles-create")}
              disabled={!canSubmit()}
              busy={action.pending()}
              onPress={() => { void submitEdit(); }}
            />
            <Button
              variant="ghost"
              size="sm"
              label={t("settings-profiles-cancel")}
              disabled={action.pending()}
              onPress={() => batch(() => { action.clearError(); mode.set("idle"); })}
            />
          </View>
          <If when={duplicateError()}>
            <Text class="text-(length:--type-xs) text-destructive">{t("settings-profiles-error-already_exists")}</Text>
          </If>
          <SettingsError message={action.error()} />
        </View>
      </If>

      <If when={mode() === "delete"}>
        <View class="gap-2 py-1 sm:ps-9">
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <Text class="min-w-0 flex-1 text-(length:--type-sm) text-foreground">{t("settings-profiles-delete_confirm", { name: props.name })}</Text>
            <View class="flex-row items-center gap-2">
              <Button
                variant="destructive"
                size="sm"
                label={t("settings-profiles-delete_action")}
                busy={action.pending()}
                onPress={() => { void confirmDelete(); }}
              />
              <Button
                variant="ghost"
                size="sm"
                label={t("settings-profiles-cancel")}
                disabled={action.pending()}
                onPress={() => batch(() => { action.clearError(); mode.set("idle"); })}
              />
            </View>
          </View>
          <SettingsError message={action.error()} />
        </View>
      </If>

      <If when={mode() === "idle"}>
        <SettingsError message={action.error()} />
      </If>
    </View>
  );
}

function ProfileListSection(props: SettingsFormProps & { kind: ProfileKind }) {
  const action = createAction();
  const creating = signal(false);
  const copyActive = signal(false);
  const draft = signal("");
  const t = props.store.t;
  const active = () => props.kind === "settings" ? props.store.activeSettingsProfile() : props.store.activeUserProfile();
  const names = computed(() => {
    const list = props.settings?.profiles?.()[props.kind] ?? [];
    const current = active();
    const merged = current && !list.includes(current) ? [current, ...list] : list;
    return merged.length > 0 ? merged : ["default"];
  });
  const duplicate = () => names().some((n) => n.toLowerCase() === draft().trim().toLowerCase());

  function beginCreate() {
    batch(() => {
      action.clearError();
      copyActive.set(false);
      draft.set(nextFreeProfileName((n) => t("settings-profiles-default_name", { n }), names()));
      creating.set(true);
    });
  }

  async function submitCreate() {
    const name = draft().trim();
    if (!name || duplicate() || action.pending()) return;
    const cur = active();
    const ok = await action.run(async () => {
      if (copyActive() && cur && props.settings?.duplicateProfile) {
        await props.settings.duplicateProfile(props.kind, cur, name);
      } else if (props.settings?.createProfile) {
        await props.settings.createProfile(props.kind, name);
      }
    });
    if (ok) {
      batch(() => {
        creating.set(false);
        copyActive.set(false);
      });
    }
  }

  return (
    <SettingsGroup
      title={t(`settings-profiles-${props.kind}`)}
      description={t(`settings-profiles-${props.kind}-description`)}
    >
      <Each of={names()} key={(name) => name}>
        {(name, idx) => (
          <ProfileRowItem
            store={props.store}
            settings={props.settings}
            kind={props.kind}
            name={name()}
            active={name() === active()}
            allNames={names()}
            divider={idx() > 0}
          />
        )}
      </Each>

      <View class="border-t border-border/60">
        <If when={!creating()} else={(
          <View class="gap-2.5 px-4 py-3">
            <View class="flex-row items-start gap-3">
              <View class="mt-1.5 size-6 shrink-0 rounded-full border-2 border-dashed border-input" />
              <View class="min-w-0 flex-1 gap-2">
                <View class="flex-row flex-wrap items-center gap-2">
                  <Input
                    class="min-w-44 flex-1"
                    value={draft()}
                    accessibilityLabel={t("settings-profiles-name")}
                    placeholder={t("settings-profiles-name")}
                    autoFocus
                    disabled={action.pending()}
                    onChange={({ value }) => { action.clearError(); draft.set(value); }}
                    onSubmit={() => { void submitCreate(); }}
                  />
                  <Button
                    variant="primary"
                    size="sm"
                    label={t("settings-profiles-create")}
                    disabled={!draft().trim() || duplicate()}
                    busy={action.pending()}
                    onPress={() => { void submitCreate(); }}
                  />
                  <Button
                    variant="ghost"
                    size="sm"
                    label={t("settings-profiles-cancel")}
                    disabled={action.pending()}
                    onPress={() => batch(() => { action.clearError(); creating.set(false); })}
                  />
                </View>
                <If when={props.settings?.duplicateProfile !== undefined && active() !== null}>
                  <View class="flex-row flex-wrap items-center gap-2">
                    <Text class="text-(length:--type-xs) text-muted-foreground">{t("settings-profiles-start_from")}</Text>
                    <View class="flex-row items-center gap-1 rounded-lg bg-muted p-0.5">
                      <Button
                        size="sm"
                        variant={!copyActive() ? "secondary" : "ghost"}
                        selected={!copyActive()}
                        class="min-h-0 h-6 rounded-md px-2.5 py-0"
                        label={t("settings-profiles-start_from-defaults")}
                        onPress={() => copyActive.set(false)}
                      />
                      <Button
                        size="sm"
                        variant={copyActive() ? "secondary" : "ghost"}
                        selected={copyActive()}
                        class="min-h-0 h-6 rounded-md px-2.5 py-0"
                        label={t("settings-profiles-start_from-copy", { name: active() ?? "default" })}
                        onPress={() => copyActive.set(true)}
                      />
                    </View>
                  </View>
                </If>
                <If when={duplicate()}>
                  <Text class="text-(length:--type-xs) text-destructive">{t("settings-profiles-error-already_exists")}</Text>
                </If>
                <SettingsError message={action.error()} />
              </View>
            </View>
          </View>
        )}>
          <Button
            testID={`profile-new-${props.kind}`}
            variant="ghost"
            size="sm"
            disabled={!props.settings?.createProfile || action.pending()}
            accessibilityLabel={t(`settings-profiles-new_${props.kind}`)}
            class="min-h-11 w-full justify-start gap-3 rounded-none px-5 py-2.5 hover:bg-secondary/50"
            onPress={beginCreate}
          >
            <View class="size-6 shrink-0 items-center justify-center rounded-full border-2 border-dashed border-input">
              <Icon name="plus" size={13} tone="foreground" />
            </View>
            <Text class="text-(length:--type-sm) font-medium text-foreground">{t(`settings-profiles-new_${props.kind}`)}</Text>
          </Button>
        </If>
      </View>
    </SettingsGroup>
  );
}

export function ProfilesSettings(props: SettingsFormProps) {
  return (
    <View class="gap-6 pb-6">
      <ProfileListSection store={props.store} settings={props.settings} kind="settings" />
      <ProfileListSection store={props.store} settings={props.settings} kind="user" />
      <OfficialConfigImportCard store={props.store} />
    </View>
  );
}

const themeTitles: Record<DangoFbtThemeId, string> = {
  "dango-dark": "Midnight Dango",
  "chocolat-dark": "Chocolat Plum",
  "sakura-dark": "Yozakura",
  "matcha-dark": "Uji Matcha",
  oled: "OLED Black",
  hanami: "Hanami Dango",
  "sakura-light": "Sakura Bloom",
  "matcha-light": "Matcha Latte",
  "chocolat-light": "Chocolat Cream",
  daikazoku: "Dango Daikazoku",
};
const themeList = (Object.keys(DANGOFBT_THEMES) as DangoFbtThemeId[]).map((id) => ({
  id,
  title: themeTitles[id],
  gradient: THEME_SWATCH_GRADIENTS[id],
}));

export function AppearanceSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  const t = props.store.t;
  const localFont = signal<DangoFbtFontId | undefined>(undefined);
  const localFallbackFont = signal<string | undefined>(undefined);
  const fontOptions = computed(() => (Object.keys(DANGOFBT_FONTS) as DangoFbtFontId[]).map((value) => ({
    value,
    title: value === "ui-sans-serif"
      ? t("settings-interface-appearance-font-os_font")
      : value === "poppins"
        ? t("settings-interface-appearance-font-dangofbt_font")
        : value,
  })));
  effect(() => {
    const font = localFont();
    const fallbackFont = localFallbackFont();
    if ((font !== undefined && !form.editable("font")) || (fallbackFont !== undefined && !form.editable("fallbackFont"))) {
      applyDangoFbtTheme(props.store.themeId(), {
        font: font ?? form.value("font"),
        fallbackFont: fallbackFont ?? form.value("fallbackFont"),
        uiScalePercent: form.value("uiScalePercent"),
        locale: props.store.locale(),
      });
    }
  });

  function selectTheme(id: DangoFbtThemeId) {
    form.set("themeId", id, () => props.store.setThemeId(id));
  }

  return (
    <View class="gap-5 pb-6">
      <SettingsGroup>
        <SettingsField
          label={t("settings-general-interface-theme")}
          description={t("settings-general-interface-theme-description")}
          resetControl={(
            <SettingResetButton
              modified={props.store.themeId() !== DEFAULT_THEME_ID}
              disabled={form.pending()}
              label={form.resetLabel()}
              onReset={() => selectTheme(DEFAULT_THEME_ID)}
            />
          )}
          below={(
            <View testID="theme-swatches" class="flex-row flex-wrap items-center gap-3 pt-1">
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
          )}
        />
      </SettingsGroup>
      <SettingsGroup title={t("settings-interface-appearance-text_group")}>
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
          <Select class="w-full sm:w-48" items={fontOptions()} value={localFont() ?? form.value("font") ?? "poppins"}
            accessibilityLabel={t("settings-interface-appearance-font")} disabled={form.pending()}
            onChange={({ value }) => {
              const selected = fontOptions().find((entry) => value === entry.value);
              if (!selected) return;
              if (form.editable("font")) form.set("font", selected.value);
              else localFont.set(selected.value);
            }} />
        </SettingsField>
        <SettingsField
          label={t("settings-interface-appearance-fallback_font")}
          description={t("settings-interface-appearance-fallback_font-description")}
          resetControl={(
            <SettingResetButton
              modified={(localFallbackFont() ?? form.value("fallbackFont") ?? "").trim().length > 0}
              disabled={form.pending()}
              label={form.resetLabel()}
              onReset={() => {
                if (form.editable("fallbackFont")) form.set("fallbackFont", "");
                else localFallbackFont.set("");
              }}
            />
          )}
        >
          <Input
            testID="appearance-fallback-font-input"
            class="w-full max-w-full sm:w-60"
            value={localFallbackFont() ?? form.value("fallbackFont") ?? ""}
            placeholder={t("settings-interface-appearance-fallback_font-placeholder")}
            accessibilityLabel={t("settings-interface-appearance-fallback_font")}
            disabled={form.pending()}
            onChange={({ value }) => {
              if (form.editable("fallbackFont")) form.set("fallbackFont", value);
              else localFallbackFont.set(value);
            }}
          />
        </SettingsField>
        <SettingNumber
          form={form} name="uiScalePercent" format="pt" defaultValue={100}
          label={t("settings-interface-appearance-font_size")}
          description={t("settings-interface-appearance-font_size-description")}
          min={80} max={150} step={5}
        />
      </SettingsGroup>
      <SettingsGroup title={t("settings-interface-appearance-language_group")}>
        <SettingsField label={t("settings-general-interface-lang")} description={t("settings-general-interface-lang-description")}>
          <LocaleSelect class="w-full max-w-full sm:w-48" store={props.store} disabled={form.pending()}
            onSelect={(locale) => form.set("locale", locale, () => props.store.setLocale(locale))} />
        </SettingsField>
        <SettingSelect
          form={form}
          name="dateFormat"
          defaultValue="auto"
          selectClass="w-full max-w-full sm:w-60"
          label={t("settings-interface-appearance-date_format")}
          description={t("settings-interface-appearance-date_format-description")}
          items={DATE_FORMATS.map((fmt) => ({
            value: fmt,
            title: fmt === "auto"
              ? t("settings-interface-appearance-date_format-auto", {
                  sample: formatCalendarParts(2026, 12, 3, "auto", props.store.locale()),
                })
              : `${fmt} (${formatCalendarParts(2026, 12, 3, fmt, props.store.locale())})`,
          }))}
        />
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}

const ERROR_TRACKING_ITEMS = [
  "settings-interface-behavior-error_tracking-collects-errors",
  "settings-interface-behavior-error_tracking-collects-system",
  "settings-interface-behavior-error_tracking-collects-recordings",
  "settings-interface-behavior-error_tracking-collects-usage",
  "settings-interface-behavior-error_tracking-collects-proportions",
] as const;

const SOUND_SLOT_LABELS: Readonly<Record<CustomSoundSlot, string>> = {
  "full-reset": "settings-interface-sounds-slot-full_reset",
  "yaw-reset": "settings-interface-sounds-slot-yaw_reset",
  "mounting-reset": "settings-interface-sounds-slot-mounting_reset",
  countdown: "settings-interface-sounds-slot-countdown",
  "tracking-pause": "settings-interface-sounds-slot-tracking_pause",
  "tracking-play": "settings-interface-sounds-slot-tracking_play",
  chime: "settings-interface-sounds-slot-mew",
};

export function BehaviorSettings(
  props: SettingsFormProps & {
    onPreviewResetSound?: () => void;
    onPreviewSoundSlot?: (slot: CustomSoundSlot) => void;
    androidNotificationPermission?: () => AndroidNotificationPermission;
    onRequestAndroidNotificationPermission?: () => Promise<void>;
    onOpenAndroidNotificationSettings?: () => Promise<void>;
    capabilities?: PlatformCapabilities;
  },
) {
  const form = createSettingsForm(props);
  const t = props.store.t;
  const capabilities = props.capabilities ?? getPlatformCapabilities();
  const notifBusy = signal(false);
  const bvhDraft = signal<string | null>(null);
  const errorDetailsOpen = signal(false);
  const errorReportingConfigured = () => props.settings?.errorReportingConfigured?.() === true;
  const bvhValue = () => bvhDraft() ?? form.value("bvhDirectory") ?? "";
  let prevVolume = untracked(() => form.value("resetVolumePercent"));
  effect(() => {
    const next = form.value("resetVolumePercent");
    if (next !== undefined && prevVolume !== undefined && next !== prevVolume && form.value("resetSounds") !== false) {
      props.onPreviewResetSound?.();
    }
    prevVolume = next;
  });

  function commitBvhDirectory() {
    const next = bvhDraft();
    if (next === null) return;
    bvhDraft.set(null);
    const trimmed = next.trim();
    if (trimmed !== (form.value("bvhDirectory") ?? "")) {
      form.set("bvhDirectory", trimmed);
    }
  }

  function clearBvhDirectory() {
    bvhDraft.set(null);
    if (form.value("bvhDirectory")) {
      form.set("bvhDirectory", "");
    }
  }

  async function browseBvhDirectory() {
    const pick = props.settings?.pickBvhDirectory;
    if (!pick || form.disabled("bvhDirectory")) return;
    await form.run(async () => {
      const picked = await pick();
      if (picked === null) return;
      const trimmed = picked.trim();
      bvhDraft.set(null);
      const save = props.settings?.set;
      if (save && form.value("bvhDirectory") !== trimmed) {
        await save("bvhDirectory", trimmed, props.store.profileEpoch());
      }
    });
  }

  return (
    <View class="gap-5 pb-6">
      <SettingsGroup title={t("settings-interface-notifications")}>
        <If when={capabilities.isAndroid && props.androidNotificationPermission !== undefined}>
          {(() => {
            const permission = () => props.androidNotificationPermission?.() ?? "unknown";
            const statusTone = () =>
              permission() === "granted" ? "success" as const
                : permission() === "denied" ? "destructive" as const
                  : "warning" as const;
            const statusLabel = () =>
              permission() === "granted"
                ? t("android-notification-permission-status-granted")
                : permission() === "denied"
                  ? t("android-notification-permission-status-denied")
                  : t("android-notification-permission-status-default");
            const actionLabel = () =>
              permission() === "default"
                ? t("android-notification-permission-request")
                : t("android-notification-permission-open_settings");
            const runAction = async () => {
              if (notifBusy()) return;
              notifBusy.set(true);
              try {
                if (permission() === "default" && props.onRequestAndroidNotificationPermission) {
                  await props.onRequestAndroidNotificationPermission();
                } else if (props.onOpenAndroidNotificationSettings) {
                  await props.onOpenAndroidNotificationSettings();
                } else if (props.onRequestAndroidNotificationPermission) {
                  await props.onRequestAndroidNotificationPermission();
                }
              } finally {
                notifBusy.set(false);
              }
            };
            return (
              <SettingsField
                label={t("android-notification-permission-title")}
                description={t("android-notification-permission-desc")}
                details={(
                  <View class="flex-row items-center pt-1">
                    <SettingsStatusPill label={statusLabel()} tone={statusTone()} />
                  </View>
                )}
              >
                <Button
                  testID="android-notification-permission-action"
                  size="sm"
                  variant={permission() === "granted" ? "secondary" : "primary"}
                  busy={notifBusy()}
                  label={actionLabel()}
                  onPress={() => { void runAction(); }}
                />
              </SettingsField>
            );
          })()}
        </If>
        <SettingSwitch
          form={form}
          name="resetSounds"
          defaultValue={true}
          label={t("settings-general-interface-feedback_sound")}
          description={t("settings-general-interface-feedback_sound-description")}
        />
        <SettingNumber
          form={form}
          name="resetVolumePercent"
          defaultValue={50}
          label={t("settings-general-interface-feedback_sound-volume")}
          description={t("settings-general-interface-feedback_sound-volume-description")}
          min={0}
          max={100}
          step={10}
          disabled={!form.value("resetSounds")}
        />
        <SettingSwitch
          form={form}
          name="connectedTrackersWarning"
          defaultValue={true}
          label={t("settings-general-interface-connected_trackers_warning")}
          description={t("settings-general-interface-connected_trackers_warning-description")}
        />
        <If when={props.settings?.pickAndSetCustomSound}>
          <SettingsField
            label={t("settings-interface-sounds-custom_title")}
            description={t("settings-interface-sounds-custom_description")}
            below={(
              <View testID="custom-feedback-sounds-list" class="gap-1.5">
                <Each of={CUSTOM_SOUND_SLOTS} key={(slot) => slot}>
                  {(slot) => {
                    const customName = () => props.settings?.customSounds?.()?.[slot()];
                    return (
                      <View class="flex-row flex-wrap items-center justify-between gap-2 rounded-md border border-border bg-muted/40 px-2.5 py-1.5">
                        <View class="min-w-0 flex-1">
                          <Text class="text-(length:--type-xs) font-medium text-foreground">
                            {t(SOUND_SLOT_LABELS[slot()])}
                          </Text>
                          <Text style={{ numberOfLines: 1 }} class="truncate text-(length:--type-xs) text-muted-foreground">
                            {customName() ?? t("settings-interface-sounds-default")}
                          </Text>
                        </View>
                        <View class="flex-row items-center gap-1">
                          <If when={props.onPreviewSoundSlot}>
                            <IconButton
                              testID={`custom-sound-preview-${slot()}`}
                              size="sm"
                              icon="play"
                              accessibilityLabel={t("settings-interface-sounds-preview")}
                              disabled={form.pending()}
                              onPress={() => props.onPreviewSoundSlot?.(slot())}
                            />
                          </If>
                          <Button
                            testID={`custom-sound-pick-${slot()}`}
                            size="sm"
                            variant="secondary"
                            label={t("settings-interface-sounds-choose")}
                            disabled={form.pending()}
                            onPress={() => {
                              const pick = props.settings?.pickAndSetCustomSound;
                              if (pick) void form.run(() => pick(slot()));
                            }}
                          />
                          <If when={customName() !== undefined && props.settings?.clearCustomSound}>
                            <Button
                              testID={`custom-sound-reset-${slot()}`}
                              size="sm"
                              variant="ghost"
                              label={t("settings-interface-sounds-reset")}
                              disabled={form.pending()}
                              onPress={() => {
                                const clear = props.settings?.clearCustomSound;
                                if (clear) void form.run(() => clear(slot()));
                              }}
                            />
                          </If>
                        </View>
                      </View>
                    );
                  }}
                </Each>
              </View>
            )}
          />
        </If>
      </SettingsGroup>
      <If when={capabilities.desktopLifecycle} else={(
        <SettingsGroup title={t("settings-interface-behavior-bvh_directory")}>
          <SettingsField
            label={t("settings-interface-behavior-bvh_directory")}
            description={t("settings-interface-behavior-bvh_directory-description")}
            resetControl={(
              <SettingResetButton
                modified={Boolean(form.value("bvhDirectory"))}
                disabled={form.disabled("bvhDirectory")}
                label={form.resetLabel()}
                onReset={clearBvhDirectory}
              />
            )}
            below={(
              <View class="flex-row flex-wrap items-center gap-2 pt-1">
                <Input
                  testID="behavior-bvh-directory-input"
                  class="min-w-48 flex-1"
                  value={bvhValue()}
                  placeholder={t("settings-interface-behavior-bvh_directory-placeholder")}
                  accessibilityLabel={t("settings-interface-behavior-bvh_directory-label")}
                  autoCapitalize="none"
                  autoCorrect={false}
                  returnKeyType="done"
                  disabled={form.disabled("bvhDirectory")}
                  onChange={({ value }) => bvhDraft.set(value)}
                  onSubmit={commitBvhDirectory}
                  onBlur={commitBvhDirectory}
                />
                <If when={Boolean(bvhValue())}>
                  <Button
                    testID="behavior-bvh-directory-clear"
                    variant="ghost"
                    size="sm"
                    label={t("settings-interface-behavior-bvh_directory-clear")}
                    disabled={form.disabled("bvhDirectory")}
                    onPress={clearBvhDirectory}
                  />
                </If>
              </View>
            )}
          />
        </SettingsGroup>
      )}>
        <SettingsGroup title={t("settings-interface-behavior-desktop_group")}>
          <SettingSelect
            form={form}
            name="closeBehavior"
            defaultValue="ask"
            label={t("settings-interface-behavior-close_behavior")}
            description={t("settings-interface-behavior-close_behavior-description")}
            items={[
              { value: "ask", title: t("settings-interface-behavior-close_behavior-ask") },
              { value: "minimize", title: t("settings-interface-behavior-close_behavior-minimize") },
              { value: "quit", title: t("settings-interface-behavior-close_behavior-quit") },
            ]}
          />
          <SettingSwitch
            form={form}
            name="gamepadNavigation"
            defaultValue={true}
            label={t("settings-interface-behavior-gamepad_navigation")}
            description={t("settings-interface-behavior-gamepad_navigation-description")}
          />
          <SettingSwitch
            form={form}
            name="startOnBoot"
            defaultValue={false}
            label={t("settings-interface-behavior-start_on_boot")}
          />
          <If when={props.settings?.steamvrLifecycleSupported?.() !== false}>
            <SettingSwitch
              form={form}
              name="startWithSteamVr"
              defaultValue={false}
              label={t("settings-interface-behavior-start_with_steamvr")}
              description={t("settings-interface-behavior-start_with_steamvr-description")}
            />
            <SettingSwitch
              form={form}
              name="closeWithSteamVr"
              defaultValue={false}
              label={t("settings-interface-behavior-close_with_steamvr")}
              description={t("settings-interface-behavior-close_with_steamvr-description")}
            />
          </If>
          <If when={supportsSteamVrOutputs(capabilities)}>
            <SettingSwitch
              form={form}
              name="steamVrOverlay"
              defaultValue={false}
              label={t("settings-interface-behavior-steamvr_overlay")}
              description={t("settings-interface-behavior-steamvr_overlay-description")}
            />
            <If when={form.value("steamVrOverlay")}>
              <SettingSwitch
                form={form}
                name="steamVrTrackerAlerts"
                defaultValue={true}
                label={t("settings-interface-behavior-steamvr_tracker_alerts")}
                description={t("settings-interface-behavior-steamvr_tracker_alerts-description")}
              />
              <If when={form.value("steamVrTrackerAlerts")}>
                <SettingSwitch
                  form={form}
                  name="steamVrHidTrackerAlerts"
                  defaultValue={false}
                  label={t("settings-interface-behavior-steamvr_hid_tracker_alerts")}
                />
              </If>
              <SettingSwitch
                form={form}
                name="steamVrLowBatteryAlerts"
                defaultValue={true}
                label={t("settings-interface-behavior-steamvr_low_battery_alerts")}
              />
            </If>
            <SettingSwitch
              form={form}
              name="steamVrCalibrationGuide"
              defaultValue={true}
              label={t("settings-interface-behavior-steamvr_calibration_guide")}
              description={t("settings-interface-behavior-steamvr_calibration_guide-description")}
            />
          </If>
          <SettingSwitch
            form={form}
            name="discordPresence"
            defaultValue={false}
            label={t("settings-general-interface-discord_presence")}
            description={t("settings-general-interface-discord_presence-description")}
          />
          <SettingsField
            label={t("settings-interface-behavior-bvh_directory")}
            description={t("settings-interface-behavior-bvh_directory-description")}
            resetControl={(
              <SettingResetButton
                modified={Boolean(form.value("bvhDirectory"))}
                disabled={form.disabled("bvhDirectory")}
                label={form.resetLabel()}
                onReset={clearBvhDirectory}
              />
            )}
            below={(
              <View class="flex-row flex-wrap items-center gap-2 pt-1">
                <Input
                  testID="behavior-bvh-directory-input"
                  class="min-w-48 flex-1"
                  value={bvhValue()}
                  placeholder={t("settings-interface-behavior-bvh_directory-placeholder")}
                  accessibilityLabel={t("settings-interface-behavior-bvh_directory-label")}
                  autoCapitalize="none"
                  autoCorrect={false}
                  returnKeyType="done"
                  disabled={form.disabled("bvhDirectory")}
                  onChange={({ value }) => bvhDraft.set(value)}
                  onSubmit={commitBvhDirectory}
                  onBlur={commitBvhDirectory}
                />
                <Button
                  testID="behavior-bvh-directory-browse"
                  variant="secondary"
                  size="sm"
                  label={t("settings-interface-behavior-bvh_directory-browse")}
                  disabled={!props.settings?.pickBvhDirectory || form.disabled("bvhDirectory")}
                  onPress={() => { void browseBvhDirectory(); }}
                />
                <If when={Boolean(bvhValue())}>
                  <Button
                    testID="behavior-bvh-directory-clear"
                    variant="ghost"
                    size="sm"
                    label={t("settings-interface-behavior-bvh_directory-clear")}
                    disabled={form.disabled("bvhDirectory")}
                    onPress={clearBvhDirectory}
                  />
                </If>
              </View>
            )}
          />
        </SettingsGroup>
      </If>
      <SettingsGroup title={t("settings-interface-behavior-performance")}>
        <SettingsField
          label={t("settings-interface-behavior-fast_mode")}
          description={t("settings-interface-behavior-fast_mode-description")}
          resetControl={(
            <SettingResetButton
              modified={!props.store.fastMode()}
              disabled={form.pending()}
              label={form.resetLabel()}
              onReset={() => form.set("fastMode", true, () => props.store.setFastMode(true))}
            />
          )}
        >
          <Switch
            accessibilityLabel={t("settings-interface-behavior-fast_mode")}
            checked={props.store.fastMode()}
            disabled={form.pending()}
            onChange={({ checked }) => {
              form.set("fastMode", checked, () => props.store.setFastMode(checked));
            }}
          />
        </SettingsField>
      </SettingsGroup>
      <SettingsGroup title={t("settings-interface-behavior-privacy_group")}>
        <If
          when={errorReportingConfigured()}
          else={(
            <SettingsField
              disabled={true}
              label={t("settings-interface-behavior-error_tracking-label")}
              description={t("settings-interface-behavior-error_tracking-unconfigured")}
            >
              <Switch
                accessibilityLabel={t("settings-interface-behavior-error_tracking-label")}
                checked={false}
                disabled={true}
              />
            </SettingsField>
          )}
        >
          <SettingSwitch
            form={form}
            name="errorReportingConsent"
            defaultValue={false}
            label={t("settings-interface-behavior-error_tracking-label")}
            description={t("settings-interface-behavior-error_tracking-summary")}
          />
          <View class="border-t border-border/60 px-1 py-1.5">
            <Collapsible
              open={errorDetailsOpen()}
              onOpenChange={({ open }) => errorDetailsOpen.set(open)}
              label={t("settings-interface-behavior-error_tracking-details")}
            >
              <RichLocalizedText
                class="text-(length:--type-xs) leading-relaxed text-foreground"
                spans={props.store.tRich("settings-interface-behavior-error_tracking-no_personal_data")}
              />
              <Text class="text-(length:--type-xs) font-medium text-muted-foreground">
                {t("settings-interface-behavior-error_tracking-collects")}
              </Text>
              <View class="gap-1.5 ps-1">
                <Each of={ERROR_TRACKING_ITEMS} key={(key) => key}>
                  {(key) => (
                    <View class="flex-row items-center gap-2">
                      <View class="size-1.5 shrink-0 rounded-full bg-muted-foreground" />
                      <Text class="min-w-0 flex-1 text-(length:--type-xs) text-muted-foreground">{t(key())}</Text>
                    </View>
                  )}
                </Each>
              </View>
              <Text class="text-(length:--type-xs) leading-relaxed text-muted-foreground">
                {t("settings-interface-behavior-error_tracking-footer")}
              </Text>
            </Collapsible>
          </View>
        </If>
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}

const trackerDisplays = [{ value: "assigned", label: "settings-home-trackers-assigned" }, { value: "all", label: "settings-home-trackers-all" }] as const;
const TRACKER_INFO_SETTINGS = [
  { key: "showBatteryVoltage", label: "settings-home-tracker_display-battery_voltage", defaultValue: true },
  { key: "showNumericSignal", label: "settings-home-tracker_display-numeric_signal", defaultValue: true },
  { key: "showMountingAngle", label: "tracker-mounting-angle", defaultValue: true },
  { key: "showTrackerStatusDetails", label: "settings-home-tracker_display-status_details", defaultValue: false },
] as const;
const TABLE_COLUMN_SETTINGS: readonly {
  readonly columnId: HomeTableDataColumnId;
  readonly key: SettingKey<boolean>;
  readonly labelKey: string;
  readonly defaultValue: boolean;
}[] = [
  { columnId: "type", key: "colType", labelKey: "tracker-table-column-type", defaultValue: false },
  { columnId: "battery", key: "colBattery", labelKey: "tracker-table-column-battery", defaultValue: true },
  { columnId: "ping", key: "colPing", labelKey: "tracker-table-column-ping", defaultValue: true },
  { columnId: "tps", key: "colTps", labelKey: "tracker-table-column-tps", defaultValue: true },
  { columnId: "rotation", key: "colRotation", labelKey: "tracker-table-column-rotation", defaultValue: true },
  { columnId: "temperature", key: "colTemperature", labelKey: "tracker-table-column-temperature", defaultValue: true },
  { columnId: "linearAcceleration", key: "colLinearAcceleration", labelKey: "tracker-table-column-linear-acceleration", defaultValue: true },
  { columnId: "position", key: "colPosition", labelKey: "tracker-table-column-position", defaultValue: false },
  { columnId: "continuousCalibration", key: "colContinuousCalibration", labelKey: "tracker-table-column-continuous_calibration", defaultValue: true },
  { columnId: "url", key: "colUrl", labelKey: "tracker-table-column-url", defaultValue: false },
  { columnId: "pairingId", key: "colPairingId", labelKey: "tracker-table-column-pairing_id", defaultValue: false },
];
const TABLE_COLUMN_BY_ID = Object.fromEntries(TABLE_COLUMN_SETTINGS.map((col) => [col.columnId, col])) as Record<
  HomeTableDataColumnId,
  (typeof TABLE_COLUMN_SETTINGS)[number]
>;

export function HomeSettings(props: SettingsFormProps) {
  const form = createSettingsForm(props);
  const t = props.store.t;
  const defaultLayout = defaultHomeLayout();
  const layout = () => form.value("homeLayout") ?? defaultLayout;
  const skeletonModeItems = computed(() => [
    { value: "mesh", title: t("settings-interface-behavior-skeleton_mesh-mesh") },
    { value: "lines", title: t("settings-interface-behavior-skeleton_mesh-lines") },
  ]);
  const orderedColumnSettings = computed(() =>
    parseHomeTableColumnOrder(form.value("homeTableColumnOrder")).map((id) => TABLE_COLUMN_BY_ID[id]),
  );
  const columnsModified = computed(() =>
    (form.value("homeTableColumnWidths") ?? "") !== ""
    || (form.value("homeTableColumnOrder") ?? "") !== ""
    || TABLE_COLUMN_SETTINGS.some(({ key, defaultValue }) => {
      const val = form.value(key);
      return val !== undefined && val !== defaultValue;
    }),
  );
  const trackerInfoModified = computed(() =>
    TRACKER_INFO_SETTINGS.some(({ key, defaultValue }) => (form.value(key) ?? defaultValue) !== defaultValue),
  );

  function moveColumn(id: HomeTableDataColumnId, delta: -1 | 1) {
    const order = [...parseHomeTableColumnOrder(form.value("homeTableColumnOrder"))];
    const index = order.indexOf(id);
    const targetIndex = index + delta;
    if (index === -1 || targetIndex < 0 || targetIndex >= order.length) return;
    [order[index], order[targetIndex]] = [order[targetIndex], order[index]];
    form.set("homeTableColumnOrder", serializeHomeTableColumnOrder(order));
  }

  function resetAllColumns() {
    const save = props.settings?.set;
    if (!save) return;
    const epoch = props.store.profileEpoch();
    void form.run(async () => {
      for (const { key, defaultValue } of TABLE_COLUMN_SETTINGS) {
        if (form.value(key) !== defaultValue) await save(key, defaultValue, epoch);
      }
      if ((form.value("homeTableColumnWidths") ?? "") !== "") {
        await save("homeTableColumnWidths", "", epoch);
      }
      if ((form.value("homeTableColumnOrder") ?? "") !== "") {
        await save("homeTableColumnOrder", "", epoch);
      }
    });
  }

  function resetTrackerInfo() {
    const save = props.settings?.set;
    if (!save) return;
    const epoch = props.store.profileEpoch();
    void form.run(async () => {
      for (const { key, defaultValue } of TRACKER_INFO_SETTINGS) {
        if (form.value(key) !== defaultValue) await save(key, defaultValue, epoch);
      }
    });
  }

  return (
    <View class="gap-5 pb-6">
      <SettingsGroup>
        <SettingsField
          label={t("settings-home-list-layout")}
          description={t("settings-home-list-layout-desc")}
          resetControl={(
            <SettingResetButton
              modified={layout() !== defaultLayout} disabled={form.disabled("homeLayout")}
              label={form.resetLabel()} onReset={() => form.set("homeLayout", defaultLayout)}
            />
          )}
          below={(
            <View class="flex-row flex-wrap gap-3 pt-1">
              <Button
                testID="home-layout-cards"
                variant="ghost"
                selected={layout() === "cards"}
                disabled={form.disabled("homeLayout")}
                accessibilityLabel={t("settings-home-list-layout-grid")}
                class={layout() === "cards"
                  ? "min-w-36 flex-1 max-w-48 flex-col items-stretch gap-2 rounded-xl border-2 border-ring bg-accent/25 p-3"
                  : "min-w-36 flex-1 max-w-48 flex-col items-stretch gap-2 rounded-xl border border-border bg-background/40 p-3"}
                onPress={() => form.set("homeLayout", "cards")}
              >
                <Text class="text-(length:--type-sm) font-medium text-foreground">{t("settings-home-list-layout-grid")}</Text>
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
                  ? "min-w-36 flex-1 max-w-48 flex-col items-stretch gap-2 rounded-xl border-2 border-ring bg-accent/25 p-3"
                  : "min-w-36 flex-1 max-w-48 flex-col items-stretch gap-2 rounded-xl border border-border bg-background/40 p-3"}
                onPress={() => form.set("homeLayout", "table")}
              >
                <Text class="text-(length:--type-sm) font-medium text-foreground">{t("settings-home-list-layout-table")}</Text>
                <View class="h-px bg-border" />
                <View class="gap-1.5 py-1">
                  <View class="h-2.5 rounded bg-secondary" />
                  <View class="h-2.5 rounded bg-secondary" />
                  <View class="h-2.5 rounded bg-secondary" />
                  <View class="h-2.5 rounded bg-secondary" />
                </View>
              </Button>
            </View>
          )}
        />
        <SettingsField
          label={t("settings-home-table_columns")}
          description={t("settings-home-table_columns-desc")}
          resetControl={(
            <SettingResetButton
              modified={columnsModified()} disabled={form.pending()}
              label={form.resetLabel()} onReset={resetAllColumns}
            />
          )}
          below={(
            <View class="gap-1.5 pt-1">
              <Each of={orderedColumnSettings()} key={(col) => col.columnId}>
                {(col, index) => (
                  <View class="flex-row items-center gap-2 rounded-lg bg-secondary/45 px-3 py-1.5">
                    <View class="flex-row items-center gap-0.5">
                      <IconButton
                        testID={`home-col-move-up-${col().columnId}`}
                        size="sm"
                        icon="chevron-up"
                        accessibilityLabel={t("settings-home-table_columns-move_up", { column: t(col().labelKey) })}
                        disabled={index() === 0 || form.disabled("homeTableColumnOrder")}
                        onPress={() => moveColumn(col().columnId, -1)}
                      />
                      <IconButton
                        testID={`home-col-move-down-${col().columnId}`}
                        size="sm"
                        icon="chevron-down"
                        accessibilityLabel={t("settings-home-table_columns-move_down", { column: t(col().labelKey) })}
                        disabled={index() === orderedColumnSettings().length - 1 || form.disabled("homeTableColumnOrder")}
                        onPress={() => moveColumn(col().columnId, 1)}
                      />
                    </View>
                    <Text class="min-w-0 flex-1 text-(length:--type-xs) font-medium text-foreground">{t(col().labelKey)}</Text>
                    <Switch
                      size="sm"
                      accessibilityLabel={t(col().labelKey)}
                      checked={form.value(col().key) ?? col().defaultValue}
                      disabled={form.disabled(col().key)}
                      onChange={({ checked }) => form.set(col().key, checked)}
                    />
                  </View>
                )}
              </Each>
            </View>
          )}
        />
      </SettingsGroup>
      <SettingsGroup title={t("settings-home-display_group")}>
        <If when={!getPlatformCapabilities().isMobile}>
          <SettingSwitch
            form={form}
            name="homeSidebarVisible"
            defaultValue={true}
            label={t("settings-home-sidebar")}
            description={t("settings-home-sidebar-desc")}
          />
        </If>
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
            class="w-full sm:w-48"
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
        <SettingsField
          label={t("settings-home-tracker_display")}
          description={t("settings-home-tracker_display-desc")}
          resetControl={(
            <SettingResetButton
              modified={trackerInfoModified()} disabled={form.pending()}
              label={form.resetLabel()}
              onReset={resetTrackerInfo}
            />
          )}
          below={(
            <View class="grid grid-cols-1 gap-2 pt-1 sm:grid-cols-2">
              <Each of={TRACKER_INFO_SETTINGS}>
                {(item) => (
                  <View class="flex-row items-center justify-between gap-2 rounded-lg bg-secondary/45 px-3 py-1.5">
                    <Text class="min-w-0 flex-1 text-(length:--type-xs) font-medium text-foreground">{t(item().label)}</Text>
                    <Switch
                      testID={`home-info-${item().key}`}
                      size="sm"
                      accessibilityLabel={t(item().label)}
                      checked={form.value(item().key) ?? item().defaultValue}
                      disabled={form.disabled(item().key)}
                      onChange={({ checked }) => form.set(item().key, checked)}
                    />
                  </View>
                )}
              </Each>
            </View>
          )}
        />
      </SettingsGroup>
      <SettingsError message={form.error()} />
    </View>
  );
}

const checklistItems = Object.entries(CHECKLIST_STEPS).filter(
  ([, id]) => id !== CHECKLIST_STEPS.UNKNOWN && id !== CHECKLIST_STEPS.CONTINUOUS_CALIBRATION_CONFIGURED,
);

export function ChecklistSettings(props: SettingsFormProps) {
  const action = createAction();
  const t = props.store.t;
  const caps = getPlatformCapabilities();
  const visibleChecklistItems = checklistItems.filter(([, id]) => {
    if (!caps.steamvr && (id === CHECKLIST_STEPS.STEAMVR_HANDS_ENABLED || id === CHECKLIST_STEPS.VRCHAT_SETTINGS)) {
      return false;
    }
    if (caps.isMobile && id === CHECKLIST_STEPS.NETWORK_PROFILE_PUBLIC) {
      return false;
    }
    return true;
  });
  const muted = computed(() => new Set(props.settings?.mutedChecklist?.()));
  return (
    <View class="gap-5 pb-6">
      <SettingsGroup
        title={t("settings-tracking_checklist-active_steps")}
        description={t("settings-tracking_checklist-active_steps-desc")}
      >
        <Each of={visibleChecklistItems} key={(entry) => entry[1]}>
          {(entry) => {
            const label = () => t(`tracking_checklist-${entry()[0]}`);
            const isMuted = () => muted().has(entry()[1]);
            const isDisabled = () => !props.settings?.setChecklistMuted || !props.settings.mutedChecklist || action.pending();
            return (
              <SettingsField
                inlineControl
                label={label()}
                resetControl={(
                  <SettingResetButton
                    modified={isMuted()}
                    disabled={isDisabled()}
                    label={t("settings-reset_default")}
                    onReset={() => {
                      const command = props.settings?.setChecklistMuted;
                      if (command) void action.run(() => command(entry()[1], false));
                    }}
                  />
                )}
              >
                <Switch
                  accessibilityLabel={label()}
                  checked={!isMuted()}
                  disabled={isDisabled()}
                  onChange={({ checked }) => {
                    const command = props.settings?.setChecklistMuted;
                    const step = entry()[1];
                    if (command) void action.run(() => command(step, !checked));
                  }}
                />
              </SettingsField>
            );
          }}
        </Each>
      </SettingsGroup>
      <SettingsError message={action.error()} />
    </View>
  );
}

const DEFAULT_SHORTCUTS: Readonly<Record<string, { readonly keys: readonly string[]; readonly delayMs: number }>> = {
  FULL_RESET: { keys: ["CTRL", "ALT", "SHIFT", "Y"], delayMs: 0 },
  YAW_RESET: { keys: ["CTRL", "ALT", "SHIFT", "U"], delayMs: 0 },
  MOUNTING_RESET: { keys: ["CTRL", "ALT", "SHIFT", "I"], delayMs: 0 },
  FEET_MOUNTING_RESET: { keys: ["CTRL", "ALT", "SHIFT", "P"], delayMs: 0 },
  PAUSE_TRACKING: { keys: ["CTRL", "ALT", "SHIFT", "O"], delayMs: 0 },
};

function sameKeyChord(a: readonly string[], b: readonly string[]): boolean {
  if (a.length !== b.length) return false;
  const setB = new Set(b);
  return a.every((k) => setB.has(k));
}

function isShortcutModified(shortcut: Shortcut): boolean {
  const def = DEFAULT_SHORTCUTS[shortcut.id];
  if (!def) return false;
  return shortcut.delayMs !== def.delayMs || !sameKeyChord(shortcut.keys, def.keys);
}

function formatDelaySeconds(delayMs: number): string {
  const secs = Number((delayMs / 1000).toFixed(2));
  return `${secs}s`;
}

function KeycapList(props: { keys: readonly string[]; unboundLabel: string }) {
  return (
    <If when={props.keys.length > 0} else={(
      <View class="flex-row items-center justify-center gap-2 rounded-xl border border-dashed border-border bg-muted/60 px-3.5 py-1.5">
        <Icon name="record" size={14} tone="muted-foreground" />
        <Text class="text-(length:--type-xs) font-medium text-muted-foreground">{props.unboundLabel}</Text>
      </View>
    )}>
      <View class="flex-row flex-wrap items-center justify-center gap-1.5">
        <Each of={props.keys}>
          {(key, idx) => (
            <View class="flex-row items-center gap-1.5">
              <View class="min-w-9 items-center justify-center rounded-lg border border-border bg-muted px-2.5 py-1">
                <Text class="font-mono text-(length:--type-xs) font-semibold text-foreground">{key()}</Text>
              </View>
              <If when={idx() < props.keys.length - 1}>
                <Text class="text-(length:--type-xs) font-bold text-muted-foreground">+</Text>
              </If>
            </View>
          )}
        </Each>
      </View>
    </If>
  );
}

function ShortcutRecorder(props: Required<SettingsFormProps> & { shortcut: Shortcut; onClose: () => void }) {
  const action = createAction();
  const keys = signal(props.shortcut.keys);
  const armed = signal(true);
  const keyError = signal<string | null>(null);
  let keyTarget: ViewRef | undefined;
  const onRecording = props.settings.setShortcutRecording;
  onRecording?.(true);
  if (onRecording) cleanup(() => onRecording(false));

  function save() {
    const set = props.settings.setShortcut;
    if (!set) return;
    const signature = [...keys()].sort().join("+");
    const duplicate = signature && props.settings.shortcuts?.().find((shortcut) =>
      shortcut.id !== props.shortcut.id && [...shortcut.keys].sort().join("+") === signature);
    if (duplicate) {
      keyError.set(props.store.t("settings-keybinds-already-assigned", { name: duplicate.label }));
      return;
    }
    const next = { ...props.shortcut, keys: keys() };
    void action.run(() => set(next)).then((ok) => { if (ok) props.onClose(); });
  }

  return (
    <Dialog
      class="max-w-md"
      accessibilityLabel={`${props.store.t("settings-keybinds-recorder-modal-title")} ${props.shortcut.label}`}
      onOpenChange={({ open }) => { if (!open) props.onClose(); }}
    >
      <View class="gap-1">
        <Text class="text-(length:--type-xs) text-muted-foreground">{props.store.t("settings-keybinds-recorder-modal-title")}</Text>
        <Text role="header" class="text-(length:--type-base) font-semibold text-foreground">{props.shortcut.label}</Text>
      </View>
      <View
        ref={(view) => {
          keyTarget = view;
          view?.focus();
        }}
        focusable
        captureKeys={armed() ? "all" : "none"}
        class={`min-h-20 items-center justify-center gap-2 rounded-xl border-2 p-4 ${
          armed() ? "border-ring bg-muted" : "border-border bg-muted/60"
        }`}
        onBlur={() => armed.set(false)}
        onKeyDown={(event) => {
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
        }}
      >
        <KeycapList keys={keys()} unboundLabel={props.store.t("settings-keybinds-unbound")} />
        <If when={armed()}>
          <Text class="text-(length:--type-xs) text-muted-foreground">{props.store.t("settings-keybinds-recorder-hint-recording")}</Text>
        </If>
      </View>
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <View class="flex-row flex-wrap gap-2">
          <Button
            size="sm"
            variant="secondary"
            icon="record"
            label={props.store.t("settings-keybinds-record")}
            disabled={action.pending()}
            onPress={() => {
              keyError.set(null);
              armed.set(true);
              keyTarget?.focus();
            }}
          />
          <Button
            size="sm"
            variant="ghost"
            label={props.store.t("settings-keybinds-recorder-modal-unbind-button")}
            disabled={action.pending() || keys().length === 0}
            onPress={() => batch(() => { keys.set([]); keyError.set(null); })}
          />
        </View>
        <View class="flex-row items-center gap-2">
          <Button
            size="sm"
            variant="ghost"
            label={props.store.t("settings-keybinds-recorder-modal-cancel-button")}
            disabled={action.pending()}
            onPress={() => props.onClose()}
          />
          <Button
            size="sm"
            variant="primary"
            label={props.store.t("settings-keybinds-recorder-modal-done-button")}
            busy={action.pending()}
            onPress={save}
          />
        </View>
      </View>
      <SettingsError message={keyError() ?? action.error()} />
    </Dialog>
  );
}

export function KeybindSettings(props: SettingsFormProps) {
  const action = createAction();
  const editing = signal<Shortcut | null>(null);
  const t = props.store.t;
  const available = () => platform.desktop && !!props.settings?.shortcuts && !!props.settings.setShortcut;
  const shortcuts = () => props.settings?.shortcuts?.() ?? [];
  const anyModified = computed(() => shortcuts().some(isShortcutModified));

  function stepDelay(shortcut: Shortcut, deltaMs: number) {
    const set = props.settings?.setShortcut;
    if (!set || action.pending()) return;
    const clampedMs = Math.min(10_000, Math.max(0, Math.round((shortcut.delayMs + deltaMs) / 100) * 100));
    if (clampedMs === shortcut.delayMs) return;
    void action.run(() => set({ ...shortcut, delayMs: clampedMs }));
  }

  function resetSingle(shortcut: Shortcut) {
    const set = props.settings?.setShortcut;
    const def = DEFAULT_SHORTCUTS[shortcut.id];
    if (!set || !def || !isShortcutModified(shortcut) || action.pending()) return;
    void action.run(() => set({ ...shortcut, keys: [...def.keys], delayMs: def.delayMs }));
  }

  function resetAll() {
    const set = props.settings?.setShortcut;
    if (!set || !anyModified() || action.pending()) return;
    const modified = shortcuts().filter(isShortcutModified);
    void action.run(async () => {
      for (const sc of modified) {
        const def = DEFAULT_SHORTCUTS[sc.id];
        if (def) await set({ ...sc, keys: [...def.keys], delayMs: def.delayMs });
      }
    });
  }

  return (
    <View class="gap-4 pb-6">
      <Text class="max-w-3xl text-(length:--type-sm) leading-relaxed text-muted-foreground">{t("settings-keybinds-description")}</Text>

      <If when={available()} else={(
        <View class="flex-row items-center gap-3 rounded-xl border border-destructive/40 bg-destructive/15 px-4 py-3">
          <Icon name="alert-triangle" size={18} tone="destructive" />
          <Text class="min-w-0 flex-1 text-(length:--type-sm) text-foreground">{t("settings-keybinds-unsupported-description")}</Text>
        </View>
      )}>
        <SettingsGroup>
          <View class="flex-row items-center gap-3 border-b border-border px-4 py-3">
            <Text class="w-52 shrink-0 ps-9 text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">
              {t("keybind_config-keybind_name")}
            </Text>
            <Text class="min-w-0 flex-1 text-center text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">
              {t("keybind_config-keybind_value")}
            </Text>
            <Text class="w-36 shrink-0 text-end text-(length:--type-xs) font-bold uppercase tracking-wider text-muted-foreground">
              {t("keybind_config-keybind_delay")}
            </Text>
          </View>
          <If when={shortcuts().length === 0}>
            <Text class="px-4 py-3 text-(length:--type-sm) text-muted-foreground">{t("settings-keybinds-empty")}</Text>
          </If>
          <Each of={shortcuts()} key={(shortcut) => shortcut.id}>
            {(shortcut, idx) => {
              const modified = () => isShortcutModified(shortcut());
              return (
                <View
                  testID={`keybind-row-${shortcut().id}`}
                  class={`flex-row flex-wrap items-center gap-3 px-4 py-3 ${idx() > 0 ? "border-t border-border/60" : ""}`}
                >
                  <View class="w-52 shrink-0 flex-row items-center gap-2.5">
                    <SettingResetButton
                      modified={modified()}
                      disabled={action.pending()}
                      label={t("settings-keybinds-reset-single")}
                      onReset={() => resetSingle(shortcut())}
                    />
                    <Text style={{ numberOfLines: 1 }} class="min-w-0 flex-1 truncate text-(length:--type-sm) font-semibold text-foreground">
                      {shortcut().label}
                    </Text>
                  </View>

                  <View class="min-w-44 flex-1 items-center justify-center">
                    <Button
                      testID={`keybind-record-${shortcut().id}`}
                      variant="ghost"
                      size="sm"
                      disabled={action.pending()}
                      accessibilityLabel={`${t("settings-keybinds-change-shortcut")}: ${shortcut().label}`}
                      tooltip={<Tooltip label={t("settings-keybinds-change-shortcut")} />}
                      class="h-auto rounded-xl px-2 py-1 hover:bg-secondary/60"
                      onPress={() => editing.set(shortcut())}
                    >
                      <KeycapList keys={shortcut().keys} unboundLabel={t("settings-keybinds-click-to-record")} />
                    </Button>
                  </View>

                  <View class="w-36 shrink-0 items-end">
                    <View class="h-8 w-32 flex-row items-center justify-between rounded-lg border border-border bg-secondary/60 px-1">
                      <IconButton
                        size="sm"
                        icon="minus"
                        accessibilityLabel={`${shortcut().label} delay -`}
                        disabled={action.pending() || shortcut().delayMs <= 0}
                        onPress={() => stepDelay(shortcut(), -200)}
                      />
                      <Text style={{ numberOfLines: 1 }} class="px-1.5 text-(length:--type-xs) font-medium tabular-nums text-foreground">
                        {formatDelaySeconds(shortcut().delayMs)}
                      </Text>
                      <IconButton
                        size="sm"
                        icon="plus"
                        accessibilityLabel={`${shortcut().label} delay +`}
                        disabled={action.pending() || shortcut().delayMs >= 10_000}
                        onPress={() => stepDelay(shortcut(), 200)}
                      />
                    </View>
                  </View>
                </View>
              );
            }}
          </Each>
        </SettingsGroup>

        <View class="flex-row justify-end">
          <Button
            testID="keybinds-reset-all"
            variant="secondary"
            size="sm"
            icon="rotate-ccw"
            label={t("settings-keybinds_reset-all-button")}
            disabled={!anyModified() || action.pending()}
            onPress={resetAll}
          />
        </View>

        <If when={editing()}>
          {(shortcut) => (
            <ShortcutRecorder
              store={props.store}
              shortcut={shortcut()}
              settings={props.settings!}
              onClose={() => editing.set(null)}
            />
          )}
        </If>
      </If>

      <SettingsError message={action.error()} />
    </View>
  );
}
