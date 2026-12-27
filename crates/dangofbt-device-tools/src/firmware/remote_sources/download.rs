use std::{
    collections::HashSet,
    fmt::Write,
    io::{self, Read},
};

use super::zip_envelope::{self, Limits};
use sha2::{Digest, Sha256};

use super::{
    Artifact, DeviceActionError, MAX_DOWNLOAD, SourceChannel, bootloader_board, http, invalid,
    is_image, safe_filename,
};

const MAX_EXPANDED: u64 = 128 * 1024 * 1024;

#[derive(Debug)]
pub struct DownloadedFile {
    pub name: String,
    pub bytes: Vec<u8>,
    pub sha256: String,
    pub provenance: String,
}

/// Fetch one selected asset. CI containers yield individual images; DFU ZIPs stay intact.
pub fn download(artifact: &Artifact) -> Result<Vec<DownloadedFile>, DeviceActionError> {
    let agent = http::agent();
    download_with(artifact, http::token, |url, token| {
        http::fetch(&agent, url, token, MAX_DOWNLOAD)
    })
}

fn download_with(
    artifact: &Artifact,
    token: impl FnOnce() -> Option<String>,
    mut fetch: impl FnMut(&str, Option<&str>) -> Result<Vec<u8>, DeviceActionError>,
) -> Result<Vec<DownloadedFile>, DeviceActionError> {
    let (bytes, source) = match fetch(&artifact.url, None) {
        Ok(data) => (data, artifact.url.as_str()),
        Err(err @ DeviceActionError::Transport { .. }) => {
            let Some(api) = artifact.fallback.as_deref() else {
                return Err(err);
            };
            let Some(token) = token() else {
                return Err(err);
            };
            (fetch(api, Some(&token))?, api)
        }
        Err(err) => return Err(err),
    };
    let sha256 = digest(&bytes);
    if artifact.sha256().is_some_and(|expected| expected != sha256) {
        return Err(invalid(
            "firmware SHA-256 differs from the published digest",
        ));
    }
    let version = artifact.version();
    let provenance = format!(
        "{} | {} | {} | {source} | SHA-256 {sha256} ({})",
        version.url,
        version.name,
        version.commit.as_deref().unwrap_or("release asset"),
        if artifact.sha256.is_some() {
            "matches upstream"
        } else {
            "computed locally"
        }
    );
    let mut budget = MAX_EXPANDED;
    // CI size_in_bytes is not necessarily the size of the transported ZIP.
    if artifact.fallback.is_some() {
        return archive(&bytes, Some((version.channel, &provenance)), &mut budget);
    }
    if bytes.len() as u64 != artifact.size {
        return Err(invalid(
            "release asset length differs from the published size",
        ));
    }
    if is_zip(&artifact.name) {
        archive(&bytes, None, &mut budget)?;
    }
    Ok(vec![DownloadedFile {
        name: artifact.name.clone(),
        bytes,
        sha256,
        provenance,
    }])
}

fn digest(bytes: &[u8]) -> String {
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        write!(hex, "{byte:02x}").expect("writing to a String cannot fail");
    }
    hex
}

fn is_zip(name: &str) -> bool {
    name.rsplit_once('.')
        .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("zip"))
}

fn archive(
    bytes: &[u8],
    ci: Option<(SourceChannel, &str)>,
    remaining: &mut u64,
) -> Result<Vec<DownloadedFile>, DeviceActionError> {
    let mut zip = zip_envelope::open(
        bytes,
        Limits {
            bytes: MAX_DOWNLOAD,
            members: 1024,
            directory: 4 * 1024 * 1024,
        },
    )
    .map_err(|e| invalid(e.to_string()))?;
    let mut output = Vec::new();
    let mut paths = HashSet::new();
    for index in 0..zip.len() {
        let member =
            zip_envelope::open_member(&mut zip, index).map_err(|e| invalid(e.to_string()))?;
        let name = member
            .name()
            .map_err(|e| invalid(e.to_string()))?
            .into_owned();
        let path = name.strip_suffix('/').unwrap_or(&name);
        if name.len() > 1024
            || !path.split('/').all(safe_filename)
            || !paths.insert(path.to_lowercase())
        {
            return Err(invalid("unsafe or duplicate firmware ZIP path"));
        }
        if member
            .unix_mode()
            .is_some_and(|mode| !matches!(mode & 0o170000, 0 | 0o100000 | 0o040000))
        {
            return Err(invalid("firmware ZIP contains a link or special file"));
        }
        let size = member.size();
        if size > MAX_DOWNLOAD as u64 || size > *remaining {
            return Err(invalid("firmware ZIP exceeds the expanded size limit"));
        }
        *remaining -= size;
        if member.is_dir() {
            if size != 0 {
                return Err(invalid("firmware ZIP directory contains data"));
            }
            continue;
        }
        let nested = is_zip(&name);
        if nested && ci.is_none() {
            return Err(invalid("DFU package contains another ZIP"));
        }
        if size == 0 && is_image(&name) {
            return Err(invalid("empty firmware ZIP member"));
        }
        let selected = ci.filter(|(channel, _)| {
            if *channel == SourceChannel::BootloaderCi {
                bootloader_board(name.rsplit('/').next().unwrap_or(&name)).is_some()
            } else {
                is_image(&name)
            }
        });
        let mut data = Vec::new();
        let mut reader = member.take(size + 1);
        let read = if nested || selected.is_some() {
            data.reserve_exact(size as usize);
            io::copy(&mut reader, &mut data)
        } else {
            io::copy(&mut reader, &mut io::sink())
        }
        .map_err(|e| invalid(format!("cannot read firmware ZIP member: {e}")))?;
        if read != size {
            return Err(invalid("incorrect firmware ZIP member size"));
        }
        if nested {
            archive(&data, None, remaining)?;
        }
        if let Some((_, provenance)) = selected {
            let sha256 = digest(&data);
            output.push(DownloadedFile {
                provenance: format!("{provenance} | member {name} | SHA-256 {sha256}"),
                name,
                bytes: data,
                sha256,
            });
        }
    }
    if ci.is_some() && output.is_empty() {
        return Err(invalid("CI archive has no matching firmware images"));
    }
    output.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::super::{Version, transport};
    use super::*;
    use std::io::{Cursor, Write};

    fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for &(name, bytes) in files {
            writer
                .start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            writer.write_all(bytes).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    fn artifact() -> Artifact {
        Artifact {
            version: Version {
                channel: SourceChannel::TrackerCi,
                id: 7,
                name: "test".into(),
                url: "https://github.com/test".into(),
                commit: None,
                published_at: String::new(),
            }
            .into(),
            name: "app".into(),
            size: 3,
            url: "https://nightly.link/app.zip".into(),
            fallback: Some("https://api.github.com/repos/test/actions/artifacts/1/zip".into()),
            sha256: None,
        }
    }

    #[test]
    fn ci_starts_anonymous_and_uses_credentials_only_after_public_failure() {
        let artifact = artifact();
        for fail in [true, false] {
            let mut calls = 0;
            let files = download_with(
                &artifact,
                || {
                    assert!(fail);
                    Some("test-token".into())
                },
                |url, token| {
                    calls += 1;
                    if calls == 1 {
                        assert_eq!(url, artifact.url());
                        assert!(token.is_none());
                        if fail {
                            return Err(transport("HTTP 403"));
                        }
                    } else {
                        assert_eq!(Some(url), artifact.fallback.as_deref());
                        assert_eq!(token, Some("test-token"));
                    }
                    Ok(zip(&[("app.bin", b"abc")]))
                },
            )
            .unwrap();
            assert_eq!(
                files[0].sha256,
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
            );
        }
        let mut calls = 0;
        assert!(
            download_with(
                &artifact,
                || None,
                |_, _| {
                    calls += 1;
                    Err(transport("HTTP 403"))
                }
            )
            .is_err()
        );
        assert_eq!(calls, 1);
    }

    #[test]
    fn public_digest_failure_is_not_retried_with_a_token() {
        let mut artifact = artifact();
        artifact.sha256 = Some("0".repeat(64));
        assert!(
            download_with(
                &artifact,
                || panic!("unexpected credential lookup"),
                |_, _| Ok(zip(&[("app.bin", b"abc")]))
            )
            .is_err()
        );
    }

    #[test]
    fn bootloader_filter_keeps_only_updater_and_still_checks_other_packages() {
        let updater = "out/update-board_bootloader-0.11.1-slimenrf_nosd.uf2";
        let ci = Some((SourceChannel::BootloaderCi, "test"));
        let dfu = zip(&[("manifest.json", b"{}"), ("app.bin", b"data")]);
        let bytes = zip(&[(updater, b"image"), ("raw.uf2", b"raw"), ("app.zip", &dfu)]);
        let files = archive(&bytes, ci, &mut 4096).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].name, updater);
        assert_eq!(files[0].bytes, b"image");
        let app = archive(&bytes, Some((SourceChannel::ReceiverCi, "test")), &mut 4096).unwrap();
        assert_eq!(app[0].bytes, dfu);
        let bytes = zip(&[(updater, b"image"), ("bad.zip", b"bad")]);
        assert!(archive(&bytes, ci, &mut 4096).is_err());
    }

    #[test]
    fn rejects_unsafe_paths_collisions_and_total_expansion_even_for_skipped_files() {
        for name in [
            "../app.bin",
            "/app.bin",
            "C:/file.txt",
            "a//file.txt",
            "APP.BIN",
            "dir/../file.txt",
        ] {
            let bytes = zip(&[("app.bin", b"abc"), (name, b"data")]);
            assert!(archive(&bytes, None, &mut 1024).is_err(), "{name}");
        }
        let bytes = zip(&[("app.bin", b"abc"), ("file.txt", b"data")]);
        assert!(archive(&bytes, None, &mut 6).is_err());
        assert!(archive(&bytes, None, &mut 7).is_ok());
    }
}
