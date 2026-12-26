//! Pure-std OpenVR path, chaperone universe and render model lookup.

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct StandingOrigin {
    pub translation: [f32; 3],
    pub yaw: f32,
}

impl StandingOrigin {
    /// Maps standing coordinates into raw tracking space: `Ry(yaw) * p - translation`.
    #[must_use]
    pub fn to_raw(self) -> [[f32; 4]; 3] {
        let [x, y, z] = self.translation;
        let (s, c) = self.yaw.sin_cos();
        [[c, 0.0, s, -x], [0.0, 1.0, 0.0, -y], [-s, 0.0, c, -z]]
    }
}

/// Resolves the platform default path to `openvrpaths.vrpath`.
#[must_use]
pub fn default_openvrpaths_path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("VR_PATHREG_OVERRIDE").filter(|v| !v.is_empty()) {
        return Some(path.into());
    }
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA")
            .filter(|v| !v.is_empty())
            .map(|dir| PathBuf::from(dir).join("openvr").join("openvrpaths.vrpath"))
    }
    #[cfg(not(windows))]
    {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .filter(|v| !v.is_empty())
                    .map(|home| PathBuf::from(home).join(".config"))
            })?;
        Some(base.join("openvr").join("openvrpaths.vrpath"))
    }
}

/// Reads `config[0]/chaperone_info.vrchap` from `openvrpaths.vrpath`.
#[must_use]
pub fn default_chaperone_path_from(openvrpaths: &Path) -> Option<PathBuf> {
    let text = fs::read_to_string(openvrpaths).ok()?;
    let root = JsonParser::new(&text).parse_value(0)?;
    let config_dir = root.get("config")?.as_array()?.first()?.as_str()?;
    let chap = PathBuf::from(config_dir).join("chaperone_info.vrchap");
    chap.is_file().then_some(chap)
}

/// Searches driver-provided chaperone JSON, driver-provided chaperone path, and default
/// chaperone path (in that order) for `target` universe ID.
#[must_use]
pub fn search_universes(
    target: u64,
    driver_json: Option<&str>,
    driver_path: Option<&Path>,
    default_chap_path: Option<&Path>,
) -> Option<StandingOrigin> {
    if let Some(json) = driver_json.filter(|s| !s.trim().is_empty())
        && let Some(found) = parse_universe_from_json(json, target)
    {
        return Some(found);
    }
    if let Some(path) = driver_path.filter(|p| !p.as_os_str().is_empty())
        && let Ok(text) = fs::read_to_string(path)
        && let Some(found) = parse_universe_from_json(&text, target)
    {
        return Some(found);
    }
    if let Some(path) = default_chap_path
        && let Ok(text) = fs::read_to_string(path)
        && let Some(found) = parse_universe_from_json(&text, target)
    {
        return Some(found);
    }
    None
}

/// Parses `universes[]` from a chaperone JSON document for `target` universe ID.
#[must_use]
pub fn parse_universe_from_json(text: &str, target: u64) -> Option<StandingOrigin> {
    let root = JsonParser::new(text).parse_value(0)?;
    let universes = root.get("universes")?.as_array()?;
    for entry in universes {
        let id_val = entry.get("universeID")?;
        let parsed_id = match id_val {
            JsonVal::Number(n) => n.trim().parse::<u64>().ok()?,
            JsonVal::Str(s) => s.trim().parse::<u64>().ok()?,
            _ => continue,
        };
        if parsed_id != target {
            continue;
        }
        let standing = entry.get("standing")?;
        let trans_arr = standing.get("translation")?.as_array()?;
        let mut translation = [0.0f32; 3];
        for (dst, item) in translation.iter_mut().zip(trans_arr.iter()) {
            *dst = item.as_f64()? as f32;
        }
        let yaw = standing.get("yaw")?.as_f64()? as f32;
        return Some(StandingOrigin { translation, yaw });
    }
    None
}

/// Device-local `rotate_xyz` angles in degrees, before changing the hand basis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OpenXrHandRotation {
    Palm([f64; 3]),
    Grip([f64; 3]),
}

#[must_use]
pub fn parse_openxr_hand_rotation(text: &str) -> Option<OpenXrHandRotation> {
    let mut parser = JsonParser::new(text);
    let root = parser.parse_value(0)?;
    parser.ws();
    if parser.pos != text.len() {
        return None;
    }
    let components = root.get("components")?;
    let rotation = |name: &str| {
        let [x, y, z] = components
            .get(name)?
            .get("component_local")?
            .get("rotate_xyz")?
            .as_array()?
        else {
            return None;
        };
        let angles = [x.as_f64()?, y.as_f64()?, z.as_f64()?];
        angles.into_iter().all(f64::is_finite).then_some(angles)
    };
    rotation("openxr_handmodel")
        .map(OpenXrHandRotation::Palm)
        .or_else(|| rotation("openxr_grip").map(OpenXrHandRotation::Grip))
}

enum JsonVal {
    Null,
    Bool,
    Number(String),
    Str(String),
    Array(Vec<Self>),
    Object(Vec<(String, Self)>),
}

impl JsonVal {
    fn get(&self, key: &str) -> Option<&Self> {
        let Self::Object(fields) = self else {
            return None;
        };
        fields.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(s) => Some(s),
            _ => None,
        }
    }

    fn as_array(&self) -> Option<&[Self]> {
        match self {
            Self::Array(items) => Some(items),
            _ => None,
        }
    }

    fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Number(n) => n.parse::<f64>().ok(),
            _ => None,
        }
    }
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            bytes: text.as_bytes(),
            pos: 0,
        }
    }

    fn ws(&mut self) {
        while self
            .bytes
            .get(self.pos)
            .is_some_and(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n'))
        {
            self.pos += 1;
        }
    }

    fn parse_value(&mut self, depth: usize) -> Option<JsonVal> {
        if depth > 32 {
            return None;
        }
        self.ws();
        match *self.bytes.get(self.pos)? {
            b'"' => self.parse_string().map(JsonVal::Str),
            b'{' => self.parse_object(depth + 1),
            b'[' => self.parse_array(depth + 1),
            b't' if self.bytes.get(self.pos..self.pos + 4) == Some(b"true") => {
                self.pos += 4;
                Some(JsonVal::Bool)
            }
            b'f' if self.bytes.get(self.pos..self.pos + 5) == Some(b"false") => {
                self.pos += 5;
                Some(JsonVal::Bool)
            }
            b'n' if self.bytes.get(self.pos..self.pos + 4) == Some(b"null") => {
                self.pos += 4;
                Some(JsonVal::Null)
            }
            b'-' | b'0'..=b'9' => {
                let start = self.pos;
                while self
                    .bytes
                    .get(self.pos)
                    .is_some_and(|b| matches!(b, b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'))
                {
                    self.pos += 1;
                }
                let raw = std::str::from_utf8(&self.bytes[start..self.pos]).ok()?;
                Some(JsonVal::Number(raw.to_owned()))
            }
            _ => None,
        }
    }

    fn parse_string(&mut self) -> Option<String> {
        if self.bytes.get(self.pos) != Some(&b'"') {
            return None;
        }
        self.pos += 1;
        let mut out = String::new();
        while let Some(&b) = self.bytes.get(self.pos) {
            self.pos += 1;
            match b {
                b'"' => return Some(out),
                b'\\' => {
                    let esc = *self.bytes.get(self.pos)?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hex = std::str::from_utf8(self.bytes.get(self.pos..self.pos + 4)?)
                                .ok()?;
                            let code = u32::from_str_radix(hex, 16).ok()?;
                            self.pos += 4;
                            out.push(char::from_u32(code).unwrap_or('\u{FFFD}'));
                        }
                        _ => return None,
                    }
                }
                _ => {
                    self.pos -= 1;
                    let rest = std::str::from_utf8(&self.bytes[self.pos..]).ok()?;
                    let ch = rest.chars().next()?;
                    self.pos += ch.len_utf8();
                    out.push(ch);
                }
            }
        }
        None
    }

    fn parse_array(&mut self, depth: usize) -> Option<JsonVal> {
        self.pos += 1;
        self.ws();
        let mut items = Vec::new();
        if self.bytes.get(self.pos) == Some(&b']') {
            self.pos += 1;
            return Some(JsonVal::Array(items));
        }
        loop {
            items.push(self.parse_value(depth)?);
            self.ws();
            match *self.bytes.get(self.pos)? {
                b',' => self.pos += 1,
                b']' => {
                    self.pos += 1;
                    return Some(JsonVal::Array(items));
                }
                _ => return None,
            }
        }
    }

    fn parse_object(&mut self, depth: usize) -> Option<JsonVal> {
        self.pos += 1;
        self.ws();
        let mut fields = Vec::new();
        if self.bytes.get(self.pos) == Some(&b'}') {
            self.pos += 1;
            return Some(JsonVal::Object(fields));
        }
        loop {
            self.ws();
            let key = self.parse_string()?;
            self.ws();
            if self.bytes.get(self.pos) != Some(&b':') {
                return None;
            }
            self.pos += 1;
            let val = self.parse_value(depth)?;
            fields.push((key, val));
            self.ws();
            match *self.bytes.get(self.pos)? {
                b',' => self.pos += 1,
                b'}' => {
                    self.pos += 1;
                    return Some(JsonVal::Object(fields));
                }
                _ => return None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_integer_and_string_universe_ids() {
        let json = r#"{
            "universes": [
                {"universeID": 12345, "standing": {"translation": [1.5, 0.25, -0.5], "yaw": 0.75}},
                {"universeID": "9876543210", "standing": {"translation": [-2.0, 0.0, 3.0], "yaw": -1.2}}
            ]
        }"#;
        assert_eq!(
            parse_universe_from_json(json, 12345),
            Some(StandingOrigin {
                translation: [1.5, 0.25, -0.5],
                yaw: 0.75,
            })
        );
        assert_eq!(
            parse_universe_from_json(json, 9_876_543_210),
            Some(StandingOrigin {
                translation: [-2.0, 0.0, 3.0],
                yaw: -1.2,
            })
        );
        assert_eq!(parse_universe_from_json(json, 999), None);
    }
}
