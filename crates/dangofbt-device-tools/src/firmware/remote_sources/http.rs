use std::{io::Read, time::Duration};

use ureq::{
    Agent,
    http::Uri,
    tls::{RootCerts, TlsConfig},
};

use super::{DeviceActionError, invalid, transport};

pub(super) fn agent() -> Agent {
    Agent::config_builder()
        .max_redirects(0)
        .http_status_as_error(false)
        .tls_config(
            TlsConfig::builder()
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_per_read(Some(Duration::from_secs(30)))
        .timeout_global(Some(Duration::from_secs(120)))
        .user_agent(concat!("DangoFBT/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

pub(super) fn token() -> Option<String> {
    ["GH_TOKEN", "GITHUB_TOKEN"].into_iter().find_map(|key| {
        std::env::var(key)
            .ok()
            .map(|value| value.trim().to_owned())
            .filter(|s| !s.is_empty())
    })
}

pub(super) fn metadata() -> impl Fn(&str) -> Result<Vec<u8>, DeviceActionError> {
    let agent = agent();
    let token = token();
    move |url| fetch(&agent, url, token.as_deref(), 16 * 1024 * 1024)
}

pub(super) fn checked_url(raw: &str) -> Result<Uri, DeviceActionError> {
    let uri: Uri = raw.parse().map_err(|_| invalid("invalid firmware URL"))?;
    let authority = uri
        .authority()
        .ok_or_else(|| invalid("missing firmware host"))?
        .as_str();
    let host = authority.strip_suffix(":443").unwrap_or(authority);
    let allowed = matches!(
        host,
        "api.github.com"
            | "github.com"
            | "nightly.link"
            | "release-assets.githubusercontent.com"
            | "objects.githubusercontent.com"
            | "github-releases.githubusercontent.com"
    ) || (host.ends_with(".blob.core.windows.net")
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.')));
    if !allowed || uri.scheme_str() != Some("https") {
        return Err(invalid("firmware URL is not an approved HTTPS source"));
    }
    Ok(uri)
}

fn redirect(current: &Uri, location: &str) -> Result<Uri, DeviceActionError> {
    if location.starts_with("//") {
        checked_url(&format!("https:{location}"))
    } else if location.starts_with('/') {
        checked_url(&format!(
            "https://{}{location}",
            current.authority().expect("validated HTTPS host")
        ))
    } else {
        checked_url(location)
    }
}

fn api_token<'a>(uri: &Uri, token: Option<&'a str>) -> Option<&'a str> {
    token.filter(|_| uri.host() == Some("api.github.com"))
}

pub(super) fn fetch(
    agent: &Agent,
    url: &str,
    token: Option<&str>,
    limit: usize,
) -> Result<Vec<u8>, DeviceActionError> {
    let mut uri = checked_url(url)?;
    for _ in 0..=5 {
        let mut request = agent.get(uri.clone()).header("Accept-Encoding", "identity");
        if uri.host() == Some("api.github.com") {
            request = request
                .header("X-GitHub-Api-Version", "2022-11-28")
                .header("Accept", "application/vnd.github+json");
        }
        if let Some(value) = api_token(&uri, token) {
            request = request.header("Authorization", format!("Bearer {value}"));
        }
        let mut response = request.call().map_err(|_| {
            transport(format!(
                "HTTPS request to {} failed",
                uri.host().unwrap_or_default()
            ))
        })?;
        let status = response.status().as_u16();
        if matches!(status, 301 | 302 | 303 | 307 | 308) {
            let location = response
                .headers()
                .get("location")
                .and_then(|h| h.to_str().ok())
                .ok_or_else(|| invalid("missing firmware redirect location"))?;
            uri = redirect(&uri, location)?;
            continue;
        }
        if status != 200 {
            return Err(transport(match status {
                401 => "GitHub authentication failed; check GH_TOKEN or GITHUB_TOKEN".into(),
                403 | 429
                    if status == 429
                        || response
                            .headers()
                            .get("x-ratelimit-remaining")
                            .is_some_and(|v| v == "0") =>
                {
                    "GitHub rate limit reached".into()
                }
                _ => format!("firmware request returned HTTP {status}"),
            }));
        }
        let size = response
            .headers()
            .get("content-length")
            .map(|v| {
                v.to_str()
                    .ok()
                    .and_then(|s| s.parse::<u64>().ok())
                    .ok_or_else(|| invalid("invalid firmware content length"))
            })
            .transpose()?;
        return bounded(response.body_mut().as_reader(), size, limit);
    }
    Err(invalid("too many firmware redirects"))
}

fn bounded(
    reader: impl Read,
    size: Option<u64>,
    limit: usize,
) -> Result<Vec<u8>, DeviceActionError> {
    if size.is_some_and(|n| n > limit as u64) {
        return Err(invalid("firmware response exceeds size limit"));
    }
    let mut bytes = Vec::with_capacity(size.unwrap_or(0) as usize);
    let mut reader = reader.take(limit as u64);
    reader.read_to_end(&mut bytes).map_err(transport)?;
    if bytes.len() == limit && reader.into_inner().read(&mut [0]).map_err(transport)? != 0 {
        return Err(invalid("firmware response exceeds size limit"));
    }
    if size.is_some_and(|n| n != bytes.len() as u64) {
        return Err(invalid(
            "firmware response length differs from content length",
        ));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redirects_recheck_origin_before_headers_are_built() {
        let api = checked_url("https://api.github.com/repos/test").unwrap();
        assert_eq!(api_token(&api, Some("secret")), Some("secret"));
        for url in [
            "//nightly.link/a",
            "https://objects.githubusercontent.com/a",
            "https://storage.blob.core.windows.net/a",
        ] {
            let next = redirect(&api, url).unwrap();
            assert_eq!(api_token(&next, Some("secret")), None);
        }
        for url in [
            "http://github.com/a",
            "https://api.github.com:444/a",
            "//api.github.com.evil.test/a",
            "https://user@storage.blob.core.windows.net/a",
        ] {
            assert!(redirect(&api, url).is_err());
        }
    }

    #[test]
    fn response_limit_applies_without_or_despite_content_length() {
        assert_eq!(bounded(&b"abcd"[..], None, 4).unwrap(), b"abcd");
        assert!(bounded(&b"abc"[..], Some(4), 4).is_err());
        assert!(bounded(&b"abcde"[..], Some(5), 4).is_err());
        for size in [None, Some(4)] {
            let mut source = &b"abcdefghi"[..];
            assert!(bounded(&mut source, size, 4).is_err());
            assert_eq!(source, b"fghi");
        }
    }
}
