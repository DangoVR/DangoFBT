use std::{fs, io, path::Path};

use dangofbt_host::recording::CaptureStatus;
use dangofbt_state::{ConfigStore, atomic_replace};
use nsh_core::JsonValue;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Entry {
    pub path: String,
    pub duration_ms: u64,
}

#[derive(Default)]
pub(super) struct History {
    capturing: bool,
    error: Option<String>,
}

fn same_path(a: &str, b: &str) -> bool {
    if cfg!(windows) {
        a.chars()
            .flat_map(char::to_lowercase)
            .eq(b.chars().flat_map(char::to_lowercase))
    } else {
        a == b
    }
}

fn load(path: &Path) -> io::Result<Vec<Entry>> {
    match fs::read(path) {
        Ok(data) => Ok(serde_json::from_slice(&data)?),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

fn save(path: &Path, entries: &[Entry]) -> io::Result<()> {
    fs::create_dir_all(path.parent().unwrap())?;
    atomic_replace(path, &serde_json::to_vec(entries)?).map_err(io::Error::other)
}

impl History {
    pub(super) fn capture(&mut self, config: &ConfigStore, status: &CaptureStatus) {
        if self.capturing && status.phase == "saved" && status.error.is_none() {
            self.remember(
                config,
                Entry {
                    path: status.path.clone(),
                    duration_ms: status.elapsed_ms,
                },
            );
        }
        self.capturing = matches!(status.phase, "starting" | "recording" | "saving");
    }

    pub(super) fn remember(&mut self, config: &ConfigStore, entry: Entry) {
        let path = config.directory().join("recent_recordings.json");
        let result = load(&path).and_then(|mut entries| {
            if entries.first().is_some_and(|last| {
                last.path == entry.path && last.duration_ms == entry.duration_ms
            }) {
                return Ok(());
            }
            entries.retain(|e| !same_path(&e.path, &entry.path));
            entries.insert(0, entry);
            entries.truncate(10);
            save(&path, &entries)
        });
        if let Err(e) = result {
            self.error = Some(e.to_string());
        }
    }

    pub(super) fn query(&mut self, config: &ConfigStore, forget: Option<&str>) -> JsonValue {
        let path = config.directory().join("recent_recordings.json");
        let mut error = self.error.take();
        let mut entries = match load(&path) {
            Ok(entries) => entries,
            Err(e) => return json!({"entries": [], "error": e.to_string()}),
        };
        if let Some(target) = forget
            && let Some(i) = entries.iter().position(|e| same_path(&e.path, target))
        {
            let removed = entries.remove(i);
            if let Err(e) = save(&path, &entries) {
                entries.insert(i, removed);
                error = Some(e.to_string());
            }
        }
        json!({"entries": entries, "error": error})
    }
}
