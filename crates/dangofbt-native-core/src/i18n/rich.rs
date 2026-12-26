use std::borrow::Cow;

/// Text or a named link slot from a formatted locale message. No HTML is sent to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiLocaleSpan {
    /// Ordinary text.
    Text(String),
    /// Bold emphasis.
    Bold(String),
    /// A link to DangoVR's documentation.
    DocsLink { label: String, path: Option<String> },
    /// A link to the project's Discord server.
    DiscordLink { label: String },
    /// A call-site-defined link slot, identified by the catalog's tag rather than a URL.
    ExternalLink { label: String, tag: String },
}

#[derive(Clone, Copy)]
struct Tag<'text> {
    name: &'text str,
    path: Option<&'text str>,
}

impl Tag<'_> {
    fn span(self, label: String) -> UiLocaleSpan {
        match self.name {
            "b" => UiLocaleSpan::Bold(label),
            "docs" => UiLocaleSpan::DocsLink {
                label,
                path: self.path.map(|path| unescape(path).into_owned()),
            },
            "discord" => UiLocaleSpan::DiscordLink { label },
            tag => UiLocaleSpan::ExternalLink {
                label,
                tag: tag.to_owned(),
            },
        }
    }
}

/// Parses balanced catalog tags into spans. Nested tags keep their text and the outer tag's role.
/// Unmatched or mismatched markup is displayed literally.
#[must_use]
pub fn parse_rich_text(text: &str) -> Vec<UiLocaleSpan> {
    let mut spans = Vec::new();
    let mut stack: Vec<Tag<'_>> = Vec::new();
    let mut literal_start = 0;
    let mut markup_start = 0;
    let mut label_start = 0;
    let mut label = String::new();
    let mut cursor = 0;

    while let Some(relative) = text[cursor..].find('<') {
        let start = cursor + relative;
        let Some(next) = text[start + 1..].find(['<', '>']) else {
            break;
        };
        let close = start + 1 + next;
        if text.as_bytes()[close] == b'<' {
            cursor = close;
            continue;
        }
        cursor = close + 1;
        let markup = &text[start + 1..close];
        if let Some(name) = markup.strip_prefix('/') {
            if stack.last().is_some_and(|tag| tag.name == name.trim_end()) {
                label.push_str(&unescape(&text[label_start..start]));
                label_start = cursor;
                if let Some(tag) = stack.pop()
                    && stack.is_empty()
                {
                    push_text(&mut spans, &text[literal_start..markup_start]);
                    spans.push(tag.span(std::mem::take(&mut label)));
                    literal_start = cursor;
                }
            } else {
                stack.clear();
            }
        } else if let Some(tag) = opening_tag(markup) {
            if stack.is_empty() {
                markup_start = start;
                label.clear();
            } else {
                label.push_str(&unescape(&text[label_start..start]));
            }
            stack.push(tag);
            label_start = cursor;
        }
    }

    push_text(&mut spans, &text[literal_start..]);
    spans
}

fn push_text(spans: &mut Vec<UiLocaleSpan>, text: &str) {
    if !text.is_empty() {
        spans.push(UiLocaleSpan::Text(unescape(text).into_owned()));
    }
}

fn opening_tag(markup: &str) -> Option<Tag<'_>> {
    let name_end = markup.find(char::is_whitespace).unwrap_or(markup.len());
    let (name, attrs) = markup.split_at(name_end);
    let mut bytes = name.bytes();
    if !bytes.next().is_some_and(|byte| byte.is_ascii_alphabetic())
        || !bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
    {
        return None;
    }
    let attrs = attrs.trim();
    let path = if attrs.is_empty() {
        None
    } else {
        let (attr, value) = attrs.split_once('=')?;
        if name != "docs" || attr.trim_end() != "path" {
            return None;
        }
        let value = value.trim_start();
        let quote = value
            .chars()
            .next()
            .filter(|quote| matches!(quote, '"' | '\''))?;
        let value = value.strip_prefix(quote)?.strip_suffix(quote)?;
        if value.contains(quote) {
            return None;
        }
        Some(value)
    };
    Some(Tag { name, path })
}

pub(super) fn escape_into(text: &str, out: &mut String) {
    let mut start = 0;
    for (index, escaped) in text.bytes().enumerate().filter_map(|(index, byte)| {
        let escaped = match byte {
            b'&' => "&amp;",
            b'<' => "&lt;",
            b'>' => "&gt;",
            _ => return None,
        };
        Some((index, escaped))
    }) {
        out.push_str(&text[start..index]);
        out.push_str(escaped);
        start = index + 1;
    }
    out.push_str(&text[start..]);
}

fn unescape(mut text: &str) -> Cow<'_, str> {
    let Some(mut next) = text.find('&') else {
        return Cow::Borrowed(text);
    };
    let mut decoded = String::with_capacity(text.len());
    loop {
        decoded.push_str(&text[..next]);
        text = &text[next + 1..];
        if let Some(tail) = text.strip_prefix("amp;") {
            decoded.push('&');
            text = tail;
        } else if let Some(tail) = text.strip_prefix("lt;") {
            decoded.push('<');
            text = tail;
        } else if let Some(tail) = text.strip_prefix("gt;") {
            decoded.push('>');
            text = tail;
        } else {
            decoded.push('&');
        }
        let Some(at) = text.find('&') else {
            decoded.push_str(text);
            return Cow::Owned(decoded);
        };
        next = at;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_nested_labels_and_malformed_markup() {
        assert_eq!(
            parse_rich_text(
                "<docs path='/setup'>Set <b>up</b></docs> <b>broken</docs> <discord>chat</discord>"
            ),
            [
                UiLocaleSpan::DocsLink {
                    label: "Set up".into(),
                    path: Some("/setup".into())
                },
                UiLocaleSpan::Text(" <b>broken</docs> ".into()),
                UiLocaleSpan::DiscordLink {
                    label: "chat".into()
                },
            ],
        );
        assert_eq!(
            parse_rich_text("angle < and unclosed <docs>here"),
            [UiLocaleSpan::Text("angle < and unclosed <docs>here".into())]
        );
    }
}
