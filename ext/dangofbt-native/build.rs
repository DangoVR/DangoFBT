use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(windows)]
#[path = "build/windows_shaders.rs"]
mod windows_shaders;

fn format_utc_iso_secs(now: SystemTime) -> String {
    let secs = now
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs());
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hour = rem / 3600;
    let minute = (rem % 3600) / 60;
    let second = rem % 60;
    // Howard Hinnant's civil-from-days algorithm.
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

fn extract_json_string_field(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let after_key = json.split_once(&needle)?.1;
    let after_colon = after_key.trim_start().strip_prefix(':')?.trim_start();
    let rest = after_colon.strip_prefix('"')?;
    let mut out = String::new();
    let mut escaped = false;
    for ch in rest.chars() {
        if escaped {
            out.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return (!out.trim().is_empty()).then_some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

fn extract_json_object_block<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\"");
    let after_key = json.split_once(&needle)?.1;
    let after_colon = after_key.trim_start().strip_prefix(':')?.trim_start();
    if !after_colon.starts_with('{') {
        return None;
    }
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    for (idx, ch) in after_colon.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '{' => depth += 1,
            '}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(&after_colon[..=idx]);
                }
            }
            _ => {}
        }
    }
    None
}

fn extract_json_u64_field(json: &str, key: &str) -> Option<u64> {
    let needle = format!("\"{key}\"");
    let after_key = json.split_once(&needle)?.1;
    let after_colon = after_key.trim_start().strip_prefix(':')?.trim_start();
    let digits_len = after_colon
        .bytes()
        .take_while(|byte| byte.is_ascii_digit())
        .count();
    if digits_len == 0 {
        return None;
    }
    let next = after_colon.as_bytes().get(digits_len).copied();
    if matches!(next, Some(b'.' | b'e' | b'E')) {
        return None;
    }
    after_colon[..digits_len].parse::<u64>().ok()
}

fn resolve_git_path(base: &Path, raw: &str) -> PathBuf {
    let path = PathBuf::from(raw.trim());
    if path.is_absolute() {
        path
    } else {
        base.join(path)
    }
}

fn resolve_git_dirs(repo_root: &Path) -> Option<(PathBuf, PathBuf)> {
    let dot_git = repo_root.join(".git");
    if dot_git.is_dir() {
        return Some((dot_git.clone(), dot_git));
    }
    if dot_git.is_file()
        && let Ok(content) = fs::read_to_string(&dot_git)
        && let Some(raw_git_dir) = content.trim().strip_prefix("gitdir:")
    {
        let git_dir = resolve_git_path(repo_root, raw_git_dir);
        let commondir_file = git_dir.join("commondir");
        let common_dir = if commondir_file.is_file()
            && let Ok(raw_common) = fs::read_to_string(&commondir_file)
            && !raw_common.trim().is_empty()
        {
            resolve_git_path(&git_dir, &raw_common)
        } else {
            git_dir.clone()
        };
        return Some((git_dir, common_dir));
    }
    None
}

fn emit_git_rerun_watches(git_dir: &Path, common_dir: &Path) {
    let git_head = git_dir.join("HEAD");
    if git_head.is_file() {
        println!("cargo:rerun-if-changed={}", git_head.display());
    }
    let logs_head = git_dir.join("logs/HEAD");
    if logs_head.is_file() {
        println!("cargo:rerun-if-changed={}", logs_head.display());
    }
    let packed_refs = common_dir.join("packed-refs");
    if packed_refs.is_file() {
        println!("cargo:rerun-if-changed={}", packed_refs.display());
    }
    if let Ok(head) = fs::read_to_string(&git_head)
        && let Some(ref_path) = head.trim().strip_prefix("ref: ")
    {
        let worktree_ref = git_dir.join(ref_path);
        let common_ref = common_dir.join(ref_path);
        if worktree_ref.is_file() {
            println!("cargo:rerun-if-changed={}", worktree_ref.display());
        } else if common_ref.is_file() {
            println!("cargo:rerun-if-changed={}", common_ref.display());
        } else {
            let mut ancestor = common_ref.parent();
            while let Some(dir) = ancestor {
                if dir.is_dir() {
                    println!("cargo:rerun-if-changed={}", dir.display());
                    break;
                }
                if dir == common_dir {
                    break;
                }
                ancestor = dir.parent();
            }
        }
    }
}

fn emit_build_metadata(manifest_dir: &Path) {
    println!("cargo:rerun-if-env-changed=DANGOFBT_BUILD_GIT_SHA");
    println!("cargo:rerun-if-env-changed=DANGOFBT_BUILD_TIME_UTC");
    println!("cargo:rerun-if-env-changed=SLIMEVR_BUILD_GIT_SHA");
    println!("cargo:rerun-if-env-changed=SLIMEVR_BUILD_TIME_UTC");
    println!("cargo:rerun-if-changed=../../nsh.json");
    let repo_root = manifest_dir.join("../..");
    let nsh_json = fs::read_to_string(repo_root.join("nsh.json")).ok();
    let app_name = nsh_json
        .as_deref()
        .and_then(|json| extract_json_string_field(json, "name"))
        .unwrap_or_else(|| "DangoFBT".to_owned());
    let app_id = nsh_json
        .as_deref()
        .and_then(|json| extract_json_string_field(json, "id"))
        .unwrap_or_else(|| "dev.dangovr.dangofbt".to_owned());
    let app_version = nsh_json
        .as_deref()
        .and_then(|json| extract_json_string_field(json, "version"))
        .unwrap_or_else(|| env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.1.0".to_owned()));
    let app_build = nsh_json
        .as_deref()
        .and_then(|json| extract_json_u64_field(json, "build"))
        .unwrap_or(0);
    let updater_block = nsh_json
        .as_deref()
        .and_then(|json| extract_json_object_block(json, "updater"));
    let updater_url = updater_block
        .and_then(|block| extract_json_string_field(block, "url"))
        .unwrap_or_default();
    let updater_public_key = updater_block
        .and_then(|block| extract_json_string_field(block, "publicKey"))
        .unwrap_or_default();
    println!("cargo:rustc-env=DANGOFBT_APP_NAME={app_name}");
    println!("cargo:rustc-env=DANGOFBT_APP_ID={app_id}");
    println!("cargo:rustc-env=DANGOFBT_APP_VERSION={app_version}");
    println!("cargo:rustc-env=DANGOFBT_APP_BUILD={app_build}");
    println!("cargo:rustc-env=DANGOFBT_UPDATER_URL={updater_url}");
    println!("cargo:rustc-env=DANGOFBT_UPDATER_PUBLIC_KEY={updater_public_key}");
    let git_dirs = resolve_git_dirs(&repo_root);
    if let Some((git_dir, common_dir)) = &git_dirs {
        emit_git_rerun_watches(git_dir, common_dir);
    }
    let sha_file = repo_root.join(".dangofbt-git-sha");
    if sha_file.is_file() {
        println!("cargo:rerun-if-changed=../../.dangofbt-git-sha");
    }

    let git_sha = env::var("DANGOFBT_BUILD_GIT_SHA")
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .or_else(|| {
            env::var("SLIMEVR_BUILD_GIT_SHA")
                .ok()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
        })
        .or_else(|| {
            git_dirs.as_ref()?;
            Command::new("git")
                .args(["rev-parse", "--short", "HEAD"])
                .current_dir(&repo_root)
                .output()
                .ok()
                .filter(|out| out.status.success())
                .and_then(|out| String::from_utf8(out.stdout).ok())
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
        })
        .or_else(|| {
            fs::read_to_string(&sha_file)
                .ok()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
        })
        .unwrap_or_else(|| "unknown".to_owned());

    let build_time = env::var("DANGOFBT_BUILD_TIME_UTC")
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .or_else(|| {
            env::var("SLIMEVR_BUILD_TIME_UTC")
                .ok()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
        })
        .unwrap_or_else(|| format_utc_iso_secs(SystemTime::now()));

    println!("cargo:rustc-env=DANGOFBT_BUILD_GIT_SHA={git_sha}");
    println!("cargo:rustc-env=DANGOFBT_BUILD_TIME_UTC={build_time}");
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    emit_build_metadata(&manifest_dir);
    let i18n_root = manifest_dir.join("../../assets/i18n");
    println!("cargo:rerun-if-changed=../../assets/i18n");

    let mut locales = Vec::new();
    if let Ok(entries) = fs::read_dir(&i18n_root) {
        for entry in entries.flatten() {
            let ftl = entry.path().join("translation.ftl");
            if ftl.is_file()
                && let Ok(name) = entry.file_name().into_string()
            {
                println!("cargo:rerun-if-changed=../../assets/i18n/{name}/translation.ftl");
                locales.push(name);
            }
        }
    }
    locales.sort_unstable();

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let mut out = String::from("const EMBEDDED_I18N_CATALOGS: &[(&str, EmbeddedSource)] = &[\n");
    for locale in &locales {
        let source = fs::read_to_string(i18n_root.join(locale).join("translation.ftl"))
            .unwrap_or_else(|err| panic!("read {locale}/translation.ftl: {err}"));
        let filename = format!("{locale}.ftl.deflate");
        let file = fs::File::create(out_dir.join(&filename)).expect("create compressed catalog");
        let mut encoder = flate2::write::DeflateEncoder::new(file, flate2::Compression::fast());
        encoder
            .write_all(source.as_bytes())
            .expect("compress catalog");
        encoder.finish().expect("finish compressed catalog");
        let _ = writeln!(
            out,
            "    ({locale:?}, EmbeddedSource {{ deflated: include_bytes!({filename:?}), len: {} }}),",
            source.len()
        );
    }
    out.push_str("];\n");

    #[cfg(windows)]
    if env::var_os("CARGO_CFG_WINDOWS").is_some() {
        windows_shaders::build(&out_dir);
        println!("cargo:rerun-if-env-changed=DANGOFBT_PACKAGE_TTF");
        if let Some(path) = env::var_os("DANGOFBT_PACKAGE_TTF") {
            const FONT: &str = "../../assets/fonts/NotoSansSC-UI[wght].woff2";
            println!("cargo:rerun-if-changed={FONT}");
            let font = fs::read(manifest_dir.join(FONT)).expect("read Noto Sans SC");
            let ttf = wuff::decompress_woff2(&font).expect("decode Noto Sans SC");
            fs::write(path, ttf).expect("stage Noto Sans SC for DirectWrite");
        }
    }
    fs::write(out_dir.join("embedded_i18n.rs"), out).expect("write embedded_i18n.rs");
}
