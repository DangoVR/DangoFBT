"""Stage or publish an already verified release bundle on GitHub."""

import argparse
import hashlib
import json
import os
import subprocess
from pathlib import Path
from urllib.error import HTTPError
from urllib.parse import urlsplit
from urllib.request import urlopen

from release_identity import release_channel


REPO = "DangoVR/DangoFBT"


def github(path):
    with urlopen(f"https://api.github.com/repos/{REPO}/{path}", timeout=30) as response:
        return json.load(response)


def tag_commit(tag):
    target = github(f"git/ref/tags/{tag}")["object"]
    while target["type"] == "tag":
        target = github(f"git/tags/{target['sha']}")["object"]
    if target["type"] != "commit":
        raise ValueError(f"{tag} does not point to a commit")
    return target["sha"]


def bundle_files(bundle, manifest):
    version = manifest["version"]
    meta = {key: manifest[key] for key in ("id", "version", "build", "commitSha")}
    if (bundle / "metadata.json").read_bytes() != (json.dumps(meta, indent=2) + "\n").encode():
        raise ValueError("Release metadata differs from the signed identity")
    names = {"latest.json", "latest.json.sig"}
    for entry in manifest.get("localizedNotes", {}).values():
        names.add(Path(urlsplit(entry["url"]).path).name)
    for platform, asset in manifest["platforms"].items():
        if asset.get("sha256") is not None or platform == "android":
            names.add(Path(urlsplit(asset["url"]).path).name)
    for extra in (f"DangoFBT-{version}-linux-x86_64.flatpak", f"dangofbt-server-{version}-linux-x86_64.tar.gz"):
        if (bundle / extra).is_file():
            names.add(extra)
    sums = {}
    for line in (bundle / "SHA256SUMS.txt").read_text().splitlines():
        digest, name = line.split(None, 1)
        if name in sums:
            raise ValueError(f"Duplicate checksum for {name}")
        sums[name] = digest
    if sums.keys() != names or {p.name for p in bundle.iterdir()} != names | {"metadata.json", "SHA256SUMS.txt"}:
        raise ValueError("Candidate files or checksums differ from the release allowlist")
    files = {}
    for path in bundle.iterdir():
        with path.open("rb") as source:
            digest = hashlib.file_digest(source, "sha256").hexdigest()
        if path.name in sums and sums[path.name] != digest:
            raise ValueError(f"Checksum mismatch for {path.name}")
        files[path.name] = (path.stat().st_size, digest)
    return files


def check_files(tag, release, files):
    uploaded = {asset["name"]: asset for asset in release["assets"]}
    if uploaded.keys() != files.keys() or len(uploaded) != len(release["assets"]):
        raise ValueError(f"Unexpected or missing attachments on {tag}")
    for name, (size, digest) in files.items():
        asset = uploaded[name]
        if asset["state"] != "uploaded" or asset["size"] != size or asset.get("digest") != f"sha256:{digest}":
            raise ValueError(f"Attachment differs from the candidate on {tag}: {name}")


def check_release(manifest, release, tag_sha, files):
    tag = f"v{manifest['version']}"
    if release["draft"] or not release["published_at"]:
        raise ValueError(f"Publish the draft release for {tag} before promotion")
    if release["tag_name"] != tag or release["html_url"] != manifest["releasePage"]:
        raise ValueError(f"Wrong release page for {tag}")
    if tag_sha != manifest["commitSha"]:
        raise ValueError(f"{tag} points to {tag_sha}, not the signed source commit")
    if release["prerelease"] != ("-" in tag):
        raise ValueError(f"Incorrect prerelease flag for {tag}")
    check_files(tag, release, files)


def stage_or_publish(bundle, manifest, files, notes):
    tag = f"v{manifest['version']}"
    if "-main." in tag:
        raise ValueError("Main previews publish only to the update server")
    title = f"DangoFBT {manifest['version']}"
    sha = manifest["commitSha"]
    flags = ["--prerelease", "--latest=false"] if "-" in tag else ["--prerelease=false"]
    view = subprocess.run(["gh", "release", "view", tag, "--json", "databaseId,isDraft"], capture_output=True, text=True)
    if view.returncode:
        if not notes or "release not found" not in view.stderr.lower():
            raise ValueError(f"Cannot inspect {tag}: {view.stderr.strip()}")
        subprocess.run(["gh", "release", "create", tag, "--draft", *flags, "--target", sha,
                        "--title", title, "--notes-file", notes, *(bundle / name for name in files)], check=True)
        return True
    info = json.loads(view.stdout)
    if not info["isDraft"]:
        return False
    draft = json.loads(subprocess.check_output(["gh", "api", f"repos/{REPO}/releases/{info['databaseId']}"]))
    if not draft["draft"] or draft["tag_name"] != tag or draft["target_commitish"] != sha:
        raise ValueError(f"Wrong draft or source commit for {tag}")
    if notes:
        for asset in draft["assets"]:
            if asset["name"] not in files:
                subprocess.run(["gh", "api", "--method", "DELETE", f"repos/{REPO}/releases/assets/{asset['id']}"], check=True)
        subprocess.run(["gh", "release", "edit", tag, "--title", title, "--notes-file", notes, *flags], check=True)
        subprocess.run(["gh", "release", "upload", tag, "--clobber", *(bundle / name for name in files)], check=True)
        return True
    check_files(tag, draft, files)
    try:
        if tag_commit(tag) != sha:
            raise ValueError(f"Existing {tag} does not match the signed commit")
    except HTTPError as error:
        if error.code != 404:
            raise
    subprocess.run(["gh", "release", "edit", tag, "--draft=false", "--title", title, *flags], check=True)
    return False


def verify_page(bundle, publish=False, notes=None):
    manifest = json.loads((bundle / "latest.json").read_bytes())
    channel = release_channel(manifest["version"], manifest["build"])
    if manifest.get("releasePage") != f"https://github.com/{REPO}/releases/tag/v{manifest['version']}":
        raise ValueError("Expected the signed GitHub release page for this version")
    if publish and os.environ["TARGET_CHANNEL"] != channel:
        raise ValueError("Target channel does not match the signed release")
    files = bundle_files(bundle, manifest)
    tag = f"v{manifest['version']}"
    if publish or notes:
        if os.environ.get("GITHUB_REPOSITORY") != REPO:
            raise ValueError(f"Releases must run in {REPO}")
        if stage_or_publish(bundle, manifest, files, notes):
            return
    page = manifest["releasePage"]
    with urlopen(page, timeout=30) as response:
        if response.status != 200 or response.url != page:
            raise ValueError(f"Release page not publicly accessible: {page}")
    check_release(manifest, github(f"releases/tags/{tag}"), tag_commit(tag), files)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bundle", type=Path)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--stage", type=Path)
    mode.add_argument("--publish", action="store_true")
    args = parser.parse_args()
    verify_page(args.bundle, args.publish, args.stage)
