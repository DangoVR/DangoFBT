use std::fs::{self, File};
use std::io::{ErrorKind, Read as _};
use std::path::{Path, PathBuf};
#[cfg(all(
    not(any(target_os = "android", target_os = "ios")),
    not(target_os = "windows")
))]
use std::process::{Command, Stdio};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(not(any(target_os = "android", target_os = "ios")))]
use serde::{Deserialize, Serialize};

#[cfg(not(any(target_os = "android", target_os = "ios")))]
use super::ActivityBlockers;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use super::ownership::{DistributionKind, OwnershipAssessment, normalize_windows_path};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use super::windows_setup::{VerifiedOffer, verify_file_with_download};

const FAILURE_LOG_FILE: &str = "last-update-error.log";
const MAX_FAILURE_LOG_BYTES: usize = 16 * 1024;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const HELPER_PREFIX: &str = "dangofbt-updater-helper-";
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const SPEC_PREFIX: &str = "handoff-";

#[cfg(not(any(target_os = "android", target_os = "ios")))]
static HANDOFF_SEQ: AtomicU64 = AtomicU64::new(1);

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct HandoffSpec {
    pub(super) parent_pid: u32,
    pub(super) install_dir: PathBuf,
    pub(super) app_id: String,
    pub(super) target_version: String,
    pub(super) staged_setup_path: PathBuf,
    pub(super) expected_sha256: String,
    pub(super) expected_size: u64,
    pub(super) log_path: PathBuf,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct StagedHandoffFiles {
    pub(super) helper_copy: PathBuf,
    pub(super) spec_path: PathBuf,
    pub(super) working_dir: PathBuf,
    pub(super) staged_setup_path: PathBuf,
    pub(super) target_version: String,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
impl StagedHandoffFiles {
    pub(super) fn cleanup(&self) {
        let _ = fs::remove_file(&self.spec_path);
        let _ = fs::remove_file(&self.helper_copy);
    }
}

#[cfg(all(test, not(any(target_os = "android", target_os = "ios"))))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PreparedHandoff {
    pub(super) staged_path: PathBuf,
    pub(super) target_version: String,
}

pub(super) fn updates_dir(config_dir: &Path) -> PathBuf {
    config_dir.join("updates")
}

pub(super) fn failure_log_path(config_dir: &Path) -> PathBuf {
    updates_dir(config_dir).join(FAILURE_LOG_FILE)
}

pub(super) fn read_failure_log(config_dir: &Path) -> Option<String> {
    let path = failure_log_path(config_dir);
    let file = File::open(&path).ok()?;
    let mut buf = Vec::new();
    file.take(MAX_FAILURE_LOG_BYTES as u64)
        .read_to_end(&mut buf)
        .ok()?;
    let text = String::from_utf8_lossy(&buf).trim().to_owned();
    (!text.is_empty()).then_some(text)
}

pub(super) fn clear_failure_log(config_dir: &Path) -> Result<(), String> {
    let path = failure_log_path(config_dir);
    match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
        Err(err) => Err(format!("could not clear {}: {err}", path.display())),
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn path_exists_strict(path: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(false),
        Err(err) => Err(format!("could not inspect path {}: {err}", path.display())),
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn canonicalize_deepest(path: &Path) -> Result<PathBuf, String> {
    let abs = std::path::absolute(path)
        .map_err(|err| format!("could not resolve absolute path {}: {err}", path.display()))?;
    let mut existing = abs.as_path();
    let mut tail = Vec::new();
    while !path_exists_strict(existing)? {
        let Some(name) = existing.file_name() else {
            break;
        };
        tail.push(name.to_os_string());
        let Some(parent) = existing.parent() else {
            break;
        };
        existing = parent;
    }
    if !path_exists_strict(existing)? {
        return Err(format!(
            "no existing ancestor found for path {}",
            path.display()
        ));
    }
    let mut resolved = fs::canonicalize(existing)
        .map_err(|err| format!("could not canonicalize {}: {err}", existing.display()))?;
    for part in tail.into_iter().rev() {
        resolved.push(part);
    }
    Ok(resolved)
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(super) fn is_same_or_inside_path(
    candidate: &Path,
    root: &Path,
    case_insensitive: bool,
) -> bool {
    if case_insensitive {
        let cand = normalize_windows_path(&candidate.to_string_lossy()).to_ascii_lowercase();
        let base = normalize_windows_path(&root.to_string_lossy()).to_ascii_lowercase();
        if cand.is_empty() || base.is_empty() {
            return false;
        }
        if cand == base {
            return true;
        }
        if base.ends_with('\\') {
            cand.starts_with(&base)
        } else {
            cand.starts_with(&base) && cand.as_bytes().get(base.len()).copied() == Some(b'\\')
        }
    } else {
        candidate == root || candidate.starts_with(root)
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(super) fn resolve_strict_staging_dir_with_fallback(
    config_dir: &Path,
    install_dir: &Path,
    fallback_root: &Path,
    case_insensitive: bool,
) -> Result<PathBuf, String> {
    let norm_install = canonicalize_deepest(install_dir)?;
    let preferred = canonicalize_deepest(&updates_dir(config_dir).join("staging"))?;
    if !is_same_or_inside_path(&preferred, &norm_install, case_insensitive) {
        return Ok(preferred);
    }
    let fallback = canonicalize_deepest(&fallback_root.join("dangofbt-updates").join("staging"))?;
    if !is_same_or_inside_path(&fallback, &norm_install, case_insensitive) {
        return Ok(fallback);
    }
    Err(
        "could not select an update staging directory strictly outside the installation directory"
            .into(),
    )
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(super) fn resolve_strict_staging_dir(
    config_dir: &Path,
    install_dir: &Path,
) -> Result<PathBuf, String> {
    resolve_strict_staging_dir_with_fallback(
        config_dir,
        install_dir,
        &std::env::temp_dir(),
        cfg!(target_os = "windows"),
    )
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn helper_binary_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "dangofbt-updater-helper.exe"
    } else {
        "dangofbt-updater-helper"
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn sweep_stale_handoff_artifacts(dir: &Path, own_pid: u32) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let own_helper_prefix = format!("{HELPER_PREFIX}{own_pid}-");
    let own_spec_prefix = format!("{SPEC_PREFIX}{own_pid}-");
    for entry in entries.flatten() {
        let name = entry.file_name();
        let text = name.to_string_lossy();
        if text.starts_with(&own_helper_prefix) || text.starts_with(&own_spec_prefix) {
            continue;
        }
        if text.starts_with(HELPER_PREFIX)
            || (text.starts_with(SPEC_PREFIX) && text.ends_with(".json"))
        {
            let _ = fs::remove_file(entry.path());
        }
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(super) fn spawn_detached_helper(
    helper_exe: &Path,
    spec_path: &Path,
    working_dir: &Path,
) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::ffi::OsStr;

        super::windows_process::spawn_detached_no_inherit(
            helper_exe,
            &[OsStr::new("--spec"), spec_path.as_os_str()],
            working_dir,
            true,
        )
        .map_err(|err| {
            format!(
                "failed to launch updater helper {}: {err}",
                helper_exe.display()
            )
        })
    }
    #[cfg(not(target_os = "windows"))]
    {
        let mut command = Command::new(helper_exe);
        command
            .arg("--spec")
            .arg(spec_path)
            .current_dir(working_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        command.spawn().map_err(|err| {
            format!(
                "failed to launch updater helper {}: {err}",
                helper_exe.display()
            )
        })?;
        Ok(())
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(super) fn stage_windows_setup_handoff(
    assessment: &OwnershipAssessment,
    install_dir: Option<&Path>,
    blockers: &ActivityBlockers,
    offer: Option<&VerifiedOffer>,
    config_dir: &Path,
    parent_pid: u32,
) -> Result<StagedHandoffFiles, String> {
    if assessment.distribution != DistributionKind::WindowsInstalled
        || !assessment.can_install_windows_setup
    {
        return Err(format!(
            "Windows Setup handoff requires a configured windows-installed copy (found {})",
            assessment.distribution.as_str()
        ));
    }
    if let Some(reason) = blockers.blocking_reason() {
        return Err(format!("cannot install update while {reason}"));
    }
    let offer = offer.ok_or_else(|| "no verified Windows Setup update is available".to_owned())?;
    if offer.route != super::InstallRoute::Setup {
        return Err("expected a Windows Setup update".into());
    }
    let staged_path = offer
        .staged_path
        .as_deref()
        .ok_or_else(|| "Windows Setup update has not been downloaded and verified".to_owned())?;
    let install_dir = install_dir
        .ok_or_else(|| "could not determine application install directory".to_owned())?;

    let case_insensitive = cfg!(target_os = "windows");
    let norm_install = canonicalize_deepest(install_dir)?;
    let norm_staged_setup = canonicalize_deepest(staged_path)?;
    if is_same_or_inside_path(&norm_staged_setup, &norm_install, case_insensitive) {
        return Err(
            "staged Windows Setup installer must reside outside the installation directory".into(),
        );
    }

    verify_file_with_download(&norm_staged_setup, &offer.sha256, offer.size)
        .map_err(|err| format!("staged Windows Setup failed verification: {err}"))?;

    let helper_source = norm_install.join(helper_binary_name());
    if !helper_source.is_file() {
        return Err(format!(
            "updater helper not found at {}",
            helper_source.display()
        ));
    }

    let staging = resolve_strict_staging_dir(config_dir, &norm_install)?;
    fs::create_dir_all(&staging).map_err(|err| {
        format!(
            "could not create update staging directory {}: {err}",
            staging.display()
        )
    })?;
    let norm_staging = canonicalize_deepest(&staging)?;
    if is_same_or_inside_path(&norm_staging, &norm_install, case_insensitive) {
        return Err("update staging directory resolved inside the installation directory".into());
    }
    sweep_stale_handoff_artifacts(&norm_staging, parent_pid);

    let seq = HANDOFF_SEQ.fetch_add(1, Ordering::Relaxed);
    let helper_ext = if cfg!(target_os = "windows") {
        ".exe"
    } else {
        ""
    };
    let helper_copy = norm_staging.join(format!("{HELPER_PREFIX}{parent_pid}-{seq}{helper_ext}"));
    fs::copy(&helper_source, &helper_copy).map_err(|err| {
        format!(
            "could not stage updater helper {} -> {}: {err}",
            helper_source.display(),
            helper_copy.display()
        )
    })?;

    let log_path = failure_log_path(config_dir);
    let spec = HandoffSpec {
        parent_pid,
        install_dir: norm_install,
        app_id: offer.app_id.clone(),
        target_version: offer.version.clone(),
        staged_setup_path: norm_staged_setup.clone(),
        expected_sha256: offer.sha256.clone(),
        expected_size: offer.size,
        log_path,
    };
    let spec_path = norm_staging.join(format!("{SPEC_PREFIX}{parent_pid}-{seq}.json"));
    let spec_bytes = serde_json::to_vec_pretty(&spec)
        .map_err(|err| format!("failed to serialize handoff spec: {err}"))?;
    if let Err(err) = fs::write(&spec_path, spec_bytes) {
        let _ = fs::remove_file(&helper_copy);
        return Err(format!(
            "could not write handoff spec {}: {err}",
            spec_path.display()
        ));
    }

    let _ = clear_failure_log(config_dir);

    Ok(StagedHandoffFiles {
        helper_copy,
        spec_path,
        working_dir: norm_staging,
        staged_setup_path: norm_staged_setup,
        target_version: offer.version.clone(),
    })
}

#[cfg(all(test, not(any(target_os = "android", target_os = "ios"))))]
pub(super) fn prepare_windows_setup_handoff_with(
    assessment: &OwnershipAssessment,
    install_dir: Option<&Path>,
    blockers: &ActivityBlockers,
    offer: Option<&VerifiedOffer>,
    config_dir: &Path,
    parent_pid: u32,
    spawn_helper: impl FnOnce(&Path, &Path, &Path) -> Result<(), String>,
) -> Result<PreparedHandoff, String> {
    let staged = stage_windows_setup_handoff(
        assessment,
        install_dir,
        blockers,
        offer,
        config_dir,
        parent_pid,
    )?;
    if let Err(err) = spawn_helper(&staged.helper_copy, &staged.spec_path, &staged.working_dir) {
        staged.cleanup();
        return Err(err);
    }
    Ok(PreparedHandoff {
        staged_path: staged.staged_setup_path,
        target_version: staged.target_version,
    })
}
