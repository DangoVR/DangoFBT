"""Publish a signed candidate while holding its build ledger lock."""

import argparse
import base64
import hashlib
import hmac
import json
import os
import re
import subprocess
import tempfile
import time
import zipfile
from pathlib import Path
from urllib.error import HTTPError, URLError
from urllib.parse import urlencode, urlsplit
from urllib.request import HTTPRedirectHandler, Request, build_opener

from release_identity import release_channel
from release_page import REPO, bundle_files, effective_release_identity
from release_plan import require_current


class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, *args):
        return None


def config(env):
    url = env["DANGOFBT_PROMOTION_URL"]
    origin = env["UPDATES_ORIGIN"].rstrip("/")
    secret = env["DANGOFBT_PROMOTION_SECRET"]
    if env["GITHUB_REPOSITORY"] != REPO or not secret.strip():
        raise ValueError("Missing promotion credentials or incorrect repository")
    for address in (url, origin):
        parsed = urlsplit(address)
        if (parsed.scheme != "https" or not parsed.hostname or parsed.username is not None
                or parsed.fragment or parsed.query or any(c.isspace() for c in address)):
            raise ValueError("Expected an HTTPS URL without credentials, query or fragment")
    return url, origin, secret.encode()


def signature_header(secret, body):
    return "sha256=" + hmac.digest(secret, body, "sha256").hex()


def current_main_run(manifest, owner_run_id):
    subprocess.run(["git", "fetch", "--no-tags", "origin", "+refs/heads/main:refs/remotes/origin/main"], check=True)
    return require_current(REPO, Path.cwd(), manifest, owner_run_id)


def stage_preview(client, url, secret, bundle, manifest, approval, owner_run_id):
    run_id = current_main_run(manifest, owner_run_id)
    files = bundle_files(bundle, manifest)
    with tempfile.TemporaryFile() as archive:
        with zipfile.ZipFile(archive, "w") as output:
            for name in sorted(files):
                output.write(bundle / name, name)
        length = archive.tell()
        archive.seek(0)
        digest = hashlib.file_digest(archive, "sha256").hexdigest()
        approval.update(ciRunId=run_id, archiveSha256=digest)
        stage = json.dumps(approval | {"stage": True}).encode()
        archive.seek(0)
        request = Request(url, data=archive, headers={
            "Content-Type": "application/zip",
            "Content-Length": str(length),
            "X-GitHub-Event": "dangofbt-stage",
            "X-DangoFBT-Stage": base64.b64encode(stage).decode("ascii"),
            "X-Hub-Signature-256": signature_header(secret, stage),
        })
        with client.open(request, timeout=600) as response:
            if response.status != 201:
                raise ValueError(f"Expected a staged preview, got HTTP {response.status}")
    if current_main_run(manifest, owner_run_id) != run_id:
        raise ValueError("Main CI run changed during upload")


def approval_payload(manifest, owner, signature, *, origin, embedded_public_key=""):
    """Build and validate the signed promotion approval payload using effective OTA identity."""
    identity = effective_release_identity(manifest)
    version = identity["version"]
    build = identity["build"]
    commit_sha = identity["commitSha"]
    tag = f"v{version}"
    channel = release_channel(version, build)
    page = (f"{origin}/releases/{tag}/index.html" if channel == "nightly"
            else f"https://github.com/{REPO}/releases/tag/{tag}")
    if (manifest.get("releasePage") != page
            or not isinstance(commit_sha, str)
            or not re.fullmatch(r"[a-f0-9]{40}", commit_sha) or not signature
            or not re.fullmatch(r"actions-[1-9][0-9]*-[1-9][0-9]*", owner)):
        raise ValueError("Invalid release identity or missing lock owner")
    approval = {
        "repository": {"full_name": REPO}, "tag": tag, "channel": channel,
        "build": build, "commitSha": commit_sha,
        "owner": owner, "signature": signature,
    }
    if embedded_public_key:
        approval["embeddedPublicKey"] = embedded_public_key
    return approval


def promote(bundle, owner, channels, env, *, timeout=600):
    url, origin, secret = config(env)
    pair = {name: (bundle / name).read_bytes() for name in ("latest.json", "latest.json.sig")}
    manifest = json.loads(pair["latest.json"])
    signature = pair["latest.json.sig"].decode("ascii").strip()
    approval = approval_payload(
        manifest, owner, signature, origin=origin,
        embedded_public_key=env.get("EMBEDDED_PUBLIC_KEY", ""),
    )
    tag = approval["tag"]
    channel = approval["channel"]
    if channels != [channel] and not (channel == "stable" and channels == ["stable", "beta"]):
        raise ValueError("Promotion channels do not match the signed release")
    client = build_opener(NoRedirect())
    if channel == "nightly":
        stage_preview(client, url, secret, bundle, manifest, approval, env["OWNER_RUN_ID"])
    body = json.dumps(approval).encode()
    request = Request(url, data=body, headers={
        "Content-Type": "application/json",
        "X-GitHub-Event": "dangofbt-promote",
        "X-Hub-Signature-256": signature_header(secret, body),
    })
    with client.open(request, timeout=30) as response:
        if response.status != 202:
            raise ValueError(f"Expected promotion queue acknowledgement, got HTTP {response.status}")

    deadline = time.monotonic() + timeout
    status_url = url + "?" + urlencode({"owner": owner, "tag": tag})
    target = f"owner={owner}, tag={tag}"

    def read(address):
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise TimeoutError("Promotion deadline reached")
        with client.open(Request(address, headers={"Cache-Control": "no-cache"}), timeout=min(remaining, 15)) as response:
            if response.status != 200:
                raise ValueError(f"Expected HTTP 200 for {address}")
            return response.read()

    while time.monotonic() < deadline:
        try:
            result = json.loads(read(status_url))
            if not isinstance(result, dict) or result.get("owner") != owner or result.get("tag") != tag:
                raise ValueError(f"Promotion acknowledgement has a missing or mismatched owner or tag; expected {target}")
            status = result.get("status")
            if status == "failure":
                raise ValueError(
                    f"Promotion failed for {target}. Check the release webhook's last-status.json or service logs."
                )
            if status not in ("success", "pending"):
                raise ValueError(f"Unexpected or missing promotion status for {target}")
            if status == "success" and all(
                read(f"{origin}/{ch}/{name}") == data for ch in channels for name, data in pair.items()
            ):
                return
        except HTTPError as error:
            if error.code not in (404, 429, 502, 503, 504):
                raise
        except (TimeoutError, URLError):
            pass
        time.sleep(max(0, min(5, deadline - time.monotonic())))
    raise TimeoutError(f"Public feeds {channels} did not converge to {tag} within {timeout}s")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check-config", action="store_true")
    mode.add_argument("--owner")
    parser.add_argument("channels", nargs="*")
    args = parser.parse_args()
    if args.check_config:
        config(os.environ)
    else:
        env = dict(os.environ)
        del os.environ["DANGOFBT_PROMOTION_SECRET"]
        promote(Path("candidate"), args.owner, args.channels, env)
