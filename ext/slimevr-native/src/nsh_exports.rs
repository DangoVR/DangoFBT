//! NSH `#[module]` and `#[class]` exports bridging `ext/slimevr-native` into TSX (`slimevr-native`).

use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex};

use nsh_core::JsonValue;
use nsh_core::element::{Callback, Stop, class, module};
use serde::Serialize;

use crate::i18n::{FluentI18n, FluentValue, UiLocaleSpan, available_locales};
use crate::viewport_presenter::{ViewportPreferences, ViewportPresenter};

static I18N_DIR: LazyLock<PathBuf> =
    LazyLock::new(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/i18n"));

static I18N: LazyLock<FluentI18n> =
    LazyLock::new(|| FluentI18n::load(&I18N_DIR).unwrap_or_default());

enum OwnedArg {
    Text(String),
    Number(f64),
}

fn parse_fluent_args(args: Option<JsonValue>) -> Vec<(String, OwnedArg)> {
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

fn borrow_args(owned: &[(String, OwnedArg)]) -> Vec<(&str, FluentValue<'_>)> {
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
enum JsLocaleSpan<'a> {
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

/// Fluent `.ftl` localization catalog evaluated in Rust over `assets/i18n/`.
#[module]
pub struct NativeI18n;

#[module]
impl NativeI18n {
    /// Lists all discovered locale codes in `assets/i18n/`.
    pub fn locales() -> Vec<String> {
        available_locales(&I18N_DIR)
    }

    /// Formats a Fluent message or `.attribute` with locale fallback.
    pub fn format(locale: String, key: String, args: Option<JsonValue>) -> String {
        let owned = parse_fluent_args(args);
        let borrowed = borrow_args(&owned);
        I18N.format(&locale, &key, &borrowed)
    }

    /// Formats a Fluent message into structured rich-text spans (`Text`, `Bold`, `DocsLink`, `DiscordLink`, `ExternalLink`).
    pub fn format_rich(locale: String, key: String, args: Option<JsonValue>) -> JsonValue {
        let owned = parse_fluent_args(args);
        let borrowed = borrow_args(&owned);
        let spans = I18N.format_rich(&locale, &key, &borrowed);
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

/// Native session handle bridging TSX to the in-process `slimevr-host` runtime.
#[class]
pub struct SlimeEngineSession {
    active_listeners: Arc<Mutex<Vec<Callback<JsonValue>>>>,
    presenter: ViewportPresenter,
}

#[class]
impl SlimeEngineSession {
    /// Creates a new engine session bridge handle.
    pub fn new() -> Self {
        Self {
            active_listeners: Arc::new(Mutex::new(Vec::new())),
            presenter: ViewportPresenter::new(ViewportPreferences::default()),
        }
    }

    /// Subscribes to low-rate overview delta JSON payloads; returns a `Stop` handle.
    pub fn on_overview(&mut self, #[args(delta)] listener: Callback<JsonValue>) -> Stop {
        let list = Arc::clone(&self.active_listeners);
        {
            let mut guard = list.lock().unwrap_or_else(|e| e.into_inner());
            guard.push(listener);
        }
        Stop::new(move || {
            if let Ok(mut guard) = list.lock() {
                guard.pop();
            }
        })
    }

    /// Returns the active viewport presenter generation counter.
    #[getter]
    pub fn has_viewport_surface(&self) -> bool {
        self.presenter.is_attached()
    }
}
