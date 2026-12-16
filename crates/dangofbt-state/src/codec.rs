use std::collections::BTreeMap;
use std::fmt::{self, Write};

const MAX_DEPTH: usize = 128;

pub(crate) type Object = BTreeMap<String, Value>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Value {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<Self>),
    Object(Object),
}

impl Value {
    pub(crate) fn as_object(&self) -> Option<&Object> {
        if let Self::Object(value) = self {
            Some(value)
        } else {
            None
        }
    }

    pub(crate) fn as_object_mut(&mut self) -> Option<&mut Object> {
        if let Self::Object(value) = self {
            Some(value)
        } else {
            None
        }
    }

    pub(crate) fn as_array(&self) -> Option<&[Self]> {
        if let Self::Array(value) = self {
            Some(value)
        } else {
            None
        }
    }

    pub(crate) fn as_str(&self) -> Option<&str> {
        if let Self::String(value) = self {
            Some(value)
        } else {
            None
        }
    }

    pub(crate) fn as_bool(&self) -> Option<bool> {
        if let Self::Bool(value) = self {
            Some(*value)
        } else {
            None
        }
    }

    pub(crate) fn as_i32(&self) -> Option<i32> {
        if let Self::Number(value) = self {
            value.parse().ok()
        } else {
            None
        }
    }

    pub(crate) fn as_f32(&self) -> Option<f32> {
        if let Self::Number(value) = self {
            value.parse::<f32>().ok().filter(|value| value.is_finite())
        } else {
            None
        }
    }
}

impl From<bool> for Value {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<i32> for Value {
    fn from(value: i32) -> Self {
        Self::Number(value.to_string())
    }
}

impl From<String> for Value {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for Value {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ParseError {
    format: &'static str,
    location: usize,
    message: &'static str,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}: {}", self.format, self.location, self.message)
    }
}

impl std::error::Error for ParseError {}

struct Json<'a> {
    text: &'a str,
    at: usize,
}

pub(crate) fn parse_json(text: &str) -> Result<Value, ParseError> {
    let mut parser = Json { text, at: 0 };
    let value = parser.value(0)?;
    parser.whitespace();
    if parser.peek().is_some() {
        return Err(parser.error("trailing content"));
    }
    Ok(value)
}

impl Json<'_> {
    fn error(&self, message: &'static str) -> ParseError {
        ParseError {
            format: "JSON byte",
            location: self.at,
            message,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    fn consume(&mut self, byte: u8) -> bool {
        if self.peek() != Some(byte) {
            return false;
        }
        self.at += 1;
        true
    }

    fn require(&mut self, byte: u8, message: &'static str) -> Result<(), ParseError> {
        if self.consume(byte) {
            Ok(())
        } else {
            Err(self.error(message))
        }
    }

    fn skip(&mut self, predicate: impl Fn(u8) -> bool) {
        while self.peek().is_some_and(&predicate) {
            self.at += 1;
        }
    }

    fn whitespace(&mut self) {
        self.skip(|byte| matches!(byte, b' ' | b'\t' | b'\n' | b'\r'));
    }

    fn value(&mut self, depth: usize) -> Result<Value, ParseError> {
        if depth > MAX_DEPTH {
            return Err(self.error("nesting limit exceeded"));
        }
        self.whitespace();
        match self.peek() {
            Some(b'"') => Ok(Value::String(self.string()?)),
            Some(b'[') => self.array(depth + 1),
            Some(b'{') => self.object(depth + 1),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(b't') => self.literal("true", Value::Bool(true)),
            Some(b'f') => self.literal("false", Value::Bool(false)),
            Some(b'n') => self.literal("null", Value::Null),
            _ => Err(self.error("expected a value")),
        }
    }

    fn literal(&mut self, literal: &str, value: Value) -> Result<Value, ParseError> {
        if self.text[self.at..].starts_with(literal) {
            self.at += literal.len();
            Ok(value)
        } else {
            Err(self.error("invalid literal"))
        }
    }

    fn array(&mut self, depth: usize) -> Result<Value, ParseError> {
        self.at += 1;
        self.whitespace();
        let mut array = Vec::new();
        if self.consume(b']') {
            return Ok(Value::Array(array));
        }
        loop {
            array.push(self.value(depth)?);
            self.whitespace();
            if self.consume(b']') {
                return Ok(Value::Array(array));
            }
            self.require(b',', "expected ',' or ']'")?;
        }
    }

    fn object(&mut self, depth: usize) -> Result<Value, ParseError> {
        self.at += 1;
        self.whitespace();
        let mut object = Object::new();
        if self.consume(b'}') {
            return Ok(Value::Object(object));
        }
        loop {
            self.whitespace();
            let key = self.string()?;
            self.whitespace();
            self.require(b':', "expected ':' after key")?;
            if object.insert(key, self.value(depth)?).is_some() {
                return Err(self.error("duplicate key"));
            }
            self.whitespace();
            if self.consume(b'}') {
                return Ok(Value::Object(object));
            }
            self.require(b',', "expected ',' or '}'")?;
        }
    }

    fn number(&mut self) -> Result<Value, ParseError> {
        let start = self.at;
        self.consume(b'-');
        if !self.consume(b'0') {
            self.digits()?;
        }
        if self.consume(b'.') {
            self.digits()?;
        }
        if self.consume(b'e') || self.consume(b'E') {
            if !self.consume(b'+') {
                self.consume(b'-');
            }
            self.digits()?;
        }
        Ok(Value::Number(self.text[start..self.at].to_owned()))
    }

    fn digits(&mut self) -> Result<(), ParseError> {
        let start = self.at;
        self.skip(|byte| byte.is_ascii_digit());
        if self.at == start {
            Err(self.error("expected a digit"))
        } else {
            Ok(())
        }
    }

    fn string(&mut self) -> Result<String, ParseError> {
        self.require(b'"', "expected a quoted string")?;
        let mut start = self.at;
        let mut result = String::new();
        loop {
            match self.peek() {
                Some(b'"') => {
                    result.push_str(&self.text[start..self.at]);
                    self.at += 1;
                    return Ok(result);
                }
                Some(b'\\') => {
                    result.push_str(&self.text[start..self.at]);
                    self.at += 1;
                    let Some(escape) = self.peek() else {
                        return Err(self.error("incomplete escape"));
                    };
                    self.at += 1;
                    result.push(match escape {
                        b'"' => '"',
                        b'\\' => '\\',
                        b'/' => '/',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'u' => self.unicode_escape()?,
                        _ => return Err(self.error("invalid escape")),
                    });
                    start = self.at;
                }
                Some(0..=31) => return Err(self.error("unescaped control character")),
                Some(_) => self.at += 1,
                None => return Err(self.error("unterminated string")),
            }
        }
    }

    fn unicode_escape(&mut self) -> Result<char, ParseError> {
        let first = u32::from(self.hex_quad()?);
        let scalar = if (0xd800..=0xdbff).contains(&first) {
            self.require(b'\\', "expected low surrogate")?;
            self.require(b'u', "expected low surrogate")?;
            let second = u32::from(self.hex_quad()?);
            if !(0xdc00..=0xdfff).contains(&second) {
                return Err(self.error("invalid low surrogate"));
            }
            0x10000 + ((first - 0xd800) << 10) + (second - 0xdc00)
        } else {
            first
        };
        char::from_u32(scalar).ok_or_else(|| self.error("invalid Unicode scalar"))
    }

    fn hex_quad(&mut self) -> Result<u16, ParseError> {
        let mut num = 0;
        for _ in 0..4 {
            let digit = match self.peek() {
                Some(byte @ b'0'..=b'9') => byte - b'0',
                Some(byte @ b'a'..=b'f') => byte - b'a' + 10,
                Some(byte @ b'A'..=b'F') => byte - b'A' + 10,
                _ => return Err(self.error("invalid Unicode escape")),
            };
            self.at += 1;
            num = num * 16 + u16::from(digit);
        }
        Ok(num)
    }
}

pub(crate) fn encode_json(value: &Value) -> String {
    let mut out = String::new();
    write_json(&mut out, value);
    out
}

pub(crate) fn encode_object(object: &Object) -> String {
    let mut out = String::new();
    write_object(&mut out, object);
    out
}

fn write_json(out: &mut String, value: &Value) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Number(value) => out.push_str(value),
        Value::String(value) => write_string(out, value),
        Value::Array(values) => {
            out.push('[');
            for (index, item) in values.iter().enumerate() {
                if index != 0 {
                    out.push(',');
                }
                write_json(out, item);
            }
            out.push(']');
        }
        Value::Object(values) => write_object(out, values),
    }
}

fn write_object(out: &mut String, object: &Object) {
    out.push('{');
    for (index, (key, item)) in object.iter().enumerate() {
        if index != 0 {
            out.push(',');
        }
        write_string(out, key);
        out.push(':');
        write_json(out, item);
    }
    out.push('}');
}

fn write_string(out: &mut String, value: &str) {
    out.push('"');
    for scalar in value.chars() {
        match scalar {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{0}'..='\u{1f}' => write!(out, "\\u{:04x}", u32::from(scalar))
                .expect("writing to a String cannot fail"),
            _ => out.push(scalar),
        }
    }
    out.push('"');
}

#[derive(Clone, Copy)]
struct YamlLine<'a> {
    number: usize,
    indent: usize,
    text: &'a str,
}

impl YamlLine<'_> {
    fn error(&self, message: &'static str) -> ParseError {
        ParseError {
            format: "YAML line",
            location: self.number,
            message,
        }
    }
}

/// The legacy writer produces block maps and scalar lists, plus simple flow collections.
/// YAML tags, aliases, multi-line scalar continuations, and implicit typed map keys are not used.
pub(crate) fn parse_yaml(text: &str) -> Result<Object, ParseError> {
    let mut lines = Vec::new();
    let mut started = false;
    let mut ended = false;
    for (index, raw) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let text = raw.trim_start_matches(' ');
        let mut line = YamlLine {
            number: index + 1,
            indent: raw.len() - text.len(),
            text,
        };
        if text.starts_with('\t') {
            return Err(line.error("tabs are not indentation"));
        }
        line.text = without_comment(text).trim_end();
        if line.text.is_empty() {
            continue;
        }
        if line.indent == 0 && line.text == "---" && !started {
            started = true;
            continue;
        }
        if line.indent == 0 && line.text == "..." && !ended {
            ended = true;
            continue;
        }
        if ended {
            return Err(line.error("content after document end"));
        }
        started = true;
        lines.push(line);
    }
    if lines.is_empty() {
        return Ok(Object::new());
    }
    if lines[0].indent != 0 {
        return Err(lines[0].error("root must not be indented"));
    }
    let mut at = 0;
    yaml_mapping(&mut lines, &mut at, 0, 0)
}

fn yaml_mapping(
    lines: &mut [YamlLine<'_>],
    at: &mut usize,
    indent: usize,
    depth: usize,
) -> Result<Object, ParseError> {
    let mut map = Object::new();
    while let Some(&line) = lines.get(*at) {
        if line.indent < indent
            || (depth > 0 && line.indent == indent && sequence_item(line.text).is_some())
        {
            break;
        }
        if depth > MAX_DEPTH {
            return Err(line.error("nesting limit exceeded"));
        }
        if line.indent != indent {
            return Err(line.error("unexpected indentation"));
        }
        *at += 1;
        let (key, text) = if let Some(key) = line.text.strip_prefix("? ") {
            // SnakeYAML writes an empty tracker ID as `? ""` followed by `: customName: ...`.
            let Value::String(key) = yaml_scalar(&line, key.trim_start(), depth)? else {
                return Err(line.error("expected a string mapping key"));
            };
            let next = lines
                .get_mut(*at)
                .filter(|next| next.indent == indent)
                .ok_or_else(|| line.error("missing explicit mapping value"))?;
            if next.text == ":" {
                *at += 1;
            } else {
                let field = next
                    .text
                    .strip_prefix(": ")
                    .ok_or_else(|| next.error("expected ':' before mapping value"))?
                    .trim_start();
                next.indent += next.text.len() - field.len();
                next.text = field;
            }
            (key, "")
        } else {
            yaml_pair(&line, line.text)?
        };
        let value = if !text.is_empty() {
            yaml_scalar(&line, text, depth)?
        } else if let Some(&next) = lines.get(*at) {
            if next.indent >= indent && sequence_item(next.text).is_some() {
                Value::Array(yaml_list(lines, at, next.indent, depth + 1)?)
            } else if next.indent > indent {
                Value::Object(yaml_mapping(lines, at, next.indent, depth + 1)?)
            } else {
                Value::Null
            }
        } else {
            Value::Null
        };
        if map.insert(key, value).is_some() {
            return Err(line.error("duplicate key"));
        }
    }
    Ok(map)
}

fn sequence_item(text: &str) -> Option<&str> {
    text.strip_prefix('-').and_then(|rest| {
        (rest.is_empty() || rest.starts_with(char::is_whitespace)).then(|| rest.trim_start())
    })
}

fn yaml_list(
    lines: &[YamlLine<'_>],
    at: &mut usize,
    indent: usize,
    depth: usize,
) -> Result<Vec<Value>, ParseError> {
    let mut list = Vec::new();
    while let Some(line) = lines.get(*at).filter(|line| line.indent == indent) {
        let Some(item) = sequence_item(line.text) else {
            break;
        };
        // Only the legacy MAC allowlist and other scalar sequences are needed.
        list.push(yaml_scalar(line, item, depth)?);
        *at += 1;
    }
    Ok(list)
}

fn yaml_pair<'a>(line: &YamlLine<'_>, text: &'a str) -> Result<(String, &'a str), ParseError> {
    let index = if text.starts_with(['\'', '"']) {
        let (_, end) = yaml_quoted(line, text)?;
        let spaces = &text[end..];
        let rest = spaces.trim_start();
        rest.starts_with(':').then_some(text.len() - rest.len())
    } else {
        text.match_indices(':').find_map(|(at, _)| {
            let after = &text[at + 1..];
            (after.is_empty() || after.starts_with(char::is_whitespace)).then_some(at)
        })
    }
    .ok_or_else(|| line.error("expected a mapping key followed by ':'"))?;
    let key = text[..index].trim_end();
    if key.is_empty() {
        return Err(line.error("empty mapping key"));
    }
    let key = if key.starts_with(['\'', '"']) {
        yaml_quoted(line, key)?.0
    } else {
        key.to_owned()
    };
    Ok((key, text[index + 1..].trim_start()))
}

fn yaml_quoted(line: &YamlLine<'_>, text: &str) -> Result<(String, usize), ParseError> {
    if text.starts_with('"') {
        let mut parser = Json { text, at: 0 };
        let value = parser.string().map_err(|error| line.error(error.message))?;
        return Ok((value, parser.at));
    }
    let mut start = 1;
    let mut value = String::new();
    while let Some(end) = text[start..].find('\'').map(|index| index + start) {
        value.push_str(&text[start..end]);
        if text.as_bytes().get(end + 1) != Some(&b'\'') {
            return Ok((value, end + 1));
        }
        value.push('\'');
        start = end + 2;
    }
    Err(line.error("unterminated single-quoted string"))
}

fn yaml_scalar(line: &YamlLine<'_>, text: &str, depth: usize) -> Result<Value, ParseError> {
    if depth > MAX_DEPTH {
        return Err(line.error("nesting limit exceeded"));
    }
    if text.starts_with(['\'', '"']) {
        let (value, end) = yaml_quoted(line, text)?;
        if !text[end..].trim().is_empty() {
            return Err(line.error("trailing content after quoted scalar"));
        }
        return Ok(Value::String(value));
    }
    if text.starts_with(['[', '{']) {
        return yaml_flow(line, text, depth);
    }
    if text.starts_with(['&', '*', '!', '|', '>']) {
        return Err(line.error("unsupported YAML scalar"));
    }
    Ok(match text {
        "" | "null" | "Null" | "NULL" | "~" => Value::Null,
        "true" | "True" | "TRUE" => Value::Bool(true),
        "false" | "False" | "FALSE" => Value::Bool(false),
        value => match value.parse::<f64>() {
            Ok(number) if number.is_finite() => Value::Number(number.to_string()),
            _ => Value::from(value),
        },
    })
}

fn yaml_flow(line: &YamlLine<'_>, text: &str, depth: usize) -> Result<Value, ParseError> {
    if let Ok(value) = parse_json(text) {
        return Ok(value);
    }
    let is_map = text.starts_with('{');
    let close = if is_map { '}' } else { ']' };
    let mut rest = text[1..]
        .strip_suffix(close)
        .ok_or_else(|| line.error("unclosed flow collection"))?
        .trim();
    let mut array = Vec::new();
    let mut object = Object::new();
    while !rest.is_empty() {
        let mut delimiters = Vec::new();
        let end = scan_plain(rest, |_, byte| match byte {
            b'[' => {
                delimiters.push(b']');
                false
            }
            b'{' => {
                delimiters.push(b'}');
                false
            }
            b']' | b'}' => delimiters.pop() != Some(byte),
            b',' => delimiters.is_empty(),
            _ => false,
        });
        if !delimiters.is_empty() || end < rest.len() && rest.as_bytes()[end] != b',' {
            return Err(line.error("unmatched flow delimiter"));
        }
        let item = rest[..end].trim_end();
        if item.is_empty() {
            return Err(line.error("empty flow entry"));
        }
        if is_map {
            let (key, value) = yaml_pair(line, item)?;
            if object
                .insert(key, yaml_scalar(line, value, depth + 1)?)
                .is_some()
            {
                return Err(line.error("duplicate key"));
            }
        } else {
            array.push(yaml_scalar(line, item, depth + 1)?);
        }
        rest = rest.get(end + 1..).unwrap_or_default().trim_start();
    }
    Ok(if is_map {
        Value::Object(object)
    } else {
        Value::Array(array)
    })
}

fn without_comment(text: &str) -> &str {
    &text[..scan_plain(text, |index, byte| {
        byte == b'#' && (index == 0 || text.as_bytes()[index - 1].is_ascii_whitespace())
    })]
}

fn scan_plain(text: &str, mut stop: impl FnMut(usize, u8) -> bool) -> usize {
    let bytes = text.as_bytes();
    let mut index = 0;
    let mut quote = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if quote == 0 {
            if stop(index, byte) {
                return index;
            }
            if matches!(byte, b'\'' | b'"')
                && (index == 0
                    || matches!(bytes[index - 1], b' ' | b'\t' | b':' | b'[' | b'{' | b','))
            {
                quote = byte;
            }
        } else if (quote == b'"' && byte == b'\\')
            || (quote == b'\'' && byte == quote && bytes.get(index + 1) == Some(&quote))
        {
            index += 1;
        } else if byte == quote {
            quote = 0;
        }
        index += 1;
    }
    bytes.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_is_deterministic_and_preserves_numeric_precision() {
        let json =
            r#"{"z":-1.25e+3,"a":[true,false,null,9007199254740993,"\b\u00e9\ud83d\ude00"]}"#;
        let parsed = parse_json(json).unwrap();
        let canonical = encode_json(&parsed);
        assert_eq!(
            canonical,
            r#"{"a":[true,false,null,9007199254740993,"\u0008é😀"],"z":-1.25e+3}"#
        );
        assert_eq!(parse_json(&canonical), Ok(parsed));
    }

    #[test]
    fn malformed_json_reports_position() {
        for json in [
            "{",
            "[1,]",
            "01",
            "1e+",
            "true x",
            r#""\ud800""#,
            r#""\udc00""#,
            r#"{"x":1,"x":2}"#,
            "\"\n\"",
            "-",
            "[+1]",
        ] {
            let error = parse_json(json).unwrap_err();
            assert_eq!(error.format, "JSON byte", "{json:?}");
            assert!(error.location <= json.len(), "{json:?}");
        }
        let deeply_nested = format!(
            "{}null{}",
            "[".repeat(MAX_DEPTH + 1),
            "]".repeat(MAX_DEPTH + 1)
        );
        assert!(parse_json(&deeply_nested).is_err());
    }

    #[test]
    fn yaml_explicit_keys_keep_compact_mapping_fields_and_siblings_separate() {
        let parsed = parse_yaml(
            "trackers:\n  ? \"\"\n  : customName: null\n    hide: false\n  ? 'other'\n  :\n    hide: true\n",
        )
        .unwrap();
        let trackers = parsed["trackers"].as_object().unwrap();
        let unnamed = trackers[""].as_object().unwrap();
        assert_eq!(unnamed["customName"], Value::Null);
        assert_eq!(unnamed["hide"], Value::Bool(false));
        let other = trackers["other"].as_object().unwrap();
        assert_eq!(other["hide"], Value::Bool(true));
    }

    #[test]
    fn yaml_supports_legacy_mac_keys_quotes_and_lists() {
        let parsed = parse_yaml("---\ntrackers:\n  udp://AA:BB:CC:DD:EE:01/0: # chest\n    'x': 'user''s # tracker'\n    name: O'Brien # remove\nknownDevices:\n- \"AA:BB:CC:DD:EE:01\"\n- 'dd:bb:cc:dd:ee:02'\nprobe: [12, true, {x: .5, y: -2}]\n...").unwrap();
        assert_eq!(parsed["knownDevices"].as_array().unwrap().len(), 2);
        let trackers = parsed["trackers"].as_object().unwrap();
        let tracker = trackers["udp://AA:BB:CC:DD:EE:01/0"].as_object().unwrap();
        assert_eq!(tracker["x"].as_str(), Some("user's # tracker"));
        assert_eq!(tracker["name"].as_str(), Some("O'Brien"));
        let probe = parsed["probe"].as_array().unwrap();
        assert_eq!(probe[2].as_object().unwrap()["x"].as_f32(), Some(0.5));
        for invalid in [
            "a: 1\na: 2",
            "a:\n\tx: 0",
            "a: [1,2}",
            "a: 'unterminated",
            "a: 'x' trailing",
            "a: 1\n  b: 2",
            "? \"\"\nother: true",
            "? \"\"\n: x: 1\n  x: 2",
            "? \"\"\n: x: 1\n\"\": {}",
        ] {
            assert!(parse_yaml(invalid).is_err(), "{invalid}");
        }
    }
}
