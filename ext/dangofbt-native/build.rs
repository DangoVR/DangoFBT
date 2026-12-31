use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn crate_dir() -> PathBuf {
    let manifest = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let source_marker = PathBuf::from(&manifest).join("nsh-source-dir");
    match fs::read_to_string(&source_marker) {
        Ok(dir) => {
            println!("cargo:rerun-if-changed={}", source_marker.display());
            PathBuf::from(dir.trim())
        }
        Err(_) => PathBuf::from(manifest),
    }
}

fn repo_root_from(crate_dir: &Path) -> PathBuf {
    crate_dir
        .parent()
        .and_then(Path::parent)
        .map_or_else(|| crate_dir.join("../.."), PathBuf::from)
}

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

fn mobile_updater_config_for(
    target_os: &str,
    profile: &str,
    target_abi: &str,
    mobile_package_id: Option<&str>,
    manifest: &serde_json::Value,
    env_var: impl Fn(&str) -> Option<String>,
) -> String {
    if !matches!(target_os, "android" | "ios")
        || profile != "release"
        || target_abi == "sim"
        || mobile_package_id != manifest["id"].as_str()
        || !manifest["updater"].is_object()
    {
        return String::new();
    }
    let mut config = manifest["updater"].clone();
    // App Store compliance: never embed Tier 2 dynamic package update roots on iOS.
    if target_os == "ios"
        && let Some(obj) = config.as_object_mut()
    {
        obj.remove("packages");
    }
    for key in ["id", "version", "build"] {
        config[key] = manifest[key].clone();
    }
    for (name, key) in [
        ("DANGOFBT_UPDATER_PUBLIC_KEY", "publicKey"),
        ("DANGOFBT_UPDATER_URL", "url"),
        ("DANGOFBT_UPDATER_BETA_URL", "beta"),
        ("DANGOFBT_UPDATER_NIGHTLY_URL", "nightly"),
    ] {
        if let Some(value) = env_var(name)
            && !value.trim().is_empty()
        {
            let target = match key {
                "beta" | "nightly" => &mut config["channels"],
                _ => &mut config,
            };
            target[key] = value.trim().into();
        }
    }
    config.to_string()
}

fn mobile_updater_config(manifest: &serde_json::Value) -> String {
    println!("cargo:rerun-if-env-changed=DANGOFBT_MOBILE_PACKAGE_ID");
    for name in [
        "DANGOFBT_UPDATER_PUBLIC_KEY",
        "DANGOFBT_UPDATER_URL",
        "DANGOFBT_UPDATER_BETA_URL",
        "DANGOFBT_UPDATER_NIGHTLY_URL",
    ] {
        println!("cargo:rerun-if-env-changed={name}");
    }
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let profile = env::var("PROFILE").unwrap_or_default();
    let target_abi = env::var("CARGO_CFG_TARGET_ABI").unwrap_or_default();
    let mobile_package_id = env::var("DANGOFBT_MOBILE_PACKAGE_ID").ok();
    mobile_updater_config_for(
        &target_os,
        &profile,
        &target_abi,
        mobile_package_id.as_deref(),
        manifest,
        |name| env::var(name).ok(),
    )
}

fn emit_build_metadata(repo_root: &Path) {
    println!("cargo:rerun-if-env-changed=DANGOFBT_BUILD_GIT_SHA");
    println!("cargo:rerun-if-env-changed=DANGOFBT_BUILD_TIME_UTC");
    println!("cargo:rerun-if-env-changed=SLIMEVR_BUILD_GIT_SHA");
    println!("cargo:rerun-if-env-changed=SLIMEVR_BUILD_TIME_UTC");
    let nsh_json_path = repo_root.join("nsh.json");
    println!("cargo:rerun-if-changed={}", nsh_json_path.display());
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(&nsh_json_path).expect("read nsh.json"))
            .expect("parse nsh.json");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("ios") {
        println!("cargo:rerun-if-env-changed=IPADOS_BUILD_NUMBER");
        if let Ok(build) = env::var("IPADOS_BUILD_NUMBER") {
            manifest["build"] = build.parse::<u16>().expect("IPADOS_BUILD_NUMBER").into();
        }
    }
    let app_name = manifest["name"].as_str().expect("nsh.json name");
    let app_id = manifest["id"].as_str().expect("nsh.json id");
    let app_version = manifest["version"].as_str().expect("nsh.json version");
    let app_build = manifest["build"].as_u64().expect("nsh.json build");
    let updater = &manifest["updater"];
    let updater_url = updater["url"].as_str().unwrap_or_default();
    let updater_public_key = updater["publicKey"].as_str().unwrap_or_default();
    let mobile_config = mobile_updater_config(&manifest);
    println!("cargo:rustc-env=DANGOFBT_MOBILE_UPDATER={mobile_config}");
    println!("cargo:rustc-env=DANGOFBT_APP_NAME={app_name}");
    println!("cargo:rustc-env=DANGOFBT_APP_ID={app_id}");
    println!("cargo:rustc-env=DANGOFBT_APP_VERSION={app_version}");
    println!("cargo:rustc-env=DANGOFBT_APP_BUILD={app_build}");
    println!("cargo:rustc-env=DANGOFBT_UPDATER_URL={updater_url}");
    println!("cargo:rustc-env=DANGOFBT_UPDATER_PUBLIC_KEY={updater_public_key}");
    let git_dirs = resolve_git_dirs(repo_root);
    if let Some((git_dir, common_dir)) = &git_dirs {
        emit_git_rerun_watches(git_dir, common_dir);
    }
    let sha_file = repo_root.join(".dangofbt-git-sha");
    if sha_file.is_file() {
        println!("cargo:rerun-if-changed={}", sha_file.display());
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
                .args(["rev-parse", "HEAD"])
                .current_dir(repo_root)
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
    let dir = crate_dir();
    println!("cargo:rerun-if-changed={}", dir.join("build.rs").display());
    let repo_root = repo_root_from(&dir);
    emit_build_metadata(&repo_root);

    let font_path = repo_root.join("assets/fonts/NotoSansSC-UI[wght].woff2");
    println!("cargo:rerun-if-changed={}", font_path.display());
    println!(
        "cargo:rustc-env=DANGOFBT_NOTO_WOFF2={}",
        font_path.display()
    );

    #[cfg(windows)]
    if env::var_os("CARGO_CFG_WINDOWS").is_some() {
        println!("cargo:rerun-if-env-changed=DANGOFBT_PACKAGE_TTF");
        if let Some(path) = env::var_os("DANGOFBT_PACKAGE_TTF") {
            let font = fs::read(&font_path).expect("read Noto Sans SC");
            let ttf = wuff::decompress_woff2(&font).expect("decode Noto Sans SC");
            fs::write(path, ttf).expect("stage Noto Sans SC for DirectWrite");
        }
    }
}
