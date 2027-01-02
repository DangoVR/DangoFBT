//! Fluent catalogs, embedded locale store, locale resolution, and rich text for the native UI.
//!
//! This evaluator implements the syntax used by the shipped catalogs: messages, attributes,
//! references, variables, string literals and selects. It does not implement Fluent functions or
//! localized number formatting.

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, OnceLock};

mod rich;
pub use rich::{UiLocaleSpan, parse_rich_text};

const CATALOG_NAME: &str = "translation.ftl";
const FALLBACK: &str = "en";
const MAX_EXPANSION_DEPTH: usize = 32;

#[derive(Debug, Clone, Default)]
struct Patterns {
    arena: Box<str>,
    /// Sorted by key. Each entry stores `(key_start, value_start)` byte offsets into `arena`;
    /// the value ends at the next entry's `key_start` (or `arena.len()`).
    entries: Box<[(u32, u32)]>,
}

impl Patterns {
    fn get(&self, key: &str) -> Option<&str> {
        let idx = self
            .entries
            .binary_search_by(|&(k_start, v_start)| {
                self.arena[k_start as usize..v_start as usize].cmp(key)
            })
            .ok()?;
        let v_start = self.entries[idx].1 as usize;
        let v_end = self
            .entries
            .get(idx + 1)
            .map_or(self.arena.len(), |&(next_k, _)| next_k as usize);
        Some(&self.arena[v_start..v_end])
    }

    #[cfg(test)]
    fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries
            .iter()
            .map(|&(k_start, v_start)| &self.arena[k_start as usize..v_start as usize])
    }

    #[cfg(test)]
    fn contains_key(&self, key: &str) -> bool {
        self.get(key).is_some()
    }
}

/// Argument to a Fluent pattern. Numbers can select numeric variants and plural categories.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FluentValue<'text> {
    /// Literal text, or the exact key of a string selector.
    Text(&'text str),
    /// A numeric value, rather than a preformatted string.
    Number(f64),
}

/// Message patterns and attributes for one locale.
#[derive(Debug, Clone)]
pub struct FluentCatalog {
    locale: String,
    patterns: Patterns,
}

impl FluentCatalog {
    /// Reads a UTF-8 Fluent catalog at the specified path.
    ///
    /// # Errors
    /// Returns an I/O error on unreadable or non-UTF-8 input.
    pub fn load(locale: &str, path: &Path) -> io::Result<Self> {
        let source = fs::read_to_string(path)?;
        Ok(Self::parse(locale, &source))
    }

    /// Parses entries from an in-memory catalog; unsupported top-level lines are skipped.
    #[must_use]
    pub fn parse(locale: &str, source: &str) -> Self {
        Self {
            locale: locale.to_ascii_lowercase(),
            patterns: Self::parse_patterns(source),
        }
    }

    fn parse_patterns(source: &str) -> Patterns {
        let mut raw = String::with_capacity(source.len());
        let mut spans = Vec::new();
        let mut entry = None;
        let mut key = String::new();
        let mut pattern = String::new();
        let mut blank_lines = 0;

        for line in source.trim_start_matches('\u{feff}').lines() {
            let text = line.trim();
            if text.is_empty() {
                blank_lines += 1;
                continue;
            }
            let indented = line.starts_with([' ', '\t']);
            if text.starts_with('#') {
                store_pattern(&mut raw, &mut spans, &mut key, &mut pattern);
                entry = None;
            } else if indented && text.starts_with('.') {
                if let Some((message, (attribute, value))) =
                    entry.zip(assignment(text.trim_start_matches('.')))
                {
                    store_pattern(&mut raw, &mut spans, &mut key, &mut pattern);
                    key.push_str(message);
                    key.push('.');
                    key.push_str(attribute);
                    pattern.push_str(value);
                } else if !key.is_empty() {
                    append_line(&mut pattern, text, blank_lines);
                }
            } else if indented || text.starts_with('}') {
                if !key.is_empty() {
                    append_line(&mut pattern, text, blank_lines);
                }
            } else {
                store_pattern(&mut raw, &mut spans, &mut key, &mut pattern);
                entry = assignment(text).map(|(id, value)| {
                    key.push_str(id);
                    pattern.push_str(value);
                    id
                });
            }
            blank_lines = 0;
        }
        store_pattern(&mut raw, &mut spans, &mut key, &mut pattern);
        // Reverse sequence order so `dedup_by` retains the last definition for duplicate keys.
        spans.sort_unstable_by(|a, b| {
            raw[a.0..a.1]
                .cmp(&raw[b.0..b.1])
                .then_with(|| b.4.cmp(&a.4))
        });
        spans.dedup_by(|later, kept| raw[later.0..later.1] == raw[kept.0..kept.1]);
        let total_bytes: usize = spans
            .iter()
            .map(|&(ks, ke, vs, ve, _)| (ke - ks) + (ve - vs))
            .sum();
        let mut arena = String::with_capacity(total_bytes);
        let mut entries = Vec::with_capacity(spans.len());
        for &(ks, ke, vs, ve, _) in &spans {
            let k_start = u32::try_from(arena.len()).expect("i18n catalog exceeds 4 GiB");
            arena.push_str(&raw[ks..ke]);
            let v_start = u32::try_from(arena.len()).expect("i18n catalog exceeds 4 GiB");
            arena.push_str(&raw[vs..ve]);
            entries.push((k_start, v_start));
        }
        Patterns {
            arena: arena.into_boxed_str(),
            entries: entries.into_boxed_slice(),
        }
    }
}

fn assignment(line: &str) -> Option<(&str, &str)> {
    let (id, value) = line.split_once('=')?;
    let id = id.trim_end();
    identifier(id.strip_prefix('-').unwrap_or(id)).then_some((id, value.trim_start()))
}

fn identifier(text: &str) -> bool {
    let mut bytes = text.bytes();
    bytes.next().is_some_and(|byte| byte.is_ascii_alphabetic())
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn reference(text: &str) -> bool {
    let text = text.strip_prefix('-').unwrap_or(text);
    match text.split_once('.') {
        Some((id, attribute)) => identifier(id) && identifier(attribute),
        None => identifier(text),
    }
}

fn store_pattern(
    raw: &mut String,
    spans: &mut Vec<(usize, usize, usize, usize, usize)>,
    key: &mut String,
    pattern: &mut String,
) {
    if !pattern.is_empty() {
        let k_start = raw.len();
        raw.push_str(key);
        let k_end = raw.len();
        let v_start = k_end;
        raw.push_str(pattern);
        let v_end = raw.len();
        let seq = spans.len();
        spans.push((k_start, k_end, v_start, v_end, seq));
    }
    key.clear();
    pattern.clear();
}

fn append_line(pattern: &mut String, text: &str, blank_lines: usize) {
    if !pattern.is_empty() {
        pattern.extend(std::iter::repeat_n('\n', blank_lines + 1));
    }
    pattern.push_str(text);
}

#[derive(Debug, Clone, Copy)]
struct EmbeddedSource {
    deflated: &'static [u8],
    len: usize,
}

impl EmbeddedSource {
    fn decode(self) -> String {
        let mut source = String::with_capacity(self.len + 1);
        flate2::bufread::DeflateDecoder::new(self.deflated)
            .read_to_string(&mut source)
            .expect("valid embedded UTF-8 catalog");
        source
    }
}

#[derive(Debug, Clone)]
enum Catalog {
    Parsed(Patterns),
    Embedded {
        source: EmbeddedSource,
        patterns: OnceLock<Patterns>,
    },
}

/// Resolves and formats a set of locale catalogs with English as the final fallback.
#[derive(Debug, Clone, Default)]
pub struct FluentI18n {
    catalogs: HashMap<String, Catalog>,
    brand_terms: HashMap<String, String>,
}

impl FluentI18n {
    /// Builds a formatter from supplied catalogs, with the last catalog winning for its locale.
    #[must_use]
    pub fn new(catalogs: impl IntoIterator<Item = FluentCatalog>) -> Self {
        Self {
            catalogs: catalogs
                .into_iter()
                .map(|catalog| (catalog.locale, Catalog::Parsed(catalog.patterns)))
                .collect(),
            brand_terms: HashMap::new(),
        }
    }

    /// Attaches runtime brand term overrides (such as `-app-name`) resolved across all locales.
    #[must_use]
    pub fn with_brand_terms<'a>(
        mut self,
        terms: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Self {
        for (term, value) in terms {
            let key = if term.starts_with('-') {
                term.to_owned()
            } else {
                format!("-{term}")
            };
            self.brand_terms.insert(key, value.to_owned());
        }
        self
    }

    /// Loads each locale's `translation.ftl` under the given directory.
    ///
    /// # Errors
    /// Returns an I/O error if the directory or a discovered catalog cannot be read.
    pub fn load(i18n_dir: &Path) -> io::Result<Self> {
        let catalogs = locale_dirs(i18n_dir)?
            .map(|locale| {
                let locale = locale?;
                let catalog =
                    FluentCatalog::load(&locale, &i18n_dir.join(&locale).join(CATALOG_NAME))?;
                Ok((catalog.locale, Catalog::Parsed(catalog.patterns)))
            })
            .collect::<io::Result<_>>()?;
        Ok(Self {
            catalogs,
            brand_terms: HashMap::new(),
        })
    }

    /// Formats a message or `message.attribute`, returning the key if no locale defines it.
    #[must_use]
    pub fn format(&self, locale: &str, key: &str, args: &[(&str, FluentValue<'_>)]) -> String {
        self.format_with(locale, key, args, Output::Plain)
    }

    /// Formats catalog markup as spans. Argument text is never interpreted as a tag.
    #[must_use]
    pub fn format_rich(
        &self,
        locale: &str,
        key: &str,
        args: &[(&str, FluentValue<'_>)],
    ) -> Vec<UiLocaleSpan> {
        parse_rich_text(&self.format_with(locale, key, args, Output::Rich))
    }

    fn format_with(
        &self,
        locale: &str,
        key: &str,
        args: &[(&str, FluentValue<'_>)],
        output: Output,
    ) -> String {
        let locale = if locale.bytes().any(|byte| byte.is_ascii_uppercase()) {
            Cow::Owned(locale.to_ascii_lowercase())
        } else {
            Cow::Borrowed(locale)
        };
        let Some((pattern, locale)) = self.lookup(&locale, key) else {
            let mut text = String::with_capacity(key.len());
            output.write_text(key, &mut text);
            return text;
        };
        let context = FormatContext {
            catalogs: self,
            args,
            output,
        };
        let mut formatted = String::with_capacity(pattern.len());
        context.write_pattern(pattern, locale, 0, &mut formatted);
        formatted
    }

    fn lookup(&self, locale: &str, key: &str) -> Option<(&str, &str)> {
        if key.starts_with('-')
            && let Some(value) = self.brand_terms.get(key)
        {
            return Some((value.as_str(), FALLBACK));
        }
        std::iter::successors(Some(locale), |locale| {
            locale.rsplit_once('-').map(|(base, _)| base)
        })
        .chain(std::iter::once(FALLBACK))
        .find_map(|candidate| {
            let (locale, catalog) = self.catalogs.get_key_value(candidate)?;
            let patterns = match catalog {
                Catalog::Parsed(patterns) => patterns,
                Catalog::Embedded { source, patterns } => {
                    patterns.get_or_init(|| FluentCatalog::parse_patterns(&source.decode()))
                }
            };
            Some((patterns.get(key)?, locale.as_str()))
        })
    }
}

fn default_brand_terms() -> [(&'static str, &'static str); 2] {
    [
        ("-app-name", dangofbt_host_core::brand::APP_NAME),
        (
            "-bundled-driver-name",
            dangofbt_host_core::brand::BUNDLED_DRIVER_ID,
        ),
    ]
}

include!(concat!(env!("OUT_DIR"), "/embedded_i18n.rs"));

/// Lists all locale codes embedded into the binary at compile time.
#[must_use]
pub fn embedded_locales() -> Vec<String> {
    EMBEDDED_I18N_CATALOGS
        .iter()
        .map(|(locale, _)| (*locale).to_owned())
        .collect()
}

/// Parses each embedded catalog on its first lookup.
#[must_use]
pub fn load_embedded() -> FluentI18n {
    FluentI18n {
        catalogs: EMBEDDED_I18N_CATALOGS
            .iter()
            .map(|&(locale, source)| {
                (
                    locale.to_ascii_lowercase(),
                    Catalog::Embedded {
                        source,
                        patterns: OnceLock::new(),
                    },
                )
            })
            .collect(),
        ..FluentI18n::default()
    }
    .with_brand_terms(default_brand_terms())
}

/// Readable `<locale>/translation.ftl` files in `override_dir` replace the embedded
/// catalog for that locale or add a new locale.
#[must_use]
pub fn load_with_fallback(override_dir: Option<&Path>) -> (Vec<String>, FluentI18n) {
    let mut locales = embedded_locales();
    let mut i18n = load_embedded();

    if let Some(dir) = override_dir
        && let Ok(entries) = locale_dirs(dir)
    {
        for locale in entries.flatten() {
            if let Ok(catalog) = FluentCatalog::load(&locale, &dir.join(&locale).join(CATALOG_NAME))
            {
                if !locales.iter().any(|existing| existing == &locale) {
                    locales.push(locale);
                }
                i18n.catalogs
                    .insert(catalog.locale, Catalog::Parsed(catalog.patterns));
            }
        }
        locales.sort_unstable();
    }

    (locales, i18n)
}

/// Discovers locale directories containing `translation.ftl`, sorted by their on-disk names.
/// An unreadable root yields an empty list.
#[must_use]
pub fn available_locales(i18n_dir: &Path) -> Vec<String> {
    let Ok(entries) = locale_dirs(i18n_dir) else {
        return Vec::new();
    };
    let mut locales: Vec<_> = entries.filter_map(Result::ok).collect();
    locales.sort_unstable();
    locales
}

/// Discovers an optional on-disk i18n override directory from environment variables or beside the binary.
#[must_use]
pub fn discover_i18n_override_dir() -> Option<PathBuf> {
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

/// Process-wide lazily initialized locale list and Fluent evaluator shared by UI and overlay helpers.
pub static I18N_STORE: LazyLock<(Vec<String>, FluentI18n)> = LazyLock::new(|| {
    let override_dir = discover_i18n_override_dir();
    load_with_fallback(override_dir.as_deref())
});

/// Maps a platform locale tag (such as `zh_CN.UTF-8` or `ja-JP`) to the best matching bundled locale.
#[must_use]
pub fn supported_locale<'a>(requested: &str, available: &'a [String]) -> Option<&'a str> {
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
fn windows_locale() -> Option<String> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultLocaleName(locale_name: *mut u16, length: i32) -> i32;
    }

    // LOCALE_NAME_MAX_LENGTH includes the terminating NUL.
    const MAX_LOCALE_NAME: usize = 85;
    let mut name = [0; MAX_LOCALE_NAME];
    // SAFETY: `name` has room for exactly `MAX_LOCALE_NAME` UTF-16 code units as passed to Windows.
    let length = unsafe { GetUserDefaultLocaleName(name.as_mut_ptr(), MAX_LOCALE_NAME as i32) };
    if length <= 0 {
        return None;
    }
    String::from_utf16(&name[..length as usize - 1]).ok()
}

/// Resolves the default supported locale from launch env overrides, OS/mobile hooks, or `"en"`.
#[must_use]
pub fn default_locale() -> String {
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
            #[cfg(not(windows))]
            {
                crate::hooks::mobile_system_locale_tag().or_else(|| {
                    ["LC_ALL", "LC_MESSAGES", "LANG"]
                        .into_iter()
                        .find_map(read_env)
                })
            }
        });
    requested
        .as_deref()
        .and_then(|locale| supported_locale(locale, &I18N_STORE.0))
        .map(str::to_owned)
        .unwrap_or_else(|| FALLBACK.into())
}

fn locale_dirs(i18n_dir: &Path) -> io::Result<impl Iterator<Item = io::Result<String>>> {
    Ok(fs::read_dir(i18n_dir)?.filter_map(|entry| {
        let entry = match entry {
            Ok(entry) => entry,
            Err(err) => return Some(Err(err)),
        };
        if !entry.path().join(CATALOG_NAME).is_file() {
            return None;
        }
        entry.file_name().into_string().ok().map(Ok)
    }))
}

#[derive(Clone, Copy)]
enum Output {
    Plain,
    Rich,
}

impl Output {
    fn write_text(self, text: &str, out: &mut String) {
        match self {
            Self::Plain => out.push_str(text),
            Self::Rich => rich::escape_into(text, out),
        }
    }
}

struct FormatContext<'data, 'text> {
    catalogs: &'data FluentI18n,
    args: &'data [(&'text str, FluentValue<'text>)],
    output: Output,
}

impl FormatContext<'_, '_> {
    fn arg(&self, expression: &str) -> Option<FluentValue<'_>> {
        let name = expression.strip_prefix('$')?;
        self.args
            .iter()
            .find_map(|(key, value)| (*key == name).then_some(*value))
    }

    fn write_pattern(&self, mut pattern: &str, locale: &str, depth: usize, out: &mut String) {
        if depth >= MAX_EXPANSION_DEPTH {
            out.push_str(pattern);
            return;
        }
        while let Some(start) = pattern.find('{') {
            out.push_str(&pattern[..start]);
            pattern = &pattern[start..];
            let Some(end) = placeable_end(pattern) else {
                break;
            };
            if !self.write_expression(pattern[1..end - 1].trim(), locale, depth + 1, out) {
                out.push_str(&pattern[..end]);
            }
            pattern = &pattern[end..];
        }
        out.push_str(pattern);
    }

    fn write_expression(
        &self,
        expression: &str,
        locale: &str,
        depth: usize,
        out: &mut String,
    ) -> bool {
        if let Some(quoted) = expression
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
        {
            write_quoted(quoted, self.output, out);
        } else if let Some((selector, variants)) = expression.split_once("->") {
            let Some(variant) = select_variant(variants, self.arg(selector.trim()), locale) else {
                return false;
            };
            self.write_pattern(variant, locale, depth, out);
        } else if let Some(value) = self.arg(expression) {
            match value {
                FluentValue::Text(value) => self.output.write_text(value, out),
                FluentValue::Number(value) => {
                    let _ = write!(out, "{value}");
                }
            }
        } else if let Some((pattern, locale)) = reference(expression)
            .then(|| self.catalogs.lookup(locale, expression))
            .flatten()
        {
            self.write_pattern(pattern, locale, depth, out);
        } else {
            return false;
        }
        true
    }
}

fn write_quoted(mut quoted: &str, output: Output, out: &mut String) {
    while let Some(start) = quoted.find('\\') {
        output.write_text(&quoted[..start], out);
        quoted = &quoted[start..];
        match quoted.as_bytes().get(1) {
            Some(b'"' | b'\\') => {
                out.push(char::from(quoted.as_bytes()[1]));
                quoted = &quoted[2..];
            }
            _ => {
                out.push('\\');
                quoted = &quoted[1..];
            }
        }
    }
    output.write_text(quoted, out);
}

// Finds a closing brace without treating braces inside quoted Fluent literals as delimiters.
fn placeable_end(mut text: &str) -> Option<usize> {
    let len = text.len();
    let mut depth = 0;
    while let Some(index) = text.find(['{', '}']) {
        let opening = text.as_bytes()[index] == b'{';
        text = &text[index + 1..];
        if opening {
            depth += 1;
            if let Some(literal) = text.trim_start().strip_prefix('"') {
                let mut escaped = false;
                let quote = literal.bytes().position(|byte| {
                    let closing = byte == b'"' && !escaped;
                    escaped = byte == b'\\' && !escaped;
                    closing
                })?;
                text = &literal[quote + 1..];
            }
        } else {
            depth -= 1;
            if depth == 0 {
                return Some(len - text.len());
            }
        }
    }
    None
}

struct Marker<'pattern> {
    start: usize,
    key: &'pattern str,
    body: &'pattern str,
    default: bool,
}

fn next_variant(pattern: &str, inline: bool) -> Option<Marker<'_>> {
    let mut rest = pattern;
    while let Some(index) = rest.find(['{', '[', '*']) {
        let start = pattern.len() - rest.len() + index;
        rest = &rest[index..];
        if rest.starts_with('{') {
            rest = &rest[placeable_end(rest)?..];
            continue;
        }
        let boundary = if inline {
            start == 0 || pattern.as_bytes()[start - 1].is_ascii_whitespace()
        } else {
            pattern[..start]
                .bytes()
                .rev()
                .find(|byte| !matches!(byte, b' ' | b'\t'))
                == Some(b'\n')
        };
        let (default, marker) = rest
            .strip_prefix('*')
            .map_or((false, rest), |marker| (true, marker));
        if boundary
            && let Some((key, body)) = marker
                .strip_prefix('[')
                .and_then(|variant| variant.split_once(']'))
            && (identifier(key) || key.parse::<f64>().is_ok_and(f64::is_finite))
        {
            return Some(Marker {
                start,
                key,
                body,
                default,
            });
        }
        rest = &rest[1..];
    }
    None
}

fn select_variant<'pattern>(
    pattern: &'pattern str,
    value: Option<FluentValue<'_>>,
    locale: &str,
) -> Option<&'pattern str> {
    let plural = match value {
        Some(FluentValue::Number(value)) => Some(plural_category(locale, value)),
        _ => None,
    };
    let inline = !pattern.trim_start_matches([' ', '\t']).starts_with('\n');
    let mut marker = next_variant(pattern, inline)?;
    let mut category = None;
    let mut default = None;
    loop {
        let next = next_variant(marker.body, inline);
        let body = next
            .as_ref()
            .map_or(marker.body, |next| &marker.body[..next.start])
            .trim();
        let exact = match value {
            Some(FluentValue::Number(value)) => {
                marker.key.parse().is_ok_and(|key: f64| key == value)
            }
            Some(FluentValue::Text(value)) => marker.key == value && identifier(marker.key),
            None => false,
        };
        if exact {
            return Some(body);
        }
        if plural == Some(marker.key) {
            category = Some(body);
        }
        if marker.default {
            default = Some(body);
        }
        let Some(next) = next else {
            return category.or(default);
        };
        marker = next;
    }
}

fn plural_category(locale: &str, value: f64) -> &'static str {
    let language = locale.split('-').next().unwrap_or(locale);
    let n = value.abs();
    let whole = n.fract() == 0.0;
    let last = n % 10.0;
    let last_two = n % 100.0;
    match language {
        "ja" | "ko" | "th" | "vi" | "zh" => "other",
        "ar" if n == 0.0 => "zero",
        "ar" if n == 2.0 => "two",
        "ar" if whole && (3.0..=10.0).contains(&last_two) => "few",
        "ar" if whole && (11.0..=99.0).contains(&last_two) => "many",
        "cs" if !whole => "many",
        "cs" if (2.0..=4.0).contains(&n) => "few",
        "ru" | "uk" if whole && last == 1.0 && last_two != 11.0 => "one",
        "ru" | "uk"
            if whole && (2.0..=4.0).contains(&last) && !(12.0..=14.0).contains(&last_two) =>
        {
            "few"
        }
        "ru" | "uk" if whole => "many",
        "pl" if whole
            && n != 1.0
            && (2.0..=4.0).contains(&last)
            && !(12.0..=14.0).contains(&last_two) =>
        {
            "few"
        }
        "pl" if whole && n != 1.0 => "many",
        "lt" if last == 1.0 && !(11.0..=19.0).contains(&last_two) => "one",
        "lt" if whole && (2.0..=9.0).contains(&last) && !(11.0..=19.0).contains(&last_two) => "few",
        "lt" if !whole => "many",
        "lt" => "other",
        "he" if n == 2.0 => "two",
        "he" if n > 0.0 && n < 1.0 => "one",
        "fr" | "pt" if n < 2.0 => "one",
        "es" | "fr" | "it" | "pt" if n != 0.0 && n % 1_000_000.0 == 0.0 => "many",
        _ if n == 1.0 => "one",
        _ => "other",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EN: &str = include_str!("../../../assets/i18n/en/translation.ftl");
    const ZH: &str = include_str!("../../../assets/i18n/zh-Hans/translation.ftl");
    const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/i18n");

    fn catalogs() -> FluentI18n {
        FluentI18n::new([
            FluentCatalog::parse("en", EN),
            FluentCatalog::parse("zh-Hans", ZH),
        ])
        .with_brand_terms(default_brand_terms())
    }

    #[test]
    fn discovers_and_loads_shipped_locales() {
        let root = Path::new(ROOT);
        let expected = fs::read_dir(root)
            .unwrap()
            .filter(|entry| entry.as_ref().unwrap().file_type().unwrap().is_dir())
            .count();
        let locales = available_locales(root);
        assert!(locales.len() >= 30);
        assert_eq!(locales.len(), expected);
        assert!(locales.iter().any(|locale| locale == "zh-Hans"));
        assert!(locales.iter().any(|locale| locale == "en"));
        let i18n = FluentI18n::load(root).unwrap();
        assert_eq!(
            i18n.format(
                "pl",
                "settings-general-gesture_control-taps",
                &[("amount", FluentValue::Number(22.0))]
            ),
            "22 stuknięcia"
        );
    }

    #[test]
    fn formats_real_attributes_references_and_fallbacks() {
        let i18n = catalogs();
        let port = "settings-osc-vrchat-network-port_in";
        assert_eq!(
            i18n.format("en", "settings-osc-vrchat-network-port_in.label", &[]),
            "Port In"
        );
        assert_eq!(
            i18n.format(
                "ZH-hans-CN",
                "settings-osc-vrchat-network-port_in.label",
                &[]
            ),
            "输入端口"
        );
        assert_eq!(
            i18n.format(
                "zh-Hans",
                "settings-osc-vrchat-network-port_in.placeholder",
                &[]
            ),
            "输入端口（默认 9001）"
        );
        assert_eq!(
            i18n.format("zh-Hans", port, &[]),
            port,
            "catalog entry has attributes but no value"
        );
        assert_eq!(
            i18n.format("zh-Hans", "tracking_checklist-collapse", &[]),
            "收起检查清单"
        );
        let partial = FluentI18n::new([
            FluentCatalog::parse("en", "only-en = Collapse checklist\n"),
            FluentCatalog::parse("zh-Hans", "other = 其他\n"),
        ]);
        assert_eq!(
            partial.format("zh-Hans", "only-en", &[]),
            "Collapse checklist"
        );
        assert_eq!(
            i18n.format("xx-YY", "tracking_checklist-collapse", &[]),
            "Collapse checklist"
        );
        assert_eq!(
            i18n.format("zh-Hans", "no-such.message", &[]),
            "no-such.message"
        );
        assert_eq!(
            i18n.format(
                "zh-Hans",
                "version_update-title",
                &[("version", FluentValue::Text("1.2.3"))]
            ),
            "新版本可用：1.2.3"
        );
        assert_eq!(
            i18n.format("zh-Hans", "version_update-description", &[]),
            format!(
                "点击“更新”将为您下载 {} 安装程序。",
                dangofbt_host_core::brand::APP_NAME
            )
        );
        assert_eq!(
            i18n.format("en", "onboarding-home", &[]),
            format!("Welcome to {}", dangofbt_host_core::brand::APP_NAME)
        );
        assert_eq!(
            i18n.format("zh-Hans", "tray-tooltip", &[]),
            format!("{} 服务器", dangofbt_host_core::brand::APP_NAME)
        );
    }

    #[test]
    fn selects_real_plural_exact_and_string_variants() {
        let i18n = catalogs();
        let taps = "settings-general-gesture_control-taps";
        assert_eq!(
            i18n.format("en", taps, &[("amount", FluentValue::Number(1.0))]),
            "1 tap"
        );
        assert_eq!(
            i18n.format("en", taps, &[("amount", FluentValue::Number(3.0))]),
            "3 taps"
        );
        assert_eq!(
            i18n.format("zh-Hans", taps, &[("amount", FluentValue::Number(3.0))]),
            "3次敲击"
        );
        assert_eq!(
            i18n.format(
                "en",
                "settings-general-interface-discord_presence-message",
                &[("amount", FluentValue::Number(0.0))]
            ),
            format!("Using {}", dangofbt_host_core::brand::APP_NAME)
        );
        assert_eq!(
            i18n.format(
                "zh-Hans",
                "tracker-infos-magnetometer-status-v1",
                &[("status", FluentValue::Text("ENABLED"))]
            ),
            "已启用"
        );
        assert_eq!(
            i18n.format(
                "en",
                "tracker-infos-magnetometer-status-v1",
                &[("status", FluentValue::Text("OTHER"))]
            ),
            "Not supported"
        );
        let warning = "settings-utils-advanced-reset_warning";
        assert_eq!(
            i18n.format("en", warning, &[("type", FluentValue::Text("gui"))]),
            "<b>Warning:</b> This will reset your GUI settings to the defaults.\nAre you sure you want to do this?"
        );
        assert!(
            i18n.format("en", warning, &[("type", FluentValue::Text("server"))])
                .contains("defaults. You will be switched back")
        );
    }

    #[test]
    fn parses_rich_tags_in_the_real_catalog() {
        let i18n = catalogs();
        let key = "onboarding-automatic_proportions-error_modal-v2";
        let spans = i18n.format_rich("en", key, &[]);
        assert_eq!(spans[0], UiLocaleSpan::Bold("Warning:".into()));
        assert!(
            matches!(&spans[1], UiLocaleSpan::Text(text) if text.contains("proportions!\nThis is likely"))
        );
        assert_eq!(
            spans[2],
            UiLocaleSpan::DocsLink {
                label: "check the docs".into(),
                path: None
            }
        );
        assert_eq!(
            spans[4],
            UiLocaleSpan::DiscordLink {
                label: "Discord".into()
            }
        );
        assert_eq!(
            i18n.format_rich(
                "en",
                "version_update-title",
                &[("version", FluentValue::Text("<b>1.2.3</b> & future"))]
            ),
            [UiLocaleSpan::Text(
                "New version available: <b>1.2.3</b> & future".into()
            )]
        );
        assert_eq!(
            i18n.format_rich("en", "tips-file_select", &[])[1],
            UiLocaleSpan::ExternalLink {
                label: "browse".into(),
                tag: "u".into()
            }
        );
    }

    #[test]
    fn nested_selects_prioritize_exact_numbers_and_preserve_empty_strings() {
        let i18n = FluentI18n::new([FluentCatalog::parse(
            "en",
            r#"
example = { $amount ->
    [one] one
    [1] { $mode ->
        [silent] { "" }
       *[other] exact
    }
   *[other] many
}
"#,
        )]);
        assert_eq!(
            i18n.format("en", "example", &[("amount", FluentValue::Number(1.0))]),
            "exact"
        );
        assert_eq!(
            i18n.format(
                "en",
                "example",
                &[
                    ("amount", FluentValue::Number(1.0)),
                    ("mode", FluentValue::Text("silent"))
                ]
            ),
            ""
        );
    }

    #[test]
    fn embedded_catalogs_work_without_on_disk_directory() {
        let locales = embedded_locales();
        assert!(locales.iter().any(|l| l == "en"));
        assert!(locales.iter().any(|l| l == "zh-Hans"));

        let embedded = load_embedded();
        for key in ["navbar-home", "toolbar-drift_reset", "reset-full"] {
            assert_ne!(embedded.format("en", key, &[]), key);
            assert_ne!(embedded.format("zh-Hans", key, &[]), key);
        }

        let (fallback_locales, fallback_i18n) =
            load_with_fallback(Some(Path::new("/nonexistent-dangofbt-i18n-dir")));
        assert_eq!(fallback_locales, locales);
        assert_ne!(
            fallback_i18n.format("en", "navbar-home", &[]),
            "navbar-home"
        );
        assert_ne!(
            fallback_i18n.format("zh-Hans", "navbar-home", &[]),
            "navbar-home"
        );
    }

    #[test]
    fn only_requested_locales_and_needed_fallbacks_are_parsed() {
        let (_, i18n) = load_with_fallback(None);
        let parsed = || {
            i18n.catalogs
                .values()
                .filter(|catalog| match catalog {
                    Catalog::Embedded { patterns, .. } => patterns.get().is_some(),
                    Catalog::Parsed(_) => true,
                })
                .count()
        };
        let key = "tracking_checklist-collapse";
        assert_eq!(
            i18n.format("en", "-app-name", &[]),
            dangofbt_host_core::brand::APP_NAME
        );
        assert_eq!(parsed(), 0);
        assert_eq!(i18n.format("ZH-hans-CN", key, &[]), "收起检查清单");
        assert_eq!(parsed(), 1);
        assert_eq!(i18n.format("xx-YY", key, &[]), "Collapse checklist");
        assert_eq!(i18n.format("zh-Hans", key, &[]), "收起检查清单");
        assert_eq!(parsed(), 2);
    }

    #[test]
    fn readable_overrides_replace_whole_locales_and_invalid_utf8_keeps_embedded_catalog() {
        let dir = std::env::temp_dir().join(format!("dangofbt-i18n-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        for (locale, source) in [
            ("zh-Hans", b"navbar-home = Custom { -app-name }".as_slice()),
            ("en", b"\xff"),
            ("xx", b"navbar-home = Extra"),
        ] {
            fs::create_dir(dir.join(locale)).unwrap();
            fs::write(dir.join(locale).join(CATALOG_NAME), source).unwrap();
        }
        let (locales, i18n) = load_with_fallback(Some(&dir));
        fs::remove_dir_all(dir).unwrap();

        assert!(locales.iter().any(|locale| locale == "xx"));
        assert_eq!(i18n.format("xx", "navbar-home", &[]), "Extra");
        assert_eq!(
            i18n.format("zh-Hans", "navbar-home", &[]),
            format!("Custom {}", dangofbt_host_core::brand::APP_NAME)
        );
        assert_eq!(
            i18n.format("zh-Hans", "tracking_checklist-collapse", &[]),
            "Collapse checklist"
        );
    }

    #[test]
    fn with_brand_terms_overrides_catalog_terms_across_locales() {
        let i18n = FluentI18n::new([
            FluentCatalog::parse(
                "en",
                "-app-name = OldApp\nwelcome = Hello { -app-name } ({ -bundled-driver-name })\n",
            ),
            FluentCatalog::parse(
                "zh-Hans",
                "-app-name = OldApp\nwelcome = 欢迎使用 { -app-name }（{ -bundled-driver-name }）\n",
            ),
        ])
        .with_brand_terms([
            ("-app-name", "SolidFBT"),
            ("-bundled-driver-name", "solidfbt"),
        ]);

        assert_eq!(
            i18n.format("en", "welcome", &[]),
            "Hello SolidFBT (solidfbt)"
        );
        assert_eq!(
            i18n.format("zh-Hans", "welcome", &[]),
            "欢迎使用 SolidFBT（solidfbt）"
        );
    }

    #[test]
    fn all_embedded_locales_cover_all_english_message_keys() {
        let root = Path::new(ROOT);
        assert_eq!(embedded_locales(), available_locales(root));
        let en_catalog = FluentCatalog::parse("en", EN);
        let en_message_keys: Vec<&str> = en_catalog
            .patterns
            .keys()
            .filter(|key| !key.starts_with('-'))
            .collect();
        assert!(!en_message_keys.is_empty());

        for (locale, embedded) in EMBEDDED_I18N_CATALOGS {
            let source = embedded.decode();
            let original = fs::read_to_string(root.join(locale).join(CATALOG_NAME)).unwrap();
            assert!(source == original, "{locale} catalog differs from source");
            if *locale == "en" {
                continue;
            }
            let catalog = FluentCatalog::parse(locale, &source);
            let missing: Vec<&str> = en_message_keys
                .iter()
                .copied()
                .filter(|key| !catalog.patterns.contains_key(key))
                .collect();
            assert!(
                missing.is_empty(),
                "locale {locale} is missing {} English message key(s), sample: {:?}",
                missing.len(),
                &missing[..missing.len().min(10)]
            );
        }
    }

    #[test]
    fn empty_stub_entries_fall_back_to_english_without_affecting_neighbors() {
        let i18n = FluentI18n::new([
            FluentCatalog::parse(
                "en",
                "foo = English fallback\nfield =\n    .label = English label\n    .placeholder = English placeholder\nafter = After English\n",
            ),
            FluentCatalog::parse(
                "ja",
                "foo =\nfield =\n    .label =\n    .placeholder = 日本語プレースホルダー\nafter = 日本語の続き\n",
            ),
        ]);

        assert_eq!(i18n.format("ja", "foo", &[]), "English fallback");
        assert_eq!(i18n.format("ja", "field.label", &[]), "English label");
        assert_eq!(
            i18n.format("ja", "field.placeholder", &[]),
            "日本語プレースホルダー"
        );
        assert_eq!(i18n.format("ja", "after", &[]), "日本語の続き");
    }

    #[test]
    fn duplicate_keys_keep_last_definition_in_compact_arena() {
        let i18n = FluentI18n::new([FluentCatalog::parse(
            "en",
            "dup = First\nother = Keep\ndup = Second\n",
        )]);
        assert_eq!(i18n.format("en", "dup", &[]), "Second");
        assert_eq!(i18n.format("en", "other", &[]), "Keep");
    }

    #[test]
    fn maps_platform_locale_names_to_bundled_catalogues() {
        let available = &I18N_STORE.0;
        for (requested, expected) in [
            ("zh-CN", Some("zh-Hans")),
            ("zh_CN.UTF-8", Some("zh-Hans")),
            ("zh-SG", Some("zh-Hans")),
            ("zh-TW", Some("zh-Hant")),
            ("zh_HK", Some("zh-Hant")),
            ("zh-Hant-CN", Some("zh-Hant")),
            ("ja-JP", Some("ja")),
            ("ko_KR.UTF-8", Some("ko")),
            ("nb_NO", Some("nb-NO")),
            ("en-x-owo", Some("en-x-owo")),
            ("C.UTF-8", None),
            ("unknown", None),
        ] {
            assert_eq!(
                supported_locale(requested, available),
                expected,
                "{requested}"
            );
        }
    }
}
