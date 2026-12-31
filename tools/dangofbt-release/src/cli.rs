//! Zero-dependency CLI argument parser and command dispatcher for
//! `dangofbt-release`.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::str::FromStr;

use crate::{
    ApplyDeltaOptions, BuildDeltaOptions, BuildExtensionManifestOptions, BuildManifestOptions,
    Channel, CheckInputsOptions, CheckPromotionOptions, ComputeAbiFingerprintOptions,
    DEFAULT_MAX_DELTA_PERCENT, DeltaKind, DeltaOutcome, Error, InspectArchiveOptions, Platform,
    SignAnnouncementsOptions, VerifyAnnouncementsOptions, VerifyExtensionFeedOptions,
    VerifyFeedOptions, apply_delta, build_delta, build_extension_manifest, build_manifest,
    check_inputs, check_promotion, compute_abi_fingerprint, inspect_archive, sign_announcements,
    verify_announcements, verify_extension_feed, verify_feed,
};

const USAGE: &str = "\
dangofbt-release — DangoFBT release validation and signed manifest tool

USAGE:
  dangofbt-release compute-abi-fingerprint [OPTIONS]
  dangofbt-release build-delta [OPTIONS]
  dangofbt-release apply-delta [OPTIONS]
  dangofbt-release verify-delta [OPTIONS]
  dangofbt-release check-inputs [OPTIONS]
  dangofbt-release inspect-archive [OPTIONS]
  dangofbt-release build-manifest [OPTIONS]
  dangofbt-release verify-feed [OPTIONS]
  dangofbt-release build-extension-manifest [OPTIONS]
  dangofbt-release verify-extension-feed [OPTIONS]
  dangofbt-release check-promotion [OPTIONS]
  dangofbt-release sign-announcements [OPTIONS]
  dangofbt-release verify-announcements [OPTIONS]

Run `dangofbt-release <subcommand> --help` for subcommand options.";

const COMPUTE_ABI_USAGE: &str = "\
USAGE:
  dangofbt-release compute-abi-fingerprint [--root <dir>] [--json]

OPTIONS:
  --root <dir>       Repository root (defaults to current directory)
  --json             Emit JSON { \"nativeAbiSha256\": \"...\", \"fileCount\": N }";

const BUILD_DELTA_USAGE: &str = "\
USAGE:
  dangofbt-release build-delta --base <path> --target <path> --out <file> [OPTIONS]

OPTIONS:
  --base <path>              Baseline archive (.zip/.tar.gz), directory, or .nshpkg
  --target <path>            Target archive (.zip/.tar.gz) or .nshpkg
  --out <file>               Output path for the zstd delta file
  --kind <auto|archive|package>  Artifact kind (default: auto)
  --from <version>           Optional explicit baseline version (default: auto-detected)
  --max-delta-percent <1..=100>  Skip patch when larger than this % of target (default: 65)
  --json                     Emit machine-readable JSON result";

const APPLY_DELTA_USAGE: &str = "\
USAGE:
  dangofbt-release apply-delta --base <path> --delta <file> --expected-result <sha256> [OPTIONS]
  dangofbt-release verify-delta --base <path> --delta <file> --expected-result <sha256> [OPTIONS]

OPTIONS:
  --base <path>              Baseline archive (.zip/.tar.gz), directory, or .nshpkg
  --delta <file>             Native zstd delta file
  --expected-result <sha256> Expected 64-hex SHA-256 of the reconstructed .tar or raw .nshpkg
  --expected-base <sha256>   Optional expected 64-hex SHA-256 of the canonical base
  --kind <auto|archive|package>  Artifact kind (default: auto)
  --out <file>               Optional path to write the reconstructed output";

const CHECK_INPUTS_USAGE: &str = "\
USAGE:
  dangofbt-release check-inputs --repo-root <dir> [OPTIONS]

OPTIONS:
  --repo-root <dir>          Repository root (defaults to current directory)
  --channel <nightly|beta|stable>  Validate version against target release channel
  --version <expected>       Require exact match with nsh.json version
                             Nightly requires YY.M.PATCH-main.B, where B is the build
  --previous-version <v>     Check calendar and track progression
  --previous-build <n>       Require strictly greater build number
  --require-notes            Require non-empty CHANGELOG.md & CHANGELOG.zh.md sections
  --allow-unreleased         Fall back to Unreleased/未发布 heading for dry-run checks
  --out-notes-dir <dir>      Write extracted notes.en.md and notes.zh-Hans.md";

const INSPECT_ARCHIVE_USAGE: &str = "\
USAGE:
  dangofbt-release inspect-archive --path <file-or-dir> --platform <p> \\
    --expected-id <id> --expected-version <v> --expected-build <n> [OPTIONS]

OPTIONS:
  --path <file-or-dir>          Path to .zip, .tar.gz, or extracted app directory
  --platform <p>                windows-x86_64 | linux-x86_64 | macos-aarch64 | macos-x86_64
  --expected-id <id>            Expected app ID
  --expected-version <v>        Expected CalVer version
  --expected-build <n>          Expected integer build number (1..=65535)
  --expected-public-key <b64>   Require matching nsh-updater.json publicKey
  --managed                     Require standalone-inventory.json to be absent
  --require-updater             Require updater-capable nsh-updater.json
  --app-name <name>             Top-level app name (default: DangoFBT)";

const BUILD_MANIFEST_USAGE: &str = "\
USAGE:
  dangofbt-release build-manifest --id <id> --version <v> --channel <nightly|beta|stable> \\
    --expected-build <n> --commit-sha <sha> [--release-page <url>] \\
    --base-url <https://...> --notes <en-file> --expected-public-key <b64> \\
    (--secret-key-env <ENV> | --secret-key-file <path>) --out <dir> [OPTIONS]

OPTIONS:
  --id <id>                         Application identifier
  --version <v>                     YY.M.PATCH, YY.M.PATCH-beta.N, or YY.M.PATCH-main.B
  --channel <nightly|beta|stable>   Target release channel
  --base-url <https://...>          Immutable release base URL. For main previews, use the update
                                    server directory ending in /releases/v<version> and include
                                    at least one desktop asset.
  --notes <en-file>                 Default English release notes Markdown file
  --localized-notes <locale>=<file> Additional localized notes (repeatable)
  --asset <platform>=<path>         Versioned asset file (repeatable)
  --link <platform>=<url>           Mobile/store link (android, ios, harmonyos; repeatable)
  --package <path.nshpkg>           Signed .nshpkg code package to attach as Manifest.package
  --package-root <b64>              Trusted .nshpkg root public key (repeatable; required with
                                    --package when no local desktop Shell archives are given)
  --previous [<platform>=]<path>    Previous desktop archive for native delta generation (repeatable)
  --previous-package <path.nshpkg>  Previous .nshpkg for package delta generation (repeatable)
  --shell-manifest <latest.json>    Earlier signed Shell latest.json (with sibling .sig) whose
                                    version, build, and platforms are carried for Fast OTA
  --max-delta-percent <1..=100>     Maximum delta size percentage of full target (default: 65)
  --native-abi-sha256 <64-hex>      Optional lowercase 64-hex native ABI SHA-256 bound into signed
                                    latest.json (verified against carried Shell on Fast OTA)
  --secret-key-env <ENV>            Environment variable holding Ed25519 secret seed
  --secret-key-file <path>          File holding Ed25519 secret seed
  --expected-public-key <b64>       Expected Ed25519 signing public key (base64)
  --embedded-public-key <b64>       Optional successor public key embedded in archives (bridge release)
  --require-platform <p>            Require platform key in manifest (repeatable)
  --expected-build <n>              Signed build (1..65535), also B in -main.B
  --commit-sha <sha>                Full 40-digit Git commit of the packaged source
  --release-page <url>              Main previews automatically use <base-url>/index.html.
                                    Stable and beta optionally accept
                                    https://github.com/DangoVR/DangoFBT/releases/tag/v<version>
  --out <dir>                       Output directory for latest.json, .sig, and notes";

const VERIFY_FEED_USAGE: &str = "\
USAGE:
  dangofbt-release verify-feed --feed-dir <dir> --expected-id <id> \\
    --expected-public-key <b64> --channel <nightly|beta|stable> [OPTIONS]

OPTIONS:
  --feed-dir <dir>              Directory holding latest.json and latest.json.sig
  --expected-id <id>            Expected Manifest.id
  --expected-public-key <b64>   Expected Ed25519 public key (base64)
  --channel <nightly|beta|stable> Target release channel
  --assets-dir <dir>            Optional local directory to verify asset sizes & SHA-256
  --require-platform <p>        Require platform key in feed (repeatable)
  --expected-version <v>        Optional expected version string
  --package-root <b64>          Trusted .nshpkg root public key (repeatable)";

const BUILD_EXTENSION_MANIFEST_USAGE: &str = "\
USAGE:
  dangofbt-release build-extension-manifest --package <file.nshpkg> --expected-host <host-id> \\
    --extension-root <b64> --base-url <https://...> --expected-public-key <b64> \\
    (--secret-key-env <ENV> | --secret-key-file <path>) --out <dir> [OPTIONS]

OPTIONS:
  --package <file.nshpkg>           Signed extension .nshpkg file
  --expected-id <id>                Optional expected extension identifier
  --expected-host <host-id>         Expected host application identifier
  --expected-api <MAJOR.MINOR>      Optional host extension API version (e.g. 2.0)
  --extension-root <b64>            Trusted extension .nshpkg root public key (repeatable)
  --base-url <https://...>          Base feed URL for this extension (e.g. <origin>/extensions/<id>)
  --notes <en-file>                 Optional extension release notes file (defaults to inline
                                    \"Official DangoFBT extension <id> v<version>\")
  --localized-notes <locale>=<file> Optional extension-specific localized notes (repeatable)
  --secret-key-env <ENV>            Environment variable holding Ed25519 manifest secret seed
  --secret-key-file <path>          File holding Ed25519 manifest secret seed
  --expected-public-key <b64>       Expected Ed25519 manifest public key (base64)
  --out <dir>                       Output directory for latest.json, .sig, v<ver>/*.nshpkg, SHA256SUMS.txt";

const VERIFY_EXTENSION_FEED_USAGE: &str = "\
USAGE:
  dangofbt-release verify-extension-feed --feed-dir <dir> --expected-id <id> \\
    --expected-host <host-id> --expected-public-key <b64> --extension-root <b64> [OPTIONS]

OPTIONS:
  --feed-dir <dir>                  Directory holding latest.json, .sig, v<ver>/*.nshpkg, SHA256SUMS.txt
  --expected-id <id>                Expected extension identifier
  --expected-host <host-id>         Expected host application identifier
  --expected-api <MAJOR.MINOR>      Optional host extension API version (e.g. 2.0)
  --expected-public-key <b64>       Expected Ed25519 manifest public key (base64)
  --extension-root <b64>            Trusted extension .nshpkg root public key (repeatable)
  --expected-version <v>            Optional expected extension version";

const CHECK_PROMOTION_USAGE: &str = "\
USAGE:
  dangofbt-release check-promotion --candidate-feed-dir <dir> --expected-id <id> \\
    --expected-public-key <b64> --channel <nightly|beta|stable> [OPTIONS]

OPTIONS:
  --candidate-feed-dir <dir>    Staged candidate directory holding latest.json and .sig
  --candidate-assets-dir <dir>  Optional local asset directory for SHA-256 & size checks
  --expected-id <id>            Expected Manifest.id
  --expected-public-key <b64>   Expected Ed25519 public key (base64)
  --channel <nightly|beta|stable> Target channel being promoted
  --require-platform <p>        Require platform key in feed (repeatable)
  --candidate-build <n>         Require this exact signed candidate build
  --live-stable-manifest <file> Currently live stable/latest.json (if published)
  --live-stable-build <n>       Currently live stable integer build (if known)
  --live-beta-manifest <file>   Currently live beta/latest.json (if published)
  --live-beta-build <n>         Currently live beta integer build (if known)
  --live-nightly-manifest <f>   Currently live nightly/latest.json (if published)
  --live-nightly-build <n>      Currently live nightly integer build (if known)
  --package-root <b64>          Trusted .nshpkg root public key for candidate verification (repeatable)

Place each live signature beside its manifest as <file>.sig.
Supply the live build for any older stable or beta manifest without a signed build.
New releases must exceed every live build. An identical signed feed can resume promotion.";

const SIGN_ANNOUNCEMENTS_USAGE: &str = "\
USAGE:
  dangofbt-release sign-announcements --input <file.json> --expected-id <id> \\
    --expected-public-key <b64> (--secret-key-env <ENV> | --secret-key-file <path>) --out <dir>

OPTIONS:
  --input <file.json>           Input announcement feed JSON document
  --expected-id <id>            Expected application identifier
  --expected-public-key <b64>   Expected Ed25519 public key (base64)
  --secret-key-env <ENV>        Environment variable holding Ed25519 secret seed
  --secret-key-file <path>      File holding Ed25519 secret seed
  --out <dir>                   Output directory for latest.json and latest.json.sig";

const VERIFY_ANNOUNCEMENTS_USAGE: &str = "\
USAGE:
  dangofbt-release verify-announcements --feed-dir <dir> --expected-id <id> \\
    --expected-public-key <b64>

OPTIONS:
  --feed-dir <dir>              Directory containing latest.json and latest.json.sig
  --expected-id <id>            Expected application identifier
  --expected-public-key <b64>   Expected Ed25519 public key (base64)";

/// Runs the CLI with the provided argument slice (excluding argv[0]).
pub fn run(args: &[String]) -> Result<String, Error> {
    let Some((cmd, rest)) = args.split_first() else {
        return Err(Error::InvalidArgument(USAGE.to_owned()));
    };
    match cmd.as_str() {
        "-h" | "--help" | "help" if rest.is_empty() => Ok(USAGE.to_owned()),
        "-h" | "--help" | "help" => Err(Error::InvalidArgument(format!(
            "unexpected extra arguments after {cmd:?}"
        ))),
        "compute-abi-fingerprint" => run_compute_abi_fingerprint(rest),
        "build-delta" => run_build_delta(rest),
        "apply-delta" | "verify-delta" => run_apply_delta(rest),
        "check-inputs" => run_check_inputs(rest),
        "inspect-archive" => run_inspect_archive(rest),
        "build-manifest" => run_build_manifest(rest),
        "verify-feed" => run_verify_feed(rest),
        "build-extension-manifest" => run_build_extension_manifest(rest),
        "verify-extension-feed" => run_verify_extension_feed(rest),
        "check-promotion" => run_check_promotion(rest),
        "sign-announcements" => run_sign_announcements(rest),
        "verify-announcements" => run_verify_announcements(rest),
        other => Err(Error::InvalidArgument(format!(
            "unknown subcommand {other:?}\n\n{USAGE}"
        ))),
    }
}

fn run_check_inputs(args: &[String]) -> Result<String, Error> {
    if has_help(args) {
        return Ok(CHECK_INPUTS_USAGE.to_owned());
    }
    let mut repo_root = PathBuf::from(".");
    let mut channel = None;
    let mut expected_version = None;
    let mut previous_version = None;
    let mut previous_build = None;
    let mut require_notes = false;
    let mut allow_unreleased = false;
    let mut out_notes_dir = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--repo-root" => {
                repo_root = PathBuf::from(next_val(args, &mut i, "--repo-root")?);
            }
            "--channel" => {
                let raw = next_val(args, &mut i, "--channel")?;
                channel = Some(Channel::from_str(&raw)?);
            }
            "--version" => {
                expected_version = Some(next_val(args, &mut i, "--version")?);
            }
            "--previous-version" => {
                let val = next_val(args, &mut i, "--previous-version")?;
                if !val.trim().is_empty() {
                    previous_version = Some(val);
                }
            }
            "--previous-build" => {
                let val = next_val(args, &mut i, "--previous-build")?;
                if !val.trim().is_empty() {
                    previous_build = Some(parse_u64(&val, "--previous-build")?);
                }
            }
            "--require-notes" => {
                require_notes = true;
            }
            "--allow-unreleased" => {
                allow_unreleased = true;
            }
            "--out-notes-dir" => {
                out_notes_dir = Some(PathBuf::from(next_val(args, &mut i, "--out-notes-dir")?));
            }
            flag => {
                return Err(Error::InvalidArgument(format!(
                    "unknown option {flag:?} for check-inputs"
                )));
            }
        }
        i += 1;
    }

    let report = check_inputs(&CheckInputsOptions {
        repo_root,
        channel,
        expected_version,
        previous_version,
        previous_build,
        require_notes,
        allow_unreleased,
        out_notes_dir,
    })?;

    Ok(format!(
        "check-inputs ok: id={} version={} build={} app_crates={} independent_crates={} notes_en={} notes_zh_hans={}",
        report.id,
        report.version,
        report.build,
        report.workspace_app_crates.len(),
        report.independent_crates.len(),
        report.notes_en.is_some(),
        report.notes_zh_hans.is_some(),
    ))
}

fn run_inspect_archive(args: &[String]) -> Result<String, Error> {
    if has_help(args) {
        return Ok(INSPECT_ARCHIVE_USAGE.to_owned());
    }
    let mut path = None;
    let mut platform = None;
    let mut expected_id = None;
    let mut expected_version = None;
    let mut expected_build = None;
    let mut expected_public_key = None;
    let mut managed = false;
    let mut require_updater = false;
    let mut app_name = "DangoFBT".to_owned();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--path" => path = Some(PathBuf::from(next_val(args, &mut i, "--path")?)),
            "--platform" => {
                let raw = next_val(args, &mut i, "--platform")?;
                platform = Some(Platform::from_str(&raw)?);
            }
            "--expected-id" => expected_id = Some(next_val(args, &mut i, "--expected-id")?),
            "--expected-version" => {
                expected_version = Some(next_val(args, &mut i, "--expected-version")?);
            }
            "--expected-build" => {
                let raw = next_val(args, &mut i, "--expected-build")?;
                expected_build = Some(parse_u64(&raw, "--expected-build")?);
            }
            "--expected-public-key" => {
                let raw = next_val(args, &mut i, "--expected-public-key")?;
                if !raw.trim().is_empty() {
                    expected_public_key = Some(raw);
                }
            }
            "--managed" => managed = true,
            "--require-updater" => require_updater = true,
            "--app-name" => app_name = next_val(args, &mut i, "--app-name")?,
            flag => {
                return Err(Error::InvalidArgument(format!(
                    "unknown option {flag:?} for inspect-archive"
                )));
            }
        }
        i += 1;
    }

    let report = inspect_archive(&InspectArchiveOptions {
        path: required_opt(path, "--path")?,
        platform: required_opt(platform, "--platform")?,
        expected_id: required_opt(expected_id, "--expected-id")?,
        expected_version: required_opt(expected_version, "--expected-version")?,
        expected_build: Some(required_opt(expected_build, "--expected-build")?),
        expected_public_key,
        managed,
        require_updater,
        app_name,
    })?;

    Ok(format!(
        "inspect-archive ok: platform={} id={} version={} build={} files={} updater={} standalone_inventory={}",
        report.platform,
        report.app_id,
        report.version,
        report.build,
        report.file_count,
        report.has_updater,
        report.has_standalone_inventory,
    ))
}

fn run_build_manifest(args: &[String]) -> Result<String, Error> {
    if has_help(args) {
        return Ok(BUILD_MANIFEST_USAGE.to_owned());
    }
    let mut id = None;
    let mut version = None;
    let mut channel = None;
    let mut base_url = None;
    let mut notes_path = None;
    let mut localized_notes = Vec::new();
    let mut assets = Vec::new();
    let mut links = Vec::new();
    let mut secret_key_env = None;
    let mut secret_key_file = None;
    let mut expected_public_key = None;
    let mut embedded_public_key = None;
    let mut require_platforms = Vec::new();
    let mut expected_build = None;
    let mut commit_sha = None;
    let mut release_page = None;
    let mut out_dir = None;
    let mut package = None;
    let mut package_roots = Vec::new();
    let mut previous_assets = Vec::new();
    let mut previous_packages = Vec::new();
    let mut shell_manifest = None;
    let mut max_delta_percent = None;
    let mut native_abi_sha256 = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--id" => id = Some(next_val(args, &mut i, "--id")?),
            "--version" => version = Some(next_val(args, &mut i, "--version")?),
            "--channel" => {
                let raw = next_val(args, &mut i, "--channel")?;
                channel = Some(Channel::from_str(&raw)?);
            }
            "--base-url" => base_url = Some(next_val(args, &mut i, "--base-url")?),
            "--notes" => notes_path = Some(PathBuf::from(next_val(args, &mut i, "--notes")?)),
            "--localized-notes" => {
                let raw = next_val(args, &mut i, "--localized-notes")?;
                let (locale, path) = split_kv(&raw, "--localized-notes")?;
                localized_notes.push((locale, PathBuf::from(path)));
            }
            "--asset" => {
                let raw = next_val(args, &mut i, "--asset")?;
                let (platform, path) = split_kv(&raw, "--asset")?;
                assets.push((platform, PathBuf::from(path)));
            }
            "--link" => {
                let raw = next_val(args, &mut i, "--link")?;
                let (platform, url) = split_kv(&raw, "--link")?;
                links.push((platform, url));
            }
            "--package" => {
                package = Some(PathBuf::from(next_val(args, &mut i, "--package")?));
            }
            "--package-root" => {
                package_roots.push(next_val(args, &mut i, "--package-root")?);
            }
            "--previous" => {
                let raw = next_val(args, &mut i, "--previous")?;
                previous_assets.push(parse_previous_asset_arg(&raw)?);
            }
            "--previous-package" => {
                previous_packages.push(PathBuf::from(next_val(
                    args,
                    &mut i,
                    "--previous-package",
                )?));
            }
            "--shell-manifest" => {
                shell_manifest = Some(PathBuf::from(next_val(args, &mut i, "--shell-manifest")?));
            }
            "--max-delta-percent" => {
                let raw = next_val(args, &mut i, "--max-delta-percent")?;
                max_delta_percent = Some(parse_u8(&raw, "--max-delta-percent")?);
            }
            "--native-abi-sha256" => {
                native_abi_sha256 = Some(next_val(args, &mut i, "--native-abi-sha256")?);
            }
            "--secret-key-env" => {
                secret_key_env = Some(next_val(args, &mut i, "--secret-key-env")?);
            }
            "--secret-key-file" => {
                secret_key_file = Some(PathBuf::from(next_val(args, &mut i, "--secret-key-file")?));
            }
            "--expected-public-key" => {
                expected_public_key = Some(next_val(args, &mut i, "--expected-public-key")?);
            }
            "--embedded-public-key" => {
                let raw = next_val(args, &mut i, "--embedded-public-key")?;
                if !raw.trim().is_empty() {
                    embedded_public_key = Some(raw);
                }
            }
            "--require-platform" => {
                require_platforms.push(next_val(args, &mut i, "--require-platform")?);
            }
            "--expected-build" => {
                let raw = next_val(args, &mut i, "--expected-build")?;
                expected_build = Some(parse_u64(&raw, "--expected-build")?);
            }
            "--commit-sha" => commit_sha = Some(next_val(args, &mut i, "--commit-sha")?),
            "--release-page" => release_page = Some(next_val(args, &mut i, "--release-page")?),
            "--out" => out_dir = Some(PathBuf::from(next_val(args, &mut i, "--out")?)),
            flag => {
                return Err(Error::InvalidArgument(format!(
                    "unknown option {flag:?} for build-manifest"
                )));
            }
        }
        i += 1;
    }

    let secret_key = match (secret_key_env, secret_key_file) {
        (Some(var), None) => env::var(&var).map_err(|_| {
            Error::InvalidArgument(format!(
                "environment variable {var:?} for --secret-key-env is not set"
            ))
        })?,
        (None, Some(path)) => fs::read_to_string(&path).map_err(|e| Error::io(&path, e))?,
        (Some(_), Some(_)) => {
            return Err(Error::InvalidArgument(
                "specify only one of --secret-key-env or --secret-key-file".into(),
            ));
        }
        (None, None) => {
            return Err(Error::InvalidArgument(
                "missing signing key: pass --secret-key-env or --secret-key-file".into(),
            ));
        }
    };

    let report = build_manifest(&BuildManifestOptions {
        id: required_opt(id, "--id")?,
        version: required_opt(version, "--version")?,
        channel: required_opt(channel, "--channel")?,
        base_url: required_opt(base_url, "--base-url")?,
        notes_path: required_opt(notes_path, "--notes")?,
        localized_notes,
        assets,
        links,
        secret_key,
        expected_public_key: required_opt(expected_public_key, "--expected-public-key")?,
        embedded_public_key,
        require_platforms,
        out_dir: required_opt(out_dir, "--out")?,
        expected_build: required_opt(expected_build, "--expected-build")?,
        commit_sha: required_opt(commit_sha, "--commit-sha")?,
        release_page,
        package,
        package_roots,
        previous_assets,
        previous_packages,
        shell_manifest,
        max_delta_percent,
        native_abi_sha256,
    })?;

    Ok(format!(
        "build-manifest ok: manifest={} sig={} platforms={} package={} deltas={} skipped_deltas={} sha256={}",
        report.manifest_path.display(),
        report.signature_path.display(),
        report.platforms.join(","),
        report.has_package,
        report.delta_paths.len(),
        report.skipped_deltas.len(),
        report.manifest_sha256,
    ))
}

fn run_verify_feed(args: &[String]) -> Result<String, Error> {
    if has_help(args) {
        return Ok(VERIFY_FEED_USAGE.to_owned());
    }
    let mut feed_dir = None;
    let mut expected_id = None;
    let mut expected_public_key = None;
    let mut channel = None;
    let mut assets_dir = None;
    let mut require_platforms = Vec::new();
    let mut expected_version = None;
    let mut package_roots = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--feed-dir" => feed_dir = Some(PathBuf::from(next_val(args, &mut i, "--feed-dir")?)),
            "--expected-id" => expected_id = Some(next_val(args, &mut i, "--expected-id")?),
            "--expected-public-key" => {
                expected_public_key = Some(next_val(args, &mut i, "--expected-public-key")?);
            }
            "--channel" => {
                let raw = next_val(args, &mut i, "--channel")?;
                channel = Some(Channel::from_str(&raw)?);
            }
            "--assets-dir" => {
                assets_dir = Some(PathBuf::from(next_val(args, &mut i, "--assets-dir")?));
            }
            "--require-platform" => {
                require_platforms.push(next_val(args, &mut i, "--require-platform")?);
            }
            "--expected-version" => {
                expected_version = Some(next_val(args, &mut i, "--expected-version")?);
            }
            "--package-root" => {
                package_roots.push(next_val(args, &mut i, "--package-root")?);
            }
            flag => {
                return Err(Error::InvalidArgument(format!(
                    "unknown option {flag:?} for verify-feed"
                )));
            }
        }
        i += 1;
    }

    let report = verify_feed(&VerifyFeedOptions {
        feed_dir: required_opt(feed_dir, "--feed-dir")?,
        expected_id: required_opt(expected_id, "--expected-id")?,
        expected_public_key: required_opt(expected_public_key, "--expected-public-key")?,
        channel: required_opt(channel, "--channel")?,
        assets_dir,
        require_platforms,
        expected_version,
        package_roots,
    })?;

    Ok(format!(
        "verify-feed ok: id={} version={} platforms={} locales={} local_assets={}",
        report.id,
        report.version,
        report.platforms.join(","),
        report.localized_locales.join(","),
        report.verified_local_assets,
    ))
}

fn run_build_extension_manifest(args: &[String]) -> Result<String, Error> {
    if has_help(args) {
        return Ok(BUILD_EXTENSION_MANIFEST_USAGE.to_owned());
    }
    let mut package = None;
    let mut expected_id = None;
    let mut expected_host = None;
    let mut expected_api = None;
    let mut extension_roots = Vec::new();
    let mut base_url = None;
    let mut notes_path = None;
    let mut localized_notes = Vec::new();
    let mut secret_key_env = None;
    let mut secret_key_file = None;
    let mut expected_public_key = None;
    let mut out_dir = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--package" => package = Some(PathBuf::from(next_val(args, &mut i, "--package")?)),
            "--expected-id" => expected_id = Some(next_val(args, &mut i, "--expected-id")?),
            "--expected-host" => expected_host = Some(next_val(args, &mut i, "--expected-host")?),
            "--expected-api" => expected_api = Some(next_val(args, &mut i, "--expected-api")?),
            "--extension-root" => {
                extension_roots.push(next_val(args, &mut i, "--extension-root")?);
            }
            "--base-url" => base_url = Some(next_val(args, &mut i, "--base-url")?),
            "--notes" => notes_path = Some(PathBuf::from(next_val(args, &mut i, "--notes")?)),
            "--localized-notes" => {
                let raw = next_val(args, &mut i, "--localized-notes")?;
                let (locale, path) = split_kv(&raw, "--localized-notes")?;
                localized_notes.push((locale, PathBuf::from(path)));
            }
            "--secret-key-env" => {
                secret_key_env = Some(next_val(args, &mut i, "--secret-key-env")?);
            }
            "--secret-key-file" => {
                secret_key_file = Some(PathBuf::from(next_val(args, &mut i, "--secret-key-file")?));
            }
            "--expected-public-key" => {
                expected_public_key = Some(next_val(args, &mut i, "--expected-public-key")?);
            }
            "--out" => out_dir = Some(PathBuf::from(next_val(args, &mut i, "--out")?)),
            flag => {
                return Err(Error::InvalidArgument(format!(
                    "unknown option {flag:?} for build-extension-manifest"
                )));
            }
        }
        i += 1;
    }

    let secret_key = match (secret_key_env, secret_key_file) {
        (Some(var), None) => env::var(&var).map_err(|_| {
            Error::InvalidArgument(format!(
                "environment variable {var:?} for --secret-key-env is not set"
            ))
        })?,
        (None, Some(path)) => fs::read_to_string(&path).map_err(|e| Error::io(&path, e))?,
        (Some(_), Some(_)) => {
            return Err(Error::InvalidArgument(
                "specify only one of --secret-key-env or --secret-key-file".into(),
            ));
        }
        (None, None) => {
            return Err(Error::InvalidArgument(
                "missing signing key: pass --secret-key-env or --secret-key-file".into(),
            ));
        }
    };

    let report = build_extension_manifest(&BuildExtensionManifestOptions {
        package: required_opt(package, "--package")?,
        expected_id,
        expected_host: required_opt(expected_host, "--expected-host")?,
        expected_api,
        extension_roots,
        base_url: required_opt(base_url, "--base-url")?,
        notes_path,
        localized_notes,
        secret_key,
        expected_public_key: required_opt(expected_public_key, "--expected-public-key")?,
        out_dir: required_opt(out_dir, "--out")?,
    })?;

    Ok(format!(
        "build-extension-manifest ok: id={} version={} build={} host={} api={} manifest={} sig={} package={} sha256={}",
        report.id,
        report.version,
        report.build,
        report.host,
        report.api,
        report.manifest_path.display(),
        report.signature_path.display(),
        report.package_path.display(),
        report.manifest_sha256,
    ))
}

fn run_verify_extension_feed(args: &[String]) -> Result<String, Error> {
    if has_help(args) {
        return Ok(VERIFY_EXTENSION_FEED_USAGE.to_owned());
    }
    let mut feed_dir = None;
    let mut expected_id = None;
    let mut expected_host = None;
    let mut expected_api = None;
    let mut expected_public_key = None;
    let mut extension_roots = Vec::new();
    let mut expected_version = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--feed-dir" => feed_dir = Some(PathBuf::from(next_val(args, &mut i, "--feed-dir")?)),
            "--expected-id" => expected_id = Some(next_val(args, &mut i, "--expected-id")?),
            "--expected-host" => expected_host = Some(next_val(args, &mut i, "--expected-host")?),
            "--expected-api" => expected_api = Some(next_val(args, &mut i, "--expected-api")?),
            "--expected-public-key" => {
                expected_public_key = Some(next_val(args, &mut i, "--expected-public-key")?);
            }
            "--extension-root" => {
                extension_roots.push(next_val(args, &mut i, "--extension-root")?);
            }
            "--expected-version" => {
                expected_version = Some(next_val(args, &mut i, "--expected-version")?);
            }
            flag => {
                return Err(Error::InvalidArgument(format!(
                    "unknown option {flag:?} for verify-extension-feed"
                )));
            }
        }
        i += 1;
    }

    let report = verify_extension_feed(&VerifyExtensionFeedOptions {
        feed_dir: required_opt(feed_dir, "--feed-dir")?,
        expected_id: required_opt(expected_id, "--expected-id")?,
        expected_host: required_opt(expected_host, "--expected-host")?,
        expected_api,
        expected_public_key: required_opt(expected_public_key, "--expected-public-key")?,
        extension_roots,
        expected_version,
    })?;

    Ok(format!(
        "verify-extension-feed ok: id={} version={} build={} host={} api={} locales={} files={}",
        report.id,
        report.version,
        report.build,
        report.host,
        report.api,
        report.localized_locales.join(","),
        report.verified_files,
    ))
}

fn run_check_promotion(args: &[String]) -> Result<String, Error> {
    if has_help(args) {
        return Ok(CHECK_PROMOTION_USAGE.to_owned());
    }
    let mut candidate_feed_dir = None;
    let mut candidate_assets_dir = None;
    let mut expected_id = None;
    let mut expected_public_key = None;
    let mut channel = None;
    let mut require_platforms = Vec::new();
    let mut candidate_build = None;
    let mut live_stable_manifest = None;
    let mut live_stable_build = None;
    let mut live_beta_manifest = None;
    let mut live_beta_build = None;
    let mut live_nightly_manifest = None;
    let mut live_nightly_build = None;
    let mut package_roots = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--candidate-feed-dir" => {
                candidate_feed_dir = Some(PathBuf::from(next_val(
                    args,
                    &mut i,
                    "--candidate-feed-dir",
                )?));
            }
            "--candidate-assets-dir" => {
                candidate_assets_dir = Some(PathBuf::from(next_val(
                    args,
                    &mut i,
                    "--candidate-assets-dir",
                )?));
            }
            "--expected-id" => expected_id = Some(next_val(args, &mut i, "--expected-id")?),
            "--expected-public-key" => {
                expected_public_key = Some(next_val(args, &mut i, "--expected-public-key")?);
            }
            "--channel" => {
                let raw = next_val(args, &mut i, "--channel")?;
                channel = Some(Channel::from_str(&raw)?);
            }
            "--require-platform" => {
                require_platforms.push(next_val(args, &mut i, "--require-platform")?);
            }
            "--candidate-build" => {
                let raw = next_val(args, &mut i, "--candidate-build")?;
                if !raw.trim().is_empty() {
                    candidate_build = Some(parse_u64(&raw, "--candidate-build")?);
                }
            }
            "--live-stable-manifest" => {
                let raw = next_val(args, &mut i, "--live-stable-manifest")?;
                if !raw.trim().is_empty() {
                    live_stable_manifest = Some(PathBuf::from(raw));
                }
            }
            "--live-stable-build" => {
                let raw = next_val(args, &mut i, "--live-stable-build")?;
                if !raw.trim().is_empty() {
                    live_stable_build = Some(parse_u64(&raw, "--live-stable-build")?);
                }
            }
            "--live-beta-manifest" => {
                let raw = next_val(args, &mut i, "--live-beta-manifest")?;
                if !raw.trim().is_empty() {
                    live_beta_manifest = Some(PathBuf::from(raw));
                }
            }
            "--live-beta-build" => {
                let raw = next_val(args, &mut i, "--live-beta-build")?;
                if !raw.trim().is_empty() {
                    live_beta_build = Some(parse_u64(&raw, "--live-beta-build")?);
                }
            }
            "--live-nightly-manifest" => {
                let raw = next_val(args, &mut i, "--live-nightly-manifest")?;
                if !raw.trim().is_empty() {
                    live_nightly_manifest = Some(PathBuf::from(raw));
                }
            }
            "--live-nightly-build" => {
                let raw = next_val(args, &mut i, "--live-nightly-build")?;
                if !raw.trim().is_empty() {
                    live_nightly_build = Some(parse_u64(&raw, "--live-nightly-build")?);
                }
            }
            "--package-root" => {
                package_roots.push(next_val(args, &mut i, "--package-root")?);
            }
            flag => {
                return Err(Error::InvalidArgument(format!(
                    "unknown option {flag:?} for check-promotion"
                )));
            }
        }
        i += 1;
    }

    let report = check_promotion(&CheckPromotionOptions {
        candidate_feed_dir: required_opt(candidate_feed_dir, "--candidate-feed-dir")?,
        candidate_assets_dir,
        expected_id: required_opt(expected_id, "--expected-id")?,
        expected_public_key: required_opt(expected_public_key, "--expected-public-key")?,
        channel: required_opt(channel, "--channel")?,
        require_platforms,
        candidate_build,
        live_stable_manifest,
        live_stable_build,
        live_beta_manifest,
        live_beta_build,
        live_nightly_manifest,
        live_nightly_build,
        package_roots,
    })?;

    Ok(format!(
        "check-promotion ok: version={} channel={} advance_beta={} local_assets={}",
        report.version, report.channel, report.advance_beta, report.feed.verified_local_assets,
    ))
}

fn run_sign_announcements(args: &[String]) -> Result<String, Error> {
    if has_help(args) {
        return Ok(SIGN_ANNOUNCEMENTS_USAGE.to_owned());
    }
    let mut input_path = None;
    let mut expected_id = None;
    let mut expected_public_key = None;
    let mut secret_key_env = None;
    let mut secret_key_file = None;
    let mut out_dir = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--input" => input_path = Some(PathBuf::from(next_val(args, &mut i, "--input")?)),
            "--expected-id" => expected_id = Some(next_val(args, &mut i, "--expected-id")?),
            "--expected-public-key" => {
                expected_public_key = Some(next_val(args, &mut i, "--expected-public-key")?);
            }
            "--secret-key-env" => {
                secret_key_env = Some(next_val(args, &mut i, "--secret-key-env")?);
            }
            "--secret-key-file" => {
                secret_key_file = Some(PathBuf::from(next_val(args, &mut i, "--secret-key-file")?));
            }
            "--out" => out_dir = Some(PathBuf::from(next_val(args, &mut i, "--out")?)),
            flag => {
                return Err(Error::InvalidArgument(format!(
                    "unknown option {flag:?} for sign-announcements"
                )));
            }
        }
        i += 1;
    }

    let secret_key = match (secret_key_env, secret_key_file) {
        (Some(var), None) => env::var(&var).map_err(|_| {
            Error::InvalidArgument(format!(
                "environment variable {var:?} for --secret-key-env is not set"
            ))
        })?,
        (None, Some(path)) => fs::read_to_string(&path).map_err(|source| Error::Io {
            path: Some(path),
            source,
        })?,
        (Some(_), Some(_)) => {
            return Err(Error::InvalidArgument(
                "pass either --secret-key-env or --secret-key-file, not both".into(),
            ));
        }
        (None, None) => {
            return Err(Error::InvalidArgument(
                "missing required --secret-key-env or --secret-key-file".into(),
            ));
        }
    };

    let report = sign_announcements(&SignAnnouncementsOptions {
        input_path: required_opt(input_path, "--input")?,
        expected_id: required_opt(expected_id, "--expected-id")?,
        secret_key,
        expected_public_key: required_opt(expected_public_key, "--expected-public-key")?,
        out_dir: required_opt(out_dir, "--out")?,
    })?;

    Ok(format!(
        "sign-announcements ok: id={} items={} bytes={}",
        report.id, report.item_count, report.manifest_bytes
    ))
}

fn run_verify_announcements(args: &[String]) -> Result<String, Error> {
    if has_help(args) {
        return Ok(VERIFY_ANNOUNCEMENTS_USAGE.to_owned());
    }
    let mut feed_dir = None;
    let mut expected_id = None;
    let mut expected_public_key = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--feed-dir" => feed_dir = Some(PathBuf::from(next_val(args, &mut i, "--feed-dir")?)),
            "--expected-id" => expected_id = Some(next_val(args, &mut i, "--expected-id")?),
            "--expected-public-key" => {
                expected_public_key = Some(next_val(args, &mut i, "--expected-public-key")?);
            }
            flag => {
                return Err(Error::InvalidArgument(format!(
                    "unknown option {flag:?} for verify-announcements"
                )));
            }
        }
        i += 1;
    }

    let report = verify_announcements(&VerifyAnnouncementsOptions {
        feed_dir: required_opt(feed_dir, "--feed-dir")?,
        expected_id: required_opt(expected_id, "--expected-id")?,
        expected_public_key: required_opt(expected_public_key, "--expected-public-key")?,
    })?;

    Ok(format!(
        "verify-announcements ok: id={} items={}",
        report.id, report.item_count
    ))
}

fn run_compute_abi_fingerprint(args: &[String]) -> Result<String, Error> {
    if has_help(args) {
        return Ok(COMPUTE_ABI_USAGE.to_owned());
    }
    let mut repo_root = PathBuf::from(".");
    let mut json_output = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" | "--repo-root" => {
                let flag = args[i].clone();
                repo_root = PathBuf::from(next_val(args, &mut i, &flag)?);
            }
            "--json" => json_output = true,
            flag => {
                return Err(Error::InvalidArgument(format!(
                    "unknown option {flag:?} for compute-abi-fingerprint"
                )));
            }
        }
        i += 1;
    }

    let report = compute_abi_fingerprint(&ComputeAbiFingerprintOptions { repo_root })?;
    if json_output {
        serde_json::to_string_pretty(&report).map_err(|e| Error::Json {
            path: None,
            source: e,
        })
    } else {
        Ok(report.native_abi_sha256)
    }
}

fn run_build_delta(args: &[String]) -> Result<String, Error> {
    if has_help(args) {
        return Ok(BUILD_DELTA_USAGE.to_owned());
    }
    let mut base_path = None;
    let mut target_path = None;
    let mut out_path = None;
    let mut kind = DeltaKind::Auto;
    let mut from_version = None;
    let mut max_delta_percent = DEFAULT_MAX_DELTA_PERCENT;
    let mut json_output = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--base" => base_path = Some(PathBuf::from(next_val(args, &mut i, "--base")?)),
            "--target" => target_path = Some(PathBuf::from(next_val(args, &mut i, "--target")?)),
            "--out" => out_path = Some(PathBuf::from(next_val(args, &mut i, "--out")?)),
            "--kind" => {
                let raw = next_val(args, &mut i, "--kind")?;
                kind = DeltaKind::from_str(&raw)?;
            }
            "--from" => from_version = Some(next_val(args, &mut i, "--from")?),
            "--max-delta-percent" => {
                let raw = next_val(args, &mut i, "--max-delta-percent")?;
                max_delta_percent = parse_u8(&raw, "--max-delta-percent")?;
            }
            "--json" => json_output = true,
            flag => {
                return Err(Error::InvalidArgument(format!(
                    "unknown option {flag:?} for build-delta"
                )));
            }
        }
        i += 1;
    }

    let outcome = build_delta(&BuildDeltaOptions {
        base_path: required_opt(base_path, "--base")?,
        target_path: required_opt(target_path, "--target")?,
        out_path: required_opt(out_path, "--out")?,
        kind,
        from_version,
        max_delta_percent,
    })?;

    if json_output {
        let doc = match &outcome {
            DeltaOutcome::Created {
                path,
                delta,
                target_size,
            } => serde_json::json!({
                "status": "created",
                "path": path.display().to_string(),
                "from": delta.from,
                "base": delta.base,
                "result": delta.result,
                "sha256": delta.sha256,
                "size": delta.size,
                "targetSize": target_size,
            }),
            DeltaOutcome::SkippedTooLarge {
                from,
                delta_size,
                target_size,
                max_delta_percent,
            } => serde_json::json!({
                "status": "skippedTooLarge",
                "from": from,
                "deltaSize": delta_size,
                "targetSize": target_size,
                "maxDeltaPercent": max_delta_percent,
            }),
        };
        return serde_json::to_string_pretty(&doc).map_err(|e| Error::Json {
            path: None,
            source: e,
        });
    }

    match outcome {
        DeltaOutcome::Created {
            path,
            delta,
            target_size,
        } => Ok(format!(
            "build-delta ok: status=created path={} from={} size={} target_size={} sha256={} result={}",
            path.display(),
            delta.from,
            delta.size,
            target_size,
            delta.sha256,
            delta.result,
        )),
        DeltaOutcome::SkippedTooLarge {
            from,
            delta_size,
            target_size,
            max_delta_percent,
        } => Ok(format!(
            "build-delta ok: status=skipped_too_large from={from} delta_size={delta_size} target_size={target_size} max_delta_percent={max_delta_percent}"
        )),
    }
}

fn run_apply_delta(args: &[String]) -> Result<String, Error> {
    if has_help(args) {
        return Ok(APPLY_DELTA_USAGE.to_owned());
    }
    let mut base_path = None;
    let mut delta_path = None;
    let mut expected_result = None;
    let mut expected_base = None;
    let mut kind = DeltaKind::Auto;
    let mut out_path = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--base" => base_path = Some(PathBuf::from(next_val(args, &mut i, "--base")?)),
            "--delta" => delta_path = Some(PathBuf::from(next_val(args, &mut i, "--delta")?)),
            "--expected-result" => {
                expected_result = Some(next_val(args, &mut i, "--expected-result")?);
            }
            "--expected-base" => {
                expected_base = Some(next_val(args, &mut i, "--expected-base")?);
            }
            "--kind" => {
                let raw = next_val(args, &mut i, "--kind")?;
                kind = DeltaKind::from_str(&raw)?;
            }
            "--out" => out_path = Some(PathBuf::from(next_val(args, &mut i, "--out")?)),
            flag => {
                return Err(Error::InvalidArgument(format!(
                    "unknown option {flag:?} for apply-delta"
                )));
            }
        }
        i += 1;
    }

    let report = apply_delta(&ApplyDeltaOptions {
        base_path: required_opt(base_path, "--base")?,
        delta_path: required_opt(delta_path, "--delta")?,
        expected_result: required_opt(expected_result, "--expected-result")?,
        expected_base,
        kind,
        out_path,
    })?;

    Ok(format!(
        "apply-delta ok: kind={} base={} result={} delta_size={} result_size={}",
        report.kind,
        report.base_sha256,
        report.result_sha256,
        report.delta_size,
        report.result_size,
    ))
}

fn parse_u8(raw: &str, flag: &str) -> Result<u8, Error> {
    raw.parse::<u8>().map_err(|_| {
        Error::InvalidArgument(format!("{flag} expects an integer 0..=255, got {raw:?}"))
    })
}

fn parse_previous_asset_arg(raw: &str) -> Result<(String, PathBuf), Error> {
    if let Some((platform, path)) = raw.split_once('=') {
        if platform.is_empty() || path.is_empty() {
            return Err(Error::InvalidArgument(format!(
                "--previous expects [<platform>=]<path>, got {raw:?}"
            )));
        }
        let _ = Platform::from_str(platform)?;
        return Ok((platform.to_owned(), PathBuf::from(path)));
    }
    let path = PathBuf::from(raw);
    let lower = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let inferred = if lower.ends_with("-windows-x86_64.zip") {
        Some("windows-x86_64")
    } else if lower.ends_with("-linux-x86_64.tar.gz") || lower.ends_with("-linux-x86_64.tgz") {
        Some("linux-x86_64")
    } else if lower.ends_with("-macos-aarch64.tar.gz")
        || lower.ends_with("-macos-aarch64.tgz")
        || lower.ends_with("-macos-aarch64.zip")
    {
        Some("macos-aarch64")
    } else if lower.ends_with("-macos-x86_64.tar.gz")
        || lower.ends_with("-macos-x86_64.tgz")
        || lower.ends_with("-macos-x86_64.zip")
    {
        Some("macos-x86_64")
    } else {
        None
    };
    let platform = inferred.ok_or_else(|| {
        Error::InvalidArgument(format!(
            "cannot infer platform from --previous {raw:?}; pass --previous <platform>=<path>"
        ))
    })?;
    Ok((platform.to_owned(), path))
}

fn has_help(args: &[String]) -> bool {
    args.len() == 1 && matches!(args[0].as_str(), "-h" | "--help")
}

fn next_val(args: &[String], i: &mut usize, flag: &str) -> Result<String, Error> {
    let next_idx = *i + 1;
    let Some(val) = args.get(next_idx) else {
        return Err(Error::InvalidArgument(format!("missing value for {flag}")));
    };
    *i = next_idx;
    Ok(val.clone())
}

fn required_opt<T>(value: Option<T>, flag: &str) -> Result<T, Error> {
    value.ok_or_else(|| Error::InvalidArgument(format!("missing required option {flag}")))
}

fn parse_u64(raw: &str, flag: &str) -> Result<u64, Error> {
    raw.parse::<u64>()
        .map_err(|_| Error::InvalidArgument(format!("{flag} expects an integer, got {raw:?}")))
}

fn split_kv(raw: &str, flag: &str) -> Result<(String, String), Error> {
    let Some((k, v)) = raw.split_once('=') else {
        return Err(Error::InvalidArgument(format!(
            "{flag} expects <key>=<value>, got {raw:?}"
        )));
    };
    if k.is_empty() || v.is_empty() {
        return Err(Error::InvalidArgument(format!(
            "{flag} expects non-empty <key>=<value>, got {raw:?}"
        )));
    }
    Ok((k.to_owned(), v.to_owned()))
}
