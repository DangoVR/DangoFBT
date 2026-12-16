use std::path::PathBuf;
use std::sync::LazyLock;

use nsh_core::JsonValue;
use serde::Serialize;

use crate::i18n::{FluentI18n, FluentValue, UiLocaleSpan, load_with_fallback};

use super::NativeI18n;

pub(super) fn discover_i18n_override_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("DANGOFBT_I18N_DIR")
        .filter(|v| !v.is_empty())
        .or_else(|| std::env::var_os("SLIMEVR_I18N_DIR").filter(|v| !v.is_empty()))
    {
        let path = PathBuf::from(dir);
        if path.is_dir() {
            return Some(path);
        }
    }
    let sibling = std::env::current_exe().ok()?.parent()?.join("i18n");
    sibling.is_dir().then_some(sibling)
}

pub(super) static I18N_STORE: LazyLock<(Vec<String>, FluentI18n)> = LazyLock::new(|| {
    let override_dir = discover_i18n_override_dir();
    load_with_fallback(override_dir.as_deref())
});

pub(super) enum OwnedArg {
    Text(String),
    Number(f64),
}

pub(super) fn parse_fluent_args(args: Option<JsonValue>) -> Vec<(String, OwnedArg)> {
    let mut out = Vec::new();
    let Some(JsonValue::Object(map)) = args else {
        return out;
    };
    for (key, value) in map {
        match value {
            JsonValue::String(s) => out.push((key, OwnedArg::Text(s))),
            JsonValue::Number(n) => {
                if let Some(f) = n.as_f64() {
                    out.push((key, OwnedArg::Number(f)));
                }
            }
            JsonValue::Bool(b) => out.push((key, OwnedArg::Text(b.to_string()))),
            _ => {}
        }
    }
    out
}

pub(super) fn borrow_args(owned: &[(String, OwnedArg)]) -> Vec<(&str, FluentValue<'_>)> {
    owned
        .iter()
        .map(|(k, v)| match v {
            OwnedArg::Text(s) => (k.as_str(), FluentValue::Text(s.as_str())),
            OwnedArg::Number(n) => (k.as_str(), FluentValue::Number(*n)),
        })
        .collect()
}

#[derive(Serialize)]
#[serde(tag = "kind")]
pub(super) enum JsLocaleSpan<'a> {
    Text {
        text: &'a str,
    },
    Bold {
        text: &'a str,
    },
    DocsLink {
        label: &'a str,
        path: Option<&'a str>,
    },
    DiscordLink {
        label: &'a str,
    },
    ExternalLink {
        label: &'a str,
        tag: &'a str,
    },
}

pub(super) fn supported_locale<'a>(requested: &str, available: &'a [String]) -> Option<&'a str> {
    let tag = requested.split(['.', '@']).next()?.trim();
    let normalized = tag.contains('_').then(|| tag.replace('_', "-"));
    let tag = normalized.as_deref().unwrap_or(tag);
    let exact = |tag: &str| {
        available
            .iter()
            .find(|locale| locale.eq_ignore_ascii_case(tag))
            .map(String::as_str)
    };
    if let Some(locale) =
        std::iter::successors(Some(tag), |tag| tag.rsplit_once('-').map(|(base, _)| base))
            .find_map(exact)
    {
        return Some(locale);
    }

    let mut parts = tag.split('-');
    if !parts.next()?.eq_ignore_ascii_case("zh") {
        return None;
    }
    // An explicit script takes precedence over the region.
    let script = parts.clone().find_map(|part| {
        if part.eq_ignore_ascii_case("Hans") {
            Some("zh-Hans")
        } else if part.eq_ignore_ascii_case("Hant") {
            Some("zh-Hant")
        } else {
            None
        }
    });
    let preferred = script.unwrap_or_else(|| {
        if parts.any(|part| {
            ["TW", "HK", "MO"]
                .iter()
                .any(|region| part.eq_ignore_ascii_case(region))
        }) {
            "zh-Hant"
        } else {
            "zh-Hans"
        }
    });
    exact(preferred)
}

#[cfg(windows)]
pub(super) fn windows_locale() -> Option<String> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultLocaleName(locale_name: *mut u16, length: i32) -> i32;
    }

    // LOCALE_NAME_MAX_LENGTH includes the terminating NUL.
    const MAX_LOCALE_NAME: usize = 85;
    let mut name = [0; MAX_LOCALE_NAME];
    // SAFETY: name has room for exactly the number of UTF-16 code units passed to Windows.
    let length = unsafe { GetUserDefaultLocaleName(name.as_mut_ptr(), MAX_LOCALE_NAME as i32) };
    if length == 0 {
        return None;
    }
    String::from_utf16(&name[..length as usize - 1]).ok()
}

pub(super) fn default_locale() -> String {
    let read_env = |name| {
        std::env::var(name)
            .ok()
            .filter(|value| !value.trim().is_empty())
    };
    let requested = read_env("DANGOFBT_LOCALE")
        .or_else(|| read_env("SLIMEVR_LOCALE"))
        .or_else(|| {
            #[cfg(windows)]
            {
                windows_locale().or_else(|| read_env("LANG"))
            }
            #[cfg(target_os = "android")]
            {
                crate::android_platform::system_locale_tag().or_else(|| {
                    ["LC_ALL", "LC_MESSAGES", "LANG"]
                        .into_iter()
                        .find_map(read_env)
                })
            }
            #[cfg(all(not(windows), not(target_os = "android")))]
            {
                ["LC_ALL", "LC_MESSAGES", "LANG"]
                    .into_iter()
                    .find_map(read_env)
            }
        });
    requested
        .as_deref()
        .and_then(|locale| supported_locale(locale, &I18N_STORE.0))
        .map(str::to_owned)
        .unwrap_or_else(|| "en".into())
}

impl NativeI18n {
    pub(super) fn locales_impl() -> Vec<String> {
        I18N_STORE.0.clone()
    }

    pub(super) fn format_impl(locale: &str, key: &str, args: Option<JsonValue>) -> String {
        let owned = parse_fluent_args(args);
        let borrowed = borrow_args(&owned);
        I18N_STORE.1.format(locale, key, &borrowed)
    }

    pub(super) fn format_rich_impl(locale: &str, key: &str, args: Option<JsonValue>) -> JsonValue {
        let owned = parse_fluent_args(args);
        let borrowed = borrow_args(&owned);
        let spans = I18N_STORE.1.format_rich(locale, key, &borrowed);
        let js_spans: Vec<JsLocaleSpan<'_>> = spans
            .iter()
            .map(|span| match span {
                UiLocaleSpan::Text(text) => JsLocaleSpan::Text { text },
                UiLocaleSpan::Bold(text) => JsLocaleSpan::Bold { text },
                UiLocaleSpan::DocsLink { label, path } => JsLocaleSpan::DocsLink {
                    label,
                    path: path.as_deref(),
                },
                UiLocaleSpan::DiscordLink { label } => JsLocaleSpan::DiscordLink { label },
                UiLocaleSpan::ExternalLink { label, tag } => {
                    JsLocaleSpan::ExternalLink { label, tag }
                }
            })
            .collect();
        serde_json::to_value(js_spans).unwrap_or(JsonValue::Array(Vec::new()))
    }
}
