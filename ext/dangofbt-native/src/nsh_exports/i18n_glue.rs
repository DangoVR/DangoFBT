use dangofbt_native_core::i18n::{FluentValue, I18N_STORE, UiLocaleSpan};
use nsh_core::JsonValue;
use serde::Serialize;

use super::NativeI18n;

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
