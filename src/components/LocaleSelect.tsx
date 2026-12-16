import { computed } from "nsh";
import type { EngineStore } from "../store";
import { Select, type SelectProps } from "../ui";

const localeNames: Readonly<Record<string, string>> = {
  ar: "العربية", cs: "Čeština", da: "Dansk", de: "Deutsch", el: "Ελληνικά",
  en: "English", "en-x-owo": "OwO English", "es-419": "Español (Latinoamérica)", "es-ES": "Español (España)",
  et: "Eesti", fi: "Suomi", fr: "Français", he: "עברית", "hr-HR": "Hrvatski", it: "Italiano",
  ja: "日本語", ko: "한국어", lt: "Lietuvių", "nb-NO": "Norsk bokmål", nl: "Nederlands", pl: "Polski",
  "pt-BR": "Português (Brasil)", ru: "Русский", "sv-SE": "Svenska", th: "ไทย", tr: "Türkçe",
  uk: "Українська", vi: "Tiếng Việt", "zh-Hans": "简体中文", "zh-Hant": "繁體中文",
};

const localePriority: Readonly<Record<string, number>> = { "zh-Hans": 0, en: 1, "zh-Hant": 2 };

/** Display every available language by its own name, regardless of the active locale. */
export function LocaleSelect(props: Pick<SelectProps, "testID" | "disabled" | "onOpenChange" | "class"> & {
  iconOnly?: boolean;
  store: EngineStore;
  onSelect: (locale: string) => void;
}) {
  const items = computed(() => props.store.availableLocales()
    .map((value) => ({ value, title: localeNames[value] ?? value }))
    .sort((a, b) => (localePriority[a.value] ?? 3) - (localePriority[b.value] ?? 3)));
  return (
    <Select
      class={props.class ?? (props.iconOnly ? "shrink-0" : "w-48 max-w-full")}
      triggerIcon={props.iconOnly ? "globe" : undefined}
      size={props.iconOnly ? "sm" : "md"}
      align={props.iconOnly ? "end" : "start"}
      testID={props.testID}
      accessibilityLabel={props.store.t("settings-general-interface-lang")}
      placeholder={props.store.t("settings-general-interface-lang-placeholder")}
      items={items()}
      value={props.store.locale()}
      searchable
      searchPlaceholder={props.store.t("titlebar-search")}
      searchAccessibilityLabel={props.store.t("settings-general-interface-lang")}
      searchTestID={props.testID ? `${props.testID}-search` : undefined}
      disabled={props.disabled}
      onOpenChange={props.onOpenChange}
      onChange={({ value }) => { if (value !== null) props.onSelect(value); }}
    />
  );
}
