//! Native `nsh_updater::delta` patch generation and verification for both
//! desktop app archives (`.zip`, `.tar.gz`) and signed `.nshpkg` packages.

use std::collections::BTreeSet;
use std::fmt;
use std::fs::{self, File};
use std::io::{self, BufReader, Read as _};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::atomic::{AtomicU64, Ordering};

use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};
use tar::Archive as TarArchive;
use zip::ZipArchive;

use crate::archive::normalize_archive_entry_path;
use crate::{Error, is_valid_sha256_hex, sha256_hex};

/// Default delta size fuse: discard any patch larger than 65% of the full target file.
pub const DEFAULT_MAX_DELTA_PERCENT: u8 = 65;

/// Maximum cumulative uncompressed bytes extracted from a single desktop archive
/// during delta generation or verification (512 MiB).
pub const MAX_EXTRACT_BYTES: u64 = 512 * 1024 * 1024;

/// Maximum number of entries inspected or extracted from a single desktop archive
/// during delta generation or verification.
pub const MAX_EXTRACT_ENTRIES: usize = 10_000;

static SCRATCH_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy)]
struct ExtractLimits {
    max_bytes: u64,
    max_entries: usize,
}

impl Default for ExtractLimits {
    fn default() -> Self {
        Self {
            max_bytes: MAX_EXTRACT_BYTES,
            max_entries: MAX_EXTRACT_ENTRIES,
        }
    }
}

/// Kind of artifact being diffed or patched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeltaKind {
    /// Detect automatically from file extension or magic bytes (`NSHP`).
    Auto,
    /// Desktop app archive (`.zip`, `.tar.gz`, `.tgz`, or extracted directory).
    Archive,
    /// Signed `.nshpkg` code package.
    Package,
}

impl DeltaKind {
    /// Canonical lowercase name of this kind.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Archive => "archive",
            Self::Package => "package",
        }
    }
}

impl fmt::Display for DeltaKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for DeltaKind {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "auto" => Ok(Self::Auto),
            "archive" => Ok(Self::Archive),
            "package" => Ok(Self::Package),
            other => Err(Error::InvalidArgument(format!(
                "unsupported delta kind {other:?} (expected \"auto\", \"archive\", or \"package\")"
            ))),
        }
    }
}

/// Options for [`build_delta`].
#[derive(Debug, Clone)]
pub struct BuildDeltaOptions {
    /// Baseline archive, directory, or `.nshpkg` file.
    pub base_path: PathBuf,
    /// Target archive or `.nshpkg` file.
    pub target_path: PathBuf,
    /// Destination path where the zstd patch file is written when accepted.
    pub out_path: PathBuf,
    /// Artifact kind (`Auto`, `Archive`, or `Package`).
    pub kind: DeltaKind,
    /// Optional explicit baseline version (`Delta.from`); auto-detected when `None`.
    pub from_version: Option<String>,
    /// Maximum allowed delta size as a percentage of the full target file (`1..=100`, default 65).
    pub max_delta_percent: u8,
}

/// Outcome of generating a native `nsh_updater` delta patch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeltaOutcome {
    /// Patch was generated, round-trip verified, and within the size threshold.
    Created {
        /// Path to the written patch file.
        path: PathBuf,
        /// Populated `nsh_updater::Delta` metadata (`url` holds the output filename until bound to a manifest base URL).
        delta: nsh_updater::Delta,
        /// Full size of the target archive or package in bytes.
        target_size: u64,
    },
    /// Patch exceeded `max_delta_percent` of the target file size and was discarded.
    SkippedTooLarge {
        /// Baseline version (`from`).
        from: String,
        /// Generated patch size in bytes.
        delta_size: u64,
        /// Full size of the target archive or package in bytes.
        target_size: u64,
        /// Configured threshold percentage.
        max_delta_percent: u8,
    },
}

/// Options for [`apply_delta`].
#[derive(Debug, Clone)]
pub struct ApplyDeltaOptions {
    /// Baseline archive, extracted directory, or `.nshpkg` file.
    pub base_path: PathBuf,
    /// Native zstd patch file produced by `nsh_updater::delta::make`.
    pub delta_path: PathBuf,
    /// Expected lowercase 64-hex SHA-256 of the reconstructed output (`Delta.result`).
    pub expected_result: String,
    /// Optional expected 64-hex SHA-256 of the canonical base (`Delta.base`).
    pub expected_base: Option<String>,
    /// Artifact kind (`Auto`, `Archive`, or `Package`).
    pub kind: DeltaKind,
    /// Optional path to write the reconstructed `.tar` or raw `.nshpkg` output.
    pub out_path: Option<PathBuf>,
}

/// Summary returned by [`apply_delta`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplyDeltaReport {
    /// Resolved artifact kind (`Archive` or `Package`).
    pub kind: DeltaKind,
    /// Verified canonical base SHA-256.
    pub base_sha256: String,
    /// Verified reconstructed result SHA-256.
    pub result_sha256: String,
    /// Patch file size in bytes.
    pub delta_size: u64,
    /// Reconstructed output size in bytes.
    pub result_size: u64,
    /// Output file written, if `out_path` was supplied.
    pub out_path: Option<PathBuf>,
}

/// Validates that `max_delta_percent` is in `1..=100`.
pub fn validate_max_delta_percent(max_delta_percent: u8) -> Result<(), Error> {
    if !(1..=100).contains(&max_delta_percent) {
        return Err(Error::InvalidArgument(format!(
            "max-delta-percent must be in 1..=100, got {max_delta_percent}"
        )));
    }
    Ok(())
}

/// Returns `true` when `delta_size` strictly exceeds `max_delta_percent`% of `target_size`.
#[must_use]
pub fn exceeds_size_fuse(delta_size: u64, target_size: u64, max_delta_percent: u8) -> bool {
    u128::from(delta_size) * 100 > u128::from(target_size) * u128::from(max_delta_percent)
}

/// Generates and round-trip verifies a native `nsh_updater` delta patch.
pub fn build_delta(opts: &BuildDeltaOptions) -> Result<DeltaOutcome, Error> {
    validate_max_delta_percent(opts.max_delta_percent)?;
    let kind = resolve_delta_kind(opts.kind, &opts.base_path, Some(&opts.target_path))?;
    match kind {
        DeltaKind::Archive => build_archive_delta(
            &opts.base_path,
            &opts.target_path,
            &opts.out_path,
            opts.from_version.as_deref(),
            opts.max_delta_percent,
        ),
        DeltaKind::Package => build_package_delta(
            &opts.base_path,
            &opts.target_path,
            &opts.out_path,
            opts.from_version.as_deref(),
            opts.max_delta_percent,
        ),
        DeltaKind::Auto => unreachable!("resolve_delta_kind always resolves Auto"),
    }
}

/// Generates and round-trip verifies a desktop archive delta using
/// `nsh_updater::delta::{base, tree, make, apply}` with path-safe unpacking
/// and the configured size fuse.
pub fn build_archive_delta(
    base_archive: &Path,
    target_archive: &Path,
    out_path: &Path,
    from_version: Option<&str>,
    max_delta_percent: u8,
) -> Result<DeltaOutcome, Error> {
    validate_max_delta_percent(max_delta_percent)?;
    check_archive_delta_host_support(cfg!(unix), base_archive, target_archive, None)?;
    let target_meta = fs::metadata(target_archive).map_err(|e| Error::io(target_archive, e))?;
    if !target_meta.is_file() || target_meta.len() == 0 {
        return Err(Error::Delta(format!(
            "target archive {} must be a non-empty file",
            target_archive.display()
        )));
    }
    let target_size = target_meta.len();

    let scratch = ScratchDir::new("archive-delta")?;
    let base_root = if base_archive.is_dir() {
        base_archive.to_path_buf()
    } else {
        let base_stage = scratch.path().join("base");
        fs::create_dir_all(&base_stage).map_err(|e| Error::io(&base_stage, e))?;
        extract_archive_safely(base_archive, &base_stage)?
    };

    let target_stage = scratch.path().join("target");
    fs::create_dir_all(&target_stage).map_err(|e| Error::io(&target_stage, e))?;
    let target_root = extract_archive_safely(target_archive, &target_stage)?;
    check_archive_delta_host_support(cfg!(unix), base_archive, target_archive, Some(&target_root))?;

    let from = match from_version {
        Some(v) if !v.trim().is_empty() => v.trim().to_owned(),
        Some(_) => {
            return Err(Error::InvalidArgument(
                "delta --from version must not be empty".into(),
            ));
        }
        None => read_app_json_version(&base_root)?,
    };

    let mut base_tar = Vec::new();
    let base_sha = nsh_updater::delta::base(&base_root, &mut base_tar)?;

    let mut result_tar = Vec::new();
    let result_sha = nsh_updater::delta::tree(&target_root, &mut result_tar)?;

    let mut patch_bytes = Vec::new();
    nsh_updater::delta::make(&base_tar, &result_tar, &mut patch_bytes)?;
    let delta_size = patch_bytes.len() as u64;

    if exceeds_size_fuse(delta_size, target_size, max_delta_percent) {
        return Ok(DeltaOutcome::SkippedTooLarge {
            from,
            delta_size,
            target_size,
            max_delta_percent,
        });
    }

    let mut rebuilt = Vec::with_capacity(result_tar.len());
    nsh_updater::delta::apply(&base_tar, patch_bytes.as_slice(), &mut rebuilt, &result_sha)?;
    if rebuilt != result_tar {
        return Err(Error::Delta(
            "round-trip delta verification produced bytes that differ from target archive tree"
                .into(),
        ));
    }

    write_delta_file(out_path, &patch_bytes)?;

    let filename = out_path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| Error::Delta(format!("invalid output filename: {}", out_path.display())))?
        .to_owned();

    let mut delta = nsh_updater::Delta::default();
    delta.from = from;
    delta.base = base_sha;
    delta.url = filename;
    delta.sha256 = sha256_hex(&patch_bytes);
    delta.size = delta_size;
    delta.result = result_sha;

    Ok(DeltaOutcome::Created {
        path: out_path.to_path_buf(),
        delta,
        target_size,
    })
}

/// Generates and round-trip verifies a `.nshpkg` package delta using
/// `nsh_updater::delta::{package_base, package_identity, make, apply}` and
/// the configured size fuse.
pub fn build_package_delta(
    base_package: &Path,
    target_package: &Path,
    out_path: &Path,
    from_version: Option<&str>,
    max_delta_percent: u8,
) -> Result<DeltaOutcome, Error> {
    validate_max_delta_percent(max_delta_percent)?;
    let base_bytes = fs::read(base_package).map_err(|e| Error::io(base_package, e))?;
    let target_bytes = fs::read(target_package).map_err(|e| Error::io(target_package, e))?;
    if base_bytes.is_empty() || target_bytes.is_empty() {
        return Err(Error::Delta(
            "base and target .nshpkg files must be non-empty".into(),
        ));
    }
    let target_size = target_bytes.len() as u64;

    let base_header = nsh_package::verify_signature(&base_bytes)?;
    let _target_header = nsh_package::verify_signature(&target_bytes)?;

    let from = match from_version {
        Some(v) if !v.trim().is_empty() => v.trim().to_owned(),
        Some(_) => {
            return Err(Error::InvalidArgument(
                "delta --from version must not be empty".into(),
            ));
        }
        None => base_header.app().version.clone(),
    };

    // Devices refuse package patches when either raw encoding exceeds PACKAGE_PATCH_LIMIT;
    // skip gracefully instead of aborting manifest generation.
    let base_raw_size = nsh_package::raw_size(&base_bytes)?;
    let target_raw_size = nsh_package::raw_size(&target_bytes)?;
    if base_raw_size > nsh_updater::delta::PACKAGE_PATCH_LIMIT
        || target_raw_size > nsh_updater::delta::PACKAGE_PATCH_LIMIT
    {
        return Ok(DeltaOutcome::SkippedTooLarge {
            from,
            delta_size: base_raw_size.max(target_raw_size),
            target_size,
            max_delta_percent,
        });
    }

    let base_sha = nsh_updater::delta::package_identity(&base_bytes)?;
    let result_sha = nsh_updater::delta::package_identity(&target_bytes)?;

    let base_raw =
        nsh_updater::delta::package_base(base_bytes, nsh_updater::delta::PACKAGE_PATCH_LIMIT)?;
    let target_raw =
        nsh_updater::delta::package_base(target_bytes, nsh_updater::delta::PACKAGE_PATCH_LIMIT)?;

    let mut patch_bytes = Vec::new();
    nsh_updater::delta::make(&base_raw, &target_raw, &mut patch_bytes)?;
    let delta_size = patch_bytes.len() as u64;

    if exceeds_size_fuse(delta_size, target_size, max_delta_percent) {
        return Ok(DeltaOutcome::SkippedTooLarge {
            from,
            delta_size,
            target_size,
            max_delta_percent,
        });
    }

    let mut rebuilt = Vec::with_capacity(target_raw.len());
    nsh_updater::delta::apply(&base_raw, patch_bytes.as_slice(), &mut rebuilt, &result_sha)?;
    if rebuilt != target_raw {
        return Err(Error::Delta(
            "round-trip package delta verification produced bytes that differ from target package"
                .into(),
        ));
    }

    write_delta_file(out_path, &patch_bytes)?;

    let filename = out_path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| Error::Delta(format!("invalid output filename: {}", out_path.display())))?
        .to_owned();

    let mut delta = nsh_updater::Delta::default();
    delta.from = from;
    delta.base = base_sha;
    delta.url = filename;
    delta.sha256 = sha256_hex(&patch_bytes);
    delta.size = delta_size;
    delta.result = result_sha;

    Ok(DeltaOutcome::Created {
        path: out_path.to_path_buf(),
        delta,
        target_size,
    })
}

/// Applies and verifies a native `nsh_updater` delta patch against `opts.base_path`.
pub fn apply_delta(opts: &ApplyDeltaOptions) -> Result<ApplyDeltaReport, Error> {
    if !is_valid_sha256_hex(&opts.expected_result) {
        return Err(Error::InvalidArgument(format!(
            "expected-result must be a 64-character hex SHA-256 digest, got {:?}",
            opts.expected_result
        )));
    }
    if let Some(expected_base) = &opts.expected_base
        && !is_valid_sha256_hex(expected_base)
    {
        return Err(Error::InvalidArgument(format!(
            "expected-base must be a 64-character hex SHA-256 digest, got {expected_base:?}"
        )));
    }

    let kind = resolve_delta_kind(opts.kind, &opts.base_path, None)?;
    let (base_bytes, base_sha) = match kind {
        DeltaKind::Package => {
            let pkg = fs::read(&opts.base_path).map_err(|e| Error::io(&opts.base_path, e))?;
            let id = nsh_updater::delta::package_identity(&pkg)?;
            let raw =
                nsh_updater::delta::package_base(pkg, nsh_updater::delta::PACKAGE_PATCH_LIMIT)?;
            (raw, id)
        }
        DeltaKind::Archive => {
            let scratch = ScratchDir::new("apply-delta")?;
            let base_root = if opts.base_path.is_dir() {
                opts.base_path.clone()
            } else {
                let stage = scratch.path().join("base");
                fs::create_dir_all(&stage).map_err(|e| Error::io(&stage, e))?;
                extract_archive_safely(&opts.base_path, &stage)?
            };
            let mut tar_bytes = Vec::new();
            let sha = nsh_updater::delta::base(&base_root, &mut tar_bytes)?;
            (tar_bytes, sha)
        }
        DeltaKind::Auto => unreachable!("resolve_delta_kind always resolves Auto"),
    };

    if let Some(expected_base) = &opts.expected_base
        && base_sha != expected_base.to_ascii_lowercase()
    {
        return Err(Error::Delta(format!(
            "baseline SHA-256 is {base_sha}, expected {}",
            expected_base.to_ascii_lowercase()
        )));
    }

    let delta_meta = fs::metadata(&opts.delta_path).map_err(|e| Error::io(&opts.delta_path, e))?;
    let delta_file = File::open(&opts.delta_path).map_err(|e| Error::io(&opts.delta_path, e))?;
    let expected_result = opts.expected_result.to_ascii_lowercase();

    let result_size = if let Some(out_path) = &opts.out_path {
        let mut rebuilt = Vec::new();
        nsh_updater::delta::apply(&base_bytes, delta_file, &mut rebuilt, &expected_result)?;
        write_delta_file(out_path, &rebuilt)?;
        rebuilt.len() as u64
    } else {
        let mut sink = CountingSink::default();
        nsh_updater::delta::apply(&base_bytes, delta_file, &mut sink, &expected_result)?;
        sink.bytes
    };

    Ok(ApplyDeltaReport {
        kind,
        base_sha256: base_sha,
        result_sha256: expected_result,
        delta_size: delta_meta.len(),
        result_size,
        out_path: opts.out_path.clone(),
    })
}

/// Extracts the `"version"` string from `nsh/app.json` (or macOS
/// `Contents/Resources/nsh/app.json`) inside a desktop archive.
pub(crate) fn extract_archive_version(archive: &Path) -> Result<String, Error> {
    if archive.is_dir() {
        return read_app_json_version(archive);
    }
    let scratch = ScratchDir::new("archive-ver")?;
    let stage = scratch.path().join("unpacked");
    fs::create_dir_all(&stage).map_err(|e| Error::io(&stage, e))?;
    let root = extract_archive_safely(archive, &stage)?;
    read_app_json_version(&root)
}

fn read_app_json_version(app_root: &Path) -> Result<String, Error> {
    let candidates = [
        app_root.join("nsh/app.json"),
        app_root.join("Contents/Resources/nsh/app.json"),
    ];
    for candidate in &candidates {
        if candidate.is_file() {
            let bytes = fs::read(candidate).map_err(|e| Error::io(candidate, e))?;
            let parsed: serde_json::Value =
                serde_json::from_slice(&bytes).map_err(|e| Error::json(candidate, e))?;
            let version = parsed
                .get("version")
                .and_then(serde_json::Value::as_str)
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .ok_or_else(|| {
                    Error::Delta(format!(
                        "{} is missing non-empty string \"version\"",
                        candidate.display()
                    ))
                })?;
            return Ok(version.to_owned());
        }
    }
    Err(Error::Delta(format!(
        "could not locate nsh/app.json under {} to determine baseline version (pass --from explicitly)",
        app_root.display()
    )))
}

fn resolve_delta_kind(
    requested: DeltaKind,
    base_path: &Path,
    target_path: Option<&Path>,
) -> Result<DeltaKind, Error> {
    if requested != DeltaKind::Auto {
        return Ok(requested);
    }
    let base_is_pkg = is_nshpkg_path(base_path)?;
    if let Some(target) = target_path {
        let target_is_pkg = is_nshpkg_path(target)?;
        if base_is_pkg != target_is_pkg {
            return Err(Error::InvalidArgument(format!(
                "base {} and target {} have mismatched artifact kinds (.nshpkg vs archive)",
                base_path.display(),
                target.display()
            )));
        }
    }
    Ok(if base_is_pkg {
        DeltaKind::Package
    } else {
        DeltaKind::Archive
    })
}

fn is_nshpkg_path(path: &Path) -> Result<bool, Error> {
    if path.is_dir() {
        return Ok(false);
    }
    let by_ext = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("nshpkg"));
    if by_ext {
        return Ok(true);
    }
    let mut file = File::open(path).map_err(|e| Error::io(path, e))?;
    let mut magic = [0u8; 4];
    match file.read_exact(&mut magic) {
        Ok(()) => Ok(&magic == b"NSHP"),
        Err(err) if err.kind() == io::ErrorKind::UnexpectedEof => Ok(false),
        Err(err) => Err(Error::io(path, err)),
    }
}

pub(crate) fn replace_file(src: &Path, dst: &Path) -> Result<(), Error> {
    match fs::rename(src, dst) {
        Ok(()) => Ok(()),
        #[cfg(windows)]
        Err(_) if dst.exists() => {
            fs::remove_file(dst).map_err(|e| Error::io(dst, e))?;
            fs::rename(src, dst).map_err(|e| Error::io(dst, e))
        }
        Err(e) => Err(Error::io(dst, e)),
    }
}

struct TempFileGuard {
    path: PathBuf,
    armed: bool,
}

impl TempFileGuard {
    fn new(path: PathBuf) -> Self {
        Self { path, armed: true }
    }

    fn disarm(&mut self) {
        self.armed = false;
    }
}

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        if self.armed {
            let _ = fs::remove_file(&self.path);
        }
    }
}

fn write_delta_file(out_path: &Path, bytes: &[u8]) -> Result<(), Error> {
    if out_path.is_dir() {
        return Err(Error::Delta(format!(
            "output path {} is a directory",
            out_path.display()
        )));
    }
    let parent = match out_path.parent() {
        Some(p) if !p.as_os_str().is_empty() => {
            fs::create_dir_all(p).map_err(|e| Error::io(p, e))?;
            p
        }
        _ => Path::new("."),
    };
    let seq = SCRATCH_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp_name = format!(".dangofbt-delta-tmp-{}-{seq}", std::process::id());
    let tmp_path = parent.join(tmp_name);
    let mut guard = TempFileGuard::new(tmp_path.clone());
    fs::write(&tmp_path, bytes).map_err(|e| Error::io(&tmp_path, e))?;
    replace_file(&tmp_path, out_path)?;
    guard.disarm();
    Ok(())
}

/// Safely unpacks a `.zip` or `.tar.gz`/`.tgz` desktop archive into `dest`,
/// rejecting Zip Slip, path traversal, Windows drive prefixes, symlinks,
/// hardlinks, special files, multi-root archives, file/dir collisions, and
/// over-limit entry counts or extracted byte totals.
/// Returns the path to the single unpacked top-level app directory.
fn extract_archive_safely(archive: &Path, dest: &Path) -> Result<PathBuf, Error> {
    extract_archive_safely_with_limits(archive, dest, ExtractLimits::default())
}

fn extract_archive_safely_with_limits(
    archive: &Path,
    dest: &Path,
    limits: ExtractLimits,
) -> Result<PathBuf, Error> {
    let lower = archive
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if lower.ends_with(".zip") {
        extract_zip_safely_with_limits(archive, dest, limits)
    } else if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        extract_tar_gz_safely_with_limits(archive, dest, limits)
    } else {
        Err(Error::Delta(format!(
            "unsupported archive format for {} (expected .zip or .tar.gz)",
            archive.display()
        )))
    }
}

fn copy_bounded(
    archive: &Path,
    reader: &mut impl io::Read,
    writer: &mut impl io::Write,
    extracted_bytes: &mut u64,
    max_bytes: u64,
    out_file: &Path,
) -> Result<(), Error> {
    let remaining = max_bytes.saturating_sub(*extracted_bytes);
    let limit = remaining.saturating_add(1);
    let mut limited = reader.take(limit);
    let copied = io::copy(&mut limited, writer).map_err(|e| Error::io(out_file, e))?;
    if copied > remaining {
        return Err(Error::Archive(format!(
            "archive {} exceeds maximum extracted size ({max_bytes} bytes)",
            archive.display()
        )));
    }
    *extracted_bytes = extracted_bytes.checked_add(copied).ok_or_else(|| {
        Error::Archive(format!(
            "archive {} exceeds maximum extracted size ({max_bytes} bytes)",
            archive.display()
        ))
    })?;
    Ok(())
}

fn extract_zip_safely_with_limits(
    archive: &Path,
    dest: &Path,
    limits: ExtractLimits,
) -> Result<PathBuf, Error> {
    let file = File::open(archive).map_err(|e| Error::io(archive, e))?;
    let mut zip = ZipArchive::new(BufReader::new(file))?;
    if zip.len() > limits.max_entries {
        return Err(Error::Archive(format!(
            "archive {} exceeds maximum entry count ({} > {})",
            archive.display(),
            zip.len(),
            limits.max_entries
        )));
    }
    let mut seen_roots = BTreeSet::new();
    let mut seen_files = BTreeSet::new();
    let mut seen_dirs = BTreeSet::new();
    let mut extracted_bytes: u64 = 0;

    for idx in 0..zip.len() {
        let mut entry = zip.by_index(idx)?;
        let raw_name = entry.name()?.into_owned();
        let mode = entry.unix_mode();
        if entry.is_symlink() || mode.is_some_and(|m| (m & 0o170000) == 0o120000) {
            return Err(Error::Archive(format!(
                "archive {} contains forbidden symlink entry {raw_name:?}",
                archive.display()
            )));
        }
        if let Some(m) = mode {
            let ftype = m & 0o170000;
            if ftype != 0 && ftype != 0o100000 && ftype != 0o040000 {
                return Err(Error::Archive(format!(
                    "archive {} contains forbidden special file entry {raw_name:?} (mode 0o{m:o})",
                    archive.display()
                )));
            }
        }
        let is_dir = entry.is_dir()
            || raw_name.ends_with('/')
            || raw_name.ends_with('\\')
            || mode.is_some_and(|m| (m & 0o170000) == 0o040000);
        if is_dir && entry.size() > 0 {
            return Err(Error::Archive(format!(
                "archive {} contains non-empty directory entry {raw_name:?}",
                archive.display()
            )));
        }
        let Some((root_seg, rel_opt)) = normalize_archive_entry_path(&raw_name, is_dir)? else {
            continue;
        };
        seen_roots.insert(root_seg.clone());
        if seen_roots.len() > 1 {
            return Err(Error::Archive(format!(
                "archive {} must contain exactly one top-level directory, found {:?}",
                archive.display(),
                seen_roots
            )));
        }
        let root_dir = dest.join(&root_seg);
        fs::create_dir_all(&root_dir).map_err(|e| Error::io(&root_dir, e))?;

        let Some(rel) = rel_opt else {
            continue;
        };
        if is_dir {
            record_dir_no_conflict(archive, &rel, &seen_files, &mut seen_dirs)?;
            let target_dir = join_validated_rel(&root_dir, &rel)?;
            fs::create_dir_all(&target_dir).map_err(|e| Error::io(&target_dir, e))?;
            continue;
        }
        let remaining = limits.max_bytes.saturating_sub(extracted_bytes);
        if entry.size() > remaining {
            return Err(Error::Archive(format!(
                "archive {} exceeds maximum extracted size ({} bytes)",
                archive.display(),
                limits.max_bytes
            )));
        }
        record_file_no_conflict(archive, &rel, &mut seen_files, &mut seen_dirs)?;
        let out_file = join_validated_rel(&root_dir, &rel)?;
        if let Some(parent) = out_file.parent() {
            fs::create_dir_all(parent).map_err(|e| Error::io(parent, e))?;
        }
        let mut out = File::create(&out_file).map_err(|e| Error::io(&out_file, e))?;
        if let Err(err) = copy_bounded(
            archive,
            &mut entry,
            &mut out,
            &mut extracted_bytes,
            limits.max_bytes,
            &out_file,
        ) {
            drop(out);
            let _ = fs::remove_file(&out_file);
            return Err(err);
        }
        apply_extracted_mode(&out_file, mode)?;
    }

    let Some(root_name) = seen_roots.into_iter().next() else {
        return Err(Error::Archive(format!(
            "archive {} is empty",
            archive.display()
        )));
    };
    Ok(dest.join(root_name))
}

fn extract_tar_gz_safely_with_limits(
    archive: &Path,
    dest: &Path,
    limits: ExtractLimits,
) -> Result<PathBuf, Error> {
    let file = File::open(archive).map_err(|e| Error::io(archive, e))?;
    let mut tar = TarArchive::new(GzDecoder::new(BufReader::new(file)));
    let mut seen_roots = BTreeSet::new();
    let mut seen_files = BTreeSet::new();
    let mut seen_dirs = BTreeSet::new();
    let mut entry_count: usize = 0;
    let mut extracted_bytes: u64 = 0;

    for entry_res in tar.entries().map_err(|e| Error::io(archive, e))? {
        entry_count = entry_count.saturating_add(1);
        if entry_count > limits.max_entries {
            return Err(Error::Archive(format!(
                "archive {} exceeds maximum entry count ({})",
                archive.display(),
                limits.max_entries
            )));
        }
        let mut entry = entry_res.map_err(|e| Error::io(archive, e))?;
        let entry_type = entry.header().entry_type();
        let raw_path = entry
            .path()
            .map_err(|e| Error::io(archive, e))?
            .to_str()
            .ok_or_else(|| Error::Archive(format!("non-UTF-8 entry in {}", archive.display())))?
            .to_owned();
        if entry_type.is_symlink() || entry_type.is_hard_link() {
            return Err(Error::Archive(format!(
                "archive {} contains forbidden link entry {raw_path:?}",
                archive.display()
            )));
        }
        if !entry_type.is_file() && !entry_type.is_dir() {
            return Err(Error::Archive(format!(
                "archive {} contains forbidden special entry {raw_path:?} ({entry_type:?})",
                archive.display()
            )));
        }
        let is_dir = entry_type.is_dir();
        if is_dir && entry.size() != 0 {
            return Err(Error::Archive(format!(
                "archive {} contains non-empty directory entry {raw_path:?}",
                archive.display()
            )));
        }
        let Some((root_seg, rel_opt)) = normalize_archive_entry_path(&raw_path, is_dir)? else {
            continue;
        };
        seen_roots.insert(root_seg.clone());
        if seen_roots.len() > 1 {
            return Err(Error::Archive(format!(
                "archive {} must contain exactly one top-level directory, found {:?}",
                archive.display(),
                seen_roots
            )));
        }
        let root_dir = dest.join(&root_seg);
        fs::create_dir_all(&root_dir).map_err(|e| Error::io(&root_dir, e))?;

        let Some(rel) = rel_opt else {
            continue;
        };
        if is_dir {
            record_dir_no_conflict(archive, &rel, &seen_files, &mut seen_dirs)?;
            let target_dir = join_validated_rel(&root_dir, &rel)?;
            fs::create_dir_all(&target_dir).map_err(|e| Error::io(&target_dir, e))?;
            continue;
        }
        let remaining = limits.max_bytes.saturating_sub(extracted_bytes);
        if entry.size() > remaining {
            return Err(Error::Archive(format!(
                "archive {} exceeds maximum extracted size ({} bytes)",
                archive.display(),
                limits.max_bytes
            )));
        }
        record_file_no_conflict(archive, &rel, &mut seen_files, &mut seen_dirs)?;
        let out_file = join_validated_rel(&root_dir, &rel)?;
        if let Some(parent) = out_file.parent() {
            fs::create_dir_all(parent).map_err(|e| Error::io(parent, e))?;
        }
        let mode = entry.header().mode().ok();
        let mut out = File::create(&out_file).map_err(|e| Error::io(&out_file, e))?;
        if let Err(err) = copy_bounded(
            archive,
            &mut entry,
            &mut out,
            &mut extracted_bytes,
            limits.max_bytes,
            &out_file,
        ) {
            drop(out);
            let _ = fs::remove_file(&out_file);
            return Err(err);
        }
        apply_extracted_mode(&out_file, mode)?;
    }

    let Some(root_name) = seen_roots.into_iter().next() else {
        return Err(Error::Archive(format!(
            "archive {} is empty",
            archive.display()
        )));
    };
    Ok(dest.join(root_name))
}

fn record_dir_no_conflict(
    archive: &Path,
    rel: &str,
    seen_files: &BTreeSet<String>,
    seen_dirs: &mut BTreeSet<String>,
) -> Result<(), Error> {
    if seen_files.contains(rel) {
        return Err(Error::Archive(format!(
            "archive {} has file/directory path conflict at {rel:?}",
            archive.display()
        )));
    }
    let mut cur = rel;
    loop {
        if seen_files.contains(cur) {
            return Err(Error::Archive(format!(
                "archive {} has file/directory path conflict at {cur:?}",
                archive.display()
            )));
        }
        seen_dirs.insert(cur.to_owned());
        match cur.rsplit_once('/') {
            Some((parent, _)) => cur = parent,
            None => break,
        }
    }
    Ok(())
}

fn record_file_no_conflict(
    archive: &Path,
    rel: &str,
    seen_files: &mut BTreeSet<String>,
    seen_dirs: &mut BTreeSet<String>,
) -> Result<(), Error> {
    if !seen_files.insert(rel.to_owned()) {
        return Err(Error::Archive(format!(
            "archive {} contains duplicate file entry {rel:?}",
            archive.display()
        )));
    }
    if seen_dirs.contains(rel) {
        return Err(Error::Archive(format!(
            "archive {} has file/directory path conflict at {rel:?}",
            archive.display()
        )));
    }
    let mut cur = rel;
    while let Some((parent, _)) = cur.rsplit_once('/') {
        if seen_files.contains(parent) {
            return Err(Error::Archive(format!(
                "archive {} has file/directory path conflict at {parent:?}",
                archive.display()
            )));
        }
        seen_dirs.insert(parent.to_owned());
        cur = parent;
    }
    Ok(())
}

fn join_validated_rel(root: &Path, rel: &str) -> Result<PathBuf, Error> {
    let mut path = root.to_path_buf();
    for seg in rel.split('/') {
        if seg.is_empty() || seg == "." || seg == ".." || seg.contains(['\\', '\0']) {
            return Err(Error::Archive(format!(
                "unsafe relative path segment {seg:?} in {rel:?}"
            )));
        }
        path.push(seg);
    }
    Ok(path)
}

#[cfg(unix)]
fn apply_extracted_mode(path: &Path, mode: Option<u32>) -> Result<(), Error> {
    use std::os::unix::fs::PermissionsExt as _;
    let perm = if mode.is_some_and(|m| m & 0o111 != 0) {
        0o755
    } else {
        0o644
    };
    fs::set_permissions(path, fs::Permissions::from_mode(perm)).map_err(|e| Error::io(path, e))
}

#[cfg(not(unix))]
fn apply_extracted_mode(_path: &Path, _mode: Option<u32>) -> Result<(), Error> {
    Ok(())
}

#[derive(Default)]
struct CountingSink {
    bytes: u64,
}

impl io::Write for CountingSink {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.bytes = self.bytes.saturating_add(buf.len() as u64);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

struct ScratchDir {
    path: PathBuf,
}

impl ScratchDir {
    fn new(prefix: &str) -> Result<Self, Error> {
        let seq = SCRATCH_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "dangofbt-release-{prefix}-{}-{seq}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).map_err(|e| Error::io(&path, e))?;
        Ok(Self { path })
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

fn is_unix_target_archive(archive: &Path, unpacked_root: Option<&Path>) -> bool {
    let lower = archive
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if lower.ends_with(".tar.gz")
        || lower.ends_with(".tgz")
        || lower.contains("linux-")
        || lower.contains("macos-")
    {
        return true;
    }
    if let Some(root) = unpacked_root {
        let is_app_bundle = root
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.ends_with(".app"));
        if is_app_bundle || root.join("Contents/MacOS").is_dir() {
            return true;
        }
    }
    false
}

/// Refuses lossy cross-OS Unix archive delta generation on Windows hosts, where
/// `nsh_updater::delta::tree` cannot preserve POSIX executable bits (`0o755`).
pub(crate) fn check_archive_delta_host_support(
    host_is_unix: bool,
    base_archive: &Path,
    target_archive: &Path,
    target_root: Option<&Path>,
) -> Result<(), Error> {
    if !host_is_unix
        && (is_unix_target_archive(base_archive, None)
            || is_unix_target_archive(target_archive, target_root))
    {
        return Err(Error::Delta(format!(
            "cannot build Unix archive delta for {} on a non-Unix host: Windows filesystems drop POSIX executable bits required by nsh_updater::delta::tree; build Linux/macOS archive deltas on Linux or macOS",
            target_archive.display()
        )));
    }
    Ok(())
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_unix_host_rejects_unix_archive_deltas_and_allows_windows_zip() {
        let linux_base = Path::new("DangoFBT-27.1.0-linux-x86_64.tar.gz");
        let linux_target = Path::new("DangoFBT-27.1.1-linux-x86_64.tar.gz");
        let mac_zip_base = Path::new("DangoFBT-27.1.0-macos-aarch64.zip");
        let mac_zip_target = Path::new("DangoFBT-27.1.1-macos-aarch64.zip");
        let win_base = Path::new("DangoFBT-27.1.0-windows-x86_64.zip");
        let win_target = Path::new("DangoFBT-27.1.1-windows-x86_64.zip");

        assert!(check_archive_delta_host_support(false, linux_base, linux_target, None).is_err());
        assert!(
            check_archive_delta_host_support(false, mac_zip_base, mac_zip_target, None).is_err()
        );
        assert!(
            check_archive_delta_host_support(
                false,
                Path::new("base.zip"),
                Path::new("target.zip"),
                Some(Path::new("/tmp/DangoFBT.app")),
            )
            .is_err()
        );
        assert!(check_archive_delta_host_support(false, win_base, win_target, None).is_ok());

        assert!(check_archive_delta_host_support(true, linux_base, linux_target, None).is_ok());
        assert!(check_archive_delta_host_support(true, mac_zip_base, mac_zip_target, None).is_ok());
        assert!(check_archive_delta_host_support(true, win_base, win_target, None).is_ok());
    }

    fn write_test_zip(path: &Path, entries: &[(&str, &[u8])]) {
        use std::io::Write as _;
        let file = File::create(path).expect("create test zip");
        let mut writer = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, data) in entries {
            writer.start_file(*name, opts).expect("start zip entry");
            writer.write_all(data).expect("write zip entry");
        }
        writer.finish().expect("finish zip");
    }

    fn write_test_tar_gz(path: &Path, entries: &[(&str, &[u8])]) {
        let file = File::create(path).expect("create test tar.gz");
        let enc = flate2::write::GzEncoder::new(file, flate2::Compression::default());
        let mut builder = tar::Builder::new(enc);
        for (name, data) in entries {
            let mut header = tar::Header::new_gnu();
            header.set_entry_type(tar::EntryType::Regular);
            header.set_mode(0o644);
            header.set_size(data.len() as u64);
            header.set_cksum();
            builder
                .append_data(&mut header, *name, *data)
                .expect("append tar entry");
        }
        let enc = builder.into_inner().expect("finish tar");
        enc.finish().expect("finish gzip");
    }

    #[test]
    fn bounded_extraction_rejects_over_limit_entries_and_bytes_for_zip_and_tar_gz() {
        let scratch = ScratchDir::new("bounded-extract").expect("scratch");
        let zip_many = scratch.path().join("many.zip");
        let tar_many = scratch.path().join("many.tar.gz");
        let names: Vec<String> = (0..6).map(|i| format!("DangoFBT/f{i}.txt")).collect();
        let entry_refs: Vec<(&str, &[u8])> = names
            .iter()
            .map(|n| (n.as_str(), b"ab".as_slice()))
            .collect();
        write_test_zip(&zip_many, &entry_refs);
        write_test_tar_gz(&tar_many, &entry_refs);

        // Exact entry limit passes for both formats; one below fails cleanly.
        let ok_limits = ExtractLimits {
            max_bytes: 1024,
            max_entries: 6,
        };
        let dest_zip_ok = scratch.path().join("zip-ok");
        fs::create_dir_all(&dest_zip_ok).unwrap();
        assert!(extract_archive_safely_with_limits(&zip_many, &dest_zip_ok, ok_limits).is_ok());

        let dest_tar_ok = scratch.path().join("tar-ok");
        fs::create_dir_all(&dest_tar_ok).unwrap();
        assert!(extract_archive_safely_with_limits(&tar_many, &dest_tar_ok, ok_limits).is_ok());

        let tight_entries = ExtractLimits {
            max_bytes: 1024,
            max_entries: 5,
        };
        let dest_zip_err = scratch.path().join("zip-entries-err");
        fs::create_dir_all(&dest_zip_err).unwrap();
        let zip_err = extract_archive_safely_with_limits(&zip_many, &dest_zip_err, tight_entries)
            .unwrap_err();
        assert!(
            matches!(zip_err, Error::Archive(ref msg) if msg.contains("maximum entry count")),
            "unexpected zip entry-limit error: {zip_err}"
        );

        let dest_tar_err = scratch.path().join("tar-entries-err");
        fs::create_dir_all(&dest_tar_err).unwrap();
        let tar_err = extract_archive_safely_with_limits(&tar_many, &dest_tar_err, tight_entries)
            .unwrap_err();
        assert!(
            matches!(tar_err, Error::Archive(ref msg) if msg.contains("maximum entry count")),
            "unexpected tar.gz entry-limit error: {tar_err}"
        );

        // Cumulative extracted-byte limit (including highly-compressible payload across files).
        let payload = vec![0u8; 600];
        let zip_big = scratch.path().join("big.zip");
        let tar_big = scratch.path().join("big.tar.gz");
        let two_files = [
            ("DangoFBT/a.bin", payload.as_slice()),
            ("DangoFBT/b.bin", payload.as_slice()),
        ];
        write_test_zip(&zip_big, &two_files);
        write_test_tar_gz(&tar_big, &two_files);

        // Exact 1200-byte limit passes; 1199-byte limit fails cleanly for both zip & tar.gz.
        let exact_bytes = ExtractLimits {
            max_bytes: 1200,
            max_entries: 10,
        };
        let dest_zip_bytes_ok = scratch.path().join("zip-bytes-ok");
        fs::create_dir_all(&dest_zip_bytes_ok).unwrap();
        assert!(
            extract_archive_safely_with_limits(&zip_big, &dest_zip_bytes_ok, exact_bytes).is_ok()
        );

        let dest_tar_bytes_ok = scratch.path().join("tar-bytes-ok");
        fs::create_dir_all(&dest_tar_bytes_ok).unwrap();
        assert!(
            extract_archive_safely_with_limits(&tar_big, &dest_tar_bytes_ok, exact_bytes).is_ok()
        );

        let tight_bytes = ExtractLimits {
            max_bytes: 1199,
            max_entries: 10,
        };
        let dest_zip_bytes_err = scratch.path().join("zip-bytes-err");
        fs::create_dir_all(&dest_zip_bytes_err).unwrap();
        let zip_bytes_err =
            extract_archive_safely_with_limits(&zip_big, &dest_zip_bytes_err, tight_bytes)
                .unwrap_err();
        assert!(
            matches!(zip_bytes_err, Error::Archive(ref msg) if msg.contains("maximum extracted size")),
            "unexpected zip byte-limit error: {zip_bytes_err}"
        );

        let dest_tar_bytes_err = scratch.path().join("tar-bytes-err");
        fs::create_dir_all(&dest_tar_bytes_err).unwrap();
        let tar_bytes_err =
            extract_archive_safely_with_limits(&tar_big, &dest_tar_bytes_err, tight_bytes)
                .unwrap_err();
        assert!(
            matches!(tar_bytes_err, Error::Archive(ref msg) if msg.contains("maximum extracted size")),
            "unexpected tar.gz byte-limit error: {tar_bytes_err}"
        );

        // Verify streaming `copy_bounded` rejects an over-limit stream even without trusting headers.
        let mut extracted = 0u64;
        let stream = vec![b'x'; 200];
        let mut cursor = io::Cursor::new(stream);
        let mut sink = Vec::new();
        let err = copy_bounded(
            Path::new("bomb.zip"),
            &mut cursor,
            &mut sink,
            &mut extracted,
            100,
            Path::new("out.bin"),
        )
        .unwrap_err();
        assert!(matches!(err, Error::Archive(ref msg) if msg.contains("maximum extracted size")));
        assert_eq!(sink.len(), 101, "copy_bounded must stop at max_bytes + 1");
    }
}
