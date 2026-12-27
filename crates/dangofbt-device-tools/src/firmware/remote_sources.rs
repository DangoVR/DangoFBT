//! Explicit, blocking GitHub metadata queries. Listing a version never fetches firmware bytes.

use std::collections::HashSet;
use std::fmt::Write;
use std::sync::Arc;

use dangofbt_host_core::{DeviceActionError, FirmwareUpdateKind};
use serde::Deserialize;

use super::board_catalog::{BoardCatalog, Repo, bootloader_board};
use super::{invalid, transport};

mod download;
mod http;
pub use download::{DownloadedFile, download};

#[cfg(any(feature = "slimenrf", feature = "uf2", feature = "opendfu"))]
pub use dangofbt_firmware_image::zip_envelope;
// Standalone remote-firmware enables zip but not the device transports' image dependency.
#[cfg(not(any(feature = "slimenrf", feature = "uf2", feature = "opendfu")))]
#[path = "../../../dangofbt-firmware-image/src/zip_envelope.rs"]
pub mod zip_envelope;

const PAGE_SIZE: usize = 100;
const MAX_PAGES: usize = 20;
const MAX_DOWNLOAD: usize = 32 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceChannel {
    Release,
    TrackerCi,
    ReceiverCi,
    BootloaderRelease,
    BootloaderCi,
}

impl SourceChannel {
    fn repo(self, catalog: &BoardCatalog) -> &Repo {
        let config = &catalog.remote_firmware;
        match self {
            Self::Release => &config.application.releases,
            Self::TrackerCi => &config.application.tracker_ci,
            Self::ReceiverCi => &config.application.receiver_ci,
            Self::BootloaderRelease => &config.bootloader.releases,
            Self::BootloaderCi => &config.bootloader.ci,
        }
    }

    fn ci_policy(self) -> Option<(&'static str, &'static str, u64)> {
        match self {
            Self::TrackerCi => Some(("dev", ".github/workflows/workflow.yml", 191)),
            Self::ReceiverCi => Some(("dev", ".github/workflows/workflow.yml", 68)),
            Self::BootloaderCi => Some(("master", ".github/workflows/githubci.yml", 0)),
            Self::Release | Self::BootloaderRelease => None,
        }
    }

    pub fn kind(self) -> FirmwareUpdateKind {
        match self {
            Self::Release | Self::TrackerCi | Self::ReceiverCi => FirmwareUpdateKind::Application,
            Self::BootloaderRelease | Self::BootloaderCi => FirmwareUpdateKind::Bootloader,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Version {
    channel: SourceChannel,
    id: u64,
    pub name: String,
    pub published_at: String,
    pub commit: Option<String>,
    pub url: String,
}

impl Version {
    pub fn channel(&self) -> SourceChannel {
        self.channel
    }
    pub fn id(&self) -> u64 {
        self.id
    }
}

/// Only the metadata query can construct a download request.
#[derive(Debug, Clone)]
pub struct Artifact {
    version: Arc<Version>,
    name: String,
    size: u64,
    url: String,
    sha256: Option<String>,
    fallback: Option<String>,
}

impl Artifact {
    pub fn version(&self) -> &Version {
        &self.version
    }
    pub fn kind(&self) -> FirmwareUpdateKind {
        self.version.channel.kind()
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn size(&self) -> u64 {
        self.size
    }
    pub fn url(&self) -> &str {
        &self.url
    }
    pub fn sha256(&self) -> Option<&str> {
        self.sha256.as_deref()
    }
}

#[derive(Deserialize)]
struct Release {
    id: u64,
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    published_at: Option<String>,
    html_url: String,
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    browser_download_url: String,
    digest: Option<String>,
    state: Option<String>,
}

impl Asset {
    fn eligible(&self, channel: SourceChannel) -> bool {
        self.state
            .as_deref()
            .is_none_or(|state| state == "uploaded")
            && self.size > 0
            && self.size <= MAX_DOWNLOAD as u64
            && safe_filename(&self.name)
            && match channel.kind() {
                FirmwareUpdateKind::Bootloader => bootloader_board(&self.name).is_some(),
                FirmwareUpdateKind::Application => is_image(&self.name),
            }
    }
}

#[derive(Deserialize)]
struct Runs {
    workflow_runs: Vec<Run>,
}

#[derive(Deserialize)]
struct Run {
    id: u64,
    run_number: u64,
    display_title: String,
    created_at: String,
    head_sha: String,
    head_branch: Option<String>,
    event: String,
    status: String,
    conclusion: Option<String>,
    path: String,
    html_url: String,
}

#[derive(Deserialize)]
struct Artifacts {
    artifacts: Vec<CiArtifact>,
}

#[derive(Deserialize)]
struct CiArtifact {
    id: u64,
    name: String,
    size_in_bytes: u64,
    expired: bool,
    digest: Option<String>,
}

fn safe_filename(name: &str) -> bool {
    !matches!(name, "" | "." | "..")
        && name.len() <= 1024
        && !name.contains(['/', '\\', ':'])
        && !name.chars().any(char::is_control)
}

fn is_image(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, ext)| {
        ["uf2", "bin", "hex", "zip"]
            .iter()
            .any(|suffix| ext.eq_ignore_ascii_case(suffix))
    })
}

fn parse_digest(value: Option<&str>) -> Result<Option<String>, DeviceActionError> {
    let Some(value) = value else { return Ok(None) };
    let hex = value.strip_prefix("sha256:").unwrap_or(value);
    if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(invalid("invalid upstream SHA-256 digest"));
    }
    Ok(Some(hex.to_ascii_lowercase()))
}

fn nightly_url(repo: &Repo, run: u64, name: &str) -> String {
    let mut url = format!(
        "https://nightly.link/{}/{}/actions/runs/{run}/",
        repo.owner, repo.name
    );
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            url.push(char::from(byte));
        } else {
            write!(url, "%{byte:02X}").expect("writing to a String cannot fail");
        }
    }
    url.push_str(".zip");
    url
}

fn pages(
    mut visit: impl FnMut(usize) -> Result<usize, DeviceActionError>,
) -> Result<(), DeviceActionError> {
    for page in 1..=MAX_PAGES {
        if visit(page)? < PAGE_SIZE {
            return Ok(());
        }
    }
    Err(invalid(
        "GitHub firmware listing exceeds the pagination limit",
    ))
}

/// Fetch release tags or successful CI runs, newest first.
pub fn list_versions(
    catalog: &BoardCatalog,
    channel: SourceChannel,
) -> Result<Vec<Version>, DeviceActionError> {
    versions(channel.repo(catalog), channel, http::metadata())
}

fn versions(
    repo: &Repo,
    channel: SourceChannel,
    mut fetch: impl FnMut(&str) -> Result<Vec<u8>, DeviceActionError>,
) -> Result<Vec<Version>, DeviceActionError> {
    let api = format!("https://api.github.com/repos/{}/{}", repo.owner, repo.name);
    let mut result = Vec::new();
    let mut seen = HashSet::new();
    if let Some((branch, workflow, minimum)) = channel.ci_policy() {
        for event in ["push", "workflow_dispatch"] {
            pages(|page| {
                let bytes = fetch(&format!(
                    "{api}/actions/runs?branch={branch}&event={event}&status=success&per_page={PAGE_SIZE}&page={page}"
                ))?;
                let runs: Runs = serde_json::from_slice(&bytes).map_err(transport)?;
                let count = runs.workflow_runs.len();
                for run in runs.workflow_runs {
                    if run.run_number >= minimum
                        && run.path == workflow
                        && run.head_branch.as_deref() == Some(branch)
                        && run.event == event
                        && run.status == "completed"
                        && run.conclusion.as_deref() == Some("success")
                        && seen.insert(run.id)
                    {
                        result.push(Version {
                            channel,
                            id: run.id,
                            name: format!("#{} {}", run.run_number, run.display_title),
                            published_at: run.created_at,
                            commit: Some(run.head_sha),
                            url: run.html_url,
                        });
                    }
                }
                Ok(count)
            })?;
        }
    } else {
        pages(|page| {
            let bytes = fetch(&format!("{api}/releases?per_page={PAGE_SIZE}&page={page}"))?;
            let releases: Vec<Release> = serde_json::from_slice(&bytes).map_err(transport)?;
            let count = releases.len();
            for release in releases {
                if release.draft
                    || (channel == SourceChannel::Release
                        && release
                            .tag_name
                            .get(..6)
                            .and_then(|s| s.parse::<u32>().ok())
                            .is_none_or(|n| n < 260527))
                    || !release.assets.iter().any(|a| a.eligible(channel))
                    || !seen.insert(release.id)
                {
                    continue;
                }
                result.push(Version {
                    channel,
                    id: release.id,
                    name: if release.prerelease {
                        format!("{} (prerelease)", release.tag_name)
                    } else {
                        release.tag_name
                    },
                    published_at: release.published_at.unwrap_or_default(),
                    commit: None,
                    url: release.html_url,
                });
            }
            Ok(count)
        })?;
    }
    result.sort_by(|a, b| b.published_at.cmp(&a.published_at).then(b.id.cmp(&a.id)));
    Ok(result)
}

/// Fetch asset metadata for one selected version, without following any download URLs.
pub fn list_artifacts(
    catalog: &BoardCatalog,
    version: &Version,
) -> Result<Vec<Artifact>, DeviceActionError> {
    artifacts(version.channel.repo(catalog), version, http::metadata())
}

fn artifacts(
    repo: &Repo,
    version: &Version,
    mut fetch: impl FnMut(&str) -> Result<Vec<u8>, DeviceActionError>,
) -> Result<Vec<Artifact>, DeviceActionError> {
    let api = format!("https://api.github.com/repos/{}/{}", repo.owner, repo.name);
    let mut result = Vec::new();
    let channel = version.channel;
    let version = Arc::new(version.clone());
    pages(|page| {
        if channel.ci_policy().is_some() {
            let bytes = fetch(&format!(
                "{api}/actions/runs/{}/artifacts?per_page={PAGE_SIZE}&page={page}",
                version.id
            ))?;
            let listing: Artifacts = serde_json::from_slice(&bytes).map_err(transport)?;
            let count = listing.artifacts.len();
            for item in listing.artifacts {
                if item.expired
                    || item.size_in_bytes > MAX_DOWNLOAD as u64
                    || !safe_filename(&item.name)
                    || (channel == SourceChannel::TrackerCi
                        && item.name.to_ascii_lowercase().contains("receiver"))
                {
                    continue;
                }
                result.push(Artifact {
                    version: version.clone(),
                    url: nightly_url(repo, version.id, &item.name),
                    name: item.name,
                    size: item.size_in_bytes,
                    sha256: parse_digest(item.digest.as_deref())?,
                    fallback: Some(format!("{api}/actions/artifacts/{}/zip", item.id)),
                });
            }
            Ok(count)
        } else {
            let bytes = fetch(&format!(
                "{api}/releases/{}/assets?per_page={PAGE_SIZE}&page={page}",
                version.id
            ))?;
            let listing: Vec<Asset> = serde_json::from_slice(&bytes).map_err(transport)?;
            let count = listing.len();
            for asset in listing.into_iter().filter(|a| a.eligible(channel)) {
                http::checked_url(&asset.browser_download_url)?;
                result.push(Artifact {
                    version: version.clone(),
                    url: asset.browser_download_url,
                    name: asset.name,
                    size: asset.size,
                    sha256: parse_digest(asset.digest.as_deref())?,
                    fallback: None,
                });
            }
            Ok(count)
        }
    })?;
    result.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(result)
}

#[cfg(test)]
mod tests;
