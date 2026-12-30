//! Zero-dependency CLI argument parser and command dispatcher for
//! `dangofbt-release`.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::str::FromStr;

use crate::{
    BuildManifestOptions, Channel, CheckInputsOptions, CheckPromotionOptions, Error,
    InspectArchiveOptions, Platform, SignAnnouncementsOptions, VerifyAnnouncementsOptions,
    VerifyFeedOptions, build_manifest, check_inputs, check_promotion, inspect_archive,
    sign_announcements, verify_announcements, verify_feed,
};

const USAGE: &str = "\
dangofbt-release — DangoFBT release validation and signed manifest tool

USAGE:
  dangofbt-release check-inputs [OPTIONS]
  dangofbt-release inspect-archive [OPTIONS]
  dangofbt-release build-manifest [OPTIONS]
  dangofbt-release verify-feed [OPTIONS]
  dangofbt-release check-promotion [OPTIONS]
  dangofbt-release sign-announcements [OPTIONS]
  dangofbt-release verify-announcements [OPTIONS]

Run `dangofbt-release <subcommand> --help` for subcommand options.";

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
  --expected-version <v>        Optional expected version string";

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
        "check-inputs" => run_check_inputs(rest),
        "inspect-archive" => run_inspect_archive(rest),
        "build-manifest" => run_build_manifest(rest),
        "verify-feed" => run_verify_feed(rest),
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
    })?;

    Ok(format!(
        "build-manifest ok: manifest={} sig={} platforms={} sha256={}",
        report.manifest_path.display(),
        report.signature_path.display(),
        report.platforms.join(","),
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
