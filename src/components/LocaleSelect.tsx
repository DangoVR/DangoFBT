import { computed } from "nsh";
import type { EngineStore } from "../store";
import { Select, type SelectProps } from "../ui";

const localeNames: Readonly<Record<string, readonly [title: string, ...aliases: string[]]>> = {
  ar: ["العربية", "Arabic"],
  cs: ["Čeština", "Czech"],
  da: ["Dansk", "Danish"],
  de: ["Deutsch", "German"],
  el: ["Ελληνικά", "Greek"],
  en: ["English"],
  "en-x-owo": ["OwO English"],
  "es-419": ["Español (Latinoamérica)", "Latin American Spanish"],
  "es-ES": ["Español (España)", "Spanish (Spain)"],
  et: ["Eesti", "Estonian"],
  fi: ["Suomi", "Finnish"],
  fr: ["Français", "French"],
  he: ["עברית", "Hebrew"],
  "hr-HR": ["Hrvatski", "Croatian"],
  it: ["Italiano", "Italian"],
  ja: ["日本語", "Japanese"],
  ko: ["한국어", "Korean"],
  lt: ["Lietuvių", "Lithuanian"],
  "nb-NO": ["Norsk bokmål", "Norwegian Bokmål"],
  nl: ["Nederlands", "Dutch"],
  pl: ["Polski", "Polish"],
  "pt-BR": ["Português (Brasil)", "Brazilian Portuguese"],
  ru: ["Русский", "Russian"],
  "sv-SE": ["Svenska", "Swedish"],
  th: ["ไทย", "Thai"],
  tr: ["Türkçe", "Turkish"],
  uk: ["Українська", "Ukrainian"],
  vi: ["Tiếng Việt", "Vietnamese"],
  "zh-Hans": ["简体中文", "Simplified Chinese", "zh-CN"],
  "zh-Hant": ["繁體中文", "Traditional Chinese", "zh-TW"],
};

const localePriority: Readonly<Record<string, number>> = { "zh-Hans": 0, en: 1, "zh-Hant": 2 };

/** Display every available language by its own name, regardless of the active locale. */
export function LocaleSelect(props: Pick<SelectProps, "testID" | "disabled" | "onOpenChange" | "class"> & {
  iconOnly?: boolean;
  store: EngineStore;
  onSelect: (locale: string) => void;
}) {
  const items = computed(() => props.store.availableLocales()
    .map((value) => {
      const [title, ...keywords] = localeNames[value] ?? [value];
      keywords.push(value);
      return { value, title, keywords };
    })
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
